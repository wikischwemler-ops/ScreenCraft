//! ScreenCraft – Bildschirmaufnahmen aufnehmen, annotieren und verwalten.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod editor;
mod icon;
mod icons;
mod integration;
mod jobs;
mod measure;
mod overlay;
mod theme;
mod widgets;
mod workspace_ui;

pub use eframe::egui;
use sc_platform::instance::{acquire, Instance};

fn main() -> eframe::Result<()> {
    measure::init();
    sc_platform::enable_dpi_awareness();

    let signal = match acquire("ScreenCraft") {
        Instance::First(s) => s,
        Instance::AlreadyRunning => return Ok(()),
    };
    let start_hidden = std::env::args().any(|a| a == "--hidden");

    // Die Wurzel ist ein unsichtbares Hilfsfenster. So läuft die Ereignisschleife weiter,
    // auch wenn Hauptfenster und Editoren geschlossen sind (REQ-01).
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ScreenCraft service")
            .with_inner_size([1.0, 1.0])
            .with_position([-32000.0, -32000.0])
            .with_decorations(false)
            .with_taskbar(false)
            .with_transparent(true)
            .with_resizable(false)
            .with_active(false),
        ..Default::default()
    };
    eframe::run_native(
        "ScreenCraft",
        options,
        Box::new(move |cc| Ok(Box::new(app::ScreenCraftApp::new(cc, signal, start_hidden)))),
    )
}
