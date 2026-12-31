//! Window frames in ScreenCraft style on Windows 11: title bar in the colour
//! of the UI (light or dark) and rounded corners.

use std::sync::atomic::{AtomicBool, Ordering};

static DARK: AtomicBool = AtomicBool::new(false);

/// Title prefix of the capture overlay windows; they get no frame and no rounding.
pub const OVERLAY_TITLE: &str = "ScreenCraft – Capture";

/// DWM value for "no border colour".
#[cfg(windows)]
const DWMWA_COLOR_NONE: u32 = 0xFFFF_FFFE;

/// Applies the style to all visible windows of this process. Cheap, may run often.
#[cfg(windows)]
pub fn style_own_windows(dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
    use windows::Win32::{
        Foundation::{BOOL, HWND, LPARAM, TRUE},
        Graphics::Dwm::{
            DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR,
            DWMWA_TRANSITIONS_FORCEDISABLED, DWMWA_USE_IMMERSIVE_DARK_MODE,
            DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND,
        },
        System::Threading::GetCurrentProcessId,
        UI::WindowsAndMessaging::{
            EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
        },
    };

    unsafe extern "system" fn cb(hwnd: HWND, own: LPARAM) -> BOOL {
        let mut pid = 0u32;
        // SAFETY: `hwnd` comes from EnumWindows; all attributes are plain values.
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid as isize != own.0 || !IsWindowVisible(hwnd).as_bool() {
                return TRUE;
            }
            let set = |attr, v: u32| {
                let _ = DwmSetWindowAttribute(hwnd, attr, (&v as *const u32).cast(), 4);
            };
            // no fade animation: a hidden window must be gone at once, or it shows up
            // half transparent in the capture
            set(DWMWA_TRANSITIONS_FORCEDISABLED, 1);
            let mut buf = [0u16; 64];
            let n = GetWindowTextW(hwnd, &mut buf).max(0) as usize;
            if String::from_utf16_lossy(&buf[..n]).starts_with(OVERLAY_TITLE) {
                // the capture overlay must cover the monitor edge to edge: square
                // corners and no frame line
                set(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND.0 as u32);
                set(DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE);
                return TRUE;
            }
            // COLORREF is 0x00BBGGRR; colour of the side panel
            if DARK.load(Ordering::Relaxed) {
                set(DWMWA_USE_IMMERSIVE_DARK_MODE, 1);
                set(DWMWA_CAPTION_COLOR, 0x0021_1E1E);
                set(DWMWA_BORDER_COLOR, 0x0042_3C3C);
                set(DWMWA_TEXT_COLOR, 0x00EE_ECEC);
            } else {
                set(DWMWA_USE_IMMERSIVE_DARK_MODE, 0);
                set(DWMWA_CAPTION_COLOR, 0x00FA_F8F8);
                set(DWMWA_BORDER_COLOR, 0x00E4_DEDC);
                set(DWMWA_TEXT_COLOR, 0x0024_201E);
            }
            set(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND.0 as u32);
        }
        TRUE
    }
    // SAFETY: the callback only reads the passed value.
    unsafe {
        let own = GetCurrentProcessId() as isize;
        let _ = EnumWindows(Some(cb), LPARAM(own));
    }
}

#[cfg(not(windows))]
pub fn style_own_windows(dark: bool) {
    DARK.store(dark, Ordering::Relaxed);
}

/// Current icon for the taskbar and Alt+Tab; 0 = none, Windows then takes the one in the EXE.
#[cfg(windows)]
static ICON: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

/// Uses these RGBA pixels as the large icon of all windows of this process from now on.
#[cfg(windows)]
pub fn set_taskbar_icon(rgba: &[u8], size: u32) {
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateIconFromResourceEx, DestroyIcon, GetSystemMetrics, HICON, LR_DEFAULTCOLOR, SM_CXICON,
    };
    // SAFETY: plain query.
    let wanted = unsafe { GetSystemMetrics(SM_CXICON) }.max(16) as u32;
    let Some(img) = image::RgbaImage::from_raw(size, size, rgba.to_vec()) else {
        return;
    };
    let img = image::imageops::resize(&img, wanted, wanted, image::imageops::FilterType::Lanczos3);
    let mut png = std::io::Cursor::new(Vec::new());
    if img.write_to(&mut png, image::ImageFormat::Png).is_err() {
        return;
    }
    // SAFETY: Windows copies the PNG; the old icon is destroyed after no window uses it.
    unsafe {
        let made = CreateIconFromResourceEx(
            png.get_ref(),
            true,
            0x0003_0000,
            wanted as i32,
            wanted as i32,
            LR_DEFAULTCOLOR,
        );
        let Ok(icon) = made else { return };
        let old = ICON.swap(icon.0 as isize, Ordering::Relaxed);
        taskbar_icon_own_windows();
        if old != 0 {
            let _ = DestroyIcon(HICON(old as *mut _));
        }
    }
}

/// Gives the icon to windows of this thread that do not have it yet. Cheap, runs every picture.
#[cfg(windows)]
pub fn taskbar_icon_own_windows() {
    use windows::Win32::{
        Foundation::{BOOL, HWND, LPARAM, TRUE, WPARAM},
        System::Threading::GetCurrentThreadId,
        UI::WindowsAndMessaging::{
            EnumThreadWindows, SendMessageW, ICON_BIG, WM_GETICON, WM_SETICON,
        },
    };
    unsafe extern "system" fn cb(hwnd: HWND, icon: LPARAM) -> BOOL {
        let big = WPARAM(ICON_BIG as usize);
        // SAFETY: a window of this thread; the icon lives until all windows have the next one.
        unsafe {
            if SendMessageW(hwnd, WM_GETICON, big, LPARAM(0)).0 != icon.0 {
                SendMessageW(hwnd, WM_SETICON, big, icon);
            }
        }
        TRUE
    }
    let icon = ICON.load(Ordering::Relaxed);
    if icon != 0 {
        // SAFETY: the callback only uses the passed handle.
        unsafe {
            let _ = EnumThreadWindows(GetCurrentThreadId(), Some(cb), LPARAM(icon));
        }
    }
}

#[cfg(not(windows))]
pub fn set_taskbar_icon(_rgba: &[u8], _size: u32) {}

#[cfg(not(windows))]
pub fn taskbar_icon_own_windows() {}

/// Title prefix of the windows shown while a video is recorded.
pub const RECORDING_TITLE: &str = "ScreenCraft – Recording";

/// Keeps the recording windows of this process out of screen copies
/// (`WDA_EXCLUDEFROMCAPTURE`), so they never end up in the video.
#[cfg(windows)]
pub fn exclude_recording_windows() {
    use windows::Win32::{
        Foundation::{BOOL, HWND, LPARAM, TRUE},
        System::Threading::GetCurrentProcessId,
        UI::WindowsAndMessaging::{
            EnumWindows, GetWindowDisplayAffinity, GetWindowTextW, GetWindowThreadProcessId,
            SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE,
        },
    };
    unsafe extern "system" fn cb(hwnd: HWND, own: LPARAM) -> BOOL {
        let mut pid = 0u32;
        // SAFETY: `hwnd` comes from EnumWindows.
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid as isize != own.0 {
                return TRUE;
            }
            let mut buf = [0u16; 64];
            let n = GetWindowTextW(hwnd, &mut buf).max(0) as usize;
            let title = String::from_utf16_lossy(&buf[..n]);
            if title.starts_with(RECORDING_TITLE) && title.ends_with(" frame") {
                frame_shape(hwnd);
            }
            if title.starts_with(RECORDING_TITLE) {
                let mut cur = 0u32;
                let _ = GetWindowDisplayAffinity(hwnd, &mut cur);
                if cur != WDA_EXCLUDEFROMCAPTURE.0 {
                    let _ = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE);
                }
            }
        }
        TRUE
    }
    // SAFETY: the callback only reads the passed value.
    unsafe {
        let own = GetCurrentProcessId() as isize;
        let _ = EnumWindows(Some(cb), LPARAM(own));
    }
}

/// Cuts the window down to a 2-pixel border, so the inside is not covered at all:
/// what is recorded stays visible and clicks and drags reach the windows below.
#[cfg(windows)]
fn frame_shape(hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::Graphics::Gdi::{
        CombineRgn, CreateRectRgn, DeleteObject, GetWindowRgnBox, SetWindowRgn, RGN_DIFF,
    };
    use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
    const T: i32 = 2;
    // SAFETY: GDI regions are created, combined and handed to the window, which owns
    // the outer one afterwards; the inner one is deleted here.
    unsafe {
        let mut wr = RECT::default();
        if GetWindowRect(hwnd, &mut wr).is_err() {
            return;
        }
        let (w, h) = (wr.right - wr.left, wr.bottom - wr.top);
        if w <= 2 * T || h <= 2 * T {
            return;
        }
        let mut b = RECT::default();
        let kind = GetWindowRgnBox(hwnd, &mut b);
        if kind.0 != 0 && b.right - b.left == w && b.bottom - b.top == h {
            return; // already shaped for this size
        }
        let outer = CreateRectRgn(0, 0, w, h);
        let inner = CreateRectRgn(T, T, w - T, h - T);
        CombineRgn(outer, outer, inner, RGN_DIFF);
        let _ = DeleteObject(inner);
        SetWindowRgn(hwnd, outer, true);
    }
}

#[cfg(not(windows))]
pub fn exclude_recording_windows() {}
