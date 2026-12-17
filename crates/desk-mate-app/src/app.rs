use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Instant;

use desk_mate_core::{
    arrange_all_default, default_config_path, default_spot, find_spawn_spot, fmt_about_body,
    fmt_character_label, fmt_character_label_hidden, fmt_export_error, fmt_export_success,
    fmt_import_conflict_body, fmt_import_zip_error, fmt_import_zip_success, fmt_max_instances,
    fmt_open_folder_error, fmt_rest_option, fmt_running_characters, fmt_skin_menu,
    fmt_tray_tooltip, load_config, on_any_screen, save_config_atomic, tr, window_dimensions,
    AppConfig, CharacterEngine, InstanceConfig, KeyKind, LanguagePref, Locale, Mood, Rect, TextKey,
    APP_EMAIL, APP_GITHUB_URL, APP_RELEASES_URL, MAX_INSTANCES, REST_MS_PRESETS, SIZE_PRESETS,
};
use desk_mate_platform::{
    clear_window_event_handler, detect_system_locale, enumerate_monitors, is_autostart_enabled,
    monitor_work_area_for_point, open_path_in_explorer, open_url, primary_dpi_scale,
    primary_work_area, set_autostart_enabled, set_window_event_handler, show_about_dialog,
    show_conflict_dialog, show_info_dialog, show_popup_menu, show_warning_dialog,
    AboutDialogOptions, ConflictChoice, GlobalKeyHook, HostEvent, LayeredWindow, MenuItem,
    MessageHost, SingleInstanceGuard, TrayIcon, WakeListener, WindowEventKind, IPC_ADD_CHARACTER,
    IPC_APPLY_SKIN, IPC_IMPORT_PATH, IPC_LANG_CHANGED, IPC_SKIN_DELETED, IPC_SKIN_SAVED,
};
use desk_mate_render::{render_frame_bgra, RenderParams};
use desk_mate_skin::{
    default_skins_root, discover_skins, export_built_in_template, import_skin_folder,
    import_skin_images, import_skin_zip_with_policy, inspect_import_target_id,
    is_skin_archive_path, is_supported_image_path, seed_bundled_samples_if_empty,
    ImportConflictPolicy, LoadedSkin, SkinPool,
};

struct CharacterRuntime {
    uid: usize,
    config: InstanceConfig,
    engine: CharacterEngine,
    skin: Arc<LoadedSkin>,
    window: LayeredWindow,
    moved_at: Option<f64>,
    dpi_scale: f32,
}

impl CharacterRuntime {
    fn display_name(&self, locale: Locale) -> String {
        if self.skin.is_built_in {
            tr(locale, TextKey::DefaultSkinName).to_string()
        } else {
            self.skin.display_name.clone()
        }
    }

    fn draw(&mut self) {
        let skin = &self.skin;
        let frame = self.engine.frame;
        let params = RenderParams {
            size: self.config.size,
            dpi_scale: self.dpi_scale,
            squash_x: self.engine.squash.x,
            tilt_x: self.engine.tilt.x,
            lift_x: self.engine.lift.x,
            mood: self.engine.mood,
        };
        self.window.present_with(|w, h, dst| {
            render_frame_bgra(skin, frame, &params, w, h, dst);
        });
    }
}

enum MenuAction {
    HideChar(usize),
    ToggleCharVisible(usize),
    BringChar(usize),
    ResetCharSpot(usize),
    CloseChar(usize),
    AddChar(String, Option<usize>),
    SetSkin(usize, String),
    RefreshSkin(String),
    OpenSkinGallery,
    OpenSkinEditor(Option<String>),
    ImportSkinZip(Option<usize>),
    ImportSkinFolder(Option<usize>),
    OpenSkinsFolder,
    ExportTemplate,
    SetSize(usize, i32),
    SetRestMs(usize, u32),
    ToggleOnTop(usize),
    ToggleFixed(usize),
    ShowAll,
    HideAll,
    ArrangeAll,
    ToggleAutoStart,
    SetLanguage(LanguagePref),
    CheckForUpdates,
    ShowAbout,
    Quit,
}

enum PostMenuTask {
    Dialog(PendingDialog),
    About(Locale),
    ImportSkinZip { target_uid: Option<usize> },
    ImportSkinFolder { target_uid: Option<usize> },
}

fn execute_post_menu_task(rc: &Rc<RefCell<AppState>>, task: PostMenuTask) {
    match task {
        PostMenuTask::Dialog(d) => d.show(),
        PostMenuTask::About(locale) => {
            let body = fmt_about_body(locale);
            show_about_dialog(&AboutDialogOptions {
                title: tr(locale, TextKey::AboutTitle),
                body: &body,
                github_url: APP_GITHUB_URL,
                releases_url: APP_RELEASES_URL,
                email: APP_EMAIL,
                btn_open_github: tr(locale, TextKey::AboutBtnOpenGitHub),
                btn_copy_email: tr(locale, TextKey::AboutBtnCopyEmail),
                btn_copied: tr(locale, TextKey::AboutBtnCopied),
                btn_check_updates: tr(locale, TextKey::AboutBtnCheckUpdates),
                btn_close: tr(locale, TextKey::AboutBtnClose),
            });
        }
        PostMenuTask::ImportSkinZip { target_uid } => {
            let picked = rfd::FileDialog::new()
                .add_filter("Desk Mate Skin / ZIP", &["dmskin", "zip"])
                .pick_file();
            if let Some(zip_path) = picked {
                import_and_apply_paths(rc, &[zip_path], target_uid, true);
            }
        }
        PostMenuTask::ImportSkinFolder { target_uid } => {
            let picked = rfd::FileDialog::new().pick_folder();
            if let Some(folder_path) = picked {
                import_and_apply_paths(rc, &[folder_path], target_uid, true);
            }
        }
    }
}

struct PendingDialog {
    title: String,
    body: String,
    is_warning: bool,
    open_after: Option<PathBuf>,
}

impl PendingDialog {
    fn show(self) {
        if self.is_warning {
            show_warning_dialog(&self.title, &self.body);
        } else {
            show_info_dialog(&self.title, &self.body);
        }
        if let Some(path) = self.open_after {
            let _ = open_path_in_explorer(&path);
        }
    }
}

struct AppState {
    config_path: PathBuf,
    config: AppConfig,
    system_locale: Locale,
    locale: Locale,
    skin_pool: SkinPool,
    chars: Vec<CharacterRuntime>,
    next_uid: usize,
    spawn_counter: u64,
    start_instant: Instant,
    last_tick: f64,
    host: MessageHost,
    tray: TrayIcon,
    pending_drops: VecDeque<(Option<usize>, Vec<PathBuf>)>,
    _key_hook: Option<GlobalKeyHook>,
    _wake_listener: Option<WakeListener>,
    _guard: SingleInstanceGuard,
}

thread_local! {
    static APP_STATE: RefCell<Option<Rc<RefCell<AppState>>>> = const { RefCell::new(None) };
}

pub fn start(guard: SingleInstanceGuard, initial_import_paths: Vec<PathBuf>) {
    let config_path = default_config_path();
    let is_first_run = !config_path.exists();
    let config = load_config(&config_path);
    let system_locale = detect_system_locale();
    let locale = config.language.resolve(system_locale);

    let skins_root = default_skins_root();
    let _ = std::fs::create_dir_all(&skins_root);
    if is_first_run {
        seed_bundled_samples_if_empty(&skins_root);
    }
    let mut skin_pool = SkinPool::new(skins_root);

    let host = MessageHost::new(16).expect("message host");
    let built_in = skin_pool.acquire("");
    let init_tip = fmt_tray_tooltip(locale, 1, tr(locale, TextKey::DefaultSkinName));
    let tray = TrayIcon::new(
        host.hwnd_raw(),
        host.tray_callback_msg(),
        &init_tip,
        &built_in.tray_rgba,
    );

    set_window_event_handler(Box::new(|uid, kind| {
        dispatch_window_event(uid, kind);
    }));

    let wake_listener = WakeListener::start(
        guard.wake_event_raw(),
        host.hwnd_raw(),
        desk_mate_platform::WM_APP_BRING_BACK,
    );

    let key_hook = GlobalKeyHook::start(Box::new(|kind: KeyKind| {
        APP_STATE.with(|slot| {
            let opt = slot.borrow().clone();
            if let Some(rc) = opt {
                if let Ok(mut st) = rc.try_borrow_mut() {
                    st.handle_global_key(kind);
                }
            }
        });
    }));

    let state = Rc::new(RefCell::new(AppState {
        config_path,
        config,
        system_locale,
        locale,
        skin_pool,
        chars: Vec::new(),
        next_uid: 1,
        spawn_counter: 0,
        start_instant: Instant::now(),
        last_tick: 0.0,
        host,
        tray,
        pending_drops: VecDeque::new(),
        _key_hook: key_hook,
        _wake_listener: wake_listener,
        _guard: guard,
    }));

    APP_STATE.with(|slot| {
        *slot.borrow_mut() = Some(state.clone());
    });

    {
        let mut st = state.borrow_mut();
        let initial_configs = st.config.instances.clone();
        for cfg in initial_configs.into_iter().take(MAX_INSTANCES) {
            st.spawn_character(cfg, true);
        }
        if st.chars.is_empty() {
            st.spawn_character(InstanceConfig::default(), true);
        }
        if is_first_run {
            st.save_config();
            let now = st.start_instant.elapsed().as_secs_f64();
            for ch in &mut st.chars {
                ch.engine.set_mood(Mood::Enter, true, now);
                ch.draw();
            }
        }
        st.update_tray();
        if is_first_run && initial_import_paths.is_empty() {
            st.tray.show_balloon(
                tr(st.locale, TextKey::FirstRunWelcomeTitle),
                tr(st.locale, TextKey::FirstRunWelcomeBody),
                8000,
            );
        }
        if !initial_import_paths.is_empty() {
            st.pending_drops.push_back((None, initial_import_paths));
            st.host.post_deferred();
        }
        let state_for_host = state.clone();
        st.host.set_handler(Box::new(move |ev| {
            dispatch_host_event(&state_for_host, ev);
        }));
    }
}

pub fn shutdown() {
    clear_window_event_handler();
    APP_STATE.with(|slot| {
        *slot.borrow_mut() = None;
    });
}

fn dispatch_window_event(uid: usize, kind: WindowEventKind) {
    let opt = APP_STATE.with(|slot| slot.borrow().clone());
    let Some(rc) = opt else {
        return;
    };
    match kind {
        WindowEventKind::RightClick(x, y) => {
            show_character_menu_modal(&rc, uid, x, y);
        }
        WindowEventKind::DroppedFiles(paths) => {
            if !paths.is_empty() {
                if let Ok(mut st) = rc.try_borrow_mut() {
                    st.pending_drops.push_back((Some(uid), paths));
                    st.host.post_deferred();
                }
            }
        }
        other => {
            if let Ok(mut st) = rc.try_borrow_mut() {
                st.handle_window_event(uid, other);
            }
        }
    }
}

fn resolve_import_policy(
    skins_root: &std::path::Path,
    locale: Locale,
    candidate_id: Option<&str>,
) -> Option<ImportConflictPolicy> {
    let Some(id) = candidate_id else {
        return Some(ImportConflictPolicy::KeepBoth);
    };
    if !skins_root.join(id).exists() {
        return Some(ImportConflictPolicy::KeepBoth);
    }
    let title = tr(locale, TextKey::ImportConflictTitle);
    let body = fmt_import_conflict_body(locale, id);
    match show_conflict_dialog(title, &body) {
        ConflictChoice::Overwrite => Some(ImportConflictPolicy::Overwrite),
        ConflictChoice::KeepBoth => Some(ImportConflictPolicy::KeepBoth),
        ConflictChoice::Cancel => None,
    }
}

fn import_and_apply_paths(
    rc: &Rc<RefCell<AppState>>,
    paths: &[PathBuf],
    target_uid: Option<usize>,
    show_success_modal: bool,
) {
    if paths.is_empty() {
        return;
    }
    let (skins_root, locale) = {
        let Ok(st) = rc.try_borrow() else {
            return;
        };
        (st.skin_pool.skins_root().clone(), st.locale)
    };

    let result = if paths.len() == 1 && is_skin_archive_path(&paths[0]) {
        let target_id = inspect_import_target_id(&paths[0]);
        let Some(policy) = resolve_import_policy(&skins_root, locale, target_id.as_deref()) else {
            return;
        };
        import_skin_zip_with_policy(&skins_root, &paths[0], policy)
    } else if paths.len() == 1 && paths[0].is_dir() {
        let target_id = inspect_import_target_id(&paths[0]);
        let Some(policy) = resolve_import_policy(&skins_root, locale, target_id.as_deref()) else {
            return;
        };
        import_skin_folder(&skins_root, &paths[0], policy)
    } else {
        let image_paths: Vec<PathBuf> = paths
            .iter()
            .filter(|p| p.is_file() && is_supported_image_path(p))
            .cloned()
            .collect();
        if image_paths.is_empty() {
            PendingDialog {
                title: tr(locale, TextKey::DropUnsupportedTitle).to_string(),
                body: tr(locale, TextKey::DropUnsupportedBody).to_string(),
                is_warning: true,
                open_after: None,
            }
            .show();
            return;
        }
        let target_id = inspect_import_target_id(&image_paths[0]);
        let Some(policy) = resolve_import_policy(&skins_root, locale, target_id.as_deref()) else {
            return;
        };
        import_skin_images(&skins_root, &image_paths, policy)
    };

    let dialog = match result {
        Ok(imported) => {
            let title = tr(locale, TextKey::ImportZipSuccessTitle).to_string();
            let body = fmt_import_zip_success(locale, &imported.display_name);
            if let Ok(mut st) = rc.try_borrow_mut() {
                st.skin_pool.invalidate(&imported.id);
                let uid = target_uid.or_else(|| st.chars.first().map(|c| c.uid));
                if let Some(u) = uid {
                    st.apply_skin_to(u, &imported.id, true);
                }
                if !show_success_modal {
                    st.tray.show_balloon(&title, &body, 2500);
                }
            }
            if show_success_modal {
                Some(PendingDialog {
                    title,
                    body,
                    is_warning: false,
                    open_after: None,
                })
            } else {
                None
            }
        }
        Err(err) => Some(PendingDialog {
            title: tr(locale, TextKey::ImportZipErrorTitle).to_string(),
            body: fmt_import_zip_error(locale, &err.to_string()),
            is_warning: true,
            open_after: None,
        }),
    };
    if let Some(d) = dialog {
        d.show();
    }
}

fn dispatch_host_event(rc: &Rc<RefCell<AppState>>, ev: HostEvent) {
    match ev {
        HostEvent::TrayRightClick(x, y) => {
            show_tray_menu_modal(rc, x, y);
        }
        HostEvent::Deferred => {
            while let Some((uid, paths)) = rc
                .try_borrow_mut()
                .ok()
                .and_then(|mut st| st.pending_drops.pop_front())
            {
                import_and_apply_paths(rc, &paths, uid, false);
            }
        }
        other => {
            let dialog = if let Ok(mut st) = rc.try_borrow_mut() {
                st.handle_host_event(other)
            } else {
                None
            };
            if let Some(d) = dialog {
                d.show();
            }
        }
    }
}

fn show_character_menu_modal(rc: &Rc<RefCell<AppState>>, uid: usize, x: i32, y: i32) {
    let built = {
        let Ok(st) = rc.try_borrow() else {
            return;
        };
        st.build_character_menu(uid)
    };
    let Some((owner_hwnd, items, mut actions)) = built else {
        return;
    };
    let Some(cmd) = show_popup_menu(owner_hwnd, x, y, &items) else {
        return;
    };
    let Some(action) = actions.remove(&cmd) else {
        return;
    };
    let Some(task) = (if let Ok(mut st) = rc.try_borrow_mut() {
        st.dispatch_menu_action(action)
    } else {
        None
    }) else {
        return;
    };
    execute_post_menu_task(rc, task);
}

fn show_tray_menu_modal(rc: &Rc<RefCell<AppState>>, x: i32, y: i32) {
    let built = {
        let Ok(st) = rc.try_borrow() else {
            return;
        };
        st.build_tray_menu()
    };
    let (owner_hwnd, items, mut actions) = built;
    let Some(cmd) = show_popup_menu(owner_hwnd, x, y, &items) else {
        return;
    };
    let Some(action) = actions.remove(&cmd) else {
        return;
    };
    let Some(task) = (if let Ok(mut st) = rc.try_borrow_mut() {
        st.dispatch_menu_action(action)
    } else {
        None
    }) else {
        return;
    };
    execute_post_menu_task(rc, task);
}

impl AppState {
    fn now(&self) -> f64 {
        self.start_instant.elapsed().as_secs_f64()
    }

    fn spawn_character(&mut self, cfg: InstanceConfig, show: bool) -> Option<usize> {
        let uid = self.next_uid;
        self.next_uid += 1;
        let parity = self.spawn_counter;
        self.spawn_counter += 1;

        let skin = self.skin_pool.acquire(&cfg.skin);
        let dpi = primary_dpi_scale();
        let (win_w, win_h) = window_dimensions(cfg.size, dpi);
        let monitors = enumerate_monitors();
        let primary = primary_work_area();

        let (x, y) = cfg
            .origin
            .filter(|&(ox, oy)| on_any_screen(Rect::new(ox, oy, win_w, win_h), &monitors))
            .unwrap_or_else(|| default_spot(primary, win_w, win_h, dpi));

        let window = LayeredWindow::new(uid, x, y, win_w, win_h, cfg.on_top, cfg.fixed)?;
        let actual_dpi = window.dpi_scale();
        let now = self.now();
        let mut runtime = CharacterRuntime {
            uid,
            config: cfg,
            engine: CharacterEngine::new(parity, now),
            skin,
            window,
            moved_at: None,
            dpi_scale: actual_dpi,
        };
        if (actual_dpi - dpi).abs() > 0.01 {
            let (rw, rh) = window_dimensions(runtime.config.size, actual_dpi);
            runtime.window.resize(rw, rh);
        }
        if show {
            runtime.draw();
            runtime.window.show();
        }
        self.chars.push(runtime);
        Some(uid)
    }

    fn handle_global_key(&mut self, kind: KeyKind) {
        let now = self.now();
        for ch in &mut self.chars {
            ch.engine.handle_key(kind, now);
        }
    }

    fn handle_tick(&mut self) {
        let now = self.now();
        let dt = (now - self.last_tick).clamp(0.0, 0.05) as f32;
        self.last_tick = now;

        let mut need_save = false;
        for ch in &mut self.chars {
            let counts = ch.skin.frame_counts();
            let timing = ch.skin.config.timing();
            let dirty = ch.engine.tick(now, dt, ch.config.rest_ms, counts, &timing);
            if dirty && ch.window.is_visible() {
                ch.draw();
            }
            if let Some(moved_at) = ch.moved_at {
                if now - moved_at > 0.5 {
                    ch.moved_at = None;
                    let r = ch.window.rect();
                    ch.config.origin = Some((r.x, r.y));
                    need_save = true;
                }
            }
        }
        if need_save {
            self.save_config();
        }
    }

    fn handle_window_event(&mut self, uid: usize, kind: WindowEventKind) {
        match kind {
            WindowEventKind::Moved(x, y) => {
                let now = self.now();
                if let Some(ch) = self.chars.iter_mut().find(|c| c.uid == uid) {
                    ch.config.origin = Some((x, y));
                    ch.moved_at = Some(now);
                }
            }
            WindowEventKind::CtrlWheel(delta) => {
                let now = self.now();
                if let Some(ch) = self.chars.iter_mut().find(|c| c.uid == uid) {
                    if !ch.config.fixed && delta != 0 {
                        let step = if delta > 0 { 15 } else { -15 };
                        let next_size = (ch.config.size + step).clamp(60, 500);
                        if next_size != ch.config.size {
                            let old_r = ch.window.rect();
                            ch.config.size = next_size;
                            let (new_w, new_h) = window_dimensions(next_size, ch.dpi_scale);
                            // Keep bottom-center anchored while resizing
                            let new_x = old_r.x + (old_r.width - new_w) / 2;
                            let new_y = old_r.y + (old_r.height - new_h);
                            ch.window.set_pos(new_x, new_y);
                            ch.window.resize(new_w, new_h);
                            ch.config.origin = Some((new_x, new_y));
                            ch.moved_at = Some(now);
                            ch.engine.mark_dirty();
                            if ch.window.is_visible() {
                                ch.draw();
                            }
                        }
                    }
                }
            }
            WindowEventKind::RightClick(_, _) | WindowEventKind::DroppedFiles(_) => {}
            WindowEventKind::CloseRequested => {
                if self.chars.len() <= 1 {
                    self.quit();
                } else {
                    self.close_character(uid);
                }
            }
        }
    }

    fn handle_host_event(&mut self, ev: HostEvent) -> Option<PendingDialog> {
        match ev {
            HostEvent::Tick => self.handle_tick(),
            HostEvent::TrayRightClick(_, _) | HostEvent::Deferred => {}
            HostEvent::TrayDoubleClick => self.bring_all_back(false),
            HostEvent::BringAllBack => self.bring_all_back(true),
            HostEvent::Ipc { tag, payload } => match tag {
                IPC_SKIN_SAVED => self.refresh_skin(&payload),
                IPC_APPLY_SKIN => {
                    if let Some(first_uid) = self.chars.first().map(|c| c.uid) {
                        self.apply_skin_to(first_uid, &payload, true);
                    }
                }
                IPC_ADD_CHARACTER => {
                    return self.add_character(&payload, None);
                }
                IPC_IMPORT_PATH => {
                    let path = PathBuf::from(payload);
                    if path.exists() {
                        self.pending_drops.push_back((None, vec![path]));
                        self.host.post_deferred();
                    }
                }
                IPC_SKIN_DELETED => {
                    self.skin_pool.invalidate(&payload);
                    let affected: Vec<usize> = self
                        .chars
                        .iter()
                        .filter(|c| c.skin.id.eq_ignore_ascii_case(&payload))
                        .map(|c| c.uid)
                        .collect();
                    for uid in affected {
                        self.apply_skin_to(uid, "", true);
                    }
                }
                IPC_LANG_CHANGED => {
                    if let Some(loc) = Locale::from_code(&payload) {
                        let pref = match loc {
                            Locale::Ko => LanguagePref::Ko,
                            Locale::En => LanguagePref::En,
                        };
                        self.set_language(pref);
                    }
                }
                _ => {}
            },
        }
        None
    }

    fn save_config(&mut self) {
        self.config.instances = self
            .chars
            .iter()
            .map(|c| {
                let mut cfg = c.config.clone();
                let r = c.window.rect();
                cfg.origin = Some((r.x, r.y));
                cfg
            })
            .collect();
        self.config.sanitize();
        let _ = save_config_atomic(&self.config_path, &self.config);
    }

    fn update_tray(&mut self) {
        let count = self.chars.len();
        let first_name = self
            .chars
            .first()
            .map(|c| c.display_name(self.locale))
            .unwrap_or_else(|| tr(self.locale, TextKey::DefaultSkinName).to_string());
        let tip = fmt_tray_tooltip(self.locale, count, &first_name);
        if let Some(first) = self.chars.first() {
            self.tray.update(&tip, &first.skin.tray_rgba);
        }
    }

    fn apply_skin_to(&mut self, uid: usize, skin_id: &str, save: bool) {
        let next = self.skin_pool.acquire(skin_id);
        let now = self.now();
        if let Some(ch) = self.chars.iter_mut().find(|c| c.uid == uid) {
            ch.skin = next;
            ch.config.skin = ch.skin.id.clone();
            ch.engine.announce_skin(now);
            if ch.window.is_visible() {
                ch.draw();
            }
        }
        if save {
            self.save_config();
        }
        self.update_tray();
    }

    fn refresh_skin(&mut self, skin_id: &str) {
        self.skin_pool.invalidate(skin_id);
        let target_uids: Vec<(usize, String)> = self
            .chars
            .iter()
            .filter(|c| c.skin.id.eq_ignore_ascii_case(skin_id))
            .map(|c| (c.uid, c.skin.id.clone()))
            .collect();
        for (uid, id) in target_uids {
            self.apply_skin_to(uid, &id, false);
        }
        self.update_tray();
    }

    fn add_character(&mut self, skin_id: &str, anchor_uid: Option<usize>) -> Option<PendingDialog> {
        if self.chars.len() >= MAX_INSTANCES {
            return Some(PendingDialog {
                title: tr(self.locale, TextKey::AppName).to_string(),
                body: fmt_max_instances(self.locale, MAX_INSTANCES),
                is_warning: false,
                open_after: None,
            });
        }
        let anchor = anchor_uid
            .and_then(|id| self.chars.iter().find(|c| c.uid == id))
            .or_else(|| self.chars.last());
        let (size, rest_ms, on_top, anchor_pos, anchor_area, dpi) = if let Some(a) = anchor {
            let r = a.window.rect();
            let area = monitor_work_area_for_point(r.center_x(), r.center_y());
            (
                a.config.size,
                a.config.rest_ms,
                a.config.on_top,
                (r.x, r.y),
                area,
                a.dpi_scale,
            )
        } else {
            let area = primary_work_area();
            (220, 800, true, (area.x, area.y), area, primary_dpi_scale())
        };

        let existing_visible: Vec<Rect> = self
            .chars
            .iter()
            .filter(|c| c.window.is_visible())
            .map(|c| c.window.rect())
            .collect();
        let monitors = enumerate_monitors();
        let (win_w, win_h) = window_dimensions(size, dpi);
        let (sx, sy) = find_spawn_spot(
            anchor_area,
            &monitors,
            anchor_pos,
            win_w,
            win_h,
            &existing_visible,
            dpi,
        );

        let cfg = InstanceConfig {
            skin: skin_id.to_string(),
            size,
            rest_ms,
            on_top,
            fixed: false,
            origin: Some((sx, sy)),
            ..InstanceConfig::default()
        };
        if let Some(uid) = self.spawn_character(cfg, true) {
            if let Some(ch) = self.chars.iter_mut().find(|c| c.uid == uid) {
                ch.engine.pop();
                ch.draw();
            }
        }
        self.save_config();
        self.update_tray();
        None
    }

    fn close_character(&mut self, uid: usize) {
        if self.chars.len() <= 1 {
            return;
        }
        if let Some(pos) = self.chars.iter().position(|c| c.uid == uid) {
            self.chars.remove(pos);
            self.save_config();
            self.update_tray();
        }
    }

    fn bring_all_back(&mut self, show_tip: bool) {
        let monitors = enumerate_monitors();
        let primary = primary_work_area();
        for ch in &mut self.chars {
            let r = ch.window.rect();
            if !on_any_screen(r, &monitors) {
                let (dx, dy) = default_spot(primary, r.width, r.height, ch.dpi_scale);
                ch.window.set_pos(dx, dy);
                ch.config.origin = Some((dx, dy));
            }
            ch.window.show();
            ch.engine.pop();
            ch.draw();
        }
        self.save_config();
        if show_tip {
            self.tray.show_balloon(
                tr(self.locale, TextKey::AppName),
                tr(self.locale, TextKey::AlreadyRunningTip),
                2500,
            );
        }
    }

    fn arrange_all(&mut self) {
        let primary = primary_work_area();
        let sizes: Vec<(i32, i32)> = self
            .chars
            .iter()
            .map(|c| {
                let r = c.window.rect();
                (r.width, r.height)
            })
            .collect();
        let spots = arrange_all_default(primary, &sizes);
        for (ch, (x, y)) in self.chars.iter_mut().zip(spots) {
            ch.window.set_pos(x, y);
            ch.config.origin = Some((x, y));
            ch.window.show();
            ch.engine.pop();
            ch.draw();
        }
        self.save_config();
    }

    fn set_language(&mut self, pref: LanguagePref) {
        self.config.language = pref;
        self.locale = pref.resolve(self.system_locale);
        self.save_config();
        self.update_tray();
    }

    fn open_skins_folder(&self) -> Option<PendingDialog> {
        let root = self.skin_pool.skins_root();
        let _ = std::fs::create_dir_all(root);
        if let Err(err) = open_path_in_explorer(root) {
            return Some(PendingDialog {
                title: tr(self.locale, TextKey::OpenFolderErrorTitle).to_string(),
                body: fmt_open_folder_error(self.locale, &err),
                is_warning: true,
                open_after: None,
            });
        }
        None
    }

    fn export_template(&self) -> Option<PendingDialog> {
        match export_built_in_template(self.skin_pool.skins_root()) {
            Ok(path) => Some(PendingDialog {
                title: tr(self.locale, TextKey::ExportSuccessTitle).to_string(),
                body: fmt_export_success(self.locale, &path.to_string_lossy()),
                is_warning: false,
                open_after: Some(path),
            }),
            Err(err) => Some(PendingDialog {
                title: tr(self.locale, TextKey::ExportErrorTitle).to_string(),
                body: fmt_export_error(self.locale, &err.to_string()),
                is_warning: true,
                open_after: None,
            }),
        }
    }

    fn open_skin_gallery(&self) {
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let mut cmd = Command::new(exe);
        cmd.arg("--skin-editor")
            .arg("--gallery")
            .arg("--lang")
            .arg(self.locale.code())
            .arg("--notify-hwnd")
            .arg(self.host.hwnd_raw().to_string());
        let _ = cmd.spawn();
    }

    fn open_skin_editor(&self, skin_id: Option<String>) {
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let mut cmd = Command::new(exe);
        cmd.arg("--skin-editor")
            .arg("--lang")
            .arg(self.locale.code())
            .arg("--notify-hwnd")
            .arg(self.host.hwnd_raw().to_string());
        if let Some(id) = skin_id {
            if !id.is_empty() {
                cmd.arg("--skin").arg(id);
            }
        }
        let _ = cmd.spawn();
    }

    fn build_language_submenu(
        &self,
        actions: &mut HashMap<u32, MenuAction>,
        next_id: &mut u32,
    ) -> MenuItem {
        let mut push = |label: String, checked: bool, act: MenuAction| -> MenuItem {
            let id = *next_id;
            *next_id += 1;
            actions.insert(id, act);
            MenuItem::Action {
                id,
                label,
                checked,
                enabled: true,
            }
        };
        MenuItem::Submenu {
            label: tr(self.locale, TextKey::LanguageMenu).to_string(),
            items: vec![
                push(
                    tr(self.locale, TextKey::LangSystem).to_string(),
                    self.config.language == LanguagePref::System,
                    MenuAction::SetLanguage(LanguagePref::System),
                ),
                push(
                    tr(self.locale, TextKey::LangKorean).to_string(),
                    self.config.language == LanguagePref::Ko,
                    MenuAction::SetLanguage(LanguagePref::Ko),
                ),
                push(
                    tr(self.locale, TextKey::LangEnglish).to_string(),
                    self.config.language == LanguagePref::En,
                    MenuAction::SetLanguage(LanguagePref::En),
                ),
            ],
        }
    }

    fn build_add_submenu(
        &self,
        anchor: Option<usize>,
        actions: &mut HashMap<u32, MenuAction>,
        next_id: &mut u32,
    ) -> MenuItem {
        let mut items = Vec::new();
        let id = *next_id;
        *next_id += 1;
        actions.insert(id, MenuAction::AddChar(String::new(), anchor));
        items.push(MenuItem::Action {
            id,
            label: tr(self.locale, TextKey::DefaultSkinName).to_string(),
            checked: false,
            enabled: true,
        });

        let discovered = discover_skins(self.skin_pool.skins_root());
        if !discovered.is_empty() {
            items.push(MenuItem::Separator);
            for info in discovered {
                let id = *next_id;
                *next_id += 1;
                actions.insert(id, MenuAction::AddChar(info.id, anchor));
                items.push(MenuItem::Action {
                    id,
                    label: info.display_name,
                    checked: false,
                    enabled: true,
                });
            }
        }
        MenuItem::Submenu {
            label: tr(self.locale, TextKey::AddCharacter).to_string(),
            items,
        }
    }

    fn build_character_menu(
        &self,
        uid: usize,
    ) -> Option<(isize, Vec<MenuItem>, HashMap<u32, MenuAction>)> {
        let ch = self.chars.iter().find(|c| c.uid == uid)?;
        let mut actions: HashMap<u32, MenuAction> = HashMap::new();
        let mut next_id: u32 = 1;
        let locale = self.locale;

        let current_skin_id = ch.skin.id.clone();
        let current_is_builtin = ch.skin.is_built_in;
        let current_size = ch.config.size;
        let current_rest = ch.config.rest_ms;
        let current_on_top = ch.config.on_top;
        let current_fixed = ch.config.fixed;
        let display_name = ch.display_name(locale);
        let owner_hwnd = ch.window.hwnd_raw();
        let discovered = discover_skins(self.skin_pool.skins_root());

        let add_menu = self.build_add_submenu(Some(uid), &mut actions, &mut next_id);
        let lang_menu = self.build_language_submenu(&mut actions, &mut next_id);

        let mut add = |label: String, checked: bool, enabled: bool, act: MenuAction| -> MenuItem {
            let id = next_id;
            next_id += 1;
            actions.insert(id, act);
            MenuItem::Action {
                id,
                label,
                checked,
                enabled,
            }
        };

        let mut skin_items = vec![add(
            tr(locale, TextKey::DefaultSkinName).to_string(),
            current_is_builtin,
            true,
            MenuAction::SetSkin(uid, String::new()),
        )];
        if !discovered.is_empty() {
            skin_items.push(MenuItem::Separator);
            for info in discovered {
                let checked = !current_is_builtin && info.id.eq_ignore_ascii_case(&current_skin_id);
                skin_items.push(add(
                    info.display_name,
                    checked,
                    true,
                    MenuAction::SetSkin(uid, info.id),
                ));
            }
        }
        skin_items.push(MenuItem::Separator);
        skin_items.push(add(
            tr(locale, TextKey::SkinOpenGallery).to_string(),
            false,
            true,
            MenuAction::OpenSkinGallery,
        ));
        skin_items.push(add(
            tr(locale, TextKey::SkinOpenEditor).to_string(),
            false,
            true,
            MenuAction::OpenSkinEditor(if current_is_builtin {
                None
            } else {
                Some(current_skin_id.clone())
            }),
        ));
        skin_items.push(add(
            tr(locale, TextKey::SkinImportZip).to_string(),
            false,
            true,
            MenuAction::ImportSkinZip(Some(uid)),
        ));
        skin_items.push(add(
            tr(locale, TextKey::SkinImportFolder).to_string(),
            false,
            true,
            MenuAction::ImportSkinFolder(Some(uid)),
        ));
        skin_items.push(add(
            tr(locale, TextKey::SkinRefresh).to_string(),
            false,
            true,
            MenuAction::RefreshSkin(current_skin_id),
        ));
        skin_items.push(add(
            tr(locale, TextKey::SkinOpenFolder).to_string(),
            false,
            true,
            MenuAction::OpenSkinsFolder,
        ));
        skin_items.push(add(
            tr(locale, TextKey::SkinExportTemplate).to_string(),
            false,
            true,
            MenuAction::ExportTemplate,
        ));

        let size_keys = [
            TextKey::SizeTiny,
            TextKey::SizeSmall,
            TextKey::SizeNormal,
            TextKey::SizeLarge,
            TextKey::SizeHuge,
        ];
        let size_items: Vec<MenuItem> = SIZE_PRESETS
            .iter()
            .zip(size_keys.iter())
            .map(|(&val, &key)| {
                add(
                    tr(locale, key).to_string(),
                    current_size == val,
                    true,
                    MenuAction::SetSize(uid, val),
                )
            })
            .collect();

        let rest_items: Vec<MenuItem> = REST_MS_PRESETS
            .iter()
            .map(|&val| {
                add(
                    fmt_rest_option(locale, val),
                    current_rest == val,
                    true,
                    MenuAction::SetRestMs(uid, val),
                )
            })
            .collect();

        let mut items = vec![
            add(
                tr(locale, TextKey::HideCharacter).to_string(),
                false,
                true,
                MenuAction::HideChar(uid),
            ),
            add_menu,
            MenuItem::Separator,
            add(
                tr(locale, TextKey::SkinOpenGallery).to_string(),
                false,
                true,
                MenuAction::OpenSkinGallery,
            ),
            add(
                tr(locale, TextKey::SkinImportZip).to_string(),
                false,
                true,
                MenuAction::ImportSkinZip(Some(uid)),
            ),
            MenuItem::Submenu {
                label: fmt_skin_menu(locale, &display_name),
                items: skin_items,
            },
            MenuItem::Submenu {
                label: tr(locale, TextKey::SizeMenu).to_string(),
                items: size_items,
            },
            MenuItem::Submenu {
                label: tr(locale, TextKey::RestTimingMenu).to_string(),
                items: rest_items,
            },
            add(
                tr(locale, TextKey::AlwaysOnTop).to_string(),
                current_on_top,
                true,
                MenuAction::ToggleOnTop(uid),
            ),
            add(
                tr(locale, TextKey::LockPosition).to_string(),
                current_fixed,
                true,
                MenuAction::ToggleFixed(uid),
            ),
            MenuItem::Separator,
            add(
                tr(locale, TextKey::BringHere).to_string(),
                false,
                true,
                MenuAction::ResetCharSpot(uid),
            ),
        ];

        if self.chars.len() > 1 {
            items.push(add(
                tr(locale, TextKey::CloseThisCharacter).to_string(),
                false,
                true,
                MenuAction::CloseChar(uid),
            ));
        }

        items.push(MenuItem::Separator);
        items.push(add(
            tr(locale, TextKey::AutoStart).to_string(),
            is_autostart_enabled(),
            true,
            MenuAction::ToggleAutoStart,
        ));
        items.push(lang_menu);
        items.push(add(
            tr(locale, TextKey::CheckForUpdates).to_string(),
            false,
            true,
            MenuAction::CheckForUpdates,
        ));
        items.push(add(
            tr(locale, TextKey::AboutAndGuide).to_string(),
            false,
            true,
            MenuAction::ShowAbout,
        ));
        items.push(add(
            tr(
                locale,
                if self.chars.len() > 1 {
                    TextKey::QuitAll
                } else {
                    TextKey::Quit
                },
            )
            .to_string(),
            false,
            true,
            MenuAction::Quit,
        ));

        Some((owner_hwnd, items, actions))
    }

    fn build_tray_menu(&self) -> (isize, Vec<MenuItem>, HashMap<u32, MenuAction>) {
        let mut actions: HashMap<u32, MenuAction> = HashMap::new();
        let mut next_id: u32 = 1;
        let locale = self.locale;
        let can_close = self.chars.len() > 1;
        let any_hidden = self.chars.iter().any(|c| !c.window.is_visible());
        let any_visible = self.chars.iter().any(|c| c.window.is_visible());

        let add_menu = self.build_add_submenu(None, &mut actions, &mut next_id);
        let lang_menu = self.build_language_submenu(&mut actions, &mut next_id);

        let mut add = |label: String, checked: bool, enabled: bool, act: MenuAction| -> MenuItem {
            let id = next_id;
            next_id += 1;
            actions.insert(id, act);
            MenuItem::Action {
                id,
                label,
                checked,
                enabled,
            }
        };

        let mut list_items = Vec::new();
        for (i, ch) in self.chars.iter().enumerate() {
            let vis = ch.window.is_visible();
            let name = ch.display_name(locale);
            let label = if vis {
                fmt_character_label(locale, i + 1, &name)
            } else {
                fmt_character_label_hidden(locale, i + 1, &name)
            };
            list_items.push(MenuItem::Submenu {
                label,
                items: vec![
                    add(
                        tr(locale, TextKey::BringHereJump).to_string(),
                        false,
                        true,
                        MenuAction::BringChar(ch.uid),
                    ),
                    add(
                        tr(
                            locale,
                            if vis {
                                TextKey::HideCharacter
                            } else {
                                TextKey::ShowCharacter
                            },
                        )
                        .to_string(),
                        false,
                        true,
                        MenuAction::ToggleCharVisible(ch.uid),
                    ),
                    add(
                        tr(locale, TextKey::BringHere).to_string(),
                        false,
                        true,
                        MenuAction::ResetCharSpot(ch.uid),
                    ),
                    MenuItem::Separator,
                    add(
                        tr(locale, TextKey::CloseAction).to_string(),
                        false,
                        can_close,
                        MenuAction::CloseChar(ch.uid),
                    ),
                ],
            });
        }

        let mut items = vec![
            add_menu,
            MenuItem::Submenu {
                label: fmt_running_characters(locale, self.chars.len()),
                items: list_items,
            },
            MenuItem::Separator,
        ];
        if any_hidden {
            items.push(add(
                tr(locale, TextKey::ShowAll).to_string(),
                false,
                true,
                MenuAction::ShowAll,
            ));
        }
        if any_visible {
            items.push(add(
                tr(locale, TextKey::HideAll).to_string(),
                false,
                true,
                MenuAction::HideAll,
            ));
        }
        items.push(add(
            tr(locale, TextKey::ArrangeAll).to_string(),
            false,
            true,
            MenuAction::ArrangeAll,
        ));
        items.push(MenuItem::Separator);
        items.push(add(
            tr(locale, TextKey::SkinOpenGallery).to_string(),
            false,
            true,
            MenuAction::OpenSkinGallery,
        ));
        items.push(add(
            tr(locale, TextKey::SkinOpenEditor).to_string(),
            false,
            true,
            MenuAction::OpenSkinEditor(None),
        ));
        items.push(add(
            tr(locale, TextKey::SkinImportZip).to_string(),
            false,
            true,
            MenuAction::ImportSkinZip(None),
        ));
        items.push(add(
            tr(locale, TextKey::SkinImportFolder).to_string(),
            false,
            true,
            MenuAction::ImportSkinFolder(None),
        ));
        items.push(add(
            tr(locale, TextKey::SkinOpenFolder).to_string(),
            false,
            true,
            MenuAction::OpenSkinsFolder,
        ));
        items.push(add(
            tr(locale, TextKey::SkinExportTemplate).to_string(),
            false,
            true,
            MenuAction::ExportTemplate,
        ));
        items.push(add(
            tr(locale, TextKey::AutoStart).to_string(),
            is_autostart_enabled(),
            true,
            MenuAction::ToggleAutoStart,
        ));
        items.push(lang_menu);
        items.push(MenuItem::Separator);
        items.push(add(
            tr(locale, TextKey::CheckForUpdates).to_string(),
            false,
            true,
            MenuAction::CheckForUpdates,
        ));
        items.push(add(
            tr(locale, TextKey::AboutAndGuide).to_string(),
            false,
            true,
            MenuAction::ShowAbout,
        ));
        items.push(add(
            tr(locale, TextKey::QuitAll).to_string(),
            false,
            true,
            MenuAction::Quit,
        ));

        let owner = self.host.hwnd_raw();
        (owner, items, actions)
    }

    fn dispatch_menu_action(&mut self, action: MenuAction) -> Option<PostMenuTask> {
        match action {
            MenuAction::HideChar(uid) => {
                if let Some(ch) = self.chars.iter().find(|c| c.uid == uid) {
                    ch.window.hide();
                }
            }
            MenuAction::ToggleCharVisible(uid) => {
                if let Some(ch) = self.chars.iter_mut().find(|c| c.uid == uid) {
                    if ch.window.is_visible() {
                        ch.window.hide();
                    } else {
                        ch.window.show();
                        ch.engine.pop();
                        ch.draw();
                    }
                }
            }
            MenuAction::BringChar(uid) => {
                let monitors = enumerate_monitors();
                let primary = primary_work_area();
                if let Some(ch) = self.chars.iter_mut().find(|c| c.uid == uid) {
                    let r = ch.window.rect();
                    if !on_any_screen(r, &monitors) {
                        let (dx, dy) = default_spot(primary, r.width, r.height, ch.dpi_scale);
                        ch.window.set_pos(dx, dy);
                        ch.config.origin = Some((dx, dy));
                    }
                    ch.window.show();
                    ch.engine.pop();
                    ch.draw();
                }
            }
            MenuAction::ResetCharSpot(uid) => {
                let primary = primary_work_area();
                if let Some(ch) = self.chars.iter_mut().find(|c| c.uid == uid) {
                    let r = ch.window.rect();
                    let (dx, dy) = default_spot(primary, r.width, r.height, ch.dpi_scale);
                    ch.window.set_pos(dx, dy);
                    ch.config.origin = Some((dx, dy));
                    ch.window.show();
                    ch.engine.pop();
                    ch.draw();
                }
                self.save_config();
            }
            MenuAction::CloseChar(uid) => self.close_character(uid),
            MenuAction::AddChar(skin_id, anchor) => {
                return self
                    .add_character(&skin_id, anchor)
                    .map(PostMenuTask::Dialog);
            }
            MenuAction::SetSkin(uid, skin_id) => self.apply_skin_to(uid, &skin_id, true),
            MenuAction::RefreshSkin(skin_id) => self.refresh_skin(&skin_id),
            MenuAction::OpenSkinGallery => self.open_skin_gallery(),
            MenuAction::OpenSkinEditor(skin_id) => self.open_skin_editor(skin_id),
            MenuAction::ImportSkinZip(target_uid) => {
                return Some(PostMenuTask::ImportSkinZip { target_uid });
            }
            MenuAction::ImportSkinFolder(target_uid) => {
                return Some(PostMenuTask::ImportSkinFolder { target_uid });
            }
            MenuAction::OpenSkinsFolder => {
                return self.open_skins_folder().map(PostMenuTask::Dialog);
            }
            MenuAction::ExportTemplate => {
                return self.export_template().map(PostMenuTask::Dialog);
            }
            MenuAction::SetSize(uid, size) => {
                if let Some(ch) = self.chars.iter_mut().find(|c| c.uid == uid) {
                    ch.config.size = size;
                    let (w, h) = window_dimensions(size, ch.dpi_scale);
                    ch.window.resize(w, h);
                    ch.engine.mark_dirty();
                    if ch.window.is_visible() {
                        ch.draw();
                    }
                }
                self.save_config();
            }
            MenuAction::SetRestMs(uid, ms) => {
                if let Some(ch) = self.chars.iter_mut().find(|c| c.uid == uid) {
                    ch.config.rest_ms = ms;
                }
                self.save_config();
            }
            MenuAction::ToggleOnTop(uid) => {
                if let Some(ch) = self.chars.iter_mut().find(|c| c.uid == uid) {
                    ch.config.on_top = !ch.config.on_top;
                    ch.window.set_topmost(ch.config.on_top);
                }
                self.save_config();
            }
            MenuAction::ToggleFixed(uid) => {
                if let Some(ch) = self.chars.iter_mut().find(|c| c.uid == uid) {
                    ch.config.fixed = !ch.config.fixed;
                    ch.window.set_fixed(ch.config.fixed);
                }
                self.save_config();
            }
            MenuAction::ShowAll => {
                for ch in &mut self.chars {
                    ch.window.show();
                    ch.engine.pop();
                    ch.draw();
                }
            }
            MenuAction::HideAll => {
                for ch in &self.chars {
                    ch.window.hide();
                }
            }
            MenuAction::ArrangeAll => self.arrange_all(),
            MenuAction::ToggleAutoStart => {
                let next = !is_autostart_enabled();
                set_autostart_enabled(next);
            }
            MenuAction::SetLanguage(pref) => self.set_language(pref),
            MenuAction::CheckForUpdates => {
                let _ = open_url(APP_RELEASES_URL);
            }
            MenuAction::ShowAbout => {
                return Some(PostMenuTask::About(self.locale));
            }
            MenuAction::Quit => self.quit(),
        }
        None
    }

    fn quit(&mut self) {
        self.save_config();
        MessageHost::request_quit();
    }
}
