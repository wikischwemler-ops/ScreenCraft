# Video Requirements

As of: 2026-12-12. Derived from the observations OBS-V01 to OBS-V12 in [evidence-ledger.md](evidence-ledger.md) and the documented features V-01 to V-18 in [feature-inventory.md](feature-inventory.md). On 2026-12-12 the user lifted the video exclusion (X-08) and asked for the video features to be rebuilt.

All texts are our own words. Names, logos, end cards and upsell texts of the reference product are not adopted (X-04, X-06).

## Stages

| Stage | Content | Requirements |
|---|---|---|
| 1 | Select a region, record, stop, MP4 with sound, preview | VREQ-01 to VREQ-10 |
| 2 | Player with trimming, frame export, other formats, speed, mute | VREQ-11 to VREQ-16 |
| 3 | Mouse effects, webcam, level control, metadata, sound normalization | VREQ-17 to VREQ-22 |
| Open | Subtitles, automatic blurring, watermark, joining videos, crash recovery | VREQ-23 |

## Status (version 0.6.11)

| Requirement | Status | Note |
|---|---|---|
| VREQ-01 | done | Tile "Record video", tray item, shortcuts Ctrl+Shift+PrintScreen (region) and Ctrl+PrintScreen (monitor under the mouse) |
| VREQ-02 | done | Region stays adjustable with eight handles; dragging outside draws a new one |
| VREQ-03 | partly | Record, microphone (device or "None"), system sound, size list, close. No settings button in the bar; the settings are on the settings page |
| VREQ-04 | done | Dashed frame, control window with time, pause and stop; tray click or video shortcut stops; frame and control window are left out of the video |
| VREQ-05 | done | Paused time is not in the video |
| VREQ-06 | done | MP4, H.264 and AAC 48 kHz stereo, even width and height |
| VREQ-07 | done | Six quality levels, 12 to 60 frames per second |
| VREQ-08 | done | Settings page and `[video]` in the configuration file |
| VREQ-09 | done | System sound (with volume) and microphone, mixed |
| VREQ-10 | done | The video opens in the built-in player and starts playing |
| VREQ-11 | done | Built-in player with sound, play/pause, time display, timeline, trim markers, keys, original size, delete |
| VREQ-12 | done | Saving keeps only the part between the markers; the original stays |
| VREQ-13 | done | "Export picture" saves the current frame as PNG |
| VREQ-14 | done | Save as MP4 and save as GIF (10 fps, at most 800 px wide) |
| VREQ-15, VREQ-16 | open | Format dialog with more formats |
| VREQ-20 | done | "Normalize sound" when saving as MP4 |
| Subtitles | done | Typed by hand: list with start, end and text, "Add here", "Start = position", "End = position", delete; shown during playback, stored as `.srt`, burned into saved MP4, GIF and exported pictures. Speech recognition is not planned (OQ-V2) |
| VREQ-17 to VREQ-19, VREQ-21 to VREQ-23 | open | |

## Stage 1: Recording

### VREQ-01 Starting a recording
- Reference: V-01, V-02. Evidence: OBS-V01.
- The tray menu and the main window offer "Record video" (whole display under the mouse pointer) and "Record video region".
- Both have configurable global shortcuts. Defaults: Ctrl+Print for the display, Shift+Ctrl+Print for a region.
- Given ScreenCraft runs in the background
  When the user chooses "Record video region"
  Then the region selection of VREQ-02 opens.

### VREQ-02 Selecting the region
- Reference: V-01. Evidence: OBS-V02, OBS-V03.
- The selection looks and works like screenshot capture: frame, crosshair, help panel, magnifier with pixel size. A click on a window takes its bounds, dragging draws a rectangle. Esc cancels.
- Unlike a screenshot, the selection does not end on release: the region stays on screen with eight handles, can be moved and resized, and shows its width on the top edge.
- Given the user has drawn a rectangle
  When the mouse button is released
  Then the region stays adjustable and the toolbar of VREQ-03 appears.

### VREQ-03 Toolbar before recording
- Reference: V-01, V-04. Evidence: OBS-V03, OBS-V04.
- The toolbar sits below the region (above it if there is no room) and moves with it. It holds:
  - a large record button and a time display `0:00:00`;
  - microphone on/off with a device list (current device checked);
  - system sound on/off;
  - a size list: 640 × 480, 800 × 600, 1024 × 768, 1280 × 720, 1920 × 1080, 2560 × 1440, 3840 × 2160, each display by name and resolution, the whole desktop, and the current size;
  - a settings button (VREQ-08) and a close button that cancels.
- Microphone and system sound are off by default; the last choice is remembered.
- Given the user picks 640 × 480 from the size list
  Then the region becomes 640 × 480, its top left corner stays in place, and it is kept inside the desktop.

### VREQ-04 During the recording
- Reference: V-01, V-02. Evidence: OBS-V05, OBS-V06.
- The region gets a dashed frame and the rest of the desktop is slightly dimmed. Frame, dimming and controls never appear in the video.
- The recording can be stopped in three ways: the region shortcut or Print again, a click on the tray icon, and a small stop button with elapsed time placed outside the region.
- Improvement over the reference product: there it can only be stopped with the Print key; a tray click only shows a message.
- Given a recording is running
  When the user clicks the tray icon
  Then the recording stops and the file is written.

### VREQ-05 Pause and resume
- Reference: V-02.
- The stop control of VREQ-04 also has pause/resume. Paused time is not in the video and the time display stops.

### VREQ-06 MP4 output
- Reference: V-03. Evidence: OBS-V07.
- The video is H.264 in MP4; sound is AAC. Without sound the file has no audio track.
- The file is saved in the capture folder with the usual date-and-time name and appears in the library at once as a video (library support already exists).
- No download or external program is needed for recording or for MP4.

### VREQ-07 Quality
- Reference: V-03, V-14. Evidence: OBS-V04.
- Levels: very low (12 frames per second), low (15), normal (30, default), high (60), very high (60, higher bitrate), maximum (60, highest bitrate).
- Width and height are rounded down to even numbers, as the encoder needs.

### VREQ-08 Recording settings
- Reference: V-04, V-16. Evidence: OBS-V04.
- Stored in the configuration file and editable from the settings button:
  - countdown before recording (3 seconds, on/off);
  - stop automatically after N minutes (off by default, 10 minutes when on);
  - quality (VREQ-07);
  - microphone device and system sound volume (0 to 100 %);
  - open the preview after recording (on by default).
- The file name pattern of screenshots also applies to videos.

### VREQ-09 Sound
- Reference: V-04. Evidence: OBS-V04.
- Microphone and system sound (what the speakers play) can be recorded alone or together; together they are mixed into one track.
- Given microphone and system sound are both on
  Then the video has one audio track containing both.

### VREQ-10 Preview after recording
- Reference: V-05. Evidence: OBS-V07.
- When the recording ends, the player of VREQ-11 opens with the new video and starts playing (if enabled in VREQ-08).
- Closing the player keeps the file without asking.

## Stage 2: Player and export

### VREQ-11 Player
- Reference: V-05. Evidence: OBS-V07, OBS-V08.
- Window with the video, play/pause, position and length as `0:00:05.40 / 0:00:43.88`, and a timeline with a playhead and two trim markers at start and end.
- Keyboard: Left/Right seek; Ctrl+Left/Right move the start marker; Shift+Left/Right move the end marker; Home/End jump to the markers; Space plays and pauses.
- "Original size" shows the video 1:1 instead of fitted to the window.
- "Delete" moves the file to the recycle bin and closes the player.

### VREQ-12 Trimming
- Reference: V-05, V-07. Evidence: OBS-V08.
- Only the part between the markers is saved. The original stays unchanged; the result is a new file next to it.

### VREQ-13 Exporting a frame
- Reference: V-05. Evidence: OBS-V07.
- "Export image" saves the current frame as PNG in the capture folder; it appears in the library as an image.

### VREQ-14 Saving as MP4 or GIF
- Reference: V-05, V-06. Evidence: OBS-V07.
- Two direct buttons: save as MP4 and save as GIF. A dropdown next to MP4 opens the format dialog of VREQ-15.

### VREQ-15 Format dialog
- Reference: V-06, V-08. Evidence: OBS-V09, OBS-V10.
- Format: MP4, GIF, animated PNG, animated WebP and WMV are required. WebM, MKV and OGV are optional (OQ-V1).
- Dimensions: current size, 75 %, 50 %, 25 %, 640 × 480, 800 × 600, 1024 × 768, 1280 × 720, 1920 × 1080, 2560 × 1440, 3840 × 2160.
- Resize type: no change, exact, at most, fit within.
- Quality: low, medium, high. Speed: 0.5, 1, 1.25, 1.5, 1.75, 2, 4, 8. Mute: on/off.
- "Set as default" stores the choice for the direct buttons.
- Given speed 2 and mute
  When the user saves as MP4
  Then the new file lasts half as long and has no audio track.

### VREQ-16 No download prompt
- Evidence: OBS-V09.
- The reference product asks the user to download an external third-party video package before it can convert or trim. ScreenCraft must offer every required format without a download.

## Stage 3: Extras

### VREQ-17 Mouse effects
- Reference: V-11. Evidence: OBS-V04.
- Options: highlight the pointer (circle around it), highlight clicks (expanding ring, on by default), play a sound on click.

### VREQ-18 Webcam overlay
- Reference: V-09. Evidence: OBS-V03, OBS-V04.
- Webcam on/off with a device list; the picture is placed in a corner of the region and recorded with it.

### VREQ-19 Microphone level
- Reference: V-04. Evidence: OBS-V04.
- Automatic level, gain in dB, mute while silent.

### VREQ-20 Normalize sound
- Reference: V-17. Evidence: OBS-V07.
- Player button that evens out the volume of the saved file.

### VREQ-21 Metadata
- Reference: none in the inventory, new. Evidence: OBS-V11.
- Player info button: title, artist and chapters (one per line, time and title), written into the MP4. "Remove metadata" clears them.

### VREQ-22 Zoom around the pointer
- Reference: V-10.
- Optional zoom that follows the mouse pointer during recording.

## Open

### VREQ-23 Later or not planned
- Subtitles and transcript (V-13): need speech recognition; open (OQ-V2).
- Automatic blurring of sensitive data (V-15) and watermark: open.
- Joining videos (V-12), crash recovery (V-16), HTML page with video (V-18): later.
- Not adopted: the vendor's end card appended to videos, the upsell link in the player.

## Technical plan

Only Windows parts and crates that are already in use or MIT/Apache licensed. No external program is needed.

| Part | Approach | Place |
|---|---|---|
| Frames | Region copied with GDI `BitBlt` on a capture thread at the chosen frame rate (works across several displays, existing code). DXGI desktop duplication later if 60 fps on large regions is too slow. | `sc-platform::video::frames` |
| Encoder | Media Foundation sink writer: BGRA input, H.264 video, AAC audio, MP4 container. Uses the hardware encoder when present. Time stamps from a monotonic clock; paused time is left out. | `sc-platform::video::encoder` |
| Sound | WASAPI: loopback of the default output for system sound, capture of the chosen microphone; both resampled to 48 kHz stereo and mixed. | `sc-platform::video::audio` |
| Recorder | `Recorder::start(options)`, `pause`, `resume`, `stop -> path`, `elapsed`. Runs on its own threads; the UI only polls. | `sc-platform::video` |
| Settings | Video section in the configuration file, size presets and quality table as pure functions with unit tests. | `sc-core::video`, `sc-core::config` |
| Region and toolbar | Capture overlay gets a "video" mode: the region stays adjustable, toolbar below it. | `apps/screencraft/src/overlay.rs`, new `video_ui.rs` |
| Recording control | Small always-on-top window outside the region with time, pause and stop; tray click stops. | `video_ui.rs`, `app.rs` |
| Preview | Stage 1: the video opens in the library and in the default player. Stage 2: own player (Media Foundation source reader for frames, WASAPI for sound). | `video_ui.rs` |
| GIF, APNG, WebP | Own export from decoded frames with the `gif` and `png` crates; WebP via the `image` crate. | `sc-core::video_export` (stage 2) |

### Stage 1 work order

1. Recorder without sound: frames, encoder, MP4; test records 2 seconds of a region and checks length and size.
2. Sound: system sound, microphone, mixing.
3. Video mode of the overlay with handles, size list and toolbar.
4. Recording control window, tray stop, shortcuts, countdown, automatic stop.
5. Settings in the configuration file and the settings page.

## Open questions

| ID | Question | Proposal |
|---|---|---|
| OQ-V1 | WebM, MKV and OGV need encoders that Windows does not ship. Use an FFmpeg found on the system, or leave them out? | Offer them only if FFmpeg is found on PATH; otherwise hide them. |
| OQ-V2 | Subtitles need offline speech recognition. | Postpone. |

## Traceability

| Requirement | Features | Evidence | Test |
|---|---|---|---|
| VREQ-01 | V-01, V-02 | OBS-V01 | manual TV-01 |
| VREQ-02 | V-01 | OBS-V02, OBS-V03 | `geometry` unit tests, manual TV-02 |
| VREQ-03 | V-01, V-04 | OBS-V03, OBS-V04 | `video::size_presets` unit tests |
| VREQ-04 | V-01, V-02 | OBS-V05, OBS-V06 | manual TV-03 |
| VREQ-05 | V-02 | DOC-H §8.6 | manual TV-03 |
| VREQ-06 | V-03 | OBS-V07 | encoder round-trip test |
| VREQ-07 | V-03, V-14 | OBS-V04 | `video::quality` unit tests |
| VREQ-08 | V-04, V-16 | OBS-V04 | `config` unit tests |
| VREQ-09 | V-04 | OBS-V04 | manual TV-04 |
| VREQ-10 | V-05 | OBS-V07 | manual TV-05 |
| VREQ-11 to VREQ-16 | V-05 to V-08 | OBS-V07 to OBS-V10 | export unit tests, manual TV-06 |
| VREQ-17 to VREQ-22 | V-04, V-09 to V-11, V-17 | OBS-V04, OBS-V11 | manual |
