//! Global keyboard shortcuts via a low-level keyboard hook (REQ-02).
//!
//! `RegisterHotKey` fails for the PrintScreen key as soon as Windows uses it itself
//! (Snipping Tool) or another program intercepts it. The hook sees every key
//! first, triggers the action and swallows the key so that no second program
//! reacts.

/// A shortcut made of modifiers and a virtual key code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Binding {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub vk: u16,
    pub id: u32,
}

/// A key combination pressed while recording a new shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Recorded {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub vk: u16,
}

/// Escape key: cancels recording.
pub const VK_ESCAPE: u16 = 0x1B;

#[cfg(windows)]
pub use imp::{diag, install, set_bindings, start_recording, stop_recording, take_recorded};

#[cfg(windows)]
mod imp {
    use super::Binding;
    use std::sync::Mutex;
    use windows::Win32::{
        Foundation::{LPARAM, LRESULT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            Input::KeyboardAndMouse::{
                keybd_event, GetAsyncKeyState, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
            },
            WindowsAndMessaging::{
                CallNextHookEx, SetTimer, SetWindowsHookExW, UnhookWindowsHookEx, HHOOK,
                KBDLLHOOKSTRUCT, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
                WM_TIMER,
            },
        },
    };

    type Callback = std::sync::Arc<dyn Fn(u32) + Send + Sync>;

    struct State {
        bindings: Vec<Binding>,
        callback: Callback,
        /// Key of the last matched shortcut and when it was last seen (auto-repeat filter).
        held: Option<(u32, std::time::Instant)>,
        /// Last key-down of a watched key (some keyboards send only key-up for Print).
        last_down: Option<(u32, std::time::Instant)>,
        /// Settings window waits for a new shortcut: the next key is reported, not matched.
        recording: bool,
        recorded: Option<super::Recorded>,
    }

    const MODIFIERS: [u32; 11] = [
        0x10, 0x11, 0x12, 0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0x5B, 0x5C,
    ];

    /// Replaces the active shortcuts (Settings window, no restart needed).
    pub fn set_bindings(bindings: Vec<Binding>) {
        if let Ok(mut g) = STATE.lock() {
            if let Some(st) = g.as_mut() {
                st.bindings = bindings;
                st.held = None;
            }
        }
    }

    /// The next key combination is captured for the Settings window instead of triggering.
    pub fn start_recording() {
        if let Ok(mut g) = STATE.lock() {
            if let Some(st) = g.as_mut() {
                st.recording = true;
                st.recorded = None;
            }
        }
    }

    pub fn stop_recording() {
        if let Ok(mut g) = STATE.lock() {
            if let Some(st) = g.as_mut() {
                st.recording = false;
            }
        }
    }

    /// The captured combination, once (Escape = cancelled).
    pub fn take_recorded() -> Option<super::Recorded> {
        STATE.lock().ok()?.as_mut()?.recorded.take()
    }

    /// Auto-repeat sends key-down every ~30 ms; a longer gap means a new press, even when
    /// the key-up of the previous press never reached the hook (elevated window, Win+L).
    const REPEAT_GAP: std::time::Duration = std::time::Duration::from_millis(700);

    static STATE: Mutex<Option<State>> = Mutex::new(None);

    /// Modifier state straight from Windows instead of tracking events: a key-up that the
    /// hook never sees can no longer leave a modifier "stuck" and block the shortcut.
    fn down(vk: i32) -> bool {
        (unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000) != 0
    }

    /// Small diagnosis log of shortcut keys only (never other keys).
    static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);
    const LOG_LIMIT: u64 = 256 * 1024;

    fn open_log() {
        let path = std::env::var_os("SCREENCRAFT_KEYLOG")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("LOCALAPPDATA").map(|d| {
                    std::path::PathBuf::from(d)
                        .join("ScreenCraft")
                        .join("hotkeys.log")
                })
            });
        let Some(path) = path else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        // start over when the file got large
        let big = std::fs::metadata(&path).is_ok_and(|m| m.len() > LOG_LIMIT);
        let file = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .append(!big)
            .truncate(big)
            .open(&path)
            .ok();
        if let Ok(mut g) = LOG.lock() {
            *g = file;
        }
    }

    /// Writes one line to the diagnosis log; never blocks (skips when busy).
    pub fn diag(text: std::fmt::Arguments) {
        if let Ok(mut g) = LOG.try_lock() {
            if let Some(f) = g.as_mut() {
                use std::io::Write;
                let ms = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                let _ = writeln!(f, "{ms} {text}");
            }
        }
    }

    unsafe extern "system" fn proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 {
            let kb = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
            let msg = wparam.0 as u32;
            let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
            let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
            let mut fire: Option<(u32, bool, Callback)> = None;
            let mut swallow = false;
            // Never wait inside the hook: Windows removes hooks that answer too slowly.
            if let Ok(mut guard) = STATE.try_lock() {
                if let Some(st) = guard.as_mut() {
                    if st.recording && is_down && !MODIFIERS.contains(&kb.vkCode) {
                        st.recording = false;
                        st.recorded = Some(super::Recorded {
                            ctrl: down(0x11),
                            alt: down(0x12),
                            shift: down(0x10),
                            win: down(0x5B) || down(0x5C),
                            vk: kb.vkCode as u16,
                        });
                        st.held = Some((kb.vkCode, std::time::Instant::now()));
                        return LRESULT(1);
                    }
                    let watched = st.bindings.iter().any(|b| u32::from(b.vk) == kb.vkCode);
                    let now = std::time::Instant::now();
                    let matching = |st: &State| {
                        let (ctrl, alt, shift) = (down(0x11), down(0x12), down(0x10));
                        let win = down(0x5B) || down(0x5C);
                        let hit = st
                            .bindings
                            .iter()
                            .find(|b| {
                                u32::from(b.vk) == kb.vkCode
                                    && b.ctrl == ctrl
                                    && b.alt == alt
                                    && b.shift == shift
                                    && b.win == win
                            })
                            .copied();
                        (hit, ctrl, alt, shift, win)
                    };
                    if watched && is_down {
                        st.last_down = Some((kb.vkCode, now));
                        let repeat = st.held.is_some_and(|(vk, last)| {
                            vk == kb.vkCode && now.duration_since(last) < REPEAT_GAP
                        });
                        if repeat {
                            st.held = Some((kb.vkCode, now));
                            return LRESULT(1);
                        }
                        let (hit, ctrl, alt, shift, win) = matching(st);
                        diag(format_args!(
                            "hook down vk={:#04x} scan={:#04x} flags={:#x} ctrl={ctrl} alt={alt} shift={shift} win={win} hit={:?}",
                            kb.vkCode, kb.scanCode, kb.flags.0, hit.map(|b| b.id)
                        ));
                        if let Some(b) = hit {
                            st.held = Some((kb.vkCode, now));
                            fire = Some((b.id, b.win, st.callback.clone()));
                        }
                    } else if watched && is_up {
                        let had_down = st.last_down.is_some_and(|(vk, t)| {
                            vk == kb.vkCode && now.duration_since(t).as_secs() < 3
                        });
                        if st.held.is_some_and(|(vk, _)| vk == kb.vkCode) {
                            st.held = None;
                            swallow = true;
                            diag(format_args!("hook up   vk={:#04x}", kb.vkCode));
                        } else if !had_down {
                            // key-up without key-down: count it as a press
                            let (hit, ..) = matching(st);
                            diag(format_args!(
                                "hook up-only vk={:#04x} hit={:?}",
                                kb.vkCode,
                                hit.map(|b| b.id)
                            ));
                            if let Some(b) = hit {
                                fire = Some((b.id, b.win, st.callback.clone()));
                            }
                        } else {
                            diag(format_args!(
                                "hook up   vk={:#04x} (not a shortcut)",
                                kb.vkCode
                            ));
                        }
                        st.last_down = None;
                    }
                }
            } else {
                diag(format_args!("hook busy, key {:#04x} passed on", kb.vkCode));
            }
            if let Some((id, win, cb)) = fire {
                if win {
                    // a dummy key keeps the Start menu from opening after Win+key
                    unsafe {
                        keybd_event(0xE8, 0, KEYBD_EVENT_FLAGS(0), 0);
                        keybd_event(0xE8, 0, KEYEVENTF_KEYUP, 0);
                    }
                }
                cb(id);
                return LRESULT(1);
            }
            if swallow {
                return LRESULT(1);
            }
        }
        unsafe { CallNextHookEx(HHOOK::default(), code, wparam, lparam) }
    }

    /// Windows silently removes a low-level hook that once answered too slowly
    /// (LowLevelHooksTimeout). Re-installing it regularly keeps the shortcut alive.
    const REHOOK_MS: u32 = 10_000;

    pub fn install(
        bindings: Vec<Binding>,
        callback: impl Fn(u32) + Send + Sync + 'static,
    ) -> anyhow::Result<()> {
        use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG};
        {
            let mut guard = STATE
                .lock()
                .map_err(|_| anyhow::anyhow!("hook state poisoned"))?;
            open_log();
            diag(format_args!(
                "start, shortcuts: {:?}",
                bindings.iter().map(|b| (b.id, b.vk)).collect::<Vec<_>>()
            ));
            *guard = Some(State {
                bindings,
                callback: std::sync::Arc::new(callback),
                held: None,
                last_down: None,
                recording: false,
                recorded: None,
            });
        }
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<(), String>>();
        std::thread::Builder::new()
            .name("screencraft-hotkeys".into())
            .spawn(move || {
                // SAFETY: the hook procedure is a static function; module handle of the process.
                let hook_now = || unsafe {
                    GetModuleHandleW(None)
                        .and_then(|m| SetWindowsHookExW(WH_KEYBOARD_LL, Some(proc), m, 0))
                };
                let mut hook = match hook_now() {
                    Ok(h) => {
                        let _ = ready_tx.send(Ok(()));
                        h
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(e.to_string()));
                        return;
                    }
                };
                let mut msg = MSG::default();
                // SAFETY: simple message loop on the thread that owns the hook; the thread
                // timer re-installs the hook (new one first, then the old one is removed).
                unsafe {
                    let _ = SetTimer(None, 0, REHOOK_MS, None);
                    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                        if msg.message == WM_TIMER {
                            match hook_now() {
                                Ok(h) => {
                                    let _ = UnhookWindowsHookEx(hook);
                                    hook = h;
                                }
                                Err(e) => diag(format_args!("re-hook failed: {e}")),
                            }
                            continue;
                        }
                        DispatchMessageW(&msg);
                    }
                }
            })?;
        match ready_rx.recv() {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => anyhow::bail!(e),
            Err(_) => anyhow::bail!("hotkey thread ended"),
        }
    }
}

/// Virtual key code for a key from the configuration.
/// Key from a virtual key code (inverse of [`vk_for`]); `None` for unsupported keys.
pub fn key_for_vk(vk: u16) -> Option<sc_core::config::Key> {
    use sc_core::config::Key;
    Some(match vk {
        0x41..=0x5A => Key::Letter(vk as u8 as char),
        0x30..=0x39 => Key::Digit((vk - 0x30) as u8),
        0x70..=0x87 => Key::F((vk - 0x6F) as u8),
        0x2C => Key::PrintScreen,
        0x20 => Key::Space,
        0x2D => Key::Insert,
        0x24 => Key::Home,
        0x23 => Key::End,
        0x21 => Key::PageUp,
        0x22 => Key::PageDown,
        _ => return None,
    })
}

pub fn vk_for(key: sc_core::config::Key) -> u16 {
    use sc_core::config::Key;
    match key {
        Key::Letter(c) => c.to_ascii_uppercase() as u16,
        Key::Digit(d) => 0x30 + u16::from(d.min(9)),
        Key::F(n) => 0x6F + u16::from(n.clamp(1, 24)),
        Key::PrintScreen => 0x2C,
        Key::Space => 0x20,
        Key::Insert => 0x2D,
        Key::Home => 0x24,
        Key::End => 0x23,
        Key::PageUp => 0x21,
        Key::PageDown => 0x22,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sc_core::config::Key;

    #[test]
    fn key_codes() {
        assert_eq!(vk_for(Key::Letter('s')), 0x53);
        assert_eq!(vk_for(Key::Digit(0)), 0x30);
        assert_eq!(vk_for(Key::F(1)), 0x70);
        assert_eq!(vk_for(Key::F(12)), 0x7B);
        assert_eq!(vk_for(Key::PrintScreen), 0x2C);
        for k in [
            Key::Letter('Q'),
            Key::Digit(7),
            Key::F(24),
            Key::PrintScreen,
            Key::PageDown,
        ] {
            assert_eq!(key_for_vk(vk_for(k)), Some(k));
        }
        assert_eq!(key_for_vk(0x1B), None);
    }
}
