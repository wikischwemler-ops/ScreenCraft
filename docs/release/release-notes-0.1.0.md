# ScreenCraft 0.1.0

First release. Windows 11, x64, a single EXE with no installation. User interface in English.

## Included

- **Capture:** drag a region, click a window or screen, full screen, last region, delayed capture. Capture mode offers a magnifier with coordinates and color value, mouse pointer on/off (M) and a color picker (C).
- **After capture:** PNG in the capture folder, image on the clipboard, main window showing the new capture.
- **Main window:** gallery grouped by day, search, card size, multi-select, floating action bar, context menu, drag & drop into the window, paste from the clipboard. Actions: edit, copy, save as (PNG, JPEG, BMP, TIFF, WebP), rename, delete to recycle bin, preview, open with, read QR code, combine vertically or horizontally, generate HTML document.
- **Editor:** select, arrow, line, rectangle, ellipse, text, step numbers, highlight, obfuscate, freehand, crop. Plus colors and stroke width, undo/redo, zoom, save and copy. Objects stay editable when an image is reopened.
- **Operation:** icon in the notification area (tray) (main window, exit), global hotkeys, single instance, configuration via `%APPDATA%\ScreenCraft\config.toml`.

## Deliberately not included

Social media integrations, video features, settings dialog and quick-capture menu (user requirement).

## Known gaps

- Scrolling capture, OCR, printing, cloud and e-mail sharing, multiple capture folders, PDF/DOCX documents, Android, command line and additional languages will follow later, see `docs/project/specification.md`.
- Selecting a region across multiple monitors is not possible.
- Dragging images out of the gallery is missing; copy and open folder are available instead.
- Mixed display scaling has not been tested.
- The EXE is not signed. Windows SmartScreen may warn on first start.

## Measurements

See `docs/project/performance.md`: start 194–367 ms, hotkey to selection frame 61–77 ms, UI CPU time for drawing below 0.6 ms per frame.

## Verification

- `cargo fmt --all -- --check`: no differences
- `cargo clippy --workspace --all-targets -- -D warnings`: no findings
- `cargo test --workspace`: 45 tests passed
- Manually in the release build: region, window/screen by click, full screen, last region, editor with arrow, rectangle, step numbers, obfuscate, save and copy

## Build

Toolchain `stable-x86_64-pc-windows-gnu` (see `rust-toolchain.toml`), then `cargo build --release`. Result: `target/release/ScreenCraft.exe`, about 8 MB.

## Licenses

ScreenCraft is licensed under the MIT License (`LICENSE`). For third-party components see `docs/release/third-party.md`. All of them are permissively licensed; one is under MPL-2.0 and is used unmodified. The built-in egui default fonts are under OFL-1.1 and the Ubuntu Font License respectively. The name, logo, icons and texts of the reference product are not used.
