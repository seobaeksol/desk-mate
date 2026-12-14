use std::fs;
use std::sync::Arc;

use desk_mate_core::Mood;
use image::{Rgba, RgbaImage};

use desk_mate_skin::{
    discover_skins, export_built_in_template, load_built_in, parse_skin_json, validate_skin_id,
    SkinPool,
};

#[test]
fn rejects_path_traversal_skin_ids() {
    assert!(!validate_skin_id(""));
    assert!(!validate_skin_id(".."));
    assert!(!validate_skin_id("../evil"));
    assert!(!validate_skin_id("a/b"));
    assert!(!validate_skin_id("a\\b"));
    assert!(!validate_skin_id(".hidden"));
    assert!(validate_skin_id("my_character"));
    assert!(validate_skin_id("귀여운_캐릭터"));
}

#[test]
fn lenient_skin_json_parsing() {
    let cfg = parse_skin_json(
        r#"{
            "NAME": "Demo Skin",
            "scale": 1.25,
            "autofit": false,
            "PIXELART": true,
            "enterHoldSec": 0.9,
            "moodScale": { "type": 0.8, "fast": 0.01 },
            "fps": { "rest": 12, "typing": 0 }
        }"#,
    );
    assert_eq!(cfg.name.as_deref(), Some("Demo Skin"));
    assert!((cfg.scale - 1.25).abs() < 1e-4);
    assert!(!cfg.auto_fit);
    assert!(cfg.pixel_art);
    assert!((cfg.enter_hold_sec - 0.9).abs() < 1e-6);
    assert!((cfg.mood_scale[Mood::Typing.index()] - 0.8).abs() < 1e-4);
    // Out-of-range value ignored
    assert!((cfg.mood_scale[Mood::Fast.index()] - 1.0).abs() < 1e-4);
    assert_eq!(cfg.fps[Mood::Rest.index()], Some(12.0));
    assert_eq!(cfg.fps[Mood::Typing.index()], None);

    // Malformed returns defaults
    let fallback = parse_skin_json("{oops");
    assert_eq!(fallback.scale, 1.0);
    assert!(fallback.auto_fit);
}

#[test]
fn pool_shares_and_releases_weak_entries() {
    let root = std::env::temp_dir().join("desk_mate_skin_pool_test");
    let _ = fs::remove_dir_all(&root);
    let skin_dir = root.join("alpha").join("sprites");
    fs::create_dir_all(&skin_dir).unwrap();

    let img = RgbaImage::from_pixel(16, 16, Rgba([255, 80, 80, 255]));
    img.save(skin_dir.join("type_00.png")).unwrap();

    let discovered = discover_skins(&root);
    assert_eq!(discovered.len(), 1);
    assert_eq!(discovered[0].id, "alpha");

    let mut pool = SkinPool::new(root.clone());
    let a = pool.acquire("alpha");
    let b = pool.acquire("alpha");
    assert!(Arc::ptr_eq(&a, &b));
    assert_eq!(pool.active_count(), 1);
    // Fallbacks populate all moods
    for m in Mood::ALL {
        assert!(!a.sprites[m.index()].is_empty());
    }
    assert_eq!(a.tray_rgba.len(), 32 * 32 * 4);

    // Missing skin falls back to built-in and shares instance
    let f1 = pool.acquire("does_not_exist");
    let f2 = pool.acquire("");
    assert!(Arc::ptr_eq(&f1, &f2));

    drop(a);
    drop(b);
    assert_eq!(pool.active_count(), 1); // only built-in still held

    let exported = export_built_in_template(&root).unwrap();
    assert!(exported.join("skin.json").is_file());
    assert!(exported.join("tray.png").is_file());
    assert!(exported.join("sprites").join("type_00.png").is_file());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn built_in_skin_loads_embedded_gif_frames_and_trims_margins() {
    let skin = load_built_in();
    assert!(skin.is_built_in);
    assert_eq!(skin.sprites[Mood::Rest.index()].len(), 30);
    assert_eq!(skin.sprites[Mood::Typing.index()].len(), 16);
    assert_eq!(skin.sprites[Mood::Fast.index()].len(), 12);
    assert_eq!(skin.sprites[Mood::Back.index()].len(), 6);
    assert_eq!(skin.sprites[Mood::Enter.index()].len(), 6);

    let first = &skin.sprites[Mood::Rest.index()][0];
    assert!(first.width > 0 && first.width < 400);
    assert!(first.height > 0 && first.height < 360);

    for mood in Mood::ALL {
        for frame in &skin.sprites[mood.index()] {
            assert_eq!((frame.width, frame.height), (first.width, first.height));
        }
    }

    assert_eq!(skin.tray_rgba.len(), 32 * 32 * 4);
    assert!(skin.tray_rgba.chunks_exact(4).any(|px| px[3] > 0));
}
