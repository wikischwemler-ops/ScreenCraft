//! Annotationen und Bearbeitungsstand (REQ-18 bis REQ-21).

use crate::geometry::Rect;
use anyhow::{bail, Context, Result};
use image::RgbaImage;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Formatversion des Bearbeitungsstands.
pub const PROJECT_VERSION: u32 = 1;
/// Unterordner der Ablage für Bearbeitungsstände.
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

    /// Relative Helligkeit, 0 bis 1.
    pub fn luminance(&self) -> f32 {
        (0.2126 * f32::from(self.r) + 0.7152 * f32::from(self.g) + 0.0722 * f32::from(self.b))
            / 255.0
    }
}

/// Form eines Objekts. Koordinaten in Bildpixeln.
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

/// Ein Objekt mit Stil.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u64,
    pub shape: Shape,
    pub color: Color,
    pub width: f32,
}

/// Größe des Schrittnummer-Kreises für eine Strichstärke.
pub fn step_radius(width: f32) -> f32 {
    12.0 + width * 2.0
}

impl Item {
    /// Begrenzungsrechteck in Bildpixeln (für Auswahl und Treffertest).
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

    fn translate(&mut self, dx: f32, dy: f32) {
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

/// Objektliste eines Bilds.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Annotations {
    pub items: Vec<Item>,
    next_id: u64,
}

impl Annotations {
    /// Fügt ein Objekt hinzu und liefert seine ID.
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

    /// Oberstes Objekt am Punkt.
    pub fn hit_test(&self, p: Pt) -> Option<u64> {
        self.items.iter().rev().find(|i| i.hit(p)).map(|i| i.id)
    }

    pub fn translate(&mut self, id: u64, dx: f32, dy: f32) {
        if let Some(item) = self.get_mut(id) {
            item.translate(dx, dy);
        }
    }

    /// Nächste freie Schrittnummer (REQ-18).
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

/// Bild plus Annotationen: der vollständige Bearbeitungszustand.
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

    /// Beschneidet Bild und verschiebt Objekte, sodass sie an ihrer Bildposition bleiben (REQ-20).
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

    /// Pfade des Bearbeitungsstands zu einem Bild.
    pub fn paths_for(image_path: &Path) -> Option<(PathBuf, PathBuf)> {
        let dir = image_path.parent()?.join(PROJECT_DIR);
        let name = image_path.file_name()?.to_string_lossy().into_owned();
        Some((
            dir.join(format!("{name}.orig.png")),
            dir.join(format!("{name}.json")),
        ))
    }

    /// Öffnet ein Bild; liegt ein passender Bearbeitungsstand vor, werden die Objekte wieder änderbar.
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

    /// Schreibt Originalbild und Objekte neben das Bild (REQ-21).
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

/// Entfernt den Bearbeitungsstand zu einem Bild, falls vorhanden.
pub fn remove_project_files(image_path: &Path) {
    if let Some((orig, json)) = Project::paths_for(image_path) {
        let _ = std::fs::remove_file(orig);
        let _ = std::fs::remove_file(json);
    }
}

/// Benennt den Bearbeitungsstand mit um.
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

    fn img(w: u32, h: u32) -> RgbaImage {
        RgbaImage::from_fn(w, h, |x, y| image::Rgba([x as u8, y as u8, 0, 255]))
    }

    #[test]
    fn schrittnummern_zaehlen_weiter() {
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
    fn treffertest_findet_oberstes_objekt() {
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
    fn zuschneiden_behaelt_bildposition_der_objekte() {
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
    fn bearbeitungsstand_rundlauf() {
        let dir = std::env::temp_dir().join(format!("sc-project-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let image_path = dir.join("bild.png");
        img(40, 30).save(&image_path).unwrap();

        let mut p = Project::open(&image_path).unwrap();
        assert!(p.annotations.items.is_empty());
        p.annotations.add(
            Shape::Text {
                pos: Pt::new(3.0, 4.0),
                text: "Hallo".into(),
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
