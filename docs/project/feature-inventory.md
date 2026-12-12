# Feature Inventory

As of: 2026-11-30. Scope refined by the user: social media, video, the settings dialog and the quick-capture menu are excluded (X); everything else is in scope. Priorities only set the order and are a proposal (OQ-03). All entries are written in our own words.

All entries are **documented, not observed**. A first observation attempt on 2026-11-04 was stopped; its partial results are not yet recorded as evidence. Menus are therefore only covered as far as the sources describe them.

## Sources

Retrieved on 2026-11-04.

| Code | Source |
|---|---|
| H§n | Official manual, 2026 edition, 76 pages, section n: the vendor's official website |
| F | Features page: the vendor's official website |
| P | Pricing page: the vendor's official website |
| R240 | Release 2.4.0.0: the vendor's official website |
| R238 | Release 2.3.8.0: the vendor's official website |
| R228 | Release 2.2.8: the vendor's official website |
| RL | Release list: the vendor's official website |
| L | License: the vendor's official website |

## Legend

- **Priority:** P0 essential, P1 important, P2 later, X excluded
- **Platform:** W11 = Windows 11; additions name further requirements
- **Confidence:** High = several or current official sources; Medium = one source or possibly outdated; Low = contradictory or incomplete
- **PRO:** according to the vendor, only in the paid edition (applies to the reference product only; ScreenCraft has no tiers)

## Basic operation

| ID | Feature | User goal | Prio | Platform | Evidence | Confidence |
|---|---|---|---|---|---|---|
| B-01 | Runs in the background with an icon in the notification area (tray); left-click opens the main window, right-click shows actions; boundary with the quick-capture menu open (OQ-19) | always ready | P0 | W11 | H§6.1, F | High |
| B-02 | Global keyboard shortcuts; whether they can be changed is settled by OQ-18 | capture without detours | P0 | W11 | H§6.5, H§16 | High |
| B-03 | Start automatically with Windows | available immediately | P1 | W11 | H§6.1 | Medium |
| B-04 | No administrator rights needed | use on managed PCs | P0 | W11 | H§3 | Medium |
| B-05 | Automatic saving to the capture folder with a file name made from date and time; whether folder and name can be changed is settled by OQ-18 | no thinking about where to save | P0 | W11 | H§6.2, H§7.5 | High |
| B-06 | Command line for image capture with region and target file (video parts excluded) | automation | P2 | W11 | H§4.2 | Medium |
| B-07 | Multilingual interface (vendor: 22 languages) | use in one's own language | P2 | W11 | F | Medium |
| B-08 | Export and preset settings | transfer a setup | X | W11 | H§4.4.2 | Medium |
| B-09 | Run without installation | use without setup | P2 | W11 | F, RL, R240 | Low |
| B-10 | Policies for administrators to turn off features; whether covered by the settings exclusion is settled by OQ-18 | central control | P2 | W11 | H§4.4.3, P (PRO) | Medium |

## Image capture

| ID | Feature | User goal | Prio | Platform | Evidence | Confidence |
|---|---|---|---|---|---|---|
| C-01 | One capture mode for region, window, part of a window and full screen; the screen is frozen, detected areas are highlighted | one shortcut for everything | P0 | W11 | H§7.1, F | High |
| C-02 | Magnifier with size readout, fine adjustment with arrow keys, zoom with the mouse wheel | pixel-exact selection | P0 | W11 | H§7.1, F | High |
| C-03 | Capture the full screen directly | quick capture of everything | P0 | W11 | H§7.2 | High |
| C-04 | Repeat the last region | same image bounds | P0 | W11 | H§7.3 | High |
| C-05 | Show or hide the mouse pointer | show or hide the pointer | P0 | W11 | H§7.1, H§16, F | High |
| C-06 | Delayed capture | capture context menus | P1 | W11 | F | Medium |
| C-07 | Scrolling capture with live preview, in any direction, finish or restart | long content in one image | P1 | W11 | R240, H§7.4 (older) | High |
| C-08 | Steps after capture: optionally resize, effects, watermark; then capture folder and clipboard | consistent results | P1 | W11 | H§7.5 | Medium |
| C-09 | Store the origin, such as the URL of the captured web page; off by default | keep context | P2 | W11 | H§7.5, H§16 | Medium |
| C-10 | Color picker, value to the clipboard (PRO) | take a color | P1 | W11 | H§7.6, P | High |
| C-11 | Text from a screen region via OCR, language selectable, edit and copy the result (PRO) | take text | P1 | W11 | H§7.7, P, F | High |
| C-12 | Translation of the OCR result via an online service | understand foreign text | P2 | W11 + Internet | H§7.7 | Medium |
| C-13 | Read QR codes and barcodes; open URL or copy text (PRO) | read codes without a phone | P1 | W11 | H§7.8, F | Medium |
| C-14 | Browser extension for full web pages | capture a whole web page | P2 | W11 + Chrome | H§7.4.1, F | Medium |
| C-15 | Support for HDR displays (PRO) | correct colors | P2 | W11 | P, RL | Medium |
| C-16 | Capture only the display under the mouse pointer, otherwise across several displays | multi-monitor use | P1 | W11 | H§16 | Medium |
| C-17 | Print automatically after capture, clipboard only without a file | special workflows | P2 | W11 | H§16 | Medium |

## Video capture and video editing

Excluded on 2026-11-30 (X-08); the user lifted the exclusion on 2026-12-12. Requirements and stages: [video-requirements.md](video-requirements.md). Observations: OBS-V01 to OBS-V12.

| ID | Feature | User goal | Prio | Platform | Evidence | Confidence |
|---|---|---|---|---|---|---|
| V-01 | Select a region, resize it, dim the rest, show a toolbar | prepare recording | P0 | W11 | H§8.1, H§8.2 | High |
| V-02 | Start, pause, stop by key, button or menu | control recording | P0 | W11 | H§8.6 | High |
| V-03 | Recording as MP4 | small, common files | P0 | W11 | R238, F, P | High |
| V-04 | Microphone and system sound with separate volume, level meter | include sound | P0 | W11 | H§8.3, R238, R240 | High |
| V-05 | Preview after recording, trim start and end, export a single frame | check the result | P1 | W11 | H§8.8, H§13.1, F | High |
| V-06 | Choose formats and sizes: MP4, MKV (AV1), GIF, APNG, animated WebP, WMV, OGV, WEBM | pick the right output | P1 | W11 | H§8.8 | Medium |
| V-07 | Original is kept, repeated conversion without quality loss | no losses | P1 | W11 | H§8.9 | Medium |
| V-08 | Mute, change speed | post-processing | P1 | W11 | F | Medium |
| V-09 | Webcam overlay, blur or replace background | show the speaker | P2 | W11 + Webcam | H§8.4, R238, R240 | Medium |
| V-10 | Zoom around the mouse pointer during recording | show details | P2 | W11 | H§8.5 | Medium |
| V-11 | Click effects during recording | make actions visible | P2 | W11 | H§8.2 | Medium |
| V-12 | Join videos, same resolution and same codec (PRO) | one result | P3 | W11 | H§8.10, P | High |
| V-13 | Generate subtitles and transcript, edit text and timings, store in the MP4 and as a file (PRO) | make video accessible | P3 | W11 | R238, H§8.11 (older), P | High |
| V-14 | 4K at 60 frames per second, HEVC (PRO) | high quality | P1 | W11 | P, R228 | High |
| V-15 | Automatic blurring of sensitive data in video (PRO) | privacy | P3 | W11 | F, P | Medium |
| V-16 | Recover a recording after a crash | no data loss | P3 | W11 | R238 | Medium |
| V-17 | Normalize sound | even volume | P2 | W11 | R240 | High |
| V-18 | Output as an HTML page with embedded video | publish on the web | P3 | W11 | H§8.9 | Low |

## Main window and file management

| ID | Feature | User goal | Prio | Platform | Evidence | Confidence |
|---|---|---|---|---|---|---|
| W-01 | Thumbnails of all captures, action buttons | overview | P0 | W11 | H§10.1, F | High |
| W-02 | Filter by typing | find a capture | P0 | W11 | H§10.2 | Medium |
| W-03 | Drag & drop out and in, paste from the clipboard | hand over to other programs | P0 | W11 | H§10.3, H§11.1, F | High |
| W-04 | Actions: delete to the recycle bin, rename, copy, print, open folder, open with | manage files | P0 | W11 | H§11.1, H§11.1.1–3, F | High |
| W-05 | Save as in other formats (see the Formats table) | choose a format | P0 | W11 | H§11.1, H§15.1 | High |
| W-06 | Automatically clean up old files or keep everything | disk space | P1 | W11 | H§10.4 | Medium |
| W-07 | Several capture folders, own name and icon, add an existing folder via drag & drop (PRO) | separate captures | P1 | W11 | H§10.5, P, F | High |
| W-08 | Move media between capture folders | re-sort captures | P1 | W11 | H§11.1.3 | Medium |
| W-09 | Frameless quick view | quick check | P1 | W11 | H§11.1 | Medium |
| W-10 | Join images of the same size side by side | comparisons and sequences | P1 | W11 | H§11.1 | Medium |
| W-11 | Batch processing: recompress, sequential renaming, size and effects | many files at once | P2 | W11 | H§11.1 | Medium |
| W-12 | Changing the file extension when renaming converts the format | quick format change | P2 | W11 | H§11.1.2 | Medium |
| W-13 | Sync a capture folder with a cloud folder (vendor: Dropbox, Google Drive, OneDrive) | collaboration | P2 | W11 + Account | H§10.6 | Medium |

## Image editor

| ID | Feature | User goal | Prio | Platform | Evidence | Confidence |
|---|---|---|---|---|---|---|
| E-01 | Vector-based editing, objects stay editable, undo and redo | adjust annotations later | P0 | W11 | H§12, H§12.1, F | High |
| E-02 | Tools arrow, rectangle, ellipse, text | mark spots | P0 | W11 | H§12.2, F | High |
| E-03 | Numbered steps with automatic counting and optional connector | explain procedures | P0 | W11 | H§12.2, F | High |
| E-04 | Blur in levels | hide data | P0 | W11 | H§12.2 | High |
| E-05 | Highlight | draw attention | P0 | W11 | H§12.2, F | Medium |
| E-06 | Crop and rotate | adjust the section | P0 | W11 | H§12.1 | High |
| E-07 | Save and copy in one action | finish quickly | P0 | W11 | H§12.1, H§7.5 | High |
| E-08 | Select, move, scale, copy, delete objects | normal editing | P0 | W11 | H§12.2, H§12.1 | High |
| E-09 | Speech bubble and text box with fill | explanations in the image | P1 | W11 | H§12.2, F | High |
| E-10 | Polygon, freehand, brackets | free marking | P1 | W11 | H§12.2 | Medium |
| E-11 | Magnifier with zoom factor | emphasize a detail | P1 | W11 | H§12.2 | Medium |
| E-12 | Insert stamps and own images; ScreenCraft needs its own graphics | add symbols | P1 | W11 | H§12.2, RL | High |
| E-13 | Cut out a region, move the parts together | shorten long images | P1 | W11 | H§12.1 | Medium |
| E-14 | Resize, canvas fixed or automatic | adjust dimensions | P1 | W11 | H§12.1 | Medium |
| E-15 | Effects: border, rounded corners, torn edge, reflection, shadow, grayscale, rotation (some PRO) | enhance images | P1 | W11 | H§12.1, F, P | High |
| E-16 | Watermark (PRO) | labeling | P2 | W11 | H§7.5, P | Medium |
| E-17 | Own presets for tool properties | consistent style | P1 | W11 | H§12.2 | Medium |
| E-18 | Previous and next image, full screen, open other images | work through quickly | P1 | W11 | H§12.1, H§12.5, H§12.7 | Medium |
| E-19 | Print, edit metadata | output and upkeep | P2 | W11 | H§12.1 | Medium |
| E-20 | Replace the base image, keep annotations (PRO) | same explanation for a new version | P2 | W11 | H§12.3 | Medium |
| E-21 | Detect and blur sensitive data, for example email addresses, card numbers, IP addresses, API keys (PRO) | protect data | P2 | W11 | H§12.4, P, R228 | High |
| E-22 | Automatic alignment and snapping | tidy arrangement | P1 | W11 | H§16 | Medium |
| E-23 | Automatic saving | avoid data loss | P1 | W11 | H§16, R240 | Medium |
| E-24 | Remove background without an extra download | cut out the subject | P2 | W11 | R240 | High |
| E-25 | Change an image with cloud AI (PRO) | change an image by instruction | P2 | W11 + Internet | H§12.1, F, P | Medium |

## Documents and sharing

| ID | Feature | User goal | Prio | Platform | Evidence | Confidence |
|---|---|---|---|---|---|---|
| D-01 | Document from selected images with title and description, order changeable, output PDF, DOCX, HTML, GIF (PRO) | create a guide quickly | P1 | W11 | H§14, F, P | High |
| D-02 | Template, landscape, page break | control the layout | P2 | W11 | H§14, H§14.2 | Medium |
| S-01 | Save locally or drag | share without a service | P0 | W11 | H§15.1 | High |
| S-02 | Send as an email attachment | share directly | P1 | W11 + Mail program | F, H§6.3 | Medium |
| S-03 | FTP, SFTP, file copy, own script | own infrastructure | P1 | W11 | F, H§4.4.3 | Medium |
| S-04 | Cloud storage: Google Drive, OneDrive, OneNote, Dropbox, Amazon S3, Cloudinary, Evernote | existing accounts | P2 | W11 + Account | F, H§4.4.3, H§6.3 | Medium |
| S-05 | Linear | attach bugs to tasks | P2 | W11 + Account | F, H§4.4.3 | Medium |
| S-06 | Share history with URL | find a link again | P2 | W11 | H§15.2.2 | Medium |
| S-07 | Progress and URL in the clipboard after upload | paste the link immediately | P2 | W11 | H§15.2 | Medium |

## Android

| ID | Feature | User goal | Prio | Platform | Evidence | Confidence |
|---|---|---|---|---|---|---|
| A-01 | Image from an Android device connected via USB, several devices, debug mode required (PRO); video excluded | document mobile apps | P2 | W11 + Android 4.4 or newer | H§9, F, P | High |

## Formats

| Type | Formats | Default | Evidence | Confidence |
|---|---|---|---|---|
| Image | PNG, JPEG, GIF, TIFF, BMP, WebP, JPEG XL | PNG | H§6.4, H§11.1 | High |
| Document | PDF, DOCX, HTML, animated GIF | PDF | H§6.4, H§14 | High |
| Video | excluded (X-08); documented were MP4, MKV (AV1), GIF, APNG, animated WebP, WMV, OGV, WEBM | – | H§6.4, H§8.8 | Medium |
| Subtitles | excluded (X-08); documented was SRT | – | H§8.11 | High |
| Editing state | own open format; the reference product's own file format is not supported | – | H§10.3, product decision | High |

P0 only: PNG and JPEG as export, our own format as editing state.

## Keyboard shortcuts

Documented default assignment. Whether ScreenCraft adopts it is decided in phase 4. Whether shortcuts can be changed is settled by OQ-18. Video shortcuts are excluded.

| Action | Shortcut | Evidence |
|---|---|---|
| Image capture | PrintScreen | H§6.5.1 |
| Video with last region (X) | Ctrl+PrintScreen | H§6.5.1 |
| Open main window | Win+PrintScreen | H§6.5.1 |
| Last region | Shift+PrintScreen | H§6.5.2 |
| Full screen | Ctrl+Alt+Shift+PrintScreen | H§6.5.2 |
| Manual scrolling capture | Win+Shift+PrintScreen | H§6.5.2 |
| Video with new region (X) | Ctrl+Shift+PrintScreen | H§6.5.2 |
| Webcam on/off (X) | Win+F7 | H§8.4 |
| Video zoom on/off (X) | Win+F8 | H§8.5 |

Capture mode, the editor and the main window have further shortcuts (H§7.1, H§10.2, H§10.5, H§11.1, H§12.1, H§12.5).

## Settings

The settings dialog of the reference product is excluded (X-09). H§16 describes advanced settings for audio, scrolling capture, GPU use, editor, main window, video, clipboard, printing and Android. Only basic values that ScreenCraft still needs follow from this, such as keyboard shortcuts, save folder, file name and automatic cleanup. How they are set is settled by OQ-18. Key names are not adopted.

## Excluded

| ID | Feature | Reason | Evidence |
|---|---|---|---|
| X-01 | All social media integrations, for example Facebook and Instagram | User decision | User request; neither service is named as a sharing target in the evaluated sources |
| X-02 | YouTube and Imgur | YouTube drops out with video (X-08); Imgur provisional, classification open (OQ-05) | F, H§4.4.3 |
| X-03 | The vendor's cloud service | Service of the vendor | H§15.2.1 |
| X-04 | License activation, FREE/PRO, branding | Not needed, no replication of license checks | H§5, P |
| X-05 | Forced updates, usage statistics sent to the vendor | Not part of the user goal | L II, privacy policy: the vendor's official website |
| X-06 | Name, logo, icons, stamps, texts | User decision | L V |
| X-07 | The reference product's own file format | Not documented (OQ-07) | H§10.3 |
| X-08 | ~~All video features~~ lifted on 2026-12-12; see the video section | User decision 2026-11-30, lifted 2026-12-12 | User request |
| X-09 | Settings dialog and settings export (B-08); basic values see OQ-18 | User decision 2026-11-30 | User request |
| X-10 | Quick-capture menu; exact boundary open (OQ-19) | User decision 2026-11-30 | User request |
