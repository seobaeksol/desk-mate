use std::fs::{self, File};
use std::io::Write;
use std::sync::Arc;

use desk_mate_core::Mood;
use image::{Rgba, RgbaImage};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use desk_mate_skin::{
    discover_skins, export_built_in_template, import_skin_zip, load_built_in, load_skin,
    parse_skin_json, resolve_skins_root, validate_skin_id, SkinPool,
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

fn png_bytes(color: [u8; 4]) -> Vec<u8> {
    let img = RgbaImage::from_pixel(16, 16, Rgba(color));
    let mut cursor = std::io::Cursor::new(Vec::new());
    img.write_to(&mut cursor, image::ImageFormat::Png).unwrap();
    cursor.into_inner()
}

#[test]
fn import_zip_flat_wrapped_alias_and_rejects_traversal() {
    let root = std::env::temp_dir().join("desk_mate_zip_import_test");
    let skins_dir = root.join("skins");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&skins_dir).unwrap();

    // 1. Flat root ZIP (skin.json + sprites/type_00.png + tray.png)
    let flat_zip = root.join("flat_demo.zip");
    {
        let mut zw = ZipWriter::new(File::create(&flat_zip).unwrap());
        let opts = SimpleFileOptions::default();
        zw.start_file("skin.json", opts).unwrap();
        zw.write_all(br#"{"name": "Flat Demo"}"#).unwrap();
        zw.start_file("sprites/type_00.png", opts).unwrap();
        zw.write_all(&png_bytes([255, 0, 0, 255])).unwrap();
        zw.start_file("tray.png", opts).unwrap();
        zw.write_all(&png_bytes([0, 255, 0, 255])).unwrap();
        zw.finish().unwrap();
    }
    let imp1 = import_skin_zip(&skins_dir, &flat_zip).unwrap();
    assert_eq!(imp1.id, "flat_demo");
    assert_eq!(imp1.display_name, "Flat Demo");
    let loaded1 = load_skin(&skins_dir, &imp1.id);
    assert!(!loaded1.is_built_in);
    assert_eq!(loaded1.sprites[Mood::Typing.index()].len(), 1);

    // 2. Duplicate import picks a unique non-destructive ID
    let imp2 = import_skin_zip(&skins_dir, &flat_zip).unwrap();
    assert_eq!(imp2.id, "flat_demo_2");

    // 3. Single-folder-wrapped ZIP with loose alias filename
    let wrap_zip = root.join("ignored_name.zip");
    {
        let mut zw = ZipWriter::new(File::create(&wrap_zip).unwrap());
        let opts = SimpleFileOptions::default();
        zw.start_file("wrapped_bot/rest_typing.png", opts).unwrap();
        zw.write_all(&png_bytes([0, 0, 255, 255])).unwrap();
        zw.start_file("wrapped_bot/normal_typing.png", opts)
            .unwrap();
        zw.write_all(&png_bytes([255, 255, 0, 255])).unwrap();
        zw.finish().unwrap();
    }
    let imp3 = import_skin_zip(&skins_dir, &wrap_zip).unwrap();
    assert_eq!(imp3.id, "wrapped_bot");
    let loaded3 = load_skin(&skins_dir, &imp3.id);
    assert!(!loaded3.is_built_in);
    assert_eq!(loaded3.sprites[Mood::Rest.index()].len(), 1);
    assert_eq!(loaded3.sprites[Mood::Typing.index()].len(), 1);

    // 4. Zip Slip traversal entry must be rejected
    let evil_zip = root.join("evil.zip");
    {
        let mut zw = ZipWriter::new(File::create(&evil_zip).unwrap());
        let opts = SimpleFileOptions::default();
        zw.start_file("../escape.png", opts).unwrap();
        zw.write_all(&png_bytes([255, 0, 255, 255])).unwrap();
        zw.finish().unwrap();
    }
    assert!(import_skin_zip(&skins_dir, &evil_zip).is_err());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn custom_skin_auto_normalizes_transparent_margins() {
    let root = std::env::temp_dir().join("desk_mate_normalize_test");
    let sprites_dir = root.join("padded").join("sprites");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&sprites_dir).unwrap();

    // 640x360 image containing only a 100x100 opaque character in the center
    let mut img = RgbaImage::new(640, 360);
    for y in 130..230 {
        for x in 270..370 {
            img.put_pixel(x, y, Rgba([120, 180, 240, 255]));
        }
    }
    img.save(sprites_dir.join("type_00.png")).unwrap();

    let loaded = load_skin(&root, "padded");
    assert!(!loaded.is_built_in);
    let frame = &loaded.sprites[Mood::Typing.index()][0];
    // Cropped to ~104x104 (100x100 + 2px padding on each side)
    assert!(frame.width <= 110 && frame.height <= 110);
    assert_eq!(loaded.reference_size, (frame.width, frame.height));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn resolve_skins_root_prefers_writable_primary_else_fallback() {
    let root = std::env::temp_dir().join("desk_mate_skins_root_test");
    let _ = fs::remove_dir_all(&root);
    let writable_primary = root.join("primary");
    let fallback = root.join("fallback");

    // Writable primary wins
    assert_eq!(
        resolve_skins_root(Some(&writable_primary), &fallback),
        writable_primary
    );
    assert!(!writable_primary.join(".desk_mate_write_probe").exists());

    // Primary pointing at a regular file cannot become a directory -> falls back cleanly
    let file_blocker = root.join("not_a_dir");
    fs::write(&file_blocker, b"x").unwrap();
    assert_eq!(resolve_skins_root(Some(&file_blocker), &fallback), fallback);

    // No primary -> fallback
    assert_eq!(resolve_skins_root(None, &fallback), fallback);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn sample_example_skin_zips_import_and_load_cleanly() {
    let examples_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("skins");
    let root = std::env::temp_dir().join("desk_mate_sample_skins_import_test");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();

    for (zip_name, expect_pixel_art) in [("mochi_pup.zip", false), ("pixel_frog.zip", true)] {
        let zip_path = examples_dir.join(zip_name);
        assert!(zip_path.is_file(), "missing {}", zip_path.display());

        let imported = import_skin_zip(&root, &zip_path).expect("import sample skin zip");
        let loaded = load_skin(&root, &imported.id);
        assert!(!loaded.is_built_in);
        assert!(loaded.config.auto_fit);
        assert_eq!(loaded.config.pixel_art, expect_pixel_art);
        for mood in Mood::ALL {
            assert!(
                !loaded.sprites[mood.index()].is_empty(),
                "{zip_name} missing frames for {mood:?}"
            );
        }
        assert_eq!(loaded.tray_rgba.len(), 32 * 32 * 4);
        assert!(loaded.tray_rgba.chunks_exact(4).any(|px| px[3] > 0));
    }

    let _ = fs::remove_dir_all(&root);
}
