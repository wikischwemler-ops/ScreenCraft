//! Notification area icon and global keyboard shortcuts (REQ-01, REQ-02).

use crate::app::{Action, Event};
use crate::egui;
use sc_core::config::{HotkeySpec, Hotkeys};
use sc_platform::hotkeys::{self, Binding};
use std::sync::mpsc::Sender;
use std::time::Instant;
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

/// Keeps the notification area icon and shortcuts alive.
pub struct Integration {
    _tray: Option<TrayIcon>,
    pub problems: Vec<String>,
}

const ACTIONS: [Action; 6] = [
    Action::Region,
    Action::Fullscreen,
    Action::LastRegion,
    Action::MainWindow,
    Action::VideoRegion,
    Action::VideoScreen,
];

/// Shortcut texts of the configuration as hook bindings (invalid or empty ones are skipped).
pub fn bindings(keys: &Hotkeys) -> Vec<Binding> {
    let texts = [
        &keys.region,
        &keys.fullscreen,
        &keys.last_region,
        &keys.main_window,
        &keys.video_region,
        &keys.video_screen,
    ];
    let mut out = Vec::new();
    for (i, text) in texts.iter().enumerate() {
        if text.is_empty() {
            continue;
        }
        if let Ok(spec) = HotkeySpec::parse(text) {
            out.push(Binding {
                ctrl: spec.ctrl,
                alt: spec.alt,
                shift: spec.shift,
                win: spec.win,
                vk: hotkeys::vk_for(spec.key),
                id: i as u32,
            });
        }
    }
    out
}

impl Integration {
    /// Applies changed shortcuts at once (Settings window).
    pub fn apply_hotkeys(&self, keys: &Hotkeys) {
        hotkeys::set_bindings(bindings(keys));
        if let Some(t) = &self._tray {
            let _ = t.set_tooltip(Some(tooltip(keys)));
        }
    }
}

impl Integration {
    /// Notification area icon in the colour of the theme.
    pub fn refresh_icon(&self) {
        if let (Some(t), Ok(icon)) = (&self._tray, tray_image()) {
            let _ = t.set_icon(Some(icon));
        }
    }
}

fn tray_image() -> anyhow::Result<Icon> {
    let size = 32;
    Ok(Icon::from_rgba(crate::icon::rgba(size), size, size)?)
}

fn tooltip(keys: &Hotkeys) -> String {
    if keys.region.is_empty() {
        "ScreenCraft".to_string()
    } else {
        format!("ScreenCraft – press {} to capture", keys.region)
    }
}

pub fn setup(tx: &Sender<Event>, ctx: &egui::Context, keys: &Hotkeys) -> Integration {
    let mut problems = Vec::new();
    let tray = match build_tray(tx, ctx, keys) {
        Ok(t) => Some(t),
        Err(e) => {
            problems.push(format!("Tray icon not available: {e}"));
            None
        }
    };

    let bindings = bindings(keys);
    let tx2 = tx.clone();
    let ctx2 = ctx.clone();
    // The keyboard hook must answer at once, or Windows passes the key on (and
    // may drop the hook): the work runs on a worker thread.
    let (wtx, wrx) = std::sync::mpsc::channel::<(Action, Instant)>();
    std::thread::Builder::new()
        .name("screencraft-shortcut".into())
        .spawn(move || {
            sc_platform::priority::set_current(sc_platform::priority::Priority::High);
            let mut done = Instant::now();
            for (a, t0) in wrx {
                if a == Action::Region {
                    if t0 < done {
                        // pressed again while the screen was being frozen: one is enough
                        hotkeys::diag(format_args!("press while freezing, already on it"));
                        continue;
                    }
                    if !crate::overlay::is_open() {
                        // freeze the screen as it is now, even if the app is busy
                        crate::overlay::store_early();
                    }
                    done = Instant::now();
                }
                let _ = tx2.send(Event::Hotkey(a, t0));
                ctx2.request_repaint();
            }
        })
        .ok();
    if let Err(e) = hotkeys::install(bindings, move |id| {
        if let Some(a) = ACTIONS.get(id as usize) {
            let _ = wtx.send((*a, Instant::now()));
        }
    }) {
        problems.push(format!("Keyboard shortcuts not available: {e}"));
    }
    if tray.is_some() {
        // Explorer creates the entry only shortly after it is first shown.
        std::thread::spawn(|| {
            for wait in [1, 3, 10, 30] {
                std::thread::sleep(std::time::Duration::from_secs(wait));
                if sc_platform::tray_pin::pin_own_icon() {
                    break;
                }
            }
        });
    }
    Integration {
        _tray: tray,
        problems,
    }
}

fn build_tray(tx: &Sender<Event>, ctx: &egui::Context, keys: &Hotkeys) -> anyhow::Result<TrayIcon> {
    // REQ-01 / OQ-19: no capture types in the menu (quick capture menu excluded).
    let menu = Menu::new();
    let show = MenuItem::new("Open ScreenCraft", true, None);
    let video = MenuItem::new("Record video …", true, None);
    let folder = MenuItem::new("Open capture folder", true, None);
    let config = MenuItem::new("Settings …", true, None);
    let autostart = CheckMenuItem::new(
        "Start with Windows",
        true,
        sc_platform::autostart::is_enabled(),
        None,
    );
    let about = MenuItem::new("About ScreenCraft", true, None);
    let updates = MenuItem::new("Check for updates …", true, None);
    let quit = MenuItem::new("Quit ScreenCraft", true, None);
    menu.append(&show)?;
    menu.append(&video)?;
    menu.append(&folder)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&config)?;
    menu.append(&autostart)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&about)?;
    menu.append(&updates)?;
    menu.append(&quit)?;
    let ids = (
        show.id().clone(),
        folder.id().clone(),
        config.id().clone(),
        autostart.id().clone(),
        quit.id().clone(),
        about.id().clone(),
        video.id().clone(),
        updates.id().clone(),
    );

    let icon = tray_image()?;
    let tip = tooltip(keys);
    let tray = TrayIconBuilder::new()
        .with_tooltip(tip)
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()?;

    {
        let tx = tx.clone();
        let ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
            let ev = if e.id == ids.0 {
                Some(Event::ShowMain)
            } else if e.id == ids.1 {
                Some(Event::OpenFolder)
            } else if e.id == ids.2 {
                Some(Event::Settings)
            } else if e.id == ids.3 {
                Some(Event::ToggleAutostart)
            } else if e.id == ids.4 {
                Some(Event::Quit)
            } else if e.id == ids.5 {
                Some(Event::About)
            } else if e.id == ids.7 {
                Some(Event::CheckUpdates)
            } else if e.id == ids.6 {
                Some(Event::Hotkey(Action::VideoRegion, Instant::now()))
            } else {
                None
            };
            if let Some(ev) = ev {
                let _ = tx.send(ev);
                ctx.request_repaint();
            }
        }));
    }
    {
        let tx = tx.clone();
        let ctx = ctx.clone();
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                let _ = tx.send(Event::TrayClick);
                ctx.request_repaint();
            }
        }));
    }
    Ok(tray)
}
