//! Rastert Annotationen in ein Bild (REQ-18, ADR-03).
//!
//! Derselbe Renderer erzeugt die Anzeige im Editor und die gespeicherte Datei.

use crate::document::{step_radius, Color, Item, Project, Pt, Shape};
use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use image::RgbaImage;
use std::sync::OnceLock;
use tiny_skia::{
    BlendMode, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, PremultipliedColorU8,
    Stroke, Transform,
};

/// Kantenlänge der Blöcke beim Verpixeln.
pub const BLUR_BLOCK: u32 = 12;

/// Rendert Bild und alle Objekte.
pub fn render(project: &Project) -> RgbaImage {
    render_items(project.base.as_ref(), &project.annotations.items)
}

/// Rendert die angegebenen Objekte auf eine Kopie von `base`.
pub fn render_items(base: &RgbaImage, items: &[Item]) -> RgbaImage {
    let (w, h) = base.dimensions();
    let Some(mut pm) = Pixmap::new(w.max(1), h.max(1)) else {
        return base.clone();
    };
    for (dst, src) in pm.pixels_mut().iter_mut().zip(base.pixels()) {
        let [r, g, b, a] = src.0;
        *dst = premultiply(r, g, b, a);
    }
    for item in items {
        draw_item(&mut pm, item);
    }
    let mut out = RgbaImage::new(w, h);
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

fn rect_of(a: Pt, b: Pt) -> Option<tiny_skia::Rect> {
    tiny_skia::Rect::from_ltrb(a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y))
}

fn draw_item(pm: &mut Pixmap, item: &Item) {
    let id = Transform::identity();
    match &item.shape {
        Shape::Line { from, to } => {
            let mut pb = PathBuilder::new();
            pb.move_to(from.x, from.y);
            pb.line_to(to.x, to.y);
            if let Some(path) = pb.finish() {
                pm.stroke_path(&path, &paint(item.color), &stroke(item.width), id, None);
            }
        }
        Shape::Arrow { from, to } => draw_arrow(pm, *from, *to, item.color, item.width),
        Shape::Rect { a, b } => {
            if let Some(r) = rect_of(*a, *b) {
                let path = PathBuilder::from_rect(r);
                let mut s = stroke(item.width);
                s.line_join = LineJoin::Miter;
                pm.stroke_path(&path, &paint(item.color), &s, id, None);
            }
        }
        Shape::Ellipse { a, b } => {
            if let Some(path) = rect_of(*a, *b).and_then(PathBuilder::from_oval) {
                pm.stroke_path(&path, &paint(item.color), &stroke(item.width), id, None);
            }
        }
        Shape::Highlight { a, b } => {
            if let Some(r) = rect_of(*a, *b) {
                let mut p = paint(item.color);
                p.blend_mode = BlendMode::Multiply;
                pm.fill_rect(r, &p, id, None);
            }
        }
        Shape::Blur { a, b } => pixelate(pm, *a, *b, BLUR_BLOCK),
        Shape::Freehand { points } => {
            let mut pb = PathBuilder::new();
            if let Some(first) = points.first() {
                pb.move_to(first.x, first.y);
                if points.len() == 1 {
                    pb.line_to(first.x + 0.1, first.y);
                }
                for p in &points[1..] {
                    pb.line_to(p.x, p.y);
                }
            }
            if let Some(path) = pb.finish() {
                pm.stroke_path(&path, &paint(item.color), &stroke(item.width), id, None);
            }
        }
        Shape::Step { center, number } => {
            let r = step_radius(item.width);
            if let Some(path) = PathBuilder::from_circle(center.x, center.y, r) {
                pm.fill_path(&path, &paint(item.color), FillRule::Winding, id, None);
                let mut ring = stroke(2.0);
                ring.line_cap = LineCap::Butt;
                pm.stroke_path(&path, &paint(Color::WHITE), &ring, id, None);
            }
            let fg = contrast(item.color);
            let text = number.to_string();
            let size = r * 1.15;
            if let Some((tw, th)) = measure_text(&text, size) {
                draw_text(
                    pm,
                    &text,
                    center.x - tw / 2.0,
                    center.y - th / 2.0,
                    size,
                    fg,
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
            if *background {
                let (tw, th) = measure_text(text, size).unwrap_or((size, size));
                let pad = size * 0.35;
                if let Some(r) = tiny_skia::Rect::from_xywh(
                    pos.x - pad,
                    pos.y - pad,
                    tw + 2.0 * pad,
                    th + 2.0 * pad,
                ) {
                    pm.fill_rect(r, &paint(item.color), id, None);
                }
                draw_text(pm, text, pos.x, pos.y, size, contrast(item.color));
            } else {
                draw_text(pm, text, pos.x, pos.y, size, item.color);
            }
        }
    }
}

fn contrast(c: Color) -> Color {
    if c.luminance() > 0.6 {
        Color::BLACK
    } else {
        Color::WHITE
    }
}

fn draw_arrow(pm: &mut Pixmap, from: Pt, to: Pt, color: Color, width: f32) {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 1.0 {
        return;
    }
    let (ux, uy) = (dx / len, dy / len);
    let head = (width * 4.0).max(12.0).min(len * 0.6);
    let half = head * 0.55;
    let base = Pt::new(to.x - ux * head, to.y - uy * head);
    let id = Transform::identity();

    let mut shaft = PathBuilder::new();
    shaft.move_to(from.x, from.y);
    shaft.line_to(base.x + ux * 1.0, base.y + uy * 1.0);
    if let Some(path) = shaft.finish() {
        let mut s = stroke(width);
        s.line_cap = LineCap::Butt;
        pm.stroke_path(&path, &paint(color), &s, id, None);
    }
    let mut tip = PathBuilder::new();
    tip.move_to(to.x, to.y);
    tip.line_to(base.x - uy * half, base.y + ux * half);
    tip.line_to(base.x + uy * half, base.y - ux * half);
    tip.close();
    if let Some(path) = tip.finish() {
        pm.fill_path(&path, &paint(color), FillRule::Winding, id, None);
    }
}

/// Verpixelt einen Bereich in Blöcken (REQ-18 Weichzeichnen).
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

/// Systemschrift, einmal geladen. `None`, wenn keine gefunden wird.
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

/// Breite und Höhe eines (mehrzeiligen) Texts.
pub fn measure_text(text: &str, size: f32) -> Option<(f32, f32)> {
    let font = font()?.as_scaled(PxScale::from(size));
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

/// Zeichnet Text mit linker oberer Ecke bei `(x, y)`.
fn draw_text(pm: &mut Pixmap, text: &str, x: f32, y: f32, size: f32, color: Color) {
    let Some(font) = font() else { return };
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

    fn grau() -> RgbaImage {
        RgbaImage::from_pixel(120, 80, image::Rgba([200, 200, 200, 255]))
    }

    fn mit(shape: Shape, color: Color) -> RgbaImage {
        let mut p = Project::new(grau());
        p.annotations.add(shape, color, 4.0);
        render(&p)
    }

    fn veraendert(img: &RgbaImage) -> usize {
        img.pixels().filter(|p| p.0 != [200, 200, 200, 255]).count()
    }

    #[test]
    fn ohne_objekte_unveraendert() {
        let p = Project::new(grau());
        assert_eq!(render(&p), grau());
    }

    #[test]
    fn jede_form_zeichnet() {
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
            let img = mit(s.clone(), Color::RED);
            assert!(veraendert(&img) > 50, "{s:?} zeichnet nichts");
        }
    }

    #[test]
    fn pfeilspitze_liegt_am_ziel() {
        let img = mit(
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
    fn markierung_laesst_bild_durchscheinen() {
        let mut base = grau();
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
        let hell = img.get_pixel(60, 40).0;
        assert!(hell[2] < 100 && hell[0] > 150, "{hell:?}");
    }

    #[test]
    fn weichzeichnen_entfernt_details() {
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
            1.0,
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
    fn text_wird_gezeichnet_wenn_schrift_vorhanden() {
        if font().is_none() {
            eprintln!("keine Systemschrift, Test übersprungen");
            return;
        }
        let ohne = mit(
            Shape::Text {
                pos: Pt::new(5.0, 5.0),
                text: "Hallo\nWelt".into(),
                size: 20.0,
                background: false,
            },
            Color::BLACK,
        );
        assert!(veraendert(&ohne) > 30);
        let mit_hg = mit(
            Shape::Text {
                pos: Pt::new(5.0, 5.0),
                text: "Hallo".into(),
                size: 20.0,
                background: true,
            },
            Color::RED,
        );
        assert!(veraendert(&mit_hg) > veraendert(&ohne));
        let (w, h) = measure_text("Hallo\nWelt", 20.0).unwrap();
        assert!(w > 20.0 && h > 30.0);
    }
}
