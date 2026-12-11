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

#[cfg(windows)]
pub use imp::install;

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

    type Callback = Box<dyn Fn(u32) + Send>;

    struct State {
        bindings: Vec<Binding>,
        callback: Callback,
        /// Key of the last matched shortcut and when it was last seen (auto-repeat filter).
        held: Option<(u32, std::time::Instant)>,
        log: Option<std::fs::File>,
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

    fn log_line(st: &mut State, text: std::fmt::Arguments) {
        if let Some(f) = st.log.as_mut() {
            use std::io::Write;
            let ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            let _ = writeln!(f, "{ms} {text}");
        }
    }

    unsafe extern "system" fn proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 {
            let kb = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
            let msg = wparam.0 as u32;
            if let Ok(mut guard) = STATE.lock() {
                if let Some(st) = guard.as_mut() {
                    let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
                    let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
                    let watched = st.bindings.iter().any(|b| u32::from(b.vk) == kb.vkCode);
                    if watched && is_down {
                        let now = std::time::Instant::now();
                        if let Some((vk, last)) = st.held {
                            if vk == kb.vkCode && now.duration_since(last) < REPEAT_GAP {
                                st.held = Some((vk, now));
                                return LRESULT(1);
                            }
                        }
                        let ctrl = down(0x11);
                        let alt = down(0x12);
                        let shift = down(0x10);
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
                        log_line(
                            st,
                            format_args!(
                                "down vk={:#04x} scan={:#04x} flags={:#x} ctrl={ctrl} alt={alt} shift={shift} win={win} hit={:?}",
                                kb.vkCode, kb.scanCode, kb.flags.0, hit.map(|b| b.id)
                            ),
                        );
                        if let Some(b) = hit {
                            st.held = Some((kb.vkCode, now));
                            if b.win {
                                unsafe {
                                    keybd_event(0xE8, 0, KEYBD_EVENT_FLAGS(0), 0);
                                    keybd_event(0xE8, 0, KEYEVENTF_KEYUP, 0);
                                }
                            }
                            (st.callback)(b.id);
                            return LRESULT(1);
                        }
                    } else if watched && is_up {
                        log_line(st, format_args!("up   vk={:#04x}", kb.vkCode));
                        if st.held.is_some_and(|(vk, _)| vk == kb.vkCode) {
                            st.held = None;
                            return LRESULT(1);
                        }
                    }
                }
            }
        }
        unsafe { CallNextHookEx(HHOOK::default(), code, wparam, lparam) }
    }

    /// Windows silently removes a low-level hook that once answered too slowly
    /// (LowLevelHooksTimeout). Re-installing it regularly keeps the shortcut alive.
    const REHOOK_MS: u32 = 30_000;

    pub fn install(
        bindings: Vec<Binding>,
        callback: impl Fn(u32) + Send + 'static,
    ) -> anyhow::Result<()> {
        use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG};
        {
            let mut guard = STATE
                .lock()
                .map_err(|_| anyhow::anyhow!("hook state poisoned"))?;
            // SCREENCRAFT_KEYLOG=<file> writes every press of a shortcut key (diagnosis).
            let log = std::env::var_os("SCREENCRAFT_KEYLOG").and_then(|p| {
                std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(p)
                    .ok()
            });
            *guard = Some(State {
                bindings,
                callback: Box::new(callback),
                held: None,
                log,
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
                            if let Ok(h) = hook_now() {
                                let _ = UnhookWindowsHookEx(hook);
                                hook = h;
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
    }
}
