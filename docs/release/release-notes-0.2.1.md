# ScreenCraft 0.2.1

Windows 11, x64. Installer (`ScreenCraft-Setup-0.2.1.exe`, no administrator rights required) or ZIP. User interface in English.

Maintenance release. The application behaves exactly like 0.2.0.

## Changes

- Rebuilt from the cleaned-up repository history; all documentation, code comments and commit messages are in English.
- Version number raised to 0.2.1 (EXE version info, installer).

## Features (unchanged from 0.2.0)

- Runs in the background with a tray icon only; the PrintScreen key is the single shortcut.
- A red frame marks the window, the monitor or the dragged region on every monitor.
- Captures are saved as `SC_<timestamp>.png`; the library lists the newest first.
- The preview can be browsed with the arrow keys or the arrow buttons.
- The main window opens at the bottom right, above the tray.

## Checks

- `cargo fmt`, `cargo clippy -D warnings` and `cargo test --workspace --release` pass.
