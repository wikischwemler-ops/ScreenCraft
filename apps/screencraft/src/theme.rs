//! Design system: colors, fonts, basic shapes.
//!
//! Six colour themes, three looks of known editors, six from GitCraft, each light and dark,
//! Arctic with its own shapes, Flow with its own motion, and the orange look of ScreenCraft
//! itself. All building blocks of the UI take their colors from here so the look stays consistent.

use crate::egui::{
    self, epaint, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Pos2, Rect,
    Stroke, Vec2,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::palette;

/// Colours of one look.
#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    panel: Color32,
    surface: Color32,
    surface_hi: Color32,
    hover: Color32,
    border: Color32,
    text: Color32,
    muted: Color32,
    faint: Color32,
    accent: Color32,
    accent_2: Color32,
    accent_fill: Color32,
    on_accent: Color32,
    success: Color32,
    danger: Color32,
}

/// Light: soft, slightly dimmed surfaces on grey (easier on the eyes than pure
/// white), one warm accent.
const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(190, 193, 198),
    panel: Color32::from_rgb(204, 207, 212),
    surface: Color32::from_rgb(216, 218, 222),
    surface_hi: Color32::from_rgb(206, 209, 214),
    hover: Color32::from_rgb(198, 201, 207),
    border: Color32::from_rgb(178, 182, 189),
    text: Color32::from_rgb(22, 24, 28),
    muted: Color32::from_rgb(78, 84, 96),
    faint: Color32::from_rgb(112, 117, 128),
    accent: Color32::from_rgb(234, 96, 24),
    accent_2: Color32::from_rgb(245, 140, 60),
    accent_fill: Color32::from_rgb(234, 96, 24),
    on_accent: Color32::WHITE,
    success: Color32::from_rgb(22, 150, 80),
    danger: Color32::from_rgb(215, 45, 45),
};

/// Dark: neutral graphite without a blue cast, same warm accent.
const DARK: Palette = Palette {
    bg: Color32::from_rgb(22, 22, 24),
    panel: Color32::from_rgb(30, 30, 33),
    surface: Color32::from_rgb(38, 38, 42),
    surface_hi: Color32::from_rgb(48, 48, 53),
    hover: Color32::from_rgb(58, 58, 64),
    border: Color32::from_rgb(60, 60, 66),
    text: Color32::from_rgb(236, 236, 238),
    muted: Color32::from_rgb(162, 162, 170),
    faint: Color32::from_rgb(116, 116, 124),
    accent: Color32::from_rgb(244, 120, 40),
    accent_2: Color32::from_rgb(250, 160, 80),
    accent_fill: Color32::from_rgb(244, 120, 40),
    on_accent: Color32::WHITE,
    success: Color32::from_rgb(60, 200, 130),
    danger: Color32::from_rgb(240, 110, 110),
};

static IS_DARK: AtomicBool = AtomicBool::new(false);

/// The orange look of ScreenCraft itself instead of one of the themes in `palette`.
static OWN: AtomicBool = AtomicBool::new(false);
pub const OWN_ID: &str = "screencraft";

fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn pal() -> Palette {
    if OWN.load(Ordering::Relaxed) {
        return if is_dark() { DARK } else { LIGHT };
    }
    let mix = |a: u32, b: u32, t: f32| lerp_color(rgb(a), rgb(b), t);
    Palette {
        bg: rgb(palette::bg()),
        panel: rgb(palette::header()),
        surface: rgb(palette::surface()),
        surface_hi: rgb(palette::surface2()),
        hover: mix(palette::surface2(), palette::line(), 0.8),
        border: rgb(palette::line()),
        text: rgb(palette::text()),
        muted: rgb(palette::muted()),
        faint: mix(palette::surface(), palette::muted(), 0.75),
        accent: rgb(palette::accent()),
        // no gradients or lighter tones in the Arctic theme
        accent_2: mix(
            palette::accent(),
            0xFF_FFFF,
            if is_arctic() { 0.0 } else { 0.18 },
        ),
        accent_fill: rgb(palette::accent_fill()),
        on_accent: rgb(palette::on_accent_fill()),
        success: rgb(palette::ok()),
        danger: rgb(palette::danger()),
    }
}

pub fn is_dark() -> bool {
    IS_DARK.load(Ordering::Relaxed)
}

/// The Arctic theme: flat, soft shadows, round buttons, plain switches.
pub fn is_arctic() -> bool {
    !OWN.load(Ordering::Relaxed) && palette::is_arctic()
}

/// The Flow look: small corners, and things glide to their place.
pub fn is_flow() -> bool {
    !OWN.load(Ordering::Relaxed) && palette::is_flow()
}

pub fn bg() -> Color32 {
    pal().bg
}
pub fn panel() -> Color32 {
    pal().panel
}
pub fn surface() -> Color32 {
    pal().surface
}
pub fn surface_hi() -> Color32 {
    pal().surface_hi
}
pub fn border() -> Color32 {
    pal().border
}
pub fn text() -> Color32 {
    pal().text
}
pub fn muted() -> Color32 {
    pal().muted
}
pub fn faint() -> Color32 {
    pal().faint
}
pub fn accent() -> Color32 {
    pal().accent
}
/// Top and bottom colour of the program icon, the same for light and dark.
pub fn icon_colors() -> [Color32; 2] {
    if OWN.load(Ordering::Relaxed) {
        return [rgb(0xF7923E), rgb(0xE25210)];
    }
    let c = rgb(palette::icon_fill());
    [lerp_color(c, Color32::WHITE, 0.18), c]
}
/// Filled buttons and marks that carry [`on_accent`].
pub fn accent_fill() -> Color32 {
    pal().accent_fill
}
/// The other end of a gradient that starts with [`accent_fill`].
pub fn accent_fill_2() -> Color32 {
    let p = pal();
    if is_arctic() {
        p.accent_fill
    } else {
        p.accent_2
    }
}
/// A filled button under the pointer.
pub fn accent_fill_hover(hover: f32) -> Color32 {
    let p = pal();
    if is_arctic() {
        lerp_color(p.accent_fill, Color32::BLACK, hover * 0.12)
    } else {
        lerp_color(p.accent, p.accent_2, hover * 0.6)
    }
}
/// Text and symbols on [`accent_fill`].
pub fn on_accent() -> Color32 {
    pal().on_accent
}
pub fn accent_2() -> Color32 {
    pal().accent_2
}
pub fn success() -> Color32 {
    pal().success
}
pub fn danger() -> Color32 {
    pal().danger
}

pub const R_SM: u8 = 6;
pub const R_MD: u8 = 10;
pub const R_LG: u8 = 14;

/// Corners of a button of this height: fully round in the Arctic theme.
pub fn button_radius(height: f32) -> f32 {
    if is_arctic() {
        height / 2.0
    } else if is_flow() {
        5.0
    } else {
        f32::from(R_MD)
    }
}

/// Font sizes.
/// Smallest text size. Below it glyphs without hinting fall apart on screen.
const MIN_TEXT: f32 = 13.0;

/// Whole pixel sizes, at least [`MIN_TEXT`]: keeps small text clean.
fn text_size(size: f32) -> f32 {
    size.round().max(MIN_TEXT)
}

pub fn font(size: f32) -> FontId {
    FontId::proportional(text_size(size))
}

pub fn strong(size: f32) -> FontId {
    FontId::new(text_size(size), FontFamily::Name("strong".into()))
}

/// Adds Ctrl, Shift and Alt from Windows to this frame's input, so Ctrl+click,
/// Shift+click and shortcuts work in every window.
pub fn sync_modifiers(ctx: &egui::Context) {
    let (mut ctrl, mut shift, mut alt) = sc_platform::held_modifiers();
    // A quick Ctrl+click can be over before the frame runs: use the state that
    // came with this frame's mouse and key events too.
    ctx.input(|i| {
        for e in &i.events {
            let m = match e {
                egui::Event::PointerButton { modifiers, .. } => modifiers,
                egui::Event::Key { modifiers, .. } => modifiers,
                _ => continue,
            };
            ctrl |= m.ctrl || m.command;
            shift |= m.shift;
            alt |= m.alt;
        }
    });
    if ctrl || shift || alt {
        ctx.input_mut(|i| {
            i.modifiers.ctrl |= ctrl;
            i.modifiers.command |= ctrl;
            i.modifiers.shift |= shift;
            i.modifiers.alt |= alt;
        });
    }
}

/// Sets up fonts and colors. Uses the Windows system font Segoe UI if available.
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
    apply_look(ctx);
}

/// Takes over the look of the settings (also while running); tells if it changed.
pub fn follow(ctx: &egui::Context, cfg: &sc_core::config::Config) -> bool {
    let dark = if cfg.follow_windows {
        ctx.system_theme() == Some(egui::Theme::Dark)
    } else {
        cfg.dark_mode
    };
    let own = cfg.theme == OWN_ID;
    let now = (is_dark(), OWN.load(Ordering::Relaxed), palette::chosen());
    if now == (dark, own, palette::index(&cfg.theme)) {
        return false;
    }
    IS_DARK.store(dark, Ordering::Relaxed);
    OWN.store(own, Ordering::Relaxed);
    palette::choose(&cfg.theme, dark);
    apply_look(ctx);
    true
}

fn apply_look(ctx: &egui::Context) {
    let dark = is_dark();
    let p = pal();
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = p.panel;
    v.window_fill = p.surface;
    v.extreme_bg_color = p.bg;
    v.faint_bg_color = p.surface;
    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.accent_2;
    v.selection.bg_fill = p
        .accent
        // light text on a dark window needs a darker mark
        .gamma_multiply(match (is_arctic(), dark) {
            (true, _) => 0.28,
            (_, true) => 0.4,
            _ => 0.55,
        });
    v.selection.stroke = Stroke::new(1.0_f32, p.accent_2);
    v.window_corner_radius = CornerRadius::same(if is_flow() { 8 } else { R_LG });
    v.menu_corner_radius = CornerRadius::same(if is_flow() { 8 } else { R_MD });
    v.window_stroke = Stroke::new(1.0_f32, p.border);
    v.window_shadow = epaint::Shadow {
        offset: [0, 10],
        blur: 30,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 110 } else { 40 }),
    };
    v.popup_shadow = v.window_shadow;
    let w = &mut v.widgets;
    for (state, fill, stroke) in [
        (&mut w.noninteractive, p.surface, p.border),
        (&mut w.inactive, p.surface_hi, p.border),
        (&mut w.hovered, p.hover, p.faint),
        (&mut w.active, p.hover, p.accent),
        (&mut w.open, p.surface_hi, p.accent),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = Stroke::new(1.0_f32, stroke);
        state.corner_radius = CornerRadius::same(if is_arctic() || is_flow() {
            5
        } else {
            R_SM + 2
        });
        state.fg_stroke = Stroke::new(1.0_f32, p.text);
    }
    w.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.muted);
    if is_arctic() {
        // boxes to tick and slider rails: easy to see on the plain grey
        w.inactive.bg_fill = lerp_color(p.surface_hi, p.muted, 0.35);
    }
    ctx.set_visuals_of(egui::Theme::Light, v.clone());
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.all_styles_mut(|s| {
        s.spacing.button_padding = Vec2::new(12.0, 7.0);
        s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.slider_width = 140.0;
        // larger boxes to tick, so that they do not look like circles
        s.spacing.icon_width = if is_arctic() { 18.0 } else { 14.0 };
        s.text_styles.insert(egui::TextStyle::Body, font(14.0));
        s.text_styles.insert(egui::TextStyle::Button, font(14.0));
        s.text_styles.insert(egui::TextStyle::Small, font(13.0));
        s.text_styles.insert(egui::TextStyle::Heading, strong(22.0));
        s.animation_time = 0.14;
    });
}

/// Left-to-right gradient in a rounded rectangle.
pub fn gradient_rect(painter: &egui::Painter, rect: Rect, radius: f32, from: Color32, to: Color32) {
    let steps = 24;
    let mut mesh = epaint::Mesh::default();
    // middle: strip without rounding, edges: small circles for the corners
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

/// Soft shadow under a card.
pub fn shadow(painter: &egui::Painter, rect: Rect, radius: u8, strength: f32) {
    let depth = if is_arctic() { 0.4 } else { 1.0 };
    let s = epaint::Shadow {
        offset: [0, (4.0 + 6.0 * strength) as i8],
        blur: (12.0 + 18.0 * strength) as u8,
        spread: 0,
        color: Color32::from_black_alpha(((60.0 + 90.0 * strength) * depth) as u8),
    };
    painter.add(s.as_shape(rect, CornerRadius::same(radius)));
}

/// An entry of the menu "Design", drawn the same in all tools: a ring, with a dot when chosen.
pub fn design_mark(ui: &mut egui::Ui, on: bool, name: &str) -> egui::Response {
    ui.scope(|ui| {
        let ring = egui::Stroke::new(1.2_f32, ui.visuals().text_color().gamma_multiply(0.65));
        let dot = ui.visuals().hyperlink_color;
        let w = &mut ui.visuals_mut().widgets;
        for s in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active] {
            s.bg_fill = egui::Color32::TRANSPARENT;
            s.bg_stroke = ring;
        }
        let r = ui.radio(on, name);
        if on {
            let size = ui.spacing().icon_width;
            let middle = egui::pos2(r.rect.left() + size / 2.0, r.rect.center().y);
            ui.painter().circle_filled(middle, size / 4.0, dot);
        }
        r
    })
    .inner
}

/// The last entry of the menu "Design", plain like the others.
pub fn design_next(ui: &mut egui::Ui, name: &str) -> egui::Response {
    ui.scope(|ui| {
        let s = &mut ui.visuals_mut().widgets.inactive;
        s.weak_bg_fill = egui::Color32::TRANSPARENT;
        s.bg_stroke = egui::Stroke::NONE;
        let wide = egui::vec2(ui.available_width(), 0.0);
        ui.add(egui::Button::new(name).shortcut_text("F12").min_size(wide))
    })
    .inner
}
