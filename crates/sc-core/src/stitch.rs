//! Bilder aneinanderfügen (REQ-15).

use image::{Rgba, RgbaImage};

/// Fügt Bilder untereinander (`vertical`) oder nebeneinander zusammen, bündig links bzw. oben,
/// auf weißem Grund. `None` bei leerer Liste.
pub fn stitch(images: &[RgbaImage], vertical: bool) -> Option<RgbaImage> {
    if images.is_empty() {
        return None;
    }
    let (w, h) = if vertical {
        (
            images.iter().map(|i| i.width()).max()?,
            images.iter().map(|i| i.height()).sum(),
        )
    } else {
        (
            images.iter().map(|i| i.width()).sum(),
            images.iter().map(|i| i.height()).max()?,
        )
    };
    let mut out = RgbaImage::from_pixel(w, h, Rgba([255, 255, 255, 255]));
    let mut offset = 0i64;
    for img in images {
        let (x, y) = if vertical { (0, offset) } else { (offset, 0) };
        image::imageops::overlay(&mut out, img, x, y);
        offset += i64::from(if vertical { img.height() } else { img.width() });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn untereinander_und_nebeneinander() {
        let a = RgbaImage::from_pixel(10, 5, Rgba([255, 0, 0, 255]));
        let b = RgbaImage::from_pixel(4, 8, Rgba([0, 0, 255, 255]));
        let v = stitch(&[a.clone(), b.clone()], true).unwrap();
        assert_eq!(v.dimensions(), (10, 13));
        assert_eq!(v.get_pixel(0, 5).0, [0, 0, 255, 255]);
        assert_eq!(v.get_pixel(9, 12).0, [255, 255, 255, 255]);
        let h = stitch(&[a, b], false).unwrap();
        assert_eq!(h.dimensions(), (14, 8));
        assert_eq!(h.get_pixel(10, 0).0, [0, 0, 255, 255]);
        assert!(stitch(&[], true).is_none());
    }
}
