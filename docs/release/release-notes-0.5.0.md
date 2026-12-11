# ScreenCraft 0.5.0

Windows 11, x64. Installer (`ScreenCraft-Setup-0.5.0.exe`, no administrator rights required) or ZIP. User interface in English.

![Curly braces](../images/braces.png)

## New

- **Curly brace tool** (key G): a large brace around an area, opening to the right, left, bottom or top. Options for curvature, filling strength, a fill that fades out towards the open side and shadow strength. Four red designs to start with.
- **Print from the editor** with the print button or Ctrl+P. The Windows "Print Pictures" dialog opens with printer, paper, layout and copies. The image is printed with all objects; the file itself is not changed.
- **Browse the library in the editor**: arrows next to the file name, or Alt+Left and Alt+Right, open the previous or next image in the same window. Unsaved changes are saved first.

## Improved

- The drop shadow of every object has an adjustable strength in percent. Existing images keep their look.
- New built-in designs also appear when you have saved your own design list.

## Not included

- ScreenCraft makes **screenshots only**. There is **no video or screen recording** function, and none is planned.

## Checks

- `cargo clippy --workspace --release --all-targets -- -D warnings` is clean.
- `cargo test --workspace --release`: 65 tests pass.
