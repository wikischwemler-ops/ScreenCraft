//! Visible windows for selection by click (REQ-05).

use sc_core::geometry::Rect;

/// Visible window with its frame without shadow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowInfo {
    pub rect: Rect,
    pub title: String,
}

/// Topmost window at a point; the list is sorted from top to bottom.
pub fn window_at(windows: &[WindowInfo], x: i32, y: i32) -> Option<&WindowInfo> {
    windows.iter().find(|w| w.rect.contains(x, y))
}

#[cfg(windows)]
pub use imp::visible_windows;

#[cfg(windows)]
mod imp {
    use super::WindowInfo;
    use sc_core::geometry::Rect;
    use windows::Win32::{
        Foundation::{BOOL, HWND, LPARAM, RECT, TRUE},
        Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS},
        System::Threading::GetCurrentProcessId,
        UI::WindowsAndMessaging::{
            EnumWindows, GetClassNameW, GetWindowLongW, GetWindowTextW, GetWindowThreadProcessId,
            IsIconic, IsWindowVisible, GWL_EXSTYLE, WS_EX_TOOLWINDOW,
        },
    };

    struct Ctx {
        own_pid: u32,
        out: Vec<WindowInfo>,
    }

    /// Visible main windows of other programs in Z order (topmost first).
    pub fn visible_windows() -> Vec<WindowInfo> {
        unsafe extern "system" fn cb(hwnd: HWND, data: LPARAM) -> BOOL {
            // SAFETY: `data` points to the Ctx from `visible_windows`.
            let ctx = unsafe { &mut *(data.0 as *mut Ctx) };
            // SAFETY: `hwnd` comes from EnumWindows.
            if let Some(w) = unsafe { inspect(hwnd, ctx.own_pid) } {
                ctx.out.push(w);
            }
            TRUE
        }
        let mut ctx = Ctx {
            // SAFETY: simple Win32 call.
            own_pid: unsafe { GetCurrentProcessId() },
            out: Vec::new(),
        };
        // SAFETY: the callback accesses `ctx` only during the call.
        unsafe {
            let _ = EnumWindows(Some(cb), LPARAM(&mut ctx as *mut Ctx as isize));
        }
        ctx.out
    }

    unsafe fn inspect(hwnd: HWND, own_pid: u32) -> Option<WindowInfo> {
        // SAFETY: all calls only read properties of a valid window.
        unsafe {
            if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
                return None;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == own_pid {
                return None;
            }
            if GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0 {
                return None;
            }
            let mut cloaked = 0u32;
            let _ =
                DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&mut cloaked as *mut u32).cast(), 4);
            if cloaked != 0 {
                return None;
            }
            let mut class = [0u16; 64];
            let n = GetClassNameW(hwnd, &mut class).max(0) as usize;
            let class = String::from_utf16_lossy(&class[..n]);
            if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") {
                return None;
            }
            let mut r = RECT::default();
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                (&mut r as *mut RECT).cast(),
                std::mem::size_of::<RECT>() as u32,
            )
            .ok()?;
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            if w < 8 || h < 8 {
                return None;
            }
            let mut title = [0u16; 256];
            let n = GetWindowTextW(hwnd, &mut title).max(0) as usize;
            Some(WindowInfo {
                rect: Rect::new(r.left, r.top, w as u32, h as u32),
                title: String::from_utf16_lossy(&title[..n]),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topmost_window_wins() {
        let ws = [
            WindowInfo {
                rect: Rect::new(100, 100, 50, 50),
                title: "top".into(),
            },
            WindowInfo {
                rect: Rect::new(0, 0, 500, 500),
                title: "bottom".into(),
            },
        ];
        assert_eq!(window_at(&ws, 120, 120).unwrap().title, "top");
        assert_eq!(window_at(&ws, 10, 10).unwrap().title, "bottom");
        assert!(window_at(&ws, 900, 900).is_none());
    }

    #[cfg(windows)]
    #[test]
    fn window_list_runs() {
        // A desktop almost always has a window; this only checks that it does not crash.
        let ws = visible_windows();
        assert!(ws.iter().all(|w| w.rect.w >= 8 && w.rect.h >= 8));
    }
}
