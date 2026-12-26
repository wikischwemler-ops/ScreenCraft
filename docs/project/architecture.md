# ScreenCraft 0.1.0 architecture

Status: 2026-11-30. Phase 5 (`architecture-mapper`). Based on [specification.md](specification.md).

## Architecture requirements

| Area | Requirement |
|---|---|
| Platform | Windows 11 x64, a single EXE without installation, no administrator rights |
| Performance | Capture mode visible within 0.5 s; the editor stays smooth with images up to 4K |
| Offline | No telemetry. Network only for updates: a quiet look at most once a day whether a newer release exists (red badge on About, no download), and "Check for updates" when the user clicks it (latest-release redirect on GitHub, installer verified by SHA-256) |
| Privacy | Images leave the computer only through user actions (copy, save) |
| Reliability | No panics in normal flows; errors appear as a message in the main window |
| Data | Files in the capture folder belong to the user. Deletion only to the Recycle Bin |

## Modules

```text
ScreenCraft/
├── crates/sc-core      Domain, independent of UI and Windows API
│   ├── config          Read and validate configuration, write default file
│   ├── geometry        Rectangles, normalizing, clamping
│   ├── naming          File names by pattern, collisions
│   ├── document        Annotations, edit state, cropping
│   ├── history         Undo and redo
│   ├── render          Rasterize annotations into an image (tiny-skia, ab_glyph)
│   ├── export          Write formats
│   ├── workspace       Read capture folder, cleanup, import
│   ├── stitch          Join images together
│   ├── qr              Read QR codes
│   └── htmldoc         HTML document from images
├── crates/sc-platform  Windows-specific (windows crate)
│   ├── capture         List screens, capture rectangle, mouse pointer
│   ├── windows_list    Visible windows in Z order
│   └── instance        Single instance and signal to the first instance
├── apps/screencraft-mcp  MCP server for AI assistants (JSON-RPC over stdin and stdout)
└── apps/screencraft    User interface (eframe/egui)
    ├── main            Startup, single instance, windows
    ├── app             State, event loop, actions
    ├── tray, hotkeys   Notification area (tray) and keyboard shortcuts
    ├── overlay         Capture mode
    ├── workspace_ui    Main window
    └── editor_ui       Editor
```

Dependencies only point downwards: `apps/screencraft`, `apps/screencraft-mcp` → `sc-platform`, `sc-core`. `sc-core` knows neither egui nor the Windows API and can therefore be fully covered by unit tests.

## Data flow of a capture

1. A keyboard shortcut or button triggers an action (`app`).
2. `sc-platform::capture` captures the screen under the mouse pointer; `windows_list` provides the window frames.
3. `overlay` shows the image; the user selects a rectangle.
4. `sc-core::geometry` clamps the rectangle and the sub-image is cut out.
5. `sc-core::naming` assigns the name, `export` writes the PNG, `workspace` cleans up.
6. `arboard` puts the image on the clipboard; the main window shows it.

## Data storage

- Configuration: `%APPDATA%\ScreenCraft\config.toml`.
- Captures: capture folder, ordinary image files. New images go into its `Images` subfolder, new videos into `Videos`; loose files in the capture folder itself are moved there at start and when the folder changes. The library reads all three folders.
- Edit state: `<image folder>\.screencraft\<name>.orig.png` and `<name>.json` (version, image size, object list). Own open format, not compatible with the reference product.
- No database. For 0.1.0 the file system is enough; SQLite would only be needed for searching across metadata.

## Dependencies

| Crate | Purpose | License |
|---|---|---|
| eframe / egui | User interface | MIT OR Apache-2.0 |
| windows | Windows API for capture, windows, single instance | MIT OR Apache-2.0 |
| tray-icon | Icon in the notification area (tray) | MIT OR Apache-2.0 |
| global-hotkey | Keyboard shortcuts | MIT OR Apache-2.0 |
| arboard | Clipboard | MIT OR Apache-2.0 |
| image | Image formats | MIT OR Apache-2.0 |
| tiny-skia | Rasterizing shapes | BSD-3-Clause |
| ab_glyph | Rasterizing text with the system font | Apache-2.0 |
| rqrr | Reading QR codes | MIT OR Apache-2.0 |
| serde, serde_json, toml | Configuration, edit state | MIT OR Apache-2.0 |
| trash | Recycle Bin | MIT |
| rfd | File dialog | MIT |
| chrono | Timestamps | MIT OR Apache-2.0 |
| dirs, open | Standard folders, opening with the default program | MIT OR Apache-2.0 / MIT |

Phase 9 generates the final list including all transitive dependencies from `cargo metadata` (see `docs/release/`). No fonts are bundled: the editor uses the Windows system font Segoe UI at runtime.

## Threat model

| Risk | Mitigation |
|---|---|
| Sensitive screen content in captures | Local only, never uploaded; blur in the editor |
| Accidental deletion | Recycle Bin only, cleanup off by default, only own files matching the naming pattern |
| Overwriting when renaming | The target file must not exist |
| Tampered `config.toml` | Values only, no commands; invalid values fall back to the default |
| QR content with a link | Opened only after confirmation, only http and https |

## Decisions

### ADR-01 egui/eframe as user interface
Pure Rust, one binary, viewports for the main window, editor and capture mode. Downside: no native Windows look. Good enough for 0.1.0.

### ADR-02 Capture via GDI instead of a capture crate
`BitBlt` with `CAPTUREBLT` via the windows crate is stable, needs no further dependencies and delivers physical pixels. HDR and protected content are not captured correctly this way; this is accepted for 0.1.0 (C-15 out of scope).

### ADR-03 One renderer for display and export
`sc-core::render` produces the final image. The editor shows this image as a texture and only draws selection frames itself. This way the display and the saved file look the same.

### ADR-04 GNU toolchain
The MSVC C++ tools are missing on the build machine. The toolchain `stable-x86_64-pc-windows-gnu` brings its own linker. Set in `rust-toolchain.toml`.

### ADR-05 Capture mode only on the screen under the mouse pointer
One overlay per capture on exactly one screen avoids problems with mixed scaling. Selecting across screen boundaries will follow later.

### ADR-06 Replacement crates for `windows-link` and `webbrowser`
`windows-link` and `webbrowser` link Windows libraries via `raw-dylib`. On the GNU toolchain this needs `dlltool` together with an assembler, which is missing on the build machine. MinGW was not installed. Instead, `vendor/windows-link` links against the prebuilt import library from `windows_x86_64_gnu 0.52.6`. `vendor/webbrowser` opens http(s) addresses via Explorer. Included via `[patch.crates-io]`. If both reasons go away (MSVC toolchain or a complete MinGW), the replacement crates can be removed.

### ADR-07 Windows persist
The main window and the selection windows are created once and afterwards only hidden or moved off screen. A new window with its graphics context cost 350–450 ms per capture. In addition, egui did not draw a window that was shown again within the same pass. Measurements: [performance.md](performance.md).

### ADR-08 Own design system
Dark theme with an indigo-cyan accent, Windows system font Segoe UI at runtime, own vector icons in code (`apps/screencraft/src/icons.rs`), dark Windows 11 title bar via DWM. No graphics or text from the reference product.

### ADR-09 Capture mode on all screens (replaces ADR-05)
One persistent selection window per screen, parked outside the visible area (ADR-07). When triggered, the whole virtual desktop is captured once; each window shows its part. Dragging across screen boundaries is handled by the owner of the drag operation and the global mouse position. The red frame always shows what would be captured.

### ADR-10 PrintScreen key via low-level keyboard hook
`RegisterHotKey` fails for the PrintScreen key as soon as Windows (Snipping Tool) claims it. A `WH_KEYBOARD_LL` hook sees the key first and swallows it. The hook runs in its own thread with its own message loop so that startup and UI drawing do not swallow keys. User requirement: only the PrintScreen key, no Win or Ctrl shortcuts. Limitation: another capture program with its own hook can intercept the key first.

### ADR-11 Background operation like the reference product
No window at startup or after a capture. The main window is created anew when opened, at the bottom right above the notification area (tray), and is destroyed when closed (hiding left a black window behind). The notification area (tray) icon is made visible once via `HKCU\Control Panel\NotifyIconSettings\<id>\IsPromoted = 1`, only if the value is missing.

### ADR-12 Version information without a resource compiler
Neither `windres` nor `rc.exe` is available. `tools/exe-stamp` (crate `editpe`, BSD-2-Clause) writes the icon and version information into the EXE after the build. `tools/build_installer.ps1` calls it.

### ADR-13 MCP server as a program of its own
AI assistants reach ScreenCraft through `apps/screencraft-mcp`, a small program that the AI client starts itself and that talks over standard input and output. It uses `sc-core` and `sc-platform` directly, so it works while the application is closed, opens no network port and needs no change in the application. The protocol part is about 200 lines of own code instead of a further dependency. Rules: renaming and deleting only inside the library, deleting only into the Recycle Bin, images outside the library are never changed, converting never replaces a file. It has the version number of the application and belongs to every release, as a file beside the installer.
