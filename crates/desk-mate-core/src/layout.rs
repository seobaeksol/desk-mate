#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub const fn right(self) -> i32 {
        self.x + self.width
    }

    pub const fn bottom(self) -> i32 {
        self.y + self.height
    }

    pub const fn center_x(self) -> i32 {
        self.x + self.width / 2
    }

    pub const fn center_y(self) -> i32 {
        self.y + self.height / 2
    }

    pub const fn intersects(self, other: Rect) -> bool {
        self.x < other.right()
            && self.right() > other.x
            && self.y < other.bottom()
            && self.bottom() > other.y
    }
}

pub fn window_dimensions(size: i32, dpi_scale: f32) -> (i32, i32) {
    let unit = (size as f32) * dpi_scale / 440.0;
    let dim = (540.0 * unit + 20.0 * dpi_scale) as i32;
    (dim.max(1), dim.max(1))
}

pub fn default_spot(work_area: Rect, win_w: i32, win_h: i32, dpi_scale: f32) -> (i32, i32) {
    let x = work_area.right() - win_w - (40.0 * dpi_scale) as i32;
    let y = work_area.bottom() - win_h + (10.0 * dpi_scale) as i32;
    (x, y)
}

pub fn on_any_screen(window_rect: Rect, monitors: &[Rect]) -> bool {
    let core = Rect::new(
        window_rect.x + window_rect.width / 4,
        window_rect.y + window_rect.height / 4,
        (window_rect.width / 2).max(1),
        (window_rect.height / 2).max(1),
    );
    monitors.iter().any(|m| m.intersects(core))
}

pub fn find_spawn_spot(
    anchor_area: Rect,
    all_monitors: &[Rect],
    anchor_pos: (i32, i32),
    target_w: i32,
    target_h: i32,
    existing_visible: &[Rect],
    dpi_scale: f32,
) -> (i32, i32) {
    let step_x = (140).max((target_w as f32 * 0.65) as i32);
    let step_y = (120).max((target_h as f32 * 0.55) as i32);
    let min_center_dist = 70.max(target_w / 3);
    let min_dist_sq = (min_center_dist as i64) * (min_center_dist as i64);

    let max_cols = 1.max(anchor_area.width / step_x + 1);
    let max_rows = 1.max(anchor_area.height / step_y + 1);

    let max_x = anchor_area.x.max(anchor_area.right() - target_w);
    let max_y = anchor_area.y.max(anchor_area.bottom() - target_h);
    let start_x = anchor_pos.0.clamp(anchor_area.x, max_x);
    let start_y = anchor_pos.1.clamp(anchor_area.y, max_y);

    let half_w = 1.max(anchor_area.width / 2);
    let half_h = 1.max(anchor_area.height / 2);

    for row in 0..max_rows {
        let mut y = start_y - row * step_y;
        if y < anchor_area.y - target_h / 4 {
            y = anchor_area.bottom() - target_h - ((row * step_y) % half_h);
        }

        for col in 0..max_cols {
            let mut x = start_x - col * step_x;
            if x < anchor_area.x - target_w / 4 {
                x = anchor_area.right() - target_w - ((col * step_x) % half_w);
            }

            let candidate = Rect::new(x, y, target_w, target_h);
            if !all_monitors.is_empty() && !on_any_screen(candidate, all_monitors) {
                continue;
            }

            let cx = candidate.center_x() as i64;
            let cy = candidate.center_y() as i64;
            let crowded = existing_visible.iter().any(|other| {
                let dx = cx - other.center_x() as i64;
                let dy = cy - other.center_y() as i64;
                dx * dx + dy * dy < min_dist_sq
            });
            if !crowded {
                return (x, y);
            }
        }
    }

    let fallback = default_spot(anchor_area, target_w, target_h, dpi_scale);
    let offset = (existing_visible.len() as i32) * 32;
    let fx = anchor_area.x.max(fallback.0 - offset);
    let fy = anchor_area.y.max(fallback.1 - offset / 2);
    (fx, fy)
}

pub fn arrange_all_default(work_area: Rect, sizes: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let mut positions = Vec::with_capacity(sizes.len());
    let mut cur_right = work_area.right() - 20;
    let mut cur_bottom = work_area.bottom() + 10;
    let mut row_max_h = 0;

    for &(w, h) in sizes {
        if cur_right - w < work_area.x {
            cur_right = work_area.right() - 20;
            cur_bottom -= 140.max((row_max_h as f32 * 0.65) as i32);
            row_max_h = 0;
        }
        if cur_bottom - h < work_area.y {
            cur_bottom = work_area.bottom() + 10;
        }

        positions.push((cur_right - w, cur_bottom - h));
        cur_right -= 120.max((w as f32 * 0.7) as i32);
        row_max_h = row_max_h.max(h);
    }

    positions
}
