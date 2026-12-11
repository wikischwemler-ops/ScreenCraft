//! Sichtbare Fenster für die Auswahl per Klick (REQ-05).

use sc_core::geometry::Rect;

/// Sichtbares Fenster mit seinem Rahmen ohne Schatten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowInfo {
    pub rect: Rect,
    pub title: String,
}

/// Oberstes Fenster an einem Punkt; die Liste ist von oben nach unten sortiert.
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

    /// Sichtbare Hauptfenster anderer Programme in Z-Reihenfolge (oberstes zuerst).
    pub fn visible_windows() -> Vec<WindowInfo> {
        unsafe extern "system" fn cb(hwnd: HWND, data: LPARAM) -> BOOL {
            // SAFETY: `data` zeigt auf den Ctx aus `visible_windows`.
            let ctx = unsafe { &mut *(data.0 as *mut Ctx) };
            // SAFETY: `hwnd` kommt von EnumWindows.
            if let Some(w) = unsafe { inspect(hwnd, ctx.own_pid) } {
                ctx.out.push(w);
            }
            TRUE
        }
        let mut ctx = Ctx {
            // SAFETY: einfacher Win32-Aufruf.
            own_pid: unsafe { GetCurrentProcessId() },
            out: Vec::new(),
        };
        // SAFETY: Callback greift nur während des Aufrufs auf `ctx` zu.
        unsafe {
            let _ = EnumWindows(Some(cb), LPARAM(&mut ctx as *mut Ctx as isize));
        }
        ctx.out
    }

    unsafe fn inspect(hwnd: HWND, own_pid: u32) -> Option<WindowInfo> {
        // SAFETY: alle Aufrufe lesen nur Eigenschaften eines gültigen Fensters.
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
    fn oberstes_fenster_gewinnt() {
        let ws = [
            WindowInfo {
                rect: Rect::new(100, 100, 50, 50),
                title: "oben".into(),
            },
            WindowInfo {
                rect: Rect::new(0, 0, 500, 500),
                title: "unten".into(),
            },
        ];
        assert_eq!(window_at(&ws, 120, 120).unwrap().title, "oben");
        assert_eq!(window_at(&ws, 10, 10).unwrap().title, "unten");
        assert!(window_at(&ws, 900, 900).is_none());
    }

    #[cfg(windows)]
    #[test]
    fn fensterliste_laeuft() {
        // Auf einem Desktop gibt es fast immer ein Fenster; geprüft wird nur, dass es nicht abstürzt.
        let ws = visible_windows();
        assert!(ws.iter().all(|w| w.rect.w >= 8 && w.rect.h >= 8));
    }
}
