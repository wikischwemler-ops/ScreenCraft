//! Measurement points for the performance targets (see docs/project/performance.md).
//!
//! Only active if the environment variable `SCREENCRAFT_MEASURE` points to a file.
//! Each line: `<event>\t<milliseconds>`.

use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();
static FILE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();

/// Remembers the process start time; call as early as possible in `main`.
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

/// Milliseconds since process start.
pub fn since_start() -> f64 {
    START
        .get()
        .map_or(0.0, |s| s.elapsed().as_secs_f64() * 1000.0)
}

/// Writes a measurement.
pub fn record(event: &str, ms: f64) {
    if let Some(Some(f)) = FILE.get() {
        if let Ok(mut f) = f.lock() {
            let _ = writeln!(f, "{event}\t{ms:.2}");
        }
    }
}
