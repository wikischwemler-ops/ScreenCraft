//! Video recording settings that do not depend on Windows: quality levels,
//! size presets and region arithmetic (VREQ-03, VREQ-07).

use crate::geometry::Rect;
use serde::{Deserialize, Serialize};

/// Quality level of a recording (VREQ-07).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    VeryLow,
    Low,
    #[default]
    Normal,
    High,
    VeryHigh,
    Maximum,
}

impl Quality {
    pub const ALL: [Quality; 6] = [
        Quality::VeryLow,
        Quality::Low,
        Quality::Normal,
        Quality::High,
        Quality::VeryHigh,
        Quality::Maximum,
    ];

    /// Name in the configuration file.
    pub fn key(self) -> &'static str {
        match self {
            Quality::VeryLow => "very_low",
            Quality::Low => "low",
            Quality::Normal => "normal",
            Quality::High => "high",
            Quality::VeryHigh => "very_high",
            Quality::Maximum => "maximum",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Quality::VeryLow => "Very low (12 fps)",
            Quality::Low => "Low (15 fps)",
            Quality::Normal => "Normal (30 fps)",
            Quality::High => "High (60 fps)",
            Quality::VeryHigh => "Very high (60 fps)",
            Quality::Maximum => "Maximum (60 fps, highest bitrate)",
        }
    }

    pub fn fps(self) -> u32 {
        match self {
            Quality::VeryLow => 12,
            Quality::Low => 15,
            Quality::Normal => 30,
            Quality::High | Quality::VeryHigh | Quality::Maximum => 60,
        }
    }

    /// Bits per pixel and frame; screen content compresses well.
    fn bits_per_pixel(self) -> f64 {
        match self {
            Quality::VeryLow => 0.05,
            Quality::Low => 0.06,
            Quality::Normal => 0.08,
            Quality::High => 0.08,
            Quality::VeryHigh => 0.12,
            Quality::Maximum => 0.2,
        }
    }

    /// Target bitrate in bits per second for a video of `w` × `h`.
    pub fn bitrate(self, w: u32, h: u32) -> u32 {
        let b = w as f64 * h as f64 * self.fps() as f64 * self.bits_per_pixel();
        b.clamp(500_000.0, 80_000_000.0) as u32
    }
}

/// Rounds a region down to even width and height, as the H.264 encoder needs.
/// The result is at least 2 × 2.
pub fn even_size(r: Rect) -> Rect {
    Rect::new(r.x, r.y, (r.w & !1).max(2), (r.h & !1).max(2))
}

/// A named entry of the size list (VREQ-03).
#[derive(Debug, Clone, PartialEq)]
pub struct SizePreset {
    pub label: String,
    pub w: u32,
    pub h: u32,
    /// Fixed position (a display or the whole desktop); `None` keeps the top left corner.
    pub at: Option<(i32, i32)>,
}

const FIXED: [(u32, u32, &str); 7] = [
    (640, 480, "VGA"),
    (800, 600, "SVGA"),
    (1024, 768, "XGA"),
    (1280, 720, "HD"),
    (1920, 1080, "Full HD"),
    (2560, 1440, "QHD"),
    (3840, 2160, "4K UHD"),
];

/// Size list: common sizes, each display, the whole desktop.
pub fn size_presets(displays: &[Rect]) -> Vec<SizePreset> {
    let mut out: Vec<SizePreset> = FIXED
        .iter()
        .map(|&(w, h, name)| SizePreset {
            label: format!("{w} × {h} ({name})"),
            w,
            h,
            at: None,
        })
        .collect();
    for (i, d) in displays.iter().enumerate() {
        out.push(SizePreset {
            label: format!("{} × {} : Display {}", d.w, d.h, i + 1),
            w: d.w,
            h: d.h,
            at: Some((d.x, d.y)),
        });
    }
    if displays.len() > 1 {
        let all = bounds(displays);
        out.push(SizePreset {
            label: format!("{} × {} : Whole desktop", all.w, all.h),
            w: all.w,
            h: all.h,
            at: Some((all.x, all.y)),
        });
    }
    out
}

/// Bounding box of several rectangles.
pub fn bounds(rects: &[Rect]) -> Rect {
    let Some(first) = rects.first() else {
        return Rect::new(0, 0, 0, 0);
    };
    let (mut l, mut t) = (first.x, first.y);
    let (mut r, mut b) = (first.x + first.w as i32, first.y + first.h as i32);
    for q in &rects[1..] {
        l = l.min(q.x);
        t = t.min(q.y);
        r = r.max(q.x + q.w as i32);
        b = b.max(q.y + q.h as i32);
    }
    Rect::new(l, t, (r - l) as u32, (b - t) as u32)
}

/// Applies a size preset to a region: the top left corner stays unless the
/// preset has a fixed position; the result is kept inside `desktop`.
pub fn apply_preset(region: Rect, p: &SizePreset, desktop: Rect) -> Rect {
    let w = p.w.min(desktop.w);
    let h = p.h.min(desktop.h);
    let (x, y) = p.at.unwrap_or((region.x, region.y));
    let x = x.clamp(desktop.x, desktop.x + (desktop.w - w) as i32);
    let y = y.clamp(desktop.y, desktop.y + (desktop.h - h) as i32);
    Rect::new(x, y, w, h)
}

/// Formats a duration as `0:00:00` (VREQ-03).
pub fn clock(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quality_table() {
        assert_eq!(Quality::default().fps(), 30);
        assert_eq!(Quality::VeryLow.fps(), 12);
        assert_eq!(Quality::Maximum.fps(), 60);
        let hd = Quality::Normal.bitrate(1920, 1080);
        assert!((4_000_000..6_000_000).contains(&hd), "{hd}");
        assert_eq!(Quality::VeryLow.bitrate(10, 10), 500_000);
        assert!(Quality::Maximum.bitrate(1920, 1080) > Quality::VeryHigh.bitrate(1920, 1080));
    }

    #[test]
    fn even_sizes() {
        assert_eq!(
            even_size(Rect::new(5, 6, 553, 441)),
            Rect::new(5, 6, 552, 440)
        );
        assert_eq!(even_size(Rect::new(0, 0, 1, 1)), Rect::new(0, 0, 2, 2));
    }

    #[test]
    fn presets_and_apply() {
        let d = [Rect::new(0, 0, 1920, 1200), Rect::new(1920, 0, 1920, 1200)];
        let p = size_presets(&d);
        assert_eq!(p.len(), 7 + 2 + 1);
        assert_eq!(p[0].label, "640 × 480 (VGA)");
        assert_eq!(p.last().unwrap().w, 3840);
        let desktop = bounds(&d);
        // top left corner stays
        let r = apply_preset(Rect::new(480, 300, 553, 442), &p[0], desktop);
        assert_eq!(r, Rect::new(480, 300, 640, 480));
        // pushed back inside the desktop
        let r = apply_preset(Rect::new(3500, 1000, 100, 100), &p[0], desktop);
        assert_eq!(r, Rect::new(3200, 720, 640, 480));
        // 4K is larger than the desktop height: clamped
        let r = apply_preset(Rect::new(0, 0, 10, 10), &p[6], desktop);
        assert_eq!((r.w, r.h), (3840, 1200));
        // a display preset jumps to the display
        let r = apply_preset(Rect::new(10, 10, 10, 10), &p[8], desktop);
        assert_eq!(r, Rect::new(1920, 0, 1920, 1200));
    }

    #[test]
    fn clock_format() {
        assert_eq!(clock(0.0), "0:00:00");
        assert_eq!(clock(65.9), "0:01:05");
        assert_eq!(clock(3725.0), "1:02:05");
    }
}
