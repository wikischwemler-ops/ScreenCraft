# ScreenCraft 0.4.0

Windows 11, x64. Installer (`ScreenCraft-Setup-0.4.0.exe`, no administrator rights required) or ZIP. User interface in English.

![Library](../images/library-selection.png)

## New

- **Drag images out of the library** into a folder, the desktop, a mail or a web page such as an image search. It is always a copy: the original stays in the library. A selected card drags the whole selection.
- **About ScreenCraft** window in the tray menu and in the side bar: version, platform, licence, capture and settings folders, links to the project page, the latest release and the third-party licences, and *Copy info* for bug reports.

## Improved

- Images dragged out of the library and dropped back on it are not imported a second time.
- The unused "Videos" folder setting is gone from the settings and the configuration file.

## Not included

- ScreenCraft makes **screenshots only**. There is **no video or screen recording** function, and none is planned.

## Checks

- `cargo clippy --workspace --release --all-targets -- -D warnings` is clean.
- `cargo test --workspace --release`: 64 tests pass.
