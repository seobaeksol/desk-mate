use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};

use image::ImageReader;
use regex::Regex;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::config::SkinConfig;
use crate::loader::{try_load_skin_dir, validate_skin_id, SkinError};

const MAX_ZIP_ENTRIES: usize = 500;
const MAX_EXTRACTED_BYTES: u64 = 64 * 1024 * 1024; // 64 MB safety cap

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportConflictPolicy {
    KeepBoth,
    Overwrite,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedSkin {
    pub id: String,
    pub display_name: String,
    pub dir: PathBuf,
}

struct EntryPlan {
    index: usize,
    rel_parts: Vec<String>,
    src_path: Option<PathBuf>,
}

enum StagedSource<'a> {
    Archive(&'a mut ZipArchive<Cursor<&'a [u8]>>),
    Folder,
}

pub fn is_skin_archive_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("zip") || e.eq_ignore_ascii_case("dmskin"))
}

pub fn is_supported_image_path(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        matches!(
            e.to_ascii_lowercase().as_str(),
            "png" | "gif" | "jpg" | "jpeg" | "webp" | "bmp"
        )
    })
}

/// Predicts the sanitized skin ID that importing `path` (archive, folder, or image) will use.
pub fn inspect_import_target_id(path: &Path) -> Option<String> {
    if is_skin_archive_path(path) {
        let bytes = fs::read(path).ok()?;
        let mut archive = ZipArchive::new(Cursor::new(bytes.as_slice())).ok()?;
        let mut entries = collect_zip_entries(&mut archive).ok()?;
        let wrapper_dir = strip_wrapper_dirs(&mut entries);
        let raw_id = wrapper_dir
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or_else(|| "imported_skin".to_string());
        return Some(sanitize_skin_id(&raw_id));
    }

    if path.is_dir() {
        let mut entries = collect_folder_entries(path).ok()?;
        let wrapper_dir = strip_wrapper_dirs(&mut entries);
        let raw_id = wrapper_dir
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                path.file_name()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or_else(|| "imported_skin".to_string());
        return Some(sanitize_skin_id(&raw_id));
    }

    if is_supported_image_path(path) {
        return Some(derive_id_from_image_path(path));
    }

    None
}

/// Imports a skin package `.zip` or `.dmskin` into `skins_root/<unique_id>/`.
pub fn import_skin_zip(skins_root: &Path, zip_path: &Path) -> Result<ImportedSkin, SkinError> {
    import_skin_zip_with_policy(skins_root, zip_path, ImportConflictPolicy::KeepBoth)
}

/// Imports a skin package `.zip` or `.dmskin` with an explicit conflict policy.
pub fn import_skin_zip_with_policy(
    skins_root: &Path,
    zip_path: &Path,
    policy: ImportConflictPolicy,
) -> Result<ImportedSkin, SkinError> {
    let bytes = fs::read(zip_path)?;
    let archive_name = zip_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("imported_skin");
    import_skin_zip_bytes(skins_root, archive_name, &bytes, policy)
}

/// Imports a skin package from raw `.zip` / `.dmskin` bytes.
pub fn import_skin_zip_bytes(
    skins_root: &Path,
    archive_name: &str,
    bytes: &[u8],
    policy: ImportConflictPolicy,
) -> Result<ImportedSkin, SkinError> {
    let mut archive =
        ZipArchive::new(Cursor::new(bytes)).map_err(|e| SkinError::Zip(e.to_string()))?;

    if archive.len() > MAX_ZIP_ENTRIES {
        return Err(SkinError::Zip(format!(
            "Archive has too many entries ({} > {MAX_ZIP_ENTRIES})",
            archive.len()
        )));
    }

    let mut entries = collect_zip_entries(&mut archive)?;
    if entries.is_empty() {
        return Err(SkinError::NoValidSprites);
    }

    let wrapper_dir = strip_wrapper_dirs(&mut entries);
    let raw_id = wrapper_dir
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            let trimmed = archive_name.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        })
        .unwrap_or_else(|| "imported_skin".to_string());

    let base_id = sanitize_skin_id(&raw_id);
    stage_and_commit_entries(
        skins_root,
        &base_id,
        &entries,
        StagedSource::Archive(&mut archive),
        policy,
    )
}

/// Imports an unzipped skin folder into `skins_root/`.
pub fn import_skin_folder(
    skins_root: &Path,
    folder_path: &Path,
    policy: ImportConflictPolicy,
) -> Result<ImportedSkin, SkinError> {
    if !folder_path.is_dir() {
        return Err(SkinError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Selected path is not a directory",
        )));
    }
    let mut entries = collect_folder_entries(folder_path)?;
    if entries.is_empty() {
        return Err(SkinError::NoValidSprites);
    }

    let wrapper_dir = strip_wrapper_dirs(&mut entries);
    let raw_id = wrapper_dir
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            folder_path
                .file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "imported_skin".to_string());

    let base_id = sanitize_skin_id(&raw_id);
    stage_and_commit_entries(skins_root, &base_id, &entries, StagedSource::Folder, policy)
}

/// Imports one or more loose image files (PNG/GIF/JPG/WebP/BMP) as a new skin.
pub fn import_skin_images(
    skins_root: &Path,
    image_paths: &[PathBuf],
    policy: ImportConflictPolicy,
) -> Result<ImportedSkin, SkinError> {
    let mut files: Vec<PathBuf> = image_paths
        .iter()
        .filter(|p| p.is_file() && is_supported_image_path(p))
        .cloned()
        .collect();
    if files.is_empty() {
        return Err(SkinError::NoValidSprites);
    }
    files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

    let base_id = derive_id_from_image_path(&files[0]);
    fs::create_dir_all(skins_root)?;

    let tmp_dir = make_staging_dir(skins_root, &base_id)?;
    let sprites_dir = tmp_dir.join("sprites");
    fs::create_dir_all(&sprites_dir)?;

    let standard_re = standard_sprite_regex();

    let result = (|| -> Result<(), SkinError> {
        let mut total_bytes: u64 = 0;
        let mut recognized: Vec<(&PathBuf, String)> = Vec::new();
        let mut unrecognized: Vec<&PathBuf> = Vec::new();
        let mut tray_src: Option<&PathBuf> = None;

        for p in &files {
            let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let lower = name.to_ascii_lowercase();
            if lower == "tray.png" {
                tray_src = Some(p);
                continue;
            }
            if (lower.ends_with(".png") || lower.ends_with(".gif")) && standard_re.is_match(name) {
                recognized.push((p, name.to_string()));
            } else if (lower.ends_with(".png") || lower.ends_with(".gif"))
                && normalize_alias_filename(name).is_some()
            {
                let normalized = normalize_alias_filename(name).unwrap();
                recognized.push((p, normalized));
            } else {
                unrecognized.push(p);
            }
        }

        if !recognized.is_empty() {
            for (src, out_name) in recognized {
                let bytes = read_capped_file(src, &mut total_bytes)?;
                fs::write(sprites_dir.join(out_name), bytes)?;
            }
            if let Some(tray) = tray_src {
                let bytes = read_capped_file(tray, &mut total_bytes)?;
                fs::write(tmp_dir.join("tray.png"), bytes)?;
            }
        } else if !unrecognized.is_empty() {
            write_unrecognized_as_typing(&unrecognized, &sprites_dir, &mut total_bytes)?;
        } else {
            return Err(SkinError::NoValidSprites);
        }

        let cfg = SkinConfig {
            name: Some(base_id.clone()),
            auto_fit: true,
            ..SkinConfig::default()
        };
        fs::write(tmp_dir.join("skin.json"), cfg.to_pretty_json())?;
        Ok(())
    })();

    if let Err(err) = result {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(err);
    }

    commit_staged_skin(skins_root, &tmp_dir, &base_id, policy)
}

/// Packages an installed skin directory into a `.dmskin` or `.zip` archive at `dest_path`.
pub fn export_skin_archive(
    skins_root: &Path,
    skin_id: &str,
    dest_path: &Path,
) -> Result<(), SkinError> {
    if !validate_skin_id(skin_id) {
        return Err(SkinError::InvalidSkinId(skin_id.to_string()));
    }
    let skin_dir = skins_root.join(skin_id);
    if !skin_dir.is_dir() {
        return Err(SkinError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Skin directory not found",
        )));
    }

    let tmp_out = dest_path.with_extension("dmskin.tmp");
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let file = File::create(&tmp_out)?;
    let mut zw = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let result = (|| -> Result<(), SkinError> {
        let skin_json = skin_dir.join("skin.json");
        if skin_json.is_file() {
            zw.start_file("skin.json", opts)
                .map_err(|e| SkinError::Zip(e.to_string()))?;
            zw.write_all(&fs::read(skin_json)?)?;
        }

        let tray_png = skin_dir.join("tray.png");
        if tray_png.is_file() {
            zw.start_file("tray.png", opts)
                .map_err(|e| SkinError::Zip(e.to_string()))?;
            zw.write_all(&fs::read(tray_png)?)?;
        }

        let sprites_sub = skin_dir.join("sprites");
        let media_root = if sprites_sub.is_dir() {
            &sprites_sub
        } else {
            &skin_dir
        };

        let mut media_paths: Vec<PathBuf> = fs::read_dir(media_root)?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                        e.eq_ignore_ascii_case("png") || e.eq_ignore_ascii_case("gif")
                    })
                    && p.file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| !n.eq_ignore_ascii_case("tray.png"))
            })
            .collect();
        media_paths.sort();

        for path in media_paths {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            zw.start_file(format!("sprites/{name}"), opts)
                .map_err(|e| SkinError::Zip(e.to_string()))?;
            zw.write_all(&fs::read(&path)?)?;
        }

        zw.finish().map_err(|e| SkinError::Zip(e.to_string()))?;
        Ok(())
    })();

    if let Err(err) = result {
        let _ = fs::remove_file(&tmp_out);
        return Err(err);
    }

    if dest_path.exists() {
        let _ = fs::remove_file(dest_path);
    }
    fs::rename(&tmp_out, dest_path)?;
    Ok(())
}

/// Deletes an installed custom skin directory safely.
pub fn delete_skin(skins_root: &Path, skin_id: &str) -> Result<(), SkinError> {
    if !validate_skin_id(skin_id) {
        return Err(SkinError::InvalidSkinId(skin_id.to_string()));
    }
    let dir = skins_root.join(skin_id);
    if dir.is_dir() {
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

fn standard_sprite_regex() -> Regex {
    Regex::new(r"(?i)^(type|fast|rest|back|enter)(?:[_\-]?(\d+))?\.(png|gif)$")
        .expect("valid regex")
}

fn collect_zip_entries(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
) -> Result<Vec<EntryPlan>, SkinError> {
    let mut entries = Vec::new();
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
        if parts.is_empty() || should_skip_parts(&parts) {
            continue;
        }
        entries.push(EntryPlan {
            index: i,
            rel_parts: parts,
            src_path: None,
        });
    }
    Ok(entries)
}

fn collect_folder_entries(folder_path: &Path) -> Result<Vec<EntryPlan>, SkinError> {
    let mut entries = Vec::new();
    collect_folder_recursive(folder_path, folder_path, &mut entries)?;
    Ok(entries)
}

fn collect_folder_recursive(
    root: &Path,
    dir: &Path,
    out: &mut Vec<EntryPlan>,
) -> Result<(), SkinError> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        let parts: Vec<String> = rel
            .components()
            .filter_map(|c| match c {
                Component::Normal(s) => s.to_str().map(|st| st.to_string()),
                _ => None,
            })
            .collect();
        if parts.is_empty() || should_skip_parts(&parts) {
            continue;
        }
        if path.is_dir() {
            collect_folder_recursive(root, &path, out)?;
        } else if path.is_file() {
            if out.len() >= MAX_ZIP_ENTRIES {
                return Err(SkinError::Zip(format!(
                    "Folder has too many files (> {MAX_ZIP_ENTRIES})"
                )));
            }
            out.push(EntryPlan {
                index: out.len(),
                rel_parts: parts,
                src_path: Some(path),
            });
        }
    }
    Ok(())
}

fn should_skip_parts(parts: &[String]) -> bool {
    parts
        .iter()
        .any(|p| p.eq_ignore_ascii_case("__MACOSX") || p.starts_with('.'))
}

/// Strips any single-directory wrapper layers (e.g. `my_skin/my_skin/sprites/...`),
/// stopping before `sprites/`, and returns the deepest stripped folder name.
fn strip_wrapper_dirs(entries: &mut [EntryPlan]) -> Option<String> {
    let mut deepest: Option<String> = None;
    loop {
        let Some(first_top) = entries.first().and_then(|e| e.rel_parts.first()).cloned() else {
            break;
        };
        if first_top.eq_ignore_ascii_case("sprites") {
            break;
        }
        let all_nested_same = entries
            .iter()
            .all(|e| e.rel_parts.len() >= 2 && e.rel_parts[0].eq_ignore_ascii_case(&first_top));
        if !all_nested_same {
            break;
        }
        for e in entries.iter_mut() {
            e.rel_parts.remove(0);
        }
        deepest = Some(first_top);
    }
    deepest
}

fn make_staging_dir(skins_root: &Path, base_id: &str) -> Result<PathBuf, SkinError> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_dir = skins_root.join(format!(".{base_id}.{stamp}.tmp"));
    if tmp_dir.exists() {
        let _ = fs::remove_dir_all(&tmp_dir);
    }
    fs::create_dir_all(&tmp_dir)?;
    Ok(tmp_dir)
}

fn read_entry_bytes(
    plan: &EntryPlan,
    source: &mut StagedSource<'_>,
    total_bytes: &mut u64,
) -> Result<Vec<u8>, SkinError> {
    let limit = MAX_EXTRACTED_BYTES
        .saturating_sub(*total_bytes)
        .saturating_add(1);
    let mut buf = Vec::new();
    match source {
        StagedSource::Archive(archive) => {
            let mut entry = archive
                .by_index(plan.index)
                .map_err(|e| SkinError::Zip(e.to_string()))?;
            entry.by_ref().take(limit).read_to_end(&mut buf)?;
        }
        StagedSource::Folder => {
            let path = plan
                .src_path
                .as_ref()
                .ok_or_else(|| SkinError::Io(std::io::Error::other("Missing source path")))?;
            let f = File::open(path)?;
            f.take(limit).read_to_end(&mut buf)?;
        }
    }
    *total_bytes = total_bytes.saturating_add(buf.len() as u64);
    if *total_bytes > MAX_EXTRACTED_BYTES {
        return Err(SkinError::Zip(
            "Extracted skin size exceeds 64 MB safety limit".into(),
        ));
    }
    Ok(buf)
}

fn read_capped_file(path: &Path, total_bytes: &mut u64) -> Result<Vec<u8>, SkinError> {
    let limit = MAX_EXTRACTED_BYTES
        .saturating_sub(*total_bytes)
        .saturating_add(1);
    let mut buf = Vec::new();
    File::open(path)?.take(limit).read_to_end(&mut buf)?;
    *total_bytes = total_bytes.saturating_add(buf.len() as u64);
    if *total_bytes > MAX_EXTRACTED_BYTES {
        return Err(SkinError::Zip(
            "Extracted skin size exceeds 64 MB safety limit".into(),
        ));
    }
    Ok(buf)
}

fn stage_and_commit_entries(
    skins_root: &Path,
    base_id: &str,
    entries: &[EntryPlan],
    mut source: StagedSource<'_>,
    policy: ImportConflictPolicy,
) -> Result<ImportedSkin, SkinError> {
    fs::create_dir_all(skins_root)?;
    let tmp_dir = make_staging_dir(skins_root, base_id)?;
    let sprites_dir = tmp_dir.join("sprites");
    fs::create_dir_all(&sprites_dir)?;

    let standard_re = standard_sprite_regex();

    let result = (|| -> Result<(), SkinError> {
        let mut total_bytes: u64 = 0;
        let mut recognized: Vec<(&EntryPlan, String)> = Vec::new();
        let mut unrecognized: Vec<&EntryPlan> = Vec::new();

        for plan in entries {
            let file_name = plan
                .rel_parts
                .last()
                .map(|s| s.as_str())
                .unwrap_or_default();
            let lower_name = file_name.to_ascii_lowercase();
            let depth = plan.rel_parts.len();
            let in_root = depth == 1;
            let in_sprites = depth == 2 && plan.rel_parts[0].eq_ignore_ascii_case("sprites");

            if in_root && lower_name == "skin.json" {
                let buf = read_entry_bytes(plan, &mut source, &mut total_bytes)?;
                fs::write(tmp_dir.join("skin.json"), &buf)?;
                continue;
            }
            if (in_root || in_sprites) && lower_name == "tray.png" {
                let buf = read_entry_bytes(plan, &mut source, &mut total_bytes)?;
                fs::write(tmp_dir.join("tray.png"), &buf)?;
                continue;
            }
            if !(in_root || in_sprites) {
                continue;
            }
            if (lower_name.ends_with(".png") || lower_name.ends_with(".gif"))
                && standard_re.is_match(file_name)
            {
                recognized.push((plan, file_name.to_string()));
            } else if (lower_name.ends_with(".png") || lower_name.ends_with(".gif"))
                && normalize_alias_filename(file_name).is_some()
            {
                let normalized = normalize_alias_filename(file_name).unwrap();
                recognized.push((plan, normalized));
            } else if is_supported_image_path(Path::new(file_name)) {
                unrecognized.push(plan);
            }
        }

        if !recognized.is_empty() {
            for (plan, out_name) in recognized {
                let buf = read_entry_bytes(plan, &mut source, &mut total_bytes)?;
                fs::write(sprites_dir.join(out_name), &buf)?;
            }
        } else if !unrecognized.is_empty() {
            unrecognized.sort_by(|a, b| {
                a.rel_parts
                    .last()
                    .unwrap_or(&String::new())
                    .to_ascii_lowercase()
                    .cmp(
                        &b.rel_parts
                            .last()
                            .unwrap_or(&String::new())
                            .to_ascii_lowercase(),
                    )
            });

            if unrecognized.len() == 1 {
                let plan = unrecognized[0];
                let name = plan.rel_parts.last().map(|s| s.as_str()).unwrap_or("");
                let buf = read_entry_bytes(plan, &mut source, &mut total_bytes)?;
                if name.to_ascii_lowercase().ends_with(".gif") {
                    fs::write(sprites_dir.join("type.gif"), &buf)?;
                } else if let Ok(img) = decode_any_image(&buf) {
                    img.save(sprites_dir.join("type_00.png"))?;
                }
            } else {
                let mut idx = 0usize;
                for plan in unrecognized {
                    let buf = read_entry_bytes(plan, &mut source, &mut total_bytes)?;
                    if let Ok(img) = decode_any_image(&buf) {
                        img.save(sprites_dir.join(format!("type_{idx:02}.png")))?;
                        idx += 1;
                    }
                }
            }
        } else {
            return Err(SkinError::NoValidSprites);
        }

        Ok(())
    })();

    if let Err(err) = result {
        let _ = fs::remove_dir_all(&tmp_dir);
        return Err(err);
    }

    commit_staged_skin(skins_root, &tmp_dir, base_id, policy)
}

fn write_unrecognized_as_typing(
    paths: &[&PathBuf],
    sprites_dir: &Path,
    total_bytes: &mut u64,
) -> Result<(), SkinError> {
    if paths.len() == 1 {
        let path = paths[0];
        let buf = read_capped_file(path, total_bytes)?;
        let is_gif = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("gif"));
        if is_gif {
            fs::write(sprites_dir.join("type.gif"), &buf)?;
        } else if let Ok(img) = decode_any_image(&buf) {
            img.save(sprites_dir.join("type_00.png"))?;
        }
        return Ok(());
    }

    let mut idx = 0usize;
    for path in paths {
        let buf = read_capped_file(path, total_bytes)?;
        if let Ok(img) = decode_any_image(&buf) {
            img.save(sprites_dir.join(format!("type_{idx:02}.png")))?;
            idx += 1;
        }
    }
    Ok(())
}

fn decode_any_image(bytes: &[u8]) -> Result<image::RgbaImage, SkinError> {
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(SkinError::Io)?;
    let img = reader.decode()?;
    Ok(img.to_rgba8())
}

fn commit_staged_skin(
    skins_root: &Path,
    tmp_dir: &Path,
    base_id: &str,
    policy: ImportConflictPolicy,
) -> Result<ImportedSkin, SkinError> {
    // Verify at least one valid sprite frame actually decodes before committing.
    let Some(loaded) = try_load_skin_dir(tmp_dir, base_id) else {
        let _ = fs::remove_dir_all(tmp_dir);
        return Err(SkinError::NoValidSprites);
    };

    let id = match policy {
        ImportConflictPolicy::KeepBoth => unique_skin_id(skins_root, base_id),
        ImportConflictPolicy::Overwrite => base_id.to_string(),
    };
    let final_dir = skins_root.join(&id);

    if policy == ImportConflictPolicy::Overwrite && final_dir.exists() {
        let bak_dir = skins_root.join(format!(".{id}.bak"));
        if bak_dir.exists() {
            let _ = fs::remove_dir_all(&bak_dir);
        }
        if let Err(err) = fs::rename(&final_dir, &bak_dir) {
            let _ = fs::remove_dir_all(tmp_dir);
            return Err(SkinError::Io(err));
        }
        if let Err(err) = fs::rename(tmp_dir, &final_dir) {
            let _ = fs::rename(&bak_dir, &final_dir);
            let _ = fs::remove_dir_all(tmp_dir);
            return Err(SkinError::Io(err));
        }
        let _ = fs::remove_dir_all(&bak_dir);
    } else if let Err(err) = fs::rename(tmp_dir, &final_dir) {
        let _ = fs::remove_dir_all(tmp_dir);
        return Err(SkinError::Io(err));
    }

    let display_name = loaded
        .config
        .name
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| id.clone());

    Ok(ImportedSkin {
        id,
        display_name,
        dir: final_dir,
    })
}

fn derive_id_from_image_path(path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("custom_skin");
    let lower = stem.to_ascii_lowercase();
    let is_generic_mood = matches!(
        lower.as_str(),
        "type" | "typing" | "rest" | "idle" | "fast" | "back" | "backspace" | "enter" | "tray"
    );
    let raw = if is_generic_mood {
        path.parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .filter(|n| !n.eq_ignore_ascii_case("sprites"))
            .unwrap_or(stem)
    } else {
        stem
    };
    sanitize_skin_id(raw)
}

fn normalize_alias_filename(file_name: &str) -> Option<String> {
    let path = Path::new(file_name);
    let stem = path.file_stem()?.to_str()?.to_ascii_lowercase();
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();

    let canonical = if stem == "normal_typing"
        || stem.starts_with("normal")
        || stem == "typing"
        || stem.starts_with("typing_")
        || stem.starts_with("typing-")
    {
        "type"
    } else if stem == "rest_typing"
        || stem.starts_with("idle")
        || stem.starts_with("stand")
        || stem.starts_with("wait")
    {
        "rest"
    } else if stem == "fast_typing" {
        "fast"
    } else if stem == "back_typing" || stem.starts_with("backspace") || stem.starts_with("delete") {
        "back"
    } else if stem == "enter_typing" || stem.starts_with("return") {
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
