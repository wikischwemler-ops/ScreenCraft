# ScreenCraft 0.6.3

Windows 11, x64. Installer (`ScreenCraft-Setup-0.6.3.exe`, no administrator rights required). User interface in English.

## Fixed

- **Ctrl+click and Shift+click in the library work again**: Ctrl+click adds or removes a capture, Shift+click selects a range, Ctrl+A selects all. Ctrl and Shift were not passed on to the library, the editor and the player, so only one capture could be selected and Ctrl shortcuts failed.

## New

- **Subtitle size with the mouse**: the selected subtitle has handles at its corners; drag them to make the text bigger or smaller. Drag the text itself to move it.

## Changed

- README screenshots renewed with synthetic demo images, including the player with subtitles.

## Checks

- `cargo clippy --workspace --release --all-targets -- -D warnings` is clean.
- `cargo test --workspace --release`: all tests pass.
- Manual: Ctrl+click add and remove, Shift+click range, plain click and Ctrl+A checked in the library.
