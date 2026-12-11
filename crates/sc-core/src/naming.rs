//! File names for captures (REQ-10).
//!
//! Pattern: `SC_YYYY-MM-DD_hh-mm-ss.<ext>`, on collision `_2`, `_3` …
//! Files with the prefix `ScreenCraft_` from version 0.1 are still recognized.

use chrono::NaiveDateTime;
use std::path::{Path, PathBuf};

pub const PREFIX: &str = "SC_";

/// Prefix up to version 0.1.
pub const LEGACY_PREFIX: &str = "ScreenCraft_";

/// Base name without extension for a point in time.
pub fn base_name(now: NaiveDateTime) -> String {
    format!("{PREFIX}{}", now.format("%Y-%m-%d_%H-%M-%S"))
}

/// Free path in `dir` for `base` with extension `ext`; appends a counter if needed.
pub fn unique_path(dir: &Path, base: &str, ext: &str) -> PathBuf {
    let first = dir.join(format!("{base}.{ext}"));
    if !first.exists() {
        return first;
    }
    (2u32..)
        .map(|n| dir.join(format!("{base}_{n}.{ext}")))
        .find(|p| !p.exists())
        .expect("an unbounded counter always finds a free name")
}

/// Capture time from a name following the pattern, otherwise `None`.
pub fn timestamp_of(file_name: &str) -> Option<NaiveDateTime> {
    if !is_screencraft_name(file_name) {
        return None;
    }
    let rest = file_name
        .strip_prefix(PREFIX)
        .or_else(|| file_name.strip_prefix(LEGACY_PREFIX))?;
    NaiveDateTime::parse_from_str(rest.get(..19)?, "%Y-%m-%d_%H-%M-%S").ok()
}

/// Checks whether a file name (with extension) follows the ScreenCraft pattern.
/// Only such files may be touched by the automatic cleanup (REQ-14).
pub fn is_screencraft_name(file_name: &str) -> bool {
    let Some(rest) = file_name
        .strip_prefix(PREFIX)
        .or_else(|| file_name.strip_prefix(LEGACY_PREFIX))
    else {
        return false;
    };
    let stem = rest.rsplit_once('.').map_or(rest, |(s, _)| s);
    // YYYY-MM-DD_hh-mm-ss, optionally _N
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
    fn name_follows_pattern() {
        assert_eq!(base_name(t()), "SC_2026-11-30_21-07-03");
    }

    #[test]
    fn collision_gets_counter() {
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
    fn timestamp_from_name() {
        assert_eq!(timestamp_of("SC_2026-11-30_21-07-03_2.png"), Some(t()));
        assert_eq!(
            timestamp_of("ScreenCraft_2026-11-30_21-07-03.png"),
            Some(t())
        );
        assert_eq!(timestamp_of("Vacation.png"), None);
    }

    #[test]
    fn recognizes_own_files() {
        assert!(is_screencraft_name("SC_2026-11-30_21-07-03.png"));
        assert!(is_screencraft_name("SC_2026-11-30_21-07-03_2.png"));
        assert!(!is_screencraft_name("SC_Vacation.png"));
        assert!(is_screencraft_name("ScreenCraft_2026-11-30_21-07-03.png"));
        assert!(is_screencraft_name(
            "ScreenCraft_2026-11-30_21-07-03_12.jpg"
        ));
        assert!(!is_screencraft_name("2026-11-04_19h20_28.png"));
        assert!(!is_screencraft_name("ScreenCraft_Vacation.png"));
        assert!(!is_screencraft_name(
            "ScreenCraft_2026-11-30_21-07-03_x.png"
        ));
    }
}
