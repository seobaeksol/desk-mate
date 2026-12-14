#![forbid(unsafe_code)]

pub mod bg_remove;
pub mod project;
pub mod spritify;
pub mod window;

pub use bg_remove::{
    apply_brush, flood_erase_at, has_local_ai_model, sample_corner_color, BackgroundRemover,
    BgRemoveMode, BgRemoveParams, BuiltInBgRemover,
};
pub use project::{EditableFrame, EditorError, EditorProject};
pub use spritify::{
    auto_trim_and_align, decode_input_file, slice_auto_components, slice_grid, DecodedInput,
};
pub use window::{run_editor_window, EditorEvent, EditorLaunchOptions};
