//! Windows-specific parts of ScreenCraft (WP-08).
//!
//! All coordinates are physical screen pixels. The process must be DPI-aware,
//! see `enable_dpi_awareness`.

use sc_core::geometry::Rect;

pub mod autostart;
pub mod capture;
pub mod dragout;
pub mod hotkeys;
pub mod instance;
pub mod print;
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
#[cfg(windows)]
pub use capture::{
    capture_rect_pair, cursor_pos, enable_dpi_awareness, foreground_is_foreign, left_button_down,
    monitor_at, monitors,
};
