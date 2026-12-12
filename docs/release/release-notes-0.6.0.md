# ScreenCraft 0.6.0

Windows 11, x64. Installer (`ScreenCraft-Setup-0.6.0.exe`, no administrator rights required) or ZIP. User interface in English.

## New

- **Screen recording.** Click *Record video* in the main window, choose *Record video …* in the tray menu or press Ctrl+Shift+PrintScreen. Drag the region; it stays adjustable with handles and a size list (640 × 480 up to 4K, a monitor or all monitors). The bar below it switches the system sound and the microphone (with a choice of device) and starts the recording.
- **While recording** a dashed frame marks the region and a small control window shows the time with Pause and Stop. Neither appears in the video. A click on the tray icon or the shortcut again also stops. Ctrl+PrintScreen records the monitor under the mouse at once.
- **MP4 with sound**: H.264 video and AAC sound (48 kHz stereo), saved as `SC_YYYY-MM-DD_hh-mm-ss.mp4` next to the images. The new video is selected in the library and plays in the default player.
- **Video settings**: quality from 12 to 60 frames per second, 3-second countdown, automatic stop after some minutes, system sound volume, default microphone, preview on or off, both shortcuts freely assignable.
- **Crosshair and pixel magnifier** in capture mode: lines across all monitors and a round magnifier with pixel grid, pixel ruler, coordinates, colour and selection size.
- **Library filters**: Today, Yesterday, This week, This month and Older, plus Images and Videos. Videos have their own tiles. The library opens with images selected.

## Checks

- `cargo clippy --workspace --release --all-targets -- -D warnings` is clean.
- `cargo test --workspace --release`: all tests pass.
- Manual: region recording with system sound checked with ffprobe (H.264 30 fps and AAC 48 kHz of the same length); frame and control window are not in the video.
