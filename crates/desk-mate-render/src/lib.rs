#![forbid(unsafe_code)]

pub mod compositor;

pub use compositor::{render_frame_bgra, render_frame_rgba, RenderParams};
