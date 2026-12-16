#![forbid(unsafe_code)]

pub mod builtin;
pub mod config;
pub mod import;
pub mod loader;
pub mod pool;
pub mod samples;
pub mod sprite;

pub use builtin::{export_built_in_template, load_built_in};
pub use config::{parse_skin_json, SkinConfig};
pub use import::{
    delete_skin, export_skin_archive, import_skin_folder, import_skin_images, import_skin_zip,
    import_skin_zip_bytes, import_skin_zip_with_policy, inspect_import_target_id,
    is_skin_archive_path, is_supported_image_path, ImportConflictPolicy, ImportedSkin,
};
pub use loader::{
    default_skins_root, discover_skins, load_skin, load_skin_thumbnail, resolve_skins_root,
    validate_skin_id, SkinError, SkinInfo,
};
pub use pool::SkinPool;
pub use samples::{
    bundled_sample_skins, install_bundled_sample, load_bundled_sample_thumbnail,
    seed_bundled_samples_if_empty, BundledSampleSkin,
};
pub use sprite::{
    decode_gif_bytes, normalize_mood_images, premultiply_rgba, primary_reference_size,
    resize_square_rgba, unpremultiply_rgba, LoadedSkin, SpriteFrame, TRAY_ICON_SIZE,
};
