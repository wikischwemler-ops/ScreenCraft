//! Own program icon, generated in code (no third-party graphics). Windows, taskbar and
//! notification area show it in the colour of the theme, and so do the shortcuts once the
//! theme is saved. The EXE and the installer stay orange.

use crate::egui::{Color32, IconData};
use std::sync::{Arc, Mutex};

/// Colours of the icon in the files: the orange of the program itself.
const FILE: [Color32; 2] = [
    Color32::from_rgb(247, 146, 62),
    Color32::from_rgb(226, 82, 16),
];

/// Pixels in the colour of the theme.
pub fn rgba(size: u32) -> Vec<u8> {
    draw(size, crate::theme::icon_colors())
}

/// Icon for a window. The same data until the colour changes: egui sends a new one to Windows.
pub fn data() -> Arc<IconData> {
    type Kept = Option<([Color32; 2], Arc<IconData>)>;
    static LAST: Mutex<Kept> = Mutex::new(None);
    let colors = crate::theme::icon_colors();
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((c, d)) = &*last {
        if *c == colors {
            return d.clone();
        }
    }
    let d = Arc::new(IconData {
        rgba: draw(64, colors),
        width: 64,
        height: 64,
    });
    *last = Some((colors, d.clone()));
    d
}

/// RGBA pixels of a square icon: rounded square with white viewfinder corners.
fn draw(size: u32, [top, bottom]: [Color32; 2]) -> Vec<u8> {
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
            let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t) as u8;
            let mut c = [
                mix(top.r(), bottom.r()),
                mix(top.g(), bottom.g()),
                mix(top.b(), bottom.b()),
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
    write_ico_in(path, FILE)
}

fn write_ico_in(path: &std::path::Path, colors: [Color32; 2]) -> anyhow::Result<()> {
    use image::codecs::ico::{IcoEncoder, IcoFrame};
    let frames = [16u32, 20, 24, 32, 40, 48, 64, 128, 256]
        .iter()
        .map(|&s| IcoFrame::as_png(&draw(s, colors), s, s, image::ExtendedColorType::Rgba8))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    IcoEncoder::new(std::fs::File::create(path)?).encode_images(&frames)?;
    Ok(())
}

/// Name of the icon file for these colours. Every colour has its own name, because Windows
/// keeps the picture of a file it knows.
fn file_name(colors: [Color32; 2]) -> String {
    if colors == FILE {
        return "screencraft.ico".into();
    }
    let hex = |c: Color32| format!("{:02x}{:02x}{:02x}", c.r(), c.g(), c.b());
    format!("icon-{}-{}.ico", hex(colors[0]), hex(colors[1]))
}

/// Shows the colours on the shortcuts to this program (Start menu, desktop, taskbar).
/// Runs in the background; the last call wins.
pub fn color_shortcuts(colors: [Color32; 2]) {
    static LAST: Mutex<Option<[Color32; 2]>> = Mutex::new(None);
    static BUSY: Mutex<()> = Mutex::new(());
    *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some(colors);
    std::thread::spawn(|| {
        let _one = BUSY.lock().unwrap_or_else(|e| e.into_inner());
        let Some(colors) = LAST.lock().unwrap_or_else(|e| e.into_inner()).take() else {
            return;
        };
        if let Err(e) = write_and_link(colors) {
            sc_platform::hotkeys::diag(format_args!("icon of the shortcuts: {e:#}"));
        }
    });
}

fn write_and_link(colors: [Color32; 2]) -> anyhow::Result<()> {
    let exe = std::env::current_exe()?;
    let Some(dir) = exe.parent() else {
        return Ok(());
    };
    let name = file_name(colors);
    let file = dir.join(&name);
    let mut found = false;
    sc_platform::shortcut::set_icon(&exe, &sc_platform::shortcut::folders(), || {
        found = true;
        if !file.exists() {
            let part = file.with_extension("part");
            write_ico_in(&part, colors)?;
            std::fs::rename(&part, &file)?;
        }
        Ok(file.clone())
    })?;
    if found {
        // no shortcut shows the icons of earlier themes any more
        for e in std::fs::read_dir(dir)?.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with("icon-") && n.ends_with(".ico") && n != name {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Orange is the file of the installer; every other theme has a file name of its own.
    #[test]
    fn every_theme_has_its_icon_file() {
        assert_eq!(file_name(FILE), "screencraft.ico");
        let ctx = crate::egui::Context::default();
        let mut names = std::collections::BTreeSet::new();
        for p in crate::palette::ALL {
            let cfg = sc_core::config::Config {
                theme: p.id.into(),
                ..Default::default()
            };
            crate::theme::follow(&ctx, &cfg);
            names.insert(file_name(crate::theme::icon_colors()));
        }
        assert!(!names.contains("screencraft.ico"));
        assert_eq!(names.len(), crate::palette::ALL.len(), "{names:?}");
        crate::theme::follow(&ctx, &Default::default());
    }
}
