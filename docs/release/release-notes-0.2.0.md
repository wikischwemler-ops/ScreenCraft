# ScreenCraft 0.2.0

Windows 11, x64. Installer (`ScreenCraft-Setup-0.2.0.exe`, no administrator rights required) or ZIP. User interface in English.

## New

- **Runs in the background like the reference product:** no window at startup or after a capture, only the icon in the notification area (tray). On first start the icon is shown on the main taskbar area instead of being hidden in the overflow; if you hide it yourself, it stays hidden.
- **PrintScreen key only:** it starts capture mode. Win and Ctrl hotkeys have been removed. Old default hotkeys from 0.1 (Ctrl+Alt+S/F/R/W) are migrated automatically at startup.
- **All monitors:** capture mode covers every monitor. The red frame shows the window, screen or dragged region, even across monitor boundaries. Full screen captures all monitors.
- **Main window at the bottom right:** opens above the notification area instead of in the center. Closing it removes it completely (fixes the leftover black window when there was no capture yet).
- **File names `SC_<timestamp>`:** e.g. `SC_2026-12-11_08-45-12.png`. Old `ScreenCraft_…` files are still recognized.
- **Paging preview:** arrow buttons on the left and right as well as the ← → keys, with a counter "3 / 8".
- **Always newest on top:** the gallery sorts by capture time (from the file name, otherwise the creation time). An image edited later no longer moves to the top. Automatic cleanup also deletes the oldest by capture time.
- **Notification area menu:** main window, capture folder, edit configuration, start with Windows, exit.
- **Installer** (Inno Setup): per-user installation, autostart (checked by default), optional desktop icon, uninstall via Windows Settings.
- **EXE with name, version and icon:** Windows shows "ScreenCraft" instead of the file name.
- New user interface (dark theme, tiles, card gallery, toasts) and a reworked editor.
- Keyboard hook in its own thread, so no key press is lost while the user interface is drawing.

## Known gaps

- If another capture tool is running, ScreenCraft does not receive the PrintScreen key. Close the other tool or turn off its PrintScreen key handling.
- Scrolling capture, OCR, printing, cloud and e-mail sharing, multiple capture folders, PDF/DOCX, Android and command line are still missing.
- Installer and EXE are not signed; SmartScreen may warn.

## Measurements (release build, 3 monitors)

- Capture of all monitors: 95–131 ms
- PrintScreen key to selection frame: 119–156 ms
- Saving and copying in the background: 21–59 ms

## Verification

- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
- Manual: the PrintScreen key opens the frame on all three monitors; dragging a region (554 × 346) saves without a window; icon shown (`IsPromoted = 1`); EXE version info "ScreenCraft 0.2.0".
