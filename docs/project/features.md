# Feature Catalogue and Comparison

As of: 2026-12-11, ScreenCraft 0.2.1.

This document lists the features of the reference product in groups and shows, for each one, how far ScreenCraft already covers it. It is meant as a planning aid: what exists, what is partly there, what is still missing, and what is deliberately left out.

**Sources.** The feature list is based only on public information: the vendor's online manual and help pages, the features and pricing pages, public release notes, and independent reviews, plus observation of the program in normal use. The program files were not decompiled, disassembled, unpacked or otherwise inspected. All descriptions are written in our own words. Detailed source codes per feature are kept in [feature-inventory.md](feature-inventory.md); the ScreenCraft status was taken from the repository documents and the source code.

## Status legend

| Status | Meaning |
|---|---|
| Done | ScreenCraft offers the feature in a comparable way |
| Partial | Some of it exists, important parts are missing |
| Missing | In scope, not implemented yet |
| Later | In scope, but deliberately postponed (whole group or single feature) |
| Excluded | Out of scope by decision (see [scope.md](scope.md)) |

Groups marked **optional** are in scope but low priority; they are only worth building if there is demand.

## 1. Image capture

| Feature | What it does | ScreenCraft status | Notes |
|---|---|---|---|
| Region capture | Drag a rectangle on a frozen screen image and capture exactly that area. | Done | Works across monitor boundaries; size readout `w × h` shown while dragging. |
| Window capture by click | Hovering highlights the window under the pointer; a click captures it. | Done | Red frame; window frame taken without the drop shadow. |
| Child window and control detection | Inside a window, smaller parts (panels, toolbars, buttons, list views, child windows) are also detected and highlighted, so a sub-area can be captured with one click. | Missing | `windows_list.rs` enumerates only top-level windows (`EnumWindows`); child windows and UI elements are not detected. |
| Active window highlighted first | When capture mode starts, the focused window is offered first, and the selection can be narrowed step by step to the focused control or sub-window inside it. | Missing | ScreenCraft only follows the pointer; there is no preselection of the foreground window and no narrowing. |
| Capture active window directly | Capture the foreground window with a shortcut, without any selection step. | Missing | Not offered as an action or hotkey. |
| Single monitor capture | Click on an empty spot of a screen to capture that whole monitor. | Done | Falls back to the monitor when no window is under the pointer. |
| Full screen capture | Capture the whole desktop in one step. | Done | Captures all monitors; tile in the main window and optional hotkey. |
| Limit to monitor under the pointer | Option to restrict capture mode and full screen to the display that contains the mouse pointer. | Missing | Capture mode always covers all monitors. |
| Repeat last region | Capture the same rectangle as last time without selecting again. | Done | Tile and optional hotkey. |
| Frozen screen during selection | The screen is frozen and dimmed while selecting, so menus and tooltips stay put. | Done | Still image per monitor. |
| Magnifier with coordinates and colour | A zoomed view next to the pointer shows pixel position and the colour under it. | Done | 11x zoom, crosshair, hex colour value. |
| Pixel fine adjustment | Arrow keys move the pointer or selection edge by one pixel; the mouse wheel changes the magnifier zoom. | Missing | Only mouse positioning. |
| Mouse pointer on/off | Choose whether the cursor appears in the capture. | Done | `M` toggles during selection; default in the configuration. |
| Delayed capture | Start capture after a countdown, e.g. to open a menu first. | Done | Delay in seconds set in the configuration. |
| Scrolling capture | Capture content longer than the screen by scrolling, with live preview, in any direction, and stitch it into one image. | Missing | Image stitching code exists (`stitch.rs`) but no scrolling capture. |
| Web page capture via browser add-on | Capture a complete web page through a browser extension. | Missing | Low priority. |
| Post-capture processing | Optional automatic steps after capture: resize, effects, watermark. | Missing | |
| Automatic save and clipboard | Every capture is saved to the capture folder and copied to the clipboard without any dialog. | Done | |
| Clipboard-only and auto-print modes | Options to only copy to the clipboard without a file, or to print right after capture. | Missing | |
| Store capture origin | Remember where an image came from, e.g. the URL of the captured page. | Missing | Off by default in the reference product. |
| HDR display support | Correct colours when capturing from HDR screens. | Missing | Not tested. |
| Cancel capture | Escape or right-click leaves capture mode without a result. | Done | |
| In-overlay help | A short key overview can be shown during selection. | Done | `H` toggles it. |

## 2. Hotkeys, tray and background behaviour

| Feature | What it does | ScreenCraft status | Notes |
|---|---|---|---|
| Runs in the background | The program lives in the notification area and opens no window at startup or after capture. | Done | |
| Tray icon actions | Left-click opens the main window; right-click offers a menu of actions. | Done | Menu: main window, capture folder, configuration, start with Windows, exit. |
| PrintScreen starts capture | The PrintScreen key opens capture mode globally. | Done | Keyboard hook in its own thread. |
| Further global hotkeys | Separate shortcuts for full screen, last region, main window and scrolling capture. | Partial | Full screen, last region and main window can be assigned in the configuration (off by default); scrolling capture is missing. |
| Main window near the tray | The main window opens at the bottom right above the taskbar. | Done | |
| Optional main window after capture | Show the main window after each capture if desired. | Done | Configuration value. |
| Capture notification popup | A small popup near the tray confirms the capture and offers quick actions. | Missing | ScreenCraft shows nothing after capture by design; toasts only inside the main window. |
| Start with Windows | Launch automatically at sign-in. | Done | Tray menu and installer option. |
| No administrator rights | Install and run as a normal user. | Done | Per-user installer. |
| Portable use | Run without installation, e.g. from a USB stick. | Not offered | Since 0.6.0 releases ship the installer only (user decision 2026-12-12). |
| Single instance | A second start activates the running instance instead of starting again. | Done | |
| Hotkey conflict handling | Detect or work around other tools that grab PrintScreen. | Partial | Known gap; documented workaround only. |
| Command line capture | Start captures with region and target file from scripts. | Missing | |
| Quick-capture menu | A floating menu offering all capture modes. | Excluded | User decision (X-10). |

## 3. Workspace and library

| Feature | What it does | ScreenCraft status | Notes |
|---|---|---|---|
| Thumbnail gallery | All captures appear as thumbnails with action buttons. | Done | Card gallery. |
| Sorting newest first, grouped by day | The newest capture is always on top, grouped into Today, Yesterday and older dates. | Done | Sorted by capture time from the file name. |
| Thumbnail size | Make cards larger or smaller. | Done | |
| Search and filter | Type to narrow down the gallery. | Done | |
| Multi-select with action bar | Select several captures and act on all of them at once. | Done | Floating action bar. |
| Preview with paging | Large preview that can be browsed with arrow keys or buttons. | Done | Counter "n / total". |
| Frameless quick view | A borderless full-size view for a quick check. | Partial | Preview lives inside the main window. |
| Drag in to import | Drop image files onto the window to add them. | Done | |
| Paste from clipboard | Add an image from the clipboard to the library. | Done | |
| Drag out to other programs | Drag a capture from the gallery into mail, chat or documents. | Missing | |
| Copy to clipboard | Copy a capture from the library. | Done | |
| Rename | Give a capture a new name. | Done | |
| Format change by renaming | Changing the extension when renaming converts the file. | Missing | |
| Delete to recycle bin | Remove captures recoverably. | Done | |
| Open capture folder | Open the folder in the file manager. | Done | |
| Open with another program | Hand a capture to an external application. | Done | |
| Combine images | Join selected images side by side or stacked. | Done | |
| Automatic cleanup | Keep only the newest N captures, or keep everything. | Done | `keep_last` in the configuration. |
| Configurable capture folder | Choose where captures are stored. | Done | Configuration file. |
| Several capture folders | Separate collections with own name and icon; add existing folders. | Missing | |
| Move between folders | Move captures from one collection to another. | Missing | Depends on several capture folders. |
| Batch processing | Recompress, resize, apply effects or rename many files in one go. | Missing | |
| Cloud folder sync (optional) | Keep a capture folder in sync with a cloud-synced folder. | Missing | Optional; can largely be done by pointing the capture folder at a synced folder. |

## 4. Image editor

| Feature | What it does | ScreenCraft status | Notes |
|---|---|---|---|
| Editable objects | Annotations stay separate objects and can be changed after reopening. | Done | Project data kept next to the image in an own open format. |
| Undo and redo | Step back and forward through changes. | Done | Ctrl+Z / Ctrl+Y. |
| Select, move, delete objects | Pick an object, move it or remove it. | Done | |
| Resize, duplicate and restyle objects | Scale an object with handles, copy it, change colour or width afterwards. | Partial | Restyling a selected object works; scaling handles and copy/paste of objects are missing. |
| Colour palette and stroke width | Choose colour and line thickness for tools. | Done | Fixed palette plus width slider. |
| Zoom | Zoom in and out of the image while editing. | Done | Ctrl+scroll, fit, 100 %. |
| Arrow | Draw an arrow to point at something. | Done | |
| Line | Draw a straight line. | Done | |
| Rectangle | Draw a rectangle frame. | Done | |
| Ellipse | Draw an ellipse or circle. | Done | |
| Text | Place text, optionally on a filled background. | Done | Size and background option. |
| Speech bubble / callout | Text inside a bubble with a pointer tail. | Missing | |
| Numbered steps | Place automatically counted step markers, optionally joined by connectors. | Partial | Automatic counting works; connectors are missing. |
| Highlighter | Semi-transparent marker to draw attention. | Done | |
| Blur / pixelate | Hide sensitive content in a region, with adjustable strength. | Partial | Pixelation with a fixed block size; no strength levels, no smooth blur. |
| Freehand | Draw freely with the mouse. | Done | |
| Polygon | Draw a shape from several clicked points. | Missing | |
| Brackets | Draw curly brackets to group areas. | Missing | |
| Magnifier object | Insert an enlarged copy of a detail as an annotation. | Missing | |
| Stamps and inserted images | Place symbols or own images on the capture. | Missing | ScreenCraft would need its own graphics. |
| Crop | Cut the image to a smaller area. | Done | |
| Rotate and flip | Turn or mirror the image. | Missing | |
| Cut out a strip | Remove a horizontal or vertical band and close the gap. | Missing | Useful for long captures. |
| Resize image and canvas | Change image size or enlarge the canvas, fixed or automatic. | Missing | |
| Border | Add a frame around the image. | Missing | |
| Drop shadow | Add a shadow behind the image. | Missing | |
| Rounded corners | Round off the image corners. | Missing | |
| Torn edge | Make one or more edges look torn. | Missing | |
| Reflection | Add a mirrored fade below the image. | Missing | |
| Grayscale | Turn the image grey, e.g. to emphasize a coloured detail. | Missing | |
| Watermark | Stamp a text or logo onto images. | Missing | |
| Tool presets | Save own style presets for tools. | Missing | |
| Snapping and alignment | Objects snap to each other and align neatly. | Missing | |
| Automatic saving | Edits are saved without explicit action. | Missing | Save happens on Ctrl+S. |
| Save and copy in one step | One action saves the result and puts it on the clipboard. | Done | Ctrl+S. |
| Save as | Save the edited image under a new name or format. | Done | |
| Previous / next image | Move to the neighbouring capture without leaving the editor. | Missing | |
| Replace base image | Swap the underlying screenshot but keep the annotations. | Missing | |
| Automatic detection of sensitive data | Find and blur e-mail addresses, card numbers, IP addresses, keys and similar text. | Missing | Needs OCR first. |
| Background removal | Cut the main subject out of its background, offline. | Missing | Low priority. |
| AI image changes | Change an image by a text instruction via an online AI service. | Later | Conflicts with the no-network principle; only as an opt-in. |
| Edit metadata | View or change image metadata. | Missing | |

## 5. Export and output

| Feature | What it does | ScreenCraft status | Notes |
|---|---|---|---|
| PNG, JPEG, BMP, TIFF, WebP | Save captures in common image formats. | Done | WebP lossless; JPEG quality configurable. |
| GIF and JPEG XL | Save in further image formats. | Missing | |
| Clipboard | Put the image on the clipboard automatically or on demand. | Done | |
| Automatic file naming | Files are named from date and time without asking. | Done | `SC_<timestamp>.png`. |
| Custom naming pattern | Define your own file name pattern. | Missing | Fixed scheme. |
| Document generator: HTML | Build a guide page from selected images. | Done | Title plus numbered images. |
| Document generator: layout and text | Reorder images, add a description per image, use templates, landscape pages and page breaks. | Partial | Order follows the selection; no per-image text, templates or page options. |
| Document generator: PDF | Output the guide as PDF. | Missing | |
| Document generator: Word | Output the guide as an editable word-processor document. | Missing | |
| Document generator: animated GIF | Output the image sequence as an animation. | Missing | |
| Print | Print captures or edited images. | Missing | |
| E-mail | Open a new mail with the capture attached. | Missing | |

## 6. Sharing to non-social destinations (optional)

| Feature | What it does | ScreenCraft status | Notes |
|---|---|---|---|
| FTP / SFTP upload | Send captures to an own server. | Missing | Optional. |
| Copy to a network or local folder | Copy captures to a second location automatically. | Missing | Optional. |
| Own script | Run a user script with the capture as input. | Missing | Optional; simple and flexible. |
| Cloud drives | Upload to common cloud file storage services. | Missing | Optional; needs accounts and network access. |
| Object storage and image CDN | Upload to bucket-style storage or an image hosting service for developers. | Missing | Optional. |
| Note-taking apps | Send captures into a note service. | Missing | Optional. |
| Issue tracker | Attach captures to tasks in an issue tracking service. | Missing | Optional. |
| Link to clipboard after upload | After uploading, the resulting link is copied. | Missing | Optional; depends on uploads. |
| Share history | List of past uploads with their links. | Missing | Optional. |
| Vendor's own cloud | Upload to the vendor's hosted service. | Excluded | Vendor service (X-03). |
| Public image hosting | Upload to a public image hosting site. | Excluded | Classification open (OQ-05). |

Social media upload and share targets: excluded by scope.

## 7. Video recording (planned for later)

The whole group is postponed. It is listed in full so that nothing is lost when it is picked up again.

| Feature | What it does | ScreenCraft status | Notes |
|---|---|---|---|
| Recording region | Choose and resize the area to record, dim the rest, show a control bar. | Later | |
| Start, pause, stop | Control the recording by key, button or menu. | Later | |
| MP4 recording | Record into a compact, widely supported format. | Later | |
| Audio | Record microphone and system sound with separate levels and a meter. | Later | |
| Sound normalization | Even out the volume. | Later | |
| Webcam overlay | Show the camera image, optionally with blurred or replaced background. | Later | |
| Zoom around the pointer | Follow and enlarge the pointer area during recording. | Later | |
| Click effects | Make mouse clicks visible in the video. | Later | |
| Preview and trim | Check the recording, cut start and end, export a single frame. | Later | |
| Mute and speed | Remove sound or change playback speed. | Later | |
| Output formats | Convert to MKV, GIF, APNG, animated WebP, WMV, OGV, WEBM. | Later | Original kept, repeated conversion without loss. |
| GIF export | Turn a short recording into an animated GIF. | Later | |
| Join videos | Combine recordings with the same size and codec. | Later | |
| Subtitles and transcript | Generate and edit subtitles, store them in the file and separately. | Later | |
| High resolution and frame rate | 4K at 60 frames per second, efficient codec. | Later | |
| Automatic blurring in video | Hide sensitive data in recordings automatically. | Later | |
| Crash recovery | Rescue a recording after an unexpected stop. | Later | |
| HTML page with video | Publish a recording embedded in a web page. | Later | |
| Video hotkeys | Shortcuts for new region, last region, webcam and zoom. | Later | |

## 8. Mobile device capture

| Feature | What it does | ScreenCraft status | Notes |
|---|---|---|---|
| Android screenshot over USB | Take a screenshot of a connected Android device (developer mode required), several devices supported. | Missing | Low priority. |
| Android screen recording | Record the screen of a connected device. | Later | Part of the video group. |

## 9. OCR, colour picker and other tools

| Feature | What it does | ScreenCraft status | Notes |
|---|---|---|---|
| Colour picker | Read the colour under the pointer and copy its value. | Done | `C` during capture copies the hex value. |
| Text recognition (OCR) | Select a screen area, recognize its text in a chosen language, edit and copy it. | Missing | Windows has a built-in OCR engine that could be used offline. |
| Translation of recognized text | Send OCR text to an online translator. | Missing | Optional; needs network access. |
| QR code reading | Read a QR code in a capture and copy the text or open the link. | Done | |
| Barcode reading | Read classic 1D barcodes. | Missing | Only QR codes are decoded. |

## 10. Settings

| Feature | What it does | ScreenCraft status | Notes |
|---|---|---|---|
| Settings via configuration file | Basic values are set in a commented text file instead of a dialog. | Done | Created with explanations on first start; restart needed. |
| Hotkey assignment | Change or disable shortcuts. | Done | Configuration file. |
| Capture defaults | Pointer on/off, delay, JPEG quality, cleanup, capture folder. | Done | Configuration file. |
| Settings dialog | Full graphical settings window. | Excluded | User decision (X-09). |
| Settings export and presets | Save and transfer a complete setup. | Excluded | Part of X-09. |
| Advanced options | Fine-tuning for scrolling capture, GPU use, editor, clipboard and printing. | Missing | Add values only as the features arrive. |
| Administrator policies | Let administrators turn features off centrally. | Missing | Low priority; boundary with X-09 open (OQ-18). |
| Interface languages | Choose among many interface languages. | Missing | English only. |
| Licensing, updates, usage statistics | Edition unlock, forced updates, data sent to the vendor. | Excluded | Not part of the user goal (X-04, X-05). |

## Summary

| Group | Done | Partial | Missing | Later | Excluded | Total |
|---|---|---|---|---|---|---|
| 1. Image capture | 12 | 0 | 11 | 0 | 0 | 23 |
| 2. Hotkeys, tray, background | 8 | 3 | 2 | 0 | 1 | 14 |
| 3. Workspace and library | 16 | 1 | 6 | 0 | 0 | 23 |
| 4. Image editor | 15 | 3 | 23 | 1 | 0 | 42 |
| 5. Export and output | 4 | 1 | 7 | 0 | 0 | 12 |
| 6. Sharing (optional) | 0 | 0 | 9 | 0 | 2 | 11 |
| 7. Video recording | 0 | 0 | 0 | 19 | 0 | 19 |
| 8. Mobile device capture | 0 | 0 | 1 | 1 | 0 | 2 |
| 9. OCR, colour picker, tools | 2 | 0 | 3 | 0 | 0 | 5 |
| 10. Settings | 3 | 0 | 3 | 0 | 3 | 9 |
| **Total** | **60** | **8** | **65** | **21** | **6** | **160** |

## Suggested next steps

Ordered by value for the main workflows (capture, mark up, pass on) and by effort.

1. **Child window and control detection with active-window preselection.** Detect sub-windows and UI elements (child windows, then UI Automation elements) under the pointer, highlight the focused window first and allow narrowing to smaller parts. This is the most visible gap in daily use of capture mode.
2. **Drag out of the library.** Dragging a capture straight into mail, chat or a document is the fastest way to pass it on.
3. **Scrolling capture.** Long pages and lists are a core use case; stitching code already exists.
4. **Editor: callout, resize/duplicate objects, blur strength, step connectors.** Closes the most noticeable gaps in the annotation toolset.
5. **Editor: border, shadow, rotate, resize image.** Common finishing touches for documentation images.
6. **OCR via the built-in Windows engine.** Offline, no extra download, and the basis for automatic detection of sensitive data later.
7. **PDF output for the document generator, with a description per image.** Turns the existing HTML guide into a shareable document.
8. **Pixel fine adjustment and limit to the monitor under the pointer.** Small changes that make selection more precise on multi-monitor setups.
9. **Print and e-mail.** Simple hand-off paths that need no accounts.
10. **Several capture folders.** Keeps captures for different projects apart.
