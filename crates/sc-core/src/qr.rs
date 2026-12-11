//! QR-Codes in einem Bild lesen (REQ-16).

use image::RgbaImage;

/// Liefert die Inhalte aller lesbaren QR-Codes im Bild.
pub fn decode(img: &RgbaImage) -> Vec<String> {
    let (w, h) = img.dimensions();
    let mut prepared =
        rqrr::PreparedImage::prepare_from_greyscale(w as usize, h as usize, |x, y| {
            let [r, g, b, a] = img.get_pixel(x as u32, y as u32).0;
            let lum = (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000;
            // Transparenz wie Weiß behandeln
            let a = u32::from(a);
            ((lum * a + 255 * (255 - a)) / 255) as u8
        });
    prepared
        .detect_grids()
        .into_iter()
        .filter_map(|g| g.decode().ok().map(|(_, text)| text))
        .collect()
}

/// Nur http- und https-Adressen dürfen nach Bestätigung geöffnet werden.
pub fn is_web_link(text: &str) -> bool {
    let t = text.trim().to_ascii_lowercase();
    (t.starts_with("https://") || t.starts_with("http://")) && !t.contains(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use super::*;
    use qrcode::{Color as QrColor, QrCode};

    fn qr_image(text: &str) -> RgbaImage {
        let code = QrCode::new(text.as_bytes()).unwrap();
        let n = code.width() as u32;
        let colors = code.to_colors();
        let scale = 6;
        let quiet = 4;
        let size = (n + 2 * quiet) * scale;
        RgbaImage::from_fn(size, size, |x, y| {
            let (mx, my) = (x / scale, y / scale);
            let dark = mx >= quiet
                && my >= quiet
                && mx < n + quiet
                && my < n + quiet
                && colors[((my - quiet) * n + (mx - quiet)) as usize] == QrColor::Dark;
            if dark {
                image::Rgba([0, 0, 0, 255])
            } else {
                image::Rgba([255, 255, 255, 255])
            }
        })
    }

    #[test]
    fn liest_erzeugten_code() {
        let img = qr_image("https://example.org/screencraft");
        assert_eq!(decode(&img), ["https://example.org/screencraft"]);
    }

    #[test]
    fn leeres_bild_ohne_treffer() {
        assert!(decode(&RgbaImage::from_pixel(50, 50, image::Rgba([255; 4]))).is_empty());
    }

    #[test]
    fn nur_weblinks_oeffnen() {
        assert!(is_web_link("https://example.org"));
        assert!(is_web_link("HTTP://x.de/a"));
        assert!(!is_web_link("file:///C:/Windows"));
        assert!(!is_web_link("javascript:alert(1)"));
        assert!(!is_web_link("https://a b"));
    }
}
