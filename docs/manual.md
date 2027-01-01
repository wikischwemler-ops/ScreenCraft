Full manual. Short version: [README.md](../README.md)

<p align="center">
  <img src="images/window-editor.png" alt="ScreenCraft editor with arrow, step markers, highlight and speech bubble" width="900">
</p>

<h1 align="center">ScreenCraft</h1>

<p align="center">
  <b>Press PrintScreen. Mark what matters. Share it.</b><br>
  A fast, free screenshot tool for Windows 11, written in Rust.
</p>

<p align="center">
  <a href="https://github.com/wikischwemler-ops/ScreenCraft/releases/latest"><b>⬇ Download the latest version</b></a>
  &nbsp;·&nbsp; Installer &nbsp;·&nbsp; no administrator rights &nbsp;·&nbsp; no account, no cloud, no ads
</p>

---

## Why ScreenCraft?

- **One key, no fuss.** PrintScreen freezes all monitors, a frame shows the window, screen or region under the mouse. Click and it is saved and on the clipboard.
- **Record videos too.** Pick a region, press record, get an MP4 with system sound and microphone. No watermark, no time limit.
- **Explain anything in seconds.** Arrows, numbered steps, highlights, speech bubbles, blur and crop, with ready-made designs one click away.
- **Nothing is final.** Every arrow, marker and text stays editable, even after you close and reopen the image.
- **Fast and light.** Starts in well under half a second; 61 to 77 ms from key press to selection frame. Lives quietly in the tray.
- **Private by design.** Your captures stay in your folder. The only network access is the update check: at most once a day ScreenCraft looks whether a newer release exists (nothing is downloaded), and **Check for updates** (in *About* and the tray menu) when you click it.
- **One-click updates.** *Check for updates* asks GitHub for the newest release, downloads its installer, checks it against `SHA256SUMS.txt` and opens the setup wizard; you click through it yourself. When the daily look finds a newer release, a red badge on *About* says so; nothing is installed without you.
- **Everything is free.** No trial, no pro tier, no watermark.

## Annotate like a pro

<p align="center">
  <img src="images/window-options.png" alt="Drawing options of the step markers" width="900">
</p>

Select any object and its options open right next to it:

- **Step markers** count 1, 2, 3 or A, B, C or i, ii, iii, come as circle, square, pointer or pin, and renumber themselves.
- **Tapered arrows** with a thin tail and a bold head, plus classic, double, open and dot-start arrows.
- **Highlight** areas with see-through colour, or with a classic marker.
- **Speech bubbles, text, rectangles, ellipses, lines and freehand**, each with colour, stroke, opacity, dashes and an adjustable shadow.
- **Curly braces** to group an area: open to any side, with adjustable curvature and a fill that fades out.
- **Blur, pixelate, spotlight and magnifier** to hide details or draw attention.
- **Design presets** for every tool: click a tool twice (or right-click it) and pick a look.
- **Crop, undo and redo, zoom.** Ctrl+S saves and copies, Ctrl+P prints.
- **Editor fits your screen:** it opens completely visible on displays from 13 to 27 inch and comes back into view after a display change.
- **Browse your captures** without leaving the editor: the arrows next to the file name (or Alt+Left / Alt+Right) open the previous or next image.


## Record your screen

Click **Record video** in the main window, choose *Record video …* in the tray menu or press **Ctrl+Shift+PrintScreen**:

- Drag the region to record. It stays adjustable: move it, pull its handles or pick a fixed size (640 × 480 up to 4K, a whole monitor or all monitors) from the bar below it.
- Switch on **system sound** and the **microphone** (with a choice of device) right in the bar, then press the red button.
- While recording, a dashed frame marks the region and a small control window shows the time with **Pause** and **Stop**. Neither appears in the video. A click on the tray icon or the shortcut again also stops.
- **Ctrl+PrintScreen** records the monitor under the mouse at once.
- The video is saved as `SC_YYYY-MM-DD_hh-mm-ss.mp4` (H.264 with AAC sound) next to your images, shows up in the library and plays at once in the built-in player.

<p align="center">
  <img src="images/window-player.png" alt="Built-in player with a subtitle over the video and the subtitle list with place and size sliders" width="900">
</p>

- **Built-in player**: play and pause with sound, drag the two markers on the timeline to keep only a part, then **save it as MP4 or GIF**. **Export picture** saves the frame shown as PNG, **Normalize sound** evens out quiet recordings, **Subtitles** lays your own text over the video for chosen times, at any place and size (sliders, or drag the text in the picture and its corners) (stored next to the video as `.srt` and burned in when you save), **Delete** moves the video to the Recycle Bin. Space plays and pauses, the arrow keys seek.
- In the settings: quality from 12 to 60 frames per second, a 3-second countdown, automatic stop after some minutes, system sound volume and the default microphone.

## Your library, light or dark

<p align="center">
  <img src="images/window-library.png" alt="Library in the light look" width="440">
  &nbsp;
  <img src="images/window-library-dark.png" alt="Library in the dark look" width="440">
</p>

<p align="center">
  <img src="images/window-library-arctic.png" alt="Library in the Arctic theme" width="700">
</p>

![The menu Design](images/window-design.png)
*Light or dark and the colours in one menu, the same in all programs.*

- All captures in one gallery, grouped by day, newest first, with search (wildcards supported).
- Multi-select with a floating action bar: copy, save as PNG, JPEG, BMP, TIFF or WebP, rename, put images side by side or stack them, read QR codes, build an HTML guide.
- **Drag images out** into a folder, the desktop, a mail or a web page (for example an image search). It is always a copy: the original stays in the library.
- Drag & drop or paste images from the clipboard to add them; right-click a capture for more, such as *Show in Explorer*.
- Light or dark look in six colour themes (Graphite, Instrument, Steel blue, Windows 11, Monochrome, Petrol) plus the orange ScreenCraft look. Choose them with **Design** in the main window: a click shows and keeps the choice, `F12` takes the next one. They are in the settings too.
- Three looks as in known editors: **One Dark Pro**, **Harbor** and **Islands**, each light and dark.
- **Flow**: cool, calm grounds and a clear blue. The mark in the list of chapters glides to its new place, a chapter fades in, and switches and cards move softly. When animation effects are off in Windows, everything is at its place at once.
- Six looks from GitCraft: **Mint**, **Blue**, **Gold**, **Coral**, **Plum** and **Nova**, each light and dark.
- **Arctic**: a flat look with round buttons, plain switches and system blue, light and dark. It is not the default.
- ScreenCraft starts light; it can also follow Windows. A look you pick in the settings shows at once; *Save* keeps it, closing without saving brings the old one back.
- The program icon in windows, taskbar and notification area takes the colour of the theme. After *Save* the shortcuts in the Start menu, on the desktop and on the taskbar follow as well.

<p align="center">
  <img src="images/window-library-selection.png" alt="Library with several captures selected and the action bar" width="900">
</p>

## AI assistants (MCP)

`screencraft-mcp.exe` lets AI assistants take captures and work in your library through the [Model Context Protocol](https://modelcontextprotocol.io). It is a single file and uses the storage folder from the ScreenCraft settings.

Download it from the [releases](https://github.com/wikischwemler-ops/ScreenCraft/releases/latest), put it into a folder of your choice and add it once.

The server works with every AI program that supports MCP over stdio. Most take this entry in their MCP configuration:

```json
{"mcpServers": {"screencraft": {"command": "C:\\Tools\\screencraft-mcp.exe"}}}
```

| Program | Where to add it |
|---|---|
| Claude Desktop | Settings, Developer, Edit Config |
| Gemini CLI | `%USERPROFILE%\.gemini\settings.json` |
| GitHub Copilot | `%USERPROFILE%\.copilot\mcp-config.json`, the entry also needs `"type": "stdio", "tools": ["*"]` |
| ChatGPT, Codex | `codex mcp add screencraft -- "C:\Tools\screencraft-mcp.exe"` |
| Claude Code | `claude mcp add --scope user screencraft -- "C:\Tools\screencraft-mcp.exe"` |

Other programs: add an MCP server of type "stdio" with the same command.

| Tool | What it does |
|---|---|
| `list_screens`, `capture` | Shows monitors and windows; captures a monitor, a window or an area |
| `list_captures`, `view_image` | Finds captures and looks at them |
| `annotate` | Arrows, boxes, text, steps, pixelate, spotlight, crop and more; stays editable in ScreenCraft |
| `convert_image`, `read_qr` | Saves a copy in another format; reads QR codes |
| `rename_capture`, `delete_capture` | Only inside the library; deleting moves to the recycle bin |

What the assistant captures or views goes to the provider of the AI. After hiding something with pixelate or blur, the original stays in the hidden folder `.screencraft` beside the image, as it does in the editor.

## How it works

1. **Install** with the installer. ScreenCraft starts in the tray.
2. **Press PrintScreen.** A red frame shows what will be captured: the window or screen under the mouse, or the region you drag, even across monitors. Esc or right-click cancels.
3. The capture is saved as `SC_YYYY-MM-DD_hh-mm-ss.png` and copied to the clipboard. Click the tray icon to open the library and the editor.

In capture mode a full-screen crosshair and a round magnifier with a pixel ruler, the coordinates, the colour and the selection size help you hit the exact pixel. **M** toggles the mouse pointer, **C** copies the colour under it and **H** shows a short key overview. **Enter** captures the marked window. Whatever you see on top is marked as a window of its own: right-click menus, the Start menu, jump lists, notifications and other Windows pop-ups, so a click captures just that part. Windows error boxes ("System error") always stay on top, but they can be captured too: the frame follows the mouse over them and a click on one captures it instead of pressing its buttons. The screen is frozen the moment you press the key, even when the PC is busy.

If another capture tool is running, it may grab the PrintScreen key first. Close it or turn off its PrintScreen handling.

## Settings

Open **Settings** in the main window or the tray menu to assign shortcuts for full screen, last region, the main window and video recording, set the video quality and sound, choose the folders, the capture delay, JPEG quality, automatic clean-up, the look and more. The chapters are listed on the left (Up and Down go through them), and only the chosen one is shown. Settings can be exported and imported as JSON. They are stored in `%APPDATA%\ScreenCraft\config.toml`.

<p align="center">
  <img src="images/window-settings.png" alt="Settings with brightness and colours" width="900">
</p>

## Version and help

Right-click the tray icon and choose **About ScreenCraft** (or click **About** in the side bar of the main window) to see the version, the folders and links to this page and the latest release. **Copy info** puts the version details on the clipboard for a bug report.

## About this project

ScreenCraft is a clean-room rebuild based on the visible behaviour and public documentation of an existing screenshot tool. It contains no third-party code, graphics or text from that product.

## Building

Requires Rust via [rustup](https://rustup.rs) with the toolchain from `rust-toolchain.toml` (`stable-x86_64-pc-windows-gnu`, see ADR-04 and ADR-06 in [docs/project/architecture.md](project/architecture.md)).

```bat
cargo build --release
```

Result: `target\release\ScreenCraft.exe`.

Checks before a merge:

```bat
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Project documents

- [docs/project/scope.md](project/scope.md), [feature-inventory.md](project/feature-inventory.md), [open-questions.md](project/open-questions.md): scope and decisions
- [specification.md](project/specification.md), [architecture.md](project/architecture.md), [implementation-plan.md](project/implementation-plan.md): specification, architecture, plan
- [docs/release/](release/): release notes
- `.claude/skills/`: skills for the individual phases

## Setup for contributors

After cloning, enable the branch name check once:

```bat
tools\setup_git_hooks.bat
```

New branches then use two-level names, e.g. `feat/editor-tools`. Details: [docs/branch-naming-setup.md](branch-naming-setup.md).

## License

MIT, see [LICENSE](../LICENSE). Third-party components and their licence texts: [THIRD-PARTY-LICENSES.txt](../THIRD-PARTY-LICENSES.txt), installed next to the program. After a change of `Cargo.lock`, run `python tools/make_third_party_licenses.py`.
