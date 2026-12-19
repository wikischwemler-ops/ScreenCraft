//! Annotations and edit state (REQ-18 to REQ-21).

use crate::geometry::Rect;
use anyhow::{bail, Context, Result};
use image::RgbaImage;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Format version of the edit state.
pub const PROJECT_VERSION: u32 = 1;
/// Subfolder of the storage folder for edit states.
pub const PROJECT_DIR: &str = ".screencraft";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pt {
    pub x: f32,
    pub y: f32,
}

impl Pt {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
    pub const RED: Color = Color::rgb(220, 38, 38);
    pub const YELLOW: Color = Color::rgb(250, 204, 21);
    pub const WHITE: Color = Color::rgb(255, 255, 255);
    pub const BLACK: Color = Color::rgb(0, 0, 0);

    /// Relative luminance, 0 to 1.
    pub fn luminance(&self) -> f32 {
        (0.2126 * f32::from(self.r) + 0.7152 * f32::from(self.g) + 0.0722 * f32::from(self.b))
            / 255.0
    }
}

/// Shape of an object. Coordinates in image pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Shape {
    Arrow {
        from: Pt,
        to: Pt,
    },
    Line {
        from: Pt,
        to: Pt,
    },
    Rect {
        a: Pt,
        b: Pt,
    },
    Ellipse {
        a: Pt,
        b: Pt,
    },
    Text {
        pos: Pt,
        text: String,
        size: f32,
        background: bool,
    },
    Step {
        center: Pt,
        number: u32,
    },
    Highlight {
        a: Pt,
        b: Pt,
    },
    Blur {
        a: Pt,
        b: Pt,
    },
    Freehand {
        points: Vec<Pt>,
    },
    /// Rectangle with rounded corners.
    RoundRect {
        a: Pt,
        b: Pt,
        radius: f32,
    },
    /// Large curly brace around an area; the closed side is `Style::sides`,
    /// `radius` the curvature.
    Brace {
        a: Pt,
        b: Pt,
        radius: f32,
    },
    /// Speech bubble with a tail and text inside.
    Callout {
        a: Pt,
        b: Pt,
        tail: Pt,
        text: String,
        size: f32,
    },
    /// Round magnifier: shows the image around its centre enlarged.
    Magnify {
        a: Pt,
        b: Pt,
        zoom: f32,
    },
    /// Darkens everything outside the area.
    Spotlight {
        a: Pt,
        b: Pt,
        round: bool,
    },
    /// Soft (gaussian-like) blur of an area.
    SoftBlur {
        a: Pt,
        b: Pt,
    },
    /// Highlighter pen: wide, translucent, multiplied stroke.
    Marker {
        points: Vec<Pt>,
    },
}

/// Line type of outlines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Dash {
    #[default]
    Solid,
    Dashed,
    Dotted,
}

/// Arrow head style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Heads {
    /// Filled head at the end.
    End,
    /// Shaft that grows from a thin tail to a wide filled head.
    #[default]
    Taper,
    /// Filled heads at both ends.
    Both,
    /// Open head (two strokes) at the end.
    Open,
    /// Round dot at the start, filled head at the end.
    Dot,
}

/// Form of a step marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StepKind {
    #[default]
    Circle,
    Square,
    /// Circle with a pointed tail to the bottom right.
    Pointer,
    /// Map pin: circle with a point below.
    Pin,
}

/// How step markers count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Numbering {
    #[default]
    Arabic,
    Letters,
    Roman,
}

/// Label of a step marker: 3 → "3", "C" or "iii".
pub fn step_label(n: u32, numbering: Numbering) -> String {
    match numbering {
        Numbering::Arabic => n.to_string(),
        Numbering::Letters => {
            if n == 0 {
                return "0".into();
            }
            let mut n = n;
            let mut s = Vec::new();
            while n > 0 {
                n -= 1;
                s.push(b'A' + (n % 26) as u8);
                n /= 26;
            }
            s.reverse();
            String::from_utf8(s).unwrap_or_default()
        }
        Numbering::Roman => {
            if n == 0 || n > 3999 {
                return n.to_string();
            }
            let table = [
                (1000, "m"),
                (900, "cm"),
                (500, "d"),
                (400, "cd"),
                (100, "c"),
                (90, "xc"),
                (50, "l"),
                (40, "xl"),
                (10, "x"),
                (9, "ix"),
                (5, "v"),
                (4, "iv"),
                (1, "i"),
            ];
            let mut n = n;
            let mut s = String::new();
            for (v, r) in table {
                while n >= v {
                    s.push_str(r);
                    n -= v;
                }
            }
            s
        }
    }
}

/// Convex outline of a step marker with radius `r` around `c`.
pub fn step_outline(c: Pt, r: f32, kind: StepKind) -> Vec<Pt> {
    let circle = |from: f32, to: f32, n: usize| -> Vec<Pt> {
        (0..=n)
            .map(|i| {
                let t = from + (to - from) * i as f32 / n as f32;
                Pt::new(c.x + r * t.cos(), c.y + r * t.sin())
            })
            .collect()
    };
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};
    match kind {
        StepKind::Circle => circle(0.0, TAU * 47.0 / 48.0, 47),
        StepKind::Square => {
            let k = r * 0.3;
            let mut out = Vec::new();
            for (cx, cy, a) in [
                (c.x + r - k, c.y + r - k, 0.0),
                (c.x - r + k, c.y + r - k, FRAC_PI_2),
                (c.x - r + k, c.y - r + k, 2.0 * FRAC_PI_2),
                (c.x + r - k, c.y - r + k, 3.0 * FRAC_PI_2),
            ] {
                for i in 0..=6 {
                    let t = a + FRAC_PI_2 * i as f32 / 6.0;
                    out.push(Pt::new(cx + k * t.cos(), cy + k * t.sin()));
                }
            }
            out
        }
        StepKind::Pointer | StepKind::Pin => {
            // tip at distance d, tail tangent to the circle
            let (dir, d) = if kind == StepKind::Pin {
                (FRAC_PI_2, r * 2.1)
            } else {
                (FRAC_PI_4, r * 1.75)
            };
            let half = (r / d).acos();
            let tip = Pt::new(c.x + d * dir.cos(), c.y + d * dir.sin());
            let mut out = circle(dir + half, dir - half + TAU, 44);
            out.push(tip);
            out
        }
    }
}

/// Font family of text objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum FontFace {
    #[default]
    Sans,
    Serif,
    Mono,
    Hand,
}

/// Per-object drawing options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Style {
    /// Opacity in percent (10..=100).
    pub opacity: u8,
    pub dash: Dash,
    pub shadow: bool,
    pub heads: Heads,
    /// Fill colour of closed shapes, background of text.
    pub fill: Option<Color>,
    /// Rotation in degrees around the centre (boxes and text).
    pub rotation: f32,
    pub font: FontFace,
    pub bold: bool,
    pub italic: bool,
    /// Frame around a text box.
    pub outline: bool,
    /// Highlight area: plain see-through colour instead of a marker (multiply).
    pub tint: bool,
    /// Step markers: form, counting and label colour (None: black or white).
    pub step_kind: StepKind,
    pub numbering: Numbering,
    pub text_color: Option<Color>,
    /// Boxes: all four sides, or three like a bracket (the opposite side open).
    pub sides: Sides,
    /// Bracket boxes: the fill fades out towards the open side.
    pub fill_fade: bool,
    /// Strength of the drop shadow in percent (0..=100).
    pub shadow_strength: u8,
}

/// Orientation of a curly brace: `Left` is drawn like "{" (closed on the left, open
/// on the right), `Right` like "}", `Top` closed on top, `Bottom` closed at the bottom.
/// `All` is the default of other shapes and draws a brace like `Left`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Sides {
    #[default]
    All,
    Left,
    Right,
    Top,
    Bottom,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            opacity: 100,
            dash: Dash::Solid,
            shadow: false,
            heads: Heads::Taper,
            fill: None,
            rotation: 0.0,
            font: FontFace::Sans,
            bold: false,
            italic: false,
            outline: false,
            tint: false,
            step_kind: StepKind::Circle,
            numbering: Numbering::Arabic,
            text_color: None,
            sides: Sides::All,
            fill_fade: true,
            shadow_strength: 50,
        }
    }
}

/// Side(s) of a torn paper edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Torn {
    #[default]
    None,
    Bottom,
    Right,
    BottomRight,
    All,
}

/// Corner of the watermark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
    Center,
}

/// Effects on the whole image (applied after the objects).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Effects {
    /// Border width in pixels, 0 = off. The canvas grows by it.
    pub border: f32,
    pub border_color: Color,
    /// Radius of rounded image corners, 0 = off.
    pub corners: f32,
    pub torn: Torn,
    /// Drop shadow around the image (canvas grows).
    pub shadow: bool,
    pub watermark: String,
    pub watermark_corner: Corner,
    /// Watermark opacity in percent.
    pub watermark_opacity: u8,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            border: 0.0,
            border_color: Color::rgb(30, 34, 44),
            corners: 0.0,
            torn: Torn::None,
            shadow: false,
            watermark: String::new(),
            watermark_corner: Corner::BottomRight,
            watermark_opacity: 45,
        }
    }
}

/// Margin of the drop shadow.
pub const SHADOW_MARGIN: f32 = 24.0;

impl Effects {
    pub fn is_off(&self) -> bool {
        *self
            == Effects {
                border_color: self.border_color,
                watermark_corner: self.watermark_corner,
                watermark_opacity: self.watermark_opacity,
                ..Effects::default()
            }
    }

    /// Extra canvas on each side: (left, top, right, bottom), whole pixels.
    pub fn padding(&self) -> (u32, u32, u32, u32) {
        let b = self.border.max(0.0).round() as u32;
        let s = if self.shadow { SHADOW_MARGIN as u32 } else { 0 };
        (b + s, b + s, b + s, b + s)
    }
}

/// An object with style.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub shape: Shape,
    pub color: Color,
    pub width: f32,
    #[serde(default)]
    pub style: Style,
}

/// Rotates `p` around `c` by `deg` degrees.
pub fn rotate_pt(p: Pt, c: Pt, deg: f32) -> Pt {
    if deg == 0.0 {
        return p;
    }
    let (s, co) = deg.to_radians().sin_cos();
    let (dx, dy) = (p.x - c.x, p.y - c.y);
    Pt::new(c.x + dx * co - dy * s, c.y + dx * s + dy * co)
}

/// Size of the step number circle for a stroke width.
pub fn step_radius(width: f32) -> f32 {
    12.0 + width * 2.0
}

impl Item {
    /// Bounding rectangle in image pixels (for selection and hit testing).
    pub fn bounds(&self) -> (Pt, Pt) {
        let pad = self.width / 2.0 + 2.0;
        let (a, b) = match &self.shape {
            Shape::Arrow { from, to } | Shape::Line { from, to } => (*from, *to),
            Shape::Rect { a, b }
            | Shape::Ellipse { a, b }
            | Shape::Highlight { a, b }
            | Shape::Blur { a, b }
            | Shape::RoundRect { a, b, .. }
            | Shape::Brace { a, b, .. }
            | Shape::Magnify { a, b, .. }
            | Shape::Spotlight { a, b, .. }
            | Shape::SoftBlur { a, b } => (*a, *b),
            Shape::Callout { a, b, tail, .. } => (
                Pt::new(a.x.min(b.x).min(tail.x), a.y.min(b.y).min(tail.y)),
                Pt::new(a.x.max(b.x).max(tail.x), a.y.max(b.y).max(tail.y)),
            ),
            Shape::Text {
                pos, text, size, ..
            } => {
                let lines = text.lines().count().max(1) as f32;
                let longest = text.lines().map(|l| l.chars().count()).max().unwrap_or(0) as f32;
                (
                    *pos,
                    Pt::new(
                        pos.x + longest.max(1.0) * size * 0.6,
                        pos.y + lines * size * 1.25,
                    ),
                )
            }
            Shape::Step { center, .. } => {
                let r = step_radius(self.width);
                let pts = step_outline(*center, r, self.style.step_kind);
                let mut lo = Pt::new(center.x - r, center.y - r);
                let mut hi = Pt::new(center.x + r, center.y + r);
                for p in pts {
                    lo = Pt::new(lo.x.min(p.x), lo.y.min(p.y));
                    hi = Pt::new(hi.x.max(p.x), hi.y.max(p.y));
                }
                (lo, hi)
            }
            Shape::Freehand { points } | Shape::Marker { points } => {
                let mut lo = Pt::new(f32::MAX, f32::MAX);
                let mut hi = Pt::new(f32::MIN, f32::MIN);
                for p in points {
                    lo = Pt::new(lo.x.min(p.x), lo.y.min(p.y));
                    hi = Pt::new(hi.x.max(p.x), hi.y.max(p.y));
                }
                if points.is_empty() {
                    (Pt::new(0.0, 0.0), Pt::new(0.0, 0.0))
                } else {
                    (lo, hi)
                }
            }
        };
        let pad = if matches!(self.shape, Shape::Marker { .. }) {
            pad * 3.0
        } else {
            pad
        };
        let (lo, hi) = (
            Pt::new(a.x.min(b.x) - pad, a.y.min(b.y) - pad),
            Pt::new(a.x.max(b.x) + pad, a.y.max(b.y) + pad),
        );
        if self.style.rotation == 0.0 || !self.rotatable() {
            return (lo, hi);
        }
        let c = Pt::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0);
        let corners = [lo, Pt::new(hi.x, lo.y), hi, Pt::new(lo.x, hi.y)]
            .map(|q| rotate_pt(q, c, self.style.rotation));
        let mut rlo = Pt::new(f32::MAX, f32::MAX);
        let mut rhi = Pt::new(f32::MIN, f32::MIN);
        for q in corners {
            rlo = Pt::new(rlo.x.min(q.x), rlo.y.min(q.y));
            rhi = Pt::new(rhi.x.max(q.x), rhi.y.max(q.y));
        }
        (rlo, rhi)
    }

    /// Unrotated bounds (with stroke padding).
    fn local_bounds(&self) -> (Pt, Pt) {
        let mut plain = self.clone();
        plain.style.rotation = 0.0;
        plain.bounds()
    }

    /// Centre of the unrotated object (pivot of the rotation).
    pub fn center(&self) -> Pt {
        let (lo, hi) = self.local_bounds();
        Pt::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0)
    }

    /// Objects that can be rotated.
    pub fn rotatable(&self) -> bool {
        matches!(
            self.shape,
            Shape::Rect { .. }
                | Shape::Ellipse { .. }
                | Shape::RoundRect { .. }
                | Shape::Brace { .. }
                | Shape::Text { .. }
                | Shape::Highlight { .. }
        )
    }

    fn hit(&self, p: Pt) -> bool {
        let tol = self.width / 2.0 + 4.0;
        if self.style.rotation != 0.0 && self.rotatable() {
            let local = rotate_pt(p, self.center(), -self.style.rotation);
            let (lo, hi) = self.local_bounds();
            return local.x >= lo.x && local.x <= hi.x && local.y >= lo.y && local.y <= hi.y;
        }
        match &self.shape {
            Shape::Arrow { from, to } | Shape::Line { from, to } => {
                dist_to_segment(p, *from, *to) <= tol
            }
            Shape::Freehand { points } => points
                .windows(2)
                .any(|w| dist_to_segment(p, w[0], w[1]) <= tol),
            Shape::Marker { points } => points
                .windows(2)
                .any(|w| dist_to_segment(p, w[0], w[1]) <= tol * 3.0),
            _ => {
                let (lo, hi) = self.bounds();
                p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y
            }
        }
    }

    /// Moves the whole object.
    pub fn translate(&mut self, dx: f32, dy: f32) {
        let mv = |p: &mut Pt| {
            p.x += dx;
            p.y += dy;
        };
        match &mut self.shape {
            Shape::Arrow { from, to } | Shape::Line { from, to } => {
                mv(from);
                mv(to);
            }
            Shape::Rect { a, b }
            | Shape::Ellipse { a, b }
            | Shape::Highlight { a, b }
            | Shape::Blur { a, b }
            | Shape::RoundRect { a, b, .. }
            | Shape::Brace { a, b, .. }
            | Shape::Magnify { a, b, .. }
            | Shape::Spotlight { a, b, .. }
            | Shape::SoftBlur { a, b } => {
                mv(a);
                mv(b);
            }
            Shape::Callout { a, b, tail, .. } => {
                mv(a);
                mv(b);
                mv(tail);
            }
            Shape::Text { pos, .. } => mv(pos),
            Shape::Step { center, .. } => mv(center),
            Shape::Freehand { points } | Shape::Marker { points } => points.iter_mut().for_each(mv),
        }
    }
}

/// Grip of a selected object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handle {
    /// End point of a line or arrow: 0 = start, 1 = end.
    End(u8),
    /// Box grip, clockwise from the top-left corner: 0 NW, 1 N, 2 NE, 3 E, 4 SE, 5 S, 6 SW, 7 W.
    Box(u8),
    /// Rotation grip above the object.
    Rotate,
}

/// Distance of the rotation grip above the object (image pixels).
pub const ROTATE_GRIP: f32 = 26.0;

/// Unit position of a box grip (x, y in 0..=1).
fn box_unit(i: u8) -> (f32, f32) {
    match i {
        0 => (0.0, 0.0),
        1 => (0.5, 0.0),
        2 => (1.0, 0.0),
        3 => (1.0, 0.5),
        4 => (1.0, 1.0),
        5 => (0.5, 1.0),
        6 => (0.0, 1.0),
        _ => (0.0, 0.5),
    }
}

impl Item {
    /// Corners of the drawn box without stroke padding (for grips).
    fn grip_box(&self) -> (Pt, Pt) {
        let pad = self.width / 2.0 + 2.0;
        let (lo, hi) = self.local_bounds();
        match &self.shape {
            Shape::Rect { a, b }
            | Shape::Ellipse { a, b }
            | Shape::Highlight { a, b }
            | Shape::Blur { a, b }
            | Shape::RoundRect { a, b, .. }
            | Shape::Brace { a, b, .. }
            | Shape::Magnify { a, b, .. }
            | Shape::Spotlight { a, b, .. }
            | Shape::SoftBlur { a, b }
            | Shape::Callout { a, b, .. } => (
                Pt::new(a.x.min(b.x), a.y.min(b.y)),
                Pt::new(a.x.max(b.x), a.y.max(b.y)),
            ),
            _ => {
                let pad = if matches!(self.shape, Shape::Marker { .. }) {
                    pad * 3.0
                } else {
                    pad
                };
                (
                    Pt::new(lo.x + pad, lo.y + pad),
                    Pt::new(hi.x - pad, hi.y - pad),
                )
            }
        }
    }

    /// Grips shown on the selected object (image pixels).
    pub fn handles(&self) -> Vec<(Handle, Pt)> {
        let mut out = self.base_handles();
        if self.rotatable() {
            let c = self.center();
            let (lo, _) = self.grip_box();
            let top = Pt::new(c.x, lo.y - ROTATE_GRIP);
            if self.style.rotation != 0.0 {
                // resizing a rotated box is not supported: only rotate and move
                out.clear();
            }
            out.push((Handle::Rotate, rotate_pt(top, c, self.style.rotation)));
        }
        if let Shape::Callout { tail, .. } = &self.shape {
            out.push((Handle::End(0), *tail));
        }
        out
    }

    fn base_handles(&self) -> Vec<(Handle, Pt)> {
        match &self.shape {
            Shape::Arrow { from, to } | Shape::Line { from, to } => {
                vec![(Handle::End(0), *from), (Handle::End(1), *to)]
            }
            Shape::Step { center, .. } => {
                // four corner grips around the circle part change the size
                let r = step_radius(self.width);
                [0u8, 2, 4, 6]
                    .into_iter()
                    .map(|i| {
                        let (u, v) = box_unit(i);
                        (
                            Handle::Box(i),
                            Pt::new(
                                center.x + r * (u * 2.0 - 1.0),
                                center.y + r * (v * 2.0 - 1.0),
                            ),
                        )
                    })
                    .collect()
            }
            Shape::Text { .. } => {
                let (_, hi) = self.grip_box();
                vec![(Handle::Box(4), hi)]
            }
            _ => {
                let (lo, hi) = self.grip_box();
                (0..8)
                    .map(|i| {
                        let (u, v) = box_unit(i);
                        (
                            Handle::Box(i),
                            Pt::new(lo.x + (hi.x - lo.x) * u, lo.y + (hi.y - lo.y) * v),
                        )
                    })
                    .collect()
            }
        }
    }

    /// Copy of the object with a grip moved by (dx, dy).
    pub fn with_handle_moved(&self, handle: Handle, dx: f32, dy: f32) -> Item {
        let mut out = self.clone();
        if handle == Handle::Rotate {
            let c = self.center();
            let (lo, _) = self.grip_box();
            let start = rotate_pt(Pt::new(c.x, lo.y - ROTATE_GRIP), c, self.style.rotation);
            let p = Pt::new(start.x + dx, start.y + dy);
            let mut deg = (p.x - c.x).atan2(c.y - p.y).to_degrees();
            // snap to multiples of 15 degrees when close
            let snap = (deg / 15.0).round() * 15.0;
            if (deg - snap).abs() < 3.0 {
                deg = snap;
            }
            if deg <= -180.0 {
                deg += 360.0;
            }
            out.style.rotation = if deg.abs() < 0.01 { 0.0 } else { deg };
            return out;
        }
        match (&mut out.shape, handle) {
            (Shape::Step { center, .. }, Handle::Box(i)) => {
                let r = step_radius(self.width);
                let (u, v) = box_unit(i);
                let p = Pt::new(
                    center.x + r * (u * 2.0 - 1.0) + dx,
                    center.y + r * (v * 2.0 - 1.0) + dy,
                );
                let nr = (p.x - center.x).abs().max((p.y - center.y).abs());
                out.width = ((nr - 12.0) / 2.0).clamp(0.0, 60.0);
            }
            (Shape::Callout { tail, .. }, Handle::End(0)) => {
                tail.x += dx;
                tail.y += dy;
            }
            (Shape::Arrow { from, to } | Shape::Line { from, to }, Handle::End(i)) => {
                let p = if i == 0 { from } else { to };
                p.x += dx;
                p.y += dy;
            }
            (
                Shape::Rect { a, b }
                | Shape::Ellipse { a, b }
                | Shape::Highlight { a, b }
                | Shape::Blur { a, b }
                | Shape::RoundRect { a, b, .. }
                | Shape::Brace { a, b, .. }
                | Shape::Magnify { a, b, .. }
                | Shape::Spotlight { a, b, .. }
                | Shape::SoftBlur { a, b }
                | Shape::Callout { a, b, .. },
                Handle::Box(i),
            ) => {
                let (mut lo, mut hi) = (
                    Pt::new(a.x.min(b.x), a.y.min(b.y)),
                    Pt::new(a.x.max(b.x), a.y.max(b.y)),
                );
                let (u, v) = box_unit(i);
                if u == 0.0 {
                    lo.x += dx;
                } else if u == 1.0 {
                    hi.x += dx;
                }
                if v == 0.0 {
                    lo.y += dy;
                } else if v == 1.0 {
                    hi.y += dy;
                }
                *a = lo;
                *b = hi;
            }
            (Shape::Text { size, .. }, Handle::Box(4)) => {
                // dragging the corner scales the font
                let (lo, hi) = self.grip_box();
                let h = (hi.y - lo.y).max(1.0);
                *size = (*size * (h + dy) / h).clamp(8.0, 400.0);
            }
            (Shape::Freehand { points } | Shape::Marker { points }, Handle::Box(i)) => {
                let (lo, hi) = self.grip_box();
                let (u, v) = box_unit(i);
                let (w, h) = ((hi.x - lo.x).max(1.0), (hi.y - lo.y).max(1.0));
                // the opposite side stays fixed
                let (fx, sx) = if u < 0.25 {
                    (hi.x, (w - dx) / w)
                } else if u > 0.75 {
                    (lo.x, (w + dx) / w)
                } else {
                    (lo.x, 1.0)
                };
                let (fy, sy) = if v < 0.25 {
                    (hi.y, (h - dy) / h)
                } else if v > 0.75 {
                    (lo.y, (h + dy) / h)
                } else {
                    (lo.y, 1.0)
                };
                for p in points.iter_mut() {
                    p.x = fx + (p.x - fx) * sx;
                    p.y = fy + (p.y - fy) * sy;
                }
            }
            _ => {}
        }
        out
    }
}

fn dist_to_segment(p: Pt, a: Pt, b: Pt) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 {
        0.0
    } else {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / len2).clamp(0.0, 1.0)
    };
    let (cx, cy) = (a.x + t * dx, a.y + t * dy);
    ((p.x - cx).powi(2) + (p.y - cy).powi(2)).sqrt()
}

/// Object list of an image.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Annotations {
    pub items: Vec<Item>,
    next_id: u64,
}

impl Annotations {
    /// Adds an object and returns its ID.
    pub fn add(&mut self, shape: Shape, color: Color, width: f32) -> u64 {
        self.add_styled(shape, color, width, Style::default())
    }

    /// Adds an object with drawing options and returns its ID.
    pub fn add_styled(&mut self, shape: Shape, color: Color, width: f32, style: Style) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.items.push(Item {
            id,
            shape,
            color,
            width,
            style,
        });
        id
    }

    pub fn get(&self, id: u64) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Item> {
        self.items.iter_mut().find(|i| i.id == id)
    }

    pub fn remove(&mut self, id: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|i| i.id != id);
        self.items.len() != before
    }

    /// Topmost object at the point.
    pub fn hit_test(&self, p: Pt) -> Option<u64> {
        self.items.iter().rev().find(|i| i.hit(p)).map(|i| i.id)
    }

    pub fn translate(&mut self, id: u64, dx: f32, dy: f32) {
        if let Some(item) = self.get_mut(id) {
            item.translate(dx, dy);
        }
    }

    /// Replaces an object with a changed copy (same id).
    pub fn replace(&mut self, item: Item) {
        if let Some(slot) = self.get_mut(item.id) {
            *slot = item;
        }
    }

    /// Adds a copy of an object under a new id; returns the id.
    pub fn add_copy(&mut self, item: &Item, dx: f32, dy: f32) -> u64 {
        let mut copy = item.clone();
        copy.translate(dx, dy);
        self.add_styled(copy.shape, copy.color, copy.width, copy.style)
    }

    /// One layer up (drawn later). Returns false at the top.
    pub fn bring_forward(&mut self, id: u64) -> bool {
        match self.items.iter().position(|i| i.id == id) {
            Some(i) if i + 1 < self.items.len() => {
                self.items.swap(i, i + 1);
                true
            }
            _ => false,
        }
    }

    /// One layer down. Returns false at the bottom.
    pub fn send_backward(&mut self, id: u64) -> bool {
        match self.items.iter().position(|i| i.id == id) {
            Some(i) if i > 0 => {
                self.items.swap(i, i - 1);
                true
            }
            _ => false,
        }
    }

    /// Next free step number (REQ-18).
    pub fn next_step_number(&self) -> u32 {
        self.items
            .iter()
            .filter_map(|i| match i.shape {
                Shape::Step { number, .. } => Some(number),
                _ => None,
            })
            .max()
            .unwrap_or(0)
            + 1
    }
}

/// Image plus annotations: the complete edit state.
#[derive(Debug, Clone)]
pub struct Project {
    pub base: Arc<RgbaImage>,
    pub annotations: Annotations,
    pub effects: Effects,
}

#[derive(Serialize, Deserialize)]
struct ProjectFile {
    version: u32,
    width: u32,
    height: u32,
    annotations: Annotations,
    #[serde(default)]
    effects: Effects,
}

impl Project {
    pub fn new(base: RgbaImage) -> Self {
        Self {
            base: Arc::new(base),
            annotations: Annotations::default(),
            effects: Effects::default(),
        }
    }

    pub fn width(&self) -> u32 {
        self.base.width()
    }

    pub fn height(&self) -> u32 {
        self.base.height()
    }

    /// Crops the image and moves objects so they stay at their image position (REQ-20).
    pub fn crop(&mut self, rect: Rect) -> bool {
        let bounds = Rect::new(0, 0, self.width(), self.height());
        let Some(r) = rect.intersect(&bounds) else {
            return false;
        };
        if r.is_tiny() {
            return false;
        }
        let cropped =
            image::imageops::crop_imm(self.base.as_ref(), r.x as u32, r.y as u32, r.w, r.h)
                .to_image();
        self.base = Arc::new(cropped);
        for item in &mut self.annotations.items {
            item.translate(-(r.x as f32), -(r.y as f32));
        }
        true
    }

    /// Paths of the edit state for an image.
    pub fn paths_for(image_path: &Path) -> Option<(PathBuf, PathBuf)> {
        let dir = image_path.parent()?.join(PROJECT_DIR);
        let name = image_path.file_name()?.to_string_lossy().into_owned();
        Some((
            dir.join(format!("{name}.orig.png")),
            dir.join(format!("{name}.json")),
        ))
    }

    /// Opens an image; if a matching edit state exists, the objects become editable again.
    pub fn open(image_path: &Path) -> Result<Self> {
        if let Some((orig, json)) = Self::paths_for(image_path) {
            if orig.exists() && json.exists() {
                if let Ok(p) = Self::load_project(&orig, &json) {
                    return Ok(p);
                }
            }
        }
        let img = image::open(image_path)
            .with_context(|| format!("Image {} not readable", image_path.display()))?
            .to_rgba8();
        Ok(Self::new(img))
    }

    fn load_project(orig: &Path, json: &Path) -> Result<Self> {
        let file: ProjectFile = serde_json::from_slice(&std::fs::read(json)?)?;
        if file.version != PROJECT_VERSION {
            bail!("unknown version {}", file.version);
        }
        let base = image::open(orig)?.to_rgba8();
        if base.dimensions() != (file.width, file.height) {
            bail!("Image size does not match the edit state");
        }
        Ok(Self {
            base: Arc::new(base),
            annotations: file.annotations,
            effects: file.effects,
        })
    }

    /// Writes the original image and objects next to the image (REQ-21).
    pub fn save_project(&self, image_path: &Path) -> Result<()> {
        let (orig, json) =
            Self::paths_for(image_path).context("Path without folder or file name")?;
        if let Some(dir) = orig.parent() {
            std::fs::create_dir_all(dir)?;
            hide_dir(dir);
        }
        self.base.save_with_format(&orig, image::ImageFormat::Png)?;
        let file = ProjectFile {
            version: PROJECT_VERSION,
            width: self.width(),
            height: self.height(),
            annotations: self.annotations.clone(),
            effects: self.effects.clone(),
        };
        std::fs::write(&json, serde_json::to_vec_pretty(&file)?)?;
        Ok(())
    }
}

/// Removes the edit state for an image, if present.
pub fn remove_project_files(image_path: &Path) {
    if let Some((orig, json)) = Project::paths_for(image_path) {
        let _ = std::fs::remove_file(orig);
        let _ = std::fs::remove_file(json);
    }
}

/// Renames the edit state along with the image, also into another folder.
pub fn rename_project_files(old: &Path, new: &Path) {
    if let (Some((o1, j1)), Some((o2, j2))) = (Project::paths_for(old), Project::paths_for(new)) {
        if !o1.exists() && !j1.exists() {
            return;
        }
        if let Some(dir) = o2.parent().filter(|d| !d.exists()) {
            if std::fs::create_dir_all(dir).is_ok() {
                hide_dir(dir);
            }
        }
        let _ = std::fs::rename(o1, o2);
        let _ = std::fs::rename(j1, j2);
    }
}

#[cfg(windows)]
fn hide_dir(dir: &Path) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let _ = std::process::Command::new("attrib")
        .arg("+h")
        .arg(dir)
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

#[cfg(not(windows))]
fn hide_dir(_dir: &Path) {}

/// Outline of a curly brace in the box `lo`..`hi`, from one open end to the other:
/// rounded corners towards the open side and a point in the middle of the closed
/// side, which touches the box edge.
pub fn brace_outline(lo: Pt, hi: Pt, radius: f32, sides: Sides) -> Vec<Pt> {
    let (l, t, r, b) = (lo.x, lo.y, hi.x, hi.y);
    let (w, h) = (r - l, b - t);
    let across = match sides {
        Sides::Top | Sides::Bottom => h,
        _ => w,
    };
    // depth of the middle point: the closed side lies this far inside the box
    let d = radius.clamp(0.0, across / 2.0);
    let p = Pt::new;
    // open end, corner, middle point, corner, open end
    let (p0, c1, tip, c2, p3) = match sides {
        Sides::Right => (
            p(l, t),
            p(r - d, t),
            p(r, t + h / 2.0),
            p(r - d, b),
            p(l, b),
        ),
        Sides::Top => (
            p(l, b),
            p(l, t + d),
            p(l + w / 2.0, t),
            p(r, t + d),
            p(r, b),
        ),
        Sides::Bottom => (
            p(l, t),
            p(l, b - d),
            p(l + w / 2.0, b),
            p(r, b - d),
            p(r, t),
        ),
        Sides::Left | Sides::All => (
            p(r, t),
            p(l + d, t),
            p(l, t + h / 2.0),
            p(l + d, b),
            p(r, b),
        ),
    };
    let mid = Pt::new((c1.x + c2.x) / 2.0, (c1.y + c2.y) / 2.0);
    let toward = |a: Pt, z: Pt, k: f32| {
        let (dx, dy) = (z.x - a.x, z.y - a.y);
        let len = (dx * dx + dy * dy).sqrt().max(1e-3);
        Pt::new(a.x + dx / len * k, a.y + dy / len * k)
    };
    let quad = |out: &mut Vec<Pt>, s: Pt, c: Pt, e: Pt| {
        for k in 1..=10 {
            let u = k as f32 / 10.0;
            let v = 1.0 - u;
            out.push(Pt::new(
                s.x * v * v + c.x * 2.0 * u * v + e.x * u * u,
                s.y * v * v + c.y * 2.0 * u * v + e.y * u * u,
            ));
        }
    };
    let side = ((c2.x - c1.x).powi(2) + (c2.y - c1.y).powi(2)).sqrt();
    let rc = d.min(side / 4.0);
    let mut pts = vec![p0];
    let s1 = toward(c1, p0, rc);
    pts.push(s1);
    quad(&mut pts, s1, c1, toward(c1, c2, rc));
    let m1 = toward(mid, c1, rc);
    pts.push(m1);
    quad(&mut pts, m1, mid, tip);
    let m2 = toward(mid, c2, rc);
    quad(&mut pts, tip, mid, m2);
    let s2 = toward(c2, c1, rc);
    pts.push(s2);
    quad(&mut pts, s2, c2, toward(c2, p3, rc));
    pts.push(p3);
    pts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grips_resize_and_move_ends() {
        let mut a = Annotations::default();
        let r = a.add(
            Shape::Rect {
                a: Pt::new(10.0, 10.0),
                b: Pt::new(50.0, 30.0),
            },
            Color::RED,
            4.0,
        );
        let item = a.get(r).unwrap().clone();
        assert_eq!(
            item.handles().len(),
            9,
            "8 size grips and the rotation grip"
        );
        let bigger = item.with_handle_moved(Handle::Box(4), 10.0, 5.0);
        assert_eq!(
            bigger.shape,
            Shape::Rect {
                a: Pt::new(10.0, 10.0),
                b: Pt::new(60.0, 35.0)
            }
        );
        let left = item.with_handle_moved(Handle::Box(7), -5.0, 99.0);
        assert_eq!(
            left.shape,
            Shape::Rect {
                a: Pt::new(5.0, 10.0),
                b: Pt::new(50.0, 30.0)
            }
        );
        a.replace(bigger.clone());
        assert_eq!(a.get(r), Some(&bigger));

        let l = a.add(
            Shape::Arrow {
                from: Pt::new(0.0, 0.0),
                to: Pt::new(10.0, 0.0),
            },
            Color::RED,
            4.0,
        );
        let arrow = a
            .get(l)
            .unwrap()
            .with_handle_moved(Handle::End(1), 5.0, 5.0);
        assert_eq!(
            arrow.shape,
            Shape::Arrow {
                from: Pt::new(0.0, 0.0),
                to: Pt::new(15.0, 5.0)
            }
        );
    }

    #[test]
    fn old_edit_state_without_style_loads() {
        let mut a = Annotations::default();
        a.add(
            Shape::Rect {
                a: Pt::new(1.0, 2.0),
                b: Pt::new(5.0, 6.0),
            },
            Color::RED,
            4.0,
        );
        // an edit state written before drawing options existed has no "style"
        let mut v = serde_json::to_value(&a).unwrap();
        v["items"][0].as_object_mut().unwrap().remove("style");
        let back: Annotations = serde_json::from_value(v).unwrap();
        assert_eq!(back.items[0].style, Style::default());
        assert_eq!(back.items[0].shape, a.items[0].shape);
    }

    #[test]
    fn rotated_object_is_hit_and_rotates_by_grip() {
        let mut a = Annotations::default();
        let id = a.add(
            Shape::Rect {
                a: Pt::new(0.0, 40.0),
                b: Pt::new(100.0, 60.0),
            },
            Color::RED,
            2.0,
        );
        // a point above the flat bar is outside
        assert_eq!(a.hit_test(Pt::new(50.0, 10.0)), None);
        a.get_mut(id).unwrap().style.rotation = 90.0;
        // rotated by 90 degrees the bar stands upright
        assert_eq!(a.hit_test(Pt::new(50.0, 10.0)), Some(id));
        let item = a.get(id).unwrap().clone();
        let (h, p) = item
            .handles()
            .into_iter()
            .find(|(h, _)| *h == Handle::Rotate)
            .unwrap();
        let c = item.center();
        // drag the grip to straight above the centre: back to 0 degrees
        let back = item.with_handle_moved(h, c.x - p.x, (c.y - 50.0) - p.y);
        assert_eq!(back.style.rotation, 0.0);
    }

    #[test]
    fn layers_and_copies() {
        let mut a = Annotations::default();
        let s = Shape::Step {
            center: Pt::new(5.0, 5.0),
            number: 1,
        };
        let x = a.add(s.clone(), Color::RED, 4.0);
        let y = a.add(s, Color::RED, 4.0);
        assert!(!a.bring_forward(y));
        assert!(a.bring_forward(x));
        assert_eq!(a.items.last().unwrap().id, x);
        assert!(a.send_backward(x));
        let item = a.get(x).unwrap().clone();
        let z = a.add_copy(&item, 10.0, 10.0);
        assert_ne!(z, x);
        assert_eq!(
            a.get(z).unwrap().shape,
            Shape::Step {
                center: Pt::new(15.0, 15.0),
                number: 1
            }
        );
    }

    fn img(w: u32, h: u32) -> RgbaImage {
        RgbaImage::from_fn(w, h, |x, y| image::Rgba([x as u8, y as u8, 0, 255]))
    }

    #[test]
    fn step_numbers_keep_counting() {
        let mut a = Annotations::default();
        assert_eq!(a.next_step_number(), 1);
        a.add(
            Shape::Step {
                center: Pt::new(5.0, 5.0),
                number: 1,
            },
            Color::RED,
            2.0,
        );
        a.add(
            Shape::Step {
                center: Pt::new(9.0, 5.0),
                number: 4,
            },
            Color::RED,
            2.0,
        );
        assert_eq!(a.next_step_number(), 5);
    }

    #[test]
    fn hit_test_finds_topmost_object() {
        let mut a = Annotations::default();
        let unten = a.add(
            Shape::Rect {
                a: Pt::new(0.0, 0.0),
                b: Pt::new(100.0, 100.0),
            },
            Color::RED,
            3.0,
        );
        let oben = a.add(
            Shape::Line {
                from: Pt::new(0.0, 50.0),
                to: Pt::new(100.0, 50.0),
            },
            Color::RED,
            3.0,
        );
        assert_eq!(a.hit_test(Pt::new(50.0, 51.0)), Some(oben));
        assert_eq!(a.hit_test(Pt::new(20.0, 20.0)), Some(unten));
        assert_eq!(a.hit_test(Pt::new(300.0, 300.0)), None);
        assert!(a.remove(oben));
        assert_eq!(a.hit_test(Pt::new(50.0, 51.0)), Some(unten));
    }

    #[test]
    fn crop_keeps_image_position_of_objects() {
        let mut p = Project::new(img(100, 80));
        let id = p.annotations.add(
            Shape::Step {
                center: Pt::new(30.0, 40.0),
                number: 1,
            },
            Color::RED,
            2.0,
        );
        assert!(p.crop(Rect::new(10, 20, 50, 40)));
        assert_eq!((p.width(), p.height()), (50, 40));
        assert_eq!(p.base.get_pixel(0, 0).0, [10, 20, 0, 255]);
        match p.annotations.get(id).unwrap().shape {
            Shape::Step { center, .. } => assert_eq!(center, Pt::new(20.0, 20.0)),
            _ => unreachable!(),
        }
        assert!(!p.crop(Rect::new(500, 500, 10, 10)));
    }

    #[test]
    fn edit_state_round_trip() {
        let dir = std::env::temp_dir().join(format!("sc-project-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let image_path = dir.join("image.png");
        img(40, 30).save(&image_path).unwrap();

        let mut p = Project::open(&image_path).unwrap();
        assert!(p.annotations.items.is_empty());
        p.annotations.add(
            Shape::Text {
                pos: Pt::new(3.0, 4.0),
                text: "Hello".into(),
                size: 18.0,
                background: true,
            },
            Color::RED,
            2.0,
        );
        p.save_project(&image_path).unwrap();

        let q = Project::open(&image_path).unwrap();
        assert_eq!(q.annotations, p.annotations);
        assert_eq!(q.base.as_ref(), p.base.as_ref());

        remove_project_files(&image_path);
        assert!(Project::open(&image_path)
            .unwrap()
            .annotations
            .items
            .is_empty());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
