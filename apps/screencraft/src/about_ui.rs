//! "About ScreenCraft" window: version, licence, folders and project links. Opens from
//! the tray menu and the side bar of the main window (REQ-26).

use std::path::Path;

use crate::egui;
use egui::{Align2, Color32, RichText, Vec2};

use crate::settings_ui::APP_VERSION;
use crate::theme;
use crate::widgets::{self, Kind};

const PROJECT_URL: &str = "https://github.com/wikischwemler-ops/ScreenCraft";
const RELEASES_URL: &str = "https://github.com/wikischwemler-ops/ScreenCraft/releases/latest";
const LICENCES_URL: &str =
    "https://github.com/wikischwemler-ops/ScreenCraft/blob/main/THIRD-PARTY-LICENSES.txt";

#[derive(Default)]
pub struct AboutUi {
    pub open: bool,
    logo: Option<([Color32; 2], egui::TextureHandle)>,
    copied: bool,
    pub updater: crate::updater::Updater,
}

impl AboutUi {
    pub fn open(&mut self) {
        self.open = true;
        self.copied = false;
    }

    /// Text for "Copy info": what a bug report needs.
    fn info_text(config_path: &Path, capture_dir: &Path) -> String {
        format!(
            "ScreenCraft {APP_VERSION} (Windows {})\nConfiguration: {}\nCapture folder: {}",
            std::env::consts::ARCH,
            config_path.display(),
            capture_dir.display()
        )
    }

    pub fn show(&mut self, ctx: &egui::Context, config_path: &Path, capture_dir: &Path) {
        if !self.open {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.open = false;
            return;
        }
        let colors = crate::theme::icon_colors();
        if self.logo.as_ref().is_some_and(|l| l.0 != colors) {
            self.logo = None;
        }
        let logo = self
            .logo
            .get_or_insert_with(|| {
                let size = 128;
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [size as usize, size as usize],
                    &crate::icon::rgba(size),
                );
                let logo = ctx.load_texture("about-logo", image, egui::TextureOptions::LINEAR);
                (colors, logo)
            })
            .1
            .clone();
        let screen = ctx.screen_rect();
        ctx.layer_painter(egui::LayerId::new(
            egui::Order::Middle,
            egui::Id::new("about-dim"),
        ))
        .rect_filled(screen, 0.0, Color32::from_black_alpha(140));
        let mut close = false;
        egui::Window::new("About ScreenCraft")
            .id(egui::Id::new("about-window"))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .fixed_size(Vec2::new(460.0_f32.min(screen.width() - 40.0), 0.0))
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .order(egui::Order::Foreground)
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(theme::panel())
                    .stroke(egui::Stroke::new(1.0_f32, theme::border()))
                    .inner_margin(26),
            )
            .show(ctx, |ui| {
                // frame margins, the row with Copy info and Close, and some air
                let max_h = (screen.height() - 140.0).max(120.0);
                widgets::always_show_scroll_bar(ui);
                egui::ScrollArea::vertical()
                    .max_height(max_h)
                    .min_scrolled_height(max_h)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                // room for the scroll bar beside the boxes
                ui.set_max_width(ui.available_width() - 12.0);
                ui.vertical_centered(|ui| {
                    ui.add(egui::Image::new(&logo).fit_to_exact_size(Vec2::splat(72.0)));
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("ScreenCraft")
                            .font(theme::strong(24.0))
                            .color(theme::text()),
                    );
                    ui.label(
                        RichText::new(format!("Version {APP_VERSION}"))
                            .font(theme::strong(14.0))
                            .color(theme::accent()),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Capture · Annotate · Share")
                            .font(theme::font(13.0))
                            .color(theme::muted()),
                    );
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(
                            "A fast, free screenshot tool for Windows 11, written in Rust. \
                             No account, no cloud. Network only to look for updates (once a day) and when you check yourself.",
                        )
                        .font(theme::font(13.0))
                        .color(theme::text()),
                    );
                });
                ui.add_space(16.0);
                egui::Frame::NONE
                    .fill(theme::surface())
                    .stroke(egui::Stroke::new(1.0_f32, theme::border()))
                    .corner_radius(10.0)
                    .inner_margin(14)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        egui::Grid::new("about-grid")
                            .num_columns(2)
                            .spacing([16.0, 8.0])
                            .show(ui, |ui| {
                                let row = |ui: &mut egui::Ui, k: &str, v: String| {
                                    ui.label(
                                        RichText::new(k)
                                            .font(theme::font(12.5))
                                            .color(theme::muted()),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(v)
                                                .font(theme::font(12.5))
                                                .color(theme::text()),
                                        )
                                        .truncate(),
                                    )
                                    .on_hover_text_at_pointer("Click \"Copy info\" to copy");
                                    ui.end_row();
                                };
                                row(ui, "Version", APP_VERSION.to_string());
                                row(
                                    ui,
                                    "Platform",
                                    format!("Windows, {}", std::env::consts::ARCH),
                                );
                                row(ui, "Licence", "MIT, free for everyone".into());
                                row(ui, "Captures", capture_dir.display().to_string());
                                row(ui, "Settings", config_path.display().to_string());
                            });
                    });
                ui.add_space(14.0);
                self.update_section(ui);
                ui.add_space(14.0);
                ui.horizontal_wrapped(|ui| {
                    let link = |ui: &mut egui::Ui, text: &str, tip: &str, url: &str| {
                        if widgets::button(ui, None, text, Kind::Secondary, true)
                            .on_hover_text(tip)
                            .clicked()
                        {
                            let _ = open::that_detached(url);
                        }
                    };
                    link(
                        ui,
                        "Project page",
                        "Opens the project on GitHub",
                        PROJECT_URL,
                    );
                    link(
                        ui,
                        "Latest version",
                        "Opens the newest release with installer and release notes",
                        RELEASES_URL,
                    );
                    link(
                        ui,
                        "Licences",
                        "Third-party components and their licences",
                        LICENCES_URL,
                    );
                });
                    });
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    let label = if self.copied { "Copied" } else { "Copy info" };
                    if widgets::button(ui, None, label, Kind::Ghost, true)
                        .on_hover_text("Copies version and folders, e.g. for a bug report")
                        .clicked()
                    {
                        ctx.copy_text(Self::info_text(config_path, capture_dir));
                        self.copied = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::button(ui, None, "Close", Kind::Primary, true).clicked() {
                            close = true;
                        }
                    });
                });
            });
        if close {
            self.open = false;
        }
    }

    /// "Check for updates" with its result (see `updater`).
    fn update_section(&mut self, ui: &mut egui::Ui) {
        use crate::updater::State;
        let ctx = ui.ctx().clone();
        egui::Frame::NONE
            .fill(theme::surface())
            .stroke(egui::Stroke::new(1.0_f32, theme::border()))
            .corner_radius(10.0)
            .inner_margin(14)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let state = self.updater.state();
                let (text, color) = match &state {
                    State::Idle => (
                        "Looks on GitHub for a newer version.".to_string(),
                        theme::muted(),
                    ),
                    State::Checking => ("Checking for updates …".to_string(), theme::muted()),
                    State::UpToDate => (
                        format!(
                            "ScreenCraft is up to date ({}).",
                            crate::updater::current_version()
                        ),
                        theme::text(),
                    ),
                    State::Available(r) => (
                        format!(
                            "Version {} is available (you have {}). \
                             The setup wizard opens, ScreenCraft closes.",
                            r.version,
                            crate::updater::current_version()
                        ),
                        theme::accent(),
                    ),
                    State::Downloading(v) => (
                        format!("Downloading version {v} and checking it …"),
                        theme::muted(),
                    ),
                    State::Failed(e) => (e.clone(), Color32::from_rgb(220, 70, 60)),
                };
                ui.horizontal(|ui| {
                    ui.add(
                        egui::Label::new(RichText::new(text).font(theme::font(13.0)).color(color))
                            .wrap(),
                    );
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let busy = self.updater.busy();
                    if busy {
                        ui.spinner();
                    }
                    if let State::Available(r) = &state {
                        if widgets::button(ui, None, "Download and install", Kind::Primary, !busy)
                            .on_hover_text(
                                "Downloads the installer, checks it and starts the setup wizard",
                            )
                            .clicked()
                        {
                            self.updater.install(&ctx, r.clone());
                        }
                    } else if widgets::button(ui, None, "Check for updates", Kind::Secondary, !busy)
                        .on_hover_text("Asks GitHub for the newest release")
                        .clicked()
                    {
                        self.updater.check(&ctx);
                    }
                });
            });
    }
}
