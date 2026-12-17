use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use desk_mate_core::{
    fmt_export_package_success, fmt_gallery_added_status, fmt_gallery_applied_status,
    fmt_gallery_deleted_status, fmt_import_conflict_body, tr, CharacterEngine, KeyKind, Locale,
    Mood, TextKey, APP_DEVELOPER, APP_EMAIL, APP_GITHUB_URL, APP_MAILTO_URL, APP_RELEASES_URL,
    APP_VERSION,
};
use desk_mate_render::{render_frame_rgba, RenderParams};
use desk_mate_skin::{
    bundled_sample_skins, delete_skin, discover_skins, export_skin_archive, import_skin_folder,
    import_skin_images, import_skin_zip_with_policy, inspect_import_target_id,
    install_bundled_sample, is_skin_archive_path, is_supported_image_path,
    load_bundled_sample_thumbnail, load_skin_thumbnail, resize_square_rgba, unpremultiply_rgba,
    ImportConflictPolicy, LoadedSkin,
};
use egui::{
    Color32, ColorImage, Context, CornerRadius, FontData, FontDefinitions, FontFamily,
    Key as EguiKey, Modifiers, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions, Vec2,
};
use image::{imageops, RgbaImage};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Icon, Window, WindowAttributes, WindowId};

use crate::bg_remove::{
    apply_brush, flood_erase_at, has_local_ai_model, sample_corner_color, BackgroundRemover,
    BgRemoveMode, BgRemoveParams, BuiltInBgRemover,
};
use crate::project::{EditableFrame, EditorError, EditorProject};
use crate::spritify::{auto_trim_and_align, decode_input_file, slice_auto_components, slice_grid};

const MAX_UNDO_STEPS: usize = 25;
const THUMB_SIZE: u32 = 48;
const GALLERY_THUMB_SIZE: u32 = 72;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorViewMode {
    Gallery,
    Editor,
}

pub enum EditorEvent {
    SkinSaved(String),
    ApplySkin(String),
    AddCharacterWithSkin(String),
    SkinDeleted(String),
    LanguageChanged(Locale),
}

pub struct EditorLaunchOptions {
    pub skins_root: PathBuf,
    pub models_dir: PathBuf,
    pub initial_skin: Option<String>,
    pub start_in_gallery: bool,
    pub initial_locale: Locale,
    pub on_event: Box<dyn Fn(EditorEvent) + Send>,
}

pub fn run_editor_window(opts: EditorLaunchOptions) -> Result<(), EditorError> {
    let event_loop = EventLoop::new().map_err(|e| EditorError::Window(e.to_string()))?;
    let mut app = EditorApp {
        opts,
        gfx: None,
        state: None,
    };
    event_loop
        .run_app(&mut app)
        .map_err(|e| EditorError::Window(e.to_string()))
}

struct GfxState {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface_config: wgpu::SurfaceConfiguration,
    egui_ctx: Context,
    egui_state: egui_winit::State,
    egui_renderer: egui_wgpu::Renderer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SelectedSlot {
    Mood(Mood),
    Tray,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CanvasTool {
    None,
    PickColor,
    MagicWand,
    Erase,
    Restore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditorToolTab {
    BgRemove,
    TouchUp,
    Spritify,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ApplyScope {
    CurrentFrame,
    CurrentAction,
    EntireSkin,
}

#[derive(Clone)]
struct HistorySnapshot {
    project: EditorProject,
    selected_slot: SelectedSlot,
    selected_frame: usize,
}

struct BgJobResult {
    targets: Vec<(SelectedSlot, usize, RgbaImage)>,
    is_live_preview: bool,
}

struct EditorState {
    locale: Locale,
    view_mode: EditorViewMode,
    project: EditorProject,
    selected_slot: SelectedSlot,
    selected_frame: usize,
    active_tab: EditorToolTab,
    canvas_tool: CanvasTool,
    canvas_zoom: f32,
    canvas_pan: Vec2,
    auto_normalize_on_save: bool,
    show_original: bool,
    brush_size: i32,
    brush_stroke_active: bool,
    bg_params: BgRemoveParams,
    bg_live_dirty: bool,
    bg_live_debounce: Option<Instant>,
    bg_undo_pushed_for_burst: bool,
    local_ai_available: bool,
    grid_rows: u32,
    grid_cols: u32,
    grid_margin: u32,
    grid_spacing: u32,
    auto_min_area: u32,
    max_output_dim: Option<u32>,
    status_text: Option<String>,
    last_saved_id: Option<String>,
    preview_text: String,
    preview_engine: CharacterEngine,
    preview_skin: LoadedSkin,
    preview_dirty: bool,
    start_instant: Instant,
    last_tick: Instant,
    canvas_tex: Option<TextureHandle>,
    canvas_tex_dirty: bool,
    thumb_textures: Vec<TextureHandle>,
    thumbs_dirty: bool,
    preview_tex: Option<TextureHandle>,
    preview_rgba_buf: Vec<u8>,
    bg_tx: Sender<BgJobResult>,
    bg_rx: Receiver<BgJobResult>,
    processing: bool,
    discovered_skins: Vec<(String, String)>,
    gallery_thumbs: HashMap<String, TextureHandle>,
    gallery_thumbs_dirty: bool,
    pending_delete_id: Option<String>,
    undo_stack: Vec<HistorySnapshot>,
    redo_stack: Vec<HistorySnapshot>,
}

impl EditorState {
    fn new(opts: &EditorLaunchOptions) -> Self {
        let project = EditorProject::load_from_skin(&opts.skins_root, opts.initial_skin.as_deref());
        let preview_skin = project.to_preview_skin();
        let (bg_tx, bg_rx) = mpsc::channel();
        let now = Instant::now();
        let discovered_skins = discover_skins(&opts.skins_root)
            .into_iter()
            .map(|s| (s.id, s.display_name))
            .collect();
        let view_mode = if opts.start_in_gallery || opts.initial_skin.is_none() {
            EditorViewMode::Gallery
        } else {
            EditorViewMode::Editor
        };
        Self {
            locale: opts.initial_locale,
            view_mode,
            project,
            selected_slot: SelectedSlot::Mood(Mood::Typing),
            selected_frame: 0,
            active_tab: EditorToolTab::BgRemove,
            canvas_tool: CanvasTool::None,
            canvas_zoom: 1.0,
            canvas_pan: Vec2::ZERO,
            auto_normalize_on_save: true,
            show_original: false,
            brush_size: 14,
            brush_stroke_active: false,
            bg_params: BgRemoveParams::default(),
            bg_live_dirty: false,
            bg_live_debounce: None,
            bg_undo_pushed_for_burst: false,
            local_ai_available: has_local_ai_model(&opts.models_dir),
            grid_rows: 1,
            grid_cols: 4,
            grid_margin: 0,
            grid_spacing: 0,
            auto_min_area: 64,
            max_output_dim: Some(512),
            status_text: None,
            last_saved_id: None,
            preview_text: String::new(),
            preview_engine: CharacterEngine::new(0, 0.0),
            preview_skin,
            preview_dirty: false,
            start_instant: now,
            last_tick: now,
            canvas_tex: None,
            canvas_tex_dirty: true,
            thumb_textures: Vec::new(),
            thumbs_dirty: true,
            preview_tex: None,
            preview_rgba_buf: vec![0u8; 220 * 220 * 4],
            bg_tx,
            bg_rx,
            processing: false,
            discovered_skins,
            gallery_thumbs: HashMap::new(),
            gallery_thumbs_dirty: true,
            pending_delete_id: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    fn refresh_gallery(&mut self, skins_root: &Path) {
        self.discovered_skins = discover_skins(skins_root)
            .into_iter()
            .map(|s| (s.id, s.display_name))
            .collect();
        self.pending_delete_id = None;
        self.gallery_thumbs_dirty = true;
    }

    fn rebuild_gallery_thumbs_if_dirty(&mut self, ctx: &Context, skins_root: &Path) {
        if !self.gallery_thumbs_dirty {
            return;
        }
        self.gallery_thumbs_dirty = false;
        self.gallery_thumbs.clear();

        // Built-in default thumbnail
        let (bytes, pixel_art) = load_skin_thumbnail(skins_root, None, GALLERY_THUMB_SIZE);
        let ci = ColorImage::from_rgba_unmultiplied(
            [GALLERY_THUMB_SIZE as usize, GALLERY_THUMB_SIZE as usize],
            &bytes,
        );
        let tex_opt = if pixel_art {
            TextureOptions::NEAREST
        } else {
            TextureOptions::LINEAR
        };
        self.gallery_thumbs
            .insert(String::new(), ctx.load_texture("gal_builtin", ci, tex_opt));

        // Installed custom skin thumbnails
        for (id, _) in &self.discovered_skins {
            let (bytes, pixel_art) = load_skin_thumbnail(skins_root, Some(id), GALLERY_THUMB_SIZE);
            let ci = ColorImage::from_rgba_unmultiplied(
                [GALLERY_THUMB_SIZE as usize, GALLERY_THUMB_SIZE as usize],
                &bytes,
            );
            let tex_opt = if pixel_art {
                TextureOptions::NEAREST
            } else {
                TextureOptions::LINEAR
            };
            self.gallery_thumbs.insert(
                id.clone(),
                ctx.load_texture(format!("gal_{id}"), ci, tex_opt),
            );
        }

        // Bundled sample thumbnails (for any samples not yet installed)
        for sample in bundled_sample_skins() {
            if let Some((bytes, pixel_art)) =
                load_bundled_sample_thumbnail(sample.id, GALLERY_THUMB_SIZE)
            {
                let ci = ColorImage::from_rgba_unmultiplied(
                    [GALLERY_THUMB_SIZE as usize, GALLERY_THUMB_SIZE as usize],
                    &bytes,
                );
                let tex_opt = if pixel_art {
                    TextureOptions::NEAREST
                } else {
                    TextureOptions::LINEAR
                };
                self.gallery_thumbs.insert(
                    format!("sample:{}", sample.id),
                    ctx.load_texture(format!("gal_sample_{}", sample.id), ci, tex_opt),
                );
            }
        }
    }

    fn snapshot(&self) -> HistorySnapshot {
        HistorySnapshot {
            project: self.project.clone(),
            selected_slot: self.selected_slot,
            selected_frame: self.selected_frame,
        }
    }

    fn push_undo(&mut self) {
        let snap = self.snapshot();
        self.undo_stack.push(snap);
        if self.undo_stack.len() > MAX_UNDO_STEPS {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn undo(&mut self) {
        let Some(prev) = self.undo_stack.pop() else {
            return;
        };
        let curr = self.snapshot();
        self.redo_stack.push(curr);
        self.project = prev.project;
        self.selected_slot = prev.selected_slot;
        self.selected_frame = prev.selected_frame;
        self.mark_all_dirty();
        self.bg_undo_pushed_for_burst = false;
        self.status_text = Some(tr(self.locale, TextKey::EditorUndoneStatus).to_string());
    }

    fn redo(&mut self) {
        let Some(next) = self.redo_stack.pop() else {
            return;
        };
        let curr = self.snapshot();
        self.undo_stack.push(curr);
        self.project = next.project;
        self.selected_slot = next.selected_slot;
        self.selected_frame = next.selected_frame;
        self.mark_all_dirty();
        self.bg_undo_pushed_for_burst = false;
        self.status_text = Some(tr(self.locale, TextKey::EditorRedoneStatus).to_string());
    }

    fn mark_all_dirty(&mut self) {
        self.canvas_tex_dirty = true;
        self.thumbs_dirty = true;
        self.preview_dirty = true;
    }

    fn schedule_live_bg_preview(&mut self) {
        if self.selected_frame_ref().is_none() {
            return;
        }
        self.bg_live_dirty = true;
        self.bg_live_debounce = Some(Instant::now() + Duration::from_millis(120));
    }

    fn tick_live_bg_preview(&mut self) {
        if !self.bg_live_dirty || self.processing {
            return;
        }
        if let Some(deadline) = self.bg_live_debounce {
            if Instant::now() >= deadline {
                self.bg_live_dirty = false;
                self.bg_live_debounce = None;
                self.spawn_bg_remove(ApplyScope::CurrentFrame, true);
            }
        }
    }

    fn current_frames(&self) -> &[EditableFrame] {
        match self.selected_slot {
            SelectedSlot::Mood(m) => &self.project.mood_frames[m.index()],
            SelectedSlot::Tray => self.project.tray_frame.as_slice(),
        }
    }

    fn current_frames_mut(&mut self) -> Option<&mut Vec<EditableFrame>> {
        match self.selected_slot {
            SelectedSlot::Mood(m) => Some(&mut self.project.mood_frames[m.index()]),
            SelectedSlot::Tray => None,
        }
    }

    fn selected_frame_ref(&self) -> Option<&EditableFrame> {
        match self.selected_slot {
            SelectedSlot::Mood(m) => self.project.mood_frames[m.index()].get(self.selected_frame),
            SelectedSlot::Tray => self.project.tray_frame.as_ref(),
        }
    }

    fn selected_frame_mut(&mut self) -> Option<&mut EditableFrame> {
        match self.selected_slot {
            SelectedSlot::Mood(m) => {
                self.project.mood_frames[m.index()].get_mut(self.selected_frame)
            }
            SelectedSlot::Tray => self.project.tray_frame.as_mut(),
        }
    }

    fn clear_current_slot(&mut self) {
        if self.current_frames().is_empty() {
            return;
        }
        self.push_undo();
        match self.selected_slot {
            SelectedSlot::Mood(m) => self.project.mood_frames[m.index()].clear(),
            SelectedSlot::Tray => self.project.tray_frame = None,
        }
        self.selected_frame = 0;
        self.bg_live_dirty = false;
        self.mark_all_dirty();
        self.status_text = Some(tr(self.locale, TextKey::EditorClearedStatus).to_string());
    }

    fn clear_all_slots(&mut self) {
        let has_any = self.project.mood_frames.iter().any(|l| !l.is_empty())
            || self.project.tray_frame.is_some();
        if !has_any {
            return;
        }
        self.push_undo();
        for list in &mut self.project.mood_frames {
            list.clear();
        }
        self.project.tray_frame = None;
        self.selected_frame = 0;
        self.bg_live_dirty = false;
        self.mark_all_dirty();
        self.status_text = Some(tr(self.locale, TextKey::EditorClearedStatus).to_string());
    }

    fn reset_current_frame(&mut self) {
        if self.selected_frame_ref().is_none() {
            return;
        }
        self.push_undo();
        if let Some(f) = self.selected_frame_mut() {
            f.processed = f.original.clone();
        }
        self.bg_live_dirty = false;
        self.bg_undo_pushed_for_burst = false;
        self.mark_all_dirty();
    }

    fn import_paths(&mut self, paths: Vec<PathBuf>) {
        let mut sorted = paths;
        sorted.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

        let mut decoded_all = Vec::new();
        let mut suggested_fps: Option<f64> = None;
        for path in sorted {
            if let Ok(decoded) = decode_input_file(&path) {
                if decoded.suggested_fps.is_some() {
                    suggested_fps = decoded.suggested_fps;
                }
                decoded_all.extend(decoded.frames);
            }
        }
        if decoded_all.is_empty() {
            return;
        }

        self.push_undo();
        match self.selected_slot {
            SelectedSlot::Mood(m) => {
                let list = &mut self.project.mood_frames[m.index()];
                for img in decoded_all {
                    list.push(EditableFrame::from_image(img));
                }
                if let Some(fps) = suggested_fps {
                    if self.project.config.fps[m.index()].is_none() {
                        self.project.config.fps[m.index()] = Some(fps);
                    }
                }
            }
            SelectedSlot::Tray => {
                if let Some(first) = decoded_all.into_iter().next() {
                    self.project.tray_frame = Some(EditableFrame::from_image(first));
                }
            }
        }

        self.mark_all_dirty();
        let len = self.current_frames().len();
        if self.selected_frame >= len {
            self.selected_frame = len.saturating_sub(1);
        }
    }

    fn spawn_bg_remove(&mut self, scope: ApplyScope, is_live_preview: bool) {
        if self.processing {
            return;
        }
        let mut work: Vec<(SelectedSlot, usize, RgbaImage)> = Vec::new();

        match scope {
            ApplyScope::CurrentFrame => match self.selected_slot {
                SelectedSlot::Mood(m) => {
                    if let Some(f) = self.project.mood_frames[m.index()].get(self.selected_frame) {
                        work.push((self.selected_slot, self.selected_frame, f.original.clone()));
                    }
                }
                SelectedSlot::Tray => {
                    if let Some(ref f) = self.project.tray_frame {
                        work.push((self.selected_slot, 0, f.original.clone()));
                    }
                }
            },
            ApplyScope::CurrentAction => match self.selected_slot {
                SelectedSlot::Mood(m) => {
                    for (i, f) in self.project.mood_frames[m.index()].iter().enumerate() {
                        work.push((self.selected_slot, i, f.original.clone()));
                    }
                }
                SelectedSlot::Tray => {
                    if let Some(ref f) = self.project.tray_frame {
                        work.push((self.selected_slot, 0, f.original.clone()));
                    }
                }
            },
            ApplyScope::EntireSkin => {
                for m in Mood::ALL {
                    for (i, f) in self.project.mood_frames[m.index()].iter().enumerate() {
                        work.push((SelectedSlot::Mood(m), i, f.original.clone()));
                    }
                }
                if let Some(ref f) = self.project.tray_frame {
                    work.push((SelectedSlot::Tray, 0, f.original.clone()));
                }
            }
        }

        if work.is_empty() {
            return;
        }

        if !is_live_preview || !self.bg_undo_pushed_for_burst {
            self.push_undo();
            self.bg_undo_pushed_for_burst = is_live_preview;
        }

        let params = self.bg_params.clone();
        let tx = self.bg_tx.clone();
        self.processing = true;
        if !is_live_preview {
            self.status_text = Some(tr(self.locale, TextKey::EditorProcessingStatus).to_string());
        }

        thread::spawn(move || {
            let remover = BuiltInBgRemover;
            let targets = work
                .into_iter()
                .map(|(slot, idx, orig)| {
                    let clean = remover.remove_background(&orig, &params);
                    (slot, idx, clean)
                })
                .collect();
            let _ = tx.send(BgJobResult {
                targets,
                is_live_preview,
            });
        });
    }

    fn poll_bg_jobs(&mut self) {
        while let Ok(res) = self.bg_rx.try_recv() {
            self.processing = false;
            if !res.is_live_preview {
                self.status_text = None;
                self.bg_undo_pushed_for_burst = false;
            }
            for (slot, idx, img) in res.targets {
                match slot {
                    SelectedSlot::Mood(m) => {
                        if let Some(f) = self.project.mood_frames[m.index()].get_mut(idx) {
                            f.processed = img;
                        }
                    }
                    SelectedSlot::Tray => {
                        if let Some(f) = self.project.tray_frame.as_mut() {
                            f.processed = img;
                        }
                    }
                }
            }
            self.mark_all_dirty();
        }
    }

    fn rebuild_preview_if_dirty(&mut self) {
        if self.preview_dirty {
            self.preview_skin = self.project.to_preview_skin();
            self.preview_engine.mark_dirty();
            self.preview_dirty = false;
        }
    }

    fn rebuild_thumbs_if_dirty(&mut self, ctx: &Context) {
        if !self.thumbs_dirty {
            return;
        }
        self.thumbs_dirty = false;
        let tex_opt = if self.project.config.pixel_art {
            TextureOptions::NEAREST
        } else {
            TextureOptions::LINEAR
        };
        self.thumb_textures = self
            .current_frames()
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let bytes =
                    resize_square_rgba(&f.processed, THUMB_SIZE, self.project.config.pixel_art);
                let ci = ColorImage::from_rgba_unmultiplied(
                    [THUMB_SIZE as usize, THUMB_SIZE as usize],
                    &bytes,
                );
                ctx.load_texture(format!("thumb_{i}"), ci, tex_opt)
            })
            .collect();
    }

    fn active_bg_color(&self) -> [u8; 3] {
        self.bg_params
            .target_color
            .or_else(|| {
                self.selected_frame_ref()
                    .map(|f| sample_corner_color(&f.original))
            })
            .unwrap_or([255, 255, 255])
    }
}

struct EditorApp {
    opts: EditorLaunchOptions,
    gfx: Option<GfxState>,
    state: Option<EditorState>,
}

impl ApplicationHandler for EditorApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_some() {
            return;
        }
        let (icon_rgba, _) = load_skin_thumbnail(&self.opts.skins_root, None, 64);
        let window_icon = Icon::from_rgba(icon_rgba, 64, 64).ok();
        let attrs = WindowAttributes::default()
            .with_title(tr(self.opts.initial_locale, TextKey::EditorWindowTitle))
            .with_window_icon(window_icon)
            .with_inner_size(LogicalSize::new(1240.0, 800.0))
            .with_min_inner_size(LogicalSize::new(960.0, 640.0));
        let Ok(window) = event_loop.create_window(attrs) else {
            event_loop.exit();
            return;
        };
        let window = Arc::new(window);
        let Ok(gfx) = init_gfx(window) else {
            event_loop.exit();
            return;
        };
        self.gfx = Some(gfx);
        self.state = Some(EditorState::new(&self.opts));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(gfx) = self.gfx.as_mut() else {
            return;
        };
        let Some(state) = self.state.as_mut() else {
            return;
        };

        let resp = gfx.egui_state.on_window_event(&gfx.window, &event);
        if resp.repaint {
            gfx.window.request_redraw();
        }

        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(new_size) => {
                if new_size.width > 0 && new_size.height > 0 {
                    gfx.surface_config.width = new_size.width;
                    gfx.surface_config.height = new_size.height;
                    gfx.surface.configure(&gfx.device, &gfx.surface_config);
                    gfx.window.request_redraw();
                }
            }
            WindowEvent::DroppedFile(path) => {
                if state.view_mode == EditorViewMode::Gallery {
                    import_path_in_gallery(state, &self.opts, &path);
                } else if is_skin_archive_path(&path) {
                    if let Some(policy) = resolve_editor_import_policy(
                        &self.opts.skins_root,
                        state.locale,
                        inspect_import_target_id(&path).as_deref(),
                    ) {
                        match import_skin_zip_with_policy(&self.opts.skins_root, &path, policy) {
                            Ok(imported) => {
                                state.refresh_gallery(&self.opts.skins_root);
                                state.project = EditorProject::load_from_skin(
                                    &self.opts.skins_root,
                                    Some(&imported.id),
                                );
                                state.selected_frame = 0;
                                state.mark_all_dirty();
                                state.status_text = Some(fmt_gallery_applied_status(
                                    state.locale,
                                    &imported.display_name,
                                ));
                                (self.opts.on_event)(EditorEvent::ApplySkin(imported.id));
                            }
                            Err(err) => state.status_text = Some(err.to_string()),
                        }
                    }
                } else if path.is_dir() {
                    if let Some(policy) = resolve_editor_import_policy(
                        &self.opts.skins_root,
                        state.locale,
                        inspect_import_target_id(&path).as_deref(),
                    ) {
                        match import_skin_folder(&self.opts.skins_root, &path, policy) {
                            Ok(imported) => {
                                state.refresh_gallery(&self.opts.skins_root);
                                state.project = EditorProject::load_from_skin(
                                    &self.opts.skins_root,
                                    Some(&imported.id),
                                );
                                state.selected_frame = 0;
                                state.mark_all_dirty();
                                state.status_text = Some(fmt_gallery_applied_status(
                                    state.locale,
                                    &imported.display_name,
                                ));
                                (self.opts.on_event)(EditorEvent::ApplySkin(imported.id));
                            }
                            Err(err) => state.status_text = Some(err.to_string()),
                        }
                    }
                } else {
                    state.import_paths(vec![path]);
                }
                gfx.window.request_redraw();
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        state: ElementState::Pressed,
                        logical_key,
                        ..
                    },
                ..
            } => {
                if !state.preview_text.is_empty() && gfx.egui_ctx.wants_keyboard_input() {
                    let now = state.start_instant.elapsed().as_secs_f64();
                    let kind = match logical_key {
                        Key::Named(NamedKey::Enter) => KeyKind::Enter,
                        Key::Named(NamedKey::Backspace) => KeyKind::Backspace,
                        _ => KeyKind::Other,
                    };
                    state.preview_engine.handle_key(kind, now);
                }
            }
            WindowEvent::RedrawRequested => {
                state.poll_bg_jobs();
                state.tick_live_bg_preview();
                state.rebuild_preview_if_dirty();
                render_editor_frame(gfx, state, &self.opts);
                gfx.window.request_redraw();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(gfx) = self.gfx.as_ref() {
            gfx.window.request_redraw();
        }
    }
}

fn init_gfx(window: Arc<Window>) -> Result<GfxState, EditorError> {
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
    let surface = instance
        .create_surface(window.clone())
        .map_err(|e| EditorError::Window(e.to_string()))?;
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        compatible_surface: Some(&surface),
        force_fallback_adapter: false,
    }))
    .ok_or_else(|| EditorError::Window("No compatible graphics adapter found".into()))?;

    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("desk-mate-editor-device"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
        },
        None,
    ))
    .map_err(|e| EditorError::Window(e.to_string()))?;

    let size = window.inner_size();
    let caps = surface.get_capabilities(&adapter);
    let format = caps
        .formats
        .iter()
        .copied()
        .find(|f| !f.is_srgb())
        .unwrap_or(caps.formats[0]);

    let surface_config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: size.width.max(1),
        height: size.height.max(1),
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode: caps.alpha_modes[0],
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
    };
    surface.configure(&device, &surface_config);

    let egui_ctx = Context::default();
    install_system_fonts(&egui_ctx);
    egui_ctx.style_mut(|s| {
        s.interaction.tooltip_delay = 0.3;
    });

    let egui_state = egui_winit::State::new(
        egui_ctx.clone(),
        egui::ViewportId::ROOT,
        &window,
        Some(window.scale_factor() as f32),
        None,
        None,
    );
    let egui_renderer = egui_wgpu::Renderer::new(&device, format, None, 1, false);

    Ok(GfxState {
        window,
        surface,
        device,
        queue,
        surface_config,
        egui_ctx,
        egui_state,
        egui_renderer,
    })
}

fn install_system_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let candidates = [
        ("malgun", r"C:\Windows\Fonts\malgun.ttf"),
        ("segoe", r"C:\Windows\Fonts\segoeui.ttf"),
    ];
    for (name, path) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, name.to_owned());
            fonts
                .families
                .entry(FontFamily::Monospace)
                .or_default()
                .push(name.to_owned());
        }
    }
    ctx.set_fonts(fonts);
}

fn render_editor_frame(gfx: &mut GfxState, state: &mut EditorState, opts: &EditorLaunchOptions) {
    let raw_input = gfx.egui_state.take_egui_input(&gfx.window);
    let locale = state.locale;

    let now_inst = Instant::now();
    let dt = (now_inst - state.last_tick).as_secs_f32().clamp(0.0, 0.05);
    state.last_tick = now_inst;
    let now_sec = state.start_instant.elapsed().as_secs_f64();
    let timing = state.project.config.timing();
    let counts = state.preview_skin.frame_counts();
    state.preview_engine.tick(now_sec, dt, 800, counts, &timing);

    // Update preview texture
    let pw = 220u32;
    let ph = 220u32;
    let rp = RenderParams {
        size: 160,
        dpi_scale: 1.0,
        squash_x: state.preview_engine.squash.x,
        tilt_x: state.preview_engine.tilt.x,
        lift_x: state.preview_engine.lift.x,
        mood: state.preview_engine.mood,
    };
    render_frame_rgba(
        &state.preview_skin,
        state.preview_engine.frame,
        &rp,
        pw,
        ph,
        &mut state.preview_rgba_buf,
    );
    let straight_preview = unpremultiply_rgba(&state.preview_rgba_buf);
    let preview_ci =
        ColorImage::from_rgba_unmultiplied([pw as usize, ph as usize], &straight_preview);
    if let Some(tex) = state.preview_tex.as_mut() {
        tex.set(preview_ci, TextureOptions::LINEAR);
    } else {
        state.preview_tex = Some(gfx.egui_ctx.load_texture(
            "preview",
            preview_ci,
            TextureOptions::LINEAR,
        ));
    }

    // Update main canvas texture if dirty
    if state.canvas_tex_dirty {
        state.canvas_tex_dirty = false;
        let tex_opt = if state.project.config.pixel_art {
            TextureOptions::NEAREST
        } else {
            TextureOptions::LINEAR
        };
        if let Some(frame) = state.selected_frame_ref() {
            let img = if state.show_original {
                &frame.original
            } else {
                &frame.processed
            };
            let ci = ColorImage::from_rgba_unmultiplied(
                [img.width() as usize, img.height() as usize],
                img.as_raw(),
            );
            state.canvas_tex = Some(gfx.egui_ctx.load_texture("canvas", ci, tex_opt));
        } else {
            state.canvas_tex = None;
        }
    }

    state.rebuild_thumbs_if_dirty(&gfx.egui_ctx);
    if state.view_mode == EditorViewMode::Gallery {
        state.rebuild_gallery_thumbs_if_dirty(&gfx.egui_ctx, &opts.skins_root);
    }

    let full_output = gfx.egui_ctx.run(raw_input, |ctx| {
        draw_editor_ui(ctx, state, opts, locale);
    });

    gfx.egui_state
        .handle_platform_output(&gfx.window, full_output.platform_output);

    let paint_jobs = gfx
        .egui_ctx
        .tessellate(full_output.shapes, full_output.pixels_per_point);

    let Ok(output_frame) = gfx.surface.get_current_texture() else {
        return;
    };
    let view = output_frame
        .texture
        .create_view(&wgpu::TextureViewDescriptor::default());
    let screen_desc = egui_wgpu::ScreenDescriptor {
        size_in_pixels: [gfx.surface_config.width, gfx.surface_config.height],
        pixels_per_point: gfx.window.scale_factor() as f32,
    };

    for (id, delta) in &full_output.textures_delta.set {
        gfx.egui_renderer
            .update_texture(&gfx.device, &gfx.queue, *id, delta);
    }

    let mut encoder = gfx
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("editor-encoder"),
        });
    gfx.egui_renderer.update_buffers(
        &gfx.device,
        &gfx.queue,
        &mut encoder,
        &paint_jobs,
        &screen_desc,
    );

    {
        let mut rpass = encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("editor-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.11,
                            g: 0.11,
                            b: 0.13,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            })
            .forget_lifetime();
        gfx.egui_renderer
            .render(&mut rpass, &paint_jobs, &screen_desc);
    }

    for id in &full_output.textures_delta.free {
        gfx.egui_renderer.free_texture(id);
    }

    gfx.queue.submit(std::iter::once(encoder.finish()));
    output_frame.present();
}

fn mood_label(locale: Locale, mood: Mood) -> &'static str {
    match mood {
        Mood::Rest => tr(locale, TextKey::EditorMoodRest),
        Mood::Typing => tr(locale, TextKey::EditorMoodTyping),
        Mood::Fast => tr(locale, TextKey::EditorMoodFast),
        Mood::Back => tr(locale, TextKey::EditorMoodBack),
        Mood::Enter => tr(locale, TextKey::EditorMoodEnter),
    }
}

fn mood_tip(locale: Locale, mood: Mood) -> &'static str {
    match mood {
        Mood::Rest => tr(locale, TextKey::TipMoodRest),
        Mood::Typing => tr(locale, TextKey::TipMoodTyping),
        Mood::Fast => tr(locale, TextKey::TipMoodFast),
        Mood::Back => tr(locale, TextKey::TipMoodBack),
        Mood::Enter => tr(locale, TextKey::TipMoodEnter),
    }
}

fn draw_editor_ui(
    ctx: &Context,
    state: &mut EditorState,
    opts: &EditorLaunchOptions,
    locale: Locale,
) {
    // Keyboard shortcuts: Ctrl+Z (undo), Ctrl+Y / Ctrl+Shift+Z (redo)
    if !ctx.wants_keyboard_input() {
        let do_undo = ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, EguiKey::Z));
        let do_redo = ctx.input_mut(|i| {
            i.consume_key(Modifiers::COMMAND, EguiKey::Y)
                || i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, EguiKey::Z)
        });
        if do_undo {
            state.undo();
        } else if do_redo {
            state.redo();
        }
    }

    // Top Toolbar
    egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            let in_gallery = state.view_mode == EditorViewMode::Gallery;
            let gal_btn = egui::Button::new(
                egui::RichText::new(tr(locale, TextKey::EditorTabGallery)).strong(),
            )
            .selected(in_gallery);
            if ui.add(gal_btn).clicked() {
                state.view_mode = EditorViewMode::Gallery;
                state.refresh_gallery(&opts.skins_root);
            }
            let ed_btn = egui::Button::new(
                egui::RichText::new(tr(locale, TextKey::EditorTabEditor)).strong(),
            )
            .selected(!in_gallery);
            if ui.add(ed_btn).clicked() {
                state.view_mode = EditorViewMode::Editor;
                state.mark_all_dirty();
            }

            if !in_gallery {
                ui.separator();
                if ui
                    .button(tr(locale, TextKey::EditorNewSkin))
                    .on_hover_text(tr(locale, TextKey::TipNewSkin))
                    .clicked()
                {
                    state.push_undo();
                    state.view_mode = EditorViewMode::Editor;
                    state.project = EditorProject::default();
                    state.selected_frame = 0;
                    state.canvas_zoom = 1.0;
                    state.canvas_pan = Vec2::ZERO;
                    state.last_saved_id = None;
                    state.mark_all_dirty();
                }

                egui::ComboBox::from_id_salt("load_skin_combo")
                    .selected_text(tr(locale, TextKey::EditorLoadSkin))
                    .show_ui(ui, |ui| {
                        if ui.button(tr(locale, TextKey::DefaultSkinName)).clicked() {
                            state.push_undo();
                            state.view_mode = EditorViewMode::Editor;
                            state.project = EditorProject::load_from_skin(&opts.skins_root, None);
                            state.selected_frame = 0;
                            state.canvas_zoom = 1.0;
                            state.canvas_pan = Vec2::ZERO;
                            state.mark_all_dirty();
                        }
                        let skins = state.discovered_skins.clone();
                        for (id, display) in skins {
                            if ui.button(&display).clicked() {
                                state.push_undo();
                                state.view_mode = EditorViewMode::Editor;
                                state.project =
                                    EditorProject::load_from_skin(&opts.skins_root, Some(&id));
                                state.selected_frame = 0;
                                state.canvas_zoom = 1.0;
                                state.canvas_pan = Vec2::ZERO;
                                state.mark_all_dirty();
                            }
                        }
                    })
                    .response
                    .on_hover_text(tr(locale, TextKey::TipLoadSkin));

                ui.separator();
                let can_undo = !state.undo_stack.is_empty();
                let can_redo = !state.redo_stack.is_empty();
                if ui
                    .add_enabled(
                        can_undo,
                        egui::Button::new(format!("↩ {}", tr(locale, TextKey::EditorUndo))),
                    )
                    .on_hover_text(tr(locale, TextKey::TipUndo))
                    .clicked()
                {
                    state.undo();
                }
                if ui
                    .add_enabled(
                        can_redo,
                        egui::Button::new(format!("↪ {}", tr(locale, TextKey::EditorRedo))),
                    )
                    .on_hover_text(tr(locale, TextKey::TipRedo))
                    .clicked()
                {
                    state.redo();
                }
                if ui
                    .button(tr(locale, TextKey::EditorClearAll))
                    .on_hover_text(tr(locale, TextKey::TipClearAll))
                    .clicked()
                {
                    state.clear_all_slots();
                }

                ui.separator();
                ui.label(tr(locale, TextKey::EditorSkinName))
                    .on_hover_text(tr(locale, TextKey::TipSkinName));
                let mut name_buf = state.project.config.name.clone().unwrap_or_default();
                if ui
                    .add(egui::TextEdit::singleline(&mut name_buf).desired_width(140.0))
                    .on_hover_text(tr(locale, TextKey::TipSkinName))
                    .changed()
                {
                    state.project.skin_id = EditorProject::sanitize_skin_id(&name_buf);
                    state.project.config.name = Some(name_buf);
                }

                ui.checkbox(
                    &mut state.auto_normalize_on_save,
                    tr(locale, TextKey::EditorAutoNormalizeOnSave),
                )
                .on_hover_text(tr(locale, TextKey::TipAutoNormalizeOnSave));

                let save_btn = egui::Button::new(
                    egui::RichText::new(tr(locale, TextKey::EditorSaveAndApply))
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(Color32::from_rgb(56, 130, 214));
                if ui
                    .add(save_btn)
                    .on_hover_text(tr(locale, TextKey::TipSaveAndApply))
                    .clicked()
                {
                    if let Some(saved_id) = save_current_project(state, opts, locale) {
                        (opts.on_event)(EditorEvent::SkinSaved(saved_id));
                    }
                }

                if ui
                    .button(tr(locale, TextKey::EditorExportPackage))
                    .on_hover_text(tr(locale, TextKey::TipExportPackage))
                    .clicked()
                {
                    let has_frames = state.project.mood_frames.iter().any(|l| !l.is_empty());
                    let target_id = if has_frames {
                        save_current_project(state, opts, locale)
                    } else {
                        state.last_saved_id.clone()
                    };
                    if let Some(id) = target_id {
                        export_skin_dialog(state, &opts.skins_root, &id, locale);
                    }
                }

                if let Some(saved) = state.last_saved_id.clone() {
                    if ui
                        .button(tr(locale, TextKey::EditorApplyToCurrent))
                        .on_hover_text(tr(locale, TextKey::TipApplyToCurrent))
                        .clicked()
                    {
                        (opts.on_event)(EditorEvent::ApplySkin(saved.clone()));
                    }
                    if ui
                        .button(tr(locale, TextKey::EditorAddAsCharacter))
                        .on_hover_text(tr(locale, TextKey::TipAddAsCharacter))
                        .clicked()
                    {
                        (opts.on_event)(EditorEvent::AddCharacterWithSkin(saved));
                    }
                }
            }

            ui.separator();
            let lang_btn = match locale {
                Locale::Ko => "KO / EN",
                Locale::En => "EN / KO",
            };
            if ui
                .button(lang_btn)
                .on_hover_text(tr(locale, TextKey::TipLanguageToggle))
                .clicked()
            {
                let next = match locale {
                    Locale::Ko => Locale::En,
                    Locale::En => Locale::Ko,
                };
                state.locale = next;
                (opts.on_event)(EditorEvent::LanguageChanged(next));
            }

            if let Some(ref status) = state.status_text {
                ui.colored_label(Color32::from_rgb(130, 220, 150), status);
            }
        });
        ui.add_space(2.0);
    });

    // Visual Skin Gallery view
    if state.view_mode == EditorViewMode::Gallery {
        draw_gallery_view(ctx, state, opts, locale);
        return;
    }

    // Left Panel: Step 1 - Pick Action & Add Images
    egui::SidePanel::left("slots_panel")
        .default_width(210.0)
        .resizable(false)
        .show(ctx, |ui| {
            ui.heading(tr(locale, TextKey::EditorStep1Title));
            ui.label(
                egui::RichText::new(tr(locale, TextKey::EditorRequiredHint))
                    .small()
                    .color(Color32::from_gray(165)),
            );
            ui.separator();

            for mood in Mood::ALL {
                let count = state.project.mood_frames[mood.index()].len();
                let is_required = mood == Mood::Typing;
                let check = if count > 0 { "✓ " } else { "   " };
                let label = format!("{check}{}  ({count})", mood_label(locale, mood));
                let selected = state.selected_slot == SelectedSlot::Mood(mood);
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(selected, label)
                        .on_hover_text(mood_tip(locale, mood))
                        .clicked()
                    {
                        state.selected_slot = SelectedSlot::Mood(mood);
                        state.selected_frame = 0;
                        state.canvas_zoom = 1.0;
                        state.canvas_pan = Vec2::ZERO;
                        state.bg_undo_pushed_for_burst = false;
                        state.mark_all_dirty();
                    }
                    if is_required {
                        ui.colored_label(
                            Color32::from_rgb(255, 190, 92),
                            egui::RichText::new(tr(locale, TextKey::EditorBadgeRequired)).small(),
                        );
                    } else {
                        ui.label(
                            egui::RichText::new(tr(locale, TextKey::EditorBadgeOptional))
                                .small()
                                .color(Color32::from_gray(135)),
                        );
                    }
                });
            }

            ui.separator();
            let tray_count = usize::from(state.project.tray_frame.is_some());
            let tray_check = if tray_count > 0 { "✓ " } else { "   " };
            let tray_label = format!(
                "{tray_check}{}  ({tray_count})",
                tr(locale, TextKey::EditorSlotTray)
            );
            if ui
                .selectable_label(state.selected_slot == SelectedSlot::Tray, tray_label)
                .on_hover_text(tr(locale, TextKey::TipSlotTray))
                .clicked()
            {
                state.selected_slot = SelectedSlot::Tray;
                state.selected_frame = 0;
                state.canvas_zoom = 1.0;
                state.canvas_pan = Vec2::ZERO;
                state.bg_undo_pushed_for_burst = false;
                state.mark_all_dirty();
            }

            ui.add_space(12.0);
            let add_btn = egui::Button::new(
                egui::RichText::new(tr(locale, TextKey::EditorAddImagesOrGif)).strong(),
            )
            .min_size(Vec2::new(ui.available_width(), 30.0));
            if ui
                .add(add_btn)
                .on_hover_text(tr(locale, TextKey::TipAddImagesOrGif))
                .clicked()
            {
                let picked = rfd::FileDialog::new()
                    .add_filter(
                        "Images / GIF",
                        &["png", "jpg", "jpeg", "webp", "bmp", "gif"],
                    )
                    .pick_files();
                if let Some(files) = picked {
                    state.import_paths(files);
                }
            }

            ui.add_space(6.0);
            let has_slot_frames = !state.current_frames().is_empty();
            if ui
                .add_enabled(
                    has_slot_frames,
                    egui::Button::new(tr(locale, TextKey::EditorClearAction))
                        .min_size(Vec2::new(ui.available_width(), 24.0)),
                )
                .on_hover_text(tr(locale, TextKey::TipClearAction))
                .clicked()
            {
                state.clear_current_slot();
            }
        });

    // Right Panel: Step 3 - Live Preview & Settings
    egui::SidePanel::right("preview_panel")
        .default_width(265.0)
        .resizable(false)
        .show(ctx, |ui| {
            ui.heading(tr(locale, TextKey::EditorStep3Title));
            ui.separator();
            if let Some(tex) = state.preview_tex.as_ref() {
                ui.vertical_centered(|ui| {
                    let frame = egui::Frame::NONE
                        .fill(Color32::from_gray(42))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(4.0);
                    frame.show(ui, |ui| {
                        let img_resp = ui.image((tex.id(), Vec2::new(196.0, 196.0)));
                        // Dashed standard-size guide box matching desktop visual target
                        let guide = Rect::from_center_size(
                            Pos2::new(img_resp.rect.center().x, img_resp.rect.bottom() - 72.0),
                            Vec2::new(132.0, 132.0),
                        );
                        draw_dashed_rect(
                            ui.painter(),
                            guide,
                            Stroke::new(
                                1.0_f32,
                                Color32::from_rgba_unmultiplied(120, 190, 255, 130),
                            ),
                        );
                    });
                    ui.label(
                        egui::RichText::new(tr(locale, TextKey::EditorSizeGuideLabel))
                            .small()
                            .color(Color32::from_gray(150)),
                    );
                });
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for mood in Mood::ALL {
                    if ui
                        .small_button(mood_label(locale, mood))
                        .on_hover_text(mood_tip(locale, mood))
                        .clicked()
                    {
                        let now = state.start_instant.elapsed().as_secs_f64();
                        state.preview_engine.set_mood(mood, true, now);
                    }
                }
            });
            ui.add(
                egui::TextEdit::singleline(&mut state.preview_text)
                    .hint_text(tr(locale, TextKey::EditorPreviewTypeHere)),
            )
            .on_hover_text(tr(locale, TextKey::TipPreviewTypeHere));

            ui.separator();
            ui.strong(tr(locale, TextKey::EditorDisplaySettings));

            if ui
                .add(
                    egui::Slider::new(&mut state.project.config.scale, 0.2..=3.0)
                        .text(tr(locale, TextKey::EditorOverallScale)),
                )
                .on_hover_text(tr(locale, TextKey::TipOverallScale))
                .changed()
            {
                state.preview_dirty = true;
            }
            if ui
                .checkbox(
                    &mut state.project.config.auto_fit,
                    tr(locale, TextKey::EditorAutoFitSize),
                )
                .on_hover_text(tr(locale, TextKey::TipAutoFitSize))
                .changed()
            {
                state.preview_dirty = true;
            }
            if ui
                .checkbox(
                    &mut state.project.config.pixel_art,
                    tr(locale, TextKey::EditorCrispPixelArt),
                )
                .on_hover_text(tr(locale, TextKey::TipCrispPixelArt))
                .changed()
            {
                state.mark_all_dirty();
            }
            if ui
                .add(
                    egui::Slider::new(&mut state.project.config.enter_hold_sec, 0.2..=4.0)
                        .text(tr(locale, TextKey::EditorEnterHoldTime)),
                )
                .on_hover_text(tr(locale, TextKey::TipEnterHoldTime))
                .changed()
            {
                state.preview_dirty = true;
            }

            if let SelectedSlot::Mood(m) = state.selected_slot {
                let idx = m.index();
                if ui
                    .add(
                        egui::Slider::new(&mut state.project.config.mood_scale[idx], 0.2..=2.5)
                            .text(tr(locale, TextKey::EditorPerActionSize)),
                    )
                    .on_hover_text(tr(locale, TextKey::TipPerActionSize))
                    .changed()
                {
                    state.preview_dirty = true;
                }
                let mut fps_val = state.project.config.fps[idx].unwrap_or(0.0);
                if ui
                    .add(
                        egui::Slider::new(&mut fps_val, 0.0..=60.0)
                            .text(tr(locale, TextKey::EditorPlaybackSpeed)),
                    )
                    .on_hover_text(tr(locale, TextKey::TipPlaybackSpeed))
                    .changed()
                {
                    state.project.config.fps[idx] =
                        if fps_val > 0.5 { Some(fps_val) } else { None };
                    state.preview_dirty = true;
                }
            }
        });

    // Bottom Panel: Real Thumbnail Filmstrip
    egui::TopBottomPanel::bottom("timeline_panel")
        .default_height(114.0)
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.strong(tr(locale, TextKey::EditorFrameList));
                if let SelectedSlot::Mood(m) = state.selected_slot {
                    let len = state.project.mood_frames[m.index()].len();
                    if len > 0 {
                        if ui
                            .small_button(tr(locale, TextKey::EditorMoveLeft))
                            .clicked()
                            && state.selected_frame > 0
                        {
                            state.push_undo();
                            state.project.mood_frames[m.index()]
                                .swap(state.selected_frame, state.selected_frame - 1);
                            state.selected_frame -= 1;
                            state.mark_all_dirty();
                        }
                        if ui
                            .small_button(tr(locale, TextKey::EditorMoveRight))
                            .clicked()
                            && state.selected_frame + 1 < len
                        {
                            state.push_undo();
                            state.project.mood_frames[m.index()]
                                .swap(state.selected_frame, state.selected_frame + 1);
                            state.selected_frame += 1;
                            state.mark_all_dirty();
                        }
                        if ui
                            .small_button(tr(locale, TextKey::EditorDuplicate))
                            .clicked()
                        {
                            state.push_undo();
                            if let Some(f) = state.project.mood_frames[m.index()]
                                .get(state.selected_frame)
                                .cloned()
                            {
                                state.project.mood_frames[m.index()]
                                    .insert(state.selected_frame + 1, f);
                                state.selected_frame += 1;
                                state.mark_all_dirty();
                            }
                        }
                        if ui
                            .small_button(tr(locale, TextKey::EditorFlipHorizontal))
                            .clicked()
                        {
                            state.push_undo();
                            if let Some(f) = state.selected_frame_mut() {
                                f.original = imageops::flip_horizontal(&f.original);
                                f.processed = imageops::flip_horizontal(&f.processed);
                                state.mark_all_dirty();
                            }
                        }
                        if ui
                            .small_button(tr(locale, TextKey::EditorDeleteFrame))
                            .clicked()
                        {
                            state.push_undo();
                            state.project.mood_frames[m.index()].remove(state.selected_frame);
                            let new_len = state.project.mood_frames[m.index()].len();
                            if state.selected_frame >= new_len {
                                state.selected_frame = new_len.saturating_sub(1);
                            }
                            state.mark_all_dirty();
                        }
                    }

                    // Copy from another action
                    egui::ComboBox::from_id_salt("copy_from_combo")
                        .selected_text(tr(locale, TextKey::EditorCopyFrom))
                        .show_ui(ui, |ui| {
                            for src_mood in Mood::ALL {
                                if src_mood == m {
                                    continue;
                                }
                                let src_len = state.project.mood_frames[src_mood.index()].len();
                                if src_len == 0 {
                                    continue;
                                }
                                let label = format!("{} ({src_len})", mood_label(locale, src_mood));
                                if ui.button(label).clicked() {
                                    state.push_undo();
                                    let cloned =
                                        state.project.mood_frames[src_mood.index()].clone();
                                    state.project.mood_frames[m.index()] = cloned;
                                    state.selected_frame = 0;
                                    state.mark_all_dirty();
                                }
                            }
                        });
                }
            });

            ui.add_space(4.0);
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let count = state.thumb_textures.len();
                    for i in 0..count {
                        let is_selected = state.selected_frame == i;
                        let border_color = if is_selected {
                            Color32::from_rgb(90, 165, 255)
                        } else {
                            Color32::from_gray(72)
                        };
                        let bg_color = if is_selected {
                            Color32::from_rgb(42, 62, 92)
                        } else {
                            Color32::from_gray(46)
                        };
                        let card = egui::Frame::NONE
                            .fill(bg_color)
                            .stroke(Stroke::new(
                                if is_selected { 2.0_f32 } else { 1.0_f32 },
                                border_color,
                            ))
                            .corner_radius(CornerRadius::same(5))
                            .inner_margin(3.0);
                        let resp = card
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.image((
                                        state.thumb_textures[i].id(),
                                        Vec2::new(THUMB_SIZE as f32, THUMB_SIZE as f32),
                                    ));
                                    ui.label(egui::RichText::new(format!("#{}", i + 1)).small());
                                });
                            })
                            .response
                            .interact(Sense::click());
                        if resp.clicked() {
                            state.selected_frame = i;
                            state.bg_undo_pushed_for_burst = false;
                            state.canvas_tex_dirty = true;
                        }
                    }
                });
            });
        });

    // Center Panel: Canvas + Tabbed Tool Area
    egui::CentralPanel::default().show(ctx, |ui| {
        if state.selected_frame_ref().is_none() {
            ui.centered_and_justified(|ui| {
                ui.label(
                    egui::RichText::new(tr(locale, TextKey::EditorNoFramesHint))
                        .size(15.0)
                        .color(Color32::from_gray(190)),
                );
            });
            return;
        }

        // Canvas header bar (frame info, Before/After, Reset Frame)
        let (frame_w, frame_h) = state
            .selected_frame_ref()
            .map(|f| (f.processed.width(), f.processed.height()))
            .unwrap_or((0, 0));
        ui.horizontal(|ui| {
            let slot_name = match state.selected_slot {
                SelectedSlot::Mood(m) => mood_label(locale, m),
                SelectedSlot::Tray => tr(locale, TextKey::EditorSlotTray),
            };
            ui.strong(format!(
                "{slot_name} · #{} ({frame_w}×{frame_h})",
                state.selected_frame + 1
            ));
            ui.separator();
            if ui
                .checkbox(
                    &mut state.show_original,
                    tr(locale, TextKey::EditorCompareBeforeAfter),
                )
                .on_hover_text(tr(locale, TextKey::TipCompareBeforeAfter))
                .changed()
            {
                state.canvas_tex_dirty = true;
            }
            if ui
                .small_button(tr(locale, TextKey::EditorResetFrame))
                .on_hover_text(tr(locale, TextKey::TipResetFrame))
                .clicked()
            {
                state.reset_current_frame();
            }
            ui.separator();
            ui.label(egui::RichText::new(format!("{:.0}%", state.canvas_zoom * 100.0)).small())
                .on_hover_text(tr(locale, TextKey::TipZoomPan));
            if ui
                .small_button(tr(locale, TextKey::EditorZoomReset))
                .on_hover_text(tr(locale, TextKey::TipZoomPan))
                .clicked()
            {
                state.canvas_zoom = 1.0;
                state.canvas_pan = Vec2::ZERO;
            }
        });

        // Active tool guidance banner
        let active_hint = match state.canvas_tool {
            CanvasTool::PickColor => Some(tr(locale, TextKey::EditorCanvasHintPick)),
            CanvasTool::MagicWand => Some(tr(locale, TextKey::EditorCanvasHintWand)),
            CanvasTool::Erase => Some(tr(locale, TextKey::EditorCanvasHintErase)),
            CanvasTool::Restore => Some(tr(locale, TextKey::EditorCanvasHintRestore)),
            CanvasTool::None => None,
        };
        if let Some(hint) = active_hint {
            egui::Frame::NONE
                .fill(Color32::from_rgb(38, 66, 98))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(egui::Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    ui.colored_label(Color32::from_rgb(210, 232, 255), hint);
                });
        }

        // Checkerboard Canvas
        let tools_h = 185.0;
        let avail_h = (ui.available_height() - tools_h).max(180.0);
        let avail_w = ui.available_width();
        let (canvas_rect, response) =
            ui.allocate_exact_size(Vec2::new(avail_w, avail_h), Sense::click_and_drag());
        draw_checkerboard(ui.painter(), canvas_rect);

        if response.drag_stopped() {
            state.brush_stroke_active = false;
        }

        // Mouse wheel zoom + pan (middle/right drag or Space + left drag)
        if response.hovered() {
            let scroll = ctx.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.1 {
                let factor = (1.0 + scroll * 0.0025).clamp(0.75, 1.35);
                state.canvas_zoom = (state.canvas_zoom * factor).clamp(0.5, 6.0);
            }
        }
        let space_down = ctx.input(|i| i.key_down(EguiKey::Space));
        let is_panning = response.dragged_by(egui::PointerButton::Middle)
            || response.dragged_by(egui::PointerButton::Secondary)
            || (space_down && response.dragged_by(egui::PointerButton::Primary));
        if is_panning {
            state.canvas_pan += response.drag_delta();
        }

        if let (Some(tex), Some(frame)) = (state.canvas_tex.as_ref(), state.selected_frame_ref()) {
            let iw = frame.processed.width() as f32;
            let ih = frame.processed.height() as f32;
            let base_fit =
                (canvas_rect.width() / iw.max(1.0)).min(canvas_rect.height() / ih.max(1.0)) * 0.92;
            let fit = base_fit * state.canvas_zoom;
            let draw_size = Vec2::new(iw * fit, ih * fit);
            let img_rect =
                Rect::from_center_size(canvas_rect.center() + state.canvas_pan, draw_size);
            let clipped = ui.painter().with_clip_rect(canvas_rect);
            clipped.image(
                tex.id(),
                img_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );

            // Live brush radius cursor preview
            if !space_down && matches!(state.canvas_tool, CanvasTool::Erase | CanvasTool::Restore) {
                if let Some(hover) = response.hover_pos() {
                    if canvas_rect.contains(hover) {
                        let screen_r = (state.brush_size as f32 * fit).max(3.0);
                        let color = if state.canvas_tool == CanvasTool::Erase {
                            Color32::from_rgba_unmultiplied(255, 110, 110, 210)
                        } else {
                            Color32::from_rgba_unmultiplied(110, 230, 140, 210)
                        };
                        clipped.circle_stroke(hover, screen_r, Stroke::new(1.5_f32, color));
                    }
                }
            }

            // Canvas tool interactions (skip when panning)
            if !is_panning && !space_down {
                if let Some(pointer) = response.interact_pointer_pos() {
                    if canvas_rect.contains(pointer) && img_rect.contains(pointer) {
                        let u =
                            ((pointer.x - img_rect.left()) / img_rect.width()).clamp(0.0, 0.999);
                        let v =
                            ((pointer.y - img_rect.top()) / img_rect.height()).clamp(0.0, 0.999);
                        let px = (u * iw) as i32;
                        let py = (v * ih) as i32;

                        match state.canvas_tool {
                            CanvasTool::PickColor if response.clicked() => {
                                let rgb = frame.original.get_pixel(px as u32, py as u32).0;
                                state.bg_params.target_color = Some([rgb[0], rgb[1], rgb[2]]);
                                state.bg_params.seed_points = vec![(px as u32, py as u32)];
                                state.canvas_tool = CanvasTool::None;
                                state.schedule_live_bg_preview();
                            }
                            CanvasTool::MagicWand if response.clicked() => {
                                state.push_undo();
                                let tol = state.bg_params.tolerance;
                                if let Some(f) = state.selected_frame_mut() {
                                    flood_erase_at(&mut f.processed, px as u32, py as u32, tol);
                                    state.mark_all_dirty();
                                }
                            }
                            CanvasTool::Erase | CanvasTool::Restore
                                if response.dragged() || response.clicked() =>
                            {
                                if !state.brush_stroke_active {
                                    state.push_undo();
                                    state.brush_stroke_active = true;
                                }
                                let erase = state.canvas_tool == CanvasTool::Erase;
                                let r = state.brush_size;
                                if let Some(f) = state.selected_frame_mut() {
                                    apply_brush(&mut f.processed, &f.original, px, py, r, erase);
                                    state.mark_all_dirty();
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        ui.separator();

        // 3 Clean Tool Tabs
        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut state.active_tab,
                EditorToolTab::BgRemove,
                tr(locale, TextKey::EditorTabBg),
            );
            ui.selectable_value(
                &mut state.active_tab,
                EditorToolTab::TouchUp,
                tr(locale, TextKey::EditorTabTouchup),
            );
            ui.selectable_value(
                &mut state.active_tab,
                EditorToolTab::Spritify,
                tr(locale, TextKey::EditorTabSprite),
            );
        });
        ui.separator();

        egui::ScrollArea::vertical().show(ui, |ui| match state.active_tab {
            EditorToolTab::BgRemove => draw_bg_remove_tab(ui, state, locale),
            EditorToolTab::TouchUp => draw_touchup_tab(ui, state, locale),
            EditorToolTab::Spritify => draw_spritify_tab(ui, state, locale),
        });
    });
}

fn draw_bg_remove_tab(ui: &mut egui::Ui, state: &mut EditorState, locale: Locale) {
    let mut changed = false;

    ui.horizontal_wrapped(|ui| {
        ui.label(tr(locale, TextKey::EditorBgMode));
        changed |= ui
            .selectable_value(
                &mut state.bg_params.mode,
                BgRemoveMode::OuterFloodFill,
                tr(locale, TextKey::EditorBgModeOuter),
            )
            .on_hover_text(tr(locale, TextKey::TipBgModeOuter))
            .changed();
        changed |= ui
            .selectable_value(
                &mut state.bg_params.mode,
                BgRemoveMode::AllMatchingColor,
                tr(locale, TextKey::EditorBgModeAll),
            )
            .on_hover_text(tr(locale, TextKey::TipBgModeAll))
            .changed();
        let ai_resp = ui
            .add_enabled(
                state.local_ai_available,
                egui::SelectableLabel::new(
                    state.bg_params.mode == BgRemoveMode::LocalAi,
                    tr(locale, TextKey::EditorBgModeAi),
                ),
            )
            .on_hover_text(tr(locale, TextKey::TipBgModeAi));
        if state.local_ai_available && ai_resp.clicked() {
            state.bg_params.mode = BgRemoveMode::LocalAi;
            changed = true;
        }
    });

    ui.horizontal_wrapped(|ui| {
        let rgb = state.active_bg_color();
        ui.label(tr(locale, TextKey::EditorBgColorLabel));
        let (swatch, _) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
        ui.painter().rect_filled(
            swatch,
            CornerRadius::same(3),
            Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
        );
        ui.painter().rect_stroke(
            swatch,
            CornerRadius::same(3),
            Stroke::new(1.0_f32, Color32::from_gray(180)),
            egui::StrokeKind::Inside,
        );

        if ui
            .selectable_label(
                state.canvas_tool == CanvasTool::PickColor,
                tr(locale, TextKey::EditorPickColor),
            )
            .on_hover_text(tr(locale, TextKey::TipPickColor))
            .clicked()
        {
            state.canvas_tool = if state.canvas_tool == CanvasTool::PickColor {
                CanvasTool::None
            } else {
                CanvasTool::PickColor
            };
        }
        if ui
            .button(tr(locale, TextKey::EditorAutoCornerColor))
            .on_hover_text(tr(locale, TextKey::TipAutoCornerColor))
            .clicked()
        {
            if let Some(f) = state.selected_frame_ref() {
                state.bg_params.target_color = Some(sample_corner_color(&f.original));
                state.bg_params.seed_points.clear();
                changed = true;
            }
        }
    });

    ui.horizontal_wrapped(|ui| {
        changed |= ui
            .add(
                egui::Slider::new(&mut state.bg_params.close_gap, 0..=24)
                    .text(tr(locale, TextKey::EditorCloseGap)),
            )
            .on_hover_text(tr(locale, TextKey::TipCloseGap))
            .changed();
        changed |= ui
            .add(
                egui::Slider::new(&mut state.bg_params.tolerance, 0.0..=100.0)
                    .text(tr(locale, TextKey::EditorColorRange)),
            )
            .on_hover_text(tr(locale, TextKey::TipColorRange))
            .changed();
    });

    egui::CollapsingHeader::new(tr(locale, TextKey::EditorBgAdvanced))
        .default_open(false)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                changed |= ui
                    .add(
                        egui::Slider::new(&mut state.bg_params.feather, 0.0..=10.0)
                            .text(tr(locale, TextKey::EditorSoftenEdges)),
                    )
                    .on_hover_text(tr(locale, TextKey::TipSoftenEdges))
                    .changed();
                changed |= ui
                    .checkbox(
                        &mut state.bg_params.decontaminate,
                        tr(locale, TextKey::EditorCleanEdgeHalo),
                    )
                    .on_hover_text(tr(locale, TextKey::TipCleanEdgeHalo))
                    .changed();
                changed |= ui
                    .add(
                        egui::Slider::new(&mut state.bg_params.despeckle, 0..=50)
                            .text(tr(locale, TextKey::EditorCleanTinySpecks)),
                    )
                    .on_hover_text(tr(locale, TextKey::TipCleanTinySpecks))
                    .changed();
            });
        });

    if changed {
        state.schedule_live_bg_preview();
    }

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                !state.processing,
                egui::Button::new(tr(locale, TextKey::EditorApplyCurrentFrame)),
            )
            .on_hover_text(tr(locale, TextKey::TipApplyCurrentFrame))
            .clicked()
        {
            state.spawn_bg_remove(ApplyScope::CurrentFrame, false);
        }
        if ui
            .add_enabled(
                !state.processing,
                egui::Button::new(tr(locale, TextKey::EditorApplyAllFrames)),
            )
            .on_hover_text(tr(locale, TextKey::TipApplyAllFrames))
            .clicked()
        {
            state.spawn_bg_remove(ApplyScope::CurrentAction, false);
        }
        if ui
            .add_enabled(
                !state.processing,
                egui::Button::new(tr(locale, TextKey::EditorApplyEntireSkin)),
            )
            .on_hover_text(tr(locale, TextKey::TipApplyEntireSkin))
            .clicked()
        {
            state.spawn_bg_remove(ApplyScope::EntireSkin, false);
        }
    });
}

fn draw_touchup_tab(ui: &mut egui::Ui, state: &mut EditorState, locale: Locale) {
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(
            &mut state.canvas_tool,
            CanvasTool::None,
            tr(locale, TextKey::EditorToolNone),
        );
        ui.selectable_value(
            &mut state.canvas_tool,
            CanvasTool::MagicWand,
            tr(locale, TextKey::EditorToolMagicWand),
        )
        .on_hover_text(tr(locale, TextKey::TipToolMagicWand));
        ui.selectable_value(
            &mut state.canvas_tool,
            CanvasTool::Erase,
            tr(locale, TextKey::EditorToolErase),
        )
        .on_hover_text(tr(locale, TextKey::TipBrushErase));
        ui.selectable_value(
            &mut state.canvas_tool,
            CanvasTool::Restore,
            tr(locale, TextKey::EditorToolRestore),
        )
        .on_hover_text(tr(locale, TextKey::TipBrushRestore));
    });

    ui.horizontal_wrapped(|ui| {
        if matches!(state.canvas_tool, CanvasTool::Erase | CanvasTool::Restore) {
            ui.add(
                egui::Slider::new(&mut state.brush_size, 2..=60)
                    .text(tr(locale, TextKey::EditorBrushSize)),
            );
        }
        if state.canvas_tool == CanvasTool::MagicWand {
            ui.add(
                egui::Slider::new(&mut state.bg_params.tolerance, 0.0..=100.0)
                    .text(tr(locale, TextKey::EditorColorRange)),
            )
            .on_hover_text(tr(locale, TextKey::TipColorRange));
        }
        if ui
            .button(tr(locale, TextKey::EditorResetFrame))
            .on_hover_text(tr(locale, TextKey::TipResetFrame))
            .clicked()
        {
            state.reset_current_frame();
        }
    });
}

fn draw_spritify_tab(ui: &mut egui::Ui, state: &mut EditorState, locale: Locale) {
    ui.horizontal_wrapped(|ui| {
        ui.add(
            egui::DragValue::new(&mut state.grid_rows)
                .range(1..=32)
                .prefix(format!("{}: ", tr(locale, TextKey::EditorGridRows))),
        );
        ui.add(
            egui::DragValue::new(&mut state.grid_cols)
                .range(1..=32)
                .prefix(format!("{}: ", tr(locale, TextKey::EditorGridCols))),
        );
        ui.add(
            egui::DragValue::new(&mut state.grid_margin)
                .range(0..=128)
                .prefix(format!("{}: ", tr(locale, TextKey::EditorGridMargin))),
        );
        ui.add(
            egui::DragValue::new(&mut state.grid_spacing)
                .range(0..=128)
                .prefix(format!("{}: ", tr(locale, TextKey::EditorGridSpacing))),
        );
        if ui
            .button(tr(locale, TextKey::EditorSplitByGrid))
            .on_hover_text(tr(locale, TextKey::TipSplitByGrid))
            .clicked()
        {
            if let Some(f) = state.selected_frame_ref().map(|x| x.processed.clone()) {
                let sliced = slice_grid(
                    &f,
                    state.grid_rows,
                    state.grid_cols,
                    state.grid_margin,
                    state.grid_spacing,
                );
                if !sliced.is_empty() {
                    state.push_undo();
                    if let Some(list) = state.current_frames_mut() {
                        *list = sliced.into_iter().map(EditableFrame::from_image).collect();
                        state.selected_frame = 0;
                        state.mark_all_dirty();
                    }
                }
            }
        }
    });

    ui.horizontal_wrapped(|ui| {
        ui.add(
            egui::DragValue::new(&mut state.auto_min_area)
                .range(4..=10000)
                .prefix(format!("{}: ", tr(locale, TextKey::EditorAutoSplitMinArea))),
        );
        if ui
            .button(tr(locale, TextKey::EditorAutoSplit))
            .on_hover_text(tr(locale, TextKey::TipAutoSplit))
            .clicked()
        {
            if let Some(f) = state.selected_frame_ref().map(|x| x.processed.clone()) {
                let sliced = slice_auto_components(&f, state.auto_min_area);
                if !sliced.is_empty() {
                    state.push_undo();
                    if let Some(list) = state.current_frames_mut() {
                        *list = sliced.into_iter().map(EditableFrame::from_image).collect();
                        state.selected_frame = 0;
                        state.mark_all_dirty();
                    }
                }
            }
        }
        if ui
            .button(tr(locale, TextKey::EditorAutoTrimAlign))
            .on_hover_text(tr(locale, TextKey::TipAutoTrimAlign))
            .clicked()
        {
            let pixel_art = state.project.config.pixel_art;
            let max_dim = state.max_output_dim;
            if !state.current_frames().is_empty() {
                state.push_undo();
                if let Some(list) = state.current_frames_mut() {
                    let raw: Vec<RgbaImage> = list.iter().map(|f| f.processed.clone()).collect();
                    let aligned = auto_trim_and_align(&raw, max_dim, pixel_art);
                    *list = aligned.into_iter().map(EditableFrame::from_image).collect();
                    state.mark_all_dirty();
                }
            }
        }
        if ui
            .button(tr(locale, TextKey::EditorTrimEntireSkin))
            .on_hover_text(tr(locale, TextKey::TipTrimEntireSkin))
            .clicked()
        {
            let pixel_art = state.project.config.pixel_art;
            let max_dim = state.max_output_dim;
            let has_any = state.project.mood_frames.iter().any(|l| !l.is_empty());
            if has_any {
                state.push_undo();
                for m in Mood::ALL {
                    let list = &mut state.project.mood_frames[m.index()];
                    if !list.is_empty() {
                        let raw: Vec<RgbaImage> =
                            list.iter().map(|f| f.processed.clone()).collect();
                        let aligned = auto_trim_and_align(&raw, max_dim, pixel_art);
                        *list = aligned.into_iter().map(EditableFrame::from_image).collect();
                    }
                }
                state.mark_all_dirty();
            }
        }

        egui::ComboBox::from_id_salt("max_dim_combo")
            .selected_text(match state.max_output_dim {
                Some(v) => format!("{v}px"),
                None => tr(locale, TextKey::EditorMaxOutputKeep).to_string(),
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut state.max_output_dim, Some(128), "128px");
                ui.selectable_value(&mut state.max_output_dim, Some(256), "256px");
                ui.selectable_value(&mut state.max_output_dim, Some(512), "512px");
                ui.selectable_value(
                    &mut state.max_output_dim,
                    None,
                    tr(locale, TextKey::EditorMaxOutputKeep),
                );
            })
            .response
            .on_hover_text(tr(locale, TextKey::TipMaxOutputSize));
    });
}

fn save_current_project(
    state: &mut EditorState,
    opts: &EditorLaunchOptions,
    locale: Locale,
) -> Option<String> {
    if state.auto_normalize_on_save {
        let pixel_art = state.project.config.pixel_art;
        let max_dim = state.max_output_dim;
        for m in Mood::ALL {
            let list = &mut state.project.mood_frames[m.index()];
            if !list.is_empty() {
                let raw: Vec<RgbaImage> = list.iter().map(|f| f.processed.clone()).collect();
                let aligned = auto_trim_and_align(&raw, max_dim, pixel_art);
                *list = aligned.into_iter().map(EditableFrame::from_image).collect();
            }
        }
        state.mark_all_dirty();
    }
    match state.project.save_atomic(&opts.skins_root) {
        Ok(saved_id) => {
            state.last_saved_id = Some(saved_id.clone());
            state.status_text = Some(tr(locale, TextKey::EditorSavedStatus).to_string());
            state.refresh_gallery(&opts.skins_root);
            Some(saved_id)
        }
        Err(e) => {
            state.status_text = Some(e.to_string());
            None
        }
    }
}

fn export_skin_dialog(state: &mut EditorState, skins_root: &Path, skin_id: &str, locale: Locale) {
    let default_name = format!("{skin_id}.dmskin");
    if let Some(dest) = rfd::FileDialog::new()
        .set_file_name(&default_name)
        .add_filter("Desk Mate Skin", &["dmskin"])
        .add_filter("ZIP Archive", &["zip"])
        .save_file()
    {
        match export_skin_archive(skins_root, skin_id, &dest) {
            Ok(()) => {
                state.status_text =
                    Some(fmt_export_package_success(locale, &dest.to_string_lossy()));
            }
            Err(err) => {
                state.status_text = Some(err.to_string());
            }
        }
    }
}

fn resolve_editor_import_policy(
    skins_root: &Path,
    locale: Locale,
    candidate_id: Option<&str>,
) -> Option<ImportConflictPolicy> {
    let Some(id) = candidate_id else {
        return Some(ImportConflictPolicy::KeepBoth);
    };
    if !skins_root.join(id).exists() {
        return Some(ImportConflictPolicy::KeepBoth);
    }
    let res = rfd::MessageDialog::new()
        .set_title(tr(locale, TextKey::ImportConflictTitle))
        .set_description(fmt_import_conflict_body(locale, id))
        .set_buttons(rfd::MessageButtons::YesNoCancel)
        .show();
    match res {
        rfd::MessageDialogResult::Yes => Some(ImportConflictPolicy::Overwrite),
        rfd::MessageDialogResult::No => Some(ImportConflictPolicy::KeepBoth),
        _ => None,
    }
}

fn import_path_in_gallery(state: &mut EditorState, opts: &EditorLaunchOptions, path: &Path) {
    let locale = state.locale;
    let res = if is_skin_archive_path(path) {
        let Some(policy) = resolve_editor_import_policy(
            &opts.skins_root,
            locale,
            inspect_import_target_id(path).as_deref(),
        ) else {
            return;
        };
        import_skin_zip_with_policy(&opts.skins_root, path, policy)
    } else if path.is_dir() {
        let Some(policy) = resolve_editor_import_policy(
            &opts.skins_root,
            locale,
            inspect_import_target_id(path).as_deref(),
        ) else {
            return;
        };
        import_skin_folder(&opts.skins_root, path, policy)
    } else if is_supported_image_path(path) {
        let Some(policy) = resolve_editor_import_policy(
            &opts.skins_root,
            locale,
            inspect_import_target_id(path).as_deref(),
        ) else {
            return;
        };
        import_skin_images(&opts.skins_root, &[path.to_path_buf()], policy)
    } else {
        state.status_text = Some(tr(locale, TextKey::DropUnsupportedTitle).to_string());
        return;
    };

    match res {
        Ok(imported) => {
            state.refresh_gallery(&opts.skins_root);
            state.status_text = Some(fmt_gallery_applied_status(locale, &imported.display_name));
            (opts.on_event)(EditorEvent::ApplySkin(imported.id));
        }
        Err(err) => {
            state.status_text = Some(err.to_string());
        }
    }
}

fn draw_gallery_thumb(ui: &mut egui::Ui, tex: Option<&TextureHandle>) {
    let size = Vec2::splat(GALLERY_THUMB_SIZE as f32);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    draw_checkerboard(ui.painter(), rect);
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0_f32, Color32::from_gray(85)),
        egui::StrokeKind::Inside,
    );
    if let Some(t) = tex {
        ui.painter().image(
            t.id(),
            rect.shrink(3.0),
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

fn draw_gallery_view(
    ctx: &Context,
    state: &mut EditorState,
    opts: &EditorLaunchOptions,
    locale: Locale,
) {
    egui::TopBottomPanel::bottom("gallery_footer").show(ctx, |ui| {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(format!("Desk Mate v{APP_VERSION} · by {APP_DEVELOPER}"))
                    .small()
                    .color(Color32::from_gray(165)),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button(tr(locale, TextKey::FooterCopyEmail))
                    .clicked()
                {
                    ctx.copy_text(APP_EMAIL.to_string());
                    state.status_text =
                        Some(tr(locale, TextKey::FooterEmailCopiedStatus).to_string());
                }
                ui.hyperlink_to(egui::RichText::new(APP_EMAIL).small(), APP_MAILTO_URL);
                ui.label(
                    egui::RichText::new("·")
                        .small()
                        .color(Color32::from_gray(130)),
                );
                ui.hyperlink_to(
                    egui::RichText::new(tr(locale, TextKey::FooterCheckUpdates)).small(),
                    APP_RELEASES_URL,
                );
                ui.label(
                    egui::RichText::new("·")
                        .small()
                        .color(Color32::from_gray(130)),
                );
                ui.hyperlink_to(egui::RichText::new("GitHub").small(), APP_GITHUB_URL);
            });
        });
        ui.add_space(4.0);
    });

    egui::CentralPanel::default().show(ctx, |ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.heading(
                        egui::RichText::new(tr(locale, TextKey::GalleryTitle))
                            .size(24.0)
                            .strong(),
                    );
                    ui.label(
                        egui::RichText::new(tr(locale, TextKey::GallerySubtitle))
                            .color(Color32::from_gray(180)),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let new_btn = egui::Button::new(
                        egui::RichText::new(tr(locale, TextKey::GalleryCreateNewBtn))
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgb(56, 130, 214))
                    .min_size(Vec2::new(120.0, 32.0));
                    if ui.add(new_btn).clicked() {
                        state.project = EditorProject::default();
                        state.selected_slot = SelectedSlot::Mood(Mood::Typing);
                        state.selected_frame = 0;
                        state.view_mode = EditorViewMode::Editor;
                        state.mark_all_dirty();
                    }
                    if ui
                        .add(
                            egui::Button::new(tr(locale, TextKey::GalleryImportFolderBtn))
                                .min_size(Vec2::new(110.0, 32.0)),
                        )
                        .clicked()
                    {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            import_path_in_gallery(state, opts, &folder);
                        }
                    }
                    if ui
                        .add(
                            egui::Button::new(tr(locale, TextKey::GalleryImportFileBtn))
                                .min_size(Vec2::new(150.0, 32.0)),
                        )
                        .clicked()
                    {
                        if let Some(file) = rfd::FileDialog::new()
                            .add_filter("Desk Mate Skin / ZIP", &["dmskin", "zip"])
                            .pick_file()
                        {
                            import_path_in_gallery(state, opts, &file);
                        }
                    }
                });
            });

            ui.add_space(12.0);
            // Drop zone banner
            let (drop_rect, _) = ui.allocate_exact_size(
                Vec2::new(ui.available_width().max(200.0), 42.0),
                Sense::hover(),
            );
            ui.painter()
                .rect_filled(drop_rect, CornerRadius::same(8), Color32::from_gray(34));
            draw_dashed_rect(
                ui.painter(),
                drop_rect.shrink(1.0),
                Stroke::new(1.5_f32, Color32::from_rgb(90, 145, 210)),
            );
            ui.painter().text(
                drop_rect.center(),
                egui::Align2::CENTER_CENTER,
                tr(locale, TextKey::GalleryDropHint),
                egui::FontId::proportional(13.5),
                Color32::from_gray(205),
            );

            ui.add_space(18.0);
            ui.heading(tr(locale, TextKey::GalleryInstalledSection));
            ui.add_space(8.0);

            let card_frame = egui::Frame::NONE
                .fill(Color32::from_gray(38))
                .stroke(Stroke::new(1.0_f32, Color32::from_gray(75)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(12.0);

            const CARD_W: f32 = 286.0;
            const CARD_GAP: f32 = 12.0;
            let cols = ((ui.available_width() + CARD_GAP) / (CARD_W + CARD_GAP))
                .floor()
                .max(1.0) as usize;

            enum GalleryCard {
                BuiltIn,
                Custom { id: String, display: String },
            }

            let skins = state.discovered_skins.clone();
            let mut cards = Vec::with_capacity(1 + skins.len());
            cards.push(GalleryCard::BuiltIn);
            for (id, display) in &skins {
                cards.push(GalleryCard::Custom {
                    id: id.clone(),
                    display: display.clone(),
                });
            }

            for row in cards.chunks(cols) {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(CARD_GAP, CARD_GAP);
                    for card in row {
                        card_frame.show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(CARD_W - 24.0);
                                ui.set_min_height(114.0);
                                match card {
                                    GalleryCard::BuiltIn => {
                                        ui.horizontal(|ui| {
                                            draw_gallery_thumb(ui, state.gallery_thumbs.get(""));
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    egui::RichText::new(tr(
                                                        locale,
                                                        TextKey::DefaultSkinName,
                                                    ))
                                                    .strong()
                                                    .size(15.0),
                                                );
                                                ui.label(
                                                    egui::RichText::new(tr(
                                                        locale,
                                                        TextKey::GalleryBuiltInBadge,
                                                    ))
                                                    .small()
                                                    .color(Color32::from_rgb(130, 190, 255)),
                                                );
                                            });
                                        });
                                        ui.add_space(8.0);
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            let apply_btn = egui::Button::new(
                                                egui::RichText::new(tr(
                                                    locale,
                                                    TextKey::GalleryApplyBtn,
                                                ))
                                                .color(Color32::WHITE)
                                                .strong(),
                                            )
                                            .fill(Color32::from_rgb(56, 130, 214));
                                            if ui.add(apply_btn).clicked() {
                                                (opts.on_event)(EditorEvent::ApplySkin(
                                                    String::new(),
                                                ));
                                                state.status_text =
                                                    Some(fmt_gallery_applied_status(
                                                        locale,
                                                        tr(locale, TextKey::DefaultSkinName),
                                                    ));
                                            }
                                            if ui
                                                .button(tr(locale, TextKey::GalleryAddCharBtn))
                                                .clicked()
                                            {
                                                (opts.on_event)(EditorEvent::AddCharacterWithSkin(
                                                    String::new(),
                                                ));
                                                state.status_text = Some(fmt_gallery_added_status(
                                                    locale,
                                                    tr(locale, TextKey::DefaultSkinName),
                                                ));
                                            }
                                            if ui
                                                .button(tr(locale, TextKey::GalleryEditBtn))
                                                .clicked()
                                            {
                                                state.project = EditorProject::load_from_skin(
                                                    &opts.skins_root,
                                                    None,
                                                );
                                                state.selected_frame = 0;
                                                state.view_mode = EditorViewMode::Editor;
                                                state.mark_all_dirty();
                                            }
                                        });
                                    }
                                    GalleryCard::Custom { id, display } => {
                                        ui.horizontal(|ui| {
                                            draw_gallery_thumb(ui, state.gallery_thumbs.get(id));
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    egui::RichText::new(display)
                                                        .strong()
                                                        .size(15.0),
                                                );
                                                if !display.eq_ignore_ascii_case(id) {
                                                    ui.label(
                                                        egui::RichText::new(id)
                                                            .small()
                                                            .color(Color32::from_gray(150)),
                                                    );
                                                }
                                            });
                                        });
                                        ui.add_space(8.0);
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            let apply_btn = egui::Button::new(
                                                egui::RichText::new(tr(
                                                    locale,
                                                    TextKey::GalleryApplyBtn,
                                                ))
                                                .color(Color32::WHITE)
                                                .strong(),
                                            )
                                            .fill(Color32::from_rgb(56, 130, 214));
                                            if ui.add(apply_btn).clicked() {
                                                (opts.on_event)(EditorEvent::ApplySkin(id.clone()));
                                                state.status_text = Some(
                                                    fmt_gallery_applied_status(locale, display),
                                                );
                                            }
                                            if ui
                                                .button(tr(locale, TextKey::GalleryAddCharBtn))
                                                .clicked()
                                            {
                                                (opts.on_event)(EditorEvent::AddCharacterWithSkin(
                                                    id.clone(),
                                                ));
                                                state.status_text =
                                                    Some(fmt_gallery_added_status(locale, display));
                                            }
                                            if ui
                                                .button(tr(locale, TextKey::GalleryEditBtn))
                                                .clicked()
                                            {
                                                state.project = EditorProject::load_from_skin(
                                                    &opts.skins_root,
                                                    Some(id),
                                                );
                                                state.selected_frame = 0;
                                                state.view_mode = EditorViewMode::Editor;
                                                state.mark_all_dirty();
                                            }
                                            if ui
                                                .button(tr(locale, TextKey::GalleryExportBtn))
                                                .clicked()
                                            {
                                                export_skin_dialog(
                                                    state,
                                                    &opts.skins_root,
                                                    id,
                                                    locale,
                                                );
                                            }
                                            let armed = state.pending_delete_id.as_deref()
                                                == Some(id.as_str());
                                            let del_label = if armed {
                                                egui::RichText::new(tr(
                                                    locale,
                                                    TextKey::GalleryConfirmDeleteBtn,
                                                ))
                                                .color(Color32::from_rgb(255, 110, 110))
                                                .strong()
                                            } else {
                                                egui::RichText::new(tr(
                                                    locale,
                                                    TextKey::GalleryDeleteBtn,
                                                ))
                                            };
                                            if ui.button(del_label).clicked() {
                                                if armed {
                                                    match delete_skin(&opts.skins_root, id) {
                                                        Ok(()) => {
                                                            let deleted_id = id.clone();
                                                            let deleted_name = display.clone();
                                                            state.refresh_gallery(&opts.skins_root);
                                                            state.status_text =
                                                                Some(fmt_gallery_deleted_status(
                                                                    locale,
                                                                    &deleted_name,
                                                                ));
                                                            (opts.on_event)(
                                                                EditorEvent::SkinDeleted(
                                                                    deleted_id,
                                                                ),
                                                            );
                                                        }
                                                        Err(err) => {
                                                            state.status_text =
                                                                Some(err.to_string());
                                                        }
                                                    }
                                                } else {
                                                    state.pending_delete_id = Some(id.clone());
                                                }
                                            }
                                        });
                                    }
                                }
                            });
                        });
                    }
                });
                ui.add_space(CARD_GAP);
            }

            // Bundled sample skins not yet installed
            let missing_samples: Vec<_> = bundled_sample_skins()
                .iter()
                .filter(|s| !skins.iter().any(|(id, _)| id.eq_ignore_ascii_case(s.id)))
                .collect();
            if !missing_samples.is_empty() {
                ui.add_space(10.0);
                ui.heading(tr(locale, TextKey::GallerySamplesSection));
                ui.add_space(8.0);
                for row in missing_samples.chunks(cols) {
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(CARD_GAP, CARD_GAP);
                        for sample in row {
                            card_frame.show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(CARD_W - 24.0);
                                    ui.set_min_height(122.0);
                                    ui.horizontal(|ui| {
                                        let key = format!("sample:{}", sample.id);
                                        draw_gallery_thumb(ui, state.gallery_thumbs.get(&key));
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(sample.display_name)
                                                    .strong()
                                                    .size(15.0),
                                            );
                                            ui.label(
                                                egui::RichText::new(tr(
                                                    locale,
                                                    TextKey::GallerySampleBadge,
                                                ))
                                                .small()
                                                .color(Color32::from_rgb(130, 220, 150)),
                                            );
                                            let desc = match locale {
                                                Locale::Ko => sample.description_ko,
                                                Locale::En => sample.description_en,
                                            };
                                            ui.label(
                                                egui::RichText::new(desc)
                                                    .small()
                                                    .color(Color32::from_gray(180)),
                                            );
                                        });
                                    });
                                    ui.add_space(8.0);
                                    if ui
                                        .add(
                                            egui::Button::new(tr(
                                                locale,
                                                TextKey::GalleryInstallAndApplyBtn,
                                            ))
                                            .min_size(Vec2::new(ui.available_width(), 28.0)),
                                        )
                                        .clicked()
                                    {
                                        match install_bundled_sample(
                                            &opts.skins_root,
                                            sample.id,
                                            ImportConflictPolicy::Overwrite,
                                        ) {
                                            Ok(imported) => {
                                                state.refresh_gallery(&opts.skins_root);
                                                state.status_text =
                                                    Some(fmt_gallery_applied_status(
                                                        locale,
                                                        &imported.display_name,
                                                    ));
                                                (opts.on_event)(EditorEvent::ApplySkin(
                                                    imported.id,
                                                ));
                                            }
                                            Err(err) => {
                                                state.status_text = Some(err.to_string());
                                            }
                                        }
                                    }
                                });
                            });
                        }
                    });
                    ui.add_space(CARD_GAP);
                }
            }
            ui.add_space(16.0);
        });
    });
}

fn draw_dashed_rect(painter: &egui::Painter, rect: Rect, stroke: Stroke) {
    let dash = 6.0_f32;
    let gap = 4.0_f32;
    let corners = [
        (rect.left_top(), rect.right_top()),
        (rect.right_top(), rect.right_bottom()),
        (rect.right_bottom(), rect.left_bottom()),
        (rect.left_bottom(), rect.left_top()),
    ];
    for (a, b) in corners {
        let vec = b - a;
        let len = vec.length();
        if len <= 0.1 {
            continue;
        }
        let dir = vec / len;
        let mut t = 0.0_f32;
        while t < len {
            let t1 = (t + dash).min(len);
            painter.line_segment([a + dir * t, a + dir * t1], stroke);
            t += dash + gap;
        }
    }
}

fn draw_checkerboard(painter: &egui::Painter, rect: Rect) {
    let cell = 14.0;
    let light = Color32::from_gray(72);
    let dark = Color32::from_gray(52);
    painter.rect_filled(rect, 0.0, dark);
    let cols = (rect.width() / cell).ceil() as i32;
    let rows = (rect.height() / cell).ceil() as i32;
    for r in 0..rows {
        for c in 0..cols {
            if (r + c) % 2 == 0 {
                let x = rect.left() + c as f32 * cell;
                let y = rect.top() + r as f32 * cell;
                let tile = Rect::from_min_max(
                    Pos2::new(x, y),
                    Pos2::new((x + cell).min(rect.right()), (y + cell).min(rect.bottom())),
                );
                painter.rect_filled(tile, 0.0, light);
            }
        }
    }
}
