# ScreenCraft 0.1.0 implementation plan

Status: 2026-11-30. Phase 6 (`implementation-planner`). Based on: [specification.md](specification.md), [architecture.md](architecture.md).

One person implements all packages one after another; integration responsibility lies with that person. Each package has its own files and its own acceptance tests.

| Package | Content | Files | Requirements | Acceptance |
|---|---|---|---|---|
| WP-01 | Workspace, toolchain, lint settings | `Cargo.toml`, `rust-toolchain.toml` | — | `cargo build` succeeds |
| WP-02 | Configuration | `crates/sc-core/src/config.rs` | REQ-02, REQ-03 | Tests: default values, parsing, invalid values, shortcut syntax |
| WP-03 | Geometry, names | `geometry.rs`, `naming.rs` | REQ-04, REQ-10 | Tests: normalizing, clamping, naming pattern, collision |
| WP-04 | Document model, history, cropping, edit state | `document.rs`, `history.rs` | REQ-19, REQ-20, REQ-21 | Tests: undo/redo, cropping moves objects, JSON round trip |
| WP-05 | Renderer | `render.rs` | REQ-18 | Tests: every shape changes pixels, blur destroys details, text is drawn |
| WP-06 | Export, capture folder, cleanup, import | `export.rs`, `workspace.rs` | REQ-12 to REQ-14, REQ-22 | Tests: formats round-trip, sorting, filter, cleanup only of own files, rename without overwriting |
| WP-07 | Stitching, QR, HTML document | `stitch.rs`, `qr.rs`, `htmldoc.rs` | REQ-15 to REQ-17 | Tests: dimensions, QR with generated code, HTML contains all images |
| WP-08 | Windows platform | `crates/sc-platform/src/*` | REQ-01, REQ-04 to REQ-07, REQ-09 | Test: capture of the primary screen has its dimensions |
| WP-09 | App skeleton: notification area (tray), shortcuts, single instance | `apps/screencraft/src/{main,app,tray,hotkeys}.rs` | REQ-01, REQ-02 | manual T-01, T-02 |
| WP-10 | Capture mode | `overlay.rs` | REQ-04 to REQ-11 | manual T-03 to T-07 |
| WP-11 | Main window | `workspace_ui.rs` | REQ-12 to REQ-17 | manual T-08 |
| WP-12 | Editor | `editor_ui.rs` | REQ-18 to REQ-22 | manual T-09 |
| WP-13 | Verification and release | `docs/release/*`, `docs/project/compatibility-matrix.md` | all | `cargo fmt`, `clippy -D warnings`, `cargo test`, release build, smoke test |

Order: WP-01 to WP-08 without UI and test-driven, then WP-09 to WP-12, finally WP-13.

## Manual tests

| Test | Procedure |
|---|---|
| T-01 | Start the program, left-click and right-click the notification area (tray) icon, close the main window, start a second instance |
| T-02 | Press every default shortcut from within another program |
| T-03 | Drag a region, toggle M, test Esc; check file, clipboard and main window |
| T-04 | Window by click, desktop by click |
| T-05 | Full screen by shortcut |
| T-06 | Last region before and after a region capture |
| T-07 | Delayed capture |
| T-08 | Main window: filter, rename, delete, save as, paste, stitch, QR, document |
| T-09 | Editor: every tool, selection, delete, undo, crop, save, reopen |
