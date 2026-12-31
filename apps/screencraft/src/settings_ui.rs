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

/// Fixed shortcuts inside ScreenCraft (shown for reference).
const FIXED: &[(&str, &str)] = &[
    ("Library", "Enter = edit · Del = delete · F2 = rename"),
    (
        "Library",
        "Ctrl+C = copy · Ctrl+V = paste image · Ctrl+A = select all",
    ),
    ("Library", "Esc = clear selection / hide window"),
    ("Preview", "← → = previous / next · Esc = close"),
    (
        "While capturing",
        "Click = take window or monitor · drag = region",
    ),
    (
        "While capturing",
        "M = mouse pointer on/off · C = copy colour under the mouse",
    ),
    ("While capturing", "H = help · Esc or right-click = cancel"),
    (
        "Editor tools",
        "V select · A arrow · L line · R rectangle · U rounded · E ellipse",
    ),
    (
        "Editor tools",
        "T text · K speech bubble · N step · H highlight · P highlighter pen",
    ),
    (
        "Editor tools",
        "F freehand · B pixelate · Q blur · O spotlight · M magnifier · X crop",
    ),
    (
        "Editor",
        "Shift = straight lines / squares / move on one axis · double-click text = edit",
    ),
    (
        "Editor",
        "Ctrl+C / Ctrl+X / Ctrl+V = copy, cut, paste the selected object",
    ),
    (
        "Library",
        "Arrow keys = select · Space = preview · Enter = edit · Del = delete · F2 = rename",
    ),
    (
        "Editor",
        "Ctrl+Z undo · Ctrl+Y redo · Ctrl+S save · Ctrl+C copy image",
    ),
    (
        "Editor",
        "Del = delete object · Enter = apply crop · Esc = deselect · Ctrl+wheel = zoom",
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
            .fixed_size(Vec2::new(620.0_f32.min(screen.width() - 56.0), height))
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
                // the message can take several lines; the buttons stay visible below it
                let message = self.message.as_ref().map_or(0.0, |(text, _)| {
                    let w = ui.available_width();
                    let g =
                        ui.fonts(|f| f.layout(text.clone(), theme::font(12.5), theme::text(), w));
                    g.size().y + 8.0
                });
                let footer = 56.0 + message;
                widgets::always_show_scroll_bar(ui);
                egui::ScrollArea::vertical()
                    .max_height(ui.available_height() - footer)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // room for the scroll bar beside the fields
                        ui.set_max_width(ui.available_width() - 12.0);
                        widgets::scrolled_page(ui, |ui| self.body(ui, config_path));
                    });
                ui.add_space(8.0);
                if let Some((text, error)) = &self.message {
                    ui.label(
                        RichText::new(text)
                            .font(theme::font(12.5))
                            .color(if *error {
                                theme::danger()
                            } else {
                                theme::success()
                            }),
                    );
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

    fn body(&mut self, ui: &mut egui::Ui, config_path: &std::path::Path) {
        let conflict = self.conflict();
        let Some(d) = self.draft.as_mut() else { return };

        heading(ui, "KEYBOARD SHORTCUTS");
        hint(ui, "Work everywhere in Windows. Click \"Change\" and press the new combination (Esc cancels).");
        ui.add_space(4.0);
        for (i, (label, desc)) in GLOBAL.iter().enumerate() {
            let row = ui.available_width();
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    // chip and two buttons beside it take about 340
                    ui.set_width((row - 350.0).clamp(130.0, 250.0));
                    ui.label(RichText::new(*label).font(theme::strong(13.5)));
                    ui.label(
                        RichText::new(*desc)
                            .font(theme::font(11.5))
                            .color(theme::faint()),
                    );
                });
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
            ui.add_space(6.0);
        }
        if let Some(c) = conflict {
            ui.label(
                RichText::new(c)
                    .font(theme::font(12.5))
                    .color(theme::danger()),
            );
        }
        ui.add_space(6.0);
        ui.collapsing(
            RichText::new("Shortcuts inside ScreenCraft (fixed)").font(theme::font(13.0)),
            |ui| {
                egui::Grid::new("fixed-keys")
                    .num_columns(2)
                    .spacing([16.0, 4.0])
                    .show(ui, |ui| {
                        for &(area, keys) in FIXED {
                            ui.label(
                                RichText::new(area)
                                    .font(theme::font(12.0))
                                    .color(theme::muted()),
                            );
                            ui.add(
                                egui::Label::new(RichText::new(keys).font(theme::font(12.0)))
                                    .wrap(),
                            );
                            ui.end_row();
                        }
                    });
            },
        );

        ui.add_space(14.0);
        heading(ui, "FOLDERS");
        folder_row(
            ui,
            "Screenshots",
            &mut d.capture_folder,
            config::default_capture_dir(),
        );

        ui.add_space(14.0);
        heading(ui, "APPEARANCE");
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
        ui.horizontal_wrapped(|ui| {
            let own = (crate::theme::OWN_ID, "ScreenCraft");
            let themes = crate::palette::ALL.iter().map(|p| (p.id, p.name));
            for (id, name) in themes.chain([own]) {
                if ui.selectable_label(d.theme == id, name).clicked() {
                    d.theme = id.into();
                }
            }
        });
        ui.label(
            RichText::new(
                "Shown at once. Save keeps it; closing without Save brings the old look back.",
            )
            .font(theme::font(12.0))
            .color(theme::muted()),
        );

        ui.add_space(14.0);
        heading(ui, "CAPTURE");
        ui.checkbox(
            &mut d.include_cursor,
            "Include the mouse pointer (toggle with M while capturing)",
        )
        .on_hover_text("The pointer is part of the screenshot");
        ui.checkbox(
            &mut d.show_main_window_after_capture,
            "Show the main window after every capture",
        )
        .on_hover_text("Off: ScreenCraft stays in the background");
        ui.horizontal(|ui| {
            ui.label("Delay for \"Delayed capture\"");
            int_field(ui, &mut d.delay_seconds, 1, 60, " s")
                .on_hover_text("Time to open a menu before the capture starts");
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Keep only the newest");
            int_field(ui, &mut d.keep_last, 0, 100_000, "")
                .on_hover_text("Type a number or drag sideways");
            ui.label(
                RichText::new("captures (0 = keep all; older ones go to the Recycle Bin)")
                    .color(theme::faint()),
            );
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("JPEG quality for \"Save as\"");
            ui.add(widgets::NumSlider::new(&mut d.jpeg_quality, 1..=100))
                .on_hover_text("Higher looks better and makes larger files; PNG is always exact");
        });

        ui.add_space(14.0);
        heading(ui, "VIDEO");
        ui.horizontal_wrapped(|ui| {
            ui.label("Quality");
            egui::ComboBox::from_id_salt("video-quality")
                .selected_text(d.video.quality.label())
                .show_ui(ui, |ui| {
                    for q in sc_core::video::Quality::ALL {
                        ui.selectable_value(&mut d.video.quality, q, q.label());
                    }
                })
                .response
                .on_hover_text("Higher quality makes larger files");
            ui.label(
                RichText::new(format!(
                    "{} frames per second, about {:.1} Mbit/s at Full HD",
                    d.video.quality.fps(),
                    d.video.quality.bitrate(1920, 1080) as f64 / 1_000_000.0
                ))
                .color(theme::faint()),
            );
        });
        ui.checkbox(
            &mut d.video.countdown,
            "Count down 3 seconds before recording",
        )
        .on_hover_text("Time to get ready; off starts at once");
        ui.horizontal(|ui| {
            ui.label("Stop automatically after");
            int_field(ui, &mut d.video.stop_after_minutes, 0, 600, " min")
                .on_hover_text("Ends a forgotten recording");
            ui.label(RichText::new("(0 = never)").color(theme::faint()));
        });
        ui.checkbox(&mut d.video.system_sound, "Record the system sound")
            .on_hover_text("What you hear from the speakers");
        ui.add_enabled_ui(d.video.system_sound, |ui| {
            ui.horizontal(|ui| {
                ui.label("System sound volume");
                ui.add(widgets::NumSlider::new(&mut d.video.system_volume, 0..=100).suffix(" %"))
                    .on_hover_text("Only in the video; the speakers stay as they are");
            });
        });
        ui.horizontal(|ui| {
            ui.label("Microphone");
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
                .width(240.0)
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
        ui.checkbox(&mut d.video.preview, "Play the video after recording")
            .on_hover_text("Opens it in the built-in player");
        hint(
            ui,
            "Videos are saved as MP4 (H.264 and AAC) in the capture folder. Stop a recording with Stop, a click on the tray icon or the video shortcut.",
        );

        ui.add_space(14.0);
        heading(ui, "GENERAL");
        ui.checkbox(
            &mut self.autostart,
            "Start ScreenCraft with Windows (runs in the background)",
        )
        .on_hover_text("The shortcuts work as soon as you are signed in");
        ui.horizontal_wrapped(|ui| {
            hint(
                ui,
                &format!("Configuration file: {}", config_path.display()),
            );
            if ui
                .small_button("Open")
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

fn heading(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::strong(11.5))
            .color(theme::accent_2())
            .extra_letter_spacing(1.2),
    );
    ui.add_space(2.0);
}

fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::font(12.0))
            .color(theme::muted()),
    );
}

fn folder_row(ui: &mut egui::Ui, label: &str, value: &mut Option<PathBuf>, default: PathBuf) {
    ui.label(RichText::new(label).font(theme::strong(13.0)));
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
    ui.add_space(6.0);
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
}
