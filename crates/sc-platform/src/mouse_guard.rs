//! Mouse clicks on windows that lie above the capture overlay.
//!
//! Windows error boxes ("System error", shown by csrss) stay above every
//! window of a normal program, also above the capture overlay. A click on such
//! a box would reach its buttons and close it. While capture mode is open, a
//! low-level mouse hook takes left and right clicks on windows of other
//! processes away from them and hands them to the overlay instead.

/// A click taken away from another window, in desktop pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Click {
    LeftDown(i32, i32),
    LeftUp(i32, i32),
    Right(i32, i32),
}

#[cfg(windows)]
pub use imp::{start, stop, take};

#[cfg(not(windows))]
pub fn start() {}
#[cfg(not(windows))]
pub fn stop() {}
#[cfg(not(windows))]
pub fn take() -> Vec<Click> {
    Vec::new()
}

#[cfg(windows)]
mod imp {
    use super::Click;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::Mutex;
    use windows::Win32::{
        Foundation::{LPARAM, LRESULT, POINT, WPARAM},
        System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentProcessId},
        UI::WindowsAndMessaging::{
            CallNextHookEx, DispatchMessageW, GetAncestor, GetMessageW, GetWindowThreadProcessId,
            PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WindowFromPoint, GA_ROOT,
            HHOOK, MSG, MSLLHOOKSTRUCT, WH_MOUSE_LL, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_QUIT,
            WM_RBUTTONDOWN, WM_RBUTTONUP,
        },
    };

    static CLICKS: Mutex<Vec<Click>> = Mutex::new(Vec::new());
    /// Thread id of the hook thread, 0 when not running.
    static THREAD: AtomicU32 = AtomicU32::new(0);
    /// A left button press was taken: its release is taken too, wherever it is.
    static LEFT_TAKEN: AtomicBool = AtomicBool::new(false);
    static RIGHT_TAKEN: AtomicBool = AtomicBool::new(false);

    fn foreign_at(pt: POINT) -> bool {
        // SAFETY: plain window queries.
        unsafe {
            let hwnd = WindowFromPoint(pt);
            if hwnd.0.is_null() {
                return false;
            }
            let root = GetAncestor(hwnd, GA_ROOT);
            let mut pid = 0u32;
            GetWindowThreadProcessId(if root.0.is_null() { hwnd } else { root }, Some(&mut pid));
            pid != GetCurrentProcessId()
        }
    }

    fn push(c: Click) {
        if let Ok(mut v) = CLICKS.lock() {
            v.push(c);
        }
    }

    unsafe extern "system" fn proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code >= 0 {
            // SAFETY: for WH_MOUSE_LL, lparam points to an MSLLHOOKSTRUCT.
            let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
            let (x, y) = (info.pt.x, info.pt.y);
            let taken = match wparam.0 as u32 {
                WM_LBUTTONDOWN if foreign_at(info.pt) => {
                    LEFT_TAKEN.store(true, Ordering::SeqCst);
                    push(Click::LeftDown(x, y));
                    true
                }
                WM_LBUTTONUP if LEFT_TAKEN.swap(false, Ordering::SeqCst) => {
                    push(Click::LeftUp(x, y));
                    true
                }
                WM_RBUTTONDOWN if foreign_at(info.pt) => {
                    RIGHT_TAKEN.store(true, Ordering::SeqCst);
                    push(Click::Right(x, y));
                    true
                }
                WM_RBUTTONUP => RIGHT_TAKEN.swap(false, Ordering::SeqCst),
                _ => false,
            };
            if taken {
                return LRESULT(1);
            }
        }
        // SAFETY: passes the event on unchanged.
        unsafe { CallNextHookEx(HHOOK::default(), code, wparam, lparam) }
    }

    /// Starts taking clicks on foreign windows (no effect if already running).
    pub fn start() {
        if THREAD.load(Ordering::SeqCst) != 0 {
            return;
        }
        if let Ok(mut v) = CLICKS.lock() {
            v.clear();
        }
        LEFT_TAKEN.store(false, Ordering::SeqCst);
        RIGHT_TAKEN.store(false, Ordering::SeqCst);
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let spawned = std::thread::Builder::new()
            .name("screencraft-mouse-guard".into())
            .spawn(move || {
                // SAFETY: hook procedure is a static function; the hook is removed
                // on the same thread before it ends.
                unsafe {
                    THREAD.store(
                        windows::Win32::System::Threading::GetCurrentThreadId(),
                        Ordering::SeqCst,
                    );
                    let hook = GetModuleHandleW(None)
                        .and_then(|m| SetWindowsHookExW(WH_MOUSE_LL, Some(proc), m, 0));
                    let _ = tx.send(());
                    let Ok(hook) = hook else {
                        THREAD.store(0, Ordering::SeqCst);
                        return;
                    };
                    let mut msg = MSG::default();
                    while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                        DispatchMessageW(&msg);
                    }
                    let _ = UnhookWindowsHookEx(hook);
                    THREAD.store(0, Ordering::SeqCst);
                }
            });
        if spawned.is_ok() {
            let _ = rx.recv_timeout(std::time::Duration::from_secs(1));
        }
    }

    /// Stops taking clicks.
    pub fn stop() {
        let id = THREAD.load(Ordering::SeqCst);
        if id != 0 {
            // SAFETY: posting WM_QUIT to the hook thread ends its message loop.
            unsafe {
                let _ = PostThreadMessageW(id, WM_QUIT, WPARAM(0), LPARAM(0));
            }
        }
    }

    /// Clicks taken since the last call.
    pub fn take() -> Vec<Click> {
        CLICKS
            .lock()
            .map(|mut v| std::mem::take(&mut *v))
            .unwrap_or_default()
    }
}
