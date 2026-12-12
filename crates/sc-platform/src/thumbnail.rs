//! Thumbnails from the Windows shell, as Explorer shows them (used for videos).

use std::path::Path;

/// Thumbnail of a file in at most `size` × `size` pixels as RGBA, from the shell's
/// thumbnail handlers (a frame for videos). `None` when Windows has none.
#[cfg(windows)]
pub fn shell_thumbnail(path: &Path, size: u32) -> Option<(u32, u32, Vec<u8>)> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HGDIOBJ,
    };
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
    use windows::Win32::UI::Shell::{
        IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK,
    };

    // the shell parses only backslashes ("C:/x" is rejected)
    let path = std::path::PathBuf::from(path.as_os_str().to_string_lossy().replace('/', "\\"));
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: COM is initialised for this thread; every handle is released below.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).ok()?;
        let side = size.min(1024) as i32;
        let hbmp = factory
            .GetImage(SIZE { cx: side, cy: side }, SIIGBF_BIGGERSIZEOK)
            .ok()?;
        let obj = HGDIOBJ(hbmp.0);
        let mut bm = BITMAP::default();
        let got = GetObjectW(
            obj,
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bm as *mut BITMAP as *mut _),
        );
        let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
        if got == 0 || w <= 0 || h <= 0 {
            let _ = DeleteObject(obj);
            return None;
        }
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                // negative: rows from top to bottom
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut buf = vec![0u8; (w * h * 4) as usize];
        let dc = CreateCompatibleDC(None);
        let rows = GetDIBits(
            dc,
            hbmp,
            0,
            h as u32,
            Some(buf.as_mut_ptr() as *mut _),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(dc);
        let _ = DeleteObject(obj);
        if rows == 0 {
            return None;
        }
        // BGRA to RGBA; thumbnails without alpha come with alpha 0
        let opaque = buf.as_chunks::<4>().0.iter().all(|p| p[3] == 0);
        for p in buf.as_chunks_mut::<4>().0 {
            p.swap(0, 2);
            if opaque {
                p[3] = 255;
            }
        }
        Some((w as u32, h as u32, buf))
    }
}

#[cfg(not(windows))]
pub fn shell_thumbnail(_path: &Path, _size: u32) -> Option<(u32, u32, Vec<u8>)> {
    None
}
