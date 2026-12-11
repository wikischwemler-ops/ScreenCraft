//! Bildschirmaufnahme über GDI (ADR-02).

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

/// Macht den Prozess DPI-bewusst, damit Koordinaten physische Pixel sind.
/// Schlägt still fehl, wenn das schon gesetzt ist.
#[cfg(windows)]
pub fn enable_dpi_awareness() {
    // SAFETY: einfacher Win32-Aufruf ohne Zeiger.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

/// Position des Mauszeigers.
#[cfg(windows)]
pub fn cursor_pos() -> (i32, i32) {
    let mut p = POINT::default();
    // SAFETY: `p` ist ein gültiger Ausgabepuffer.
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
    // SAFETY: `info` ist korrekt initialisiert, cbSize gesetzt.
    let ok = unsafe { GetMonitorInfoW(h, &mut info) };
    if !ok.as_bool() {
        return None;
    }
    let (mut dx, mut dy) = (96u32, 96u32);
    // SAFETY: Ausgabepuffer sind gültig; bei Fehler bleibt 96 DPI.
    let scale = match unsafe { GetDpiForMonitor(h, MDT_EFFECTIVE_DPI, &mut dx, &mut dy) } {
        Ok(()) if dx > 0 => dx as f32 / 96.0,
        _ => 1.0,
    };
    Some(Monitor {
        rect: rect_from(info.rcMonitor),
        primary: info.dwFlags & 1 == 1,
        scale,
    })
}

/// Alle Bildschirme.
#[cfg(windows)]
pub fn monitors() -> Vec<Monitor> {
    unsafe extern "system" fn cb(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
        // SAFETY: `data` zeigt auf den Vec aus `monitors`, der während des Aufrufs lebt.
        let out = unsafe { &mut *(data.0 as *mut Vec<Monitor>) };
        if let Some(m) = monitor_info(h) {
            out.push(m);
        }
        TRUE
    }
    let mut out: Vec<Monitor> = Vec::new();
    // SAFETY: Callback greift nur während des Aufrufs auf `out` zu.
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

/// Bildschirm, auf dem ein Punkt liegt (oder der nächstgelegene).
#[cfg(windows)]
pub fn monitor_at(x: i32, y: i32) -> Monitor {
    // SAFETY: einfacher Win32-Aufruf.
    let h = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    monitor_info(h).unwrap_or(Monitor {
        rect: Rect::new(0, 0, 1920, 1080),
        primary: true,
        scale: 1.0,
    })
}

/// Nimmt ein Rechteck des virtuellen Desktops auf, optional mit Mauszeiger.
#[cfg(windows)]
pub fn capture_rect(rect: Rect, with_cursor: bool) -> Result<RgbaImage> {
    let (plain, cursor) = capture_impl(rect, with_cursor)?;
    Ok(cursor.unwrap_or(plain))
}

/// Nimmt ein Rechteck einmal auf und liefert es ohne und mit Mauszeiger.
/// Nur ein Bildschirmzugriff; der Mauszeiger wird danach in eine Kopie gezeichnet.
#[cfg(windows)]
pub fn capture_rect_pair(rect: Rect) -> Result<(RgbaImage, RgbaImage)> {
    let (plain, cursor) = capture_impl(rect, true)?;
    let cursor = cursor.ok_or_else(|| anyhow::anyhow!("pointer image missing"))?;
    Ok((plain, cursor))
}

/// Liefert `(ohne Mauszeiger, mit Mauszeiger)`; Letzteres nur bei `with_cursor`.
#[cfg(windows)]
fn capture_impl(rect: Rect, with_cursor: bool) -> Result<(RgbaImage, Option<RgbaImage>)> {
    if rect.w == 0 || rect.h == 0 {
        bail!("empty region");
    }
    let (w, h) = (rect.w as i32, rect.h as i32);
    // SAFETY: Alle GDI-Handles werden in diesem Block angelegt und am Ende freigegeben.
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
        let cursor = if with_cursor && blt.is_ok() {
            SelectObject(mem, bmp);
            draw_cursor(mem, rect.x, rect.y);
            Some(read_bits(mem, bmp, old, rect))
        } else {
            None
        };
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem);
        ReleaseDC(HWND::default(), screen);
        blt?;
        Ok((plain?, cursor.transpose()?))
    }
}

/// Liest die Bitmap als RGBA. Wählt vorher `old` in den DC, wie GetDIBits es verlangt.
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
            biHeight: -h, // von oben nach unten
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut buf = vec![0u8; (w * h * 4) as usize];
    // SAFETY: `mem` und `bmp` sind gültig; der Puffer hat die passende Größe.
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
    // BGRA → RGBA, Alpha ist bei GDI undefiniert und wird deckend gesetzt.
    for px in buf.as_chunks_mut::<4>().0 {
        px.swap(0, 2);
        px[3] = 255;
    }
    RgbaImage::from_raw(rect.w, rect.h, buf).ok_or_else(|| anyhow::anyhow!("buffer size"))
}

/// Zeichnet den aktuellen Mauszeiger in einen Speicher-DC mit Ursprung `(ox, oy)`.
#[cfg(windows)]
unsafe fn draw_cursor(dc: HDC, ox: i32, oy: i32) {
    let mut ci = CURSORINFO {
        cbSize: std::mem::size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `ci` ist initialisiert, cbSize gesetzt.
    if unsafe { GetCursorInfo(&mut ci) }.is_err() || ci.flags != CURSOR_SHOWING {
        return;
    }
    let icon = HICON(ci.hCursor.0);
    let mut ii = ICONINFO::default();
    // SAFETY: `icon` stammt aus GetCursorInfo; die Bitmaps aus GetIconInfo werden freigegeben.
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
    fn hauptbildschirm_aufnehmen() {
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
    fn leerer_bereich_ist_fehler() {
        assert!(capture_rect(Rect::new(0, 0, 0, 10), false).is_err());
    }
}
