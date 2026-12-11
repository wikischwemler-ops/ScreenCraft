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

## Not observed

All other features, in particular window selection by click, context menus, filter, file actions, tool options, undo, crop, document generator, OCR, QR code and color picker. For these, only the documented state applies, with the confidence given in the feature inventory.
