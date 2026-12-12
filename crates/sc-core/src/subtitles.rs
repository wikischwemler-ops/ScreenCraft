//! Subtitles for videos: text shown from one time to another. Stored next to the
//! video as a SubRip file (`video.srt`) and burned into the picture when a video
//! is saved as MP4 or GIF.

use ab_glyph::{Font, PxScale, ScaleFont};
use image::RgbaImage;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    /// Seconds.
    pub start: f64,
    pub end: f64,
    pub text: String,
    /// Centre of the text as a share of the picture width (0 left, 1 right).
    pub x: f32,
    /// Centre of the text as a share of the picture height (0 top, 1 bottom).
    pub y: f32,
    /// Text size relative to the normal size.
    pub scale: f32,
}

pub const DEFAULT_X: f32 = 0.5;
pub const DEFAULT_Y: f32 = 0.88;

impl Cue {
    pub fn new(start: f64, end: f64, text: impl Into<String>) -> Self {
        Self {
            start,
            end,
            text: text.into(),
            x: DEFAULT_X,
            y: DEFAULT_Y,
            scale: 1.0,
        }
    }

    fn placed(&self) -> bool {
        (self.x - DEFAULT_X).abs() > 1e-3
            || (self.y - DEFAULT_Y).abs() > 1e-3
            || (self.scale - 1.0).abs() > 1e-3
    }
}

/// Position and size travel in a tag in front of the text, `{\sc x=0.50 y=0.10 s=1.50}`.
/// Players that know override tags in braces skip it.
fn style_tag(c: &Cue) -> String {
    format!("{{\\sc x={:.3} y={:.3} s={:.2}}}", c.x, c.y, c.scale)
}

fn parse_style(text: &str) -> (Option<(f32, f32, f32)>, &str) {
    let Some(rest) = text.strip_prefix("{\\sc ") else {
        return (None, text);
    };
    let Some((tag, body)) = rest.split_once('}') else {
        return (None, text);
    };
    let (mut x, mut y, mut s) = (DEFAULT_X, DEFAULT_Y, 1.0);
    for part in tag.split_whitespace() {
        if let Some((k, v)) = part.split_once('=') {
            if let Ok(v) = v.parse::<f32>() {
                match k {
                    "x" => x = v.clamp(0.0, 1.0),
                    "y" => y = v.clamp(0.0, 1.0),
                    "s" => s = v.clamp(0.3, 4.0),
                    _ => {}
                }
            }
        }
    }
    (Some((x, y, s)), body)
}

/// The subtitle file that belongs to a video.
pub fn sidecar(video: &Path) -> PathBuf {
    video.with_extension("srt")
}

/// Loads the subtitles of a video; none if there is no file.
pub fn load(video: &Path) -> Vec<Cue> {
    std::fs::read_to_string(sidecar(video))
        .map(|t| parse_srt(&t))
        .unwrap_or_default()
}

/// Saves the subtitles next to the video; removes the file when there are none.
pub fn save(video: &Path, cues: &[Cue]) -> std::io::Result<()> {
    let path = sidecar(video);
    if cues.is_empty() {
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        std::fs::write(path, to_srt(cues))
    }
}

/// `00:00:14,151` style time.
pub fn srt_time(secs: f64) -> String {
    let ms = (secs.max(0.0) * 1000.0).round() as u64;
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

fn parse_time(s: &str) -> Option<f64> {
    let s = s.trim().replace(',', ".");
    let mut parts = s.split(':');
    let h: f64 = parts.next()?.parse().ok()?;
    let m: f64 = parts.next()?.parse().ok()?;
    let sec: f64 = parts.next()?.parse().ok()?;
    Some(h * 3600.0 + m * 60.0 + sec)
}

pub fn to_srt(cues: &[Cue]) -> String {
    let mut sorted: Vec<&Cue> = cues.iter().collect();
    sorted.sort_by(|a, b| a.start.total_cmp(&b.start));
    let mut out = String::new();
    for (i, c) in sorted.iter().enumerate() {
        let tag = if c.placed() {
            style_tag(c)
        } else {
            String::new()
        };
        out.push_str(&format!(
            "{}\n{} --> {}\n{}{}\n\n",
            i + 1,
            srt_time(c.start),
            srt_time(c.end),
            tag,
            c.text.trim_end()
        ));
    }
    out
}

pub fn parse_srt(text: &str) -> Vec<Cue> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let mut out = Vec::new();
    for block in text.split("\n\n") {
        let mut lines = block.lines().filter(|l| !l.trim().is_empty()).peekable();
        // optional number
        if lines.peek().is_some_and(|l| !l.contains("-->")) {
            lines.next();
        }
        let Some(times) = lines.next() else { continue };
        let Some((a, b)) = times.split_once("-->") else {
            continue;
        };
        let (Some(start), Some(end)) = (parse_time(a), parse_time(b)) else {
            continue;
        };
        let body: Vec<&str> = lines.collect();
        let joined = body.join("\n");
        let (style, text) = parse_style(&joined);
        let mut cue = Cue::new(start, end, text);
        if let Some((x, y, s)) = style {
            (cue.x, cue.y, cue.scale) = (x, y, s);
        }
        out.push(cue);
    }
    out
}

/// Indexes of the subtitles shown at `t` seconds.
pub fn shown(cues: &[Cue], t: f64) -> Vec<usize> {
    cues.iter()
        .enumerate()
        .filter(|(_, c)| c.start <= t && t < c.end && !c.text.trim().is_empty())
        .map(|(i, _)| i)
        .collect()
}

/// Burns every subtitle shown at `t`; false if there was none.
pub fn burn_all(img: &mut RgbaImage, cues: &[Cue], t: f64) -> bool {
    let list = shown(cues, t);
    for &i in &list {
        burn(img, &cues[i]);
    }
    !list.is_empty()
}

/// Top left corner of a `w` × `h` box centred at the subtitle's place, kept inside
/// a picture of `iw` × `ih`.
pub fn box_origin(c: &Cue, w: f32, h: f32, iw: f32, ih: f32) -> (f32, f32) {
    let x = (c.x * iw - w / 2.0).clamp(0.0, (iw - w).max(0.0));
    let y = (c.y * ih - h / 2.0).clamp(0.0, (ih - h).max(0.0));
    (x, y)
}

/// Font size for subtitles on a picture of this height.
pub fn font_size(height: u32) -> f32 {
    (height as f32 / 16.0).clamp(14.0, 56.0)
}

/// Draws the text at its place on a dark, half-transparent box.
pub fn burn(img: &mut RgbaImage, cue: &Cue) {
    let Some(font) = crate::render::font() else {
        return;
    };
    let text = cue.text.trim();
    let size = font_size(img.height()) * cue.scale;
    let scaled = font.as_scaled(PxScale::from(size));
    let line_h = scaled.height() + scaled.line_gap();
    let lines: Vec<&str> = text.lines().collect();
    let widths: Vec<f32> = lines
        .iter()
        .map(|l| {
            let mut w = 0.0;
            let mut prev = None;
            for ch in l.chars() {
                let g = scaled.glyph_id(ch);
                if let Some(p) = prev {
                    w += scaled.kern(p, g);
                }
                w += scaled.h_advance(g);
                prev = Some(g);
            }
            w
        })
        .collect();
    let text_w = widths.iter().cloned().fold(0.0, f32::max);
    let text_h = line_h * lines.len().max(1) as f32;
    let (iw, ih) = (img.width() as f32, img.height() as f32);
    let pad = size * 0.4;
    let box_w = (text_w + 2.0 * pad).min(iw);
    let box_h = text_h + pad;
    let (x0, y0) = box_origin(cue, box_w, box_h, iw, ih);
    // background
    for y in y0 as u32..((y0 + box_h) as u32).min(img.height()) {
        for x in x0 as u32..((x0 + box_w) as u32).min(img.width()) {
            let p = img.get_pixel_mut(x, y);
            for c in 0..3 {
                p[c] = (p[c] as f32 * 0.35) as u8;
            }
        }
    }
    // text
    for (i, line) in lines.iter().enumerate() {
        let mut caret = x0 + (box_w - widths[i]) / 2.0;
        let baseline = y0 + pad / 2.0 + scaled.ascent() + i as f32 * line_h;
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
            let b = outline.px_bounds();
            outline.draw(|gx, gy, cov| {
                let tx = b.min.x as i32 + gx as i32;
                let ty = b.min.y as i32 + gy as i32;
                if tx < 0 || ty < 0 || tx >= img.width() as i32 || ty >= img.height() as i32 {
                    return;
                }
                let p = img.get_pixel_mut(tx as u32, ty as u32);
                let a = cov.clamp(0.0, 1.0);
                for c in 0..3 {
                    p[c] = (255.0 * a + p[c] as f32 * (1.0 - a)).round() as u8;
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srt_round_trip() {
        let cues = vec![
            Cue {
                x: 0.25,
                y: 0.1,
                scale: 1.5,
                ..Cue::new(14.151, 16.151, "test here")
            },
            Cue::new(1.0, 2.5, "first\nsecond line"),
        ];
        let s = to_srt(&cues);
        assert!(s.starts_with("1\n00:00:01,000 --> 00:00:02,500\nfirst\nsecond line\n\n2\n"));
        let back = parse_srt(&s);
        assert_eq!(back.len(), 2);
        assert_eq!(back[0].text, "first\nsecond line");
        assert!((back[1].start - 14.151).abs() < 1e-9);
        assert_eq!(back[1].text, "test here");
        assert_eq!((back[1].x, back[1].y, back[1].scale), (0.25, 0.1, 1.5));
        assert_eq!(back[0].y, DEFAULT_Y);
        assert_eq!(srt_time(3723.5), "01:02:03,500");
    }

    #[test]
    fn active_cue() {
        let cues = parse_srt("1\r\n00:00:01,000 --> 00:00:02,000\r\nhello\r\n\r\n");
        assert_eq!(shown(&cues, 1.5), vec![0]);
        assert!(shown(&cues, 2.0).is_empty());
        assert!(shown(&cues, 0.5).is_empty());
    }

    #[test]
    fn burning_changes_the_bottom_only() {
        let mut img = RgbaImage::from_pixel(320, 180, image::Rgba([200, 200, 200, 255]));
        burn(&mut img, &Cue::new(0.0, 1.0, "Hello"));
        if crate::render::font().is_some() {
            assert_ne!(img.get_pixel(160, 165), &image::Rgba([200, 200, 200, 255]));
        }
        assert_eq!(img.get_pixel(5, 5), &image::Rgba([200, 200, 200, 255]));
    }
}
