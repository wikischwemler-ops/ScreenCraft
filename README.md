# ScreenCraft

Fast screen captures for Windows 11, written in Rust: capture a region, a window or the full screen, annotate it in the editor, organize it and share it. Runs quietly in the background with an icon in the notification area (tray). Available as an installer or ZIP, makes no network connections, user interface in English.

ScreenCraft is a clean-room rebuild based on the visible behavior and official documentation of a reference product. It contains no third-party code, graphics or text from the reference product.

## Features

- **Capture:** drag a region, click a window or screen, full screen, last region, delayed capture. Includes a magnifier with coordinates and color value, mouse pointer on/off (M) and a color picker (C).
- **Library:** gallery grouped by day, newest on top, search, multi-select and a floating action bar. Save as PNG, JPEG, BMP, TIFF or WebP. Also rename, move to recycle bin, preview with paging (← →), read QR codes, combine images, generate an HTML guide, and import images via drag & drop or from the clipboard.
- **Editor:** arrow, line, rectangle, ellipse, text, step numbers, highlight, obfuscate, freehand and crop. Undo/redo, zoom, save and copy with Ctrl+S. Objects stay editable when an image is reopened.
- **Responsive:** starts in about 0.2–0.4 s, 61–77 ms from hotkey to selection frame. Saving and copying run in the background. Measurements: [docs/project/performance.md](docs/project/performance.md).

Not included, by design: social media, video, settings dialog and quick-capture menu.

## Usage

- **PrintScreen key:** starts capture mode on all monitors. A red frame shows what will be captured: the window or screen under the mouse, or the dragged region (which may span several monitors). Click or release to capture, Esc or right-click to cancel.
- The capture is saved as `SC_YYYY-MM-DD_hh-mm-ss.png` in the capture folder and copied to the clipboard. No window pops up.
- **Icon in the notification area (tray):** left-click opens the main window at the bottom right, above the taskbar. Right-click: capture folder, configuration, start with Windows, exit.
- Further hotkeys (full screen, last region, main window) are off by default and can be assigned in the configuration.
- If another capture tool is running, it intercepts the PrintScreen key. In that case, close the other tool or turn off its PrintScreen key handling.

Hotkeys are defined in `%APPDATA%\ScreenCraft\config.toml`. ScreenCraft creates this file with explanations on first start. It also lets you set the capture folder, mouse pointer, automatic cleanup, JPEG quality and delay.

## Building

Requires Rust via [rustup](https://rustup.rs) with the toolchain from `rust-toolchain.toml` (`stable-x86_64-pc-windows-gnu`, see ADR-04 and ADR-06 in [docs/project/architecture.md](docs/project/architecture.md)).

```bat
cargo build --release
```

Result: `target\release\ScreenCraft.exe`.

Checks before a merge:

```bat
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Project documents

- [docs/project/scope.md](docs/project/scope.md), [feature-inventory.md](docs/project/feature-inventory.md), [open-questions.md](docs/project/open-questions.md): scope and decisions
- [specification.md](docs/project/specification.md), [architecture.md](docs/project/architecture.md), [implementation-plan.md](docs/project/implementation-plan.md): specification, architecture, plan
- [docs/release/](docs/release/): release notes and third-party licenses
- `.claude/skills/`: skills for the individual phases

## Setup for contributors

After cloning, enable the branch name check once:

```bat
tools\setup_git_hooks.bat
```

New branches then use two-level names, e.g. `feat/editor-tools`. Details: [docs/branch-naming-setup.md](docs/branch-naming-setup.md).

## License

MIT, see [LICENSE](LICENSE). Third-party components: [docs/release/third-party.md](docs/release/third-party.md).
