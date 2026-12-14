use std::collections::{HashMap, VecDeque};
use std::path::Path;

use image::RgbaImage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BgRemoveMode {
    #[default]
    OuterFloodFill,
    AllMatchingColor,
    LocalAi,
}

#[derive(Debug, Clone)]
pub struct BgRemoveParams {
    pub mode: BgRemoveMode,
    /// Optional RGB background color; `None` auto-samples the dominant 4-corner color.
    pub target_color: Option<[u8; 3]>,
    /// Additional starting coordinates for flood-fill mode.
    pub seed_points: Vec<(u32, u32)>,
    /// Morphological gap-closing radius in pixels (`0..=24`). Seals small gaps in outlines
    /// so white/light character bodies are not erased when removing outer background.
    pub close_gap: u32,
    /// Color distance tolerance in range `0.0..=100.0`.
    pub tolerance: f32,
    /// Edge feathering radius in pixels (`0.0..=10.0`).
    pub feather: f32,
    /// Removes residual background color spill on semi-transparent border pixels.
    pub decontaminate: bool,
    /// Removes isolated opaque specks smaller than this pixel count (`0..=50`).
    pub despeckle: u32,
}

impl Default for BgRemoveParams {
    fn default() -> Self {
        Self {
            mode: BgRemoveMode::OuterFloodFill,
            target_color: None,
            seed_points: Vec::new(),
            close_gap: 10,
            tolerance: 18.0,
            feather: 1.0,
            decontaminate: true,
            despeckle: 4,
        }
    }
}

pub trait BackgroundRemover {
    fn remove_background(&self, img: &RgbaImage, params: &BgRemoveParams) -> RgbaImage;
}

pub struct BuiltInBgRemover;

impl BackgroundRemover for BuiltInBgRemover {
    fn remove_background(&self, img: &RgbaImage, params: &BgRemoveParams) -> RgbaImage {
        let mut out = img.clone();
        let w = out.width();
        let h = out.height();
        if w == 0 || h == 0 {
            return out;
        }

        let target = params
            .target_color
            .unwrap_or_else(|| sample_corner_color(&out));
        // Convert 0..100 tolerance into Euclidean RGB distance (max ~441.67)
        let max_dist = (params.tolerance.clamp(0.0, 100.0) / 100.0) * 441.673;
        let max_dist_sq = max_dist * max_dist;
        let total = (w as usize) * (h as usize);

        let mut removed = vec![false; total];
        match params.mode {
            BgRemoveMode::OuterFloodFill | BgRemoveMode::LocalAi => {
                // LocalAi falls back to outer flood-fill when invoked through the built-in remover.
                let mut barrier = vec![false; total];
                for y in 0..h {
                    for x in 0..w {
                        let idx = (y as usize) * (w as usize) + (x as usize);
                        barrier[idx] = !color_matches(out.get_pixel(x, y).0, target, max_dist_sq);
                    }
                }

                let r = params.close_gap.min(24);
                if r == 0 {
                    outer_flood_fill_plain(&barrier, w, h, &params.seed_points, &mut removed);
                } else {
                    let max_cost = 3 * r;
                    let safe_outer =
                        compute_safe_outer(&barrier, w, h, max_cost, &params.seed_points);
                    if safe_outer.iter().any(|&v| v) {
                        geodesic_expand_to_outline(
                            &barrier,
                            &safe_outer,
                            w,
                            h,
                            max_cost + 2,
                            &mut removed,
                        );
                    } else {
                        // Tiny image fallback where dilation covered the entire border.
                        outer_flood_fill_plain(&barrier, w, h, &params.seed_points, &mut removed);
                    }
                }
            }
            BgRemoveMode::AllMatchingColor => {
                for y in 0..h {
                    for x in 0..w {
                        let idx = (y as usize) * (w as usize) + (x as usize);
                        if color_matches(out.get_pixel(x, y).0, target, max_dist_sq) {
                            removed[idx] = true;
                        }
                    }
                }
            }
        }

        for y in 0..h {
            for x in 0..w {
                let idx = (y as usize) * (w as usize) + (x as usize);
                if removed[idx] {
                    out.get_pixel_mut(x, y).0[3] = 0;
                }
            }
        }

        if params.feather > 0.05 {
            apply_feather(&mut out, &removed, params.feather.clamp(0.0, 10.0));
        }
        if params.decontaminate {
            apply_decontamination(&mut out, &removed, target);
        }
        if params.despeckle > 0 {
            apply_despeckle(&mut out, params.despeckle.min(50));
        }

        out
    }
}

pub fn sample_corner_color(img: &RgbaImage) -> [u8; 3] {
    let w = img.width();
    let h = img.height();
    if w == 0 || h == 0 {
        return [255, 255, 255];
    }
    let corners = [
        (0, 0),
        (w - 1, 0),
        (0, h - 1),
        (w - 1, h - 1),
    ];
    let mut counts: HashMap<[u8; 3], usize> = HashMap::new();
    for (x, y) in corners {
        let px = img.get_pixel(x, y).0;
        // Quantize slightly so JPEG compression artifacts still group together
        let key = [px[0] & 0xF8, px[1] & 0xF8, px[2] & 0xF8];
        *counts.entry(key).or_insert(0) += 1;
    }
    let best_key = counts
        .into_iter()
        .max_by_key(|&(_, count)| count)
        .map(|(k, _)| k)
        .unwrap_or([255, 255, 255]);
    // Return exact pixel from the first matching corner
    for (x, y) in corners {
        let px = img.get_pixel(x, y).0;
        if [px[0] & 0xF8, px[1] & 0xF8, px[2] & 0xF8] == best_key {
            return [px[0], px[1], px[2]];
        }
    }
    best_key
}

fn color_matches(px: [u8; 4], target: [u8; 3], max_dist_sq: f32) -> bool {
    if px[3] == 0 {
        return true;
    }
    let dr = px[0] as f32 - target[0] as f32;
    let dg = px[1] as f32 - target[1] as f32;
    let db = px[2] as f32 - target[2] as f32;
    dr * dr + dg * dg + db * db <= max_dist_sq
}

fn apply_feather(img: &mut RgbaImage, removed: &[bool], radius: f32) {
    let w = img.width() as i32;
    let h = img.height() as i32;
    let r = radius.ceil() as i32;
    if r <= 0 {
        return;
    }
    let mut new_alphas = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let idx = (y as usize) * (w as usize) + (x as usize);
            if removed[idx] {
                continue;
            }
            let a = img.get_pixel(x as u32, y as u32).0[3];
            if a == 0 {
                continue;
            }
            let mut min_dist_sq = (r * r + 1) as f32;
            for dy in -r..=r {
                let ny = y + dy;
                if ny < 0 || ny >= h {
                    continue;
                }
                for dx in -r..=r {
                    let nx = x + dx;
                    if nx < 0 || nx >= w {
                        continue;
                    }
                    let nidx = (ny as usize) * (w as usize) + (nx as usize);
                    if removed[nidx] {
                        let d2 = (dx * dx + dy * dy) as f32;
                        if d2 < min_dist_sq {
                            min_dist_sq = d2;
                        }
                    }
                }
            }
            if min_dist_sq <= radius * radius {
                let factor = (min_dist_sq.sqrt() / (radius + 0.5)).clamp(0.0, 1.0);
                let out_a = (a as f32 * factor).round() as u8;
                new_alphas.push((x as u32, y as u32, out_a));
            }
        }
    }
    for (x, y, a) in new_alphas {
        img.get_pixel_mut(x, y).0[3] = a;
    }
}

fn apply_decontamination(img: &mut RgbaImage, removed: &[bool], bg: [u8; 3]) {
    let w = img.width() as i32;
    let h = img.height() as i32;
    for y in 0..h {
        for x in 0..w {
            let idx = (y as usize) * (w as usize) + (x as usize);
            if removed[idx] {
                continue;
            }
            let px = img.get_pixel(x as u32, y as u32).0;
            let a = px[3];
            if a == 0 || a == 255 {
                continue;
            }
            let alpha = (a as f32 / 255.0).max(0.08);
            let inv = 1.0 - alpha;
            let r = ((px[0] as f32 - bg[0] as f32 * inv) / alpha).clamp(0.0, 255.0) as u8;
            let g = ((px[1] as f32 - bg[1] as f32 * inv) / alpha).clamp(0.0, 255.0) as u8;
            let b = ((px[2] as f32 - bg[2] as f32 * inv) / alpha).clamp(0.0, 255.0) as u8;
            img.get_pixel_mut(x as u32, y as u32).0 = [r, g, b, a];
        }
    }
}

fn apply_despeckle(img: &mut RgbaImage, min_area: u32) {
    let w = img.width();
    let h = img.height();
    let total = (w as usize) * (h as usize);
    let mut visited = vec![false; total];
    let mut queue = VecDeque::new();
    let mut component = Vec::new();

    for y in 0..h {
        for x in 0..w {
            let start = (y as usize) * (w as usize) + (x as usize);
            if visited[start] || img.get_pixel(x, y).0[3] == 0 {
                continue;
            }
            visited[start] = true;
            component.clear();
            queue.push_back((x, y));
            while let Some((cx, cy)) = queue.pop_front() {
                component.push((cx, cy));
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
            if (component.len() as u32) < min_area {
                for &(px, py) in &component {
                    img.get_pixel_mut(px, py).0[3] = 0;
                }
            }
        }
    }
}

fn outer_flood_fill_plain(
    barrier: &[bool],
    w: u32,
    h: u32,
    seed_points: &[(u32, u32)],
    removed: &mut [bool],
) {
    let mut queue = VecDeque::new();
    let try_seed = |x: u32, y: u32, removed: &mut [bool], queue: &mut VecDeque<(u32, u32)>| {
        let idx = (y as usize) * (w as usize) + (x as usize);
        if !removed[idx] && !barrier[idx] {
            removed[idx] = true;
            queue.push_back((x, y));
        }
    };

    for x in 0..w {
        try_seed(x, 0, removed, &mut queue);
        if h > 1 {
            try_seed(x, h - 1, removed, &mut queue);
        }
    }
    for y in 0..h {
        try_seed(0, y, removed, &mut queue);
        if w > 1 {
            try_seed(w - 1, y, removed, &mut queue);
        }
    }
    for &(sx, sy) in seed_points {
        if sx < w && sy < h {
            try_seed(sx, sy, removed, &mut queue);
        }
    }

    while let Some((x, y)) = queue.pop_front() {
        let neighbors = [
            (x.wrapping_sub(1), y, x > 0),
            (x + 1, y, x + 1 < w),
            (x, y.wrapping_sub(1), y > 0),
            (x, y + 1, y + 1 < h),
        ];
        for (nx, ny, ok) in neighbors {
            if !ok {
                continue;
            }
            let nidx = (ny as usize) * (w as usize) + (nx as usize);
            if !removed[nidx] && !barrier[nidx] {
                removed[nidx] = true;
                queue.push_back((nx, ny));
            }
        }
    }
}

/// Pass A (Chamfer 3-4 distance transform from outline barrier) + Pass B (outer BFS on `!dilated`).
fn compute_safe_outer(
    barrier: &[bool],
    w: u32,
    h: u32,
    max_cost: u32,
    seed_points: &[(u32, u32)],
) -> Vec<bool> {
    let wu = w as usize;
    let hu = h as usize;
    let total = wu * hu;
    const INF: u32 = u32::MAX / 4;

    let mut dist = vec![INF; total];
    for i in 0..total {
        if barrier[i] {
            dist[i] = 0;
        }
    }

    // Forward pass
    for y in 0..hu {
        for x in 0..wu {
            let idx = y * wu + x;
            let mut d = dist[idx];
            if x > 0 {
                d = d.min(dist[idx - 1].saturating_add(3));
            }
            if y > 0 {
                d = d.min(dist[idx - wu].saturating_add(3));
                if x > 0 {
                    d = d.min(dist[idx - wu - 1].saturating_add(4));
                }
                if x + 1 < wu {
                    d = d.min(dist[idx - wu + 1].saturating_add(4));
                }
            }
            dist[idx] = d;
        }
    }

    // Backward pass
    for y in (0..hu).rev() {
        for x in (0..wu).rev() {
            let idx = y * wu + x;
            let mut d = dist[idx];
            if x + 1 < wu {
                d = d.min(dist[idx + 1].saturating_add(3));
            }
            if y + 1 < hu {
                d = d.min(dist[idx + wu].saturating_add(3));
                if x + 1 < wu {
                    d = d.min(dist[idx + wu + 1].saturating_add(4));
                }
                if x > 0 {
                    d = d.min(dist[idx + wu - 1].saturating_add(4));
                }
            }
            dist[idx] = d;
        }
    }

    let dilated: Vec<bool> = dist.iter().map(|&d| d <= max_cost).collect();
    let mut safe_outer = vec![false; total];
    outer_flood_fill_plain(&dilated, w, h, seed_points, &mut safe_outer);
    safe_outer
}

/// Pass C: Geodesic expansion (bucketed Dijkstra, Chamfer 3-4 weights) from `safe_outer`
/// back to the exact outline, strictly constrained to `!barrier`.
fn geodesic_expand_to_outline(
    barrier: &[bool],
    safe_outer: &[bool],
    w: u32,
    h: u32,
    limit: u32,
    removed: &mut [bool],
) {
    let wu = w as usize;
    let hu = h as usize;
    let total = wu * hu;
    const INF: u32 = u32::MAX / 4;

    let mut geo = vec![INF; total];
    let max_bucket = limit as usize;
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); max_bucket + 1];

    for i in 0..total {
        if safe_outer[i] {
            geo[i] = 0;
            buckets[0].push(i);
        }
    }

    let dirs: [(isize, isize, u32); 8] = [
        (-1, 0, 3),
        (1, 0, 3),
        (0, -1, 3),
        (0, 1, 3),
        (-1, -1, 4),
        (1, -1, 4),
        (-1, 1, 4),
        (1, 1, 4),
    ];

    for cost in 0..=max_bucket {
        while let Some(idx) = buckets[cost].pop() {
            if geo[idx] != cost as u32 {
                continue;
            }
            let x = (idx % wu) as isize;
            let y = (idx / wu) as isize;
            for (dx, dy, step_w) in dirs {
                let nx = x + dx;
                let ny = y + dy;
                if nx < 0 || ny < 0 || nx >= wu as isize || ny >= hu as isize {
                    continue;
                }
                let nidx = (ny as usize) * wu + (nx as usize);
                if barrier[nidx] {
                    continue;
                }
                let nd = (cost as u32).saturating_add(step_w);
                if nd <= limit && nd < geo[nidx] {
                    geo[nidx] = nd;
                    buckets[nd as usize].push(nidx);
                }
            }
        }
    }

    for i in 0..total {
        removed[i] = geo[i] <= limit;
    }
}

/// Magic Wand click-to-erase: removes a contiguous region matching the clicked pixel color.
pub fn flood_erase_at(img: &mut RgbaImage, sx: u32, sy: u32, tolerance: f32) {
    let w = img.width();
    let h = img.height();
    if sx >= w || sy >= h {
        return;
    }
    let start_px = img.get_pixel(sx, sy).0;
    if start_px[3] == 0 {
        return;
    }
    let target = [start_px[0], start_px[1], start_px[2]];
    let max_dist = (tolerance.clamp(0.0, 100.0) / 100.0) * 441.673;
    let max_dist_sq = max_dist * max_dist;

    let mut visited = vec![false; (w as usize) * (h as usize)];
    let mut queue = VecDeque::new();
    let start_idx = (sy as usize) * (w as usize) + (sx as usize);
    visited[start_idx] = true;
    queue.push_back((sx, sy));

    while let Some((x, y)) = queue.pop_front() {
        img.get_pixel_mut(x, y).0[3] = 0;
        let neighbors = [
            (x.wrapping_sub(1), y, x > 0),
            (x + 1, y, x + 1 < w),
            (x, y.wrapping_sub(1), y > 0),
            (x, y + 1, y + 1 < h),
        ];
        for (nx, ny, ok) in neighbors {
            if !ok {
                continue;
            }
            let nidx = (ny as usize) * (w as usize) + (nx as usize);
            if visited[nidx] {
                continue;
            }
            let px = img.get_pixel(nx, ny).0;
            if px[3] > 0 && color_matches(px, target, max_dist_sq) {
                visited[nidx] = true;
                queue.push_back((nx, ny));
            }
        }
    }
}

/// Applies a manual circular eraser or restore brush to `img`.
pub fn apply_brush(
    img: &mut RgbaImage,
    original: &RgbaImage,
    cx: i32,
    cy: i32,
    radius: i32,
    erase: bool,
) {
    let w = img.width() as i32;
    let h = img.height() as i32;
    let r = radius.max(1);
    let r_sq = r * r;
    for dy in -r..=r {
        let y = cy + dy;
        if y < 0 || y >= h {
            continue;
        }
        for dx in -r..=r {
            if dx * dx + dy * dy > r_sq {
                continue;
            }
            let x = cx + dx;
            if x < 0 || x >= w {
                continue;
            }
            if erase {
                img.get_pixel_mut(x as u32, y as u32).0[3] = 0;
            } else if (x as u32) < original.width() && (y as u32) < original.height() {
                *img.get_pixel_mut(x as u32, y as u32) = *original.get_pixel(x as u32, y as u32);
            }
        }
    }
}

/// Returns `true` when at least one local offline `.onnx` segmentation model is present.
pub fn has_local_ai_model(models_dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(models_dir) else {
        return false;
    };
    entries.flatten().any(|e| {
        e.path()
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.eq_ignore_ascii_case("onnx"))
            .unwrap_or(false)
    })
}
