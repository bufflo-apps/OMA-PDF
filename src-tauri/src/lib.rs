use omapdf_core::{
    data_dir, install_hint, job_extract, job_merge, job_rotate, job_split, job_text, load_store,
    pdf_info, preview_outputs, save_store, split_output_paths, tool_status, JobResult, OutputPreview,
    PdfInfo, Settings, Store, ToolStatus,
};
use serde::Serialize;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tauri::Emitter;

struct AppState {
    store: Mutex<Store>,
    dir: PathBuf,
    /// PDF files passed on the command line (file manager "Open With").
    /// They are only listed; nothing runs until a button is pressed.
    initial_paths: Vec<String>,
}

#[derive(Serialize, Clone)]
struct StateView {
    settings: Settings,
    data_path: String,
    initial_paths: Vec<String>,
    tools: Vec<ToolStatus>,
    install_hint: String,
}

#[derive(Serialize, Clone)]
struct ProgressEvent {
    done: u32,
    total: u32,
    label: String,
}

fn which(bin: &str) -> bool {
    omapdf_core::which(bin)
}

fn is_arch() -> bool {
    omapdf_core::is_arch()
}

fn run_cmd(argv: &[String]) -> Result<String, String> {
    if argv.is_empty() {
        return Err("empty command".into());
    }
    match Command::new(&argv[0]).args(&argv[1..]).output() {
        Ok(out) if out.status.success() => Ok(String::from_utf8_lossy(&out.stdout).to_string()),
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() {
                format!("{} exited with {}", argv[0], out.status)
            } else {
                format!("{}: {}", argv[0], err)
            })
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            Err(format!("{} is not installed", argv[0]))
        }
        Err(e) => Err(format!("{}: {e}", argv[0])),
    }
}

fn view(state: &AppState) -> StateView {
    let store = state.store.lock().unwrap();
    StateView {
        settings: store.settings.clone(),
        data_path: state.dir.join("state.json").display().to_string(),
        initial_paths: state.initial_paths.clone(),
        tools: tool_status(),
        install_hint: install_hint(),
    }
}

#[tauri::command]
fn get_state(state: tauri::State<'_, Arc<AppState>>) -> StateView {
    view(&state)
}

#[tauri::command]
fn save_settings(
    state: tauri::State<'_, Arc<AppState>>,
    mut settings: Settings,
) -> Result<StateView, String> {
    settings.normalize();
    {
        let mut store = state.store.lock().unwrap();
        store.settings = settings;
        let _ = save_store(&state.dir, &store);
    }
    Ok(view(&state))
}

#[tauri::command]
async fn pdf_info_cmd(path: String) -> Result<PdfInfo, String> {
    tauri::async_runtime::spawn_blocking(move || pdf_info(&path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn preview_outputs_cmd(inputs: Vec<String>, outputs: Vec<String>) -> Vec<OutputPreview> {
    preview_outputs(&inputs, &outputs)
}

#[tauri::command]
async fn split_preview_cmd(
    input: String,
    out_dir: String,
    mode: String,
    spec: String,
    every: u32,
) -> Result<Vec<OutputPreview>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let outputs = split_output_paths(&input, &out_dir, &mode, &spec, every)?;
        Ok(preview_outputs(&[input], &outputs))
    })
    .await
    .map_err(|e| e.to_string())?
}

fn progress_emitter(app: tauri::AppHandle) -> impl FnMut(u32, u32, &str) {
    move |done, total, label| {
        let _ = app.emit(
            "job-progress",
            ProgressEvent { done, total, label: label.to_string() },
        );
    }
}

#[tauri::command]
async fn job_merge_cmd(
    app: tauri::AppHandle,
    inputs: Vec<String>,
    output: String,
    overwrite: bool,
) -> Result<JobResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut emit = progress_emitter(app);
        job_merge(&inputs, &output, overwrite, &mut emit)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn job_split_cmd(
    app: tauri::AppHandle,
    input: String,
    out_dir: String,
    mode: String,
    spec: String,
    every: u32,
    overwrite: bool,
) -> Result<JobResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut emit = progress_emitter(app);
        job_split(&input, &out_dir, &mode, &spec, every, overwrite, &mut emit)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn job_extract_cmd(
    app: tauri::AppHandle,
    input: String,
    spec: String,
    output: String,
    overwrite: bool,
) -> Result<JobResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut emit = progress_emitter(app);
        job_extract(&input, &spec, &output, overwrite, &mut emit)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn job_rotate_cmd(
    app: tauri::AppHandle,
    input: String,
    spec: String,
    degrees: i32,
    output: String,
    overwrite: bool,
) -> Result<JobResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut emit = progress_emitter(app);
        job_rotate(&input, &spec, degrees, &output, overwrite, &mut emit)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn job_text_cmd(
    app: tauri::AppHandle,
    input: String,
    spec: String,
    output: String,
    overwrite: bool,
) -> Result<JobResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut emit = progress_emitter(app);
        job_text(&input, &spec, &output, overwrite, &mut emit)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn picker_start(current: &str) -> String {
    if PathBuf::from(current).is_dir() {
        current.to_string()
    } else {
        std::env::var("HOME").unwrap_or_else(|_| ".".into())
    }
}

fn picker_missing_error() -> String {
    format!(
        "No file picker found (kdialog/zenity). Install one: {}",
        if is_arch() { "sudo pacman -S kdialog" } else { "sudo apt install kdialog" }
    )
}

/// Multi-file PDF open picker via kdialog (KDE) or zenity.
/// Empty = user cancelled.
#[tauri::command]
async fn pick_files_cmd(current: String) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let start = picker_start(&current);
        if which("kdialog") {
            return match run_cmd(&[
                "kdialog".into(),
                "--getopenfilename".into(),
                start,
                "*.pdf|PDF files".into(),
                "--multiple".into(),
                "--separate-output".into(),
            ]) {
                Ok(out) => Ok(out
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect()),
                Err(_) => Ok(Vec::new()),
            };
        }
        if which("zenity") {
            return match run_cmd(&[
                "zenity".into(),
                "--file-selection".into(),
                "--multiple".into(),
                "--separator=\n".into(),
                "--file-filter=PDF files | *.pdf".into(),
                format!("--filename={start}/"),
            ]) {
                Ok(out) => Ok(out
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect()),
                Err(_) => Ok(Vec::new()),
            };
        }
        Err(picker_missing_error())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Save-as picker. None = user cancelled.
#[tauri::command]
async fn pick_save_cmd(current: String, suggested_name: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let start_dir = picker_start(&current);
        let start = PathBuf::from(&start_dir)
            .join(&suggested_name)
            .display()
            .to_string();
        if which("kdialog") {
            return match run_cmd(&[
                "kdialog".into(),
                "--getsavefilename".into(),
                start,
                "*|All files".into(),
            ]) {
                Ok(out) => {
                    let p = out.trim().to_string();
                    Ok(if p.is_empty() { None } else { Some(p) })
                }
                Err(_) => Ok(None),
            };
        }
        if which("zenity") {
            return match run_cmd(&[
                "zenity".into(),
                "--file-selection".into(),
                "--save".into(),
                "--confirm-overwrite".into(),
                format!("--filename={start}"),
            ]) {
                Ok(out) => {
                    let p = out.trim().to_string();
                    Ok(if p.is_empty() { None } else { Some(p) })
                }
                Err(_) => Ok(None),
            };
        }
        Err(picker_missing_error())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Folder picker (split output folder). None = user cancelled.
#[tauri::command]
async fn pick_folder_cmd(current: String) -> Result<Option<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let start = picker_start(&current);
        if which("kdialog") {
            return match run_cmd(&["kdialog".into(), "--getexistingdirectory".into(), start]) {
                Ok(out) => {
                    let p = out.trim().to_string();
                    Ok(if p.is_empty() { None } else { Some(p) })
                }
                Err(_) => Ok(None),
            };
        }
        if which("zenity") {
            return match run_cmd(&[
                "zenity".into(),
                "--file-selection".into(),
                "--directory".into(),
                format!("--filename={start}/"),
            ]) {
                Ok(out) => {
                    let p = out.trim().to_string();
                    Ok(if p.is_empty() { None } else { Some(p) })
                }
                Err(_) => Ok(None),
            };
        }
        Err(picker_missing_error())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Open a folder in the file manager (only from an explicit button).
#[tauri::command]
fn open_folder_cmd(path: String) -> Result<(), String> {
    let p = PathBuf::from(&path);
    let dir = if p.is_dir() {
        p
    } else {
        p.parent().map(|d| d.to_path_buf()).unwrap_or(p)
    };
    Command::new("xdg-open")
        .arg(&dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("xdg-open: {e}"))
}

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

pub fn run() {
    let dir = data_dir();
    let store = load_store(&dir);
    let initial_paths: Vec<String> = std::env::args()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .filter(|a| PathBuf::from(a).is_file())
        .collect();
    let state = Arc::new(AppState { store: Mutex::new(store), dir, initial_paths });
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_state,
            save_settings,
            pdf_info_cmd,
            preview_outputs_cmd,
            split_preview_cmd,
            job_merge_cmd,
            job_split_cmd,
            job_extract_cmd,
            job_rotate_cmd,
            job_text_cmd,
            pick_files_cmd,
            pick_save_cmd,
            pick_folder_cmd,
            open_folder_cmd,
            quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running OMA-PDF");
}
