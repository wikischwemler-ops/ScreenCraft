//! Running video recording (VREQ-04, VREQ-05, VREQ-08): countdown, a dashed
//! frame around the region and a small control window with time, pause and
//! stop. All these windows are kept out of the video.

use crate::egui::{self, Align2, Color32, FontId, Pos2, Rect as ERect, Stroke, Vec2};
use anyhow::Result;
use sc_core::geometry::Rect;
use sc_platform::style::RECORDING_TITLE;
use sc_platform::video::{RecordOptions, Recorder};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const RED: Color32 = Color32::from_rgb(239, 48, 56);
const CTRL_W: f32 = 250.0;
const CTRL_H: f32 = 44.0;

pub enum State {
    /// Counting down; the recorder starts at the given time.
    Countdown(Instant, RecordOptions),
    Running(Recorder),
}

pub struct Recording {
    pub rect: Rect,
    pub state: Option<State>,
    auto_stop: Option<Duration>,
}

/// What the control window asks for.
pub enum Request {
    None,
    Stop,
    Failed(String),
}

impl Recording {
    pub fn new(opts: RecordOptions, countdown: bool, stop_after_minutes: u32) -> Result<Recording> {
        let rect = sc_core::video::even_size(opts.rect);
        let auto_stop =
            (stop_after_minutes > 0).then(|| Duration::from_secs(stop_after_minutes as u64 * 60));
        let state = if countdown {
            State::Countdown(Instant::now() + Duration::from_secs(3), opts)
        } else {
            State::Running(Recorder::start(opts)?)
        };
        Ok(Recording {
            rect,
            state: Some(state),
            auto_stop,
        })
    }

    /// Stops and returns the file; during the countdown nothing was recorded.
    pub fn stop(mut self) -> Option<Result<PathBuf>> {
        match self.state.take() {
            Some(State::Running(r)) => Some(r.stop()),
            _ => None,
        }
    }

    /// Draws countdown, frame and control window; must run every frame.
    pub fn show(&mut self, ctx: &egui::Context) -> Request {
        let mut req = Request::None;
        // countdown over: start recording
        if let Some(State::Countdown(at, _)) = &self.state {
            if Instant::now() >= *at {
                if let Some(State::Countdown(_, opts)) = self.state.take() {
                    match Recorder::start(opts) {
                        Ok(r) => self.state = Some(State::Running(r)),
                        Err(e) => return Request::Failed(format!("{e:#}")),
                    }
                }
            }
        }
        let mon = sc_platform::monitor_at(self.rect.x + self.rect.w as i32 / 2, self.rect.y);
        let s = mon.scale.max(0.5);
        let pt = |x: i32, y: i32| [x as f32 / s, y as f32 / s];

        match &self.state {
            Some(State::Countdown(at, _)) => {
                self.frame(ctx, s);
                let left = at.saturating_duration_since(Instant::now()).as_secs_f32();
                let n = left.ceil().max(1.0) as u32;
                let c = pt(
                    self.rect.x + self.rect.w as i32 / 2,
                    self.rect.y + self.rect.h as i32 / 2,
                );
                let size = 140.0;
                let b = egui::ViewportBuilder::default()
                    .with_title(format!("{RECORDING_TITLE} countdown"))
                    .with_position([c[0] - size / 2.0, c[1] - size / 2.0])
                    .with_inner_size([size, size])
                    .with_decorations(false)
                    .with_transparent(true)
                    .with_always_on_top()
                    .with_taskbar(false)
                    .with_mouse_passthrough(true)
                    .with_resizable(false);
                ctx.show_viewport_immediate(
                    egui::ViewportId::from_hash_of("sc-rec-countdown"),
                    b,
                    |ctx, _| {
                        egui::CentralPanel::default()
                            .frame(egui::Frame::NONE)
                            .show(ctx, |ui| {
                                let r = ui.max_rect();
                                ui.painter().circle_filled(
                                    r.center(),
                                    size / 2.0 - 4.0,
                                    Color32::from_rgba_unmultiplied(20, 22, 28, 220),
                                );
                                ui.painter().circle_stroke(
                                    r.center(),
                                    size / 2.0 - 4.0,
                                    Stroke::new(3.0_f32, RED),
                                );
                                ui.painter().text(
                                    r.center(),
                                    Align2::CENTER_CENTER,
                                    n.to_string(),
                                    FontId::proportional(64.0),
                                    Color32::WHITE,
                                );
                            });
                    },
                );
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            Some(State::Running(rec)) => {
                if rec.has_failed() {
                    // the thread ended by itself; stop() returns the error
                    return Request::Stop;
                }
                if let Some(limit) = self.auto_stop {
                    if rec.elapsed() >= limit {
                        return Request::Stop;
                    }
                }
                self.frame(ctx, s);
                req = self.control(ctx, s, mon.rect);
                ctx.request_repaint_after(Duration::from_millis(250));
            }
            None => {}
        }
        sc_platform::style::exclude_recording_windows();
        req
    }

    /// Dashed red frame just outside the region: one transparent, click-through
    /// window around the region (left out of the video like the other windows).
    fn frame(&self, ctx: &egui::Context, s: f32) {
        let r = self.rect;
        let t = 3;
        let outer = Rect::new(r.x - t, r.y - t, r.w + 2 * t as u32, r.h + 2 * t as u32);
        let b = egui::ViewportBuilder::default()
            .with_title(format!("{RECORDING_TITLE} frame"))
            .with_position([outer.x as f32 / s, outer.y as f32 / s])
            .with_inner_size([outer.w as f32 / s, outer.h as f32 / s])
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_taskbar(false)
            .with_mouse_passthrough(true)
            .with_resizable(false);
        let tw = t as f32 / s;
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("sc-rec-frame"),
            b,
            |ctx, _| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| {
                        let rr = ui.max_rect();
                        let p = ui.painter();
                        let dark = Color32::from_rgb(20, 20, 20);
                        let dash: f32 = 10.0;
                        // top and bottom
                        for y in [rr.top(), rr.bottom() - tw] {
                            p.rect_filled(
                                ERect::from_min_size(
                                    Pos2::new(rr.left(), y),
                                    Vec2::new(rr.width(), tw),
                                ),
                                0.0,
                                dark,
                            );
                            let mut x = 0.0;
                            while x < rr.width() {
                                let w = dash.min(rr.width() - x);
                                p.rect_filled(
                                    ERect::from_min_size(
                                        Pos2::new(rr.left() + x, y),
                                        Vec2::new(w, tw),
                                    ),
                                    0.0,
                                    RED,
                                );
                                x += dash * 2.0;
                            }
                        }
                        // left and right
                        for x in [rr.left(), rr.right() - tw] {
                            p.rect_filled(
                                ERect::from_min_size(
                                    Pos2::new(x, rr.top()),
                                    Vec2::new(tw, rr.height()),
                                ),
                                0.0,
                                dark,
                            );
                            let mut y = 0.0;
                            while y < rr.height() {
                                let h = dash.min(rr.height() - y);
                                p.rect_filled(
                                    ERect::from_min_size(
                                        Pos2::new(x, rr.top() + y),
                                        Vec2::new(tw, h),
                                    ),
                                    0.0,
                                    RED,
                                );
                                y += dash * 2.0;
                            }
                        }
                    });
            },
        );
    }

    /// Control window outside the region (inside if there is no room).
    fn control(&self, ctx: &egui::Context, s: f32, monitor: Rect) -> Request {
        let Some(State::Running(rec)) = &self.state else {
            return Request::None;
        };
        let r = self.rect;
        let (w, h) = ((CTRL_W * s) as i32, (CTRL_H * s) as i32);
        let x = (r.right() - w).clamp(monitor.x, monitor.right() - w);
        let y = if r.bottom() + 8 + h <= monitor.bottom() {
            r.bottom() + 8
        } else if r.y - 8 - h >= monitor.y {
            r.y - 8 - h
        } else {
            r.bottom() - h - 12
        };
        let b = egui::ViewportBuilder::default()
            .with_title(format!("{RECORDING_TITLE} control"))
            .with_position([x as f32 / s, y as f32 / s])
            .with_inner_size([CTRL_W, CTRL_H])
            .with_decorations(false)
            .with_always_on_top()
            .with_taskbar(false)
            .with_resizable(false);
        let paused = rec.is_paused();
        let elapsed = rec.elapsed().as_secs_f64();
        let mut req = Request::None;
        let mut toggle_pause = false;
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("sc-rec-control"),
            b,
            |ctx, _| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE.fill(Color32::from_rgb(30, 33, 41)))
                    .show(ctx, |ui| {
                        let full = ui.max_rect();
                        // blinking dot while recording
                        let on = paused || ((elapsed * 2.0) as u64).is_multiple_of(2);
                        let dot = Pos2::new(full.left() + 18.0, full.center().y);
                        if on {
                            ui.painter().circle_filled(
                                dot,
                                6.0,
                                if paused { Color32::from_gray(150) } else { RED },
                            );
                        }
                        ui.painter().text(
                            Pos2::new(full.left() + 32.0, full.center().y),
                            Align2::LEFT_CENTER,
                            sc_core::video::clock(elapsed),
                            FontId::monospace(16.0),
                            Color32::WHITE,
                        );
                        let btn = |ui: &mut egui::Ui, at: f32, text: &str, tip: &str| {
                            let r = ERect::from_center_size(
                                Pos2::new(at, full.center().y),
                                Vec2::new(64.0, 30.0),
                            );
                            let resp = ui
                                .interact(r, ui.id().with(text), egui::Sense::click())
                                .on_hover_text(tip);
                            let fill = if resp.hovered() {
                                Color32::from_gray(70)
                            } else {
                                Color32::from_gray(52)
                            };
                            ui.painter().rect_filled(r, 6.0, fill);
                            ui.painter().text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                text,
                                FontId::proportional(13.0),
                                Color32::WHITE,
                            );
                            resp.clicked()
                        };
                        let label = if paused { "Resume" } else { "Pause" };
                        if btn(
                            ui,
                            full.right() - 112.0,
                            label,
                            "Pause or resume the recording",
                        ) {
                            toggle_pause = true;
                        }
                        if btn(ui, full.right() - 40.0, "Stop", "Stop and save the video") {
                            req = Request::Stop;
                        }
                    });
            },
        );
        if toggle_pause {
            if paused {
                rec.resume();
            } else {
                rec.pause();
            }
        }
        req
    }
}
