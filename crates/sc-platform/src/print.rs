//! Printing an image with the Windows "Print Pictures" dialog.

use std::path::Path;

/// Opens the Windows print dialog for an image file (the shell's "print" verb):
/// printer, paper size, layout and number of copies are chosen there.
#[cfg(windows)]
pub fn print_file(path: &Path) -> anyhow::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{w, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: both strings are NUL-terminated and live for the call.
    let r = unsafe {
        ShellExecuteW(
            None,
            w!("print"),
            PCWSTR(wide.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        )
    };
    // values up to 32 are errors
    if r.0 as isize <= 32 {
        anyhow::bail!(
            "Windows could not open the print dialog (code {})",
            r.0 as isize
        );
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn print_file(_path: &Path) -> anyhow::Result<()> {
    anyhow::bail!("printing is only available on Windows")
}
