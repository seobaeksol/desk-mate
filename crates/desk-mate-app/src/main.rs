#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;

use std::env;
use std::path::PathBuf;

use desk_mate_core::{
    default_config_path, load_config, tr, CharacterEngine, FrameTimingConfig, KeyKind, Locale,
    Mood, Rect, TextKey,
};
use desk_mate_editor::{
    auto_trim_and_align, run_editor_window, slice_auto_components, slice_grid, BackgroundRemover,
    BgRemoveMode, BgRemoveParams, BuiltInBgRemover, EditorEvent, EditorLaunchOptions,
};
use desk_mate_platform::{
    detect_system_locale, enable_per_monitor_v2_dpi, find_and_focus_window, find_running_host_hwnd,
    run_message_loop, send_ipc_message, SingleInstanceGuard, TimerResolutionGuard,
    IPC_ADD_CHARACTER, IPC_APPLY_SKIN, IPC_IMPORT_PATH, IPC_LANG_CHANGED, IPC_SKIN_DELETED,
    IPC_SKIN_SAVED,
};
use desk_mate_render::{render_frame_bgra, RenderParams};
use desk_mate_skin::{default_skins_root, load_built_in, SkinPool};
use image::{Rgba, RgbaImage};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.iter().any(|a| a == "--self-test") {
        run_self_test();
        return;
    }

    if args.iter().any(|a| a == "--skin-editor") {
        run_skin_editor_mode(&args);
        return;
    }

    let initial_import_paths: Vec<PathBuf> = args
        .iter()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .map(PathBuf::from)
        .filter(|p| p.exists())
        .collect();

    enable_per_monitor_v2_dpi();
    let guard = if !initial_import_paths.is_empty() {
        match SingleInstanceGuard::acquire_silent("DeskMate.SingleInstance", "DeskMate.BringBack") {
            Ok(Some(g)) => g,
            Ok(None) => {
                // Forward import path(s) to the already-running instance without triggering wake tip.
                let mut host_hwnd = None;
                for _ in 0..10 {
                    if let Some(h) = find_running_host_hwnd() {
                        host_hwnd = Some(h);
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                if let Some(hwnd) = host_hwnd {
                    for p in &initial_import_paths {
                        send_ipc_message(hwnd, IPC_IMPORT_PATH, &p.to_string_lossy());
                    }
                }
                return;
            }
            Err(_) => return,
        }
    } else {
        let Some(g) = SingleInstanceGuard::acquire("DeskMate.SingleInstance", "DeskMate.BringBack")
            .ok()
            .flatten()
        else {
            return;
        };
        g
    };

    let _timer = TimerResolutionGuard::new(1);
    app::start(guard, initial_import_paths);
    run_message_loop();
    app::shutdown();
}

fn run_skin_editor_mode(args: &[String]) {
    let mut initial_skin: Option<String> = None;
    let mut lang_override: Option<Locale> = None;
    let mut notify_hwnd: isize = 0;
    let mut start_in_gallery = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--gallery" => {
                start_in_gallery = true;
            }
            "--skin" => {
                if let Some(val) = args.get(i + 1) {
                    if !val.is_empty() {
                        initial_skin = Some(val.clone());
                    }
                    i += 1;
                }
            }
            "--lang" => {
                if let Some(val) = args.get(i + 1) {
                    lang_override = Locale::from_code(val);
                    i += 1;
                }
            }
            "--notify-hwnd" => {
                if let Some(val) = args.get(i + 1) {
                    notify_hwnd = val.parse::<isize>().unwrap_or(0);
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    let system_locale = detect_system_locale();
    let cfg = load_config(&default_config_path());
    let initial_locale = lang_override.unwrap_or_else(|| cfg.language.resolve(system_locale));

    let Ok(Some(_editor_guard)) =
        SingleInstanceGuard::acquire("DeskMate.SkinEditor", "DeskMate.SkinEditorFocus")
    else {
        let _ = find_and_focus_window(tr(initial_locale, TextKey::EditorWindowTitle));
        return;
    };

    let skins_root = default_skins_root();
    let models_dir = skins_root
        .parent()
        .map(|p| p.join("models"))
        .unwrap_or_else(|| PathBuf::from("models"));

    let _ = run_editor_window(EditorLaunchOptions {
        skins_root,
        models_dir,
        initial_skin,
        start_in_gallery,
        initial_locale,
        on_event: Box::new(move |ev| match ev {
            EditorEvent::SkinSaved(id) => send_ipc_message(notify_hwnd, IPC_SKIN_SAVED, &id),
            EditorEvent::ApplySkin(id) => send_ipc_message(notify_hwnd, IPC_APPLY_SKIN, &id),
            EditorEvent::AddCharacterWithSkin(id) => {
                send_ipc_message(notify_hwnd, IPC_ADD_CHARACTER, &id)
            }
            EditorEvent::SkinDeleted(id) => send_ipc_message(notify_hwnd, IPC_SKIN_DELETED, &id),
            EditorEvent::LanguageChanged(loc) => {
                send_ipc_message(notify_hwnd, IPC_LANG_CHANGED, loc.code())
            }
        }),
    });
}

fn run_self_test() {
    // 1. Core engine
    let mut engine = CharacterEngine::new(0, 0.0);
    engine.handle_key(KeyKind::Other, 0.05);
    assert_eq!(engine.mood, Mood::Typing);
    engine.handle_key(KeyKind::Backspace, 0.1);
    assert_eq!(engine.mood, Mood::Back);
    engine.handle_key(KeyKind::Enter, 0.15);
    assert_eq!(engine.mood, Mood::Enter);
    let _ = engine.tick(2.0, 0.016, 800, [1; 5], &FrameTimingConfig::default());
    assert_eq!(engine.mood, Mood::Rest);

    // 2. Built-in skin & pool
    let built_in = load_built_in();
    assert!(!built_in.sprites[Mood::Rest.index()].is_empty());
    let mut pool = SkinPool::new(std::env::temp_dir().join("desk_mate_selftest_skins"));
    let _s = pool.acquire("");

    // 3. Render compositor
    let mut buf = vec![0u8; 270 * 270 * 4];
    render_frame_bgra(
        &built_in,
        0,
        &RenderParams {
            size: 220,
            dpi_scale: 1.0,
            squash_x: 0.0,
            tilt_x: 0.0,
            lift_x: 0.0,
            mood: Mood::Typing,
        },
        270,
        270,
        &mut buf,
    );
    assert!(buf.chunks_exact(4).any(|px| px[3] > 0));

    // 4. Editor background removal & spritify
    let mut img = RgbaImage::from_pixel(24, 16, Rgba([255, 255, 255, 255]));
    for y in 4..12 {
        for x in 4..10 {
            img.put_pixel(x, y, Rgba([40, 100, 200, 255]));
        }
        for x in 14..20 {
            img.put_pixel(x, y, Rgba([200, 80, 40, 255]));
        }
    }
    let clean = BuiltInBgRemover.remove_background(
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
    assert_eq!(clean.get_pixel(0, 0).0[3], 0);
    assert_eq!(slice_auto_components(&clean, 8).len(), 2);
    assert_eq!(slice_grid(&clean, 1, 2, 0, 0).len(), 2);
    assert_eq!(auto_trim_and_align(&[clean], Some(16), true).len(), 1);

    // 5. Layout & i18n
    let r = Rect::new(0, 0, 1920, 1080);
    assert!(r.width > 0);
    assert!(!tr(Locale::Ko, TextKey::AppName).is_empty());
    assert!(!tr(Locale::En, TextKey::AppName).is_empty());

    println!("desk-mate self-test: OK");
}
