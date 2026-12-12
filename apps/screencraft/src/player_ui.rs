//! Built-in video player (VREQ-10 to VREQ-14, VREQ-20): plays a video with
//! sound, trims it with two markers and saves the part as MP4 or GIF, exports
//! the current picture or deletes the video.

use crate::egui::{self, Color32, FontId, Pos2, Rect as ERect, Sense, Stroke, Vec2};
use crate::theme;
use sc_platform::video::player::{self, Info, Player, Progress};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

const ACCENT: Color32 = Color32::from_rgb(56, 152, 236);
const BG: Color32 = Color32::from_rgb(38, 40, 46);
const PANEL: Color32 = Color32::from_rgb(52, 55, 62);
/// Controls below the picture.
const CONTROLS_H: f32 = 178.0;

/// What the app has to do after a frame of the player.
#[derive(Default)]
pub struct PlayerResult {
    pub keep: bool,
    /// A new file (MP4, GIF or PNG) was written.
    pub saved: Option<PathBuf>,
    /// The video was moved to the Recycle Bin.
    pub deleted: bool,
}

struct Job {
    label: &'static str,
    progress: Progress,
    rx: Receiver<anyhow::Result<PathBuf>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Grab {
    Start,
    End,
    Head,
}

pub struct PlayerWindow {
    pub path: PathBuf,
    id: egui::ViewportId,
    player: Option<Player>,
    info: Info,
    tex: Option<egui::TextureHandle>,
    start: f64,
    end: f64,
    original: bool,
    normalize: bool,
    job: Option<Job>,
    message: Option<(String, bool)>,
    grab: Option<Grab>,
    focus: bool,
    autoplay: bool,
}

impl PlayerWindow {
    pub fn open(path: PathBuf, autoplay: bool) -> anyhow::Result<PlayerWindow> {
        let player = Player::open(&path)?;
        let info = player.info();
        Ok(PlayerWindow {
            id: egui::ViewportId::from_hash_of(("sc-player", &path)),
            path,
            player: Some(player),
            info,
            tex: None,
            start: 0.0,
            end: info.duration,
            original: false,
            normalize: false,
            job: None,
            message: None,
            grab: None,
            focus: true,
            autoplay,
        })
    }

    pub fn focus(&mut self) {
        self.focus = true;
    }

    pub fn show(&mut self, ctx: &egui::Context) -> PlayerResult {
        let name = self
            .path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let (vw, vh) = (self.info.width as f32, self.info.height as f32);
        let k = (960.0 / vw).min(540.0 / vh).min(1.0);
        let size = [(vw * k).max(640.0), vh * k + CONTROLS_H];
        let builder = egui::ViewportBuilder::default()
            .with_title(format!("{name} – ScreenCraft Player"))
            .with_inner_size(size)
            .with_min_inner_size([560.0, 360.0])
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: crate::icon::rgba(64),
                width: 64,
                height: 64,
            }));
        let id = self.id;
        ctx.show_viewport_immediate(id, builder, |ctx, _| self.ui(ctx))
    }

    fn ui(&mut self, ctx: &egui::Context) -> PlayerResult {
        let mut res = PlayerResult {
            keep: true,
            ..Default::default()
        };
        if std::mem::take(&mut self.focus) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            res.keep = false;
            return res;
        }
        let Some(p) = self.player.as_ref() else {
            res.keep = false;
            return res;
        };
        if std::mem::take(&mut self.autoplay) {
            p.play();
        }
        if let Some(f) = p.take_frame() {
            let img = egui::ColorImage::from_rgba_unmultiplied(
                [f.width as usize, f.height as usize],
                &f.rgba,
            );
            match &mut self.tex {
                Some(t) => t.set(img, egui::TextureOptions::LINEAR),
                None => {
                    self.tex =
                        Some(ctx.load_texture("sc-player", img, egui::TextureOptions::LINEAR))
                }
            }
        }
        if let Some(e) = p.error() {
            self.message = Some((e, true));
        }
        // stop at the end marker
        let mut pos = p.position();
        if p.is_playing() && pos >= self.end {
            p.pause();
            p.seek(self.end);
            pos = self.end;
        }
        self.keys(ctx, pos);
        self.finish_job(&mut res);

        egui::TopBottomPanel::bottom("player-controls")
            .exact_height(CONTROLS_H)
            .frame(
                egui::Frame::NONE
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(14, 8)),
            )
            .show(ctx, |ui| self.controls(ui, &mut res));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::BLACK))
            .show(ctx, |ui| self.picture(ui));

        let busy = self.job.is_some();
        let playing = self.player.as_ref().is_some_and(|p| p.is_playing());
        if playing || busy || self.tex.is_none() {
            ctx.request_repaint_after(Duration::from_millis(10));
        } else {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
        res
    }

    fn picture(&mut self, ui: &mut egui::Ui) {
        let Some(tex) = &self.tex else {
            return;
        };
        let full = ui.max_rect();
        let tsize = tex.size_vec2();
        if self.original {
            egui::ScrollArea::both().show(ui, |ui| {
                ui.image((tex.id(), tsize));
            });
        } else {
            let k = (full.width() / tsize.x).min(full.height() / tsize.y);
            let r = ERect::from_center_size(full.center(), tsize * k);
            ui.painter().image(
                tex.id(),
                r,
                ERect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        // a click on the picture plays or pauses
        let resp = ui.interact(full, ui.id().with("pic"), Sense::click());
        if resp.clicked() {
            self.toggle();
        }
    }

    fn toggle(&mut self) {
        let Some(p) = &self.player else { return };
        if p.is_playing() {
            p.pause();
        } else {
            let pos = p.position();
            if pos >= self.end - 0.02 || pos < self.start {
                p.seek(self.start);
            }
            p.play();
        }
    }

    fn keys(&mut self, ctx: &egui::Context, pos: f64) {
        let (space, left, right, home, end, ctrl, shift) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Space),
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::Home),
                i.key_pressed(egui::Key::End),
                i.modifiers.ctrl,
                i.modifiers.shift,
            )
        });
        if space {
            self.toggle();
        }
        let step = if left {
            -1.0
        } else if right {
            1.0
        } else {
            0.0
        };
        let dur = self.info.duration;
        let Some(p) = &self.player else { return };
        if step != 0.0 {
            if ctrl {
                self.start = (self.start + step * 0.1).clamp(0.0, self.end - 0.1);
                p.seek(self.start);
            } else if shift {
                self.end = (self.end + step * 0.1).clamp(self.start + 0.1, dur);
                p.seek(self.end);
            } else {
                p.seek((pos + step).clamp(0.0, dur));
            }
        }
        if home {
            p.seek(self.start);
        }
        if end {
            p.seek(self.end);
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui, res: &mut PlayerResult) {
        // the player always has the dark look, whatever the app look is
        *ui.visuals_mut() = egui::Visuals::dark();
        ui.visuals_mut().override_text_color = Some(Color32::from_gray(225));
        ui.visuals_mut().widgets.inactive.weak_bg_fill = PANEL;
        ui.visuals_mut().widgets.inactive.bg_fill = PANEL;
        let pos = self.player.as_ref().map_or(0.0, |p| p.position());
        let playing = self.player.as_ref().is_some_and(|p| p.is_playing());
        // first row: options
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.original, "Original size")
                .on_hover_text("Show the video pixel for pixel instead of fitted to the window");
            ui.add_space(12.0);
            if ui
                .add_enabled(self.job.is_none(), egui::Button::new("📷  Export picture"))
                .on_hover_text("Save the picture shown now as PNG in the library")
                .clicked()
            {
                self.export_picture(pos);
            }
            ui.add_space(12.0);
            ui.add_enabled(
                self.info.has_audio,
                egui::Checkbox::new(&mut self.normalize, "Normalize sound"),
            )
            .on_hover_text(
                "Make the sound as loud as possible without distortion when saving as MP4",
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{} × {} · {:.0} fps",
                        self.info.width, self.info.height, self.info.fps
                    ))
                    .color(Color32::from_gray(150)),
                );
            });
        });
        // time
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new(format!(
                    "{} / {}",
                    player::clock(pos),
                    player::clock(self.info.duration)
                ))
                .font(FontId::monospace(14.0))
                .strong(),
            );
            let sel = self.end - self.start;
            if sel + 0.01 < self.info.duration {
                ui.label(
                    egui::RichText::new(format!(
                        "Selected {} – {} ({})",
                        player::clock(self.start),
                        player::clock(self.end),
                        player::clock(sel)
                    ))
                    .font(theme::font(11.5))
                    .color(Color32::from_gray(160)),
                );
            }
        });
        // timeline with play button
        let (row, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 52.0), Sense::hover());
        ui.painter().rect_filled(row, 10.0, PANEL);
        let btn = ERect::from_center_size(
            Pos2::new(row.left() + 30.0, row.center().y),
            Vec2::splat(34.0),
        );
        let b = ui
            .interact(btn, ui.id().with("play"), Sense::click())
            .on_hover_text(if playing {
                "Pause (Space)"
            } else {
                "Play (Space)"
            });
        ui.painter().circle_filled(
            btn.center(),
            17.0,
            if b.hovered() {
                Color32::from_rgb(90, 175, 245)
            } else {
                ACCENT
            },
        );
        if playing {
            for dx in [-4.5, 4.5] {
                ui.painter().rect_filled(
                    ERect::from_center_size(
                        btn.center() + Vec2::new(dx, 0.0),
                        Vec2::new(4.0, 13.0),
                    ),
                    1.0,
                    Color32::WHITE,
                );
            }
        } else {
            let c = btn.center() + Vec2::new(2.0, 0.0);
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    c + Vec2::new(-5.0, -8.0),
                    c + Vec2::new(8.0, 0.0),
                    c + Vec2::new(-5.0, 8.0),
                ],
                Color32::WHITE,
                Stroke::NONE,
            ));
        }
        if b.clicked() {
            self.toggle();
        }
        let track = ERect::from_min_max(
            Pos2::new(btn.right() + 20.0, row.top()),
            Pos2::new(row.right() - 20.0, row.bottom()),
        );
        self.timeline(ui, track, pos);

        // buttons
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if let Some(job) = &self.job {
                let v = job.progress.permille.load(Ordering::Relaxed) as f32 / 1000.0;
                ui.add(
                    egui::ProgressBar::new(v)
                        .desired_width(260.0)
                        .text(format!("{} … {:.0} %", job.label, v * 100.0)),
                );
                if ui.button("Cancel").clicked() {
                    job.progress.cancel.store(true, Ordering::Relaxed);
                }
            } else if let Some((m, err)) = &self.message {
                ui.label(egui::RichText::new(m).color(if *err {
                    Color32::from_rgb(240, 110, 100)
                } else {
                    Color32::from_rgb(120, 210, 140)
                }));
            } else {
                ui.label(
                    egui::RichText::new("Drag the blue markers to keep only a part")
                        .color(Color32::from_gray(150)),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let idle = self.job.is_none();
                let big = |t: &str| egui::Button::new(egui::RichText::new(t).size(14.0)).min_size(Vec2::new(0.0, 32.0));
                if ui
                    .add_enabled(idle, big("🗑  Delete"))
                    .on_hover_text("Move the video to the Recycle Bin and close the player")
                    .clicked()
                {
                    self.player = None; // release the file first
                    match sc_core::workspace::delete(std::slice::from_ref(&self.path)) {
                        Ok(()) => {
                            res.deleted = true;
                            res.keep = false;
                        }
                        Err(e) => {
                            self.message = Some((format!("Cannot delete: {e}"), true));
                            if let Ok(p) = Player::open(&self.path) {
                                self.player = Some(p);
                            }
                        }
                    }
                    return;
                }
                if ui
                    .add_enabled(idle, big("💾  Save as MP4"))
                    .on_hover_text("Save the selected part as a new MP4 video")
                    .clicked()
                {
                    self.save(false);
                }
                if ui
                    .add_enabled(idle, big("🎞  Save as GIF"))
                    .on_hover_text("Save the selected part as an animated GIF (10 frames per second, at most 800 pixels wide)")
                    .clicked()
                {
                    self.save(true);
                }
            });
        });
    }

    fn timeline(&mut self, ui: &mut egui::Ui, track: ERect, pos: f64) {
        let dur = self.info.duration.max(0.001);
        let x_of = |t: f64| track.left() + (t / dur) as f32 * track.width();
        let t_of = |x: f32| (((x - track.left()) / track.width()) as f64 * dur).clamp(0.0, dur);
        let y = track.center().y;
        let painter = ui.painter().clone();
        painter.line_segment(
            [Pos2::new(track.left(), y), Pos2::new(track.right(), y)],
            Stroke::new(4.0_f32, Color32::from_gray(90)),
        );
        let (xs, xe) = (x_of(self.start), x_of(self.end));
        painter.line_segment(
            [Pos2::new(xs, y), Pos2::new(xe, y)],
            Stroke::new(4.0_f32, ACCENT),
        );
        for x in [xs, xe] {
            let m = ERect::from_center_size(Pos2::new(x, y), Vec2::new(10.0, 24.0));
            painter.rect_filled(m, 5.0, Color32::WHITE);
            painter.rect_stroke(
                m,
                5.0,
                Stroke::new(2.5_f32, ACCENT),
                egui::StrokeKind::Inside,
            );
        }
        let xh = x_of(pos);
        painter.line_segment(
            [Pos2::new(xh, y - 14.0), Pos2::new(xh, y)],
            Stroke::new(2.0_f32, ACCENT),
        );
        painter.circle_filled(Pos2::new(xh, y - 15.0), 6.0, ACCENT);

        let resp = ui.interact(track, ui.id().with("timeline"), Sense::click_and_drag());
        if let Some(h) = resp.hover_pos() {
            let tip = player::clock(t_of(h.x));
            resp.clone().on_hover_text_at_pointer(tip);
        }
        let Some(p) = &self.player else { return };
        if resp.drag_started() {
            if let Some(o) = ui.input(|i| i.pointer.press_origin()) {
                let near = |x: f32| (o.x - x).abs() <= 9.0 && o.y > y - 8.0;
                self.grab = Some(if near(xs) && (!near(xe) || o.x < xs) {
                    Grab::Start
                } else if near(xe) {
                    Grab::End
                } else {
                    Grab::Head
                });
            }
        }
        if let (Some(g), Some(ptr)) = (self.grab, resp.interact_pointer_pos()) {
            if resp.dragged() {
                let t = t_of(ptr.x);
                match g {
                    Grab::Start => {
                        self.start = t.min(self.end - 0.1).max(0.0);
                        p.seek(self.start);
                    }
                    Grab::End => {
                        self.end = t.max(self.start + 0.1).min(dur);
                        p.seek(self.end);
                    }
                    Grab::Head => p.seek(t),
                }
            }
        }
        if resp.drag_stopped() {
            self.grab = None;
        }
        if resp.clicked() {
            if let Some(ptr) = resp.interact_pointer_pos() {
                p.seek(t_of(ptr.x));
            }
        }
    }

    fn target(&self, ext: &str) -> PathBuf {
        let dir = self
            .path
            .parent()
            .map(|d| d.to_path_buf())
            .unwrap_or_default();
        let base = sc_core::naming::base_name(chrono::Local::now().naive_local());
        sc_core::naming::unique_path(&dir, &base, ext)
    }

    fn save(&mut self, gif: bool) {
        if let Some(p) = &self.player {
            p.pause();
        }
        let (src, start, end, normalize) =
            (self.path.clone(), self.start, self.end, self.normalize);
        let dst = self.target(if gif { "gif" } else { "mp4" });
        let progress = Progress::default();
        let pr = progress.clone();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let r = if gif {
                player::save_gif(&src, &dst, start, end, 10, 800, &pr)
            } else {
                player::save_mp4(&src, &dst, start, end, normalize, &pr)
            };
            if r.is_err() {
                let _ = std::fs::remove_file(&dst);
            }
            let _ = tx.send(r);
        });
        self.message = None;
        self.job = Some(Job {
            label: if gif { "Saving GIF" } else { "Saving MP4" },
            progress,
            rx,
        });
    }

    fn export_picture(&mut self, pos: f64) {
        let src = self.path.clone();
        let dst = self.target("png");
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let r = player::frame_at(&src, pos).and_then(|f| {
                let img = image::RgbaImage::from_raw(f.width, f.height, f.rgba)
                    .ok_or_else(|| anyhow::anyhow!("bad picture"))?;
                img.save(&dst)?;
                Ok(dst)
            });
            let _ = tx.send(r);
        });
        self.job = Some(Job {
            label: "Exporting picture",
            progress: Progress::default(),
            rx,
        });
    }

    fn finish_job(&mut self, res: &mut PlayerResult) {
        let Some(job) = &self.job else { return };
        let Ok(r) = job.rx.try_recv() else { return };
        self.job = None;
        self.message = Some(match r {
            Ok(path) => {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                res.saved = Some(path);
                (format!("Saved: {name}"), false)
            }
            Err(e) if e.to_string().contains("cancelled") => ("Cancelled".into(), false),
            Err(e) => (format!("Failed: {e:#}"), true),
        });
    }
}
