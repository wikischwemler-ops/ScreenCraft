//! Designsystem: Farben, Schrift, Grundformen.
//!
//! Dunkles, ruhiges Grundthema mit einem Indigo-Cyan-Akzent. Alle Bausteine der
//! Oberfläche holen ihre Farben von hier, damit das Bild einheitlich bleibt.

use crate::egui::{
    self, epaint, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect,
    Stroke, Vec2,
};
use std::sync::Arc;

pub const BG: Color32 = Color32::from_rgb(13, 15, 20);
pub const PANEL: Color32 = Color32::from_rgb(19, 22, 29);
pub const SURFACE: Color32 = Color32::from_rgb(26, 30, 39);
pub const SURFACE_HI: Color32 = Color32::from_rgb(34, 39, 51);
pub const BORDER: Color32 = Color32::from_rgb(42, 48, 62);
pub const TEXT: Color32 = Color32::from_rgb(232, 235, 242);
pub const MUTED: Color32 = Color32::from_rgb(139, 147, 167);
pub const FAINT: Color32 = Color32::from_rgb(92, 100, 120);
pub const ACCENT: Color32 = Color32::from_rgb(99, 102, 241);
pub const ACCENT_2: Color32 = Color32::from_rgb(34, 211, 238);
pub const SUCCESS: Color32 = Color32::from_rgb(52, 211, 153);
pub const DANGER: Color32 = Color32::from_rgb(248, 113, 113);

pub const R_SM: u8 = 6;
pub const R_MD: u8 = 10;
pub const R_LG: u8 = 14;

/// Schriftgrößen.
pub fn font(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("strong".into()))
}

/// Richtet Schriften und Farben ein. Nutzt die Windows-Systemschrift Segoe UI, falls vorhanden.
pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let load = |names: &[&str]| {
        names
            .iter()
            .find_map(|n| std::fs::read(std::path::Path::new(&windir).join("Fonts").join(n)).ok())
    };
    if let Some(data) = load(&["segoeui.ttf"]) {
        fonts
            .font_data
            .insert("segoe".into(), Arc::new(FontData::from_owned(data)));
        if let Some(v) = fonts.families.get_mut(&FontFamily::Proportional) {
            v.insert(0, "segoe".into());
        }
    }
    let strong_name = if let Some(data) = load(&["seguisb.ttf", "segoeuib.ttf"]) {
        fonts
            .font_data
            .insert("segoe-strong".into(), Arc::new(FontData::from_owned(data)));
        "segoe-strong"
    } else {
        "segoe"
    };
    let mut strong_family = vec![strong_name.to_string()];
    strong_family.extend(
        fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default(),
    );
    fonts
        .families
        .insert(FontFamily::Name("strong".into()), strong_family);
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = SURFACE;
    v.extreme_bg_color = BG;
    v.faint_bg_color = SURFACE;
    v.override_text_color = Some(TEXT);
    v.hyperlink_color = ACCENT_2;
    v.selection.bg_fill = ACCENT.gamma_multiply(0.55);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT_2);
    v.window_corner_radius = CornerRadius::same(R_LG);
    v.menu_corner_radius = CornerRadius::same(R_MD);
    v.window_stroke = Stroke::new(1.0_f32, BORDER);
    v.window_shadow = epaint::Shadow {
        offset: [0, 10],
        blur: 30,
        spread: 0,
        color: Color32::from_black_alpha(110),
    };
    v.popup_shadow = v.window_shadow;
    let w = &mut v.widgets;
    for (state, fill, stroke) in [
        (&mut w.noninteractive, SURFACE, BORDER),
        (&mut w.inactive, SURFACE_HI, BORDER),
        (
            &mut w.hovered,
            Color32::from_rgb(44, 50, 66),
            Color32::from_rgb(70, 78, 98),
        ),
        (&mut w.active, Color32::from_rgb(52, 58, 76), ACCENT),
        (&mut w.open, SURFACE_HI, ACCENT),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0_f32, stroke);
        state.corner_radius = CornerRadius::same(R_SM + 2);
        state.fg_stroke = Stroke::new(1.0_f32, TEXT);
    }
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, MUTED);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.button_padding = Vec2::new(12.0, 7.0);
        s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.slider_width = 140.0;
        s.text_styles.insert(egui::TextStyle::Body, font(14.0));
        s.text_styles.insert(egui::TextStyle::Button, font(14.0));
        s.text_styles.insert(egui::TextStyle::Small, font(12.0));
        s.text_styles.insert(egui::TextStyle::Heading, strong(22.0));
        s.animation_time = 0.14;
    });
}

/// Farbverlauf von links nach rechts in einem abgerundeten Rechteck.
pub fn gradient_rect(painter: &egui::Painter, rect: Rect, radius: f32, from: Color32, to: Color32) {
    let steps = 24;
    let mut mesh = epaint::Mesh::default();
    // Mitte: Streifen ohne Rundung, Ränder: kleine Kreise für die Ecken
    let inner = rect.shrink2(Vec2::new(radius, 0.0));
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = egui::lerp(inner.left()..=inner.right(), t);
        let c = lerp_color(from, to, t);
        mesh.colored_vertex(Pos2::new(x, rect.top()), c);
        mesh.colored_vertex(Pos2::new(x, rect.bottom()), c);
        if i > 0 {
            let b = (i * 2) as u32;
            mesh.add_triangle(b - 2, b - 1, b);
            mesh.add_triangle(b - 1, b, b + 1);
        }
    }
    painter.add(mesh);
    let left = Rect::from_min_max(
        rect.min,
        Pos2::new(rect.left() + radius * 2.0, rect.bottom()),
    );
    let right = Rect::from_min_max(Pos2::new(rect.right() - radius * 2.0, rect.top()), rect.max);
    painter.rect_filled(left, radius, from);
    painter.rect_filled(right, radius, to);
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        l(a.r(), b.r()),
        l(a.g(), b.g()),
        l(a.b(), b.b()),
        l(a.a(), b.a()),
    )
}

/// Weicher Schatten unter einer Karte.
pub fn shadow(painter: &egui::Painter, rect: Rect, radius: u8, strength: f32) {
    let s = epaint::Shadow {
        offset: [0, (4.0 + 6.0 * strength) as i8],
        blur: (12.0 + 18.0 * strength) as u8,
        spread: 0,
        color: Color32::from_black_alpha((60.0 + 90.0 * strength) as u8),
    };
    painter.add(s.as_shape(rect, CornerRadius::same(radius)));
}
