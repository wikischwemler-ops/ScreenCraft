# ScreenCraft 0.6.2

Windows 11, x64. Installer (`ScreenCraft-Setup-0.6.2.exe`, no administrator rights required). User interface in English.

## Changed

- **Calmer light look**: soft grey surfaces instead of near white, easier on the eyes; secondary text darker for contrast.
- **Sharper text**: glyph edges are drawn thinner (smaller coverage boost), text sizes are whole pixels and at least 13 px, section titles without extra letter spacing.
- **Library chips** (Images & videos, Images, Videos) with pixel-aligned icons.
- **Subtitles**: each subtitle has its own place and size (sliders, or drag the text in the picture); sliders for start and end; brighter text in the player panels.

## Checks

- `cargo clippy --workspace --release --all-targets -- -D warnings` is clean.
- `cargo test --workspace --release`: all tests pass.
- Manual: main window captured and compared before and after; subtitles at different places and sizes visible in a frame of a saved video.
