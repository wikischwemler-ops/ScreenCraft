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
    if active {
        theme::gradient_rect(
            p,
            rect,
            theme::R_MD as f32,
            theme::ACCENT,
            theme::ACCENT_2.gamma_multiply(0.9),
        );
    } else if hover > 0.0 {
        p.rect_filled(rect, theme::R_MD, theme::SURFACE_HI.gamma_multiply(hover));
    }
    let color = if !enabled {
        theme::FAINT.gamma_multiply(0.6)
    } else if active {
        Color32::WHITE
    } else {
        theme::lerp_color(theme::MUTED, theme::TEXT, hover)
    };
    icons::paint_at(p, rect.center(), 20.0, icon, color);
    resp.on_hover_text(tip)
}

/// Button with icon and text.
pub fn button(ui: &mut Ui, icon: Option<Icon>, text: &str, kind: Kind, enabled: bool) -> Response {
    let font = if kind == Kind::Primary {
        theme::strong(14.0)
    } else {
        theme::font(14.0)
    };
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, theme::TEXT);
    let icon_w = if icon.is_some() { 24.0 } else { 0.0 };
    let size = Vec2::new(galley.size().x + icon_w + 28.0, 36.0);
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
    let radius = theme::R_MD as f32;
    let (fg, alpha) = if enabled {
        (Color32::WHITE, 1.0)
    } else {
        (theme::FAINT, 0.45)
    };
    match kind {
        Kind::Primary => {
            if enabled {
                theme::shadow(p, r, theme::R_MD, 0.2 + hover * 0.5);
            }
            let a = theme::lerp_color(theme::ACCENT, Color32::from_rgb(129, 132, 255), hover)
                .gamma_multiply(alpha);
            let b = theme::lerp_color(Color32::from_rgb(56, 189, 248), theme::ACCENT_2, hover)
                .gamma_multiply(alpha);
            theme::gradient_rect(p, r, radius, a, b);
        }
        Kind::Secondary => {
            let fill = theme::lerp_color(theme::SURFACE_HI, Color32::from_rgb(46, 53, 70), hover);
            p.rect(
                r,
                radius,
                fill,
                Stroke::new(1.0_f32, theme::BORDER),
                StrokeKind::Inside,
            );
        }
        Kind::Ghost => {
            if hover > 0.0 {
                p.rect_filled(r, radius, theme::SURFACE_HI.gamma_multiply(hover));
            }
        }
        Kind::Danger => {
            let fill = theme::lerp_color(theme::SURFACE_HI, Color32::from_rgb(90, 36, 42), hover);
            p.rect(
                r,
                radius,
                fill,
                Stroke::new(1.0_f32, theme::DANGER.gamma_multiply(0.4)),
                StrokeKind::Inside,
            );
        }
    }
    let text_color = match kind {
        Kind::Primary => fg,
        Kind::Danger if enabled => theme::DANGER,
        _ if enabled => theme::lerp_color(theme::TEXT.gamma_multiply(0.9), theme::TEXT, hover),
        _ => theme::FAINT,
    };
    let mut x = r.left() + 14.0;
    if let Some(i) = icon {
        icons::paint_at(p, Pos2::new(x + 9.0, r.center().y), 18.0, i, text_color);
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
        theme::gradient_rect(p, r, theme::R_LG as f32, theme::ACCENT, theme::ACCENT_2);
    } else {
        let fill = theme::lerp_color(theme::SURFACE, theme::SURFACE_HI, hover);
        p.rect(
            r,
            theme::R_LG,
            fill,
            Stroke::new(1.0_f32, theme::BORDER),
            StrokeKind::Inside,
        );
    }
    let fg = if primary { Color32::WHITE } else { theme::TEXT };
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
            theme::BG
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
        theme::BG,
        Stroke::new(1.0_f32, theme::BORDER),
        StrokeKind::Inside,
    );
    icons::paint_at(
        &p,
        Pos2::new(rect.left() + 18.0, rect.center().y),
        16.0,
        Icon::Search,
        theme::MUTED,
    );
    let inner = Rect::from_min_max(
        Pos2::new(rect.left() + 34.0, rect.top() + 4.0),
        Pos2::new(rect.right() - 8.0, rect.bottom() - 4.0),
    );
    let resp = ui.put(
        inner,
        egui::TextEdit::singleline(text)
            .frame(false)
            .hint_text(egui::RichText::new("Search captures …").color(theme::FAINT))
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
            Stroke::new(1.5_f32, theme::ACCENT),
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
                theme::TEXT.gamma_multiply(a),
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
                theme::SURFACE.gamma_multiply(a.max(0.01)),
                Stroke::new(1.0_f32, theme::BORDER.gamma_multiply(a)),
                StrokeKind::Inside,
            );
            let (icon, color) = match t.kind {
                ToastKind::Success => (Icon::Check, theme::SUCCESS),
                ToastKind::Error => (Icon::Close, theme::DANGER),
                ToastKind::Info => (Icon::Spark, theme::ACCENT_2),
            };
            let dot = Pos2::new(r.left() + 24.0, r.center().y);
            painter.circle_filled(dot, 12.0, color.gamma_multiply(0.18 * a));
            icons::paint_at(&painter, dot, 14.0, icon, color.gamma_multiply(a));
            painter.galley(
                Pos2::new(r.left() + 44.0, r.top() + 12.0),
                galley,
                theme::TEXT,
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
        .layout_no_wrap(label.to_owned(), font, theme::TEXT);
    let total = egui::vec2(size.x + 10.0 + galley.size().x, size.y.max(galley.size().y));
    let (rect, mut resp) = ui.allocate_exact_size(total, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool(resp.id, *on);
    let track =
        egui::Rect::from_min_size(rect.min + egui::vec2(0.0, (total.y - size.y) / 2.0), size);
    let off_c = theme::SURFACE_HI;
    let fill = theme::lerp_color(off_c, theme::ACCENT, t);
    ui.painter().rect_filled(track, size.y / 2.0, fill);
    let x = egui::lerp(track.left() + 10.0..=track.right() - 10.0, t);
    ui.painter()
        .circle_filled(egui::pos2(x, track.center().y), 7.5, egui::Color32::WHITE);
    ui.painter().galley(
        egui::pos2(
            track.right() + 10.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        theme::TEXT,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
