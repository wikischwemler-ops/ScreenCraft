# ScreenCraft 0.3 Test Plan

As of: 2026-12-11. Belongs to [requirements-0.3.md](requirements-0.3.md); continues the manual tests T-01 to T-09 of [implementation-plan.md](implementation-plan.md).

## How to test

- **Automatic tests:** `cargo test --workspace --release` (61 tests) and `cargo clippy --workspace --release --all-targets -- -D warnings` must pass before every test build.
- **Test build:** the stamped `ScreenCraft.exe` in `.lokal\test` (not committed).
- **Separate test instance** next to the installed one, with its own settings and a demo folder:
  ```powershell
  $env:SCREENCRAFT_CONFIG = (Resolve-Path .lokal\settingstest\config.toml).Path
  $env:SCREENCRAFT_INSTANCE = 'ScreenCraftEditorTest'
  .lokal\test\ScreenCraft.exe --show
  ```
  Starting it again with `--show` brings the window back.
- **Test images:** only demo images or captures of the test desktop. Real screenshots may contain private content: never commit them, delete them after the test.
- **Shortcut log:** `%LOCALAPPDATA%\ScreenCraft\hotkeys.log` shows every press of a shortcut key, and whether the window was shown or closed.

## Automatic tests per requirement

| Requirement | Unit tests |
|---|---|
| REQ-24 | `key_codes`, `parse_shortcuts`, `hotkey_text_round_trip`, `second_instance_is_detected_and_wakes_the_first` |
| REQ-25 | `json_export_import`, `render_round_trip`, `old_default_shortcuts_are_migrated`, `values_are_applied` |
| REQ-30 | `filter_ignores_case`, `filter_wildcards_and_regex` |
| REQ-31 | `list_only_images_newest_first`, `rename_without_overwriting` |
| REQ-32 | `grips_resize_and_move_ends`, `layers_and_copies`, `rotated_object_is_hit_and_rotates_by_grip`, `hit_test_finds_topmost_object`, `edit_state_round_trip`, `old_edit_state_without_style_loads` |
| REQ-33, REQ-34 | `new_shapes_draw`, `every_shape_draws`, `styles_change_the_result`, `arrowhead_is_at_target`, `highlight_lets_image_show_through` |
| REQ-36 | `step_numbers_keep_counting` |
| REQ-37 | `blur_removes_details`, `magnifier_and_soft_blur_change_details` |
| REQ-38 | `crop_keeps_image_position_of_objects` |
| REQ-39 | `effects_grow_the_canvas` |

## Manual tests

Result column: ✔ passed in the self-test on 2026-12-11, ✘ failed, – not tested yet.

### T-10 Installer (REQ-23)
| Step | Expected | Result |
|---|---|---|
| Run the installer without admin rights | All wizard pages appear in order; options checked | – |
| Install over a running ScreenCraft | It is closed without a question, then updated | – |
| Finish with "Start ScreenCraft" | The program starts; uninstall entry exists | – |

### T-11 PrintScreen (REQ-24)
| Step | Expected | Result |
|---|---|---|
| Click the desktop, press PrintScreen | Capture mode starts | – (user) |
| Repeat 20 times over a day, also after lock/unlock and sleep | Starts every time; `hotkeys.log` shows `hook down … hit=Some(0)` for each press | – (user) |
| Press PrintScreen while capture mode is open | Ignored, logged as "capture mode already open" | – |

### T-12 Settings (REQ-25, REQ-26)
| Step | Expected | Result |
|---|---|---|
| Open Settings | Window above the dimming, text readable, version in the header | ✔ |
| Change a shortcut to a combination that is in use | Refused with a note | – |
| Export, change a value, import | Value is restored | – |
| Look for Help/About | Open (REQ-26) | ✘ |

### T-13 Docked main window (REQ-27)
| Step | Expected | Result |
|---|---|---|
| First start | Window bottom right above the taskbar | ✔ |
| Drag the docked window, hold, release | No shaking while dragging; back in the corner after release | ✔ |
| Click the desktop | Window closes | ✔ |
| Shortcut, tray click or second start afterwards | Window opens again | ✔ |
| Open an image in the editor | Main window stays open | ✔ |
| Undock, drag, release | Window stays where it was dropped; `window.json` has the position | ✔ |
| Close and reopen while undocked | Opens at the saved position | – |
| Dock again | Back in the corner | ✔ |

### T-14 Open after capture (REQ-28)
| Step | Expected | Result |
|---|---|---|
| Main window open, click Full screen | Window hides, capture is taken, window returns with the new image selected | ✔ |
| Look at the capture | No half transparent ScreenCraft window in it | ✔ |
| Last region with the window open | Same as Full screen | – |
| Switch "Open after capture" on, capture with PrintScreen | Main window opens by itself | – |

### T-15 Library browsing and preview (REQ-29)
| Step | Expected | Result |
|---|---|---|
| Arrow keys, Space | Selection moves, preview opens | ✔ |
| Preview buttons Edit, Copy, Save as, Show in Explorer | Each works | ✔ (Show in Explorer) / – (others) |
| Hover a card, move onto the trash button | Card stays still, buttons stay visible | ✔ |
| Click the trash button / press Del | File goes to the Recycle Bin, library updates | ✔ |
| Show in Explorer on a card | Explorer opens the capture folder with the file selected | ✔ |

### T-16 Search (REQ-30)
| Step | Expected | Result |
|---|---|---|
| Type `*09-0?-*` | Only matching captures stay | ✔ |
| Type `/09-0[04]-/` | Only 09-00 and 09-04 captures stay | ✔ |
| Type `(11` (unfinished regex) | Searched as plain text, no error | ✔ (unit test) |
| Press Escape in the search field | Search cleared, window stays open | ✔ |

### T-17 Library follows the folder (REQ-31)
| Step | Expected | Result |
|---|---|---|
| Copy a PNG into the capture folder with Explorer | It appears in the library within 2 s | ✔ |
| Delete it in Explorer | It disappears | – |

### T-18 Objects stay editable (REQ-32)
| Step | Expected | Result |
|---|---|---|
| Draw an arrow, drag its end grip | Arrow end follows | ✔ |
| Double-click a text, change it, click beside it | New text applied | ✔ |
| New speech bubble, type, click beside it | Text applied | ✔ |
| Right-click an object | Menu with Cut/Copy/Paste/Delete/Forward/Backward/Design | ✔ |
| Ctrl+C, Ctrl+V | A copy appears offset | – |
| Save, close, reopen | Every object still separate and editable | ✔ |
| Draw, undo back to the start, close | No "unsaved changes" question | ✔ |
| Rotate a rectangle with the grip | Rotates, snaps to 15° | – |

### T-19 Designer tools and style (REQ-33, REQ-34)
| Step | Expected | Result |
|---|---|---|
| Hover each tool in the rail | Tooltip with name and key | – |
| Each tool once: U, K, M, O, Q, P | Object appears as described | ✔ (U, K, Q) / – (M, O, P) |
| Shift while drawing a line and a rectangle | 45° line, square | – |
| Move an object near the image centre | Pink guide, object snaps | – |
| Change opacity, dash, shadow, fill on a selected object | Object changes; undo restores | – |
| Text: font, bold, italic, frame | Text changes | – |
| "Set as default", then draw a new object | New object uses the style | – |

### T-20 Design presets (REQ-35)
| Step | Expected | Result |
|---|---|---|
| Arrow tool, press 3 | Next arrow uses preset 3 (green) | ✔ |
| Ellipse tool while a highlight is selected, press 4 | Ellipse preset 4 (blue) is used, the highlight is unchanged | ✔ |
| Select a speech bubble, click text preset 1 | Bubble turns red with white text | ✔ |
| Select a step circle, click a number preset | Circle colour changes | ✔ |
| Click + | Current style becomes a new numbered preset | – |
| Hover a preset, click × | Preset removed; restart keeps the change | – |

### T-21 Step circles (REQ-36)
| Step | Expected | Result |
|---|---|---|
| Place three circles | 1, 2, 3 | ✔ |
| Double-click circle 2, type 7, Enter | Circle shows 7 | ✔ |
| Renumber 1, 2, 3 … | Circles 1, 2, 3 again | ✔ |
| Step tool: set next number to 10, place two circles | 10, 11 | – |
| Click Auto | Next circle continues after the highest number | – |

### T-22 Pixelate and blur (REQ-37)
| Step | Expected | Result |
|---|---|---|
| Pixelate an area, raise Strength | Bigger blocks | ✔ |
| Blur an area with Q | Content is smeared | ✔ |
| Raise strength, then switch to the step tool | Stroke width is still the old value (not the strength) | ✔ |
| Move a slider, then press a tool key | Tool changes at once | ✔ |

### T-23 Cropping (REQ-38)
| Step | Expected | Result |
|---|---|---|
| X, drag a frame | Crop and Cancel buttons below the frame | ✔ |
| Click Crop | Image cut to the frame, size in the title changes | ✔ |
| Ctrl+Z | Original size again | – |
| Double-click inside a frame / Enter | Crops | – |
| Cancel / Esc | Frame removed, image unchanged | – |

### T-24 Image effects (REQ-39)
| Step | Expected | Result |
|---|---|---|
| Torn edge bottom, shadow around the image | Canvas grows, objects keep their place | ✔ |
| Border, round corners | Visible in the editor and in the saved file | – |
| Watermark text, position, opacity | Visible in the saved file | – |
| Reopen the image | Effects still set and changeable | – |

## Defects found in the self-tests and fixed

| Defect | Fixed in |
|---|---|
| Main window did not open again after it was closed | 7dbf6fd |
| Undocked window jumped back while dragging (window shook) | 7dbf6fd |
| Escape in the search field closed the window | 7dbf6fd |
| Show in Explorer opened the desktop for paths with `/` | 7dbf6fd |
| Library did not notice files added in Explorer | 7dbf6fd |
| Undo back to the start still asked to save | 7dbf6fd |
| Card dropped and buttons vanished under the pointer, delete unreliable | 7dbf6fd |
| Hidden main window half transparent in the capture | f386e55 |
| Blur strength changed the stroke width of other tools | f386e55 |
| Keys 1-9 hit a selected object of another tool group | f386e55 |
| New speech bubble text not applied by a click beside it | f386e55 |
| Tool keys ignored after using a slider | f386e55 |
