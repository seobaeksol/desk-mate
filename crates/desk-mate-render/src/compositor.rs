use desk_mate_core::Mood;
use desk_mate_skin::LoadedSkin;
use tiny_skia::{FilterQuality, PixmapMut, PixmapPaint, PixmapRef, Transform};

pub const AUTO_FIT_TARGET: f32 = 440.0;
pub const TARGET_VISUAL_SIZE: f32 = 365.0;
pub const MAX_FIT_EXTENT: f32 = 460.0;

#[derive(Debug, Clone, Copy)]
pub struct RenderParams {
    pub size: i32,
    pub dpi_scale: f32,
    pub squash_x: f32,
    pub tilt_x: f32,
    pub lift_x: f32,
    pub mood: Mood,
}

/// Renders the given skin frame into a premultiplied RGBA8 buffer.
pub fn render_frame_rgba(
    skin: &LoadedSkin,
    frame_idx: usize,
    params: &RenderParams,
    canvas_w: u32,
    canvas_h: u32,
    dst_rgba: &mut [u8],
) {
    dst_rgba.fill(0);
    if canvas_w == 0 || canvas_h == 0 {
        return;
    }
    let expected = (canvas_w as usize) * (canvas_h as usize) * 4;
    if dst_rgba.len() < expected {
        return;
    }

    let Some(frame) = skin.frame_for(params.mood, frame_idx) else {
        return;
    };
    if frame.width == 0 || frame.height == 0 {
        return;
    }
    let Some(src_pixmap) = PixmapRef::from_bytes(&frame.premul_rgba, frame.width, frame.height)
    else {
        return;
    };
    let Some(mut dst_pixmap) = PixmapMut::from_bytes(&mut dst_rgba[..expected], canvas_w, canvas_h)
    else {
        return;
    };

    let unit = (params.size as f32) * params.dpi_scale / AUTO_FIT_TARGET;
    let base_scale = if skin.config.auto_fit {
        // Area-balanced geometric-mean scaling keeps wide, tall, and square skins visually uniform.
        let ref_w = skin.reference_size.0.max(1) as f32;
        let ref_h = skin.reference_size.1.max(1) as f32;
        let geo_scale = TARGET_VISUAL_SIZE / (ref_w * ref_h).sqrt();
        let max_scale =
            (MAX_FIT_EXTENT / frame.width as f32).min(MAX_FIT_EXTENT / frame.height as f32);
        geo_scale.min(max_scale)
    } else {
        1.0
    };
    let mood_mul = skin.config.mood_scale[params.mood.index()];
    let scale = (unit * base_scale * skin.config.scale * mood_mul).max(0.01);

    let draw_w = frame.width as f32 * scale;
    let draw_h = frame.height as f32 * scale;

    let pivot_x = canvas_w as f32 * 0.5;
    let pivot_y = canvas_h as f32 - 10.0 * params.dpi_scale - params.lift_x;

    let sx = (1.0 + params.squash_x * 0.5).max(0.1);
    let sy = (1.0 - params.squash_x).max(0.1);

    // Local sprite offset -> squash -> tilt -> translate to bottom-center pivot
    let transform = Transform::from_translate(-draw_w * 0.5, -draw_h)
        .post_scale(sx, sy)
        .post_rotate((-params.tilt_x).to_degrees())
        .post_translate(pivot_x, pivot_y)
        .pre_scale(scale, scale);

    let quality = if skin.config.pixel_art {
        FilterQuality::Nearest
    } else {
        FilterQuality::Bicubic
    };
    let paint = PixmapPaint {
        opacity: 1.0,
        blend_mode: tiny_skia::BlendMode::SourceOver,
        quality,
    };

    dst_pixmap.draw_pixmap(0, 0, src_pixmap, &paint, transform, None);
}

/// Renders the given skin frame into a premultiplied BGRA8 buffer for Win32 `UpdateLayeredWindow`.
pub fn render_frame_bgra(
    skin: &LoadedSkin,
    frame_idx: usize,
    params: &RenderParams,
    canvas_w: u32,
    canvas_h: u32,
    dst_bgra: &mut [u8],
) {
    render_frame_rgba(skin, frame_idx, params, canvas_w, canvas_h, dst_bgra);
    let expected = (canvas_w as usize) * (canvas_h as usize) * 4;
    if dst_bgra.len() >= expected {
        for px in dst_bgra[..expected].chunks_exact_mut(4) {
            px.swap(0, 2);
        }
    }
}
