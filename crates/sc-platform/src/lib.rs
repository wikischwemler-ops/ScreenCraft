//! Windows-specific parts of ScreenCraft (WP-08).
//!
//! All coordinates are physical screen pixels. The process must be DPI-aware,
//! see `enable_dpi_awareness`.

use sc_core::geometry::Rect;

pub mod autostart;
pub mod capture;
pub mod dragout;
pub mod front;
pub mod hotkeys;
pub mod http;
pub mod instance;
pub mod mouse_guard;
pub mod print;
pub mod priority;
#[cfg(windows)]
pub mod shortcut;
pub mod style;
pub mod thumbnail;
pub mod tray_pin;
pub mod video;
pub mod windows_list;

/// A monitor with its area in virtual desktop coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Monitor {
    pub rect: Rect,
    /// Work area without the taskbar.
    pub work: Rect,
    pub primary: bool,
    /// Scaling (1.0 = 96 DPI).
    pub scale: f32,
}

pub use capture::capture_rect;

/// "Animation effects" is on in the Windows settings.
#[cfg(windows)]
pub fn animations() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    };
    let mut on = windows::Win32::Foundation::BOOL(1);
    let _ = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some(std::ptr::from_mut(&mut on).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    on.as_bool()
}

#[cfg(not(windows))]
pub fn animations() -> bool {
    true
}

/// Ctrl, Shift and Alt as Windows sees them right now. egui does not always get
/// the modifier state in windows shown as viewports of a hidden root window.
#[cfg(windows)]
pub fn held_modifiers() -> (bool, bool, bool) {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyState;
    let down = |vk: i32| (unsafe { GetKeyState(vk) } as u16 & 0x8000) != 0;
    (down(0x11), down(0x10), down(0x12))
}

#[cfg(not(windows))]
pub fn held_modifiers() -> (bool, bool, bool) {
    (false, false, false)
}
#[cfg(windows)]
pub use capture::{
    capture_rect_pair, cursor_pos, enable_dpi_awareness, foreground_is_foreign, left_button_down,
    monitor_at, monitors,
};
