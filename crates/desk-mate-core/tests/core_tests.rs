use desk_mate_core::{
    arrange_all_default, find_spawn_spot, fmt_about_body, load_config, on_any_screen,
    save_config_atomic, tr, window_dimensions, AppConfig, CharacterEngine, FrameTimingConfig,
    InstanceConfig, KeyKind, LanguagePref, Locale, Mood, Rect, TextKey, APP_DEVELOPER, APP_EMAIL,
    APP_GITHUB_URL, APP_VERSION, MAX_INSTANCES,
};

#[test]
fn state_transitions_and_cps_hysteresis() {
    let mut engine = CharacterEngine::new(0, 0.0);
    let timing = FrameTimingConfig::default();
    let counts = [1, 4, 4, 2, 4];

    assert_eq!(engine.mood, Mood::Rest);
    engine.handle_key(KeyKind::Other, 0.05);
    assert_eq!(engine.mood, Mood::Typing);
    assert!(engine.lift.v > 0.0);

    // Push CPS >= 6.5 (9 keys in 1.2s => 7.5 CPS)
    for i in 1..9 {
        engine.handle_key(KeyKind::Other, 0.05 + i as f64 * 0.05);
    }
    engine.tick(0.5, 0.016, 800, counts, &timing);
    assert_eq!(engine.mood, Mood::Fast);

    // Wait > 0.7s while keeping typing alive (rest_ms=1500) so CPS drops below 4.5
    engine.tick(1.55, 0.016, 1500, counts, &timing);
    assert!(engine.cps < 4.5, "expected cps < 4.5, got {}", engine.cps);
    assert_eq!(engine.mood, Mood::Typing);

    // Backspace transitions immediately and returns to Rest after 0.4s
    engine.handle_key(KeyKind::Backspace, 1.6);
    assert_eq!(engine.mood, Mood::Back);
    engine.tick(2.05, 0.016, 1500, counts, &timing);
    assert_eq!(engine.mood, Mood::Rest);

    // Enter holds until total_duration
    engine.handle_key(KeyKind::Enter, 2.2);
    assert_eq!(engine.mood, Mood::Enter);
    engine.tick(2.7, 0.016, 800, counts, &timing);
    assert_eq!(engine.mood, Mood::Enter);
    engine.tick(3.7, 0.016, 800, counts, &timing);
    assert_eq!(engine.mood, Mood::Rest);
}

#[test]
fn spring_clamping_and_idle_dirty_skip() {
    let mut engine = CharacterEngine::new(1, 0.0);
    let timing = FrameTimingConfig::default();
    let counts = [1, 2, 2, 2, 2];

    // Initial dirty draw
    assert!(engine.tick(0.016, 0.016, 800, counts, &timing));
    // Subsequent settled idle ticks skip rendering
    assert!(!engine.tick(0.032, 0.016, 800, counts, &timing));

    // Downward lift velocity clamps at 0
    engine.lift.x = 0.0;
    engine.lift.v = -100.0;
    engine.tick(0.05, 0.016, 800, counts, &timing);
    assert_eq!(engine.lift.x, 0.0);
    assert_eq!(engine.lift.v, 0.0);

    // Squash X caps at 0.1 on rapid key presses
    engine.squash.x = 0.5;
    engine.handle_key(KeyKind::Other, 0.1);
    assert!(engine.squash.x <= 0.1 + f32::EPSILON);
}

#[test]
fn config_sanitize_and_atomic_roundtrip() {
    let mut cfg = AppConfig {
        language: LanguagePref::Ko,
        instances: vec![
            InstanceConfig {
                id: "dup".into(),
                size: 9999,
                rest_ms: 10,
                ..Default::default()
            },
            InstanceConfig {
                id: "DUP".into(),
                size: 10,
                rest_ms: 99_999,
                ..Default::default()
            },
        ],
    };
    cfg.sanitize();
    assert_eq!(cfg.instances.len(), 2);
    assert_ne!(cfg.instances[0].id, cfg.instances[1].id);
    assert_eq!(cfg.instances[0].size, 220);
    assert_eq!(cfg.instances[0].rest_ms, 800);
    assert_eq!(cfg.instances[1].size, 220);
    assert_eq!(cfg.instances[1].rest_ms, 800);

    // Cap at MAX_INSTANCES
    cfg.instances = (0..20).map(|_| InstanceConfig::default()).collect();
    cfg.sanitize();
    assert_eq!(cfg.instances.len(), MAX_INSTANCES);

    let tmp_path = std::env::temp_dir().join("desk_mate_core_cfg_test.json");
    save_config_atomic(&tmp_path, &cfg).expect("save atomic");
    let loaded = load_config(&tmp_path);
    assert_eq!(loaded.language, LanguagePref::Ko);
    assert_eq!(loaded.instances.len(), MAX_INSTANCES);
    let _ = std::fs::remove_file(&tmp_path);

    // Corrupt file falls back gracefully
    let bad_path = std::env::temp_dir().join("desk_mate_core_bad_cfg.json");
    std::fs::write(&bad_path, "{broken json").expect("write bad");
    let fallback = load_config(&bad_path);
    assert_eq!(fallback.instances.len(), 1);
    let _ = std::fs::remove_file(&bad_path);
}

#[test]
fn layout_spawn_and_arrange_avoid_overlap() {
    let monitor = Rect::new(0, 0, 1920, 1040);
    let (w, h) = window_dimensions(220, 1.0);
    let existing = vec![Rect::new(1600, 700, w, h)];
    let (sx, sy) = find_spawn_spot(monitor, &[monitor], (1600, 700), w, h, &existing, 1.0);
    let spawned = Rect::new(sx, sy, w, h);
    assert!(on_any_screen(spawned, &[monitor]));
    assert!(
        (spawned.center_x() - existing[0].center_x()).abs() >= 70
            || (spawned.center_y() - existing[0].center_y()).abs() >= 70
    );

    let arranged = arrange_all_default(monitor, &[(w, h), (w, h), (w, h)]);
    assert_eq!(arranged.len(), 3);
    assert_ne!(arranged[0], arranged[1]);
    assert_ne!(arranged[1], arranged[2]);

    assert!(!on_any_screen(Rect::new(5000, 5000, w, h), &[monitor]));
}

#[test]
fn i18n_locale_resolution_and_non_empty() {
    assert_eq!(LanguagePref::System.resolve(Locale::Ko), Locale::Ko);
    assert_eq!(LanguagePref::System.resolve(Locale::En), Locale::En);
    assert_eq!(LanguagePref::Ko.resolve(Locale::En), Locale::Ko);
    assert_eq!(LanguagePref::En.resolve(Locale::Ko), Locale::En);

    for locale in [Locale::Ko, Locale::En] {
        assert!(!tr(locale, TextKey::EditorBgModeOuter).is_empty());
        assert!(!tr(locale, TextKey::TipBgModeOuter).is_empty());
        assert!(!tr(locale, TextKey::EditorAutoTrimAlign).is_empty());
        assert!(!tr(locale, TextKey::TipAutoTrimAlign).is_empty());
        assert!(!tr(locale, TextKey::CheckForUpdates).is_empty());
        assert!(!tr(locale, TextKey::FirstRunWelcomeTitle).is_empty());
        assert!(!tr(locale, TextKey::FirstRunWelcomeBody).is_empty());
        assert!(!tr(locale, TextKey::FooterCheckUpdates).is_empty());
        assert!(!tr(locale, TextKey::AboutBtnOpenGitHub).is_empty());
        assert!(!tr(locale, TextKey::AboutBtnCopyEmail).is_empty());
        assert!(!tr(locale, TextKey::AboutBtnCopied).is_empty());
        assert!(!tr(locale, TextKey::AboutBtnCheckUpdates).is_empty());
        assert!(!tr(locale, TextKey::AboutBtnClose).is_empty());
        assert!(!tr(locale, TextKey::FooterCopyEmail).is_empty());
        assert!(!tr(locale, TextKey::FooterEmailCopiedStatus).is_empty());

        let about = fmt_about_body(locale);
        assert!(about.contains(APP_VERSION));
        assert!(about.contains(APP_DEVELOPER));
        assert!(about.contains(APP_GITHUB_URL));
        assert!(about.contains(APP_EMAIL));
    }
    assert!(!APP_VERSION.is_empty());
}
