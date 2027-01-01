//! Editor (REQ-18 to REQ-22).
//!
//! A background thread renders the final image with `sc_core::render`. During a
//! drawing or move operation the UI thread only paints a lightweight preview
//! so that interaction stays smooth.

use crate::editor_place::{self, Place};
use crate::egui::{self, Color32, Pos2, Rect as ERect, RichText, Sense, Stroke, StrokeKind, Vec2};
use crate::icons::{self, Icon};
use crate::jobs;
use crate::measure;
use crate::theme;
use crate::widgets::{self, Kind, ToastKind, Toasts};
use sc_core::document::{
    rotate_pt, step_radius, Annotations, Color, Corner, Dash, Effects, FontFace, Handle, Heads,
    Item, Numbering, Project, Pt, Shape, Sides, StepKind, Style, Torn,
};
use sc_core::geometry::Rect;
use sc_core::history::History;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Mutex;
use std::time::Instant;

pub struct ShowResult {
    pub keep: bool,
    pub saved: bool,
    /// Open the previous (-1) or next (+1) image of the library in this window.
    pub navigate: Option<i32>,
    /// F12: the next design of the program.
    pub next_design: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tool {
    Select,
    Arrow,
    Line,
    Rect,
    Ellipse,
    Text,
    Step,
    Highlight,
    Blur,
    Freehand,
    Crop,
    RoundRect,
    Brace,
    Callout,
    Magnify,
    Spotlight,
    SoftBlur,
    Marker,
}

const TOOLS: [(Tool, &str, egui::Key); 18] = [
    (Tool::Select, "Select", egui::Key::V),
    (Tool::Arrow, "Arrow", egui::Key::A),
    (Tool::Line, "Line", egui::Key::L),
    (Tool::Rect, "Rectangle", egui::Key::R),
    (Tool::RoundRect, "Rounded rectangle", egui::Key::U),
    (Tool::Ellipse, "Ellipse", egui::Key::E),
    (Tool::Brace, "Curly brace", egui::Key::G),
    (Tool::Text, "Text", egui::Key::T),
    (Tool::Callout, "Speech bubble", egui::Key::K),
    (Tool::Step, "Step number", egui::Key::N),
    (Tool::Highlight, "Highlight area", egui::Key::H),
    (Tool::Marker, "Highlighter pen", egui::Key::P),
    (Tool::Freehand, "Freehand", egui::Key::F),
    (Tool::Blur, "Pixelate", egui::Key::B),
    (Tool::SoftBlur, "Blur", egui::Key::Q),
    (Tool::Spotlight, "Spotlight", egui::Key::O),
    (Tool::Magnify, "Magnifier", egui::Key::M),
    (Tool::Crop, "Crop", egui::Key::X),
];

/// Drawing options used for new objects ("Set as default"); kept while the app runs.
static DEFAULT_STYLE: Mutex<Option<(Color, f32, Style)>> = Mutex::new(None);

/// Tools that share one set of designs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    #[default]
    Line,
    Box,
    Ellipse,
    Brace,
    Text,
    Number,
    Highlight,
    Pen,
}

fn group_of_tool(t: Tool) -> Option<Group> {
    Some(match t {
        Tool::Arrow | Tool::Line => Group::Line,
        Tool::Rect | Tool::RoundRect => Group::Box,
        Tool::Ellipse => Group::Ellipse,
        Tool::Brace => Group::Brace,
        Tool::Text | Tool::Callout => Group::Text,
        Tool::Step => Group::Number,
        Tool::Highlight | Tool::Marker => Group::Highlight,
        Tool::Freehand => Group::Pen,
        _ => return None,
    })
}

fn group_of_shape(s: &Shape) -> Option<Group> {
    Some(match s {
        Shape::Arrow { .. } | Shape::Line { .. } => Group::Line,
        Shape::Rect { .. } | Shape::RoundRect { .. } => Group::Box,
        Shape::Ellipse { .. } => Group::Ellipse,
        Shape::Brace { .. } => Group::Brace,
        Shape::Text { .. } | Shape::Callout { .. } => Group::Text,
        Shape::Step { .. } => Group::Number,
        Shape::Highlight { .. } | Shape::Marker { .. } => Group::Highlight,
        Shape::Freehand { .. } => Group::Pen,
        _ => return None,
    })
}

/// A saved design: colour, width and style in one click (keys 1-9).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Design {
    #[serde(default)]
    pub group: Group,
    /// Line group: arrow (else plain line).
    #[serde(default = "yes")]
    pub arrow: bool,
    pub color: Color,
    pub width: f32,
    #[serde(default)]
    pub style: Style,
    /// Text group: background in the text colour.
    #[serde(default)]
    pub text_bg: bool,
}

fn yes() -> bool {
    true
}

const MAX_DESIGNS: usize = 12;

fn default_designs() -> Vec<Design> {
    let st = |f: &dyn Fn(&mut Style)| {
        let mut s = Style::default();
        f(&mut s);
        s
    };
    let base = |group, color, width, style| Design {
        group,
        arrow: true,
        color,
        width,
        style,
        text_bg: false,
    };
    let red = Color::RED;
    let pink = Color::rgb(236, 72, 153);
    let green = Color::rgb(132, 204, 22);
    let blue = Color::rgb(14, 165, 233);
    let dark = Color::rgb(40, 40, 44);
    let white = Color::WHITE;
    let mut v = vec![
        base(Group::Line, red, 4.0, Style::default()),
        base(Group::Line, pink, 4.0, Style::default()),
        base(Group::Line, green, 4.0, Style::default()),
        base(Group::Line, blue, 4.0, Style::default()),
        base(Group::Line, red, 2.5, Style::default()),
        base(Group::Line, red, 3.0, st(&|s| s.heads = Heads::Both)),
        Design {
            arrow: false,
            ..base(
                Group::Line,
                Color::rgb(120, 120, 120),
                3.0,
                Style::default(),
            )
        },
        base(Group::Line, red, 9.0, st(&|s| s.shadow = true)),
    ];
    // text and speech bubbles: text colour on a fill
    for (fg, fill, f) in [
        (white, red, 0u8),
        (dark, white, 0),
        (blue, white, 1),
        (white, green, 2),
        (white, pink, 0),
        (white, Color::rgb(2, 132, 199), 0),
    ] {
        v.push(base(
            Group::Text,
            fg,
            3.0,
            st(&|s| {
                s.fill = Some(fill);
                s.outline = f == 1;
                if f == 2 {
                    s.font = FontFace::Hand;
                    s.italic = true;
                }
            }),
        ));
    }
    for c in [red, pink, green, blue, dark] {
        v.push(base(Group::Number, c, 3.0, Style::default()));
    }
    for (c, kind, numbering) in [
        (red, StepKind::Pin, Numbering::Arabic),
        (blue, StepKind::Square, Numbering::Letters),
        (green, StepKind::Pointer, Numbering::Arabic),
        (dark, StepKind::Circle, Numbering::Roman),
    ] {
        v.push(base(
            Group::Number,
            c,
            3.0,
            st(&|s| {
                s.step_kind = kind;
                s.numbering = numbering;
            }),
        ));
    }
    // see-through colour over an area, visible on dark and light images
    for c in [
        Color::YELLOW,
        pink,
        green,
        Color::rgb(125, 211, 252),
        red,
        blue,
    ] {
        v.push(base(
            Group::Highlight,
            c,
            18.0,
            st(&|s| {
                s.tint = true;
                s.opacity = 40;
            }),
        ));
    }
    for g in [Group::Ellipse, Group::Box] {
        for c in [red, pink, green, blue] {
            v.push(base(g, c, 4.0, Style::default()));
        }
        v.push(base(
            g,
            Color::rgb(70, 70, 76),
            2.0,
            st(&|s| s.fill = Some(dark)),
        ));
    }
    // curly braces, red with a fill that fades out towards the open side
    for sides in [Sides::Left, Sides::Right, Sides::Top, Sides::Bottom] {
        v.push(base(
            Group::Brace,
            red,
            2.0,
            st(&|s| {
                s.sides = sides;
                s.fill = Some(Color { a: 70, ..red });
                s.fill_fade = true;
                s.shadow = true;
                s.shadow_strength = 40;
            }),
        ));
    }
    for c in [red, blue, green, dark] {
        v.push(base(Group::Pen, c, 4.0, Style::default()));
    }
    v
}

/// File with the saved designs (set by the app, next to the configuration).
static DESIGNS_FILE: Mutex<Option<PathBuf>> = Mutex::new(None);
static DESIGNS: Mutex<Option<Vec<Design>>> = Mutex::new(None);

pub fn set_designs_file(path: PathBuf) {
    if let Ok(mut g) = DESIGNS_FILE.lock() {
        *g = Some(path);
    }
}

fn designs() -> Vec<Design> {
    let mut g = match DESIGNS.lock() {
        Ok(g) => g,
        Err(_) => return default_designs(),
    };
    if g.is_none() {
        let file = DESIGNS_FILE.lock().ok().and_then(|f| f.clone());
        let loaded = file
            .and_then(|f| std::fs::read_to_string(f).ok())
            .and_then(|t| serde_json::from_str::<Vec<Design>>(&t).ok());
        let list = match loaded {
            Some(mut v) => {
                // designs added in a later version appear in saved lists too
                if !v.iter().any(|d| d.group == Group::Brace) {
                    v.extend(
                        default_designs()
                            .into_iter()
                            .filter(|d| d.group == Group::Brace),
                    );
                }
                v
            }
            None => default_designs(),
        };
        *g = Some(list);
    }
    g.clone().unwrap_or_default()
}

fn store_designs(list: Vec<Design>) {
    if let Some(f) = DESIGNS_FILE.lock().ok().and_then(|f| f.clone()) {
        if let Ok(t) = serde_json::to_string_pretty(&list) {
            let _ = std::fs::write(f, t);
        }
    }
    if let Ok(mut g) = DESIGNS.lock() {
        *g = Some(list);
    }
}

const PALETTE: [Color; 8] = [
    Color::RED,
    Color::rgb(234, 88, 12),
    Color::YELLOW,
    Color::rgb(22, 163, 74),
    Color::rgb(37, 99, 235),
    Color::rgb(147, 51, 234),
    Color::BLACK,
    Color::WHITE,
];

/// Selection frame and grips on the image (independent of the theme).
const ACCENT: Color32 = Color32::from_rgb(14, 165, 233);

pub struct Editor {
    pub path: PathBuf,
    id: egui::ViewportId,
    project: Project,
    history: History<Project>,
    tool: Tool,
    color: Color,
    width: f32,
    text_size: f32,
    text_bg: bool,
    /// Number for the next step circle, set by the user (else the next free one).
    step_next: Option<u32>,
    /// Stroke width while a blur tool is active, blur strength otherwise.
    other_width: f32,
    /// Opacity while the highlight tool is active, of the other tools otherwise.
    other_opacity: u8,
    /// Options window for the tool without a selection.
    options_open: bool,
    /// The options window was closed for this selected object.
    options_closed_for: Option<u64>,
    /// Place of the options window after the user dragged it by its title;
    /// it then stays there (double-click on the title puts it back).
    options_pos: Option<Pos2>,
    /// Designs flyout: tool and its icon rectangle.
    flyout: Option<(Tool, ERect)>,
    /// Tool icon under the pointer and since when (opens its flyout after a moment);
    /// infinite once the flyout has opened, so that it opens only once.
    hover_tool: Option<(Tool, f64)>,
    /// Double-click on a step circle: put the cursor into its number field.
    focus_number: bool,
    selected: Option<u64>,
    drag_from: Option<Pt>,
    drag_to: Option<Pt>,
    points: Vec<Pt>,
    /// Object being moved (no grip) or reshaped (grip): id, grip, press point, current point.
    moving: Option<(u64, Option<Handle>, Pt, Pt)>,
    text_edit: Option<(Pt, String, bool)>,
    /// Text object that is being edited again (double-click).
    editing_text: Option<u64>,
    /// Copied object for paste (context menu, Ctrl+C / Ctrl+V while an object is selected).
    object_clip: Option<Item>,
    /// Drawing options for new objects and the selection.
    style: Style,
    /// Corner radius of new rounded rectangles.
    radius: f32,
    /// Enlargement of new magnifiers.
    lens_zoom: f32,
    /// New spotlights are round.
    spot_round: bool,
    /// Image effects while a slider is dragged.
    fx_draft: Option<Effects>,
    /// Rotation of the selection while its slider is dragged.
    rot_draft: Option<f32>,
    /// Alignment guides while moving: (vertical, position in image pixels).
    guides: Vec<(bool, f32)>,
    crop: Option<(Pt, Pt)>,
    tex: Option<egui::TextureHandle>,
    gen: u64,
    shown_gen: u64,
    hidden_item: Option<u64>,
    render_tx: Sender<(u64, Project)>,
    render_rx: Receiver<(u64, egui::ColorImage)>,
    dirty: bool,
    /// Result of opening the print dialog.
    print_rx: Option<Receiver<Result<(), String>>>,
    /// Browse to the previous or next image once the save has finished.
    nav_after_save: Option<i32>,
    /// State at open or last save: undo back to it means nothing is left to save.
    clean: (Annotations, Effects, (u32, u32)),
    zoom: Option<f32>,
    save_rx: Option<Receiver<Result<(), String>>>,
    close_after_save: bool,
    confirm_close: bool,
    status: Option<(String, bool)>,
    toasts: Toasts,
    last_scale: f32,
    focus: bool,
    /// Place and size of the window, set when it is first shown.
    place: Option<Place>,
    frame_log: Vec<(f32, f32)>,
}

impl Editor {
    pub fn new(
        ctx: &egui::Context,
        path: PathBuf,
        project: Project,
        _events: Sender<crate::app::Event>,
    ) -> Self {
        let (render_tx, worker_rx) = channel::<(u64, Project)>();
        let (worker_tx, render_rx) = channel::<(u64, egui::ColorImage)>();
        let rctx = ctx.clone();
        std::thread::spawn(move || {
            while let Ok(mut job) = worker_rx.recv() {
                // render only the newest request
                while let Ok(newer) = worker_rx.try_recv() {
                    job = newer;
                }
                let t = Instant::now();
                let img = sc_core::render::render(&job.1);
                let ci = egui::ColorImage::from_rgba_unmultiplied(
                    [img.width() as usize, img.height() as usize],
                    img.as_raw(),
                );
                measure::record("editor_render_ms", t.elapsed().as_secs_f64() * 1000.0);
                if worker_tx.send((job.0, ci)).is_err() {
                    break;
                }
                rctx.request_repaint();
            }
        });
        let id = egui::ViewportId::from_hash_of(("screencraft-editor", &path));
        let clean = (
            project.annotations.clone(),
            project.effects.clone(),
            project.base.dimensions(),
        );
        let mut ed = Self {
            path,
            id,
            project,
            history: History::new(100),
            tool: Tool::Arrow,
            color: Color::RED,
            width: 4.0,
            text_size: 22.0,
            text_bg: false,
            step_next: None,
            other_width: 4.0,
            other_opacity: 40,
            options_open: false,
            options_closed_for: None,
            options_pos: None,
            flyout: None,
            hover_tool: None,
            focus_number: false,
            selected: None,
            drag_from: None,
            drag_to: None,
            points: Vec::new(),
            moving: None,
            editing_text: None,
            object_clip: None,
            style: Style::default(),
            radius: 14.0,
            lens_zoom: 2.0,
            spot_round: false,
            fx_draft: None,
            rot_draft: None,
            guides: Vec::new(),
            text_edit: None,
            crop: None,
            tex: None,
            gen: 0,
            shown_gen: 0,
            hidden_item: None,
            render_tx,
            render_rx,
            dirty: false,
            clean,
            zoom: None,
            save_rx: None,
            close_after_save: false,
            confirm_close: false,
            status: None,
            toasts: Toasts::default(),
            last_scale: 1.0,
            focus: true,
            place: None,
            frame_log: Vec::new(),
            nav_after_save: None,
            print_rx: None,
        };
        if let Some((c, w, st)) = DEFAULT_STYLE.lock().ok().and_then(|g| g.clone()) {
            ed.color = c;
            ed.width = w;
            ed.style = st;
        }
        ed.request_render(ctx);
        ed
    }

    pub fn focus(&mut self) {
        self.focus = true;
    }

    /// Shows another image in this window (browsing the library); tool and style stay.
    pub fn replace(&mut self, ctx: &egui::Context, path: PathBuf, project: Project) {
        self.clean = (
            project.annotations.clone(),
            project.effects.clone(),
            project.base.dimensions(),
        );
        self.path = path;
        self.project = project;
        self.history = History::new(100);
        self.dirty = false;
        self.selected = None;
        self.drag_from = None;
        self.drag_to = None;
        self.points.clear();
        self.moving = None;
        self.editing_text = None;
        self.object_clip = None;
        self.fx_draft = None;
        self.rot_draft = None;
        self.guides.clear();
        self.text_edit = None;
        self.crop = None;
        self.hidden_item = None;
        self.zoom = None;
        self.confirm_close = false;
        self.status = None;
        self.step_next = None;
        self.tex = None;
        self.request_render(ctx);
    }

    /// Previous or next image; unsaved changes are saved first.
    fn navigate(&mut self, ctx: &egui::Context, dir: i32, result: &mut ShowResult) {
        if self.save_rx.is_some() {
            return;
        }
        if self.dirty {
            self.save(ctx, false);
            self.nav_after_save = Some(dir);
        } else {
            result.navigate = Some(dir);
        }
    }

    fn request_render(&mut self, ctx: &egui::Context) {
        self.gen += 1;
        let mut p = self.project.clone();
        if let Some(h) = self.hidden_item {
            p.annotations.remove(h);
        }
        // Show the base image immediately on open, before the background job is done.
        if self.tex.is_none() {
            let base = &self.project.base;
            let ci = egui::ColorImage::from_rgba_unmultiplied(
                [base.width() as usize, base.height() as usize],
                base.as_raw(),
            );
            self.tex = Some(ctx.load_texture("editor", ci, egui::TextureOptions::LINEAR));
        }
        let _ = self.render_tx.send((self.gen, p));
    }

    fn change(&mut self, ctx: &egui::Context, f: impl FnOnce(&mut Project)) {
        self.history.record(self.project.clone());
        f(&mut self.project);
        self.dirty = true;
        self.request_render(ctx);
    }

    pub fn show(&mut self, ctx: &egui::Context) -> ShowResult {
        let title = format!(
            "{}{} – ScreenCraft Editor",
            if self.dirty { "● " } else { "" },
            self.path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        );
        let place = self.place.get_or_insert_with(Place::new);
        let mut builder = egui::ViewportBuilder::default()
            .with_title(title)
            .with_inner_size(place.size)
            .with_min_inner_size(editor_place::LEAST)
            .with_icon(crate::icon::data());
        if let Some(pos) = place.pos {
            builder = builder.with_position(pos);
        }
        let id = self.id;
        ctx.show_viewport_immediate(id, builder, |ctx, _| {
            if let Some(place) = &mut self.place {
                place.update(ctx);
            }
            crate::theme::sync_modifiers(ctx);
            self.ui(ctx)
        })
    }

    fn ui(&mut self, ctx: &egui::Context) -> ShowResult {
        let t_frame = Instant::now();
        let mut result = ShowResult {
            keep: true,
            saved: false,
            navigate: None,
            next_design: ctx
                .input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F12)),
        };
        if std::mem::take(&mut self.focus) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            // title bar in the colour of the look
            sc_platform::style::style_own_windows(theme::is_dark());
        }

        // take over finished background renderings
        while let Ok((g, img)) = self.render_rx.try_recv() {
            if g >= self.shown_gen {
                self.shown_gen = g;
                if let Some(t) = &mut self.tex {
                    t.set(img, egui::TextureOptions::LINEAR);
                }
            }
        }
        if let Some(rx) = &self.print_rx {
            if let Ok(r) = rx.try_recv() {
                self.print_rx = None;
                self.status = Some(match r {
                    Ok(()) => ("Print dialog opened".into(), false),
                    Err(e) => (format!("Printing failed: {e}"), true),
                });
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }
        if let Some(rx) = &self.save_rx {
            if let Ok(r) = rx.try_recv() {
                self.save_rx = None;
                match r {
                    Ok(()) => {
                        self.dirty = false;
                        self.clean = (
                            self.project.annotations.clone(),
                            self.project.effects.clone(),
                            self.project.base.dimensions(),
                        );
                        result.saved = true;
                        self.status = Some(("Saved and copied to the clipboard".into(), false));
                        if self.close_after_save {
                            result.keep = false;
                        }
                        result.navigate = self.nav_after_save.take();
                    }
                    Err(e) => {
                        self.close_after_save = false;
                        self.nav_after_save = None;
                        self.status = Some((format!("Saving failed: {e}"), true));
                    }
                }
            }
        }

        if ctx.input(|i| i.viewport().close_requested()) {
            if self.dirty {
                self.confirm_close = true;
            } else {
                result.keep = false;
                return result;
            }
        }

        self.toolbar(ctx, &mut result);
        self.status_bar(ctx);
        self.canvas(ctx);
        self.shortcuts(ctx, &mut result);
        self.close_dialog(ctx, &mut result);

        if self.drag_from.is_some() || self.moving.is_some() || !self.points.is_empty() {
            let dt = ctx.input(|i| i.unstable_dt) * 1000.0;
            self.frame_log
                .push((dt, t_frame.elapsed().as_secs_f32() * 1000.0));
        } else if !self.frame_log.is_empty() {
            if measure::enabled() && self.frame_log.len() > 5 {
                let n = self.frame_log.len() as f64;
                let avg_dt = self
                    .frame_log
                    .iter()
                    .skip(1)
                    .map(|x| f64::from(x.0))
                    .sum::<f64>()
                    / (n - 1.0);
                let avg_cpu = self.frame_log.iter().map(|x| f64::from(x.1)).sum::<f64>() / n;
                let max_cpu = self
                    .frame_log
                    .iter()
                    .map(|x| f64::from(x.1))
                    .fold(0.0, f64::max);
                measure::record("editor_paint_frame_interval_ms", avg_dt);
                measure::record("editor_paint_ui_cpu_mean_ms", avg_cpu);
                measure::record("editor_paint_ui_cpu_max_ms", max_cpu);
            }
            self.frame_log.clear();
        }
        if self.save_rx.is_some() || self.shown_gen < self.gen {
            ctx.request_repaint();
        }
        result
    }

    fn toolbar(&mut self, ctx: &egui::Context, result: &mut ShowResult) {
        // the header drops parts step by step so that nothing overlaps: first the
        // name (its width counts), then the wide save button, then the zoom value
        let width = ctx.screen_rect().width();
        let name = self
            .path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let title_width = ctx.fonts(|f| {
            f.layout_no_wrap(format!("{name}  ●"), theme::strong(14.0), Color32::WHITE)
                .size()
                .x
        });
        let compact = width < title_width.max(80.0) + 920.0;
        let narrow = width < 885.0;
        let tiny = width < 765.0;
        egui::TopBottomPanel::top("editor-header")
            .exact_height(58.0)
            .frame(
                egui::Frame::NONE
                    .fill(theme::panel())
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .stroke(Stroke::new(1.0_f32, theme::border())),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    theme::gradient_rect(
                        ui.painter(),
                        r,
                        8.0,
                        theme::accent_fill(),
                        theme::accent_fill_2(),
                    );
                    icons::paint_at(
                        ui.painter(),
                        r.center(),
                        18.0,
                        Icon::Edit,
                        theme::on_accent(),
                    );
                    if !compact {
                        ui.vertical(|ui| {
                            ui.add_space(-2.0);
                            let title = if self.dirty {
                                format!("{name}  ●")
                            } else {
                                name
                            };
                            ui.label(RichText::new(title).font(theme::strong(14.0)));
                            ui.add_space(-6.0);
                            ui.label(
                                RichText::new(format!(
                                    "{} × {} px",
                                    self.project.width(),
                                    self.project.height()
                                ))
                                .font(theme::font(11.5))
                                .color(theme::muted()),
                            );
                        });
                    }
                    ui.add_space(8.0);
                    if widgets::icon_button(
                        ui,
                        Icon::Prev,
                        "Previous image (Alt+Left); changes are saved first",
                        true,
                        false,
                    )
                    .clicked()
                    {
                        self.navigate(ctx, -1, result);
                    }
                    if widgets::icon_button(
                        ui,
                        Icon::Next,
                        "Next image (Alt+Right); changes are saved first",
                        true,
                        false,
                    )
                    .clicked()
                    {
                        self.navigate(ctx, 1, result);
                    }
                    group_line(ui);
                    if widgets::icon_button(
                        ui,
                        Icon::Undo,
                        "Undo (Ctrl+Z)",
                        self.history.can_undo(),
                        false,
                    )
                    .clicked()
                    {
                        self.undo(ctx);
                    }
                    if widgets::icon_button(
                        ui,
                        Icon::Redo,
                        "Redo (Ctrl+Y)",
                        self.history.can_redo(),
                        false,
                    )
                    .clicked()
                    {
                        self.redo(ctx);
                    }
                    group_line(ui);
                    let zoom_now = self.last_scale;
                    if widgets::icon_button(
                        ui,
                        Icon::ZoomOut,
                        "Zoom out (Ctrl+scroll)",
                        true,
                        false,
                    )
                    .clicked()
                    {
                        self.zoom = Some((zoom_now / 1.25).max(0.05));
                    }
                    if !tiny {
                        let (zr, zresp) =
                            ui.allocate_exact_size(Vec2::new(54.0, 30.0), Sense::click());
                        ui.painter().rect_filled(zr, theme::R_SM, theme::bg());
                        ui.painter().text(
                            zr.center(),
                            egui::Align2::CENTER_CENTER,
                            format!("{:.0} %", zoom_now * 100.0),
                            theme::font(12.5),
                            theme::text(),
                        );
                        if zresp.on_hover_text("Actual size").clicked() {
                            self.zoom = Some(1.0);
                        }
                    }
                    if widgets::icon_button(ui, Icon::ZoomIn, "Zoom in (Ctrl+scroll)", true, false)
                        .clicked()
                    {
                        self.zoom = Some((zoom_now * 1.25).min(8.0));
                    }
                    if widgets::icon_button(
                        ui,
                        Icon::Fit,
                        "Fit to window",
                        true,
                        self.zoom.is_none(),
                    )
                    .clicked()
                    {
                        self.zoom = None;
                    }
                    // saving and copying follow the zoom buttons, close stays on the right
                    let busy = self.save_rx.is_some();
                    group_line(ui);
                    let save_tip = if compact {
                        "Save"
                    } else {
                        "Save without closing"
                    };
                    if widgets::icon_button(ui, Icon::Save, save_tip, !busy, false).clicked() {
                        self.save(ctx, false);
                    }
                    if widgets::icon_button(ui, Icon::Print, "Print … (Ctrl+P)", true, false)
                        .clicked()
                    {
                        self.print();
                    }
                    if widgets::icon_button(ui, Icon::SaveAs, "Save as …", true, false).clicked()
                    {
                        self.save_as();
                    }
                    if compact {
                        if widgets::icon_button(ui, Icon::Copy, "Copy (Ctrl+C)", true, false)
                            .clicked()
                        {
                            self.copy();
                        }
                    } else if widgets::button_sized(
                        ui,
                        Some(Icon::Copy),
                        "Copy",
                        Kind::Secondary,
                        true,
                        true,
                        0.0,
                    )
                    .on_hover_text("Ctrl+C")
                    .clicked()
                    {
                        self.copy();
                    }
                    let label = if busy { "Saving …" } else { "Save & copy" };
                    let tip = "Save, copy to the clipboard and close (Ctrl+S)";
                    let save = if narrow {
                        widgets::icon_button(ui, Icon::Check, tip, !busy, !busy)
                    } else {
                        widgets::button_sized(
                            ui,
                            Some(Icon::Check),
                            label,
                            Kind::Primary,
                            !busy,
                            true,
                            160.0,
                        )
                        .on_hover_text(tip)
                    };
                    if save.clicked() {
                        self.save(ctx, true);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::icon_button(ui, Icon::Close, "Close", true, false).clicked() {
                            if self.dirty {
                                self.confirm_close = true;
                            } else {
                                result.keep = false;
                            }
                        }
                    });
                });
            });

        self.tool_bar(ctx);
        // tool palette on the left
        egui::SidePanel::left("editor-tools")
            .exact_width(64.0)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(theme::panel())
                    .inner_margin(egui::Margin::symmetric(15, 14))
                    .stroke(Stroke::new(1.0_f32, theme::border())),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 6.0;
                        for (i, (tool, label, key)) in TOOLS.iter().enumerate() {
                            if i == 1 || i == 6 || i == 9 || i == 12 || i == 16 {
                                let (r, _) =
                                    ui.allocate_exact_size(Vec2::new(34.0, 9.0), Sense::hover());
                                ui.painter().hline(
                                    r.x_range(),
                                    r.center().y,
                                    Stroke::new(1.0_f32, theme::border()),
                                );
                            }
                            let has_designs = group_of_tool(*tool).is_some();
                            let tip = if has_designs {
                                format!(
                                    "{label}   ({})\nRest the pointer here, double-click or right-click for designs",
                                    key.name()
                                )
                            } else {
                                format!("{label}   ({})", key.name())
                            };
                            let r = widgets::icon_button(
                                ui,
                                tool_icon(*tool),
                                &tip,
                                true,
                                self.tool == *tool,
                            );
                            if has_designs {
                                // small corner mark: designs behind this tool
                                let c = r.rect.right_bottom() - Vec2::new(4.0, 4.0);
                                ui.painter().add(egui::Shape::convex_polygon(
                                    vec![c, c - Vec2::new(5.0, 0.0), c - Vec2::new(0.0, 5.0)],
                                    theme::accent(),
                                    Stroke::NONE,
                                ));
                            }
                            // resting on the icon opens its designs after a moment
                            let mut rested = false;
                            if has_designs && r.hovered() {
                                let now = ui.input(|i| i.time);
                                match self.hover_tool {
                                    Some((t, since)) if t == *tool => {
                                        if now - since >= HOVER_OPEN {
                                            rested = self.flyout.is_none_or(|(f, _)| f != *tool);
                                            self.hover_tool = Some((*tool, f64::INFINITY));
                                        } else if since.is_finite() {
                                            // not after it has opened: an endless wait
                                            // is no valid duration and would panic
                                            ui.ctx().request_repaint_after(
                                                std::time::Duration::from_secs_f64(
                                                    (HOVER_OPEN - (now - since)).max(0.01),
                                                ),
                                            );
                                        }
                                    }
                                    _ => self.hover_tool = Some((*tool, now)),
                                }
                            } else if self.hover_tool.is_some_and(|(t, _)| t == *tool) {
                                self.hover_tool = None;
                            }
                            if rested {
                                self.flyout = Some((*tool, r.rect));
                            }
                            if has_designs && r.double_clicked() {
                                self.set_tool(*tool);
                                self.flyout = Some((*tool, r.rect));
                            }
                            let again = r.clicked() && self.tool == *tool;
                            if r.clicked() {
                                self.set_tool(*tool);
                            }
                            if has_designs && (again || r.secondary_clicked()) {
                                self.set_tool(*tool);
                                self.flyout = match self.flyout {
                                    Some((t, _)) if t == *tool => None,
                                    _ => Some((*tool, r.rect)),
                                };
                            }
                        }
                    });
            });

        // flyout with the designs of a tool, opened from its icon
        self.tool_flyout(ctx);
    }

    /// Slim bar next to the tool rail: colour, size and designs of the active tool.
    fn tool_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("editor-tool-bar")
            .exact_height(48.0)
            .frame(
                egui::Frame::NONE
                    .fill(theme::panel())
                    .inner_margin(egui::Margin::symmetric(14, 6))
                    .stroke(Stroke::new(1.0_f32, theme::border())),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    self.colour_swatches(ctx, ui, 28.0);
                    ui.add_space(10.0);
                    ui.separator();
                    let blurring = matches!(self.tool, Tool::Blur | Tool::SoftBlur);
                    let label = if blurring {
                        "Strength"
                    } else if self.tool == Tool::Step {
                        "Size"
                    } else {
                        "Stroke"
                    };
                    ui.label(RichText::new(label).color(theme::muted()));
                    // shorter in a narrow window, so that more designs are in view
                    let narrow = ctx.screen_rect().width() < 860.0;
                    ui.spacing_mut().slider_width = if narrow { 55.0 } else { 90.0 };
                    // the rail in the border colour: in the light look the normal
                    // widget fill is nearly the colour of the bar
                    ui.visuals_mut().widgets.inactive.bg_fill = theme::border();
                    let r = ui
                        .add(
                            widgets::NumSlider::new(&mut self.width, 1.0..=16.0)
                                .step_by(1.0)
                                .trailing_fill(true),
                        )
                        .on_hover_text("Thickness of the line in pixels");
                    if r.drag_stopped() || (r.changed() && !r.dragged()) {
                        self.apply_style_to_selected(ctx);
                    }
                    if let Some(g) = group_of_tool(self.tool) {
                        ui.add_space(6.0);
                        ui.separator();
                        // narrow window: a thin bar shows that there are more
                        // designs, and the normal wheel moves them
                        widgets::always_show_scroll_bar(ui);
                        ui.spacing_mut().scroll.floating_width = 3.0;
                        ui.style_mut().always_scroll_the_only_direction = true;
                        egui::ScrollArea::horizontal()
                            .id_salt("tool-bar-designs")
                            .max_width((ui.available_width() - 150.0).max(60.0))
                            // never taller than the bar
                            .max_height(36.0)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| self.design_row(ctx, ui, g));
                            });
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let shown = self.options_open
                            || self
                                .selected
                                .is_some_and(|id| self.options_closed_for != Some(id));
                        let label = if shown {
                            "Close options"
                        } else {
                            "All options"
                        };
                        if ui
                            .button(label)
                            .on_hover_text("Opacity, dash, shadow, text and image effects")
                            .clicked()
                        {
                            if shown {
                                self.options_open = false;
                                self.options_closed_for = self.selected;
                            } else {
                                self.options_open = true;
                                self.options_closed_for = None;
                            }
                        }
                    });
                });
            });
    }

    /// Designs of a group in one row (for the tool bar).
    fn design_row(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, g: Group) {
        // one row only: wrapping would make the 48 px bar taller (black strip)
        self.design_gallery_in(ctx, ui, g, false);
    }

    /// Options of the selected object next to it, or of the tool when opened.
    fn options_window(&mut self, ctx: &egui::Context, view: View, canvas: ERect) {
        let sel = self
            .selected
            .filter(|id| self.options_closed_for != Some(*id))
            .and_then(|id| self.project.annotations.get(id))
            .map(|i| i.bounds());
        if self.moving.is_some() || self.text_edit.is_some() || self.confirm_close {
            return;
        }
        let w = 256.0;
        let pos = match sel {
            Some((lo, hi)) => {
                let r = ERect::from_two_pos(view.to_screen(lo), view.to_screen(hi));
                let x = if r.right() + 18.0 + w < canvas.right() {
                    r.right() + 18.0
                } else if r.left() - 18.0 - w > canvas.left() {
                    r.left() - 18.0 - w
                } else {
                    canvas.right() - w - 12.0
                };
                Pos2::new(
                    x,
                    within(r.top(), canvas.top() + 8.0, canvas.bottom() - 200.0),
                )
            }
            None if self.options_open => Pos2::new(canvas.right() - w - 12.0, canvas.top() + 10.0),
            None => return,
        };
        let screen = ctx.screen_rect();
        let pos = Pos2::new(pos.x, pos.y.min(screen.bottom() - 320.0));
        // dragged by the user: keep that place, but always on screen
        let pos = self.options_pos.map_or(pos, |p| {
            Pos2::new(
                p.x.clamp(screen.left(), (screen.right() - w).max(screen.left())),
                p.y.clamp(screen.top(), (screen.bottom() - 60.0).max(screen.top())),
            )
        });
        let max_h = (screen.bottom() - pos.y - 16.0).max(260.0);
        let mut close = false;
        let mut drag = Vec2::ZERO;
        let mut reset = false;
        egui::Area::new(self.id.0.with("drawing-options"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(theme::surface())
                    .stroke(Stroke::new(1.0_f32, theme::border()))
                    .corner_radius(12.0)
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 8],
                        blur: 24,
                        spread: 0,
                        color: Color32::from_black_alpha(if theme::is_dark() { 120 } else { 45 }),
                    })
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.set_width(w - 28.0);
                        ui.horizontal(|ui| {
                            // grip: six drawn dots (the font has no grip glyph)
                            let (gr, grip) =
                                ui.allocate_exact_size(Vec2::new(10.0, 16.0), Sense::click_and_drag());
                            for dx in [-2.5_f32, 2.5] {
                                for dy in [-5.0_f32, 0.0, 5.0] {
                                    ui.painter().circle_filled(
                                        gr.center() + Vec2::new(dx, dy),
                                        1.3,
                                        theme::muted(),
                                    );
                                }
                            }
                            let grip = grip.on_hover_cursor(egui::CursorIcon::Grab);
                            if grip.dragged() {
                                drag += grip.drag_delta();
                            }
                            if grip.double_clicked() {
                                reset = true;
                            }
                            let title = ui
                                .add(
                                    egui::Label::new(
                                        RichText::new("Drawing options")
                                            .font(theme::strong(13.0))
                                            .color(theme::text()),
                                    )
                                    .selectable(false)
                                    .sense(Sense::click_and_drag()),
                                )
                                .on_hover_text(
                                    "Drag to move this window; double-click puts it back next to the object",
                                )
                                .on_hover_cursor(egui::CursorIcon::Grab);
                            if title.dragged() {
                                drag += title.drag_delta();
                            }
                            if title.double_clicked() {
                                reset = true;
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if close_x(
                                        ui,
                                        "Close (double-click the object to open it again)",
                                    ) {
                                        close = true;
                                    }
                                },
                            );
                        });
                        egui::ScrollArea::vertical()
                            .max_height(max_h - 60.0)
                            .min_scrolled_height((max_h - 60.0).min(560.0))
                            .auto_shrink([false, true])
                            .show(ui, |ui| self.style_panel_inner(ctx, ui));
                    });
            });
        if drag != Vec2::ZERO {
            self.options_pos = Some(pos + drag);
        }
        if reset {
            self.options_pos = None;
        }
        if close {
            if self.selected.is_some() {
                self.options_closed_for = self.selected;
            } else {
                self.options_open = false;
            }
        }
    }

    /// Designs of a tool in a small window next to its icon.
    fn tool_flyout(&mut self, ctx: &egui::Context) {
        let Some((tool, at)) = self.flyout else {
            return;
        };
        let Some(g) = group_of_tool(tool) else {
            self.flyout = None;
            return;
        };
        let inner = egui::Area::new(self.id.0.with("tool-flyout"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(at.right() + 10.0, at.top() - 6.0))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(theme::surface())
                    .stroke(Stroke::new(1.0_f32, theme::border()))
                    .corner_radius(12.0)
                    .inner_margin(10)
                    .show(ui, |ui| {
                        ui.set_max_width(250.0);
                        if g == Group::Number {
                            self.next_number_row(ui);
                            ui.add_space(6.0);
                        }
                        self.design_gallery(ctx, ui, g);
                    });
            });
        let clicked_outside = ctx.input(|i| i.pointer.any_pressed())
            && ctx
                .input(|i| i.pointer.interact_pos())
                .is_some_and(|p| !inner.response.rect.contains(p) && !at.contains(p));
        if clicked_outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.flyout = None;
        }
    }

    fn style_panel_inner(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let heading = |ui: &mut egui::Ui, t: &str| {
            ui.add_space(12.0);
            ui.label(
                RichText::new(t)
                    .font(theme::strong(11.0))
                    .color(theme::muted())
                    .extra_letter_spacing(1.2),
            );
            ui.add_space(2.0);
        };
        // slider finished: released, or changed by click or keyboard
        let fin = |r: &egui::Response| r.drag_stopped() || (r.changed() && !r.dragged());
        let sel_shape = self
            .selected
            .and_then(|id| self.project.annotations.get(id))
            .map(|i| i.shape.clone());
        let is = |t: Tool, f: &dyn Fn(&Shape) -> bool| {
            self.tool == t || sel_shape.as_ref().is_some_and(f)
        };
        let rounded = is(Tool::RoundRect, &|s| matches!(s, Shape::RoundRect { .. }));
        let bracing = is(Tool::Brace, &|s| matches!(s, Shape::Brace { .. }));
        let tintable = is(Tool::Highlight, &|s| matches!(s, Shape::Highlight { .. }));
        let stepping = is(Tool::Step, &|s| matches!(s, Shape::Step { .. }));
        let lens = is(Tool::Magnify, &|s| matches!(s, Shape::Magnify { .. }));
        let spot = is(Tool::Spotlight, &|s| matches!(s, Shape::Spotlight { .. }));
        // For pixelate and blur the width is the strength of the effect.
        let blurring = is(Tool::Blur, &|s| matches!(s, Shape::Blur { .. }))
            || is(Tool::SoftBlur, &|s| matches!(s, Shape::SoftBlur { .. }));
        let texty = is(Tool::Text, &|s| matches!(s, Shape::Text { .. }))
            || is(Tool::Callout, &|s| matches!(s, Shape::Callout { .. }));
        let fillable = texty
            || is(Tool::Rect, &|s| matches!(s, Shape::Rect { .. }))
            || rounded
            || bracing
            || is(Tool::Ellipse, &|s| matches!(s, Shape::Ellipse { .. }));

        // the most used first: designs and the marker number
        let mut apply = false;
        // the window belongs to the selected object, even when another tool is chosen
        let g = self
            .selected
            .and_then(|id| self.project.annotations.get(id))
            .and_then(|i| group_of_shape(&i.shape))
            .or_else(|| self.design_group());
        // markers: the number first, it is what changes most often
        apply |= self.number_section(ctx, ui);
        if let Some(g) = g {
            heading(ui, "DESIGN");
            self.design_gallery(ctx, ui, g);
        }

        heading(ui, "COLOUR");
        ui.horizontal_wrapped(|ui| self.colour_swatches(ctx, ui, 30.0));
        heading(
            ui,
            if blurring {
                "STRENGTH"
            } else if stepping {
                "SIZE"
            } else {
                "STROKE"
            },
        );
        let r = if blurring {
            ui.add(widgets::NumSlider::new(&mut self.width, 1.0..=16.0).step_by(1.0))
                .on_hover_text("How strongly the area is pixelated or blurred")
        } else {
            ui.add(
                widgets::NumSlider::new(&mut self.width, 1.0..=16.0)
                    .step_by(1.0)
                    .suffix(" px"),
            )
        };
        apply |= fin(&r);
        if !blurring {
            let (pr, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
            ui.painter().line_segment(
                [
                    pr.left_center() + Vec2::new(6.0, 0.0),
                    pr.right_center() - Vec2::new(6.0, 0.0),
                ],
                Stroke::new(self.width, c32(self.color)),
            );
        }

        heading(ui, "STYLE");
        if tintable {
            ui.horizontal(|ui| {
                let was = self.style.tint;
                apply |= ui
                    .selectable_value(&mut self.style.tint, false, "Marker")
                    .on_hover_text("Darkens like a highlighter, best on light images")
                    .changed();
                apply |= ui
                    .selectable_value(&mut self.style.tint, true, "Tint")
                    .on_hover_text("Lays the colour over the area; Opacity sets how see-through")
                    .changed();
                if self.style.tint && !was && self.style.opacity == 100 {
                    self.style.opacity = 40;
                }
            });
        }
        ui.label(RichText::new("Opacity").color(theme::text()));
        let r = ui
            .add(widgets::NumSlider::new(&mut self.style.opacity, 10..=100).suffix(" %"))
            .on_hover_text("100 % covers the image completely");
        apply |= fin(&r);
        ui.horizontal(|ui| {
            for (d, label) in [
                (Dash::Solid, "Solid"),
                (Dash::Dashed, "Dashed"),
                (Dash::Dotted, "Dotted"),
            ] {
                apply |= ui
                    .selectable_value(&mut self.style.dash, d, label)
                    .on_hover_text("How the line is drawn")
                    .changed();
            }
        });
        apply |= ui
            .checkbox(&mut self.style.shadow, "Drop shadow")
            .on_hover_text("Lifts the object off a busy image")
            .changed();
        if self.style.shadow {
            let r = ui.add(
                widgets::NumSlider::new(&mut self.style.shadow_strength, 10..=100)
                    .suffix(" %")
                    .text("Shadow"),
            );
            apply |= fin(&r);
        }
        if fillable {
            ui.horizontal(|ui| {
                let mut on = self.style.fill.is_some();
                if ui
                    .checkbox(&mut on, "Fill")
                    .on_hover_text("Fills the shape with a colour")
                    .changed()
                {
                    self.style.fill = on.then_some(self.style.fill.unwrap_or(Color::WHITE));
                    apply = true;
                }
                if let Some(f) = self.style.fill {
                    let mut rgb = [f.r, f.g, f.b];
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        self.style.fill = Some(Color {
                            a: f.a,
                            ..Color::rgb(rgb[0], rgb[1], rgb[2])
                        });
                        apply = true;
                    }
                }
            });
        }
        if bracing {
            if self.style.sides == Sides::All {
                self.style.sides = Sides::Left;
            }
            ui.label(RichText::new("Type").color(theme::text()));
            ui.horizontal(|ui| {
                for (s, label, tip) in [
                    (Sides::Left, "{", "Brace on the left, open to the right"),
                    (Sides::Right, "}", "Brace on the right, open to the left"),
                    (Sides::Top, "︷", "Brace on top, open downwards"),
                    (Sides::Bottom, "︸", "Brace at the bottom, open upwards"),
                ] {
                    apply |= ui
                        .selectable_value(&mut self.style.sides, s, label)
                        .on_hover_text(tip)
                        .changed();
                }
            });
            if let Some(f) = self.style.fill {
                let mut pct = (u32::from(f.a) * 100 / 255) as u8;
                let r = ui.add(
                    widgets::NumSlider::new(&mut pct, 5..=100)
                        .suffix(" %")
                        .text("Filling"),
                );
                if r.changed() {
                    self.style.fill = Some(Color {
                        a: (u32::from(pct) * 255 / 100) as u8,
                        ..f
                    });
                }
                apply |= fin(&r);
            }
            if self.style.fill.is_some() {
                apply |= ui
                    .checkbox(
                        &mut self.style.fill_fade,
                        "Fill fades towards the open side",
                    )
                    .on_hover_text("The colour gets weaker away from the line")
                    .changed();
            }
        }
        if rounded || bracing {
            ui.label(
                RichText::new(if bracing { "Curvature" } else { "Corners" }).color(theme::text()),
            );
            let r = ui
                .add(widgets::NumSlider::new(&mut self.radius, 0.0..=60.0).step_by(1.0))
                .on_hover_text("0 is square, higher is rounder");
            apply |= fin(&r);
        }
        if lens {
            ui.label(RichText::new("Zoom").color(theme::text()));
            let r = ui
                .add(
                    widgets::NumSlider::new(&mut self.lens_zoom, 1.5..=5.0)
                        .step_by(0.5)
                        .suffix(" ×"),
                )
                .on_hover_text("How much the magnifier enlarges");
            apply |= fin(&r);
        }
        if spot {
            apply |= ui
                .checkbox(&mut self.spot_round, "Round spotlight")
                .on_hover_text("Off: a rectangle")
                .changed();
        }
        // rotation of the selected box or text
        let rot_item = self
            .selected
            .and_then(|id| self.project.annotations.get(id))
            .filter(|i| i.rotatable())
            .map(|i| (i.id, i.style.rotation));
        if let Some((id, current)) = rot_item {
            let mut rot = self.rot_draft.unwrap_or(current);
            ui.label(RichText::new("Rotation").color(theme::text()));
            let r = ui
                .add(
                    widgets::NumSlider::new(&mut rot, -180.0..=180.0)
                        .step_by(1.0)
                        .suffix("°"),
                )
                .on_hover_text("Turns the selected object");
            if r.dragged() {
                self.rot_draft = Some(rot);
            } else if fin(&r) || self.rot_draft.is_some() {
                self.rot_draft = None;
                if (rot - current).abs() > f32::EPSILON {
                    self.change(ctx, |p| {
                        if let Some(it) = p.annotations.get_mut(id) {
                            it.style.rotation = rot;
                        }
                    });
                }
            }
        }

        if texty {
            heading(ui, "TEXT");
            let r = ui
                .add(
                    widgets::NumSlider::new(&mut self.text_size, 10.0..=96.0)
                        .step_by(1.0)
                        .suffix(" px"),
                )
                .on_hover_text("Text size");
            apply |= fin(&r);
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("editor-font")
                    .width(96.0)
                    .selected_text(font_name(self.style.font))
                    .show_ui(ui, |ui| {
                        for f in [
                            FontFace::Sans,
                            FontFace::Serif,
                            FontFace::Mono,
                            FontFace::Hand,
                        ] {
                            apply |= ui
                                .selectable_value(&mut self.style.font, f, font_name(f))
                                .changed();
                        }
                    });
                apply |= ui
                    .toggle_value(&mut self.style.bold, RichText::new("B").strong())
                    .on_hover_text("Bold")
                    .changed();
                apply |= ui
                    .toggle_value(&mut self.style.italic, RichText::new("I").italics())
                    .on_hover_text("Italic")
                    .changed();
            });
            apply |= ui
                .checkbox(&mut self.text_bg, "Background in the text colour")
                .changed();
            apply |= ui.checkbox(&mut self.style.outline, "Frame").changed();
        }
        if apply {
            self.apply_style_to_selected(ctx);
        }
        ui.add_space(6.0);
        if ui
            .button("Set as default")
            .on_hover_text("New objects use this colour, stroke and style")
            .clicked()
        {
            if let Ok(mut g) = DEFAULT_STYLE.lock() {
                *g = Some((self.color, self.width, self.new_style()));
            }
            self.status = Some(("Style set as default".into(), false));
        }

        if let Some(id) = self.selected {
            heading(ui, "SELECTION");
            ui.horizontal(|ui| {
                if ui
                    .button("Bring forward")
                    .on_hover_text("Puts the object above the others")
                    .clicked()
                {
                    self.change(ctx, |p| {
                        p.annotations.bring_forward(id);
                    });
                }
                if ui
                    .button("Send backward")
                    .on_hover_text("Puts the object below the others")
                    .clicked()
                {
                    self.change(ctx, |p| {
                        p.annotations.send_backward(id);
                    });
                }
            });
            if widgets::button(ui, Some(Icon::Trash), "Delete object", Kind::Danger, true)
                .on_hover_text("Removes the selected object (Del)")
                .clicked()
            {
                self.delete_selected(ctx);
            }
        }

        self.effects_section(ctx, ui);
    }

    /// Effects on the whole image: border, corners, torn edge, shadow, watermark.
    fn effects_section(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let mut fx = self
            .fx_draft
            .take()
            .unwrap_or_else(|| self.project.effects.clone());
        let mut busy = false;
        ui.add_space(12.0);
        egui::CollapsingHeader::new(
            RichText::new("IMAGE EFFECTS")
                .font(theme::strong(11.0))
                .color(theme::muted()),
        )
        .default_open(!fx.is_off())
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Border").color(theme::text()));
                let r = ui
                    .add(widgets::NumSlider::new(&mut fx.border, 0.0..=40.0).step_by(1.0))
                    .on_hover_text("Frame around the whole image, 0 is none");
                busy |= r.dragged();
                let c = fx.border_color;
                let mut rgb = [c.r, c.g, c.b];
                if ui.color_edit_button_srgb(&mut rgb).changed() {
                    fx.border_color = Color::rgb(rgb[0], rgb[1], rgb[2]);
                }
            });
            ui.label(RichText::new("Round corners").color(theme::text()));
            let r = ui
                .add(widgets::NumSlider::new(&mut fx.corners, 0.0..=60.0).step_by(1.0))
                .on_hover_text("Rounds the corners of the whole image");
            busy |= r.dragged();
            ui.label(RichText::new("Torn edge").color(theme::text()));
            egui::ComboBox::from_id_salt("fx-torn")
                .selected_text(torn_name(fx.torn))
                .show_ui(ui, |ui| {
                    for t in [
                        Torn::None,
                        Torn::Bottom,
                        Torn::Right,
                        Torn::BottomRight,
                        Torn::All,
                    ] {
                        ui.selectable_value(&mut fx.torn, t, torn_name(t));
                    }
                })
                .response
                .on_hover_text("Shows that the image is a part of something longer");
            ui.checkbox(&mut fx.shadow, "Shadow around the image")
                .on_hover_text("Sets the image off from a white page");
            ui.add_space(4.0);
            ui.label(RichText::new("Watermark").color(theme::text()));
            let r = ui
                .add(
                    egui::TextEdit::singleline(&mut fx.watermark)
                        .hint_text("e.g. © Your name")
                        .desired_width(f32::INFINITY),
                )
                .on_hover_text("Text over the whole image, empty is none");
            busy |= r.has_focus();
            if !fx.watermark.trim().is_empty() {
                ui.label(RichText::new("Position").color(theme::text()));
                egui::ComboBox::from_id_salt("fx-corner")
                    .selected_text(corner_name(fx.watermark_corner))
                    .show_ui(ui, |ui| {
                        for c in [
                            Corner::TopLeft,
                            Corner::TopRight,
                            Corner::BottomLeft,
                            Corner::BottomRight,
                            Corner::Center,
                        ] {
                            ui.selectable_value(&mut fx.watermark_corner, c, corner_name(c));
                        }
                    })
                    .response
                    .on_hover_text("Where the watermark stands");
                ui.label(RichText::new("Opacity").color(theme::text()));
                let r = ui
                    .add(widgets::NumSlider::new(&mut fx.watermark_opacity, 5..=100).suffix(" %"))
                    .on_hover_text("How strong the watermark is");
                busy |= r.dragged();
            }
            if !fx.is_off()
                && ui
                    .button("Remove all effects")
                    .on_hover_text("Back to the plain image; your objects stay")
                    .clicked()
            {
                fx = Effects::default();
            }
        });
        if busy {
            self.fx_draft = Some(fx);
        } else if fx != self.project.effects {
            self.change(ctx, |p| p.effects = fx);
        }
    }

    fn colour_swatches(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, size: f32) {
        for c in PALETTE {
            let (rect, r) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
            let hover = ui.ctx().animate_bool(r.id.with("h"), r.hovered());
            let fill = c32(c);
            let selected = c == self.color;
            let radius = size / 3.0 + 2.0 * hover;
            if selected {
                ui.painter().circle_stroke(
                    rect.center(),
                    size / 2.0 - 1.5,
                    Stroke::new(2.0_f32, theme::accent_2()),
                );
            }
            ui.painter().circle_filled(rect.center(), radius, fill);
            ui.painter().circle_stroke(
                rect.center(),
                radius,
                Stroke::new(1.0_f32, theme::border()),
            );
            if r.on_hover_text(colour_name(c)).clicked() {
                self.color = c;
                self.apply_style_to_selected(ctx);
            }
        }
        let mut rgb = [self.color.r, self.color.g, self.color.b];
        if ui
            .color_edit_button_srgb(&mut rgb)
            .on_hover_text("Custom colour")
            .changed()
        {
            self.color = Color::rgb(rgb[0], rgb[1], rgb[2]);
            self.apply_style_to_selected(ctx);
        }
    }

    fn status_bar(&mut self, ctx: &egui::Context) {
        if let Some((t, err)) = self.status.take() {
            self.toasts.push(
                t,
                if err {
                    ToastKind::Error
                } else {
                    ToastKind::Success
                },
            );
        }
        self.toasts.show(ctx);
    }

    fn set_tool(&mut self, tool: Tool) {
        let hl = |t: Tool| t == Tool::Highlight;
        if hl(tool) != hl(self.tool) {
            // see-through tint opacity does not carry over to other tools
            std::mem::swap(&mut self.style.opacity, &mut self.other_opacity);
            if hl(tool) {
                self.style.tint = true;
            }
        }
        let blur = |t: Tool| matches!(t, Tool::Blur | Tool::SoftBlur);
        if blur(tool) != blur(self.tool) {
            // blur strength and stroke width are kept apart
            std::mem::swap(&mut self.width, &mut self.other_width);
        }
        self.tool = tool;
        if tool != Tool::Crop {
            self.crop = None;
        }
    }

    fn apply_style_to_selected(&mut self, ctx: &egui::Context) {
        let Some(id) = self.selected else { return };
        let Some(item) = self.project.annotations.get(id).cloned() else {
            return;
        };
        let mut new = item.clone();
        new.color = self.color;
        new.width = self.width;
        new.style = Style {
            rotation: item.style.rotation,
            ..self.style.clone()
        };
        match &mut new.shape {
            Shape::Text {
                size, background, ..
            } => {
                *size = self.text_size;
                *background = self.text_bg;
            }
            Shape::Callout { size, .. } => *size = self.text_size,
            Shape::RoundRect { radius, .. } | Shape::Brace { radius, .. } => *radius = self.radius,
            Shape::Magnify { zoom, .. } => *zoom = self.lens_zoom,
            Shape::Spotlight { round, .. } => *round = self.spot_round,
            _ => {}
        }
        if new != item {
            self.change(ctx, |p| {
                if let Some(it) = p.annotations.get_mut(id) {
                    *it = new;
                }
            });
        }
    }
}

/// Keeps `v` between the limits. Unlike `f32::clamp` it does not panic when the
/// window is too small for them (`hi < lo`); the lower limit wins then.
fn within(v: f32, lo: f32, hi: f32) -> f32 {
    v.min(hi).max(lo)
}

/// Mapping between image pixels and screen points.
#[derive(Clone, Copy)]
struct View {
    origin: Pos2,
    scale: f32,
}

impl View {
    fn to_screen(self, p: Pt) -> Pos2 {
        self.origin + Vec2::new(p.x, p.y) * self.scale
    }
    fn to_img(self, s: Pos2) -> Pt {
        let v = (s - self.origin) / self.scale;
        Pt::new(v.x, v.y)
    }
}

impl Editor {
    fn canvas(&mut self, ctx: &egui::Context) {
        let (pl, pt, pr, pb) = self.project.effects.padding();
        let (pl, pt) = (pl as f32, pt as f32);
        let iw = self.project.width() as f32 + pl + pr as f32;
        let ih = self.project.height() as f32 + pt + pb as f32;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::bg()))
            .show(ctx, |ui| {
                let avail = ui.available_size();
                let scale = self.zoom.unwrap_or_else(|| {
                    ((avail.x - 64.0) / iw)
                        .min((avail.y - 64.0) / ih)
                        .clamp(0.05, 1.0)
                });
                self.last_scale = scale;
                // subtle dot grid as canvas
                let bg = ui.max_rect();
                let painter = ui.painter();
                let step = 22.0;
                let mut y = bg.top() + 11.0;
                while y < bg.bottom() {
                    let mut x = bg.left() + 11.0;
                    while x < bg.right() {
                        painter.circle_filled(Pos2::new(x, y), 1.0, theme::surface_hi());
                        x += step;
                    }
                    y += step;
                }
                egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
                    let size = Vec2::new(iw, ih) * scale;
                    let outer = Vec2::new(size.x.max(avail.x), size.y.max(avail.y));
                    let (area, _) = ui.allocate_exact_size(outer, Sense::hover());
                    let img_rect = ERect::from_center_size(area.center(), size);
                    let resp = ui.interact(
                        img_rect.expand(30.0),
                        self.id.0.with("leinwand"),
                        Sense::click_and_drag(),
                    );
                    let painter = ui.painter_at(area);
                    let view = View {
                        origin: img_rect.min + Vec2::new(pl, pt) * scale,
                        scale,
                    };

                    theme::shadow(&painter, img_rect, 2, 1.0);
                    if let Some(t) = &self.tex {
                        painter.image(
                            t.id(),
                            img_rect,
                            ERect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }

                    self.interact(ctx, &resp, view);
                    if self.crop.is_some() || self.tool == Tool::Crop {
                        let hint = "Drag a frame · Enter to crop · Esc to cancel";
                        let g =
                            painter.layout_no_wrap(hint.into(), theme::font(12.5), theme::text());
                        let top = ui.clip_rect().top() + 14.0;
                        let r = ERect::from_center_size(
                            Pos2::new(ui.clip_rect().center().x, top + 15.0),
                            g.size() + Vec2::new(28.0, 14.0),
                        );
                        painter.rect_filled(r, 15.0, theme::surface().gamma_multiply(0.95));
                        painter.galley(r.min + Vec2::new(14.0, 7.0), g, theme::text());
                    }
                    self.paint_overlays(&painter, view);
                    self.crop_buttons(ctx, view);
                    self.options_window(ctx, view, ui.clip_rect());
                    self.text_input(ctx, view);

                    // zoom with Ctrl+mouse wheel
                    let (zoom_delta, hovered) = (ui.input(|i| i.zoom_delta()), resp.hovered());
                    if hovered && (zoom_delta - 1.0).abs() > f32::EPSILON {
                        self.zoom = Some((scale * zoom_delta).clamp(0.05, 8.0));
                    }
                });
            });
    }

    /// Grip of the selected object under the pointer (within a few screen pixels).
    fn handle_at(&self, p: Pt, view: View) -> Option<Handle> {
        let id = self.selected?;
        let item = self.project.annotations.get(id)?;
        let tol = 11.0 / view.scale;
        item.handles()
            .into_iter()
            .find(|(_, h)| (h.x - p.x).abs() <= tol && (h.y - p.y).abs() <= tol)
            .map(|(h, _)| h)
    }

    /// Snaps a moved object to the image edges and centre and to other objects;
    /// remembers the guide lines to draw.
    fn snap_move(&mut self, id: u64, start: Pt, p: Pt, view: View) -> Pt {
        self.guides.clear();
        let Some(item) = self.project.annotations.get(id) else {
            return p;
        };
        let (lo, hi) = item.bounds();
        let (dx, dy) = (p.x - start.x, p.y - start.y);
        let xs = [lo.x + dx, (lo.x + hi.x) / 2.0 + dx, hi.x + dx];
        let ys = [lo.y + dy, (lo.y + hi.y) / 2.0 + dy, hi.y + dy];
        let (w, h) = (self.project.width() as f32, self.project.height() as f32);
        let mut tx = vec![0.0, w / 2.0, w];
        let mut ty = vec![0.0, h / 2.0, h];
        for other in &self.project.annotations.items {
            if other.id == id {
                continue;
            }
            let (a, b) = other.bounds();
            tx.extend([a.x, (a.x + b.x) / 2.0, b.x]);
            ty.extend([a.y, (a.y + b.y) / 2.0, b.y]);
        }
        let tol = 6.0 / view.scale;
        let best = |vals: &[f32], targets: &[f32]| -> Option<(f32, f32)> {
            let mut out: Option<(f32, f32)> = None;
            for v in vals {
                for t in targets {
                    let d = t - v;
                    if d.abs() <= tol && out.is_none_or(|(od, _)| d.abs() < od.abs()) {
                        out = Some((d, *t));
                    }
                }
            }
            out
        };
        let mut q = p;
        if let Some((d, t)) = best(&xs, &tx) {
            q.x += d;
            self.guides.push((true, t));
        }
        if let Some((d, t)) = best(&ys, &ty) {
            q.y += d;
            self.guides.push((false, t));
        }
        q
    }

    fn select(&mut self, id: Option<u64>) {
        self.selected = id;
        if let Some(id) = id {
            self.sync_style_from(id);
        }
    }

    /// Opens an existing text object for editing (double-click).
    fn edit_text(&mut self, ctx: &egui::Context, id: u64) {
        let Some(item) = self.project.annotations.get(id).cloned() else {
            return;
        };
        let (pos, text, hide) = match item.shape {
            Shape::Text { pos, text, .. } => (pos, text, true),
            // the bubble stays visible, only its text is edited
            Shape::Callout { a, b, text, .. } => {
                (Pt::new(a.x.min(b.x) + 6.0, a.y.min(b.y) + 6.0), text, false)
            }
            _ => return,
        };
        self.select(Some(id));
        self.editing_text = Some(id);
        if hide {
            self.hidden_item = Some(id);
        }
        self.text_edit = Some((pos, text, true));
        self.request_render(ctx);
    }

    /// Crop and Cancel below a finished crop frame.
    fn crop_buttons(&mut self, ctx: &egui::Context, view: View) {
        let Some((a, b)) = self.crop else { return };
        if ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        let r = ERect::from_two_pos(view.to_screen(a), view.to_screen(b));
        if r.width() < 6.0 || r.height() < 6.0 {
            return;
        }
        let mut apply = false;
        let mut cancel = false;
        // below the frame; inside it when the frame reaches the bottom of the window
        let screen = ctx.screen_rect();
        let y = if r.max.y + 52.0 > screen.max.y {
            (r.max.y - 48.0).max(r.min.y + 4.0)
        } else {
            r.max.y + 8.0
        };
        let x = within(
            r.center().x - 80.0,
            screen.min.x + 4.0,
            screen.max.x - 170.0,
        );
        egui::Area::new(self.id.0.with("crop-buttons"))
            .order(egui::Order::Foreground)
            .fixed_pos(Pos2::new(x, y))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(theme::panel())
                    .stroke(Stroke::new(1.0_f32, theme::border()))
                    .corner_radius(8.0)
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            apply = ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("✂ Crop").color(theme::on_accent()),
                                    )
                                    .fill(theme::accent_fill()),
                                )
                                .on_hover_text("Cut the image to the frame (Enter)")
                                .clicked();
                            cancel = ui.button("Cancel").on_hover_text("Esc").clicked();
                        });
                    });
            });
        if apply {
            self.apply_crop(ctx);
        } else if cancel {
            self.crop = None;
        }
    }

    fn interact(&mut self, ctx: &egui::Context, resp: &egui::Response, view: View) {
        let pos = resp.interact_pointer_pos().map(|p| view.to_img(p));
        if resp.double_clicked() && self.crop.is_some() {
            self.apply_crop(ctx);
            return;
        }
        if self.text_edit.is_some() && resp.clicked() {
            self.commit_text(ctx);
            return;
        }
        if resp.double_clicked() {
            if let Some(p) = pos {
                if let Some(id) = self.project.annotations.hit_test(p) {
                    // a closed options window opens again
                    self.options_closed_for = None;
                    if self.selected_is_text_id(id) {
                        self.edit_text(ctx, id);
                        return;
                    }
                    let step = self
                        .project
                        .annotations
                        .get(id)
                        .is_some_and(|i| matches!(i.shape, Shape::Step { .. }));
                    if step {
                        self.select(Some(id));
                        self.focus_number = true;
                        return;
                    }
                    self.select(Some(id));
                    return;
                }
            }
        }
        if resp.secondary_clicked() {
            if let Some(p) = pos {
                let hit = self.project.annotations.hit_test(p);
                self.select(hit);
            }
        }
        if resp.drag_started() {
            // press point, not the position after crossing the drag threshold
            let origin = ctx
                .input(|i| i.pointer.press_origin())
                .map(|p| view.to_img(p));
            if let Some(p) = origin.or(pos) {
                // the crop tool always draws a frame, also over objects
                let crop = self.tool == Tool::Crop;
                let handle = if crop { None } else { self.handle_at(p, view) };
                let hit = if crop {
                    None
                } else if handle.is_some() {
                    self.selected
                } else if self.tool != Tool::Crop {
                    // dragging always moves the object under the pointer, with any tool
                    self.project.annotations.hit_test(p)
                } else {
                    None
                };
                if let Some(id) = hit {
                    // move or reshape an existing object, whatever tool is active
                    self.select(Some(id));
                    self.moving = Some((id, handle, p, p));
                    self.hidden_item = Some(id);
                    self.request_render(ctx);
                } else {
                    match self.tool {
                        Tool::Select => self.select(None),
                        Tool::Crop => self.crop = Some((p, p)),
                        Tool::Freehand | Tool::Marker => self.points = vec![p],
                        Tool::Text | Tool::Step => {}
                        _ => {
                            self.drag_from = Some(p);
                            self.drag_to = Some(p);
                        }
                    }
                }
            }
        }
        if resp.dragged() {
            let shift = ctx.input(|i| i.modifiers.shift);
            if let Some(p) = pos {
                if let Some((id, handle, start, cur)) = self.moving {
                    let mut q = p;
                    if handle.is_none() {
                        if shift {
                            // move along one axis only
                            if (q.x - start.x).abs() > (q.y - start.y).abs() {
                                q.y = start.y;
                            } else {
                                q.x = start.x;
                            }
                        }
                        q = self.snap_move(id, start, q, view);
                    } else {
                        self.guides.clear();
                    }
                    let _ = cur;
                    if let Some(m) = &mut self.moving {
                        m.3 = q;
                    }
                }
                if let Some((_, b)) = &mut self.crop {
                    *b = p;
                }
                if let Some(a) = self.drag_from {
                    self.drag_to = Some(if shift { constrain(self.tool, a, p) } else { p });
                }
                if self
                    .points
                    .last()
                    .is_some_and(|l| (l.x - p.x).abs() + (l.y - p.y).abs() > 1.5)
                {
                    self.points.push(p);
                }
            }
        }
        if resp.drag_stopped() {
            self.guides.clear();
            if let Some((id, handle, a, b)) = self.moving.take() {
                self.hidden_item = None;
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                if dx.abs() + dy.abs() > 0.5 {
                    match handle {
                        None => self.change(ctx, |p| p.annotations.translate(id, dx, dy)),
                        Some(h) => {
                            if let Some(item) = self.project.annotations.get(id) {
                                let changed = item.with_handle_moved(h, dx, dy);
                                self.change(ctx, |p| p.annotations.replace(changed));
                            }
                        }
                    }
                } else {
                    self.request_render(ctx);
                }
            }
            if let (Some(a), Some(b)) = (self.drag_from.take(), self.drag_to.take()) {
                self.finish_shape(ctx, a, b);
            }
            if !self.points.is_empty() {
                let pts = std::mem::take(&mut self.points);
                if pts.len() >= 2 {
                    let (c, w, st) = (self.new_color(), self.width, self.new_style());
                    let shape = if self.tool == Tool::Marker {
                        Shape::Marker { points: pts }
                    } else {
                        Shape::Freehand { points: pts }
                    };
                    self.change(ctx, |p| {
                        p.annotations.add_styled(shape, c, w, st);
                    });
                }
            }
        }
        if resp.clicked() {
            if let Some(p) = pos {
                let on_step = self.project.annotations.hit_test(p).filter(|id| {
                    self.project
                        .annotations
                        .get(*id)
                        .is_some_and(|i| matches!(i.shape, Shape::Step { .. }))
                });
                match self.tool {
                    // a click on an existing marker selects it (options open next to it)
                    Tool::Step if on_step.is_some() => {
                        self.select(on_step);
                    }
                    Tool::Step => {
                        let (c, w) = (self.color, self.width);
                        let mut new_id = 0;
                        let chosen = self.step_next;
                        if let Some(n) = chosen {
                            self.step_next = Some(n + 1);
                        }
                        let style = self.new_style();
                        self.change(ctx, |pr| {
                            let n = chosen.unwrap_or_else(|| pr.annotations.next_step_number());
                            new_id = pr.annotations.add_styled(
                                Shape::Step {
                                    center: p,
                                    number: n,
                                },
                                c,
                                w,
                                style,
                            );
                        });
                        self.selected = Some(new_id);
                    }
                    Tool::Text => match self.project.annotations.hit_test(p) {
                        Some(id) if self.selected_is_text_id(id) => self.edit_text(ctx, id),
                        _ => {
                            self.editing_text = None;
                            self.text_edit = Some((p, String::new(), true));
                        }
                    },
                    Tool::Crop => {}
                    _ => {
                        let hit = self.project.annotations.hit_test(p);
                        self.select(hit);
                    }
                }
            }
        }
        resp.context_menu(|ui| self.object_menu(ctx, ui));
    }

    fn selected_is_text_id(&self, id: u64) -> bool {
        matches!(
            self.project.annotations.get(id),
            Some(Item {
                shape: Shape::Text { .. } | Shape::Callout { .. },
                ..
            })
        )
    }

    /// Right-click menu of an object (like the reference: cut, copy, paste, delete, layers).
    fn object_menu(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let has = self.selected.is_some();
        if ui
            .add_enabled(has, egui::Button::new("Cut").shortcut_text("Ctrl+X"))
            .clicked()
        {
            self.copy_object();
            self.delete_selected(ctx);
            ui.close_menu();
        }
        if ui
            .add_enabled(has, egui::Button::new("Copy").shortcut_text("Ctrl+C"))
            .clicked()
        {
            self.copy_object();
            ui.close_menu();
        }
        if ui
            .add_enabled(
                self.object_clip.is_some(),
                egui::Button::new("Paste").shortcut_text("Ctrl+V"),
            )
            .clicked()
        {
            self.paste_object(ctx);
            ui.close_menu();
        }
        if ui
            .add_enabled(has, egui::Button::new("Delete").shortcut_text("Del"))
            .clicked()
        {
            self.delete_selected(ctx);
            ui.close_menu();
        }
        ui.separator();
        if ui
            .add_enabled(has, egui::Button::new("Bring forward"))
            .clicked()
        {
            if let Some(id) = self.selected {
                self.change(ctx, |p| {
                    p.annotations.bring_forward(id);
                });
            }
            ui.close_menu();
        }
        if ui
            .add_enabled(has, egui::Button::new("Send backward"))
            .clicked()
        {
            if let Some(id) = self.selected {
                self.change(ctx, |p| {
                    p.annotations.send_backward(id);
                });
            }
            ui.close_menu();
        }
        let sel_group = self
            .selected
            .and_then(|id| self.project.annotations.get(id))
            .and_then(|i| group_of_shape(&i.shape));
        if let Some(g) = sel_group {
            ui.separator();
            ui.menu_button("Shape design", |ui| {
                let n = Self::group_designs(&designs(), g).len();
                for k in 0..n {
                    if ui.button(format!("Design {}", k + 1)).clicked() {
                        self.apply_design(ctx, g, k);
                        ui.close_menu();
                    }
                }
            });
        }
        if has && self.selected.is_some_and(|id| self.selected_is_text_id(id)) {
            ui.separator();
            if ui.button("Edit text").clicked() {
                if let Some(id) = self.selected {
                    self.edit_text(ctx, id);
                }
                ui.close_menu();
            }
        }
    }

    /// Cuts the image to the crop frame (Enter, double-click or the Crop button).
    fn apply_crop(&mut self, ctx: &egui::Context) {
        let Some((a, b)) = self.crop.take() else {
            return;
        };
        let r = Rect::from_points(
            (a.x.round() as i32, a.y.round() as i32),
            (b.x.round() as i32, b.y.round() as i32),
        );
        let before = self.project.clone();
        let mut p = self.project.clone();
        if p.crop(r) {
            self.history.record(before);
            self.project = p;
            self.dirty = true;
            self.selected = None;
            self.tex = None;
            self.request_render(ctx);
            self.status = Some(("Image cropped (Ctrl+Z undoes it)".into(), false));
        } else {
            self.status = Some(("Drag a larger frame to crop".into(), true));
        }
    }

    /// Step circles: change the number of the selected one, choose the next number,
    /// renumber all in the order they were placed.
    fn number_section(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) -> bool {
        let sel = self.selected.and_then(|id| {
            self.project
                .annotations
                .get(id)
                .and_then(|i| match i.shape {
                    Shape::Step { number, .. } => Some((id, number)),
                    _ => None,
                })
        });
        if sel.is_none() && self.tool != Tool::Step {
            return false;
        }
        let mut apply = false;
        ui.label(
            RichText::new("NUMBER")
                .font(theme::strong(11.0))
                .color(theme::muted())
                .extra_letter_spacing(1.2),
        );
        ui.horizontal(|ui| {
            if let Some((id, number)) = sel {
                let mut n = number;
                let focus = std::mem::take(&mut self.focus_number);
                let changed = number_spin(
                    ui,
                    &mut n,
                    self.style.numbering,
                    focus,
                    "Number of this marker: type, use the arrows or the mouse wheel",
                );
                if changed && n != number {
                    if let Some(mut item) = self.project.annotations.get(id).cloned() {
                        if let Shape::Step { number, .. } = &mut item.shape {
                            *number = n;
                        }
                        self.change(ctx, |p| p.annotations.replace(item));
                    }
                }
                ui.label(RichText::new("this marker").color(theme::muted()));
            } else {
                let auto = self.project.annotations.next_step_number();
                let mut n = self.step_next.unwrap_or(auto);
                if number_spin(
                    ui,
                    &mut n,
                    self.style.numbering,
                    false,
                    "Numbering continues from this value with the next marker you place",
                ) {
                    self.step_next = Some(n);
                }
                ui.label(RichText::new("next marker").color(theme::muted()));
                if self.step_next.is_some()
                    && ui
                        .small_button("Auto")
                        .on_hover_text("Continue after the highest number")
                        .clicked()
                {
                    self.step_next = None;
                }
            }
        });
        ui.add_space(4.0);
        ui.label(RichText::new("Counting").color(theme::text()));
        ui.horizontal(|ui| {
            for (n, label) in [
                (Numbering::Arabic, "1, 2, 3"),
                (Numbering::Letters, "A, B, C"),
                (Numbering::Roman, "i, ii, iii"),
            ] {
                apply |= ui
                    .selectable_value(&mut self.style.numbering, n, label)
                    .changed();
            }
        });
        ui.label(RichText::new("Form").color(theme::text()));
        ui.horizontal_wrapped(|ui| {
            for (k, label, tip) in [
                (StepKind::Circle, "Circle", "Round marker"),
                (StepKind::Square, "Square", "Rounded square"),
                (
                    StepKind::Pointer,
                    "Pointer",
                    "Circle with a tip pointing to a spot",
                ),
                (StepKind::Pin, "Pin", "Map pin, the tip marks the spot"),
            ] {
                apply |= ui
                    .selectable_value(&mut self.style.step_kind, k, label)
                    .on_hover_text(tip)
                    .changed();
            }
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Label colour").color(theme::text()));
            let mut auto = self.style.text_color.is_none();
            if ui
                .checkbox(&mut auto, "Auto")
                .on_hover_text("Black or white, whichever reads better")
                .changed()
            {
                self.style.text_color = if auto { None } else { Some(Color::WHITE) };
                apply = true;
            }
            if let Some(t) = self.style.text_color {
                let mut rgb = [t.r, t.g, t.b];
                if ui.color_edit_button_srgb(&mut rgb).changed() {
                    self.style.text_color = Some(Color::rgb(rgb[0], rgb[1], rgb[2]));
                    apply = true;
                }
            }
        });
        let count = self
            .project
            .annotations
            .items
            .iter()
            .filter(|i| matches!(i.shape, Shape::Step { .. }))
            .count();
        if count > 1
            && ui
                .button("Renumber 1, 2, 3 …")
                .on_hover_text("Number all circles again in the order they were placed")
                .clicked()
        {
            self.change(ctx, |p| {
                let mut steps: Vec<Item> = p
                    .annotations
                    .items
                    .iter()
                    .filter(|i| matches!(i.shape, Shape::Step { .. }))
                    .cloned()
                    .collect();
                steps.sort_by_key(|i| i.id);
                for (k, mut it) in steps.into_iter().enumerate() {
                    if let Shape::Step { number, .. } = &mut it.shape {
                        *number = k as u32 + 1;
                    }
                    p.annotations.replace(it);
                }
            });
            self.step_next = None;
        }
        apply
    }

    /// Number of the next marker with arrows (tool flyout).
    fn next_number_row(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Next number").color(theme::text()));
            let auto = self.project.annotations.next_step_number();
            let mut n = self.step_next.unwrap_or(auto);
            if number_spin(
                ui,
                &mut n,
                self.style.numbering,
                false,
                "Numbering continues from this value with the next marker you place",
            ) {
                self.step_next = Some(n);
            }
            if self.step_next.is_some()
                && ui
                    .small_button("Auto")
                    .on_hover_text("Continue after the highest number")
                    .clicked()
            {
                self.step_next = None;
            }
        });
    }

    /// Design group of the selection, or else of the current tool.
    fn design_group(&self) -> Option<Group> {
        let sel = self
            .selected
            .and_then(|id| self.project.annotations.get(id))
            .and_then(|i| group_of_shape(&i.shape));
        let tool = group_of_tool(self.tool);
        // another drawing tool chosen: its designs, not those of the selection
        match (tool, sel) {
            (Some(t), Some(s)) if t != s => Some(t),
            (t, s) => s.or(t),
        }
    }

    /// Indices (in the stored list) of the designs of one group.
    fn group_designs(list: &[Design], g: Group) -> Vec<usize> {
        list.iter()
            .enumerate()
            .filter(|(_, d)| d.group == g)
            .map(|(i, _)| i)
            .collect()
    }

    /// Applies design `n` (1-based position within the group) to the tool settings
    /// and to a selected object of that group.
    fn apply_design(&mut self, ctx: &egui::Context, g: Group, n: usize) {
        let list = designs();
        let Some(d) = Self::group_designs(&list, g)
            .get(n)
            .and_then(|&i| list.get(i))
            .cloned()
        else {
            return;
        };
        self.color = d.color;
        self.width = d.width;
        self.style = Style {
            rotation: 0.0,
            ..d.style.clone()
        };
        if g == Group::Text {
            self.text_bg = d.text_bg;
        }
        if g == Group::Line && matches!(self.tool, Tool::Arrow | Tool::Line) {
            self.tool = if d.arrow { Tool::Arrow } else { Tool::Line };
        }
        let Some(id) = self.selected else { return };
        let Some(item) = self.project.annotations.get(id).cloned() else {
            return;
        };
        if group_of_shape(&item.shape) != Some(g) {
            return;
        }
        let mut new = item.clone();
        if let Shape::Arrow { from, to } | Shape::Line { from, to } = item.shape {
            new.shape = if d.arrow {
                Shape::Arrow { from, to }
            } else {
                Shape::Line { from, to }
            };
        }
        if let Shape::Text { background, .. } = &mut new.shape {
            *background = d.text_bg;
        }
        new.color = d.color;
        new.width = d.width;
        new.style = Style {
            rotation: item.style.rotation,
            ..d.style.clone()
        };
        if new != item {
            self.change(ctx, |p| p.annotations.replace(new));
        }
    }

    /// The design of the selected object, or else of the current tool settings.
    fn design_now(&self, g: Group) -> Design {
        let sel = self
            .selected
            .and_then(|id| self.project.annotations.get(id))
            .filter(|i| group_of_shape(&i.shape) == Some(g));
        match sel {
            Some(i) => Design {
                group: g,
                arrow: !matches!(i.shape, Shape::Line { .. }),
                color: i.color,
                width: i.width,
                style: Style {
                    rotation: 0.0,
                    ..i.style.clone()
                },
                text_bg: matches!(
                    i.shape,
                    Shape::Text {
                        background: true,
                        ..
                    }
                ),
            },
            None => Design {
                group: g,
                arrow: self.tool != Tool::Line,
                color: self.color,
                width: self.width,
                style: self.new_style(),
                text_bg: g == Group::Text && self.text_bg,
            },
        }
    }

    /// Fields that matter for a group (text size, rotation etc. never do).
    fn same_design(a: &Design, b: &Design) -> bool {
        let w = !matches!(a.group, Group::Text | Group::Highlight);
        a.group == b.group
            && a.color == b.color
            && (!w || (a.width - b.width).abs() < 0.05)
            && (a.group != Group::Line || a.arrow == b.arrow)
            && (a.group != Group::Line || !a.arrow || a.style.heads == b.style.heads)
            && (a.group != Group::Number
                || (a.style.step_kind == b.style.step_kind
                    && a.style.numbering == b.style.numbering))
            && (a.group != Group::Highlight || a.style.tint == b.style.tint)
            && a.style.dash == b.style.dash
            && a.style.opacity == b.style.opacity
            && a.style.shadow == b.style.shadow
            && a.style.fill == b.style.fill
            && (a.group != Group::Brace
                || (a.style.sides == b.style.sides && a.style.fill_fade == b.style.fill_fade))
            && (a.group != Group::Text
                || (a.style.font == b.style.font
                    && a.style.bold == b.style.bold
                    && a.style.italic == b.style.italic
                    && a.style.outline == b.style.outline
                    && a.text_bg == b.text_bg))
    }

    /// Preview of a design inside a tile.
    fn paint_design(p: &egui::Painter, r: ERect, d: &Design) {
        let pt = |x: f32, y: f32| Pt::new(x, y);
        let (l, t, rr, b) = (
            r.left() + 7.0,
            r.top() + 7.0,
            r.right() - 14.0,
            r.bottom() - 7.0,
        );
        let cy = r.center().y;
        let w = d.width.clamp(1.5, 7.0);
        let shape = match d.group {
            Group::Line => {
                if d.arrow {
                    Shape::Arrow {
                        from: pt(l, cy + 2.0),
                        to: pt(rr - 2.0, cy - 2.0),
                    }
                } else {
                    Shape::Line {
                        from: pt(l, cy + 2.0),
                        to: pt(rr - 2.0, cy - 2.0),
                    }
                }
            }
            Group::Brace => Shape::Brace {
                a: pt(l + 2.0, t + 2.0),
                b: pt(rr, b - 2.0),
                radius: 6.0,
            },
            Group::Box => Shape::Rect {
                a: pt(l + 2.0, t + 2.0),
                b: pt(rr, b - 2.0),
            },
            Group::Ellipse => Shape::Ellipse {
                a: pt(l + 2.0, t + 2.0),
                b: pt(rr, b - 2.0),
            },
            Group::Highlight => Shape::Highlight {
                a: pt(l + 2.0, t + 3.0),
                b: pt(rr, b - 3.0),
            },
            Group::Pen => Shape::Freehand {
                points: (0..=12)
                    .map(|k| {
                        let f = k as f32 / 12.0;
                        pt(l + f * (rr - l), cy + (f * 9.0).sin() * 5.0)
                    })
                    .collect(),
            },
            // drawn at (0, 0) and scaled down below, so a pin fits the tile
            Group::Number => Shape::Step {
                center: pt(0.0, 0.0),
                number: 1,
            },
            Group::Text => {
                if let Some(fill) = d.style.fill {
                    let br =
                        ERect::from_min_max(Pos2::new(l, t + 1.0), Pos2::new(rr + 4.0, b - 1.0));
                    p.rect_filled(br, 5.0, c32(fill));
                    if d.style.outline {
                        p.rect_stroke(
                            br,
                            5.0,
                            Stroke::new(1.5_f32, c32(d.color)),
                            StrokeKind::Inside,
                        );
                    }
                }
                let font = if d.style.font == FontFace::Mono {
                    egui::FontId::monospace(12.0)
                } else {
                    egui::FontId::proportional(13.0)
                };
                let mut job = egui::text::LayoutJob::single_section(
                    "AaBb".into(),
                    egui::TextFormat {
                        font_id: font,
                        color: c32(d.color),
                        italics: d.style.italic,
                        ..Default::default()
                    },
                );
                job.halign = egui::Align::Center;
                let g = p.layout_job(job);
                p.galley(
                    Pos2::new(r.center().x - 3.0, cy - g.size().y / 2.0),
                    g,
                    c32(d.color),
                );
                return;
            }
        };
        let width = if d.group == Group::Number { 0.0 } else { w };
        let item = Item {
            id: 0,
            shape,
            color: d.color,
            width,
            style: Style {
                rotation: 0.0,
                shadow: false,
                ..d.style.clone()
            },
        };
        let view = if d.group == Group::Number {
            View {
                origin: Pos2::new(r.center().x - 4.0, cy - 3.0),
                scale: 0.5,
            }
        } else {
            View {
                origin: Pos2::ZERO,
                scale: 1.0,
            }
        };
        paint_item(&p.with_clip_rect(r), view, &item, Vec2::ZERO);
    }

    /// Numbered design tiles of a group: click applies, x removes, + saves the current style.
    fn design_gallery(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, g: Group) {
        self.design_gallery_in(ctx, ui, g, true);
    }

    /// Design gallery, wrapped onto more rows or kept in one row.
    fn design_gallery_in(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, g: Group, wrap: bool) {
        let list = designs();
        let idx = Self::group_designs(&list, g);
        let now = self.design_now(g);
        let current = idx.iter().position(|&i| Self::same_design(&list[i], &now));
        let mut picked = None;
        let mut removed = None;
        let mut add = false;
        let body = |ui: &mut egui::Ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for (n, &i) in idx.iter().enumerate() {
                let d = &list[i];
                let (r, resp) = ui.allocate_exact_size(Vec2::new(52.0, 32.0), Sense::click());
                let on = current == Some(n);
                let hovered = ui.rect_contains_pointer(r);
                let bg = if on {
                    theme::accent().gamma_multiply(0.30)
                } else if hovered {
                    theme::surface_hi()
                } else {
                    theme::surface()
                };
                let p = ui.painter().with_clip_rect(r.expand(7.0));
                p.rect_filled(r, 6.0, bg);
                Self::paint_design(&p, r, d);
                p.rect_stroke(
                    r,
                    6.0,
                    if on {
                        Stroke::new(1.5_f32, theme::accent_2())
                    } else {
                        Stroke::new(1.0_f32, theme::border())
                    },
                    StrokeKind::Inside,
                );
                p.text(
                    r.right_bottom() - Vec2::new(4.0, 2.0),
                    egui::Align2::RIGHT_BOTTOM,
                    format!("{}", n + 1),
                    egui::FontId::proportional(10.0),
                    theme::muted(),
                );
                let x = ERect::from_center_size(
                    r.right_top() + Vec2::new(-6.0, 6.0),
                    Vec2::splat(12.0),
                );
                let mut on_x = false;
                if hovered && idx.len() > 1 {
                    let xr = ui.interact(x, ui.id().with(("design-x", g as u8, n)), Sense::click());
                    on_x = xr.hovered();
                    p.circle_filled(
                        x.center(),
                        6.0,
                        if on_x { theme::danger() } else { theme::bg() },
                    );
                    p.circle_stroke(x.center(), 6.0, Stroke::new(1.0_f32, theme::muted()));
                    let c = x.center();
                    let k = 2.5;
                    let st = Stroke::new(1.2_f32, Color32::WHITE);
                    p.line_segment([c + Vec2::new(-k, -k), c + Vec2::new(k, k)], st);
                    p.line_segment([c + Vec2::new(-k, k), c + Vec2::new(k, -k)], st);
                    if xr.on_hover_text("Remove this design").clicked() {
                        removed = Some(i);
                    }
                }
                let tip = if n < 9 {
                    format!("Design {} (key {})", n + 1, n + 1)
                } else {
                    format!("Design {}", n + 1)
                };
                if resp.on_hover_text(tip).clicked() && !on_x {
                    picked = Some(n);
                }
            }
            if idx.len() < MAX_DESIGNS {
                let (r, resp) = ui.allocate_exact_size(Vec2::new(52.0, 32.0), Sense::click());
                let hovered = resp.hovered();
                let p = ui.painter();
                p.rect_stroke(
                    r,
                    6.0,
                    Stroke::new(
                        1.0_f32,
                        if hovered {
                            theme::accent_2()
                        } else {
                            theme::border()
                        },
                    ),
                    StrokeKind::Inside,
                );
                p.text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    "+",
                    egui::FontId::proportional(20.0),
                    if hovered {
                        theme::accent_2()
                    } else {
                        theme::muted()
                    },
                );
                if resp
                    .on_hover_text("Save the current colour, width and style as a new design")
                    .clicked()
                {
                    add = true;
                }
            }
        };
        if wrap {
            ui.horizontal_wrapped(body);
        } else {
            ui.horizontal(body);
        }
        if let Some(i) = removed {
            let mut l = list.clone();
            l.remove(i);
            store_designs(l);
        } else if add {
            if current.is_none() {
                let mut l = list.clone();
                l.push(now);
                store_designs(l);
            }
        } else if let Some(n) = picked {
            self.apply_design(ctx, g, n);
        }
    }

    fn copy_object(&mut self) {
        if let Some(id) = self.selected {
            self.object_clip = self.project.annotations.get(id).cloned();
        }
    }

    fn paste_object(&mut self, ctx: &egui::Context) {
        if let Some(item) = self.object_clip.clone() {
            let mut new_id = 0;
            self.change(ctx, |p| new_id = p.annotations.add_copy(&item, 12.0, 12.0));
            // the next paste lands a bit further away again
            if let Some(clip) = self.object_clip.as_mut() {
                clip.shape = self
                    .project
                    .annotations
                    .get(new_id)
                    .map_or(clip.shape.clone(), |i| i.shape.clone());
            }
            self.select(Some(new_id));
        }
    }

    /// Copies color and width of the selected object into the toolbar.
    fn sync_style_from(&mut self, id: u64) {
        if let Some(item) = self.project.annotations.get(id) {
            self.color = item.color;
            self.width = item.width;
            self.style = Style {
                rotation: 0.0,
                ..item.style.clone()
            };
            match &item.shape {
                Shape::Text {
                    size, background, ..
                } => {
                    self.text_size = *size;
                    self.text_bg = *background;
                }
                Shape::Callout { size, .. } => self.text_size = *size,
                Shape::RoundRect { radius, .. } | Shape::Brace { radius, .. } => {
                    self.radius = *radius
                }
                Shape::Magnify { zoom, .. } => self.lens_zoom = *zoom,
                Shape::Spotlight { round, .. } => self.spot_round = *round,
                _ => {}
            }
        }
    }

    /// Shape the active tool makes from a drag (without size check).
    fn shape_for(&self, a: Pt, b: Pt) -> Option<Shape> {
        Some(match self.tool {
            Tool::Arrow => Shape::Arrow { from: a, to: b },
            Tool::Line => Shape::Line { from: a, to: b },
            Tool::Rect => Shape::Rect { a, b },
            Tool::RoundRect => Shape::RoundRect {
                a,
                b,
                radius: self.radius,
            },
            Tool::Brace => Shape::Brace {
                a,
                b,
                radius: self.radius,
            },
            Tool::Ellipse => Shape::Ellipse { a, b },
            Tool::Highlight => Shape::Highlight { a, b },
            Tool::Blur => Shape::Blur { a, b },
            Tool::SoftBlur => Shape::SoftBlur { a, b },
            Tool::Magnify => Shape::Magnify {
                a,
                b,
                zoom: self.lens_zoom,
            },
            Tool::Spotlight => Shape::Spotlight {
                a,
                b,
                round: self.spot_round,
            },
            Tool::Callout => {
                // the tail points down-left of the bubble
                let (lo, hi) = (
                    Pt::new(a.x.min(b.x), a.y.min(b.y)),
                    Pt::new(a.x.max(b.x), a.y.max(b.y)),
                );
                Shape::Callout {
                    a: lo,
                    b: hi,
                    tail: Pt::new(
                        lo.x + (hi.x - lo.x) * 0.25,
                        hi.y + (hi.y - lo.y) * 0.6 + 12.0,
                    ),
                    text: String::new(),
                    size: self.text_size,
                }
            }
            _ => return None,
        })
    }

    /// Colour of a new object of the active tool.
    fn new_color(&self) -> Color {
        if matches!(self.tool, Tool::Highlight | Tool::Marker)
            && self.color == Color::RED
            && !self.style.tint
        {
            Color::YELLOW
        } else {
            self.color
        }
    }

    /// Style of a new object: no rotation, arrows keep their heads.
    fn new_style(&self) -> Style {
        Style {
            rotation: 0.0,
            ..self.style.clone()
        }
    }

    fn finish_shape(&mut self, ctx: &egui::Context, a: Pt, b: Pt) {
        let big = (a.x - b.x).abs() >= 3.0 || (a.y - b.y).abs() >= 3.0;
        let area = (a.x - b.x).abs() >= 3.0 && (a.y - b.y).abs() >= 3.0;
        let line = matches!(self.tool, Tool::Arrow | Tool::Line);
        if (line && !big) || (!line && !area) {
            return;
        }
        let Some(shape) = self.shape_for(a, b) else {
            return;
        };
        let callout = matches!(shape, Shape::Callout { .. });
        let (color, w, st) = (self.new_color(), self.width, self.new_style());
        let mut id = 0;
        self.change(ctx, |p| {
            id = p.annotations.add_styled(shape, color, w, st);
        });
        self.select(Some(id));
        if callout {
            self.edit_text(ctx, id);
        }
    }

    fn commit_text(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.editing_text.take() {
            self.hidden_item = None;
            if let Some((_, text, _)) = self.text_edit.take() {
                let (c, size, bg) = (self.color, self.text_size, self.text_bg);
                let is_callout = matches!(
                    self.project.annotations.get(id).map(|i| &i.shape),
                    Some(Shape::Callout { .. })
                );
                if is_callout {
                    self.change(ctx, |p| {
                        if let Some(Item {
                            shape:
                                Shape::Callout {
                                    text: t, size: s, ..
                                },
                            ..
                        }) = p.annotations.get_mut(id)
                        {
                            *t = text;
                            *s = size;
                        }
                    });
                    return;
                }
                self.change(ctx, |p| {
                    if text.trim().is_empty() {
                        p.annotations.remove(id);
                    } else if let Some(Item {
                        shape:
                            Shape::Text {
                                text: t,
                                size: s,
                                background: b,
                                ..
                            },
                        color,
                        ..
                    }) = p.annotations.get_mut(id)
                    {
                        *t = text;
                        *s = size;
                        *b = bg;
                        *color = c;
                    }
                });
            }
            return;
        }
        if let Some((pos, text, _)) = self.text_edit.take() {
            if !text.trim().is_empty() {
                let (c, w, size, bg) = (self.color, self.width, self.text_size, self.text_bg);
                let st = self.new_style();
                self.change(ctx, |p| {
                    p.annotations.add_styled(
                        Shape::Text {
                            pos,
                            text,
                            size,
                            background: bg,
                        },
                        c,
                        w,
                        st,
                    );
                });
            }
        }
    }

    fn text_input(&mut self, ctx: &egui::Context, view: View) {
        let Some((pos, text, first)) = &mut self.text_edit else {
            return;
        };
        let screen = view.to_screen(*pos);
        let mut commit = false;
        let mut cancel = false;
        egui::Area::new(self.id.0.with("texteingabe"))
            .fixed_pos(screen)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    let font =
                        egui::FontId::proportional((self.text_size * view.scale).clamp(12.0, 48.0));
                    let r = ui.add(
                        egui::TextEdit::multiline(text)
                            .font(font)
                            .desired_rows(1)
                            .desired_width(280.0)
                            .hint_text("Type text, Enter to apply, Shift+Enter for a new line"),
                    );
                    if *first {
                        r.request_focus();
                        *first = false;
                    }
                    let (enter, shift, esc) = ui.input(|i| {
                        (
                            i.key_pressed(egui::Key::Enter),
                            i.modifiers.shift,
                            i.key_pressed(egui::Key::Escape),
                        )
                    });
                    if enter && !shift {
                        commit = true;
                    }
                    if esc {
                        cancel = true;
                    } else if r.lost_focus() {
                        // a click anywhere else applies the text
                        commit = true;
                    }
                });
            });
        if commit {
            if let Some((_, t, _)) = &mut self.text_edit {
                // Enter inserted a line break; remove it
                while t.ends_with('\n') {
                    t.pop();
                }
            }
            self.commit_text(ctx);
        } else if cancel {
            self.text_edit = None;
            if self.editing_text.take().is_some() {
                self.hidden_item = None;
                self.request_render(ctx);
            }
        }
    }

    /// Preview of ongoing operations, selection frame and crop frame.
    fn paint_overlays(&self, painter: &egui::Painter, view: View) {
        let preview = |shape: Shape| Item {
            id: 0,
            shape,
            color: self.new_color(),
            width: self.width,
            style: self.new_style(),
        };
        if let (Some(a), Some(b)) = (self.drag_from, self.drag_to) {
            if let Some(s) = self.shape_for(a, b) {
                paint_item(painter, view, &preview(s), Vec2::ZERO);
            }
        }
        if self.points.len() >= 2 {
            let points = self.points.clone();
            let shape = if self.tool == Tool::Marker {
                Shape::Marker { points }
            } else {
                Shape::Freehand { points }
            };
            paint_item(painter, view, &preview(shape), Vec2::ZERO);
        }
        // alignment guides
        let guide = Stroke::new(1.0_f32, Color32::from_rgb(236, 72, 153));
        let (iw, ih) = (self.project.width() as f32, self.project.height() as f32);
        for (vertical, v) in &self.guides {
            let (a, b) = if *vertical {
                (Pt::new(*v, 0.0), Pt::new(*v, ih))
            } else {
                (Pt::new(0.0, *v), Pt::new(iw, *v))
            };
            painter.line_segment([view.to_screen(a), view.to_screen(b)], guide);
        }
        // object while it is moved or reshaped
        let live = |id: u64| -> Option<Item> {
            let item = self.project.annotations.get(id)?.clone();
            Some(match self.moving {
                Some((mid, h, a, b)) if mid == id => match h {
                    None => {
                        let mut i = item;
                        i.translate(b.x - a.x, b.y - a.y);
                        i
                    }
                    Some(h) => item.with_handle_moved(h, b.x - a.x, b.y - a.y),
                },
                _ => item,
            })
        };
        if let Some((id, ..)) = self.moving {
            if let Some(item) = live(id) {
                paint_item(painter, view, &item, Vec2::ZERO);
            }
        }
        if let Some(id) = self.selected {
            if self.editing_text != Some(id) {
                if let Some(item) = live(id) {
                    let (lo, hi) = item.bounds();
                    let r = ERect::from_min_max(view.to_screen(lo), view.to_screen(hi));
                    painter.rect_stroke(
                        r.expand(2.0),
                        2.0,
                        Stroke::new(1.0_f32, ACCENT.gamma_multiply(0.8)),
                        StrokeKind::Outside,
                    );
                    // grips: white squares with a dark border, like common editors
                    for (kind, h) in item.handles() {
                        let c = view.to_screen(h);
                        if kind == Handle::Rotate {
                            let pivot = view.to_screen(item.center());
                            let dir = (c - pivot).normalized();
                            painter.line_segment(
                                [c - dir * 5.0, c - dir * 22.0],
                                Stroke::new(1.0_f32, ACCENT),
                            );
                            painter.circle_filled(c, 5.5, Color32::WHITE);
                            painter.circle_stroke(c, 5.5, Stroke::new(1.5_f32, ACCENT));
                            continue;
                        }
                        let g = ERect::from_center_size(c, Vec2::splat(10.0));
                        painter.rect_filled(g, 1.5, Color32::WHITE);
                        painter.rect_stroke(
                            g,
                            1.5,
                            Stroke::new(1.0_f32, Color32::from_rgb(30, 34, 44)),
                            StrokeKind::Inside,
                        );
                    }
                }
            }
        }
        if let Some((a, b)) = self.crop {
            let r = ERect::from_two_pos(view.to_screen(a), view.to_screen(b));
            let full = painter.clip_rect();
            let shade = Color32::from_black_alpha(160);
            painter.rect_filled(
                ERect::from_min_max(full.min, Pos2::new(full.max.x, r.min.y)),
                0.0,
                shade,
            );
            painter.rect_filled(
                ERect::from_min_max(Pos2::new(full.min.x, r.max.y), full.max),
                0.0,
                shade,
            );
            painter.rect_filled(
                ERect::from_min_max(Pos2::new(full.min.x, r.min.y), Pos2::new(r.min.x, r.max.y)),
                0.0,
                shade,
            );
            painter.rect_filled(
                ERect::from_min_max(Pos2::new(r.max.x, r.min.y), Pos2::new(full.max.x, r.max.y)),
                0.0,
                shade,
            );
            painter.rect_stroke(
                r,
                0.0,
                Stroke::new(1.5_f32, Color32::WHITE),
                StrokeKind::Outside,
            );
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context, result: &mut ShowResult) {
        if self.text_edit.is_some() || self.confirm_close {
            return;
        }
        // Only a focused text field takes the keys; a slider that kept the focus after
        // dragging blocked the tool keys before.
        let typing = ctx
            .memory(|m| m.focused())
            .is_some_and(|id| egui::TextEdit::load_state(ctx, id).is_some());
        let input = ctx.input(|i| {
            (
                i.modifiers.command,
                i.modifiers.shift,
                i.key_pressed(egui::Key::Z),
                i.key_pressed(egui::Key::Y),
                i.key_pressed(egui::Key::S),
                i.key_pressed(egui::Key::C),
                i.key_pressed(egui::Key::P),
                i.key_pressed(egui::Key::Delete),
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::Enter),
                TOOLS
                    .iter()
                    .find(|(_, _, k)| i.key_pressed(*k))
                    .map(|t| t.0),
            )
        });
        let (cmd, shift, z, y, s, c, p, del, esc, enter, tool_key) = input;
        let browse = ctx.input(|i| {
            if !i.modifiers.alt {
                None
            } else if i.key_pressed(egui::Key::ArrowLeft) {
                Some(-1)
            } else if i.key_pressed(egui::Key::ArrowRight) {
                Some(1)
            } else {
                None
            }
        });
        if let (Some(dir), false) = (browse, typing) {
            self.navigate(ctx, dir, result);
            return;
        }
        let (cut, paste) = ctx.input(|i| {
            (
                i.events.iter().any(|e| matches!(e, egui::Event::Cut))
                    || (i.modifiers.command && i.key_pressed(egui::Key::X)),
                i.events.iter().any(|e| matches!(e, egui::Event::Paste(_)))
                    || (i.modifiers.command && i.key_pressed(egui::Key::V)),
            )
        });
        if !typing && cut && self.selected.is_some() {
            self.copy_object();
            self.delete_selected(ctx);
            return;
        }
        if !typing && paste && self.object_clip.is_some() {
            self.paste_object(ctx);
            return;
        }
        if cmd && z && !shift {
            self.undo(ctx);
        } else if cmd && (y || (z && shift)) {
            self.redo(ctx);
        } else if cmd && s {
            self.save(ctx, true);
        } else if cmd && p {
            self.print();
        } else if cmd && c && self.selected.is_some() && !typing {
            self.copy_object();
        } else if cmd && c {
            self.copy();
        } else if del && !typing {
            self.delete_selected(ctx);
        } else if esc {
            if self.crop.is_some() {
                self.crop = None;
            } else {
                self.selected = None;
            }
        } else if enter && self.crop.is_some() {
            self.apply_crop(ctx);
        } else if let (Some(t), false, false) = (tool_key, cmd, typing) {
            self.set_tool(t);
        } else if !cmd && !typing {
            const NUMS: [egui::Key; 9] = [
                egui::Key::Num1,
                egui::Key::Num2,
                egui::Key::Num3,
                egui::Key::Num4,
                egui::Key::Num5,
                egui::Key::Num6,
                egui::Key::Num7,
                egui::Key::Num8,
                egui::Key::Num9,
            ];
            if let Some(g) = self.design_group() {
                if let Some(n) = ctx.input(|i| NUMS.iter().position(|k| i.key_pressed(*k))) {
                    self.apply_design(ctx, g, n);
                }
            }
        }
        let _ = result;
    }

    fn close_dialog(&mut self, ctx: &egui::Context, result: &mut ShowResult) {
        if !self.confirm_close {
            return;
        }
        egui::Window::new("Unsaved changes")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label("Save your changes?");
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        self.confirm_close = false;
                        self.save(ctx, true);
                    }
                    if ui.button("Discard").clicked() {
                        result.keep = false;
                    }
                    if ui.button("Cancel").clicked() {
                        self.confirm_close = false;
                    }
                });
            });
    }

    fn undo(&mut self, ctx: &egui::Context) {
        if let Some(prev) = self.history.undo(self.project.clone()) {
            self.restore(ctx, prev);
        }
    }

    fn redo(&mut self, ctx: &egui::Context) {
        if let Some(next) = self.history.redo(self.project.clone()) {
            self.restore(ctx, next);
        }
    }

    fn restore(&mut self, ctx: &egui::Context, p: Project) {
        let size_changed = p.base.dimensions() != self.project.base.dimensions();
        self.project = p;
        self.selected = None;
        self.dirty = self.clean
            != (
                self.project.annotations.clone(),
                self.project.effects.clone(),
                self.project.base.dimensions(),
            );
        if size_changed {
            self.tex = None;
        }
        self.request_render(ctx);
    }

    fn delete_selected(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.selected.take() {
            self.change(ctx, |p| {
                p.annotations.remove(id);
            });
        }
    }

    /// Saving in the background: image, edit state, clipboard (REQ-21).
    fn save(&mut self, ctx: &egui::Context, close: bool) {
        if self.save_rx.is_some() {
            return;
        }
        if self.text_edit.is_some() {
            self.commit_text(ctx);
        }
        let project = self.project.clone();
        let path = self.path.clone();
        let (tx, rx) = channel();
        self.save_rx = Some(rx);
        self.close_after_save = close;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let t = Instant::now();
            let r = (|| -> anyhow::Result<()> {
                let img = sc_core::render::render(&project);
                sc_core::export::save(&img, &path, 95)?;
                project.save_project(&path)?;
                jobs::copy_image(&img)?;
                Ok(())
            })();
            measure::record("editor_save_copy_ms", t.elapsed().as_secs_f64() * 1000.0);
            let _ = tx.send(r.map_err(|e| format!("{e:#}")));
            ctx.request_repaint();
        });
    }

    fn copy(&mut self) {
        let project = self.project.clone();
        std::thread::spawn(move || {
            let img = sc_core::render::render(&project);
            let _ = jobs::copy_image(&img);
        });
        self.status = Some(("Copied to the clipboard".into(), false));
    }

    /// Prints the image as it looks now (with all objects) via the Windows print
    /// dialog. The file is not saved; a temporary copy is printed.
    fn print(&mut self) {
        let project = self.project.clone();
        let stem = self
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "ScreenCraft".into());
        let (tx, rx) = channel();
        self.print_rx = Some(rx);
        std::thread::spawn(move || {
            let r = (|| -> anyhow::Result<()> {
                let dir = std::env::temp_dir().join("ScreenCraft-print");
                // earlier print copies are no longer needed
                let _ = std::fs::remove_dir_all(&dir);
                std::fs::create_dir_all(&dir)?;
                let file = dir.join(format!("{stem}.png"));
                let img = sc_core::render::render(&project);
                sc_core::export::save(&img, &file, 95)?;
                sc_platform::print::print_file(&file)
            })();
            let _ = tx.send(r.map_err(|e| format!("{e:#}")));
        });
        self.status = Some(("Opening the print dialog …".into(), false));
    }

    fn save_as(&mut self) {
        let stem = self
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut dlg = rfd::FileDialog::new().set_file_name(format!("{stem}.png"));
        if let Some(d) = self.path.parent() {
            dlg = dlg.set_directory(d);
        }
        for f in sc_core::export::Format::ALL {
            dlg = dlg.add_filter(f.label(), &[f.extension()]);
        }
        if let Some(target) = dlg.save_file() {
            let project = self.project.clone();
            std::thread::spawn(move || {
                let img = sc_core::render::render(&project);
                let _ = sc_core::export::save(&img, &target, 90);
            });
            self.status = Some(("Saving …".into(), false));
        }
    }
}

fn c32(c: Color) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

/// Lightweight preview of an object using egui.
/// Curly brace: fill (fading towards the open side if wanted) and the outline.
fn paint_brace(
    painter: &egui::Painter,
    r: ERect,
    pts: Vec<Pos2>,
    item: &Item,
    alpha: f32,
    stroke: Stroke,
) {
    let st = &item.style;
    if let Some(f) = st.fill {
        let full = c32(f).gamma_multiply(alpha);
        // 0 at the closed side, 1 at the open side
        let fade = |q: Pos2| -> f32 {
            let v = match st.sides {
                Sides::Left | Sides::All => (q.x - r.left()) / r.width(),
                Sides::Right => (r.right() - q.x) / r.width(),
                Sides::Top => (q.y - r.top()) / r.height(),
                Sides::Bottom => (r.bottom() - q.y) / r.height(),
            };
            v.clamp(0.0, 1.0)
        };
        let col = |q: Pos2| {
            if st.fill_fade {
                full.gamma_multiply(1.0 - fade(q))
            } else {
                full
            }
        };
        let mut mesh = egui::Mesh::default();
        let c = r.center();
        mesh.colored_vertex(c, col(c));
        for q in &pts {
            mesh.colored_vertex(*q, col(*q));
        }
        let n = pts.len() as u32;
        for i in 1..=n {
            let j = if i == n { 1 } else { i + 1 };
            mesh.add_triangle(0, i, j);
        }
        painter.add(egui::Shape::mesh(mesh));
    }
    painter.add(egui::Shape::line(pts, stroke));
}

fn paint_item(painter: &egui::Painter, view: View, item: &Item, offset: Vec2) {
    let s = |p: Pt| view.to_screen(Pt::new(p.x + offset.x, p.y + offset.y));
    let alpha = f32::from(item.style.opacity.clamp(10, 100)) / 100.0;
    let color = c32(item.color).gamma_multiply(alpha);
    let w = (item.width * view.scale).max(1.0);
    let stroke = Stroke::new(w, color);
    if item.style.rotation != 0.0 && item.rotatable() {
        // lightweight preview: rotated outline of the object
        let mut plain = item.clone();
        plain.style.rotation = 0.0;
        let (lo, hi) = plain.bounds();
        let c = item.center();
        let pts: Vec<Pos2> = [lo, Pt::new(hi.x, lo.y), hi, Pt::new(lo.x, hi.y)]
            .iter()
            .map(|q| s(rotate_pt(*q, c, item.style.rotation)))
            .collect();
        painter.add(egui::Shape::closed_line(pts, stroke));
        return;
    }
    let box_of = |a: &Pt, b: &Pt| ERect::from_two_pos(s(*a), s(*b));
    let thin = Stroke::new(1.0_f32, Color32::WHITE);
    if let Shape::Brace { a, b, radius } = &item.shape {
        let lo = Pt::new(a.x.min(b.x), a.y.min(b.y));
        let hi = Pt::new(a.x.max(b.x), a.y.max(b.y));
        let pts = sc_core::document::brace_outline(lo, hi, *radius, item.style.sides)
            .into_iter()
            .map(s)
            .collect();
        paint_brace(painter, box_of(a, b), pts, item, alpha, stroke);
        return;
    }
    match &item.shape {
        // drawn above
        Shape::Brace { .. } => {}
        Shape::RoundRect { a, b, radius } => {
            let r = box_of(a, b);
            if let Some(f) = item.style.fill {
                painter.rect_filled(r, radius * view.scale, c32(f).gamma_multiply(alpha));
            }
            painter.rect_stroke(r, radius * view.scale, stroke, StrokeKind::Middle);
        }
        Shape::Callout { a, b, tail, .. } => {
            let r = box_of(a, b);
            let fill = c32(item.style.fill.unwrap_or(Color::WHITE));
            let c = r.center();
            let t = s(*tail);
            let d = (t - c).normalized();
            let n = Vec2::new(-d.y, d.x) * (r.width().min(r.height()) * 0.16).max(6.0);
            painter.add(egui::Shape::convex_polygon(
                vec![c + n, t, c - n],
                fill,
                stroke,
            ));
            painter.rect(r, 10.0, fill, stroke, StrokeKind::Middle);
        }
        Shape::Magnify { a, b, .. } => {
            let r = box_of(a, b);
            painter.circle_filled(
                r.center(),
                r.width().min(r.height()) / 2.0,
                Color32::from_white_alpha(25),
            );
            painter.add(egui::Shape::ellipse_stroke(
                r.center(),
                r.size() / 2.0,
                stroke,
            ));
        }
        Shape::Spotlight { a, b, round } => {
            let r = box_of(a, b);
            let full = painter.clip_rect();
            let dim = Color32::from_black_alpha(120);
            painter.rect_filled(
                ERect::from_min_max(full.min, Pos2::new(full.max.x, r.min.y)),
                0.0,
                dim,
            );
            painter.rect_filled(
                ERect::from_min_max(Pos2::new(full.min.x, r.max.y), full.max),
                0.0,
                dim,
            );
            painter.rect_filled(
                ERect::from_min_max(Pos2::new(full.min.x, r.min.y), Pos2::new(r.min.x, r.max.y)),
                0.0,
                dim,
            );
            painter.rect_filled(
                ERect::from_min_max(Pos2::new(r.max.x, r.min.y), Pos2::new(full.max.x, r.max.y)),
                0.0,
                dim,
            );
            if *round {
                painter.add(egui::Shape::ellipse_stroke(
                    r.center(),
                    r.size() / 2.0,
                    thin,
                ));
            } else {
                painter.rect_stroke(r, 8.0, thin, StrokeKind::Middle);
            }
        }
        Shape::SoftBlur { a, b } => {
            let r = box_of(a, b);
            painter.rect_filled(r, 6.0, Color32::from_rgba_unmultiplied(160, 160, 170, 140));
            painter.rect_stroke(r, 6.0, thin, StrokeKind::Inside);
        }
        Shape::Marker { points } => {
            let c = c32(Color {
                a: 110,
                ..item.color
            });
            painter.add(egui::Shape::line(
                points.iter().map(|p| s(*p)).collect(),
                Stroke::new(((item.width * 3.0 + 6.0) * view.scale).max(2.0), c),
            ));
        }
        Shape::Line { from, to } => {
            dashed_segment(painter, s(*from), s(*to), stroke, item.style.dash);
        }
        Shape::Arrow { from, to } => {
            let (a, b) = (s(*from), s(*to));
            let d = b - a;
            let len = d.length();
            if len < 1.0 {
                return;
            }
            let u = d / len;
            let head = (w * 4.0).max(12.0 * view.scale).min(len * 0.6);
            let half = head * 0.55;
            let heads = item.style.heads;
            if heads == Heads::Taper {
                if let Some(pts) = sc_core::render::taper_points(*from, *to, item.width) {
                    let pts: Vec<Pos2> = pts.into_iter().map(s).collect();
                    // concave outline: draw as the shaft quad and the head triangle
                    painter.add(egui::Shape::convex_polygon(
                        vec![pts[0], pts[1], pts[5], pts[6]],
                        color,
                        Stroke::NONE,
                    ));
                    painter.add(egui::Shape::convex_polygon(
                        vec![pts[2], pts[3], pts[4]],
                        color,
                        Stroke::NONE,
                    ));
                }
                return;
            }
            let open = heads == Heads::Open;
            let start = if heads == Heads::Both {
                a + u * head
            } else {
                a
            };
            let end = if open { b } else { b - u * (head - 1.0) };
            dashed_segment(painter, start, end, stroke, item.style.dash);
            let tip = |t: Pos2, dir: Vec2| {
                let base = t - dir * head;
                let n = Vec2::new(-dir.y, dir.x);
                if open {
                    painter.add(egui::Shape::line(
                        vec![base + n * half, t, base - n * half],
                        stroke,
                    ));
                } else {
                    painter.add(egui::Shape::convex_polygon(
                        vec![t, base + n * half, base - n * half],
                        color,
                        Stroke::NONE,
                    ));
                }
            };
            tip(b, u);
            match heads {
                Heads::Both => tip(a, -u),
                Heads::Dot => {
                    painter.circle_filled(a, (w * 1.6).max(4.0 * view.scale), color);
                }
                _ => {}
            }
        }
        Shape::Rect { a, b } => {
            painter.rect_stroke(
                ERect::from_two_pos(s(*a), s(*b)),
                0.0,
                stroke,
                StrokeKind::Middle,
            );
        }
        Shape::Ellipse { a, b } => {
            let r = ERect::from_two_pos(s(*a), s(*b));
            let pts: Vec<Pos2> = (0..64)
                .map(|i| {
                    let t = i as f32 / 64.0 * std::f32::consts::TAU;
                    r.center() + Vec2::new(t.cos() * r.width() / 2.0, t.sin() * r.height() / 2.0)
                })
                .collect();
            painter.add(egui::Shape::closed_line(pts, stroke));
        }
        Shape::Highlight { a, b } => {
            let alpha = if item.style.tint {
                (f32::from(item.style.opacity.clamp(10, 100)) * 2.55) as u8
            } else {
                110
            };
            painter.rect_filled(
                ERect::from_two_pos(s(*a), s(*b)),
                0.0,
                Color32::from_rgba_unmultiplied(item.color.r, item.color.g, item.color.b, alpha),
            );
        }
        Shape::Blur { a, b } => {
            let r = ERect::from_two_pos(s(*a), s(*b));
            painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(120, 120, 120, 150));
            painter.rect_stroke(
                r,
                0.0,
                Stroke::new(1.0_f32, Color32::WHITE),
                StrokeKind::Inside,
            );
        }
        Shape::Freehand { points } => {
            painter.add(egui::Shape::line(
                points.iter().map(|p| s(*p)).collect(),
                stroke,
            ));
        }
        Shape::Step { center, number } => {
            let c = s(*center);
            let r = step_radius(item.width) * view.scale;
            let pts: Vec<Pos2> = sc_core::document::step_outline(
                *center,
                step_radius(item.width),
                item.style.step_kind,
            )
            .into_iter()
            .map(s)
            .collect();
            painter.add(egui::Shape::convex_polygon(
                pts,
                color,
                Stroke::new((2.0 * view.scale).max(1.0), Color32::WHITE),
            ));
            let fg = match item.style.text_color {
                Some(t) => c32(t),
                None if item.color.luminance() > 0.6 => Color32::BLACK,
                None => Color32::WHITE,
            };
            let text = sc_core::document::step_label(*number, item.style.numbering);
            let chars = text.chars().count() as f32;
            painter.text(
                c,
                egui::Align2::CENTER_CENTER,
                text,
                egui::FontId::proportional(r * if chars > 2.0 { 2.3 / chars } else { 1.15 }),
                fg,
            );
        }
        Shape::Text {
            pos,
            text,
            size,
            background,
        } => {
            let font = egui::FontId::proportional(size * view.scale);
            let fg = if *background {
                if item.color.luminance() > 0.6 {
                    Color32::BLACK
                } else {
                    Color32::WHITE
                }
            } else {
                color
            };
            let galley = painter.layout_no_wrap(text.clone(), font, fg);
            let p = s(*pos);
            if *background {
                let pad = size * view.scale * 0.35;
                painter.rect_filled(
                    ERect::from_min_size(
                        p - Vec2::splat(pad),
                        galley.size() + Vec2::splat(2.0 * pad),
                    ),
                    0.0,
                    color,
                );
            }
            painter.galley(p, galley, fg);
        }
    }
}

fn tool_icon(t: Tool) -> Icon {
    match t {
        Tool::Select => Icon::Select,
        Tool::Arrow => Icon::Arrow,
        Tool::Line => Icon::Line,
        Tool::Rect => Icon::Rect,
        Tool::Ellipse => Icon::Ellipse,
        Tool::Text => Icon::Text,
        Tool::Step => Icon::Step,
        Tool::Highlight => Icon::Highlight,
        Tool::Blur => Icon::Blur,
        Tool::Freehand => Icon::Pen,
        Tool::Crop => Icon::Crop,
        Tool::RoundRect => Icon::RoundRect,
        Tool::Brace => Icon::Brace,
        Tool::Callout => Icon::Callout,
        Tool::Magnify => Icon::Magnify,
        Tool::Spotlight => Icon::Spotlight,
        Tool::SoftBlur => Icon::SoftBlur,
        Tool::Marker => Icon::Marker,
    }
}

fn colour_name(c: Color) -> &'static str {
    match (c.r, c.g, c.b) {
        (220, 38, 38) => "Red",
        (234, 88, 12) => "Orange",
        (250, 204, 21) => "Yellow",
        (22, 163, 74) => "Green",
        (37, 99, 235) => "Blue",
        (147, 51, 234) => "Purple",
        (0, 0, 0) => "Black",
        _ => "White",
    }
}

/// Shift while drawing: lines in 45 degree steps, boxes square.
fn constrain(tool: Tool, a: Pt, p: Pt) -> Pt {
    let (dx, dy) = (p.x - a.x, p.y - a.y);
    match tool {
        Tool::Arrow | Tool::Line => {
            let len = (dx * dx + dy * dy).sqrt();
            let ang =
                (dy.atan2(dx) / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
            Pt::new(a.x + len * ang.cos(), a.y + len * ang.sin())
        }
        Tool::Freehand | Tool::Marker | Tool::Text | Tool::Step | Tool::Select | Tool::Crop => p,
        _ => {
            let m = dx.abs().max(dy.abs());
            Pt::new(a.x + m * dx.signum(), a.y + m * dy.signum())
        }
    }
}

fn font_name(f: FontFace) -> &'static str {
    match f {
        FontFace::Sans => "Sans",
        FontFace::Serif => "Serif",
        FontFace::Mono => "Mono",
        FontFace::Hand => "Handwriting",
    }
}

fn torn_name(t: Torn) -> &'static str {
    match t {
        Torn::None => "None",
        Torn::Bottom => "Bottom",
        Torn::Right => "Right",
        Torn::BottomRight => "Bottom and right",
        Torn::All => "All sides",
    }
}

fn corner_name(c: Corner) -> &'static str {
    match c {
        Corner::TopLeft => "Top left",
        Corner::TopRight => "Top right",
        Corner::BottomLeft => "Bottom left",
        Corner::BottomRight => "Bottom right",
        Corner::Center => "Centre",
    }
}

/// Straight segment as solid, dashed or dotted line (preview).
fn dashed_segment(painter: &egui::Painter, a: Pos2, b: Pos2, stroke: Stroke, dash: Dash) {
    let w = stroke.width.max(1.0);
    match dash {
        Dash::Solid => {
            painter.line_segment([a, b], stroke);
        }
        Dash::Dashed => {
            painter.extend(egui::Shape::dashed_line(&[a, b], stroke, w * 3.0, w * 2.0));
        }
        Dash::Dotted => {
            painter.extend(egui::Shape::dotted_line(
                &[a, b],
                stroke.color,
                w * 2.0,
                w / 2.0,
            ));
        }
    }
}

/// A small close button with a drawn X (no font glyph needed).
/// Reads "12", "C" / "AB" or "iii" back into a number; letters are read the
/// way the current counting shows them.
fn parse_step_label(s: &str, numbering: Numbering) -> Option<f64> {
    let t = s.trim();
    if let Ok(v) = t.parse::<u32>() {
        return Some(v.min(999) as f64);
    }
    if t.is_empty() || !t.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    let roman = t.to_ascii_lowercase();
    if numbering == Numbering::Roman && roman.chars().all(|c| "ivxlcdm".contains(c)) {
        let val = |c| match c {
            'i' => 1,
            'v' => 5,
            'x' => 10,
            'l' => 50,
            'c' => 100,
            'd' => 500,
            _ => 1000,
        };
        let d: Vec<i64> = roman.chars().map(val).collect();
        let mut sum = 0;
        for (k, v) in d.iter().enumerate() {
            if d.get(k + 1).is_some_and(|nx| nx > v) {
                sum -= v;
            } else {
                sum += v;
            }
        }
        return (sum > 0).then_some(sum.min(999) as f64);
    }
    // A = 1 … Z = 26, AA = 27
    let mut v: u64 = 0;
    for c in t.to_ascii_uppercase().bytes() {
        v = (v * 26 + (c - b'A' + 1) as u64).min(999);
    }
    Some(v as f64)
}

/// How long the pointer rests on a tool icon before its designs open (seconds).
const HOVER_OPEN: f64 = 0.6;

/// Number field with up and down arrows; the mouse wheel over it counts too.
/// Returns true when the value changed.
fn number_spin(
    ui: &mut egui::Ui,
    n: &mut u32,
    numbering: Numbering,
    focus: bool,
    tip: &str,
) -> bool {
    let before = *n;
    // fixed size: the field does not grow or shrink when clicked into
    let mut v = *n as f64;
    let r = widgets::value_field(
        ui,
        &mut v,
        0.0..=999.0,
        1.0,
        52.0,
        &|v| sc_core::document::step_label(v as u32, numbering),
        &|t| parse_step_label(t, numbering),
    );
    *n = v as u32;
    if focus {
        r.request_focus();
    }
    let r = r.on_hover_text(tip);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(18.0, 28.0), Sense::hover());
    let halves = [
        (
            ERect::from_min_max(rect.min, Pos2::new(rect.max.x, rect.center().y - 0.5)),
            true,
        ),
        (
            ERect::from_min_max(Pos2::new(rect.min.x, rect.center().y + 0.5), rect.max),
            false,
        ),
    ];
    for (k, (h, up)) in halves.into_iter().enumerate() {
        let b = ui
            .interact(h, ui.id().with(("num-spin", k)), Sense::click())
            .on_hover_text(if up { "One up" } else { "One down" });
        let fill = if b.is_pointer_button_down_on() {
            theme::accent().gamma_multiply(0.5)
        } else if b.hovered() {
            theme::faint()
        } else {
            theme::surface_hi()
        };
        ui.painter().rect_filled(h, 4.0, fill);
        let c = h.center();
        let (a, d) = (4.0, if up { -2.5 } else { 2.5 });
        ui.painter().add(egui::Shape::convex_polygon(
            vec![
                c + Vec2::new(-a, -d),
                c + Vec2::new(a, -d),
                c + Vec2::new(0.0, d),
            ],
            theme::text(),
            Stroke::NONE,
        ));
        if b.clicked() {
            *n = if up {
                (*n + 1).min(999)
            } else {
                n.saturating_sub(1)
            };
        }
    }
    // mouse wheel over the field or the arrows
    if r.hovered() || ui.rect_contains_pointer(rect) {
        let wheel = ui.input(|i| i.raw_scroll_delta.y);
        if wheel > 0.0 {
            *n = (*n + 1).min(999);
        } else if wheel < 0.0 {
            *n = n.saturating_sub(1);
        }
    }
    *n != before
}

fn close_x(ui: &mut egui::Ui, tip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
    let resp = resp
        .on_hover_text(tip)
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, 6.0, theme::border().gamma_multiply(0.6));
    }
    let c = rect.center();
    let d = 4.5;
    let stroke = Stroke::new(1.6_f32, theme::text());
    ui.painter()
        .line_segment([c + Vec2::new(-d, -d), c + Vec2::new(d, d)], stroke);
    ui.painter()
        .line_segment([c + Vec2::new(-d, d), c + Vec2::new(d, -d)], stroke);
    resp.clicked()
}

/// Thin vertical line between groups of buttons in the editor header.
fn group_line(ui: &mut egui::Ui) {
    ui.add_space(8.0);
    let (r, _) = ui.allocate_exact_size(Vec2::new(1.0, 22.0), Sense::hover());
    ui.painter().vline(
        r.center().x,
        r.y_range(),
        Stroke::new(1.0_f32, theme::border()),
    );
    ui.add_space(8.0);
}

#[cfg(test)]
mod number_tests {
    use super::*;

    #[test]
    fn step_labels_read_back() {
        assert_eq!(parse_step_label("12", Numbering::Arabic), Some(12.0));
        assert_eq!(parse_step_label("C", Numbering::Letters), Some(3.0));
        assert_eq!(parse_step_label("ab", Numbering::Letters), Some(28.0));
        assert_eq!(parse_step_label("iv", Numbering::Roman), Some(4.0));
        assert_eq!(parse_step_label("xii", Numbering::Roman), Some(12.0));
        assert_eq!(parse_step_label("", Numbering::Arabic), None);
        assert_eq!(parse_step_label("1a", Numbering::Letters), None);
    }
}

#[cfg(test)]
#[path = "editor_stress.rs"]
mod stress;

#[cfg(test)]
#[path = "editor_layout_test.rs"]
mod layout_test;
