//! Screen capture via GDI (ADR-02).

use crate::Monitor;
use anyhow::{bail, Result};
use image::RgbaImage;
use sc_core::geometry::Rect;

#[cfg(windows)]
use windows::Win32::{
    Foundation::{BOOL, HWND, LPARAM, POINT, RECT, TRUE},
    Graphics::Gdi::{
        BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
        EnumDisplayMonitors, GetDC, GetDIBits, GetMonitorInfoW, MonitorFromPoint, ReleaseDC,
        SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS, HBRUSH,
        HDC, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST, ROP_CODE, SRCCOPY,
    },
    UI::{
        HiDpi::{
            GetDpiForMonitor, SetProcessDpiAwarenessContext,
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, MDT_EFFECTIVE_DPI,
        },
        WindowsAndMessaging::{
            DrawIconEx, GetCursorInfo, GetCursorPos, GetIconInfo, CURSORINFO, CURSOR_SHOWING,
            DI_NORMAL, HICON, ICONINFO,
        },
    },
};

/// Makes the process DPI-aware so that coordinates are physical pixels.
/// Fails silently if this is already set.
#[cfg(windows)]
pub fn enable_dpi_awareness() {
    // SAFETY: simple Win32 call without pointers.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

/// True while the left mouse button is held (also on the title bar of a window).
#[cfg(windows)]
pub fn left_button_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    // SAFETY: simple Win32 call without pointers.
    (unsafe { GetAsyncKeyState(0x01) } as u16 & 0x8000) != 0
}

/// True when the active window belongs to another program (desktop, taskbar, other app).
#[cfg(windows)]
pub fn foreground_is_foreign() -> bool {
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    // SAFETY: plain Win32 queries; `pid` is a valid output buffer.
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        pid != 0 && pid != GetCurrentProcessId()
    }
}

/// Position of the mouse pointer.
#[cfg(windows)]
pub fn cursor_pos() -> (i32, i32) {
    let mut p = POINT::default();
    // SAFETY: `p` is a valid output buffer.
    unsafe {
        let _ = GetCursorPos(&mut p);
    }
    (p.x, p.y)
}

#[cfg(windows)]
fn rect_from(r: RECT) -> Rect {
    Rect::new(
        r.left,
        r.top,
        (r.right - r.left).max(0) as u32,
        (r.bottom - r.top).max(0) as u32,
    )
}

#[cfg(windows)]
fn monitor_info(h: HMONITOR) -> Option<Monitor> {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is correctly initialized, cbSize set.
    let ok = unsafe { GetMonitorInfoW(h, &mut info) };
    if !ok.as_bool() {
        return None;
    }
    let (mut dx, mut dy) = (96u32, 96u32);
    // SAFETY: output buffers are valid; on error 96 DPI remains.
    let scale = match unsafe { GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) } {
        Ok(()) if dx > 0 => dx as f32 / 96.0,
        _ => 1.0,
    };
    Some(Monitor {
        rect: rect_from(info.rcMonitor),
        work: rect_from(info.rcWork),
        primary: info.dwFlags & 1 == 1,
        scale,
    })
}

/// All monitors.
#[cfg(windows)]
pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn cb(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        // SAFETY: `data` points to the Vec from `monitors`, which lives during the call.
        let out = unsafe { &mut *(data.0 as *mut Vec<Monitor>) };
        if let Some(m) = monitor_info(h) {
            out.push(m);
        }
        TRUE
    }
    let mut out: Vec<Monitor> = Vec::new();
    // SAFETY: the callback accesses `out` only during the call.
    unsafe {
        let _ = EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(cb),
            LPARAM(&mut out as *mut Vec<Monitor> as isize),
        );
    }
    out
}

/// Monitor containing a point (or the nearest one).
#[cfg(windows)]
pub fn monitor_at(x: i32, y: i32) -> Monitor {
    // SAFETY: simple Win32 call.
    let h = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    monitor_info(h).unwrap_or(Monitor {
        rect: Rect::new(0, 0, 1920, 1080),
        work: Rect::new(0, 0, 1920, 1040),
        primary: true,
        scale: 1.0,
    })
}

/// Captures a rectangle of the virtual desktop, optionally with the mouse pointer.
#[cfg(windows)]
pub fn capture_rect(rect: Rect, with_cursor: bool) -> Result<RgbaImage> {
    let (plain, cursor) = capture_impl(rect, with_cursor)?;
    Ok(cursor.unwrap_or(plain))
}

/// Captures a rectangle once and returns it without and with the mouse pointer.
/// Only one screen access; the mouse pointer is then drawn into a copy.
#[cfg(windows)]
pub fn capture_rect_pair(rect: Rect) -> Result<(RgbaImage, RgbaImage)> {
    let (plain, cursor) = capture_impl(rect, true)?;
    let cursor = cursor.ok_or_else(|| anyhow::anyhow!("pointer image missing"))?;
    Ok((plain, cursor))
}

/// Returns `(without pointer, with pointer)`; the latter only with `with_cursor`.
#[cfg(windows)]
fn capture_impl(rect: Rect, with_cursor: bool) -> Result<(RgbaImage, Option<RgbaImage>)> {
    if rect.w == 0 || rect.h == 0 {
        bail!("empty region");
    }
    let (w, h) = (rect.w as i32, rect.h as i32);
    // SAFETY: All GDI handles are created in this block and released at the end.
    unsafe {
        let screen = GetDC(HWND::default());
        if screen.is_invalid() {
            bail!("Screen device context not available");
        }
        let mem = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(mem, bmp);
        let rop = ROP_CODE(SRCCOPY.0 | CAPTUREBLT.0);
        let blt = BitBlt(mem, 0, 0, w, h, screen, rect.x, rect.y, rop);
        let plain = read_bits(mem, bmp, old, rect);
        let cursor = match &plain {
            Ok(plain) if with_cursor && blt.is_ok() => {
                SelectObject(mem, bmp);
                Some(with_pointer(screen, mem, rect, plain))
            }
            _ => None,
        };
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem);
        ReleaseDC(HWND::default(), screen);
        blt?;
        Ok((plain?, cursor.transpose()?))
    }
}

/// Largest distance of the pointer image from its hot spot (big accessibility pointers).
#[cfg(windows)]
const POINTER_REACH: i32 = 256;

/// Copy of `plain` with the mouse pointer. Only the part around the pointer is
/// drawn and read again: reading all monitors twice took too long on a busy PC.
#[cfg(windows)]
unsafe fn with_pointer(screen: HDC, mem: HDC, rect: Rect, plain: &RgbaImage) -> Result<RgbaImage> {
    let mut out = plain.clone();
    let (cx, cy) = cursor_pos();
    let size = POINTER_REACH as u32 * 2;
    let around = Rect::new(cx - POINTER_REACH, cy - POINTER_REACH, size, size);
    let Some(part) = around.intersect(&rect) else {
        return Ok(out);
    };
    // SAFETY: `screen` and `mem` are valid; the handles made here are released here.
    let img = unsafe {
        let (w, h) = (part.w as i32, part.h as i32);
        let small = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(small, bmp);
        let (x, y) = (part.x - rect.x, part.y - rect.y);
        let blt = BitBlt(small, 0, 0, w, h, mem, x, y, SRCCOPY);
        draw_cursor(small, part.x, part.y);
        let img = read_bits(small, bmp, old, part);
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(small);
        blt?;
        img?
    };
    let (x, y) = (part.x - rect.x, part.y - rect.y);
    image::imageops::replace(&mut out, &img, i64::from(x), i64::from(y));
    Ok(out)
}

/// Reads the bitmap as RGBA. First selects `old` into the DC, as GetDIBits requires.
#[cfg(windows)]
unsafe fn read_bits(
    mem: HDC,
    bmp: windows::Win32::Graphics::Gdi::HBITMAP,
    old: windows::Win32::Graphics::Gdi::HGDIOBJ,
    rect: Rect,
) -> Result<RgbaImage> {
    let (w, h) = (rect.w as i32, rect.h as i32);
    let mut bi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h, // top-down
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut buf = vec![0u8; (w * h * 4) as usize];
    // SAFETY: `mem` and `bmp` are valid; the buffer has the matching size.
    let lines = unsafe {
        SelectObject(mem, old);
        GetDIBits(
            mem,
            bmp,
            0,
            h as u32,
            Some(buf.as_mut_ptr().cast()),
            &mut bi,
            DIB_RGB_COLORS,
        )
    };
    if lines != h {
        bail!("Image data incomplete ({lines} of {h} lines)");
    }
    // BGRA → RGBA, alpha is undefined with GDI and is set to opaque.
    for px in buf.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
        px[3] = 255;
    }
    RgbaImage::from_raw(rect.w, rect.h, buf).ok_or_else(|| anyhow::anyhow!("buffer size"))
}

/// Draws the current mouse pointer into a memory DC with origin `(ox, oy)`.
#[cfg(windows)]
pub(crate) unsafe fn draw_cursor(dc: HDC, ox: i32, oy: i32) {
    let mut ci = CURSORINFO {
        cbSize: std::mem::size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `ci` is initialized, cbSize set.
    if unsafe { GetCursorInfo(&mut ci) }.is_err() || ci.flags != CURSOR_SHOWING {
        return;
    }
    let icon = HICON(ci.hCursor.0);
    let mut ii = ICONINFO::default();
    // SAFETY: `icon` comes from GetCursorInfo; the bitmaps from GetIconInfo are released.
    unsafe {
        let (hx, hy) = if GetIconInfo(icon, &mut ii).is_ok() {
            let hs = (ii.xHotspot as i32, ii.yHotspot as i32);
            if !ii.hbmMask.is_invalid() {
                let _ = DeleteObject(ii.hbmMask);
            }
            if !ii.hbmColor.is_invalid() {
                let _ = DeleteObject(ii.hbmColor);
            }
            hs
        } else {
            (0, 0)
        };
        let _ = DrawIconEx(
            dc,
            ci.ptScreenPos.x - ox - hx,
            ci.ptScreenPos.y - oy - hy,
            icon,
            0,
            0,
            0,
            HBRUSH::default(),
            DI_NORMAL,
        );
    }
}

#[cfg(not(windows))]
pub fn capture_rect(_rect: Rect, _with_cursor: bool) -> Result<RgbaImage> {
    bail!("Screen capture is only available on Windows")
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn capture_primary_monitor() {
        enable_dpi_awareness();
        let ms = monitors();
        assert!(!ms.is_empty());
        let m = ms.iter().find(|m| m.primary).unwrap_or(&ms[0]);
        let small = Rect::new(m.rect.x, m.rect.y, 64.min(m.rect.w), 48.min(m.rect.h));
        let img = capture_rect(small, true).unwrap();
        assert_eq!(img.dimensions(), (small.w, small.h));
        assert!(img.pixels().all(|p| p.0[3] == 255));
        let (cx, cy) = cursor_pos();
        let at = monitor_at(cx, cy);
        assert!(at.rect.w > 0);
    }

    #[test]
    fn empty_region_is_error() {
        assert!(capture_rect(Rect::new(0, 0, 0, 10), false).is_err());
    }
}
