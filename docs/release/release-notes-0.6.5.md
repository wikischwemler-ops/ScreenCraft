# ScreenCraft 0.6.5

Windows 11, x64. Installer (`ScreenCraft-Setup-0.6.5.exe`, no administrator rights required). User interface in English.

## Fixed

- **Menus can be captured.** Open a right-click menu or the Start menu, press PrintScreen and point at the menu: the red frame marks just the menu, a click captures it. Before, the frame jumped to the window behind or the whole screen.
- **Enter and Space capture on key release.** Before, the release could reach the window below after capture mode closed and press its default button, for example the OK of a Windows error box.

## Checks

- `cargo clippy --workspace --release --all-targets -- -D warnings` is clean.
- `cargo test --workspace --release`: all tests pass.
- Manual: a right-click menu was marked exactly and captured with Enter without triggering a menu item; Start menu and File Explorer right-click menu checked by the user.
