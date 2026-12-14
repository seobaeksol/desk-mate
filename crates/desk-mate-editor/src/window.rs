use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use desk_mate_core::{tr, CharacterEngine, KeyKind, Locale, Mood, TextKey};
use desk_mate_render::{render_frame_rgba, RenderParams};
use desk_mate_skin::{discover_skins, unpremultiply_rgba, LoadedSkin};
use egui::{Color32, ColorImage, Context, FontData, FontDefinitions, FontFamily, Pos2, Rect, Sense, TextureHandle, TextureOptions, Vec2};
use image::imageops;
use image::RgbaImage;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowAttributes, WindowId};

use crate::bg_remove::{
    apply_brush, has_local_ai_model, sample_corner_color, BackgroundRemover, BgRemoveMode,
    BgRemoveParams, BuiltInBgRemover,
};
use crate::project::{EditableFrame, EditorError, EditorProject};
use crate::spritify::{auto_trim_and_align, decode_input_file, slice_auto_components, slice_grid};

pub enum EditorEvent {
    SkinSaved(String),
    ApplySkin(String),
    AddCharacterWithSkin(String),
    LanguageChanged(Locale),
}

pub struct EditorLaunchOptions {
    pub skins_root: PathBuf,
    pub models_dir: PathBuf,
    pub initial_skin: Option<String>,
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
    Erase,
    Restore,
}

struct BgJobResult {
    slot: SelectedSlot,
    indices: Vec<usize>,
    images: Vec<RgbaImage>,
}

struct EditorState {
    locale: Locale,
    project: EditorProject,
    selected_slot: SelectedSlot,
    selected_frame: usize,
    canvas_tool: CanvasTool,
    show_original: bool,
    brush_size: i32,
    bg_params: BgRemoveParams,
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
    preview_tex: Option<TextureHandle>,
    preview_rgba_buf: Vec<u8>,
    bg_tx: Sender<BgJobResult>,
    bg_rx: Receiver<BgJobResult>,
    processing: bool,
    discovered_skins: Vec<(String, String)>,
}

impl EditorState {
    fn new(opts: &EditorLaunchOptions) -> Self {
        let project = EditorProject::load_from_skin(
            &opts.skins_root,
            opts.initial_skin.as_deref(),
        );
        let preview_skin = project.to_preview_skin();
        let (bg_tx, bg_rx) = mpsc::channel();
        let now = Instant::now();
        let discovered_skins = discover_skins(&opts.skins_root)
            .into_iter()
            .map(|s| (s.id, s.display_name))
            .collect();
        Self {
            locale: opts.initial_locale,
            project,
            selected_slot: SelectedSlot::Mood(Mood::Typing),
            selected_frame: 0,
            canvas_tool: CanvasTool::None,
            show_original: false,
            brush_size: 14,
            bg_params: BgRemoveParams::default(),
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
            preview_tex: None,
            preview_rgba_buf: vec![0u8; 220 * 220 * 4],
            bg_tx,
            bg_rx,
            processing: false,
            discovered_skins,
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
            SelectedSlot::Mood(m) => self.project.mood_frames[m.index()].get_mut(self.selected_frame),
            SelectedSlot::Tray => self.project.tray_frame.as_mut(),
        }
    }

    fn import_paths(&mut self, paths: Vec<PathBuf>) {
        let mut sorted = paths;
        sorted.sort_by(|a, b| a.file_name().cmp(&b.file_name()));

        let mut added_any = false;
        let mut suggested_fps: Option<f64> = None;

        for path in sorted {
            let Ok(decoded) = decode_input_file(&path) else {
                continue;
            };
            if decoded.suggested_fps.is_some() {
                suggested_fps = decoded.suggested_fps;
            }
            match self.selected_slot {
                SelectedSlot::Mood(m) => {
                    let list = &mut self.project.mood_frames[m.index()];
                    for img in decoded.frames {
                        list.push(EditableFrame::from_image(img));
                        added_any = true;
                    }
                }
                SelectedSlot::Tray => {
                    if let Some(first) = decoded.frames.into_iter().next() {
                        self.project.tray_frame = Some(EditableFrame::from_image(first));
                        added_any = true;
                    }
                }
            }
        }

        if let (SelectedSlot::Mood(m), Some(fps)) = (self.selected_slot, suggested_fps) {
            if self.project.config.fps[m.index()].is_none() {
                self.project.config.fps[m.index()] = Some(fps);
            }
        }

        if added_any {
            self.canvas_tex_dirty = true;
            self.preview_dirty = true;
            let len = self.current_frames().len();
            if self.selected_frame >= len {
                self.selected_frame = len.saturating_sub(1);
            }
        }
    }

    fn spawn_bg_remove(&mut self, all_frames: bool) {
        if self.processing {
            return;
        }
        let mut indices = Vec::new();
        let mut originals = Vec::new();
        match self.selected_slot {
            SelectedSlot::Mood(m) => {
                let list = &self.project.mood_frames[m.index()];
                if list.is_empty() {
                    return;
                }
                if all_frames {
                    for (i, f) in list.iter().enumerate() {
                        indices.push(i);
                        originals.push(f.original.clone());
                    }
                } else if let Some(f) = list.get(self.selected_frame) {
                    indices.push(self.selected_frame);
                    originals.push(f.original.clone());
                }
            }
            SelectedSlot::Tray => {
                if let Some(ref f) = self.project.tray_frame {
                    indices.push(0);
                    originals.push(f.original.clone());
                }
            }
        }
        if originals.is_empty() {
            return;
        }

        let params = self.bg_params.clone();
        let slot = self.selected_slot;
        let tx = self.bg_tx.clone();
        self.processing = true;
        self.status_text = Some(tr(self.locale, TextKey::EditorProcessingStatus).to_string());

        thread::spawn(move || {
            let remover = BuiltInBgRemover;
            let images: Vec<RgbaImage> = originals
                .iter()
                .map(|img| remover.remove_background(img, &params))
                .collect();
            let _ = tx.send(BgJobResult {
                slot,
                indices,
                images,
            });
        });
    }

    fn poll_bg_jobs(&mut self) {
        while let Ok(res) = self.bg_rx.try_recv() {
            self.processing = false;
            self.status_text = None;
            match res.slot {
                SelectedSlot::Mood(m) => {
                    let list = &mut self.project.mood_frames[m.index()];
                    for (idx, img) in res.indices.into_iter().zip(res.images.into_iter()) {
                        if let Some(f) = list.get_mut(idx) {
                            f.processed = img;
                        }
                    }
                }
                SelectedSlot::Tray => {
                    if let (Some(f), Some(img)) =
                        (self.project.tray_frame.as_mut(), res.images.into_iter().next())
                    {
                        f.processed = img;
                    }
                }
            }
            self.canvas_tex_dirty = true;
            self.preview_dirty = true;
        }
    }

    fn rebuild_preview_if_dirty(&mut self) {
        if self.preview_dirty {
            self.preview_skin = self.project.to_preview_skin();
            self.preview_engine.mark_dirty();
            self.preview_dirty = false;
        }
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
        let attrs = WindowAttributes::default()
            .with_title(tr(self.opts.initial_locale, TextKey::EditorWindowTitle))
            .with_inner_size(LogicalSize::new(1180.0, 760.0))
            .with_min_inner_size(LogicalSize::new(920.0, 620.0));
        let Ok(window) = event_loop.create_window(attrs) else {
            event_loop.exit();
            return;
        };
        let window = Arc::new(window);
        let Ok(gfx) = init_gfx(window, self.opts.initial_locale) else {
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
                state.import_paths(vec![path]);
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
                if !state.preview_text.is_empty() || gfx.egui_ctx.wants_keyboard_input() {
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

fn init_gfx(window: Arc<Window>, _locale: Locale) -> Result<GfxState, EditorError> {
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
    // 300ms hover tooltip delay per PRD FR-07.5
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
    let preview_ci = ColorImage::from_rgba_unmultiplied([pw as usize, ph as usize], &straight_preview);
    if let Some(tex) = state.preview_tex.as_mut() {
        tex.set(preview_ci, TextureOptions::LINEAR);
    } else {
        state.preview_tex = Some(gfx.egui_ctx.load_texture("preview", preview_ci, TextureOptions::LINEAR));
    }

    // Update canvas texture if dirty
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
    gfx.egui_renderer
        .update_buffers(&gfx.device, &gfx.queue, &mut encoder, &paint_jobs, &screen_desc);

    {
        let mut rpass = encoder
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("editor-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.12,
                            g: 0.12,
                            b: 0.14,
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

    let _ = Duration::from_millis(16);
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

fn draw_editor_ui(ctx: &Context, state: &mut EditorState, opts: &EditorLaunchOptions, locale: Locale) {
    // Top Toolbar
    egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(tr(locale, TextKey::EditorNewSkin))
                .on_hover_text(tr(locale, TextKey::TipNewSkin))
                .clicked()
            {
                state.project = EditorProject::default();
                state.selected_frame = 0;
                state.last_saved_id = None;
                state.canvas_tex_dirty = true;
                state.preview_dirty = true;
            }

            egui::ComboBox::from_id_salt("load_skin_combo")
                .selected_text(tr(locale, TextKey::EditorLoadSkin))
                .show_ui(ui, |ui| {
                    if ui.button(tr(locale, TextKey::DefaultSkinName)).clicked() {
                        state.project = EditorProject::load_from_skin(&opts.skins_root, None);
                        state.selected_frame = 0;
                        state.canvas_tex_dirty = true;
                        state.preview_dirty = true;
                    }
                    let skins = state.discovered_skins.clone();
                    for (id, display) in skins {
                        if ui.button(&display).clicked() {
                            state.project =
                                EditorProject::load_from_skin(&opts.skins_root, Some(&id));
                            state.selected_frame = 0;
                            state.canvas_tex_dirty = true;
                            state.preview_dirty = true;
                        }
                    }
                })
                .response
                .on_hover_text(tr(locale, TextKey::TipLoadSkin));

            ui.separator();
            ui.label(tr(locale, TextKey::EditorSkinName))
                .on_hover_text(tr(locale, TextKey::TipSkinName));
            let mut name_buf = state.project.config.name.clone().unwrap_or_default();
            if ui
                .add(egui::TextEdit::singleline(&mut name_buf).desired_width(150.0))
                .on_hover_text(tr(locale, TextKey::TipSkinName))
                .changed()
            {
                state.project.skin_id = EditorProject::sanitize_skin_id(&name_buf);
                state.project.config.name = Some(name_buf);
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

            if ui
                .button(tr(locale, TextKey::EditorSaveAndApply))
                .on_hover_text(tr(locale, TextKey::TipSaveAndApply))
                .clicked()
            {
                match state.project.save_atomic(&opts.skins_root) {
                    Ok(saved_id) => {
                        state.last_saved_id = Some(saved_id.clone());
                        state.status_text = Some(tr(locale, TextKey::EditorSavedStatus).to_string());
                        state.discovered_skins = discover_skins(&opts.skins_root)
                            .into_iter()
                            .map(|s| (s.id, s.display_name))
                            .collect();
                        (opts.on_event)(EditorEvent::SkinSaved(saved_id));
                    }
                    Err(e) => {
                        state.status_text = Some(e.to_string());
                    }
                }
            }

            if let Some(ref saved) = state.last_saved_id.clone() {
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
                    (opts.on_event)(EditorEvent::AddCharacterWithSkin(saved.clone()));
                }
            }

            if let Some(ref status) = state.status_text {
                ui.colored_label(Color32::from_rgb(130, 220, 150), status);
            }
        });
    });

    // Left Panel: Action Slots
    egui::SidePanel::left("slots_panel")
        .default_width(175.0)
        .resizable(false)
        .show(ctx, |ui| {
            ui.heading(tr(locale, TextKey::EditorActionSlots));
            ui.separator();

            for mood in Mood::ALL {
                let count = state.project.mood_frames[mood.index()].len();
                let label = format!("{} ({count})", mood_label(locale, mood));
                let selected = state.selected_slot == SelectedSlot::Mood(mood);
                if ui
                    .selectable_label(selected, label)
                    .on_hover_text(mood_tip(locale, mood))
                    .clicked()
                {
                    state.selected_slot = SelectedSlot::Mood(mood);
                    state.selected_frame = 0;
                    state.canvas_tex_dirty = true;
                }
            }

            ui.separator();
            let tray_count = usize::from(state.project.tray_frame.is_some());
            let tray_label = format!("{} ({tray_count})", tr(locale, TextKey::EditorSlotTray));
            if ui
                .selectable_label(state.selected_slot == SelectedSlot::Tray, tray_label)
                .on_hover_text(tr(locale, TextKey::TipSlotTray))
                .clicked()
            {
                state.selected_slot = SelectedSlot::Tray;
                state.selected_frame = 0;
                state.canvas_tex_dirty = true;
            }

            ui.add_space(12.0);
            if ui
                .button(tr(locale, TextKey::EditorAddImagesOrGif))
                .on_hover_text(tr(locale, TextKey::TipAddImagesOrGif))
                .clicked()
            {
                let picked = rfd::FileDialog::new()
                    .add_filter("Images / GIF", &["png", "jpg", "jpeg", "webp", "bmp", "gif"])
                    .pick_files();
                if let Some(files) = picked {
                    state.import_paths(files);
                }
            }
        });

    // Right Panel: Live Preview + Display Settings
    egui::SidePanel::right("preview_panel")
        .default_width(265.0)
        .resizable(false)
        .show(ctx, |ui| {
            ui.heading(tr(locale, TextKey::EditorPreviewSection));
            if let Some(tex) = state.preview_tex.as_ref() {
                ui.centered_and_justified(|ui| {
                    ui.image((tex.id(), Vec2::new(200.0, 200.0)));
                });
            }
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
            ui.heading(tr(locale, TextKey::EditorDisplaySettings));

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
                state.preview_dirty = true;
                state.canvas_tex_dirty = true;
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
                    state.project.config.fps[idx] = if fps_val > 0.5 { Some(fps_val) } else { None };
                    state.preview_dirty = true;
                }
            }
        });

    // Bottom Panel: Frame Timeline
    egui::TopBottomPanel::bottom("timeline_panel")
        .default_height(88.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.strong(tr(locale, TextKey::EditorFrameList));
                if let SelectedSlot::Mood(m) = state.selected_slot {
                    let len = state.project.mood_frames[m.index()].len();
                    if len > 0 {
                        if ui.button(tr(locale, TextKey::EditorMoveLeft)).clicked()
                            && state.selected_frame > 0
                        {
                            state.project.mood_frames[m.index()]
                                .swap(state.selected_frame, state.selected_frame - 1);
                            state.selected_frame -= 1;
                            state.preview_dirty = true;
                        }
                        if ui.button(tr(locale, TextKey::EditorMoveRight)).clicked()
                            && state.selected_frame + 1 < len
                        {
                            state.project.mood_frames[m.index()]
                                .swap(state.selected_frame, state.selected_frame + 1);
                            state.selected_frame += 1;
                            state.preview_dirty = true;
                        }
                        if ui.button(tr(locale, TextKey::EditorDuplicate)).clicked() {
                            if let Some(f) =
                                state.project.mood_frames[m.index()].get(state.selected_frame).cloned()
                            {
                                state.project.mood_frames[m.index()]
                                    .insert(state.selected_frame + 1, f);
                                state.selected_frame += 1;
                                state.preview_dirty = true;
                            }
                        }
                        if ui.button(tr(locale, TextKey::EditorFlipHorizontal)).clicked() {
                            if let Some(f) = state.selected_frame_mut() {
                                f.original = imageops::flip_horizontal(&f.original);
                                f.processed = imageops::flip_horizontal(&f.processed);
                                state.canvas_tex_dirty = true;
                                state.preview_dirty = true;
                            }
                        }
                        if ui.button(tr(locale, TextKey::EditorDeleteFrame)).clicked() {
                            state.project.mood_frames[m.index()].remove(state.selected_frame);
                            let new_len = state.project.mood_frames[m.index()].len();
                            if state.selected_frame >= new_len {
                                state.selected_frame = new_len.saturating_sub(1);
                            }
                            state.canvas_tex_dirty = true;
                            state.preview_dirty = true;
                        }
                    }
                }
            });

            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    let count = state.current_frames().len();
                    for i in 0..count {
                        let label = format!("#{}", i + 1);
                        if ui
                            .selectable_label(state.selected_frame == i, label)
                            .clicked()
                        {
                            state.selected_frame = i;
                            state.canvas_tex_dirty = true;
                        }
                    }
                });
            });
        });

    // Center Panel: Canvas + Background Removal & Sprite Slicer
    egui::CentralPanel::default().show(ctx, |ui| {
        if state.selected_frame_ref().is_none() {
            ui.centered_and_justified(|ui| {
                ui.label(tr(locale, TextKey::EditorNoFramesHint));
            });
            return;
        }

        // Canvas area with checkerboard background
        let avail_h = (ui.available_height() - 190.0).max(160.0);
        let avail_w = ui.available_width();
        let (canvas_rect, response) =
            ui.allocate_exact_size(Vec2::new(avail_w, avail_h), Sense::click_and_drag());
        draw_checkerboard(ui.painter(), canvas_rect);

        if let (Some(tex), Some(frame)) = (state.canvas_tex.as_ref(), state.selected_frame_ref()) {
            let iw = frame.processed.width() as f32;
            let ih = frame.processed.height() as f32;
            let fit = (canvas_rect.width() / iw.max(1.0))
                .min(canvas_rect.height() / ih.max(1.0))
                * 0.92;
            let draw_size = Vec2::new(iw * fit, ih * fit);
            let img_rect = Rect::from_center_size(canvas_rect.center(), draw_size);
            ui.painter().image(
                tex.id(),
                img_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );

            // Handle Eyedropper & Manual Brush interactions
            if let Some(pointer) = response.interact_pointer_pos() {
                if img_rect.contains(pointer) {
                    let u = ((pointer.x - img_rect.left()) / img_rect.width()).clamp(0.0, 0.999);
                    let v = ((pointer.y - img_rect.top()) / img_rect.height()).clamp(0.0, 0.999);
                    let px = (u * iw) as i32;
                    let py = (v * ih) as i32;

                    match state.canvas_tool {
                        CanvasTool::PickColor if response.clicked() => {
                            let rgb = frame.original.get_pixel(px as u32, py as u32).0;
                            state.bg_params.target_color = Some([rgb[0], rgb[1], rgb[2]]);
                            state.bg_params.seed_points = vec![(px as u32, py as u32)];
                            state.canvas_tool = CanvasTool::None;
                        }
                        CanvasTool::Erase | CanvasTool::Restore if response.dragged() || response.clicked() => {
                            let erase = state.canvas_tool == CanvasTool::Erase;
                            let r = state.brush_size;
                            if let Some(f) = state.selected_frame_mut() {
                                apply_brush(&mut f.processed, &f.original, px, py, r, erase);
                                state.canvas_tex_dirty = true;
                                state.preview_dirty = true;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        ui.separator();

        // Background removal & sprite tools in a compact scrollable area
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(tr(locale, TextKey::EditorBgSection));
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
            });

            ui.horizontal_wrapped(|ui| {
                ui.label(tr(locale, TextKey::EditorBgMode));
                ui.selectable_value(
                    &mut state.bg_params.mode,
                    BgRemoveMode::OuterFloodFill,
                    tr(locale, TextKey::EditorBgModeOuter),
                )
                .on_hover_text(tr(locale, TextKey::TipBgModeOuter));
                ui.selectable_value(
                    &mut state.bg_params.mode,
                    BgRemoveMode::AllMatchingColor,
                    tr(locale, TextKey::EditorBgModeAll),
                )
                .on_hover_text(tr(locale, TextKey::TipBgModeAll));
                ui.add_enabled(
                    state.local_ai_available,
                    egui::SelectableLabel::new(
                        state.bg_params.mode == BgRemoveMode::LocalAi,
                        tr(locale, TextKey::EditorBgModeAi),
                    ),
                )
                .on_hover_text(tr(locale, TextKey::TipBgModeAi));
            });

            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::Slider::new(&mut state.bg_params.tolerance, 0.0..=100.0)
                        .text(tr(locale, TextKey::EditorColorRange)),
                )
                .on_hover_text(tr(locale, TextKey::TipColorRange));
                ui.add(
                    egui::Slider::new(&mut state.bg_params.feather, 0.0..=10.0)
                        .text(tr(locale, TextKey::EditorSoftenEdges)),
                )
                .on_hover_text(tr(locale, TextKey::TipSoftenEdges));
                ui.checkbox(
                    &mut state.bg_params.decontaminate,
                    tr(locale, TextKey::EditorCleanEdgeHalo),
                )
                .on_hover_text(tr(locale, TextKey::TipCleanEdgeHalo));
                ui.add(
                    egui::Slider::new(&mut state.bg_params.despeckle, 0..=50)
                        .text(tr(locale, TextKey::EditorCleanTinySpecks)),
                )
                .on_hover_text(tr(locale, TextKey::TipCleanTinySpecks));
            });

            ui.horizontal_wrapped(|ui| {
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
                    }
                }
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
                if matches!(state.canvas_tool, CanvasTool::Erase | CanvasTool::Restore) {
                    ui.add(
                        egui::Slider::new(&mut state.brush_size, 2..=60)
                            .text(tr(locale, TextKey::EditorBrushSize)),
                    );
                }

                if ui
                    .add_enabled(
                        !state.processing,
                        egui::Button::new(tr(locale, TextKey::EditorApplyCurrentFrame)),
                    )
                    .on_hover_text(tr(locale, TextKey::TipApplyCurrentFrame))
                    .clicked()
                {
                    state.spawn_bg_remove(false);
                }
                if ui
                    .add_enabled(
                        !state.processing,
                        egui::Button::new(tr(locale, TextKey::EditorApplyAllFrames)),
                    )
                    .on_hover_text(tr(locale, TextKey::TipApplyAllFrames))
                    .clicked()
                {
                    state.spawn_bg_remove(true);
                }
            });

            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.strong(tr(locale, TextKey::EditorSpriteSection));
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
                            if let Some(list) = state.current_frames_mut() {
                                *list = sliced
                                    .into_iter()
                                    .map(EditableFrame::from_image)
                                    .collect();
                                state.selected_frame = 0;
                                state.canvas_tex_dirty = true;
                                state.preview_dirty = true;
                            }
                        }
                    }
                }
                if ui
                    .button(tr(locale, TextKey::EditorAutoSplit))
                    .on_hover_text(tr(locale, TextKey::TipAutoSplit))
                    .clicked()
                {
                    if let Some(f) = state.selected_frame_ref().map(|x| x.processed.clone()) {
                        let sliced = slice_auto_components(&f, state.auto_min_area);
                        if !sliced.is_empty() {
                            if let Some(list) = state.current_frames_mut() {
                                *list = sliced
                                    .into_iter()
                                    .map(EditableFrame::from_image)
                                    .collect();
                                state.selected_frame = 0;
                                state.canvas_tex_dirty = true;
                                state.preview_dirty = true;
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
                    if let Some(list) = state.current_frames_mut() {
                        let raw: Vec<RgbaImage> =
                            list.iter().map(|f| f.processed.clone()).collect();
                        let aligned = auto_trim_and_align(&raw, max_dim, pixel_art);
                        *list = aligned
                            .into_iter()
                            .map(EditableFrame::from_image)
                            .collect();
                        state.canvas_tex_dirty = true;
                        state.preview_dirty = true;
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
        });
    });
}

fn draw_checkerboard(painter: &egui::Painter, rect: Rect) {
    let cell = 14.0;
    let light = Color32::from_gray(70);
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
