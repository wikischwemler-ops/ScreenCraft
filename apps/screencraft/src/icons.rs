//! Own icon set, drawn as vector lines (no third-party graphics).
//!
//! Each icon is designed on a grid of 24 × 24 units and is scaled to the
//! target rectangle.

use crate::egui::{self, Color32, Pos2, Rect, Shape, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Region,
    Fullscreen,
    Repeat,
    Timer,
    Paste,
    Folder,
    Edit,
    Copy,
    Save,
    SaveAs,
    Rename,
    Trash,
    Eye,
    External,
    Qr,
    StackV,
    StackH,
    Document,
    Search,
    Select,
    Arrow,
    Line,
    Rect,
    Ellipse,
    Text,
    Step,
    Highlight,
    Blur,
    Pen,
    Crop,
    Undo,
    Redo,
    Close,
    Check,
    Fit,
    ZoomIn,
    ZoomOut,
    Images,
    Spark,
    Gear,
    Design,
    RoundRect,
    Callout,
    Magnify,
    Spotlight,
    SoftBlur,
    Marker,
    Explorer,
    Dock,
    Undock,
    Prev,
    Next,
    Print,
    Brace,
    Video,
}

/// Draws an icon in `rect`.
pub fn paint(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let s = rect.width().min(rect.height()) / 24.0;
    let o = rect.center() - Vec2::splat(12.0 * s);
    let p = |x: f32, y: f32| o + Vec2::new(x, y) * s;
    let w = (1.8 * s).max(1.2);
    let st = Stroke::new(w, color);
    let line = |pts: &[(f32, f32)]| Shape::line(pts.iter().map(|&(x, y)| p(x, y)).collect(), st);
    let closed =
        |pts: &[(f32, f32)]| Shape::closed_line(pts.iter().map(|&(x, y)| p(x, y)).collect(), st);
    let rr = |x: f32, y: f32, w2: f32, h: f32, r: f32| {
        Shape::rect_stroke(
            Rect::from_min_size(p(x, y), Vec2::new(w2, h) * s),
            r * s,
            st,
            egui::StrokeKind::Middle,
        )
    };
    let circle = |x: f32, y: f32, r: f32| Shape::circle_stroke(p(x, y), r * s, st);
    let dot = |x: f32, y: f32, r: f32| Shape::circle_filled(p(x, y), r * s, color);
    let fill = |pts: &[(f32, f32)]| {
        Shape::convex_polygon(
            pts.iter().map(|&(x, y)| p(x, y)).collect(),
            color,
            Stroke::NONE,
        )
    };

    let shapes: Vec<Shape> = match icon {
        Icon::Region => vec![
            line(&[(3.0, 8.0), (3.0, 3.0), (8.0, 3.0)]),
            line(&[(16.0, 3.0), (21.0, 3.0), (21.0, 8.0)]),
            line(&[(21.0, 16.0), (21.0, 21.0), (16.0, 21.0)]),
            line(&[(8.0, 21.0), (3.0, 21.0), (3.0, 16.0)]),
            dot(12.0, 12.0, 2.2),
        ],
        Icon::Fullscreen => vec![
            rr(2.5, 4.0, 19.0, 13.0, 2.0),
            line(&[(8.0, 21.0), (16.0, 21.0)]),
            line(&[(12.0, 17.0), (12.0, 21.0)]),
        ],
        Icon::Repeat => vec![
            line(&[(4.0, 12.0), (4.0, 9.0), (7.0, 6.0), (18.0, 6.0)]),
            line(&[(15.0, 3.0), (18.0, 6.0), (15.0, 9.0)]),
            line(&[(20.0, 12.0), (20.0, 15.0), (17.0, 18.0), (6.0, 18.0)]),
            line(&[(9.0, 15.0), (6.0, 18.0), (9.0, 21.0)]),
        ],
        Icon::Gear => {
            let mut v = vec![circle(12.0, 12.0, 6.0), circle(12.0, 12.0, 2.4)];
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let (c, sn) = (a.cos(), a.sin());
                v.push(line(&[
                    (12.0 + 6.0 * c, 12.0 + 6.0 * sn),
                    (12.0 + 9.0 * c, 12.0 + 9.0 * sn),
                ]));
            }
            v
        }
        // a palette with three colours
        Icon::Design => vec![
            circle(12.0, 12.0, 9.0),
            circle(8.5, 9.5, 1.6),
            circle(14.5, 8.5, 1.6),
            circle(9.5, 15.0, 1.6),
            line(&[(20.0, 16.0), (15.5, 14.5), (14.0, 20.5)]),
        ],
        Icon::Timer => vec![
            circle(12.0, 13.0, 8.0),
            line(&[(12.0, 9.0), (12.0, 13.0), (15.0, 15.0)]),
            line(&[(9.5, 2.5), (14.5, 2.5)]),
        ],
        Icon::Paste => vec![
            rr(5.0, 4.0, 14.0, 17.0, 2.0),
            rr(9.0, 2.5, 6.0, 3.5, 1.0),
            line(&[(9.0, 12.0), (15.0, 12.0)]),
            line(&[(9.0, 16.0), (13.0, 16.0)]),
        ],
        Icon::Folder => vec![closed(&[
            (3.0, 6.0),
            (9.0, 6.0),
            (11.0, 8.0),
            (21.0, 8.0),
            (21.0, 19.0),
            (3.0, 19.0),
        ])],
        Icon::Edit => vec![
            closed(&[
                (15.0, 4.0),
                (20.0, 9.0),
                (9.0, 20.0),
                (4.0, 20.0),
                (4.0, 15.0),
            ]),
            line(&[(13.0, 6.0), (18.0, 11.0)]),
        ],
        Icon::Copy => vec![
            rr(8.0, 8.0, 12.0, 12.0, 2.0),
            line(&[
                (16.0, 8.0),
                (16.0, 4.0),
                (4.0, 4.0),
                (4.0, 16.0),
                (8.0, 16.0),
            ]),
        ],
        Icon::Save => vec![
            closed(&[
                (4.0, 4.0),
                (17.0, 4.0),
                (20.0, 7.0),
                (20.0, 20.0),
                (4.0, 20.0),
            ]),
            rr(8.0, 13.0, 8.0, 7.0, 1.0),
            line(&[(8.0, 4.0), (8.0, 8.0), (15.0, 8.0)]),
        ],
        Icon::SaveAs => vec![
            closed(&[(4.0, 4.0), (15.0, 4.0), (18.0, 7.0), (18.0, 12.0)]),
            line(&[(4.0, 4.0), (4.0, 20.0), (11.0, 20.0)]),
            line(&[(14.0, 19.0), (20.0, 13.0)]),
            line(&[(17.0, 13.0), (20.0, 13.0), (20.0, 16.0)]),
        ],
        Icon::Rename => vec![
            line(&[(4.0, 7.0), (4.0, 17.0)]),
            line(&[(8.0, 12.0), (20.0, 12.0)]),
            line(&[(14.0, 4.0), (14.0, 20.0)]),
            line(&[(11.0, 4.0), (17.0, 4.0)]),
            line(&[(11.0, 20.0), (17.0, 20.0)]),
        ],
        Icon::Trash => vec![
            line(&[(4.0, 6.0), (20.0, 6.0)]),
            line(&[(9.0, 6.0), (9.0, 3.5), (15.0, 3.5), (15.0, 6.0)]),
            closed(&[(6.0, 6.0), (7.0, 21.0), (17.0, 21.0), (18.0, 6.0)]),
            line(&[(10.0, 10.0), (10.0, 17.0)]),
            line(&[(14.0, 10.0), (14.0, 17.0)]),
        ],
        Icon::Eye => vec![
            closed(&[
                (2.0, 12.0),
                (6.0, 7.0),
                (12.0, 5.0),
                (18.0, 7.0),
                (22.0, 12.0),
                (18.0, 17.0),
                (12.0, 19.0),
                (6.0, 17.0),
            ]),
            circle(12.0, 12.0, 3.0),
        ],
        Icon::External => vec![
            line(&[
                (18.0, 13.0),
                (18.0, 20.0),
                (4.0, 20.0),
                (4.0, 6.0),
                (11.0, 6.0),
            ]),
            line(&[(14.0, 4.0), (20.0, 4.0), (20.0, 10.0)]),
            line(&[(10.0, 14.0), (20.0, 4.0)]),
        ],
        Icon::Qr => vec![
            rr(3.0, 3.0, 7.0, 7.0, 1.0),
            rr(14.0, 3.0, 7.0, 7.0, 1.0),
            rr(3.0, 14.0, 7.0, 7.0, 1.0),
            dot(6.5, 6.5, 1.3),
            dot(17.5, 6.5, 1.3),
            dot(6.5, 17.5, 1.3),
            line(&[(14.0, 14.0), (14.0, 17.0)]),
            line(&[(17.5, 14.0), (21.0, 14.0)]),
            line(&[(17.5, 17.5), (17.5, 21.0), (21.0, 21.0)]),
        ],
        Icon::StackV => vec![rr(5.0, 3.0, 14.0, 8.0, 2.0), rr(5.0, 13.0, 14.0, 8.0, 2.0)],
        Icon::StackH => vec![rr(3.0, 5.0, 8.0, 14.0, 2.0), rr(13.0, 5.0, 8.0, 14.0, 2.0)],
        Icon::Document => vec![
            closed(&[
                (5.0, 3.0),
                (14.0, 3.0),
                (19.0, 8.0),
                (19.0, 21.0),
                (5.0, 21.0),
            ]),
            line(&[(14.0, 3.0), (14.0, 8.0), (19.0, 8.0)]),
            line(&[(8.0, 13.0), (16.0, 13.0)]),
            line(&[(8.0, 17.0), (14.0, 17.0)]),
        ],
        Icon::Search => vec![circle(10.5, 10.5, 6.5), line(&[(15.5, 15.5), (20.5, 20.5)])],
        Icon::Select => vec![fill(&[
            (5.0, 3.0),
            (5.0, 19.0),
            (9.5, 14.5),
            (13.0, 21.0),
            (15.5, 20.0),
            (12.0, 13.5),
            (18.0, 13.5),
        ])],
        Icon::Arrow => vec![
            line(&[(4.0, 20.0), (18.0, 6.0)]),
            fill(&[(20.0, 4.0), (19.5, 12.0), (12.0, 4.5)]),
        ],
        Icon::Line => vec![line(&[(4.0, 20.0), (20.0, 4.0)])],
        Icon::Rect => vec![rr(3.5, 5.5, 17.0, 13.0, 1.0)],
        Icon::RoundRect => vec![rr(3.5, 5.5, 17.0, 13.0, 4.5)],
        Icon::Callout => vec![
            rr(3.0, 4.0, 18.0, 11.0, 3.0),
            line(&[(8.0, 15.0), (6.5, 20.5), (12.0, 15.0)]),
        ],
        Icon::Magnify => vec![
            circle(10.0, 10.0, 6.5),
            line(&[(14.8, 14.8), (20.5, 20.5)]),
            line(&[(7.0, 10.0), (13.0, 10.0)]),
            line(&[(10.0, 7.0), (10.0, 13.0)]),
        ],
        Icon::Spotlight => vec![
            rr(2.5, 4.5, 19.0, 15.0, 1.0),
            Shape::ellipse_stroke(p(12.0, 12.0), Vec2::new(5.0, 3.8) * s, st),
            line(&[(4.5, 7.0), (7.0, 9.5)]),
            line(&[(19.5, 17.0), (17.0, 14.5)]),
        ],
        Icon::SoftBlur => vec![
            circle(12.0, 12.0, 8.0),
            Shape::circle_filled(p(12.0, 12.0), 5.0 * s, color.gamma_multiply(0.35)),
            Shape::circle_filled(p(12.0, 12.0), 2.5 * s, color.gamma_multiply(0.7)),
        ],
        Icon::Marker => vec![
            closed(&[(13.0, 3.5), (20.5, 11.0), (13.5, 18.0), (6.0, 10.5)]),
            line(&[(6.0, 10.5), (4.0, 17.0), (7.0, 20.0), (13.5, 18.0)]),
            Shape::line_segment(
                [p(3.0, 21.5), p(21.0, 21.5)],
                Stroke::new(3.0 * s, color.gamma_multiply(0.6)),
            ),
        ],
        Icon::Explorer => vec![
            closed(&[
                (3.0, 6.0),
                (9.0, 6.0),
                (11.0, 8.0),
                (21.0, 8.0),
                (21.0, 19.0),
                (3.0, 19.0),
            ]),
            circle(13.0, 13.5, 3.0),
            line(&[(15.2, 15.7), (17.8, 18.3)]),
        ],
        Icon::Undock => vec![
            rr(3.0, 7.0, 13.0, 13.0, 2.0),
            line(&[(12.0, 12.0), (20.0, 4.0)]),
            line(&[(14.5, 4.0), (20.0, 4.0), (20.0, 9.5)]),
        ],
        Icon::Prev => vec![line(&[(15.0, 5.0), (8.0, 12.0), (15.0, 19.0)])],
        Icon::Next => vec![line(&[(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)])],
        Icon::Video => vec![
            rr(2.5, 5.0, 19.0, 14.0, 2.5),
            Shape::convex_polygon(
                vec![p(10.0, 8.5), p(15.5, 12.0), p(10.0, 15.5)],
                color,
                Stroke::NONE,
            ),
        ],
        Icon::Brace => vec![line(&[
            (15.0, 3.0),
            (12.0, 4.0),
            (11.0, 7.0),
            (11.0, 10.0),
            (9.5, 11.5),
            (7.0, 12.0),
            (9.5, 12.5),
            (11.0, 14.0),
            (11.0, 17.0),
            (12.0, 20.0),
            (15.0, 21.0),
        ])],
        Icon::Print => vec![
            line(&[(7.0, 9.0), (7.0, 3.0), (17.0, 3.0), (17.0, 9.0)]),
            rr(3.0, 9.0, 18.0, 8.0, 2.0),
            rr(7.0, 14.0, 10.0, 7.0, 1.0),
        ],
        Icon::Dock => vec![
            rr(3.0, 3.0, 18.0, 18.0, 2.0),
            line(&[(8.0, 8.0), (16.0, 16.0)]),
            line(&[(16.0, 10.5), (16.0, 16.0), (10.5, 16.0)]),
        ],
        Icon::Ellipse => vec![Shape::ellipse_stroke(
            p(12.0, 12.0),
            Vec2::new(9.0, 7.0) * s,
            st,
        )],
        Icon::Text => vec![
            line(&[(5.0, 6.0), (5.0, 4.0), (19.0, 4.0), (19.0, 6.0)]),
            line(&[(12.0, 4.0), (12.0, 20.0)]),
            line(&[(9.0, 20.0), (15.0, 20.0)]),
        ],
        Icon::Step => vec![
            circle(12.0, 12.0, 8.5),
            line(&[(10.5, 9.0), (12.5, 7.5), (12.5, 16.5)]),
            line(&[(10.0, 16.5), (15.0, 16.5)]),
        ],
        Icon::Highlight => vec![
            closed(&[(14.0, 3.0), (21.0, 10.0), (12.0, 19.0), (5.0, 12.0)]),
            line(&[(5.0, 12.0), (3.0, 19.0), (6.0, 21.0), (12.0, 19.0)]),
        ],
        Icon::Blur => {
            let mut v = Vec::new();
            for (i, y) in [5.0, 10.0, 15.0].iter().enumerate() {
                for (j, x) in [5.0, 10.0, 15.0].iter().enumerate() {
                    let c = if (i + j) % 2 == 0 {
                        color
                    } else {
                        color.gamma_multiply(0.45)
                    };
                    v.push(Shape::rect_filled(
                        Rect::from_min_size(p(*x, *y), Vec2::splat(4.2 * s)),
                        0.8 * s,
                        c,
                    ));
                }
            }
            v
        }
        Icon::Pen => vec![line(&[
            (3.0, 17.0),
            (6.0, 12.0),
            (9.0, 15.0),
            (12.0, 8.0),
            (15.0, 13.0),
            (18.0, 6.0),
            (21.0, 9.0),
        ])],
        Icon::Crop => vec![
            line(&[(6.0, 2.0), (6.0, 18.0), (22.0, 18.0)]),
            line(&[(2.0, 6.0), (18.0, 6.0), (18.0, 22.0)]),
        ],
        Icon::Undo => vec![
            line(&[(8.0, 5.0), (4.0, 9.0), (8.0, 13.0)]),
            line(&[
                (4.0, 9.0),
                (15.0, 9.0),
                (19.0, 13.0),
                (19.0, 16.0),
                (15.0, 20.0),
                (9.0, 20.0),
            ]),
        ],
        Icon::Redo => vec![
            line(&[(16.0, 5.0), (20.0, 9.0), (16.0, 13.0)]),
            line(&[
                (20.0, 9.0),
                (9.0, 9.0),
                (5.0, 13.0),
                (5.0, 16.0),
                (9.0, 20.0),
                (15.0, 20.0),
            ]),
        ],
        Icon::Close => vec![
            line(&[(6.0, 6.0), (18.0, 18.0)]),
            line(&[(18.0, 6.0), (6.0, 18.0)]),
        ],
        Icon::Check => vec![line(&[(4.5, 12.5), (9.5, 17.5), (19.5, 6.5)])],
        Icon::Fit => vec![
            line(&[(3.0, 8.0), (3.0, 3.0), (8.0, 3.0)]),
            line(&[(16.0, 3.0), (21.0, 3.0), (21.0, 8.0)]),
            line(&[(21.0, 16.0), (21.0, 21.0), (16.0, 21.0)]),
            line(&[(8.0, 21.0), (3.0, 21.0), (3.0, 16.0)]),
            rr(8.0, 8.0, 8.0, 8.0, 1.0),
        ],
        Icon::ZoomIn => vec![
            circle(10.5, 10.5, 6.5),
            line(&[(15.5, 15.5), (20.5, 20.5)]),
            line(&[(8.0, 10.5), (13.0, 10.5)]),
            line(&[(10.5, 8.0), (10.5, 13.0)]),
        ],
        Icon::ZoomOut => vec![
            circle(10.5, 10.5, 6.5),
            line(&[(15.5, 15.5), (20.5, 20.5)]),
            line(&[(8.0, 10.5), (13.0, 10.5)]),
        ],
        Icon::Images => vec![
            rr(3.0, 5.0, 18.0, 14.0, 2.0),
            circle(8.5, 10.0, 1.8),
            line(&[
                (3.5, 17.0),
                (9.0, 12.5),
                (13.0, 15.5),
                (16.0, 13.0),
                (20.5, 16.5),
            ]),
        ],
        Icon::Spark => vec![fill(&[
            (12.0, 2.0),
            (14.0, 10.0),
            (22.0, 12.0),
            (14.0, 14.0),
            (12.0, 22.0),
            (10.0, 14.0),
            (2.0, 12.0),
            (10.0, 10.0),
        ])],
    };
    painter.extend(shapes);
}

/// Helper: icon centered in a square of edge length `size` around `center`.
pub fn paint_at(painter: &egui::Painter, center: Pos2, size: f32, icon: Icon, color: Color32) {
    paint(
        painter,
        Rect::from_center_size(center, Vec2::splat(size)),
        icon,
        color,
    );
}
