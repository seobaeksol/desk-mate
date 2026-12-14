use std::fs;
use std::path::{Path, PathBuf};

use desk_mate_core::Mood;
use image::{imageops, RgbaImage};

use crate::config::SkinConfig;
use crate::loader::SkinError;
use crate::sprite::{
    decode_gif_bytes, resize_square_rgba, LoadedSkin, SpriteFrame, TRAY_ICON_SIZE,
};

const REST_GIF: &[u8] = include_bytes!("../assets/default_skin/rest.gif");
const TYPE_GIF: &[u8] = include_bytes!("../assets/default_skin/type.gif");
const FAST_GIF: &[u8] = include_bytes!("../assets/default_skin/fast.gif");
const BACK_GIF: &[u8] = include_bytes!("../assets/default_skin/back.gif");
const ENTER_GIF: &[u8] = include_bytes!("../assets/default_skin/enter.gif");

const CROP_PADDING: u32 = 2;

pub fn load_built_in() -> LoadedSkin {
    let (rest_imgs, rest_fps) = decode_embedded_gif(REST_GIF);
    let (type_imgs, _) = decode_embedded_gif(TYPE_GIF);
    let (fast_imgs, _) = decode_embedded_gif(FAST_GIF);
    let (back_imgs, back_fps) = decode_embedded_gif(BACK_GIF);
    let (enter_imgs, enter_fps) = decode_embedded_gif(ENTER_GIF);

    let all_raw = [rest_imgs, type_imgs, fast_imgs, back_imgs, enter_imgs];

    let crop = compute_shared_bbox(&all_raw);

    let crop_frames = |frames: &[RgbaImage]| -> Vec<SpriteFrame> {
        frames
            .iter()
            .map(|img| {
                if let Some((cx, cy, cw, ch)) = crop {
                    let max_w = cw.min(img.width().saturating_sub(cx));
                    let max_h = ch.min(img.height().saturating_sub(cy));
                    if max_w > 0 && max_h > 0 {
                        let cropped = imageops::crop_imm(img, cx, cy, max_w, max_h).to_image();
                        return SpriteFrame::from_rgba_image(&cropped);
                    }
                }
                SpriteFrame::from_rgba_image(img)
            })
            .collect()
    };

    let sprites = [
        crop_frames(&all_raw[0]),
        crop_frames(&all_raw[1]),
        crop_frames(&all_raw[2]),
        crop_frames(&all_raw[3]),
        crop_frames(&all_raw[4]),
    ];

    let tray_src = sprites[Mood::Rest.index()][0].to_rgba_image();
    let tray_rgba = resize_square_rgba(&tray_src, TRAY_ICON_SIZE, false);

    let cfg = SkinConfig {
        name: None,
        scale: 1.0,
        auto_fit: true,
        pixel_art: false,
        enter_hold_sec: 1.2,
        mood_scale: [1.0; 5],
        fps: [
            Some(rest_fps.unwrap_or(10.0)),
            None,
            None,
            Some(back_fps.unwrap_or(20.0)),
            Some(enter_fps.unwrap_or(20.0)),
        ],
    };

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

fn decode_embedded_gif(bytes: &[u8]) -> (Vec<RgbaImage>, Option<f64>) {
    let (frames, fps) = decode_gif_bytes(bytes).expect("embedded default skin GIF must decode");
    assert!(
        !frames.is_empty(),
        "embedded default skin GIF has no frames"
    );
    (frames, fps)
}

fn compute_shared_bbox(groups: &[Vec<RgbaImage>; 5]) -> Option<(u32, u32, u32, u32)> {
    let mut min_x = u32::MAX;
    let mut min_y = u32::MAX;
    let mut max_x = 0u32;
    let mut max_y = 0u32;
    let mut found = false;
    let mut img_w = 0u32;
    let mut img_h = 0u32;

    for group in groups {
        for img in group {
            img_w = img_w.max(img.width());
            img_h = img_h.max(img.height());
            for (x, y, px) in img.enumerate_pixels() {
                if px.0[3] > 0 {
                    found = true;
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }
    }

    if !found {
        return None;
    }

    let x0 = min_x.saturating_sub(CROP_PADDING);
    let y0 = min_y.saturating_sub(CROP_PADDING);
    let x1 = (max_x + 1 + CROP_PADDING).min(img_w);
    let y1 = (max_y + 1 + CROP_PADDING).min(img_h);
    Some((x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0)))
}
