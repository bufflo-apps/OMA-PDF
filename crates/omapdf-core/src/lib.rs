//! OMA-PDF core: page-range parsing, split planning, pdfinfo parsing,
//! and job execution through system tools (poppler + qpdf).
//! Nothing here runs on its own: every job is started by an explicit
//! button press in the UI, originals are never overwritten, and an
//! existing output is only replaced when `overwrite` is true
//! (the UI sets that only after preview + confirmation).

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

// ---------------------------------------------------------------- settings

pub const THEMES: [&str; 10] = [
    "caramel",       // Cafe Caramel (default)
    "black",         // Black
    "dark-green",    // Dark Green
    "navy",          // Navy
    "dark-gray",     // Dark Gray
    "light-gray",    // Light Gray
    "slate",         // Slate Blue
    "beige-pink",    // Beige Pink
    "lavender",      // Lavender
    "clean-white",   // Clean White
];

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Settings {
    pub theme: String,
    pub language: String, // "en" (default) | "ko"
    pub last_dir: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { theme: "caramel".into(), language: "en".into(), last_dir: String::new() }
    }
}

impl Settings {
    pub fn normalize(&mut self) {
        if !THEMES.contains(&self.theme.as_str()) {
            self.theme = "caramel".into();
        }
        if self.language != "ko" {
            self.language = "en".into();
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Store {
    pub settings: Settings,
}

pub fn data_dir() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
        if !x.is_empty() {
            return PathBuf::from(x).join("omapdf");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config").join("omapdf")
}

pub fn load_store(dir: &Path) -> Store {
    let mut store: Store = std::fs::read_to_string(dir.join("state.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    store.settings.normalize();
    store
}

pub fn save_store(dir: &Path, store: &Store) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let tmp = dir.join("state.json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(store).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, dir.join("state.json")).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------- tools

#[derive(Serialize, Clone, Debug)]
pub struct ToolStatus {
    pub name: String,
    pub found: bool,
    pub purpose: String,
}

pub fn which(bin: &str) -> bool {
    // PATH lookup without a shell (no injection surface).
    if let Ok(path) = std::env::var("PATH") {
        for dir in path.split(':') {
            if dir.is_empty() {
                continue;
            }
            let p = Path::new(dir).join(bin);
            if p.is_file() {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if let Ok(m) = std::fs::metadata(&p) {
                        if m.permissions().mode() & 0o111 != 0 {
                            return true;
                        }
                    }
                }
                #[cfg(not(unix))]
                return true;
            }
        }
    }
    false
}

pub fn is_arch() -> bool {
    which("pacman") && !which("apt")
}

pub fn install_hint() -> String {
    if is_arch() {
        "sudo pacman -S --needed qpdf poppler".into()
    } else {
        "sudo apt install -y qpdf poppler-utils".into()
    }
}

pub fn tool_status() -> Vec<ToolStatus> {
    [
        ("pdfunite", "merge"),
        ("pdfseparate", "split / extract"),
        ("pdfinfo", "page count / info"),
        ("pdftotext", "text extraction"),
        ("qpdf", "rotate"),
    ]
    .iter()
    .map(|(name, purpose)| ToolStatus {
        name: name.to_string(),
        found: which(name),
        purpose: purpose.to_string(),
    })
    .collect()
}

fn need_tool(bin: &str) -> Result<(), String> {
    if which(bin) {
        Ok(())
    } else {
        Err(format!(
            "{bin} is not installed. Install the PDF tools first: {}  (or rebuild with ./build-appimage.sh --install-deps --install)",
            install_hint()
        ))
    }
}

fn run(argv: &[String]) -> Result<String, String> {
    let out = Command::new(&argv[0])
        .args(&argv[1..])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                format!("{} is not installed. Install: {}", argv[0], install_hint())
            } else {
                format!("{}: {e}", argv[0])
            }
        })?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let out_s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let msg = if !err.is_empty() { err } else { out_s };
        Err(if msg.is_empty() {
            format!("{} exited with {}", argv[0], out.status)
        } else {
            format!("{}: {}", argv[0], msg)
        })
    }
}

// ---------------------------------------------------------------- pdf info

#[derive(Serialize, Clone, Debug, Default)]
pub struct PdfInfo {
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
    pub pages: u32,
    pub title: String,
    pub author: String,
    pub creator: String,
    pub producer: String,
    pub page_size: String,
    pub pdf_version: String,
    pub encrypted: String,
}

/// Parse `pdfinfo` output (key: value lines). Pure, unit-tested.
pub fn parse_pdfinfo(text: &str) -> PdfInfo {
    let mut info = PdfInfo::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else { continue };
        let value = value.trim().to_string();
        match key.trim() {
            "Title" => info.title = value,
            "Author" => info.author = value,
            "Creator" => info.creator = value,
            "Producer" => info.producer = value,
            "Pages" => info.pages = value.parse().unwrap_or(0),
            "Page size" => info.page_size = value,
            "PDF version" => info.pdf_version = value,
            "Encrypted" => info.encrypted = value,
            _ => {}
        }
    }
    info
}

pub fn pdf_info(path: &str) -> Result<PdfInfo, String> {
    need_tool("pdfinfo")?;
    let p = Path::new(path);
    if !p.is_file() {
        return Err(format!("File not found: {path}"));
    }
    let text = run(&["pdfinfo".into(), path.into()])?;
    let mut info = parse_pdfinfo(&text);
    if info.pages == 0 {
        return Err(format!("Could not read page count (damaged or encrypted PDF?): {path}"));
    }
    info.path = path.to_string();
    info.name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    info.size_bytes = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    Ok(info)
}

// ---------------------------------------------------------------- ranges

/// Parse a page range like "1-3, 5, 8-" / "all" / "" (= all) into a
/// page list (1-based, given order kept, duplicates removed).
pub fn parse_page_range(spec: &str, total: u32) -> Result<Vec<u32>, String> {
    if total == 0 {
        return Err("The PDF has no pages.".into());
    }
    let s = spec.trim().to_lowercase();
    if s.is_empty() || s == "all" || s == "*" {
        return Ok((1..=total).collect());
    }
    let mut pages: Vec<u32> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    for part in s.split(',') {
        let part = part.trim();
        if part.is_empty() {
            return Err(format!("Empty item in page range \"{spec}\" (example: 1-3,5,8-)"));
        }
        let (lo, hi) = if let Some((a, b)) = part.split_once('-') {
            let a = a.trim();
            let b = b.trim();
            let lo: u32 = if a.is_empty() {
                1
            } else {
                a.parse().map_err(|_| format!("Bad page number \"{a}\" in \"{spec}\""))?
            };
            let hi: u32 = if b.is_empty() {
                total
            } else {
                b.parse().map_err(|_| format!("Bad page number \"{b}\" in \"{spec}\""))?
            };
            (lo, hi)
        } else {
            let n: u32 = part.parse().map_err(|_| format!("Bad page number \"{part}\" in \"{spec}\""))?;
            (n, n)
        };
        if lo == 0 || hi == 0 {
            return Err("Page numbers start at 1.".into());
        }
        if lo > hi {
            return Err(format!("Range {lo}-{hi} is backwards. Write it as {hi}-{lo}."));
        }
        if hi > total {
            return Err(format!("Page {hi} does not exist: this PDF has {total} page(s)."));
        }
        for p in lo..=hi {
            if seen.insert(p) {
                pages.push(p);
            }
        }
    }
    if pages.is_empty() {
        return Err("No pages selected.".into());
    }
    Ok(pages)
}

/// Group pages into contiguous runs: [1,2,3,5,8,9] -> [(1,3),(5,5),(8,9)].
/// Used so pdfseparate can take -f/-l per run.
pub fn contiguous_runs(pages: &[u32]) -> Vec<(u32, u32)> {
    let mut runs = Vec::new();
    for &p in pages {
        match runs.last_mut() {
            Some((_, hi)) if *hi + 1 == p => *hi = p,
            _ => runs.push((p, p)),
        }
    }
    runs
}

/// Split plan: each entry becomes one output file.
/// mode "each" = one file per page, "every" = chunks of N pages,
/// "ranges" = one file per comma item in `spec` (e.g. "1-3,4-6,7-").
pub fn split_plan(mode: &str, spec: &str, every: u32, total: u32) -> Result<Vec<Vec<u32>>, String> {
    if total == 0 {
        return Err("The PDF has no pages.".into());
    }
    match mode {
        "each" => Ok((1..=total).map(|p| vec![p]).collect()),
        "every" => {
            if every == 0 {
                return Err("Pages per file must be at least 1.".into());
            }
            let mut plan = Vec::new();
            let mut start = 1;
            while start <= total {
                let end = (start + every - 1).min(total);
                plan.push((start..=end).collect());
                start = end + 1;
            }
            Ok(plan)
        }
        "ranges" => {
            if spec.trim().is_empty() {
                return Err("Write the ranges to split into, e.g. 1-3,4-6,7-".into());
            }
            let mut plan = Vec::new();
            for part in spec.split(',') {
                plan.push(parse_page_range(part.trim(), total)?);
            }
            Ok(plan)
        }
        _ => Err(format!("Unknown split mode: {mode}")),
    }
}

pub fn page_label(pages: &[u32]) -> String {
    match (pages.first(), pages.last()) {
        (Some(a), Some(b)) if a == b => format!("p{a}"),
        (Some(a), Some(b)) => format!("p{a}-{b}"),
        _ => "p".into(),
    }
}

// ---------------------------------------------------------------- safety

fn same_path(a: &Path, b: &Path) -> bool {
    let ca = std::fs::canonicalize(a).unwrap_or_else(|_| a.to_path_buf());
    let cb = std::fs::canonicalize(b).unwrap_or_else(|_| b.to_path_buf());
    ca == cb
}

/// Refuse outputs that would overwrite an input, and existing outputs
/// unless the user confirmed overwrite after preview.
pub fn check_output(inputs: &[String], output: &str, overwrite: bool) -> Result<(), String> {
    if output.trim().is_empty() {
        return Err("Choose an output file first.".into());
    }
    let out = Path::new(output);
    for input in inputs {
        if same_path(Path::new(input), out) {
            return Err(format!(
                "Output would overwrite the original file ({input}). Originals are never overwritten — pick a different name."
            ));
        }
    }
    if out.exists() && !overwrite {
        return Err(format!(
            "Output already exists: {output}\nPreview it and tick \"overwrite\" only if replacing it is intended."
        ));
    }
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            return Err(format!("Output folder does not exist: {}", parent.display()));
        }
    }
    Ok(())
}

/// Write via a temp file next to the target, then rename, so a failed
/// job never leaves a half-written output (or destroys the old one).
fn temp_sibling(output: &Path) -> PathBuf {
    let name = output.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "out".into());
    output.with_file_name(format!(".{name}.omapdf-tmp-{}", std::process::id()))
}

fn finish_temp(tmp: &Path, output: &Path) -> Result<(), String> {
    if !tmp.is_file() || std::fs::metadata(tmp).map(|m| m.len()).unwrap_or(0) == 0 {
        let _ = std::fs::remove_file(tmp);
        return Err("The tool produced no output file.".into());
    }
    std::fs::rename(tmp, output).map_err(|e| format!("Could not move result into place: {e}"))
}

// ---------------------------------------------------------------- jobs

#[derive(Serialize, Clone, Debug)]
pub struct JobResult {
    pub outputs: Vec<String>,
    pub message: String,
}

pub type Progress<'a> = &'a mut dyn FnMut(u32, u32, &str);

fn extract_pages_to(input: &str, pages: &[u32], output: &Path, progress: Progress, base: u32, total_steps: u32) -> Result<(), String> {
    need_tool("pdfseparate")?;
    let tmp_dir = std::env::temp_dir().join(format!("omapdf-{}-{}", std::process::id(), pages.len()));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;
    let result = (|| -> Result<(), String> {
        let mut parts: Vec<String> = Vec::new();
        let mut done = base;
        for &page in pages {
            // pdfseparate needs a %d pattern; without it, it writes
            // empty files for pages after the first (verified).
            let pattern = tmp_dir.join("page-%06d.pdf");
            let part = tmp_dir.join(format!("page-{page:06}.pdf"));
            run(&[
                "pdfseparate".into(),
                "-f".into(), page.to_string(),
                "-l".into(), page.to_string(),
                input.into(),
                pattern.display().to_string(),
            ])?;
            if !part.is_file() || std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0) == 0 {
                return Err(format!("pdfseparate produced no file for page {page}"));
            }
            parts.push(part.display().to_string());
            done += 1;
            progress(done, total_steps, &format!("page {page}"));
        }
        if parts.len() == 1 {
            std::fs::copy(&parts[0], output).map_err(|e| e.to_string())?;
        } else {
            need_tool("pdfunite")?;
            let mut argv: Vec<String> = vec!["pdfunite".into()];
            argv.extend(parts.iter().cloned());
            argv.push(output.display().to_string());
            run(&argv)?;
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&tmp_dir);
    result
}

pub fn job_merge(inputs: &[String], output: &str, overwrite: bool, progress: Progress) -> Result<JobResult, String> {
    if inputs.len() < 2 {
        return Err("Add at least 2 PDF files to merge.".into());
    }
    for input in inputs {
        if !Path::new(input).is_file() {
            return Err(format!("File not found: {input}"));
        }
    }
    check_output(inputs, output, overwrite)?;
    need_tool("pdfunite")?;
    let total = inputs.len() as u32 + 1;
    for (i, input) in inputs.iter().enumerate() {
        progress(i as u32, total, &format!("checking {}", Path::new(input).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()));
        pdf_info(input)?; // fail early with a clear reason, before writing anything
    }
    let out = Path::new(output);
    let tmp = temp_sibling(out);
    let mut argv: Vec<String> = vec!["pdfunite".into()];
    argv.extend(inputs.iter().cloned());
    argv.push(tmp.display().to_string());
    let r = run(&argv).and_then(|_| finish_temp(&tmp, out));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r?;
    progress(total, total, "done");
    let info = pdf_info(output).ok();
    Ok(JobResult {
        outputs: vec![output.to_string()],
        message: match info {
            Some(i) => format!("Merged {} files into {} page(s).", inputs.len(), i.pages),
            None => format!("Merged {} files.", inputs.len()),
        },
    })
}

pub fn job_split(input: &str, out_dir: &str, mode: &str, spec: &str, every: u32, overwrite: bool, progress: Progress) -> Result<JobResult, String> {
    let info = pdf_info(input)?;
    let plan = split_plan(mode, spec, every, info.pages)?;
    if out_dir.trim().is_empty() || !Path::new(out_dir).is_dir() {
        return Err(format!("Choose an existing output folder (got: {out_dir})"));
    }
    let stem = Path::new(input).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "document".into());
    let outputs: Vec<String> = plan
        .iter()
        .map(|pages| Path::new(out_dir).join(format!("{stem}-{}.pdf", page_label(pages))).display().to_string())
        .collect();
    for output in &outputs {
        check_output(&[input.to_string()], output, overwrite)?;
    }
    let total_steps: u32 = plan.iter().map(|p| p.len() as u32).sum::<u32>().max(1);
    let mut done = 0u32;
    for (pages, output) in plan.iter().zip(outputs.iter()) {
        let out = Path::new(output);
        let tmp = temp_sibling(out);
        let r = extract_pages_to(input, pages, &tmp, progress, done, total_steps)
            .and_then(|_| finish_temp(&tmp, out));
        if r.is_err() {
            let _ = std::fs::remove_file(&tmp);
            return Err(format!("Split failed at {}: {}", page_label(pages), r.unwrap_err()));
        }
        done += pages.len() as u32;
        progress(done, total_steps, output);
    }
    Ok(JobResult {
        message: format!("Split into {} file(s) in {out_dir}.", outputs.len()),
        outputs,
    })
}

pub fn job_extract(input: &str, spec: &str, output: &str, overwrite: bool, progress: Progress) -> Result<JobResult, String> {
    let info = pdf_info(input)?;
    let pages = parse_page_range(spec, info.pages)?;
    check_output(&[input.to_string()], output, overwrite)?;
    let out = Path::new(output);
    let tmp = temp_sibling(out);
    let total = pages.len() as u32;
    let r = extract_pages_to(input, &pages, &tmp, progress, 0, total)
        .and_then(|_| finish_temp(&tmp, out));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r?;
    progress(total, total, "done");
    Ok(JobResult {
        outputs: vec![output.to_string()],
        message: format!("Extracted {} page(s) ({}).", pages.len(), page_label(&pages)),
    })
}

pub fn job_rotate(input: &str, spec: &str, degrees: i32, output: &str, overwrite: bool, progress: Progress) -> Result<JobResult, String> {
    if ![90, 180, 270, -90].contains(&degrees) {
        return Err("Rotation must be 90, 180 or 270 degrees.".into());
    }
    let info = pdf_info(input)?;
    let pages = parse_page_range(spec, info.pages)?;
    check_output(&[input.to_string()], output, overwrite)?;
    need_tool("qpdf")?;
    // qpdf page range: contiguous runs joined with commas.
    let range = contiguous_runs(&pages)
        .iter()
        .map(|(a, b)| if a == b { a.to_string() } else { format!("{a}-{b}") })
        .collect::<Vec<_>>()
        .join(",");
    let sign = if degrees >= 0 { "+" } else { "" };
    progress(0, 2, "rotating");
    let out = Path::new(output);
    let tmp = temp_sibling(out);
    let r = run(&[
        "qpdf".into(),
        format!("--rotate={sign}{degrees}:{range}"),
        input.into(),
        tmp.display().to_string(),
    ])
    .and_then(|_| finish_temp(&tmp, out));
    if r.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    r?;
    progress(2, 2, "done");
    Ok(JobResult {
        outputs: vec![output.to_string()],
        message: format!("Rotated {} page(s) by {degrees}°.", pages.len()),
    })
}

pub fn job_text(input: &str, spec: &str, output: &str, overwrite: bool, progress: Progress) -> Result<JobResult, String> {
    let info = pdf_info(input)?;
    let pages = parse_page_range(spec, info.pages)?;
    check_output(&[input.to_string()], output, overwrite)?;
    need_tool("pdftotext")?;
    let out = Path::new(output);
    let tmp = temp_sibling(out);
    progress(0, 2, "extracting text");
    // pdftotext takes one contiguous -f/-l window; for scattered pages,
    // extract per run and join, so the selection is honoured exactly.
    let result = (|| -> Result<String, String> {
        let mut all = String::new();
        for (a, b) in contiguous_runs(&pages) {
            let part = temp_sibling(out).with_extension(format!("part{a}.txt"));
            run(&[
                "pdftotext".into(),
                "-layout".into(),
                "-f".into(), a.to_string(),
                "-l".into(), b.to_string(),
                input.into(),
                part.display().to_string(),
            ])?;
            let text = std::fs::read_to_string(&part).unwrap_or_default();
            let _ = std::fs::remove_file(&part);
            if !all.is_empty() && !all.ends_with('\n') {
                all.push('\n');
            }
            all.push_str(&text);
        }
        Ok(all)
    })();
    let text = match result {
        Ok(t) => t,
        Err(e) => return Err(e),
    };
    if text.trim().is_empty() {
        return Err("No text found on the selected page(s). Scanned/image PDFs have no text layer (OCR is not included in v1).".into());
    }
    std::fs::write(&tmp, &text).map_err(|e| e.to_string())?;
    finish_temp(&tmp, out)?;
    progress(2, 2, "done");
    Ok(JobResult {
        outputs: vec![output.to_string()],
        message: format!("Saved text from {} page(s), {} characters.", pages.len(), text.chars().count()),
    })
}

/// Preview data for one output path (exists / size), shown before Run.
#[derive(Serialize, Clone, Debug)]
pub struct OutputPreview {
    pub path: String,
    pub exists: bool,
    pub size_bytes: u64,
    pub is_input: bool,
}

pub fn preview_outputs(inputs: &[String], outputs: &[String]) -> Vec<OutputPreview> {
    outputs
        .iter()
        .map(|o| {
            let p = Path::new(o);
            OutputPreview {
                path: o.clone(),
                exists: p.exists(),
                size_bytes: std::fs::metadata(p).map(|m| m.len()).unwrap_or(0),
                is_input: inputs.iter().any(|i| same_path(Path::new(i), p)),
            }
        })
        .collect()
}

/// Planned split output paths, for preview before anything runs.
pub fn split_output_paths(input: &str, out_dir: &str, mode: &str, spec: &str, every: u32) -> Result<Vec<String>, String> {
    let info = pdf_info(input)?;
    let plan = split_plan(mode, spec, every, info.pages)?;
    let stem = Path::new(input).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "document".into());
    Ok(plan
        .iter()
        .map(|pages| Path::new(out_dir).join(format!("{stem}-{}.pdf", page_label(pages))).display().to_string())
        .collect())
}
