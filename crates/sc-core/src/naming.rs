//! Dateinamen für Aufnahmen (REQ-10).
//!
//! Schema: `ScreenCraft_JJJJ-MM-TT_hh-mm-ss.<ext>`, bei Gleichstand `_2`, `_3` …

use chrono::NaiveDateTime;
use std::path::{Path, PathBuf};

pub const PREFIX: &str = "ScreenCraft_";

/// Grundname ohne Endung für einen Zeitpunkt.
pub fn base_name(now: NaiveDateTime) -> String {
    format!("{PREFIX}{}", now.format("%Y-%m-%d_%H-%M-%S"))
}

/// Freier Pfad in `dir` für `base` mit Endung `ext`; hängt bei Bedarf einen Zähler an.
pub fn unique_path(dir: &Path, base: &str, ext: &str) -> PathBuf {
    let first = dir.join(format!("{base}.{ext}"));
    if !first.exists() {
        return first;
    }
    (2u32..)
        .map(|n| dir.join(format!("{base}_{n}.{ext}")))
        .find(|p| !p.exists())
        .expect("unendlicher Zähler findet immer einen freien Namen")
}

/// Prüft, ob ein Dateiname (mit Endung) dem ScreenCraft-Schema folgt.
/// Nur solche Dateien darf das automatische Aufräumen anfassen (REQ-14).
pub fn is_screencraft_name(file_name: &str) -> bool {
    let Some(rest) = file_name.strip_prefix(PREFIX) else {
        return false;
    };
    let stem = rest.rsplit_once('.').map_or(rest, |(s, _)| s);
    // JJJJ-MM-TT_hh-mm-ss, optional _N
    let (stamp, counter) = match stem.get(19..) {
        Some("") => (stem, None),
        Some(tail) => (&stem[..19], Some(tail)),
        None => return false,
    };
    let stamp_ok = NaiveDateTime::parse_from_str(stamp, "%Y-%m-%d_%H-%M-%S").is_ok();
    let counter_ok = counter.is_none_or(|c| {
        c.strip_prefix('_')
            .is_some_and(|n| !n.is_empty() && n.chars().all(|ch| ch.is_ascii_digit()))
    });
    stamp_ok && counter_ok
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn t() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 11, 30)
            .unwrap()
            .and_hms_opt(21, 7, 3)
            .unwrap()
    }

    #[test]
    fn name_nach_schema() {
        assert_eq!(base_name(t()), "ScreenCraft_2026-11-30_21-07-03");
    }

    #[test]
    fn kollision_bekommt_zaehler() {
        let dir = std::env::temp_dir().join(format!("sc-naming-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let base = base_name(t());
        let p1 = unique_path(&dir, &base, "png");
        std::fs::write(&p1, b"x").unwrap();
        let p2 = unique_path(&dir, &base, "png");
        assert!(p2.ends_with(format!("{base}_2.png")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn erkennt_eigene_dateien() {
        assert!(is_screencraft_name("ScreenCraft_2026-11-30_21-07-03.png"));
        assert!(is_screencraft_name(
            "ScreenCraft_2026-11-30_21-07-03_12.jpg"
        ));
        assert!(!is_screencraft_name("2026-11-04_19h20_28.png"));
        assert!(!is_screencraft_name("ScreenCraft_Urlaub.png"));
        assert!(!is_screencraft_name(
            "ScreenCraft_2026-11-30_21-07-03_x.png"
        ));
    }
}
