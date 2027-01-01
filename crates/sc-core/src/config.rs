//! Configuration file, edited in the Settings window or by hand (REQ-02, REQ-03, OQ-18).
//!
//! Each value is read individually. An invalid value falls back to the default
//! and produces a warning; the remaining values still apply.

use std::path::{Path, PathBuf};
use thiserror::Error;

/// All configurable values.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// Storage folder; `None` means `Pictures\ScreenCraft`.
    pub capture_folder: Option<PathBuf>,
    pub hotkeys: Hotkeys,
    pub include_cursor: bool,
    pub show_main_window_after_capture: bool,
    /// Number of captures to keep; 0 = keep all (REQ-14).
    pub keep_last: u32,
    pub jpeg_quality: u8,
    pub delay_seconds: u32,
    /// Dark look instead of the light one.
    pub dark_mode: bool,
    /// Light or dark as set in Windows; `dark_mode` does not count then.
    pub follow_windows: bool,
    /// Id of the colour theme.
    pub theme: String,
    pub video: VideoConfig,
}

/// Video recording settings (VREQ-03, VREQ-08).
#[derive(Debug, Clone, PartialEq)]
pub struct VideoConfig {
    pub quality: crate::video::Quality,
    /// Countdown of 3 seconds before recording.
    pub countdown: bool,
    /// Stop automatically after this many minutes; 0 = never.
    pub stop_after_minutes: u32,
    pub microphone: bool,
    /// Microphone device id; empty = default device.
    pub microphone_device: String,
    pub system_sound: bool,
    /// System sound volume in percent.
    pub system_volume: u32,
    /// Open the preview after recording.
    pub preview: bool,
}

impl Default for VideoConfig {
    fn default() -> Self {
        Self {
            quality: crate::video::Quality::Normal,
            countdown: false,
            stop_after_minutes: 0,
            microphone: false,
            microphone_device: String::new(),
            system_sound: false,
            system_volume: 100,
            preview: true,
        }
    }
}

/// Keyboard shortcuts as text, e.g. `Ctrl+Alt+S`.
#[derive(Debug, Clone, PartialEq)]
pub struct Hotkeys {
    pub region: String,
    pub fullscreen: String,
    pub last_region: String,
    pub main_window: String,
    pub video_region: String,
    pub video_screen: String,
}

impl Default for Hotkeys {
    fn default() -> Self {
        Self {
            region: "PrintScreen".into(),
            fullscreen: String::new(),
            last_region: String::new(),
            main_window: String::new(),
            video_region: "Ctrl+Shift+PrintScreen".into(),
            video_screen: "Ctrl+PrintScreen".into(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            capture_folder: None,
            hotkeys: Hotkeys::default(),
            include_cursor: false,
            show_main_window_after_capture: false,
            dark_mode: false,
            follow_windows: false,
            theme: "petrol".into(),
            keep_last: 0,
            jpeg_quality: 90,
            delay_seconds: 3,
            video: VideoConfig::default(),
        }
    }
}

impl Config {
    /// Effective storage folder.
    pub fn capture_dir(&self) -> PathBuf {
        self.capture_folder
            .clone()
            .unwrap_or_else(default_capture_dir)
    }
}

/// The user's `Pictures\ScreenCraft`, or next to the program as a fallback.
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

/// Template written on first start.
pub const TEMPLATE: &str = r#"# ScreenCraft configuration
# Easiest: right-click the tray icon > Settings. Changes made here by hand
# take effect after ScreenCraft is restarted.
# A missing or invalid value falls back to its default.

# Folder for captures. Empty = Pictures\ScreenCraft
capture_folder = ""

# Include the mouse pointer in captures (toggle with M while capturing)
include_cursor = false

# Show the main window after every capture
show_main_window_after_capture = false

# Dark look instead of the light one
dark_mode = false

# Light or dark as set in Windows, instead of dark_mode
follow_windows = false

# Colours: graphit, messgeraet, stahlblau, windows11, monochrom, petrol, arctic,
# onedarkpro, harbor, islands, flow, mint, blue, gold, coral, plum, nova or screencraft
theme = "petrol"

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
region = "PrintScreen"
fullscreen = ""
last_region = ""
main_window = ""
# Video recording of a region and of the display under the mouse pointer
video_region = "Ctrl+Shift+PrintScreen"
video_screen = "Ctrl+PrintScreen"

[video]
# very_low (12 fps), low (15), normal (30), high (60), very_high (60), maximum (60)
quality = "normal"
# Count down 3 seconds before recording starts
countdown = false
# Stop recording automatically after N minutes, 0 = never
stop_after_minutes = 0
# Record the microphone; device id, empty = default microphone
microphone = false
microphone_device = ""
# Record what the speakers play, with volume in percent (0 to 100)
system_sound = false
system_volume = 100
# Open the video in the player after recording
preview = true
"#;

/// Result of loading: values plus warnings for the main window.
#[derive(Debug, Clone)]
pub struct Loaded {
    pub config: Config,
    pub warnings: Vec<String>,
    /// The file was just created (first start).
    pub created: bool,
}

/// Shortcuts of version 0.1.0. If they are unchanged in the file, they are switched to the
/// new defaults (PrintScreen key as in the reference product).
const OLD_DEFAULTS: [(&str, &str, &str); 4] = [
    ("region", "Ctrl+Alt+S", "PrintScreen"),
    ("fullscreen", "Ctrl+Alt+F", ""),
    ("last_region", "Ctrl+Alt+R", ""),
    ("main_window", "Ctrl+Alt+W", ""),
];

/// Switches unchanged shortcuts of version 0.1.0 to the new defaults.
pub fn migrate(text: &str) -> Option<String> {
    let all_old = OLD_DEFAULTS
        .iter()
        .all(|(k, old, _)| text.contains(&format!("{k} = \"{old}\"")));
    if !all_old {
        return None;
    }
    let mut out = text.to_string();
    for (k, old, new) in OLD_DEFAULTS {
        out = out.replace(&format!("{k} = \"{old}\""), &format!("{k} = \"{new}\""));
    }
    // 0.2: runs invisibly in the background, no main window after capture
    out = out.replace(
        "show_main_window_after_capture = true",
        "show_main_window_after_capture = false",
    );
    Some(out)
}

/// Loads the configuration; creates the template if the file is missing.
pub fn load_or_create(path: &Path) -> Loaded {
    match std::fs::read_to_string(path) {
        Ok(text) => match migrate(&text) {
            Some(new) => {
                let mut l = parse(&new);
                if std::fs::write(path, &new).is_ok() {
                    l.warnings.push(
                        "Shortcut switched to the PrintScreen key; ScreenCraft now runs in the background.".into(),
                    );
                }
                l
            }
            None => parse(&text),
        },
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
                created: true,
            }
        }
        Err(e) => Loaded {
            created: false,
            config: Config::default(),
            warnings: vec![format!(
                "Configuration {} not readable: {e}; defaults apply",
                path.display()
            )],
        },
    }
}

/// Parses the text of a configuration file.
pub fn parse(text: &str) -> Loaded {
    let mut cfg = Config::default();
    let mut warnings = Vec::new();
    let table: toml::Table = match text.parse() {
        Ok(t) => t,
        Err(e) => {
            return Loaded {
                created: false,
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
    read_bool(&table, "dark_mode", &mut cfg.dark_mode, &mut warn);
    read_bool(&table, "follow_windows", &mut cfg.follow_windows, &mut warn);
    if let Some(v) = table.get("theme") {
        match v.as_str() {
            // id of version 0.6.19
            Some("apple") => cfg.theme = "arctic".into(),
            // id of version 0.6.22
            Some("github") => cfg.theme = "harbor".into(),
            Some(s) => cfg.theme = s.into(),
            None => warn("theme", "text expected"),
        }
    }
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
            let slots: [(&str, &mut String); 6] = [
                ("region", &mut cfg.hotkeys.region),
                ("fullscreen", &mut cfg.hotkeys.fullscreen),
                ("last_region", &mut cfg.hotkeys.last_region),
                ("main_window", &mut cfg.hotkeys.main_window),
                ("video_region", &mut cfg.hotkeys.video_region),
                ("video_screen", &mut cfg.hotkeys.video_screen),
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

    match table.get("video") {
        None => {}
        Some(toml::Value::Table(v)) => {
            let mut vwarn = |key: &str, why: &str| warn(&format!("video.{key}"), why);
            let vc = &mut cfg.video;
            if let Some(q) = v.get("quality") {
                match q
                    .clone()
                    .try_into::<crate::video::Quality>()
                    .ok()
                    .filter(|_| q.is_str())
                {
                    Some(q) => vc.quality = q,
                    None => vwarn(
                        "quality",
                        "very_low, low, normal, high, very_high or maximum expected",
                    ),
                }
            }
            read_bool(v, "countdown", &mut vc.countdown, &mut vwarn);
            if let Some(n) = read_int(v, "stop_after_minutes", 0, 600, &mut vwarn) {
                vc.stop_after_minutes = n as u32;
            }
            read_bool(v, "microphone", &mut vc.microphone, &mut vwarn);
            if let Some(d) = v.get("microphone_device") {
                match d.as_str() {
                    Some(s) => vc.microphone_device = s.to_string(),
                    None => vwarn("microphone_device", "text expected"),
                }
            }
            read_bool(v, "system_sound", &mut vc.system_sound, &mut vwarn);
            if let Some(n) = read_int(v, "system_volume", 0, 100, &mut vwarn) {
                vc.system_volume = n as u32;
            }
            read_bool(v, "preview", &mut vc.preview, &mut vwarn);
        }
        Some(_) => warn("video", "section expected"),
    }

    Loaded {
        config: cfg,
        warnings,
        created: false,
    }
}

/// Writes the configuration in the layout of [`TEMPLATE`] (comments included).
pub fn render(cfg: &Config) -> String {
    let q = |s: &str| toml::Value::String(s.to_string()).to_string();
    let path = |p: &Option<PathBuf>| {
        q(&p.as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default())
    };
    let mut out = String::new();
    for line in TEMPLATE.lines() {
        let key = line.split(" = ").next().unwrap_or("");
        let value = match key {
            "capture_folder" => Some(path(&cfg.capture_folder)),
            "include_cursor" => Some(cfg.include_cursor.to_string()),
            "show_main_window_after_capture" => {
                Some(cfg.show_main_window_after_capture.to_string())
            }
            "dark_mode" => Some(cfg.dark_mode.to_string()),
            "follow_windows" => Some(cfg.follow_windows.to_string()),
            "theme" => Some(format!("{:?}", cfg.theme)),
            "keep_last" => Some(cfg.keep_last.to_string()),
            "jpeg_quality" => Some(cfg.jpeg_quality.to_string()),
            "delay_seconds" => Some(cfg.delay_seconds.to_string()),
            "region" => Some(q(&cfg.hotkeys.region)),
            "fullscreen" => Some(q(&cfg.hotkeys.fullscreen)),
            "last_region" => Some(q(&cfg.hotkeys.last_region)),
            "main_window" => Some(q(&cfg.hotkeys.main_window)),
            "video_region" => Some(q(&cfg.hotkeys.video_region)),
            "video_screen" => Some(q(&cfg.hotkeys.video_screen)),
            "quality" => Some(q(cfg.video.quality.key())),
            "countdown" => Some(cfg.video.countdown.to_string()),
            "stop_after_minutes" => Some(cfg.video.stop_after_minutes.to_string()),
            "microphone" => Some(cfg.video.microphone.to_string()),
            "microphone_device" => Some(q(&cfg.video.microphone_device)),
            "system_sound" => Some(cfg.video.system_sound.to_string()),
            "system_volume" => Some(cfg.video.system_volume.to_string()),
            "preview" => Some(cfg.video.preview.to_string()),
            _ => None,
        };
        match value {
            Some(v) if !line.starts_with('#') => out.push_str(&format!("{key} = {v}")),
            _ => out.push_str(line),
        }
        out.push('\n');
    }
    out
}

/// Saves the configuration (creates the folder if needed).
pub fn save(path: &Path, cfg: &Config) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(path, render(cfg))
}

/// Identifies a settings export file.
pub const EXPORT_FORMAT: &str = "screencraft-settings";
/// Layout version of the export file; raise it when keys change incompatibly.
pub const EXPORT_FORMAT_VERSION: u64 = 1;

/// Settings as JSON for export, with the tool version for the compatibility check.
pub fn export_json(cfg: &Config, app_version: &str) -> String {
    let table: toml::Table = render(cfg).parse().unwrap_or_default();
    let settings = serde_json::to_value(&table).unwrap_or(serde_json::Value::Null);
    let doc = serde_json::json!({
        "format": EXPORT_FORMAT,
        "format_version": EXPORT_FORMAT_VERSION,
        "app_version": app_version,
        "settings": settings,
    });
    serde_json::to_string_pretty(&doc).unwrap_or_default() + "\n"
}

/// Why an export file cannot be imported.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ImportError {
    #[error("not valid JSON: {0}")]
    Json(String),
    #[error("not a ScreenCraft settings file")]
    NotSettings,
    #[error("made by a newer ScreenCraft ({0}, file format {1}); please update ScreenCraft first")]
    TooNew(String, u64),
}

/// Reads an export file. Values are checked like the configuration file: an invalid value
/// keeps its default and produces a warning. A file from a newer version with a format this
/// version does not know is refused; one from a different but compatible version gives a note.
pub fn import_json(text: &str, app_version: &str) -> Result<Loaded, ImportError> {
    let doc: serde_json::Value =
        serde_json::from_str(text).map_err(|e| ImportError::Json(e.to_string()))?;
    if doc.get("format").and_then(|v| v.as_str()) != Some(EXPORT_FORMAT) {
        return Err(ImportError::NotSettings);
    }
    let from = doc
        .get("app_version")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();
    let format = doc
        .get("format_version")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    if format > EXPORT_FORMAT_VERSION {
        return Err(ImportError::TooNew(from, format));
    }
    let settings = doc
        .get("settings")
        .cloned()
        .unwrap_or(serde_json::Value::Null);
    let table: toml::Table = toml::Value::try_from(settings)
        .ok()
        .and_then(|v| v.as_table().cloned())
        .ok_or(ImportError::NotSettings)?;
    let mut loaded = parse(&table.to_string());
    if from != app_version {
        loaded.warnings.insert(
            0,
            format!("Settings come from ScreenCraft {from}, this is {app_version}"),
        );
    }
    Ok(loaded)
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

/// Replaces `%NAME%` with environment variables.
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

/// Parsed keyboard shortcut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeySpec {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub key: Key,
}

/// Supported keys.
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

impl HotkeySpec {
    /// Canonical text, e.g. `Ctrl+Shift+PrintScreen` (readable by [`HotkeySpec::parse`]).
    pub fn text(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for (on, name) in [
            (self.ctrl, "Ctrl"),
            (self.alt, "Alt"),
            (self.shift, "Shift"),
            (self.win, "Win"),
        ] {
            if on {
                parts.push(name.into());
            }
        }
        parts.push(self.key.name());
        parts.join("+")
    }
}

impl Key {
    /// Name as written in the configuration.
    pub fn name(&self) -> String {
        match self {
            Key::Letter(c) => c.to_ascii_uppercase().to_string(),
            Key::Digit(d) => d.to_string(),
            Key::F(n) => format!("F{n}"),
            Key::PrintScreen => "PrintScreen".into(),
            Key::Space => "Space".into(),
            Key::Insert => "Insert".into(),
            Key::Home => "Home".into(),
            Key::End => "End".into(),
            Key::PageUp => "PageUp".into(),
            Key::PageDown => "PageDown".into(),
        }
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
    fn render_round_trip() {
        let cfg = Config {
            capture_folder: Some(PathBuf::from(r#"D:\Shots "quoted""#)),
            hotkeys: Hotkeys {
                region: "Ctrl+Shift+PrintScreen".into(),
                fullscreen: "F9".into(),
                last_region: String::new(),
                main_window: "Ctrl+Alt+W".into(),
                video_region: "Ctrl+Alt+V".into(),
                video_screen: String::new(),
            },
            include_cursor: true,
            show_main_window_after_capture: true,
            keep_last: 25,
            jpeg_quality: 70,
            delay_seconds: 5,
            dark_mode: true,
            follow_windows: true,
            theme: "graphit".into(),
            video: VideoConfig {
                quality: crate::video::Quality::VeryHigh,
                countdown: true,
                stop_after_minutes: 10,
                microphone: true,
                microphone_device: r"{0.0.1.00000000}.{abc}".into(),
                system_sound: true,
                system_volume: 40,
                preview: false,
            },
        };
        let l = parse(&render(&cfg));
        assert!(l.warnings.is_empty(), "{:?}", l.warnings);
        assert_eq!(l.config, cfg);
        assert_eq!(parse(&render(&Config::default())).config, Config::default());
        assert!(render(&cfg).contains("# Format: Ctrl, Alt, Shift, Win"));
    }

    #[test]
    fn json_export_import() {
        let mut cfg = Config::default();
        cfg.hotkeys.fullscreen = "Ctrl+F9".into();
        cfg.capture_folder = Some(PathBuf::from(r"D:\Shots"));
        let text = export_json(&cfg, "0.2.2");
        assert!(text.contains("\"app_version\": \"0.2.2\""));
        let same = import_json(&text, "0.2.2").unwrap();
        assert_eq!(same.config, cfg);
        assert!(same.warnings.is_empty(), "{:?}", same.warnings);
        let other = import_json(&text, "0.3.0").unwrap();
        assert_eq!(other.config, cfg);
        assert!(other.warnings[0].contains("0.2.2"));
        let newer = text.replace("\"format_version\": 1", "\"format_version\": 9");
        assert!(matches!(
            import_json(&newer, "0.2.2"),
            Err(ImportError::TooNew(_, 9))
        ));
        assert_eq!(
            import_json("{}", "0.2.2").unwrap_err(),
            ImportError::NotSettings
        );
        assert!(matches!(
            import_json("nope", "0.2.2"),
            Err(ImportError::Json(_))
        ));
    }

    #[test]
    fn hotkey_text_round_trip() {
        for t in [
            "PrintScreen",
            "Ctrl+Shift+PrintScreen",
            "Ctrl+Alt+S",
            "Win+F12",
            "Alt+Shift+9",
        ] {
            assert_eq!(HotkeySpec::parse(t).unwrap().text(), t);
        }
        assert_eq!(
            HotkeySpec::parse("strg+druck").unwrap().text(),
            "Ctrl+PrintScreen"
        );
    }

    #[test]
    fn template_yields_defaults_without_warning() {
        let l = parse(TEMPLATE);
        assert!(l.warnings.is_empty(), "{:?}", l.warnings);
        assert_eq!(l.config, Config::default());
    }

    #[test]
    fn values_are_applied() {
        let l = parse(
            "keep_last = 50\ninclude_cursor = true\ncapture_folder = 'D:/Captures'\n[hotkeys]\nregion = 'Ctrl+Shift+PrintScreen'\nmain_window = ''\n",
        );
        assert!(l.warnings.is_empty(), "{:?}", l.warnings);
        assert_eq!(l.config.keep_last, 50);
        assert!(l.config.include_cursor);
        assert_eq!(l.config.capture_dir(), PathBuf::from("D:/Captures"));
        assert_eq!(l.config.hotkeys.region, "Ctrl+Shift+PrintScreen");
        assert!(l.config.hotkeys.main_window.is_empty());
        assert!(l.config.hotkeys.fullscreen.is_empty());
    }

    #[test]
    fn invalid_value_falls_back_individually() {
        let l = parse("jpeg_quality = 300\nkeep_last = 5\n[hotkeys]\nregion = 'Ctrl+Alt+Ä'\n");
        assert_eq!(l.config.jpeg_quality, 90);
        assert_eq!(l.config.keep_last, 5);
        assert_eq!(l.config.hotkeys.region, "PrintScreen");
        assert_eq!(l.warnings.len(), 2, "{:?}", l.warnings);
    }

    #[test]
    fn former_ids_of_looks_are_understood() {
        for (old, now) in [
            ("apple", "arctic"),
            ("github", "harbor"),
            ("islands", "islands"),
        ] {
            let l = parse(&format!("theme = \"{old}\"\n"));
            assert!(l.warnings.is_empty());
            assert_eq!(l.config.theme, now);
        }
    }

    #[test]
    fn broken_file_yields_defaults_and_warning() {
        let l = parse("keep_last = = 3");
        assert_eq!(l.config, Config::default());
        assert_eq!(l.warnings.len(), 1);
    }

    #[test]
    fn file_is_created() {
        let dir = std::env::temp_dir().join(format!("sc-config-{}", std::process::id()));
        let path = dir.join("sub").join("config.toml");
        let l = load_or_create(&path);
        assert!(l.warnings.is_empty());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), TEMPLATE);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn old_default_shortcuts_are_migrated() {
        let old = TEMPLATE
            .replace("region = \"PrintScreen\"", "region = \"Ctrl+Alt+S\"")
            .replace("fullscreen = \"\"", "fullscreen = \"Ctrl+Alt+F\"")
            .replace("last_region = \"\"", "last_region = \"Ctrl+Alt+R\"")
            .replace("main_window = \"\"", "main_window = \"Ctrl+Alt+W\"")
            .replace(
                "show_main_window_after_capture = false",
                "show_main_window_after_capture = true",
            );
        assert_eq!(migrate(&old).as_deref(), Some(TEMPLATE));
        // custom assignment is kept
        let custom = old.replace("\"Ctrl+Alt+S\"", "\"Ctrl+Alt+Q\"");
        assert!(migrate(&custom).is_none());
    }

    #[test]
    fn environment_variables_are_expanded() {
        std::env::set_var("SC_TEST_DIR", "C:/X");
        assert_eq!(expand_env("%SC_TEST_DIR%/Pictures"), "C:/X/Pictures");
        assert_eq!(expand_env("100%"), "100%");
        assert_eq!(expand_env("%SC_DOES_NOT_EXIST%"), "%SC_DOES_NOT_EXIST%");
    }

    #[test]
    fn parse_shortcuts() {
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
