//! Main window (REQ-12 to REQ-17).
//!
//! Layout: sidebar with capture tiles, gallery grouped by day, floating
//! selection bar, toasts. Below 860 points of width the sidebar shrinks to icons.

use crate::app::{Action, Event};
use crate::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use crate::icons::{self, Icon};
use crate::theme;
use crate::widgets::{self, Kind, ToastKind, Toasts};
use chrono::{DateTime, Local};
use sc_core::workspace::{self, Entry};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Sender};
use std::time::SystemTime;

const LARGE: u32 = 1600;
const THUMB_PX: u32 = 480;

/// Fully decoded thumbnail from the background.
pub struct Thumb {
    pub path: PathBuf,
    pub modified: SystemTime,
    pub large: bool,
    pub dims: (u32, u32),
    pub image: egui::ColorImage,
}

/// Actions the main window reports to the app.
pub enum UiAction {
    Capture(Action),
    Delayed,
    Hide,
    Paste,
    Edit(Vec<PathBuf>),
    /// Open a video in the player and start playing.
    Play(PathBuf),
    Copy(PathBuf),
    SaveAs(PathBuf),
    Rename(PathBuf, String),
    Delete(Vec<PathBuf>),
    OpenWith(PathBuf),
    OpenFolder,
    /// Opens Explorer with the file selected.
    ShowInExplorer(PathBuf),
    OpenLink(String),
    Stitch(Vec<PathBuf>, bool),
    Qr(PathBuf),
    Document(Vec<PathBuf>, String),
    Import(Vec<PathBuf>),
    OpenSettings,
    /// Menu "Design" or F12: shown and saved at once.
    SetDesign(crate::design::Design),
    OpenAbout,
    /// Drag these files out of the library (always as a copy).
    DragOut(Vec<PathBuf>),
    SaveSettings(crate::settings_ui::Saved),
    /// Switch "open after capture" changed.
    SetAutoOpen(bool),
}

/// Position of the main window: docked above the notification area, or free.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct WindowState {
    docked: bool,
    /// Position and size of the normal (not maximized) window.
    pos: Option<[f32; 2]>,
    size: Option<[f32; 2]>,
    /// Maximized on the monitor of `pos`.
    #[serde(default)]
    maximized: bool,
    /// Time span shown in the library.
    #[serde(default)]
    period: workspace::Period,
    /// Images, videos or both; every opening of the window starts with images.
    #[serde(skip, default = "images_only")]
    kind: workspace::Kind,
}

fn images_only() -> workspace::Kind {
    workspace::Kind::Images
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            docked: true,
            pos: None,
            size: None,
            maximized: false,
            period: workspace::Period::All,
            kind: workspace::Kind::Images,
        }
    }
}

struct ThumbTex {
    modified: SystemTime,
    tex: egui::TextureHandle,
    dims: (u32, u32),
}

pub struct WorkspaceUi {
    pub dir: PathBuf,
    entries: Vec<Entry>,
    thumbs: HashMap<PathBuf, ThumbTex>,
    requested: HashSet<(PathBuf, bool)>,
    worker: Sender<(PathBuf, SystemTime, bool)>,
    selected: Vec<PathBuf>,
    filter: String,
    toasts: Toasts,
    pub settings: crate::settings_ui::SettingsUi,
    pub about: crate::about_ui::AboutUi,
    pub config_path: PathBuf,
    pub notices: Vec<String>,
    /// Shortcuts for region, full screen, last region, main window.
    pub shortcuts: [String; 4],
    pub video_shortcut: String,
    pub delay_seconds: u32,
    pub qr: Option<Vec<String>>,
    pub request_focus: bool,
    rename: Option<(PathBuf, String, bool)>,
    doc_title: Option<String>,
    large: Option<(PathBuf, Option<egui::TextureHandle>)>,
    id: egui::ViewportId,
    card_width: f32,
    /// Card to scroll into view after keyboard navigation.
    scroll_to: Option<PathBuf>,
    /// Columns of the last grid layout (for arrow-key navigation).
    grid_cols: usize,
    focus_frames: u8,
    shown: bool,
    /// Docked or free window, saved next to the configuration.
    window: WindowState,
    window_saved: WindowState,
    window_changed: Option<std::time::Instant>,
    /// Mirror of the setting "open the main window after a capture".
    pub auto_open: bool,
    /// The saved design, for the menu.
    pub design: crate::design::Design,
    /// The docked window had the focus since it was shown (closes when it loses it).
    had_focus: bool,
    shown_at: Option<std::time::Instant>,
    /// When the docked window was last put back into its corner.
    last_snap: Option<std::time::Instant>,
    /// Folder check: files added or removed outside ScreenCraft show up by themselves.
    dir_seen: Option<(std::time::Instant, [Option<SystemTime>; 3])>,
    was_typing: bool,
    /// Position and size the window was opened with.
    open_place: Option<([f32; 2], [f32; 2], bool)>,
}

impl WorkspaceUi {
    pub fn new(dir: PathBuf, tx: Sender<Event>, ctx: egui::Context) -> Self {
        // Decode thumbnails on two background threads so the window is ready immediately.
        let (wtx, wrx) = channel::<(PathBuf, SystemTime, bool)>();
        let wrx = std::sync::Arc::new(std::sync::Mutex::new(wrx));
        for _ in 0..2 {
            let wrx = wrx.clone();
            let tx = tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || loop {
                let job = match wrx.lock() {
                    Ok(rx) => rx.recv(),
                    Err(_) => break,
                };
                let Ok((path, modified, large)) = job else {
                    break;
                };
                let max = if large { LARGE } else { THUMB_PX };
                let (img, dims) = if workspace::is_video(&path) {
                    // a frame from Windows, or a dark 16:9 area
                    let img = sc_platform::thumbnail::shell_thumbnail(&path, max)
                        .and_then(|(w, h, px)| image::RgbaImage::from_raw(w, h, px))
                        .unwrap_or_else(|| {
                            image::RgbaImage::from_pixel(320, 180, image::Rgba([30, 30, 34, 255]))
                        });
                    (image::DynamicImage::ImageRgba8(img), (0, 0))
                } else {
                    let Ok(img) = image::open(&path) else {
                        continue;
                    };
                    let dims = (img.width(), img.height());
                    (img, dims)
                };
                let small = if img.width() > max || img.height() > max {
                    img.thumbnail(max, max)
                } else {
                    img
                }
                .to_rgba8();
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [small.width() as usize, small.height() as usize],
                    small.as_raw(),
                );
                let thumb = Thumb {
                    path,
                    modified,
                    large,
                    dims,
                    image,
                };
                if tx.send(Event::Thumb(thumb)).is_err() {
                    break;
                }
                ctx.request_repaint();
            });
        }
        Self {
            dir,
            entries: Vec::new(),
            thumbs: HashMap::new(),
            requested: HashSet::new(),
            worker: wtx,
            selected: Vec::new(),
            filter: String::new(),
            toasts: Toasts::default(),
            settings: Default::default(),
            about: Default::default(),
            config_path: PathBuf::new(),
            notices: Vec::new(),
            shortcuts: Default::default(),
            video_shortcut: String::new(),
            delay_seconds: 3,
            qr: None,
            request_focus: true,
            rename: None,
            doc_title: None,
            large: None,
            id: egui::ViewportId::from_hash_of("screencraft-main"),
            card_width: 230.0,
            scroll_to: None,
            grid_cols: 3,
            focus_frames: 0,
            shown: false,
            window: WindowState::default(),
            window_saved: WindowState::default(),
            window_changed: None,
            auto_open: false,
            design: crate::design::Design::of(&Default::default()),
            had_focus: false,
            shown_at: None,
            last_snap: None,
            dir_seen: None,
            was_typing: false,
            open_place: None,
        }
    }

    pub fn refresh(&mut self) {
        match workspace::list(&self.dir) {
            Ok(e) => self.entries = e,
            Err(e) => self.set_status(format!("Capture folder not readable: {e:#}"), true),
        }
        let current: HashMap<&PathBuf, SystemTime> =
            self.entries.iter().map(|e| (&e.path, e.modified)).collect();
        self.selected.retain(|p| current.contains_key(p));
        self.thumbs
            .retain(|p, t| current.get(p) == Some(&t.modified));
        let thumbs = &self.thumbs;
        self.requested
            .retain(|(p, large)| *large || thumbs.contains_key(p));
    }

    pub fn select_only(&mut self, path: PathBuf) {
        self.selected = vec![path];
    }

    pub fn set_status(&mut self, text: String, error: bool) {
        self.toasts.push(
            text,
            if error {
                ToastKind::Error
            } else {
                ToastKind::Success
            },
        );
    }

    pub fn info(&mut self, text: String) {
        self.toasts.push(text, ToastKind::Info);
    }

    pub fn accept_thumb(&mut self, ctx: &egui::Context, t: Thumb) {
        let name = t.path.to_string_lossy().into_owned();
        if t.large {
            if let Some((p, slot)) = &mut self.large {
                if *p == t.path {
                    *slot = Some(ctx.load_texture(name, t.image, egui::TextureOptions::LINEAR));
                }
            }
            self.requested.remove(&(t.path, true));
            return;
        }
        let tex = ctx.load_texture(name, t.image, egui::TextureOptions::LINEAR);
        self.thumbs.insert(
            t.path,
            ThumbTex {
                modified: t.modified,
                tex,
                dims: t.dims,
            },
        );
    }

    fn window_file(&self) -> PathBuf {
        self.config_path.with_file_name("window.json")
    }

    /// Reads the docked/free window state (after `config_path` is set).
    pub fn load_window_state(&mut self) {
        if let Ok(text) = std::fs::read_to_string(self.window_file()) {
            if let Ok(w) = serde_json::from_str::<WindowState>(&text) {
                self.window = w.clone();
                self.window_saved = w;
            }
        }
    }

    fn save_window_state(&mut self) {
        if self.window != self.window_saved {
            if let Ok(text) = serde_json::to_string_pretty(&self.window) {
                let _ = std::fs::write(self.window_file(), text);
            }
            self.window_saved = self.window.clone();
        }
        self.window_changed = None;
    }

    fn request(&mut self, e: &Entry, large: bool) {
        if self.requested.insert((e.path.clone(), large)) {
            let _ = self.worker.send((e.path.clone(), e.modified, large));
        }
    }

    /// Shows the main window. It is never destroyed, only hidden; so it opens instantly.
    /// Returns actions and whether it should stay visible.
    /// The main window was removed: the next show starts fresh (focus tracking,
    /// pending window state).
    pub fn mark_hidden(&mut self) {
        if self.shown {
            self.shown = false;
            // the next opening shows images again
            self.window.kind = workspace::Kind::Images;
            self.window_saved.kind = workspace::Kind::Images;
            self.had_focus = false;
            self.focus_frames = 0;
            if self.window_changed.is_some() {
                self.save_window_state();
            }
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, visible: bool) -> (Vec<UiAction>, bool) {
        // As in the reference product: bottom right above the notification area of the primary monitor.
        let (dock_pos, dock_size) = popup_place(self.window.size);
        let (pos, size, maximized) = if self.window.docked {
            // the docked window always fits on its monitor (a saved size may be larger)
            (dock_pos, dock_size, false)
        } else {
            let (p, s, full) = fit_on_screen(
                self.window.pos.unwrap_or(dock_pos),
                self.window.size.unwrap_or(dock_size),
            );
            (p, s, self.window.maximized || full)
        };
        // Position and size go into the builder only when the window opens. A builder
        // that changes every frame makes egui move the window back while the user drags
        // or resizes it (the window shook and jumped back).
        if !self.shown || self.open_place.is_none() {
            self.open_place = Some((pos, size, maximized));
        }
        let (pos, size, maximized) = self.open_place.unwrap_or((pos, size, maximized));
        let builder = egui::ViewportBuilder::default()
            .with_title("ScreenCraft")
            .with_position(pos)
            .with_inner_size(size)
            .with_min_inner_size([560.0, 420.0])
            .with_maximized(maximized)
            .with_icon(crate::icon::data());
        let builder = if visible {
            builder
        } else {
            builder.with_visible(false)
        };
        // After showing, request visibility and focus for a few frames; the first
        // command can get lost before the window is first painted.
        if visible && std::mem::take(&mut self.request_focus) {
            self.focus_frames = 3;
        }
        if !visible {
            self.focus_frames = 0;
            if self.window_changed.is_some() {
                self.save_window_state();
            }
        }
        let focus = self.focus_frames > 0;
        self.focus_frames = self.focus_frames.saturating_sub(1);
        let hide_now = !visible && self.shown;
        if visible && !self.shown {
            self.shown_at = Some(std::time::Instant::now());
            self.had_focus = false;
        }
        self.shown = visible;
        ctx.show_viewport_immediate(self.id, builder, |ctx, _| {
            theme::sync_modifiers(ctx);
            if !visible {
                // The change in the builder alone does not hide the window; without this
                // command a black window remained after closing.
                if hide_now {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                }
                return (Vec::new(), false);
            }
            if focus {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                sc_platform::style::style_own_windows(crate::theme::is_dark());
            }
            self.track_window(ctx, dock_pos);
            self.watch_folder(ctx);
            let mut actions = Vec::new();
            self.ui(ctx, &mut actions);
            let mut close = ctx.input(|i| i.viewport().close_requested());
            // Docked like a pop-up: a click elsewhere (desktop, other window) closes it.
            let focused = ctx.input(|i| i.viewport().focused);
            let settled = self
                .shown_at
                .is_some_and(|t| t.elapsed() > std::time::Duration::from_millis(600));
            if focused == Some(true) {
                self.had_focus = true;
            } else if focused == Some(false)
                && self.window.docked
                && self.had_focus
                && settled
                && !self.settings.open
                && !self.about.open
                && self.rename.is_none()
                && self.doc_title.is_none()
                // our own windows (editor, capture mode, helper window) do not count
                && sc_platform::foreground_is_foreign()
            {
                close = true;
            }
            (actions, !close)
        })
    }

    /// Docked: the window stays in the corner (moving it snaps back).
    /// Free: position and size are remembered.
    fn track_window(&mut self, ctx: &egui::Context, dock_pos: [f32; 2]) {
        let (outer, inner) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().inner_rect));
        let (Some(outer), Some(inner)) = (outer, inner) else {
            return;
        };
        let size = [inner.width().round(), inner.height().round()];
        if self.window.docked && self.window.size.is_none() {
            self.window.size = Some(size);
            self.window_saved.size = Some(size);
        }
        if self.window.docked {
            // Never fight the user while the window is dragged or resized: snap back once
            // the mouse is released, and give Windows time to apply the last move.
            if sc_platform::left_button_down()
                || self
                    .last_snap
                    .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(400))
            {
                ctx.request_repaint_after(std::time::Duration::from_millis(120));
                return;
            }
            let moved =
                (outer.min.x - dock_pos[0]).abs() > 3.0 || (outer.min.y - dock_pos[1]).abs() > 3.0;
            let resized = self.window.size.is_some_and(|s| s != size);
            if resized {
                // size changed by the user: keep it (at most the monitor) and re-anchor in the corner
                let (p, fit) = popup_place(Some(size));
                self.window.size = Some(fit);
                self.window_changed = Some(std::time::Instant::now());
                self.last_snap = Some(std::time::Instant::now());
                if fit != size {
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(
                        fit[0], fit[1],
                    )));
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(Pos2::new(p[0], p[1])));
            } else if moved && !on_dock_monitor(outer.center()) {
                // dragged onto another monitor: becomes a free window there
                self.window.docked = false;
                self.window.pos = Some([outer.min.x.round(), outer.min.y.round()]);
                self.window.size = Some(size);
                self.window.maximized = false;
                self.save_window_state();
            } else if moved {
                self.last_snap = Some(std::time::Instant::now());
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(Pos2::new(
                    dock_pos[0],
                    dock_pos[1],
                )));
            }
        } else {
            // A maximized window keeps the last normal place; only the flag changes.
            let maximized = ctx.input(|i| i.viewport().maximized).unwrap_or(false);
            if maximized != self.window.maximized {
                self.window.maximized = maximized;
                self.window_changed = Some(std::time::Instant::now());
            }
            let pos = [outer.min.x.round(), outer.min.y.round()];
            if !maximized && (self.window.pos != Some(pos) || self.window.size != Some(size)) {
                self.window.pos = Some(pos);
                self.window.size = Some(size);
                self.window_changed = Some(std::time::Instant::now());
            }
        }
        if let Some(t) = self.window_changed {
            if t.elapsed().as_millis() > 800 {
                self.save_window_state();
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(900));
            }
        }
    }

    /// Re-reads the library when the folder changed (checked every 1.5 s while shown).
    fn watch_folder(&mut self, ctx: &egui::Context) {
        let due = self
            .dir_seen
            .is_none_or(|(t, _)| t.elapsed() > std::time::Duration::from_millis(1500));
        if due {
            // the storage folder and its image and video subfolders
            let stamp = workspace::library_dirs(&self.dir)
                .map(|d| std::fs::metadata(d).and_then(|m| m.modified()).ok());
            let changed = self.dir_seen.is_some_and(|(_, old)| old != stamp);
            self.dir_seen = Some((std::time::Instant::now(), stamp));
            if changed {
                self.refresh();
            }
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(1600));
    }

    fn set_docked(&mut self, ctx: &egui::Context, docked: bool) {
        self.window.docked = docked;
        if docked {
            let (p, fit) = popup_place(self.window.size);
            self.window.size = Some(fit);
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(fit[0], fit[1])));
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(Pos2::new(p[0], p[1])));
        }
        self.save_window_state();
    }

    fn ui(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        // files dragged out of the library and dropped back on it are not imported again
        let dropped: Vec<PathBuf> = dropped
            .into_iter()
            .filter(|p| {
                !workspace::library_dirs(&self.dir)
                    .iter()
                    .any(|d| p.parent() == Some(d.as_path()))
            })
            .collect();
        if !dropped.is_empty() {
            actions.push(UiAction::Import(dropped));
        }
        let dialog_open = self.settings.open
            || self.about.open
            || self.rename.is_some()
            || self.doc_title.is_some()
            || self.large.is_some()
            || self.qr.is_some()
            || ctx.memory(|m| m.any_popup_open());
        // A text field that had the focus last frame counts too: Escape removes the
        // focus before this check, and then closed the whole window.
        let focused_now = ctx.memory(|m| m.focused().is_some());
        let typing = focused_now || self.was_typing;
        if self.was_typing && !focused_now && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.filter.clear();
        }
        self.was_typing = focused_now;
        let width = ctx.screen_rect().width();
        let compact = width < 860.0;

        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F12)) {
            actions.push(UiAction::SetDesign(self.design.next()));
        }
        self.sidebar(ctx, actions, compact);
        self.gallery(ctx, actions, compact);
        self.selection_bar(ctx, actions);
        self.drop_hint(ctx);
        self.dialogs(ctx, actions);
        if let Some(saved) = self.settings.show(ctx, &self.config_path) {
            actions.push(UiAction::SaveSettings(saved));
        }
        self.about.show(ctx, &self.config_path, &self.dir);
        self.toasts.show(ctx);

        // keyboard (REQ-12, REQ-13)
        if !dialog_open && !typing {
            let (del, f2, copy, paste, all, enter, esc) = ctx.input(|i| {
                (
                    i.key_pressed(egui::Key::Delete),
                    i.key_pressed(egui::Key::F2),
                    i.modifiers.command && i.key_pressed(egui::Key::C),
                    i.modifiers.command && i.key_pressed(egui::Key::V)
                        || i.events.iter().any(|e| matches!(e, egui::Event::Paste(_))),
                    i.modifiers.command && i.key_pressed(egui::Key::A),
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::Escape),
                )
            });
            if del && !self.selected.is_empty() {
                actions.push(UiAction::Delete(self.selected.clone()));
            }
            if f2 && self.selected.len() == 1 {
                self.start_rename();
            }
            if copy && self.selected.len() == 1 {
                actions.push(UiAction::Copy(self.selected[0].clone()));
            }
            if paste {
                actions.push(UiAction::Paste);
            }
            if all {
                self.selected = self.visible_entries().into_iter().map(|e| e.path).collect();
            }
            if enter && !self.selected.is_empty() {
                actions.push(UiAction::Edit(self.selected.clone()));
            }
            if esc {
                if self.selected.is_empty() {
                    actions.push(UiAction::Hide);
                } else {
                    self.selected.clear();
                }
            }
            // browse the library with the arrow keys, Space opens the preview
            let (l, r, u, d, space) = ctx.input(|i| {
                (
                    i.key_pressed(egui::Key::ArrowLeft),
                    i.key_pressed(egui::Key::ArrowRight),
                    i.key_pressed(egui::Key::ArrowUp),
                    i.key_pressed(egui::Key::ArrowDown),
                    i.key_pressed(egui::Key::Space),
                )
            });
            let step: i64 = if l {
                -1
            } else if r {
                1
            } else if u {
                -(self.grid_cols.max(1) as i64)
            } else if d {
                self.grid_cols.max(1) as i64
            } else {
                0
            };
            if step != 0 {
                let list: Vec<PathBuf> =
                    self.visible_entries().into_iter().map(|x| x.path).collect();
                if !list.is_empty() {
                    let cur = self
                        .selected
                        .last()
                        .and_then(|p| list.iter().position(|x| x == p));
                    let next = match cur {
                        Some(c) => (c as i64 + step).clamp(0, list.len() as i64 - 1) as usize,
                        None => 0,
                    };
                    self.selected = vec![list[next].clone()];
                    self.scroll_to = Some(list[next].clone());
                }
            }
            if space && self.selected.len() == 1 {
                self.large = Some((self.selected[0].clone(), None));
            }
        }
    }

    /// The image before (-1) or after (+1) `path` in the library as shown, wrapping
    /// around at the ends.
    pub fn neighbour(&self, path: &std::path::Path, dir: i32) -> Option<PathBuf> {
        let list = self.visible_entries();
        if list.len() < 2 {
            return None;
        }
        let n = list.len() as i32;
        let i = list.iter().position(|e| e.path == path).unwrap_or(0) as i32;
        let j = (i + dir).rem_euclid(n) as usize;
        Some(list[j].path.clone())
    }

    fn visible_entries(&self) -> Vec<Entry> {
        let today = chrono::Local::now().date_naive();
        workspace::filter_in(
            &self.entries,
            &self.filter,
            self.window.kind,
            self.window.period,
            today,
        )
        .into_iter()
        .cloned()
        .collect()
    }

    fn sidebar(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>, compact: bool) {
        let w = if compact { 76.0 } else { 268.0 };
        egui::SidePanel::left("sidebar")
            .exact_width(w)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(theme::panel())
                    // on the right 10 of the 14 points are the place of the scroll bar
                    .inner_margin(egui::Margin {
                        left: 14,
                        right: 4,
                        top: 18,
                        bottom: 0,
                    }),
            )
            .show(ctx, |ui| {
                let content = w - 28.0;
                // brand
                ui.allocate_ui(Vec2::new(content, 36.0), |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                    theme::gradient_rect(ui.painter(), r, 10.0, theme::accent_fill(), theme::accent_fill_2());
                    icons::paint_at(ui.painter(), r.center(), 22.0, Icon::Region, theme::on_accent());
                    if !compact {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (icon, tip) = if self.window.docked {
                                (
                                    Icon::Undock,
                                    "Undock: the window can then be moved; its position is remembered",
                                )
                            } else {
                                (Icon::Dock, "Dock in the corner above the taskbar")
                            };
                            if widgets::icon_button(ui, icon, tip, true, false).clicked() {
                                let d = !self.window.docked;
                                self.set_docked(ctx, d);
                            }
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.vertical(|ui| {
                            ui.add_space(-2.0);
                            ui.label(egui::RichText::new("ScreenCraft").font(theme::strong(18.0)));
                            ui.add_space(-6.0);
                            ui.label(
                                egui::RichText::new("Capture · Annotate · Share")
                                    .font(theme::font(11.5))
                                    .color(theme::muted()),
                            );
                        });
                            });
                        });
                    }
                });
                });
                // everything below the brand scrolls when the window is low
                ui.add_space(14.0);
                let room = ui.available_height();
                widgets::always_show_scroll_bar(ui);
                egui::ScrollArea::vertical()
                    .id_salt("sidebar-scroll")
                    .auto_shrink(false)
                    .show(ui, |ui| {
                ui.set_width(content);
                ui.add_space(8.0);
                if !compact {
                    section(ui, "CAPTURE");
                }
                let [region, full, last, _] = &self.shortcuts;
                let tiles = [
                    (
                        Icon::Region,
                        "Capture region",
                        region.as_str(),
                        true,
                        UiAction::Capture(Action::Region),
                    ),
                    (
                        Icon::Fullscreen,
                        "Full screen",
                        full.as_str(),
                        false,
                        UiAction::Capture(Action::Fullscreen),
                    ),
                    (
                        Icon::Repeat,
                        "Last region",
                        last.as_str(),
                        false,
                        UiAction::Capture(Action::LastRegion),
                    ),
                ];
                for (icon, title, key, primary, action) in tiles {
                    let tip = match title {
                        "Capture region" => "Drag a frame around the area to capture. M = magnifier, C = colour picker, Esc = cancel.",
                        "Full screen" => "Captures all screens at once, immediately. The image appears in the library and on the clipboard.",
                        _ => "Captures the same area as the last region capture again, immediately. Without a previous region, the frame selection starts.",
                    };
                    if widgets::capture_tile(ui, icon, title, key, primary, compact)
                        .on_hover_text(tip)
                        .clicked()
                    {
                        actions.push(action);
                    }
                    ui.add_space(4.0);
                }
                if widgets::capture_tile(
                    ui,
                    Icon::Video,
                    "Record video",
                    &self.video_shortcut,
                    false,
                    compact,
                )
                .on_hover_text("Select a region, then record it as MP4 with sound. Stop with the Stop button, the tray icon or the shortcut.")
                .clicked()
                {
                    actions.push(UiAction::Capture(Action::VideoRegion));
                }
                ui.add_space(4.0);
                let delay = format!("{} s", self.delay_seconds);
                if widgets::capture_tile(ui, Icon::Timer, "Delayed capture", &delay, false, compact)
                    .clicked()
                {
                    actions.push(UiAction::Delayed);
                }
                if !compact {
                    ui.add_space(8.0);
                    let mut on = self.auto_open;
                    if widgets::switch(ui, &mut on, "Open after capture")
                        .on_hover_text("Shows this window with the new capture after every screenshot")
                        .changed()
                    {
                        self.auto_open = on;
                        actions.push(UiAction::SetAutoOpen(on));
                    }
                }
                ui.add_space(18.0);
                if !compact {
                    section(ui, "LIBRARY");
                }
                let row = |ui: &mut egui::Ui, icon: Icon, text: &str, tip: &str| {
                    if compact {
                        widgets::icon_button(ui, icon, tip, true, false)
                    } else {
                        widgets::button(ui, Some(icon), text, Kind::Ghost, true).on_hover_text(tip)
                    }
                };
                if row(
                    ui,
                    Icon::Paste,
                    "Paste image",
                    "Paste an image from the clipboard (Ctrl+V)",
                )
                .clicked()
                {
                    actions.push(UiAction::Paste);
                }
                if row(
                    ui,
                    Icon::Folder,
                    "Open folder",
                    &self.dir.display().to_string(),
                )
                .clicked()
                {
                    actions.push(UiAction::OpenFolder);
                }
                if let Some(d) = crate::design::button(ui, &self.design, compact) {
                    actions.push(UiAction::SetDesign(d));
                }
                if row(
                    ui,
                    Icon::Gear,
                    "Settings",
                    "Shortcuts, folders, capture options, export and import",
                )
                .clicked()
                {
                    actions.push(UiAction::OpenSettings);
                }
                let update = self.about.updater.has_update();
                let about = row(
                    ui,
                    Icon::Spark,
                    "About",
                    if update {
                        "A new version is available: open About to install it"
                    } else {
                        "Version, licence, updates and project page"
                    },
                );
                if update {
                    // red badge with "1", like an app icon with news
                    let r = about.rect;
                    let c = if compact {
                        Pos2::new(r.right() - 6.0, r.top() + 6.0)
                    } else {
                        // the ghost button is only as wide as its text: just after it
                        Pos2::new(r.right() + 4.0, r.center().y)
                    };
                    ui.painter().circle_filled(c, 8.0, Color32::from_rgb(232, 44, 48));
                    ui.painter().text(
                        c,
                        Align2::CENTER_CENTER,
                        "1",
                        theme::strong(11.0),
                        Color32::WHITE,
                    );
                }
                if about.clicked() {
                    actions.push(UiAction::OpenAbout);
                }

                // the footer stays at the bottom while there is room, else it follows
                // the entries
                let footer_id = ui.id().with("footer-height");
                let footer: f32 = ui.data(|d| d.get_temp(footer_id)).unwrap_or(0.0);
                let gap = (room - ui.min_rect().height() - footer - 8.0).max(14.0);
                ui.add_space(gap);
                let shown = ui.scope(|ui| {
                    if compact {
                        if !self.notices.is_empty() {
                            let tip = self.notices.join("\n");
                            widgets::icon_button(ui, Icon::Spark, &tip, true, false);
                        }
                    } else {
                        for n in &self.notices {
                            notice(ui, n);
                        }
                        let faint = |text: String| {
                            egui::RichText::new(text)
                                .font(theme::font(12.0))
                                .color(theme::faint())
                        };
                        if !self.shortcuts[3].is_empty() {
                            ui.label(faint(format!("Show this window: {}", self.shortcuts[3])));
                        }
                        let n = self.entries.len();
                        let size: u64 = self.entries.iter().map(|e| e.size).sum();
                        ui.label(faint(format!("{n} captures · {}", human_size(size))));
                    }
                    ui.add_space(10.0);
                });
                let now = shown.response.rect.height();
                if (now - footer).abs() > 0.5 {
                    ui.data_mut(|d| d.insert_temp(footer_id, now));
                    ui.ctx().request_repaint();
                }
                    });
            });
    }

    fn gallery(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>, compact: bool) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(theme::bg())
                    .inner_margin(egui::Margin {
                        left: 26,
                        right: 26,
                        top: 20,
                        bottom: 0,
                    }),
            )
            .show(ctx, |ui| {
                // header row
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Library").font(theme::strong(24.0)));
                    let n = self.entries.len();
                    let (r, _) = ui.allocate_exact_size(
                        Vec2::new(14.0 + 8.0 * n.to_string().len() as f32, 22.0),
                        Sense::hover(),
                    );
                    ui.painter().rect_filled(r, 11.0, theme::surface_hi());
                    ui.painter().text(
                        r.center(),
                        Align2::CENTER_CENTER,
                        n.to_string(),
                        theme::font(12.0),
                        theme::muted(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::icon_button(
                            ui,
                            Icon::ZoomIn,
                            "Larger cards",
                            self.card_width < 420.0,
                            false,
                        )
                        .clicked()
                        {
                            self.card_width = (self.card_width + 50.0).min(420.0);
                        }
                        if widgets::icon_button(
                            ui,
                            Icon::ZoomOut,
                            "Smaller cards",
                            self.card_width > 160.0,
                            false,
                        )
                        .clicked()
                        {
                            self.card_width = (self.card_width - 50.0).max(160.0);
                        }
                        let sw = if compact { 180.0 } else { 300.0 };
                        widgets::search_field(ui, &mut self.filter, sw);
                    });
                });
                ui.add_space(10.0);
                self.period_chips(ui);
                ui.add_space(12.0);

                let list = self.visible_entries();
                if list.is_empty() {
                    self.empty_state(ui, actions);
                    return;
                }
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        let avail = ui.available_width() - 4.0;
                        let gap = 16.0;
                        let cols = ((avail + gap) / (self.card_width + gap)).floor().max(1.0);
                        self.grid_cols = cols as usize;
                        let cw = ((avail - gap * (cols - 1.0)) / cols).floor();
                        let ch = cw * 0.62 + 58.0;
                        let mut last_group = String::new();
                        let mut col = 0.0;
                        let mut row_rect: Option<Rect> = None;
                        for e in &list {
                            let g = day_label(e.taken);
                            if g != last_group {
                                if row_rect.is_some() {
                                    ui.add_space(ch + 10.0);
                                }
                                ui.add_space(if last_group.is_empty() { 2.0 } else { 18.0 });
                                ui.label(
                                    egui::RichText::new(&g)
                                        .font(theme::strong(13.0))
                                        .color(theme::muted()),
                                );
                                ui.add_space(6.0);
                                last_group = g;
                                col = 0.0;
                                row_rect = None;
                            }
                            if col == 0.0 {
                                if row_rect.is_some() {
                                    ui.add_space(ch + gap);
                                }
                                let top = ui.cursor().top();
                                row_rect = Some(Rect::from_min_size(
                                    Pos2::new(ui.cursor().left(), top),
                                    Vec2::new(avail, ch),
                                ));
                            }
                            let Some(rr) = row_rect else { continue };
                            let rect = Rect::from_min_size(
                                Pos2::new(rr.left() + col * (cw + gap), rr.top()),
                                Vec2::new(cw, ch),
                            );
                            self.card(ui, rect, e, actions);
                            col += 1.0;
                            if col >= cols {
                                col = 0.0;
                            }
                        }
                        if row_rect.is_some() {
                            ui.add_space(ch + 120.0);
                        }
                    });
            });
    }

    fn card(&mut self, ui: &mut egui::Ui, rect: Rect, e: &Entry, actions: &mut Vec<UiAction>) {
        let id = ui.id().with(("karte", &e.path));
        let resp = ui.interact(rect, id, Sense::click_and_drag());
        if resp.drag_started() {
            // drag the whole selection when the card belongs to it, else this card
            let paths = if self.selected.contains(&e.path) {
                self.selected.clone()
            } else {
                vec![e.path.clone()]
            };
            actions.push(UiAction::DragOut(paths));
        }
        if self.scroll_to.as_ref() == Some(&e.path) {
            ui.scroll_to_rect(rect, None);
            self.scroll_to = None;
        }
        if !ui.is_rect_visible(rect) {
            return;
        }
        // pointer over the card, also over its quick buttons (those take the hover
        // from the card; using resp.hovered() made the card drop and the bar vanish)
        let over = ui.rect_contains_pointer(rect) && ui.ctx().dragged_id().is_none();
        let hover = crate::motion::soft(ui.ctx().animate_bool_with_time(id.with("h"), over, 0.12));
        let selected = self.selected.contains(&e.path);
        let sel_t = crate::motion::soft(ui.ctx().animate_bool_with_time(
            id.with("s"),
            selected,
            0.12,
        ));
        let r = rect.translate(Vec2::new(0.0, -3.0 * hover));
        let painter = ui.painter_at(rect.expand(30.0));

        theme::shadow(&painter, r, theme::R_LG, 0.15 + 0.55 * hover);
        painter.rect_filled(
            r,
            theme::R_LG,
            theme::lerp_color(theme::surface(), theme::surface_hi(), hover * 0.6),
        );
        // image area
        let img_area = Rect::from_min_max(
            r.min + Vec2::splat(8.0),
            Pos2::new(r.right() - 8.0, r.top() + 8.0 + (r.width() - 16.0) * 0.62),
        );
        painter.rect_filled(img_area, theme::R_MD, theme::bg());
        let dims = match self.thumbs.get(&e.path) {
            Some(t) => {
                let ts = t.tex.size_vec2();
                let s = (img_area.width() / ts.x).min(img_area.height() / ts.y);
                let ir = Rect::from_center_size(img_area.center(), ts * s * (1.0 + 0.03 * hover));
                let clip = painter.with_clip_rect(img_area);
                clip.image(
                    t.tex.id(),
                    ir,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
                Some(t.dims)
            }
            None => {
                // placeholder with a soft shimmer
                let tt = ui.input(|i| i.time) as f32;
                let a = 0.5 + 0.5 * (tt * 3.0).sin();
                painter.rect_filled(
                    img_area.shrink(1.0),
                    theme::R_MD,
                    theme::surface_hi().gamma_multiply(0.4 + 0.3 * a),
                );
                icons::paint_at(
                    &painter,
                    img_area.center(),
                    28.0,
                    Icon::Images,
                    theme::faint(),
                );
                self.request(e, false);
                ui.ctx().request_repaint();
                None
            }
        };
        // text
        let ty = img_area.bottom() + 10.0;
        let name = e.name.clone();
        let max_w = r.width() - 20.0;
        let galley = painter.layout_no_wrap(name, theme::strong(13.0), theme::text());
        let shown = if galley.size().x > max_w {
            elide(&e.name, max_w, &painter)
        } else {
            e.name.clone()
        };
        painter.text(
            Pos2::new(r.left() + 10.0, ty),
            Align2::LEFT_TOP,
            shown,
            theme::strong(13.0),
            theme::text(),
        );
        let mut meta = relative_time(e.taken);
        let mut on_play = false;
        if e.is_video() {
            meta = format!("Video   ·   {meta}");
            // play button over the frame: a click plays the video
            let c = img_area.center();
            on_play = resp.hover_pos().is_some_and(|p| p.distance(c) <= 24.0);
            if on_play {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            painter.circle_filled(
                c,
                if on_play { 24.0 } else { 22.0 },
                if on_play {
                    theme::accent()
                } else {
                    Color32::from_black_alpha(150)
                },
            );
            painter.add(egui::Shape::convex_polygon(
                vec![
                    c + Vec2::new(-7.0, -11.0),
                    c + Vec2::new(12.0, 0.0),
                    c + Vec2::new(-7.0, 11.0),
                ],
                Color32::WHITE,
                Stroke::NONE,
            ));
        } else if let Some((w, h)) = dims {
            meta = format!("{w} × {h}   ·   {meta}");
        }
        painter.text(
            Pos2::new(r.left() + 10.0, ty + 19.0),
            Align2::LEFT_TOP,
            meta,
            theme::font(12.0),
            theme::muted(),
        );

        // selection frame with gradient and check mark
        if sel_t > 0.0 {
            let ring = r.expand(1.5);
            painter.rect_stroke(
                ring,
                theme::R_LG + 1,
                Stroke::new(
                    2.5_f32,
                    theme::lerp_color(theme::accent(), theme::accent_2(), 0.5)
                        .gamma_multiply(sel_t),
                ),
                StrokeKind::Outside,
            );
            let c = Pos2::new(r.left() + 20.0, r.top() + 20.0);
            painter.circle_filled(c, 11.0 * sel_t, theme::accent_fill());
            icons::paint_at(&painter, c, 14.0 * sel_t, Icon::Check, theme::on_accent());
        }

        // quick actions on hover
        let mut quick_hit = false;
        if hover > 0.05 {
            let items = [
                (Icon::Edit, "Edit"),
                (Icon::Copy, "Copy"),
                (Icon::SaveAs, "Save as …"),
                (Icon::Explorer, "Show in Explorer"),
                (Icon::Trash, "Delete"),
            ];
            let size = 30.0;
            let total = items.len() as f32 * size + 8.0;
            let bar = Rect::from_min_size(
                Pos2::new(img_area.right() - total - 6.0, img_area.top() + 6.0),
                Vec2::new(total, size + 8.0),
            );
            painter.rect_filled(
                bar,
                theme::R_MD,
                Color32::from_rgba_unmultiplied(10, 12, 18, (210.0 * hover) as u8),
            );
            for (i, (icon, tip)) in items.iter().enumerate() {
                let br = Rect::from_min_size(
                    Pos2::new(bar.left() + 4.0 + i as f32 * size, bar.top() + 4.0),
                    Vec2::splat(size),
                );
                let bresp = ui
                    .interact(br, id.with(*tip), Sense::click())
                    .on_hover_text(*tip);
                let hc = if bresp.hovered() {
                    theme::accent_2()
                } else {
                    Color32::WHITE
                };
                if bresp.hovered() {
                    painter.rect_filled(br.shrink(2.0), theme::R_SM, Color32::from_white_alpha(20));
                }
                icons::paint_at(&painter, br.center(), 17.0, *icon, hc.gamma_multiply(hover));
                if bresp.clicked() {
                    quick_hit = true;
                    match *icon {
                        Icon::Edit => actions.push(UiAction::Edit(vec![e.path.clone()])),
                        Icon::Copy => actions.push(UiAction::Copy(e.path.clone())),
                        Icon::SaveAs => actions.push(UiAction::SaveAs(e.path.clone())),
                        Icon::Explorer => actions.push(UiAction::ShowInExplorer(e.path.clone())),
                        _ => actions.push(UiAction::Delete(vec![e.path.clone()])),
                    }
                }
            }
        }

        if on_play && resp.clicked() && !quick_hit {
            quick_hit = true;
            self.selected = vec![e.path.clone()];
            actions.push(UiAction::Play(e.path.clone()));
        }
        if resp.clicked() && !quick_hit {
            let (ctrl, shift) = ui.input(|i| (i.modifiers.command, i.modifiers.shift));
            if ctrl {
                if let Some(pos) = self.selected.iter().position(|p| *p == e.path) {
                    self.selected.remove(pos);
                } else {
                    self.selected.push(e.path.clone());
                }
            } else if shift && !self.selected.is_empty() {
                let list: Vec<PathBuf> =
                    self.visible_entries().into_iter().map(|x| x.path).collect();
                let a = list.iter().position(|p| Some(p) == self.selected.last());
                let b = list.iter().position(|p| *p == e.path);
                if let (Some(a), Some(b)) = (a, b) {
                    for p in &list[a.min(b)..=a.max(b)] {
                        if !self.selected.contains(p) {
                            self.selected.push(p.clone());
                        }
                    }
                }
            } else {
                self.selected = vec![e.path.clone()];
            }
        }
        if resp.double_clicked() && !quick_hit {
            // a video plays, an image opens in the editor
            actions.push(if e.is_video() {
                UiAction::Play(e.path.clone())
            } else {
                UiAction::Edit(vec![e.path.clone()])
            });
        }
        resp.context_menu(|ui| {
            if !self.selected.contains(&e.path) {
                self.selected = vec![e.path.clone()];
            }
            let item = |ui: &mut egui::Ui, icon: Icon, text: &str| {
                widgets::button(ui, Some(icon), text, Kind::Ghost, true).clicked()
            };
            if item(ui, Icon::Edit, "Edit") {
                actions.push(UiAction::Edit(self.selected.clone()));
                ui.close_menu();
            }
            if item(ui, Icon::Copy, "Copy") {
                actions.push(UiAction::Copy(e.path.clone()));
                ui.close_menu();
            }
            if item(ui, Icon::SaveAs, "Save as …") {
                actions.push(UiAction::SaveAs(e.path.clone()));
                ui.close_menu();
            }
            if item(ui, Icon::Rename, "Rename") {
                self.selected = vec![e.path.clone()];
                self.start_rename();
                ui.close_menu();
            }
            if item(ui, Icon::Eye, "Preview") {
                self.large = Some((e.path.clone(), None));
                ui.close_menu();
            }
            if item(ui, Icon::External, "Open with …") {
                actions.push(UiAction::OpenWith(e.path.clone()));
                ui.close_menu();
            }
            if item(ui, Icon::Explorer, "Show in Explorer") {
                actions.push(UiAction::ShowInExplorer(e.path.clone()));
                ui.close_menu();
            }
            if item(ui, Icon::Qr, "Read QR code") {
                actions.push(UiAction::Qr(e.path.clone()));
                ui.close_menu();
            }
            ui.separator();
            if widgets::button(ui, Some(Icon::Trash), "Delete", Kind::Danger, true).clicked() {
                actions.push(UiAction::Delete(self.selected.clone()));
                ui.close_menu();
            }
        });
    }

    /// Filter chips: images or videos and the time span
    /// (All, Today, Yesterday, This week, This month, Older), each with its number
    /// of files (with the search text applied).
    fn period_chips(&mut self, ui: &mut egui::Ui) {
        type Chip = (
            &'static str,
            &'static [Icon],
            bool,
            usize,
            Option<workspace::Kind>,
            Option<workspace::Period>,
        );
        let today = chrono::Local::now().date_naive();
        let named = workspace::filter(&self.entries, &self.filter);
        let kind_now = self.window.kind;
        let days: Vec<chrono::NaiveDate> = named
            .iter()
            .filter(|e| kind_now.contains(&e.path))
            .map(|e| workspace::local_day(e.taken))
            .collect();
        let mut chips: Vec<Chip> = Vec::new();
        for k in workspace::Kind::ALL {
            let n = named.iter().filter(|e| k.contains(&e.path)).count();
            let icons: &'static [Icon] = match k {
                workspace::Kind::All => &[Icon::Images, Icon::Video],
                workspace::Kind::Images => &[Icon::Images],
                workspace::Kind::Videos => &[Icon::Video],
            };
            chips.push((k.label(), icons, kind_now == k, n, Some(k), None));
        }
        for p in workspace::Period::ALL {
            let n = days.iter().filter(|d| p.contains(**d, today)).count();
            chips.push((p.label(), &[], self.window.period == p, n, None, Some(p)));
        }
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            for (label, icons, on, n, kind, period) in chips {
                if period == Some(workspace::Period::All) {
                    // gap between the kind and the time chips
                    ui.add_space(14.0);
                }
                let text = format!("{label}  {n}");
                let galley =
                    ui.painter()
                        .layout_no_wrap(text, theme::font(13.0), Color32::PLACEHOLDER);
                let icon_w = icons.len() as f32 * 18.0;
                let size = Vec2::new(galley.size().x + 22.0 + icon_w, 26.0);
                let (r, resp) = ui.allocate_exact_size(size, Sense::click());
                let (bg, fg) = if on {
                    (theme::accent_fill(), theme::on_accent())
                } else if resp.hovered() {
                    (theme::surface_hi(), theme::text())
                } else if n == 0 {
                    (theme::surface(), theme::muted())
                } else {
                    (theme::surface(), theme::text())
                };
                ui.painter().rect_filled(r, 13.0, bg);
                if !on {
                    ui.painter().rect_stroke(
                        r,
                        13.0,
                        Stroke::new(1.0_f32, theme::border()),
                        StrokeKind::Inside,
                    );
                }
                for (i, icon) in icons.iter().enumerate() {
                    // whole pixels, so the thin lines stay sharp
                    let c = Pos2::new(r.left() + 18.0 + i as f32 * 18.0, r.center().y).round();
                    icons::paint_at(ui.painter(), c, 16.0, *icon, fg);
                }
                // start on a whole pixel: a centred galley lands between pixels
                // and the text looks slightly blurred
                let at = egui::emath::GuiRounding::round_to_pixels(
                    Pos2::new(
                        r.center().x + icon_w / 2.0 - galley.size().x / 2.0,
                        r.center().y - galley.size().y / 2.0,
                    ),
                    ui.pixels_per_point(),
                );
                ui.painter().galley(at, galley, fg);
                if resp.clicked() && !on {
                    if let Some(k) = kind {
                        self.window.kind = k;
                    }
                    if let Some(p) = period {
                        self.window.period = p;
                    }
                    changed = true;
                }
            }
        });
        if changed {
            self.save_window_state();
        }
    }

    fn empty_state(&mut self, ui: &mut egui::Ui, actions: &mut Vec<UiAction>) {
        let searching = !self.entries.is_empty();
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.18).max(20.0));
            let (r, _) = ui.allocate_exact_size(Vec2::splat(120.0), Sense::hover());
            let t = ui.input(|i| i.time) as f32;
            let pulse = 1.0 + 0.04 * (t * 1.6).sin();
            let p = ui.painter();
            p.circle_filled(r.center(), 60.0 * pulse, theme::accent().gamma_multiply(0.12));
            p.circle_filled(r.center(), 44.0, theme::accent().gamma_multiply(0.22));
            let inner = Rect::from_center_size(r.center(), Vec2::splat(64.0));
            theme::gradient_rect(p, inner, 18.0, theme::accent_fill(), theme::accent_fill_2());
            icons::paint_at(p, inner.center(), 34.0, if searching { Icon::Search } else { Icon::Region }, theme::on_accent());
            ui.ctx().request_repaint();
            ui.add_space(22.0);
            let (title, text) = if searching {
                (
                    "Nothing matches",
                    if self.window.period == workspace::Period::All
                        && self.window.kind == workspace::Kind::All
                    {
                        "Try another search term."
                    } else {
                        "Try another search term or filter, for example All."
                    },
                )
            } else {
                ("Capture your first screenshot", "Grab a region, a window or the whole screen. It lands here, ready to annotate and share.")
            };
            ui.label(egui::RichText::new(title).font(theme::strong(22.0)));
            ui.add_space(4.0);
            ui.label(egui::RichText::new(text).font(theme::font(14.0)).color(theme::muted()));
            ui.add_space(20.0);
            if !searching {
                if widgets::button(ui, Some(Icon::Region), "Capture region", Kind::Primary, true)
                    .on_hover_text("Choose a part of the screen with the mouse")
                    .clicked()
                {
                    actions.push(UiAction::Capture(Action::Region));
                }
                ui.add_space(10.0);
                let key = &self.shortcuts[0];
                if !key.is_empty() {
                    ui.label(egui::RichText::new(format!("or press {key} anywhere")).font(theme::font(12.5)).color(theme::faint()));
                }
            }
        });
    }

    /// Floating selection bar at the bottom center.
    fn selection_bar(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        let shown = ctx.animate_bool_with_time(
            egui::Id::new("selection-bar"),
            !self.selected.is_empty(),
            0.16,
        );
        if shown <= 0.0 {
            return;
        }
        let sel = self.selected.clone();
        let (one, many) = (sel.len() == 1, sel.len() >= 2);
        let screen = ctx.screen_rect();
        let side = if screen.width() < 860.0 { 76.0 } else { 268.0 };
        let center_x = side + (screen.width() - side) / 2.0;
        // little room: Edit without text, and only the actions that apply
        let tight = screen.width() - side < 660.0;
        let y = screen.bottom() - 22.0 + (1.0 - shown) * 40.0;
        egui::Area::new(egui::Id::new("selection-bar-area"))
            .order(egui::Order::Foreground)
            .pivot(Align2::CENTER_BOTTOM)
            .fixed_pos(Pos2::new(center_x, y))
            .show(ctx, |ui| {
                ui.set_opacity(shown);
                egui::Frame::NONE
                    .fill(theme::surface())
                    .stroke(Stroke::new(1.0_f32, theme::border()))
                    .corner_radius(18)
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 12],
                        blur: 36,
                        spread: 0,
                        color: Color32::from_black_alpha(150),
                    })
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if tight {
                                ui.spacing_mut().item_spacing.x = 2.0;
                            }
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new(format!("{} selected", sel.len()))
                                    .font(theme::strong(13.0)),
                            );
                            ui.add_space(6.0);
                            let tip = "Opens the selection in the editor (double click)";
                            let edit = if tight {
                                widgets::icon_button(ui, Icon::Edit, tip, true, true)
                            } else {
                                widgets::button(ui, Some(Icon::Edit), "Edit", Kind::Primary, true)
                                    .on_hover_text(tip)
                            };
                            if edit.clicked() {
                                actions.push(UiAction::Edit(sel.clone()));
                            }
                            let ib = |ui: &mut egui::Ui, icon, tip: &str, en| {
                                (en || !tight)
                                    && widgets::icon_button(ui, icon, tip, en, false).clicked()
                            };
                            if ib(ui, Icon::Copy, "Copy (Ctrl+C)", one) {
                                actions.push(UiAction::Copy(sel[0].clone()));
                            }
                            if ib(ui, Icon::SaveAs, "Save as …", one) {
                                actions.push(UiAction::SaveAs(sel[0].clone()));
                            }
                            if ib(ui, Icon::Rename, "Rename (F2)", one) {
                                self.start_rename();
                            }
                            if ib(ui, Icon::Eye, "Preview", one) {
                                self.large = Some((sel[0].clone(), None));
                            }
                            if ib(ui, Icon::External, "Open with …", one) {
                                actions.push(UiAction::OpenWith(sel[0].clone()));
                            }
                            if ib(ui, Icon::Qr, "Read QR code", one) {
                                actions.push(UiAction::Qr(sel[0].clone()));
                            }
                            divider(ui);
                            if ib(ui, Icon::StackV, "Stack vertically", many) {
                                actions.push(UiAction::Stitch(sel.clone(), true));
                            }
                            if ib(ui, Icon::StackH, "Side by side", many) {
                                actions.push(UiAction::Stitch(sel.clone(), false));
                            }
                            if ib(ui, Icon::Document, "Create HTML document", true) {
                                self.doc_title = Some("Guide".into());
                            }
                            divider(ui);
                            if ib(ui, Icon::Trash, "Delete (Del)", true) {
                                actions.push(UiAction::Delete(sel.clone()));
                            }
                            if ib(ui, Icon::Close, "Clear selection (Esc)", true) {
                                self.selected.clear();
                            }
                        });
                    });
            });
    }

    fn drop_hint(&self, ctx: &egui::Context) {
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let a = ctx.animate_bool_with_time(egui::Id::new("drop"), hovering, 0.12);
        if a <= 0.0 {
            return;
        }
        let p = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("drop-layer"),
        ));
        let r = ctx.screen_rect().shrink(14.0);
        p.rect_filled(
            r,
            theme::R_LG,
            Color32::from_rgba_unmultiplied(13, 15, 20, (220.0 * a) as u8),
        );
        let dash = Stroke::new(2.0_f32, theme::accent_2().gamma_multiply(a));
        p.add(egui::Shape::dashed_line(
            &[
                r.left_top(),
                r.right_top(),
                r.right_bottom(),
                r.left_bottom(),
                r.left_top(),
            ],
            dash,
            10.0,
            8.0,
        ));
        icons::paint_at(
            &p,
            r.center() - Vec2::new(0.0, 26.0),
            44.0,
            Icon::Images,
            theme::accent_2().gamma_multiply(a),
        );
        p.text(
            r.center() + Vec2::new(0.0, 22.0),
            Align2::CENTER_CENTER,
            "Drop images to add them to your library",
            theme::strong(16.0),
            theme::text().gamma_multiply(a),
        );
    }

    fn start_rename(&mut self) {
        if let Some(p) = self.selected.first() {
            let stem = p
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.rename = Some((p.clone(), stem, true));
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        if let Some((path, name, first)) = &mut self.rename {
            let mut done = None;
            modal(ctx, "Rename", |ui| {
                ui.label(
                    egui::RichText::new("Without an extension the format stays the same.")
                        .color(theme::muted()),
                );
                ui.add_space(6.0);
                let r = ui.add(
                    egui::TextEdit::singleline(name)
                        .desired_width(360.0)
                        .font(theme::font(15.0)),
                );
                if *first {
                    r.request_focus();
                    *first = false;
                }
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if widgets::button(ui, Some(Icon::Check), "Rename", Kind::Primary, true)
                        .clicked()
                        || enter
                    {
                        done = Some(true);
                    }
                    if widgets::button(ui, None, "Cancel", Kind::Secondary, true).clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::Escape))
                    {
                        done = Some(false);
                    }
                });
            });
            if let Some(ok) = done {
                if ok {
                    actions.push(UiAction::Rename(path.clone(), name.clone()));
                }
                self.rename = None;
            }
        }

        if let Some(title) = &mut self.doc_title {
            let mut done = None;
            let n = self.selected.len();
            modal(ctx, "Create document", |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "An HTML page with {n} image(s) in selection order."
                    ))
                    .color(theme::muted()),
                );
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(title)
                        .desired_width(360.0)
                        .font(theme::font(15.0))
                        .hint_text("Title"),
                );
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if widgets::button(ui, Some(Icon::Document), "Create", Kind::Primary, true)
                        .clicked()
                    {
                        done = Some(true);
                    }
                    if widgets::button(ui, None, "Cancel", Kind::Secondary, true).clicked() {
                        done = Some(false);
                    }
                });
            });
            if let Some(ok) = done {
                if ok {
                    actions.push(UiAction::Document(self.selected.clone(), title.clone()));
                }
                self.doc_title = None;
            }
        }

        if let Some(found) = self.qr.clone() {
            let mut close = false;
            modal(ctx, "QR code", |ui| {
                for text in &found {
                    egui::Frame::NONE
                        .fill(theme::bg())
                        .corner_radius(theme::R_MD)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.set_max_width(420.0);
                            ui.add(egui::Label::new(egui::RichText::new(text).monospace()).wrap());
                        });
                    if sc_core::qr::is_web_link(text)
                        && widgets::button(
                            ui,
                            Some(Icon::External),
                            "Open in browser",
                            Kind::Secondary,
                            true,
                        )
                        .clicked()
                    {
                        actions.push(UiAction::OpenLink(text.clone()));
                    }
                }
                ui.label(
                    egui::RichText::new("The content is on the clipboard.").color(theme::muted()),
                );
                if widgets::button(ui, None, "Close", Kind::Secondary, true).clicked() {
                    close = true;
                }
            });
            if close {
                self.qr = None;
            }
        }

        if let Some((path, tex)) = &self.large {
            let path = path.clone();
            let tex_id = tex.as_ref().map(|t| (t.id(), t.size_vec2()));
            let screen = ctx.screen_rect();
            let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
            // browsing: arrow keys or buttons on the left and right
            let idx = self.entries.iter().position(|e| e.path == path);
            let count = self.entries.len();
            let prev = idx.filter(|&i| i > 0).map(|i| i - 1);
            let next = idx.filter(|&i| i + 1 < count).map(|i| i + 1);
            let mut go: Option<usize> = None;
            ctx.input(|i| {
                if i.key_pressed(egui::Key::ArrowLeft) {
                    go = prev.or(go);
                }
                if i.key_pressed(egui::Key::ArrowRight) {
                    go = next.or(go);
                }
            });
            egui::Area::new(egui::Id::new("preview"))
                .order(egui::Order::Foreground)
                .fixed_pos(screen.min)
                .show(ctx, |ui| {
                    let (r, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
                    let p = ui.painter();
                    p.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(6, 8, 12, 235));
                    match tex_id {
                        Some((id, size)) => {
                            // room for the browse arrows and the action bar
                            let area = Rect::from_min_max(
                                r.min + Vec2::new(64.0, 44.0),
                                r.max - Vec2::new(64.0, 58.0),
                            );
                            // small captures are shown larger too (up to 2x), large ones fit
                            let s = (area.width() / size.x).min(area.height() / size.y).min(2.0);
                            let ir = Rect::from_center_size(area.center(), size * s);
                            theme::shadow(p, ir, 4, 1.0);
                            p.image(
                                id,
                                ir,
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                Color32::WHITE,
                            );
                        }
                        None => {
                            let t = ui.input(|i| i.time) as f32;
                            p.circle_stroke(
                                r.center(),
                                18.0,
                                Stroke::new(3.0_f32, theme::surface_hi()),
                            );
                            let a = t * 5.0;
                            p.line_segment(
                                [
                                    r.center() + Vec2::angled(a) * 18.0,
                                    r.center() + Vec2::angled(a + 0.9) * 18.0,
                                ],
                                Stroke::new(3.0_f32, theme::accent_2()),
                            );
                            ui.ctx().request_repaint();
                        }
                    }
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    p.text(
                        Pos2::new(r.center().x, r.top() + 16.0),
                        Align2::CENTER_CENTER,
                        name,
                        theme::strong(14.0),
                        theme::text(),
                    );
                    let hint = "← → browse · Esc close";
                    // beside the buttons only when there is room, else under the name
                    let roomy = r.width() >= 940.0;
                    if let Some(i) = idx {
                        let place = format!("{} / {}", i + 1, count);
                        p.text(
                            Pos2::new(r.center().x, r.top() + 33.0),
                            Align2::CENTER_CENTER,
                            if roomy {
                                place
                            } else {
                                format!("{place}  ·  {hint}")
                            },
                            theme::font(12.0),
                            theme::muted(),
                        );
                    }
                    if roomy {
                        p.text(
                            Pos2::new(r.right() - 16.0, r.bottom() - 26.0),
                            Align2::RIGHT_CENTER,
                            hint,
                            theme::font(12.0),
                            theme::faint(),
                        );
                    }
                    let mut on_button = false;
                    // actions for the image shown
                    let bar_items = [
                        (Icon::Edit, "Edit"),
                        (Icon::Copy, "Copy"),
                        (Icon::SaveAs, "Save as …"),
                        (
                            Icon::Explorer,
                            if r.width() < 640.0 {
                                "Explorer"
                            } else {
                                "Show in Explorer"
                            },
                        ),
                    ];
                    let bw = if r.width() < 640.0 { 124.0 } else { 138.0 };
                    let total = bar_items.len() as f32 * (bw + 8.0) - 8.0;
                    let mut x = r.center().x - total / 2.0;
                    for (icon, label) in bar_items {
                        let br = Rect::from_min_size(
                            Pos2::new(x, r.bottom() - 44.0),
                            Vec2::new(bw, 32.0),
                        );
                        x += bw + 8.0;
                        let b = ui
                            .interact(br, egui::Id::new(("preview-action", label)), Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        on_button |= b.hovered();
                        let (fill, ink) = if b.hovered() {
                            (theme::accent_fill(), theme::on_accent())
                        } else {
                            (
                                Color32::from_rgba_unmultiplied(255, 255, 255, 30),
                                Color32::WHITE,
                            )
                        };
                        p.rect_filled(br, theme::R_SM, fill);
                        icons::paint_at(
                            p,
                            Pos2::new(br.left() + 22.0, br.center().y),
                            17.0,
                            icon,
                            ink,
                        );
                        p.text(
                            Pos2::new(br.left() + 40.0, br.center().y),
                            Align2::LEFT_CENTER,
                            label,
                            theme::strong(13.0),
                            ink,
                        );
                        if b.clicked() {
                            match icon {
                                Icon::Edit => {
                                    actions.push(UiAction::Edit(vec![path.clone()]));
                                    close = true;
                                }
                                Icon::Copy => actions.push(UiAction::Copy(path.clone())),
                                Icon::SaveAs => actions.push(UiAction::SaveAs(path.clone())),
                                _ => actions.push(UiAction::ShowInExplorer(path.clone())),
                            }
                        }
                    }
                    for (left, target) in [(true, prev), (false, next)] {
                        let c = Pos2::new(
                            if left {
                                r.left() + 32.0
                            } else {
                                r.right() - 32.0
                            },
                            r.center().y,
                        );
                        let br = Rect::from_center_size(c, Vec2::splat(52.0));
                        let id = egui::Id::new(("preview-browse", left));
                        let b = ui.interact(br, id, Sense::click());
                        let enabled = target.is_some();
                        on_button |= b.hovered();
                        let fill = if enabled && b.hovered() {
                            theme::accent()
                        } else {
                            Color32::from_rgba_unmultiplied(
                                255,
                                255,
                                255,
                                if enabled { 60 } else { 12 },
                            )
                        };
                        p.circle_filled(c, 24.0, fill);
                        let col = if enabled {
                            Color32::WHITE
                        } else {
                            theme::faint()
                        };
                        let d = if left { -1.0 } else { 1.0 };
                        let s = Stroke::new(3.5_f32, col);
                        p.line_segment(
                            [c + Vec2::new(-4.0 * d, -9.0), c + Vec2::new(5.0 * d, 0.0)],
                            s,
                        );
                        p.line_segment(
                            [c + Vec2::new(5.0 * d, 0.0), c + Vec2::new(-4.0 * d, 9.0)],
                            s,
                        );
                        if enabled {
                            let b = b.on_hover_cursor(egui::CursorIcon::PointingHand);
                            if b.clicked() {
                                go = target;
                            }
                        }
                    }
                    if resp.clicked() && !on_button {
                        close = true;
                    }
                });
            if tex_id.is_none() {
                if let Some(e) = self.entries.iter().find(|e| e.path == path).cloned() {
                    self.request(&e, true);
                }
            }
            if let Some(i) = go {
                let p = self.entries[i].path.clone();
                self.selected = vec![p.clone()];
                self.large = Some((p, None));
            } else if close {
                self.large = None;
            }
        }
    }
}

/// Dialog in the window center with a dimmed background.
fn modal(ctx: &egui::Context, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    let screen = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        egui::Id::new("modal-dim"),
    ))
    .rect_filled(screen, 0.0, Color32::from_black_alpha(140));
    egui::Window::new(title)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .order(egui::Order::Foreground)
        .frame(egui::Frame::window(&ctx.style()).inner_margin(22))
        .show(ctx, |ui| {
            ui.label(egui::RichText::new(title).font(theme::strong(18.0)));
            ui.add_space(4.0);
            let max_h = (screen.height() - 130.0).max(120.0);
            egui::ScrollArea::vertical()
                .max_height(max_h)
                .min_scrolled_height(max_h)
                .show(ui, add);
        });
}

fn section(ui: &mut egui::Ui, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .font(theme::strong(11.0))
            .color(theme::faint()),
    );
    ui.add_space(2.0);
}

fn divider(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(9.0, 26.0), Sense::hover());
    ui.painter().vline(
        r.center().x,
        r.y_range(),
        Stroke::new(1.0_f32, theme::border()),
    );
}

fn notice(ui: &mut egui::Ui, text: &str) {
    egui::Frame::NONE
        .fill(theme::accent().gamma_multiply(0.12))
        .stroke(Stroke::new(1.0_f32, theme::accent().gamma_multiply(0.5)))
        .corner_radius(theme::R_MD)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(text)
                        .font(theme::font(12.0))
                        .color(theme::text()),
                )
                .wrap(),
            );
        });
}

fn elide(text: &str, max_w: f32, painter: &egui::Painter) -> String {
    let mut s: String = text.to_owned();
    while !s.is_empty() {
        s.pop();
        let candidate = format!("{s}…");
        if painter
            .layout_no_wrap(candidate.clone(), theme::strong(13.0), theme::text())
            .size()
            .x
            <= max_w
        {
            return candidate;
        }
    }
    "…".into()
}

fn day_label(t: SystemTime) -> String {
    let d: DateTime<Local> = t.into();
    let today = Local::now().date_naive();
    let day = d.date_naive();
    if day == today {
        "Today".into()
    } else if Some(day) == today.pred_opt() {
        "Yesterday".into()
    } else {
        d.format("%A, %B %-d, %Y").to_string()
    }
}

fn relative_time(t: SystemTime) -> String {
    let secs = SystemTime::now()
        .duration_since(t)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    match secs {
        0..=44 => "just now".into(),
        45..=3599 => format!("{} min ago", (secs + 30) / 60),
        3600..=43_199 => format!("{} h ago", secs / 3600),
        _ => {
            let d: DateTime<Local> = t.into();
            d.format("%H:%M").to_string()
        }
    }
}

fn human_size(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} GB", b / 1024.0 / 1024.0 / 1024.0)
    } else if b >= 1024.0 * 1024.0 {
        format!("{:.1} MB", b / 1024.0 / 1024.0)
    } else {
        format!("{:.0} KB", (b / 1024.0).max(1.0))
    }
}

/// Position and size of the main window: bottom right on the work area of the
/// primary monitor, directly above the taskbar (logical points).
/// Puts a saved window place fully on the monitor it belongs to, so the title bar is
/// never above the screen. The third value is true when the place fills the work area
/// (saved from a maximized window by an older version): open it maximized then.
fn fit_on_screen(pos: [f32; 2], size: [f32; 2]) -> ([f32; 2], [f32; 2], bool) {
    let monitors = sc_platform::monitors();
    let centre = |m: &sc_platform::Monitor| {
        let s = m.scale.max(0.5);
        let (x, y) = (m.work.x as f32 / s, m.work.y as f32 / s);
        let (w, h) = (m.work.w as f32 / s, m.work.h as f32 / s);
        (x, y, w, h)
    };
    let (cx, cy) = (pos[0] + size[0] / 2.0, pos[1] + size[1] / 2.0);
    let Some((wx, wy, ww, wh)) = monitors
        .iter()
        .map(centre)
        .find(|&(x, y, w, h)| cx >= x && cx < x + w && cy >= y && cy < y + h)
        .or_else(|| {
            monitors
                .iter()
                .find(|m| m.primary)
                .or(monitors.first())
                .map(centre)
        })
    else {
        return (pos, size, false);
    };
    // Title bar and frame are added to the inner size.
    const CHROME: f32 = 40.0;
    let w = size[0].min(ww);
    let h = size[1].min(wh - CHROME);
    let full = w >= ww - 16.0 && h >= wh - CHROME - 16.0;
    let x = pos[0].clamp(wx, (wx + ww - w).max(wx));
    let y = pos[1].clamp(wy, (wy + wh - h - CHROME).max(wy));
    ([x, y], [w, h], full)
}

/// True if a point (in egui points) lies on the monitor the docked window
/// belongs to (the primary one).
fn on_dock_monitor(p: Pos2) -> bool {
    let monitors = sc_platform::monitors();
    let Some(m) = monitors.iter().find(|m| m.primary).or(monitors.first()) else {
        return true;
    };
    let s = m.scale.max(0.5);
    let (x, y) = (m.rect.x as f32 / s, m.rect.y as f32 / s);
    let (w, h) = (m.rect.w as f32 / s, m.rect.h as f32 / s);
    p.x >= x && p.x < x + w && p.y >= y && p.y < y + h
}

fn popup_place(size: Option<[f32; 2]>) -> ([f32; 2], [f32; 2]) {
    const MARGIN: f32 = 12.0;
    let monitors = sc_platform::monitors();
    let Some(m) = monitors.iter().find(|m| m.primary).or(monitors.first()) else {
        return ([MARGIN, MARGIN], [1080.0, 700.0]);
    };
    let s = m.scale.max(0.5);
    let (wx, wy) = (m.work.x as f32 / s, m.work.y as f32 / s);
    let (ww, wh) = (m.work.w as f32 / s, m.work.h as f32 / s);
    let (dw, dh) = size.map_or((1080.0, 700.0), |s| (s[0], s[1]));
    let w = dw.min(ww - 2.0 * MARGIN);
    // Title bar and frame are added to the inner size.
    const CHROME: f32 = 40.0;
    let h = dh.min(wh - 2.0 * MARGIN - CHROME);
    (
        [wx + ww - w - MARGIN, wy + wh - h - CHROME - MARGIN],
        [w, h],
    )
}

#[cfg(test)]
#[path = "workspace_layout_test.rs"]
mod layout_test;
