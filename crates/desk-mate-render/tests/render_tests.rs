use desk_mate_core::{window_dimensions, Mood};
use desk_mate_render::{render_frame_bgra, render_frame_rgba, RenderParams};
use desk_mate_skin::{load_built_in, LoadedSkin, SkinConfig, SpriteFrame};
use image::{Rgba, RgbaImage};

#[test]
fn renders_visible_pixels_and_swaps_bgra() {
    let skin = load_built_in();
    let (w, h) = window_dimensions(220, 1.0);
    let mut buf = vec![0u8; (w as usize) * (h as usize) * 4];
    let params = RenderParams {
        size: 220,
        dpi_scale: 1.0,
        squash_x: 0.0,
        tilt_x: 0.0,
        lift_x: 0.0,
        mood: Mood::Typing,
    };
    render_frame_rgba(&skin, 0, &params, w as u32, h as u32, &mut buf);
    assert!(buf.chunks_exact(4).any(|px| px[3] > 0));

    // Solid red sprite verifies R/B swap in BGRA output
    let red_img = RgbaImage::from_pixel(64, 64, Rgba([220, 20, 10, 255]));
    let red_frame = SpriteFrame::from_rgba_image(&red_img);
    let red_skin = LoadedSkin {
        id: "red".into(),
        display_name: "Red".into(),
        is_built_in: false,
        config: SkinConfig::default(),
        sprites: [
            vec![red_frame.clone()],
            vec![red_frame.clone()],
            vec![red_frame.clone()],
            vec![red_frame.clone()],
            vec![red_frame],
        ],
        reference_size: (64, 64),
        tray_rgba: vec![0; 32 * 32 * 4],
    };
    let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
    render_frame_bgra(&red_skin, 0, &params, w as u32, h as u32, &mut bgra);
    let sample = bgra
        .chunks_exact(4)
        .find(|px| px[3] == 255)
        .expect("opaque pixel");
    // In BGRA, blue (~10) is index 0 and red (~220) is index 2
    assert!(sample[2] > sample[0]);
}

#[test]
fn wide_and_tall_skins_match_visual_area() {
    let (w, h) = window_dimensions(220, 1.0);
    let params = RenderParams {
        size: 220,
        dpi_scale: 1.0,
        squash_x: 0.0,
        tilt_x: 0.0,
        lift_x: 0.0,
        mood: Mood::Typing,
    };

    let make_skin = |sw: u32, sh: u32| {
        let f =
            SpriteFrame::from_rgba_image(&RgbaImage::from_pixel(sw, sh, Rgba([200, 120, 80, 255])));
        LoadedSkin {
            id: "s".into(),
            display_name: "s".into(),
            is_built_in: false,
            config: SkinConfig::default(),
            sprites: [
                vec![f.clone()],
                vec![f.clone()],
                vec![f.clone()],
                vec![f.clone()],
                vec![f],
            ],
            reference_size: (sw, sh),
            tray_rgba: vec![0; 32 * 32 * 4],
        }
    };

    let wide = make_skin(400, 280);
    let tall = make_skin(280, 336);
    let mut buf_w = vec![0u8; (w as usize) * (h as usize) * 4];
    let mut buf_t = vec![0u8; (w as usize) * (h as usize) * 4];
    render_frame_rgba(&wide, 0, &params, w as u32, h as u32, &mut buf_w);
    render_frame_rgba(&tall, 0, &params, w as u32, h as u32, &mut buf_t);

    let area_w = buf_w.chunks_exact(4).filter(|p| p[3] > 128).count() as f32;
    let area_t = buf_t.chunks_exact(4).filter(|p| p[3] > 128).count() as f32;
    let ratio = (area_w / area_t).max(area_t / area_w);
    assert!(
        ratio < 1.15,
        "expected similar rendered areas, got wide={area_w}, tall={area_t}, ratio={ratio}"
    );
}
