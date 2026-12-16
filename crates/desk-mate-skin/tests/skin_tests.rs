use std::fs::{self, File};
use std::io::Write;
use std::sync::Arc;

use desk_mate_core::Mood;
use image::{Rgba, RgbaImage};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use desk_mate_skin::{
    delete_skin, discover_skins, export_built_in_template, export_skin_archive, import_skin_folder,
    import_skin_images, import_skin_zip, import_skin_zip_with_policy, inspect_import_target_id,
    load_built_in, load_bundled_sample_thumbnail, load_skin, load_skin_thumbnail, parse_skin_json,
    resolve_skins_root, seed_bundled_samples_if_empty, validate_skin_id, ImportConflictPolicy,
    SkinError, SkinPool,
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

#[test]
fn import_zip_auto_maps_arbitrary_image_names_and_rejects_corrupt() {
    let root = std::env::temp_dir().join("desk_mate_auto_map_test");
    let skins_dir = root.join("skins");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&skins_dir).unwrap();

    // Arbitrary image filenames (cat1.png, cat2.png) should auto-map to Typing rather than silent fallback
    let arbitrary_zip = root.join("kitty.zip");
    {
        let mut zw = ZipWriter::new(File::create(&arbitrary_zip).unwrap());
        let opts = SimpleFileOptions::default();
        zw.start_file("cat1.png", opts).unwrap();
        zw.write_all(&png_bytes([255, 120, 0, 255])).unwrap();
        zw.start_file("cat2.png", opts).unwrap();
        zw.write_all(&png_bytes([255, 160, 0, 255])).unwrap();
        zw.finish().unwrap();
    }
    let imp = import_skin_zip(&skins_dir, &arbitrary_zip).unwrap();
    let loaded = load_skin(&skins_dir, &imp.id);
    assert!(!loaded.is_built_in);
    assert_eq!(loaded.sprites[Mood::Typing.index()].len(), 2);

    // Corrupt PNG with valid extension must be rejected instead of silently falling back
    let corrupt_zip = root.join("broken.zip");
    {
        let mut zw = ZipWriter::new(File::create(&corrupt_zip).unwrap());
        let opts = SimpleFileOptions::default();
        zw.start_file("type_00.png", opts).unwrap();
        zw.write_all(b"not a real png").unwrap();
        zw.finish().unwrap();
    }
    let err = import_skin_zip(&skins_dir, &corrupt_zip).unwrap_err();
    assert!(matches!(err, SkinError::NoValidSprites));

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn import_zip_strips_double_nested_wrapper_and_supports_overwrite() {
    let root = std::env::temp_dir().join("desk_mate_double_wrap_test");
    let skins_dir = root.join("skins");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&skins_dir).unwrap();

    let zip_path = root.join("wrapped.dmskin");
    {
        let mut zw = ZipWriter::new(File::create(&zip_path).unwrap());
        let opts = SimpleFileOptions::default();
        zw.start_file("outer/inner_bot/skin.json", opts).unwrap();
        zw.write_all(br#"{"name": "Inner Bot v1"}"#).unwrap();
        zw.start_file("outer/inner_bot/sprites/type_00.png", opts)
            .unwrap();
        zw.write_all(&png_bytes([10, 200, 30, 255])).unwrap();
        zw.finish().unwrap();
    }

    assert_eq!(
        inspect_import_target_id(&zip_path).as_deref(),
        Some("inner_bot")
    );
    let imp1 =
        import_skin_zip_with_policy(&skins_dir, &zip_path, ImportConflictPolicy::KeepBoth).unwrap();
    assert_eq!(imp1.id, "inner_bot");
    assert_eq!(imp1.display_name, "Inner Bot v1");

    // Overwrite same ID with updated package
    {
        let mut zw = ZipWriter::new(File::create(&zip_path).unwrap());
        let opts = SimpleFileOptions::default();
        zw.start_file("outer/inner_bot/skin.json", opts).unwrap();
        zw.write_all(br#"{"name": "Inner Bot v2"}"#).unwrap();
        zw.start_file("outer/inner_bot/sprites/type_00.png", opts)
            .unwrap();
        zw.write_all(&png_bytes([200, 20, 30, 255])).unwrap();
        zw.finish().unwrap();
    }
    let imp2 = import_skin_zip_with_policy(&skins_dir, &zip_path, ImportConflictPolicy::Overwrite)
        .unwrap();
    assert_eq!(imp2.id, "inner_bot");
    assert_eq!(imp2.display_name, "Inner Bot v2");
    assert_eq!(discover_skins(&skins_dir).len(), 1);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn import_folder_and_loose_images_work() {
    let root = std::env::temp_dir().join("desk_mate_folder_images_test");
    let skins_dir = root.join("skins");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&skins_dir).unwrap();

    // Windows "Extract All" style double-nested folder
    let folder = root.join("my_folder").join("my_folder");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("idle.png"), png_bytes([50, 100, 200, 255])).unwrap();
    fs::write(folder.join("typing.png"), png_bytes([80, 150, 240, 255])).unwrap();

    let outer_folder = root.join("my_folder");
    let imp_folder =
        import_skin_folder(&skins_dir, &outer_folder, ImportConflictPolicy::KeepBoth).unwrap();
    assert_eq!(imp_folder.id, "my_folder");
    let loaded_folder = load_skin(&skins_dir, &imp_folder.id);
    assert!(!loaded_folder.is_built_in);
    assert_eq!(loaded_folder.sprites[Mood::Rest.index()].len(), 1);
    assert_eq!(loaded_folder.sprites[Mood::Typing.index()].len(), 1);

    // Loose arbitrary PNG images
    let img_a = root.join("hero_01.png");
    let img_b = root.join("hero_02.png");
    fs::write(&img_a, png_bytes([200, 100, 50, 255])).unwrap();
    fs::write(&img_b, png_bytes([220, 120, 70, 255])).unwrap();
    let imp_imgs =
        import_skin_images(&skins_dir, &[img_a, img_b], ImportConflictPolicy::KeepBoth).unwrap();
    assert_eq!(imp_imgs.id, "hero_01");
    let loaded_imgs = load_skin(&skins_dir, &imp_imgs.id);
    assert!(!loaded_imgs.is_built_in);
    assert_eq!(loaded_imgs.sprites[Mood::Typing.index()].len(), 2);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn export_dmskin_roundtrip_and_delete_skin() {
    let root = std::env::temp_dir().join("desk_mate_export_delete_test");
    let skins_dir = root.join("skins");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(skins_dir.join("demo").join("sprites")).unwrap();
    fs::write(
        skins_dir.join("demo").join("skin.json"),
        br#"{"name": "Demo Export"}"#,
    )
    .unwrap();
    fs::write(
        skins_dir.join("demo").join("sprites").join("type_00.png"),
        png_bytes([30, 180, 90, 255]),
    )
    .unwrap();

    let pkg_path = root.join("demo.dmskin");
    export_skin_archive(&skins_dir, "demo", &pkg_path).unwrap();
    assert!(pkg_path.is_file());

    delete_skin(&skins_dir, "demo").unwrap();
    assert!(!skins_dir.join("demo").exists());

    let reimported =
        import_skin_zip_with_policy(&skins_dir, &pkg_path, ImportConflictPolicy::Overwrite)
            .unwrap();
    assert_eq!(reimported.id, "demo");
    assert_eq!(reimported.display_name, "Demo Export");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn bundled_samples_seed_and_thumbnails_work() {
    let root = std::env::temp_dir().join("desk_mate_samples_seed_test");
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();

    let seeded = seed_bundled_samples_if_empty(&root);
    assert_eq!(seeded.len(), 2);
    // Second call is a no-op since skins already exist
    assert!(seed_bundled_samples_if_empty(&root).is_empty());

    let (builtin_thumb, builtin_px) = load_skin_thumbnail(&root, None, 72);
    assert_eq!(builtin_thumb.len(), 72 * 72 * 4);
    assert!(!builtin_px);

    let (sample_thumb, sample_px) = load_bundled_sample_thumbnail("pixel_frog", 72).unwrap();
    assert_eq!(sample_thumb.len(), 72 * 72 * 4);
    assert!(sample_px);

    let _ = fs::remove_dir_all(&root);
}
