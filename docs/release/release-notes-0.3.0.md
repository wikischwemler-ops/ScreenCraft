# ScreenCraft 0.3.0

Windows 11, x64. Installer (`ScreenCraft-Setup-0.3.0.exe`, no administrator rights required) or ZIP. User interface in English.

The biggest update so far: a new look, a much richer editor and many fixes around the PrintScreen key and the capture mode.

![Editor](../images/editor.png)

## New

- **New look:** light and dark theme with a warm orange accent; new orange program icon (window, tray, EXE, installer).
- **Options at the object:** select an arrow, marker or shape and its drawing options open right next to it.
- **Design presets for every tool:** click a tool a second time or right-click it to pick a ready-made look.
- **Tapered arrow** with a thin tail and a bold head (new default), plus classic, double, open and dot-start arrows.
- **Step markers:** counting 1, 2, 3 / A, B, C / i, ii, iii; forms circle, square, pointer and pin; label colour, size, renumbering.
- **Highlight with see-through colour** (tint) besides the classic marker.
- **Blur strength** per tool, image effects, speech bubbles with designs.
- **Settings window:** assignable shortcuts, folders, delay, clean-up, appearance; export and import as JSON.
- **Installer** with a how-to animation; all options are checked by default, also on updates.

## Improved

- PrintScreen key hook is re-installed when Windows drops it.
- The capture mode covers every monitor edge to edge (square corners, no frame line) and starts without a help box (H shows it).
- Objects stay editable when an image is reopened; dragging moves an object with any tool except crop.
- Crop can start over an object; the crop buttons always stay inside the window.
- The main window remembers whether it was maximized and always opens fully on screen.
- Captures no longer show a half-transparent ScreenCraft window.

## Checks

- `cargo clippy --workspace --release --all-targets -- -D warnings` is clean.
- `cargo test --workspace --release`: 64 tests pass.
