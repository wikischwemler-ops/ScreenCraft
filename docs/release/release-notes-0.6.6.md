# ScreenCraft 0.6.6

Windows 11, x64. Installer (`ScreenCraft-Setup-0.6.6.exe`, no administrator rights required). User interface in English.

## New

- **Check for updates.** In *About* and in the tray menu. Only when you click it, ScreenCraft looks up the newest release on GitHub, downloads its installer, checks it against `SHA256SUMS.txt` and opens the setup wizard on top of all windows; you click through it yourself. No GitHub API, so there is no hourly limit. From this version on, later versions can be installed this way; 0.6.5 and older need this installer once by hand.
- **Video without microphone.** The microphone list in the recording bar and in Settings starts with *None*.
- **Show in folder.** After *Save as GIF*, *Save as MP4* or a picture export, the player offers *Show in folder*, which opens Explorer with the file selected.
- **Undock by dragging.** The docked main window becomes a free window when you drag it onto another monitor.

## Fixed

- **Every pop-up can be captured.** Capture mode now asks Windows which window is on top at each point when the screen is frozen, so the Start menu, jump lists, notifications and other Windows pop-ups are marked as windows of their own.

## Checks

- `cargo clippy --workspace --release --all-targets -- -D warnings` is clean.
- `cargo test --workspace --release`: all tests pass.
- Manual: update check against the real v0.6.5 release (up to date; as 0.6.0 found, downloaded and verified); setup wizard lifted above the focused browser; unknown topmost tool window and right-click menu captured exactly; microphone None, Show in folder and undocking checked by the user.
