# Performance targets and measurements

Status: 2026-12-11. User goal: ScreenCraft should feel smoother than the reference product. The comparison is against fixed target values. The reference product was not measured for comparison because a new observation was not approved.

## Measurement method

- Release build (`cargo build --release`), Windows 11 Pro x64, three screens at 1920 × 1200 at 100 %.
- ScreenCraft writes measurement points to a file when `SCREENCRAFT_MEASURE` is set (`apps/screencraft/src/measure.rs`).
- Keyboard shortcuts were triggered via `keybd_event`. Region, editor and saving were operated with real mouse input.
- All values are measured, not estimated.

## Targets and results

| Measurement point | Target | Measured | Assessment |
|---|---|---|---|
| Startup until main window visible (`start_to_main_window_ms`) | ≤ 400 ms | 194–367 ms (7 starts), most recently 210 and 212 ms | met |
| Shortcut until selection frame, main window hidden (`hotkey_to_selection_frame_ms`) | ≤ 100 ms | 61–77 ms (15 runs) | met |
| Shortcut until selection frame, main window open | ≤ 350 ms | 252–323 ms (includes 180 ms wait until the main window has disappeared) | met |
| Capture screen, 1920 × 1200 with and without mouse pointer (`screen_capture_ms`) | ≤ 80 ms | 48–71 ms, once 128 ms | mostly met |
| UI compute time per frame while drawing in the editor (`editor_paint_ui_cpu_*`) | ≤ 4 ms | mean 0.28–0.35 ms, peak 0.52 ms | met |
| Frame interval while drawing (`editor_paint_frame_interval_ms`) | ≤ 25 ms | 19.9–22.7 ms | met; limited by the rate of mouse events, not by compute time |
| Render final image, background thread (`editor_render_ms`) | ≤ 16 ms | 5.6–9.5 ms at 1037 × 693 | met |
| Save and copy after capture, background (`save_and_copy_ms`) | not on the UI thread | 3–35 ms in the background | met |
| Save and copy in the editor, background (`editor_save_copy_ms`) | not on the UI thread | 89 ms in the background | met |

## Measures

- The selection window is prepared once after startup and stays ready off screen. A new window with its graphics context per capture cost 350–450 ms.
- The screen is read only once. The version with the mouse pointer is created by drawing it into a copy instead of a second capture.
- The main window is only hidden, never destroyed, and therefore opens without delay.
- Saving, copying, cleanup, thumbnails and rendering in the editor run in background threads. During an operation the UI thread only draws a lightweight preview.

## Not measured

- Behavior at 150 % or mixed scaling.
- Images larger than 4K in the editor.
- Comparison with the reference product.
