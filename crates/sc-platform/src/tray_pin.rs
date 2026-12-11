//! Keep the notification area icon visible (B-04).
//!
//! Windows 11 stores every new notification area icon under
//! `HKCU\Control Panel\NotifyIconSettings\<id>` and hides it in the overflow
//! while `IsPromoted` is missing. Like the reference product, we set the value to 1 once.
//! If the user has hidden the icon themselves (`IsPromoted = 0`), it stays that way.

#[cfg(windows)]
const ROOT: &str = r"Control Panel\NotifyIconSettings";

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Finds the entry of the running EXE and shows the icon.
/// Returns `true` if an entry was found (set or already decided).
#[cfg(windows)]
pub fn pin_own_icon() -> bool {
    use windows::core::{PCWSTR, PWSTR};
    use windows::Win32::System::Registry::{
        RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
        HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE, REG_DWORD, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
    };
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let exe = exe.to_string_lossy().to_lowercase();
    let root_name = wide(ROOT);
    let path_val = wide("ExecutablePath");
    let promoted_val = wide("IsPromoted");
    let mut root = HKEY::default();
    // SAFETY: all buffers are valid and null-terminated; keys are closed.
    unsafe {
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(root_name.as_ptr()),
            0,
            KEY_READ,
            &mut root,
        )
        .is_err()
        {
            return false;
        }
        let mut found = false;
        let mut index = 0u32;
        loop {
            let mut name = [0u16; 256];
            let mut len = name.len() as u32;
            if RegEnumKeyExW(
                root,
                index,
                PWSTR(name.as_mut_ptr()),
                &mut len,
                None,
                PWSTR::null(),
                None,
                None,
            )
            .is_err()
            {
                break;
            }
            index += 1;
            let mut buf = [0u16; 1024];
            let mut size = (buf.len() * 2) as u32;
            let ok = RegGetValueW(
                root,
                PCWSTR(name.as_ptr()),
                PCWSTR(path_val.as_ptr()),
                RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr().cast()),
                Some(&mut size),
            )
            .is_ok();
            if !ok {
                continue;
            }
            let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            if String::from_utf16_lossy(&buf[..n]).to_lowercase() != exe {
                continue;
            }
            found = true;
            let mut current = 0u32;
            let mut dsize = 4u32;
            let decided = RegGetValueW(
                root,
                PCWSTR(name.as_ptr()),
                PCWSTR(promoted_val.as_ptr()),
                RRF_RT_REG_DWORD,
                None,
                Some((&mut current as *mut u32).cast()),
                Some(&mut dsize),
            )
            .is_ok();
            if decided {
                continue;
            }
            let mut sub = HKEY::default();
            if RegOpenKeyExW(root, PCWSTR(name.as_ptr()), 0, KEY_SET_VALUE, &mut sub).is_ok() {
                let one = 1u32.to_le_bytes();
                let _ =
                    RegSetValueExW(sub, PCWSTR(promoted_val.as_ptr()), 0, REG_DWORD, Some(&one));
                let _ = RegCloseKey(sub);
            }
        }
        let _ = RegCloseKey(root);
        found
    }
}

#[cfg(not(windows))]
pub fn pin_own_icon() -> bool {
    false
}
