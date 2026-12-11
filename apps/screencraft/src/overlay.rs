//! Capture mode across all monitors (REQ-04, REQ-05, REQ-09, REQ-11).
//!
//! The whole virtual desktop is frozen once. Each monitor has its
//! own borderless window showing its part. A red frame marks what
//! will be captured: the window or monitor under the mouse pointer, or the
//! dragged region, even across monitor boundaries.
//!
//! The windows are created once and stay ready off-screen
//! (ADR-07). A new window per capture cost 350–450 ms.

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

/// Red like the documented highlight of the reference product (user request).
const FRAME: Color32 = Color32::from_rgb(239, 48, 56);

pub struct Overlay {
    monitors: Vec<Monitor>,
    /// Number of windows created so far; surplus ones stay off-screen.
    created: usize,
    desk: Rect,
    active: bool,
    focus_pending: bool,
    plain: RgbaImage,
    with_cursor: RgbaImage,
    include_cursor: bool,
    tex_plain: Option<egui::TextureHandle>,
    tex_cursor: Option<egui::TextureHandle>,
    windows: Vec<WindowInfo>,
    /// Start point of a frame in desktop coordinates and the window that started it.
    drag: Option<((i32, i32), usize)>,
    /// Last mouse position in desktop coordinates.
    cursor: Option<(i32, i32)>,
    show_help: bool,
    t0: Instant,
    logged: bool,
}

impl Overlay {
    pub fn new() -> Self {
        Self {
            monitors: sc_platform::monitors(),
            created: 0,
            desk: Rect::new(0, 0, 1, 1),
            active: false,
            focus_pending: false,
            plain: RgbaImage::new(1, 1),
            with_cursor: RgbaImage::new(1, 1),
            include_cursor: false,
            tex_plain: None,
            tex_cursor: None,
            windows: Vec::new(),
            drag: None,
            cursor: None,
            show_help: false,
            t0: Instant::now(),
            logged: true,
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    /// How long the capture mode has been open.
    pub fn active_for(&self) -> std::time::Duration {
        self.t0.elapsed()
    }

    /// Ends a capture mode that got stuck.
    pub fn cancel(&mut self) {
        self.active = false;
        self.drag = None;
    }

    /// Freezes all monitors and shows the capture mode.
    pub fn begin(&mut self, ctx: &egui::Context, include_cursor: bool, t0: Instant) -> Result<()> {
        let t = Instant::now();
        let monitors = sc_platform::monitors();
        let desk = desktop_bounds(&monitors);
        let windows = visible_windows();
        let (plain, with_cursor) = capture_rect_pair(desk)?;
        measure::record("screen_capture_ms", t.elapsed().as_secs_f64() * 1000.0);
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
        self.cursor = Some(sc_platform::cursor_pos());
        self.monitors = monitors;
        self.desk = desk;
        self.plain = plain;
        self.with_cursor = with_cursor;
        self.include_cursor = include_cursor;
        self.windows = windows;
        self.drag = None;
        self.t0 = t0;
        self.logged = false;
        self.active = true;
        self.focus_pending = true;
        ctx.request_repaint();
        Ok(())
    }

    /// Must run every frame so the windows persist.
    pub fn show(&mut self, ctx: &egui::Context) -> OverlayOutcome {
        let count = self.monitors.len().max(self.created).max(1);
        self.created = count;
        let mut outcome = OverlayOutcome::Running;
        let focus_on = self
            .cursor
            .and_then(|(x, y)| self.monitors.iter().position(|m| m.rect.contains(x, y)))
            .unwrap_or(0);
        for i in 0..count {
            let m = self.monitors.get(i).copied();
            let s = m.map_or(1.0, |m| m.scale.max(0.5));
            let (pos, size) = match (self.active, m) {
                (true, Some(m)) => (
                    [m.rect.x as f32 / s, m.rect.y as f32 / s],
                    [m.rect.w as f32 / s, m.rect.h as f32 / s],
                ),
                (_, Some(m)) => (
                    [-30000.0, -30000.0],
                    [m.rect.w as f32 / s, m.rect.h as f32 / s],
                ),
                _ => ([-30000.0, -30000.0], [64.0, 64.0]),
            };
            let builder = egui::ViewportBuilder::default()
                .with_title(sc_platform::style::OVERLAY_TITLE)
                .with_position(pos)
                .with_inner_size(size)
                .with_decorations(false)
                .with_always_on_top()
                .with_taskbar(false)
                .with_resizable(false)
                .with_icon(std::sync::Arc::new(egui::IconData {
                    rgba: crate::icon::rgba(64),
                    width: 64,
                    height: 64,
                }));
            let id = egui::ViewportId::from_hash_of(("screencraft-overlay", i));
            let r = ctx.show_viewport_immediate(id, builder, |ctx, _| {
                if !self.active || m.is_none() {
                    return OverlayOutcome::Running;
                }
                if self.focus_pending && i == focus_on {
                    self.focus_pending = false;
                    sc_platform::style::style_own_windows(crate::theme::is_dark());
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                self.ui(ctx, i)
            });
            if matches!(outcome, OverlayOutcome::Running) {
                outcome = r;
            }
        }
        if !matches!(outcome, OverlayOutcome::Running) {
            self.active = false;
            self.drag = None;
            ctx.request_repaint();
        } else if self.active {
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

    /// Window or monitor under a point, clamped to the desktop.
    fn target_at(&self, x: i32, y: i32) -> Rect {
        let screen = self
            .monitors
            .iter()
            .find(|m| m.rect.contains(x, y))
            .map_or(self.desk, |m| m.rect);
        window_at(&self.windows, x, y)
            .and_then(|w| w.rect.intersect(&self.desk))
            .unwrap_or(screen)
    }

    fn crop(&self, r: Rect) -> RgbaImage {
        image::imageops::crop_imm(
            self.image(),
            (r.x - self.desk.x) as u32,
            (r.y - self.desk.y) as u32,
            r.w,
            r.h,
        )
        .to_image()
    }

    fn ui(&mut self, ctx: &egui::Context, index: usize) -> OverlayOutcome {
        if !self.logged {
            self.logged = true;
            measure::record(
                "hotkey_to_selection_frame_ms",
                self.t0.elapsed().as_secs_f64() * 1000.0,
            );
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            return OverlayOutcome::Cancelled;
        }
        let Some(mon) = self.monitors.get(index).copied() else {
            return OverlayOutcome::Running;
        };
        let mut outcome = OverlayOutcome::Running;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let resp = ui.allocate_rect(full, Sense::click_and_drag());
                let painter = ui.painter();
                let k = mon.rect.w as f32 / full.width().max(1.0);
                let to_desk = |p: Pos2| -> (i32, i32) {
                    (
                        mon.rect.x + ((p.x - full.left()) * k).floor() as i32,
                        mon.rect.y + ((p.y - full.top()) * k).floor() as i32,
                    )
                };
                let to_pt = |x: i32, y: i32| {
                    Pos2::new(
                        full.left() + (x - mon.rect.x) as f32 / k,
                        full.top() + (y - mon.rect.y) as f32 / k,
                    )
                };

                let (esc, key_m, key_h, key_c, secondary) = ctx.input(|i| {
                    (
                        i.key_pressed(egui::Key::Escape),
                        i.key_pressed(egui::Key::M),
                        i.key_pressed(egui::Key::H),
                        i.key_pressed(egui::Key::C),
                        i.pointer.secondary_clicked(),
                    )
                });
                if esc || secondary {
                    outcome = OverlayOutcome::Cancelled;
                    return;
                }
                if key_m {
                    self.include_cursor = !self.include_cursor;
                }
                if key_h {
                    self.show_help = !self.show_help;
                }

                // mouse position: in the own window, or beyond it while dragging
                let owns_drag = self.drag.is_some_and(|(_, o)| o == index);
                let pointer = if owns_drag {
                    ctx.input(|i| i.pointer.latest_pos())
                } else {
                    resp.hover_pos()
                };
                if let Some(p) = pointer {
                    self.cursor = Some(to_desk(p));
                }
                if key_c {
                    if let Some((x, y)) = self.cursor {
                        let px = self
                            .image()
                            .get_pixel((x - self.desk.x) as u32, (y - self.desk.y) as u32)
                            .0;
                        outcome = OverlayOutcome::Color(color_hex(px[0], px[1], px[2]));
                        return;
                    }
                }

                let Some(tex) = (if self.include_cursor {
                    self.tex_cursor.clone()
                } else {
                    self.tex_plain.clone()
                }) else {
                    outcome = OverlayOutcome::Cancelled;
                    return;
                };
                let (dw, dh) = (self.desk.w as f32, self.desk.h as f32);
                let uv_of = |r: Rect| {
                    ERect::from_min_max(
                        Pos2::new(
                            (r.x - self.desk.x) as f32 / dw,
                            (r.y - self.desk.y) as f32 / dh,
                        ),
                        Pos2::new(
                            (r.right() - self.desk.x) as f32 / dw,
                            (r.bottom() - self.desk.y) as f32 / dh,
                        ),
                    )
                };
                // dimmed still image of this monitor
                painter.image(tex.id(), full, uv_of(mon.rect), Color32::from_gray(80));

                if resp.drag_started() {
                    let origin = ctx.input(|i| i.pointer.press_origin()).or(pointer);
                    if let Some(p) = origin {
                        self.drag = Some((to_desk(p), index));
                    }
                }

                // What would be captured now?
                let selection = match (self.drag, self.cursor) {
                    (Some((a, _)), Some(b)) => {
                        Rect::from_points(a, (b.0 + 1, b.1 + 1)).intersect(&self.desk)
                    }
                    (None, Some((x, y))) => Some(self.target_at(x, y)),
                    _ => None,
                };

                if let Some(sel) = selection {
                    if let Some(part) = sel.intersect(&mon.rect) {
                        let r = ERect::from_min_max(
                            to_pt(part.x, part.y),
                            to_pt(part.right(), part.bottom()),
                        );
                        painter.image(tex.id(), r, uv_of(part), Color32::WHITE);
                        // red frame, only on the edges that lie on this monitor
                        let full_r = ERect::from_min_max(
                            to_pt(sel.x, sel.y),
                            to_pt(sel.right(), sel.bottom()),
                        );
                        let clip = painter.with_clip_rect(full);
                        clip.rect_stroke(
                            full_r,
                            0.0,
                            Stroke::new(3.0_f32, FRAME),
                            StrokeKind::Inside,
                        );
                        if self.drag.is_some() {
                            for c in [
                                full_r.left_top(),
                                full_r.right_top(),
                                full_r.left_bottom(),
                                full_r.right_bottom(),
                            ] {
                                clip.rect(
                                    ERect::from_center_size(c, Vec2::splat(10.0)),
                                    2.0,
                                    Color32::WHITE,
                                    Stroke::new(2.0_f32, FRAME),
                                    StrokeKind::Inside,
                                );
                            }
                        }
                        // dimensions at the top left corner, on the monitor with that corner
                        if index == self.monitor_of(sel.x, sel.y) {
                            let label = format!("{} × {}", sel.w, sel.h);
                            let galley = painter.layout_no_wrap(
                                label,
                                FontId::proportional(14.0),
                                Color32::WHITE,
                            );
                            let lp = Pos2::new(
                                r.left().max(full.left() + 4.0),
                                (r.top() - 30.0).max(full.top() + 4.0),
                            );
                            let bg = ERect::from_min_size(lp, galley.size() + Vec2::new(16.0, 8.0));
                            painter.rect_filled(bg, 6.0, FRAME);
                            painter.galley(lp + Vec2::new(8.0, 4.0), galley, Color32::WHITE);
                        }
                    }
                }

                // crosshair and magnifier only on the monitor with the mouse pointer
                if let Some((cx, cy)) = self.cursor {
                    if mon.rect.contains(cx, cy) {
                        let p = to_pt(cx, cy) + Vec2::splat(0.5 / k);
                        let line = Stroke::new(
                            1.0_f32,
                            Color32::from_rgba_unmultiplied(255, 255, 255, 150),
                        );
                        painter.hline(full.x_range(), p.y, line);
                        painter.vline(p.x, full.y_range(), line);
                        self.magnifier(painter, full, p, (cx, cy), &tex);
                        if self.show_help {
                            help(painter, full);
                        }
                    }
                }

                if resp.drag_stopped() || (resp.clicked() && self.drag.is_none()) {
                    let dragged = if resp.drag_stopped() {
                        selection.filter(|r| !r.is_tiny())
                    } else {
                        None
                    };
                    let rect = dragged.or_else(|| self.cursor.map(|(x, y)| self.target_at(x, y)));
                    self.drag = None;
                    if let Some(r) = rect.and_then(|r| r.intersect(&self.desk)) {
                        outcome = OverlayOutcome::Captured {
                            image: self.crop(r),
                            rect: r,
                        };
                    }
                }
            });
        outcome
    }

    fn monitor_of(&self, x: i32, y: i32) -> usize {
        self.monitors
            .iter()
            .position(|m| m.rect.contains(x, y))
            .unwrap_or(0)
    }

    /// Magnifier with 11x zoom, coordinates and color value (REQ-04, REQ-11).
    fn magnifier(
        &self,
        painter: &egui::Painter,
        full: ERect,
        p: Pos2,
        px: (i32, i32),
        tex: &egui::TextureHandle,
    ) {
        let cells = 15.0;
        let size = 165.0;
        let mut origin = p + Vec2::new(26.0, 26.0);
        if origin.x + size > full.right() {
            origin.x = p.x - 26.0 - size;
        }
        if origin.y + size + 40.0 > full.bottom() {
            origin.y = p.y - 26.0 - size - 40.0;
        }
        let r = ERect::from_min_size(origin, Vec2::splat(size));
        let half = cells / 2.0;
        let (dw, dh) = (self.desk.w as f32, self.desk.h as f32);
        let (cx, cy) = (
            (px.0 - self.desk.x) as f32 + 0.5,
            (px.1 - self.desk.y) as f32 + 0.5,
        );
        let uv = ERect::from_min_max(
            Pos2::new((cx - half) / dw, (cy - half) / dh),
            Pos2::new((cx + half) / dw, (cy + half) / dh),
        );
        painter.rect_filled(r.expand(3.0), 8.0, Color32::from_rgb(19, 22, 29));
        painter.image(tex.id(), r, uv, Color32::WHITE);
        let cell = size / cells;
        let center = ERect::from_center_size(r.center(), Vec2::splat(cell));
        painter.rect_stroke(
            center,
            0.0,
            Stroke::new(1.5_f32, FRAME),
            StrokeKind::Outside,
        );
        let [cr, cg, cb, _] = self
            .image()
            .get_pixel((px.0 - self.desk.x) as u32, (px.1 - self.desk.y) as u32)
            .0;
        let info = format!("{} , {}   {}", px.0, px.1, color_hex(cr, cg, cb));
        let tr = ERect::from_min_size(
            Pos2::new(r.left() - 3.0, r.bottom() + 6.0),
            Vec2::new(size + 6.0, 26.0),
        );
        painter.rect_filled(tr, 8.0, Color32::from_rgb(19, 22, 29));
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

/// Bounding rectangle of all monitors.
pub fn desktop_bounds(monitors: &[Monitor]) -> Rect {
    let Some(first) = monitors.first() else {
        return Rect::new(0, 0, 1920, 1080);
    };
    let (mut x0, mut y0, mut x1, mut y1) = (
        first.rect.x,
        first.rect.y,
        first.rect.right(),
        first.rect.bottom(),
    );
    for m in monitors {
        x0 = x0.min(m.rect.x);
        y0 = y0.min(m.rect.y);
        x1 = x1.max(m.rect.right());
        y1 = y1.max(m.rect.bottom());
    }
    Rect::new(x0, y0, (x1 - x0) as u32, (y1 - y0) as u32)
}

fn help(painter: &egui::Painter, full: ERect) {
    let lines = [
        "Drag: select a region (across screens too)",
        "Click: window or whole screen",
        "M: include mouse pointer on/off",
        "C: copy colour under the pointer",
        "Esc or right-click: cancel",
        "H: show/hide this help",
    ];
    let pos = full.left_top() + Vec2::new(16.0, 16.0);
    let r = ERect::from_min_size(pos, Vec2::new(320.0, 20.0 * lines.len() as f32 + 16.0));
    painter.rect(
        r,
        12.0,
        Color32::from_rgba_unmultiplied(19, 22, 29, 230),
        Stroke::new(1.0_f32, crate::theme::border()),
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
