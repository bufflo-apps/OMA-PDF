"use strict";
/* OMA-PDF v1 — merge / split / extract / rotate / info / text.
   Nothing runs automatically: Preview first, then Run.
   Originals are never overwritten; existing outputs need preview + tick. */

const THEMES = [
  ["caramel", "Cafe Caramel"], ["black", "Black"], ["dark-green", "Dark Green"],
  ["navy", "Navy"], ["dark-gray", "Dark Gray"], ["light-gray", "Light Gray"],
  ["slate", "Slate Blue"], ["beige-pink", "Beige Pink"], ["lavender", "Lavender"],
  ["clean-white", "Clean White"],
];

const I18N = {
  en: {
    menuFile: "File", menuTools: "Tools", menuHelp: "Help",
    addPdfs: "Add PDF files…", clearList: "Clear list", quit: "Quit",
    checkTools: "Check PDF tools…", about: "About OMA-PDF",
    theme: "Theme", language: "Language",
    pdfFiles: "PDF files", add: "＋ Add", clear: "Clear",
    dropHint: "Drop PDF files here, or press Add. Nothing runs until you press Run.",
    tabMerge: "Merge", tabSplit: "Split", tabExtract: "Extract pages",
    tabRotate: "Rotate", tabInfo: "Info", tabText: "Text",
    mergeDesc: "Combine the files on the left, top to bottom, into one PDF. Use ↑ ↓ to change the order.",
    splitDesc: "Split the selected file (clicked on the left) into several PDFs.",
    extractDesc: "Save only the chosen pages of the selected file as a new PDF.",
    rotateDesc: "Rotate pages of the selected file and save as a new PDF (original stays untouched). Needs qpdf.",
    infoDesc: "Page count and document information of the selected file.",
    textDesc: "Extract the text layer of the selected file into a .txt file. Scanned PDFs have no text layer (no OCR in v1).",
    outputFile: "Output file", outputFolder: "Output folder", browse: "Browse…",
    splitMode: "Split mode", splitEach: "One file per page", splitEvery: "Every",
    pagesUnit: "pages", splitRanges: "Ranges",
    pages: "Pages", pagesHint: "Examples: 1-3,5,8-  ·  empty = all pages",
    angle: "Angle", showInfo: "Show info",
    preview: "Preview", run: "Run",
    overwriteOk: "Overwrite existing output (confirmed in preview)",
    pagesWord: "pages", selected: "selected", noFiles: "No files yet.",
    needTwo: "Add at least 2 PDF files to merge.",
    needSelect: "Add a PDF file and click it on the left first.",
    needOutput: "Choose an output file first (Browse…).",
    needFolder: "Choose an output folder first (Browse…).",
    previewTitle: "Preview — nothing has run yet",
    willCreate: "Will create:", existsWarn: "already exists — tick overwrite below only if replacing it is intended",
    isInputWarn: "is an original file — originals are never overwritten, pick another name",
    inputLine: "Input:", orderLine: "Merge order:",
    running: "Running…", done: "Done", failed: "Failed",
    openFolder: "Open output folder",
    toolsTitle: "PDF tools on this computer",
    toolsMissing: "Missing tools. Install them with:",
    toolsOk: "All PDF tools are installed.",
    aboutBody: "OMA-PDF v0.2.0 (omapdf-v2)\nMerge, split, extract pages, rotate, info and text extraction for PDFs.\nUses poppler (pdfunite/pdfseparate/pdfinfo/pdftotext) and qpdf (rotate).\nOriginals are never overwritten. Nothing runs until you press Run.",
    reading: "reading…", totalPages: "total",
  },
  ko: {
    menuFile: "파일", menuTools: "도구", menuHelp: "도움말",
    addPdfs: "PDF 파일 추가…", clearList: "목록 비우기", quit: "종료",
    checkTools: "PDF 도구 확인…", about: "OMA-PDF 정보",
    theme: "테마", language: "언어",
    pdfFiles: "PDF 파일", add: "＋ 추가", clear: "비우기",
    dropHint: "PDF 파일을 여기에 끌어다 놓거나 추가를 누르세요. 실행을 누르기 전에는 아무것도 실행되지 않습니다.",
    tabMerge: "합치기", tabSplit: "나누기", tabExtract: "페이지 추출",
    tabRotate: "회전", tabInfo: "정보", tabText: "텍스트",
    mergeDesc: "왼쪽 파일들을 위에서 아래 순서로 하나의 PDF로 합칩니다. ↑ ↓로 순서를 바꾸세요.",
    splitDesc: "선택한 파일(왼쪽에서 클릭)을 여러 PDF로 나눕니다.",
    extractDesc: "선택한 파일에서 고른 페이지만 새 PDF로 저장합니다.",
    rotateDesc: "선택한 파일의 페이지를 회전해 새 PDF로 저장합니다(원본은 그대로). qpdf가 필요합니다.",
    infoDesc: "선택한 파일의 페이지 수와 문서 정보를 봅니다.",
    textDesc: "선택한 파일의 텍스트를 .txt 파일로 추출합니다. 스캔 PDF는 텍스트가 없습니다(v1은 OCR 없음).",
    outputFile: "출력 파일", outputFolder: "출력 폴더", browse: "찾아보기…",
    splitMode: "나누기 방식", splitEach: "페이지마다 1개 파일", splitEvery: "매",
    pagesUnit: "페이지마다", splitRanges: "범위",
    pages: "페이지", pagesHint: "예: 1-3,5,8-  ·  비우면 전체 페이지",
    angle: "각도", showInfo: "정보 보기",
    preview: "미리보기", run: "실행",
    overwriteOk: "기존 출력 덮어쓰기 (미리보기에서 확인함)",
    pagesWord: "페이지", selected: "선택됨", noFiles: "아직 파일이 없습니다.",
    needTwo: "합치려면 PDF 파일을 2개 이상 추가하세요.",
    needSelect: "PDF 파일을 추가하고 왼쪽에서 먼저 클릭하세요.",
    needOutput: "출력 파일을 먼저 고르세요 (찾아보기…).",
    needFolder: "출력 폴더를 먼저 고르세요 (찾아보기…).",
    previewTitle: "미리보기 — 아직 아무것도 실행되지 않았습니다",
    willCreate: "만들 파일:", existsWarn: "이미 있습니다 — 교체가 맞을 때만 아래 덮어쓰기를 체크하세요",
    isInputWarn: "원본 파일입니다 — 원본은 덮어쓰지 않으니 다른 이름을 고르세요",
    inputLine: "입력:", orderLine: "합치는 순서:",
    running: "실행 중…", done: "완료", failed: "실패",
    openFolder: "출력 폴더 열기",
    toolsTitle: "이 컴퓨터의 PDF 도구",
    toolsMissing: "없는 도구가 있습니다. 아래 명령으로 설치하세요:",
    toolsOk: "PDF 도구가 모두 설치돼 있습니다.",
    aboutBody: "OMA-PDF v0.2.0 (omapdf-v2)\nPDF 합치기·나누기·페이지 추출·회전·정보·텍스트 추출.\npoppler(pdfunite/pdfseparate/pdfinfo/pdftotext)와 qpdf(회전)를 사용합니다.\n원본은 덮어쓰지 않습니다. 실행을 누르기 전에는 아무것도 실행되지 않습니다.",
    reading: "읽는 중…", totalPages: "합계",
  },
};

const $ = (s) => document.querySelector(s);
const $$ = (s) => [...document.querySelectorAll(s)];
const tauri = window.__TAURI__ || null;
const invoke = tauri ? tauri.core.invoke : null;

let lang = "en";
let settings = { theme: "caramel", language: "en", last_dir: "" };
let tools = [];
let installHint = "sudo apt install -y qpdf poppler-utils";
let files = []; // {path,name,pages,size,error}
let selected = -1;
let tab = "merge";
let previewed = null; // snapshot string of the previewed plan
let busy = false;

const t = (k) => (I18N[lang] && I18N[lang][k]) || I18N.en[k] || k;
const fmtSize = (n) => n < 1024 ? n + " B" : n < 1048576 ? (n / 1024).toFixed(1) + " KB" : (n / 1048576).toFixed(1) + " MB";
const baseName = (p) => p.split("/").pop() || p;
const dirName = (p) => { const i = p.lastIndexOf("/"); return i > 0 ? p.slice(0, i) : "/"; };

function applyI18n() {
  document.documentElement.lang = lang;
  $$("[data-i18n]").forEach((el) => { el.textContent = t(el.dataset.i18n); });
  renderList();
}

async function saveSettings() {
  settings.language = lang;
  if (invoke) {
    try { await invoke("save_settings", { settings }); } catch (e) { /* keep UI */ }
  } else {
    try { localStorage.setItem("omapdf-settings", JSON.stringify(settings)); } catch (e) {}
  }
}

function setTheme(name) {
  if (!THEMES.some(([v]) => v === name)) name = "caramel";
  settings.theme = name;
  document.documentElement.dataset.theme = name;
  $("#themeSel").value = name;
}

function modal(title, body) {
  $("#modalTitle").textContent = title;
  $("#modalBody").textContent = body;
  $("#modal").classList.remove("hidden");
}
$("#modalClose").onclick = () => $("#modal").classList.add("hidden");
$("#modal").addEventListener("click", (e) => { if (e.target.id === "modal") $("#modal").classList.add("hidden"); });

function showResult(ok, text, outputs) {
  const box = $("#resultBox");
  box.className = ok ? "ok" : "fail";
  box.textContent = (ok ? "✓ " + t("done") + " — " : "✕ " + t("failed") + " — ") + text;
  if (ok && outputs && outputs.length) {
    box.textContent += "\n" + outputs.join("\n");
    const btn = document.createElement("button");
    btn.textContent = t("openFolder");
    btn.onclick = () => invoke && invoke("open_folder_cmd", { path: outputs[0] }).catch((e) => modal(t("failed"), String(e)));
    box.appendChild(document.createElement("br"));
    box.appendChild(btn);
  }
  box.classList.remove("hidden");
}

function invalidatePreview() {
  previewed = null;
  $("#runBtn").disabled = true;
  $("#previewBox").classList.add("hidden");
  $("#overwriteWrap").classList.add("hidden");
  $("#overwriteChk").checked = false;
}

// ---------------------------------------------------------------- file list
function renderList() {
  const ol = $("#fileList");
  ol.innerHTML = "";
  files.forEach((f, i) => {
    const li = document.createElement("li");
    if (i === selected) li.className = "selected";
    const sub = f.error ? f.error
      : f.pages == null ? t("reading")
      : `${f.pages} ${t("pagesWord")} · ${fmtSize(f.size || 0)} · ${dirName(f.path)}`;
    li.innerHTML = `<span class="idx">${i + 1}</span>
      <span class="meta"><div class="name"></div><div class="sub${f.error ? " err" : ""}"></div></span>
      <button class="mini" data-move="-1" title="Up">↑</button>
      <button class="mini" data-move="1" title="Down">↓</button>
      <button class="mini" data-remove="1" title="Remove">✕</button>`;
    li.querySelector(".name").textContent = f.name;
    li.querySelector(".sub").textContent = sub;
    li.onclick = (e) => {
      const mv = e.target.dataset.move, rm = e.target.dataset.remove;
      if (rm) { files.splice(i, 1); if (selected >= files.length) selected = files.length - 1; }
      else if (mv) {
        const j = i + Number(mv);
        if (j < 0 || j >= files.length) return;
        [files[i], files[j]] = [files[j], files[i]];
        selected = j;
      } else selected = i;
      invalidatePreview(); renderList(); suggestOutputs();
    };
    ol.appendChild(li);
  });
  const total = files.reduce((a, f) => a + (f.pages || 0), 0);
  $("#listFoot").textContent = files.length
    ? `${files.length} PDF · ${t("totalPages")} ${total} ${t("pagesWord")}` +
      (selected >= 0 ? ` · ${t("selected")}: ${files[selected].name}` : "")
    : t("noFiles");
  $("#statusLine").textContent = files.length ? `${files.length} PDF` : "";
}

async function addFiles(paths) {
  for (const path of paths) {
    if (!/\.pdf$/i.test(path)) continue;
    if (files.some((f) => f.path === path)) continue;
    const entry = { path, name: baseName(path), pages: null, size: 0, error: "" };
    files.push(entry);
    if (selected < 0) selected = files.length - 1;
    renderList();
    if (invoke) {
      try {
        const info = await invoke("pdf_info_cmd", { path });
        entry.pages = info.pages; entry.size = info.size_bytes;
      } catch (e) { entry.error = String(e); }
      renderList();
    }
  }
  invalidatePreview(); suggestOutputs();
}

function suggestOutputs() {
  const sel = files[selected];
  if (!sel) return;
  const dir = dirName(sel.path);
  const stem = sel.name.replace(/\.pdf$/i, "");
  const setIfEmpty = (id, v) => { const el = $(id); if (!el.value) el.value = v; };
  setIfEmpty("#mergeOut", dir + "/merged.pdf");
  setIfEmpty("#splitDir", dir);
  setIfEmpty("#extractOut", `${dir}/${stem}-extracted.pdf`);
  setIfEmpty("#rotateOut", `${dir}/${stem}-rotated.pdf`);
  setIfEmpty("#textOut", `${dir}/${stem}.txt`);
}

// ---------------------------------------------------------------- plan
function currentPlan() {
  const sel = files[selected];
  if (tab === "merge") {
    if (files.length < 2) return { error: t("needTwo") };
    const output = $("#mergeOut").value.trim();
    if (!output) return { error: t("needOutput") };
    return { kind: "merge", inputs: files.map((f) => f.path), outputs: [output],
      lines: [t("orderLine"), ...files.map((f, i) => `  ${i + 1}. ${f.name} (${f.pages ?? "?"} ${t("pagesWord")})`)] };
  }
  if (!sel) return { error: t("needSelect") };
  if (tab === "split") {
    const mode = document.querySelector("input[name=splitMode]:checked").value;
    const outDir = $("#splitDir").value.trim();
    if (!outDir) return { error: t("needFolder") };
    return { kind: "split", inputs: [sel.path], input: sel.path, outDir, mode,
      spec: $("#splitRanges").value.trim(), every: Math.max(1, Number($("#splitEvery").value) || 1),
      lines: [`${t("inputLine")} ${sel.path} (${sel.pages ?? "?"} ${t("pagesWord")})`] };
  }
  if (tab === "extract") {
    const output = $("#extractOut").value.trim();
    if (!output) return { error: t("needOutput") };
    return { kind: "extract", inputs: [sel.path], input: sel.path, spec: $("#extractPages").value.trim(),
      outputs: [output], lines: [`${t("inputLine")} ${sel.path}`, `${t("pages")}: ${$("#extractPages").value.trim() || "all"}`] };
  }
  if (tab === "rotate") {
    const output = $("#rotateOut").value.trim();
    if (!output) return { error: t("needOutput") };
    const degrees = Number(document.querySelector("input[name=angle]:checked").value);
    return { kind: "rotate", inputs: [sel.path], input: sel.path, spec: $("#rotatePages").value.trim(),
      degrees, outputs: [output],
      lines: [`${t("inputLine")} ${sel.path}`, `${t("pages")}: ${$("#rotatePages").value.trim() || "all"} · ${degrees}°`] };
  }
  if (tab === "text") {
    const output = $("#textOut").value.trim();
    if (!output) return { error: t("needOutput") };
    return { kind: "text", inputs: [sel.path], input: sel.path, spec: $("#textPages").value.trim(),
      outputs: [output], lines: [`${t("inputLine")} ${sel.path}`, `${t("pages")}: ${$("#textPages").value.trim() || "all"}`] };
  }
  return { error: t("needSelect") };
}

async function doPreview() {
  const plan = currentPlan();
  const box = $("#previewBox");
  if (plan.error) { modal(t("preview"), plan.error); return; }
  let previews = [];
  try {
    if (plan.kind === "split") {
      previews = await invoke("split_preview_cmd",
        { input: plan.input, outDir: plan.outDir, mode: plan.mode, spec: plan.spec, every: plan.every });
    } else {
      previews = await invoke("preview_outputs_cmd", { inputs: plan.inputs, outputs: plan.outputs });
    }
  } catch (e) { modal(t("failed"), String(e)); return; }

  const anyExists = previews.some((p) => p.exists && !p.is_input);
  const anyInput = previews.some((p) => p.is_input);
  box.innerHTML = "";
  const head = document.createElement("strong");
  head.textContent = t("previewTitle");
  box.appendChild(head);
  const body = document.createElement("div");
  body.textContent = "\n" + plan.lines.join("\n") + "\n" + t("willCreate");
  box.appendChild(body);
  for (const p of previews) {
    const line = document.createElement("div");
    line.textContent = "  " + p.path + (p.exists ? ` (${fmtSize(p.size_bytes)})` : "");
    if (p.is_input) { line.className = "warn"; line.textContent += "  ⚠ " + t("isInputWarn"); }
    else if (p.exists) { line.className = "warn"; line.textContent += "  ⚠ " + t("existsWarn"); }
    box.appendChild(line);
  }
  box.classList.remove("hidden");
  $("#overwriteWrap").classList.toggle("hidden", !anyExists);
  $("#overwriteChk").checked = false;
  previewed = JSON.stringify(plan);
  $("#runBtn").disabled = anyInput;
  if (anyInput) previewed = null;
}

async function doRun() {
  if (busy) return;
  const plan = currentPlan();
  if (plan.error) { modal(t("run"), plan.error); return; }
  if (previewed !== JSON.stringify(plan)) { await doPreview(); return; }
  const overwrite = $("#overwriteChk").checked;
  busy = true;
  $("#runBtn").disabled = true;
  $("#resultBox").classList.add("hidden");
  const pbox = $("#progressBox");
  pbox.classList.remove("hidden");
  $("#progressTitle").textContent = t("running");
  $("#progressFill").style.width = "0%";
  $("#progressPct").textContent = "0%";
  $("#progressLabel").textContent = "";
  try {
    let result;
    if (plan.kind === "merge")
      result = await invoke("job_merge_cmd", { inputs: plan.inputs, output: plan.outputs[0], overwrite });
    else if (plan.kind === "split")
      result = await invoke("job_split_cmd", { input: plan.input, outDir: plan.outDir, mode: plan.mode, spec: plan.spec, every: plan.every, overwrite });
    else if (plan.kind === "extract")
      result = await invoke("job_extract_cmd", { input: plan.input, spec: plan.spec, output: plan.outputs[0], overwrite });
    else if (plan.kind === "rotate")
      result = await invoke("job_rotate_cmd", { input: plan.input, spec: plan.spec, degrees: plan.degrees, output: plan.outputs[0], overwrite });
    else
      result = await invoke("job_text_cmd", { input: plan.input, spec: plan.spec, output: plan.outputs[0], overwrite });
    $("#progressFill").style.width = "100%";
    $("#progressPct").textContent = "100%";
    $("#progressTitle").textContent = t("done");
    showResult(true, result.message, result.outputs);
    invalidatePreview();
  } catch (e) {
    $("#progressTitle").textContent = t("failed");
    showResult(false, String(e), []);
  } finally {
    busy = false;
    if (previewed) $("#runBtn").disabled = false;
  }
}

// ---------------------------------------------------------------- wiring
$$("#tabs .tab").forEach((b) => b.onclick = () => {
  tab = b.dataset.tab;
  $$("#tabs .tab").forEach((x) => x.classList.toggle("active", x === b));
  $$(".tabpage").forEach((p) => p.classList.toggle("hidden", p.dataset.page !== tab));
  $("#actionBar").classList.toggle("hidden", tab === "info");
  invalidatePreview();
});
$$("input").forEach((el) => el.addEventListener("input", invalidatePreview));
$("#previewBtn").onclick = doPreview;
$("#runBtn").onclick = doRun;

async function pickAdd() {
  if (!invoke) { modal(t("addPdfs"), "File picker needs the desktop app."); return; }
  try {
    const paths = await invoke("pick_files_cmd", { current: settings.last_dir || "" });
    if (paths.length) {
      settings.last_dir = dirName(paths[0]); saveSettings();
      await addFiles(paths);
    }
  } catch (e) { modal(t("failed"), String(e)); }
}
$("#addBtn").onclick = pickAdd;
const clearList = () => { files = []; selected = -1; invalidatePreview(); renderList(); };
$("#clearBtn").onclick = clearList;

$$("[data-browse]").forEach((b) => b.onclick = async () => {
  if (!invoke) return;
  try {
    const p = await invoke("pick_save_cmd",
      { current: settings.last_dir || "", suggestedName: b.dataset.name });
    if (p) { document.getElementById(b.dataset.browse).value = p; invalidatePreview(); }
  } catch (e) { modal(t("failed"), String(e)); }
});
$("#splitDirBtn").onclick = async () => {
  if (!invoke) return;
  try {
    const p = await invoke("pick_folder_cmd", { current: settings.last_dir || "" });
    if (p) { $("#splitDir").value = p; invalidatePreview(); }
  } catch (e) { modal(t("failed"), String(e)); }
};

$("#infoBtn").onclick = async () => {
  const sel = files[selected];
  if (!sel) { modal(t("tabInfo"), t("needSelect")); return; }
  try {
    const info = await invoke("pdf_info_cmd", { path: sel.path });
    const rows = [
      ["File", info.path], ["Pages", String(info.pages)], ["Size", fmtSize(info.size_bytes)],
      ["Title", info.title], ["Author", info.author], ["Creator", info.creator],
      ["Producer", info.producer], ["Page size", info.page_size],
      ["PDF version", info.pdf_version], ["Encrypted", info.encrypted],
    ].filter(([, v]) => v);
    $("#infoBox").innerHTML = "<table>" + rows.map(([k, v]) =>
      `<tr><td></td><td></td></tr>`).join("") + "</table>";
    $$("#infoBox tr").forEach((tr, i) => {
      tr.children[0].textContent = rows[i][0];
      tr.children[1].textContent = rows[i][1];
    });
  } catch (e) { modal(t("failed"), String(e)); }
};

// menus
$$(".menu").forEach((m) => {
  m.querySelector(".menu-btn").onclick = (e) => {
    e.stopPropagation();
    const was = m.classList.contains("open");
    $$(".menu").forEach((x) => x.classList.remove("open"));
    if (!was) m.classList.add("open");
  };
});
document.addEventListener("click", () => $$(".menu").forEach((x) => x.classList.remove("open")));
$$(".menu-pop button").forEach((b) => b.onclick = () => {
  const act = b.dataset.act;
  if (act === "add") pickAdd();
  else if (act === "clear") clearList();
  else if (act === "quit") invoke && invoke("quit_app");
  else if (act === "about") modal(t("about"), t("aboutBody"));
  else if (act === "checkTools") {
    const lines = tools.map((x) => `${x.found ? "✓" : "✕"} ${x.name} — ${x.purpose}`);
    const missing = tools.some((x) => !x.found);
    modal(t("toolsTitle"), lines.join("\n") + "\n\n" +
      (missing ? t("toolsMissing") + "\n" + installHint : t("toolsOk")));
  }
});

// theme / language
const themeSel = $("#themeSel");
THEMES.forEach(([v, label]) => {
  const o = document.createElement("option"); o.value = v; o.textContent = label;
  themeSel.appendChild(o);
});
themeSel.onchange = () => { setTheme(themeSel.value); saveSettings(); };
$("#langSel").onchange = (e) => { lang = e.target.value; applyI18n(); saveSettings(); };

// drag & drop (Tauri) + HTML5 fallback styling
if (tauri && tauri.event) {
  tauri.event.listen("tauri://drag-enter", () => document.body.classList.add("dragover"));
  tauri.event.listen("tauri://drag-leave", () => document.body.classList.remove("dragover"));
  tauri.event.listen("tauri://drag-drop", (e) => {
    document.body.classList.remove("dragover");
    const paths = (e.payload && e.payload.paths) || [];
    if (paths.length) addFiles(paths);
  });
  tauri.event.listen("job-progress", (e) => {
    const { done, total, label } = e.payload || {};
    if (!total) return;
    const pct = Math.min(100, Math.round((done / total) * 100));
    $("#progressFill").style.width = pct + "%";
    $("#progressPct").textContent = pct + "%";
    $("#progressLabel").textContent = label || "";
  });
}

// ---------------------------------------------------------------- init
(async function init() {
  if (invoke) {
    try {
      const state = await invoke("get_state");
      settings = state.settings;
      tools = state.tools || [];
      installHint = state.install_hint || installHint;
      lang = settings.language === "ko" ? "ko" : "en";
      $("#langSel").value = lang;
      setTheme(settings.theme);
      applyI18n();
      const missing = tools.filter((x) => !x.found);
      if (missing.length) {
        const banner = $("#toolBanner");
        banner.textContent = "⚠ " + t("toolsMissing") + " ";
        const code = document.createElement("code");
        code.textContent = installHint;
        banner.appendChild(code);
        banner.appendChild(document.createTextNode(
          "  (" + missing.map((x) => x.name).join(", ") + ")"));
        banner.classList.remove("hidden");
      }
      if (state.initial_paths && state.initial_paths.length) {
        await addFiles(state.initial_paths);
      }
      return;
    } catch (e) { /* fall through to defaults */ }
  }
  try {
    const saved = JSON.parse(localStorage.getItem("omapdf-settings") || "null");
    if (saved) { settings = saved; lang = saved.language === "ko" ? "ko" : "en"; }
  } catch (e) {}
  $("#langSel").value = lang;
  setTheme(settings.theme);
  applyI18n();
})();
