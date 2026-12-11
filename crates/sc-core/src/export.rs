//! Bildformate schreiben (REQ-22).

use anyhow::{Context, Result};
use image::codecs::jpeg::JpegEncoder;
use image::codecs::webp::WebPEncoder;
use image::{DynamicImage, ImageFormat, RgbImage, RgbaImage};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Png,
    Jpeg,
    Bmp,
    Tiff,
    WebP,
}

impl Format {
    pub const ALL: [Format; 5] = [
        Format::Png,
        Format::Jpeg,
        Format::Bmp,
        Format::Tiff,
        Format::WebP,
    ];

    pub fn extension(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Jpeg => "jpg",
            Format::Bmp => "bmp",
            Format::Tiff => "tif",
            Format::WebP => "webp",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Format::Png => "PNG",
            Format::Jpeg => "JPEG",
            Format::Bmp => "BMP",
            Format::Tiff => "TIFF",
            Format::WebP => "WebP (lossless)",
        }
    }

    pub fn from_path(path: &Path) -> Option<Format> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        Some(match ext.as_str() {
            "png" => Format::Png,
            "jpg" | "jpeg" => Format::Jpeg,
            "bmp" => Format::Bmp,
            "tif" | "tiff" => Format::Tiff,
            "webp" => Format::WebP,
            _ => return None,
        })
    }
}

/// Speichert ein Bild; das Format ergibt sich aus der Endung, sonst PNG.
pub fn save(img: &RgbaImage, path: &Path, jpeg_quality: u8) -> Result<()> {
    let format = Format::from_path(path).unwrap_or(Format::Png);
    save_as(img, path, format, jpeg_quality)
}

/// Speichert ein Bild im angegebenen Format.
pub fn save_as(img: &RgbaImage, path: &Path, format: Format, jpeg_quality: u8) -> Result<()> {
    let ctx = || format!("{} cannot be written", path.display());
    match format {
        Format::Png => img
            .save_with_format(path, ImageFormat::Png)
            .with_context(ctx),
        Format::Bmp => img
            .save_with_format(path, ImageFormat::Bmp)
            .with_context(ctx),
        Format::Tiff => img
            .save_with_format(path, ImageFormat::Tiff)
            .with_context(ctx),
        Format::Jpeg => {
            let file = BufWriter::new(File::create(path).with_context(ctx)?);
            let enc = JpegEncoder::new_with_quality(file, jpeg_quality.clamp(1, 100));
            DynamicImage::ImageRgb8(flatten_on_white(img))
                .write_with_encoder(enc)
                .with_context(ctx)
        }
        Format::WebP => {
            let file = BufWriter::new(File::create(path).with_context(ctx)?);
            DynamicImage::ImageRgba8(img.clone())
                .write_with_encoder(WebPEncoder::new_lossless(file))
                .with_context(ctx)
        }
    }
}

/// Entfernt Transparenz, indem auf Weiß gemischt wird (für JPEG).
pub fn flatten_on_white(img: &RgbaImage) -> RgbImage {
    RgbImage::from_fn(img.width(), img.height(), |x, y| {
        let [r, g, b, a] = img.get_pixel(x, y).0;
        let a = u32::from(a);
        let mix = |c: u8| ((u32::from(c) * a + 255 * (255 - a)) / 255) as u8;
        image::Rgb([mix(r), mix(g), mix(b)])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alle_formate_rundlaufend() {
        let dir = std::env::temp_dir().join(format!("sc-export-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let img = RgbaImage::from_fn(31, 17, |x, y| {
            image::Rgba([x as u8 * 8, y as u8 * 15, 77, 255])
        });
        for f in Format::ALL {
            let path = dir.join(format!("bild.{}", f.extension()));
            save(&img, &path, 95).unwrap();
            let back = image::open(&path).unwrap().to_rgba8();
            assert_eq!(back.dimensions(), (31, 17), "{f:?}");
            if f != Format::Jpeg {
                assert_eq!(back, img, "{f:?} verlustbehaftet");
            }
            assert_eq!(Format::from_path(&path), Some(f));
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn transparenz_wird_fuer_jpeg_weiss() {
        let img = RgbaImage::from_pixel(2, 2, image::Rgba([0, 0, 0, 0]));
        assert_eq!(flatten_on_white(&img).get_pixel(0, 0).0, [255, 255, 255]);
    }
}
