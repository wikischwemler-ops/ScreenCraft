//! ScreenCraft – capture, annotate and manage screenshots.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod about_ui;
mod app;
mod editor;
mod editor_place;
mod icon;
mod icons;
mod integration;
mod jobs;
#[cfg(test)]
mod layout_audit;
mod measure;
mod overlay;
mod palette;
mod player_ui;
mod recording;
mod settings_ui;
mod theme;
mod updater;
mod video_setup;
mod widgets;
mod workspace_ui;

pub use eframe::egui;
use sc_platform::instance::{acquire, Instance};

fn main() -> eframe::Result<()> {
    // Helper call for the installer build: write the program icon as .ico.
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--write-icon") {
        if let Some(path) = args.get(i + 1) {
            if let Err(e) = icon::write_ico(std::path::Path::new(path)) {
                eprintln!("{e:#}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    // The program has no console: note the place of a crash in the local log.
    std::panic::set_hook(Box::new(|info| {
        sc_platform::hotkeys::diag(format_args!(
            "crash in {}: {info}",
            env!("CARGO_PKG_VERSION")
        ));
        use std::io::Write;
        let _ = writeln!(std::io::stderr(), "{info}");
    }));
    measure::init();
    sc_platform::enable_dpi_awareness();
    sc_platform::priority::set_current(sc_platform::priority::Priority::Raised);

    // SCREENCRAFT_INSTANCE lets a test build run next to the installed app.
    let instance = std::env::var("SCREENCRAFT_INSTANCE").unwrap_or_else(|_| "ScreenCraft".into());
    let signal = match acquire(&instance) {
        Instance::First(s) => s,
        Instance::AlreadyRunning => return Ok(()),
    };
    // Like the reference product, ScreenCraft runs in the background. The main window appears
    // only with --show or on the very first start (see App::new).
    let open_settings = std::env::args().any(|a| a == "--settings");
    let start_hidden = !open_settings && !std::env::args().any(|a| a == "--show");

    // The root is an invisible helper window. This keeps the event loop running
    // even when the main window and editors are closed (REQ-01).
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ScreenCraft service")
            .with_inner_size([1.0, 1.0])
            .with_position([-32000.0, -32000.0])
            .with_decorations(false)
            .with_taskbar(false)
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: icon::rgba(64),
                width: 64,
                height: 64,
            }))
            .with_transparent(true)
            .with_resizable(false)
            .with_active(false),
        ..Default::default()
    };
    eframe::run_native(
        "ScreenCraft",
        options,
        Box::new(move |cc| {
            Ok(Box::new(app::ScreenCraftApp::new(
                cc,
                signal,
                start_hidden,
                open_settings,
            )))
        }),
    )
}
