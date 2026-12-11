//! Windows-spezifische Teile von ScreenCraft (WP-08).
//!
//! Alle Koordinaten sind physische Bildschirmpixel. Der Prozess muss DPI-bewusst
//! sein, siehe `enable_dpi_awareness`.

use sc_core::geometry::Rect;

pub mod capture;
pub mod instance;
pub mod style;
pub mod windows_list;

/// Ein Bildschirm mit seiner Fläche in virtuellen Desktop-Koordinaten.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Monitor {
    pub rect: Rect,
    pub primary: bool,
    /// Skalierung (1.0 = 96 DPI).
    pub scale: f32,
}

pub use capture::capture_rect;
#[cfg(windows)]
pub use capture::{capture_rect_pair, cursor_pos, enable_dpi_awareness, monitor_at, monitors};
