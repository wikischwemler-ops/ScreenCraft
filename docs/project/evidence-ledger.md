# Evidence Ledger

As of: 2026-11-30. Phase 3 (`behavior-explorer`).

This list records all evidence that the specification and tests rely on. Screenshots and test captures stay local and are not added to the repository (see `.gitignore`).

## Environment

| Item | Value |
|---|---|
| Reference product | Reference product 2.2.13.0 (installed, edition FREE or PRO unknown, OQ-10) |
| Operating system | Windows 11 Pro 10.0.26200, x64 |
| Displays | 2 × 1920 × 1200, scaling 100 % |
| Test content | Notepad window with 21 lines of placeholder text, no private data |

## Documented evidence

Retrieved on 2026-11-04. Codes as in [feature-inventory.md](feature-inventory.md).

| ID | Source | Content (own words) |
|---|---|---|
| DOC-H | Manual, sections 3–16 | System requirements, workflows for capture, main window, editor, document generator, sharing |
| DOC-F | Features page | Feature overview, sharing targets, languages |
| DOC-P | Pricing page | FREE/PRO distinction, system requirements |
| DOC-R | Release list and release pages 2.2.8, 2.3.8.0, 2.4.0.0 | Newer features and changes |
| DOC-L | License agreement | Rights of use and prohibitions, basis for OQ-01 |

## Observations

On 2026-11-04 with the user's approval (OQ-01). The session was ended after the first steps at the user's request. No further observation took place, because on 2026-11-30 the user asked to finish without further questions. All other requirements therefore rely on the documentation.

| ID | Step | Visible result | Relates to |
|---|---|---|---|
| OBS-01 | Focus the test window, press the capture key | The display under the mouse pointer is frozen and dimmed. A crosshair spanning the full width and height follows the mouse. A help panel at the top right lists cancel, help on/off, mouse pointer on/off and zoom with the mouse wheel. A round magnifier at the bottom right shows a grid and dimensions. | C-01, C-02, C-05, C-16 |
| OBS-02 | Drag a frame from top left to bottom right, release | Capture mode ends immediately. No confirmation step appears. | C-01 |
| OBS-03 | Check the capture folder | A PNG file with date and time in its name is in the capture folder, plus a reduced thumbnail in a subfolder. The image is 414 × 193 pixels, matching the selection, at 96 DPI. | B-05, C-01 |
| OBS-04 | Check the clipboard | The clipboard contains an image. | C-08 |
| OBS-05 | Open the main window via keyboard shortcut | The window appears at the bottom right above the notification area (tray) and closes again as soon as it loses focus. No further details could be recorded. | W-01 |
| OBS-06 | Open the test image in the editor | The editor shows a bar with actions at the top (Save and close, Save as, Print, Properties, Copy, Undo, Crop, Cut out, Size, Canvas, Border, AI, Share), a vertical toolbar with 13 tools on the left, and image dimensions and a zoom slider at the bottom. | E-01, E-02, E-06, E-07 |
| OBS-07 | Select the arrow tool | A selection with 8 arrow presets in different colors and shapes opens. | E-02, E-17 |

## Video observations

On 2026-12-12 with the user's approval, after the user lifted the video exclusion (X-08). Reference product as above, FREE edition. Operated with mouse clicks only; the user pressed the Print key once to stop the test recording. Test content: the desktop wallpaper, no private data. Screenshots stay local under `evidence/video/`.

| ID | Step | Visible result | Relates to |
|---|---|---|---|
| OBS-V01 | Open the main window, open the dropdown next to "Record video" | Menu with: record video (Ctrl+Print), record video region (Shift+Ctrl+Print), Android, settings. | V-01, V-02 |
| OBS-V02 | Choose "record video region" | Same capture mode as for screenshots: red frame around the display, help panel (click a window or draw a rectangle; Esc, help, mouse pointer, zoom with the wheel), magnifier showing 1920 × 1200. | V-01 |
| OBS-V03 | Draw a rectangle | The region stays with handles on edges and corners and its width on the top edge. Below it a toolbar: large red record button, title "Video", time 0:00:00, close button, microphone (crossed out, with dropdown), system sound (crossed out), webcam (crossed out, with dropdown), size list showing "553 × 442", settings. | V-01, V-04, V-09 |
| OBS-V04 | Open size list, microphone list, settings | Sizes: 640 × 480 (VGA), 800 × 600 (SVGA), 1024 × 768 (XGA), 1280 × 720 (HD), 1920 × 1080 (Full HD), 2560 × 1440 (QHD), 3840 × 2160 (4K UHD), each of three displays at 1920 × 1200, whole desktop 5760 × 1200, current size. Choosing 640 × 480 keeps the top left corner. Microphone list: one device, checked. Settings, video page: countdown; file name (date, numbering, user defined); stop after N minutes (10); quality very low 12 fps, low 15 fps, normal 30 fps (default), high 60 fps, very high 60 fps, ultra high 60 fps maximum bitrate; microphone device, auto level, gain in dB, mute when silent; system sound level 100 %; webcam device; highlight pointer, highlight clicks (on), sound on click; blur sensitive data, add watermark; preview the video after recording (on). | V-03, V-04, V-09, V-11, V-15 |
| OBS-V05 | Click the record button | A message says the recording is stopped with the Print key; OK starts it. | V-02 |
| OBS-V06 | During the recording | Region with a dashed frame, rest of the desktop slightly dimmed, no toolbar. Left click on the tray icon only shows "recording is ongoing". | V-02 |
| OBS-V07 | User presses Print | Recording stops; a player window opens with the MP4 (name with date and time) and plays it. Controls: original size, export an image, subtitles, normalize sound, info; time "0:00:05.40 / 0:00:43.88"; play/pause; timeline with playhead and markers at both ends; save (GIF), save (MP4) with dropdown, delete. The FREE edition appends a vendor end card. | V-03, V-05, V-13, V-17 |
| OBS-V08 | Hover over the timeline | Tooltip: Left/Right seek, Ctrl+Left/Right adjust the start, Shift+Left/Right adjust the end, Home/End jump to the selection bounds. | V-05 |
| OBS-V09 | MP4 dropdown, "Format…" | First a prompt to download an external video package with third-party GPL software; cancelled, not downloaded. | V-06 |
| OBS-V10 | Format dialog | Formats MP4, WMV, GIF, MKV, WEBM, APNG, OGV, WEBP. Dimensions: current size, 75 %, 50 %, 25 %, VGA to 4K UHD. Resize type: no change, exact, max, fit max. Quality: low, medium, high. Speed: 0.5, 1, 1.25, 1.5, 1.75, 2, 4, 8. Mute. Set default. | V-06, V-08 |
| OBS-V11 | Info button | Metadata dialog: title, artist, chapters, generate sample data, remove metadata. | — |
| OBS-V12 | Close the player | Closes without a question; the video stays in the capture folder. | V-05 |

## Not observed

All other features, in particular window selection by click, context menus, filter, file actions, tool options, undo, crop, document generator, OCR, QR code and color picker. For these, only the documented state applies, with the confidence given in the feature inventory.
