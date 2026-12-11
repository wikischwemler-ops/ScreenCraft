//! Rasterizes annotations into an image (REQ-18, ADR-03).
//!
//! The same renderer produces the editor display and the saved file.

use crate::document::{
    step_label, step_outline, step_radius, Color, Corner, Dash, Effects, FontFace, Heads, Item,
    Project, Pt, Shape, Sides, Torn, SHADOW_MARGIN,
};
use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use image::RgbaImage;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use tiny_skia::{
    BlendMode, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Mask, Paint, Path,
    PathBuilder, Pixmap, PixmapPaint, PremultipliedColorU8, SpreadMode, Stroke, StrokeDash,
    Transform,
};

/// Edge length of the blocks when pixelating.
pub const BLUR_BLOCK: u32 = 12;

/// Pixel block size of a pixelated area; the "width" of the object is its strength
/// (default width 4 gives [`BLUR_BLOCK`]).
pub fn blur_block(width: f32) -> u32 {
    (width * 3.0).clamp(4.0, 48.0) as u32
}

/// Radius of a soft blur for a given strength.
pub fn soft_blur_radius(width: f32) -> u32 {
    (width * 2.5).clamp(3.0, 40.0) as u32
}

/// Renders the image, all objects and the image effects.
pub fn render(project: &Project) -> RgbaImage {
    let pm = render_pixmap(project.base.as_ref(), &project.annotations.items);
    to_image(&apply_effects(pm, &project.effects))
}

/// Renders the given objects onto a copy of `base` (no image effects).
pub fn render_items(base: &RgbaImage, items: &[Item]) -> RgbaImage {
    to_image(&render_pixmap(base, items))
}

fn render_pixmap(base: &RgbaImage, items: &[Item]) -> Pixmap {
    let (w, h) = base.dimensions();
    let mut pm = Pixmap::new(w.max(1), h.max(1)).expect("non-zero pixmap");
    for (dst, src) in pm.pixels_mut().iter_mut().zip(base.pixels()) {
        let [r, g, b, a] = src.0;
        *dst = premultiply(r, g, b, a);
    }
    for item in items {
        draw_styled(&mut pm, item);
    }
    pm
}

fn to_image(pm: &Pixmap) -> RgbaImage {
    let mut out = RgbaImage::new(pm.width(), pm.height());
    for (dst, src) in out.pixels_mut().zip(pm.pixels()) {
        let c = src.demultiply();
        dst.0 = [c.red(), c.green(), c.blue(), c.alpha()];
    }
    out
}

fn premultiply(r: u8, g: u8, b: u8, a: u8) -> PremultipliedColorU8 {
    let m = |c: u8| ((u16::from(c) * u16::from(a) + 127) / 255) as u8;
    PremultipliedColorU8::from_rgba(m(r), m(g), m(b), a)
        .unwrap_or(PremultipliedColorU8::TRANSPARENT)
}

fn paint(c: Color) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c.r, c.g, c.b, c.a);
    p.anti_alias = true;
    p
}

fn stroke(width: f32) -> Stroke {
    Stroke {
        width: width.max(0.5),
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    }
}

/// Outline stroke with the object's line type.
fn styled_stroke(width: f32, dash: Dash) -> Stroke {
    let mut s = stroke(width);
    let w = width.max(1.0);
    s.dash = match dash {
        Dash::Solid => None,
        Dash::Dashed => {
            s.line_cap = LineCap::Butt;
            StrokeDash::new(vec![w * 3.0, w * 2.0], 0.0)
        }
        Dash::Dotted => StrokeDash::new(vec![0.01, w * 2.0], 0.0),
    };
    s
}

fn rect_of(a: Pt, b: Pt) -> Option<tiny_skia::Rect> {
    tiny_skia::Rect::from_ltrb(a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y))
}

fn round_rect_path(r: tiny_skia::Rect, radius: f32) -> Option<Path> {
    let rad = radius.min(r.width() / 2.0).min(r.height() / 2.0).max(0.0);
    if rad < 0.5 {
        return Some(PathBuilder::from_rect(r));
    }
    let (l, t, rr, b) = (r.left(), r.top(), r.right(), r.bottom());
    let k = 0.552_284_8 * rad;
    let mut pb = PathBuilder::new();
    pb.move_to(l + rad, t);
    pb.line_to(rr - rad, t);
    pb.cubic_to(rr - rad + k, t, rr, t + rad - k, rr, t + rad);
    pb.line_to(rr, b - rad);
    pb.cubic_to(rr, b - rad + k, rr - rad + k, b, rr - rad, b);
    pb.line_to(l + rad, b);
    pb.cubic_to(l + rad - k, b, l, b - rad + k, l, b - rad);
    pb.line_to(l, t + rad);
    pb.cubic_to(l, t + rad - k, l + rad - k, t, l + rad, t);
    pb.close();
    pb.finish()
}

/// Three sides of a box like a bracket, rounded at the two closed corners. With
/// `close` the open side is closed by a straight line (for the fill).
fn bracket_path(r: tiny_skia::Rect, radius: f32, sides: Sides, close: bool) -> Option<Path> {
    let (l, t, rr, b) = (r.left(), r.top(), r.right(), r.bottom());
    // start, two closed corners, end
    let [p0, c1, c2, p3] = match sides {
        Sides::All => return None,
        Sides::Left => [(rr, t), (l, t), (l, b), (rr, b)],
        Sides::Right => [(l, t), (rr, t), (rr, b), (l, b)],
        Sides::Top => [(l, b), (l, t), (rr, t), (rr, b)],
        Sides::Bottom => [(l, t), (l, b), (rr, b), (rr, t)],
    };
    let rad = radius.min(r.width() / 2.0).min(r.height() / 2.0).max(0.0);
    let toward = |a: (f32, f32), z: (f32, f32), d: f32| {
        let (dx, dy) = (z.0 - a.0, z.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt().max(1e-3);
        (a.0 + dx / len * d, a.1 + dy / len * d)
    };
    let mut pb = PathBuilder::new();
    pb.move_to(p0.0, p0.1);
    for (prev, c, next) in [(p0, c1, c2), (c1, c2, p3)] {
        if rad < 0.5 {
            pb.line_to(c.0, c.1);
            continue;
        }
        let s = toward(c, prev, rad);
        let e = toward(c, next, rad);
        let k = 0.552_284_8;
        pb.line_to(s.0, s.1);
        pb.cubic_to(
            s.0 + (c.0 - s.0) * k,
            s.1 + (c.1 - s.1) * k,
            e.0 + (c.0 - e.0) * k,
            e.1 + (c.1 - e.1) * k,
            e.0,
            e.1,
        );
    }
    pb.line_to(p3.0, p3.1);
    if close {
        pb.close();
    }
    pb.finish()
}

/// Box frame with fill: all four sides, or three like a bracket. A bracket fill can
/// fade out towards the open side.
fn draw_box(pm: &mut Pixmap, item: &Item, r: tiny_skia::Rect, radius: f32, ts: Transform) {
    let st = &item.style;
    let bracket = st.sides != Sides::All;
    let (outline, area) = if bracket {
        (
            bracket_path(r, radius, st.sides, false),
            bracket_path(r, radius, st.sides, true),
        )
    } else {
        let p = round_rect_path(r, radius);
        (p.clone(), p)
    };
    if let (Some(f), Some(area)) = (st.fill, area.as_ref()) {
        let mut p = paint(f);
        if bracket && st.fill_fade {
            let (cx, cy) = ((r.left() + r.right()) / 2.0, (r.top() + r.bottom()) / 2.0);
            let (from, to) = match st.sides {
                Sides::Left => ((r.left(), cy), (r.right(), cy)),
                Sides::Right => ((r.right(), cy), (r.left(), cy)),
                Sides::Top => ((cx, r.top()), (cx, r.bottom())),
                _ => ((cx, r.bottom()), (cx, r.top())),
            };
            let c = tiny_skia::Color::from_rgba8(f.r, f.g, f.b, f.a);
            let clear = tiny_skia::Color::from_rgba8(f.r, f.g, f.b, 0);
            if let Some(shader) = LinearGradient::new(
                tiny_skia::Point::from_xy(from.0, from.1),
                tiny_skia::Point::from_xy(to.0, to.1),
                vec![GradientStop::new(0.0, c), GradientStop::new(1.0, clear)],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                p.shader = shader;
            }
        }
        pm.fill_path(area, &p, FillRule::Winding, ts, None);
    }
    if let Some(path) = outline {
        let mut s = styled_stroke(item.width, st.dash);
        if radius < 0.5 {
            s.line_join = LineJoin::Miter;
        }
        if bracket {
            s.line_cap = LineCap::Butt;
        }
        pm.stroke_path(&path, &paint(item.color), &s, ts, None);
    }
}

/// Shapes that read the image below them; they are drawn directly.
fn reads_image(shape: &Shape) -> bool {
    matches!(
        shape,
        Shape::Blur { .. }
            | Shape::SoftBlur { .. }
            | Shape::Magnify { .. }
            | Shape::Spotlight { .. }
            | Shape::Marker { .. }
    )
}

/// Draws one object with opacity, drop shadow and rotation.
fn draw_styled(pm: &mut Pixmap, item: &Item) {
    let st = &item.style;
    let rot = if item.rotatable() { st.rotation } else { 0.0 };
    let opacity = f32::from(st.opacity.clamp(10, 100)) / 100.0;
    let plain = opacity >= 1.0 && !st.shadow && rot == 0.0;
    if plain || reads_image(&item.shape) {
        draw_item(pm, item, Transform::identity());
        return;
    }
    let c = item.center();
    let ts = Transform::from_rotate_at(rot, c.x, c.y);
    if matches!(item.shape, Shape::Highlight { .. }) {
        // multiplied colour: draw directly, rotated, opacity via alpha
        let mut it = item.clone();
        it.color.a = (f32::from(it.color.a) * opacity) as u8;
        draw_item(pm, &it, ts);
        return;
    }
    let Some(mut layer) = Pixmap::new(pm.width(), pm.height()) else {
        return;
    };
    draw_item(&mut layer, item, Transform::identity());
    if st.shadow {
        let mut sh = layer.clone();
        let k = f32::from(st.shadow_strength.min(100)) / 100.0;
        for p in sh.pixels_mut() {
            let a = (f32::from(p.alpha()) * k) as u8;
            *p = PremultipliedColorU8::from_rgba(0, 0, 0, a).unwrap_or(*p);
        }
        let (w, h) = (sh.width(), sh.height());
        box_blur(&mut sh, 0, 0, w, h, 1 + (k * 4.0) as u32);
        let off = (item.width * 0.6 + 3.0).min(10.0);
        // the offset is applied after the rotation so the shadow falls down-right
        pm.draw_pixmap(
            0,
            0,
            sh.as_ref(),
            &PixmapPaint {
                opacity,
                ..PixmapPaint::default()
            },
            ts.post_translate(off, off),
            None,
        );
    }
    pm.draw_pixmap(
        0,
        0,
        layer.as_ref(),
        &PixmapPaint {
            opacity,
            quality: tiny_skia::FilterQuality::Bilinear,
            ..PixmapPaint::default()
        },
        ts,
        None,
    );
}

fn draw_item(pm: &mut Pixmap, item: &Item, ts: Transform) {
    let st = &item.style;
    match &item.shape {
        Shape::Line { from, to } => {
            let mut pb = PathBuilder::new();
            pb.move_to(from.x, from.y);
            pb.line_to(to.x, to.y);
            if let Some(path) = pb.finish() {
                let s = styled_stroke(item.width, st.dash);
                pm.stroke_path(&path, &paint(item.color), &s, ts, None);
            }
        }
        Shape::Arrow { from, to } => draw_arrow(pm, item, *from, *to),
        Shape::Rect { a, b } => {
            if let Some(r) = rect_of(*a, *b) {
                draw_box(pm, item, r, 0.0, ts);
            }
        }
        Shape::RoundRect { a, b, radius } => {
            if let Some(r) = rect_of(*a, *b) {
                draw_box(pm, item, r, *radius, ts);
            }
        }
        Shape::Ellipse { a, b } => {
            if let Some(path) = rect_of(*a, *b).and_then(PathBuilder::from_oval) {
                if let Some(f) = st.fill {
                    pm.fill_path(&path, &paint(f), FillRule::Winding, ts, None);
                }
                let s = styled_stroke(item.width, st.dash);
                pm.stroke_path(&path, &paint(item.color), &s, ts, None);
            }
        }
        Shape::Highlight { a, b } => {
            if let Some(r) = rect_of(*a, *b) {
                let mut p = paint(item.color);
                if !item.style.tint {
                    p.blend_mode = BlendMode::Multiply;
                }
                pm.fill_path(&PathBuilder::from_rect(r), &p, FillRule::Winding, ts, None);
            }
        }
        Shape::Blur { a, b } => pixelate(pm, *a, *b, blur_block(item.width)),
        Shape::SoftBlur { a, b } => {
            let (x0, y0, x1, y1) = clamp_box(pm, *a, *b);
            box_blur(pm, x0, y0, x1, y1, soft_blur_radius(item.width));
        }
        Shape::Freehand { points } => {
            if let Some(path) = poly_path(points) {
                let s = styled_stroke(item.width, st.dash);
                pm.stroke_path(&path, &paint(item.color), &s, ts, None);
            }
        }
        Shape::Marker { points } => {
            if let Some(path) = poly_path(points) {
                let mut s = stroke(item.width * 3.0 + 6.0);
                s.line_cap = LineCap::Square;
                // draw into a layer so overlapping segments do not darken twice
                if let Some(mut layer) = Pixmap::new(pm.width(), pm.height()) {
                    layer.stroke_path(&path, &paint(item.color), &s, ts, None);
                    let opacity = f32::from(st.opacity.clamp(10, 100)) / 100.0;
                    pm.draw_pixmap(
                        0,
                        0,
                        layer.as_ref(),
                        &PixmapPaint {
                            opacity,
                            blend_mode: BlendMode::Multiply,
                            ..PixmapPaint::default()
                        },
                        Transform::identity(),
                        None,
                    );
                }
            }
        }
        Shape::Step { center, number } => {
            let r = step_radius(item.width);
            let pts = step_outline(*center, r, item.style.step_kind);
            let mut pb = PathBuilder::new();
            pb.move_to(pts[0].x, pts[0].y);
            for p in &pts[1..] {
                pb.line_to(p.x, p.y);
            }
            pb.close();
            if let Some(path) = pb.finish() {
                pm.fill_path(&path, &paint(item.color), FillRule::Winding, ts, None);
                let mut ring = stroke(2.0);
                ring.line_join = tiny_skia::LineJoin::Round;
                pm.stroke_path(&path, &paint(Color::WHITE), &ring, ts, None);
            }
            let fg = item
                .style
                .text_color
                .unwrap_or_else(|| contrast(item.color));
            let text = step_label(*number, item.style.numbering);
            let chars = text.chars().count() as f32;
            let size = r * if chars > 2.0 { 2.3 / chars } else { 1.15 };
            let f = TextFont::default();
            if let Some((tw, th)) = measure_with(&text, size, f) {
                draw_text_with(
                    pm,
                    &text,
                    center.x - tw / 2.0,
                    center.y - th / 2.0,
                    size,
                    fg,
                    f,
                );
            }
        }
        Shape::Text {
            pos,
            text,
            size,
            background,
        } => {
            let size = size.max(6.0);
            let f = TextFont::of(item);
            let (tw, th) = measure_with(text, size, f).unwrap_or((size, size));
            let pad = size * 0.35;
            let boxr = tiny_skia::Rect::from_xywh(
                pos.x - pad,
                pos.y - pad,
                tw + 2.0 * pad,
                th + 2.0 * pad,
            );
            let fg = if let Some(fill) = st.fill {
                if let Some(r) = boxr {
                    pm.fill_rect(r, &paint(fill), ts, None);
                }
                item.color
            } else if *background {
                if let Some(r) = boxr {
                    pm.fill_rect(r, &paint(item.color), ts, None);
                }
                contrast(item.color)
            } else {
                item.color
            };
            if st.outline {
                if let Some(r) = boxr {
                    let frame = if st.fill.is_none() && *background {
                        contrast(item.color)
                    } else {
                        item.color
                    };
                    let mut s = styled_stroke((item.width * 0.5).max(1.5), st.dash);
                    s.line_join = LineJoin::Miter;
                    pm.stroke_path(&PathBuilder::from_rect(r), &paint(frame), &s, ts, None);
                }
            }
            draw_text_with(pm, text, pos.x, pos.y, size, fg, f);
        }
        Shape::Callout {
            a,
            b,
            tail,
            text,
            size,
        } => draw_callout(pm, item, *a, *b, *tail, text, *size),
        Shape::Magnify { a, b, zoom } => draw_magnifier(pm, item, *a, *b, *zoom),
        Shape::Spotlight { a, b, round } => {
            let (w, h) = (pm.width() as f32, pm.height() as f32);
            let Some(r) = rect_of(*a, *b) else { return };
            let mut pb = PathBuilder::new();
            pb.push_rect(tiny_skia::Rect::from_xywh(0.0, 0.0, w, h).unwrap_or(r));
            let hole = if *round {
                PathBuilder::from_oval(r)
            } else {
                round_rect_path(r, 8.0)
            };
            if let Some(hole) = hole {
                pb.push_path(&hole);
            }
            if let Some(path) = pb.finish() {
                let dark = (f32::from(st.opacity.clamp(10, 100)) / 100.0 * 165.0) as u8;
                let c = Color {
                    r: 0,
                    g: 0,
                    b: 0,
                    a: dark,
                };
                pm.fill_path(
                    &path,
                    &paint(c),
                    FillRule::EvenOdd,
                    Transform::identity(),
                    None,
                );
            }
        }
    }
}

fn poly_path(points: &[Pt]) -> Option<Path> {
    let first = points.first()?;
    let mut pb = PathBuilder::new();
    pb.move_to(first.x, first.y);
    if points.len() == 1 {
        pb.line_to(first.x + 0.1, first.y);
    }
    for p in &points[1..] {
        pb.line_to(p.x, p.y);
    }
    pb.finish()
}

fn contrast(c: Color) -> Color {
    if c.luminance() > 0.6 {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

fn arrow_head(pm: &mut Pixmap, tip: Pt, dir: (f32, f32), head: f32, item: &Item, open: bool) {
    let (ux, uy) = dir;
    let half = head * 0.55;
    let base = Pt::new(tip.x - ux * head, tip.y - uy * head);
    let id = Transform::identity();
    let mut pb = PathBuilder::new();
    if open {
        pb.move_to(base.x - uy * half, base.y + ux * half);
        pb.line_to(tip.x, tip.y);
        pb.line_to(base.x + uy * half, base.y - ux * half);
        if let Some(path) = pb.finish() {
            pm.stroke_path(&path, &paint(item.color), &stroke(item.width), id, None);
        }
        return;
    }
    pb.move_to(tip.x, tip.y);
    pb.line_to(base.x - uy * half, base.y + ux * half);
    pb.line_to(base.x + uy * half, base.y - ux * half);
    pb.close();
    if let Some(path) = pb.finish() {
        pm.fill_path(&path, &paint(item.color), FillRule::Winding, id, None);
    }
}

/// Outline of a tapered arrow: thin tail, shaft widening towards a wide head.
/// Points in order; shared with the editor preview.
pub fn taper_points(from: Pt, to: Pt, width: f32) -> Option<Vec<Pt>> {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1.0 {
        return None;
    }
    let (ux, uy) = (dx / len, dy / len);
    let (nx, ny) = (-uy, ux);
    // bold like a brush stroke: thin tail, broad neck, big head
    let head = (width * 6.0).max(20.0).min(len * 0.45);
    let tail = (width * 0.2).max(0.8);
    let neck = (width * 1.1).max(2.5);
    let half = (head * 0.5).max(neck * 2.2);
    let base = Pt::new(to.x - ux * head, to.y - uy * head);
    let at = |p: Pt, d: f32| Pt::new(p.x + nx * d, p.y + ny * d);
    Some(vec![
        at(from, tail),
        at(base, neck),
        at(base, half),
        to,
        at(base, -half),
        at(base, -neck),
        at(from, -tail),
    ])
}

fn taper_path(from: Pt, to: Pt, width: f32) -> Option<tiny_skia::Path> {
    let pts = taper_points(from, to, width)?;
    let mut pb = PathBuilder::new();
    pb.move_to(pts[0].x, pts[0].y);
    for p in &pts[1..] {
        pb.line_to(p.x, p.y);
    }
    pb.close();
    pb.finish()
}

fn draw_arrow(pm: &mut Pixmap, item: &Item, from: Pt, to: Pt) {
    let width = item.width;
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1.0 {
        return;
    }
    let (ux, uy) = (dx / len, dy / len);
    let head = (width * 4.0).max(12.0).min(len * 0.6);
    let heads = item.style.heads;
    if heads == Heads::Taper {
        if let Some(path) = taper_path(from, to, width) {
            pm.fill_path(
                &path,
                &paint(item.color),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
        return;
    }
    let open = heads == Heads::Open;
    // the shaft stops where a filled head begins
    let end_cut = if open { 0.0 } else { head - 1.0 };
    let start_cut = if heads == Heads::Both {
        head - 1.0
    } else {
        0.0
    };
    let id = Transform::identity();
    let mut shaft = PathBuilder::new();
    shaft.move_to(from.x + ux * start_cut, from.y + uy * start_cut);
    shaft.line_to(to.x - ux * end_cut, to.y - uy * end_cut);
    if let Some(path) = shaft.finish() {
        let mut s = styled_stroke(width, item.style.dash);
        if item.style.dash == Dash::Solid {
            s.line_cap = if open { LineCap::Round } else { LineCap::Butt };
        }
        pm.stroke_path(&path, &paint(item.color), &s, id, None);
    }
    arrow_head(pm, to, (ux, uy), head, item, open);
    match heads {
        Heads::Both => arrow_head(pm, from, (-ux, -uy), head, item, false),
        Heads::Dot => {
            if let Some(path) = PathBuilder::from_circle(from.x, from.y, (width * 1.6).max(4.0)) {
                pm.fill_path(&path, &paint(item.color), FillRule::Winding, id, None);
            }
        }
        _ => {}
    }
}

fn draw_callout(pm: &mut Pixmap, item: &Item, a: Pt, b: Pt, tail: Pt, text: &str, size: f32) {
    let Some(r) = rect_of(a, b) else { return };
    let id = Transform::identity();
    let fill = item.style.fill.unwrap_or(Color::WHITE);
    let radius = (r.width().min(r.height()) * 0.18).min(14.0);
    let Some(body) = round_rect_path(r, radius) else {
        return;
    };
    // tail: triangle from two points inside the body to the tip
    let c = Pt::new(r.left() + r.width() / 2.0, r.top() + r.height() / 2.0);
    let (dx, dy) = (tail.x - c.x, tail.y - c.y);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let (nx, ny) = (-dy / len, dx / len);
    let half = (r.width().min(r.height()) * 0.16).max(6.0);
    let mut tb = PathBuilder::new();
    tb.move_to(c.x + nx * half, c.y + ny * half);
    tb.line_to(tail.x, tail.y);
    tb.line_to(c.x - nx * half, c.y - ny * half);
    tb.close();
    let tail_path = tb.finish();
    // outlines twice as wide, then the fills cover the inner half and the seams
    let mut s = styled_stroke(item.width * 2.0, item.style.dash);
    s.line_join = LineJoin::Round;
    pm.stroke_path(&body, &paint(item.color), &s, id, None);
    if let Some(t) = &tail_path {
        pm.stroke_path(t, &paint(item.color), &s, id, None);
        pm.fill_path(t, &paint(fill), FillRule::Winding, id, None);
    }
    pm.fill_path(&body, &paint(fill), FillRule::Winding, id, None);
    if !text.is_empty() {
        let f = TextFont::of(item);
        let size = size.max(6.0);
        let (tw, th) = measure_with(text, size, f).unwrap_or((0.0, 0.0));
        draw_text_with(
            pm,
            text,
            c.x - tw / 2.0,
            c.y - th / 2.0,
            size,
            contrast(fill),
            f,
        );
    }
}

fn draw_magnifier(pm: &mut Pixmap, item: &Item, a: Pt, b: Pt, zoom: f32) {
    let Some(r) = rect_of(a, b) else { return };
    let zoom = zoom.clamp(1.2, 6.0);
    let (cx, cy) = (r.left() + r.width() / 2.0, r.top() + r.height() / 2.0);
    let src = pm.clone();
    let Some(circle) = PathBuilder::from_oval(r) else {
        return;
    };
    let Some(mut mask) = Mask::new(pm.width(), pm.height()) else {
        return;
    };
    mask.fill_path(&circle, FillRule::Winding, true, Transform::identity());
    // scale the image around the centre of the lens
    let ts = Transform::from_translate(cx, cy)
        .pre_scale(zoom, zoom)
        .pre_translate(-cx, -cy);
    pm.draw_pixmap(
        0,
        0,
        src.as_ref(),
        &PixmapPaint {
            quality: tiny_skia::FilterQuality::Bilinear,
            ..PixmapPaint::default()
        },
        ts,
        Some(&mask),
    );
    let s = styled_stroke(item.width, item.style.dash);
    pm.stroke_path(&circle, &paint(item.color), &s, Transform::identity(), None);
}

fn clamp_box(pm: &Pixmap, a: Pt, b: Pt) -> (u32, u32, u32, u32) {
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    (
        a.x.min(b.x).floor().clamp(0.0, w) as u32,
        a.y.min(b.y).floor().clamp(0.0, h) as u32,
        a.x.max(b.x).ceil().clamp(0.0, w) as u32,
        a.y.max(b.y).ceil().clamp(0.0, h) as u32,
    )
}

/// Three passes of a box blur approximate a gaussian blur.
fn box_blur(pm: &mut Pixmap, x0: u32, y0: u32, x1: u32, y1: u32, radius: u32) {
    if x1 <= x0 || y1 <= y0 || radius == 0 {
        return;
    }
    let stride = pm.width() as usize;
    let (bw, bh) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut buf: Vec<[f32; 4]> = Vec::with_capacity(bw * bh);
    {
        let px = pm.pixels();
        for y in 0..bh {
            for x in 0..bw {
                let p = px[(y0 as usize + y) * stride + x0 as usize + x];
                buf.push([
                    f32::from(p.red()),
                    f32::from(p.green()),
                    f32::from(p.blue()),
                    f32::from(p.alpha()),
                ]);
            }
        }
    }
    let r = i64::from(radius);
    let mut tmp = buf.clone();
    for _ in 0..3 {
        blur_pass(&buf, &mut tmp, bw, bh, r, true);
        blur_pass(&tmp, &mut buf, bw, bh, r, false);
    }
    let px = pm.pixels_mut();
    for y in 0..bh {
        for x in 0..bw {
            let v = buf[y * bw + x];
            let a = v[3].round().clamp(0.0, 255.0) as u8;
            let ch = |c: f32| (c.round().clamp(0.0, 255.0) as u8).min(a);
            px[(y0 as usize + y) * stride + x0 as usize + x] =
                PremultipliedColorU8::from_rgba(ch(v[0]), ch(v[1]), ch(v[2]), a)
                    .unwrap_or(PremultipliedColorU8::TRANSPARENT);
        }
    }
}

fn blur_pass(src: &[[f32; 4]], dst: &mut [[f32; 4]], w: usize, h: usize, r: i64, horiz: bool) {
    let (outer, inner) = if horiz { (h, w) } else { (w, h) };
    let at = |o: usize, i: i64| -> usize {
        let i = i.clamp(0, inner as i64 - 1) as usize;
        if horiz {
            o * w + i
        } else {
            i * w + o
        }
    };
    let n = (2 * r + 1) as f32;
    for o in 0..outer {
        let mut acc = [0.0f32; 4];
        for i in -r..=r {
            let p = src[at(o, i)];
            for (k, v) in acc.iter_mut().enumerate() {
                *v += p[k];
            }
        }
        for i in 0..inner as i64 {
            let d = &mut dst[at(o, i)];
            for (k, v) in d.iter_mut().enumerate() {
                *v = acc[k] / n;
            }
            let add = src[at(o, i + r + 1)];
            let sub = src[at(o, i - r)];
            for (k, v) in acc.iter_mut().enumerate() {
                *v += add[k] - sub[k];
            }
        }
    }
}

/// Pixelates a region in blocks (REQ-18 blur).
fn pixelate(pm: &mut Pixmap, a: Pt, b: Pt, block: u32) {
    let (w, h) = (pm.width() as i64, pm.height() as i64);
    let x0 = (a.x.min(b.x).floor() as i64).clamp(0, w);
    let y0 = (a.y.min(b.y).floor() as i64).clamp(0, h);
    let x1 = (a.x.max(b.x).ceil() as i64).clamp(0, w);
    let y1 = (a.y.max(b.y).ceil() as i64).clamp(0, h);
    let block = i64::from(block.max(1));
    let px = pm.pixels_mut();
    let mut by = y0;
    while by < y1 {
        let ey = (by + block).min(y1);
        let mut bx = x0;
        while bx < x1 {
            let ex = (bx + block).min(x1);
            let mut sum = [0u64; 4];
            let mut n = 0u64;
            for y in by..ey {
                for x in bx..ex {
                    let p = px[(y * w + x) as usize];
                    sum[0] += u64::from(p.red());
                    sum[1] += u64::from(p.green());
                    sum[2] += u64::from(p.blue());
                    sum[3] += u64::from(p.alpha());
                    n += 1;
                }
            }
            if n > 0 {
                let avg = |s: u64| (s / n) as u8;
                let c = PremultipliedColorU8::from_rgba(
                    avg(sum[0]),
                    avg(sum[1]),
                    avg(sum[2]),
                    avg(sum[3]),
                )
                .unwrap_or(PremultipliedColorU8::TRANSPARENT);
                for y in by..ey {
                    for x in bx..ex {
                        px[(y * w + x) as usize] = c;
                    }
                }
            }
            bx = ex;
        }
        by = ey;
    }
}

// ---------------------------------------------------------------- image effects

/// Applies watermark, border, rounded corners or torn edge, and drop shadow.
pub fn apply_effects(mut pm: Pixmap, fx: &Effects) -> Pixmap {
    if fx.is_off() {
        return pm;
    }
    if !fx.watermark.trim().is_empty() {
        draw_watermark(&mut pm, fx);
    }
    let bw = fx.border.max(0.0).round() as u32;
    if bw > 0 {
        if let Some(mut big) = Pixmap::new(pm.width() + 2 * bw, pm.height() + 2 * bw) {
            let c = fx.border_color;
            big.fill(tiny_skia::Color::from_rgba8(c.r, c.g, c.b, 255));
            big.draw_pixmap(
                bw as i32,
                bw as i32,
                pm.as_ref(),
                &PixmapPaint::default(),
                Transform::identity(),
                None,
            );
            pm = big;
        }
    }
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    let shape = if fx.torn != Torn::None {
        torn_path(w, h, fx.torn)
    } else if fx.corners > 0.5 {
        tiny_skia::Rect::from_xywh(0.0, 0.0, w, h).and_then(|r| round_rect_path(r, fx.corners))
    } else {
        None
    };
    if let Some(path) = shape {
        if let Some(mut mask) = Mask::new(pm.width(), pm.height()) {
            mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
            pm.apply_mask(&mask);
        }
    }
    if fx.shadow {
        let m = SHADOW_MARGIN as u32;
        if let (Some(mut out), Some(mut sh)) = (
            Pixmap::new(pm.width() + 2 * m, pm.height() + 2 * m),
            Pixmap::new(pm.width() + 2 * m, pm.height() + 2 * m),
        ) {
            let id = Transform::identity();
            let pp = PixmapPaint::default();
            sh.draw_pixmap(m as i32 + 4, m as i32 + 6, pm.as_ref(), &pp, id, None);
            for p in sh.pixels_mut() {
                let a = (f32::from(p.alpha()) * 0.42) as u8;
                *p = PremultipliedColorU8::from_rgba(0, 0, 0, a).unwrap_or(*p);
            }
            let (sw, shh) = (sh.width(), sh.height());
            box_blur(&mut sh, 0, 0, sw, shh, 6);
            out.draw_pixmap(0, 0, sh.as_ref(), &pp, id, None);
            out.draw_pixmap(m as i32, m as i32, pm.as_ref(), &pp, id, None);
            pm = out;
        }
    }
    pm
}

/// Outline of the image with zig-zag edges on the chosen sides.
fn torn_path(w: f32, h: f32, torn: Torn) -> Option<Path> {
    let amp = (w.min(h) * 0.02).clamp(4.0, 10.0);
    let step = amp * 1.6;
    // deterministic jitter, so the edge looks the same on every render
    let jag = |i: usize| -> f32 {
        let v = ((i as f32 * 12.9898).sin() * 43_758.547).fract().abs();
        amp * (0.35 + 0.65 * v)
    };
    let (top, right, bottom, left) = match torn {
        Torn::None => (false, false, false, false),
        Torn::Bottom => (false, false, true, false),
        Torn::Right => (false, true, false, false),
        Torn::BottomRight => (false, true, true, false),
        Torn::All => (true, true, true, true),
    };
    // offset into the image: low points sit at `amp`, peaks reach toward the edge
    let edge = |on: bool, i: usize| -> f32 {
        if !on {
            0.0
        } else if i.is_multiple_of(2) {
            amp
        } else {
            amp - jag(i)
        }
    };
    let mut pb = PathBuilder::new();
    let mut i = 0usize;
    pb.move_to(edge(left, 0), edge(top, 0));
    let mut x = 0.0;
    while x < w {
        x = (x + step).min(w);
        i += 1;
        pb.line_to(x, edge(top, i));
    }
    let mut y = 0.0;
    while y < h {
        y = (y + step).min(h);
        i += 1;
        pb.line_to(w - edge(right, i), y);
    }
    let mut x = w;
    while x > 0.0 {
        x = (x - step).max(0.0);
        i += 1;
        pb.line_to(x, h - edge(bottom, i));
    }
    let mut y = h;
    while y > 0.0 {
        y = (y - step).max(0.0);
        i += 1;
        pb.line_to(edge(left, i), y);
    }
    pb.close();
    pb.finish()
}

fn draw_watermark(pm: &mut Pixmap, fx: &Effects) {
    let (w, h) = (pm.width() as f32, pm.height() as f32);
    let size = (w.min(h) / 16.0).clamp(14.0, 64.0);
    let f = TextFont {
        face: FontFace::Sans,
        bold: true,
        italic: false,
    };
    let text = fx.watermark.trim();
    let Some((tw, th)) = measure_with(text, size, f) else {
        return;
    };
    let m = size * 0.8;
    let (x, y) = match fx.watermark_corner {
        Corner::TopLeft => (m, m),
        Corner::TopRight => (w - tw - m, m),
        Corner::BottomLeft => (m, h - th - m),
        Corner::BottomRight => (w - tw - m, h - th - m),
        Corner::Center => ((w - tw) / 2.0, (h - th) / 2.0),
    };
    let a = (f32::from(fx.watermark_opacity.clamp(5, 100)) / 100.0 * 255.0) as u8;
    let shadow = Color {
        r: 0,
        g: 0,
        b: 0,
        a: a / 2,
    };
    let white = Color {
        r: 255,
        g: 255,
        b: 255,
        a,
    };
    draw_text_with(pm, text, x + 1.5, y + 1.5, size, shadow, f);
    draw_text_with(pm, text, x, y, size, white, f);
}

// ---------------------------------------------------------------- text

/// Font selection of a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TextFont {
    pub face: FontFace,
    pub bold: bool,
    pub italic: bool,
}

impl TextFont {
    pub fn of(item: &Item) -> Self {
        Self {
            face: item.style.font,
            bold: item.style.bold,
            italic: item.style.italic,
        }
    }
}

fn font_files(f: TextFont) -> &'static [&'static str] {
    match (f.face, f.bold, f.italic) {
        (FontFace::Sans, false, false) => &["segoeuisb.ttf", "segoeui.ttf", "arial.ttf"],
        (FontFace::Sans, true, false) => &["segoeuib.ttf", "arialbd.ttf"],
        (FontFace::Sans, false, true) => &["segoeuii.ttf", "ariali.ttf"],
        (FontFace::Sans, true, true) => &["segoeuiz.ttf", "arialbi.ttf"],
        (FontFace::Serif, false, false) => &["georgia.ttf", "times.ttf"],
        (FontFace::Serif, true, false) => &["georgiab.ttf", "timesbd.ttf"],
        (FontFace::Serif, false, true) => &["georgiai.ttf", "timesi.ttf"],
        (FontFace::Serif, true, true) => &["georgiaz.ttf", "timesbi.ttf"],
        (FontFace::Mono, false, false) => &["consola.ttf", "cour.ttf"],
        (FontFace::Mono, true, false) => &["consolab.ttf", "courbd.ttf"],
        (FontFace::Mono, false, true) => &["consolai.ttf", "couri.ttf"],
        (FontFace::Mono, true, true) => &["consolaz.ttf", "courbi.ttf"],
        (FontFace::Hand, false, _) => &["segoepr.ttf", "comic.ttf"],
        (FontFace::Hand, true, _) => &["segoeprb.ttf", "comicbd.ttf"],
    }
}

/// Font for a selection, loaded once; falls back to the default font.
pub fn font_for(f: TextFont) -> Option<&'static FontVec> {
    type Cache = Mutex<HashMap<TextFont, Option<&'static FontVec>>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut map = cache.lock().ok()?;
    if let Some(v) = map.get(&f) {
        return v.or_else(font);
    }
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let loaded: Option<&'static FontVec> = font_files(f)
        .iter()
        .map(|n| std::path::Path::new(&windir).join("Fonts").join(n))
        .find_map(|p| std::fs::read(p).ok())
        .and_then(|data| FontVec::try_from_vec(data).ok())
        .map(|fv| &*Box::leak(Box::new(fv)));
    map.insert(f, loaded);
    loaded.or_else(font)
}

/// System font, loaded once. `None` if none is found.
pub fn font() -> Option<&'static FontVec> {
    static FONT: OnceLock<Option<FontVec>> = OnceLock::new();
    FONT.get_or_init(|| {
        let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        ["segoeuisb.ttf", "segoeui.ttf", "arial.ttf"]
            .iter()
            .map(|f| std::path::Path::new(&windir).join("Fonts").join(f))
            .find_map(|p| std::fs::read(p).ok())
            .and_then(|data| FontVec::try_from_vec(data).ok())
    })
    .as_ref()
}

/// Width and height of a (multi-line) text.
pub fn measure_text(text: &str, size: f32) -> Option<(f32, f32)> {
    measure_with(text, size, TextFont::default())
}

/// Width and height of a text in a given font.
pub fn measure_with(text: &str, size: f32, f: TextFont) -> Option<(f32, f32)> {
    let font = font_for(f)?.as_scaled(PxScale::from(size));
    let line_h = font.height() + font.line_gap();
    let mut max_w: f32 = 0.0;
    let mut lines = 0;
    for line in text.split('\n') {
        lines += 1;
        let mut w = 0.0;
        let mut prev = None;
        for ch in line.chars() {
            let gid = font.glyph_id(ch);
            if let Some(p) = prev {
                w += font.kern(p, gid);
            }
            w += font.h_advance(gid);
            prev = Some(gid);
        }
        max_w = max_w.max(w);
    }
    Some((max_w, font.height() + (lines.max(1) - 1) as f32 * line_h))
}

/// Draws text with its top left corner at `(x, y)`.
fn draw_text_with(
    pm: &mut Pixmap,
    text: &str,
    x: f32,
    y: f32,
    size: f32,
    color: Color,
    f: TextFont,
) {
    let Some(font) = font_for(f) else { return };
    let scaled = font.as_scaled(PxScale::from(size));
    let line_h = scaled.height() + scaled.line_gap();
    let (w, h) = (pm.width() as i32, pm.height() as i32);
    let px = pm.pixels_mut();
    for (line_no, line) in text.split('\n').enumerate() {
        let baseline = y + scaled.ascent() + line_no as f32 * line_h;
        let mut caret = x;
        let mut prev = None;
        for ch in line.chars() {
            let gid = scaled.glyph_id(ch);
            if let Some(p) = prev {
                caret += scaled.kern(p, gid);
            }
            let glyph = gid.with_scale_and_position(size, ab_glyph::point(caret, baseline));
            caret += scaled.h_advance(gid);
            prev = Some(gid);
            let Some(outline) = font.outline_glyph(glyph) else {
                continue;
            };
            let bounds = outline.px_bounds();
            outline.draw(|gx, gy, cov| {
                let tx = bounds.min.x as i32 + gx as i32;
                let ty = bounds.min.y as i32 + gy as i32;
                if tx < 0 || ty < 0 || tx >= w || ty >= h {
                    return;
                }
                let idx = (ty * w + tx) as usize;
                px[idx] = blend(px[idx], color, cov.clamp(0.0, 1.0));
            });
        }
    }
}

fn blend(dst: PremultipliedColorU8, c: Color, coverage: f32) -> PremultipliedColorU8 {
    let a = coverage * f32::from(c.a) / 255.0;
    let mix = |s: u8, d: u8| (f32::from(s) * a + f32::from(d) * (1.0 - a)).round() as u8;
    let out_a = (255.0 * a + f32::from(dst.alpha()) * (1.0 - a)).round() as u8;
    let r = mix(c.r, dst.red()).min(out_a);
    let g = mix(c.g, dst.green()).min(out_a);
    let b = mix(c.b, dst.blue()).min(out_a);
    PremultipliedColorU8::from_rgba(r, g, b, out_a).unwrap_or(dst)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::Project;

    fn gray() -> RgbaImage {
        RgbaImage::from_pixel(120, 80, image::Rgba([200, 200, 200, 255]))
    }

    fn with_shape(shape: Shape, color: Color) -> RgbaImage {
        let mut p = Project::new(gray());
        p.annotations.add(shape, color, 4.0);
        render(&p)
    }

    fn changed_pixels(img: &RgbaImage) -> usize {
        img.pixels().filter(|p| p.0 != [200, 200, 200, 255]).count()
    }

    #[test]
    fn bracket_box_is_open_and_its_fill_fades() {
        let mut p = Project::new(gray());
        let shape = Shape::RoundRect {
            a: Pt::new(20.0, 20.0),
            b: Pt::new(100.0, 60.0),
            radius: 8.0,
        };
        let id = p.annotations.add(shape, Color::RED, 3.0);
        let it = p.annotations.get_mut(id).unwrap();
        it.style.sides = Sides::Left;
        it.style.fill = Some(Color::RED);
        it.style.fill_fade = true;
        let img = render(&p);
        let red =
            |x: u32, y: u32| img.get_pixel(x, y).0[0] as i32 - img.get_pixel(x, y).0[1] as i32;
        // the left side is drawn, the right side is open
        assert!(red(20, 40) > 150);
        assert!(red(100, 40) < 30);
        // the fill is strong near the closed side and fades towards the open side
        assert!(red(30, 40) > red(60, 40));
        assert!(red(60, 40) > red(95, 40));
    }

    #[test]
    fn unchanged_without_objects() {
        let p = Project::new(gray());
        assert_eq!(render(&p), gray());
    }

    #[test]
    fn every_shape_draws() {
        let a = Pt::new(10.0, 10.0);
        let b = Pt::new(90.0, 60.0);
        let shapes = [
            Shape::Arrow { from: a, to: b },
            Shape::Line { from: a, to: b },
            Shape::Rect { a, b },
            Shape::Ellipse { a, b },
            Shape::Highlight { a, b },
            Shape::Step {
                center: Pt::new(40.0, 40.0),
                number: 3,
            },
            Shape::Freehand {
                points: vec![a, Pt::new(30.0, 50.0), b],
            },
        ];
        for s in shapes {
            let img = with_shape(s.clone(), Color::RED);
            assert!(changed_pixels(&img) > 50, "{s:?} draws nothing");
        }
    }

    #[test]
    fn new_shapes_draw() {
        let a = Pt::new(20.0, 15.0);
        let b = Pt::new(90.0, 60.0);
        let shapes = [
            Shape::RoundRect { a, b, radius: 10.0 },
            Shape::Callout {
                a,
                b,
                tail: Pt::new(10.0, 75.0),
                text: "Hi".into(),
                size: 14.0,
            },
            Shape::Spotlight { a, b, round: true },
            Shape::Marker {
                points: vec![a, Pt::new(50.0, 30.0), b],
            },
        ];
        for s in shapes {
            let img = with_shape(s.clone(), Color::RED);
            assert!(changed_pixels(&img) > 50, "{s:?} draws nothing");
        }
    }

    #[test]
    fn magnifier_and_soft_blur_change_details() {
        let base = RgbaImage::from_fn(80, 80, |x, y| {
            if (x / 2 + y / 2) % 2 == 0 {
                image::Rgba([0, 0, 0, 255])
            } else {
                image::Rgba([255, 255, 255, 255])
            }
        });
        for shape in [
            Shape::Magnify {
                a: Pt::new(10.0, 10.0),
                b: Pt::new(70.0, 70.0),
                zoom: 3.0,
            },
            Shape::SoftBlur {
                a: Pt::new(0.0, 0.0),
                b: Pt::new(80.0, 80.0),
            },
        ] {
            let mut p = Project::new(base.clone());
            p.annotations.add(shape.clone(), Color::RED, 3.0);
            assert_ne!(render(&p), base, "{shape:?}");
        }
    }

    #[test]
    fn styles_change_the_result() {
        let shape = Shape::Rect {
            a: Pt::new(20.0, 20.0),
            b: Pt::new(80.0, 60.0),
        };
        let plain = with_shape(shape.clone(), Color::RED);
        let mut p = Project::new(gray());
        let id = p.annotations.add(shape, Color::RED, 4.0);
        let it = p.annotations.get_mut(id).unwrap();
        it.style.rotation = 30.0;
        it.style.shadow = true;
        it.style.opacity = 50;
        it.style.dash = crate::document::Dash::Dashed;
        assert_ne!(render(&p), plain);
    }

    #[test]
    fn effects_grow_the_canvas() {
        let mut p = Project::new(gray());
        p.effects.border = 5.0;
        p.effects.shadow = true;
        let img = render(&p);
        let (l, t, r, b) = p.effects.padding();
        assert_eq!(img.width(), 120 + l + r);
        assert_eq!(img.height(), 80 + t + b);
        p.effects = crate::document::Effects {
            corners: 20.0,
            ..Default::default()
        };
        let img = render(&p);
        assert_eq!(img.dimensions(), (120, 80));
        assert_eq!(img.get_pixel(0, 0).0[3], 0, "rounded corner is transparent");
        p.effects = crate::document::Effects {
            torn: crate::document::Torn::Bottom,
            ..Default::default()
        };
        let img = render(&p);
        assert!((0..120).any(|x| img.get_pixel(x, 79).0[3] < 255));
    }

    #[test]
    fn arrowhead_is_at_target() {
        let img = with_shape(
            Shape::Arrow {
                from: Pt::new(10.0, 40.0),
                to: Pt::new(100.0, 40.0),
            },
            Color::RED,
        );
        let p = img.get_pixel(97, 40).0;
        assert!(p[0] > 180 && p[1] < 100, "{p:?}");
    }

    #[test]
    fn tint_colours_a_dark_area_see_through() {
        let img = RgbaImage::from_pixel(40, 40, image::Rgba([20, 20, 20, 255]));
        let mut project = Project::new(img);
        let id = project.annotations.add(
            Shape::Highlight {
                a: Pt::new(0.0, 0.0),
                b: Pt::new(40.0, 40.0),
            },
            Color::RED,
            1.0,
        );
        let item = project.annotations.get_mut(id).unwrap();
        item.style.tint = true;
        item.style.opacity = 50;
        let p = render(&project).get_pixel(20, 20).0;
        assert!(p[0] > 100 && p[0] < 200 && p[1] < 40, "{p:?}");
    }

    #[test]
    fn step_labels_and_forms() {
        use crate::document::{Numbering, StepKind};
        assert_eq!(step_label(3, Numbering::Letters), "C");
        assert_eq!(step_label(28, Numbering::Letters), "AB");
        assert_eq!(step_label(4, Numbering::Roman), "iv");
        assert_eq!(step_label(14, Numbering::Roman), "xiv");
        let c = Pt::new(50.0, 50.0);
        let pin = step_outline(c, 10.0, StepKind::Pin);
        let low = pin.iter().map(|p| p.y).fold(0.0, f32::max);
        assert!((low - 71.0).abs() < 0.5, "pin tip {low}");
        for kind in [StepKind::Circle, StepKind::Square, StepKind::Pointer] {
            let mut p = Project::new(gray());
            let id = p.annotations.add(
                Shape::Step {
                    center: c,
                    number: 2,
                },
                Color::RED,
                4.0,
            );
            p.annotations.get_mut(id).unwrap().style.step_kind = kind;
            assert!(changed_pixels(&render(&p)) > 200, "{kind:?}");
        }
    }

    #[test]
    fn tapered_arrow_is_thin_at_the_tail_and_wide_at_the_head() {
        let pts = taper_points(Pt::new(0.0, 0.0), Pt::new(200.0, 0.0), 8.0).unwrap();
        let tail = pts[0].y - pts[6].y;
        let neck = pts[1].y - pts[5].y;
        let head = pts[2].y - pts[4].y;
        assert!(tail < neck && neck < head, "{tail} {neck} {head}");
        assert_eq!(pts[3], Pt::new(200.0, 0.0));
    }

    #[test]
    fn highlight_lets_image_show_through() {
        let mut base = gray();
        base.put_pixel(50, 30, image::Rgba([0, 0, 0, 255]));
        let mut p = Project::new(base);
        p.annotations.add(
            Shape::Highlight {
                a: Pt::new(20.0, 20.0),
                b: Pt::new(80.0, 50.0),
            },
            Color::YELLOW,
            1.0,
        );
        let img = render(&p);
        assert_eq!(img.get_pixel(50, 30).0, [0, 0, 0, 255]);
        let lit = img.get_pixel(60, 40).0;
        assert!(lit[2] < 100 && lit[0] > 150, "{lit:?}");
    }

    #[test]
    fn blur_removes_details() {
        let base = RgbaImage::from_fn(96, 48, |x, y| {
            if (x + y) % 2 == 0 {
                image::Rgba([0, 0, 0, 255])
            } else {
                image::Rgba([255, 255, 255, 255])
            }
        });
        let mut p = Project::new(base);
        p.annotations.add(
            Shape::Blur {
                a: Pt::new(0.0, 0.0),
                b: Pt::new(96.0, 48.0),
            },
            Color::RED,
            4.0,
        );
        let img = render(&p);
        for by in 0..4u32 {
            for bx in 0..8u32 {
                let first = img.get_pixel(bx * BLUR_BLOCK, by * BLUR_BLOCK);
                for y in 0..BLUR_BLOCK {
                    for x in 0..BLUR_BLOCK {
                        assert_eq!(
                            img.get_pixel(bx * BLUR_BLOCK + x, by * BLUR_BLOCK + y),
                            first
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn text_is_drawn_if_font_available() {
        if font().is_none() {
            eprintln!("no system font, test skipped");
            return;
        }
        let plain = with_shape(
            Shape::Text {
                pos: Pt::new(5.0, 5.0),
                text: "Hello\nWorld".into(),
                size: 20.0,
                background: false,
            },
            Color::BLACK,
        );
        assert!(changed_pixels(&plain) > 30);
        let with_bg = with_shape(
            Shape::Text {
                pos: Pt::new(5.0, 5.0),
                text: "Hello".into(),
                size: 20.0,
                background: true,
            },
            Color::RED,
        );
        assert!(changed_pixels(&with_bg) > changed_pixels(&plain));
        let (w, h) = measure_text("Hello\nWorld", 20.0).unwrap();
        assert!(w > 20.0 && h > 30.0);
    }
}
