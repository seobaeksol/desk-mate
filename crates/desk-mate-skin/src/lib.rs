#![forbid(unsafe_code)]

pub mod builtin;
pub mod config;
pub mod import;
pub mod loader;
pub mod pool;
pub mod sprite;

pub use builtin::{export_built_in_template, load_built_in};
pub use config::{parse_skin_json, SkinConfig};
pub use import::{import_skin_zip, ImportedSkin};
pub use loader::{
    default_skins_root, discover_skins, load_skin, resolve_skins_root, validate_skin_id, SkinError,
    SkinInfo,
};
pub use pool::SkinPool;
pub use sprite::{
    decode_gif_bytes, normalize_mood_images, premultiply_rgba, primary_reference_size,
    resize_square_rgba, unpremultiply_rgba, LoadedSkin, SpriteFrame, TRAY_ICON_SIZE,
};
