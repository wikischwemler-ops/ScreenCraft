//! Ersatz für `webbrowser::open` (siehe Cargo.toml und ADR-06).

use std::io::{Error, ErrorKind, Result};

/// Öffnet eine http- oder https-Adresse im Standardbrowser.
pub fn open(url: &str) -> Result<()> {
    let lower = url.trim().to_ascii_lowercase();
    if !(lower.starts_with("https://") || lower.starts_with("http://")) || url.contains(char::is_whitespace) {
        return Err(Error::new(ErrorKind::InvalidInput, "nur http- und https-Adressen"));
    }
    std::process::Command::new("explorer.exe").arg(url.trim()).spawn().map(|_| ())
}
