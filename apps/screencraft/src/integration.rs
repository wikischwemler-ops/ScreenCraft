//! Symbol im Infobereich und globale Tastenkürzel (REQ-01, REQ-02).

use crate::app::{Action, Event};
use crate::egui;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use sc_core::config::{HotkeySpec, Hotkeys, Key};
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::time::Instant;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

/// Hält Infobereich und Kürzel am Leben.
pub struct Integration {
    _tray: Option<TrayIcon>,
    _hotkeys: Option<GlobalHotKeyManager>,
    pub problems: Vec<String>,
}

pub fn setup(tx: &Sender<Event>, ctx: &egui::Context, hotkeys: &Hotkeys) -> Integration {
    let mut problems = Vec::new();
    let tray = match build_tray(tx, ctx) {
        Ok(t) => Some(t),
        Err(e) => {
            problems.push(format!("Tray icon not available: {e}"));
            None
        }
    };
    let manager = match GlobalHotKeyManager::new() {
        Ok(m) => Some(m),
        Err(e) => {
            problems.push(format!("Keyboard shortcuts not available: {e}"));
            None
        }
    };
    if let Some(m) = &manager {
        let mut ids = HashMap::new();
        let wanted = [
            (Action::Region, &hotkeys.region, "Region"),
            (Action::Fullscreen, &hotkeys.fullscreen, "Full screen"),
            (Action::LastRegion, &hotkeys.last_region, "Last region"),
            (Action::MainWindow, &hotkeys.main_window, "Main window"),
        ];
        for (action, text, label) in wanted {
            if text.is_empty() {
                continue;
            }
            let Ok(spec) = HotkeySpec::parse(text) else {
                continue;
            };
            let hk = to_hotkey(spec);
            match m.register(hk) {
                Ok(()) => {
                    ids.insert(hk.id(), action);
                }
                Err(e) => problems.push(format!(
                    "Shortcut {text} ({label}) is in use or invalid: {e}"
                )),
            }
        }
        let tx = tx.clone();
        let ctx = ctx.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
            if e.state == HotKeyState::Pressed {
                if let Some(a) = ids.get(&e.id) {
                    let _ = tx.send(Event::Hotkey(*a, Instant::now()));
                    ctx.request_repaint();
                }
            }
        }));
    }
    Integration {
        _tray: tray,
        _hotkeys: manager,
        problems,
    }
}

fn build_tray(tx: &Sender<Event>, ctx: &egui::Context) -> anyhow::Result<TrayIcon> {
    // REQ-01 / OQ-19: nur Hauptfenster und Beenden, keine Aufnahmearten.
    let menu = Menu::new();
    let show = MenuItem::new("Open main window", true, None);
    let quit = MenuItem::new("Quit", true, None);
    menu.append(&show)?;
    menu.append(&quit)?;
    let (show_id, quit_id) = (show.id().clone(), quit.id().clone());

    let size = 32;
    let icon = Icon::from_rgba(crate::icon::rgba(size), size, size)?;
    let tray = TrayIconBuilder::new()
        .with_tooltip("ScreenCraft")
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()?;

    {
        let tx = tx.clone();
        let ctx = ctx.clone();
        MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
            let ev = if e.id == show_id {
                Some(Event::ShowMain)
            } else if e.id == quit_id {
                Some(Event::Quit)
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
                let _ = tx.send(Event::ShowMain);
                ctx.request_repaint();
            }
        }));
    }
    Ok(tray)
}

fn to_hotkey(spec: HotkeySpec) -> HotKey {
    let mut mods = Modifiers::empty();
    if spec.ctrl {
        mods |= Modifiers::CONTROL;
    }
    if spec.alt {
        mods |= Modifiers::ALT;
    }
    if spec.shift {
        mods |= Modifiers::SHIFT;
    }
    if spec.win {
        mods |= Modifiers::SUPER;
    }
    let code = match spec.key {
        Key::Letter(c) => letter(c),
        Key::Digit(d) => [
            Code::Digit0,
            Code::Digit1,
            Code::Digit2,
            Code::Digit3,
            Code::Digit4,
            Code::Digit5,
            Code::Digit6,
            Code::Digit7,
            Code::Digit8,
            Code::Digit9,
        ][usize::from(d.min(9))],
        Key::F(n) => [
            Code::F1,
            Code::F2,
            Code::F3,
            Code::F4,
            Code::F5,
            Code::F6,
            Code::F7,
            Code::F8,
            Code::F9,
            Code::F10,
            Code::F11,
            Code::F12,
            Code::F13,
            Code::F14,
            Code::F15,
            Code::F16,
            Code::F17,
            Code::F18,
            Code::F19,
            Code::F20,
            Code::F21,
            Code::F22,
            Code::F23,
            Code::F24,
        ][usize::from(n.clamp(1, 24) - 1)],
        Key::PrintScreen => Code::PrintScreen,
        Key::Space => Code::Space,
        Key::Insert => Code::Insert,
        Key::Home => Code::Home,
        Key::End => Code::End,
        Key::PageUp => Code::PageUp,
        Key::PageDown => Code::PageDown,
    };
    HotKey::new((!mods.is_empty()).then_some(mods), code)
}

fn letter(c: char) -> Code {
    const CODES: [Code; 26] = [
        Code::KeyA,
        Code::KeyB,
        Code::KeyC,
        Code::KeyD,
        Code::KeyE,
        Code::KeyF,
        Code::KeyG,
        Code::KeyH,
        Code::KeyI,
        Code::KeyJ,
        Code::KeyK,
        Code::KeyL,
        Code::KeyM,
        Code::KeyN,
        Code::KeyO,
        Code::KeyP,
        Code::KeyQ,
        Code::KeyR,
        Code::KeyS,
        Code::KeyT,
        Code::KeyU,
        Code::KeyV,
        Code::KeyW,
        Code::KeyX,
        Code::KeyY,
        Code::KeyZ,
    ];
    let i = (c.to_ascii_uppercase() as u8).saturating_sub(b'A').min(25);
    CODES[usize::from(i)]
}
