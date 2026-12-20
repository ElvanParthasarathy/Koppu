//! Pure-Rust background image format converter (`Convert to ›` context submenu).
//! Supports standard raster formats already enabled in `image` plus embedded previews of camera
//! RAW files (`arke_core::raw`).

use std::path::{Path, PathBuf};

use gpui::Context;
use image::{DynamicImage, ImageFormat, Rgb, RgbImage, imageops::FilterType};

use super::{AppEvent, Explorer};

/// Output formats offered by the `Convert to ›` submenu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConvertFormat {
    Png,
    Jpeg,
    Webp,
    Bmp,
    Gif,
    Tiff,
    Ico,
}

impl ConvertFormat {
    pub(crate) const ALL: [Self; 7] = [
        Self::Png,
        Self::Jpeg,
        Self::Webp,
        Self::Bmp,
        Self::Gif,
        Self::Tiff,
        Self::Ico,
    ];

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG (.png)",
            Self::Jpeg => "JPEG (.jpg)",
            Self::Webp => "WebP (.webp)",
            Self::Bmp => "BMP (.bmp)",
            Self::Gif => "GIF (.gif)",
            Self::Tiff => "TIFF (.tiff)",
            Self::Ico => "ICO (.ico)",
        }
    }

    pub(crate) const fn ext(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Webp => "webp",
            Self::Bmp => "bmp",
            Self::Gif => "gif",
            Self::Tiff => "tiff",
            Self::Ico => "ico",
        }
    }

    const fn image_format(self) -> ImageFormat {
        match self {
            Self::Png => ImageFormat::Png,
            Self::Jpeg => ImageFormat::Jpeg,
            Self::Webp => ImageFormat::WebP,
            Self::Bmp => ImageFormat::Bmp,
            Self::Gif => ImageFormat::Gif,
            Self::Tiff => ImageFormat::Tiff,
            Self::Ico => ImageFormat::Ico,
        }
    }

    fn matches_ext(self, ext: &str) -> bool {
        match self {
            Self::Jpeg => matches!(ext, "jpg" | "jpeg"),
            Self::Tiff => matches!(ext, "tif" | "tiff"),
            other => ext == other.ext(),
        }
    }
}

/// Whether `path` can be decoded and converted by the built-in image converter.
pub(crate) fn can_convert_image(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    let ext = ext.to_ascii_lowercase();
    matches!(
        ext.as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "tif" | "tiff" | "ico"
    ) || arke_core::raw::is_raw_extension(&ext)
}

/// Output formats offered for a file with extension `ext` (omitting its own current format).
pub(crate) fn convert_targets(ext: &str) -> Vec<ConvertFormat> {
    let ext = ext.to_ascii_lowercase();
    ConvertFormat::ALL
        .into_iter()
        .filter(|fmt| !fmt.matches_ext(&ext))
        .collect()
}

fn decode_image(path: &Path) -> Result<DynamicImage, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if arke_core::raw::is_raw_extension(&ext) {
        let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
        let preview = arke_core::raw::embedded_preview(&mut file)
            .ok_or_else(|| "No embedded preview found in RAW file".to_owned())?;
        return image::load_from_memory(&preview.jpeg).map_err(|e| e.to_string());
    }
    image::ImageReader::open(path)
        .map_err(|e| e.to_string())?
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .decode()
        .map_err(|e| e.to_string())
}

fn unique_output(src: &Path, fmt: ConvertFormat) -> PathBuf {
    let dir = src.parent().unwrap_or_else(|| Path::new("."));
    let stem = src
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "converted".to_owned());
    let ext = fmt.ext();
    let first = dir.join(format!("{stem}.{ext}"));
    if !first.exists() {
        return first;
    }
    for n in 1..1000 {
        let candidate = dir.join(format!("{stem} ({n}).{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    first
}

fn flatten_on_white(img: &DynamicImage) -> RgbImage {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut rgb = RgbImage::new(w, h);
    for (x, y, px) in rgba.enumerate_pixels() {
        let a = f32::from(px[3]) / 255.;
        let inv = 1. - a;
        let blend = |c: u8| (f32::from(c) * a + 255. * inv).round().clamp(0., 255.) as u8;
        rgb.put_pixel(x, y, Rgb([blend(px[0]), blend(px[1]), blend(px[2])]));
    }
    rgb
}

fn save_converted(src: &Path, fmt: ConvertFormat) -> Result<PathBuf, String> {
    let decoded = decode_image(src)?;
    let out = unique_output(src, fmt);
    let result = match fmt {
        ConvertFormat::Jpeg => {
            let rgb = flatten_on_white(&decoded);
            rgb.save_with_format(&out, ImageFormat::Jpeg)
        }
        ConvertFormat::Ico => {
            let resized = if decoded.width() > 256 || decoded.height() > 256 {
                decoded.resize(256, 256, FilterType::Lanczos3)
            } else {
                decoded
            };
            resized.save_with_format(&out, ImageFormat::Ico)
        }
        _ => decoded.save_with_format(&out, fmt.image_format()),
    };
    result.map_err(|e| e.to_string())?;
    Ok(out)
}

impl Explorer {
    /// Converts `paths` to `format` on a background thread and reports the outcome via toast.
    pub(super) fn start_convert(
        &mut self,
        paths: Vec<PathBuf>,
        format: ConvertFormat,
        _cx: &mut Context<Self>,
    ) {
        if paths.is_empty() {
            return;
        }
        let tx = self.events_tx.clone();
        std::thread::spawn(move || {
            let mut ok = Vec::new();
            let mut first_err = None;
            for src in paths {
                match save_converted(&src, format) {
                    Ok(out) => ok.push(out),
                    Err(err) if first_err.is_none() => first_err = Some(err),
                    Err(_) => {}
                }
            }
            let notice = match (ok.as_slice(), first_err) {
                ([one], None) => {
                    let name = one
                        .file_name()
                        .map_or_default(|n| n.to_string_lossy().into_owned());
                    Ok(format!("Converted to {name}"))
                }
                (many, None) => Ok(format!("Converted {} files to {}", many.len(), format.ext().to_ascii_uppercase())),
                ([], Some(err)) => Err(format!("Convert failed: {err}")),
                (many, Some(err)) => Err(format!("Converted {}, failed: {err}", many.len())),
            };
            let _ = tx.send(AppEvent::Notice(notice));
        });
    }
}
