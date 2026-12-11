//! Rechtecke in Pixelkoordinaten.

use serde::{Deserialize, Serialize};

/// Achsenparalleles Rechteck mit Ursprung links oben.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }

    /// Rechteck aus zwei beliebigen Eckpunkten, unabhängig von der Zugrichtung.
    pub fn from_points(a: (i32, i32), b: (i32, i32)) -> Self {
        let x0 = a.0.min(b.0);
        let y0 = a.1.min(b.1);
        let x1 = a.0.max(b.0);
        let y1 = a.1.max(b.1);
        Self::new(x0, y0, (x1 - x0) as u32, (y1 - y0) as u32)
    }

    pub fn right(&self) -> i32 {
        self.x + self.w as i32
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.h as i32
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && py >= self.y && px < self.right() && py < self.bottom()
    }

    pub fn area(&self) -> u64 {
        u64::from(self.w) * u64::from(self.h)
    }

    /// Zu klein für eine Bereichsauswahl: gilt als Klick (REQ-04).
    pub fn is_tiny(&self) -> bool {
        self.w < 2 || self.h < 2
    }

    /// Schnittmenge, `None` wenn leer.
    pub fn intersect(&self, other: &Rect) -> Option<Rect> {
        let x0 = self.x.max(other.x);
        let y0 = self.y.max(other.y);
        let x1 = self.right().min(other.right());
        let y1 = self.bottom().min(other.bottom());
        (x1 > x0 && y1 > y0).then(|| Rect::new(x0, y0, (x1 - x0) as u32, (y1 - y0) as u32))
    }

    /// Verschiebt das Rechteck.
    pub fn offset(&self, dx: i32, dy: i32) -> Rect {
        Rect::new(self.x + dx, self.y + dy, self.w, self.h)
    }
}

/// Farbe als `#RRGGBB` (REQ-11).
pub fn color_hex(r: u8, g: u8, b: u8) -> String {
    format!("#{r:02X}{g:02X}{b:02X}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_points_normalisiert_jede_zugrichtung() {
        let r = Rect::from_points((50, 40), (10, 20));
        assert_eq!(r, Rect::new(10, 20, 40, 20));
        assert_eq!(Rect::from_points((10, 20), (50, 40)), r);
    }

    #[test]
    fn schnittmenge_begrenzt_auf_bildschirm() {
        let screen = Rect::new(0, 0, 1920, 1200);
        let sel = Rect::new(-10, 1100, 100, 200);
        assert_eq!(sel.intersect(&screen), Some(Rect::new(0, 1100, 90, 100)));
        assert_eq!(Rect::new(2000, 0, 5, 5).intersect(&screen), None);
    }

    #[test]
    fn winzige_auswahl_gilt_als_klick() {
        assert!(Rect::new(0, 0, 1, 50).is_tiny());
        assert!(!Rect::new(0, 0, 2, 2).is_tiny());
    }

    #[test]
    fn enthaelt_punkt_mit_halboffenem_rand() {
        let r = Rect::new(10, 10, 5, 5);
        assert!(r.contains(10, 10));
        assert!(r.contains(14, 14));
        assert!(!r.contains(15, 10));
    }

    #[test]
    fn farbe_als_hex() {
        assert_eq!(color_hex(255, 16, 0), "#FF1000");
    }
}
