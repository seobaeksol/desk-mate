use std::fs;

use desk_mate_core::Mood;
use desk_mate_editor::{
    apply_brush, auto_trim_and_align, flood_erase_at, slice_auto_components, slice_grid,
    BackgroundRemover, BgRemoveMode, BgRemoveParams, BuiltInBgRemover, EditableFrame,
    EditorProject,
};
use desk_mate_skin::load_skin;
use image::{Rgba, RgbaImage};

#[test]
fn flood_fill_preserves_interior_while_chroma_key_removes_it() {
    // 20x20 white background, dark ring, white interior eye at (10, 10)
    let mut img = RgbaImage::from_pixel(20, 20, Rgba([255, 255, 255, 255]));
    for y in 4..16 {
        for x in 4..16 {
            let on_ring = x == 4 || x == 15 || y == 4 || y == 15;
            if on_ring {
                img.put_pixel(x, y, Rgba([20, 20, 20, 255]));
            }
        }
    }

    let remover = BuiltInBgRemover;
    let outer = remover.remove_background(
        &img,
        &BgRemoveParams {
            mode: BgRemoveMode::OuterFloodFill,
            tolerance: 10.0,
            feather: 0.0,
            decontaminate: false,
            despeckle: 0,
            ..Default::default()
        },
    );
    assert_eq!(outer.get_pixel(0, 0).0[3], 0);
    assert_eq!(outer.get_pixel(10, 10).0[3], 255); // interior preserved

    let global = remover.remove_background(
        &img,
        &BgRemoveParams {
            mode: BgRemoveMode::AllMatchingColor,
            tolerance: 10.0,
            feather: 0.0,
            decontaminate: false,
            despeckle: 0,
            ..Default::default()
        },
    );
    assert_eq!(global.get_pixel(0, 0).0[3], 0);
    assert_eq!(global.get_pixel(10, 10).0[3], 0); // interior removed
}

#[test]
fn brush_erase_and_restore_work() {
    let orig = RgbaImage::from_pixel(16, 16, Rgba([100, 150, 200, 255]));
    let mut work = orig.clone();
    apply_brush(&mut work, &orig, 8, 8, 3, true);
    assert_eq!(work.get_pixel(8, 8).0[3], 0);
    apply_brush(&mut work, &orig, 8, 8, 3, false);
    assert_eq!(work.get_pixel(8, 8).0[3], 255);
}

#[test]
fn grid_and_auto_slicers_and_trim_align() {
    let mut sheet = RgbaImage::new(40, 20);
    // Left sprite (6x10)
    for y in 4..14 {
        for x in 4..10 {
            sheet.put_pixel(x, y, Rgba([255, 0, 0, 255]));
        }
    }
    // Right sprite (8x14)
    for y in 2..16 {
        for x in 24..32 {
            sheet.put_pixel(x, y, Rgba([0, 255, 0, 255]));
        }
    }

    let grid = slice_grid(&sheet, 1, 2, 0, 0);
    assert_eq!(grid.len(), 2);

    let auto = slice_auto_components(&sheet, 10);
    assert_eq!(auto.len(), 2);

    let aligned = auto_trim_and_align(&auto, None, true);
    assert_eq!(aligned.len(), 2);
    // Both share the same union bounding box (8x14)
    assert_eq!(aligned[0].dimensions(), (8, 14));
    assert_eq!(aligned[1].dimensions(), (8, 14));
    // Bottom-center alignment: bottom row has opaque pixels in both frames
    assert!(aligned[0].get_pixel(4, 13).0[3] > 0);
    assert!(aligned[1].get_pixel(4, 13).0[3] > 0);
}

#[test]
fn atomic_save_roundtrips_with_skin_loader() {
    let root = std::env::temp_dir().join("desk_mate_editor_save_test");
    let _ = fs::remove_dir_all(&root);

    let mut proj = EditorProject::default();
    proj.skin_id = "bad/name*test".into();
    proj.config.name = Some("Saved Demo".into());
    proj.mood_frames[Mood::Typing.index()].push(EditableFrame::from_image(RgbaImage::from_pixel(
        32,
        32,
        Rgba([80, 180, 240, 255]),
    )));

    let saved_id = proj.save_atomic(&root).expect("save atomic");
    assert!(!saved_id.contains('/'));
    assert!(!saved_id.contains('*'));

    let loaded = load_skin(&root, &saved_id);
    assert!(!loaded.is_built_in);
    assert_eq!(loaded.display_name, "Saved Demo");
    assert_eq!(loaded.sprites[Mood::Typing.index()].len(), 1);
    assert_eq!(loaded.tray_rgba.len(), 32 * 32 * 4);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn gap_closing_preserves_white_character_with_open_outline() {
    // 100x100 white background, white square character with black outline (x=25..75, y=25..75)
    // and a 14px gap at the bottom edge (x=43..57, y=75) simulating open lineart.
    let mut img = RgbaImage::from_pixel(100, 100, Rgba([255, 255, 255, 255]));
    for y in 25..=75 {
        for x in 25..=75 {
            let on_border = x == 25 || x == 75 || y == 25 || y == 75;
            let in_gap = y == 75 && (43..=57).contains(&x);
            if on_border && !in_gap {
                img.put_pixel(x, y, Rgba([20, 20, 20, 255]));
            }
        }
    }

    let remover = BuiltInBgRemover;
    let out = remover.remove_background(
        &img,
        &BgRemoveParams {
            mode: BgRemoveMode::OuterFloodFill,
            close_gap: 10,
            tolerance: 18.0,
            feather: 0.0,
            decontaminate: false,
            despeckle: 0,
            ..Default::default()
        },
    );

    // Outer background removed cleanly
    assert_eq!(out.get_pixel(0, 0).0[3], 0);
    // Pixel right outside the black outline is removed (no thick white halo)
    assert_eq!(out.get_pixel(50, 24).0[3], 0);
    // White character body inside the open outline is preserved
    assert_eq!(out.get_pixel(50, 50).0[3], 255);
}

#[test]
fn magic_wand_erases_only_clicked_pocket() {
    let mut img = RgbaImage::from_pixel(40, 40, Rgba([255, 255, 255, 255]));
    // Draw a dark divider line at x = 20
    for y in 0..40 {
        img.put_pixel(20, y, Rgba([10, 10, 10, 255]));
    }
    flood_erase_at(&mut img, 5, 20, 15.0);
    assert_eq!(img.get_pixel(5, 20).0[3], 0);
    assert_eq!(img.get_pixel(30, 20).0[3], 255);
}
