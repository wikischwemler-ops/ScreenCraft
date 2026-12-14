# ScreenCraft 0.6.4

Windows 11, x64. Installer (`ScreenCraft-Setup-0.6.4.exe`, no administrator rights required). User interface in English.

## Fixed

- **Windows error boxes can be captured.** Boxes shown by Windows itself (for example "System error: … .dll was not found") always stay on top, also above the capture mode. The red frame now follows the mouse over such a box, and a click on it captures the box instead of pressing its buttons. **Enter** or **Space** captures the marked window.
- **Capture under load.** The screen is frozen the moment PrintScreen is pressed. Before, a busy PC could start the capture up to two seconds later, when a short-lived window was already gone.

## Checks

- `cargo clippy --workspace --release --all-targets -- -D warnings` is clean.
- `cargo test --workspace --release`: all tests pass.
- Manual: at 100 % CPU load, PrintScreen over a Windows error box marked the box and captured it (the app reacted within 0.33 s, screen capture included). A click on the box was checked by the user.
