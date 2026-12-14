use std::io::Cursor;

use desk_mate_core::Mood;
use image::codecs::gif::GifDecoder;
use image::imageops::{self, FilterType};
use image::{AnimationDecoder, RgbaImage};

use crate::config::SkinConfig;

pub const TRAY_ICON_SIZE: u32 = 32;

#[derive(Debug, Clone)]
pub struct SpriteFrame {
    pub width: u32,
    pub height: u32,
    /// Premultiplied RGBA8 bytes ready for `tiny-skia`.
    pub premul_rgba: Vec<u8>,
}

impl SpriteFrame {
    pub fn from_rgba_image(img: &RgbaImage) -> Self {
        let premul_rgba = premultiply_rgba(img.as_raw());
        Self {
            width: img.width(),
            height: img.height(),
            premul_rgba,
        }
    }

    pub fn to_rgba_image(&self) -> RgbaImage {
        let straight = unpremultiply_rgba(&self.premul_rgba);
        RgbaImage::from_raw(self.width, self.height, straight)
            .unwrap_or_else(|| RgbaImage::new(self.width.max(1), self.height.max(1)))
    }
}

#[derive(Debug, Clone)]
pub struct LoadedSkin {
    pub id: String,
    pub display_name: String,
    pub is_built_in: bool,
    pub config: SkinConfig,
    pub sprites: [Vec<SpriteFrame>; 5],
    /// Straight RGBA8 bytes sized `TRAY_ICON_SIZE x TRAY_ICON_SIZE`.
    pub tray_rgba: Vec<u8>,
}

impl LoadedSkin {
    pub fn frame_counts(&self) -> [usize; 5] {
        [
            self.sprites[0].len(),
            self.sprites[1].len(),
            self.sprites[2].len(),
            self.sprites[3].len(),
            self.sprites[4].len(),
        ]
    }

    pub fn frame_for(&self, mood: Mood, index: usize) -> Option<&SpriteFrame> {
        let list = &self.sprites[mood.index()];
        if list.is_empty() {
            return None;
        }
        Some(&list[index % list.len()])
    }
}

pub fn premultiply_rgba(src: &[u8]) -> Vec<u8> {
    let mut out = src.to_vec();
    for px in out.chunks_exact_mut(4) {
        let a = px[3] as u16;
        if a == 0 {
            px[0] = 0;
            px[1] = 0;
            px[2] = 0;
        } else if a < 255 {
            px[0] = ((px[0] as u16 * a + 127) / 255) as u8;
            px[1] = ((px[1] as u16 * a + 127) / 255) as u8;
            px[2] = ((px[2] as u16 * a + 127) / 255) as u8;
        }
    }
    out
}

pub fn unpremultiply_rgba(src: &[u8]) -> Vec<u8> {
    let mut out = src.to_vec();
    for px in out.chunks_exact_mut(4) {
        let a = px[3] as u32;
        if a == 0 {
            px[0] = 0;
            px[1] = 0;
            px[2] = 0;
        } else if a < 255 {
            px[0] = ((px[0] as u32 * 255 + a / 2) / a).min(255) as u8;
            px[1] = ((px[1] as u32 * 255 + a / 2) / a).min(255) as u8;
            px[2] = ((px[2] as u32 * 255 + a / 2) / a).min(255) as u8;
        }
    }
    out
}

pub fn resize_square_rgba(src: &RgbaImage, size: u32, pixel_art: bool) -> Vec<u8> {
    let mut canvas = RgbaImage::new(size, size);
    if src.width() == 0 || src.height() == 0 {
        return canvas.into_raw();
    }
    let scale = (size as f32 / src.width() as f32).min(size as f32 / src.height() as f32);
    let w = (src.width() as f32 * scale).round().max(1.0) as u32;
    let h = (src.height() as f32 * scale).round().max(1.0) as u32;
    let filter = if pixel_art {
        FilterType::Nearest
    } else {
        FilterType::CatmullRom
    };
    let resized = imageops::resize(src, w, h, filter);
    let ox = (size as i64 - w as i64) / 2;
    let oy = (size as i64 - h as i64) / 2;
    imageops::overlay(&mut canvas, &resized, ox, oy);
    canvas.into_raw()
}

/// Decodes an animated GIF into straight RGBA frames plus median frame delay (in ms).
pub fn decode_gif_bytes(bytes: &[u8]) -> Result<(Vec<RgbaImage>, Option<f64>), image::ImageError> {
    let decoder = GifDecoder::new(Cursor::new(bytes))?;
    let frames = decoder.into_frames().collect_frames()?;
    let mut images = Vec::with_capacity(frames.len());
    let mut delays_ms = Vec::with_capacity(frames.len());
    for frame in frames {
        let (num, den) = frame.delay().numer_denom_ms();
        if den > 0 && num > 0 {
            delays_ms.push(num as f64 / den as f64);
        }
        images.push(frame.into_buffer());
    }
    let suggested_fps = if delays_ms.is_empty() {
        None
    } else {
        delays_ms.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let median_ms = delays_ms[delays_ms.len() / 2].max(16.0);
        Some((1000.0 / median_ms).clamp(1.0, 60.0).round())
    };
    Ok((images, suggested_fps))
}
