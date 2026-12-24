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
use sc_platform::windows_list::{window_map_within, WindowMap};
use sc_platform::{capture_rect_pair, Monitor};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Capture mode opens after this time even if not every window is known yet. Where
/// one is missing, the window list and a dragged frame still work.
const MAP_BUDGET: Duration = Duration::from_millis(200);

/// How often capture mode tries to get the keyboard, and the pause between.
const FOCUS_TRIES: u32 = 4;
const FOCUS_PAUSE: Duration = Duration::from_millis(250);

/// Capture mode is on screen (read by the shortcut thread).
static OPEN: AtomicBool = AtomicBool::new(false);

/// True while capture mode is on screen: a new still image would show it.
pub fn is_open() -> bool {
    OPEN.load(Ordering::SeqCst)
}

/// The frozen desktop: screen image, monitors and windows at one moment.
pub struct Snapshot {
    monitors: Vec<Monitor>,
    desk: Rect,
    windows: WindowMap,
    plain: RgbaImage,
    with_cursor: RgbaImage,
    cursor: (i32, i32),
}

impl Snapshot {
    pub fn take() -> Result<Self> {
        let start = Instant::now();
        let monitors = sc_platform::monitors();
        let desk = desktop_bounds(&monitors);
        let cursor = sc_platform::cursor_pos();
        // both at once: menus and pop-ups are still open, and nobody waits twice
        let (image, image_ms, (windows, complete)) = std::thread::scope(|sc| {
            let map = sc.spawn(|| window_map_within(desk, MAP_BUDGET));
            let image = capture_rect_pair(desk);
            let image_ms = start.elapsed().as_millis();
            (image, image_ms, map.join().unwrap_or_default())
        });
        let (plain, with_cursor) = image?;
        measure::record("screen_frozen_ms", start.elapsed().as_secs_f64() * 1000.0);
        sc_platform::hotkeys::diag(format_args!(
            "screen frozen: image {image_ms} ms, with windows {} ms{}",
            start.elapsed().as_millis(),
            if complete { "" } else { " (time was up)" }
        ));
        Ok(Self {
            monitors,
            desk,
            windows,
            plain,
            with_cursor,
            cursor,
        })
    }
}

/// Snapshot taken the moment the shortcut was pressed, on a worker thread.
/// When the PC is busy, the app may react a second or more later; by then
/// a short-lived window (an error box) may already be gone.
static EARLY: std::sync::Mutex<Option<(Instant, Snapshot)>> = std::sync::Mutex::new(None);

/// Takes the desktop now and keeps it for the next capture mode.
pub fn take_early() -> Option<Snapshot> {
    let (at, s) = EARLY.lock().ok()?.take()?;
    (at.elapsed() < std::time::Duration::from_secs(10)).then_some(s)
}

pub fn store_early() {
    if let Ok(s) = Snapshot::take() {
        if let Ok(mut g) = EARLY.lock() {
            *g = Some((Instant::now(), s));
        }
    }
}

/// Drops a kept snapshot (it would show the main window).
pub fn discard_early() {
    if let Ok(mut g) = EARLY.lock() {
        *g = None;
    }
}

pub enum OverlayOutcome {
    Running,
    Cancelled,
    Captured {
        image: RgbaImage,
        rect: Rect,
    },
    Color(String),
    /// Video mode: start recording with these choices.
    Record(crate::video_setup::Setup),
}

/// Video mode state: settings and, once a region is chosen, the setup step.
struct VideoMode {
    cfg: sc_core::config::VideoConfig,
    setup: Option<crate::video_setup::Setup>,
}

/// Orange of the app (accent colour of the dark theme).
const FRAME: Color32 = Color32::from_rgb(244, 120, 40);

pub struct Overlay {
    monitors: Vec<Monitor>,
    /// Number of windows created so far; surplus ones stay off-screen.
    created: usize,
    desk: Rect,
    active: bool,
    focus_pending: bool,
    /// Next check whether capture mode got the keyboard, and checks left.
    focus_check: Option<(Instant, u32)>,
    /// Clicks taken from windows that lie above the overlay (Windows error boxes).
    clicks: Vec<sc_platform::mouse_guard::Click>,
    plain: RgbaImage,
    with_cursor: RgbaImage,
    include_cursor: bool,
    /// Still image on the graphics card without and with the mouse pointer.
    tex: [Option<egui::TextureHandle>; 2],
    /// Which of the two show the current still image (sent when first needed).
    tex_ready: [bool; 2],
    windows: WindowMap,
    /// Start point of a frame in desktop coordinates and the window that started it.
    drag: Option<((i32, i32), usize)>,
    /// Last mouse position in desktop coordinates.
    cursor: Option<(i32, i32)>,
    show_help: bool,
    t0: Instant,
    logged: bool,
    video: Option<VideoMode>,
}

impl Overlay {
    pub fn new() -> Self {
        Self {
            monitors: sc_platform::monitors(),
            created: 0,
            desk: Rect::new(0, 0, 1, 1),
            active: false,
            focus_pending: false,
            focus_check: None,
            clicks: Vec::new(),
            plain: RgbaImage::new(1, 1),
            with_cursor: RgbaImage::new(1, 1),
            include_cursor: false,
            tex: [None, None],
            tex_ready: [false; 2],
            windows: WindowMap::default(),
            drag: None,
            cursor: None,
            show_help: false,
            t0: Instant::now(),
            logged: true,
            video: None,
        }
    }

    /// Capture mode for a video: the region stays adjustable afterwards.
    pub fn begin_video(
        &mut self,
        ctx: &egui::Context,
        cfg: sc_core::config::VideoConfig,
        t0: Instant,
    ) -> Result<()> {
        self.begin(ctx, false, t0)?;
        self.video = Some(VideoMode { cfg, setup: None });
        Ok(())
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
        self.close();
    }

    /// The shortcut was pressed again: bring the open capture mode to the user.
    pub fn refocus(&mut self, ctx: &egui::Context) {
        self.focus_pending = true;
        ctx.request_repaint();
    }

    fn close(&mut self) {
        self.active = false;
        OPEN.store(false, Ordering::SeqCst);
        sc_platform::mouse_guard::stop();
        self.drag = None;
    }

    /// Freezes all monitors and shows the capture mode.
    pub fn begin(&mut self, ctx: &egui::Context, include_cursor: bool, t0: Instant) -> Result<()> {
        let t = Instant::now();
        let Snapshot {
            monitors,
            desk,
            windows,
            plain,
            with_cursor,
            cursor,
        } = match take_early() {
            Some(s) => s,
            None => Snapshot::take()?,
        };
        measure::record("screen_capture_ms", t.elapsed().as_secs_f64() * 1000.0);
        self.tex_ready = [false; 2];
        self.cursor = Some(cursor);
        self.monitors = monitors;
        self.desk = desk;
        self.plain = plain;
        self.with_cursor = with_cursor;
        self.include_cursor = include_cursor;
        self.windows = windows;
        self.drag = None;
        self.video = None;
        self.t0 = t0;
        self.logged = false;
        self.active = true;
        OPEN.store(true, Ordering::SeqCst);
        self.focus_pending = true;
        sc_platform::mouse_guard::start();
        ctx.request_repaint();
        Ok(())
    }

    /// Must run every frame so the windows persist.
    pub fn show(&mut self, ctx: &egui::Context) -> OverlayOutcome {
        let count = self.monitors.len().max(self.created).max(1);
        self.created = count;
        let mut outcome = OverlayOutcome::Running;
        self.check_focus();
        if self.active {
            self.clicks = sc_platform::mouse_guard::take();
        }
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
                    if self.focus_check.is_none() {
                        self.focus_check = Some((Instant::now() + FOCUS_PAUSE, FOCUS_TRIES));
                    }
                }
                self.ui(ctx, i)
            });
            if matches!(outcome, OverlayOutcome::Running) {
                outcome = r;
            }
        }
        if !matches!(outcome, OverlayOutcome::Running) {
            self.close();
            ctx.request_repaint();
        } else if self.active {
            ctx.request_repaint();
        }
        outcome
    }

    /// A program that hangs or runs as administrator may keep the keyboard at first.
    /// The mouse works in any case, Escape and the other keys only with the focus.
    fn check_focus(&mut self) {
        let Some((at, left)) = self.focus_check.filter(|_| self.active) else {
            self.focus_check = None;
            return;
        };
        if Instant::now() < at {
            return;
        }
        if !sc_platform::foreground_is_foreign() {
            self.focus_check = None;
        } else if left == 0 {
            sc_platform::hotkeys::diag(format_args!("capture mode open without the keyboard"));
            self.focus_check = None;
        } else {
            self.focus_pending = true;
            self.focus_check = Some((Instant::now() + FOCUS_PAUSE, left - 1));
        }
    }

    /// The still image on the graphics card; only the one shown is sent there.
    fn texture(&mut self, ctx: &egui::Context, with_cursor: bool) -> Option<egui::TextureHandle> {
        let n = usize::from(with_cursor);
        if !self.tex_ready[n] {
            let img = if with_cursor {
                &self.with_cursor
            } else {
                &self.plain
            };
            // every pixel is opaque, so nothing has to be multiplied
            let ci = egui::ColorImage::from_rgba_premultiplied(
                [img.width() as usize, img.height() as usize],
                img.as_raw(),
            );
            match &mut self.tex[n] {
                Some(tex) => tex.set(ci, egui::TextureOptions::NEAREST),
                slot => {
                    let name = ["overlay-plain", "overlay-cursor"][n];
                    *slot = Some(ctx.load_texture(name, ci, egui::TextureOptions::NEAREST));
                }
            }
            self.tex_ready[n] = true;
        }
        self.tex[n].clone()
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
        self.windows
            .at(x, y)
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
            sc_platform::hotkeys::diag(format_args!(
                "capture mode shown {} ms after the press",
                self.t0.elapsed().as_millis()
            ));
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            return OverlayOutcome::Cancelled;
        }
        let Some(mon) = self.monitors.get(index).copied() else {
            return OverlayOutcome::Running;
        };
        if self.video.as_ref().is_some_and(|v| v.setup.is_some()) {
            return self.ui_video(ctx, mon);
        }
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

                let (esc, key_m, key_h, key_c, secondary, enter) = ctx.input(|i| {
                    (
                        i.key_pressed(egui::Key::Escape),
                        i.key_pressed(egui::Key::M),
                        i.key_pressed(egui::Key::H),
                        i.key_pressed(egui::Key::C),
                        i.pointer.secondary_clicked(),
                        // on release: a key-up arriving after the overlay closed would reach the
                        // window below (an error box or menu) and press its default button
                        i.key_released(egui::Key::Enter) || i.key_released(egui::Key::Space),
                    )
                });
                // clicks on a window above the overlay (see mouse_guard)
                use sc_platform::mouse_guard::Click;
                let mut foreign_up = None;
                for c in std::mem::take(&mut self.clicks) {
                    match c {
                        Click::Right(..) => {
                            outcome = OverlayOutcome::Cancelled;
                            return;
                        }
                        Click::LeftDown(x, y) => {
                            self.drag = Some(((x, y), self.monitor_of(x, y)));
                            self.cursor = Some((x, y));
                        }
                        Click::LeftUp(x, y) => {
                            self.cursor = Some((x, y));
                            foreign_up = Some((x, y));
                        }
                    }
                }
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
                } else if foreign_up.is_none() {
                    // the pointer is over a window that lies above the overlay (a
                    // Windows error box): follow it anyway, so that box can be chosen
                    let (x, y) = sc_platform::cursor_pos();
                    if mon.rect.contains(x, y) {
                        self.cursor = Some((x, y));
                        ctx.request_repaint_after(std::time::Duration::from_millis(30));
                    }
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

                let Some(tex) = self.texture(ctx, self.include_cursor) else {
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
                            Stroke::new(2.0_f32, FRAME),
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
                                    Stroke::new(1.35_f32, FRAME),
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
                        // full-width crosshair: one thin grey line, visible on light and dark
                        let line = Stroke::new(
                            1.0_f32,
                            Color32::from_rgba_unmultiplied(150, 150, 150, 200),
                        );
                        painter.hline(full.x_range(), p.y, line);
                        painter.vline(p.x, full.y_range(), line);
                        let size_of = selection.map(|r| (r.w, r.h));
                        self.magnifier(painter, full, p, (cx, cy), &tex, size_of);
                        if self.show_help {
                            help(painter, full);
                        }
                    }
                }

                let foreign_done = foreign_up.is_some();
                if resp.drag_stopped()
                    || (resp.clicked() && self.drag.is_none())
                    || foreign_done
                    || (enter && self.drag.is_none())
                {
                    let dragged = if resp.drag_stopped() || foreign_done {
                        selection.filter(|r| !r.is_tiny())
                    } else {
                        None
                    };
                    let rect = dragged.or_else(|| self.cursor.map(|(x, y)| self.target_at(x, y)));
                    self.drag = None;
                    if let Some(r) = rect.and_then(|r| r.intersect(&self.desk)) {
                        let displays: Vec<Rect> = self.monitors.iter().map(|m| m.rect).collect();
                        if let Some(v) = &mut self.video {
                            v.setup = Some(crate::video_setup::Setup::new(r, &displays, &v.cfg));
                        } else {
                            outcome = OverlayOutcome::Captured {
                                image: self.crop(r),
                                rect: r,
                            };
                        }
                    }
                }
            });
        outcome
    }

    /// Setup step of the video mode on one monitor (VREQ-02, VREQ-03).
    fn ui_video(&mut self, ctx: &egui::Context, mon: Monitor) -> OverlayOutcome {
        use crate::video_setup::{BarAction, Setup};
        let mut outcome = OverlayOutcome::Running;
        let desk = self.desk;
        let Some(tex) = self.texture(ctx, false) else {
            return OverlayOutcome::Cancelled;
        };
        let (esc, secondary) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::Escape),
                i.pointer.secondary_clicked(),
            )
        });
        if esc || secondary {
            return OverlayOutcome::Cancelled;
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                let full = ui.max_rect();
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
                let (dw, dh) = (desk.w as f32, desk.h as f32);
                let uv_of = |r: Rect| {
                    ERect::from_min_max(
                        Pos2::new((r.x - desk.x) as f32 / dw, (r.y - desk.y) as f32 / dh),
                        Pos2::new(
                            (r.right() - desk.x) as f32 / dw,
                            (r.bottom() - desk.y) as f32 / dh,
                        ),
                    )
                };
                let resp = ui.allocate_rect(full, Sense::click_and_drag());
                let Some(setup) = self.video.as_mut().and_then(|v| v.setup.as_mut()) else {
                    return;
                };
                let painter = ui.painter().clone();
                painter.image(tex.id(), full, uv_of(mon.rect), Color32::from_gray(80));
                let region = setup.region;
                let r = ERect::from_min_max(
                    to_pt(region.x, region.y),
                    to_pt(region.right(), region.bottom()),
                );
                if let Some(part) = region.intersect(&mon.rect) {
                    let pr = ERect::from_min_max(
                        to_pt(part.x, part.y),
                        to_pt(part.right(), part.bottom()),
                    );
                    painter.image(tex.id(), pr, uv_of(part), Color32::WHITE);
                }
                setup.paint_frame(&painter, r);

                // dragging handles, moving, or drawing a new region
                let tol = (8.0 * k) as i32;
                if let Some(p) = resp
                    .hover_pos()
                    .or_else(|| ctx.input(|i| i.pointer.latest_pos()))
                {
                    let d = to_desk(p);
                    if let Some((g, _, _)) = setup.grip {
                        ctx.set_cursor_icon(Setup::cursor_for(g));
                    } else if let Some(g) = setup.grip_at(d.0, d.1, tol) {
                        ctx.set_cursor_icon(Setup::cursor_for(g));
                    }
                }
                if resp.drag_started() {
                    if let Some(p) = ctx.input(|i| i.pointer.press_origin()) {
                        let d = to_desk(p);
                        let g = setup
                            .grip_at(d.0, d.1, tol)
                            .unwrap_or(crate::video_setup::Grip::Edges(false, false, true, true));
                        if setup.grip_at(d.0, d.1, tol).is_none() {
                            // new region from the press point
                            setup.region = Rect::new(d.0, d.1, 2, 2);
                        }
                        setup.grip = Some((g, d, setup.region));
                    }
                }
                if resp.dragged() {
                    if let Some(p) = ctx.input(|i| i.pointer.latest_pos()) {
                        setup.drag_to(to_desk(p), desk);
                    }
                }
                if resp.drag_stopped() {
                    setup.grip = None;
                }

                // toolbar on the monitor that holds the bottom centre of the region
                let anchor = (region.x + region.w as i32 / 2, region.bottom() - 1);
                if mon.rect.contains(anchor.0, anchor.1) && setup.grip.is_none() {
                    let bar = Setup::bar_rect(r, full);
                    match setup.bar(ui, bar, full, desk) {
                        BarAction::Record => outcome = OverlayOutcome::Record(setup.clone()),
                        BarAction::Cancel => outcome = OverlayOutcome::Cancelled,
                        BarAction::None => {}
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

    /// Round magnifier with pixel grid and a ruler crosshair, plus coordinates,
    /// colour and size of what would be captured (REQ-04, REQ-11).
    fn magnifier(
        &self,
        painter: &egui::Painter,
        full: ERect,
        p: Pos2,
        px: (i32, i32),
        tex: &egui::TextureHandle,
        size_of: Option<(u32, u32)>,
    ) {
        let cells = 15.0_f32;
        let size = 150.0_f32;
        let gap = 22.0;
        let mut origin = p + Vec2::new(gap, gap);
        if origin.x + size > full.right() {
            origin.x = p.x - gap - size;
        }
        if origin.y + size + 46.0 > full.bottom() {
            origin.y = p.y - gap - size - 46.0;
        }
        let r = ERect::from_min_size(origin, Vec2::splat(size));
        let c = r.center();
        let radius = size / 2.0;
        let half = cells / 2.0;
        let (dw, dh) = (self.desk.w as f32, self.desk.h as f32);
        let (cx, cy) = (
            (px.0 - self.desk.x) as f32 + 0.5,
            (px.1 - self.desk.y) as f32 + 0.5,
        );
        let uv = |dx: f32, dy: f32| Pos2::new((cx + dx * half) / dw, (cy + dy * half) / dh);

        // the magnified pixels as a round textured fan
        let mut mesh = egui::Mesh::with_texture(tex.id());
        mesh.vertices.push(egui::epaint::Vertex {
            pos: c,
            uv: uv(0.0, 0.0),
            color: Color32::WHITE,
        });
        let steps = 72_u32;
        for i in 0..=steps {
            let a = i as f32 / steps as f32 * std::f32::consts::TAU;
            let (dx, dy) = (a.cos(), a.sin());
            mesh.vertices.push(egui::epaint::Vertex {
                pos: c + Vec2::new(dx, dy) * radius,
                uv: uv(dx, dy),
                color: Color32::WHITE,
            });
            if i > 0 {
                mesh.add_triangle(0, i, i + 1);
            }
        }
        painter.add(egui::Shape::mesh(mesh));

        // faint pixel grid inside the circle
        let cell = size / cells;
        let grid = Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(225, 225, 225, 110));
        for i in 1..cells as i32 {
            let o = -radius + i as f32 * cell;
            let w = (radius * radius - o * o).max(0.0).sqrt();
            painter.line_segment([c + Vec2::new(o, -w), c + Vec2::new(o, w)], grid);
            painter.line_segment([c + Vec2::new(-w, o), c + Vec2::new(w, o)], grid);
        }

        // thin crosshair with a gap around the centre pixel
        let cross = Stroke::new(1.0_f32, FRAME.gamma_multiply(0.85));
        let hc = cell / 2.0;
        for (a, b) in [
            (Vec2::new(-radius, 0.0), Vec2::new(-hc, 0.0)),
            (Vec2::new(hc, 0.0), Vec2::new(radius, 0.0)),
            (Vec2::new(0.0, -radius), Vec2::new(0.0, -hc)),
            (Vec2::new(0.0, hc), Vec2::new(0.0, radius)),
        ] {
            painter.line_segment([c + a, c + b], cross);
        }
        painter.rect_stroke(
            ERect::from_center_size(c, Vec2::splat(cell)),
            0.0,
            Stroke::new(1.0_f32, Color32::WHITE),
            StrokeKind::Outside,
        );
        // thin light border
        painter.circle_stroke(c, radius, Stroke::new(1.0_f32, Color32::from_gray(160)));

        // info line: colour, coordinates, size of what would be captured
        let [cr, cg, cb, _] = self
            .image()
            .get_pixel((px.0 - self.desk.x) as u32, (px.1 - self.desk.y) as u32)
            .0;
        let mut info = format!("{} , {}   {}", px.0, px.1, color_hex(cr, cg, cb));
        if let Some((w, h)) = size_of {
            info.push_str(&format!("   {w} × {h}"));
        }
        let galley = painter.layout_no_wrap(info, FontId::monospace(12.0), Color32::WHITE);
        let tw = galley.size().x + 40.0;
        let tr = ERect::from_min_size(
            Pos2::new(c.x - tw / 2.0, r.bottom() + 10.0),
            Vec2::new(tw, 26.0),
        );
        painter.rect_filled(tr, 8.0, Color32::from_rgb(19, 22, 29));
        painter.circle_filled(
            Pos2::new(tr.left() + 14.0, tr.center().y),
            6.0,
            Color32::from_rgb(cr, cg, cb),
        );
        painter.galley(
            Pos2::new(tr.left() + 28.0, tr.center().y - galley.size().y / 2.0),
            galley,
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
