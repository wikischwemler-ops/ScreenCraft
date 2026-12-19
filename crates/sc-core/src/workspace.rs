//! Storage: read, save, rename, delete and clean up captures (REQ-10 to REQ-14).

use crate::document::{remove_project_files, rename_project_files};
use crate::naming;
use anyhow::{bail, Context, Result};
use chrono::TimeZone;
use image::RgbaImage;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Image extensions shown by the main window.
pub const IMAGE_EXTENSIONS: [&str; 8] = ["png", "jpg", "jpeg", "bmp", "tif", "tiff", "webp", "gif"];

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub modified: SystemTime,
    /// Capture time: from the file name, else creation time, else modification time.
    /// Determines order and day group; editing does not move an image.
    pub taken: SystemTime,
    pub size: u64,
}

/// Video extensions shown by the main window (played in the default player).
pub const VIDEO_EXTENSIONS: [&str; 7] = ["mp4", "webm", "mkv", "avi", "mov", "wmv", "m4v"];

pub fn is_video(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| VIDEO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

impl Entry {
    pub fn is_video(&self) -> bool {
        is_video(&self.path)
    }
}

/// Kind of files shown in the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    #[default]
    All,
    Images,
    Videos,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::All, Kind::Images, Kind::Videos];

    pub fn label(self) -> &'static str {
        match self {
            Kind::All => "Images & videos",
            Kind::Images => "Images",
            Kind::Videos => "Videos",
        }
    }

    pub fn contains(self, path: &Path) -> bool {
        match self {
            Kind::All => true,
            Kind::Images => !is_video(path),
            Kind::Videos => is_video(path),
        }
    }
}

pub fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| IMAGE_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// Subfolder of the storage folder that holds the images.
pub const IMAGES_DIR: &str = "Images";
/// Subfolder of the storage folder that holds the videos.
pub const VIDEOS_DIR: &str = "Videos";

/// Folder for new images inside the storage folder `root`.
pub fn images_dir(root: &Path) -> PathBuf {
    root.join(IMAGES_DIR)
}

/// Folder for new videos inside the storage folder `root`.
pub fn videos_dir(root: &Path) -> PathBuf {
    root.join(VIDEOS_DIR)
}

/// Folder inside `root` where a file of this kind belongs.
pub fn kind_dir(root: &Path, file: &Path) -> PathBuf {
    if is_video(file) {
        videos_dir(root)
    } else {
        images_dir(root)
    }
}

/// The folders the library reads: the storage folder itself (older captures and
/// foreign files) and its image and video subfolders.
pub fn library_dirs(root: &Path) -> [PathBuf; 3] {
    [root.to_path_buf(), images_dir(root), videos_dir(root)]
}

/// All images and videos in the storage folder and its image and video
/// subfolders, newest first (REQ-12).
pub fn list(root: &Path) -> Result<Vec<Entry>> {
    let mut out = Vec::new();
    for dir in library_dirs(root) {
        list_into(&dir, &mut out)?;
    }
    // always newest on top
    out.sort_by(|a, b| b.taken.cmp(&a.taken).then_with(|| b.name.cmp(&a.name)));
    Ok(out)
}

fn list_into(dir: &Path, out: &mut Vec<Entry>) -> Result<()> {
    let rd = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e).with_context(|| format!("{} not readable", dir.display())),
    };
    for entry in rd.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        if !meta.is_file() || !(is_image(&path) || is_video(&path)) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        let taken = naming::timestamp_of(&name)
            .and_then(|t| chrono::Local.from_local_datetime(&t).earliest())
            .map(SystemTime::from)
            .or_else(|| meta.created().ok())
            .unwrap_or(modified);
        out.push(Entry {
            name,
            modified,
            taken,
            size: meta.len(),
            path,
        });
    }
    Ok(())
}

/// Moves images and videos lying directly in the storage folder into the image
/// and video subfolders, together with their edit state and subtitles. A file
/// whose name is already taken there stays where it is. Returns the number moved.
pub fn sort_into_folders(root: &Path) -> Result<usize> {
    let rd = match std::fs::read_dir(root) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(e).with_context(|| format!("{} not readable", root.display())),
    };
    let mut moved = 0;
    for entry in rd.flatten() {
        let path = entry.path();
        if !entry.metadata().is_ok_and(|m| m.is_file()) || !(is_image(&path) || is_video(&path)) {
            continue;
        }
        let dir = kind_dir(root, &path);
        let Some(name) = path.file_name() else {
            continue;
        };
        let target = dir.join(name);
        if target.exists() || std::fs::create_dir_all(&dir).is_err() {
            continue;
        }
        if std::fs::rename(&path, &target).is_err() {
            // still open in a viewer or the recorder: try again next time
            continue;
        }
        moved += 1;
        rename_project_files(&path, &target);
        if is_video(&path) {
            let srt = crate::subtitles::sidecar(&path);
            let srt_target = crate::subtitles::sidecar(&target);
            if srt.exists() && !srt_target.exists() {
                let _ = std::fs::rename(srt, srt_target);
            }
        }
    }
    Ok(moved)
}

/// Time span of the library filter, by capture time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum Period {
    #[default]
    All,
    Today,
    Yesterday,
    /// Since Monday of the current week.
    Week,
    /// Since the first day of the current month.
    Month,
    /// Before the current month.
    Older,
}

impl Period {
    pub const ALL: [Period; 6] = [
        Period::All,
        Period::Today,
        Period::Yesterday,
        Period::Week,
        Period::Month,
        Period::Older,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Period::All => "All",
            Period::Today => "Today",
            Period::Yesterday => "Yesterday",
            Period::Week => "This week",
            Period::Month => "This month",
            Period::Older => "Older",
        }
    }

    /// Whether a capture taken at `taken` (local time) lies in the span, seen from `today`.
    pub fn contains(self, taken: chrono::NaiveDate, today: chrono::NaiveDate) -> bool {
        use chrono::Datelike;
        let monday =
            today - chrono::Duration::days(i64::from(today.weekday().num_days_from_monday()));
        let first = today.with_day(1).unwrap_or(today);
        match self {
            Period::All => true,
            Period::Today => taken == today,
            Period::Yesterday => Some(taken) == today.pred_opt(),
            Period::Week => taken >= monday && taken <= today,
            Period::Month => taken >= first && taken <= today,
            Period::Older => taken < first,
        }
    }
}

/// Local calendar day of a time.
pub fn local_day(t: SystemTime) -> chrono::NaiveDate {
    chrono::DateTime::<chrono::Local>::from(t).date_naive()
}

/// Filter by name, kind and time span (REQ-12).
pub fn filter_in<'a>(
    entries: &'a [Entry],
    text: &str,
    kind: Kind,
    period: Period,
    today: chrono::NaiveDate,
) -> Vec<&'a Entry> {
    let m = Matcher::new(text);
    entries
        .iter()
        .filter(|e| {
            m.matches(&e.name)
                && kind.contains(&e.path)
                && period.contains(local_day(e.taken), today)
        })
        .collect()
}

/// Filter by part of the name, case-insensitive (REQ-12).
pub fn filter<'a>(entries: &'a [Entry], text: &str) -> Vec<&'a Entry> {
    let m = Matcher::new(text);
    entries.iter().filter(|e| m.matches(&e.name)).collect()
}

/// Search text of the library: plain text, wildcards (`*` any text, `?` one character)
/// or a regular expression (`/…/`, or text with regex characters like `^ $ [ ] ( ) | + \`
/// or `.*`). Case is ignored; the pattern may match anywhere in the name.
pub enum Matcher {
    All,
    Text(String),
    Pattern(regex_lite::Regex),
}

impl Matcher {
    pub fn new(text: &str) -> Self {
        let t = text.trim();
        if t.is_empty() {
            return Matcher::All;
        }
        let explicit = t.len() > 2 && t.starts_with('/') && t.ends_with('/');
        let looks_regex = explicit
            || t.contains(['^', '$', '[', ']', '(', ')', '|', '+', '\\', '{', '}'])
            || t.contains(".*")
            || t.contains(".+");
        let pattern = if looks_regex {
            let body = if explicit { &t[1..t.len() - 1] } else { t };
            format!("(?i){body}")
        } else if t.contains(['*', '?']) {
            let mut p = String::from("(?i)");
            for c in t.chars() {
                match c {
                    '*' => p.push_str(".*"),
                    '?' => p.push('.'),
                    c => p.push_str(&regex_lite::escape(&c.to_string())),
                }
            }
            p
        } else {
            return Matcher::Text(t.to_lowercase());
        };
        match regex_lite::Regex::new(&pattern) {
            Ok(r) => Matcher::Pattern(r),
            // an unfinished expression while typing: search the plain text
            Err(_) => Matcher::Text(t.to_lowercase()),
        }
    }

    pub fn matches(&self, name: &str) -> bool {
        match self {
            Matcher::All => true,
            Matcher::Text(n) => name.to_lowercase().contains(n),
            Matcher::Pattern(r) => r.is_match(name),
        }
    }
}

/// Saves a new capture as PNG with the naming pattern (REQ-10).
/// `root` is the storage folder; the image goes into its image subfolder.
pub fn save_new(root: &Path, img: &RgbaImage, now: chrono::NaiveDateTime) -> Result<PathBuf> {
    let dir = &images_dir(root);
    std::fs::create_dir_all(dir).with_context(|| format!("{} cannot be created", dir.display()))?;
    let path = naming::unique_path(dir, &naming::base_name(now), "png");
    img.save_with_format(&path, image::ImageFormat::Png)
        .with_context(|| format!("{} cannot be written", path.display()))?;
    Ok(path)
}

/// Renames a file. Without an extension the old one is kept; existing files are never overwritten.
pub fn rename(path: &Path, new_name: &str) -> Result<PathBuf> {
    let new_name = new_name.trim();
    if new_name.is_empty() {
        bail!("Name must not be empty");
    }
    if new_name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) {
        bail!("Name contains invalid characters");
    }
    let mut target = path.with_file_name(new_name);
    if Path::new(new_name).extension().is_none() {
        if let Some(ext) = path.extension() {
            target.set_extension(ext);
        }
    }
    if target == path {
        return Ok(target);
    }
    if target.exists() {
        bail!("{} already exists", target.display());
    }
    std::fs::rename(path, &target)
        .with_context(|| format!("{} cannot be renamed", path.display()))?;
    rename_project_files(path, &target);
    Ok(target)
}

/// Moves files together with their edit state to the recycle bin.
pub fn delete(paths: &[PathBuf]) -> Result<()> {
    for p in paths {
        if !p.exists() {
            remove_project_files(p);
            continue;
        }
        // the thumbnail loader or a viewer may still hold the file for a moment
        let mut tries = 0;
        loop {
            match trash::delete(p) {
                Ok(()) => break,
                Err(_) if tries < 5 => {
                    tries += 1;
                    std::thread::sleep(std::time::Duration::from_millis(120));
                }
                Err(e) => {
                    return Err(e).with_context(|| format!("{} cannot be deleted", p.display()))
                }
            }
        }
        remove_project_files(p);
    }
    Ok(())
}

/// Determines which ScreenCraft captures fall beyond `keep_last` (REQ-14).
/// Foreign files are never included. `keep_last == 0` means: delete nothing.
pub fn cleanup_candidates(entries: &[Entry], keep_last: u32) -> Vec<PathBuf> {
    if keep_last == 0 {
        return Vec::new();
    }
    let mut own: Vec<&Entry> = entries
        .iter()
        .filter(|e| naming::is_screencraft_name(&e.name))
        .collect();
    // By capture time, newest first. Not by name: `SC_…` and the old
    // `ScreenCraft_…` do not sort alphabetically by time.
    own.sort_by(|a, b| b.taken.cmp(&a.taken).then_with(|| b.name.cmp(&a.name)));
    own.into_iter()
        .skip(keep_last as usize)
        .map(|e| e.path.clone())
        .collect()
}

/// Copies image and video files into the image or video subfolder of the storage
/// folder `root` without overwriting existing ones (REQ-13).
pub fn import_files(root: &Path, files: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for f in files.iter().filter(|f| is_image(f) || is_video(f)) {
        let stem = f
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Image".into());
        let ext = f
            .extension()
            .map(|s| s.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_else(|| "png".into());
        let dir = kind_dir(root, f);
        std::fs::create_dir_all(&dir)?;
        let target = naming::unique_path(&dir, &stem, &ext);
        std::fs::copy(f, &target).with_context(|| format!("{} cannot be copied", f.display()))?;
        out.push(target);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    struct Tmp(PathBuf);
    impl Tmp {
        fn new(tag: &str) -> Self {
            let p = std::env::temp_dir().join(format!("sc-ws-{tag}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Tmp(p)
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn entry(name: &str, secs: u64) -> Entry {
        Entry {
            path: PathBuf::from(name),
            name: name.into(),
            modified: SystemTime::UNIX_EPOCH + Duration::from_secs(secs),
            taken: SystemTime::UNIX_EPOCH + Duration::from_secs(secs),
            size: 1,
        }
    }

    #[test]
    fn list_only_images_newest_first() {
        let t = Tmp::new("list");
        let img = RgbaImage::new(2, 2);
        img.save(t.0.join("a.png")).unwrap();
        std::thread::sleep(Duration::from_millis(30));
        img.save(t.0.join("b.PNG")).unwrap();
        std::fs::write(t.0.join("note.txt"), "x").unwrap();
        std::fs::create_dir(t.0.join("folder.png")).unwrap();
        let names: Vec<_> = list(&t.0).unwrap().into_iter().map(|e| e.name).collect();
        assert_eq!(names, ["b.PNG", "a.png"]);
        assert!(list(&t.0.join("missing")).unwrap().is_empty());
    }

    #[test]
    fn videos_are_listed_and_filtered_by_kind() {
        let t = Tmp::new("kind");
        RgbaImage::new(2, 2)
            .save(t.0.join("SC_2026-12-11_10-00-00.png"))
            .unwrap();
        std::fs::write(t.0.join("SC_2026-12-11_11-00-00.mp4"), b"video").unwrap();
        std::fs::write(t.0.join("notes.txt"), b"x").unwrap();
        let all = list(&t.0).unwrap();
        assert_eq!(all.len(), 2);
        let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 11).unwrap();
        let names = |k: Kind| -> Vec<String> {
            filter_in(&all, "", k, Period::All, today)
                .into_iter()
                .map(|e| e.name.clone())
                .collect()
        };
        assert_eq!(names(Kind::Videos), ["SC_2026-12-11_11-00-00.mp4"]);
        assert_eq!(names(Kind::Images), ["SC_2026-12-11_10-00-00.png"]);
        assert_eq!(names(Kind::All).len(), 2);
        assert!(all[0].is_video());
    }

    #[test]
    fn periods_by_calendar_day() {
        let d = |y, m, day| chrono::NaiveDate::from_ymd_opt(y, m, day).unwrap();
        // Friday, 11 December 2026
        let today = d(2026, 12, 11);
        assert!(Period::All.contains(d(2001, 1, 1), today));
        assert!(Period::Today.contains(today, today));
        assert!(!Period::Today.contains(d(2026, 12, 10), today));
        assert!(Period::Yesterday.contains(d(2026, 12, 10), today));
        assert!(!Period::Yesterday.contains(today, today));
        // the week starts on Monday, 7 December
        assert!(Period::Week.contains(d(2026, 12, 7), today));
        assert!(!Period::Week.contains(d(2026, 12, 6), today));
        assert!(Period::Month.contains(d(2026, 12, 1), today));
        assert!(!Period::Month.contains(d(2026, 11, 30), today));
        assert!(Period::Older.contains(d(2026, 11, 30), today));
        assert!(!Period::Older.contains(d(2026, 12, 1), today));
        // on a Monday "this week" is just today
        let monday = d(2026, 12, 7);
        assert!(Period::Week.contains(monday, monday));
        assert!(!Period::Week.contains(d(2026, 12, 6), monday));
    }

    #[test]
    fn filter_ignores_case() {
        let es = [entry("Invoice.png", 1), entry("vacation.jpg", 2)];
        assert_eq!(filter(&es, "INVO").len(), 1);
        assert_eq!(filter(&es, "  ").len(), 2);
        assert!(filter(&es, "xyz").is_empty());
    }

    #[test]
    fn filter_wildcards_and_regex() {
        let m = |q: &str, n: &str| Matcher::new(q).matches(n);
        let n = "SC_2026-12-11_11-11-15.png";
        assert!(m("*11_11**11-15*", n));
        assert!(m("11_11*15", n));
        assert!(m("sc_2026-1?-11", n));
        assert!(!m("*12_11*", n));
        assert!(m("/^sc_2026-12-\\d+_11/", n));
        assert!(m("-1[01]-15", n));
        assert!(m("11.*15", n));
        assert!(!m("^SC_2025", n));
        // unfinished expression falls back to plain text
        assert!(!m("(11", n));
        assert!(m("png", n));
    }

    #[test]
    fn cleanup_only_own_beyond_limit() {
        let es = [
            entry("ScreenCraft_2026-11-30_10-00-00.png", 1),
            entry("ScreenCraft_2026-11-30_12-00-00.png", 2),
            entry("ScreenCraft_2026-11-30_11-00-00.png", 3),
            entry("Vacation.png", 0),
        ];
        assert!(cleanup_candidates(&es, 0).is_empty());
        let gone = cleanup_candidates(&es, 2);
        assert_eq!(gone, [PathBuf::from("ScreenCraft_2026-11-30_10-00-00.png")]);
        assert!(cleanup_candidates(&es, 10).is_empty());
    }

    #[test]
    fn cleanup_with_old_and_new_prefix() {
        let es = [
            entry("ScreenCraft_2026-12-10_10-00-00.png", 1),
            entry("SC_2026-12-11_10-00-00.png", 2),
        ];
        // the old image goes, the new one stays
        assert_eq!(
            cleanup_candidates(&es, 1),
            [PathBuf::from("ScreenCraft_2026-12-10_10-00-00.png")]
        );
    }

    #[test]
    fn rename_without_overwriting() {
        let t = Tmp::new("rename");
        let a = t.0.join("a.png");
        let b = t.0.join("b.png");
        std::fs::write(&a, "a").unwrap();
        std::fs::write(&b, "b").unwrap();
        assert!(rename(&a, "b").is_err());
        assert!(rename(&a, "x/y").is_err());
        assert!(rename(&a, " ").is_err());
        let c = rename(&a, "new").unwrap();
        assert_eq!(c, t.0.join("new.png"));
        assert!(c.exists() && !a.exists());
        assert_eq!(std::fs::read_to_string(&b).unwrap(), "b");
    }

    #[test]
    fn new_capture_and_import() {
        let t = Tmp::new("save");
        let now = chrono::NaiveDate::from_ymd_opt(2026, 11, 30)
            .unwrap()
            .and_hms_opt(8, 0, 0)
            .unwrap();
        let p1 = save_new(&t.0, &RgbaImage::new(3, 3), now).unwrap();
        let p2 = save_new(&t.0, &RgbaImage::new(3, 3), now).unwrap();
        assert_ne!(p1, p2);
        assert!(naming::is_screencraft_name(
            &p2.file_name().unwrap().to_string_lossy()
        ));

        let src = Tmp::new("src");
        let f = src.0.join("Photo.png");
        RgbaImage::new(1, 1).save(&f).unwrap();
        std::fs::write(src.0.join("x.txt"), "x").unwrap();
        let imported = import_files(&t.0, &[f.clone(), f.clone(), src.0.join("x.txt")]).unwrap();
        assert_eq!(imported.len(), 2);
        assert!(imported[1].ends_with("Photo_2.png"));
        assert_eq!(p1.parent().unwrap(), images_dir(&t.0));
        assert_eq!(imported[0].parent().unwrap(), images_dir(&t.0));

        let clip = src.0.join("Clip.mp4");
        std::fs::write(&clip, "v").unwrap();
        let imported = import_files(&t.0, &[clip]).unwrap();
        assert_eq!(imported[0].parent().unwrap(), videos_dir(&t.0));
        // the library reads the subfolders
        assert_eq!(list(&t.0).unwrap().len(), 5);
    }

    #[test]
    fn loose_files_are_sorted_into_subfolders() {
        let t = Tmp::new("sort");
        let img = t.0.join("SC_2026-12-01_08-00-00.png");
        let vid = t.0.join("SC_2026-12-01_09-00-00.mp4");
        let taken = t.0.join("SC_2026-12-01_10-00-00.png");
        for p in [&img, &vid, &taken] {
            std::fs::write(p, "x").unwrap();
        }
        std::fs::write(subtitles_sidecar(&vid), "1").unwrap();
        std::fs::write(t.0.join("notes.txt"), "x").unwrap();
        let (_, json) = crate::document::Project::paths_for(&img).unwrap();
        std::fs::create_dir_all(json.parent().unwrap()).unwrap();
        std::fs::write(&json, "{}").unwrap();
        // a file with the same name already in the subfolder stays where it is
        std::fs::create_dir_all(images_dir(&t.0)).unwrap();
        std::fs::write(images_dir(&t.0).join("SC_2026-12-01_10-00-00.png"), "y").unwrap();

        assert_eq!(sort_into_folders(&t.0).unwrap(), 2);
        let new_img = images_dir(&t.0).join("SC_2026-12-01_08-00-00.png");
        let new_vid = videos_dir(&t.0).join("SC_2026-12-01_09-00-00.mp4");
        assert!(new_img.exists() && new_vid.exists() && taken.exists());
        assert!(subtitles_sidecar(&new_vid).exists());
        assert!(crate::document::Project::paths_for(&new_img)
            .unwrap()
            .1
            .exists());
        assert!(t.0.join("notes.txt").exists());
        assert_eq!(sort_into_folders(&t.0).unwrap(), 0);
    }

    fn subtitles_sidecar(p: &Path) -> PathBuf {
        crate::subtitles::sidecar(p)
    }
}
