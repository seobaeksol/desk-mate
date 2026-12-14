use std::fs;
use std::path::{Path, PathBuf};

use desk_mate_core::Mood;
use image::RgbaImage;

use crate::config::SkinConfig;
use crate::loader::SkinError;
use crate::sprite::{
    decode_gif_bytes, normalize_mood_images, resize_square_rgba, LoadedSkin, SpriteFrame,
    TRAY_ICON_SIZE,
};

const REST_GIF: &[u8] = include_bytes!("../assets/default_skin/rest.gif");
const TYPE_GIF: &[u8] = include_bytes!("../assets/default_skin/type.gif");
const FAST_GIF: &[u8] = include_bytes!("../assets/default_skin/fast.gif");
const BACK_GIF: &[u8] = include_bytes!("../assets/default_skin/back.gif");
const ENTER_GIF: &[u8] = include_bytes!("../assets/default_skin/enter.gif");

pub fn load_built_in() -> LoadedSkin {
    let (rest_imgs, rest_fps) = decode_embedded_gif(REST_GIF);
    let (type_imgs, _) = decode_embedded_gif(TYPE_GIF);
    let (fast_imgs, _) = decode_embedded_gif(FAST_GIF);
    let (back_imgs, back_fps) = decode_embedded_gif(BACK_GIF);
    let (enter_imgs, enter_fps) = decode_embedded_gif(ENTER_GIF);

    let mut all_raw = [rest_imgs, type_imgs, fast_imgs, back_imgs, enter_imgs];
    let reference_size = normalize_mood_images(&mut all_raw);

    let to_frames = |frames: &[RgbaImage]| -> Vec<SpriteFrame> {
        frames.iter().map(SpriteFrame::from_rgba_image).collect()
    };

    let sprites = [
        to_frames(&all_raw[0]),
        to_frames(&all_raw[1]),
        to_frames(&all_raw[2]),
        to_frames(&all_raw[3]),
        to_frames(&all_raw[4]),
    ];

    let tray_rgba = resize_square_rgba(&all_raw[Mood::Rest.index()][0], TRAY_ICON_SIZE, false);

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
        reference_size,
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
