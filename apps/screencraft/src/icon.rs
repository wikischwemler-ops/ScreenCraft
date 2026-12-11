//! Own program icon, generated in code (no third-party graphics).

/// RGBA pixels of a square icon: warm orange rounded square with white viewfinder corners.
pub fn rgba(size: u32) -> Vec<u8> {
    let s = size as f32;
    let r = s * 0.22;
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            // distance to the rounded box for anti-aliasing
            let qx = (fx - s / 2.0).abs() - (s / 2.0 - r);
            let qy = (fy - s / 2.0).abs() - (s / 2.0 - r);
            let outside =
                (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r;
            let alpha = (0.5 - outside).clamp(0.0, 1.0);
            let t = fy / s;
            // orange gradient, the accent of the UI
            let mut c = [
                (247.0 - 21.0 * t) as u8,
                (146.0 - 64.0 * t) as u8,
                (62.0 - 46.0 * t) as u8,
            ];
            if corner(fx / s, fy / s) {
                c = [255, 255, 255];
            }
            out.extend_from_slice(&[c[0], c[1], c[2], (alpha * 255.0) as u8]);
        }
    }
    out
}

/// Viewfinder corners: four L-shaped angles and a dot in the middle.
fn corner(u: f32, v: f32) -> bool {
    let (a, b, t) = (0.22, 0.42, 0.075);
    let near = |p: f32, lo: f32| p >= lo && p <= lo + t;
    let inl = |p: f32| p >= a && p <= b;
    let inr = |p: f32| p >= 1.0 - b && p <= 1.0 - a;
    let lines = (near(u, a) || near(1.0 - u, a)) && (inl(v) || inr(v))
        || (near(v, a) || near(1.0 - v, a)) && (inl(u) || inr(u));
    let dot = (u - 0.5).powi(2) + (v - 0.5).powi(2) < 0.09f32.powi(2);
    lines || dot
}

/// Writes the icon in several sizes as .ico (for installer and shortcuts).
pub fn write_ico(path: &std::path::Path) -> anyhow::Result<()> {
    use image::codecs::ico::{IcoEncoder, IcoFrame};
    let frames = [16u32, 20, 24, 32, 40, 48, 64, 128, 256]
        .iter()
        .map(|&s| IcoFrame::as_png(&rgba(s), s, s, image::ExtendedColorType::Rgba8))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    IcoEncoder::new(std::fs::File::create(path)?).encode_images(&frames)?;
    Ok(())
}
