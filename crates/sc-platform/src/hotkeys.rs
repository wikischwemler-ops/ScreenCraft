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
            Input::KeyboardAndMouse::{keybd_event, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP},
            WindowsAndMessaging::{
                CallNextHookEx, SetWindowsHookExW, HHOOK, KBDLLHOOKSTRUCT, WH_KEYBOARD_LL,
                WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
            },
        },
    };

    type Callback = Box<dyn Fn(u32) + Send>;

    struct State {
        bindings: Vec<Binding>,
        callback: Callback,
        /// Key currently held and swallowed by us (against key repeat).
        held: Option<u32>,
        /// Held modifier keys, tracked from the key events.
        /// `GetAsyncKeyState` is not reliable inside the hook.
        mods: Vec<u32>,
    }

    const CTRL: [u32; 3] = [0x11, 0xA2, 0xA3];
    const ALT: [u32; 3] = [0x12, 0xA4, 0xA5];
    const SHIFT: [u32; 3] = [0x10, 0xA0, 0xA1];
    const WIN: [u32; 2] = [0x5B, 0x5C];

    fn is_mod(vk: u32) -> bool {
        CTRL.contains(&vk) || ALT.contains(&vk) || SHIFT.contains(&vk) || WIN.contains(&vk)
    }

    static STATE: Mutex<Option<State>> = Mutex::new(None);

    unsafe extern "system" fn proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 {
            // SAFETY: with WH_KEYBOARD_LL, lparam points to a KBDLLHOOKSTRUCT.
            let kb = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
            let msg = wparam.0 as u32;
            if let Ok(mut guard) = STATE.lock() {
                if let Some(st) = guard.as_mut() {
                    let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
                    if is_mod(kb.vkCode) {
                        st.mods.retain(|&m| m != kb.vkCode);
                        if is_down {
                            st.mods.push(kb.vkCode);
                        }
                    } else if is_down {
                        if st.held == Some(kb.vkCode) {
                            return LRESULT(1);
                        }
                        let any = |set: &[u32]| st.mods.iter().any(|m| set.contains(m));
                        let (ctrl, alt, shift, win) =
                            (any(&CTRL), any(&ALT), any(&SHIFT), any(&WIN));
                        let hit = st.bindings.iter().find(|b| {
                            u32::from(b.vk) == kb.vkCode
                                && b.ctrl == ctrl
                                && b.alt == alt
                                && b.shift == shift
                                && b.win == win
                        });
                        if let Some(b) = hit {
                            st.held = Some(kb.vkCode);
                            if b.win {
                                // Send an unassigned key so that releasing Win
                                // does not open the Start menu.
                                // SAFETY: simple Win32 call.
                                unsafe {
                                    keybd_event(0xE8, 0, KEYBD_EVENT_FLAGS(0), 0);
                                    keybd_event(0xE8, 0, KEYEVENTF_KEYUP, 0);
                                }
                            }
                            (st.callback)(b.id);
                            return LRESULT(1);
                        }
                    } else if (msg == WM_KEYUP || msg == WM_SYSKEYUP) && st.held == Some(kb.vkCode)
                    {
                        st.held = None;
                        return LRESULT(1);
                    }
                }
            }
        }
        // SAFETY: passing on to the next hook procedure.
        unsafe { CallNextHookEx(HHOOK::default(), code, wparam, lparam) }
    }

    /// Installs the hook on its own thread with its own message loop.
    /// Windows calls a low-level hook only while its thread pumps
    /// messages; on the UI thread keys were lost while it
    /// was starting or painting.
    pub fn install(
        bindings: Vec<Binding>,
        callback: impl Fn(u32) + Send + 'static,
    ) -> anyhow::Result<()> {
        use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG};
        {
            let mut guard = STATE
                .lock()
                .map_err(|_| anyhow::anyhow!("hook state poisoned"))?;
            *guard = Some(State {
                bindings,
                callback: Box::new(callback),
                held: None,
                mods: Vec::new(),
            });
        }
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<(), String>>();
        std::thread::Builder::new()
            .name("screencraft-hotkeys".into())
            .spawn(move || {
                // SAFETY: the hook procedure is a static function; module handle of the process.
                let hook = unsafe {
                    GetModuleHandleW(None)
                        .and_then(|m| SetWindowsHookExW(WH_KEYBOARD_LL, Some(proc), m, 0))
                };
                match hook {
                    Ok(_) => {
                        let _ = ready_tx.send(Ok(()));
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(e.to_string()));
                        return;
                    }
                }
                let mut msg = MSG::default();
                // SAFETY: simple message loop; the hook stays active until the process ends.
                unsafe {
                    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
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
