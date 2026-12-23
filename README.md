# OMA-PDF

Merge, split, extract pages, rotate, view info and extract text from PDF
files — the everyday core of a PDF toolbox, nothing more. Part of
OneMoreApp (OMA). Linux desktop app (Rust + Tauri), Xubuntu 24.04 KDE X11
first.

## Features (v1)

- **Merge** several PDFs in list order (↑ ↓ to reorder, drag & drop to add)
- **Split** one PDF: one file per page, every N pages, or page ranges
  (`1-3,4-6,7-`)
- **Extract pages** by range (`1-3,5,8-`; empty = all)
- **Rotate** pages 90° / 180° / 270° (all or a range)
- **Info**: page count, size, title/author/creator, page size, PDF version
- **Text**: extract the text layer to a `.txt` file (layout kept)

Safety rules, by design:

- Nothing runs automatically — **Preview** first, then **Run**.
- Original files are **never overwritten**; output must be a different file.
- If the output already exists, preview warns and you must tick
  "Overwrite" to replace it. Results are written to a temp file first, so
  a failed job never leaves a half-written file.
- Progress bar with %, plus a clear done/failed message with the reason.

## Requirements

PDF work is done by system tools:

- poppler: `pdfunite`, `pdfseparate`, `pdfinfo`, `pdftotext`
  (merge / split / extract / info / text)
- `qpdf` (rotate)

```bash
sudo apt install -y qpdf poppler-utils      # Ubuntu / Xubuntu
sudo pacman -S --needed qpdf poppler        # Arch
```

If a tool is missing, the app says so at startup and in Tools →
"Check PDF tools…", with the install command. Scanned/image PDFs have no
text layer — OCR is not included in v1. Encrypted PDFs may be refused by
the tools; the error is shown as-is.

## Build & install

```bash
./build-appimage.sh --install-deps --install
```

`--install-deps` installs the build packages **and** qpdf/poppler-utils.
Installs to `~/.local/opt/omapdf/OMAPdf.AppImage`, command `omapdf`,
app-menu entry with PDF "Open With" (the default PDF viewer is not changed).

Uninstall: `./install-appimage.sh --uninstall` (settings in
`~/.config/omapdf` are kept).

## Settings

Theme (10 themes, Cafe Caramel default: Black, Dark Green, Navy, Dark
Gray, Cafe Caramel, Light Gray, Slate Blue, Beige Pink, Lavender, Clean
White) and language (English default / 한국어) are saved in
`~/.config/omapdf/state.json`. Version is shown in the footer:
`omapdf-v2 · v0.2.0`.

---

# OMA-PDF (한국어)

PDF 합치기·나누기·페이지 추출·회전·정보 보기·텍스트 추출만 담은
가벼운 PDF 도구입니다. OneMoreApp(OMA) 프로그램, Rust + Tauri,
Xubuntu 24.04 KDE X11 기준.

- 합치기: 목록 순서대로 (↑ ↓ 순서 변경, 끌어다 놓기 추가)
- 나누기: 페이지마다 / N페이지마다 / 범위(`1-3,4-6,7-`)
- 페이지 추출: 범위 지정(`1-3,5,8-`, 비우면 전체)
- 회전: 90°/180°/270° (전체 또는 범위, qpdf 필요)
- 정보: 페이지 수·크기·제목/작성자·페이지 크기·PDF 버전
- 텍스트: 텍스트 레이어를 `.txt`로 저장 (스캔 PDF는 OCR 없음)

규칙: 미리보기 후 실행 버튼을 눌러야 실행됩니다. 원본은 절대
덮어쓰지 않고, 출력이 이미 있으면 미리보기에서 확인하고 덮어쓰기를
체크해야 교체됩니다. 진행율과 완료/실패 이유를 표시합니다.

필요 도구: `sudo apt install -y qpdf poppler-utils`
(Arch: `sudo pacman -S --needed qpdf poppler`).
빌드·설치: `./build-appimage.sh --install-deps --install`
