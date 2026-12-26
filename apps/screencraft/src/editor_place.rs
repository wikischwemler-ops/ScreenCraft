//! Place and size of the editor window: completely inside the screen with a margin, in
//! proportion to it, and back into view after the screens have changed.
//!
//! The scale of the content stays: the zoom of egui counts for the whole program, so it
//! would also change the main window and the capture overlay.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use crate::egui::{self, pos2, vec2, Pos2, Vec2, ViewportCommand};
use sc_core::geometry::Rect;
use sc_platform::Monitor;

/// Size of the content the editor was designed for.
const DESIGN: Vec2 = vec2(1180.0, 780.0);
pub const LEAST: Vec2 = vec2(700.0, 440.0);
/// Title bar and borders around the content.
const FRAME: Vec2 = vec2(16.0, 39.0);
/// Largest part of the work area the window takes.
const SHARE: f32 = 0.94;
/// Several editors open a little further down and to the right.
const CASCADE: f32 = 28.0;
const CHECK: Duration = Duration::from_millis(1500);

/// Position of the window and size of its content in points, for the `nth` editor.
fn start(work: Rect, scale: f32, nth: u32) -> (Pos2, Vec2) {
    let room = vec2(work.w as f32, work.h as f32) / scale;
    let fit = ((room.x * SHARE - FRAME.x) / DESIGN.x).min((room.y * SHARE - FRAME.y) / DESIGN.y);
    // large screens let the window grow at half the rate
    let grow = (1.0 + (fit - 1.0) / 2.0).clamp(1.0, 1.4);
    let size = (DESIGN * grow)
        .min(room * SHARE - FRAME)
        .max(LEAST.min(room - FRAME))
        .floor();
    let margin = (room - size - FRAME) / 2.0;
    let step = (nth % 5) as f32 * CASCADE;
    // half of the margin stays free at the bottom and on the right
    let shift = vec2(step.min(margin.x / 2.0), step.min(margin.y / 2.0));
    let corner = pos2(work.x as f32, work.y as f32) / scale;
    ((corner + margin + shift).floor(), size)
}

/// Makes a window smaller and moves it only as far as needed to lie inside `work`.
fn inside(window: Rect, work: Rect) -> Rect {
    let (w, h) = (window.w.min(work.w), window.h.min(work.h));
    Rect::new(
        window.x.min(work.right() - w as i32).max(work.x),
        window.y.min(work.bottom() - h as i32).max(work.y),
        w,
        h,
    )
}

/// Work area of the monitor nearest to the middle of the window.
fn nearest(monitors: &[Monitor], window: Rect) -> Option<Rect> {
    let x = window.x + window.w as i32 / 2;
    let y = window.y + window.h as i32 / 2;
    let distance = |r: &Rect| {
        let dx = i64::from((r.x - x).max(x - r.right()).max(0));
        let dy = i64::from((r.y - y).max(y - r.bottom()).max(0));
        dx * dx + dy * dy
    };
    monitors
        .iter()
        .min_by_key(|m| distance(&m.rect))
        .map(|m| m.work)
}

pub struct Place {
    /// Stays the same for the life of the editor; egui moves the window when it changes.
    pub pos: Option<Pos2>,
    pub size: Vec2,
    monitors: Vec<Monitor>,
    next: Instant,
}

impl Place {
    /// On the primary monitor, like the other windows of the program.
    pub fn new() -> Self {
        static OPENED: AtomicU32 = AtomicU32::new(0);
        let nth = OPENED.fetch_add(1, Ordering::Relaxed);
        let monitors = sc_platform::monitors();
        let first = monitors.iter().find(|m| m.primary).or(monitors.first());
        let (pos, size) = match first {
            Some(m) => {
                let (pos, size) = start(m.work, m.scale, nth);
                (Some(pos), size)
            }
            None => (None, DESIGN),
        };
        Self {
            pos,
            size,
            monitors,
            next: Instant::now() + CHECK,
        }
    }

    /// Call in every frame of the editor window: looks now and then whether resolution,
    /// scaling, taskbar or monitors have changed.
    pub fn update(&mut self, ctx: &egui::Context) {
        ctx.request_repaint_after(CHECK);
        let now = Instant::now();
        if now < self.next {
            return;
        }
        self.next = now + CHECK;
        let monitors = sc_platform::monitors();
        if monitors.is_empty() || monitors == self.monitors {
            return;
        }
        let ppp = ctx.pixels_per_point();
        let (outer, inner, resting) = ctx.input(|i| {
            let v = i.viewport();
            let special = [v.minimized, v.maximized, v.fullscreen].contains(&Some(true));
            (v.outer_rect, v.inner_rect, special)
        });
        let (Some(outer), Some(inner), false) = (outer, inner, resting) else {
            return; // looks again until the window is back to normal
        };
        self.monitors = monitors;
        let window = Rect::new(
            (outer.min.x * ppp).round() as i32,
            (outer.min.y * ppp).round() as i32,
            (outer.width() * ppp).round() as u32,
            (outer.height() * ppp).round() as u32,
        );
        let Some(work) = nearest(&self.monitors, window) else {
            return;
        };
        let to = inside(window, work);
        if (to.w, to.h) != (window.w, window.h) {
            let frame = outer.size() - inner.size();
            let size = vec2(to.w as f32, to.h as f32) / ppp - frame;
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
        }
        if to != window {
            let pos = pos2(to.x as f32, to.y as f32) / ppp;
            ctx.send_viewport_cmd(ViewportCommand::OuterPosition(pos));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Work areas of usual screens from 13 to 27 inch in pixels, with their scaling.
    const SCREENS: [(u32, u32, f32); 11] = [
        (1920, 1008, 1.5),
        (1920, 1128, 1.5),
        (1366, 720, 1.0),
        (1920, 996, 1.75),
        (2560, 1528, 1.5),
        (1280, 976, 1.0),
        (1920, 1032, 1.0),
        (2560, 1392, 1.0),
        (3840, 2088, 1.5),
        (1080, 1872, 1.0),
        (1024, 552, 1.0),
    ];

    #[test]
    fn every_editor_opens_completely_inside() {
        for (w, h, scale) in SCREENS {
            // the second one lies to the left of and above the primary monitor
            for (x, y) in [(0, 0), (-2560, -200)] {
                for nth in 0..7 {
                    let work = Rect::new(x, y, w, h);
                    let (pos, size) = start(work, scale, nth);
                    let end = pos + size + FRAME;
                    let corner = pos2(x as f32, y as f32) / scale;
                    let far = corner + vec2(w as f32, h as f32) / scale;
                    let what = format!("{w}x{h} at {scale}, editor {nth}: {pos:?} {size:?}");
                    assert!(pos.x > corner.x && pos.y > corner.y, "{what}");
                    assert!(end.x < far.x && end.y < far.y, "{what}");
                    assert!(size.x >= LEAST.x && size.y >= LEAST.y, "{what}");
                }
            }
        }
    }

    #[test]
    fn window_grows_with_the_screen() {
        let height = |w, h, scale| start(Rect::new(0, 0, w, h), scale, 0).1.y;
        assert!(height(1920, 1008, 1.5) < height(1920, 1032, 1.0));
        assert!(height(1920, 1032, 1.0) < height(2560, 1392, 1.0));
    }

    #[test]
    fn comes_back_after_a_screen_change() {
        let work = Rect::new(0, 0, 1920, 1008);
        assert_eq!(inside(Rect::new(2100, -300, 2400, 1300), work), work);
        assert_eq!(
            inside(Rect::new(1500, 700, 800, 600), work),
            Rect::new(1120, 408, 800, 600)
        );
        let fits = Rect::new(100, 50, 800, 600);
        assert_eq!(inside(fits, work), fits);
    }

    #[test]
    fn picks_the_monitor_under_the_window() {
        let monitor = |x, primary| Monitor {
            rect: Rect::new(x, 0, 1920, 1080),
            work: Rect::new(x, 0, 1920, 1032),
            primary,
            scale: 1.0,
        };
        let two = [monitor(0, true), monitor(-1920, false)];
        let at = |x| nearest(&two, Rect::new(x, 100, 800, 600)).unwrap().x;
        assert_eq!(
            (at(100), at(-1500), at(5000), at(-9000)),
            (0, -1920, 0, -1920)
        );
        assert!(nearest(&[], Rect::new(0, 0, 10, 10)).is_none());
    }

    /// The monitors of this computer count as new; the window hangs over the edge of one.
    #[test]
    fn window_is_sent_back_when_the_monitors_differ() {
        let monitors = sc_platform::monitors();
        let Some(first) = monitors.first() else {
            return; // no desktop, e.g. on a build server
        };
        let ppp = 1.5;
        let work = first.work;
        let outer = egui::Rect::from_min_size(
            pos2((work.right() - 300) as f32, (work.bottom() - 200) as f32) / ppp,
            vec2(600.0, 450.0) / ppp,
        );
        let commands = |known: Vec<Monitor>| {
            let mut place = Place {
                pos: None,
                size: DESIGN,
                monitors: known,
                next: Instant::now(),
            };
            let ctx = egui::Context::default();
            let mut input = egui::RawInput::default();
            let info = input.viewports.entry(egui::ViewportId::ROOT).or_default();
            info.native_pixels_per_point = Some(ppp);
            info.outer_rect = Some(outer);
            info.inner_rect = Some(outer.shrink(5.0));
            let out = ctx.run(input, |ctx| place.update(ctx));
            out.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .clone()
        };
        assert!(commands(monitors.clone()).is_empty());
        if nearest(
            &monitors,
            Rect::new(work.right() - 300, work.bottom() - 200, 600, 450),
        ) == Some(work)
        {
            let to = pos2((work.right() - 600) as f32, (work.bottom() - 450) as f32) / ppp;
            assert_eq!(
                commands(Vec::new()),
                vec![ViewportCommand::OuterPosition(to)]
            );
        }
    }
}
