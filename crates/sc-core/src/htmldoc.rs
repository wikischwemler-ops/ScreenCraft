//! HTML-Dokument aus Bildern (REQ-17).

use crate::naming;
use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};

/// Erzeugt `<dir>/<Titel>/index.html` mit Kopien der Bilder in Reihenfolge.
/// Liefert den Pfad zu `index.html`.
pub fn create(dir: &Path, title: &str, images: &[PathBuf]) -> Result<PathBuf> {
    if images.is_empty() {
        bail!("no images selected");
    }
    let title = title.trim();
    let title = if title.is_empty() { "Document" } else { title };
    let folder_name = sanitize(title);
    let folder = unique_dir(dir, &folder_name);
    let img_dir = folder.join("images");
    std::fs::create_dir_all(&img_dir)
        .with_context(|| format!("{} cannot be created", img_dir.display()))?;

    let mut sections = String::new();
    for (i, src) in images.iter().enumerate() {
        let file = src
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_else(|| format!("image{i}.png"));
        let target_name = format!("{:02}_{}", i + 1, sanitize(&file));
        std::fs::copy(src, img_dir.join(&target_name))
            .with_context(|| format!("{} cannot be copied", src.display()))?;
        let caption = src
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        sections.push_str(&format!(
            "<section>\n<h2>{n}. {cap}</h2>\n<img src=\"images/{src}\" alt=\"{cap}\">\n</section>\n",
            n = i + 1,
            cap = escape(&caption),
            src = escape(&target_name),
        ));
    }

    let html = format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{t}</title>\n<style>\nbody{{font-family:Segoe UI,Arial,sans-serif;max-width:1100px;margin:2rem auto;padding:0 1rem;color:#222}}\nh1{{border-bottom:2px solid #ddd;padding-bottom:.4rem}}\nsection{{margin:2rem 0}}\nimg{{max-width:100%;border:1px solid #ccc;box-shadow:0 2px 6px rgba(0,0,0,.12)}}\n</style>\n</head>\n<body>\n<h1>{t}</h1>\n{sections}</body>\n</html>\n",
        t = escape(title),
    );
    let index = folder.join("index.html");
    std::fs::write(&index, html)
        .with_context(|| format!("{} cannot be written", index.display()))?;
    Ok(index)
}

fn unique_dir(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let base = naming::base_name(chrono::Local::now().naive_local());
    (1u32..)
        .map(|n| dir.join(format!("{name}_{base}_{n}")))
        .find(|p| !p.exists())
        .expect("unendlicher Zähler findet immer einen freien Namen")
}

fn sanitize(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| {
            if c.is_control() || "\\/:*?\"<>|".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_end_matches('.').to_string();
    if trimmed.is_empty() {
        "Document".into()
    } else {
        trimmed
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dokument_enthaelt_alle_bilder_in_reihenfolge() {
        let dir = std::env::temp_dir().join(format!("sc-html-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("Schritt & eins.png");
        let b = dir.join("zwei.png");
        image::RgbaImage::new(2, 2).save(&a).unwrap();
        image::RgbaImage::new(2, 2).save(&b).unwrap();

        let index = create(&dir, "Anleitung: Test", &[b.clone(), a.clone()]).unwrap();
        let html = std::fs::read_to_string(&index).unwrap();
        assert!(index.parent().unwrap().ends_with("Anleitung_ Test"));
        assert!(html.contains("<title>Anleitung: Test</title>"));
        let p_zwei = html.find("1. zwei").unwrap();
        let p_eins = html.find("2. Schritt &amp; eins").unwrap();
        assert!(p_zwei < p_eins);
        assert!(index
            .parent()
            .unwrap()
            .join("images")
            .join("01_zwei.png")
            .exists());

        let again = create(&dir, "Anleitung: Test", &[a]).unwrap();
        assert_ne!(again, index);
        assert!(create(&dir, "x", &[]).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
