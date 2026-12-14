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
    /// Reference content dimensions (width, height) used for uniform visual-area scaling.
    pub reference_size: (u32, u32),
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

const ALPHA_CONTENT_THRESHOLD: u8 = 10;
const NORMALIZE_PADDING: u32 = 2;

/// Trims dead transparent margins consistently across moods and returns a reference `(w, h)`.
///
/// - When all non-empty frames across all moods share identical dimensions, a single union
///   bounding box is computed across all moods so relative motion stays exact.
/// - When frame dimensions vary between moods, each mood uses its own union bounding box.
pub fn normalize_mood_images(groups: &mut [Vec<RgbaImage>; 5]) -> (u32, u32) {
    let mut common_dims: Option<(u32, u32)> = None;
    let mut uniform_dims = true;
    let mut any = false;

    for group in groups.iter() {
        for img in group {
            any = true;
            let dims = (img.width(), img.height());
            match common_dims {
                None => common_dims = Some(dims),
                Some(d) if d != dims => uniform_dims = false,
                _ => {}
            }
        }
    }

    if !any {
        return (440, 440);
    }

    if uniform_dims {
        if let Some((w, h)) = common_dims {
            if let Some((cx, cy, cw, ch)) =
                union_opaque_bbox(groups.iter().flat_map(|g| g.iter()), w, h)
            {
                for group in groups.iter_mut() {
                    for img in group.iter_mut() {
                        *img = imageops::crop_imm(img, cx, cy, cw, ch).to_image();
                    }
                }
            }
        }
    } else {
        for group in groups.iter_mut() {
            let Some(first) = group.first() else {
                continue;
            };
            let (gw, gh) = (first.width(), first.height());
            let same_in_group = group.iter().all(|im| im.width() == gw && im.height() == gh);
            if same_in_group {
                if let Some((cx, cy, cw, ch)) = union_opaque_bbox(group.iter(), gw, gh) {
                    for img in group.iter_mut() {
                        *img = imageops::crop_imm(img, cx, cy, cw, ch).to_image();
                    }
                }
            } else {
                for img in group.iter_mut() {
                    if let Some((cx, cy, cw, ch)) =
                        union_opaque_bbox(std::iter::once(&*img), img.width(), img.height())
                    {
                        *img = imageops::crop_imm(img, cx, cy, cw, ch).to_image();
                    }
                }
            }
        }
    }

    primary_reference_size(groups)
}

pub fn primary_reference_size(groups: &[Vec<RgbaImage>; 5]) -> (u32, u32) {
    let pick = groups[Mood::Rest.index()]
        .first()
        .or_else(|| groups[Mood::Typing.index()].first())
        .or_else(|| groups.iter().find_map(|g| g.first()));
    pick.map(|img| (img.width().max(1), img.height().max(1)))
        .unwrap_or((440, 440))
}

fn union_opaque_bbox<'a>(
    images: impl Iterator<Item = &'a RgbaImage>,
    img_w: u32,
    img_h: u32,
) -> Option<(u32, u32, u32, u32)> {
    let mut min_x = u32::MAX;
    let mut min_y = u32::MAX;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut found = false;

    for img in images {
        for (x, y, px) in img.enumerate_pixels() {
            if px.0[3] > ALPHA_CONTENT_THRESHOLD {
                found = true;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }

    if !found {
        return None;
    }

    let x0 = min_x.saturating_sub(NORMALIZE_PADDING);
    let y0 = min_y.saturating_sub(NORMALIZE_PADDING);
    let x1 = (max_x + 1 + NORMALIZE_PADDING).min(img_w);
    let y1 = (max_y + 1 + NORMALIZE_PADDING).min(img_h);
    let cw = x1.saturating_sub(x0);
    let ch = y1.saturating_sub(y0);
    if cw == 0 || ch == 0 {
        None
    } else {
        Some((x0, y0, cw, ch))
    }
}
