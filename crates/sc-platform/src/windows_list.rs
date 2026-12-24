//! Visible windows for selection by click (REQ-05).

use sc_core::geometry::Rect;

/// Visible window with its frame without shadow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowInfo {
    pub rect: Rect,
    pub title: String,
    /// Window handle as a number (0 in tests).
    pub id: isize,
}

/// Which window the user sees at each point of the desktop, taken once when the
/// screen is frozen. Windows keeps shell surfaces (Start menu, search, jump
/// lists, notifications), menus and system boxes in Z orders that the window
/// list does not reflect; asking Windows point by point what is on top
/// (`WindowFromPoint`) finds all of them the same way.
#[derive(Debug, Clone, Default)]
pub struct WindowMap {
    /// Windows in Z order (topmost first), plus those only found by sight.
    pub windows: Vec<WindowInfo>,
    x0: i32,
    y0: i32,
    step: i32,
    cols: i32,
    rows: i32,
    /// Index + 1 into `windows` of the window seen at each grid point, 0 = none.
    cells: Vec<u16>,
}

impl WindowMap {
    /// Map with only a window list (no grid), e.g. for tests.
    pub fn from_list(windows: Vec<WindowInfo>) -> Self {
        Self {
            windows,
            ..Self::default()
        }
    }

    fn cell(&self, cx: i32, cy: i32) -> Option<usize> {
        if cx < 0 || cy < 0 || cx >= self.cols || cy >= self.rows {
            return None;
        }
        match self.cells.get((cy * self.cols + cx) as usize) {
            Some(&v) if v > 0 => Some(v as usize - 1),
            _ => None,
        }
    }

    /// The window under a point as the user saw it.
    pub fn at(&self, x: i32, y: i32) -> Option<&WindowInfo> {
        if self.step > 0 {
            let cx = (x - self.x0 + self.step / 2).div_euclid(self.step);
            let cy = (y - self.y0 + self.step / 2).div_euclid(self.step);
            // the nearest grid point first, then its neighbours; near an edge the
            // nearest point may lie on the window below
            if let Some(i) = self.cell(cx, cy) {
                if self.windows[i].rect.contains(x, y) {
                    return Some(&self.windows[i]);
                }
            }
            let mut best: Option<&WindowInfo> = None;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if let Some(i) = self.cell(cx + dx, cy + dy) {
                        let w = &self.windows[i];
                        let area = |w: &WindowInfo| u64::from(w.rect.w) * u64::from(w.rect.h);
                        if w.rect.contains(x, y) && best.is_none_or(|b| area(w) < area(b)) {
                            best = Some(w);
                        }
                    }
                }
            }
            if best.is_some() {
                return best;
            }
        }
        window_at(&self.windows, x, y)
    }
}

/// Topmost window at a point; the list is sorted from top to bottom.
pub fn window_at(windows: &[WindowInfo], x: i32, y: i32) -> Option<&WindowInfo> {
    windows.iter().find(|w| w.rect.contains(x, y))
}

#[cfg(windows)]
pub use imp::{visible_windows, window_map, window_map_within};

#[cfg(not(windows))]
pub fn window_map(_desk: Rect) -> WindowMap {
    WindowMap::default()
}

#[cfg(not(windows))]
pub fn window_map_within(_desk: Rect, _budget: std::time::Duration) -> (WindowMap, bool) {
    (WindowMap::default(), true)
}

/// Grid point that was not looked at before the time was up.
const UNSEEN: u16 = u16::MAX;

/// Distances of the grid points in the passes over the desktop, coarse to fine.
const PASSES: [i32; 4] = [8, 4, 2, 1];

/// Grid points in the order in which they are looked at: first a few spread over
/// the whole desktop, then the ones between them, so that a map that has to stop
/// early still knows something about every place.
fn grid_order(cols: i32, rows: i32) -> impl Iterator<Item = (i32, i32)> {
    PASSES.into_iter().flat_map(move |s| {
        (0..rows).step_by(s as usize).flat_map(move |cy| {
            (0..cols)
                .step_by(s as usize)
                .filter(move |cx| s == PASSES[0] || cx % (2 * s) != 0 || cy % (2 * s) != 0)
                .map(move |cx| (cx, cy))
        })
    })
}

/// Gives points that were not looked at the window of the nearest coarser point.
fn fill_unseen(cells: &mut [u16], cols: i32, rows: i32) {
    for cy in 0..rows {
        for cx in 0..cols {
            let i = (cy * cols + cx) as usize;
            if cells[i] == UNSEEN {
                cells[i] = PASSES
                    .iter()
                    .rev()
                    .map(|s| cells[((cy / s * s) * cols + cx / s * s) as usize])
                    .find(|v| *v != UNSEEN)
                    .unwrap_or(0);
            }
        }
    }
}

#[cfg(windows)]
mod imp {
    use super::WindowInfo;
    use sc_core::geometry::Rect;
    use std::time::{Duration, Instant};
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
        /// (window band, window); a higher band lies above band 1 of normal windows
        out: Vec<(u32, WindowInfo)>,
    }

    /// Popup windows that are tool windows but show what a user wants to capture:
    /// menus (classic and Windows 11) and the notification area overflow.
    const POPUP_CLASSES: &[&str] = &[
        "#32768",
        "Xaml_WindowedPopupClass",
        "Microsoft.UI.Content.PopupWindowSiteBridge",
        "TopLevelWindowForOverflowXamlIsland",
        "NotifyIconOverflowWindow",
    ];

    /// Z band of a window (`GetWindowBand`, not documented). Start menu, search,
    /// notification centre and similar shell windows lie in bands above 1, above
    /// every normal window, but `EnumWindows` lists them further down.
    fn band(hwnd: HWND) -> u32 {
        use windows::core::s;
        use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
        type GetWindowBand = unsafe extern "system" fn(HWND, *mut u32) -> BOOL;
        static FUNC: std::sync::OnceLock<Option<GetWindowBand>> = std::sync::OnceLock::new();
        let f = FUNC.get_or_init(|| {
            // SAFETY: user32 is always loaded; the signature matches the export.
            unsafe {
                let m = GetModuleHandleW(windows::core::w!("user32.dll")).ok()?;
                GetProcAddress(m, s!("GetWindowBand"))
                    .map(|p| std::mem::transmute::<_, GetWindowBand>(p))
            }
        });
        let mut b = 1u32;
        if let Some(f) = f {
            // SAFETY: valid window handle and out pointer.
            if !unsafe { f(hwnd, &mut b) }.as_bool() {
                b = 1;
            }
        }
        b
    }

    /// Visible main windows of other programs in Z order (topmost first).
    pub fn visible_windows() -> Vec<WindowInfo> {
        unsafe extern "system" fn cb(hwnd: HWND, data: LPARAM) -> BOOL {
            // SAFETY: `data` points to the Ctx from `visible_windows`.
            let ctx = unsafe { &mut *(data.0 as *mut Ctx) };
            // SAFETY: `hwnd` comes from EnumWindows.
            if let Some(w) = unsafe { inspect(hwnd, ctx.own_pid, false) } {
                ctx.out.push((band(hwnd), w));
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
        // higher bands first, the order within a band stays (stable sort)
        ctx.out.sort_by_key(|e| std::cmp::Reverse(e.0));
        ctx.out.into_iter().map(|(_, w)| w).collect()
    }

    /// `seen`: the window was found under a point, so it is shown to the user
    /// even if it is a tool window.
    unsafe fn inspect(hwnd: HWND, own_pid: u32, seen: bool) -> Option<WindowInfo> {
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
            let mut class = [0u16; 64];
            let n = GetClassNameW(hwnd, &mut class).max(0) as usize;
            let class = String::from_utf16_lossy(&class[..n]);
            let popup = POPUP_CLASSES.contains(&class.as_str());
            if !popup && !seen && GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0
            {
                return None;
            }
            let mut cloaked = 0u32;
            let _ =
                DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&mut cloaked as *mut u32).cast(), 4);
            if cloaked != 0 {
                return None;
            }
            if matches!(class.as_str(), "Progman" | "WorkerW") {
                return None;
            }
            // the taskbar only where it is seen under the pointer, as a strip of its own
            if !seen && matches!(class.as_str(), "Shell_TrayWnd" | "Shell_SecondaryTrayWnd") {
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
                id: hwnd.0 as isize,
            })
        }
    }

    /// Smallest part of a window that counts as a target of its own.
    const MIN_PART: u32 = 48;

    /// The innermost child window at `hit` (or one of its parents below `root`)
    /// that is big enough to be worth capturing, clipped to the outer window.
    unsafe fn child_part(hit: HWND, root: HWND, outer: Rect) -> Option<WindowInfo> {
        use windows::Win32::UI::WindowsAndMessaging::{GetAncestor, GetWindowRect, GA_PARENT};
        // SAFETY: plain window queries on valid handles.
        unsafe {
            let mut h = hit;
            while !h.0.is_null() && h != root {
                let mut r = RECT::default();
                if IsWindowVisible(h).as_bool() && GetWindowRect(h, &mut r).is_ok() {
                    let rect = Rect::new(
                        r.left,
                        r.top,
                        (r.right - r.left).max(0) as u32,
                        (r.bottom - r.top).max(0) as u32,
                    );
                    if let Some(rect) = rect.intersect(&outer) {
                        let whole = u64::from(outer.w) * u64::from(outer.h);
                        let part = u64::from(rect.w) * u64::from(rect.h);
                        // nearly the whole window: that is the window itself
                        if rect.w >= MIN_PART && rect.h >= MIN_PART && part * 100 < whole * 95 {
                            let mut title = [0u16; 256];
                            let n = GetWindowTextW(h, &mut title).max(0) as usize;
                            return Some(WindowInfo {
                                rect,
                                title: String::from_utf16_lossy(&title[..n]),
                                id: h.0 as isize,
                            });
                        }
                    }
                }
                h = GetAncestor(h, GA_PARENT);
            }
            None
        }
    }

    /// Grid spacing of the point test in pixels.
    const STEP: i32 = 16;

    /// Window list plus, for a grid over `desk`, the window on top at each point.
    pub fn window_map(desk: Rect) -> super::WindowMap {
        map_until(desk, None).0
    }

    /// Like [`window_map`], but back after about `budget` with what is known by then
    /// (`false`: not everything was looked at). On a busy PC the tens of thousands of
    /// questions to Windows can take seconds, and capture mode must not wait for them.
    pub fn window_map_within(desk: Rect, budget: Duration) -> (super::WindowMap, bool) {
        let until = Instant::now() + budget;
        let (tx, rx) = std::sync::mpsc::channel();
        // on a thread of its own: a single question that hangs is left behind
        let started = std::thread::Builder::new()
            .name("screencraft-window-map".into())
            .spawn(move || {
                crate::priority::set_current(crate::priority::Priority::High);
                let _ = tx.send(map_until(desk, Some(until)));
            });
        if started.is_err() {
            return (super::WindowMap::default(), false);
        }
        rx.recv_timeout(budget * 2).unwrap_or_default()
    }

    fn map_until(desk: Rect, until: Option<Instant>) -> (super::WindowMap, bool) {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::UI::WindowsAndMessaging::{GetAncestor, WindowFromPoint, GA_ROOT};
        let mut windows = visible_windows();
        // SAFETY: simple Win32 call.
        let own_pid = unsafe { GetCurrentProcessId() };
        let cols = (desk.w as i32 + STEP - 1) / STEP + 1;
        let rows = (desk.h as i32 + STEP - 1) / STEP + 1;
        let mut cells = vec![super::UNSEEN; (cols * rows) as usize];
        let mut complete = true;
        let mut last: (isize, u16) = (0, 0);
        // value per window under a point, so each is inspected once
        let mut known: std::collections::HashMap<isize, u16> = std::collections::HashMap::new();
        {
            for (n, (cx, cy)) in super::grid_order(cols, rows).enumerate() {
                if n % 32 == 0 && until.is_some_and(|t| Instant::now() >= t) {
                    complete = false;
                    break;
                }
                let pt = POINT {
                    x: (desk.x + cx * STEP).min(desk.right() - 1),
                    y: (desk.y + cy * STEP).min(desk.bottom() - 1),
                };
                // SAFETY: plain window queries.
                let (hit, root) = unsafe {
                    let h = WindowFromPoint(pt);
                    if h.0.is_null() {
                        cells[(cy * cols + cx) as usize] = 0;
                        continue;
                    }
                    let r = GetAncestor(h, GA_ROOT);
                    (h, if r.0.is_null() { h } else { r })
                };
                let hid = hit.0 as isize;
                let v = if hid == last.0 {
                    last.1
                } else if let Some(&v) = known.get(&hid) {
                    last = (hid, v);
                    v
                } else {
                    let id = root.0 as isize;
                    let mut v = match windows.iter().position(|w| w.id == id) {
                        Some(i) => i as u16 + 1,
                        // SAFETY: `root` is a valid window handle.
                        None => match unsafe { inspect(root, own_pid, true) } {
                            Some(w) if windows.len() < u16::MAX as usize - 1 => {
                                windows.push(w);
                                windows.len() as u16
                            }
                            _ => 0,
                        },
                    };
                    // a part of the window of its own (browser page, side pane,
                    // list): that part is the target, the title bar keeps the whole
                    if v > 0 && hit != root {
                        let outer = windows[v as usize - 1].rect;
                        // SAFETY: both are valid window handles.
                        if let Some(w) = unsafe { child_part(hit, root, outer) } {
                            match windows.iter().position(|x| x.id == w.id) {
                                Some(i) => v = i as u16 + 1,
                                None if windows.len() < u16::MAX as usize - 1 => {
                                    windows.push(w);
                                    v = windows.len() as u16;
                                }
                                None => {}
                            }
                        }
                    }
                    known.insert(hid, v);
                    last = (hid, v);
                    v
                };
                cells[(cy * cols + cx) as usize] = v;
            }
        }
        super::fill_unseen(&mut cells, cols, rows);
        let map = super::WindowMap {
            windows,
            x0: desk.x,
            y0: desk.y,
            step: STEP,
            cols,
            rows,
            cells,
        };
        (map, complete)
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
                id: 1,
            },
            WindowInfo {
                rect: Rect::new(0, 0, 500, 500),
                title: "bottom".into(),
                id: 2,
            },
        ];
        assert_eq!(window_at(&ws, 120, 120).unwrap().title, "top");
        assert_eq!(window_at(&ws, 10, 10).unwrap().title, "bottom");
        assert!(window_at(&ws, 900, 900).is_none());
    }

    #[test]
    fn map_without_grid_uses_the_list() {
        let m = WindowMap::from_list(vec![WindowInfo {
            rect: Rect::new(0, 0, 10, 10),
            title: "a".into(),
            id: 1,
        }]);
        assert_eq!(m.at(5, 5).unwrap().title, "a");
        assert!(m.at(50, 50).is_none());
    }

    #[test]
    fn grid_order_visits_every_point_once() {
        for (cols, rows) in [(1, 1), (7, 3), (33, 18), (361, 76)] {
            let mut seen = vec![0; (cols * rows) as usize];
            for (x, y) in grid_order(cols, rows) {
                seen[(y * cols + x) as usize] += 1;
            }
            assert!(seen.iter().all(|n| *n == 1), "{cols} x {rows}");
        }
    }

    #[test]
    fn a_stopped_map_still_knows_every_place() {
        let (cols, rows) = (33, 18);
        let mut cells = vec![UNSEEN; (cols * rows) as usize];
        // only the coarsest pass was done: left half window 1, right half window 2
        for (x, y) in grid_order(cols, rows).take(5 * 3) {
            cells[(y * cols + x) as usize] = if x < 16 { 1 } else { 2 };
        }
        fill_unseen(&mut cells, cols, rows);
        for y in 0..rows {
            for x in 0..cols {
                let want = if x < 16 { 1 } else { 2 };
                assert_eq!(cells[(y * cols + x) as usize], want, "{x}, {y}");
            }
        }
        // nothing seen at all: no window, never an invalid number
        let mut none = vec![UNSEEN; 12];
        fill_unseen(&mut none, 4, 3);
        assert!(none.iter().all(|v| *v == 0));
    }

    #[cfg(windows)]
    #[test]
    fn window_map_keeps_to_its_time() {
        let desk = Rect::new(0, 0, 20_000, 20_000);
        let t = std::time::Instant::now();
        let (m, complete) = window_map_within(desk, std::time::Duration::from_millis(50));
        assert!(!complete);
        assert!(t.elapsed().as_millis() < 1000, "{:?}", t.elapsed());
        assert!(m.cells.iter().all(|&c| (c as usize) <= m.windows.len()));
    }

    #[cfg(windows)]
    #[test]
    fn window_map_runs() {
        let desk = Rect::new(0, 0, 400, 300);
        let t = std::time::Instant::now();
        let m = window_map(desk);
        // whatever is on screen: every grid hit must name a listed window
        assert!(m.cells.iter().all(|&c| (c as usize) <= m.windows.len()));
        assert!(t.elapsed().as_secs() < 5);
    }

    #[cfg(windows)]
    #[test]
    fn window_list_runs() {
        // A desktop almost always has a window; this only checks that it does not crash.
        let ws = visible_windows();
        assert!(ws.iter().all(|w| w.rect.w >= 8 && w.rect.h >= 8));
    }
}
