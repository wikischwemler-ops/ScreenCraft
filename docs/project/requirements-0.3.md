# ScreenCraft 0.3 Requirements (work since 0.2.1)

As of: 2026-12-11. Branch `fix/printscreen-hook`, test builds 0.2.2 (not released).

This document collects what was built after release 0.2.1 and states it as testable requirements. It continues the numbering of [specification.md](specification.md) (REQ-01 to REQ-22). The test cases are in [test-plan-0.3.md](test-plan-0.3.md).

**Product rules that apply to all requirements**

- Everything is free. There are no free and paid tiers; features that are paid extras elsewhere are part of ScreenCraft.
- Objects in the editor always stay editable, also after saving and reopening.
- The reference product is only observed in normal use; it is never decompiled or unpacked, and its name, icons and texts are not copied.

**Status legend:** Done = built and tested by hand; Built = built, unit-tested or only partly tested by hand; Open = not built yet.

## Summary of the work

| Area | What was added | Commits |
|---|---|---|
| Installer | Wizard with every page, how-to animation, own artwork, all options checked, closes a running ScreenCraft | bad8e4f, b7a4e60, 92c1525 |
| Shortcuts | Robust PrintScreen hook, re-hooking, key-up-only presses, diagnosis log | bad8e4f, 7dbf6fd |
| Settings | Settings window with assignable shortcuts, folders, options, JSON export/import; readable contrast | b9a289b, 6f9a980 |
| Editor objects | Select, move, resize, rotate, copy/paste, context menu, double-click to edit text, kept editable | 5aaa213, 6f9a980 |
| Designer tools | Rounded rectangle, speech bubble, magnifier, spotlight, soft blur, highlighter pen; per-object style; text options; guides; image effects | 6f9a980 |
| Design presets | Numbered presets per tool group, keys 1-9, add and remove | 7dbf6fd, f386e55 |
| Step circles | Change numbers afterwards, choose the next number, renumber | f386e55 |
| Blur and crop | Strength slider, Crop/Cancel buttons | f386e55 |
| Main window | Docked above the taskbar, undock and move, closes on outside click, "Open after capture" switch | 6f9a980, 7dbf6fd |
| Library | Arrow keys, preview with actions, Show in Explorer, wildcard/regex search, auto refresh, reliable delete | 6f9a980, 7dbf6fd |
| Capture | Hidden main window never appears in the capture | f386e55 |

## Installer

### REQ-23 Installer wizard
- Status: Done.
- Given the user runs the installer
  Then it shows, in this order: welcome, how-to animation, licence, install folder (also on updates), Start menu folder, options (desktop icon, start with Windows; both checked), summary, finish page with "Start ScreenCraft".
- It needs no administrator rights and adds a clean uninstall entry.
- Given ScreenCraft is running during an update
  Then the installer closes it right before copying files, without asking.

## Shortcuts

### REQ-24 Reliable PrintScreen
- Status: Built (needs a long test by the user).
- Given ScreenCraft runs in the background and another program or the desktop is active
  When the user presses PrintScreen
  Then capture mode starts, every time.
- The keyboard hook never waits inside the hook procedure and is installed again every 10 s, so Windows cannot drop it as too slow.
- A key-up without a key-down counts as a press. A capture mode that hangs for more than 30 s does not block the key.
- Presses of shortcut keys (and only those) are written to `%LOCALAPPDATA%\ScreenCraft\hotkeys.log`, limited to 256 KB, so a failure can be traced to "key not received" or "key ignored".

## Settings

### REQ-25 Settings window
- Status: Done.
- Given the user opens Settings (sidebar or tray menu)
  Then the four global shortcuts are shown; each can be changed by pressing the new combination (PrintScreen included) or cleared; a combination already in use is refused.
- Folders for screenshots and screen recordings, capture options and "Start with Windows" can be changed; changes apply at once.
- Settings can be exported and imported as JSON with format and tool version; a newer, unknown format is refused.
- The window is drawn above the dimming layer and is easy to read.

### REQ-26 Help and version information
- Status: Open.
- Given the user wants to know the version or needs help
  Then a Help/About page shows the version, build date, licence, third-party notices, the shortcut list and a link to the documentation.
- Today the version is only shown in the Settings header.

## Main window

### REQ-27 Docked main window
- Status: Done.
- Given ScreenCraft opens its main window for the first time
  Then it sits docked in the bottom right corner above the taskbar.
- Given the window is docked
  When the user drags it
  Then it follows the mouse without shaking and returns to the corner after the mouse is released.
- Given the window is docked
  When the user clicks the desktop or another program
  Then the window closes; opening the editor or capture mode does not close it.
- Given the user clicks the undock button
  Then the window can be moved and resized freely; position, size and the docked state are kept in `window.json` next to the configuration. The dock button puts it back into the corner.
- After closing, the window opens again on the next shortcut, tray click or second start.

### REQ-28 Open after capture
- Status: Done.
- A switch "Open after capture" in the sidebar opens the main window automatically after each capture.
- Given the main window is open and the user clicks Full screen or Last region
  Then the window hides for the capture and comes back with the new image selected.
- Given the main window hides for a capture
  Then it does not appear in the image (no fade animation, 300 ms wait).

## Library

### REQ-29 Browsing and preview
- Status: Done.
- Arrow keys move the selection, Space opens the preview, Enter opens the editor, Del deletes.
- The preview shows the image large with browse arrows and the actions Edit, Copy, Save as and Show in Explorer.
- Every card has quick buttons: Edit, Copy, Save as, Show in Explorer, Delete. The card stays still while the pointer is on its buttons.
- Show in Explorer opens the folder with the file selected.

### REQ-30 Search with wildcards and regular expressions
- Status: Done.
- Plain text matches anywhere in the name, case ignored.
- `*` stands for any text and `?` for one character, e.g. `*11_11*11-15*`.
- `/…/`, or text with regex characters (`^ $ [ ] ( ) | + \ { }`, `.*`, `.+`), is a regular expression, case ignored. An unfinished expression is searched as plain text.
- Escape in the search field clears it and keeps the window open.

### REQ-31 Library follows the folder
- Status: Done.
- Given a file is added to or removed from the capture folder by another program
  Then the library shows the change within about 2 s.
- Delete moves files to the Recycle Bin and retries a file that is locked for a moment.

## Editor: objects

### REQ-32 Objects stay editable
- Status: Done.
- Every object can be selected with the select tool or any drawing tool, moved, resized with grips, deleted, copied, cut and pasted (Ctrl+C/X/V), and moved forward or backward.
- Lines and arrows have end grips; boxes have 8 grips; text scales with a corner grip; boxes and text have a rotation grip (snaps to 15°).
- Double-click on a text or speech bubble edits its text; a click anywhere else or Enter applies it.
- The right-click menu offers Cut, Copy, Paste, Delete, Bring forward, Send backward, Edit text and Design.
- After saving and reopening, all objects are still separate and editable.
- Undo back to the saved state leaves nothing to save.

### REQ-33 Designer tools
- Status: Built (rounded rectangle, speech bubble, blur and pixelate tested by hand).
- Tools and keys: Select V, Arrow A, Line L, Rectangle R, Rounded rectangle U, Ellipse E, Text T, Speech bubble K, Step number N, Highlight area H, Highlighter pen P, Freehand F, Pixelate B, Blur Q, Spotlight O, Magnifier M, Crop X. Each tool shows its name and key as a tooltip.
- Shift draws straight lines (45° steps) and squares, and moves on one axis.
- While moving, objects snap to the image edges and centre and to other objects; guides are shown.

### REQ-34 Object style
- Status: Built.
- Per object: colour, stroke width, opacity, solid/dashed/dotted, drop shadow, fill colour, arrow heads (end, both, open, dot), corner radius, magnifier zoom, round spotlight, rotation.
- Text and speech bubbles: size, font (sans, serif, mono, handwriting), bold, italic, background, frame.
- "Set as default" keeps the current style for new objects while ScreenCraft runs.

### REQ-35 Design presets
- Status: Done.
- Every tool group has numbered presets: arrows and lines, text and speech bubbles, step circles, highlight, ellipse, rectangle, pen.
- A click on a preset or the keys 1-9 apply colour, width and style to the tool and to a selected object of the same group (a line can become an arrow and back).
- When another drawing tool is chosen, keys 1-9 apply to that tool, not to a still selected object of another group.
- × removes a preset (at least one stays); + saves the current style as a new preset (up to 12 per group).
- Presets are kept in `designs.json` next to the configuration.

### REQ-36 Step circles
- Status: Done.
- Double-click on a circle or the Number field changes its number afterwards.
- With the step tool, the number of the next circle can be chosen; "Auto" continues after the highest number.
- "Renumber 1, 2, 3 …" numbers all circles again in the order they were placed.
- Open: circles with a pointer tail, pins and letters instead of numbers.

### REQ-37 Pixelate and blur strength
- Status: Done.
- Pixelate and blur show a Strength slider instead of the stroke width; a higher value gives bigger blocks or a softer blur.
- The strength is kept apart from the stroke width of the other tools.

### REQ-38 Cropping with buttons
- Status: Done. Extends REQ-20.
- Given the user has dragged a crop frame
  Then Crop and Cancel buttons appear below it; Crop, Enter or a double-click inside crops, Cancel or Esc cancels; the area outside is darkened.
- Cropping can be undone.

### REQ-39 Image effects
- Status: Built (border, torn edge and shadow seen in the editor).
- Border with colour and width, round corners, torn edge (bottom, right, both, all sides), drop shadow around the image, watermark text with position and opacity.
- Effects enlarge the canvas where needed; objects keep their position on the image.
- Old edit states without styles or effects still load.

### REQ-40 Keyboard in the editor
- Status: Done.
- Tool keys, Del, Ctrl+Z/Y, Ctrl+S, Ctrl+C/X/V work as soon as no text field has the focus, also right after using a slider.

## Open items

| Item | Requirement |
|---|---|
| Help/About page with version | REQ-26 |
| Step circles with pointer tail, pins and letters | REQ-36 |
| Child window and control detection, active window first | features.md, Image capture |
| Long-term check of PrintScreen by the user | REQ-24 |
| Rotated objects: resize with grips (today only after setting rotation to 0°) | REQ-32 |
