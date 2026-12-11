//! Messpunkte für die Leistungsziele (siehe docs/project/performance.md).
//!
//! Nur aktiv, wenn die Umgebungsvariable `SCREENCRAFT_MEASURE` auf eine Datei zeigt.
//! Jede Zeile: `<Ereignis>\t<Millisekunden>`.

use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();
static FILE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();

/// Zeitpunkt des Prozessstarts merken; so früh wie möglich in `main` aufrufen.
pub fn init() {
    START.get_or_init(Instant::now);
    FILE.get_or_init(|| {
        let path = std::env::var_os("SCREENCRAFT_MEASURE")?;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()
            .map(Mutex::new)
    });
}

pub fn enabled() -> bool {
    FILE.get().is_some_and(Option::is_some)
}

/// Millisekunden seit Prozessstart.
pub fn since_start() -> f64 {
    START
        .get()
        .map_or(0.0, |s| s.elapsed().as_secs_f64() * 1000.0)
}

/// Schreibt einen Messwert.
pub fn record(event: &str, ms: f64) {
    if let Some(Some(f)) = FILE.get() {
        if let Ok(mut f) = f.lock() {
            let _ = writeln!(f, "{event}\t{ms:.2}");
        }
    }
}
