//! Settings window: shortcuts (shown and freely assignable), folders, capture options,
//! export and import as JSON with the tool version for a compatibility check.

use crate::egui;
use crate::theme;
use crate::widgets::{self, Kind};
use egui::{Align2, Color32, RichText, Vec2};
use sc_core::config::{self, Config, HotkeySpec};
use sc_platform::hotkeys;
use std::path::PathBuf;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// What the main loop has to do after the window was closed with Save.
pub struct Saved {
    pub config: Config,
    pub autostart: bool,
}

#[derive(Default)]
pub struct SettingsUi {
    pub open: bool,
    /// The chapter on the right; stays the same when the window is opened again.
    pub chapter: Chapter,
    draft: Option<Config>,
    autostart: bool,
    /// Index of the shortcut that waits for a key (index into GLOBAL).
    recording: Option<usize>,
    message: Option<(String, bool)>,
    microphones: Vec<sc_platform::video::audio::Device>,
}

/// Global shortcuts: label and description.
const GLOBAL: [(&str, &str); 6] = [
    (
        "Capture region",
        "Orange frame: window or monitor under the mouse, or drag a region",
    ),
    (
        "Full screen",
        "Captures the monitor under the mouse at once",
    ),
    ("Last region", "Captures the previous region again"),
    ("Show main window", "Opens or hides this window"),
    (
        "Record video",
        "Select a region and record it as MP4; press again to stop",
    ),
    (
        "Record screen as video",
        "Records the monitor under the mouse at once; press again to stop",
    ),
];

/// One chapter of the settings. Only one is shown at a time, so nobody has to find
/// out while scrolling where the next one starts.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Chapter {
    #[default]
    Shortcuts,
    Keys,
    Storage,
    Appearance,
    Capture,
    Video,
    General,
}

impl Chapter {
    pub const ALL: [Self; 7] = [
        Self::Shortcuts,
        Self::Capture,
        Self::Video,
        Self::Storage,
        Self::Appearance,
        Self::General,
        Self::Keys,
    ];

    /// Name in the list, and what the chapter is about.
    fn text(self) -> (&'static str, &'static str) {
        match self {
            Self::Shortcuts => ("Shortcuts", "Keys that work everywhere in Windows."),
            Self::Capture => ("Screenshots", "How screenshots are taken and saved."),
            Self::Video => ("Video", "Picture, sound and end of a recording."),
            Self::Storage => ("Storage", "Where captures are kept, and how many."),
            Self::Appearance => ("Appearance", "Light or dark, and the colours."),
            Self::General => ("General", "Start with Windows, configuration file."),
            Self::Keys => ("Key list", "Fixed keys inside ScreenCraft."),
        }
    }
}

/// Fixed shortcuts inside ScreenCraft (shown for reference): place, then key and effect.
type KeyGroup = (&'static str, &'static [(&'static str, &'static str)]);
const FIXED: &[KeyGroup] = &[
    (
        "Library",
        &[
            ("Arrow keys", "Select"),
            ("Space", "Preview"),
            ("Enter", "Edit"),
            ("F2", "Rename"),
            ("Del", "Delete"),
            ("Ctrl+C", "Copy"),
            ("Ctrl+V", "Paste image"),
            ("Ctrl+A", "Select all"),
            ("Esc", "Clear selection or hide window"),
        ],
    ),
    ("Preview", &[("← →", "Previous or next"), ("Esc", "Close")]),
    (
        "While capturing",
        &[
            ("Click", "Take window or monitor"),
            ("Drag", "Take a region"),
            ("M", "Mouse pointer on or off"),
            ("C", "Copy colour under the mouse"),
            ("H", "Help"),
            ("Esc, right-click", "Cancel"),
        ],
    ),
    (
        "Editor",
        &[
            ("Ctrl+Z, Ctrl+Y", "Undo, redo"),
            ("Ctrl+S", "Save"),
            ("Ctrl+C", "Copy the selected object, or the image"),
            ("Ctrl+X, Ctrl+V", "Cut, paste the selected object"),
            ("Del", "Delete object"),
            ("Shift", "Straight lines, squares, move on one axis"),
            ("Double-click", "Edit text"),
            ("Enter", "Apply crop"),
            ("Esc", "Deselect"),
            ("Ctrl+wheel", "Zoom"),
        ],
    ),
    (
        "Editor tools",
        &[
            ("V", "Select"),
            ("A", "Arrow"),
            ("L", "Line"),
            ("R", "Rectangle"),
            ("U", "Rounded rectangle"),
            ("E", "Ellipse"),
            ("T", "Text"),
            ("K", "Speech bubble"),
            ("N", "Step number"),
            ("H", "Highlight"),
            ("P", "Highlighter pen"),
            ("F", "Freehand"),
            ("B", "Pixelate"),
            ("Q", "Blur"),
            ("O", "Spotlight"),
            ("M", "Magnifier"),
            ("X", "Crop"),
        ],
    ),
];

impl SettingsUi {
    pub fn open_with(&mut self, cfg: &Config) {
        self.open = true;
        self.draft = Some(cfg.clone());
        self.autostart = sc_platform::autostart::is_enabled();
        self.recording = None;
        self.message = None;
        self.microphones = sc_platform::video::audio::microphones();
    }

    /// Settings whose look is shown now: the ones not saved yet while the window is open.
    pub fn look<'a>(&'a self, saved: &'a Config) -> &'a Config {
        self.draft.as_ref().filter(|_| self.open).unwrap_or(saved)
    }

    /// The menu "Design" saved a look while this window is open: closing keeps it.
    pub fn take_design(&mut self, design: &crate::design::Design) {
        if let Some(d) = &mut self.draft {
            design.put(d);
        }
    }

    /// Closes without saving; the saved look comes back.
    pub fn close(&mut self) {
        if self.recording.take().is_some() {
            hotkeys::stop_recording();
        }
        self.open = false;
        self.draft = None;
    }

    /// Draws the window; returns the new settings when the user saves.
    pub fn show(&mut self, ctx: &egui::Context, config_path: &std::path::Path) -> Option<Saved> {
        if !self.open {
            return None;
        }
        self.poll_recording(ctx);
        let before = self
            .draft
            .as_ref()
            .map(|c| (c.theme.clone(), c.dark_mode, c.follow_windows));
        let mut saved = None;
        let mut close = false;
        let screen = ctx.screen_rect();
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("settings-dim"),
        ))
        .rect_filled(screen, 0.0, Color32::from_black_alpha(140));
        let height = (screen.height() - 60.0).max(300.0);
        egui::Window::new("Settings")
            .id(egui::Id::new("settings-window"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(
                820.0_f32.min(screen.width() - 56.0),
                height.min(680.0),
            ))
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            // above the dimming layer; otherwise the whole window looked greyed out
            .order(egui::Order::Foreground)
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(theme::panel())
                    .stroke(egui::Stroke::new(1.0_f32, theme::border()))
                    .inner_margin(22),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Settings").font(theme::strong(18.0)));
                    ui.label(
                        RichText::new(format!("ScreenCraft {APP_VERSION}"))
                            .font(theme::font(12.0))
                            .color(theme::faint()),
                    );
                });
                ui.add_space(8.0);
                // two actions on one key also show in the other chapters: Save is off then
                let message = self
                    .conflict()
                    .map(|c| (c, true))
                    .or_else(|| self.message.clone());
                // a message can take several lines; the room for one is always kept,
                // so nothing moves when it comes
                let lines = message.as_ref().map_or(0.0, |(text, _)| {
                    let w = ui.available_width();
                    ui.fonts(|f| f.layout(text.clone(), theme::font(13.0), theme::text(), w))
                        .size()
                        .y
                });
                let footer = 56.0 + lines.max(18.0);
                let size = Vec2::new(ui.available_width(), ui.available_height() - footer);
                let (all, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                let (left, right) =
                    all.split_left_right_at_x(all.left() + (size.x * 0.24).clamp(118.0, 170.0));
                ui.painter().vline(
                    left.right(),
                    all.y_range(),
                    egui::Stroke::new(1.0_f32, theme::border()),
                );
                let part = |r: egui::Rect| egui::UiBuilder::new().max_rect(r);
                ui.scope_builder(part(left.with_max_x(left.right() - 10.0)), |ui| {
                    self.chapters(ui)
                });
                ui.scope_builder(part(right.with_min_x(right.left() + 18.0)), |ui| {
                    self.page(ui, config_path)
                });
                let (room, _) = ui
                    .allocate_exact_size(Vec2::new(size.x, lines.max(18.0)), egui::Sense::hover());
                if let Some((text, error)) = &message {
                    let color = if *error {
                        theme::danger()
                    } else {
                        theme::success()
                    };
                    let g = ui
                        .fonts(|f| f.layout(text.clone(), theme::font(13.0), color, room.width()));
                    ui.painter().galley(room.min, g, color);
                }
                ui.horizontal(|ui| {
                    if widgets::button(ui, None, "Export …", Kind::Ghost, true)
                        .on_hover_text("Save these settings as a JSON file")
                        .clicked()
                    {
                        self.export();
                    }
                    if widgets::button(ui, None, "Import …", Kind::Ghost, true)
                        .on_hover_text("Load settings from a JSON file (checked for compatibility)")
                        .clicked()
                    {
                        self.import();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let valid = self.conflict().is_none();
                        if widgets::button(ui, None, "Save", Kind::Primary, valid).clicked() {
                            if let Some(cfg) = self.draft.clone() {
                                saved = Some(Saved {
                                    config: cfg,
                                    autostart: self.autostart,
                                });
                                close = true;
                            }
                        }
                        if widgets::button(ui, None, "Cancel", Kind::Secondary, true).clicked() {
                            close = true;
                        }
                    });
                });
            });
        if self.recording.is_none() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            close = true;
        }
        let look = |c: &Config| (c.theme.clone(), c.dark_mode, c.follow_windows);
        if close {
            self.close();
        }
        if close || self.draft.as_ref().map(look) != before {
            // the look is taken over at the start of the next picture
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        }
        saved
    }

    fn poll_recording(&mut self, ctx: &egui::Context) {
        let Some(slot) = self.recording else { return };
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
        let Some(rec) = hotkeys::take_recorded() else {
            return;
        };
        self.recording = None;
        if rec.vk == hotkeys::VK_ESCAPE && !(rec.ctrl || rec.alt || rec.shift || rec.win) {
            self.message = None;
            return;
        }
        let Some(key) = hotkeys::key_for_vk(rec.vk) else {
            self.message = Some((
                "This key cannot be used. Allowed: A–Z, 0–9, F1–F24, PrintScreen, Space, Insert, Home, End, PageUp, PageDown".into(),
                true,
            ));
            return;
        };
        let spec = HotkeySpec {
            ctrl: rec.ctrl,
            alt: rec.alt,
            shift: rec.shift,
            win: rec.win,
            key,
        };
        let text = spec.text();
        match HotkeySpec::parse(&text) {
            Ok(_) => {
                if let Some(d) = self.draft.as_mut() {
                    *slot_mut(d, slot) = text.clone();
                }
                self.message = Some((format!("{} = {text}", GLOBAL[slot].0), false));
            }
            Err(e) => self.message = Some((format!("{text}: {e}"), true)),
        }
    }

    /// Two actions with the same shortcut.
    fn conflict(&self) -> Option<String> {
        let d = self.draft.as_ref()?;
        let keys: Vec<String> = (0..GLOBAL.len())
            .map(|i| {
                let t = slot(d, i);
                HotkeySpec::parse(t).map(|s| s.text()).unwrap_or_default()
            })
            .collect();
        for i in 0..GLOBAL.len() {
            for j in i + 1..GLOBAL.len() {
                if !keys[i].is_empty() && keys[i] == keys[j] {
                    return Some(format!(
                        "{} is used for \"{}\" and \"{}\"",
                        keys[i], GLOBAL[i].0, GLOBAL[j].0
                    ));
                }
            }
        }
        None
    }

    /// The list of chapters; the arrow keys go through it as well.
    fn chapters(&mut self, ui: &mut egui::Ui) {
        let step = if self.recording.is_none()
            && ui.memory(|m| m.focused().is_none() && !m.any_popup_open())
        {
            ui.input(|i| {
                i.num_presses(egui::Key::ArrowDown) as isize
                    - i.num_presses(egui::Key::ArrowUp) as isize
            })
        } else {
            0
        };
        let at = Chapter::ALL.iter().position(|c| *c == self.chapter);
        let mut new = Chapter::ALL
            [(at.unwrap_or(0) as isize + step).clamp(0, Chapter::ALL.len() as isize - 1) as usize];
        ui.spacing_mut().item_spacing.y = 2.0;
        // The mark of the chosen chapter lies under the names; in Flow it glides.
        let place = Chapter::ALL.iter().position(|c| *c == new).unwrap_or(0);
        let mark = egui::Rect::from_min_size(
            ui.cursor().min + Vec2::new(0.0, place as f32 * 32.0),
            Vec2::new(ui.available_width(), 30.0),
        );
        let top = crate::motion::glide(ui.ctx(), ui.id().with("mark"), place as f32 * 32.0);
        let mark = mark.translate(Vec2::new(0.0, top - place as f32 * 32.0));
        let fill = theme::lerp_color(theme::panel(), theme::accent(), 0.2);
        ui.painter().rect_filled(mark, theme::R_SM, fill);
        let bar = mark
            .with_max_x(mark.left() + 3.0)
            .shrink2(Vec2::new(0.0, 5.0));
        ui.painter().rect_filled(bar, 1.5, theme::accent());
        for c in Chapter::ALL {
            let on = c == new;
            let (r, resp) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 30.0), egui::Sense::click());
            let p = ui.painter();
            if !on && (resp.hovered() || resp.has_focus()) {
                p.rect_filled(r, theme::R_SM, theme::surface());
            }
            let font = if on {
                theme::strong(14.0)
            } else {
                theme::font(14.0)
            };
            p.text(
                r.left_center() + Vec2::new(12.0, 0.0),
                Align2::LEFT_CENTER,
                c.text().0,
                font,
                theme::text(),
            );
            resp.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, on, c.text().0)
            });
            if resp.clicked() {
                new = c;
            }
        }
        if new != self.chapter {
            if self.recording.take().is_some() {
                hotkeys::stop_recording();
            }
            self.message = None;
            self.chapter = new;
            ui.ctx().request_repaint();
        }
    }

    /// The chosen chapter. Its name stays in place while the rest scrolls.
    fn page(&mut self, ui: &mut egui::Ui, config_path: &std::path::Path) {
        let (name, about) = self.chapter.text();
        // Only the visibility changes, never a place.
        let there = crate::motion::appear(ui.ctx(), ui.id().with("page"), self.chapter as u64);
        ui.multiply_opacity(there);
        ui.label(RichText::new(name).font(theme::strong(20.0)));
        hint(ui, about);
        ui.add_space(6.0);
        widgets::always_show_scroll_bar(ui);
        egui::ScrollArea::vertical()
            .id_salt(name)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // room for the scroll bar beside the fields
                ui.set_max_width(ui.available_width() - 12.0);
                widgets::scrolled_page(ui, |ui| match self.chapter {
                    Chapter::Shortcuts => self.shortcuts(ui),
                    Chapter::Keys => key_list(ui),
                    Chapter::Storage => self.storage(ui),
                    Chapter::Appearance => self.appearance(ui),
                    Chapter::Capture => self.capture(ui),
                    Chapter::Video => self.video(ui),
                    Chapter::General => self.general(ui, config_path),
                });
            });
    }

    fn shortcuts(&mut self, ui: &mut egui::Ui) {
        hint(
            ui,
            "Click \"Change\" and press the new combination. Esc cancels.",
        );
        ui.add_space(6.0);
        for (title, list) in [
            ("Screenshot", &[0, 1, 2][..]),
            ("Video", &[4, 5]),
            ("Window", &[3]),
        ] {
            group(ui, title, |ui| self.shortcut_rows(ui, list));
        }
    }

    fn shortcut_rows(&mut self, ui: &mut egui::Ui, list: &[usize]) {
        let Some(d) = self.draft.as_mut() else { return };
        for (i, (label, desc)) in GLOBAL.iter().enumerate().filter(|(i, _)| list.contains(i)) {
            if i != list[0] {
                ui.separator();
            }
            ui.label(RichText::new(*label).font(theme::font(14.0)));
            hint(ui, desc);
            ui.horizontal(|ui| {
                let waiting = self.recording == Some(i);
                let current = slot(d, i).clone();
                let chip = if waiting {
                    "Press keys …".to_string()
                } else if current.is_empty() {
                    "Not set".to_string()
                } else {
                    current.clone()
                };
                let color = if waiting {
                    theme::accent_2()
                } else if current.is_empty() {
                    theme::faint()
                } else {
                    theme::text()
                };
                egui::Frame::NONE
                    .fill(theme::surface())
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        if waiting {
                            theme::accent_2()
                        } else {
                            theme::border()
                        },
                    ))
                    .corner_radius(theme::R_SM)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_min_width(150.0);
                        // not as high as a description of several lines beside it
                        ui.set_max_height(20.0);
                        ui.label(RichText::new(chip).font(theme::strong(13.0)).color(color));
                    });
                if waiting {
                    if widgets::button(ui, None, "Cancel", Kind::Ghost, true).clicked() {
                        hotkeys::stop_recording();
                        self.recording = None;
                    }
                } else {
                    if widgets::button(ui, None, "Change", Kind::Secondary, true).clicked() {
                        hotkeys::start_recording();
                        self.recording = Some(i);
                        self.message = None;
                    }
                    if widgets::button(ui, None, "Clear", Kind::Ghost, !current.is_empty())
                        .on_hover_text("Turn this shortcut off")
                        .clicked()
                    {
                        slot_mut(d, i).clear();
                    }
                }
            });
        }
    }

    fn storage(&mut self, ui: &mut egui::Ui) {
        let Some(d) = self.draft.as_mut() else { return };
        group(ui, "Folder for screenshots and videos", |ui| {
            folder_row(ui, &mut d.capture_folder, config::default_capture_dir());
        });
        group(ui, "Clean up", |ui| {
            row(ui, "Keep only the newest", |ui| {
                int_field(ui, &mut d.keep_last, 0, 100_000, "")
                    .on_hover_text("Type a number or drag sideways");
                ui.add_space(4.0);
                ui.label("captures");
            });
            hint(ui, "0 = keep all. Older ones go to the Recycle Bin.");
        });
    }

    fn appearance(&mut self, ui: &mut egui::Ui) {
        let Some(d) = self.draft.as_mut() else { return };
        group(ui, "Brightness", |ui| {
            ui.horizontal(|ui| {
                let now = (d.dark_mode, d.follow_windows);
                for (name, dark, follow) in [
                    ("Light", false, false),
                    ("Dark", true, false),
                    ("Like Windows", now.0, true),
                ] {
                    let on = follow == now.1 && (follow || dark == now.0);
                    if ui.selectable_label(on, name).clicked() {
                        (d.dark_mode, d.follow_windows) = (dark, follow);
                    }
                }
            });
        });
        group(ui, "Colours", |ui| {
            ui.horizontal_wrapped(|ui| {
                for (id, name) in crate::design::all() {
                    if ui.selectable_label(d.theme == id, name).clicked() {
                        d.theme = id.into();
                    }
                }
            });
        });
        hint(
            ui,
            "Shown at once. Save keeps it; closing without Save brings the old look back.",
        );
    }

    fn capture(&mut self, ui: &mut egui::Ui) {
        let Some(d) = self.draft.as_mut() else { return };
        group(ui, "Taking a screenshot", |ui| {
            widgets::switch(ui, &mut d.include_cursor, "Include the mouse pointer")
                .on_hover_text("The pointer is part of the screenshot");
            hint(ui, "M switches it while capturing.");
            widgets::switch(
                ui,
                &mut d.show_main_window_after_capture,
                "Show the main window after every capture",
            )
            .on_hover_text("Off: ScreenCraft stays in the background");
            row(ui, "Delayed capture after", |ui| {
                int_field(ui, &mut d.delay_seconds, 1, 60, " s")
                    .on_hover_text("Time to open a menu before the capture starts");
            });
        });
        group(ui, "Saving as JPEG", |ui| {
            row(ui, "Quality", |ui| {
                ui.add(widgets::NumSlider::new(&mut d.jpeg_quality, 1..=100))
                    .on_hover_text("Higher looks better and makes larger files");
            });
            hint(ui, "For \"Save as\". PNG is always exact.");
        });
    }

    fn video(&mut self, ui: &mut egui::Ui) {
        let Some(d) = self.draft.as_mut() else { return };
        group(ui, "Picture", |ui| {
            row(ui, "Quality", |ui| {
                egui::ComboBox::from_id_salt("video-quality")
                    .selected_text(d.video.quality.label())
                    .show_ui(ui, |ui| {
                        for q in sc_core::video::Quality::ALL {
                            ui.selectable_value(&mut d.video.quality, q, q.label());
                        }
                    })
                    .response
                    .on_hover_text("Higher quality makes larger files");
            });
            hint(
                ui,
                &format!(
                    "{} frames per second, about {:.1} Mbit/s at Full HD. MP4 (H.264 and AAC).",
                    d.video.quality.fps(),
                    d.video.quality.bitrate(1920, 1080) as f64 / 1_000_000.0
                ),
            );
        });
        group(ui, "Sound", |ui| {
            widgets::switch(ui, &mut d.video.system_sound, "Record the system sound")
                .on_hover_text("What you hear from the speakers");
            ui.add_enabled_ui(d.video.system_sound, |ui| {
                row(ui, "System sound volume", |ui| {
                    ui.add(
                        widgets::NumSlider::new(&mut d.video.system_volume, 0..=100).suffix(" %"),
                    )
                    .on_hover_text("Only in the video; the speakers stay as they are");
                });
            });
            row(ui, "Microphone", |ui| {
                let devices = &self.microphones;
                // None = no microphone; Some("") = default; Some(id) = that device
                let mut pick = d
                    .video
                    .microphone
                    .then(|| d.video.microphone_device.clone());
                let name = match &pick {
                    None => "None".to_string(),
                    Some(id) => devices
                        .iter()
                        .find(|m| &m.id == id)
                        .map(|m| m.name.clone())
                        .unwrap_or_else(|| "Default microphone".into()),
                };
                egui::ComboBox::from_id_salt("video-mic")
                    .width(220.0)
                    .selected_text(name)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut pick, None, "None");
                        ui.selectable_value(&mut pick, Some(String::new()), "Default microphone");
                        for m in devices {
                            ui.selectable_value(&mut pick, Some(m.id.clone()), &m.name);
                        }
                    })
                    .response
                    .on_hover_text("Records your voice together with the video");
                d.video.microphone = pick.is_some();
                if let Some(id) = pick {
                    d.video.microphone_device = id;
                }
            });
        });
        group(ui, "Start and end", |ui| {
            widgets::switch(
                ui,
                &mut d.video.countdown,
                "Count down 3 seconds before recording",
            )
            .on_hover_text("Time to get ready; off starts at once");
            widgets::switch(ui, &mut d.video.preview, "Play the video after recording")
                .on_hover_text("Opens it in the built-in player");
            row(ui, "Stop automatically after", |ui| {
                int_field(ui, &mut d.video.stop_after_minutes, 0, 600, " min")
                    .on_hover_text("Ends a forgotten recording");
                ui.add_space(4.0);
                ui.label("0 = never");
            });
            hint(
                ui,
                "Stop a recording with Stop, a click on the tray icon or the video shortcut.",
            );
        });
    }

    fn general(&mut self, ui: &mut egui::Ui, config_path: &std::path::Path) {
        group(ui, "Start", |ui| {
            widgets::switch(ui, &mut self.autostart, "Start ScreenCraft with Windows")
                .on_hover_text("The shortcuts work as soon as you are signed in");
            hint(ui, "Runs in the background.");
        });
        group(ui, "Configuration file", |ui| {
            hint(ui, &config_path.display().to_string());
            if widgets::button(ui, None, "Open", Kind::Secondary, true)
                .on_hover_text("Opens the configuration file in the default editor")
                .clicked()
            {
                let _ = open::that_detached(config_path);
            }
        });
    }

    fn export(&mut self) {
        let Some(cfg) = self.draft.as_ref() else {
            return;
        };
        let name = format!("ScreenCraft-settings-{APP_VERSION}.json");
        let Some(path) = rfd::FileDialog::new()
            .set_title("Export settings")
            .set_file_name(&name)
            .add_filter("ScreenCraft settings", &["json"])
            .save_file()
        else {
            return;
        };
        self.message = Some(
            match std::fs::write(&path, config::export_json(cfg, APP_VERSION)) {
                Ok(()) => (format!("Exported to {}", path.display()), false),
                Err(e) => (format!("Export failed: {e}"), true),
            },
        );
    }

    fn import(&mut self) {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Import settings")
            .add_filter("ScreenCraft settings", &["json"])
            .pick_file()
        else {
            return;
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) => {
                self.message = Some((format!("Cannot read {}: {e}", path.display()), true));
                return;
            }
        };
        match config::import_json(&text, APP_VERSION) {
            Ok(loaded) => {
                self.draft = Some(loaded.config);
                let mut note = "Imported – check the values and click Save".to_string();
                if !loaded.warnings.is_empty() {
                    note = format!("{note}. {}", loaded.warnings.join(" · "));
                }
                self.message = Some((note, !loaded.warnings.is_empty()));
            }
            Err(e) => self.message = Some((format!("Import refused: {e}"), true)),
        }
    }
}

fn slot(d: &Config, i: usize) -> &String {
    match i {
        0 => &d.hotkeys.region,
        1 => &d.hotkeys.fullscreen,
        2 => &d.hotkeys.last_region,
        3 => &d.hotkeys.main_window,
        4 => &d.hotkeys.video_region,
        _ => &d.hotkeys.video_screen,
    }
}

fn slot_mut(d: &mut Config, i: usize) -> &mut String {
    match i {
        0 => &mut d.hotkeys.region,
        1 => &mut d.hotkeys.fullscreen,
        2 => &mut d.hotkeys.last_region,
        3 => &mut d.hotkeys.main_window,
        4 => &mut d.hotkeys.video_region,
        _ => &mut d.hotkeys.video_screen,
    }
}

/// Settings that belong together, in a frame with their name on top.
fn group<R>(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) {
    egui::Frame::NONE
        .fill(theme::bg())
        .stroke(egui::Stroke::new(1.0_f32, theme::border()))
        .corner_radius(theme::R_SM)
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 7.0;
            ui.label(RichText::new(title).font(theme::strong(15.0)));
            add(ui);
        });
    ui.add_space(8.0);
}

/// Name on the left, field on the right, all fields below each other. In a narrow
/// window the field goes below its name.
fn row<R>(ui: &mut egui::Ui, name: &str, add: impl FnOnce(&mut egui::Ui) -> R) {
    if ui.available_width() < 400.0 {
        ui.label(name);
        ui.horizontal_wrapped(add);
        return;
    }
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::new(170.0, 26.0), egui::Sense::hover());
        let font = egui::TextStyle::Body.resolve(ui.style());
        ui.painter().text(
            r.left_center(),
            Align2::LEFT_CENTER,
            name,
            font,
            ui.visuals().text_color(),
        );
        add(ui)
    });
}

fn hint(ui: &mut egui::Ui, text: &str) {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .font(theme::font(13.0))
                .color(theme::muted()),
        )
        .wrap(),
    );
}

/// Every fixed key with its effect, one group per place.
fn key_list(ui: &mut egui::Ui) {
    for (place, keys) in FIXED {
        group(ui, place, |ui| {
            ui.spacing_mut().interact_size.y = 18.0;
            egui::Grid::new(place)
                .num_columns(2)
                .min_col_width(110.0)
                .spacing([16.0, 5.0])
                .show(ui, |ui| {
                    for (key, effect) in *keys {
                        ui.label(RichText::new(*key).font(theme::strong(13.0)));
                        ui.add(
                            egui::Label::new(RichText::new(*effect).font(theme::font(13.0))).wrap(),
                        );
                        ui.end_row();
                    }
                });
        });
    }
}

fn folder_row(ui: &mut egui::Ui, value: &mut Option<PathBuf>, default: PathBuf) {
    ui.horizontal(|ui| {
        let shown = value.clone().unwrap_or_else(|| default.clone());
        // Browse and Default beside it take about 210
        let path_w = (ui.available_width() - 230.0).clamp(120.0, 330.0);
        egui::Frame::NONE
            .fill(theme::surface())
            .stroke(egui::Stroke::new(1.0_f32, theme::border()))
            .corner_radius(theme::R_SM)
            .inner_margin(egui::Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.set_width(path_w);
                ui.add(
                    egui::Label::new(
                        RichText::new(shown.display().to_string()).font(theme::font(12.5)),
                    )
                    .truncate(),
                )
                .on_hover_text(shown.display().to_string());
            });
        if widgets::button(ui, None, "Browse …", Kind::Secondary, true).clicked() {
            if let Some(p) = rfd::FileDialog::new().set_directory(&shown).pick_folder() {
                *value = if p == default { None } else { Some(p) };
            }
        }
        if widgets::button(ui, None, "Default", Kind::Ghost, value.is_some())
            .on_hover_text(default.display().to_string())
            .clicked()
        {
            *value = None;
        }
    });
}

/// Whole-number field of fixed size (does not grow when clicked into).
fn int_field<N: egui::emath::Numeric>(
    ui: &mut egui::Ui,
    value: &mut N,
    lo: i64,
    hi: i64,
    suffix: &str,
) -> egui::Response {
    let fmt = |v: f64| format!("{}{suffix}", v.round() as i64);
    let parse = |t: &str| {
        let t: String = t.chars().filter(|c| c.is_ascii_digit()).collect();
        t.parse::<f64>().ok()
    };
    let longest = fmt(lo as f64)
        .chars()
        .count()
        .max(fmt(hi as f64).chars().count());
    let mut v = value.to_f64();
    let r = widgets::value_field(
        ui,
        &mut v,
        lo as f64..=hi as f64,
        1.0,
        18.0 + 8.0 * longest as f32,
        &fmt,
        &parse,
    );
    if r.changed() {
        *value = N::from_f64(v.round());
    }
    r
}

#[cfg(test)]
mod look_tests {
    use super::*;

    fn frame(ctx: &egui::Context, s: &mut SettingsUi, events: Vec<egui::Event>) -> Option<Saved> {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1000.0, 900.0),
            )),
            events,
            ..Default::default()
        };
        let mut saved = None;
        let _ = ctx.run(input, |ctx| {
            saved = s.show(ctx, std::path::Path::new("config.toml"));
        });
        saved
    }

    /// A chosen look shows before it is saved; closing without Save brings the old one back.
    #[test]
    fn look_is_shown_before_it_is_saved() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let cfg = Config::default();
        let mut s = SettingsUi::default();
        assert_eq!(s.look(&cfg).theme, cfg.theme);
        for leave in ["esc", "window"] {
            s.open_with(&cfg);
            frame(&ctx, &mut s, vec![]);
            assert_eq!(s.look(&cfg).theme, cfg.theme);
            let d = s.draft.as_mut().unwrap();
            (d.theme, d.dark_mode) = ("graphit".into(), true);
            assert!(frame(&ctx, &mut s, vec![]).is_none());
            assert_eq!(s.look(&cfg).theme, "graphit");
            assert!(s.look(&cfg).dark_mode);
            if leave == "esc" {
                let esc = egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                };
                assert!(frame(&ctx, &mut s, vec![esc]).is_none());
            } else {
                s.close();
            }
            assert!(!s.open);
            assert_eq!(s.look(&cfg).theme, cfg.theme, "{leave}");
            assert_eq!(s.look(&cfg).dark_mode, cfg.dark_mode, "{leave}");
        }
    }

    /// A look from the menu "Design" is saved already; the open settings do not undo it.
    #[test]
    fn design_from_the_menu_stays_after_closing() {
        let mut cfg = Config::default();
        let mut s = SettingsUi::default();
        s.open_with(&cfg);
        s.draft.as_mut().unwrap().delay_seconds = 9;
        let new = crate::design::Design::of(&cfg).next();
        new.put(&mut cfg);
        s.take_design(&new);
        assert_eq!(crate::design::Design::of(s.look(&cfg)), new);
        assert_eq!(s.draft.as_ref().unwrap().delay_seconds, 9);
        s.close();
        assert_eq!(crate::design::Design::of(s.look(&cfg)), new);
    }

    /// Up and Down go through the chapters and stop at both ends.
    #[test]
    fn arrow_keys_change_the_chapter() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut s = SettingsUi::default();
        s.open_with(&Config::default());
        let press = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        frame(&ctx, &mut s, vec![]);
        assert_eq!(s.chapter, Chapter::ALL[0]);
        for n in 1..=Chapter::ALL.len() {
            frame(&ctx, &mut s, vec![press(egui::Key::ArrowDown)]);
            assert_eq!(s.chapter, Chapter::ALL[n.min(Chapter::ALL.len() - 1)]);
        }
        frame(&ctx, &mut s, vec![press(egui::Key::ArrowUp)]);
        assert_eq!(s.chapter, Chapter::ALL[Chapter::ALL.len() - 2]);
    }

    /// The same shortcut twice is named in every chapter, because Save is off then.
    #[test]
    fn conflict_is_found() {
        let mut s = SettingsUi::default();
        s.open_with(&Config::default());
        assert!(s.conflict().is_none());
        let d = s.draft.as_mut().unwrap();
        d.hotkeys.fullscreen = d.hotkeys.region.clone();
        assert!(s.conflict().is_some());
    }
}
