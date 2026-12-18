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
const CTRL_W: f32 = 300.0;
const CTRL_H: f32 = 46.0;
/// Control bar: dark, framed in the orange of the app so it stands out.
const BAR: Color32 = Color32::from_rgb(30, 33, 41);
const EDGE: Color32 = Color32::from_rgb(244, 120, 40);

/// Wait before the first frame when there is no countdown: the capture
/// overlay needs a moment to disappear from the screen.
const QUIET_START: Duration = Duration::from_millis(400);

pub enum State {
    /// Counting down; the recorder starts at the given time. `false`: a short
    /// quiet wait without the number, so the closing capture overlay (bar,
    /// frame, size label) is gone before the first frame is taken.
    Countdown(Instant, RecordOptions, bool),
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
            State::Countdown(Instant::now() + Duration::from_secs(3), opts, true)
        } else {
            State::Countdown(Instant::now() + QUIET_START, opts, false)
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
        if let Some(State::Countdown(at, _, _)) = &self.state {
            if Instant::now() >= *at {
                if let Some(State::Countdown(_, opts, _)) = self.state.take() {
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
            Some(State::Countdown(at, _, false)) => {
                self.frame(ctx, s);
                ctx.request_repaint_after(at.saturating_duration_since(Instant::now()));
            }
            Some(State::Countdown(at, _, true)) => {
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
        let t = 2;
        let outer = Rect::new(r.x - t, r.y - t, r.w + 2 * t as u32, r.h + 2 * t as u32);
        let b = egui::ViewportBuilder::default()
            .with_title(format!("{RECORDING_TITLE} frame"))
            .with_position([outer.x as f32 / s, outer.y as f32 / s])
            .with_inner_size([outer.w as f32 / s, outer.h as f32 / s])
            .with_decorations(false)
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
                    .frame(egui::Frame::NONE.fill(BAR))
                    .show(ctx, |ui| {
                        let full = ui.max_rect();
                        ui.painter().rect_stroke(
                            full,
                            0.0,
                            Stroke::new(2.0_f32, EDGE),
                            egui::StrokeKind::Inside,
                        );
                        let cy = full.center().y;
                        // blinking dot while recording, steady while paused
                        let on = paused || ((elapsed * 2.0) as u64).is_multiple_of(2);
                        let dot = Pos2::new(full.left() + 18.0, cy);
                        if on {
                            ui.painter().circle_filled(
                                dot,
                                6.0,
                                if paused { Color32::from_gray(150) } else { RED },
                            );
                        }
                        ui.painter().text(
                            Pos2::new(full.left() + 32.0, cy),
                            Align2::LEFT_CENTER,
                            sc_core::video::clock(elapsed),
                            FontId::new(18.0, egui::FontFamily::Monospace),
                            Color32::WHITE,
                        );
                        // pause / resume: grey button with a drawn icon
                        let pr = ERect::from_min_size(
                            Pos2::new(full.right() - 186.0, cy - 16.0),
                            Vec2::new(92.0, 32.0),
                        );
                        let resp = ui
                            .interact(pr, ui.id().with("pause"), egui::Sense::click())
                            .on_hover_text("Pause or resume the recording")
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        ui.painter().rect_filled(
                            pr,
                            7.0,
                            if resp.hovered() {
                                Color32::from_rgb(82, 85, 94)
                            } else {
                                Color32::from_rgb(65, 68, 76)
                            },
                        );
                        let ic = Pos2::new(pr.left() + 18.0, cy);
                        if paused {
                            ui.painter().add(egui::Shape::convex_polygon(
                                vec![
                                    ic + Vec2::new(-4.0, -6.0),
                                    ic + Vec2::new(6.0, 0.0),
                                    ic + Vec2::new(-4.0, 6.0),
                                ],
                                Color32::WHITE,
                                Stroke::NONE,
                            ));
                        } else {
                            for dx in [-3.5, 3.5] {
                                ui.painter().rect_filled(
                                    ERect::from_center_size(
                                        ic + Vec2::new(dx, 0.0),
                                        Vec2::new(3.5, 12.0),
                                    ),
                                    1.0,
                                    Color32::WHITE,
                                );
                            }
                        }
                        ui.painter().text(
                            Pos2::new(pr.left() + 32.0, cy),
                            Align2::LEFT_CENTER,
                            if paused { "Resume" } else { "Pause" },
                            crate::theme::strong(15.0),
                            Color32::WHITE,
                        );
                        if resp.clicked() {
                            toggle_pause = true;
                        }
                        // stop: red button, white square and text
                        let sr = ERect::from_min_size(
                            Pos2::new(full.right() - 86.0, cy - 16.0),
                            Vec2::new(78.0, 32.0),
                        );
                        let resp = ui
                            .interact(sr, ui.id().with("stop"), egui::Sense::click())
                            .on_hover_text("Stop and save the video")
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        ui.painter().rect_filled(
                            sr,
                            7.0,
                            if resp.hovered() {
                                Color32::from_rgb(255, 80, 86)
                            } else {
                                RED
                            },
                        );
                        ui.painter().rect_filled(
                            ERect::from_center_size(
                                Pos2::new(sr.left() + 18.0, cy),
                                Vec2::splat(11.0),
                            ),
                            2.0,
                            Color32::WHITE,
                        );
                        ui.painter().text(
                            Pos2::new(sr.left() + 30.0, cy),
                            Align2::LEFT_CENTER,
                            "Stop",
                            crate::theme::strong(15.0),
                            Color32::WHITE,
                        );
                        if resp.clicked() {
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
