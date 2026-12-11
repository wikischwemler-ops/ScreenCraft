//! Konfigurationsdatei statt Einstellungsdialog (REQ-02, REQ-03, OQ-18).
//!
//! Jeder Wert wird einzeln gelesen. Ein ungültiger Wert fällt auf den Standard
//! zurück und erzeugt eine Warnung; die übrigen Werte gelten weiter.

use std::path::{Path, PathBuf};
use thiserror::Error;

/// Alle einstellbaren Werte.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// Ablageordner; `None` bedeutet `Bilder\ScreenCraft`.
    pub capture_folder: Option<PathBuf>,
    pub hotkeys: Hotkeys,
    pub include_cursor: bool,
    pub show_main_window_after_capture: bool,
    /// Anzahl zu behaltender Aufnahmen; 0 = alle behalten (REQ-14).
    pub keep_last: u32,
    pub jpeg_quality: u8,
    pub delay_seconds: u32,
}

/// Tastenkürzel als Text, z. B. `Ctrl+Alt+S`.
#[derive(Debug, Clone, PartialEq)]
pub struct Hotkeys {
    pub region: String,
    pub fullscreen: String,
    pub last_region: String,
    pub main_window: String,
}

impl Default for Hotkeys {
    fn default() -> Self {
        Self {
            region: "Ctrl+Alt+S".into(),
            fullscreen: "Ctrl+Alt+F".into(),
            last_region: "Ctrl+Alt+R".into(),
            main_window: "Ctrl+Alt+W".into(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            capture_folder: None,
            hotkeys: Hotkeys::default(),
            include_cursor: false,
            show_main_window_after_capture: true,
            keep_last: 0,
            jpeg_quality: 90,
            delay_seconds: 3,
        }
    }
}

impl Config {
    /// Tatsächlicher Ablageordner.
    pub fn capture_dir(&self) -> PathBuf {
        self.capture_folder
            .clone()
            .unwrap_or_else(default_capture_dir)
    }
}

/// `Bilder\ScreenCraft` des Benutzers, notfalls neben dem Programm.
pub fn default_capture_dir() -> PathBuf {
    dirs::picture_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ScreenCraft")
}

/// `%APPDATA%\ScreenCraft\config.toml`.
pub fn default_config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ScreenCraft")
        .join("config.toml")
}

/// Vorlage, die beim ersten Start geschrieben wird.
pub const TEMPLATE: &str = r#"# ScreenCraft configuration
# Changes take effect after ScreenCraft is restarted.
# A missing or invalid value falls back to its default.

# Folder for captures. Empty = Pictures\ScreenCraft
capture_folder = ""

# Include the mouse pointer in captures (toggle with M while capturing)
include_cursor = false

# Show the main window after every capture
show_main_window_after_capture = true

# Keep only the newest N captures, move older ones to the Recycle Bin. 0 = keep all
keep_last = 0

# JPEG quality for "Save as" (1 to 100)
jpeg_quality = 90

# Delay for "Delayed" capture in seconds (1 to 60)
delay_seconds = 3

[hotkeys]
# Format: Ctrl, Alt, Shift, Win and one key, joined with +
# Keys: A to Z, 0 to 9, F1 to F24, PrintScreen, Space, Insert, Home, End, PageUp, PageDown
# Empty = shortcut disabled
region = "Ctrl+Alt+S"
fullscreen = "Ctrl+Alt+F"
last_region = "Ctrl+Alt+R"
main_window = "Ctrl+Alt+W"
"#;

/// Ergebnis des Ladens: Werte plus Warnungen für das Hauptfenster.
#[derive(Debug, Clone)]
pub struct Loaded {
    pub config: Config,
    pub warnings: Vec<String>,
}

/// Lädt die Konfiguration; legt die Vorlage an, wenn die Datei fehlt.
pub fn load_or_create(path: &Path) -> Loaded {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let mut warnings = Vec::new();
            let written = path
                .parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| std::fs::write(path, TEMPLATE));
            if let Err(e) = written {
                warnings.push(format!(
                    "Configuration {} could not be created: {e}",
                    path.display()
                ));
            }
            Loaded {
                config: Config::default(),
                warnings,
            }
        }
        Err(e) => Loaded {
            config: Config::default(),
            warnings: vec![format!(
                "Configuration {} not readable: {e}; defaults apply",
                path.display()
            )],
        },
    }
}

/// Liest den Text einer Konfigurationsdatei.
pub fn parse(text: &str) -> Loaded {
    let mut cfg = Config::default();
    let mut warnings = Vec::new();
    let table: toml::Table = match text.parse() {
        Ok(t) => t,
        Err(e) => {
            return Loaded {
                config: cfg,
                warnings: vec![format!(
                    "Configuration invalid, defaults apply: {}",
                    e.message()
                )],
            }
        }
    };

    let mut warn = |key: &str, why: &str| warnings.push(format!("{key}: {why}; default applies"));

    if let Some(v) = table.get("capture_folder") {
        match v.as_str() {
            Some("") => {}
            Some(s) => cfg.capture_folder = Some(PathBuf::from(expand_env(s))),
            None => warn("capture_folder", "text expected"),
        }
    }
    read_bool(&table, "include_cursor", &mut cfg.include_cursor, &mut warn);
    read_bool(
        &table,
        "show_main_window_after_capture",
        &mut cfg.show_main_window_after_capture,
        &mut warn,
    );
    if let Some(n) = read_int(&table, "keep_last", 0, 100_000, &mut warn) {
        cfg.keep_last = n as u32;
    }
    if let Some(n) = read_int(&table, "jpeg_quality", 1, 100, &mut warn) {
        cfg.jpeg_quality = n as u8;
    }
    if let Some(n) = read_int(&table, "delay_seconds", 1, 60, &mut warn) {
        cfg.delay_seconds = n as u32;
    }

    match table.get("hotkeys") {
        None => {}
        Some(toml::Value::Table(hk)) => {
            let slots: [(&str, &mut String); 4] = [
                ("region", &mut cfg.hotkeys.region),
                ("fullscreen", &mut cfg.hotkeys.fullscreen),
                ("last_region", &mut cfg.hotkeys.last_region),
                ("main_window", &mut cfg.hotkeys.main_window),
            ];
            for (key, slot) in slots {
                let Some(v) = hk.get(key) else { continue };
                let name = format!("hotkeys.{key}");
                match v.as_str() {
                    Some("") => slot.clear(),
                    Some(s) => match HotkeySpec::parse(s) {
                        Ok(_) => *slot = s.to_string(),
                        Err(e) => warn(&name, &e.to_string()),
                    },
                    None => warn(&name, "text expected"),
                }
            }
        }
        Some(_) => warn("hotkeys", "section expected"),
    }

    Loaded {
        config: cfg,
        warnings,
    }
}

fn read_bool(table: &toml::Table, key: &str, slot: &mut bool, warn: &mut impl FnMut(&str, &str)) {
    if let Some(v) = table.get(key) {
        match v.as_bool() {
            Some(b) => *slot = b,
            None => warn(key, "true or false expected"),
        }
    }
}

fn read_int(
    table: &toml::Table,
    key: &str,
    min: i64,
    max: i64,
    warn: &mut impl FnMut(&str, &str),
) -> Option<i64> {
    let v = table.get(key)?;
    match v.as_integer() {
        Some(n) if (min..=max).contains(&n) => Some(n),
        _ => {
            warn(key, &format!("whole number from {min} to {max} expected"));
            None
        }
    }
}

/// Ersetzt `%NAME%` durch Umgebungsvariablen.
fn expand_env(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) => {
                let name = &after[..end];
                match std::env::var(name) {
                    Ok(v) if !name.is_empty() => out.push_str(&v),
                    _ => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Zerlegtes Tastenkürzel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeySpec {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub key: Key,
}

/// Unterstützte Tasten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Letter(char),
    Digit(u8),
    F(u8),
    PrintScreen,
    Space,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum HotkeyError {
    #[error("empty shortcut")]
    Empty,
    #[error("unknown part \"{0}\"")]
    Unknown(String),
    #[error("no key given")]
    NoKey,
    #[error("more than one key given")]
    TwoKeys,
    #[error("letters and digits need Ctrl, Alt or Win")]
    NeedsModifier,
}

impl HotkeySpec {
    pub fn parse(s: &str) -> Result<Self, HotkeyError> {
        if s.trim().is_empty() {
            return Err(HotkeyError::Empty);
        }
        let (mut ctrl, mut alt, mut shift, mut win) = (false, false, false, false);
        let mut key = None;
        for part in s.split('+').map(str::trim) {
            let lower = part.to_ascii_lowercase();
            match lower.as_str() {
                "ctrl" | "strg" | "control" => ctrl = true,
                "alt" => alt = true,
                "shift" | "umschalt" => shift = true,
                "win" | "super" => win = true,
                _ => {
                    let k = parse_key(part).ok_or_else(|| HotkeyError::Unknown(part.into()))?;
                    if key.replace(k).is_some() {
                        return Err(HotkeyError::TwoKeys);
                    }
                }
            }
        }
        let key = key.ok_or(HotkeyError::NoKey)?;
        if matches!(key, Key::Letter(_) | Key::Digit(_)) && !(ctrl || alt || win) {
            return Err(HotkeyError::NeedsModifier);
        }
        Ok(Self {
            ctrl,
            alt,
            shift,
            win,
            key,
        })
    }
}

fn parse_key(part: &str) -> Option<Key> {
    let lower = part.to_ascii_lowercase();
    let named = match lower.as_str() {
        "printscreen" | "print" | "druck" | "prtsc" => Some(Key::PrintScreen),
        "space" | "leertaste" => Some(Key::Space),
        "insert" | "einfg" => Some(Key::Insert),
        "home" | "pos1" => Some(Key::Home),
        "end" | "ende" => Some(Key::End),
        "pageup" | "bildauf" => Some(Key::PageUp),
        "pagedown" | "bildab" => Some(Key::PageDown),
        _ => None,
    };
    if named.is_some() {
        return named;
    }
    let mut chars = part.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c.is_ascii_alphabetic() {
            return Some(Key::Letter(c.to_ascii_uppercase()));
        }
        if let Some(d) = c.to_digit(10) {
            return Some(Key::Digit(d as u8));
        }
    }
    if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()) {
        if (1..=24).contains(&n) {
            return Some(Key::F(n));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vorlage_ergibt_standardwerte_ohne_warnung() {
        let l = parse(TEMPLATE);
        assert!(l.warnings.is_empty(), "{:?}", l.warnings);
        assert_eq!(l.config, Config::default());
    }

    #[test]
    fn werte_werden_uebernommen() {
        let l = parse(
            "keep_last = 50\ninclude_cursor = true\ncapture_folder = 'D:/Aufnahmen'\n[hotkeys]\nregion = 'Ctrl+Shift+PrintScreen'\nmain_window = ''\n",
        );
        assert!(l.warnings.is_empty(), "{:?}", l.warnings);
        assert_eq!(l.config.keep_last, 50);
        assert!(l.config.include_cursor);
        assert_eq!(l.config.capture_dir(), PathBuf::from("D:/Aufnahmen"));
        assert_eq!(l.config.hotkeys.region, "Ctrl+Shift+PrintScreen");
        assert!(l.config.hotkeys.main_window.is_empty());
        assert_eq!(l.config.hotkeys.fullscreen, "Ctrl+Alt+F");
    }

    #[test]
    fn ungueltiger_wert_faellt_einzeln_zurueck() {
        let l = parse("jpeg_quality = 300\nkeep_last = 5\n[hotkeys]\nregion = 'Ctrl+Alt+Ä'\n");
        assert_eq!(l.config.jpeg_quality, 90);
        assert_eq!(l.config.keep_last, 5);
        assert_eq!(l.config.hotkeys.region, "Ctrl+Alt+S");
        assert_eq!(l.warnings.len(), 2, "{:?}", l.warnings);
    }

    #[test]
    fn kaputte_datei_ergibt_standard_und_warnung() {
        let l = parse("keep_last = = 3");
        assert_eq!(l.config, Config::default());
        assert_eq!(l.warnings.len(), 1);
    }

    #[test]
    fn datei_wird_angelegt() {
        let dir = std::env::temp_dir().join(format!("sc-config-{}", std::process::id()));
        let path = dir.join("sub").join("config.toml");
        let l = load_or_create(&path);
        assert!(l.warnings.is_empty());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), TEMPLATE);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn umgebungsvariablen_werden_ersetzt() {
        std::env::set_var("SC_TEST_DIR", "C:/X");
        assert_eq!(expand_env("%SC_TEST_DIR%/Bilder"), "C:/X/Bilder");
        assert_eq!(expand_env("100%"), "100%");
        assert_eq!(expand_env("%SC_GIBT_ES_NICHT%"), "%SC_GIBT_ES_NICHT%");
    }

    #[test]
    fn kuerzel_parsen() {
        let k = HotkeySpec::parse("ctrl + alt + s").unwrap();
        assert!(k.ctrl && k.alt && !k.shift && !k.win);
        assert_eq!(k.key, Key::Letter('S'));
        assert_eq!(
            HotkeySpec::parse("PrintScreen").unwrap().key,
            Key::PrintScreen
        );
        assert_eq!(HotkeySpec::parse("Win+F12").unwrap().key, Key::F(12));
        assert_eq!(HotkeySpec::parse("Ctrl+Alt"), Err(HotkeyError::NoKey));
        assert_eq!(HotkeySpec::parse("Ctrl+A+B"), Err(HotkeyError::TwoKeys));
        assert_eq!(
            HotkeySpec::parse("Shift+A"),
            Err(HotkeyError::NeedsModifier)
        );
        assert_eq!(
            HotkeySpec::parse("Ctrl+F25"),
            Err(HotkeyError::Unknown("F25".into()))
        );
    }
}
