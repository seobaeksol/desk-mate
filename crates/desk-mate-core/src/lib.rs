#![forbid(unsafe_code)]

pub mod config;
pub mod engine;
pub mod i18n;
pub mod layout;
pub mod mood;
pub mod spring;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_DEVELOPER: &str = "seobaeksol";
pub const APP_GITHUB_URL: &str = "https://github.com/seobaeksol/desk-mate";
pub const APP_RELEASES_URL: &str = "https://github.com/seobaeksol/desk-mate/releases/latest";
pub const APP_EMAIL: &str = "seobaeksol@gmail.com";
pub const APP_MAILTO_URL: &str = "mailto:seobaeksol@gmail.com";

pub use config::{
    default_config_path, load_config, save_config_atomic, AppConfig, InstanceConfig, LanguagePref,
    MAX_INSTANCES, REST_MS_PRESETS, SIZE_PRESETS,
};
pub use engine::{CharacterEngine, FrameTimingConfig};
pub use i18n::{
    fmt_about_body, fmt_character_label, fmt_character_label_hidden, fmt_export_error,
    fmt_export_package_success, fmt_export_success, fmt_gallery_added_status,
    fmt_gallery_applied_status, fmt_gallery_deleted_status, fmt_import_conflict_body,
    fmt_import_zip_error, fmt_import_zip_success, fmt_max_instances, fmt_open_folder_error,
    fmt_rest_option, fmt_running_characters, fmt_skin_menu, fmt_tray_tooltip, tr, Locale, TextKey,
};
pub use layout::{
    arrange_all_default, default_spot, find_spawn_spot, on_any_screen, window_dimensions, Rect,
};
pub use mood::{KeyKind, Mood};
pub use spring::Spring;
