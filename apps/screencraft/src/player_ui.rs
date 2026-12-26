//! Built-in video player (VREQ-10 to VREQ-14, VREQ-20): plays a video with
//! sound, trims it with two markers and saves the part as MP4 or GIF, exports
//! the current picture or deletes the video.

use crate::egui::{self, Color32, FontId, Pos2, Rect as ERect, Sense, Stroke, Vec2};
use crate::theme;
use crate::widgets;
use sc_core::subtitles::{self, Cue};
use sc_platform::video::player::{self, Info, Player, Progress};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

const ACCENT: Color32 = Color32::from_rgb(56, 152, 236);
const BG: Color32 = Color32::from_rgb(38, 40, 46);
const PANEL: Color32 = Color32::from_rgb(52, 55, 62);
/// Controls below the picture.
const CONTROLS_H: f32 = 210.0;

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
    /// File written by the last save or export, for "Show in folder".
    last_saved: Option<PathBuf>,
    grab: Option<Grab>,
    focus: bool,
    autoplay: bool,
    subs: Vec<Cue>,
    subs_open: bool,
    sub_sel: Option<usize>,
}

impl PlayerWindow {
    pub fn open(path: PathBuf, autoplay: bool) -> anyhow::Result<PlayerWindow> {
        let player = Player::open(&path)?;
        let path_for_subs = path.clone();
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
            last_saved: None,
            grab: None,
            focus: true,
            autoplay,
            subs: subtitles::load(&path_for_subs),
            subs_open: false,
            sub_sel: None,
        })
    }

    pub fn focus(&mut self) {
        self.focus = true;
    }

    /// Starts playing (from the start when at the end); before the video is
    /// loaded it plays as soon as it is ready.
    pub fn play(&mut self) {
        match &self.player {
            Some(p) if !p.is_playing() => self.toggle(),
            Some(_) => {}
            None => self.autoplay = true,
        }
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
        ctx.show_viewport_immediate(id, builder, |ctx, _| {
            crate::theme::sync_modifiers(ctx);
            self.ui(ctx)
        })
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

        self.layout(ctx, &mut res);

        let busy = self.job.is_some();
        let playing = self.player.as_ref().is_some_and(|p| p.is_playing());
        if playing || busy || self.tex.is_none() {
            ctx.request_repaint_after(Duration::from_millis(10));
        } else {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
        res
    }

    fn layout(&mut self, ctx: &egui::Context, res: &mut PlayerResult) {
        egui::TopBottomPanel::bottom("player-controls")
            .exact_height(CONTROLS_H)
            .frame(
                egui::Frame::NONE
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(14, 8)),
            )
            .show(ctx, |ui| self.controls(ui, res));
        if self.subs_open {
            egui::SidePanel::right("player-subs")
                .exact_width(400.0)
                .resizable(false)
                .frame(
                    egui::Frame::NONE
                        .fill(BG)
                        .inner_margin(egui::Margin::symmetric(10, 8)),
                )
                .show(ctx, |ui| self.subtitle_editor(ui));
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(Color32::BLACK))
            .show(ctx, |ui| self.picture(ui));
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
        if !self.original {
            let k = (full.width() / tsize.x).min(full.height() / tsize.y);
            let r = ERect::from_center_size(full.center(), tsize * k);
            self.paint_subtitles(ui, r, k);
        }
    }

    /// Subtitles over the picture, at the place and size they get in the saved
    /// video. They can be dragged to a new place.
    fn paint_subtitles(&mut self, ui: &mut egui::Ui, r: ERect, k: f32) {
        let (pos, playing) = self
            .player
            .as_ref()
            .map_or((0.0, false), |p| (p.position(), p.is_playing()));
        let mut list = subtitles::shown(&self.subs, pos);
        // the selected subtitle stays visible while it is being placed
        if let Some(s) = self.sub_sel.filter(|s| *s < self.subs.len()) {
            if !playing && !list.contains(&s) && !self.subs[s].text.trim().is_empty() {
                list.push(s);
            }
        }
        let mut moved = false;
        for i in list {
            let c = &self.subs[i];
            let size = subtitles::font_size(self.info.height) * c.scale * k;
            let galley = ui.painter().layout(
                c.text.trim().to_string(),
                FontId::proportional(size),
                Color32::WHITE,
                r.width() * 0.95,
            );
            let pad = size * 0.4;
            let bw = galley.size().x + 2.0 * pad;
            let bh = galley.size().y + pad;
            let (ox, oy) = subtitles::box_origin(c, bw, bh, r.width(), r.height());
            let b = ERect::from_min_size(r.min + Vec2::new(ox, oy), Vec2::new(bw, bh));
            ui.painter()
                .rect_filled(b, 0.0, Color32::from_black_alpha(165));
            ui.painter().galley(
                Pos2::new(b.center().x - galley.size().x / 2.0, b.top() + pad / 2.0),
                galley,
                Color32::WHITE,
            );
            let drag = ui
                .interact(b, ui.id().with(("sub", i)), Sense::click_and_drag())
                .on_hover_cursor(egui::CursorIcon::Grab)
                .on_hover_text("Drag to move the text");
            let blue = Color32::from_rgb(80, 170, 255);
            if self.sub_sel == Some(i) && self.subs_open {
                ui.painter().rect_stroke(
                    b.expand(2.0),
                    2.0,
                    Stroke::new(1.5_f32, blue),
                    egui::StrokeKind::Outside,
                );
                // corner handles: drag to change the text size
                let frame = b.expand(2.0);
                for (n, corner) in [
                    frame.left_top(),
                    frame.right_top(),
                    frame.left_bottom(),
                    frame.right_bottom(),
                ]
                .into_iter()
                .enumerate()
                {
                    let hr = ERect::from_center_size(corner, Vec2::splat(10.0));
                    let cursor = if n == 0 || n == 3 {
                        egui::CursorIcon::ResizeNwSe
                    } else {
                        egui::CursorIcon::ResizeNeSw
                    };
                    let h = ui
                        .interact(
                            hr.expand(3.0),
                            ui.id().with(("sub-size", i, n)),
                            Sense::drag(),
                        )
                        .on_hover_cursor(cursor)
                        .on_hover_text("Drag to change the text size");
                    ui.painter().rect_filled(hr, 2.0, Color32::WHITE);
                    ui.painter().rect_stroke(
                        hr,
                        2.0,
                        Stroke::new(1.5_f32, blue),
                        egui::StrokeKind::Inside,
                    );
                    if h.dragged() {
                        if let Some(p) = h.interact_pointer_pos() {
                            let half = (b.size() / 2.0).length().max(1.0);
                            let now = (p - b.center()).length().max(4.0);
                            let c = &mut self.subs[i];
                            c.scale = (c.scale * now / half).clamp(0.4, 3.0);
                        }
                    }
                    if h.drag_stopped() {
                        moved = true;
                    }
                }
            }
            if drag.drag_started() || drag.clicked() {
                self.sub_sel = Some(i);
                self.subs_open = true;
            }
            if drag.dragged() {
                let d = drag.drag_delta();
                let c = &mut self.subs[i];
                c.x = (c.x + d.x / r.width()).clamp(0.0, 1.0);
                c.y = (c.y + d.y / r.height()).clamp(0.0, 1.0);
            }
            if drag.drag_stopped() {
                moved = true;
            }
        }
        if moved {
            self.store_subs();
        }
    }

    fn store_subs(&mut self) {
        if let Err(e) = subtitles::save(&self.path, &self.subs) {
            self.message = Some((format!("Cannot save the subtitles: {e}"), true));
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
                self.start = (self.start + step * 0.1).clamp(0.0, (self.end - 0.1).max(0.0));
                p.seek(self.start);
            } else if shift {
                self.end = (self.end + step * 0.1).clamp((self.start + 0.1).min(dur), dur);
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
        crisp_dark(ui);
        ui.visuals_mut().override_text_color = Some(Color32::from_gray(225));
        ui.visuals_mut().widgets.inactive.weak_bg_fill = PANEL;
        ui.visuals_mut().widgets.inactive.bg_fill = PANEL;
        let pos = self.player.as_ref().map_or(0.0, |p| p.position());
        let playing = self.player.as_ref().is_some_and(|p| p.is_playing());
        let narrow = ui.available_width() < 700.0;
        let gap = if narrow { 2.0 } else { 12.0 };
        // first row: options
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.original, "Original size")
                .on_hover_text("Show the video pixel for pixel instead of fitted to the window");
            ui.add_space(gap);
            if ui
                .add_enabled(self.job.is_none(), egui::Button::new("📷  Export picture"))
                .on_hover_text("Save the picture shown now as PNG in the library")
                .clicked()
            {
                self.export_picture(pos);
            }
            ui.add_space(gap);
            let label = if self.subs.is_empty() {
                "💬  Subtitles".to_string()
            } else {
                format!("💬  Subtitles ({})", self.subs.len())
            };
            if ui
                .selectable_label(self.subs_open, label)
                .on_hover_text(
                    "Lay text over the video for a chosen time; it is burned in when you save",
                )
                .clicked()
            {
                self.subs_open = !self.subs_open;
            }
            ui.add_space(gap);
            ui.add_enabled(
                self.info.has_audio,
                egui::Checkbox::new(&mut self.normalize, "Normalize sound"),
            )
            .on_hover_text(
                "Make the sound as loud as possible without distortion when saving as MP4",
            );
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
            // always there, so that the row does not come and go while trimming
            let mut line = format!(
                "{} × {} · {:.0} fps",
                self.info.width, self.info.height, self.info.fps
            );
            let sel = self.end - self.start;
            if sel + 0.01 < self.info.duration {
                line += &format!(
                    "   ·   Selected {} – {} ({})",
                    player::clock(self.start),
                    player::clock(self.end),
                    player::clock(sel)
                );
            }
            ui.label(
                egui::RichText::new(line)
                    .font(theme::font(11.5))
                    .color(Color32::from_gray(160)),
            );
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
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let idle = self.job.is_none();
                let big = |t: &str| egui::Button::new(egui::RichText::new(t).size(14.0)).min_size(Vec2::new(0.0, 32.0));
                if ui
                    .add_enabled(idle, big("🗑  Delete"))
                    .on_hover_text("Move the video to the Recycle Bin and close the player")
                    .clicked()
                {
                    self.player = None; // release the file first
                    let mut files = vec![self.path.clone()];
                    let srt = subtitles::sidecar(&self.path);
                    if srt.exists() {
                        files.push(srt);
                    }
                    match sc_core::workspace::delete(&files) {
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
                // what is left of the row belongs to the message
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    self.message_line(ui, narrow);
                });
            });
        });
    }

    /// Progress, last message or hint in the room beside the save buttons.
    fn message_line(&mut self, ui: &mut egui::Ui, narrow: bool) {
        let room = ui.available_width();
        if let Some(job) = &self.job {
            let v = job.progress.permille.load(Ordering::Relaxed) as f32 / 1000.0;
            ui.add(
                egui::ProgressBar::new(v)
                    .desired_width((room - 84.0).clamp(40.0, 260.0))
                    .text(format!("{} … {:.0} %", job.label, v * 100.0)),
            );
            if ui.button("Cancel").clicked() {
                job.progress.cancel.store(true, Ordering::Relaxed);
            }
        } else if let Some((m, err)) = self.message.clone() {
            let saved = self.last_saved.clone().filter(|_| !err);
            let button = match (&saved, narrow) {
                (None, _) => 0.0,
                (Some(_), true) => 52.0,
                (Some(_), false) => 156.0,
            };
            ui.scope(|ui| {
                ui.set_max_width((room - button).max(20.0));
                let text = egui::RichText::new(&m).color(if err {
                    Color32::from_rgb(240, 110, 100)
                } else {
                    Color32::from_rgb(120, 210, 140)
                });
                ui.add(egui::Label::new(text).truncate()).on_hover_text(&m);
            });
            if let Some(p) = saved {
                let label = if narrow {
                    "📂"
                } else {
                    "📂  Show in folder"
                };
                if ui
                    .button(label)
                    .on_hover_text("Open Explorer where the file was saved")
                    .clicked()
                {
                    if let Err(e) = crate::app::show_in_explorer(p) {
                        self.message = Some((format!("Cannot open Explorer: {e}"), true));
                    }
                }
            }
        } else {
            ui.add(
                egui::Label::new(
                    egui::RichText::new("Drag the blue markers to keep only a part")
                        .size(if narrow { 12.0 } else { 14.0 })
                        .color(Color32::from_gray(150)),
                )
                .wrap(),
            );
        }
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

    /// List of subtitles with start, end and text (saved next to the video at once).
    fn subtitle_editor(&mut self, ui: &mut egui::Ui) {
        crisp_dark(ui);
        let pos = self.player.as_ref().map_or(0.0, |p| p.position());
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Subtitles").strong().size(15.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button("Close")
                    .on_hover_text("Close the list")
                    .clicked()
                {
                    self.subs_open = false;
                }
            });
        });
        // low windows: the buttons scroll away with the list
        let room = ui.available_height();
        widgets::always_show_scroll_bar(ui);
        egui::ScrollArea::vertical().id_salt("subtitle-panel").show(ui, |ui| {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if ui
                .button("➕ Add here")
                .on_hover_text("New subtitle from the current position, 2 seconds long")
                .clicked()
            {
                self.subs.push(Cue::new(
                    pos,
                    (pos + 2.0).min(self.info.duration.max(pos + 0.1)),
                    "",
                ));
                self.subs.sort_by(|a, b| a.start.total_cmp(&b.start));
                self.sub_sel = self
                    .subs
                    .iter()
                    .position(|c| c.start == pos && c.text.is_empty());
                changed = true;
            }
            let sel = self.sub_sel.filter(|i| *i < self.subs.len());
            ui.add_enabled_ui(sel.is_some(), |ui| {
                if ui
                    .button("Start = position")
                    .on_hover_text("The selected subtitle starts at the current position")
                    .clicked()
                {
                    if let Some(c) = sel.and_then(|i| self.subs.get_mut(i)) {
                        c.start = pos;
                        if c.end <= c.start {
                            c.end = c.start + 2.0;
                        }
                        changed = true;
                    }
                }
                if ui
                    .button("End = position")
                    .on_hover_text("The selected subtitle ends at the current position")
                    .clicked()
                {
                    if let Some(c) = sel.and_then(|i| self.subs.get_mut(i)) {
                        c.end = pos.max(c.start + 0.1);
                        changed = true;
                    }
                }
                if ui
                    .button("🗑 Delete")
                    .on_hover_text("Delete the selected subtitle")
                    .clicked()
                {
                    if let Some(i) = sel {
                        self.subs.remove(i);
                        self.sub_sel = None;
                        changed = true;
                    }
                }
            });
        });
        ui.add_space(6.0);
        if self.subs.is_empty() {
            ui.label(
                egui::RichText::new(
                    "Go to the place in the video, click \"Add here\" and type the text. It shows during playback and is burned into saved MP4 and GIF files.",
                )
                .color(Color32::from_gray(160)),
            );
        }
        let fmt = |v: f64, _r: std::ops::RangeInclusive<usize>| subtitles::srt_time(v);
        let parse = |s: &str| {
            let s = s.trim().replace(',', ".");
            let mut sec = 0.0;
            for part in s.split(':') {
                sec = sec * 60.0 + part.trim().parse::<f64>().ok()?;
            }
            Some(sec)
        };
        let dur = self.info.duration;
        // too little room for a list of its own: the panel scrolls as one
            let left = room - ui.min_rect().height() - 10.0;
            let as_one = left < 240.0;
        egui::ScrollArea::vertical()
            .id_salt("subtitle-list")
            .max_height(if as_one { f32::INFINITY } else { left })
.min_scrolled_height(if as_one { 100_000.0 } else { 64.0 })
            .show(ui, |ui| {
            widgets::scrolled_page(ui, |ui| {
            for (i, c) in self.subs.iter_mut().enumerate() {
                let selected = self.sub_sel == Some(i);
                let frame = egui::Frame::NONE
                    .fill(if selected {
                        Color32::from_rgb(40, 70, 105)
                    } else {
                        PANEL
                    })
                    .corner_radius(6.0)
                    .inner_margin(egui::Margin::same(6));
                let resp = frame
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(selected, format!("{}", i + 1))
                                .on_hover_text("Select and jump to the start")
                                .clicked()
                            {
                                self.sub_sel = Some(i);
                                if let Some(p) = &self.player {
                                    p.seek(c.start);
                                }
                            }
                            changed |= widgets::value_field(
                                ui,
                                &mut c.start,
                                0.0..=dur,
                                0.1,
                                116.0,
                                &|v| fmt(v, 0..=0),
                                &parse,
                            )
                            .on_hover_text("Start")
                            .changed();
                            ui.label("–");
                            changed |= widgets::value_field(
                                ui,
                                &mut c.end,
                                0.0..=dur,
                                0.1,
                                116.0,
                                &|v| fmt(v, 0..=0),
                                &parse,
                            )
                            .on_hover_text("End")
                            .changed();
                        });
                        // sliders for start and end; dragging shows that picture
                        let w = ui.available_width();
                        for (label, value, tip) in [
                            ("Start", &mut c.start, "Drag to set when the text appears"),
                            ("End", &mut c.end, "Drag to set when the text disappears"),
                        ] {
                            ui.horizontal(|ui| {
                                ui.add_sized([44.0, 18.0], egui::Label::new(label));
                                ui.spacing_mut().slider_width = (w - 56.0).max(60.0);
                                let s = ui
                                    .add(
                                        egui::Slider::new(value, 0.0..=dur.max(0.1))
                                            .show_value(false)
                                            .clamping(egui::SliderClamping::Always),
                                    )
                                    .on_hover_text(tip);
                                if s.changed() {
                                    changed = true;
                                    self.sub_sel = Some(i);
                                    if let Some(p) = &self.player {
                                        p.pause();
                                        p.seek(*value);
                                    }
                                }
                            });
                        }
                        if selected {
                            for (label, value, lo, hi, tip) in [
                                (
                                    "Pos X",
                                    &mut c.x,
                                    0.0,
                                    1.0,
                                    "Left – right place in the picture",
                                ),
                                (
                                    "Pos Y",
                                    &mut c.y,
                                    0.0,
                                    1.0,
                                    "Top – bottom place in the picture",
                                ),
                                ("Size", &mut c.scale, 0.4, 3.0, "Text size"),
                            ] {
                                ui.horizontal(|ui| {
                                    ui.add_sized([44.0, 18.0], egui::Label::new(label));
                                    ui.spacing_mut().slider_width = (w - 56.0).max(60.0);
                                    changed |= ui
                                        .add(
                                            egui::Slider::new(value, lo..=hi)
                                                .show_value(false)
                                                .clamping(egui::SliderClamping::Always),
                                        )
                                        .on_hover_text(tip)
                                        .changed();
                                });
                            }
                        }
                        let te = ui.add(
                            egui::TextEdit::multiline(&mut c.text)
                                .desired_rows(1)
                                .desired_width(f32::INFINITY)
                                .hint_text("Text"),
                        );
                        if te.gained_focus() {
                            self.sub_sel = Some(i);
                        }
                        changed |= te.changed();
                    })
                    .response;
                if resp.clicked() {
                    self.sub_sel = Some(i);
                }
                ui.add_space(4.0);
            }
            });
        });
        });
        if changed {
            for c in &mut self.subs {
                if c.end <= c.start {
                    c.end = c.start + 0.1;
                }
            }
            self.store_subs();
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
        let cues = self.subs.clone();
        let dst = self.target(if gif { "gif" } else { "mp4" });
        let progress = Progress::default();
        let pr = progress.clone();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let r = if gif {
                player::save_gif(&src, &dst, start, end, 10, 800, &cues, &pr)
            } else {
                player::save_mp4(&src, &dst, start, end, normalize, &cues, &pr)
            };
            if r.is_err() {
                let _ = std::fs::remove_file(&dst);
            }
            let _ = tx.send(r);
        });
        self.message = None;
        self.last_saved = None;
        self.job = Some(Job {
            label: if gif { "Saving GIF" } else { "Saving MP4" },
            progress,
            rx,
        });
    }

    fn export_picture(&mut self, pos: f64) {
        let src = self.path.clone();
        let dst = self.target("png");
        let cues = self.subs.clone();
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let r = player::frame_at(&src, pos).and_then(|f| {
                let mut img = image::RgbaImage::from_raw(f.width, f.height, f.rgba)
                    .ok_or_else(|| anyhow::anyhow!("bad picture"))?;
                subtitles::burn_all(&mut img, &cues, pos);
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
        self.last_saved = None;
        self.message = Some(match r {
            Ok(path) => {
                self.last_saved = Some(path.clone());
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

/// Dark look with bright, high-contrast text, so labels and fields read sharply.
fn crisp_dark(ui: &mut egui::Ui) {
    let v = ui.visuals_mut();
    *v = egui::Visuals::dark();
    v.override_text_color = Some(Color32::from_gray(240));
    v.extreme_bg_color = Color32::from_gray(12);
    v.widgets.inactive.bg_fill = Color32::from_gray(58);
    v.widgets.inactive.weak_bg_fill = Color32::from_gray(58);
    v.widgets.hovered.weak_bg_fill = Color32::from_gray(78);
    v.selection.bg_fill = Color32::from_rgb(0, 110, 200);
    for font in ui.style_mut().text_styles.values_mut() {
        font.size = font.size.max(14.5);
    }
}

#[cfg(test)]
#[path = "player_layout_test.rs"]
mod layout_test;
