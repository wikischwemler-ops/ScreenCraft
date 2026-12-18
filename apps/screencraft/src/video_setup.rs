//! Video mode of the capture overlay (VREQ-02, VREQ-03): after selecting,
//! the region stays adjustable with eight handles and a toolbar below it
//! starts the recording.

use crate::egui::{self, Align2, Color32, FontId, Pos2, Rect as ERect, Stroke, StrokeKind, Vec2};
use sc_core::geometry::Rect;
use sc_core::video::{apply_preset, even_size, size_presets, SizePreset};
use sc_platform::video::audio::Device;

const RED: Color32 = Color32::from_rgb(239, 48, 56);
/// Region frame: the orange of the app, like the capture frame.
const FRAME: Color32 = Color32::from_rgb(244, 120, 40);
const BAR: Color32 = Color32::from_rgb(30, 33, 41);
pub const BAR_W: f32 = 640.0;
pub const BAR_H: f32 = 64.0;

/// What the user is dragging.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Grip {
    Move,
    /// Edges: left, top, right, bottom.
    Edges(bool, bool, bool, bool),
}

/// Choices made in the toolbar.
#[derive(Debug, Clone)]
pub struct Setup {
    pub region: Rect,
    pub microphone: bool,
    pub device: String,
    pub system_sound: bool,
    pub devices: Vec<Device>,
    pub presets: Vec<SizePreset>,
    /// Drag in progress: grip, start pointer, start region.
    pub grip: Option<(Grip, (i32, i32), Rect)>,
    /// Open list: 0 = microphones, 1 = sizes.
    pub menu: Option<u8>,
}

/// Result of the toolbar for this frame.
pub enum BarAction {
    None,
    Record,
    Cancel,
}

impl Setup {
    pub fn new(region: Rect, displays: &[Rect], cfg: &sc_core::config::VideoConfig) -> Setup {
        Setup {
            region: even_size(region),
            microphone: cfg.microphone,
            device: cfg.microphone_device.clone(),
            system_sound: cfg.system_sound,
            devices: sc_platform::video::audio::microphones(),
            presets: size_presets(displays),
            grip: None,
            menu: None,
        }
    }

    /// Which grip is under a desktop point; `tol` in desktop pixels.
    pub fn grip_at(&self, x: i32, y: i32, tol: i32) -> Option<Grip> {
        let r = self.region;
        let (l, t, rr, b) = (r.x, r.y, r.x + r.w as i32, r.y + r.h as i32);
        let near = |a: i32, v: i32| (a - v).abs() <= tol;
        let inside_x = x >= l - tol && x <= rr + tol;
        let inside_y = y >= t - tol && y <= b + tol;
        if !(inside_x && inside_y) {
            return None;
        }
        let (gl, gt, gr, gb) = (near(x, l), near(y, t), near(x, rr), near(y, b));
        if gl || gt || gr || gb {
            return Some(Grip::Edges(gl, gt, gr && !gl, gb && !gt));
        }
        if x > l && x < rr && y > t && y < b {
            return Some(Grip::Move);
        }
        None
    }

    /// Applies a drag from `start` to `now` (desktop pixels), kept in `desk`.
    pub fn drag_to(&mut self, now: (i32, i32), desk: Rect) {
        let Some((grip, start, r0)) = self.grip else {
            return;
        };
        let (dx, dy) = (now.0 - start.0, now.1 - start.1);
        let (mut l, mut t) = (r0.x, r0.y);
        let (mut r, mut b) = (r0.x + r0.w as i32, r0.y + r0.h as i32);
        match grip {
            Grip::Move => {
                let (w, h) = (r0.w as i32, r0.h as i32);
                l = (l + dx).clamp(desk.x, desk.x + desk.w as i32 - w);
                t = (t + dy).clamp(desk.y, desk.y + desk.h as i32 - h);
                r = l + w;
                b = t + h;
            }
            Grip::Edges(gl, gt, gr, gb) => {
                if gl {
                    l = (l + dx).clamp(desk.x, r - 16);
                }
                if gt {
                    t = (t + dy).clamp(desk.y, b - 16);
                }
                if gr {
                    r = (r + dx).clamp(l + 16, desk.x + desk.w as i32);
                }
                if gb {
                    b = (b + dy).clamp(t + 16, desk.y + desk.h as i32);
                }
            }
        }
        self.region = even_size(Rect::new(l, t, (r - l) as u32, (b - t) as u32));
    }

    /// Mouse cursor shape for a grip.
    pub fn cursor_for(g: Grip) -> egui::CursorIcon {
        match g {
            Grip::Move => egui::CursorIcon::Move,
            Grip::Edges(l, t, r, b) => match (l || r, t || b) {
                (true, true) if (l && t) || (r && b) => egui::CursorIcon::ResizeNwSe,
                (true, true) => egui::CursorIcon::ResizeNeSw,
                (true, false) => egui::CursorIcon::ResizeHorizontal,
                _ => egui::CursorIcon::ResizeVertical,
            },
        }
    }

    /// Paints frame, handles and the width label of the region.
    pub fn paint_frame(&self, painter: &egui::Painter, r: ERect) {
        painter.rect_stroke(r, 0.0, Stroke::new(2.0_f32, FRAME), StrokeKind::Outside);
        let c = r.center();
        for p in [
            r.left_top(),
            Pos2::new(c.x, r.top()),
            r.right_top(),
            Pos2::new(r.right(), c.y),
            r.right_bottom(),
            Pos2::new(c.x, r.bottom()),
            r.left_bottom(),
            Pos2::new(r.left(), c.y),
        ] {
            painter.circle_filled(p, 5.0, Color32::WHITE);
            painter.circle_stroke(p, 5.0, Stroke::new(1.35_f32, FRAME));
        }
        let label = format!("{} × {}", self.region.w, self.region.h);
        let g = painter.layout_no_wrap(label, FontId::proportional(13.0), Color32::WHITE);
        let at = Pos2::new(c.x - g.size().x / 2.0 - 8.0, (r.top() - 28.0).max(2.0));
        let bg = ERect::from_min_size(at, g.size() + Vec2::new(16.0, 8.0));
        painter.rect_filled(bg, 5.0, FRAME);
        painter.galley(at + Vec2::new(8.0, 4.0), g, Color32::WHITE);
    }

    /// Toolbar below (or above) the region; `r` is the region in points, `full` the monitor.
    pub fn bar_rect(r: ERect, full: ERect) -> ERect {
        let x = (r.center().x - BAR_W / 2.0).clamp(full.left() + 4.0, full.right() - BAR_W - 4.0);
        let below = r.bottom() + 10.0;
        let y = if below + BAR_H < full.bottom() - 4.0 {
            below
        } else if r.top() - 10.0 - BAR_H > full.top() + 4.0 {
            r.top() - 10.0 - BAR_H
        } else {
            r.bottom() - BAR_H - 10.0
        };
        ERect::from_min_size(Pos2::new(x, y), Vec2::new(BAR_W, BAR_H))
    }

    /// Draws the toolbar and handles its buttons. Everything is painted here
    /// in the dark look, independent of the light or dark style of the app.
    pub fn bar(&mut self, ui: &mut egui::Ui, bar: ERect, full: ERect, desk: Rect) -> BarAction {
        let mut action = BarAction::None;
        // the bar itself swallows presses, so they do not start a new region
        let _ = ui.interact(bar, ui.id().with("bar-bg"), egui::Sense::click_and_drag());
        ui.painter().rect(
            bar,
            10.0,
            BAR,
            Stroke::new(1.0_f32, Color32::from_gray(70)),
            StrokeKind::Inside,
        );
        let cy = bar.center().y;
        // record button
        let rec = ERect::from_center_size(Pos2::new(bar.left() + 36.0, cy), Vec2::splat(46.0));
        let resp = ui
            .interact(rec, ui.id().with("rec"), egui::Sense::click())
            .on_hover_text("Start recording");
        ui.painter()
            .circle_stroke(rec.center(), 21.0, Stroke::new(2.5_f32, RED));
        ui.painter()
            .circle_filled(rec.center(), if resp.hovered() { 17.0 } else { 15.0 }, RED);
        if resp.clicked() {
            action = BarAction::Record;
        }

        let x0 = bar.left() + 70.0;
        let at = |dx: f32, w: f32| {
            ERect::from_min_size(Pos2::new(x0 + dx, cy - 15.0), Vec2::new(w, 30.0))
        };
        if switch(
            ui,
            at(0.0, 118.0),
            self.microphone,
            "Microphone",
            "Record the microphone",
        ) {
            self.microphone = !self.microphone;
        }
        let name = if self.microphone {
            self.devices
                .iter()
                .find(|d| d.id == self.device)
                .map(|d| d.name.clone())
                .unwrap_or_else(|| "Default microphone".into())
        } else {
            "None".into()
        };
        let dev_r = at(122.0, 150.0);
        if chip(
            ui,
            dev_r,
            &short(&name, 20),
            true,
            "Choose the microphone, or None for no microphone",
        ) {
            self.menu = if self.menu == Some(0) { None } else { Some(0) };
        }
        if switch(
            ui,
            at(280.0, 128.0),
            self.system_sound,
            "System sound",
            "Record what the speakers play",
        ) {
            self.system_sound = !self.system_sound;
        }
        let size_r = at(414.0, 110.0);
        let size_text = format!("{} × {}", self.region.w, self.region.h);
        if chip(ui, size_r, &size_text, true, "Choose a size") {
            self.menu = if self.menu == Some(1) { None } else { Some(1) };
        }
        // close
        let x = ERect::from_center_size(Pos2::new(bar.right() - 20.0, cy), Vec2::splat(26.0));
        let xr = ui
            .interact(x, ui.id().with("close"), egui::Sense::click())
            .on_hover_text("Cancel (Esc)");
        ui.painter().text(
            x.center(),
            Align2::CENTER_CENTER,
            "✕",
            FontId::proportional(16.0),
            if xr.hovered() {
                Color32::WHITE
            } else {
                Color32::from_gray(170)
            },
        );
        if xr.clicked() {
            action = BarAction::Cancel;
        }

        // open list
        let items: Vec<(String, bool)> = match self.menu {
            Some(0) => [
                ("None".to_string(), !self.microphone),
                (
                    "Default microphone".to_string(),
                    self.microphone && self.device.is_empty(),
                ),
            ]
            .into_iter()
            .chain(
                self.devices
                    .iter()
                    .map(|d| (d.name.clone(), self.microphone && d.id == self.device)),
            )
            .collect(),
            Some(1) => self
                .presets
                .iter()
                .map(|p| {
                    (
                        p.label.clone(),
                        self.region.w == p.w && self.region.h == p.h,
                    )
                })
                .collect(),
            _ => Vec::new(),
        };
        if !items.is_empty() {
            let anchor = if self.menu == Some(0) { dev_r } else { size_r };
            let row = 26.0;
            let w = 280.0;
            let h = row * items.len() as f32 + 8.0;
            let x = anchor.left().min(full.right() - w - 4.0);
            let y = if bar.bottom() + 6.0 + h < full.bottom() {
                bar.bottom() + 6.0
            } else {
                bar.top() - 6.0 - h
            };
            let list = ERect::from_min_size(Pos2::new(x, y), Vec2::new(w, h));
            let _ = ui.interact(list, ui.id().with("list-bg"), egui::Sense::click_and_drag());
            ui.painter().rect(
                list,
                8.0,
                BAR,
                Stroke::new(1.0_f32, Color32::from_gray(80)),
                StrokeKind::Inside,
            );
            let mut picked = None;
            for (i, (label, on)) in items.iter().enumerate() {
                let rr = ERect::from_min_size(
                    Pos2::new(x + 4.0, y + 4.0 + i as f32 * row),
                    Vec2::new(w - 8.0, row),
                );
                let r = ui.interact(rr, ui.id().with(("item", i)), egui::Sense::click());
                if r.hovered() || *on {
                    let fill = if r.hovered() {
                        Color32::from_gray(64)
                    } else {
                        Color32::from_gray(48)
                    };
                    ui.painter().rect_filled(rr, 5.0, fill);
                }
                ui.painter().text(
                    Pos2::new(rr.left() + 10.0, rr.center().y),
                    Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(13.0),
                    Color32::from_gray(235),
                );
                if r.clicked() {
                    picked = Some(i);
                }
            }
            if let Some(i) = picked {
                match self.menu {
                    Some(0) => {
                        // 0 = None (no microphone), 1 = default, then the devices
                        self.microphone = i > 0;
                        if i == 1 {
                            self.device = String::new();
                        } else if i > 1 {
                            self.device = self.devices[i - 2].id.clone();
                        }
                    }
                    Some(1) => {
                        let p = self.presets[i].clone();
                        self.region = even_size(apply_preset(self.region, &p, desk));
                    }
                    _ => {}
                }
                self.menu = None;
            } else {
                // a click elsewhere closes the list
                let clicked_out = ui.input(|i| {
                    i.pointer.any_click()
                        && i.pointer.interact_pos().is_some_and(|p| {
                            !list.contains(p) && !dev_r.contains(p) && !size_r.contains(p)
                        })
                });
                if clicked_out {
                    self.menu = None;
                }
            }
        }
        action
    }
}

/// On/off switch with a round lamp and a label; returns true when clicked.
fn switch(ui: &mut egui::Ui, r: ERect, on: bool, text: &str, tip: &str) -> bool {
    let resp = ui
        .interact(r, ui.id().with(text), egui::Sense::click())
        .on_hover_text(tip);
    if resp.hovered() {
        ui.painter().rect_filled(r, 6.0, Color32::from_gray(48));
    }
    let lamp = Pos2::new(r.left() + 14.0, r.center().y);
    if on {
        ui.painter().circle_filled(lamp, 6.0, RED);
    } else {
        ui.painter()
            .circle_stroke(lamp, 6.0, Stroke::new(1.5_f32, Color32::from_gray(150)));
    }
    ui.painter().text(
        Pos2::new(r.left() + 26.0, r.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(13.0),
        if on {
            Color32::WHITE
        } else {
            Color32::from_gray(170)
        },
    );
    resp.clicked()
}

/// Field that opens a list; returns true when clicked.
fn chip(ui: &mut egui::Ui, r: ERect, text: &str, enabled: bool, tip: &str) -> bool {
    let resp = ui
        .interact(
            r,
            ui.id().with(("chip", r.left() as i32)),
            egui::Sense::click(),
        )
        .on_hover_text(tip);
    let fill = if resp.hovered() && enabled {
        Color32::from_gray(64)
    } else {
        Color32::from_gray(48)
    };
    ui.painter().rect_filled(r, 6.0, fill);
    let color = if enabled {
        Color32::from_gray(235)
    } else {
        Color32::from_gray(120)
    };
    ui.painter().text(
        Pos2::new(r.left() + 10.0, r.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(13.0),
        color,
    );
    ui.painter().text(
        Pos2::new(r.right() - 10.0, r.center().y),
        Align2::CENTER_CENTER,
        "▾",
        FontId::proportional(13.0),
        color,
    );
    resp.clicked() && enabled
}

fn short(s: &str, n: usize) -> String {
    if s.chars().count() <= n {
        s.to_string()
    } else {
        s.chars().take(n - 1).collect::<String>() + "…"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(r: Rect) -> Setup {
        Setup {
            region: r,
            microphone: false,
            device: String::new(),
            system_sound: false,
            devices: Vec::new(),
            presets: Vec::new(),
            grip: None,
            menu: None,
        }
    }

    #[test]
    fn grips_and_dragging() {
        let desk = Rect::new(0, 0, 1920, 1200);
        let mut s = setup(Rect::new(100, 100, 400, 300));
        assert_eq!(s.grip_at(300, 250, 6), Some(Grip::Move));
        assert_eq!(
            s.grip_at(101, 250, 6),
            Some(Grip::Edges(true, false, false, false))
        );
        assert_eq!(
            s.grip_at(500, 400, 6),
            Some(Grip::Edges(false, false, true, true))
        );
        assert_eq!(s.grip_at(900, 900, 6), None);
        s.grip = Some((Grip::Move, (300, 250), s.region));
        s.drag_to((2000, 250), desk);
        assert_eq!(s.region, Rect::new(1520, 100, 400, 300));
        s.grip = Some((Grip::Edges(false, false, true, true), (1920, 400), s.region));
        s.drag_to((1700, 351), desk);
        assert_eq!(s.region, Rect::new(1520, 100, 180, 250));
    }
}
