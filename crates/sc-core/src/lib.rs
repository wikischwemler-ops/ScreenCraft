//! ScreenCraft domain logic.
//!
//! This crate knows neither the UI nor the Windows API. Everything here can be
//! checked by unit tests.

pub mod config;
pub mod document;
pub mod export;
pub mod geometry;
pub mod history;
pub mod htmldoc;
pub mod naming;
pub mod qr;
pub mod render;
pub mod stitch;
pub mod subtitles;
pub mod update;
pub mod video;
pub mod workspace;

pub use image::RgbaImage;
