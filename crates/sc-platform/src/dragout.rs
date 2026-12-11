//! Dragging captures out of the library into other programs: a folder in Explorer,
//! the desktop, a mail or a browser page (e.g. an image search). Windows gets the
//! same file data object Explorer uses, so every target that accepts files from
//! Explorer accepts them from ScreenCraft too. Only copying is offered: the original
//! always stays in the library.

use std::path::PathBuf;

/// Starts a drag with the given files and returns when the user drops or cancels.
/// Returns true when a target accepted the files.
#[cfg(windows)]
pub fn drag_files(paths: &[PathBuf]) -> anyhow::Result<bool> {
    use anyhow::Context;
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
    use windows::Win32::Graphics::Gdi::ScreenToClient;
    use windows::Win32::System::Com::{CoTaskMemFree, IDataObject};
    use windows::Win32::System::Ole::{DROPEFFECT, DROPEFFECT_COPY};
    use windows::Win32::UI::Shell::Common::ITEMIDLIST;
    use windows::Win32::UI::Shell::{
        BHID_DataObject, IShellItemArray, SHCreateShellItemArrayFromIDLists, SHDoDragDrop,
        SHParseDisplayName,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, GetForegroundWindow, PostMessageW, WM_LBUTTONUP,
    };

    if paths.is_empty() {
        return Ok(false);
    }
    // SAFETY: plain shell calls on the UI thread (OLE is initialised there by the
    // window library); every PIDL is freed after the item array was built.
    unsafe {
        let mut pidls: Vec<*mut ITEMIDLIST> = Vec::with_capacity(paths.len());
        for p in paths {
            let mut pidl = std::ptr::null_mut();
            let name = HSTRING::from(p.as_os_str());
            SHParseDisplayName(PCWSTR(name.as_ptr()), None, &mut pidl, 0, None)
                .with_context(|| format!("{} not found", p.display()))?;
            pidls.push(pidl);
        }
        let consts: Vec<*const ITEMIDLIST> = pidls.iter().map(|p| *p as *const _).collect();
        let array: windows::core::Result<IShellItemArray> =
            SHCreateShellItemArrayFromIDLists(&consts);
        for p in &pidls {
            CoTaskMemFree(Some(*p as *const _));
        }
        let data: IDataObject = array?.BindToHandler(None, &BHID_DataObject)?;
        let hwnd = GetForegroundWindow();
        // no own drop source: the shell supplies the default one with drag image
        let effect = SHDoDragDrop(hwnd, &data, None, DROPEFFECT_COPY)?;
        // The drag loop swallowed the mouse release; give it back to the window, or
        // the library would think the button is still held.
        if hwnd != HWND::default() {
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = ScreenToClient(hwnd, &mut pt);
            let lp = ((pt.y as u16 as isize) << 16) | (pt.x as u16 as isize);
            let _ = PostMessageW(hwnd, WM_LBUTTONUP, WPARAM(0), LPARAM(lp));
        }
        Ok(effect.contains(DROPEFFECT_COPY) && effect != DROPEFFECT(0))
    }
}

#[cfg(not(windows))]
pub fn drag_files(_paths: &[PathBuf]) -> anyhow::Result<bool> {
    Ok(false)
}
