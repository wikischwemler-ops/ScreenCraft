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
}

/// An object with style.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub shape: Shape,
    pub color: Color,
    pub width: f32,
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
            | Shape::Blur { a, b } => (*a, *b),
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
                (
                    Pt::new(center.x - r, center.y - r),
                    Pt::new(center.x + r, center.y + r),
                )
            }
            Shape::Freehand { points } => {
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
        (
            Pt::new(a.x.min(b.x) - pad, a.y.min(b.y) - pad),
            Pt::new(a.x.max(b.x) + pad, a.y.max(b.y) + pad),
        )
    }

    fn hit(&self, p: Pt) -> bool {
        let tol = self.width / 2.0 + 4.0;
        match &self.shape {
            Shape::Arrow { from, to } | Shape::Line { from, to } => {
                dist_to_segment(p, *from, *to) <= tol
            }
            Shape::Freehand { points } => points
                .windows(2)
                .any(|w| dist_to_segment(p, w[0], w[1]) <= tol),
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
            | Shape::Blur { a, b } => {
                mv(a);
                mv(b);
            }
            Shape::Text { pos, .. } => mv(pos),
            Shape::Step { center, .. } => mv(center),
            Shape::Freehand { points } => points.iter_mut().for_each(mv),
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
}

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
        let (lo, hi) = self.bounds();
        match self.shape {
            Shape::Rect { a, b }
            | Shape::Ellipse { a, b }
            | Shape::Highlight { a, b }
            | Shape::Blur { a, b } => (
                Pt::new(a.x.min(b.x), a.y.min(b.y)),
                Pt::new(a.x.max(b.x), a.y.max(b.y)),
            ),
            _ => (
                Pt::new(lo.x + pad, lo.y + pad),
                Pt::new(hi.x - pad, hi.y - pad),
            ),
        }
    }

    /// Grips shown on the selected object (image pixels).
    pub fn handles(&self) -> Vec<(Handle, Pt)> {
        match &self.shape {
            Shape::Arrow { from, to } | Shape::Line { from, to } => {
                vec![(Handle::End(0), *from), (Handle::End(1), *to)]
            }
            Shape::Step { .. } => Vec::new(),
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
        match (&mut out.shape, handle) {
            (Shape::Arrow { from, to } | Shape::Line { from, to }, Handle::End(i)) => {
                let p = if i == 0 { from } else { to };
                p.x += dx;
                p.y += dy;
            }
            (
                Shape::Rect { a, b }
                | Shape::Ellipse { a, b }
                | Shape::Highlight { a, b }
                | Shape::Blur { a, b },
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
            (Shape::Freehand { points }, Handle::Box(i)) => {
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
        self.next_id += 1;
        let id = self.next_id;
        self.items.push(Item {
            id,
            shape,
            color,
            width,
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
        let mut shape = item.clone();
        shape.translate(dx, dy);
        self.add(shape.shape, shape.color, shape.width)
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
}

#[derive(Serialize, Deserialize)]
struct ProjectFile {
    version: u32,
    width: u32,
    height: u32,
    annotations: Annotations,
}

impl Project {
    pub fn new(base: RgbaImage) -> Self {
        Self {
            base: Arc::new(base),
            annotations: Annotations::default(),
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

/// Renames the edit state along with the image.
pub fn rename_project_files(old: &Path, new: &Path) {
    if let (Some((o1, j1)), Some((o2, j2))) = (Project::paths_for(old), Project::paths_for(new)) {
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
        assert_eq!(item.handles().len(), 8);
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
