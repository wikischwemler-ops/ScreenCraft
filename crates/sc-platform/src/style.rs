//! Fensterrahmen im ScreenCraft-Stil unter Windows 11: dunkle Titelleiste in der
//! Farbe der Oberfläche und abgerundete Ecken.

/// Wendet den Stil auf alle sichtbaren Fenster dieses Prozesses an. Billig, darf öfter laufen.
#[cfg(windows)]
pub fn style_own_windows() {
    use windows::Win32::{
        Foundation::{BOOL, HWND, LPARAM, TRUE},
        Graphics::Dwm::{
            DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR,
            DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
        },
        System::Threading::GetCurrentProcessId,
        UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible},
    };

    unsafe extern "system" fn cb(hwnd: HWND, own: LPARAM) -> BOOL {
        let mut pid = 0u32;
        // SAFETY: `hwnd` kommt von EnumWindows; alle Attribute sind einfache Werte.
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid as isize != own.0 || !IsWindowVisible(hwnd).as_bool() {
                return TRUE;
            }
            let set = |attr, v: u32| {
                let _ = DwmSetWindowAttribute(hwnd, attr, (&v as *const u32).cast(), 4);
            };
            set(DWMWA_USE_IMMERSIVE_DARK_MODE, 1);
            // COLORREF ist 0x00BBGGRR; Farbe der Seitenleiste
            set(DWMWA_CAPTION_COLOR, 0x001D_1613);
            set(DWMWA_BORDER_COLOR, 0x003E_302A);
            set(DWMWA_TEXT_COLOR, 0x00F2_EBE8);
            set(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND.0 as u32);
        }
        TRUE
    }
    // SAFETY: Callback liest nur den übergebenen Wert.
    unsafe {
        let own = GetCurrentProcessId() as isize;
        let _ = EnumWindows(Some(cb), LPARAM(own));
    }
}

#[cfg(not(windows))]
pub fn style_own_windows() {}
