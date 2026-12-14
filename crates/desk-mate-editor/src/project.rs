use std::fs;
use std::path::Path;

use desk_mate_core::Mood;
use desk_mate_skin::{
    load_built_in, load_skin, normalize_mood_images, primary_reference_size, resize_square_rgba,
    validate_skin_id, LoadedSkin, SkinConfig, SpriteFrame, TRAY_ICON_SIZE,
};
use image::RgbaImage;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EditorError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),
    #[error("Input contained no frames")]
    EmptyInput,
    #[error("Invalid skin name: {0}")]
    InvalidSkinId(String),
    #[error("Window error: {0}")]
    Window(String),
}

#[derive(Debug, Clone)]
pub struct EditableFrame {
    pub original: RgbaImage,
    pub processed: RgbaImage,
}

impl EditableFrame {
    pub fn from_image(img: RgbaImage) -> Self {
        Self {
            processed: img.clone(),
            original: img,
        }
    }
}

#[derive(Debug, Clone)]
pub struct EditorProject {
    pub skin_id: String,
    pub config: SkinConfig,
    pub mood_frames: [Vec<EditableFrame>; 5],
    pub tray_frame: Option<EditableFrame>,
}

impl Default for EditorProject {
    fn default() -> Self {
        Self {
            skin_id: "my_character".to_string(),
            config: SkinConfig {
                name: Some("My Character".to_string()),
                ..SkinConfig::default()
            },
            mood_frames: Default::default(),
            tray_frame: None,
        }
    }
}

impl EditorProject {
    pub fn load_from_skin(skins_root: &Path, skin_id: Option<&str>) -> Self {
        let loaded = match skin_id {
            Some(id) if !id.trim().is_empty() => load_skin(skins_root, id),
            _ => load_built_in(),
        };
        let mut mood_frames: [Vec<EditableFrame>; 5] = Default::default();
        for mood in Mood::ALL {
            mood_frames[mood.index()] = loaded.sprites[mood.index()]
                .iter()
                .map(|f| EditableFrame::from_image(f.to_rgba_image()))
                .collect();
        }
        let tray_frame = RgbaImage::from_raw(TRAY_ICON_SIZE, TRAY_ICON_SIZE, loaded.tray_rgba)
            .map(EditableFrame::from_image);

        let id = if loaded.is_built_in {
            "my_character".to_string()
        } else {
            loaded.id
        };
        let mut cfg = loaded.config;
        if cfg.name.is_none() {
            cfg.name = Some(if loaded.is_built_in {
                "My Character".to_string()
            } else {
                loaded.display_name
            });
        }

        Self {
            skin_id: id,
            config: cfg,
            mood_frames,
            tray_frame,
        }
    }

    /// Builds an in-memory `LoadedSkin` for the live preview panel.
    pub fn to_preview_skin(&self) -> LoadedSkin {
        let mut raw_moods: [Vec<RgbaImage>; 5] = [
            self.mood_frames[0]
                .iter()
                .map(|f| f.processed.clone())
                .collect(),
            self.mood_frames[1]
                .iter()
                .map(|f| f.processed.clone())
                .collect(),
            self.mood_frames[2]
                .iter()
                .map(|f| f.processed.clone())
                .collect(),
            self.mood_frames[3]
                .iter()
                .map(|f| f.processed.clone())
                .collect(),
            self.mood_frames[4]
                .iter()
                .map(|f| f.processed.clone())
                .collect(),
        ];
        let reference_size = if self.config.auto_fit {
            normalize_mood_images(&mut raw_moods)
        } else {
            primary_reference_size(&raw_moods)
        };

        let mut sprites: [Vec<SpriteFrame>; 5] = [
            raw_moods[0]
                .iter()
                .map(SpriteFrame::from_rgba_image)
                .collect(),
            raw_moods[1]
                .iter()
                .map(SpriteFrame::from_rgba_image)
                .collect(),
            raw_moods[2]
                .iter()
                .map(SpriteFrame::from_rgba_image)
                .collect(),
            raw_moods[3]
                .iter()
                .map(SpriteFrame::from_rgba_image)
                .collect(),
            raw_moods[4]
                .iter()
                .map(SpriteFrame::from_rgba_image)
                .collect(),
        ];
        let any = sprites
            .iter()
            .find(|l| !l.is_empty())
            .cloned()
            .unwrap_or_default();
        let t = Mood::Typing.index();
        let r = Mood::Rest.index();
        if sprites[t].is_empty() {
            sprites[t] = if !sprites[r].is_empty() {
                sprites[r].clone()
            } else {
                any.clone()
            };
        }
        if sprites[r].is_empty() {
            sprites[r] = sprites[t].first().cloned().into_iter().collect();
        }
        for m in [Mood::Fast, Mood::Back, Mood::Enter] {
            if sprites[m.index()].is_empty() {
                sprites[m.index()] = sprites[t].clone();
            }
        }
        let tray_rgba = self
            .tray_frame
            .as_ref()
            .map(|f| resize_square_rgba(&f.processed, TRAY_ICON_SIZE, self.config.pixel_art))
            .unwrap_or_else(|| vec![0; (TRAY_ICON_SIZE * TRAY_ICON_SIZE * 4) as usize]);

        LoadedSkin {
            id: self.skin_id.clone(),
            display_name: self
                .config
                .name
                .clone()
                .unwrap_or_else(|| self.skin_id.clone()),
            is_built_in: false,
            config: self.config.clone(),
            sprites,
            reference_size,
            tray_rgba,
        }
    }

    pub fn sanitize_skin_id(raw: &str) -> String {
        let cleaned: String = raw
            .trim()
            .chars()
            .map(|c| {
                if c.is_control()
                    || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
                {
                    '_'
                } else {
                    c
                }
            })
            .collect();
        let cleaned = cleaned.trim_matches('.').trim().to_string();
        if cleaned.is_empty() {
            "custom_skin".to_string()
        } else {
            cleaned
        }
    }

    /// Saves atomically to `skins/<id>.tmp/` then replaces `skins/<id>/`.
    pub fn save_atomic(&mut self, skins_root: &Path) -> Result<String, EditorError> {
        let id = Self::sanitize_skin_id(&self.skin_id);
        if !validate_skin_id(&id) {
            return Err(EditorError::InvalidSkinId(id));
        }
        self.skin_id = id.clone();

        fs::create_dir_all(skins_root)?;
        let final_dir = skins_root.join(&id);
        let tmp_dir = skins_root.join(format!("{id}.tmp"));
        let sprites_dir = tmp_dir.join("sprites");

        if tmp_dir.exists() {
            let _ = fs::remove_dir_all(&tmp_dir);
        }
        fs::create_dir_all(&sprites_dir)?;

        for mood in Mood::ALL {
            for (idx, frame) in self.mood_frames[mood.index()].iter().enumerate() {
                let path = sprites_dir.join(format!("{}_{:02}.png", mood.file_key(), idx));
                frame.processed.save(path)?;
            }
        }

        let tray_src = self
            .tray_frame
            .as_ref()
            .map(|f| &f.processed)
            .or_else(|| {
                self.mood_frames[Mood::Rest.index()]
                    .first()
                    .map(|f| &f.processed)
            })
            .or_else(|| {
                self.mood_frames[Mood::Typing.index()]
                    .first()
                    .map(|f| &f.processed)
            });
        if let Some(src) = tray_src {
            let tray_bytes = resize_square_rgba(src, TRAY_ICON_SIZE, self.config.pixel_art);
            if let Some(tray_img) = RgbaImage::from_raw(TRAY_ICON_SIZE, TRAY_ICON_SIZE, tray_bytes)
            {
                tray_img.save(tmp_dir.join("tray.png"))?;
            }
        }

        fs::write(tmp_dir.join("skin.json"), self.config.to_pretty_json())?;

        if final_dir.exists() {
            let _ = fs::remove_dir_all(&final_dir);
        }
        fs::rename(&tmp_dir, &final_dir)?;

        Ok(id)
    }
}
