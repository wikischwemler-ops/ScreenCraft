//! State and event loop of ScreenCraft.

use crate::editor::Editor;
use crate::egui;
use crate::integration::{self, Integration};
use crate::jobs::{self, JobResult};
use crate::measure;
use crate::overlay::{Overlay, OverlayOutcome};
use crate::workspace_ui::{Thumb, UiAction, WorkspaceUi};
use sc_core::config::{self, Config};
use sc_core::document::Project;
use sc_core::geometry::Rect;
use sc_core::{htmldoc, qr, stitch, workspace};
use sc_platform::instance::ShowSignal;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

/// Capture types and window actions triggered by shortcuts and buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Region,
    Fullscreen,
    LastRegion,
    MainWindow,
    VideoRegion,
    VideoScreen,
}

/// Messages to the UI thread.
pub enum Event {
    Hotkey(Action, Instant),
    ShowMain,
    /// Left click on the tray icon: stops a recording, otherwise opens the main window.
    TrayClick,
    OpenFolder,
    Settings,
    About,
    /// Tray menu: open "About" and check for a newer release.
    CheckUpdates,
    ToggleAutostart,
    Quit,
    Job(JobResult),
    Thumb(Thumb),
    EditorLoaded(PathBuf, Project),
    /// Browsing: show the loaded image in the editor window of the first path.
    EditorSwap(PathBuf, PathBuf, Project),
}

#[derive(Clone, Copy)]
enum Pending {
    Region,
    Fullscreen,
    LastRegion,
    VideoRegion,
    VideoScreen,
}

pub struct ScreenCraftApp {
    tx: Sender<Event>,
    rx: Receiver<Event>,
    config: Config,
    config_path: PathBuf,
    _integration: Integration,
    /// Colours of the program icon as Windows shows it now.
    icon_colors: Option<[egui::Color32; 2]>,
    /// The same for the shortcuts; they follow only a saved theme.
    link_colors: Option<[egui::Color32; 2]>,
    ws: WorkspaceUi,
    main_visible: bool,
    overlay: Overlay,
    editors: Vec<Editor>,
    players: Vec<crate::player_ui::PlayerWindow>,
    last_region: Option<Rect>,
    delayed_until: Option<Instant>,
    /// Capture that starts as soon as the main window is hidden.
    pending: Option<(Pending, Instant, Instant)>,
    /// The capture was started from the open main window: show it again afterwards,
    /// otherwise a click on a capture button looks like nothing happened.
    reopen_main: bool,
    quit: bool,
    startup_logged: bool,
    /// From when the hidden selection window is prepared (after the first frame).
    warm_overlay_at: Instant,
    recording: Option<crate::recording::Recording>,
}

impl ScreenCraftApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        signal: ShowSignal,
        start_hidden: bool,
        open_settings: bool,
    ) -> Self {
        let ctx = cc.egui_ctx.clone();
        crate::theme::install(&ctx);
        let (tx, rx) = channel();

        // SCREENCRAFT_CONFIG allows a different configuration, e.g. for tests.
        let config_path = std::env::var_os("SCREENCRAFT_CONFIG")
            .map(PathBuf::from)
            .unwrap_or_else(config::default_config_path);
        let loaded = config::load_or_create(&config_path);
        crate::editor::set_designs_file(config_path.with_file_name("designs.json"));
        // On the very first start show the main window once so the user finds ScreenCraft.
        let config = loaded.config;
        let integration = integration::setup(&tx, &ctx, &config.hotkeys);

        // A second instance wakes this one (REQ-01).
        {
            let tx = tx.clone();
            let ctx = ctx.clone();
            let wait = signal.into_waiter();
            std::thread::spawn(move || loop {
                wait();
                if tx.send(Event::ShowMain).is_err() {
                    break;
                }
                ctx.request_repaint();
            });
        }

        let mut ws = WorkspaceUi::new(config.capture_dir(), tx.clone(), ctx.clone());
        sort_into_folders(&tx, &ctx, config.capture_dir());
        ws.notices.extend(loaded.warnings);
        ws.notices.extend(integration.problems.iter().cloned());
        ws.shortcuts = [
            config.hotkeys.region.clone(),
            config.hotkeys.fullscreen.clone(),
            config.hotkeys.last_region.clone(),
            config.hotkeys.main_window.clone(),
        ];
        ws.delay_seconds = config.delay_seconds;
        ws.video_shortcut = config.hotkeys.video_region.clone();
        ws.config_path = config_path.clone();
        ws.load_window_state();
        ws.auto_open = config.show_main_window_after_capture;
        if open_settings {
            ws.settings.open_with(&config);
        }
        ws.refresh();

        Self {
            tx,
            rx,
            config,
            config_path,
            _integration: integration,
            ws,
            main_visible: !start_hidden,
            overlay: Overlay::new(),
            editors: Vec::new(),
            players: Vec::new(),
            last_region: None,
            delayed_until: None,
            pending: None,
            reopen_main: false,
            quit: false,
            startup_logged: start_hidden,
            warm_overlay_at: Instant::now()
                + Duration::from_millis(if start_hidden { 0 } else { 600 }),
            recording: None,
            icon_colors: None,
            link_colors: None,
        }
    }

    fn drain_events(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.rx.try_recv() {
            // while recording, a capture shortcut or a tray click stops the video (VREQ-04)
            if self.recording.is_some() {
                match ev {
                    Event::TrayClick
                    | Event::Hotkey(
                        Action::Region | Action::VideoRegion | Action::VideoScreen,
                        _,
                    ) => {
                        self.finish_recording(ctx);
                        continue;
                    }
                    _ => {}
                }
            }
            match ev {
                Event::TrayClick => self.show_main(),
                Event::Hotkey(Action::VideoRegion, t0) => self.start(ctx, Pending::VideoRegion, t0),
                Event::Hotkey(Action::VideoScreen, t0) => self.start(ctx, Pending::VideoScreen, t0),
                Event::Hotkey(a, _)
                    if {
                        sc_platform::hotkeys::diag(format_args!(
                            "app got {a:?} (overlay active: {}, pending: {})",
                            self.overlay.is_active(),
                            self.pending.is_some()
                        ));
                        false
                    } => {}
                Event::Hotkey(Action::MainWindow, _) => self.toggle_main(),
                Event::Hotkey(Action::Region, t0) => self.start(ctx, Pending::Region, t0),
                Event::Hotkey(Action::Fullscreen, t0) => self.start(ctx, Pending::Fullscreen, t0),
                Event::Hotkey(Action::LastRegion, t0) => self.start(ctx, Pending::LastRegion, t0),
                Event::ShowMain => self.show_main(),
                Event::Quit => self.quit = true,
                Event::OpenFolder => self.handle_ui(ctx, UiAction::OpenFolder),
                Event::Settings => {
                    self.show_main();
                    self.ws.settings.open_with(&self.config);
                }
                Event::About => {
                    self.show_main();
                    self.ws.about.open();
                }
                Event::CheckUpdates => {
                    self.show_main();
                    self.ws.about.open();
                    self.ws.about.updater.check(ctx);
                }
                Event::ToggleAutostart => {
                    let on = !sc_platform::autostart::is_enabled();
                    match sc_platform::autostart::set_enabled(on) {
                        Ok(()) => self.ws.set_status(
                            if on {
                                "ScreenCraft starts with Windows".into()
                            } else {
                                "Autostart turned off".into()
                            },
                            false,
                        ),
                        Err(e) => self.ws.set_status(format!("Autostart: {e:#}"), true),
                    }
                }
                Event::Thumb(t) => self.ws.accept_thumb(ctx, t),
                Event::EditorLoaded(path, project) => {
                    self.editors
                        .push(Editor::new(ctx, path, project, self.tx.clone()));
                }
                Event::EditorSwap(old, path, project) => {
                    if let Some(e) = self.editors.iter_mut().find(|e| e.path == old) {
                        e.replace(ctx, path, project);
                    }
                }
                Event::Job(r) => self.apply_job(r),
            }
        }
    }

    fn apply_job(&mut self, r: JobResult) {
        if r.refresh {
            self.ws.refresh();
        }
        if let Some(p) = r.select {
            self.ws.select_only(p);
        }
        if r.show_main {
            self.show_main();
        }
        if let Some(found) = r.qr {
            self.ws.qr = Some(found);
            self.show_main();
        }
        if !r.message.is_empty() {
            self.ws.set_status(r.message, r.error);
        }
    }

    /// Settings window closed with Save: write the file and apply everything at once.
    fn apply_settings(&mut self, ctx: &egui::Context, saved: crate::settings_ui::Saved) {
        let cfg = saved.config;
        if let Err(e) = config::save(&self.config_path, &cfg) {
            self.ws.set_status(format!("Settings not saved: {e}"), true);
            return;
        }
        self._integration.apply_hotkeys(&cfg.hotkeys);
        let mut problems = Vec::new();
        if saved.autostart != sc_platform::autostart::is_enabled() {
            if let Err(e) = sc_platform::autostart::set_enabled(saved.autostart) {
                problems.push(format!("Autostart: {e:#}"));
            }
        }
        let new_dir = cfg.capture_dir();
        if new_dir != self.ws.dir {
            let _ = std::fs::create_dir_all(&new_dir);
            sort_into_folders(&self.tx, ctx, new_dir.clone());
            self.ws.dir = new_dir;
        }
        self.ws.shortcuts = [
            cfg.hotkeys.region.clone(),
            cfg.hotkeys.fullscreen.clone(),
            cfg.hotkeys.last_region.clone(),
            cfg.hotkeys.main_window.clone(),
        ];
        self.ws.delay_seconds = cfg.delay_seconds;
        self.ws.video_shortcut = cfg.hotkeys.video_region.clone();
        self.ws.auto_open = cfg.show_main_window_after_capture;
        self.config = cfg;
        self.ws.refresh();
        if problems.is_empty() {
            self.ws.set_status("Settings saved".into(), false);
        } else {
            self.ws.set_status(problems.join(" · "), true);
        }
    }

    fn show_main(&mut self) {
        sc_platform::hotkeys::diag(format_args!(
            "show main (was visible: {})",
            self.main_visible
        ));
        self.main_visible = true;
        self.ws.request_focus = true;
    }

    fn toggle_main(&mut self) {
        if self.main_visible {
            self.main_visible = false;
            self.ws.settings.close();
        } else {
            self.show_main();
        }
    }

    /// Starts a capture. If the main window is open, it is hidden first
    /// so that it does not end up in the image.
    fn start(&mut self, ctx: &egui::Context, kind: Pending, t0: Instant) {
        if self.overlay.is_active() {
            // a capture mode that hangs (window never shown) must not block every later press
            if self.overlay.active_for() > Duration::from_secs(30) {
                sc_platform::hotkeys::diag(format_args!("capture mode hung, reset"));
                self.overlay.cancel();
            } else {
                sc_platform::hotkeys::diag(format_args!("capture mode already open, to the front"));
                self.overlay.refocus(ctx);
                crate::overlay::discard_early();
                return;
            }
        }
        let wait = if self.main_visible {
            // the snapshot from the key press shows the main window
            crate::overlay::discard_early();
            self.main_visible = false;
            self.reopen_main = true;
            Duration::from_millis(300)
        } else {
            Duration::ZERO
        };
        self.pending = Some((kind, Instant::now() + wait, t0));
    }

    fn tick(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        if let Some(due) = self.delayed_until {
            if now >= due {
                self.delayed_until = None;
                crate::overlay::discard_early();
                self.start(ctx, Pending::Region, now);
            } else {
                ctx.request_repaint_after(due - now);
            }
        }
        if let Some((kind, due, t0)) = self.pending {
            if now >= due {
                self.pending = None;
                self.execute(ctx, kind, t0);
            } else {
                ctx.request_repaint_after(due - now);
            }
        }
    }

    fn execute(&mut self, ctx: &egui::Context, kind: Pending, t0: Instant) {
        let with_cursor = self.config.include_cursor;
        match kind {
            Pending::Region => match self.overlay.begin(ctx, with_cursor, t0) {
                Ok(()) => {}
                Err(e) => self.ws.set_status(format!("Capture failed: {e:#}"), true),
            },
            Pending::Fullscreen => {
                // all monitors together
                let desk = crate::overlay::desktop_bounds(&sc_platform::monitors());
                self.capture_direct(ctx, desk, with_cursor);
            }
            Pending::LastRegion => match self.last_region {
                Some(r) => self.capture_direct(ctx, r, with_cursor),
                None => self.execute(ctx, Pending::Region, t0),
            },
            Pending::VideoRegion => {
                if let Err(e) = self.overlay.begin_video(ctx, self.config.video.clone(), t0) {
                    self.ws.set_status(format!("Recording failed: {e:#}"), true);
                }
            }
            Pending::VideoScreen => {
                let (x, y) = sc_platform::cursor_pos();
                let rect = sc_platform::monitor_at(x, y).rect;
                let v = self.config.video.clone();
                let mic = v.microphone.then(|| v.microphone_device.clone());
                self.start_recording(ctx, rect, mic, v.system_sound);
            }
        }
    }

    /// Starts recording a region with the configured quality (VREQ-06 to VREQ-08).
    fn start_recording(
        &mut self,
        ctx: &egui::Context,
        rect: Rect,
        microphone: Option<String>,
        system_sound: bool,
    ) {
        let v = self.config.video.clone();
        let base = sc_core::naming::base_name(chrono::Local::now().naive_local());
        let dir = workspace::videos_dir(&self.ws.dir);
        let _ = std::fs::create_dir_all(&dir);
        let path = sc_core::naming::unique_path(&dir, &base, "mp4");
        let rect = sc_core::video::even_size(rect);
        let opts = sc_platform::video::RecordOptions {
            rect,
            fps: v.quality.fps(),
            bitrate: v.quality.bitrate(rect.w, rect.h),
            with_cursor: true,
            path,
            system_sound: system_sound.then_some(v.system_volume as f32 / 100.0),
            microphone,
        };
        match crate::recording::Recording::new(opts, v.countdown, v.stop_after_minutes) {
            Ok(r) => {
                self.recording = Some(r);
                ctx.request_repaint();
            }
            Err(e) => {
                self.ws.set_status(format!("Recording failed: {e:#}"), true);
                self.show_main();
            }
        }
    }

    /// Opens a video in the built-in player (or brings its window to the front).
    fn open_player(&mut self, path: PathBuf, autoplay: bool) {
        if let Some(p) = self.players.iter_mut().find(|p| p.path == path) {
            p.focus();
            if autoplay {
                p.play();
            }
            return;
        }
        match crate::player_ui::PlayerWindow::open(path, autoplay) {
            Ok(p) => self.players.push(p),
            Err(e) => self
                .ws
                .set_status(format!("Cannot play the video: {e:#}"), true),
        }
    }

    /// Stops the recording, shows the video in the library and opens the preview.
    fn finish_recording(&mut self, _ctx: &egui::Context) {
        let Some(rec) = self.recording.take() else {
            return;
        };
        let show =
            self.config.show_main_window_after_capture || std::mem::take(&mut self.reopen_main);
        match rec.stop() {
            None => self.ws.set_status("Recording cancelled".into(), false),
            Some(Ok(path)) => {
                self.ws.refresh();
                self.ws.select_only(path.clone());
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.ws.set_status(format!("{name} saved"), false);
                if self.config.video.preview {
                    self.open_player(path.clone(), true);
                }
                // the player takes the focus, so the docked window would close again at once
                if show && !self.config.video.preview {
                    self.show_main();
                }
            }
            Some(Err(e)) => {
                self.ws.set_status(format!("Recording failed: {e:#}"), true);
                self.show_main();
            }
        }
    }

    fn capture_direct(&mut self, ctx: &egui::Context, rect: Rect, with_cursor: bool) {
        match sc_platform::capture_rect(rect, with_cursor) {
            Ok(img) => self.store_capture(ctx, img),
            Err(e) => {
                self.ws.set_status(format!("Capture failed: {e:#}"), true);
                if std::mem::take(&mut self.reopen_main) {
                    self.show_main();
                }
            }
        }
    }

    /// Saving, cleanup and copying run in the background (REQ-10, REQ-14).
    fn store_capture(&mut self, ctx: &egui::Context, img: image::RgbaImage) {
        let dir = self.ws.dir.clone();
        let keep = self.config.keep_last;
        let show =
            self.config.show_main_window_after_capture || std::mem::take(&mut self.reopen_main);
        jobs::spawn(&self.tx, ctx, move || {
            let t = Instant::now();
            let path = match workspace::save_new(&dir, &img, chrono::Local::now().naive_local()) {
                Ok(p) => p,
                Err(e) => return JobResult::err(e),
            };
            let mut notes = Vec::new();
            if let Err(e) = jobs::copy_image(&img) {
                notes.push(format!("Clipboard: {e}"));
            }
            if keep > 0 {
                if let Ok(entries) = workspace::list(&dir) {
                    let old = workspace::cleanup_candidates(&entries, keep);
                    if !old.is_empty() {
                        if let Err(e) = workspace::delete(&old) {
                            notes.push(format!("Clean-up: {e}"));
                        }
                    }
                }
            }
            measure::record("save_and_copy_ms", t.elapsed().as_secs_f64() * 1000.0);
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let mut r = JobResult::ok(if notes.is_empty() {
                format!("{name} saved and copied to the clipboard")
            } else {
                format!("{name} saved. {}", notes.join(" "))
            })
            .refreshed();
            r.error = !notes.is_empty();
            r.select = Some(path);
            r.show_main = show;
            r
        });
    }

    fn handle_ui(&mut self, ctx: &egui::Context, action: UiAction) {
        let dir = self.ws.dir.clone();
        match action {
            UiAction::Capture(a) => match a {
                Action::Region => self.start(ctx, Pending::Region, Instant::now()),
                Action::Fullscreen => self.start(ctx, Pending::Fullscreen, Instant::now()),
                Action::LastRegion => self.start(ctx, Pending::LastRegion, Instant::now()),
                Action::MainWindow => self.toggle_main(),
                Action::VideoRegion => self.start(ctx, Pending::VideoRegion, Instant::now()),
                Action::VideoScreen => self.start(ctx, Pending::VideoScreen, Instant::now()),
            },
            UiAction::Delayed => {
                self.ws
                    .info(format!("Capturing in {} s …", self.config.delay_seconds));
                self.main_visible = false;
                self.delayed_until = Some(
                    Instant::now() + Duration::from_secs(u64::from(self.config.delay_seconds)),
                );
            }
            UiAction::Hide => self.main_visible = false,
            UiAction::Paste => jobs::spawn(&self.tx, ctx, move || {
                match jobs::paste_image().and_then(|img| {
                    workspace::save_new(&dir, &img, chrono::Local::now().naive_local())
                }) {
                    Ok(p) => {
                        let mut r = JobResult::ok("Image pasted from the clipboard").refreshed();
                        r.select = Some(p);
                        r
                    }
                    Err(e) => JobResult::err(e),
                }
            }),
            UiAction::Play(path) => self.open_player(path, true),
            UiAction::Edit(paths) => {
                // videos open in the built-in player, images in the editor
                let (videos, paths): (Vec<PathBuf>, Vec<PathBuf>) = paths
                    .into_iter()
                    .partition(|p| sc_core::workspace::is_video(p));
                for v in videos {
                    self.open_player(v, false);
                }
                for path in paths {
                    if let Some(e) = self.editors.iter_mut().find(|e| e.path == path) {
                        e.focus();
                        continue;
                    }
                    let tx = self.tx.clone();
                    let ctx = ctx.clone();
                    std::thread::spawn(move || {
                        let ev = match Project::open(&path) {
                            Ok(p) => Event::EditorLoaded(path, p),
                            Err(e) => Event::Job(JobResult::err(e)),
                        };
                        let _ = tx.send(ev);
                        ctx.request_repaint();
                    });
                }
            }
            UiAction::Copy(path) | UiAction::SaveAs(path) | UiAction::Qr(path)
                if sc_core::workspace::is_video(&path) =>
            {
                self.ws.set_status(
                    "Not available for videos; drag the video out to copy it".into(),
                    true,
                );
            }
            UiAction::Copy(path) => jobs::spawn(&self.tx, ctx, move || {
                match image::open(&path)
                    .map_err(anyhow::Error::from)
                    .and_then(|i| jobs::copy_image(&i.to_rgba8()))
                {
                    Ok(()) => JobResult::ok("Copied to the clipboard"),
                    Err(e) => JobResult::err(e),
                }
            }),
            UiAction::SaveAs(path) => {
                let quality = self.config.jpeg_quality;
                if let Some(target) = save_dialog(&path) {
                    jobs::spawn(&self.tx, ctx, move || {
                        match image::open(&path)
                            .map_err(anyhow::Error::from)
                            .and_then(|i| sc_core::export::save(&i.to_rgba8(), &target, quality))
                        {
                            Ok(()) => {
                                JobResult::ok(format!("Saved as {}", target.display())).refreshed()
                            }
                            Err(e) => JobResult::err(e),
                        }
                    });
                }
            }
            UiAction::Rename(path, name) => match workspace::rename(&path, &name) {
                Ok(new) => {
                    self.ws.refresh();
                    self.ws.select_only(new);
                    self.ws.set_status("Renamed".into(), false);
                }
                Err(e) => self.ws.set_status(format!("Error: {e:#}"), true),
            },
            UiAction::Delete(paths) => {
                let n = paths.len();
                jobs::spawn(&self.tx, ctx, move || match workspace::delete(&paths) {
                    Ok(()) => {
                        JobResult::ok(format!("{n} file(s) moved to the Recycle Bin")).refreshed()
                    }
                    Err(e) => JobResult::err(e).refreshed(),
                });
            }
            UiAction::OpenWith(path) => {
                if let Err(e) = open::that_detached(&path) {
                    self.ws.set_status(format!("Opening failed: {e}"), true);
                }
            }
            UiAction::SetDesign(d) => {
                d.put(&mut self.config);
                self.ws.settings.take_design(&d);
                if let Err(e) = config::save(&self.config_path, &self.config) {
                    self.ws.set_status(format!("Design not saved: {e}"), true);
                }
                ctx.request_repaint();
            }
            UiAction::OpenSettings => self.ws.settings.open_with(&self.config),
            UiAction::OpenAbout => self.ws.about.open(),
            UiAction::DragOut(paths) => match sc_platform::dragout::drag_files(&paths) {
                Ok(true) => {
                    let n = paths.len();
                    self.ws.set_status(
                        if n == 1 {
                            "Copied; the original stays in the library".into()
                        } else {
                            format!("{n} images copied; the originals stay in the library")
                        },
                        false,
                    );
                }
                Ok(false) => {}
                Err(e) => self.ws.set_status(format!("Drag failed: {e:#}"), true),
            },
            UiAction::SaveSettings(saved) => self.apply_settings(ctx, saved),
            UiAction::OpenFolder => {
                let _ = std::fs::create_dir_all(&dir);
                if let Err(e) = open::that_detached(&dir) {
                    self.ws.set_status(format!("Cannot open folder: {e}"), true);
                }
            }
            UiAction::SetAutoOpen(on) => {
                self.config.show_main_window_after_capture = on;
                if let Err(e) = config::save(&self.config_path, &self.config) {
                    self.ws.set_status(format!("Setting not saved: {e}"), true);
                }
            }
            UiAction::ShowInExplorer(path) => {
                if let Err(e) = show_in_explorer(path) {
                    self.ws
                        .set_status(format!("Cannot open Explorer: {e}"), true);
                }
            }
            UiAction::OpenLink(url) => {
                if qr::is_web_link(&url) {
                    let _ = open::that_detached(url.trim());
                }
            }
            UiAction::Stitch(paths, vertical) => jobs::spawn(&self.tx, ctx, move || {
                let imgs: Result<Vec<_>, _> = paths
                    .iter()
                    .map(|p| image::open(p).map(|i| i.to_rgba8()))
                    .collect();
                let out = imgs
                    .map_err(anyhow::Error::from)
                    .and_then(|imgs| {
                        stitch::stitch(&imgs, vertical).ok_or_else(|| anyhow::anyhow!("no images"))
                    })
                    .and_then(|img| {
                        workspace::save_new(&dir, &img, chrono::Local::now().naive_local())
                    });
                match out {
                    Ok(p) => {
                        let mut r = JobResult::ok("Images combined").refreshed();
                        r.select = Some(p);
                        r
                    }
                    Err(e) => JobResult::err(e),
                }
            }),
            UiAction::Qr(path) => jobs::spawn(&self.tx, ctx, move || match image::open(&path) {
                Ok(img) => {
                    let found = qr::decode(&img.to_rgba8());
                    let mut r = if found.is_empty() {
                        JobResult::ok("No QR code found")
                    } else {
                        if let Err(e) = jobs::copy_text(&found.join("\n")) {
                            return JobResult::err(e);
                        }
                        JobResult::ok("QR content copied to the clipboard")
                    };
                    if !found.is_empty() {
                        r.qr = Some(found);
                    }
                    r
                }
                Err(e) => JobResult::err(e),
            }),
            UiAction::Document(paths, title) => jobs::spawn(&self.tx, ctx, move || {
                match htmldoc::create(&dir, &title, &paths) {
                    Ok(index) => {
                        let _ = open::that_detached(&index);
                        JobResult::ok(format!("Document created: {}", index.display()))
                    }
                    Err(e) => JobResult::err(e),
                }
            }),
            UiAction::Import(files) => jobs::spawn(&self.tx, ctx, move || {
                match workspace::import_files(&dir, &files) {
                    Ok(done) => {
                        let mut r =
                            JobResult::ok(format!("{} image(s) added", done.len())).refreshed();
                        r.select = done.last().cloned();
                        r
                    }
                    Err(e) => JobResult::err(e),
                }
            }),
        }
    }
}

impl eframe::App for ScreenCraftApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // While the settings are open, their look is shown before it is saved.
        let look = if self.main_visible {
            self.ws.settings.look(&self.config)
        } else {
            &self.config
        };
        let saved_look = std::ptr::eq(look, &self.config);
        self.ws.design = crate::design::Design::of(&self.config);
        if crate::theme::follow(ctx, look) {
            sc_platform::style::style_own_windows(crate::theme::is_dark());
        }
        let colors = crate::theme::icon_colors();
        if self.icon_colors != Some(colors) {
            self.icon_colors = Some(colors);
            self._integration.refresh_icon();
            sc_platform::style::set_taskbar_icon(&crate::icon::rgba(256), 256);
        }
        if saved_look && self.link_colors != Some(colors) {
            self.link_colors = Some(colors);
            crate::icon::color_shortcuts(colors);
        }
        sc_platform::style::taskbar_icon_own_windows();
        self.drain_events(ctx);
        self.tick(ctx);
        if let Some(rec) = &mut self.recording {
            match rec.show(ctx) {
                crate::recording::Request::None => {}
                crate::recording::Request::Stop => self.finish_recording(ctx),
                crate::recording::Request::Failed(e) => {
                    self.recording = None;
                    self.ws.set_status(format!("Recording failed: {e}"), true);
                    self.show_main();
                }
            }
        }

        let warm = Instant::now() >= self.warm_overlay_at;
        if !warm {
            ctx.request_repaint_after(self.warm_overlay_at - Instant::now());
        }
        if warm || self.overlay.is_active() {
            match self.overlay.show(ctx) {
                OverlayOutcome::Running => {}
                OverlayOutcome::Cancelled => {
                    if std::mem::take(&mut self.reopen_main) {
                        self.show_main();
                    }
                }
                OverlayOutcome::Captured { image, rect } => {
                    self.last_region = Some(rect);
                    self.store_capture(ctx, image);
                }
                OverlayOutcome::Record(setup) => {
                    // remember the sound choices for the next recording
                    let v = &mut self.config.video;
                    if (v.microphone, &v.microphone_device, v.system_sound)
                        != (setup.microphone, &setup.device, setup.system_sound)
                    {
                        v.microphone = setup.microphone;
                        v.microphone_device = setup.device.clone();
                        v.system_sound = setup.system_sound;
                        let _ = config::save(&self.config_path, &self.config);
                    }
                    let mic = setup.microphone.then(|| setup.device.clone());
                    self.start_recording(ctx, setup.region, mic, setup.system_sound);
                }
                OverlayOutcome::Color(hex) => {
                    match jobs::copy_text(&hex) {
                        Ok(()) => self
                            .ws
                            .set_status(format!("Colour {hex} copied to the clipboard"), false),
                        Err(e) => self.ws.set_status(format!("Error: {e}"), true),
                    }
                    self.show_main();
                }
            }
        }

        // The main window is removed on close and created anew on open.
        // Showing and hiding via command was unreliable (window stayed black or did not come back).
        let visible = self.main_visible;
        if visible {
            let (actions, keep_open) = self.ws.show(ctx, true);
            if !keep_open {
                sc_platform::hotkeys::diag(format_args!("main window closed"));
                self.main_visible = false;
                self.ws.settings.close();
                ctx.request_repaint();
            }
            for a in actions {
                self.handle_ui(ctx, a);
            }
            if !self.startup_logged {
                self.startup_logged = true;
                measure::record("start_to_main_window_ms", measure::since_start());
            }
        } else {
            self.ws.mark_hidden();
        }

        let mut changed = None;
        let mut refresh = false;
        self.players.retain_mut(|p| {
            let r = p.show(ctx);
            if let Some(s) = r.saved {
                changed = Some(s);
            }
            refresh |= r.deleted;
            r.keep
        });
        if let Some(path) = changed {
            self.ws.refresh();
            self.ws.select_only(path);
        } else if refresh {
            self.ws.refresh();
        }

        let mut saved = false;
        let mut browse = Vec::new();
        let mut next_design = false;
        self.editors.retain_mut(|e| {
            let r = e.show(ctx);
            saved |= r.saved;
            next_design |= r.next_design;
            if let (Some(dir), true) = (r.navigate, r.keep) {
                browse.push((e.path.clone(), dir));
            }
            r.keep
        });
        if next_design {
            let d = self.ws.design.next();
            self.handle_ui(ctx, crate::workspace_ui::UiAction::SetDesign(d));
        }
        if saved {
            self.ws.refresh();
        }
        for (old, dir) in browse {
            let Some(path) = self.ws.neighbour(&old, dir) else {
                continue;
            };
            if let Some(e) = self.editors.iter_mut().find(|e| e.path == path) {
                // already open in another window
                e.focus();
                continue;
            }
            let tx = self.tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let ev = match Project::open(&path) {
                    Ok(p) => Event::EditorSwap(old, path, p),
                    Err(e) => Event::Job(JobResult::err(e)),
                };
                let _ = tx.send(ev);
                ctx.request_repaint();
            });
        }

        self.ws.about.updater.daily_check(ctx);
        if self.ws.about.updater.take_quit() {
            // the installer runs and replaces the program files
            self.quit = true;
        }
        if self.quit {
            ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
        }
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }
}

fn save_dialog(source: &std::path::Path) -> Option<PathBuf> {
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Image".into());
    let mut dlg = rfd::FileDialog::new().set_file_name(format!("{stem}.png"));
    if let Some(dir) = source.parent() {
        dlg = dlg.set_directory(dir);
    }
    for f in sc_core::export::Format::ALL {
        use sc_core::export::Format;
        let exts: &[&str] = match f {
            Format::Png => &["png"],
            Format::Jpeg => &["jpg", "jpeg"],
            Format::Bmp => &["bmp"],
            Format::Tiff => &["tif", "tiff"],
            Format::WebP => &["webp"],
        };
        dlg = dlg.add_filter(f.label(), exts);
    }
    dlg.save_file()
}

/// Opens Explorer at the folder of `path` with the file selected.
pub fn show_in_explorer(path: std::path::PathBuf) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;
    // Explorer only understands backslashes; "D:/x/y.png" opened the desktop.
    let full = std::path::absolute(&path).unwrap_or(path);
    let win = full.to_string_lossy().replace('/', "\\");
    std::process::Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{win}\""))
        .spawn()
        .map(|_| ())
}

/// Moves loose images and videos of the storage folder into its image and video
/// subfolders in the background, so the folder does not look mixed up.
fn sort_into_folders(tx: &Sender<Event>, ctx: &egui::Context, root: PathBuf) {
    jobs::spawn(tx, ctx, move || match workspace::sort_into_folders(&root) {
        Ok(0) => JobResult::default(),
        Ok(n) => JobResult::ok(format!(
            "{n} file(s) moved into the {} and {} folders",
            workspace::IMAGES_DIR,
            workspace::VIDEOS_DIR
        ))
        .refreshed(),
        Err(e) => JobResult::err(e),
    });
}
