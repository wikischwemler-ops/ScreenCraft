//! Reusable controls in ScreenCraft style.

use crate::egui::{
    self, Align2, Color32, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use crate::icons::{self, Icon};
use crate::theme;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

/// Square icon button with hover area and tooltip.
pub fn icon_button(ui: &mut Ui, icon: Icon, tip: &str, enabled: bool, active: bool) -> Response {
    let size = Vec2::splat(34.0);
    let (rect, resp) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let hover = ui
        .ctx()
        .animate_bool(resp.id.with("h"), enabled && resp.hovered());
    let p = ui.painter();
    let tinted = active && theme::is_arctic();
    if tinted {
        p.rect_filled(rect, theme::R_MD, theme::accent().gamma_multiply(0.16));
    } else if active {
        theme::gradient_rect(
            p,
            rect,
            theme::R_MD as f32,
            theme::accent(),
            theme::accent_2().gamma_multiply(0.9),
        );
    } else if hover > 0.0 {
        p.rect_filled(rect, theme::R_MD, theme::surface_hi().gamma_multiply(hover));
    }
    let color = if !enabled {
        theme::faint().gamma_multiply(0.6)
    } else if tinted {
        theme::accent()
    } else if active {
        theme::on_accent()
    } else {
        theme::lerp_color(theme::muted(), theme::text(), hover)
    };
    icons::paint_at(p, rect.center(), 20.0, icon, color);
    resp.on_hover_text(tip)
}

/// Button with icon and text.
pub fn button(ui: &mut Ui, icon: Option<Icon>, text: &str, kind: Kind, enabled: bool) -> Response {
    button_sized(ui, icon, text, kind, enabled, false, 0.0)
}

/// Button with icon and text; `small` makes it flat for tool bars, `min_width`
/// stretches it (the content stays centred).
pub fn button_sized(
    ui: &mut Ui,
    icon: Option<Icon>,
    text: &str,
    kind: Kind,
    enabled: bool,
    small: bool,
    min_width: f32,
) -> Response {
    let (font_size, height, pad, icon_size) = if small {
        (12.5, 28.0, 10.0, 16.0)
    } else {
        (14.0, 36.0, 14.0, 18.0)
    };
    let font = if kind == Kind::Primary {
        theme::strong(font_size)
    } else {
        theme::font(font_size)
    };
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER);
    let icon_w = if icon.is_some() { icon_size + 6.0 } else { 0.0 };
    let natural = galley.size().x + icon_w + 2.0 * pad;
    let size = Vec2::new(natural.max(min_width), height);
    let (rect, resp) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let hover = ui
        .ctx()
        .animate_bool(resp.id.with("h"), enabled && resp.hovered());
    let press = enabled && resp.is_pointer_button_down_on();
    let r = if press { rect.shrink(1.0) } else { rect };
    let p = ui.painter();
    let radius = theme::button_radius(height);
    let (fg, alpha) = if enabled {
        (theme::on_accent(), 1.0)
    } else {
        (theme::faint(), 0.45)
    };
    match kind {
        Kind::Primary => {
            if enabled && !small {
                theme::shadow(p, r, radius as u8, 0.2 + hover * 0.5);
            }
            // one calm accent colour, a little lighter on hover
            let fill = theme::accent_fill_hover(hover).gamma_multiply(alpha);
            p.rect_filled(r, radius, fill);
        }
        Kind::Secondary => {
            let fill = theme::lerp_color(theme::surface_hi(), theme::border(), hover * 0.7);
            p.rect(
                r,
                radius,
                fill,
                Stroke::new(1.0_f32, theme::border()),
                StrokeKind::Inside,
            );
        }
        Kind::Ghost => {
            if hover > 0.0 {
                p.rect_filled(r, radius, theme::surface_hi().gamma_multiply(hover));
            }
        }
        Kind::Danger => {
            let fill = theme::lerp_color(
                theme::surface_hi(),
                theme::danger().gamma_multiply(0.25),
                hover,
            );
            p.rect(
                r,
                radius,
                fill,
                Stroke::new(1.0_f32, theme::danger().gamma_multiply(0.4)),
                StrokeKind::Inside,
            );
        }
    }
    let text_color = match kind {
        Kind::Primary => fg,
        Kind::Danger if enabled => theme::danger(),
        _ if enabled => theme::lerp_color(theme::text().gamma_multiply(0.9), theme::text(), hover),
        _ => theme::faint(),
    };
    let mut x = r.left() + pad + (r.width() - natural).max(0.0) / 2.0;
    if let Some(i) = icon {
        icons::paint_at(
            p,
            Pos2::new(x + icon_size / 2.0, r.center().y),
            icon_size,
            i,
            text_color,
        );
        x += icon_w;
    }
    p.galley(
        Pos2::new(x, r.center().y - galley.size().y / 2.0),
        galley,
        text_color,
    );
    resp
}

/// Large capture tile for the sidebar.
pub fn capture_tile(
    ui: &mut Ui,
    icon: Icon,
    title: &str,
    shortcut: &str,
    primary: bool,
    compact: bool,
) -> Response {
    let w = ui.available_width();
    let h = if compact { 48.0 } else { 54.0 };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hover = ui.ctx().animate_bool(resp.id.with("h"), resp.hovered());
    let p = ui.painter();
    let r = rect.translate(Vec2::new(0.0, -2.0 * hover));
    if primary {
        theme::shadow(p, r, theme::R_LG, 0.35 + 0.4 * hover);
        theme::gradient_rect(
            p,
            r,
            theme::R_LG as f32,
            theme::accent_fill(),
            theme::accent_fill_2(),
        );
    } else {
        let fill = theme::lerp_color(theme::surface(), theme::surface_hi(), hover);
        p.rect(
            r,
            theme::R_LG,
            fill,
            Stroke::new(1.0_f32, theme::border()),
            StrokeKind::Inside,
        );
    }
    let fg = if primary {
        theme::on_accent()
    } else {
        theme::text()
    };
    if compact {
        icons::paint_at(p, r.center(), 22.0, icon, fg);
        return resp.on_hover_text(format!("{title}   {shortcut}"));
    }
    let chip = Rect::from_center_size(Pos2::new(r.left() + 28.0, r.center().y), Vec2::splat(34.0));
    p.rect_filled(
        chip,
        theme::R_MD,
        if primary {
            Color32::from_white_alpha(38)
        } else {
            theme::bg()
        },
    );
    icons::paint_at(p, chip.center(), 20.0, icon, fg);
    // title on top, shortcut small below: long shortcuts fit too
    let tx = chip.right() + 12.0;
    let (ty, sy) = if shortcut.is_empty() {
        (r.center().y, 0.0)
    } else {
        (r.center().y - 8.0, r.center().y + 10.0)
    };
    p.text(
        Pos2::new(tx, ty),
        Align2::LEFT_CENTER,
        title,
        theme::strong(14.0),
        fg,
    );
    if !shortcut.is_empty() {
        let max_w = r.right() - 10.0 - tx;
        let mut s = shortcut.replace("PrintScreen", "PrtSc");
        while s.len() > 3 && p.layout_no_wrap(s.clone(), theme::font(11.5), fg).size().x > max_w {
            s.pop();
        }
        p.text(
            Pos2::new(tx, sy),
            Align2::LEFT_CENTER,
            s,
            theme::font(11.5),
            fg.gamma_multiply(0.7),
        );
    }
    resp
}

/// Search field with magnifier icon.
pub fn search_field(ui: &mut Ui, text: &mut String, width: f32) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 36.0), Sense::hover());
    let p = ui.painter().clone();
    p.rect(
        rect,
        theme::R_MD,
        theme::bg(),
        Stroke::new(1.0_f32, theme::border()),
        StrokeKind::Inside,
    );
    icons::paint_at(
        &p,
        Pos2::new(rect.left() + 18.0, rect.center().y),
        16.0,
        Icon::Search,
        theme::muted(),
    );
    let inner = Rect::from_min_max(
        Pos2::new(rect.left() + 34.0, rect.top() + 4.0),
        Pos2::new(rect.right() - 8.0, rect.bottom() - 4.0),
    );
    let resp = ui.put(
        inner,
        egui::TextEdit::singleline(text)
            .frame(false)
            .hint_text(egui::RichText::new("Search captures …").color(theme::faint()))
            .vertical_align(egui::Align::Center),
    );
    let resp = resp.on_hover_text(
        "Plain text, wildcards (* any text, ? one character, e.g. *11_11*11-15*)\n\
         or a regular expression, e.g. /^SC_2026-12-\\d+/",
    );
    if resp.has_focus() {
        p.rect_stroke(
            rect,
            theme::R_MD,
            Stroke::new(1.5_f32, theme::accent()),
            StrokeKind::Inside,
        );
    }
    resp
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Error,
    Info,
}

struct Toast {
    text: String,
    kind: ToastKind,
    born: Instant,
}

/// Short notifications at the bottom right that disappear by themselves.
#[derive(Default)]
pub struct Toasts {
    list: Vec<Toast>,
}

impl Toasts {
    pub fn push(&mut self, text: impl Into<String>, kind: ToastKind) {
        self.list.push(Toast {
            text: text.into(),
            kind,
            born: Instant::now(),
        });
        if self.list.len() > 4 {
            self.list.remove(0);
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        let life = |k: ToastKind| if k == ToastKind::Error { 7.0 } else { 3.5 };
        self.list
            .retain(|t| t.born.elapsed().as_secs_f32() < life(t.kind));
        if self.list.is_empty() {
            return;
        }
        let screen = ctx.screen_rect();
        // above the floating selection bar
        let mut y = screen.bottom() - 84.0;
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Tooltip,
            egui::Id::new("toasts"),
        ));
        for t in self.list.iter().rev() {
            let age = t.born.elapsed().as_secs_f32();
            let fade_in = (age / 0.18).min(1.0);
            let fade_out = ((life(t.kind) - age) / 0.35).clamp(0.0, 1.0);
            let a = fade_in.min(fade_out);
            let galley = painter.layout(
                t.text.clone(),
                theme::font(13.5),
                theme::text().gamma_multiply(a),
                380.0,
            );
            let size = galley.size() + Vec2::new(58.0, 24.0);
            let slide = (1.0 - fade_in) * 24.0;
            let r = Rect::from_min_size(
                Pos2::new(screen.right() - 20.0 - size.x + slide, y - size.y),
                size,
            );
            theme::shadow(&painter, r, theme::R_LG, 0.6 * a);
            painter.rect(
                r,
                theme::R_LG,
                theme::surface().gamma_multiply(a.max(0.01)),
                Stroke::new(1.0_f32, theme::border().gamma_multiply(a)),
                StrokeKind::Inside,
            );
            let (icon, color) = match t.kind {
                ToastKind::Success => (Icon::Check, theme::success()),
                ToastKind::Error => (Icon::Close, theme::danger()),
                ToastKind::Info => (Icon::Spark, theme::accent_2()),
            };
            let dot = Pos2::new(r.left() + 24.0, r.center().y);
            painter.circle_filled(dot, 12.0, color.gamma_multiply(0.18 * a));
            icons::paint_at(&painter, dot, 14.0, icon, color.gamma_multiply(a));
            painter.galley(
                Pos2::new(r.left() + 44.0, r.top() + 12.0),
                galley,
                theme::text(),
            );
            y -= size.y + 10.0;
        }
        ctx.request_repaint();
    }
}

/// Slide switch with a label (on/off setting).
pub fn switch(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    let size = egui::vec2(36.0, 20.0);
    let font = theme::font(13.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, theme::text());
    let total = egui::vec2(size.x + 10.0 + galley.size().x, size.y.max(galley.size().y));
    let (rect, mut resp) = ui.allocate_exact_size(total, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = crate::motion::soft(ui.ctx().animate_bool(resp.id, *on));
    let track =
        egui::Rect::from_min_size(rect.min + egui::vec2(0.0, (total.y - size.y) / 2.0), size);
    // the Arctic theme has a white knob, so the track that is off must be darker
    let arctic = theme::is_arctic();
    let off_c = match (arctic, theme::is_dark()) {
        (true, true) => Color32::from_rgb(124, 124, 128),
        (true, false) => Color32::from_rgb(133, 133, 139),
        _ => theme::surface_hi(),
    };
    let on_c = theme::accent_fill();
    let fill = theme::lerp_color(off_c, on_c, t);
    ui.painter().rect_filled(track, size.y / 2.0, fill);
    // the track of a switch that is off needs an edge on a light panel
    let edge = theme::lerp_color(if arctic { off_c } else { theme::border() }, on_c, t);
    ui.painter().rect_stroke(
        track,
        size.y / 2.0,
        Stroke::new(1.0_f32, edge),
        StrokeKind::Inside,
    );
    let x = egui::lerp(track.left() + 10.0..=track.right() - 10.0, t);
    // white on the accent, readable on a switch that is off too
    let knob = theme::lerp_color(
        if arctic {
            Color32::WHITE
        } else {
            theme::muted()
        },
        theme::on_accent(),
        t,
    );
    ui.painter()
        .circle_filled(egui::pos2(x, track.center().y), 7.5, knob);
    ui.painter().galley(
        egui::pos2(
            track.right() + 10.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        theme::text(),
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Number field that keeps its size: the frame is drawn here and the text is
/// edited in place, so clicking into it does not make it grow or jump.
/// Typing changes the value at once; the mouse wheel over it steps by `step`.
/// The response is marked changed when the value changed.
#[allow(clippy::too_many_arguments)]
pub fn value_field(
    ui: &mut Ui,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    step: f64,
    width: f32,
    fmt: &dyn Fn(f64) -> String,
    parse: &dyn Fn(&str) -> Option<f64>,
) -> Response {
    let (rect, place) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::hover());
    // not from the position: scrolling moves the field, and it must keep the focus
    let id = place.id.with("value-field");
    let focused = ui.memory(|m| m.has_focus(id));
    let mut text = if focused {
        ui.data(|d| d.get_temp::<String>(id))
            .unwrap_or_else(|| fmt(*value))
    } else {
        fmt(*value)
    };
    let p = ui.painter().clone();
    // the player is dark in the light look too: there the text of this ui is light
    let light_text = ui.visuals().text_color().r() > 128;
    let (fill, edge) = if light_text && !theme::is_dark() {
        (Color32::from_gray(26), Color32::from_gray(80))
    } else {
        (theme::bg(), theme::border())
    };
    p.rect(
        rect,
        theme::R_SM + 2,
        fill,
        Stroke::new(1.0_f32, if focused { theme::accent() } else { edge }),
        StrokeKind::Inside,
    );
    let mut resp = ui.put(
        rect.shrink2(Vec2::new(6.0, 3.0)),
        egui::TextEdit::singleline(&mut text)
            .id(id)
            .frame(false)
            .horizontal_align(egui::Align::Center)
            .vertical_align(egui::Align::Center)
            .desired_width(width - 12.0),
    );
    let before = *value;
    if resp.changed() {
        if let Some(v) = parse(&text) {
            *value = v.clamp(*range.start(), *range.end());
        }
    }
    if resp.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, text));
    } else {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    if resp.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)) && focused {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    let wheel_ok = focused || !ui.data(|d| d.get_temp(wheel_id()).unwrap_or(false));
    if wheel_ok && ui.rect_contains_pointer(rect) {
        let wheel = ui.input(|i| i.raw_scroll_delta.y);
        if wheel != 0.0 {
            let v = *value + if wheel > 0.0 { step } else { -step };
            *value = v.clamp(*range.start(), *range.end());
            ui.data_mut(|d| d.remove::<String>(id));
            if focused {
                ui.data_mut(|d| d.insert_temp(id, fmt(*value)));
            }
        }
    }
    if *value != before {
        resp.mark_changed();
    }
    resp
}

/// Slider with a fixed-size value field next to it (in place of egui's own
/// value box, which grows when clicked into).
pub struct NumSlider<'a, N: egui::emath::Numeric> {
    value: &'a mut N,
    range: std::ops::RangeInclusive<N>,
    step: f64,
    suffix: String,
    text: String,
    trailing: bool,
}

impl<'a, N: egui::emath::Numeric> NumSlider<'a, N> {
    pub fn new(value: &'a mut N, range: std::ops::RangeInclusive<N>) -> Self {
        NumSlider {
            value,
            range,
            step: if N::INTEGRAL { 1.0 } else { 0.0 },
            suffix: String::new(),
            text: String::new(),
            trailing: false,
        }
    }
    pub fn step_by(mut self, step: f64) -> Self {
        self.step = step;
        self
    }
    pub fn suffix(mut self, s: impl ToString) -> Self {
        self.suffix = s.to_string();
        self
    }
    pub fn text(mut self, s: impl ToString) -> Self {
        self.text = s.to_string();
        self
    }
    pub fn trailing_fill(mut self, on: bool) -> Self {
        self.trailing = on;
        self
    }
}

impl<N: egui::emath::Numeric> egui::Widget for NumSlider<'_, N> {
    fn ui(self, ui: &mut Ui) -> Response {
        let NumSlider {
            value,
            range,
            step,
            suffix,
            text,
            trailing,
        } = self;
        let (lo, hi) = (range.start().to_f64(), range.end().to_f64());
        let decimals = if N::INTEGRAL || step >= 1.0 { 0 } else { 1 };
        ui.horizontal(|ui| {
            let mut slider = egui::Slider::new(&mut *value, range.clone())
                .show_value(false)
                .trailing_fill(trailing);
            if step > 0.0 {
                slider = slider.step_by(step);
            }
            let mut r = ui.add(slider);
            let fmt = |v: f64| format!("{v:.decimals$}{suffix}");
            let parse = |t: &str| {
                let t: String = t
                    .chars()
                    .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',' || *c == '-')
                    .collect();
                t.replace(',', ".").parse::<f64>().ok()
            };
            // wide enough for the longest value, so it never changes size
            let longest = fmt(lo).chars().count().max(fmt(hi).chars().count());
            let width = 18.0 + 8.0 * longest as f32;
            let mut v = value.to_f64();
            let wheel_step = if step > 0.0 { step } else { (hi - lo) / 100.0 };
            let f = value_field(ui, &mut v, lo..=hi, wheel_step, width, &fmt, &parse);
            if f.changed() {
                let v = if step > 0.0 {
                    lo + ((v - lo) / step).round() * step
                } else {
                    v
                };
                *value = N::from_f64(v.clamp(lo, hi));
            }
            if !text.is_empty() {
                ui.label(text);
            }
            let changed = f.changed();
            r = r.union(f);
            if changed {
                r.mark_changed();
            }
            r
        })
        .inner
    }
}

fn wheel_id() -> egui::Id {
    egui::Id::new("wheel-needs-focus")
}

/// Contents of a long page: there the wheel scrolls, and changes a number only in the
/// field that was clicked into. Otherwise scrolling past a field changes its value.
pub fn scrolled_page<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.data_mut(|d| d.insert_temp(wheel_id(), true));
    let r = add(ui);
    ui.data_mut(|d| d.remove::<bool>(wheel_id()));
    r
}

/// Scroll bars of this `ui` stay visible as long as there is something to scroll;
/// otherwise nothing shows that a list goes on.
pub fn always_show_scroll_bar(ui: &mut Ui) {
    let scroll = &mut ui.style_mut().spacing.scroll;
    scroll.floating_width = 5.0;
    scroll.bar_width = 8.0;
    scroll.dormant_handle_opacity = 0.55;
}
