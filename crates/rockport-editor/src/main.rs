mod audio_settings;
use rockport_media as career_media;
mod career_ui;
mod collision_inspection;
mod gizmo;
mod graphics_panel;
mod navigation_overlay;
mod race_ui;
mod recovery_ui;
mod testing_ui;
// Rockport editor. Documents remain independent of temporary gameplay sessions.
use glam::{Mat4, Quat, Vec3};
use nfsmw_render::profile;
use nfsmw_render::{CameraLimits, Options, Renderer, Scene};
use rockport_assets::catalog::Catalog;
use rockport_desktop::{FrameClock, InputState};
use rockport_document::{storage::Store, *};
use rockport_runtime::{
    drive::Drive,
    project::{self, LayerVisuals, PreparedPlay},
    session::{RuntimeSession, SessionState},
};
use rockport_world::streaming::Streaming;
use serde_json::json;
use std::{
    path::PathBuf,
    sync::{mpsc, Arc, Mutex},
    time::{Duration, Instant},
};
use uuid::Uuid;
use winit::{
    event::{ElementState, Event, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
    window::Window,
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Selection {
    layer: Uuid,
    entity: Uuid,
    point: Option<usize>,
}
#[derive(Clone, PartialEq)]
enum Tool {
    Select,
    Translate,
    Rotate,
    Marker,
    Route,
    Spawn,
    Asset(String),
}
enum Action {
    Play,
    Pause,
    Resume,
    Step,
    Stop,
    RestartImpact,
    RestartRace,
    AcceptPlay,
    CancelPlay,
    ApplySpawn,
    SwitchScene(SceneKind),
}
struct Drag {
    selection: Selection,
    before: Entity,
    geometry: gizmo::Geometry,
    axis: usize,
    pointer: egui::Pos2,
    last_angle: f32,
    angle: f32,
    preview: Entity,
}
impl Drag {
    fn update(&mut self, pointer: egui::Pos2) -> Result<()> {
        let mut preview = self.before.clone();
        if !self.geometry.rotate {
            let position = App::point_position(&self.before, self.selection.point)
                + self.geometry.translation(self.axis, pointer - self.pointer);
            App::set_position(&mut preview, self.selection.point, position)?;
        } else {
            let angle = self.geometry.angle(self.axis, pointer);
            self.angle += gizmo::signed_angle_delta(angle, self.last_angle);
            self.last_angle = angle;
            if let Some(spawn) = preview.components.get_mut(SPAWN) {
                let yaw = spawn.value().unwrap()["yaw"].as_f64().unwrap_or(0.) as f32;
                spawn.set_field("yaw", json!(yaw + self.angle))?;
            } else if let Some(transform) = preview.components.get_mut(TRANSFORM) {
                let q: [f32; 4] =
                    serde_json::from_value(transform.value().unwrap()["rotation"].clone()).unwrap();
                let q = (Quat::from_axis_angle(gizmo::AXES[self.axis], self.angle)
                    * Quat::from_array(q))
                .normalize();
                transform.set_field("rotation", json!(q.to_array()))?;
            }
        }
        self.preview = preview;
        Ok(())
    }
    fn commit(self, editor: &mut EditorDocument) -> Result<()> {
        editor.edit("Transform gizmo", |doc| {
            let entity = doc
                .editable_layer(self.selection.layer)?
                .entities
                .iter_mut()
                .find(|e| e.id == self.selection.entity)
                .ok_or("selected entity disappeared")?;
            *entity = self.preview;
            Ok(())
        })
    }
}
struct Viewport {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    id: egui::TextureId,
    size: [u32; 2],
}
type PreparationReceiver = std::sync::mpsc::Receiver<Result<project::PreparedPlayTransfer>>;
const RACE_SMOKE_STEPS: u64 = 840;

type EditScene = (Scene, Option<Streaming>, Option<testing_ui::TrafficDisplay>);
struct EditSceneLoad {
    receiver: mpsc::Receiver<Result<EditScene>>,
    switch_to: Option<SceneKind>,
}

impl EditSceneLoad {
    fn start(root: PathBuf, kind: SceneKind, switch_to: Option<SceneKind>) -> Result<Self> {
        let (sender, receiver) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("rockport-edit-scene".into())
            .spawn(move || {
                let _span = profile::span("editor.scene_initialize");
                let _ = sender.send(App::load_edit_scene(&root, kind));
            })
            .map_err(|error| error.to_string())?;
        Ok(Self {
            receiver,
            switch_to,
        })
    }
}

type CatalogReceiver = mpsc::Receiver<Result<Arc<Catalog>>>;

#[derive(Default)]
struct CatalogCache(Mutex<Option<Arc<Catalog>>>);

impl CatalogCache {
    fn load(&self, root: &std::path::Path) -> Result<Arc<Catalog>> {
        let mut cached = self.0.lock().map_err(|e| e.to_string())?;
        if let Some(catalog) = &*cached {
            return Ok(catalog.clone());
        }
        let _span = profile::span("editor.catalog");
        let catalog = Arc::new(Catalog::load(root).map_err(|e| e.to_string())?);
        *cached = Some(catalog.clone());
        Ok(catalog)
    }
}

fn has_authored_visuals(document: &Document) -> bool {
    document.layers.values().any(|layer| {
        layer.entities.iter().any(|entity| {
            entity.components.contains_key(PROP) || entity.components.contains_key(VISUAL)
        })
    })
}

struct Coverage {
    capture_pose: Option<(u32, Vec3, f32)>,
    travel: Option<(Vec3, Vec3, Instant)>,
    dir: PathBuf,
    targets: Vec<u32>,
    index: usize,
    started: Instant,
    rows: Vec<serde_json::Value>,
    document: Vec<u8>,
}
struct App {
    career: Option<career_ui::CareerUi>,
    testing: testing_ui::TestingUi,
    race: race_ui::RaceUi,
    graphics_open: bool,
    environment: graphics_panel::EnvironmentPreference,
    audio_settings: audio_settings::AudioSettings,
    root: PathBuf,
    editor: EditorDocument,
    store: Option<Store>,
    recovery_store: Store,
    catalog: Option<Arc<Catalog>>,
    catalog_cache: Arc<CatalogCache>,
    loading_catalog: Option<CatalogReceiver>,
    catalog_failed: bool,
    pending_testing_scene: bool,
    catalog_probe: Option<(Uuid, u64)>,
    loading_edit_scene: Option<EditSceneLoad>,
    renderer: Renderer,
    world: Option<Streaming>,
    session: Option<RuntimeSession<Drive>>,
    collision_inspector: collision_inspection::Inspector,
    navigation_overlay: navigation_overlay::Overlay,
    prepared: Option<PreparedPlay>,
    preparing: Option<PreparationReceiver>,
    visuals: LayerVisuals,
    context: egui::Context,
    platform: egui_winit::State,
    ui_renderer: egui_wgpu::Renderer,
    viewport: Viewport,
    eye: Vec3,
    navigation_speed: f32,
    sector_destination: u32,
    yaw: f32,
    pitch: f32,
    selection: Option<Selection>,
    original: Option<String>,
    layer: Option<Uuid>,
    tool: Tool,
    drag: Option<Drag>,
    clock: FrameClock,
    input: InputState,
    viewport_focus: bool,
    rect: egui::Rect,
    messages: Vec<String>,
    action: Option<Action>,
    filter: String,
    new_requested: bool,
    path_text: String,
    path_dialog: bool,
    open_requested: bool,
    close_dialog: bool,
    exit: bool,
    last_recovery: Instant,
    last_external: Instant,
    recovery: recovery_ui::RecoveryUi,
    external: Vec<String>,
    frame: u64,
    scene_presented: bool,
    coverage: Option<Coverage>,
    smoke: Option<PathBuf>,
    smoke_ticks: u64,
    smoke_wait: u64,
    smoke_document: Vec<u8>,
}
fn options() -> Options {
    Options {
        title: "Rockport Engine".into(),
        width: 1440,
        height: 900,
        camera_limits: Some(CameraLimits {
            near: 0.05,
            far: 1500.,
            min_distance: 0.1,
            max_distance: 2000.,
        }),
        ..Default::default()
    }
}
fn viewport_target(renderer: &Renderer, size: [u32; 2]) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = renderer.device().create_texture(&wgpu::TextureDescriptor {
        label: Some("Rockport viewport"),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: renderer.format(),
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    (texture, view)
}

impl Viewport {
    fn new(renderer: &Renderer, ui: &mut egui_wgpu::Renderer) -> Self {
        let size = [1, 1];
        let (texture, view) = viewport_target(renderer, size);
        let id = ui.register_native_texture(renderer.device(), &view, wgpu::FilterMode::Linear);
        Self {
            texture,
            view,
            id,
            size,
        }
    }

    fn resize(&mut self, renderer: &Renderer, ui: &mut egui_wgpu::Renderer, size: [u32; 2]) {
        if self.size != size {
            let (texture, view) = viewport_target(renderer, size);
            ui.update_egui_texture_from_wgpu_texture(
                renderer.device(),
                &view,
                wgpu::FilterMode::Linear,
                self.id,
            );
            self.texture = texture;
            self.view = view;
            self.size = size;
        }
    }
}
impl App {
    fn new(
        window: Arc<Window>,
        root: PathBuf,
        project: Option<PathBuf>,
        race: Option<String>,
        smoke: Option<PathBuf>,
        recovery_enabled: bool,
        environment: graphics_panel::EnvironmentPreference,
    ) -> std::result::Result<Self, Box<dyn std::error::Error>> {
        let _startup = profile::span("editor.startup");
        let document_span = profile::span("editor.document_open");
        let (store, document) = if let Some(path) = project {
            let directory = if path.is_file() {
                path.parent().ok_or("project directory absent")?.to_owned()
            } else {
                path
            };
            let (store, doc) = Store::open(&directory, &root)?;
            (Some(store), doc)
        } else {
            let mut doc = Document::default();
            if race.is_some() {
                doc.project.world_profile = SceneKind::RaceTestingGrounds.profile().into();
            }
            doc.add_layer("Main");
            (None, doc)
        };
        let kind = document.scene_kind().unwrap_or(SceneKind::Rockport);
        drop(document_span);
        let loading_edit_scene = EditSceneLoad::start(root.clone(), kind, None)?;
        let renderer = {
            let _span = profile::span("editor.renderer_initialize");
            let options = Options { weather_root: Some(root.clone()), ..options() };
            pollster::block_on(Renderer::new_empty(window.clone(), &options))?
        };
        let _shell = profile::span("editor.shell_initialize");
        let layer = document.project.layers.first().map(|r| r.id);
        let context = egui::Context::default();
        context.set_visuals(egui::Visuals::dark());
        let platform = egui_winit::State::new(
            context.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            None,
        );
        let mut ui_renderer =
            egui_wgpu::Renderer::new(renderer.device(), renderer.format(), None, 1);
        let viewport = Viewport::new(&renderer, &mut ui_renderer);
        let unsaved = std::env::current_dir()?.join(".rockport/unsaved");
        let recovery_store = Store::create(&unsaved.join(document.project.id.to_string()), &root)?;
        let recovery = recovery_ui::RecoveryUi::new(&root, store.as_ref(), recovery_enabled)?;
        let (audio_settings, audio_error) =
            audio_settings::AudioSettings::load(audio_settings::AudioSettings::user_path());
        let app = Self {
            career: None,
            testing: Default::default(),
            race: race_ui::RaceUi::new(race),
            graphics_open: false,
            environment,
            audio_settings,
            root,
            editor: EditorDocument::new(document)?,
            store,
            recovery_store,
            catalog: None,
            catalog_cache: Default::default(),
            loading_catalog: None,
            catalog_failed: false,
            pending_testing_scene: false,
            catalog_probe: None,
            loading_edit_scene: Some(loading_edit_scene),
            renderer,
            world: None,
            session: None,
            collision_inspector: Default::default(),
            navigation_overlay: Default::default(),
            prepared: None,
            preparing: None,
            visuals: LayerVisuals::default(),
            context,
            platform,
            ui_renderer,
            viewport,
            eye: testing_ui::default_eye(kind),
            navigation_speed: 25.,
            sector_destination: 141,
            yaw: 0.,
            pitch: -0.25,
            selection: None,
            original: None,
            layer,
            tool: Tool::Select,
            drag: None,
            clock: FrameClock::default(),
            input: InputState::default(),
            viewport_focus: false,
            rect: egui::Rect::NOTHING,
            messages: audio_error.into_iter().collect(),
            action: None,
            filter: String::new(),
            new_requested: false,
            path_text: String::new(),
            path_dialog: false,
            open_requested: false,
            close_dialog: false,
            exit: false,
            last_recovery: Instant::now(),
            last_external: Instant::now(),
            recovery,
            external: Vec::new(),
            frame: 0,
            scene_presented: false,
            coverage: None,
            smoke,
            smoke_ticks: 0,
            smoke_wait: 0,
            smoke_document: Vec::new(),
        };
        Ok(app)
    }

    fn request_catalog(&mut self) {
        if self.loading_catalog.is_some() || self.catalog.is_some() {
            return;
        }
        self.catalog_failed = false;
        let (sender, receiver) = mpsc::sync_channel(1);
        let root = self.root.clone();
        let cache = self.catalog_cache.clone();
        match std::thread::Builder::new()
            .name("rockport-catalog".into())
            .spawn(move || {
                let _ = sender.send(cache.load(&root));
            }) {
            Ok(_) => self.loading_catalog = Some(receiver),
            Err(error) => {
                self.catalog_failed = true;
                self.pending_testing_scene = false;
                self.message(format!("Could not start catalog loading: {error}"));
            }
        }
    }

    fn poll_catalog(&mut self) {
        let Some(receiver) = &self.loading_catalog else {
            return;
        };
        let result = match receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Err("Catalog worker stopped".into()),
        };
        self.loading_catalog = None;
        match result {
            Ok(catalog) => {
                self.catalog = Some(catalog);
                if std::mem::take(&mut self.pending_testing_scene) {
                    self.switch_scene(SceneKind::PropTestingGrounds)
                        .unwrap_or_else(|error| self.message(error));
                }
            }
            Err(error) => {
                self.catalog_failed = true;
                self.pending_testing_scene = false;
                self.message(format!("Could not load asset catalog: {error}"));
            }
        }
    }

    fn publish_edit_scene(&mut self, scene: EditScene) -> Result<()> {
        let (scene, world, traffic) = scene;
        // At launch the renderer already owns an empty scene. Only the testing
        // grounds needs a base mesh upload here.
        if !scene.meshes.is_empty() {
            self.renderer
                .replace_scene(scene)
                .map_err(|e| e.to_string())?;
            self.visuals = LayerVisuals::default();
        }
        self.world = world;
        self.testing.traffic = traffic;
        self.scene_presented = false;
        Ok(())
    }

    fn poll_edit_scene(&mut self) -> Result<()> {
        let Some(load) = &self.loading_edit_scene else {
            return Ok(());
        };
        let result = match load.receiver.try_recv() {
            Ok(result) => result,
            Err(mpsc::TryRecvError::Empty) => return Ok(()),
            Err(mpsc::TryRecvError::Disconnected) => Err("Edit scene worker stopped".into()),
        };
        let target = load.switch_to;
        self.loading_edit_scene = None;
        if let Some(target) = target {
            self.finish_scene_switch(target, result?)
        } else {
            self.publish_edit_scene(result?)
        }
    }
    fn message(&mut self, text: impl Into<String>) {
        let text = text.into();
        if self.messages.last() != Some(&text) {
            self.messages.push(text);
            if self.messages.len() > 100 {
                self.messages.remove(0);
            }
        }
    }
    fn dirty(&self) -> bool {
        self.store.as_ref().is_none_or(|s| {
            s.dirty_files(self.editor.document())
                .map_or(true, |d| !d.is_empty())
        })
    }
    fn save(&mut self) {
        if let Some(store) = &mut self.store {
            match store.save_all(self.editor.document()) {
                Ok(report) => {
                    let recovery_result = if report.failed.is_empty() {
                        self.recovery.resolve_saved(store, self.editor.document())
                    } else {
                        Ok(())
                    };
                    if let Err(error) = recovery_result {
                        self.message(format!("Recovery status update failed: {error}"));
                    }
                    self.message(format!(
                        "Save All: {} saved, {} failed",
                        report.saved.len(),
                        report.failed.len()
                    ));
                    for path in report.saved {
                        self.message(format!("Saved: {path}"));
                    }
                    for (path, error) in report.failed {
                        self.message(format!("Save failed: {path}: {error}"));
                    }
                }
                Err(e) => self.message(e),
            }
        } else {
            self.path_dialog = true;
            self.open_requested = false;
        }
    }
    fn selected_entity(&self) -> Option<&Entity> {
        let selected = self.selection?;
        if let Some(drag) = &self.drag {
            if drag.selection == selected {
                return Some(&drag.preview);
            }
        }
        self.editor
            .document()
            .layers
            .get(&selected.layer)?
            .entities
            .iter()
            .find(|e| e.id == selected.entity)
    }
    fn commit_entity(&mut self, selection: Selection, entity: Entity, label: &str) {
        let result = self.editor.edit(label, |doc| {
            let layer = doc.editable_layer(selection.layer)?;
            let found = layer
                .entities
                .iter_mut()
                .find(|e| e.id == selection.entity)
                .ok_or("entity disappeared")?;
            *found = entity;
            Ok(())
        });
        if let Err(e) = result {
            self.message(e);
        }
    }
    fn point_position(entity: &Entity, point: Option<usize>) -> Vec3 {
        if let Some(index) = point {
            entity
                .components
                .get(POLYLINE)
                .and_then(|c| c.value().ok())
                .and_then(|v| v.get("points")?.get(index)?.get("position").cloned())
                .and_then(|v| serde_json::from_value::<[f32; 3]>(v).ok())
                .map(Vec3::from)
                .unwrap_or(Vec3::ZERO)
        } else {
            entity.position().into()
        }
    }
    fn set_position(entity: &mut Entity, point: Option<usize>, position: Vec3) -> Result<()> {
        if let Some(index) = point {
            let component = entity.components.get_mut(POLYLINE).ok_or("not a route")?;
            let mut value = component.value()?;
            let target = value
                .get_mut("points")
                .and_then(serde_json::Value::as_array_mut)
                .and_then(|points| points.get_mut(index))
                .ok_or("Selected route point no longer exists; select it again")?;
            target["position"] = json!(position.to_array());
            component.set_field("points", value["points"].clone())
        } else {
            let kind = if entity.components.contains_key(SPAWN) {
                SPAWN
            } else {
                TRANSFORM
            };
            entity
                .components
                .get_mut(kind)
                .ok_or("no editable transform")?
                .set_field("position", json!(position.to_array()))
        }
    }
    fn create_at(&mut self, position: Vec3) {
        let Some(layer) = self.layer else {
            self.message("Select a layer first");
            return;
        };
        let mut entity = Entity::new("Object");
        match &self.tool {
            Tool::Marker => {
                entity.name = "Point".into();
                entity
                    .components
                    .insert(MARKER.into(), Component::new(json!({"description":""})));
            }
            Tool::Spawn => {
                entity.name = "Player spawn".into();
                entity.components.insert(
                    SPAWN.into(),
                    Component::new(json!({"position":position.to_array(),"yaw":0.})),
                );
            }
            Tool::Asset(asset) => {
                entity.name = self
                    .catalog
                    .iter()
                    .flat_map(|catalog| &catalog.entries)
                    .find(|e| &e.id == asset)
                    .map(|e| e.name.clone())
                    .unwrap_or_else(|| "Object".into());
                let kind = if self
                    .catalog
                    .iter()
                    .flat_map(|catalog| &catalog.entries)
                    .any(|e| &e.id == asset && e.prop.is_some())
                {
                    rockport_document::PROP
                } else {
                    VISUAL
                };
                entity
                    .components
                    .insert(kind.into(), Component::new(json!({"asset":asset})));
            }
            Tool::Route => {
                if let (Some(selection), Some(existing)) = (self.selection, self.selected_entity())
                {
                    if existing.components.contains_key(POLYLINE) {
                        let mut edited = existing.clone();
                        let route = edited.components.get_mut(POLYLINE).unwrap();
                        let mut value = route.value().unwrap();
                        value["points"]
                            .as_array_mut()
                            .unwrap()
                            .push(json!({"id":Uuid::new_v4(),"position":position.to_array()}));
                        let _ = route.set_field("points", value["points"].clone());
                        self.commit_entity(selection, edited, "Add route point");
                        return;
                    }
                }
                entity.name = "Route".into();
                entity.components.insert(POLYLINE.into(),Component::new(json!({"points":[{"id":Uuid::new_v4(),"position":position.to_array()}],"description":"","closed":false})));
            }
            _ => return,
        }
        if !entity.components.contains_key(SPAWN) && !entity.components.contains_key(POLYLINE) {
            entity.components.insert(
                TRANSFORM.into(),
                Component::new(json!({"position":position.to_array(),"rotation":[0.,0.,0.,1.]})),
            );
        }
        let id = entity.id;
        match self.editor.edit("Create entity", |d| {
            d.editable_layer(layer)?.entities.push(entity);
            Ok(())
        }) {
            Ok(()) => {
                self.selection = Some(Selection {
                    layer,
                    entity: id,
                    point: None,
                })
            }
            Err(e) => self.message(e),
        }
    }
    fn ui(&mut self, ctx: &egui::Context) {
        let playing = self.session.is_some() || self.prepared.is_some() || self.preparing.is_some();
        let racing = if self.career.is_some() {
            self.session.as_ref().and_then(RuntimeSession::career).is_some_and(|t|t.event.is_some())
        } else { self.editor.document().scene_kind() == Some(SceneKind::RaceTestingGrounds) };
        let cinematic = self.career.as_mut().is_some_and(|c|c.screen(ctx));
        if cinematic {
            self.input.clear();
            if self.career.as_ref().is_some_and(|c| c.ending()) {
                egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
                    self.rect = ui.add(egui::Image::new((self.viewport.id, ui.available_size()))).rect;
                });
            }
            return;
        }
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if self.career.is_some() {
                    ui.heading("Rockport  /  Career");
                    if ui.add_enabled(!playing,egui::Button::new("Back to editor")).clicked(){
                        self.career = None;
                    }
                } else {
                let active = self
                    .editor
                    .document()
                    .scene_kind()
                    .unwrap_or(SceneKind::Rockport);
                ui.heading(active.title());
                if ui.add_enabled(!playing,egui::Button::new("Career Testing Grounds")).clicked() {
                    if let Err(e) = self.open_career(true) { self.message(e); }
                }
                if self.loading_edit_scene.is_some() {
                    ui.label("Loading scene...");
                }
                for kind in SceneKind::ALL.into_iter().filter(|kind| *kind != active) {
                    if ui
                        .add_enabled(
                            self.loading_edit_scene.is_none() && !self.pending_testing_scene,
                            egui::Button::new(kind.title()),
                        )
                        .clicked()
                    {
                        self.action = Some(Action::SwitchScene(kind));
                    }
                }
                if self.dirty() {
                    ui.label("* unsaved");
                }
                ui.add_enabled_ui(!playing, |ui| {
                    ui.menu_button("File", |ui| {
                        if ui.button("Recovery Manager").clicked() {
                            self.recovery.open_manager();
                            ui.close_menu();
                        }
                    });
                    if ui.button("New…").clicked() {
                        self.path_dialog = true;
                        self.open_requested = false;
                        self.new_requested = true;
                    }
                    if ui.button("Open…").clicked() {
                        self.path_dialog = true;
                        self.open_requested = true;
                        self.new_requested = false;
                    }
                    if ui.button("Save All").clicked() {
                        self.save();
                    }
                    if ui.button("Save As…").clicked() {
                        self.path_dialog = true;
                        self.open_requested = false;
                        self.new_requested = false;
                    }
                    if ui.button("Undo").clicked() {
                        if let Err(e) = self.editor.undo() {
                            self.message(e);
                        }
                    }
                    if ui.button("Redo").clicked() {
                        if let Err(e) = self.editor.redo() {
                            self.message(e);
                        }
                    }
                });
                }
                ui.separator();
                if ui.selectable_label(self.graphics_open, "Graphics").clicked() {
                    self.graphics_open = !self.graphics_open;
                }
                ui.menu_button("Audio", |ui| {
                    let volume_changed = ui
                        .add(
                            egui::Slider::new(&mut self.audio_settings.volume, 0..=100)
                                .text("Master Volume")
                                .suffix("%"),
                        )
                        .changed();
                    let mute_changed = ui
                        .selectable_label(
                            self.audio_settings.muted,
                            if self.audio_settings.muted {
                                "Unmute"
                            } else {
                                "Mute"
                            },
                        )
                        .clicked();
                    if mute_changed {
                        self.audio_settings.muted = !self.audio_settings.muted;
                    }
                    if volume_changed || mute_changed {
                        self.audio_settings.apply();
                        if let Err(e) = self.audio_settings.save() {
                            self.message(format!("Could not save audio settings: {e}"));
                        }
                    }
                });
                ui.checkbox(&mut self.collision_inspector.enabled, "Collisions");
                if self.session.is_none()
                    && self.prepared.is_none()
                    && self.preparing.is_none()
                    && self.career.is_none()
                    && !racing
                    && !matches!(self.editor.document().scene_kind(), Some(SceneKind::TrafficTestingGrounds | SceneKind::PursuitTestingGrounds))
                    && ui.button("▶ Play").clicked()
                {
                    self.action = Some(Action::Play);
                }
                if let Some(session) = &mut self.session {
                    let mut modern = session.modern_chase();
                    if ui.checkbox(&mut modern, "Modern Chase Camera").changed() {
                        session.set_modern_chase(modern);
                    }
                    if self.career.is_some() {
                        ui.separator();
                    } else if racing {
                        ui.checkbox(&mut self.race.telemetry, "AI telemetry");
                        if ui.button("Restart race").clicked() {
                            self.action = Some(Action::RestartRace);
                        }
                    } else {
                        ui.checkbox(&mut self.testing.hide_traffic_debug, "Hide traffic debug");
                    }
                    match session.inspect().state {
                        SessionState::Running if ui.button("Pause").clicked() => {
                            self.action = Some(Action::Pause);
                        }
                        SessionState::Paused => {
                            if ui.button("Resume").clicked() {
                                self.action = Some(Action::Resume);
                            }
                            if ui.button("Step 1/120 s").clicked() {
                                self.action = Some(Action::Step);
                            }
                        }
                        _ => {}
                    }
                    if ui.button(if self.career.is_some() { "Return to career" } else if racing { "Change event" } else { "Stop" }).clicked() {
                        self.action = Some(Action::Stop);
                    }
                    ui.label(format!("tick {}", session.inspect().ticks));
                }
            });
        });
        if let Some(career) = &mut self.career {
            if career.panel(ctx, playing, self.session.as_mut()) {
                self.action = Some(Action::Play);
            }
            if std::mem::take(&mut career.return_to_menu) {
                self.action = Some(Action::Stop);
            }
        } else if racing {
            self.race_panels(ctx, playing);
        } else {
            self.edit_panels(ctx, playing);
        }
        self.viewport_ui(ctx, playing, racing);
    }

    fn edit_panels(&mut self, ctx: &egui::Context, playing: bool) {
        egui::TopBottomPanel::top("navigation").show(ctx,|ui|{
            ui.add_enabled_ui(!playing,|ui|{ui.horizontal(|ui|{
                ui.label("Camera X / Y up / Z");
                for value in [&mut self.eye.x,&mut self.eye.y,&mut self.eye.z] {ui.add(egui::DragValue::new(value).speed(1.));}
                ui.add(egui::Slider::new(&mut self.navigation_speed,1.0..=500.0).logarithmic(true).text("m/s"));
                if ui.button("Focus selected (F)").clicked() || (self.viewport_focus && !ctx.wants_keyboard_input() && ctx.input(|i|i.key_pressed(egui::Key::F))) {
                    if let Some(entity)=self.selected_entity(){let p=Self::point_position(entity,self.selection.and_then(|s|s.point));self.eye=p+Vec3::new(12.,9.,18.);self.yaw=(-12.0f32).atan2(18.);self.pitch=(-9.0f32/(12.0f32.powi(2)+18.0f32.powi(2)).sqrt()).atan();}
                }
            });ui.horizontal(|ui|{
                ui.label("Sector");ui.add(egui::DragValue::new(&mut self.sector_destination));
                if let Some(world)=&self.world {egui::ComboBox::from_id_source("sector-registry").selected_text("Browse registry").show_ui(ui,|ui|{for sector in world.registry(){let x=(sector.bounds_min[0]+sector.bounds_max[0])*0.5;let z=(sector.bounds_min[2]+sector.bounds_max[2])*0.5;ui.selectable_value(&mut self.sector_destination,sector.id,format!("{} · X {x:.0} Z {z:.0}",sector.id));}});}
                if ui.button("Go to sector").clicked(){if let Err(error)=self.navigate_sector(self.sector_destination){self.message(error);}}
                if let Some(world)=&mut self.world {
                    if ui.button("Retry failed loads").clicked(){world.retry_failed();}
                    ui.label(format!("Registered {} | resident {} | loading {:?} | loads {} / unloads {} | failed {:?}",world.registry().len(),world.resident.len(),world.pending_id(),world.loads,world.unloads,world.failed_ids()));
                }
            });});
        });
        if !playing && self.editor.document().scene_kind() == Some(SceneKind::Rockport) {
            self.navigation_overlay.controls(ctx, &self.root);
        }
        egui::SidePanel::left("hierarchy")
            .default_width(240.)
            .show(ctx, |ui| {
                ui.heading("Layers");
                ui.text_edit_singleline(&mut self.filter);
                let document = self.editor.document().clone();
                ui.add_enabled_ui(!playing, |ui| {
                    if ui.button("+ Layer").clicked() {
                        let mut id = None;
                        if let Err(e) = self.editor.edit("Create layer", |d| {
                            id = Some(d.add_layer("Layer"));
                            Ok(())
                        }) {
                            self.message(e);
                        }
                        self.layer = id;
                    }
                    for reference in &document.project.layers {
                        let layer = &document.layers[&reference.id];
                        if ui
                            .selectable_label(self.layer == Some(layer.id), &layer.name)
                            .clicked()
                        {
                            self.layer = Some(layer.id);
                        }
                        let mut name = layer.name.clone();
                        if ui.text_edit_singleline(&mut name).changed() && name != layer.name {
                            let _ = self.editor.edit("Rename layer", |d| {
                                d.layers.get_mut(&layer.id).unwrap().name = name;
                                Ok(())
                            });
                        }
                        ui.horizontal(|ui| {
                            for (label, property, mut value) in [
                                ("Visible", 0, layer.visible),
                                ("Lock", 1, layer.locked),
                                ("Play", 2, layer.include_in_play),
                            ] {
                                if ui.checkbox(&mut value, label).changed() {
                                    let _ = self.editor.edit("Layer property", |d| {
                                        let layer = d.layers.get_mut(&layer.id).unwrap();
                                        match property {
                                            0 => layer.visible = value,
                                            1 => layer.locked = value,
                                            _ => layer.include_in_play = value,
                                        };
                                        Ok(())
                                    });
                                }
                            }
                        });
                        for entity in layer.entities.iter().filter(|e| {
                            self.filter.is_empty()
                                || e.name.to_lowercase().contains(&self.filter.to_lowercase())
                        }) {
                            if ui
                                .selectable_label(
                                    self.selection.is_some_and(|s| s.entity == entity.id),
                                    format!("  {}", entity.name),
                                )
                                .clicked()
                            {
                                self.selection = Some(Selection {
                                    layer: layer.id,
                                    entity: entity.id,
                                    point: None,
                                });
                                self.original = None;
                            }
                        }
                    }
                    if ui.button("Remove layer (keep file)").clicked() {
                        if let Some(id) = self.layer {
                            let result = self.editor.edit("Remove layer", |d| {
                                d.editable_layer(id)?;
                                d.layers.remove(&id);
                                d.project.layers.retain(|r| r.id != id);
                                Ok(())
                            });
                            match result {
                                Ok(()) => {
                                    self.layer =
                                        self.editor.document().project.layers.first().map(|r| r.id);
                                    self.selection = None;
                                }
                                Err(e) => self.message(e),
                            }
                        }
                    }
                    ui.separator();
                    ui.heading("Tools");
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.tool, Tool::Select, "Select");
                        ui.selectable_value(&mut self.tool, Tool::Translate, "Move");
                        ui.selectable_value(&mut self.tool, Tool::Rotate, "Rotate");
                    });
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut self.tool, Tool::Marker, "Point");
                        ui.selectable_value(&mut self.tool, Tool::Route, "Route");
                        ui.selectable_value(&mut self.tool, Tool::Spawn, "Spawn");
                    });
                    ui.label("Place with a click on visible geometry");
                    ui.collapsing("Original catalog", |ui| {
                        ui.small("Full searchable catalog: Prop Testing Grounds panel");
                        if let Some(catalog) = &self.catalog {
                            for entry in catalog
                                .entries
                                .iter()
                                .filter(|entry| entry.original.is_none())
                            {
                                if ui
                                    .selectable_label(
                                        matches!(&self.tool, Tool::Asset(id) if id == &entry.id),
                                        &entry.name,
                                    )
                                    .clicked()
                                {
                                    self.tool = Tool::Asset(entry.id.clone());
                                }
                            }
                        } else if self.loading_catalog.is_some() {
                            ui.label("Loading catalog...");
                        } else if !self.catalog_failed || ui.button("Retry catalog").clicked() {
                            self.request_catalog();
                        }
                    });
                });
            });
        egui::SidePanel::right("inspector").default_width(270.).show(ctx,|ui|{
            ui.heading("Inspector");
            if let Some(original)=&self.original {ui.label("Original Rockport object — read only");ui.label(original);}
            if let (Some(selection),Some(entity))=(self.selection,self.selected_entity().cloned()) {
                ui.label(entity.id.to_string());let locked=self.editor.document().layers[&selection.layer].locked;
                ui.add_enabled_ui(!playing&&!locked,|ui|{
                    if entity.components.values().any(|c|c.version!=1){ui.colored_label(egui::Color32::YELLOW,"Unsupported component version; data preserved read-only");return;}
                    let mut edited=entity.clone();let mut changed=ui.text_edit_singleline(&mut edited.name).changed();
                    if entity.components.contains_key(TRANSFORM)||entity.components.contains_key(SPAWN)||selection.point.is_some(){
                        let mut position=Self::point_position(&entity,selection.point).to_array();ui.label("Position (world)");ui.horizontal(|ui|{for axis in &mut position{changed|=ui.add(egui::DragValue::new(axis).speed(0.1)).changed();}});let _=Self::set_position(&mut edited,selection.point,position.into());
                    }
                    if let Some(spawn)=edited.components.get_mut(SPAWN){let mut yaw=spawn.value().ok().and_then(|v|v["yaw"].as_f64()).unwrap_or(0.).to_degrees() as f32;ui.horizontal(|ui|{ui.label("Yaw °");changed|=ui.add(egui::DragValue::new(&mut yaw)).changed();});let _=spawn.set_field("yaw",json!(yaw.to_radians()));}
                    if let Some(transform)=edited.components.get_mut(TRANSFORM){let value=transform.value().unwrap();let q: [f32;4]=serde_json::from_value(value["rotation"].clone()).unwrap_or([0.,0.,0.,1.]);let (x,y,z)=Quat::from_array(q).to_euler(glam::EulerRot::XYZ);let mut degrees=[x.to_degrees(),y.to_degrees(),z.to_degrees()];ui.label("Rotation XYZ °");let mut rotated=false;ui.horizontal(|ui|{for angle in &mut degrees{rotated|=ui.add(egui::DragValue::new(angle).speed(0.5)).changed();}});if rotated{let q=Quat::from_euler(glam::EulerRot::XYZ,degrees[0].to_radians(),degrees[1].to_radians(),degrees[2].to_radians());let _=transform.set_field("rotation",json!(q.to_array()));changed=true;}}
                    if changed{self.commit_entity(selection,edited,"Edit properties");}
                    if let Some(route)=entity.components.get(POLYLINE){if let Ok(value)=route.value(){if let Some(points)=value["points"].as_array(){ui.label("Geometric points; traversability not verified");for (i,point) in points.iter().enumerate(){ui.horizontal(|ui|{if ui.selectable_label(selection.point==Some(i),format!("Point {}",i+1)).clicked(){self.selection=Some(Selection{point:Some(i),..selection});}
if ui.small_button("Delete").clicked(){let mut entity=entity.clone();let mut points=points.clone();points.remove(i);let _=entity.components.get_mut(POLYLINE).unwrap().set_field("points",json!(points));self.commit_entity(selection,entity,"Delete route point");self.selection=Some(Selection{point:None,..selection});}
if i>0&&ui.small_button("↑").clicked(){let mut entity=entity.clone();let mut points=points.clone();points.swap(i,i-1);let _=entity.components.get_mut(POLYLINE).unwrap().set_field("points",json!(points));self.commit_entity(selection,entity,"Reorder route point");self.selection=Some(Selection{point:Some(i-1),..selection});}
                        if ui.small_button("Insert after").clicked(){let mut entity=entity.clone();let mut points=points.clone();let position=point["position"].clone();points.insert(i+1,json!({"id":Uuid::new_v4(),"position":position}));let _=entity.components.get_mut(POLYLINE).unwrap().set_field("points",json!(points));self.commit_entity(selection,entity,"Insert route point");self.selection=Some(Selection{point:Some(i+1),..selection});}
                        ui.label(point["position"].to_string());});}}}}
                    for (kind,component) in &entity.components {if kind==rockport_document::PROP{ui.colored_label(egui::Color32::YELLOW,"Original movable prop: temporary runtime physics; effects fidelity incomplete");}else if kind==COLLIDER{ui.colored_label(egui::Color32::YELLOW,"Collider: explicit CARP reference validated on Play");}else if component.version!=1||![TRANSFORM,VISUAL,MARKER,POLYLINE,SPAWN].contains(&kind.as_str()){ui.colored_label(egui::Color32::YELLOW,format!("Preserved opaque: {kind} v{}",component.version));}}
                    ui.horizontal(|ui|{
                        if ui.button("Duplicate").clicked(){match entity.duplicate(){Ok(mut copy)=>{if self.is_testing(){copy.extra.remove("impact_target");}let id=copy.id;let result=self.editor.edit("Duplicate",|d|{d.editable_layer(selection.layer)?.entities.push(copy);Ok(())});if let Err(e)=result{self.message(e);}else{self.selection=Some(Selection{entity:id,point:None,..selection});}},Err(e)=>self.message(e)}}
                        if ui.button("Delete").clicked(){let result=self.editor.edit("Delete",|d|{d.editable_layer(selection.layer)?.entities.retain(|e|e.id!=selection.entity);Ok(())});if let Err(e)=result{self.message(e);}else{self.selection=None;}}
                    });
                });
            }
        });
        egui::TopBottomPanel::bottom("diagnostics").default_height(90.).show(ctx,|ui|{
            ui.label("Rockport original read-only · Colliders validated on Play · Right-drag to look · WASD fly · Q/E down/up · Shift ×8 · F focus · World Y up");
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui,|ui|{for message in &self.messages{ui.label(message);}});
        });
    }

    fn viewport_ui(&mut self, ctx: &egui::Context, playing: bool, racing: bool) {
        self.collision_inspector.panel(ctx, self.session.is_some());
        if self.collision_inspector.enabled {
            if let Some(session) = &self.session {
                egui::Window::new("Original props (read-only)").default_width(560.).show(ctx, |ui| {
                    ui.label("Cone/pylon contact adapter is provisional; original effects are not enabled.");
                    let rows = session.prop_inspection();
                    ui.label(format!("{} GPU-ready original registrations", rows.len()));
                    egui::ScrollArea::vertical().max_height(320.).show(ui, |ui| {
                        for row in rows { ui.label(row); ui.separator(); }
                    });
                });
            }
        }
        if self.collision_inspector.enabled {
            let geometry = self.collision_inspector.geometry || self.collision_inspector.bounds;
            let radius = self.collision_inspector.radius;
            self.collision_inspector.snapshot = if let Some(session) = &self.session {
                session.collision_inspection(geometry, radius)
            } else if geometry {
                self.world
                    .as_ref()
                    .and_then(|w| w.collision_world().ok())
                    .map(|world| {
                        rockport_runtime::collision_inspection::CollisionInspection::geometry(
                            &world, self.eye, radius,
                        )
                    })
                    .unwrap_or_default()
            } else {
                Default::default()
            };
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            let response = ui.add(
                egui::Image::new((self.viewport.id, ui.available_size()))
                    .sense(egui::Sense::click_and_drag()),
            );
            self.rect = response.rect;
            if response.clicked() || response.secondary_clicked() {
                self.viewport_focus = true;
                ctx.memory_mut(|m| {
                    if let Some(id) = m.focused() {
                        m.surrender_focus(id);
                    }
                });
            }
            if !playing {
                if self.drag.is_none() && response.dragged_by(egui::PointerButton::Secondary) {
                    let delta = ctx.input(|i| i.pointer.delta());
                    self.yaw += delta.x * 0.004;
                    self.pitch = (self.pitch - delta.y * 0.004).clamp(-1.5, 1.5);
                }
                let matrix =
                    Mat4::from_cols_array_2d(&self.renderer.view_projection(self.viewport.size));
                if racing {
                    self.paint_race_route(ui, matrix);
                } else if !self.is_testing() {
                    self.navigation_overlay.paint(ui, self.rect, matrix);
                }
                let gizmo_used = racing || self.draw_overlays(ui, matrix);
                if response.clicked() && !gizmo_used {
                    if let Some(mouse) = response.interact_pointer_pos() {
                        let ndc = Vec3::new(
                            (mouse.x - self.rect.left()) / self.rect.width() * 2. - 1.,
                            1. - (mouse.y - self.rect.top()) / self.rect.height() * 2.,
                            1.,
                        );
                        let inv = matrix.inverse();
                        let far = inv.project_point3(ndc);
                        let direction = (far - self.eye).normalize_or_zero();
                        let original = self
                            .world
                            .as_ref()
                            .and_then(|w| w.pick(self.eye, direction));
                        if self.tool == Tool::Select
                            || self.tool == Tool::Translate
                            || self.tool == Tool::Rotate
                        {
                            self.select_ray(direction, original);
                        } else if let Some(hit) = original {
                            self.create_at(hit.position);
                        } else {
                            self.message("No visible geometry hit; no point was created");
                        }
                    }
                }
            }
            self.collision_inspector.paint(
                ui,
                Mat4::from_cols_array_2d(&self.renderer.view_projection(self.viewport.size)),
                self.rect,
            );
            if playing {
                let matrix = Mat4::from_cols_array_2d(&self.renderer.view_projection(self.viewport.size));
                if racing {
                    if self.race.telemetry {
                        self.paint_race_route(ui, matrix);
                    }
                } else {
                    self.paint_civilian_trajectory(ui, matrix);
                }
                if let Some(status) = self.session.as_ref().filter(|_| !racing).and_then(RuntimeSession::ambient_police_status)
                    .filter(|s| s.phase == rockport_runtime::police_spawn::Phase::Pursuing || s.player_damage >= 1.)
                {
                    let message = if status.player_damage >= 1. {
                        "Wrecked".to_owned()
                    } else if status.player_damage > 0. {
                        let percent = (status.player_damage * 100.).round().clamp(1., 99.);
                        format!("Police pursuit   ·   Damage {percent:.0}%")
                    } else {
                        "Police pursuit".to_owned()
                    };
                    ui.painter().text(
                        self.rect.center_top() + egui::vec2(0., 18.),
                        egui::Align2::CENTER_TOP,
                        message,
                        egui::FontId::proportional(20.),
                        egui::Color32::LIGHT_RED,
                    );
                }
            }
        });
        graphics_panel::show(
            ctx,
            &mut self.graphics_open,
            &self.renderer,
            &mut self.environment,
            &self.root,
        );
        self.dialogs(ctx);
        if ctx.wants_keyboard_input() {
            self.input.clear();
        }
    }
    fn select_ray(&mut self, direction: Vec3, original: Option<rockport_world::picking::PickHit>) {
        let mut nearest = original.as_ref().map_or(f32::INFINITY, |h| h.distance);
        let mut selected = None;
        for layer in self.editor.document().layers.values().filter(|l| l.visible) {
            for entity in &layer.entities {
                if let Some(scene) = self
                    .catalog
                    .as_ref()
                    .and_then(|catalog| project::entity_scene(entity, catalog).ok().flatten())
                {
                    for mesh in scene.meshes {
                        for ids in mesh.indices.chunks_exact(3) {
                            let triangle = [
                                Vec3::from(mesh.vertices[ids[0] as usize].position),
                                Vec3::from(mesh.vertices[ids[1] as usize].position),
                                Vec3::from(mesh.vertices[ids[2] as usize].position),
                            ];
                            if let Some(distance) =
                                rockport_world::picking::ray_triangle(self.eye, direction, triangle)
                            {
                                if distance < nearest {
                                    nearest = distance;
                                    selected = Some(Selection {
                                        layer: layer.id,
                                        entity: entity.id,
                                        point: None,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
        self.selection = selected;
        self.original = if selected.is_none() {
            original.map(|h|format!("package={} scene={} placement={}\n{}\nGeometric hit {:?}; not a collision validation",h.package,h.scene,h.placement,h.name,h.position))
        } else {
            None
        };
    }
    fn project_point(&self, matrix: Mat4, position: Vec3) -> Option<egui::Pos2> {
        let clip = matrix * position.extend(1.);
        if clip.w <= 0. {
            return None;
        }
        let p = clip.truncate() / clip.w;
        Some(egui::pos2(
            self.rect.left() + (p.x + 1.) * 0.5 * self.rect.width(),
            self.rect.top() + (1. - p.y) * 0.5 * self.rect.height(),
        ))
    }
    fn draw_overlays(&mut self, ui: &mut egui::Ui, matrix: Mat4) -> bool {
        let mut doc = self.editor.document().clone();
        if let Some(drag) = &self.drag {
            if let Some(entity) = doc.layers.get_mut(&drag.selection.layer).and_then(|l| {
                l.entities
                    .iter_mut()
                    .find(|e| e.id == drag.selection.entity)
            }) {
                *entity = drag.preview.clone();
            }
        }
        let mut used = false;
        for layer in doc.layers.values().filter(|l| l.visible) {
            for entity in &layer.entities {
                let points = if let Some(route) = entity.components.get(POLYLINE) {
                    route
                        .value()
                        .ok()
                        .and_then(|v| v["points"].as_array().cloned())
                        .unwrap_or_default()
                        .iter()
                        .filter_map(|p| {
                            serde_json::from_value::<[f32; 3]>(p["position"].clone())
                                .ok()
                                .map(Vec3::from)
                        })
                        .collect::<Vec<_>>()
                } else if entity.components.contains_key(MARKER)
                    || entity.components.contains_key(SPAWN)
                    || (self.is_testing()
                        && Vec3::from(entity.position()).distance(self.eye) < 90.
                        && (entity.components.contains_key(VISUAL)
                            || entity.components.contains_key(PROP)))
                {
                    vec![entity.position().into()]
                } else {
                    Vec::new()
                };
                for pair in points.windows(2) {
                    if let (Some(a), Some(b)) = (
                        self.project_point(matrix, pair[0]),
                        self.project_point(matrix, pair[1]),
                    ) {
                        ui.painter()
                            .line_segment([a, b], egui::Stroke::new(2., egui::Color32::GOLD));
                    }
                }
                for (index, point) in points.iter().enumerate() {
                    if let Some(screen) = self.project_point(matrix, *point) {
                        ui.painter().circle_filled(screen, 5., egui::Color32::GOLD);
                        if self.is_testing() {
                            ui.painter().with_clip_rect(self.rect).text(
                                screen + egui::vec2(8., -5.),
                                egui::Align2::LEFT_BOTTOM,
                                &entity.name,
                                egui::FontId::proportional(12.),
                                egui::Color32::WHITE,
                            );
                        }
                        let hit = ui.interact(
                            egui::Rect::from_center_size(screen, egui::vec2(14., 14.)),
                            egui::Id::new((entity.id, index)),
                            egui::Sense::click(),
                        );
                        if hit.clicked() {
                            self.selection = Some(Selection {
                                layer: layer.id,
                                entity: entity.id,
                                point: entity.components.contains_key(POLYLINE).then_some(index),
                            });
                            used = true;
                        }
                    }
                }
            }
        }
        let Some(selection) = self.selection else {
            return used;
        };
        let Some(entity) = self.selected_entity().cloned() else {
            return used;
        };
        if doc.layers[&selection.layer].locked
            || !doc.layers[&selection.layer].visible
            || ![Tool::Select, Tool::Translate, Tool::Rotate].contains(&self.tool)
        {
            return used;
        }
        if entity.components.iter().any(|(kind, c)| {
            [TRANSFORM, SPAWN, POLYLINE].contains(&kind.as_str()) && c.version != 1
        }) {
            return used;
        }
        let rotate = self.tool == Tool::Rotate;
        let allowed = std::array::from_fn(|i| {
            !rotate
                || (selection.point.is_none() && (!entity.components.contains_key(SPAWN) || i == 1))
        });
        let position = Self::point_position(&entity, selection.point);
        let Some(geometry) = gizmo::Geometry::new(matrix, self.rect, position, rotate) else {
            return used;
        };
        let mouse = ui.input(|i| i.pointer.interact_pos());
        let hovered = mouse
            .filter(|p| self.rect.contains(*p))
            .and_then(|p| geometry.hit(p, allowed));
        let active = self.drag.as_ref().map(|d| d.axis);
        geometry.paint(
            &ui.painter().with_clip_rect(self.rect),
            allowed,
            active.or(hovered),
        );
        if let Some(axis) = active.or(hovered) {
            used = true;
            let rect = if active.is_some() {
                self.rect
            } else {
                egui::Rect::from_center_size(mouse.unwrap(), egui::vec2(20., 20.))
            };
            let response = ui.interact(
                rect,
                egui::Id::new(("transform-handle", selection.entity, axis)),
                egui::Sense::drag(),
            );
            if self.drag.is_none()
                && response.is_pointer_button_down_on()
                && ui.input(|i| i.pointer.primary_down())
            {
                self.viewport_focus = true;
                ui.ctx().memory_mut(|m| {
                    if let Some(id) = m.focused() {
                        m.surrender_focus(id);
                    }
                });
                let pointer = ui.input(|i| i.pointer.press_origin()).or(mouse).unwrap();
                self.drag = Some(Drag {
                    selection,
                    before: entity.clone(),
                    preview: entity.clone(),
                    axis,
                    pointer,
                    last_angle: geometry.angle(axis, pointer),
                    angle: 0.,
                    geometry: geometry.clone(),
                });
            }
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.drag = None;
            return true;
        }
        if let (Some(drag), Some(pointer)) = (&mut self.drag, mouse) {
            used = true;
            if let Err(error) = drag.update(pointer) {
                self.message(error);
            }
        }
        if ui.input(|i| i.pointer.button_released(egui::PointerButton::Primary)) {
            if let Some(drag) = self.drag.take() {
                if let Err(error) = drag.commit(&mut self.editor) {
                    self.message(error);
                }
                used = true;
            }
        }
        used
    }
    fn dialogs(&mut self, ctx: &egui::Context) {
        let playing = self.session.is_some() || self.prepared.is_some() || self.preparing.is_some();
        if self.career.is_none() {
            self.testing_panel(ctx, playing);
            self.pursuit_panel(ctx, playing);
            self.civilian_play_panel(ctx);
            self.population_panel(ctx, playing);
            if !playing {
                self.traffic_panel(ctx);
            }
        }
        if self.path_dialog && !playing {
            egui::Window::new(if self.open_requested {
                "Open project directory"
            } else {
                "Save As new project directory"
            })
            .collapsible(false)
            .show(ctx, |ui| {
                ui.text_edit_singleline(&mut self.path_text);
                if (self.open_requested || self.new_requested) && self.dirty() {
                    ui.colored_label(
                        egui::Color32::YELLOW,
                        "Opening discards unsaved edits. Save or cancel if you need them.",
                    );
                }
                if ui
                    .button(if self.open_requested {
                        "Open and discard current edits"
                    } else {
                        "Save new copy"
                    })
                    .clicked()
                {
                    let path = PathBuf::from(self.path_text.trim());
                    let result = if self.open_requested {
                        Store::open(&path, &self.root)
                    } else if self.new_requested {
                        let mut document = Document::default();
                        document.add_layer("Main");
                        Store::save_as(&path, &self.root, &document)
                    } else {
                        Store::save_as(&path, &self.root, self.editor.document())
                    };
                    match result {
                        Ok((store, doc)) => {
                            let recovery_result = if !self.open_requested && !self.new_requested {
                                self.recovery.resolve_saved_copy(
                                    &store,
                                    &doc,
                                    self.editor.document(),
                                )
                            } else {
                                Ok(())
                            };
                            if let Err(error) = recovery_result {
                                self.message(format!("Recovery status update failed: {error}"));
                            }
                            self.pending_testing_scene = false;
                            if self
                                .loading_edit_scene
                                .as_ref()
                                .is_some_and(|load| load.switch_to.is_some())
                            {
                                self.loading_edit_scene = None;
                            }
                            let old_kind = self.editor.document().scene_kind();
                            let kind = doc.scene_kind().unwrap_or(SceneKind::Rockport);
                            if old_kind != doc.scene_kind() {
                                match Self::install_edit_scene(&self.root, &mut self.renderer, kind)
                                {
                                    Ok((world, traffic)) => {
                                        self.loading_edit_scene = None;
                                        self.world = world;
                                        self.testing.traffic = traffic;
                                        self.scene_presented = false;
                                        self.eye = testing_ui::default_eye(kind);
                                        self.original = None;
                                    }
                                    Err(e) => {
                                        self.message(e);
                                        return;
                                    }
                                }
                            }
                            self.layer = doc.project.layers.first().map(|l| l.id);
                            self.selection = None;
                            if let Err(error) = self.recovery.remember(&store) {
                                self.message(format!(
                                    "Recovery project registration failed: {error}"
                                ));
                            }
                            self.store = Some(store);
                            self.editor = EditorDocument::new(doc).unwrap();
                            self.visuals = LayerVisuals::default();
                            self.path_dialog = false;
                            self.new_requested = false;
                        }
                        Err(e) => self.message(e),
                    }
                }
                if ui.button("Cancel").clicked() {
                    self.path_dialog = false;
                }
            });
        }
        if self.close_dialog {
            egui::Window::new("Unsaved changes")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("Save before closing?");
                    if let Some(kind) = self.dirty_inactive_scene() {
                        ui.label("The other scene also has unsaved changes.");
                        if ui
                            .add_enabled(!playing, egui::Button::new("Switch to other scene"))
                            .clicked()
                        {
                            self.close_dialog = false;
                            self.action = Some(Action::SwitchScene(kind));
                        }
                    }
                    if ui.button("Save All").clicked() {
                        self.save();
                        if !self.dirty() && self.dirty_inactive_scene().is_none() {
                            self.exit = true;
                        }
                    }
                    if ui.button("Close without saving official files").clicked() {
                        match self.snapshot_dirty_scenes() {
                            Ok(()) => self.exit = true,
                            Err(error) => {
                                self.message(format!("Could not preserve recovery: {error}"))
                            }
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        self.close_dialog = false;
                    }
                });
        }
        if self.preparing.is_some() {
            egui::Window::new("Preparing Play")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.label("Loading and validating original assets; simulation time is stopped.");
                    if ui.button("Cancel preparation").clicked() {
                        self.action = Some(Action::CancelPlay);
                    }
                });
        }
        if let Some(prepared) = &self.prepared {
            let diagnostics = prepared.diagnostics.clone();
            egui::Window::new("Play validation")
                .collapsible(false)
                .show(ctx, |ui| {
                    for d in diagnostics {
                        ui.label(format!("{}: {}", d.code, d.message));
                    }
                    if self.career.is_none() && prepared.requested_spawn.is_some()
                        && ui
                            .button("Apply admitted position to spawn and revalidate")
                            .clicked()
                    {
                        self.action = Some(Action::ApplySpawn);
                    }
                    if ui.button("Accept for this session").clicked() {
                        self.action = Some(Action::AcceptPlay);
                    }
                    if ui.button("Cancel").clicked() {
                        self.action = Some(Action::CancelPlay);
                    }
                });
        }
        if !playing {
            self.recovery_dialogs(ctx);
        }
        if !self.external.is_empty() && !playing {
            let changes = self.external.clone();
            egui::Window::new("External modifications").show(ctx, |ui| {
                for path in &changes {
                    ui.label(path);
                }
                if ui.button("Save As…").clicked() {
                    self.path_dialog = true;
                    self.open_requested = false;
                    self.external.clear();
                }
                if ui.button("Confirm overwrite observed revisions").clicked() {
                    if let Some(store) = &mut self.store {
                        let errors: Vec<_> = changes
                            .iter()
                            .filter_map(|p| store.accept_external_revision(p).err())
                            .collect();
                        for e in errors {
                            self.message(e);
                        }
                    }
                    self.external.clear();
                }
                if ui.button("Reload (discard edits)").clicked() {
                    if let Some(directory) = self.store.as_ref().map(|s| s.directory.clone()) {
                        self.store = None;
                        match Store::open(&directory, &self.root) {
                            Ok((store, doc)) => {
                                let old_kind = self.editor.document().scene_kind();
                                let kind = doc.scene_kind().unwrap_or(SceneKind::Rockport);
                                if old_kind != doc.scene_kind() {
                                    match Self::install_edit_scene(
                                        &self.root,
                                        &mut self.renderer,
                                        kind,
                                    ) {
                                        Ok((world, traffic)) => {
                                            self.loading_edit_scene = None;
                                            self.world = world;
                                            self.testing.traffic = traffic;
                                            self.scene_presented = false;
                                            self.eye = testing_ui::default_eye(kind);
                                            self.original = None;
                                        }
                                        Err(e) => {
                                            self.message(e);
                                            return;
                                        }
                                    }
                                }
                                self.pending_testing_scene = false;
                                if self
                                    .loading_edit_scene
                                    .as_ref()
                                    .is_some_and(|load| load.switch_to.is_some())
                                {
                                    self.loading_edit_scene = None;
                                }
                                self.editor = EditorDocument::new(doc).unwrap();
                                self.store = Some(store);
                                self.selection = None;
                                self.visuals = LayerVisuals::default();
                            }
                            Err(e) => self.message(e),
                        }
                    }
                    self.external.clear();
                }
            });
        }
    }
    fn action(&mut self) -> Result<u32> {
        let Some(action) = self.action.take() else {
            return Ok(0);
        };
        self.input.clear();
        self.clock.reset();
        match action {
            Action::SwitchScene(kind) => self.switch_scene(kind)?,
            Action::Play => {
                self.drag = None;
                let mut document = self.editor.document().clone();
                use rockport_runtime::traffic_population::FIELD;
                let automatic = std::mem::take(&mut self.testing.play_automatic_traffic);
                if let Some(career) = &self.career {
                    document = career.document()?;
                } else if document.scene_kind() == Some(SceneKind::RaceTestingGrounds) {
                    self.race.apply(&mut document)?;
                } else if document.scene_kind() == Some(SceneKind::PursuitTestingGrounds) {
                    use rockport_runtime::pursuit_grounds::FIELD;
                    use rockport_assets::vehicles::POLICE;
                    document.project.extra.insert(FIELD.into(), json!(POLICE[self.testing.pursuit_unit].name));
                    let field = rockport_runtime::police_driving::FIELD;
                    match self.testing.play_police_scenario.take() {
                        Some(true) => {
                            if let Some(density) = self.testing.police_density {
                                document.project.extra.insert(
                                    rockport_runtime::traffic_population::FIELD.into(),
                                    json!({"density": density, "enabled": true}),
                                );
                            }
                            document.project.extra.insert(field.into(), json!({
                                "lane": self.testing.police_lane,
                                "speed_kmh": self.testing.police_speed,
                                "tactic": self.testing.police_tactic,
                                "initial_heat": (self.testing.police_heat > 0).then_some(self.testing.police_heat),
                                "heat_factor_index": self.testing.heat_factor_index,
                                "units": self.testing.police_fleet,
                                "traffic": self.testing.police_traffic,
                                "civilian_target": self.testing.police_target_vehicle.map(|vehicle| json!({
                                    "vehicle": vehicle, "goal": self.testing.police_target_goal,
                                })),
                            }));
                        }
                        Some(false) => {
                            document.project.extra.remove(field);
                        }
                        None => {}
                    }
                } else if automatic {
                    use rockport_runtime::traffic_grounds::{DRIVE_FIELD, SCENARIO_FIELD};
                    document.project.extra.entry(FIELD.into())
                        .or_insert_with(|| json!(rockport_runtime::traffic_population::Settings::default()));
                    document.project.extra.remove(DRIVE_FIELD);
                    document.project.extra.remove(SCENARIO_FIELD);
                } else if document.scene_kind() == Some(SceneKind::TrafficTestingGrounds) {
                    document.project.extra.remove(FIELD);
                    let name = self.traffic_target().ok_or("Select a civilian collision target")?;
                    document.project.extra.insert(
                        rockport_runtime::traffic_grounds::TARGET_FIELD.into(),
                        json!(name),
                    );
                    use rockport_runtime::traffic_grounds::{DRIVE_FIELD, SCENARIO_FIELD};
                    if let Some((vehicle, start, goal)) = self.testing.traffic_effect_preview.take() {
                        document.project.extra.remove(DRIVE_FIELD);
                        document.project.extra.insert(SCENARIO_FIELD.into(), json!([
                            { "vehicle": vehicle, "start": start, "goal": goal, "stationary": true }
                        ]));
                        document.project.extra.insert(
                            rockport_runtime::traffic_grounds::SCENARIO_SPEED_FIELD.into(), json!(0.),
                        );
                    } else if std::mem::take(&mut self.testing.play_traffic_scenario) {
                        document.project.extra.remove(DRIVE_FIELD);
                        let cars: Vec<_> = self.testing.traffic_scenario.iter().map(|&(vehicle, start, goal, offset, stationary, setup)| {
                            json!({ "vehicle": vehicle, "start": start, "goal": goal, "offset": offset, "stationary": stationary, "speed_kmh": setup.speed_kmh, "heading_degrees": setup.heading_degrees, "lateral_offset_m": setup.lateral_offset_m, "mass_kg": setup.mass_kg })
                        }).collect();
                        document.project.extra.insert(SCENARIO_FIELD.into(), json!(cars));
                        document.project.extra.insert(
                            rockport_runtime::traffic_grounds::SCENARIO_SPEED_FIELD.into(),
                            json!(self.testing.traffic_bmw_speed),
                        );
                    } else if let Some((start, goal, autonomous)) = self.testing.traffic_drive.take() {
                        document.project.extra.remove(SCENARIO_FIELD);
                        document.project.extra.insert(
                            rockport_runtime::traffic_grounds::DRIVE_FIELD.into(),
                            json!({ "start": start, "goal": goal, "autonomous": autonomous }),
                        );
                    } else if std::mem::take(&mut self.testing.traffic_parked) {
                        document.project.extra.remove(SCENARIO_FIELD);
                        document.project.extra.remove(rockport_runtime::traffic_grounds::DRIVE_FIELD);
                    }
                }
                let root = self.root.clone();
                let cache = self.catalog_cache.clone();
                let catalog = self.catalog.clone();
                let (sender, receiver) = std::sync::mpsc::channel();
                std::thread::Builder::new()
                    .name("rockport-prepare".into())
                    .spawn(move || {
                        let _span = profile::span("editor.play_prepare");
                        let result = (|| {
                            let catalog = match catalog {
                                Some(catalog) => catalog,
                                None if has_authored_visuals(&document) => cache.load(&root)?,
                                None => Arc::new(Catalog {
                                    entries: Vec::new(),
                                }),
                            };
                            project::prepare_transfer(&root, &document, &catalog)
                        })();
                        // Cancel drops the receiver. Late results drop their own resources.
                        let _ = sender.send(result);
                    })
                    .map_err(|e| e.to_string())?;
                self.preparing = Some(receiver);
                self.editor.freeze(true);
            }
            Action::ApplySpawn => {
                let position = self
                    .prepared
                    .as_ref()
                    .ok_or("no prepared session")?
                    .actual_spawn;
                self.prepared = None;
                self.editor.freeze(false);
                self.editor.edit("Apply validated spawn height", |doc| {
                    for layer in doc.layers.values_mut().filter(|l| l.include_in_play) {
                        for entity in &mut layer.entities {
                            if let Some(spawn) = entity.components.get_mut(SPAWN) {
                                if layer.locked {
                                    return Err(
                                        "Unlock spawn layer before applying adjustment".into()
                                    );
                                }
                                spawn.set_field("position", json!(position))?;
                            }
                        }
                    }
                    Ok(())
                })?;
                self.action = Some(Action::Play);
            }
            Action::AcceptPlay => self.start_play()?,
            Action::CancelPlay => {
                if let Some(c) = &mut self.career { c.cancel(); }
                self.preparing = None;
                self.prepared = None;
                self.editor.freeze(false);
            }
            Action::Pause => {
                if let Some(s) = &mut self.session {
                    s.pause();
                }
            }
            Action::Resume => {
                if let Some(s) = &mut self.session {
                    s.resume();
                }
            }
            Action::RestartRace => {
                if let Some(session) = &mut self.session {
                    session.pause();
                    session.reset_race();
                    session.resume();
                    self.viewport_focus = true;
                }
            }
            Action::Step => {
                if let Some(s) = &mut self.session {
                    s.step_once()?;
                    return Ok(1);
                }
            }
            Action::Stop | Action::RestartImpact => {
                self.preparing = None;
                self.session = None;
                self.prepared = None;
                self.editor.freeze(false);
                let kind = self
                    .editor
                    .document()
                    .scene_kind()
                    .unwrap_or(SceneKind::Rockport);
                self.renderer
                    .replace_scene(Scene { meshes: Vec::new() })
                    .map_err(|error| error.to_string())?;
                self.world = None;
                self.scene_presented = false;
                self.loading_edit_scene =
                    Some(EditSceneLoad::start(self.root.clone(), kind, None)?);
                self.visuals = LayerVisuals::default();
                if matches!(action, Action::RestartImpact) {
                    self.action = Some(Action::Play);
                }
            }
        }
        Ok(0)
    }
    fn start_play(&mut self) -> Result<()> {
        let _span = profile::span("editor.play_activate");
        let Some(mut prepared) = self.prepared.take() else {
            return Err("no prepared session".into());
        };
        self.renderer
            .replace_scene(prepared.scene)
            .map_err(|e| e.to_string())?;
        if let Err(e) = prepared
            .driver
            .enable_audio_with_master(&self.root, self.audio_settings.master.clone())
        {
            self.message(format!("Audio unavailable: {e}"));
        }
        let mut session = RuntimeSession::new(prepared.driver, &prepared.document)?;
        if let Some(c) = &mut self.career { c.start(&mut session)?; }
        if self.career.is_some() || prepared.document.scene_kind() == Some(SceneKind::RaceTestingGrounds) {
            self.viewport_focus = true;
            self.context.memory_mut(|m| {
                if let Some(id) = m.focused() {
                    m.surrender_focus(id);
                }
            });
        }
        self.renderer
            .set_hud(session.hud_assets())
            .map_err(|e| e.to_string())?;
        self.loading_edit_scene = None;
        self.pending_testing_scene = false;
        self.world = None;
        self.session = Some(session);
        self.editor.freeze(true);
        self.visuals = LayerVisuals::default();
        self.clock.reset();
        Ok(())
    }
    fn navigate_sector(&mut self, id: u32) -> Result<()> {
        let world = self.world.as_mut().ok_or("navigation requires Edit Mode")?;
        let center = world
            .navigate_to(id)
            .ok_or("Sector is not in the original registry")?;
        let height = world
            .registry()
            .iter()
            .filter(|s| {
                let c = (Vec3::from_array(s.bounds_min) + Vec3::from_array(s.bounds_max)) * 0.5;
                Vec3::new(c.x - center.x, 0., c.z - center.z).length() < 180. || s.id == id
            })
            .map(|s| s.bounds_max[1])
            .fold(center.y, f32::max)
            + 100.;
        self.eye = Vec3::new(center.x, height, center.z + 100.);
        self.yaw = 0.;
        self.pitch = (center.y - height).atan2(100.);
        Ok(())
    }
    fn start_coverage(&mut self, dir: PathBuf) -> Result<()> {
        rockport_document::storage::check_destination(&dir, &self.root)?;
        if dir.exists() {
            return Err("coverage output must be new".into());
        }
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let layer = self.layer.ok_or("no layer")?;
        let mut entity = Entity::new("H8 transform fixture");
        entity.components.insert(
            TRANSFORM.into(),
            Component::new(json!({"position":[373.,168.,-2468.],"rotation":[0.,0.,0.,1.]})),
        );
        entity.components.insert(
            MARKER.into(),
            Component::new(json!({"description":"automated GPU validation"})),
        );
        let id = entity.id;
        self.editor.edit("Add H8 test fixture", |doc| {
            doc.editable_layer(layer)?.entities.push(entity);
            Ok(())
        })?;
        self.selection = Some(Selection {
            layer,
            entity: id,
            point: None,
        });
        self.tool = Tool::Translate;
        let registry = self.world.as_ref().unwrap().registry();
        let center = |s: &rockport_assets::sector::SectorInfo| {
            (Vec3::from_array(s.bounds_min) + Vec3::from_array(s.bounds_max)) * 0.5
        };
        let mut targets = vec![141];
        for _ in 0..3 {
            let next = registry
                .iter()
                .filter(|s| {
                    !targets.contains(&s.id)
                        && (Vec3::from_array(s.bounds_max) - Vec3::from_array(s.bounds_min))
                            .max_element()
                            < 350.
                })
                .max_by(|a, b| {
                    let score = |s: &rockport_assets::sector::SectorInfo| {
                        targets
                            .iter()
                            .filter_map(|id| registry.iter().find(|s| s.id == *id))
                            .map(|t| center(t).distance_squared(center(s)))
                            .fold(f32::INFINITY, f32::min)
                    };
                    score(a).total_cmp(&score(b))
                })
                .ok_or("insufficient registry")?;
            targets.push(next.id);
        }
        targets.push(141);
        let rows: Vec<_> = registry
            .iter()
            .map(|s| json!({"id":s.id,"min":s.bounds_min,"max":s.bounds_max}))
            .collect();
        std::fs::write(
            dir.join("registry.json"),
            serde_json::to_vec_pretty(
                &json!({"registered":rows.len(),"targets":targets,"sectors":rows}),
            )
            .unwrap(),
        )
        .map_err(|e| e.to_string())?;
        self.world.as_mut().unwrap().navigate_to(141);
        self.coverage = Some(Coverage {
            capture_pose: None,
            travel: None,
            dir,
            targets,
            index: 0,
            started: Instant::now(),
            rows: Vec::new(),
            document: self.editor.document().bytes(),
        });
        Ok(())
    }
    fn start_tunnel_capture(
        &mut self,
        dir: PathBuf,
        sector: u32,
        away: u32,
        eye: Vec3,
        yaw: f32,
    ) -> Result<()> {
        rockport_document::storage::check_destination(&dir, &self.root)?;
        if dir.exists() {
            return Err("tunnel capture output must be new".into());
        }
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        self.world
            .as_mut()
            .unwrap()
            .navigate_to(sector)
            .ok_or("unknown capture sector")?;
        self.eye = eye;
        self.yaw = yaw;
        self.pitch = 0.;
        self.coverage = Some(Coverage {
            capture_pose: Some((sector, eye, yaw)),
            travel: None,
            dir,
            targets: vec![sector, away, sector],
            index: 0,
            started: Instant::now(),
            rows: Vec::new(),
            document: self.editor.document().bytes(),
        });
        Ok(())
    }
    fn capture_overlays(
        &self,
        dir: &std::path::Path,
        navigation: Option<&std::path::Path>,
    ) -> std::result::Result<(), Box<dyn std::error::Error>> {
        let size = self.viewport.size;
        let matrix = Mat4::from_cols_array_2d(&self.renderer.view_projection(size));
        let rect =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size[0] as f32, size[1] as f32));
        let origin = Vec3::new(373., 168., -2468.);
        let captures = if navigation.is_some() {
            vec![("navigation", false, false, None)]
        } else if self.collision_inspector.enabled {
            vec![("collision-inspection", false, false, None)]
        } else {
            vec![
                ("before-reference", false, true, None),
                ("after-translation", false, false, None),
                ("after-rotation", true, false, None),
                ("after-hover", false, false, Some(0)),
            ]
        };
        for (name, rotate, reference, highlight) in captures {
            let snapshot = if name == "collision-inspection" {
                self.world
                    .as_ref()
                    .and_then(|w| w.collision_world().ok())
                    .map(|world| {
                        rockport_runtime::collision_inspection::CollisionInspection::geometry(
                            &world,
                            self.eye,
                            self.collision_inspector.radius,
                        )
                    })
                    .unwrap_or_default()
            } else {
                Default::default()
            };
            let mut inspection = collision_inspection::Inspector::for_capture(snapshot);
            let context = egui::Context::default();
            let mut renderer =
                egui_wgpu::Renderer::new(self.renderer.device(), self.renderer.format(), None, 1);
            let id = renderer.register_native_texture(
                self.renderer.device(),
                &self.viewport.view,
                wgpu::FilterMode::Linear,
            );
            if name == "collision-inspection" {
                // egui measures a new window on its first frame; warm that
                // layout and upload its fonts before taking the visible frame.
                let warmup = context.run(
                    egui::RawInput {
                        screen_rect: Some(rect),
                        ..Default::default()
                    },
                    |ctx| inspection.panel(ctx, false),
                );
                for (id, delta) in warmup.textures_delta.set {
                    renderer.update_texture(
                        self.renderer.device(),
                        self.renderer.queue(),
                        id,
                        &delta,
                    );
                }
            }
            let output = context.run(
                egui::RawInput {
                    screen_rect: Some(rect),
                    ..Default::default()
                },
                |ctx| {
                    if matches!(name, "collision-inspection" | "navigation") {
                        egui::CentralPanel::default()
                            .frame(egui::Frame::none())
                            .show(ctx, |ui| {
                                ui.painter().image(
                                    id,
                                    rect,
                                    egui::Rect::from_min_max(
                                        egui::pos2(0., 0.),
                                        egui::pos2(1., 1.),
                                    ),
                                    egui::Color32::WHITE,
                                );
                                if name == "navigation" {
                                    self.navigation_overlay.paint(ui, rect, matrix);
                                } else {
                                    inspection.paint(ui, matrix, rect);
                                }
                            });
                        if name == "collision-inspection" {
                            inspection.panel(ctx, false);
                        }
                        return;
                    }
                    let painter = ctx.layer_painter(egui::LayerId::new(
                        egui::Order::Foreground,
                        egui::Id::new("capture"),
                    ));
                    painter.image(
                        id,
                        rect,
                        egui::Rect::from_min_max(egui::pos2(0., 0.), egui::pos2(1., 1.)),
                        egui::Color32::WHITE,
                    );
                    if reference {
                        if let Some(center) = gizmo::project(matrix, rect, origin) {
                            for (axis, color) in [
                                (Vec3::X, egui::Color32::RED),
                                (Vec3::Y, egui::Color32::GREEN),
                                (Vec3::Z, egui::Color32::LIGHT_BLUE),
                            ] {
                                if let Some(end) = gizmo::project(matrix, rect, origin + axis * 5.)
                                {
                                    painter
                                        .line_segment([center, end], egui::Stroke::new(3., color));
                                    painter.circle_filled(end, 6., color);
                                }
                            }
                        }
                    } else if let Some(geometry) =
                        gizmo::Geometry::new(matrix, rect, origin, rotate)
                    {
                        geometry.paint(&painter, [true; 3], highlight);
                    }
                },
            );
            for (id, delta) in output.textures_delta.set {
                renderer.update_texture(self.renderer.device(), self.renderer.queue(), id, &delta);
            }
            let jobs = context.tessellate(output.shapes, 1.);
            let screen = egui_wgpu::ScreenDescriptor {
                size_in_pixels: size,
                pixels_per_point: 1.,
            };
            let texture = self
                .renderer
                .device()
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("gizmo validation"),
                    size: wgpu::Extent3d {
                        width: size[0],
                        height: size[1],
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.renderer.format(),
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                    view_formats: &[],
                });
            let view = texture.create_view(&Default::default());
            let mut encoder = self
                .renderer
                .device()
                .create_command_encoder(&Default::default());
            let buffers = renderer.update_buffers(
                self.renderer.device(),
                self.renderer.queue(),
                &mut encoder,
                &jobs,
                &screen,
            );
            {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("gizmo comparison"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                renderer.render(&mut pass, &jobs, &screen);
            }
            self.renderer
                .queue()
                .submit(buffers.into_iter().chain(Some(encoder.finish())));
            let default_path = dir.join(format!("gizmo-{name}.png"));
            self.renderer.capture_texture(&texture, navigation.unwrap_or(&default_path))?;
        }
        Ok(())
    }
    fn coverage_tick(&mut self) -> std::result::Result<(), Box<dyn std::error::Error>> {
        let Some(mut c) = self.coverage.take() else {
            return Ok(());
        };
        let world = self
            .world
            .as_ref()
            .ok_or("coverage entered Play unexpectedly")?;
        let target = c.targets[c.index];
        if let Some((from, to, start)) = c.travel {
            let t = (start.elapsed().as_secs_f32() / 8.).min(1.);
            self.eye = from.lerp(to, t);
            if t < 1. {
                self.coverage = Some(c);
                return Ok(());
            }
            c.travel = None;
            c.started = Instant::now();
            self.world.as_mut().unwrap().navigate_to(target);
            self.coverage = Some(c);
            return Ok(());
        }
        if c.started.elapsed() > Duration::from_secs(150) {
            return Err(format!(
                "coverage timeout {target}: resident={} pending={:?} error={:?}",
                world.resident.len(),
                world.pending_id(),
                world.error
            )
            .into());
        }
        if world.ready()
            && world.visually_ready(target)
            && !self.renderer.has_pending_uploads()
            && c.started.elapsed() > Duration::from_secs(3)
        {
            if c.index == 0 && (c.capture_pose.is_none() || self.collision_inspector.enabled) {
                self.capture_overlays(&c.dir, None)?;
            }
            self.renderer.capture_texture(
                &self.viewport.texture,
                &c.dir.join(format!("edit-{}-sector-{target}.png", c.index)),
            )?;
            let mut row = json!({"sector":target,"eye":self.eye.to_array(),"registered":world.registry().len(),"resident":world.resident.len(),"resident_sectors":world.resident.keys().copied().collect::<Vec<_>>(),"bytes":world.resident_bytes(),"loads":world.loads,"unloads":world.unloads,"failed":world.failed_ids(),"diagnostic":world.error.as_deref(),"arrival":if c.index==2 && c.capture_pose.is_none() {"continuous 8-second flight"}else{"direct relocation"},"seconds":c.started.elapsed().as_secs_f32()});
            row["view_projection"] = json!(self.renderer.view_projection(self.viewport.size));
            if let Some(route) = self.navigation_overlay.route() {
                let image = format!("navigation-{}-sector-{target}.png", c.index);
                self.capture_overlays(&c.dir, Some(&c.dir.join(&image)))?;
                row["navigation"] = json!({
                    "start": route.lanes.first(), "goal": route.lanes.last(),
                    "edges": route.lanes.len(), "meters": route.cost, "image": image
                });
            }
            c.rows.push(row);
            c.index += 1;
            if c.index == c.targets.len() {
                if self.editor.document().bytes() != c.document {
                    return Err("coverage mutated document".into());
                }
                std::fs::write(
                    c.dir.join("coverage.json"),
                    serde_json::to_vec_pretty(&c.rows)?,
                )?;
                self.exit = true;
                return Ok(());
            }
            let previous = self.eye;
            self.navigate_sector(c.targets[c.index])?;
            if let Some((sector, eye, yaw)) = c
                .capture_pose
                .filter(|(id, _, _)| *id == c.targets[c.index])
            {
                debug_assert_eq!(sector, c.targets[c.index]);
                self.eye = eye;
                self.yaw = yaw;
                self.pitch = 0.;
            } else if c.index == 2 && c.capture_pose.is_none() {
                c.travel = Some((previous, self.eye, Instant::now()));
                self.eye = previous;
            }
            c.started = Instant::now();
        }
        self.coverage = Some(c);
        Ok(())
    }
    fn frame(&mut self, window: &Window) -> std::result::Result<(), Box<dyn std::error::Error>> {
        let frame_span = profile::span("editor.frame");
        if let Err(error) = self.poll_edit_scene() {
            if self.smoke.is_some() {
                return Err(error.into());
            }
            self.message(format!("Could not load edit scene: {error}"));
        }
        // Let the initial sector have first access to the asset files and CPU.
        if self.scene_presented && self.catalog.is_none() {
            let document = self.editor.document();
            let key = (document.project.id, self.editor.revision);
            if self.catalog_probe != Some(key) {
                self.catalog_probe = Some(key);
                if self.is_testing() || has_authored_visuals(document) {
                    self.request_catalog();
                }
            }
        }
        self.poll_catalog();
        if let Some(receiver) = &self.preparing {
            use std::sync::mpsc::TryRecvError;
            match receiver.try_recv() {
                Ok(result) => {
                    self.preparing = None;
                    match result {
                        Ok(transfer) => {
                            let prepared = transfer.activate();
                            let needs_acceptance = prepared.requires_acceptance() &&
                                (self.career.is_none() || prepared.blocked());
                            self.prepared = Some(prepared);
                            if !needs_acceptance && self.action.is_none() {
                                self.action = Some(Action::AcceptPlay);
                            }
                        }
                        Err(error) => {
                            self.editor.freeze(false);
                            if let Some(c) = &mut self.career { c.fail(error.clone()); }
                            self.message(error);
                        }
                    }
                }
                Err(TryRecvError::Disconnected) => {
                    self.preparing = None;
                    self.editor.freeze(false);
                    self.message("Play preparation worker stopped without a result");
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        let elapsed = self.clock.elapsed();
        let raw = self.platform.take_egui_input(window);
        let context = self.context.clone();
        let output = {
            let _span = profile::span("editor.frame_ui");
            context.run(raw, |ctx| self.ui(ctx))
        };
        self.platform
            .handle_platform_output(window, output.platform_output);
        let transition = self.action.is_some();
        let step = match self.action() {
            Ok(ticks) => ticks,
            Err(e) => {
                if let Some(c) = &mut self.career { c.fail(e.clone()); }
                self.message(e);
                0
            }
        };
        let render_eye;
        if let Some(session) = &mut self.session {
            let input = self.input.driving(true);
            let ticks = if step > 0 {
                step
            } else {
                let _span = profile::span("editor.play_physics");
                session.advance(if transition { 0. } else { elapsed }, input)
            };
            let ids = {
                let _span = profile::span("editor.play_scene_updates");
                self.renderer.scene_updates(session.scene_updates())?;
                self.renderer.pump_stream_uploads()?
            };
            if !ids.is_empty() {
                session.sectors_ready(&ids);
                self.renderer
                    .scene_updates(session.residency_scene_updates())?;
            }
            let _span = profile::span("editor.play_presentation");
            session.present(ticks);
            render_eye = if let Some(mut frame) = session.frame() {
                if let Some(c) = &self.career { c.present_ending(&mut frame); }
                self.renderer.driving_frame(&frame)?;
                Vec3::from(frame.camera_eye)
            } else {
                self.eye
            };
        } else {
            // Only scripted captures have a fixed pose. Do not let live desktop
            // input change the comparison between first arrival and reload.
            if let Some((_, eye, yaw)) = self.coverage.as_ref().and_then(|capture| {
                capture.capture_pose.filter(|(id, _, _)| *id == capture.targets[capture.index])
            }) {
                self.eye = eye;
                self.yaw = yaw;
                self.pitch = 0.;
            } else if self.drag.is_none() && self.viewport_focus && !context.wants_keyboard_input() {
                let speed = if self.input.held(KeyCode::ShiftLeft) {
                    self.navigation_speed * 8.
                } else {
                    self.navigation_speed
                };
                let forward = Vec3::new(
                    self.yaw.sin() * self.pitch.cos(),
                    self.pitch.sin(),
                    -self.yaw.cos() * self.pitch.cos(),
                );
                let right = forward.cross(Vec3::Y).normalize_or_zero();
                let mut move_by = Vec3::ZERO;
                if self.input.held(KeyCode::KeyW) {
                    move_by += forward;
                }
                if self.input.held(KeyCode::KeyS) {
                    move_by -= forward;
                }
                if self.input.held(KeyCode::KeyD) {
                    move_by += right;
                }
                if self.input.held(KeyCode::KeyA) {
                    move_by -= right;
                }
                if self.input.held(KeyCode::KeyE) {
                    move_by += Vec3::Y;
                }
                if self.input.held(KeyCode::KeyQ) {
                    move_by -= Vec3::Y;
                }
                self.eye += move_by.normalize_or_zero() * speed * elapsed.min(0.1) as f32;
            }
            render_eye = self.eye;
            let forward = Vec3::new(
                self.yaw.sin() * self.pitch.cos(),
                self.pitch.sin(),
                -self.yaw.cos() * self.pitch.cos(),
            );
            self.renderer
                .set_free_camera(self.eye.to_array(), (self.eye + forward).to_array());
            if let Some(world) = &mut self.world {
                world.tick_with_view(self.eye, Vec3::ZERO, self.eye);
                self.renderer.scene_updates(world.take_updates())?;
                world.mark_visual_ready(&self.renderer.pump_stream_uploads()?);
                if let Some(e) = world.error.clone() {
                    self.message(e);
                }
            }
        }
        if let Some(catalog) = &self.catalog {
            let document = self.editor.document();
            let mut preview = self.drag.as_ref().map(|_| document.clone());
            let mut revision = self.editor.revision;
            if let (Some(document), Some(drag)) = (&mut preview, &self.drag) {
                if let Some(entity) =
                    document
                        .layers
                        .get_mut(&drag.selection.layer)
                        .and_then(|layer| {
                            layer
                                .entities
                                .iter_mut()
                                .find(|entity| entity.id == drag.selection.entity)
                        })
                {
                    *entity = drag.preview.clone();
                    revision = self.frame + u64::MAX / 2;
                }
            }
            let (updates, errors) = self.visuals.update(
                preview.as_ref().unwrap_or(document),
                catalog,
                render_eye,
                self.session.is_some(),
                revision,
            );
            self.renderer.scene_updates(updates)?;
            for error in errors {
                self.message(error);
            }
        }
        let completed = self.renderer.pump_stream_uploads()?;
        if let Some(world) = &mut self.world {
            world.mark_visual_ready(&completed);
        }
        if let Some(session) = &mut self.session {
            if !completed.is_empty() {
                session.sectors_ready(&completed);
                self.renderer
                    .scene_updates(session.residency_scene_updates())?;
            }
        }
        let ppp = output.pixels_per_point;
        let size = [
            (self.rect.width() * ppp).max(1.) as u32,
            (self.rect.height() * ppp).max(1.) as u32,
        ];
        self.viewport
            .resize(&self.renderer, &mut self.ui_renderer, size);
        for (id, delta) in output.textures_delta.set {
            self.ui_renderer.update_texture(
                self.renderer.device(),
                self.renderer.queue(),
                id,
                &delta,
            );
        }
        let jobs = context.tessellate(output.shapes, ppp);
        let size = window.inner_size();
        if size.width == 0 || size.height == 0 {
            return Ok(());
        }
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [size.width, size.height],
            pixels_per_point: ppp,
        };
        let acquire = profile::span("editor.surface_acquire");
        let frame = match self.renderer.surface_frame() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.renderer.resize(size);
                return Ok(());
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(()),
            Err(e) => return Err(e.into()),
        };
        drop(acquire);
        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self
            .renderer
            .device()
            .create_command_encoder(&Default::default());
        let hud = self
            .session
            .as_ref()
            .filter(|_| !self.career.as_ref().is_some_and(|c| c.ending()))
            .map(|s| s.hud_frame())
            .unwrap_or_default();
        {
            let _span = profile::span("editor.viewport_encode");
            self.renderer
                .render_target(&mut encoder, &self.viewport.view, self.viewport.size, hud);
        }
        if let Some(session) = &mut self.session {
            session.weather_audio(self.renderer.weather_sample());
            session.rendered_props(&self.renderer.rendered_props());
        }
        let buffers = self.ui_renderer.update_buffers(
            self.renderer.device(),
            self.renderer.queue(),
            &mut encoder,
            &jobs,
            &screen,
        );
        // Capture the weather controls and event panels with the same egui
        // jobs as the window, including the live viewport underneath.
        let capture = self.smoke.as_ref()
            .filter(|_| self.graphics_open || self.career.is_some() || self.editor.document().scene_kind() == Some(SceneKind::RaceTestingGrounds))
            .and_then(|dir| {
                let name = match self.frame - self.smoke_wait {
                    118 if self.graphics_open => "weather.png",
                    78 if self.career.is_some() => "career-grounds.png",
                    87 if self.career.is_some() => "career-events.png",
                    tick if self.career.is_some() && tick == 91 + RACE_SMOKE_STEPS => "career-drive.png",
                    87 if self.scene_presented && self.race.ready() => "race-setup.png",
                    tick if tick == 91 + RACE_SMOKE_STEPS => "race-telemetry.png",
                    _ => return None,
                };
                let (texture, view) = viewport_target(&self.renderer, screen.size_in_pixels);
                Some((dir.join(name), texture, view))
            });
        for target in std::iter::once(&view).chain(capture.as_ref().map(|(_, _, view)| view)) {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Editor UI"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            self.ui_renderer.render(&mut pass, &jobs, &screen);
        }
        self.renderer
            .queue()
            .submit(buffers.into_iter().chain(Some(encoder.finish())));
        frame.present();
        if let Some((path, texture, _)) = capture {
            self.renderer.capture_texture(&texture, &path)?;
        }
        if self.frame == 0 {
            profile::event("editor.first_present", "");
        }
        if !self.scene_presented
            && self.session.is_none()
            && self.loading_edit_scene.is_none()
            && (self.is_testing()
                || self.editor.document().scene_kind() == Some(SceneKind::PursuitTestingGrounds)
                || self.testing.traffic.is_some()
                || self
                    .world
                    .as_ref()
                    .is_some_and(|world| world.resident.keys().any(|&id| world.visually_ready(id))))
        {
            self.scene_presented = true;
            profile::event("editor.scene_present", "");
        }
        if self.session.is_some() && self.smoke.is_some() && self.frame - self.smoke_wait == 90 {
            profile::event("editor.smoke_play_present", "");
        }
        drop(frame_span);
        for id in output.textures_delta.free {
            self.ui_renderer.free_texture(&id);
        }
        if self.coverage.is_none()
            && self.smoke.is_none()
            && self.last_recovery.elapsed() >= Duration::from_secs(60)
        {
            self.last_recovery = Instant::now();
            if let Err(e) = self.snapshot_dirty_scenes() {
                self.message(format!("Recovery failed: {e}"));
            }
        }
        if self.last_external.elapsed() >= Duration::from_secs(2) {
            self.last_external = Instant::now();
            if let Some(store) = &self.store {
                self.external = store.external_changes();
            }
        }
        self.frame += 1;
        self.coverage_tick()?;
        if let Some(dir) = self.smoke.clone() {
            let smoke_frame = self.frame - self.smoke_wait;
            let racing = self.editor.document().scene_kind() == Some(SceneKind::RaceTestingGrounds);
            // Race smoke runs beyond the countdown, then exercises Restart before Stop.
            let steps = if racing || self.career.is_some() { RACE_SMOKE_STEPS } else { 100 };
            let stepped = 92 + steps;
            let stopped = stepped + 2 + u64::from(racing);
            if (smoke_frame == 88
                && (!self.scene_presented
                    || (self.is_testing() && self.catalog.is_none())
                    || (racing && !self.race.ready())))
                || (smoke_frame == stopped && !self.scene_presented)
            {
                if self.smoke_wait >= 1800 {
                    return Err(
                        format!("smoke could not load Edit Mode: {:?}", self.messages).into(),
                    );
                }
                self.smoke_wait += 1;
                return Ok(());
            }
            match smoke_frame {
                1 => {
                    if racing || self.career.is_some() {
                        std::fs::create_dir_all(&dir)?;
                    }
                    self.smoke_document = self.editor.document().bytes();
                }
                82 => if let Some(c) = &mut self.career { c.smoke_trial()?; },
                88 => self.action = Some(Action::Play),
                89 => self.action = Some(Action::CancelPlay),
                90 => {
                    if self.session.is_some() || self.preparing.is_some() {
                        return Err("preparation cancellation failed".into());
                    }
                    self.editor
                        .edit("Verify cancel unfreezes authoring", |_| Ok(()))?;
                    std::fs::create_dir_all(&dir)?;
                    self.renderer
                        .capture_texture(&self.viewport.texture, &dir.join("viewport.png"))?;
                    if let Some(c) = &mut self.career { c.smoke_trial()?; }
                    self.action = Some(Action::Play);
                }
                91 => {
                    if self.session.is_none() {
                        if self.prepared.is_some() {
                            self.action = Some(Action::AcceptPlay);
                            self.smoke_wait += 1;
                        } else if self.preparing.is_some() && self.smoke_wait < 1800 {
                            self.smoke_wait += 1;
                        } else {
                            return Err(format!(
                                "smoke Play did not create a session: {:?}",
                                self.messages
                            )
                            .into());
                        }
                    } else {
                        self.audio_settings.volume = 25;
                        self.audio_settings.apply();
                        self.action = Some(Action::Pause);
                    }
                }
                92 => {
                    if std::env::var_os("ROCKPORT_WEATHER_SMOKE").is_some() {
                        self.graphics_open = true;
                        let mut cfg = self.renderer.graphics();
                        cfg.weather.rain = Some(1.);
                        cfg.weather.transition_seconds = 0.;
                        cfg.weather.lock_wetness = true;
                        cfg.wetness = 0.9;
                        self.renderer.set_graphics(cfg);
                    }
                    if racing {
                        self.race.telemetry = true;
                    }
                    self.audio_settings.muted = true;
                    self.audio_settings.apply();
                    self.smoke_ticks = self.session.as_ref().unwrap().inspect().ticks;
                    self.action = Some(Action::Step);
                }
                frame if (93..stepped).contains(&frame) => {
                    if frame == 119 && self.graphics_open {
                        let sample = self.renderer.weather_sample();
                        if sample.intensity != 1. || (sample.vehicle_exposure > 0. && sample.wetness != 0.9) {
                            return Err(format!("Unexpected editor weather {sample:?}").into());
                        }
                        let mut cfg = self.renderer.graphics();
                        cfg.weather.rain = Some(0.);
                        cfg.weather.lock_wetness = false;
                        cfg.wetness = 0.;
                        self.renderer.set_graphics(cfg);
                        self.graphics_open = false;
                    }
                    // Inspect the other chase camera on the grid, then restore
                    // the session's initial choice before the race starts.
                    if (racing || self.career.is_some()) && matches!(frame, 120 | 300) {
                        let session = self.session.as_mut().unwrap();
                        let modern = session.modern_chase();
                        if frame == 300 {
                            let image = if modern { "race-modern.png" } else { "race-classic.png" };
                            self.renderer.capture_texture(&self.viewport.texture, &dir.join(image))?;
                        }
                        session.set_modern_chase(!modern);
                        if session.modern_chase() == modern {
                            return Err("Race camera switch failed".into());
                        }
                    }
                    self.action = Some(Action::Step);
                }
                frame if frame == stepped => {
                    if std::env::var_os("ROCKPORT_WEATHER_SMOKE").is_some()
                        && self.renderer.weather_sample().intensity != 0.
                    {
                        return Err("Rain continued after the instant dry preset".into());
                    }
                    self.audio_settings.volume = 75;
                    self.audio_settings.muted = false;
                    self.audio_settings.apply();
                    let current = self.session.as_ref().unwrap().inspect();
                    if self.career.is_some() {
                        let session = self.session.as_ref().unwrap();
                        let trial = session.career().ok_or("No live career observer")?;
                        if trial.event.is_none() || trial.position == Vec3::ZERO || trial.report.is_some() {
                            return Err("Career observer missed the race grid".into());
                        }
                    }
                    if racing {
                        let status = self.session.as_ref().unwrap().race_status()
                            .ok_or("Race Play did not start a race")?;
                        self.race.check_smoke(&status, &dir)?;
                    }
                    if current.ticks != self.smoke_ticks + steps
                        || current.state != SessionState::Paused
                    {
                        return Err("smoke Step tick count/state mismatch".into());
                    }
                    self.renderer
                        .capture_texture(&self.viewport.texture, &dir.join("play-paused.png"))?;
                    self.action = Some(Action::Resume);
                }
                frame if frame == stepped + 1 => {
                    if self.session.as_ref().unwrap().inspect().ticks != self.smoke_ticks + steps {
                        return Err("Resume accumulated wall-clock debt".into());
                    }
                    self.action = Some(if racing { Action::RestartRace } else { Action::Stop });
                }
                frame if racing && frame == stepped + 2 => {
                    let status = self.session.as_ref().unwrap().race_status()
                        .ok_or("Restart lost race state")?;
                    if status.elapsed > 0. {
                        return Err("Restart did not reset the race clock".into());
                    }
                    self.action = Some(Action::Stop);
                }
                frame if frame == stopped => {
                    if self.session.is_some()
                        || self.editor.document().bytes() != self.smoke_document
                    {
                        return Err("Stop failed to preserve editing document".into());
                    }
                    let restart = if racing { "Restart/" } else { "" };
                    std::fs::write(dir.join("editor-smoke.txt"),format!("frames={} viewport={:?} catalog={}\nCancel preparation/Play/Pause/{steps} exact neutral Steps/Resume/{restart}Stop passed; document unchanged.\nSynthetic lifecycle/render smoke, not manual input/audio acceptance.\n",self.frame,self.viewport.size,self.catalog.as_ref().map_or(0, |catalog| catalog.entries.len())))?;
                    self.exit = true;
                }
                _ => {}
            }
        }
        Ok(())
    }
}
fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut environment = None;
    let mut root = std::env::var_os("NFS_MW_ROOT")
        .or_else(|| std::env::var_os("NFSMW_GAME_ROOT"))
        .map(PathBuf::from);
    let mut project = None;
    let mut race = None;
    let mut career = None;
    let mut coverage: Option<PathBuf> = None;
    let mut tunnel_capture: Option<PathBuf> = None;
    let mut capture_sector = 749u32;
    let mut capture_away = 141u32;
    let mut capture_eye = Vec3::new(1713.98, 229.13, -4314.65);
    let mut capture_yaw = -1.15f32;
    let mut smoke: Option<PathBuf> = None;
    let mut collision_inspection = false;
    let mut navigation_data: Option<PathBuf> = None;
    let mut navigation_route = None;
    let mut navigation_rules: Option<PathBuf> = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--game-root") => root = Some(args.next().ok_or("--game-root needs path")?.into()),
            Some("--environment") => {
                environment = Some(rockport_runtime::environment::Environment::parse(
                    args.next().as_deref().and_then(|s| s.to_str()),
                )?);
            }
            Some("--project") => project = Some(args.next().ok_or("--project needs path")?.into()),
            Some("--career") => career = Some(false),
            Some("--career-grounds") => career = Some(true),
            Some("--race-grounds") => {
                race.get_or_insert_with(String::new);
            }
            Some("--event") => {
                race = Some(args.next().ok_or("--event needs an event ID")?.into_string()
                    .map_err(|_| "event ID must be UTF-8")?);
            }
            Some("--collision-inspection") => collision_inspection = true,
            Some("--navigation-data") => {
                navigation_data = Some(args.next().ok_or("--navigation-data needs path")?.into());
            }
            Some("--navigation-rules") => {
                navigation_rules = Some(args.next().ok_or("--navigation-rules needs a JSON path")?.into());
            }
            Some("--navigation-route") => {
                let mut edge = || -> std::result::Result<u32, Box<dyn std::error::Error>> {
                    Ok(args.next().ok_or("--navigation-route needs start and goal IDs")?
                        .to_str().ok_or("navigation ID must be UTF-8")?.parse()?)
                };
                navigation_route = Some((edge()?, edge()?));
            }
            Some("--h8-capture") => {
                coverage = Some(
                    args.next()
                        .ok_or("--h8-capture needs output directory")?
                        .into(),
                )
            }
            Some("--tunnel-capture") => {
                tunnel_capture = Some(
                    args.next()
                        .ok_or("--tunnel-capture needs output directory")?
                        .into(),
                );
            }
            Some("--capture-sector") => {
                capture_sector = args
                    .next()
                    .ok_or("capture sector required")?
                    .to_str()
                    .ok_or("sector UTF8")?
                    .parse()?;
            }
            Some("--capture-away-sector") => {
                capture_away = args
                    .next()
                    .ok_or("away sector required")?
                    .to_str()
                    .ok_or("sector UTF8")?
                    .parse()?;
            }
            Some("--capture-eye") => {
                let mut coordinate = || -> std::result::Result<f32, Box<dyn std::error::Error>> {
                    Ok(args
                        .next()
                        .ok_or("capture XYZ required")?
                        .to_str()
                        .ok_or("coordinate UTF8")?
                        .parse()?)
                };
                capture_eye = Vec3::new(coordinate()?, coordinate()?, coordinate()?);
            }
            Some("--capture-yaw") => {
                capture_yaw = args
                    .next()
                    .ok_or("capture yaw required")?
                    .to_str()
                    .ok_or("yaw UTF8")?
                    .parse()?;
            }
            Some("--smoke-test") => {
                smoke = Some(
                    args.next()
                        .ok_or("--smoke-test needs output directory")?
                        .into(),
                )
            }
            _ => {
                return Err(
                    "rockport-editor --game-root PATH [--environment auto|current|remastered] [--project DIRECTORY | --race-grounds [--event ID] | --career | --career-grounds] [--navigation-data PATH] [--navigation-rules PATH] [--navigation-route START GOAL] [--smoke-test OUTPUT]"
                        .into(),
                )
            }
        }
    }
    let root = root.ok_or("set NFS_MW_ROOT or pass --game-root")?;
    if career.is_some() && (race.is_some() || project.is_some() || coverage.is_some() || tunnel_capture.is_some()) {
        return Err("Choose one editor launch mode".into());
    }
    if race.is_some() && (project.is_some() || coverage.is_some() || tunnel_capture.is_some()) {
        return Err("Race Testing Grounds starts a fresh race scene. Open a saved project with --project alone.".into());
    }
    let environment = graphics_panel::EnvironmentPreference::launch(environment)?;
    profile::event("editor.main", "");
    if navigation_data.is_some() && navigation_rules.is_some() {
        return Err("--navigation-rules requires the installed road graph".into());
    }
    let navigation = navigation_data.as_deref().map(navigation_overlay::load).transpose()?;
    let navigation_rules = navigation_rules.map(|path| {
        let read = || -> std::result::Result<_, Box<dyn std::error::Error>> {
            let file = std::fs::File::open(&path)?;
            Ok(serde_json::from_reader(std::io::BufReader::new(file))?)
        };
        read().map_err(|error| format!("Navigation rules {}: {error}", path.display()))
    }).transpose()?;
    let smoke_output = smoke.clone();
    let coverage_output = coverage.clone().or_else(|| tunnel_capture.clone());
    if let Some(path) = &smoke {
        rockport_document::storage::check_destination(path, &root)?;
        if path.exists() {
            return Err("smoke output must be a new directory".into());
        }
    }
    rockport_desktop::run("Rockport Engine — Editor", move |window| {
        let recovery_enabled = smoke.is_none() && coverage.is_none() && tunnel_capture.is_none();
        let mut app = App::new(window.clone(), root, project, race, smoke, recovery_enabled, environment)?;
        if let Some(grounds) = career { app.open_career(grounds)?; }
        app.collision_inspector.enabled = collision_inspection;
        app.navigation_overlay.network = navigation;
        if let Some(options) = navigation_rules {
            app.navigation_overlay.set_native_rules(options);
        }
        if let Some((start, goal)) = navigation_route {
            app.navigation_overlay.show_route(&app.root, start, goal)?;
        }
        if coverage.is_some() || tunnel_capture.is_some() {
            let scene = app.loading_edit_scene.take().unwrap().receiver.recv()??;
            app.publish_edit_scene(scene)?;
        }
        if let Some(dir) = coverage {
            app.start_coverage(dir)?;
        }
        if let Some(dir) = tunnel_capture {
            if !capture_eye.is_finite() || !capture_yaw.is_finite() {
                return Err("nonfinite capture pose".into());
            }
            app.start_tunnel_capture(dir, capture_sector, capture_away, capture_eye, capture_yaw)?;
        }
        let automated_capture = app.coverage.is_some();
        Ok(
            move |event: Event<()>,
                  target: &winit::event_loop::EventLoopWindowTarget<()>,
                  window: &Arc<Window>| {
                match event {
                    Event::WindowEvent { event, .. } => {
                        let response = app.platform.on_window_event(window, &event);
                        match event {
                            WindowEvent::CloseRequested => {
                                if app.dirty() || app.dirty_inactive_scene().is_some() {
                                    app.close_dialog = true;
                                } else {
                                    app.exit = true;
                                }
                            }
                            WindowEvent::Resized(size) => app.renderer.resize(size),
                            WindowEvent::Focused(false) => {
                                app.drag = None;
                                app.input.clear();
                                app.clock.reset();
                                if let Some(s) = &mut app.session {
                                    s.pause();
                                }
                            }
                            WindowEvent::KeyboardInput { event, .. } => {
                                if let PhysicalKey::Code(key) = event.physical_key {
                                    if !response.consumed && app.viewport_focus {
                                        app.input.key(
                                            key,
                                            event.state == ElementState::Pressed,
                                            event.repeat,
                                        );
                                    } else if event.state == ElementState::Released {
                                        app.input.key(key, false, false);
                                    }
                                }
                            }
                            WindowEvent::RedrawRequested => {
                                if let Err(e) = app.frame(window) {
                                    app.message(e.to_string());
                                    eprintln!("Editor frame: {e}");
                                    if app.smoke.is_some() || automated_capture {
                                        app.exit = true;
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    Event::AboutToWait => window.request_redraw(),
                    _ => {}
                }
                if app.exit {
                    if let Err(error) = app.recovery.finish() {
                        app.exit = false;
                        app.message(format!("Could not record clean shutdown: {error}"));
                    } else {
                        target.exit();
                    }
                }
            },
        )
    })?;
    profile::flush();
    if let Some(path) = coverage_output {
        if !path.join("coverage.json").exists() {
            return Err("coverage did not complete; inspect log".into());
        }
    }
    if let Some(path) = smoke_output {
        if !path.join("editor-smoke.txt").exists() {
            return Err("editor smoke failed; no success report generated".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drag_preview_all_axes_and_rotations_commit_exactly_one_undo() {
        for rotate in [false, true] {
            for axis in 0..3 {
                let mut doc = Document::default();
                let layer = doc.add_layer("Test");
                let mut entity = Entity::new("Transform");
                entity.components.insert(
                    TRANSFORM.into(),
                    Component::new(json!({"position":[0.,0.,0.],"rotation":[0.,0.,0.,1.]})),
                );
                doc.layers
                    .get_mut(&layer)
                    .unwrap()
                    .entities
                    .push(entity.clone());
                let before = doc.bytes();
                let mut editor = EditorDocument::new(doc).unwrap();
                let matrix = Mat4::perspective_rh(1., 4. / 3., 0.1, 1000.)
                    * Mat4::look_at_rh(Vec3::splat(10.), Vec3::ZERO, Vec3::Y);
                let geometry = gizmo::Geometry::new(
                    matrix,
                    egui::Rect::from_min_size(egui::pos2(20., 40.), egui::vec2(800., 600.)),
                    Vec3::ZERO,
                    rotate,
                )
                .unwrap();
                let pointer = if rotate {
                    geometry.paths[axis][0]
                } else {
                    geometry.center
                };
                let mut drag = Drag {
                    selection: Selection {
                        layer,
                        entity: entity.id,
                        point: None,
                    },
                    before: entity.clone(),
                    preview: entity,
                    axis,
                    pointer,
                    last_angle: geometry.angle(axis, pointer),
                    angle: 0.,
                    geometry: geometry.clone(),
                };
                for step in 1..=24 {
                    let p = if rotate {
                        geometry.paths[axis][step]
                    } else {
                        pointer + (geometry.paths[axis][1] - pointer) * step as f32 / 48.
                    };
                    drag.update(p).unwrap();
                    assert_eq!(editor.document().bytes(), before);
                }
                if rotate {
                    let q: [f32; 4] = serde_json::from_value(
                        drag.preview.components[TRANSFORM].value().unwrap()["rotation"].clone(),
                    )
                    .unwrap();
                    let expected =
                        Quat::from_axis_angle(gizmo::AXES[axis], std::f32::consts::FRAC_PI_2);
                    assert!(Quat::from_array(q).dot(expected).abs() > 0.999);
                } else {
                    assert!(
                        (Vec3::from(drag.preview.position())
                            - geometry.translation(
                                axis,
                                (geometry.paths[axis][1] - geometry.center) * 0.5
                            ))
                        .length()
                            < 0.001
                    );
                }
                drag.commit(&mut editor).unwrap();
                let after = editor.document().bytes();
                assert_ne!(after, before);
                editor.undo().unwrap();
                assert_eq!(editor.document().bytes(), before);
                assert!(editor.undo_label().is_none());
                editor.redo().unwrap();
                assert_eq!(editor.document().bytes(), after);
            }
        }
    }
    #[test]
    fn stale_route_selection_after_undo_is_a_diagnostic_not_a_panic() {
        let mut entity = Entity::new("Route");
        entity
            .components
            .insert(POLYLINE.into(), Component::new(json!({"points":[]})));
        let before = serde_json::to_vec(&entity).unwrap();
        assert!(App::set_position(&mut entity, Some(0), Vec3::ONE).is_err());
        assert_eq!(serde_json::to_vec(&entity).unwrap(), before);
    }
}
