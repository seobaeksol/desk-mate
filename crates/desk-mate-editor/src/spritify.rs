use std::collections::VecDeque;
use std::fs;
use std::io::Cursor;
use std::path::Path;

use desk_mate_skin::decode_gif_bytes;
use image::imageops::{self, FilterType};
use image::{ImageReader, RgbaImage};

use crate::project::EditorError;

#[derive(Debug, Clone)]
pub struct DecodedInput {
    pub frames: Vec<RgbaImage>,
    pub suggested_fps: Option<f64>,
}

pub fn decode_input_file(path: &Path) -> Result<DecodedInput, EditorError> {
    let bytes = fs::read(path)?;
    let is_gif = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("gif"))
        .unwrap_or(false);

    if is_gif {
        let (frames, suggested_fps) = decode_gif_bytes(&bytes)?;
        if frames.is_empty() {
            return Err(EditorError::EmptyInput);
        }
        return Ok(DecodedInput {
            frames,
            suggested_fps,
        });
    }

    let img = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()?
        .decode()?
        .to_rgba8();
    Ok(DecodedInput {
        frames: vec![img],
        suggested_fps: None,
    })
}

/// Slices a uniform sprite sheet into frames, skipping completely transparent cells.
pub fn slice_grid(
    img: &RgbaImage,
    rows: u32,
    cols: u32,
    margin: u32,
    spacing: u32,
) -> Vec<RgbaImage> {
    let rows = rows.max(1);
    let cols = cols.max(1);
    let avail_w = img
        .width()
        .saturating_sub(margin.saturating_mul(2))
        .saturating_sub(spacing.saturating_mul(cols.saturating_sub(1)));
    let avail_h = img
        .height()
        .saturating_sub(margin.saturating_mul(2))
        .saturating_sub(spacing.saturating_mul(rows.saturating_sub(1)));
    let cell_w = avail_w / cols;
    let cell_h = avail_h / rows;
    if cell_w == 0 || cell_h == 0 {
        return Vec::new();
    }

    let mut out = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let x = margin + c * (cell_w + spacing);
            let y = margin + r * (cell_h + spacing);
            if x + cell_w > img.width() || y + cell_h > img.height() {
                continue;
            }
            let crop = imageops::crop_imm(img, x, y, cell_w, cell_h).to_image();
            if crop.pixels().any(|p| p.0[3] > 0) {
                out.push(crop);
            }
        }
    }
    out
}

/// Automatically detects opaque connected components on a transparent sheet.
pub fn slice_auto_components(img: &RgbaImage, min_area: u32) -> Vec<RgbaImage> {
    let w = img.width();
    let h = img.height();
    let total = (w as usize) * (h as usize);
    let mut visited = vec![false; total];
    let mut queue = VecDeque::new();
    let mut boxes: Vec<(u32, u32, u32, u32)> = Vec::new();

    for y in 0..h {
        for x in 0..w {
            let start = (y as usize) * (w as usize) + (x as usize);
            if visited[start] || img.get_pixel(x, y).0[3] == 0 {
                continue;
            }
            visited[start] = true;
            queue.push_back((x, y));
            let (mut min_x, mut max_x, mut min_y, mut max_y) = (x, x, y, y);
            let mut area: u32 = 0;

            while let Some((cx, cy)) = queue.pop_front() {
                area = area.saturating_add(1);
                min_x = min_x.min(cx);
                max_x = max_x.max(cx);
                min_y = min_y.min(cy);
                max_y = max_y.max(cy);

                let neighbors = [
                    (cx.wrapping_sub(1), cy, cx > 0),
                    (cx + 1, cy, cx + 1 < w),
                    (cx, cy.wrapping_sub(1), cy > 0),
                    (cx, cy + 1, cy + 1 < h),
                ];
                for (nx, ny, ok) in neighbors {
                    if !ok {
                        continue;
                    }
                    let nidx = (ny as usize) * (w as usize) + (nx as usize);
                    if visited[nidx] || img.get_pixel(nx, ny).0[3] == 0 {
                        continue;
                    }
                    visited[nidx] = true;
                    queue.push_back((nx, ny));
                }
            }

            if area >= min_area.max(1) {
                boxes.push((min_x, min_y, max_x - min_x + 1, max_y - min_y + 1));
            }
        }
    }

    // Sort top-to-bottom (row-grouped), then left-to-right
    boxes.sort_by(|a, b| {
        let row_tol = a.3.min(b.3) / 2;
        if a.1.abs_diff(b.1) <= row_tol {
            a.0.cmp(&b.0)
        } else {
            a.1.cmp(&b.1)
        }
    });

    boxes
        .into_iter()
        .map(|(x, y, bw, bh)| imageops::crop_imm(img, x, y, bw, bh).to_image())
        .collect()
}

/// Trims transparent borders and aligns all frames into a shared bottom-center bounding box.
pub fn auto_trim_and_align(
    frames: &[RgbaImage],
    max_dim: Option<u32>,
    pixel_art: bool,
) -> Vec<RgbaImage> {
    if frames.is_empty() {
        return Vec::new();
    }

    let mut trimmed = Vec::with_capacity(frames.len());
    let mut union_w = 1u32;
    let mut union_h = 1u32;

    for frame in frames {
        let crop = trim_alpha(frame);
        union_w = union_w.max(crop.width());
        union_h = union_h.max(crop.height());
        trimmed.push(crop);
    }

    let scale = if let Some(limit) = max_dim {
        let longest = union_w.max(union_h);
        if longest > limit && limit > 0 {
            limit as f32 / longest as f32
        } else {
            1.0
        }
    } else {
        1.0
    };

    let out_w = ((union_w as f32 * scale).round() as u32).max(1);
    let out_h = ((union_h as f32 * scale).round() as u32).max(1);
    let filter = if pixel_art {
        FilterType::Nearest
    } else {
        FilterType::CatmullRom
    };

    let mut aligned = Vec::with_capacity(trimmed.len());
    for crop in trimmed {
        let mut canvas = RgbaImage::new(out_w, out_h);
        let scaled = if (scale - 1.0).abs() > 1e-4 {
            let sw = ((crop.width() as f32 * scale).round() as u32).max(1);
            let sh = ((crop.height() as f32 * scale).round() as u32).max(1);
            imageops::resize(&crop, sw, sh, filter)
        } else {
            crop
        };
        let ox = (out_w as i64 - scaled.width() as i64) / 2;
        let oy = out_h as i64 - scaled.height() as i64;
        imageops::overlay(&mut canvas, &scaled, ox, oy);
        aligned.push(canvas);
    }
    aligned
}

fn trim_alpha(img: &RgbaImage) -> RgbaImage {
    let w = img.width();
    let h = img.height();
    let mut min_x = w;
    let mut min_y = h;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut found = false;

    for y in 0..h {
        for x in 0..w {
            if img.get_pixel(x, y).0[3] > 0 {
                found = true;
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            }
        }
    }

    if !found {
        return img.clone();
    }
    imageops::crop_imm(img, min_x, min_y, max_x - min_x + 1, max_y - min_y + 1).to_image()
}
