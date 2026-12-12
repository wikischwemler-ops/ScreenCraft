# ScreenCraft 0.6.1

Windows 11, x64. Installer (`ScreenCraft-Setup-0.6.1.exe`, no administrator rights required). User interface in English.

## New

- **Built-in video player.** A recording opens right away in the ScreenCraft player, and a double-click on a video in the library does the same; no other program is needed. Play, pause and resume (button, Space or a click on the picture), time display, timeline with playhead, keys for stepping, original size.
- **Trim and save**: two blue markers keep only a part. **Save as MP4** (optionally with **Normalize sound**), **Save as GIF** (10 frames per second, at most 800 px wide), **Export picture** saves the frame shown as PNG. The original stays; the result is a new file in the library. **Delete** moves the video to the Recycle Bin.
- **Subtitles**: lay your own text over the video for chosen times. Add at the current position, set start and end by time fields or sliders, place each text anywhere and choose its size (sliders or drag the text in the picture). Shown during playback, stored next to the video as `.srt`, burned into saved MP4 and GIF files and exported pictures.

## Changed

- The recording frame is now a thin 2-pixel border; the inside is not covered, so you see what is recorded and can click and drag into the region.
- The main window stays on its monitor and no longer spans several monitors.
- The magnifier in capture mode is half as big.

## Fixed

- Save as MP4 no longer stops at 0 % on longer videos.

## Checks

- `cargo clippy --workspace --release --all-targets -- -D warnings` is clean.
- `cargo test --workspace --release`: all tests pass.
- Manual: MP4 cut of a 25.9 s video with sound (ffprobe: H.264 and AAC of the same length); GIF frame count; subtitles at different places and sizes visible in a frame of the saved video; player, subtitle editor and recording frame checked on screen.
