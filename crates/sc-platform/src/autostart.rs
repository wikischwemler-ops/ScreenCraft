//! Start with Windows via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (B-03).
//! Only for the signed-in user, without administrator rights.

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE: &str = "ScreenCraft";

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Is ScreenCraft registered for autostart?
#[cfg(windows)]
pub fn is_enabled() -> bool {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_SZ};
    let (key, val) = (wide(RUN_KEY), wide(VALUE));
    let mut size = 0u32;
    // SAFETY: null-terminated strings; size query only.
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            PCWSTR(key.as_ptr()),
            PCWSTR(val.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
        .is_ok()
    }
}

/// Registers the running EXE with `--hidden` or removes the entry.
#[cfg(windows)]
pub fn set_enabled(on: bool) -> anyhow::Result<()> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyW, RegDeleteValueW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        REG_SZ,
    };
    let key_name = wide(RUN_KEY);
    let val = wide(VALUE);
    let mut key = HKEY::default();
    // SAFETY: the key is opened, written and closed again.
    unsafe {
        RegCreateKeyW(HKEY_CURRENT_USER, PCWSTR(key_name.as_ptr()), &mut key).ok()?;
        let result = if on {
            let exe = std::env::current_exe()?;
            let cmd = wide(&format!("\"{}\" --hidden", exe.display()));
            let bytes = std::slice::from_raw_parts(cmd.as_ptr().cast::<u8>(), cmd.len() * 2);
            RegSetValueExW(key, PCWSTR(val.as_ptr()), 0, REG_SZ, Some(bytes)).ok()
        } else {
            let r = RegDeleteValueW(key, PCWSTR(val.as_ptr()));
            if r.is_err() && r.0 != 2 {
                r.ok()
            } else {
                Ok(())
            }
        };
        let _ = RegCloseKey(key);
        result?;
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn is_enabled() -> bool {
    false
}

#[cfg(not(windows))]
pub fn set_enabled(_on: bool) -> anyhow::Result<()> {
    anyhow::bail!("only available on Windows")
}
