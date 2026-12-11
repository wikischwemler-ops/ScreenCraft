//! Aufnahmemodus (REQ-04, REQ-05, REQ-09, REQ-11).
//!
//! Zeigt den eingefrorenen Bildschirm unter dem Mauszeiger. Das Ergebnis wird aus genau
//! diesem Bild ausgeschnitten, eine zweite Aufnahme ist nicht nötig.

use crate::egui::{
    self, Align2, Color32, FontId, Pos2, Rect as ERect, Sense, Stroke, StrokeKind, Vec2,
};
use crate::measure;
use anyhow::Result;
use image::RgbaImage;
use sc_core::geometry::{color_hex, Rect};
use sc_platform::windows_list::{visible_windows, window_at, WindowInfo};
use sc_platform::{capture_rect_pair, Monitor};
use std::time::Instant;

pub enum OverlayOutcome {
    Running,
    Cancelled,
    Captured { image: RgbaImage, rect: Rect },
    Color(String),
}

/// Das Auswahlfenster wird beim Start einmal angelegt und bleibt verborgen bereit.
/// So kostet eine Aufnahme kein neues Fenster und keinen neuen Grafikkontext.
pub struct Overlay {
    id: egui::ViewportId,
    monitor: Monitor,
    active: bool,
    focus_pending: bool,
    plain: RgbaImage,
    with_cursor: RgbaImage,
    include_cursor: bool,
    tex_plain: Option<egui::TextureHandle>,
    tex_cursor: Option<egui::TextureHandle>,
    windows: Vec<WindowInfo>,
    /// Startpunkt eines Rahmens, in Bildpixeln relativ zum Bildschirm.
    drag_start: Option<(i32, i32)>,
    show_help: bool,
    t0: Instant,
    logged: bool,
}

const ACCENT: Color32 = crate::theme::ACCENT_2;

impl Overlay {
    pub fn new() -> Self {
        let monitor = sc_platform::monitors()
            .into_iter()
            .find(|m| m.primary)
            .unwrap_or(Monitor {
                rect: Rect::new(0, 0, 1920, 1080),
                primary: true,
                scale: 1.0,
            });
        Self {
            id: egui::ViewportId::from_hash_of("screencraft-overlay"),
            monitor,
            active: false,
            focus_pending: false,
            plain: RgbaImage::new(1, 1),
            with_cursor: RgbaImage::new(1, 1),
            include_cursor: false,
            tex_plain: None,
            tex_cursor: None,
            windows: Vec::new(),
            drag_start: None,
            show_help: true,
            t0: Instant::now(),
            logged: true,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Nimmt den Bildschirm auf und zeigt das Auswahlfenster.
    pub fn begin(
        &mut self,
        ctx: &egui::Context,
        monitor: Monitor,
        include_cursor: bool,
        t0: Instant,
    ) -> Result<()> {
        let t = Instant::now();
        let windows = visible_windows();
        let (plain, with_cursor) = capture_rect_pair(monitor.rect)?;
        measure::record(
            "bildschirm_aufnehmen_ms",
            t.elapsed().as_secs_f64() * 1000.0,
        );
        let upload = |slot: &mut Option<egui::TextureHandle>, name: &str, img: &RgbaImage| {
            let ci = egui::ColorImage::from_rgba_unmultiplied(
                [img.width() as usize, img.height() as usize],
                img.as_raw(),
            );
            match slot {
                Some(tex) => tex.set(ci, egui::TextureOptions::NEAREST),
                None => *slot = Some(ctx.load_texture(name, ci, egui::TextureOptions::NEAREST)),
            }
        };
        upload(&mut self.tex_plain, "overlay-plain", &plain);
        upload(&mut self.tex_cursor, "overlay-cursor", &with_cursor);
        self.monitor = monitor;
        self.plain = plain;
        self.with_cursor = with_cursor;
        self.include_cursor = include_cursor;
        self.windows = windows;
        self.drag_start = None;
        self.t0 = t0;
        self.logged = false;
        self.active = true;
        self.focus_pending = true;
        ctx.request_repaint();
        Ok(())
    }

    /// Muss in jedem Frame aufgerufen werden, damit das verborgene Fenster bestehen bleibt.
    pub fn show(&mut self, ctx: &egui::Context) -> OverlayOutcome {
        let m = self.monitor;
        let s = m.scale.max(0.5);
        // Das Fenster bleibt immer sichtbar und wird im Ruhezustand nur aus dem Bild geschoben.
        // Ein- und Ausblenden führte dazu, dass egui das Fenster nicht mehr zeichnete.
        let pos = if self.active {
            [m.rect.x as f32 / s, m.rect.y as f32 / s]
        } else {
            [-30000.0, -30000.0]
        };
        let builder = egui::ViewportBuilder::default()
            .with_title("ScreenCraft – Capture")
            .with_position(pos)
            .with_inner_size([m.rect.w as f32 / s, m.rect.h as f32 / s])
            .with_decorations(false)
            .with_always_on_top()
            .with_taskbar(false)
            .with_resizable(false);
        let outcome = ctx.show_viewport_immediate(self.id, builder, |ctx, _| {
            if !self.active {
                return OverlayOutcome::Running;
            }
            if std::mem::take(&mut self.focus_pending) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            self.ui(ctx)
        });
        if !matches!(outcome, OverlayOutcome::Running) {
            self.active = false;
            self.drag_start = None;
            ctx.request_repaint();
        }
        outcome
    }

    fn image(&self) -> &RgbaImage {
        if self.include_cursor {
            &self.with_cursor
        } else {
            &self.plain
        }
    }

    fn ui(&mut self, ctx: &egui::Context) -> OverlayOutcome {
        if !self.logged {
            self.logged = true;
            measure::record(
                "kuerzel_bis_auswahlrahmen_ms",
                self.t0.elapsed().as_secs_f64() * 1000.0,
            );
        }
        let mut outcome = OverlayOutcome::Running;
        if ctx.input(|i| i.viewport().close_requested()) {
            return OverlayOutcome::Cancelled;
        }
        let (w, h) = self.plain.dimensions();
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let resp = ui.allocate_rect(full, Sense::click_and_drag());
                let painter = ui.painter();
                // Bildpixel je Punkt
                let k = w as f32 / full.width().max(1.0);
                let to_px = |p: Pos2| -> (i32, i32) {
                    (
                        (((p.x - full.left()) * k) as i32).clamp(0, w as i32 - 1),
                        (((p.y - full.top()) * k) as i32).clamp(0, h as i32 - 1),
                    )
                };
                let to_pt = |x: i32, y: i32| {
                    Pos2::new(full.left() + x as f32 / k, full.top() + y as f32 / k)
                };

                let (keys_esc, keys_m, keys_h, keys_c, secondary) = ctx.input(|i| {
                    (
                        i.key_pressed(egui::Key::Escape),
                        i.key_pressed(egui::Key::M),
                        i.key_pressed(egui::Key::H),
                        i.key_pressed(egui::Key::C),
                        i.pointer.secondary_clicked(),
                    )
                });
                if keys_esc || secondary {
                    outcome = OverlayOutcome::Cancelled;
                    return;
                }
                if keys_m {
                    self.include_cursor = !self.include_cursor;
                }
                if keys_h {
                    self.show_help = !self.show_help;
                }
                let Some(tex) = (if self.include_cursor {
                    self.tex_cursor.clone()
                } else {
                    self.tex_plain.clone()
                }) else {
                    outcome = OverlayOutcome::Cancelled;
                    return;
                };
                let tex = &tex;
                let hover = resp
                    .hover_pos()
                    .or_else(|| ctx.input(|i| i.pointer.latest_pos()));
                if keys_c {
                    if let Some(p) = hover {
                        let (x, y) = to_px(p);
                        let [r, g, b, _] = self.image().get_pixel(x as u32, y as u32).0;
                        outcome = OverlayOutcome::Color(color_hex(r, g, b));
                        return;
                    }
                }

                // abgedunkeltes Standbild
                let uv_full = ERect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                painter.image(tex.id(), full, uv_full, Color32::from_gray(92));

                // Auswahl bestimmen: gezogener Rahmen oder Fenster unter dem Mauszeiger
                if resp.drag_started() {
                    // Druckpunkt, nicht die Position nach Überschreiten der Ziehschwelle
                    let origin = ctx.input(|i| i.pointer.press_origin());
                    if let Some(p) = origin.or_else(|| resp.interact_pointer_pos()) {
                        self.drag_start = Some(to_px(p));
                    }
                }
                let cur_px = hover.map(to_px);
                let screen_bounds = Rect::new(0, 0, w, h);
                let selection: Option<Rect> = match (self.drag_start, cur_px) {
                    (Some(a), Some(b)) => Some(Rect::from_points(a, (b.0 + 1, b.1 + 1))),
                    _ => cur_px.map(|(x, y)| {
                        let sx = x + self.monitor.rect.x;
                        let sy = y + self.monitor.rect.y;
                        window_at(&self.windows, sx, sy)
                            .and_then(|wi| {
                                wi.rect
                                    .offset(-self.monitor.rect.x, -self.monitor.rect.y)
                                    .intersect(&screen_bounds)
                            })
                            .unwrap_or(screen_bounds)
                    }),
                };

                if let Some(sel) = selection {
                    let r =
                        ERect::from_min_max(to_pt(sel.x, sel.y), to_pt(sel.right(), sel.bottom()));
                    let uv = ERect::from_min_max(
                        Pos2::new(sel.x as f32 / w as f32, sel.y as f32 / h as f32),
                        Pos2::new(
                            sel.right() as f32 / w as f32,
                            sel.bottom() as f32 / h as f32,
                        ),
                    );
                    painter.image(tex.id(), r, uv, Color32::WHITE);
                    painter.rect_stroke(r, 0.0, Stroke::new(2.0_f32, ACCENT), StrokeKind::Outside);
                    // Eckgriffe
                    for c in [
                        r.left_top(),
                        r.right_top(),
                        r.left_bottom(),
                        r.right_bottom(),
                    ] {
                        painter.rect(
                            ERect::from_center_size(c, Vec2::splat(9.0)),
                            2.0,
                            Color32::WHITE,
                            Stroke::new(1.5_f32, ACCENT),
                            StrokeKind::Inside,
                        );
                    }
                    let label = format!("{} × {}", sel.w, sel.h);
                    let lp = Pos2::new(r.left(), (r.top() - 24.0).max(full.top() + 2.0));
                    let galley =
                        painter.layout_no_wrap(label, FontId::proportional(14.0), Color32::WHITE);
                    let bg = ERect::from_min_size(lp, galley.size() + Vec2::new(12.0, 6.0));
                    crate::theme::gradient_rect(
                        painter,
                        bg,
                        6.0,
                        crate::theme::ACCENT,
                        crate::theme::ACCENT_2,
                    );
                    painter.galley(lp + Vec2::new(6.0, 3.0), galley, Color32::WHITE);
                }

                if let Some(p) = hover {
                    // Fadenkreuz
                    let line =
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 170));
                    painter.hline(full.x_range(), p.y, line);
                    painter.vline(p.x, full.y_range(), line);
                    self.magnifier(painter, full, p, to_px(p), tex);
                }

                if self.show_help {
                    help(painter, full);
                }

                if resp.drag_stopped() || (resp.clicked() && self.drag_start.is_none()) {
                    let rect = if resp.drag_stopped() {
                        selection.filter(|r| !r.is_tiny())
                    } else {
                        None
                    };
                    // Klick oder winziger Rahmen: Fenster bzw. Bildschirm (REQ-04, REQ-05)
                    let rect = rect.or_else(|| {
                        cur_px.map(|(x, y)| {
                            let sx = x + self.monitor.rect.x;
                            let sy = y + self.monitor.rect.y;
                            window_at(&self.windows, sx, sy)
                                .and_then(|wi| {
                                    wi.rect
                                        .offset(-self.monitor.rect.x, -self.monitor.rect.y)
                                        .intersect(&screen_bounds)
                                })
                                .unwrap_or(screen_bounds)
                        })
                    });
                    self.drag_start = None;
                    if let Some(r) = rect {
                        let img = image::imageops::crop_imm(
                            self.image(),
                            r.x as u32,
                            r.y as u32,
                            r.w,
                            r.h,
                        )
                        .to_image();
                        outcome = OverlayOutcome::Captured {
                            image: img,
                            rect: r.offset(self.monitor.rect.x, self.monitor.rect.y),
                        };
                    }
                }
            });
        if matches!(outcome, OverlayOutcome::Running) {
            ctx.request_repaint();
        }
        outcome
    }

    /// Lupe mit 12-facher Vergrößerung, Koordinaten und Farbwert (REQ-04, REQ-11).
    fn magnifier(
        &self,
        painter: &egui::Painter,
        full: ERect,
        p: Pos2,
        px: (i32, i32),
        tex: &egui::TextureHandle,
    ) {
        let (w, h) = self.plain.dimensions();
        let cells = 15.0;
        let size = 165.0;
        let mut origin = p + Vec2::new(24.0, 24.0);
        if origin.x + size > full.right() {
            origin.x = p.x - 24.0 - size;
        }
        if origin.y + size + 40.0 > full.bottom() {
            origin.y = p.y - 24.0 - size - 40.0;
        }
        let r = ERect::from_min_size(origin, Vec2::splat(size));
        let half = cells / 2.0;
        let (cx, cy) = (px.0 as f32 + 0.5, px.1 as f32 + 0.5);
        let uv = ERect::from_min_max(
            Pos2::new((cx - half) / w as f32, (cy - half) / h as f32),
            Pos2::new((cx + half) / w as f32, (cy + half) / h as f32),
        );
        painter.rect_filled(r.expand(3.0), 6.0, Color32::from_gray(30));
        painter.image(tex.id(), r, uv, Color32::WHITE);
        let cell = size / cells;
        let center = ERect::from_center_size(r.center(), Vec2::splat(cell));
        painter.rect_stroke(
            center,
            0.0,
            Stroke::new(1.5_f32, ACCENT),
            StrokeKind::Outside,
        );
        let [cr, cg, cb, _] = self.image().get_pixel(px.0 as u32, px.1 as u32).0;
        let info = format!("{} , {}   {}", px.0, px.1, color_hex(cr, cg, cb));
        let tr = ERect::from_min_size(
            Pos2::new(r.left() - 3.0, r.bottom() + 6.0),
            Vec2::new(size + 6.0, 26.0),
        );
        painter.rect_filled(tr, 6.0, Color32::from_gray(30));
        painter.circle_filled(
            Pos2::new(tr.left() + 14.0, tr.center().y),
            6.0,
            Color32::from_rgb(cr, cg, cb),
        );
        painter.text(
            Pos2::new(tr.left() + 26.0, tr.center().y),
            Align2::LEFT_CENTER,
            info,
            FontId::monospace(12.0),
            Color32::WHITE,
        );
    }
}

fn help(painter: &egui::Painter, full: ERect) {
    let lines = [
        "Drag: select a region",
        "Click: window or whole screen",
        "M: include mouse pointer on/off",
        "C: copy colour under the pointer",
        "Esc or right-click: cancel",
        "H: show/hide this help",
    ];
    let pos = full.left_top() + Vec2::new(16.0, 16.0);
    let r = ERect::from_min_size(pos, Vec2::new(290.0, 20.0 * lines.len() as f32 + 16.0));
    painter.rect(
        r,
        12.0,
        Color32::from_rgba_unmultiplied(19, 22, 29, 230),
        Stroke::new(1.0_f32, crate::theme::BORDER),
        StrokeKind::Inside,
    );
    for (i, l) in lines.iter().enumerate() {
        painter.text(
            pos + Vec2::new(12.0, 10.0 + 20.0 * i as f32),
            Align2::LEFT_TOP,
            *l,
            FontId::proportional(13.5),
            Color32::from_gray(235),
        );
    }
}
