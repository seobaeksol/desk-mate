use std::io::{Cursor, Read};
use std::path::Path;

use image::ImageReader;
use zip::ZipArchive;

use crate::import::{import_skin_zip_bytes, ImportConflictPolicy, ImportedSkin};
use crate::loader::{discover_skins, SkinError};
use crate::sprite::resize_square_rgba;

const MOCHI_PUP_ZIP: &[u8] = include_bytes!("../../../examples/skins/mochi_pup.zip");
const PIXEL_FROG_ZIP: &[u8] = include_bytes!("../../../examples/skins/pixel_frog.zip");

pub struct BundledSampleSkin {
    pub id: &'static str,
    pub display_name: &'static str,
    pub description_ko: &'static str,
    pub description_en: &'static str,
    pub pixel_art: bool,
    pub zip_bytes: &'static [u8],
}

const SAMPLES: &[BundledSampleSkin] = &[
    BundledSampleSkin {
        id: "mochi_pup",
        display_name: "Mochi Pup",
        description_ko: "말랑한 일러스트 스타일의 강아지 샘플 스킨입니다.",
        description_en: "Soft illustrated puppy sample skin with auto-fit sizing.",
        pixel_art: false,
        zip_bytes: MOCHI_PUP_ZIP,
    },
    BundledSampleSkin {
        id: "pixel_frog",
        display_name: "Pixel Frog",
        description_ko: "선명한 32×32 도트 아트 개구리 샘플 스킨입니다.",
        description_en: "Crisp 32×32 pixel-art frog sample skin.",
        pixel_art: true,
        zip_bytes: PIXEL_FROG_ZIP,
    },
];

pub fn bundled_sample_skins() -> &'static [BundledSampleSkin] {
    SAMPLES
}

pub fn install_bundled_sample(
    skins_root: &Path,
    sample_id: &str,
    policy: ImportConflictPolicy,
) -> Result<ImportedSkin, SkinError> {
    let Some(sample) = SAMPLES
        .iter()
        .find(|s| s.id.eq_ignore_ascii_case(sample_id))
    else {
        return Err(SkinError::InvalidSkinId(sample_id.to_string()));
    };
    import_skin_zip_bytes(skins_root, sample.id, sample.zip_bytes, policy)
}

/// Seeds bundled sample skins into `skins_root` only if no custom skins exist yet.
pub fn seed_bundled_samples_if_empty(skins_root: &Path) -> Vec<ImportedSkin> {
    if !discover_skins(skins_root).is_empty() {
        return Vec::new();
    }
    let mut installed = Vec::new();
    for sample in SAMPLES {
        if let Ok(imp) = import_skin_zip_bytes(
            skins_root,
            sample.id,
            sample.zip_bytes,
            ImportConflictPolicy::Overwrite,
        ) {
            installed.push(imp);
        }
    }
    installed
}

/// Decodes a `size x size` preview thumbnail directly from an embedded sample ZIP in memory.
pub fn load_bundled_sample_thumbnail(sample_id: &str, size: u32) -> Option<(Vec<u8>, bool)> {
    let sample = SAMPLES
        .iter()
        .find(|s| s.id.eq_ignore_ascii_case(sample_id))?;
    let mut archive = ZipArchive::new(Cursor::new(sample.zip_bytes)).ok()?;

    let mut rest_idx = None;
    let mut type_idx = None;
    let mut any_idx = None;
    for i in 0..archive.len() {
        let Ok(entry) = archive.by_index(i) else {
            continue;
        };
        if entry.is_dir() {
            continue;
        }
        let lower = entry.name().to_ascii_lowercase();
        if !(lower.ends_with(".png")) {
            continue;
        }
        let file_name = lower.rsplit('/').next().unwrap_or(&lower);
        if file_name.starts_with("rest") && rest_idx.is_none() {
            rest_idx = Some(i);
        } else if file_name.starts_with("type") && type_idx.is_none() {
            type_idx = Some(i);
        } else if file_name != "tray.png" && any_idx.is_none() {
            any_idx = Some(i);
        }
    }

    let idx = rest_idx.or(type_idx).or(any_idx)?;
    let mut entry = archive.by_index(idx).ok()?;
    let mut buf = Vec::new();
    entry.read_to_end(&mut buf).ok()?;
    let img = ImageReader::new(Cursor::new(buf))
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?
        .to_rgba8();
    Some((
        resize_square_rgba(&img, size.max(1), sample.pixel_art),
        sample.pixel_art,
    ))
}
