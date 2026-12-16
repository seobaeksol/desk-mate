use std::fs;
use std::path::{Path, PathBuf};

use desk_mate_core::Mood;
use image::{ImageReader, RgbaImage};
use regex::Regex;
use thiserror::Error;

use crate::builtin::load_built_in;
use crate::config::{parse_skin_json, SkinConfig};
use crate::sprite::{
    decode_gif_bytes, normalize_mood_images, primary_reference_size, resize_square_rgba,
    LoadedSkin, SpriteFrame, TRAY_ICON_SIZE,
};

#[derive(Debug, Error)]
pub enum SkinError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Image error: {0}")]
    Image(#[from] image::ImageError),
    #[error("Invalid skin id: {0}")]
    InvalidSkinId(String),
    #[error("ZIP error: {0}")]
    Zip(String),
    #[error("Archive contains no valid PNG or GIF sprites")]
    NoValidSprites,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkinInfo {
    pub id: String,
    pub display_name: String,
    pub dir: PathBuf,
}

pub fn default_skins_root() -> PathBuf {
    let exe_skins = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("skins")));
    let fallback = dirs::config_dir()
        .map(|d| d.join("desk-mate").join("skins"))
        .unwrap_or_else(|| PathBuf::from("skins"));
    resolve_skins_root(exe_skins.as_deref(), &fallback)
}

pub fn resolve_skins_root(primary: Option<&Path>, fallback: &Path) -> PathBuf {
    if let Some(dir) = primary {
        if is_dir_writable(dir) {
            return dir.to_path_buf();
        }
    }
    fallback.to_path_buf()
}

fn is_dir_writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".desk_mate_write_probe");
    if fs::write(&probe, b"").is_ok() {
        let _ = fs::remove_file(&probe);
        true
    } else {
        false
    }
}

/// Rejects empty names, path traversal (`..`), and path separators (NFR-02.4).
pub fn validate_skin_id(skin_id: &str) -> bool {
    let trimmed = skin_id.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." || trimmed.starts_with('.') {
        return false;
    }
    if trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains(':')
        || trimmed.contains("..")
    {
        return false;
    }
    !trimmed
        .chars()
        .any(|c| c.is_control() || matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
}

pub fn discover_skins(skins_root: &Path) -> Vec<SkinInfo> {
    let Ok(entries) = fs::read_dir(skins_root) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.is_empty() || name.starts_with('.') || !validate_skin_id(name) {
            continue;
        }
        let cfg = try_load_config(&path);
        let display_name = cfg
            .name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| name.to_string());
        found.push(SkinInfo {
            id: name.to_string(),
            display_name,
            dir: path,
        });
    }
    found.sort_by(|a, b| a.id.to_lowercase().cmp(&b.id.to_lowercase()));
    found
}

pub fn load_skin(skins_root: &Path, skin_id: &str) -> LoadedSkin {
    if skin_id.trim().is_empty() || !validate_skin_id(skin_id) {
        return load_built_in();
    }

    let dir = skins_root.join(skin_id);
    try_load_skin_dir(&dir, skin_id).unwrap_or_else(load_built_in)
}

/// Attempts to load a skin directly from `dir`, returning `None` if no valid sprite frames exist.
pub(crate) fn try_load_skin_dir(dir: &Path, skin_id: &str) -> Option<LoadedSkin> {
    if !dir.is_dir() {
        return None;
    }

    let config = try_load_config(dir);
    let display_name = config
        .name
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| skin_id.to_string());

    let sprite_subdir = dir.join("sprites");
    let has_subdir_media = dir_has_media(&sprite_subdir);
    let search_dir = if has_subdir_media {
        sprite_subdir
    } else {
        dir.to_path_buf()
    };

    let media_files = collect_media_files(&search_dir);
    let mut raw_moods: [Vec<RgbaImage>; 5] = Default::default();
    let mut any_loaded = false;

    for mood in Mood::ALL {
        let frames = load_mood_images(&media_files, mood.file_key());
        if !frames.is_empty() {
            any_loaded = true;
        }
        raw_moods[mood.index()] = frames;
    }

    if !any_loaded {
        return None;
    }

    // Normalize transparent margins consistently across all custom skins when auto_fit is enabled.
    let reference_size = if config.auto_fit {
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

    apply_intra_skin_fallbacks(&mut sprites);

    let tray_rgba = load_tray_rgba(dir, &search_dir, &sprites, config.pixel_art);

    Some(LoadedSkin {
        id: skin_id.to_string(),
        display_name,
        is_built_in: false,
        config,
        sprites,
        reference_size,
        tray_rgba,
    })
}

/// Returns `(rgba_bytes, is_pixel_art)` for a fast `size x size` skin preview thumbnail.
/// Decodes only a single frame where possible; falls back to the built-in skin thumbnail.
pub fn load_skin_thumbnail(skins_root: &Path, skin_id: Option<&str>, size: u32) -> (Vec<u8>, bool) {
    let target = size.max(1);
    let Some(id) = skin_id.map(str::trim).filter(|s| !s.is_empty()) else {
        return built_in_thumbnail(target);
    };
    if !validate_skin_id(id) {
        return built_in_thumbnail(target);
    }

    let dir = skins_root.join(id);
    if !dir.is_dir() {
        return built_in_thumbnail(target);
    }

    let config = try_load_config(&dir);
    let sprite_subdir = dir.join("sprites");
    let search_dir = if dir_has_media(&sprite_subdir) {
        sprite_subdir
    } else {
        dir.clone()
    };

    let media_files = collect_media_files(&search_dir);
    let order = [
        Mood::Rest.file_key(),
        Mood::Typing.file_key(),
        Mood::Fast.file_key(),
        Mood::Back.file_key(),
        Mood::Enter.file_key(),
    ];

    for key in order {
        if let Some(img) = load_first_mood_image(&media_files, key) {
            return (
                resize_square_rgba(&img, target, config.pixel_art),
                config.pixel_art,
            );
        }
    }

    // Fallback to tray.png if present
    for candidate in [dir.join("tray.png"), search_dir.join("tray.png")] {
        if let Ok(bytes) = fs::read(&candidate) {
            if let Ok(img) = decode_image_bytes(&bytes) {
                return (
                    resize_square_rgba(&img, target, config.pixel_art),
                    config.pixel_art,
                );
            }
        }
    }

    built_in_thumbnail(target)
}

fn built_in_thumbnail(size: u32) -> (Vec<u8>, bool) {
    let built_in = load_built_in();
    let img = built_in.sprites[Mood::Rest.index()]
        .first()
        .or_else(|| built_in.sprites[Mood::Typing.index()].first())
        .map(|f| f.to_rgba_image())
        .unwrap_or_else(|| RgbaImage::new(size, size));
    (resize_square_rgba(&img, size, false), false)
}

fn decode_image_bytes(bytes: &[u8]) -> Result<RgbaImage, std::io::Error> {
    let img = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .and_then(|r| {
            r.decode()
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
        })?;
    Ok(img.to_rgba8())
}

fn load_first_mood_image(files: &[PathBuf], key: &str) -> Option<RgbaImage> {
    let pattern = format!(r"(?i)^{}(?:[_\-]?(\d+))?\.(png|gif)$", regex::escape(key));
    let re = Regex::new(&pattern).ok()?;

    let mut png_matches: Vec<(i64, String, PathBuf)> = Vec::new();
    let mut gif_matches: Vec<(i64, String, PathBuf)> = Vec::new();

    for path in files {
        let name = path.file_name().and_then(|n| n.to_str())?;
        let caps = re.captures(name)?;
        let order = caps
            .get(1)
            .and_then(|m| m.as_str().parse::<i64>().ok())
            .unwrap_or(-1);
        let ext = caps
            .get(2)
            .map(|m| m.as_str().to_ascii_lowercase())
            .unwrap_or_default();
        if ext == "png" {
            png_matches.push((order, name.to_lowercase(), path.clone()));
        } else {
            gif_matches.push((order, name.to_lowercase(), path.clone()));
        }
    }

    png_matches.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    for (_, _, path) in png_matches {
        if let Ok(bytes) = fs::read(&path) {
            if let Ok(img) = decode_image_bytes(&bytes) {
                return Some(img);
            }
        }
    }

    gif_matches.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    for (_, _, path) in gif_matches {
        if let Ok(bytes) = fs::read(&path) {
            if let Ok((mut frames, _)) = decode_gif_bytes(&bytes) {
                if !frames.is_empty() {
                    return Some(frames.swap_remove(0));
                }
            }
        }
    }

    None
}

fn try_load_config(dir: &Path) -> SkinConfig {
    let path = dir.join("skin.json");
    let Ok(raw) = fs::read_to_string(path) else {
        return SkinConfig::default();
    };
    parse_skin_json(&raw)
}

fn is_media_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("png") || e.eq_ignore_ascii_case("gif"))
        .unwrap_or(false)
}

fn dir_has_media(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries
        .flatten()
        .any(|e| e.path().is_file() && is_media_ext(&e.path()))
}

fn collect_media_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && is_media_ext(p))
        .collect()
}

fn load_mood_images(files: &[PathBuf], key: &str) -> Vec<RgbaImage> {
    let pattern = format!(r"(?i)^{}(?:[_\-]?(\d+))?\.(png|gif)$", regex::escape(key));
    let Ok(re) = Regex::new(&pattern) else {
        return Vec::new();
    };

    let mut png_matches: Vec<(i64, String, PathBuf)> = Vec::new();
    let mut gif_matches: Vec<(i64, String, PathBuf)> = Vec::new();

    for path in files {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some(caps) = re.captures(name) else {
            continue;
        };
        let order = caps
            .get(1)
            .and_then(|m| m.as_str().parse::<i64>().ok())
            .unwrap_or(-1);
        let ext = caps
            .get(2)
            .map(|m| m.as_str().to_ascii_lowercase())
            .unwrap_or_default();
        if ext == "png" {
            png_matches.push((order, name.to_lowercase(), path.clone()));
        } else {
            gif_matches.push((order, name.to_lowercase(), path.clone()));
        }
    }

    // Prefer PNG sequences over GIF when both exist for the same mood.
    if !png_matches.is_empty() {
        png_matches.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        let mut frames = Vec::new();
        for (_, _, path) in png_matches {
            if let Ok(bytes) = fs::read(&path) {
                if let Ok(img) = ImageReader::new(std::io::Cursor::new(bytes))
                    .with_guessed_format()
                    .and_then(|r| {
                        r.decode()
                            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
                    })
                {
                    frames.push(img.to_rgba8());
                }
            }
        }
        if !frames.is_empty() {
            return frames;
        }
    }

    if !gif_matches.is_empty() {
        gif_matches.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        for (_, _, path) in gif_matches {
            if let Ok(bytes) = fs::read(&path) {
                if let Ok((decoded, _)) = decode_gif_bytes(&bytes) {
                    if !decoded.is_empty() {
                        return decoded;
                    }
                }
            }
        }
    }

    Vec::new()
}

fn apply_intra_skin_fallbacks(sprites: &mut [Vec<SpriteFrame>; 5]) {
    let any = sprites
        .iter()
        .find(|list| !list.is_empty())
        .cloned()
        .unwrap_or_default();

    let t = Mood::Typing.index();
    let r = Mood::Rest.index();
    let f = Mood::Fast.index();
    let b = Mood::Back.index();
    let e = Mood::Enter.index();

    if sprites[t].is_empty() {
        sprites[t] = if !sprites[r].is_empty() {
            sprites[r].clone()
        } else {
            any.clone()
        };
    }
    if sprites[r].is_empty() {
        sprites[r] = if let Some(first) = sprites[t].first() {
            vec![first.clone()]
        } else {
            any.clone()
        };
    }
    if sprites[f].is_empty() {
        sprites[f] = sprites[t].clone();
    }
    if sprites[b].is_empty() {
        sprites[b] = sprites[t].clone();
    }
    if sprites[e].is_empty() {
        sprites[e] = sprites[t].clone();
    }
}

fn load_tray_rgba(
    root_dir: &Path,
    search_dir: &Path,
    sprites: &[Vec<SpriteFrame>; 5],
    pixel_art: bool,
) -> Vec<u8> {
    let candidates = [root_dir.join("tray.png"), search_dir.join("tray.png")];
    for candidate in candidates {
        if let Ok(bytes) = fs::read(&candidate) {
            if let Ok(img) = ImageReader::new(std::io::Cursor::new(bytes))
                .with_guessed_format()
                .and_then(|r| {
                    r.decode()
                        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
                })
            {
                return resize_square_rgba(&img.to_rgba8(), TRAY_ICON_SIZE, pixel_art);
            }
        }
    }

    let preview = sprites[Mood::Rest.index()]
        .first()
        .or_else(|| sprites[Mood::Typing.index()].first());
    if let Some(frame) = preview {
        return resize_square_rgba(&frame.to_rgba_image(), TRAY_ICON_SIZE, pixel_art);
    }

    load_built_in().tray_rgba
}
