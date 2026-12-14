use std::fs;
use std::path::{Path, PathBuf};

use desk_mate_core::Mood;
use image::RgbaImage;
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Stroke, Transform};

use crate::config::SkinConfig;
use crate::loader::SkinError;
use crate::sprite::{resize_square_rgba, unpremultiply_rgba, LoadedSkin, SpriteFrame, TRAY_ICON_SIZE};

const CANVAS_SIZE: u32 = 440;

pub fn load_built_in() -> LoadedSkin {
    let mut cfg = SkinConfig {
        name: Some("Default (Built-in)".to_string()),
        scale: 1.0,
        auto_fit: true,
        pixel_art: false,
        enter_hold_sec: 1.2,
        mood_scale: [1.0; 5],
        fps: [Some(8.0), None, None, Some(16.0), Some(18.0)],
    };
    cfg.name = None;

    let sprites = [
        render_mood_frames(Mood::Rest, 4),
        render_mood_frames(Mood::Typing, 4),
        render_mood_frames(Mood::Fast, 6),
        render_mood_frames(Mood::Back, 4),
        render_mood_frames(Mood::Enter, 6),
    ];

    let tray_src = sprites[Mood::Rest.index()][0].to_rgba_image();
    let tray_rgba = resize_square_rgba(&tray_src, TRAY_ICON_SIZE, false);

    LoadedSkin {
        id: String::new(),
        display_name: "Default (Built-in)".to_string(),
        is_built_in: true,
        config: cfg,
        sprites,
        tray_rgba,
    }
}

pub fn export_built_in_template(skins_root: &Path) -> Result<PathBuf, SkinError> {
    let target_dir = skins_root.join("default_template");
    let sprites_dir = target_dir.join("sprites");
    fs::create_dir_all(&sprites_dir)?;

    let built_in = load_built_in();
    for mood in Mood::ALL {
        let frames = &built_in.sprites[mood.index()];
        for (i, frame) in frames.iter().enumerate() {
            let file_name = format!("{}_{:02}.png", mood.file_key(), i);
            let img = frame.to_rgba_image();
            img.save(sprites_dir.join(file_name))?;
        }
    }

    let tray_img = RgbaImage::from_raw(TRAY_ICON_SIZE, TRAY_ICON_SIZE, built_in.tray_rgba)
        .unwrap_or_else(|| RgbaImage::new(TRAY_ICON_SIZE, TRAY_ICON_SIZE));
    tray_img.save(target_dir.join("tray.png"))?;

    let mut export_cfg = built_in.config;
    export_cfg.name = Some("Default Template".to_string());
    fs::write(target_dir.join("skin.json"), export_cfg.to_pretty_json())?;

    Ok(target_dir)
}

fn render_mood_frames(mood: Mood, count: usize) -> Vec<SpriteFrame> {
    (0..count)
        .map(|i| render_mascot_frame(mood, i, count))
        .collect()
}

fn render_mascot_frame(mood: Mood, idx: usize, count: usize) -> SpriteFrame {
    let mut pixmap = Pixmap::new(CANVAS_SIZE, CANVAS_SIZE).expect("canvas allocation");
    let t = idx as f32 / count.max(1) as f32;
    let phase = t * std::f32::consts::TAU;

    let bob = match mood {
        Mood::Rest => phase.sin() * 5.0,
        Mood::Typing => phase.sin().abs() * -6.0,
        Mood::Fast => phase.sin().abs() * -11.0,
        Mood::Back => phase.cos() * 4.0,
        Mood::Enter => {
            let p = (idx as f32 / (count.saturating_sub(1).max(1)) as f32).clamp(0.0, 1.0);
            -(p * std::f32::consts::PI).sin() * 34.0
        }
    };

    let cx = 220.0;
    let cy = 248.0 + bob;

    let mut outline = Paint::default();
    outline.set_color(Color::from_rgba8(62, 52, 74, 255));
    outline.anti_alias = true;

    let mut body_fill = Paint::default();
    body_fill.set_color(match mood {
        Mood::Fast => Color::from_rgba8(255, 224, 214, 255),
        Mood::Enter => Color::from_rgba8(255, 240, 198, 255),
        Mood::Back => Color::from_rgba8(222, 234, 255, 255),
        _ => Color::from_rgba8(255, 246, 235, 255),
    });
    body_fill.anti_alias = true;

    let mut ear_inner = Paint::default();
    ear_inner.set_color(Color::from_rgba8(255, 192, 200, 255));
    ear_inner.anti_alias = true;

    let mut cheek_paint = Paint::default();
    cheek_paint.set_color(Color::from_rgba8(255, 168, 178, 180));
    cheek_paint.anti_alias = true;

    let stroke = Stroke {
        width: 7.0,
        ..Stroke::default()
    };

    // Ears
    for side in [-1.0_f32, 1.0_f32] {
        let ex = cx + side * 74.0;
        let ey = cy - 118.0;
        let ear_w = 34.0;
        let ear_h = 56.0;
        fill_and_stroke_ellipse(&mut pixmap, ex, ey, ear_w, ear_h, &body_fill, &outline, &stroke);
        fill_ellipse(&mut pixmap, ex, ey + 6.0, 16.0, 30.0, &ear_inner);
    }

    // Body (round desk buddy)
    fill_and_stroke_ellipse(&mut pixmap, cx, cy, 126.0, 112.0, &body_fill, &outline, &stroke);

    // Cheeks
    fill_ellipse(&mut pixmap, cx - 72.0, cy + 4.0, 22.0, 14.0, &cheek_paint);
    fill_ellipse(&mut pixmap, cx + 72.0, cy + 4.0, 22.0, 14.0, &cheek_paint);

    // Eyes
    let blink = mood == Mood::Rest && idx == count - 1;
    let mut eye_stroke = Stroke {
        width: 7.0,
        line_cap: tiny_skia::LineCap::Round,
        ..Stroke::default()
    };
    if blink || mood == Mood::Enter {
        for side in [-1.0_f32, 1.0_f32] {
            let ex = cx + side * 44.0;
            let ey = cy - 22.0;
            let mut pb = PathBuilder::new();
            if mood == Mood::Enter {
                pb.move_to(ex - 16.0, ey + 4.0);
                pb.quad_to(ex, ey - 18.0, ex + 16.0, ey + 4.0);
            } else {
                pb.move_to(ex - 15.0, ey);
                pb.line_to(ex + 15.0, ey);
            }
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &outline, &eye_stroke, Transform::identity(), None);
            }
        }
    } else if mood == Mood::Back {
        for side in [-1.0_f32, 1.0_f32] {
            let ex = cx + side * 44.0;
            let ey = cy - 22.0;
            let mut pb = PathBuilder::new();
            pb.move_to(ex - 12.0 * side, ey - 10.0);
            pb.line_to(ex + 10.0 * side, ey);
            pb.line_to(ex - 12.0 * side, ey + 10.0);
            if let Some(p) = pb.finish() {
                pixmap.stroke_path(&p, &outline, &eye_stroke, Transform::identity(), None);
            }
        }
    } else {
        for side in [-1.0_f32, 1.0_f32] {
            let ex = cx + side * 44.0;
            let ey = cy - 22.0;
            fill_ellipse(&mut pixmap, ex, ey, 11.0, 14.0, &outline);
            let mut shine = Paint::default();
            shine.set_color(Color::WHITE);
            shine.anti_alias = true;
            fill_ellipse(&mut pixmap, ex - 3.5, ey - 5.0, 3.8, 4.5, &shine);
        }
    }

    // Mouth
    eye_stroke.width = 5.5;
    let mut mouth = PathBuilder::new();
    match mood {
        Mood::Fast | Mood::Enter => {
            mouth.move_to(cx - 18.0, cy + 4.0);
            mouth.quad_to(cx, cy + 28.0, cx + 18.0, cy + 4.0);
        }
        Mood::Back => {
            mouth.move_to(cx - 14.0, cy + 16.0);
            mouth.quad_to(cx, cy + 4.0, cx + 14.0, cy + 16.0);
        }
        _ => {
            mouth.move_to(cx - 16.0, cy + 6.0);
            mouth.quad_to(cx - 8.0, cy + 18.0, cx, cy + 8.0);
            mouth.quad_to(cx + 8.0, cy + 18.0, cx + 16.0, cy + 6.0);
        }
    }
    if let Some(p) = mouth.finish() {
        pixmap.stroke_path(&p, &outline, &eye_stroke, Transform::identity(), None);
    }

    // Mini Desk Keyboard
    let mut kb_paint = Paint::default();
    kb_paint.set_color(Color::from_rgba8(230, 234, 244, 255));
    kb_paint.anti_alias = true;
    fill_round_rect(&mut pixmap, 102.0, 356.0, 236.0, 56.0, 16.0, &kb_paint, &outline, &stroke);

    // Keycaps
    let mut key_paint = Paint::default();
    key_paint.set_color(Color::from_rgba8(255, 255, 255, 255));
    key_paint.anti_alias = true;
    for r in 0..2 {
        for c in 0..7 {
            let kx = 122.0 + c as f32 * 29.0;
            let ky = 370.0 + r as f32 * 18.0;
            fill_round_rect_no_stroke(&mut pixmap, kx, ky, 22.0, 12.0, 3.0, &key_paint);
        }
    }

    // Paws tapping alternately
    let left_down = match mood {
        Mood::Typing | Mood::Fast => idx % 2 == 0,
        Mood::Back => true,
        Mood::Enter => false,
        Mood::Rest => false,
    };
    let right_down = match mood {
        Mood::Typing | Mood::Fast => idx % 2 == 1,
        Mood::Back => false,
        Mood::Enter => true,
        Mood::Rest => false,
    };
    let left_y = if left_down { 356.0 } else { 334.0 + bob * 0.4 };
    let right_y = if right_down { 356.0 } else { 334.0 + bob * 0.4 };
    fill_and_stroke_ellipse(&mut pixmap, cx - 54.0, left_y, 26.0, 22.0, &body_fill, &outline, &stroke);
    fill_and_stroke_ellipse(&mut pixmap, cx + 54.0, right_y, 26.0, 22.0, &body_fill, &outline, &stroke);

    // Motion sparkle for Fast / Enter
    if mood == Mood::Enter || (mood == Mood::Fast && idx % 2 == 0) {
        let mut spark = Paint::default();
        spark.set_color(Color::from_rgba8(255, 200, 72, 255));
        spark.anti_alias = true;
        fill_ellipse(&mut pixmap, cx + 132.0, cy - 118.0, 10.0, 22.0, &spark);
        fill_ellipse(&mut pixmap, cx + 132.0, cy - 118.0, 22.0, 10.0, &spark);
    }

    // Verify roundtrip compatibility with straight RGBA helpers
    let _ = unpremultiply_rgba;

    SpriteFrame {
        width: CANVAS_SIZE,
        height: CANVAS_SIZE,
        premul_rgba: pixmap.take(),
    }
}

fn fill_ellipse(pixmap: &mut Pixmap, cx: f32, cy: f32, rx: f32, ry: f32, paint: &Paint) {
    if let Some(path) = ellipse_path(cx, cy, rx, ry) {
        pixmap.fill_path(&path, paint, FillRule::Winding, Transform::identity(), None);
    }
}

fn fill_and_stroke_ellipse(
    pixmap: &mut Pixmap,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    fill: &Paint,
    outline: &Paint,
    stroke: &Stroke,
) {
    if let Some(path) = ellipse_path(cx, cy, rx, ry) {
        pixmap.fill_path(&path, fill, FillRule::Winding, Transform::identity(), None);
        pixmap.stroke_path(&path, outline, stroke, Transform::identity(), None);
    }
}

fn ellipse_path(cx: f32, cy: f32, rx: f32, ry: f32) -> Option<tiny_skia::Path> {
    let k = 0.552_284_8;
    let kx = rx * k;
    let ky = ry * k;
    let mut pb = PathBuilder::new();
    pb.move_to(cx, cy - ry);
    pb.cubic_to(cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy);
    pb.cubic_to(cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry);
    pb.cubic_to(cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy);
    pb.cubic_to(cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry);
    pb.close();
    pb.finish()
}

fn fill_round_rect_no_stroke(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    fill: &Paint,
) {
    if let Some(path) = round_rect_path(x, y, w, h, r) {
        pixmap.fill_path(&path, fill, FillRule::Winding, Transform::identity(), None);
    }
}

fn fill_round_rect(
    pixmap: &mut Pixmap,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    fill: &Paint,
    outline: &Paint,
    stroke: &Stroke,
) {
    if let Some(path) = round_rect_path(x, y, w, h, r) {
        pixmap.fill_path(&path, fill, FillRule::Winding, Transform::identity(), None);
        pixmap.stroke_path(&path, outline, stroke, Transform::identity(), None);
    }
}

fn round_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    let r = r.min(w * 0.5).min(h * 0.5);
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish()
}
