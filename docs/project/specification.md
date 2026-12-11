# ScreenCraft 0.1.0 Specification

As of: 2026-11-30. Phase 4 (`specification-builder`).

Each requirement refers to features from [feature-inventory.md](feature-inventory.md), to evidence from [evidence-ledger.md](evidence-ledger.md) or to a product decision from [open-questions.md](open-questions.md). **Certainty** states how well the reference behavior is backed: observed, documented or product decision (PD). Where ScreenCraft deliberately differs, this is stated under **Deviation**.

## Terms

- **Capture folder:** Folder in which ScreenCraft saves captures. Default `Pictures\ScreenCraft`.
- **Capture mode:** Full-screen layer over the frozen screen in which a region, window or screen is chosen.
- **Editing state:** File with the original image and annotations, so that these remain editable later.

## Basic operation

### REQ-01 Background operation with an icon in the notification area (tray)
- Reference: B-01, B-04, OQ-19. Certainty: documented.
- Deviation: The menu contains no capture types (Quick Capture menu excluded).
- Given ScreenCraft is running
  When the user left-clicks the icon in the notification area (tray)
  Then the main window opens.
- Given ScreenCraft is running
  When the user right-clicks the icon
  Then a menu appears with exactly "Open main window" and "Exit".
- Given the main window is open
  When the user closes it
  Then ScreenCraft keeps running in the background and the keyboard shortcuts stay active.
- Given ScreenCraft is already running
  When it is started a second time
  Then the second instance exits and the first one shows its main window.
- ScreenCraft does not need administrator rights.

### REQ-02 Global keyboard shortcuts
- Reference: B-02, OQ-14, OQ-18. Certainty: documented; key assignment is PD.
- Default: Ctrl+Alt+S region, Ctrl+Alt+F full screen, Ctrl+Alt+R last region, Ctrl+Alt+W main window.
- Given ScreenCraft is running and any program has the focus
  When the user presses a configured shortcut
  Then the corresponding action starts.
- Given a shortcut is already taken by another program
  When ScreenCraft starts
  Then the main window reports the affected shortcut, and the other shortcuts work.

### REQ-03 Configuration file instead of a settings dialog
- Reference: OQ-18, X-09. Certainty: PD.
- Given there is no `config.toml`
  When ScreenCraft starts
  Then it creates `%APPDATA%\ScreenCraft\config.toml` with all default values and explanatory comments.
- Given the file contains an invalid value
  When ScreenCraft starts
  Then it uses the default for this value and shows a notice with the error in the main window.
- Configurable: capture folder, keyboard shortcuts, mouse pointer in captures, show main window after capture, number of captures to keep, JPEG quality, delay in seconds.

## Capture

### REQ-04 Capture a region
- Reference: C-01, C-02, C-16, OBS-01, OBS-02. Certainty: observed.
- Given the user starts a region capture
  When capture mode appears
  Then it shows the frozen, dimmed screen under the mouse pointer, a crosshair, a magnifier with coordinates and dimensions, and a short help text.
- Given capture mode is active
  When the user drags a rectangle and releases
  Then exactly this region is captured in physical pixels, and the mode ends.
- Given capture mode is active
  When the user presses Esc or right-clicks
  Then the mode ends without a capture.
- Given a rectangle is smaller than 2 × 2 pixels
  When the user releases
  Then this counts as a click (REQ-05).
- Deviation: Captures spanning multiple screens are not available in 0.1.0.

### REQ-05 Window or screen by click
- Reference: C-01. Certainty: documented.
- Given capture mode is active
  When the mouse pointer is over a visible window
  Then its frame is highlighted.
- Given a window is highlighted
  When the user clicks
  Then the visible part of this window is captured.
- Given there is no window under the mouse pointer, only the desktop
  When the user clicks
  Then the whole screen is captured.

### REQ-06 Full screen
- Reference: C-03. Certainty: documented.
- Given ScreenCraft is running
  When the user triggers the full-screen capture
  Then the whole screen under the mouse pointer is captured without capture mode.

### REQ-07 Repeat last region
- Reference: C-04. Certainty: documented.
- Given there has already been a region or window capture in this session
  When the user triggers "last region"
  Then the same rectangle in screen coordinates is captured again without capture mode.
- Given there has been none yet
  When the user triggers "last region"
  Then a normal region capture starts instead.

### REQ-08 Delayed capture
- Reference: C-06. Certainty: documented.
- Given the main window is open
  When the user chooses "Region with delay"
  Then the main window closes, and after the configured time (default 3 s) the region capture starts.

### REQ-09 Mouse pointer in the capture
- Reference: C-05, OBS-01. Certainty: observed.
- Given capture mode is active
  When the user presses M
  Then it toggles whether the mouse pointer is included in the capture. The initial value comes from the configuration (default: off).

### REQ-10 After the capture
- Reference: B-05, C-08, OBS-03, OBS-04. Certainty: observed.
- Deviation: own naming scheme `SC_JJJJ-MM-TT_hh-mm-ss.png` (from 0.2; previously `ScreenCraft_…`, still recognized), with a counter if names collide.
- Given a capture is complete
  Then it is stored as a PNG in the capture folder, the image is on the clipboard, and the main window appears with the new capture selected (can be turned off).

### REQ-11 Color picker
- Reference: C-10. Certainty: documented.
- Given capture mode is active
  When the user presses C
  Then the color of the pixel under the mouse pointer is put on the clipboard as `#RRGGBB`, and the mode ends without an image capture.

## Main window

### REQ-12 Show and manage captures
- Reference: W-01, W-02, W-04, W-05, W-09. Certainty: documented.
- Given the capture folder contains images
  When the main window is open
  Then it shows thumbnails with file names, newest first.
- Given the user types into the filter field
  Then only captures whose name contains the text are shown, ignoring upper and lower case.
- For the selected captures there are: Edit (also double-click), Copy, Delete to the recycle bin (Del), Rename (F2), Save as, Open folder, Open with default program and Large view.
- Given the user renames a file to an existing name
  Then nothing is overwritten, and an error message appears.

### REQ-13 Bringing images in
- Reference: W-03. Certainty: documented.
- Deviation: Dragging images out by drag and drop follows in a later version. Until then there are Copy and Open folder.
- Given the clipboard contains an image
  When the user presses Ctrl+V in the main window
  Then it is saved as a new capture.
- Given the user drags image files into the main window
  Then they are copied into the capture folder.

### REQ-14 Automatic cleanup
- Reference: W-06. Certainty: documented.
- Deviation: The default is "keep everything" (value 0), so nothing is deleted unexpectedly.
- Given `keep_last` is greater than 0
  When a new capture is saved
  Then the oldest ScreenCraft captures beyond this number are moved to the recycle bin. Other files remain untouched.

### REQ-15 Joining images
- Reference: W-10. Certainty: documented.
- Deviation: Images of different sizes are allowed and are aligned left or top on a white background.
- Given at least two images are selected
  When the user chooses "Vertically" or "Side by side"
  Then a new image is created in the capture folder; the sources remain unchanged.

### REQ-16 Read QR code
- Reference: C-13. Certainty: documented.
- Deviation: The code is read from a selected capture, not in a dedicated capture mode.
- Given a capture contains a QR code
  When the user chooses "Read QR code"
  Then the content is shown and copied to the clipboard. If it is an http or https address, ScreenCraft offers to open it.
- Given no QR code is found
  Then a notice appears.

### REQ-17 Document from images
- Reference: D-01. Certainty: documented.
- Deviation: 0.1.0 only creates HTML. PDF and DOCX follow later.
- Given several images are selected
  When the user chooses "Create document" and enters a title
  Then a folder is created in the capture folder with `index.html` and copies of the images in the chosen order, each with its file name as a heading.

## Editor

### REQ-18 Annotation tools
- Reference: E-02, E-03, E-04, E-05, E-09, E-10, OBS-06, OBS-07. Certainty: documented, partly observed.
- Deviation: own design, no template selection, own icons.
- Tools: Select, Arrow, Line, Rectangle, Ellipse, Text, Step number, Highlight, Blur, Freehand.
- Given a drawing tool is selected
  When the user drags on the image
  Then an object is created with the current color and stroke width.
- Given the Step number tool is selected
  When the user clicks several times
  Then circles with consecutive numbers are created, starting at 1 or at the next free number.
- Given the Blur tool is selected
  When the user drags a region
  Then this region is pixelated so strongly that text in it is unreadable.
- Given the Text tool is selected
  When the user clicks and types
  Then the text appears at that position, optionally with a background fill.

### REQ-19 Editing objects
- Reference: E-01, E-08. Certainty: documented.
- Given the Select tool is active
  When the user clicks an object
  Then it is selected and can be moved, deleted with Del, and changed in color and stroke width.
- Given the user has made changes
  When they press Ctrl+Z or Ctrl+Y
  Then changes are undone or redone step by step.

### REQ-20 Cropping
- Reference: E-06. Certainty: documented.
- Given the Crop tool is selected
  When the user drags a rectangle and confirms
  Then the image is cropped to this rectangle; objects stay at their image position. This can be undone.

### REQ-21 Saving
- Reference: E-07, E-01, X-07. Certainty: documented; format is PD.
- Given the user chooses "Save and copy"
  Then the image with all objects is written to the original file and copied to the clipboard, and the editor closes.
- Given an image was edited with ScreenCraft
  When it is opened in the editor again
  Then all objects can be changed individually. For this, the original image and the objects are stored in the `.screencraft` subfolder of the capture folder, as PNG and JSON.

### REQ-22 Save as in other formats
- Reference: W-05. Certainty: documented.
- Formats: PNG, JPEG, BMP, TIFF, WebP (lossless). GIF, JPEG XL, PDF and DOCX follow later.
- Given the user chooses "Save as" and a format
  Then a file is written in this format that can be opened again and has the same dimensions.

## Not in 0.1.0

Scrolling capture (C-07), OCR (C-11, C-12), browser extension (C-14), HDR (C-15), printing (C-17, E-19), dragging out by drag and drop, multiple capture folders (W-07, W-08), batch processing (W-11, W-12), cloud sync (W-13), magnifier, brackets, stamps, effects, watermark, resize, cut out (E-11 to E-16, E-20 to E-25), PDF and DOCX documents (D-01, D-02), email and file transfer (S-02 to S-07), Android (A-01), command line (B-06), multiple languages (B-07), autostart (B-03).

## Traceability

| Requirement | Features | Evidence / Decision | Test |
|---|---|---|---|
| REQ-01 | B-01, B-04 | DOC-H §6.1, OQ-19 | manual T-01 |
| REQ-02 | B-02 | DOC-H §6.5, OQ-14 | `config` unit tests, manual T-02 |
| REQ-03 | — | OQ-18 | `config` unit tests |
| REQ-04 | C-01, C-02, C-16 | OBS-01, OBS-02 | `geometry` unit tests, manual T-03 |
| REQ-05 | C-01 | DOC-H §7.1 | manual T-04 |
| REQ-06 | C-03 | DOC-H §7.2 | manual T-05 |
| REQ-07 | C-04 | DOC-H §7.3 | manual T-06 |
| REQ-08 | C-06 | DOC-F | manual T-07 |
| REQ-09 | C-05 | OBS-01, DOC-H §7.1 | manual T-03 |
| REQ-10 | B-05, C-08 | OBS-03, OBS-04 | `naming` unit tests, manual T-03 |
| REQ-11 | C-10 | DOC-H §7.6 | `color` unit test |
| REQ-12 | W-01, W-02, W-04, W-05, W-09 | DOC-H §10, §11 | `workspace` unit tests |
| REQ-13 | W-03 | DOC-H §10.3, §11.1 | `workspace` unit tests |
| REQ-14 | W-06 | DOC-H §10.4 | `workspace` unit tests |
| REQ-15 | W-10 | DOC-H §11.1 | `stitch` unit tests |
| REQ-16 | C-13 | DOC-H §7.8 | `qr` unit test |
| REQ-17 | D-01 | DOC-H §14 | `document` unit tests |
| REQ-18 | E-02 to E-05, E-09, E-10 | DOC-H §12.2, OBS-06, OBS-07 | `render` unit tests |
| REQ-19 | E-01, E-08 | DOC-H §12.1, §12.2 | `history` unit tests |
| REQ-20 | E-06 | DOC-H §12.1 | `document` unit tests |
| REQ-21 | E-07, E-01 | DOC-H §12.1, OQ-07 | `project` unit tests |
| REQ-22 | W-05 | DOC-H §11.1 | `export` unit tests |
