//! Hintergrundarbeiten, damit der UI-Thread nie auf Datei- oder Zwischenablagezugriffe wartet.

use crate::app::Event;
use crate::egui;
use image::RgbaImage;
use std::path::PathBuf;
use std::sync::mpsc::Sender;

/// Ergebnis einer Hintergrundarbeit.
#[derive(Default)]
pub struct JobResult {
    pub message: String,
    pub error: bool,
    pub refresh: bool,
    pub select: Option<PathBuf>,
    pub show_main: bool,
    pub qr: Option<Vec<String>>,
}

impl JobResult {
    pub fn ok(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            ..Default::default()
        }
    }

    pub fn err(e: impl std::fmt::Display) -> Self {
        Self {
            message: format!("Error: {e:#}"),
            error: true,
            ..Default::default()
        }
    }

    pub fn refreshed(mut self) -> Self {
        self.refresh = true;
        self
    }
}

/// Startet `work` in einem eigenen Thread und meldet das Ergebnis über den Ereigniskanal.
pub fn spawn<F>(tx: &Sender<Event>, ctx: &egui::Context, work: F)
where
    F: FnOnce() -> JobResult + Send + 'static,
{
    let tx = tx.clone();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let result = work();
        let _ = tx.send(Event::Job(result));
        ctx.request_repaint();
    });
}

/// Legt ein Bild in die Zwischenablage.
pub fn copy_image(img: &RgbaImage) -> anyhow::Result<()> {
    let mut cb = arboard::Clipboard::new()?;
    cb.set_image(arboard::ImageData {
        width: img.width() as usize,
        height: img.height() as usize,
        bytes: std::borrow::Cow::Borrowed(img.as_raw()),
    })?;
    Ok(())
}

/// Legt Text in die Zwischenablage.
pub fn copy_text(text: &str) -> anyhow::Result<()> {
    arboard::Clipboard::new()?.set_text(text.to_owned())?;
    Ok(())
}

/// Liest ein Bild aus der Zwischenablage.
pub fn paste_image() -> anyhow::Result<RgbaImage> {
    let data = arboard::Clipboard::new()?.get_image()?;
    RgbaImage::from_raw(
        data.width as u32,
        data.height as u32,
        data.bytes.into_owned(),
    )
    .ok_or_else(|| anyhow::anyhow!("The image on the clipboard has an unexpected format"))
}
