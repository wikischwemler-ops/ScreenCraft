//! Motion of the Flow look: a mark glides to its new place, a new page fades in, and all of
//! it starts fast and ends softly. In every other look, and when animations are off in
//! Windows, everything is at its place at once. Nothing here decides where something ends up.

use crate::egui::{Context, Id};

/// Seconds a mark or a page is on its way.
const TIME: f64 = 0.25;

/// Way from 0 to 1: fast at first, then slower and slower.
fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(5)
}

/// Flow is chosen and Windows shows animations.
pub fn on() -> bool {
    crate::theme::is_flow() && allowed()
}

fn allowed() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(sc_platform::animations)
}

#[derive(Clone, Copy)]
struct Way {
    from: f32,
    to: f32,
    start: f64,
}

impl Way {
    fn at(self, now: f64) -> f32 {
        self.from + (self.to - self.from) * ease(((now - self.start) / TIME) as f32)
    }
}

/// Where a mark is on its way to `to`. The first time it is there at once.
pub fn glide(ctx: &Context, id: Id, to: f32) -> f32 {
    glide_if(ctx, id, to, on())
}

fn glide_if(ctx: &Context, id: Id, to: f32, on: bool) -> f32 {
    let now = ctx.input(|i| i.time);
    let there = Way {
        from: to,
        to,
        start: now - TIME,
    };
    let mut way = ctx
        .data(|d| d.get_temp::<Way>(id))
        .filter(|_| on)
        .unwrap_or(there);
    if way.to != to {
        way = Way {
            from: way.at(now),
            to,
            start: now,
        };
    }
    ctx.data_mut(|d| d.insert_temp(id, way));
    if now - way.start < TIME {
        ctx.request_repaint();
        way.at(now)
    } else {
        to
    }
}

/// How far a page is there, 0 to 1, since `page` became another one.
pub fn appear(ctx: &Context, id: Id, page: u64) -> f32 {
    appear_if(ctx, id, page, on())
}

fn appear_if(ctx: &Context, id: Id, page: u64, on: bool) -> f32 {
    let now = ctx.input(|i| i.time);
    let (old, mut start) = ctx
        .data(|d| d.get_temp::<(u64, f64)>(id))
        .filter(|_| on)
        .unwrap_or((page, now - TIME));
    if old != page {
        start = now;
    }
    ctx.data_mut(|d| d.insert_temp(id, (page, start)));
    if now - start < TIME {
        ctx.request_repaint();
        ease(((now - start) / TIME) as f32)
    } else {
        1.0
    }
}

/// Takes the hard start and end out of a value that goes evenly from 0 to 1.
pub fn soft(t: f32) -> f32 {
    if on() {
        t * t * (3.0 - 2.0 * t)
    } else {
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::egui::RawInput;

    /// One frame at this time.
    fn frame<R>(ctx: &Context, time: f64, mut f: impl FnMut(&Context) -> R) -> R {
        let mut out = None;
        let input = RawInput {
            time: Some(time),
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| out = Some(f(ctx)));
        out.expect("the frame ran")
    }

    #[test]
    fn a_mark_starts_where_it_is_and_ends_where_it_belongs() {
        let ctx = Context::default();
        let at =
            |time: f64, to: f32| frame(&ctx, time, |ctx| glide_if(ctx, Id::new("mark"), to, true));
        assert_eq!(at(1.0, 10.0), 10.0, "the first time it is there at once");
        assert_eq!(at(2.0, 50.0), 10.0);
        let early = at(2.05, 50.0);
        let late = at(2.15, 50.0);
        assert!(10.0 < early && early < late && late < 50.0);
        // turning round on the way does not jump
        assert_eq!(at(2.15, 10.0), late);
        assert_eq!(at(3.0, 10.0), 10.0);
    }

    #[test]
    fn without_motion_everything_is_there_at_once() {
        let ctx = Context::default();
        for (i, to) in [10.0, 50.0, 20.0].into_iter().enumerate() {
            let time = 1.0 + i as f64 * 0.01;
            let (mark, page) = frame(&ctx, time, |ctx| {
                (
                    glide_if(ctx, Id::new("mark"), to, false),
                    appear_if(ctx, Id::new("page"), i as u64, false),
                )
            });
            assert_eq!((mark, page), (to, 1.0));
        }
    }

    #[test]
    fn a_new_page_fades_in_and_stays() {
        let ctx = Context::default();
        let at = |time: f64, page: u64| {
            frame(&ctx, time, |ctx| {
                appear_if(ctx, Id::new("page"), page, true)
            })
        };
        assert_eq!(at(1.0, 0), 1.0);
        assert_eq!(at(2.0, 1), 0.0);
        let half = at(2.1, 1);
        assert!(0.0 < half && half < 1.0);
        assert_eq!(at(2.3, 1), 1.0);
        assert_eq!(at(9.0, 1), 1.0);
    }
}
