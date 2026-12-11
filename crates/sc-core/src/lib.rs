//! Domänenlogik von ScreenCraft.
//!
//! Dieses Crate kennt weder die Oberfläche noch die Windows-API. Alles hier ist
//! per Unit-Test prüfbar.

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
pub mod workspace;

pub use image::RgbaImage;
