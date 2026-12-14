use std::fs::{self, File};
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use regex::Regex;
use zip::ZipArchive;

use crate::config::parse_skin_json;
use crate::loader::{validate_skin_id, SkinError};

const MAX_ZIP_ENTRIES: usize = 500;
const MAX_EXTRACTED_BYTES: u64 = 64 * 1024 * 1024; // 64 MB safety cap

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedSkin {
    pub id: String,
    pub display_name: String,
    pub dir: PathBuf,
}

struct ZipEntryPlan {
    index: usize,
    rel_parts: Vec<String>,
}

/// Imports a skin package `.zip` into `skins_root/<unique_id>/`.
///
/// Supports:
/// - Flat root packages (`skin.json` + `sprites/*.png` + `tray.png`)
/// - Single-folder-wrapped packages (`my_skin/skin.json`, `my_skin/sprites/...`)
/// - Loose GIF/PNG bundles (`rest_typing.gif`, `normal_typing.gif`, etc.)
///
/// Rejects path traversal (`..` / absolute paths) and enforces entry/byte limits.
pub fn import_skin_zip(skins_root: &Path, zip_path: &Path) -> Result<ImportedSkin, SkinError> {
    let file = File::open(zip_path)?;
    let mut archive = ZipArchive::new(file).map_err(|e| SkinError::Zip(e.to_string()))?;

    if archive.len() > MAX_ZIP_ENTRIES {
        return Err(SkinError::Zip(format!(
            "Archive has too many entries ({} > {MAX_ZIP_ENTRIES})",
            archive.len()
        )));
    }

    let mut entries: Vec<ZipEntryPlan> = Vec::new();
    for i in 0..archive.len() {
        let entry = archive
            .by_index(i)
            .map_err(|e| SkinError::Zip(e.to_string()))?;
        if entry.is_dir() {
            continue;
        }
        let Some(safe_path) = entry.enclosed_name() else {
            return Err(SkinError::Zip("Unsafe path detected in archive".into()));
        };
        let parts: Vec<String> = safe_path
            .components()
            .filter_map(|c| match c {
                Component::Normal(s) => s.to_str().map(|st| st.to_string()),
                _ => None,
            })
            .collect();
        if parts.is_empty() {
            continue;
        }
        // Skip macOS metadata and hidden files
        if parts
            .iter()
            .any(|p| p.eq_ignore_ascii_case("__MACOSX") || p.starts_with('.'))
        {
            continue;
        }
        entries.push(ZipEntryPlan {
            index: i,
            rel_parts: parts,
        });
    }

    if entries.is_empty() {
        return Err(SkinError::NoValidSprites);
    }

    // Detect single top-level wrapper folder (other than `sprites/`)
    let wrapper_dir = {
        let first_top = entries[0].rel_parts.first().cloned();
        let all_nested_same = first_top.as_ref().is_some_and(|top| {
            !top.eq_ignore_ascii_case("sprites")
                && entries
                    .iter()
                    .all(|e| e.rel_parts.len() >= 2 && e.rel_parts[0].eq_ignore_ascii_case(top))
        });
        if all_nested_same {
            first_top
        } else {
            None
        }
    };

    if wrapper_dir.is_some() {
        for e in &mut entries {
            e.rel_parts.remove(0);
        }
    }

    let raw_id = wrapper_dir
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            zip_path
                .file_stem()
                .and_then(|s| s.to_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "imported_skin".to_string());

    let base_id = sanitize_skin_id(&raw_id);
    fs::create_dir_all(skins_root)?;
    let id = unique_skin_id(skins_root, &base_id);

    let tmp_dir = skins_root.join(format!("{id}.tmp"));
    let sprites_dir = tmp_dir.join("sprites");
    if tmp_dir.exists() {
        let _ = fs::remove_dir_all(&tmp_dir);
    }
    fs::create_dir_all(&sprites_dir)?;

    let mut total_bytes: u64 = 0;
    let mut sprite_count: usize = 0;
    let mut skin_json_raw: Option<String> = None;

    let standard_re = Regex::new(r"(?i)^(type|fast|rest|back|enter)(?:[_\-]?(\d+))?\.(png|gif)$")
        .expect("valid regex");

    let result = (|| -> Result<(), SkinError> {
        for plan in &entries {
            let file_name = plan
                .rel_parts
                .last()
                .map(|s| s.as_str())
                .unwrap_or_default();
            let lower_name = file_name.to_ascii_lowercase();
            let depth = plan.rel_parts.len();
            let in_root = depth == 1;
            let in_sprites = depth == 2 && plan.rel_parts[0].eq_ignore_ascii_case("sprites");

            let dest_path = if in_root && lower_name == "skin.json" {
                tmp_dir.join("skin.json")
            } else if (in_root || in_sprites) && lower_name == "tray.png" {
                tmp_dir.join("tray.png")
            } else if (in_root || in_sprites)
                && (lower_name.ends_with(".png") || lower_name.ends_with(".gif"))
            {
                let out_name = if standard_re.is_match(file_name) {
                    file_name.to_string()
                } else {
                    normalize_alias_filename(file_name).unwrap_or_else(|| file_name.to_string())
                };
                sprite_count += 1;
                sprites_dir.join(out_name)
            } else {
                continue;
            };

            let mut entry = archive
                .by_index(plan.index)
                .map_err(|e| SkinError::Zip(e.to_string()))?;

            let mut buf = Vec::new();
            let limit = MAX_EXTRACTED_BYTES
                .saturating_sub(total_bytes)
                .saturating_add(1);
            entry.by_ref().take(limit).read_to_end(&mut buf)?;
            total_bytes = total_bytes.saturating_add(buf.len() as u64);
            if total_bytes > MAX_EXTRACTED_BYTES {
                return Err(SkinError::Zip(
                    "Extracted archive size exceeds 64 MB safety limit".into(),
                ));
            }

            if lower_name == "skin.json" {
                skin_json_raw = Some(String::from_utf8_lossy(&buf).into_owned());
            }
            fs::write(dest_path, &buf)?;
        }

        if sprite_count == 0 {
            return Err(SkinError::NoValidSprites);
        }

        Ok(())
    })();

    if let Err(err) = result {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(err);
    }

    let final_dir = skins_root.join(&id);
    fs::rename(&tmp_dir, &final_dir)?;

    let display_name = skin_json_raw
        .as_deref()
        .map(parse_skin_json)
        .and_then(|cfg| cfg.name)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| id.clone());

    Ok(ImportedSkin {
        id,
        display_name,
        dir: final_dir,
    })
}

fn normalize_alias_filename(file_name: &str) -> Option<String> {
    let path = Path::new(file_name);
    let stem = path.file_stem()?.to_str()?.to_ascii_lowercase();
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();

    let canonical = if stem == "normal_typing" || stem.starts_with("normal") {
        "type"
    } else if stem == "rest_typing" || stem.starts_with("idle") {
        "rest"
    } else if stem == "fast_typing" {
        "fast"
    } else if stem == "back_typing" || stem.starts_with("backspace") {
        "back"
    } else if stem == "enter_typing" {
        "enter"
    } else {
        return None;
    };

    Some(format!("{canonical}.{ext}"))
}

fn sanitize_skin_id(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned.trim_matches('.').trim().to_string();
    if cleaned.is_empty() || !validate_skin_id(&cleaned) {
        "imported_skin".to_string()
    } else {
        cleaned
    }
}

fn unique_skin_id(skins_root: &Path, base: &str) -> String {
    if !skins_root.join(base).exists() {
        return base.to_string();
    }
    let mut n = 2usize;
    loop {
        let candidate = format!("{base}_{n}");
        if !skins_root.join(&candidate).exists() {
            return candidate;
        }
        n += 1;
    }
}
