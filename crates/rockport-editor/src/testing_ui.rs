use super::*;
use rockport_runtime::testing_grounds as grounds;

struct InactiveScene {
    editor: EditorDocument,
    store: Option<Store>,
    recovery_store: Store,
    eye: Vec3,
    yaw: f32,
    pitch: f32,
}

#[derive(Default)]
pub(super) struct TestingUi {
    inactive: std::collections::BTreeMap<SceneKind, InactiveScene>,
    pub(super) traffic: Option<TrafficDisplay>,
    traffic_vehicle: Option<&'static str>,
    pub(super) pursuit_unit: usize,
    pub(super) police_lane: u32,
    pub(super) police_speed: f32,
    pub(super) police_heat: u8,
    pub(super) heat_factor_index: Option<u8>,
    pub(super) police_tactic: rockport_runtime::police_coordination::Tactic,
    pub(super) police_fleet: Vec<&'static str>,
    pub(super) police_traffic: bool,
    pub(super) police_density: Option<f32>,
    pub(super) police_target_vehicle: Option<&'static str>,
    pub(super) police_target_goal: u32,
    pub(super) play_police_scenario: Option<bool>,
    traffic_route: [u32; 2],
    pub(super) traffic_drive: Option<(u32, u32, bool)>,
    pub(super) traffic_parked: bool,
    pub(super) traffic_scenario: Vec<(&'static str, u32, u32, f32, bool, rockport_runtime::traffic_grounds::CollisionSetup)>,
    traffic_collision: rockport_runtime::traffic_grounds::CollisionSetup,
    pub(super) traffic_bmw_speed: f32,
    traffic_offset: f32,
    traffic_stationary: bool,
    pub(super) play_traffic_scenario: bool,
    pub(super) traffic_effect_preview: Option<(&'static str, u32, u32)>,
    pub(super) play_automatic_traffic: bool,
    pub(super) hide_traffic_debug: bool,
    asset_index: Option<usize>,
    filter: String,
    page: usize,
    scope: CatalogScope,
    filter_key: Option<(CatalogScope, Missing, String, String)>,
    filtered_indices: Vec<usize>,
    category: String,
    preview_report: String,
    missing: Missing,
    distance: f32,
    results: Vec<serde_json::Value>,
}

pub(super) struct TrafficDisplay {
    displays: Vec<rockport_runtime::traffic_grounds::Display>,
    unavailable: Vec<String>,
    pursuit: Vec<Result<rockport_runtime::pursuit_grounds::Unit>>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum CatalogScope {
    #[default]
    Registered,
    RegisteredModels,
    Grouped,
    GroupOnly,
    Driveable,
    Scenery,
}

impl CatalogScope {
    fn label(self) -> &'static str {
        match self {
            Self::Registered => "Original registered props",
            Self::Grouped => "All grouped scenery",
            Self::GroupOnly => "Grouped without prop registration",
            Self::RegisteredModels => "Registered model variants",
            Self::Driveable => "Physics supported",
            Self::Scenery => "All scenery models",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Missing {
    #[default]
    Any,
    Physics,
    Destruction,
    Audio,
    Particles,
}

impl Missing {
    fn label(&self) -> &'static str {
        match self {
            Self::Any => "Any support status",
            Self::Physics => "Physics unsupported / unknown",
            Self::Destruction => "Destruction unmapped",
            Self::Audio => "No mapped sequence sound",
            Self::Particles => "Particles unmapped",
        }
    }
}

pub(super) fn default_eye(kind: SceneKind) -> Vec3 {
    match kind {
        SceneKind::Rockport | SceneKind::RaceTestingGrounds => Vec3::new(380., 180., -2440.),
        SceneKind::PropTestingGrounds => Vec3::new(17., 18., 690.),
        SceneKind::TrafficTestingGrounds => Vec3::new(49., 38., 708.),
        SceneKind::PursuitTestingGrounds => Vec3::new(17., 5., 654.),
    }
}

impl App {
    pub(super) fn population_panel(&mut self, ctx: &egui::Context, playing: bool) {
        if playing && self.testing.hide_traffic_debug {
            return;
        }
        use rockport_runtime::traffic_population::{Settings, FIELD};
        let kind = self.editor.document().scene_kind();
        if !matches!(
            kind,
            Some(SceneKind::Rockport | SceneKind::TrafficTestingGrounds)
        ) {
            return;
        }
        egui::Window::new("Traffic population")
            .default_open(false)
            .show(ctx, |ui| {
                if let Some(session) = &self.session {
                    if let Some(police) = session.ambient_police_status() {
                        use rockport_runtime::police_spawn::Phase;
                        ui.label(match police.phase {
                            Phase::Waiting => "No nearby patrol",
                            Phase::Patrolling => "Police patrolling",
                            Phase::Pursuing => "Police pursuit active",
                        });
                        ui.label(format!("{} patrols admitted · {} pursuits started", police.spawned, police.started));
                        ui.separator();
                    }
                    let stats = session.traffic_population();
                    if let Some(region) = session.traffic_region() {
                        ui.label(format!("Profile {region}"));
                    }
                    ui.label(format!(
                        "{} active · {} target · {} slots",
                        stats.active, stats.target, stats.capacity
                    ));
                    ui.label(format!(
                        "{} spawned · {} retired · {} rejected",
                        stats.spawned, stats.retired, stats.rejected
                    ));
                    ui.label(format!("{} long-distance cutoffs", stats.distant_cutoffs));
                    ui.collapsing("Models", |ui| {
                        for model in session.traffic_models() {
                            if model.available {
                                ui.label(format!(
                                    "{} · {} active · {} spawned",
                                    model.name, model.active, model.spawned
                                ));
                            } else {
                                ui.label(format!("{} · unavailable", model.name));
                            }
                        }
                    });
                    ui.collapsing("Rejection reasons", |ui| {
                        for (label, count) in rockport_runtime::traffic_population::REJECTION_LABELS
                            .iter()
                            .zip(stats.reasons)
                        {
                            ui.label(format!("{label} · {count}"));
                        }
                    });
                } else if !playing {
                    if kind == Some(SceneKind::Rockport) {
                        let field = rockport_runtime::police_spawn::FIELD;
                        let mut enabled = self.editor.document().project.extra.get(field)
                            .and_then(serde_json::Value::as_bool).unwrap_or(true);
                        if ui.checkbox(&mut enabled, "Ambient police").changed() {
                            if let Err(error) = self.editor.edit("Set ambient police", |doc| {
                                doc.project.extra.insert(field.into(), serde_json::json!(enabled));
                                Ok(())
                            }) {
                                self.message(error.to_string());
                            }
                        }
                    }
                    let id = ui.id().with("traffic-density-draft");
                    let mut settings = ui
                        .data(|data| data.get_temp::<Settings>(id))
                        .unwrap_or_else(|| {
                            self.editor
                                .document()
                                .project
                                .extra
                                .get(FIELD)
                                .and_then(|value| {
                                    serde_json::from_value::<Settings>(value.clone()).ok()
                                })
                                .unwrap_or_default()
                        });
                    let enabled = ui.checkbox(&mut settings.enabled, "Automatic civilian traffic");
                    let density =
                        ui.add(egui::Slider::new(&mut settings.density, 0. ..=1.).text("Density"));
                    if density.dragged() {
                        ui.data_mut(|data| data.insert_temp(id, settings));
                    } else if enabled.changed() || density.changed() || density.drag_stopped() {
                        ui.data_mut(|data| data.remove::<Settings>(id));
                        let result = self.editor.edit("Traffic population settings", |document| {
                            document
                                .project
                                .extra
                                .insert(FIELD.into(), serde_json::json!(settings));
                            Ok(())
                        });
                        if let Err(error) = result {
                            self.message(error);
                        }
                    }
                    if kind == Some(SceneKind::TrafficTestingGrounds)
                        && ui.button("Drive Rockport with these settings").clicked()
                    {
                        self.testing.play_automatic_traffic = true;
                        self.action = Some(super::Action::Play);
                    }
                }
            });
    }

    pub(super) fn dirty_inactive_scene(&self) -> Option<SceneKind> {
        self.testing.inactive.iter().find_map(|(&kind, scene)| {
            let dirty = scene.store.as_ref().map_or_else(
                || scene.editor.revision != 0,
                |store| {
                    store
                        .dirty_files(scene.editor.document())
                        .map_or(true, |files| !files.is_empty())
                },
            );
            dirty.then_some(kind)
        })
    }

    pub(super) fn snapshot_dirty_scenes(&self) -> Result<()> {
        if self.dirty() {
            self.recovery.snapshot(
                self.store.as_ref().unwrap_or(&self.recovery_store),
                self.editor.document(),
            )?;
        }
        for scene in self.testing.inactive.values() {
            let dirty = scene.store.as_ref().map_or_else(
                || scene.editor.revision != 0,
                |store| {
                    store.dirty_files(scene.editor.document())
                        .map_or(true, |files| !files.is_empty())
                },
            );
            if dirty {
                self.recovery.snapshot(
                    scene.store.as_ref().unwrap_or(&scene.recovery_store),
                    scene.editor.document(),
                )?;
            }
        }
        Ok(())
    }

    pub(super) fn is_testing(&self) -> bool {
        self.editor.document().scene_kind() == Some(SceneKind::PropTestingGrounds)
    }

    pub(super) fn load_edit_scene(root: &std::path::Path, kind: SceneKind) -> Result<EditScene> {
        match kind {
            SceneKind::Rockport | SceneKind::RaceTestingGrounds => Ok((
                Scene { meshes: Vec::new() },
                Some(Streaming::new_editor(root)?),
                None,
            )),
            SceneKind::PropTestingGrounds => Ok((grounds::preview(root)?, None, None)),
            SceneKind::PursuitTestingGrounds => {
                let (scene, pursuit) = rockport_runtime::pursuit_grounds::preview_installed(root)
                    .map_err(|error| error.to_string())?;
                Ok((scene, None, Some(TrafficDisplay {
                    displays: Vec::new(), unavailable: Vec::new(), pursuit,
                })))
            }
            SceneKind::TrafficTestingGrounds => {
                let grounds = rockport_runtime::traffic_grounds::preview(root)?;
                Ok((grounds.scene, None, Some(TrafficDisplay {
                    displays: grounds.displays,
                    unavailable: grounds.unavailable,
                    pursuit: Vec::new(),
                })))
            }
        }
    }

    pub(super) fn install_edit_scene(
        root: &std::path::Path,
        renderer: &mut Renderer,
        kind: SceneKind,
    ) -> Result<(Option<Streaming>, Option<TrafficDisplay>)> {
        let _span = profile::span("editor.scene_initialize");
        let (scene, streaming, traffic) = Self::load_edit_scene(root, kind)?;
        renderer.replace_scene(scene).map_err(|e| e.to_string())?;
        Ok((streaming, traffic))
    }

    pub(super) fn switch_scene(&mut self, target: SceneKind) -> Result<()> {
        if self.editor.document().scene_kind() == Some(target) {
            return Ok(());
        }
        if target == SceneKind::PropTestingGrounds
            && !self.testing.inactive.contains_key(&target)
            && !std::path::Path::new(".rockport/prop-testing-grounds")
                .join(PROJECT_FILE)
                .exists()
            && self.catalog.is_none()
        {
            self.pending_testing_scene = true;
            self.request_catalog();
        } else {
            self.loading_edit_scene = Some(EditSceneLoad::start(
                self.root.clone(),
                target,
                Some(target),
            )?);
        }
        Ok(())
    }

    pub(super) fn finish_scene_switch(
        &mut self,
        target: SceneKind,
        loaded: EditScene,
    ) -> Result<()> {
        self.switch_scene_inner(target, true, loaded)
    }

    pub(super) fn switch_scene_for_recovery(&mut self, target: SceneKind) -> Result<()> {
        if self.editor.document().scene_kind() == Some(target) {
            return Ok(());
        }
        let loaded = Self::load_edit_scene(&self.root, target)?;
        self.switch_scene_inner(target, false, loaded)
    }

    fn switch_scene_inner(
        &mut self,
        target: SceneKind,
        open_default_project: bool,
        loaded: EditScene,
    ) -> Result<()> {
        let previous = self
            .editor
            .document()
            .scene_kind()
            .unwrap_or(SceneKind::Rockport);
        if previous == target {
            return Ok(());
        }
        let mut incoming = if let Some(scene) = self.testing.inactive.remove(&target) {
            scene
        } else {
            let (store, document) = if target == SceneKind::PropTestingGrounds
                && open_default_project
            {
                let directory = PathBuf::from(".rockport/prop-testing-grounds");
                if directory.join(PROJECT_FILE).exists() {
                    let (store, doc) = Store::open(&directory, &self.root)?;
                    if doc.scene_kind() != Some(target) {
                        return Err(
                            "Testing Grounds project has an unexpected scene profile".into()
                        );
                    }
                    (Some(store), doc)
                } else {
                    let doc =
                        grounds::document(self.catalog.as_ref().ok_or("Asset catalog is loading")?);
                    let (store, doc) = Store::save_as(&directory, &self.root, &doc)?;
                    (Some(store), doc)
                }
            } else {
                let mut doc = Document::default();
                doc.project.world_profile = target.profile().into();
                doc.add_layer("Main");
                (None, doc)
            };
            let recovery_store = Store::create(
                &PathBuf::from(".rockport/unsaved").join(document.project.id.to_string()),
                &self.root,
            )?;
            InactiveScene {
                editor: EditorDocument::new(document)?,
                store,
                recovery_store,
                eye: default_eye(target),
                yaw: 0.,
                pitch: -0.25,
            }
        };
        let (scene, world, traffic) = loaded;
        if let Err(error) = self.renderer.replace_scene(scene) {
            self.testing.inactive.insert(target, incoming);
            return Err(error.to_string());
        }
        self.loading_edit_scene = None;
        self.pending_testing_scene = false;
        self.world = world;
        self.testing.traffic = traffic;
        self.scene_presented = false;
        self.preparing = None;
        self.prepared = None;
        self.session = None;
        self.editor.freeze(false);
        std::mem::swap(&mut incoming.editor, &mut self.editor);
        std::mem::swap(&mut incoming.store, &mut self.store);
        std::mem::swap(&mut incoming.recovery_store, &mut self.recovery_store);
        std::mem::swap(&mut incoming.eye, &mut self.eye);
        std::mem::swap(&mut incoming.yaw, &mut self.yaw);
        std::mem::swap(&mut incoming.pitch, &mut self.pitch);
        self.testing.inactive.insert(previous, incoming);
        self.layer = self.editor.document().project.layers.first().map(|l| l.id);
        self.selection = None;
        self.original = None;
        self.drag = None;
        self.tool = Tool::Select;
        self.external.clear();
        self.visuals = LayerVisuals::default();
        Ok(())
    }

    pub(super) fn pursuit_panel(&mut self, ctx: &egui::Context, playing: bool) {
        if self.editor.document().scene_kind() != Some(SceneKind::PursuitTestingGrounds) {
            return;
        }
        use rockport_assets::vehicles::POLICE;
        use rockport_runtime::pursuit_grounds::display_position;
        egui::Window::new("Pursuit fleet").default_pos([12., 112.]).show(ctx, |ui| {
            if let Some(session) = &mut self.session {
                let Some(status) = session.pursuit_status() else {
                    if let Some(director) = session.pursuit_diagnostics() {
                        use rockport_runtime::pursuit_director::{Decision, MAX_HEAT};
                        ui.label(format!("Heat {:.3}", director.heat_value));
                        ui.label(format!("{:?} · Strategy {}", director.phase, director.strategy));
                        let support = director.support;
                        if !support.plan.is_empty() {
                            ui.label(format!("{} · 3 s confidence {:.0}%", support.plan, support.confidence * 100.));
                            if support.unseen > 0. {
                                ui.label(format!("Last seen {:.1} s ago", support.unseen));
                            } else if let Some(m) = support.fork_metres {
                                ui.label(format!("Next fork {m:.0} m"));
                            }
                            if support.airborne {
                                ui.label(if support.air_sight { "Helicopter tracking" } else { "Helicopter airborne" });
                            }
                            if support.roadblock {
                                ui.label(if support.spikes { "Roadblock with spikes" } else { "Roadblock" });
                            }
                            let flats = support.flats.iter().filter(|&&flat| flat).count();
                            if flats > 0 { ui.label(format!("Punctured tires {flats}")); }
                        }
                        if director.cooldown_progress > 0. {
                            ui.label(format!("Cooldown {:.0}%", director.cooldown_progress * 100.));
                        } else if director.bust_progress > 0. {
                            ui.label(format!("Bust {:.0}%", director.bust_progress * 100.));
                        }
                        if let Some(seconds) = director.backup_in {
                            ui.label(format!("Backup in {seconds:.1} s"));
                        }
                        ui.label(format!("Chasing {} · Roadblock units {} · Reserve {}",
                            director.active - support.block_units, support.block_units, director.reserve));
                        ui.label(format!("Chase admission limit {}", director.population_limit));
                        if let Some(seconds) = director.arrival_in {
                            ui.label(format!("Next reinforcement attempt in {seconds:.1} s"));
                        }
                        ui.label(format!("Arrivals {} · Retired {}", director.arrivals, director.retired));
                        ui.label(match director.decision {
                            Decision::Ready => "Director ready",
                            Decision::Escalated => "Heat increased",
                            Decision::Requested => "Reinforcement queued",
                            Decision::AtLimit => "Heat population limit reached",
                            Decision::NoReserve => "No reserve units available",
                            Decision::WaitingForPlacement => "Waiting for a clear arrival point",
                            Decision::ReinforcementArrived => "Reinforcement arrived",
                            Decision::UnitRetired => "Unit returned to reserve",
                        });
                        if ui.add_enabled(director.heat < MAX_HEAT, egui::Button::new("Force Heat escalation")).clicked() {
                            session.force_heat_escalation();
                        }
                        if ui.add_enabled(director.arrival_in.is_none(), egui::Button::new("Request reinforcement")).clicked() {
                            session.request_reinforcement();
                        }
                        ui.separator();
                    }
                    for car in session.police_debug() {
                        ui.label(format!("{} · {} · {:.0} / {:.0} km/h", car.unit, car.mode,
                            car.speed_kmh, car.requested_kmh));
                        if car.assist_mps2 > 0. {
                            ui.label(format!("Catch-up boost +{:.1} m/s²", car.assist_mps2));
                        }
                        let order = car.assignment;
                        ui.label(format!("{:?} · {:?} · {} · {:.1} s cooldown",
                            order.role, order.tactic, order.reason, order.cooldown));
                        if order.transitions > 0 {
                            ui.label(format!("Last transition {:?} → {:?} · {} total",
                                order.previous_role, order.role, order.transitions));
                        }
                        if let Some((aim, goal)) = car.aim.zip(car.goal_lane) {
                            ui.label(format!("Lane {} → {}", aim.lane, goal));
                        }
                    }
                    if ui.button("Reset pursuit scenario").clicked() {
                        session.reset_pursuit_vehicle();
                    }
                    return;
                };
                ui.heading(status.unit.name);
                let mut lights = status.lights;
                let mut siren = status.siren;
                let lights_changed = ui.checkbox(&mut lights, "Emergency lights").changed();
                let siren_changed = ui.checkbox(&mut siren, "Siren").changed();
                if lights_changed || siren_changed {
                    session.set_pursuit_equipment(lights, siren);
                }
                ui.label(format!("Body damage {:.0}%", status.damage * 100.));
                ui.label(format!("Peak barrier impact {:.1} km/h", status.impact_mps * 3.6));
                if ui.button("Reset and repair").clicked() {
                    session.reset_pursuit_vehicle();
                }
                return;
            }
            ui.add_enabled_ui(!playing, |ui| {
                let Some(display) = &self.testing.traffic else { return };
                for (index, definition) in POLICE.iter().enumerate() {
                    if ui.selectable_label(self.testing.pursuit_unit == index, definition.name).clicked() {
                        self.testing.pursuit_unit = index;
                        let offset = Vec3::new(4.5, 2.8, 6.5);
                        self.eye = display_position(index) + Vec3::Y + offset;
                        self.yaw = (-offset.x).atan2(offset.z);
                        self.pitch = (-offset.y / offset.x.hypot(offset.z)).atan();
                    }
                }
                let Some(result) = display.pursuit.get(self.testing.pursuit_unit) else { return };
                let unit = match result {
                    Ok(unit) => unit,
                    Err(error) => { ui.label(error); return; }
                };
                let [width, height, length] = unit.dimensions;
                ui.label(unit.role);
                ui.label(format!("{:.0} kg · {length:.2} m long · {width:.2} m wide · {height:.2} m tall", unit.mass_kg));
                ui.label(format!("Wheelbase {:.2} m · Center of mass {:.2} m high", unit.wheelbase, unit.com_height));
                if ui.button("Drive police vehicle manually").clicked() {
                    self.testing.play_police_scenario = Some(false);
                    self.action = Some(Action::Play);
                }
                ui.separator();
                ui.label("Rockport pursuit");
                if self.testing.police_lane == 0 {
                    self.testing.police_lane = 10068;
                }
                ui.horizontal(|ui| {
                    ui.label("Start lane ID");
                    ui.add(egui::DragValue::new(&mut self.testing.police_lane));
                });
                egui::ComboBox::from_label("Pursuit target")
                    .selected_text(self.testing.police_target_vehicle.unwrap_or("Player"))
                    .show_ui(ui, |ui| {
                        use rockport_assets::vehicles::{Role, CIVILIAN};
                        ui.selectable_value(&mut self.testing.police_target_vehicle, None, "Player");
                        for model in CIVILIAN.iter().filter(|model| model.role == Role::Powered) {
                            ui.selectable_value(&mut self.testing.police_target_vehicle, Some(model.name), model.name);
                        }
                    });
                if self.testing.police_target_vehicle.is_some() {
                    if self.testing.police_target_goal == 0 {
                        self.testing.police_target_goal = 10070;
                    }
                    ui.horizontal(|ui| {
                        ui.label("Target destination lane ID");
                        ui.add(egui::DragValue::new(&mut self.testing.police_target_goal));
                    });
                }
                ui.add(egui::Slider::new(&mut self.testing.police_speed, 0. ..=300.)
                    .text("Target start speed (km/h)"));
                ui.checkbox(&mut self.testing.police_traffic, "Civilian traffic");
                if self.testing.police_traffic {
                    ui.add(egui::Slider::new(self.testing.police_density.get_or_insert(
                        rockport_runtime::traffic_population::Settings::default().density), 0. ..=1.)
                        .text("Traffic density"));
                }
                egui::ComboBox::from_label("Tactic")
                    .selected_text(format!("{:?}", self.testing.police_tactic))
                    .show_ui(ui, |ui| {
                        for tactic in rockport_runtime::police_coordination::Tactic::OPTIONS {
                            ui.selectable_value(&mut self.testing.police_tactic, tactic, format!("{tactic:?}"));
                        }
                    });
                let max_heat = rockport_runtime::pursuit_director::MAX_HEAT;
                ui.add(egui::Slider::new(&mut self.testing.police_heat, 0..=max_heat)
                    .text("Initial Heat")
                    .custom_formatter(|heat, _| if heat == 0. { "Off".to_owned() } else { format!("{heat:.0}") }));
                if self.testing.police_heat > 0 {
                    ui.add(egui::Slider::new(self.testing.heat_factor_index.get_or_insert(14), 0..=14)
                        .text("Heat factor index"))
                        .on_hover_text("Selects the installed progression table entry. Testing Grounds defaults to 14. Rockport free roam uses 0.");
                    ui.label("The first fleet unit starts active. Additional units are reserves in fleet order.");
                }
                if ui.add_enabled(self.testing.police_fleet.len() < 8, egui::Button::new("Add selected unit")).clicked() {
                    self.testing.police_fleet.push(POLICE[self.testing.pursuit_unit].name);
                }
                let mut remove = None;
                for (index, name) in self.testing.police_fleet.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(*name);
                        if ui.small_button("Remove").clicked() { remove = Some(index); }
                    });
                }
                if let Some(index) = remove { self.testing.police_fleet.remove(index); }
                let play_label = if self.testing.police_target_vehicle.is_some() {
                    "Run civilian pursuit"
                } else {
                    "Drive as pursuit target"
                };
                if ui.add_enabled(!self.testing.police_fleet.is_empty(), egui::Button::new(play_label)).clicked() {
                    self.testing.play_police_scenario = Some(true);
                    self.action = Some(Action::Play);
                }
            });
        });
    }

    pub(super) fn traffic_panel(&mut self, ctx: &egui::Context) {
        if self.editor.document().scene_kind() != Some(SceneKind::TrafficTestingGrounds) {
            return;
        }
        let Some(traffic) = &self.testing.traffic else {
            return;
        };
        let selected = &mut self.testing.traffic_vehicle;
        if !traffic.displays.iter().any(|row| *selected == Some(row.definition.name)) {
            *selected = traffic.displays.first().map(|row| row.definition.name);
        }
        let mut focus = None;
        if self.testing.traffic_route == [0, 0] {
            self.testing.traffic_route = [10068, 10070];
        }
        egui::Window::new("Civilian vehicle catalog").show(ctx, |ui| {
            egui::ComboBox::from_id_source("traffic-catalog")
                .selected_text(selected.unwrap_or("No vehicles available"))
                .show_ui(ui, |ui| {
                    for row in &traffic.displays {
                        if ui.selectable_value(selected, Some(row.definition.name), row.definition.name).clicked() {
                            focus = Some((row.position, row.profile.towed_collection.is_some()));
                        }
                    }
                });
            if let Some(row) = traffic.displays.iter().find(|row| *selected == Some(row.definition.name)) {
                let [width, height, length] = row.dimensions;
                ui.label(format!("{:.0} kg  ·  {:.2} × {:.2} × {:.2} m", row.profile.mass, width, height, length));
                if row.definition.role == rockport_assets::vehicles::Role::Towable {
                    ui.label("Towable");
                }
                ui.label(format!("Collision resource {:08X}  ·  {} decoded primitives", row.profile.collision_key, row.collision_parts));
                if row.definition.name != row.definition.model_name {
                    ui.label(format!("Original model {}", row.definition.model_name));
                }
                if let Some(towed) = row.profile.towed_collection
                    .and_then(|key| traffic.displays.iter().find(|entry| entry.definition.collection == key))
                {
                    ui.label(format!("Original trailer {}", towed.definition.name));
                }
                ui.collapsing("Original attribute records", |ui| {
                    ui.label(format!("Inertia scales {:?}", row.profile.inertia_scale));
                    let [ix, iy, iz] = row.packet_inertia;
                    ui.label(format!("Initial inertia packet {:.0} / {:.0} / {:.0} kg·m²", ix, iy, iz));
                    ui.label(format!("Visual tire radii {:.3} m front / {:.3} m rear", row.profile.wheels[0][3], row.profile.wheels[2][3]));
                    match row.profile.drivetrain() {
                        Ok(Some(powertrain)) => {
                            ui.label(format!("Idle {:.0} RPM · limiter {:.0} RPM", powertrain.idle_rpm, powertrain.limiter_rpm));
                            ui.label(format!("Gear ratios {:?} · final drive {:.2}", powertrain.ratios, powertrain.final_drive));
                            ui.label(format!("Torque samples {:?} lb-ft", powertrain.torque_lb_ft));
                        }
                        Err(error) => { ui.label(error.to_string()); }
                        Ok(None) => {}
                    }
                    if let Some(axles) = row.profile.axle_tuning() {
                        ui.label(format!("Chassis wheelbase {:.2} m · track {:?} m", axles.wheelbase_m, axles.track_m));
                        ui.label(format!("Spring coefficients {:?}", axles.springs));
                        ui.label(format!("Tire widths {:?} mm", axles.tire_width_mm));
                    }
                    for collection in &row.profile.collections {
                        ui.label(format!("{} · {:08X} · file {:#x}", collection.name(), collection.node, collection.offset));
                    }
                });
                if ui.button("Focus vehicle").clicked() {
                    focus = Some((row.position, row.profile.towed_collection.is_some()));
                }
                if ui.add_enabled(row.parked_collision, egui::Button::new("Spawn parked target and test with BMW")).clicked() {
                    self.testing.traffic_drive = None;
                    self.testing.traffic_parked = true;
                    self.action = Some(Action::Play);
                }
                ui.horizontal(|ui| {
                    ui.label("Start lane");
                    ui.add(egui::DragValue::new(&mut self.testing.traffic_route[0]));
                    ui.label("Destination lane");
                    ui.add(egui::DragValue::new(&mut self.testing.traffic_route[1]));
                });
                let effects_vehicle = if row.definition.role == rockport_assets::vehicles::Role::Towable {
                    traffic.displays.iter().find(|tractor| tractor.profile.towed_collection == Some(row.definition.collection))
                        .map(|tractor| tractor.definition.name)
                } else {
                    Some(row.definition.name)
                };
                if let Some(vehicle) = effects_vehicle {
                    if ui.button("Test audio and visual effects").clicked() {
                        let [start, goal] = self.testing.traffic_route;
                        self.testing.traffic_effect_preview = Some((vehicle, start, goal));
                        self.action = Some(Action::Play);
                    }
                }
                if row.definition.role != rockport_assets::vehicles::Role::Towable {
                    ui.horizontal(|ui| {
                        ui.label("Scenario offset");
                        ui.add(egui::DragValue::new(&mut self.testing.traffic_offset).clamp_range(0.0..=1000.0).suffix(" m"));
                    });
                    ui.checkbox(&mut self.testing.traffic_stationary, "Coast without route control");
                    ui.collapsing("Collision presets", |ui| {
                        for (label, heading, lateral, speed, chain) in [
                            ("Frontal", 180., 0., 100., false),
                            ("Door", 90., 0., 80., false),
                            ("Rear-end", 0., 0., 80., false),
                            ("Front corner", 180., 0.7, 100., false),
                            ("Push under throttle", 180., 0., 18., false),
                            ("Three-vehicle chain", 0., 0., 100., true),
                        ] {
                            if ui.button(label).clicked() {
                                let [start, goal] = self.testing.traffic_route;
                                let setup = rockport_runtime::traffic_grounds::CollisionSetup {
                                    heading_degrees: heading, lateral_offset_m: lateral,
                                    ..Default::default()
                                };
                                self.testing.traffic_bmw_speed = speed;
                                self.testing.traffic_scenario = vec![(row.definition.name, start, goal, 0., true, setup)];
                                if chain {
                                    self.testing.traffic_scenario.push(("TRAFTAXI", start, goal, row.dimensions[2] + 4., true, Default::default()));
                                }
                            }
                        }
                    });
                    let collision = &mut self.testing.traffic_collision;
                    ui.horizontal(|ui| {
                        ui.label("Civilian start");
                        ui.add(egui::DragValue::new(&mut collision.speed_kmh).clamp_range(0.0..=300.0).suffix(" km/h"));
                        ui.add(egui::DragValue::new(&mut collision.lateral_offset_m).speed(0.1).clamp_range(-10.0..=10.0).suffix(" m across lane"));
                        ui.add(egui::DragValue::new(&mut collision.heading_degrees).clamp_range(-180.0..=180.0).suffix("° from lane"));
                    });
                    let mut override_mass = collision.mass_kg.is_some();
                    if ui.checkbox(&mut override_mass, "Override collision mass").changed() {
                        collision.mass_kg = override_mass.then_some(row.profile.mass);
                    }
                    if let Some(mass) = &mut collision.mass_kg {
                        ui.add(egui::DragValue::new(mass).clamp_range(100.0..=100_000.0).suffix(" kg"));
                    }
                    if ui.add_enabled(self.testing.traffic_scenario.len() < 64,
                        egui::Button::new("Add to BMW traffic scenario")).clicked() {
                        let [start, goal] = self.testing.traffic_route;
                        self.testing.traffic_scenario.push((row.definition.name, start, goal, self.testing.traffic_offset, self.testing.traffic_stationary, self.testing.traffic_collision));
                    }
                    for (label, autonomous) in [("Drive in Rockport", false), ("Follow route in Rockport", true)] {
                        if ui.button(label).clicked() {
                            let [start, goal] = self.testing.traffic_route;
                            self.testing.traffic_drive = Some((start, goal, autonomous));
                            self.testing.traffic_parked = false;
                            self.action = Some(Action::Play);
                        }
                    }
                }
            }
            for (name, start, goal, offset, stationary, setup) in &self.testing.traffic_scenario {
                ui.label(format!("{name}  {start} → {goal} · {offset:.0} m · {:.0} km/h · {:.0}°{}", setup.speed_kmh, setup.heading_degrees, if *stationary { " · coast" } else { "" }));
            }
            if !self.testing.traffic_scenario.is_empty() {
                ui.horizontal(|ui| {
                    ui.label("BMW initial speed");
                    ui.add(egui::DragValue::new(&mut self.testing.traffic_bmw_speed).clamp_range(0.0..=300.0).suffix(" km/h"));
                    if ui.button("Play BMW traffic scenario").clicked() {
                        self.testing.play_traffic_scenario = true;
                        self.action = Some(Action::Play);
                    }
                    if ui.button("Remove last car").clicked() {
                        self.testing.traffic_scenario.pop();
                    }
                });
            }
            for error in &traffic.unavailable {
                ui.label(error);
            }
        });
        if let Some((mut position, articulated)) = focus {
            let mut offset = Vec3::new(6., 4., -9.);
            if articulated {
                position += Vec3::Z * 5.;
                offset *= 1.8;
            }
            self.eye = position + offset;
            self.yaw = (-offset.x).atan2(offset.z);
            self.pitch = (-offset.y / offset.x.hypot(offset.z)).atan();
        }
    }

    pub(super) fn traffic_target(&self) -> Option<&'static str> {
        self.testing.traffic.as_ref()
            .and(self.testing.traffic_vehicle)
    }

    pub(super) fn civilian_play_panel(&mut self, ctx: &egui::Context) {
        if self.editor.document().scene_kind() == Some(SceneKind::RaceTestingGrounds) { return; }
        if self.testing.hide_traffic_debug { return; }
        let Some(session) = &mut self.session else { return };
        if let Some((mut audio, mut visuals)) = session.traffic_effect_controls() {
            use rockport_runtime::traffic_grounds::EffectPreview;
            egui::Window::new("Civilian effects").show(ctx, |ui| {
                let audio_changed = ui.checkbox(&mut audio, "Traffic audio").changed();
                let visual_changed = ui.checkbox(&mut visuals, "Traffic visual effects").changed();
                let mut action = EffectPreview::Driving;
                ui.horizontal_wrapped(|ui| {
                    for (label, effect) in [
                        ("Rev engine", EffectPreview::Rev), ("Horn", EffectPreview::Horn), ("Brake lights", EffectPreview::Brake),
                        ("Reverse lights", EffectPreview::Reverse), ("Skid", EffectPreview::Skid),
                        ("Left signal", EffectPreview::SignalLeft), ("Right signal", EffectPreview::SignalRight),
                        ("Impact", EffectPreview::Impact),
                    ] {
                        if ui.button(label).clicked() {
                            action = effect;
                        }
                    }
                });
                if audio_changed || visual_changed || action != EffectPreview::Driving {
                    session.set_traffic_effects(audio, visuals, action);
                }
            });
        }
        let Some((mut autonomous, target, telemetry)) = session.civilian_inspection() else { return };
        egui::Window::new("Civilian driving").show(ctx, |ui| {
            if ui.checkbox(&mut autonomous, "Autonomous").changed() {
                session.set_civilian_autonomy(autonomous);
            }
            if let Some(target) = target {
                ui.label(format!("Lane {} · {:.1} m remaining", target.lane, target.remaining));
                ui.label(format!("Route offset {:.2} m · curvature {:.4} m⁻¹", target.offset, target.curvature));
            }
            for value in telemetry.split(',').filter(|value| {
                ["speed_kmh=", "target_kmh=", "rpm=", "gear=", "steer=", "throttle=", "brake=", "collision_steps=", "resident=", "recovering="]
                    .iter().any(|prefix| value.starts_with(prefix))
            }) {
                ui.label(value);
            }
        });
    }

    pub(super) fn paint_civilian_trajectory(&self, ui: &egui::Ui, matrix: Mat4) {
        if self.testing.hide_traffic_debug { return; }
        if let Some(session) = &self.session {
            let painter = ui.painter().with_clip_rect(self.rect);
            for car in session.police_debug() {
                for (points, color) in [
                    (car.route, egui::Color32::GOLD),
                    (&car.prediction[..], egui::Color32::LIGHT_BLUE),
                ] {
                    for pair in points.windows(2) {
                        if let (Some(a), Some(b)) = (self.project_point(matrix, pair[0]), self.project_point(matrix, pair[1])) {
                            painter.line_segment([a, b], egui::Stroke::new(2_f32, color));
                        }
                    }
                }
                if let Some(point) = self.project_point(matrix, car.position + Vec3::Y * 2.) {
                    if let Some(goal) = car.assignment.point.and_then(|goal| self.project_point(matrix, goal)) {
                        painter.line_segment([point, goal], egui::Stroke::new(1_f32, egui::Color32::LIGHT_GREEN));
                        painter.circle_filled(goal, 4., egui::Color32::LIGHT_GREEN);
                    }
                    painter.text(point, egui::Align2::CENTER_BOTTOM, format!("{:?} · {}", car.assignment.role, car.mode),
                        egui::FontId::monospace(12.), egui::Color32::GOLD);
                }
                if let Some(point) = car.aim.and_then(|aim| self.project_point(matrix, aim.point)) {
                    painter.circle_filled(point, 3., egui::Color32::GOLD);
                }
            }
            for decision in session.traffic_decisions() {
                let Some(origin) = self.project_point(matrix, decision.position) else { continue };
                if let Some(end) = self.project_point(matrix,
                    decision.position + decision.forward * decision.range) {
                    painter.line_segment([origin, end], egui::Stroke::new(1_f32, egui::Color32::GRAY));
                    painter.circle_filled(end, 2., egui::Color32::GRAY);
                }
                let (label, color) = if let Some(lead) = decision.lead {
                    if let Some(end) = self.project_point(matrix, lead) {
                        painter.line_segment([origin, end], egui::Stroke::new(2_f32, egui::Color32::GOLD));
                    }
                    (if decision.yielding { "Yielding" } else { "Following" }, egui::Color32::GOLD)
                } else {
                    ("Route", egui::Color32::LIGHT_BLUE)
                };
                if let Some(target) = decision.target.and_then(|target| self.project_point(matrix, target.point)) {
                    painter.circle_filled(target, 3., egui::Color32::LIGHT_BLUE);
                }
                let label = if decision.incident {
                    "Accident stop"
                } else if decision.recovering {
                    "Recovering"
                } else if decision.adjacent {
                    "Adjacent lane"
                } else if decision.reroutes > 0 && decision.lead.is_none() {
                    "Detour"
                } else {
                    label
                };
                painter.text(origin, egui::Align2::CENTER_BOTTOM,
                    format!("{label} · {:.0} km/h", decision.target_speed * 3.6),
                    egui::FontId::monospace(12.), color);
            }
        }
        if let Some([origin, predicted, target]) = self.session.as_ref()
            .and_then(|session| session.civilian_trajectory()) {
            let painter = ui.painter().with_clip_rect(self.rect);
            if let Some(origin) = self.project_point(matrix, origin) {
                for (point, color) in [(predicted, egui::Color32::LIGHT_BLUE), (target, egui::Color32::GOLD)] {
                    if let Some(end) = self.project_point(matrix, point) {
                        painter.line_segment([origin, end], egui::Stroke::new(2_f32, color));
                        painter.circle_filled(end, 4., color);
                    }
                }
            }
        }
    }

    pub(super) fn testing_panel(&mut self, ctx: &egui::Context, playing: bool) {
        if !self.is_testing() {
            return;
        }
        if self.testing.distance == 0. {
            self.testing.distance = 120.;
        }
        let snapshot = self
            .session
            .as_ref()
            .and_then(RuntimeSession::impact_snapshot);
        let Some(catalog) = self.catalog.clone() else {
            egui::Window::new("Prop catalog and impact lane").show(ctx, |ui| {
                if self.loading_catalog.is_some() {
                    ui.label("Loading catalog...");
                } else if ui.button("Load catalog").clicked() {
                    self.request_catalog();
                }
            });
            return;
        };
        let mut export = false;
        let mut reset_scene = false;
        let mut place_target = false;
        let mut reset_object = false;
        egui::Window::new("Prop catalog and impact lane")
            .default_pos([335., 62.])
            .default_width(380.)
            .show(ctx, |ui| {
                ui.label("Engine-authored surface · 1,600 m square · lane along −Z");
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.testing.filter);
                    egui::ComboBox::from_id_source("testing_catalog_filter").selected_text(self.testing.missing.label()).show_ui(ui, |ui| {
                        for filter in [Missing::Any, Missing::Physics, Missing::Destruction, Missing::Audio, Missing::Particles] {
                            let label = filter.label();
                            ui.selectable_value(&mut self.testing.missing, filter, label);
                        }
                    });
                });
                egui::ComboBox::from_id_source("testing_scope").selected_text(self.testing.scope.label()).show_ui(ui, |ui| {
                    for scope in [CatalogScope::Registered, CatalogScope::RegisteredModels, CatalogScope::Driveable, CatalogScope::GroupOnly, CatalogScope::Grouped, CatalogScope::Scenery] {
                        ui.selectable_value(&mut self.testing.scope, scope, scope.label());
                    }
                });
                egui::ComboBox::from_id_source("testing_category").selected_text(if self.testing.category.is_empty() { "All name hints" } else { &self.testing.category }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.testing.category, String::new(), "All name hints");
                    for category in ["Vegetation", "Fences and barriers", "Signs, poles and lights", "Street furniture", "Glass and storefront candidates", "Other scenery"] {
                        ui.selectable_value(&mut self.testing.category, category.into(), category);
                    }
                });
                ui.small("Registered entries group placements by their original attribute and collision keys. Name categories help narrow the list.");
                let key = (self.testing.scope, self.testing.missing, self.testing.filter.to_lowercase(), self.testing.category.clone());
                if self.testing.filter_key.as_ref() != Some(&key) {
                    self.testing.page = 0;
                    self.testing.filtered_indices.clear();
                    for (index, entry) in catalog.entries.iter().enumerate() {
                        let in_scope = match key.0 {
                            CatalogScope::Registered => entry.registered_archetype(),
                            CatalogScope::RegisteredModels => entry.registered_model(),
                            CatalogScope::Grouped => entry.grouped_model(),
                            CatalogScope::GroupOnly => entry.grouped_model() && !entry.registered_model(),
                            CatalogScope::Driveable => entry.registered_archetype() && entry.prop.is_some(),
                            CatalogScope::Scenery => entry.catalog_visible(),
                        };
                        if !in_scope { continue; }
                        let listed = match key.1 {
                            Missing::Any => true,
                            Missing::Physics => entry.prop.is_none(),
                            Missing::Destruction => entry.prop.as_ref().is_none_or(|p| p.destruction.is_none() && p.barrel.is_none()),
                            Missing::Particles | Missing::Audio => entry.prop.as_ref().is_none_or(|p| {
                                use rockport_assets::props::PropKind;
                                let known_effect = p.destruction.is_some() || p.barrel.as_ref().is_some_and(|r| rockport_assets::impact_fragments::street_actions(r.source.sequence_key).is_some()) || matches!(p.kind, PropKind::WaterCrashBarrel | PropKind::BreakableGlass | PropKind::CoinRelease);
                                let wood_sound = key.1 == Missing::Audio && p.barrel.as_ref().is_some_and(|r| rockport_assets::wood_impact::action_count(r.source.sequence_key).is_some());
                                let (wood_dust, hit_dust) = rockport_assets::wood_impact::source_dust(p.collision_key);
                                let dust = key.1 == Missing::Particles && (wood_dust || hit_dust || rockport_assets::impact_fragments::uses_impact_dust(p.collision_key));
                                !(known_effect || wood_sound || dust)
                            }),
                        };
                        let group_match = !key.2.is_empty() && matches!(key.0, CatalogScope::Grouped | CatalogScope::GroupOnly) && entry.original.as_ref().is_some_and(|source| source.group_placements.keys().any(|g| {
                            format!("{:08x}", g.key).contains(&key.2) || g.id.to_string() == key.2 || (g.key == 0x87de8337 && "scenery_group_door".contains(&key.2))
                        }));
                        if listed && (key.3.is_empty() || rockport_assets::catalog::visual_category(&entry.name) == key.3)
                            && (key.2.is_empty() || entry.name.to_lowercase().contains(&key.2) || entry.id.contains(&key.2) || group_match) {
                            self.testing.filtered_indices.push(index);
                        }
                    }
                    self.testing.filter_key = Some(key);
                }
                let filtered = &self.testing.filtered_indices;
                const PAGE_SIZE: usize = 48;
                let pages = filtered.len().div_ceil(PAGE_SIZE).max(1);
                self.testing.page = self.testing.page.min(pages - 1);
                ui.horizontal(|ui| {
                    if ui.add_enabled(self.testing.page > 0, egui::Button::new("Previous")).clicked() { self.testing.page -= 1; }
                    ui.label(format!("{} entries · page {}/{}", filtered.len(), self.testing.page + 1, pages));
                    if ui.add_enabled(self.testing.page + 1 < pages, egui::Button::new("Next")).clicked() { self.testing.page += 1; }
                });
                egui::ScrollArea::vertical().max_height(175.).show(ui, |ui| {
                    for index in filtered.iter().skip(self.testing.page * PAGE_SIZE).take(PAGE_SIZE) {
                        let entry = &catalog.entries[*index];
                        let source = entry.original.as_ref().unwrap();
                        let label = format!("{} · {:08x} · {} placements · {}", entry.name, source.solid_keys[0], source.placement_count, grounds::classification(entry));
                        if ui.selectable_label(self.testing.asset_index == Some(*index), label).on_hover_text(&entry.id).clicked() {
                            self.testing.asset_index = Some(*index);
                            self.selection = None;
                        }
                    }
                });
                let can_reset = self.selected_entity().is_some_and(|entity| entity.extra.contains_key("testing_initial_transform"));
                let selected = self.selected_entity().and_then(|entity| {
                    let component = entity.components.get(PROP).or_else(|| entity.components.get(VISUAL))?;
                    component.value().ok()?.get("asset")?.as_str().map(str::to_owned)
                });
                let catalog_entry = self.testing.asset_index.and_then(|index| catalog.entries.get(index));
                let inspected = match selected.as_deref() {
                    Some(id) if catalog_entry.is_none_or(|entry| entry.id != id) => catalog.entries.iter().find(|entry| entry.id == id),
                    _ => catalog_entry,
                };
                if let Some(entry) = inspected {
                    ui.label(format!("{} · {}", entry.id, grounds::classification(entry)));
                    ui.label("Source · TRACKS/L2RA.BUN and TRACKS/STREAML2RA.BUN");
                    if let Some(source) = &entry.original {
                        ui.label(format!("Representative sector {:?}, scene {}, placement {:?}, solids {:08x?}", source.sector, source.scene, source.placement, source.solid_keys));
                        if !source.group_placements.is_empty() {
                            ui.collapsing(format!("Authored scenery groups ({})", source.group_placements.len()), |ui| {
                                ui.label("Groups control original placement flags. Startup and event activation timing remain unresolved.");
                                for group in &source.representative_groups {
                                    ui.label(format!("Selected placement belongs to group {} ({:08x})", group.id, group.key));
                                }
                                let height = ui.text_style_height(&egui::TextStyle::Body);
                                egui::ScrollArea::vertical().id_source("scenery_groups").max_height(120.).show_rows(ui, height, source.group_placements.len(), |ui, range| {
                                    for (group, count) in source.group_placements.iter().skip(range.start).take(range.len()) {
                                        let name = if group.key == 0x87de8337 { " SCENERY_GROUP_DOOR" } else { "" };
                                        ui.label(format!("Group {} ({:08x}){}: {} placements", group.id, group.key, name, count));
                                    }
                                });
                            });
                        }
                        if !entry.can_preview() { ui.label(entry.diagnostic()); }
                    }
                    if entry.prop.is_none() {
                        if let Some(source) = &entry.original {
                            for record in &source.registrations {
                                ui.label(format!("Original registration {:#x}: attribute {:08x}, collision {:08x}, flags {:08x}", record.source_offset, record.attribute_key, record.collision_key, record.flags));
                                ui.label(format!("Decoded smackable layout {:?}: sequence {:08x?}, mass {:?}, fixed-contact release {:?}, raw vehicle-response byte {:?}, collision records {:?}", record.layout_offset, record.sequence_key, record.mass, record.release, record.vehicle_response_raw, record.collision_records));
                                for diagnostic in &record.diagnostics { ui.label(diagnostic); }
                            }
                            if !source.registrations.is_empty() { ui.label("Recovered parameters are evidence only; unsupported simulation is not activated by this metadata."); }
                        }
                    }
                    if let Some(prop) = &entry.prop {
                        ui.label(format!("Original solids {:08x?} · material mapping unknown", prop.solid_keys));
                        ui.label(format!("L2RA section {} · placement {} · registration {:#x}",
                            prop.identity.disk_section, prop.identity.placement_index, prop.identity.registration_offset));
                        ui.label(format!("{:?} · body half extents {:?} · mass {} · inertia {:?}",
                            prop.kind, prop.half_extents, prop.mass, prop.local_inertia));
                        if let Some(compound) = &prop.compound {
                            ui.label(format!("Original compound: {} dynamic boxes · {} world boxes · {} terrain probes",
                                compound.boxes.iter().filter(|p| p.dynamic_enabled).count(),
                                compound.boxes.iter().filter(|p| p.world_enabled).count(),
                                compound.ground_points_native.len()));
                        }
                        ui.label(format!("Collision {:08x} · vehicle feedback {} · effect references {:x?}",
                            prop.collision_key, if prop.guarded_release.is_some_and(|r| r > 0.) || prop.barrel.as_ref().is_some_and(|r| r.source.contact_release > 0.) || prop.destruction.is_some() { if prop.vehicle_unaffected { "two-way while pinned; unaffected after release" } else { "two-way before and after release" } } else if prop.vehicle_unaffected { "unaffected" } else { "two-way" }, prop.effect_references));
                        if prop.kind == rockport_assets::props::PropKind::FixedPropaneBase {
                            ui.label("The original negative detach force keeps this base fixed during BMW contact.");
                        } else if prop.kind == rockport_assets::props::PropKind::ChevronSign {
                            ui.label("Chevron detach sequence - original bound fragments - effect references partially unresolved");
                        } else if prop.kind == rockport_assets::props::PropKind::PinnedMetalPost {
                            if let Some(sequence) = &prop.barrel {
                                ui.label(format!("Metal post detach sequence · release {} · {} bound fragments", sequence.source.contact_release, sequence.fragments.len()));
                            }
                        } else if prop.kind == rockport_assets::props::PropKind::BreakableGlass {
                            if let Some(program) = &prop.barrel {
                                ui.label(format!("Glass shatter · release {} · {} bound shards", program.source.contact_release, program.fragments.len()));
                            }
                        } else if prop.kind == rockport_assets::props::PropKind::CoinRelease {
                            ui.label("Original hitcoin1 marker · coin and dust emitters · coin sounds");
                        } else if prop.barrel.as_ref().is_some_and(|r| rockport_assets::wood_impact::action_count(r.source.sequence_key).is_some()) {
                            let count = rockport_assets::wood_impact::bound_fragments(prop.collision_key);
                            if count == 0 {
                                ui.label("First qualifying impact plays the original wood break sound. The source remains movable.");
                            } else {
                                ui.label(format!("Original wood break sound and {count} detachable fragments. Each fragment carries its own impact sound."));
                                let (wood_dust,hit_dust) = rockport_assets::wood_impact::source_dust(prop.collision_key);
                                if wood_dust { ui.label("wooddust1 marker effect"); }
                                if hit_dust { ui.label("hitdust1 marker effect"); }
                            }
                        } else if let Some(program) = prop.barrel.as_ref().filter(|r| rockport_assets::impact_fragments::is_detach_program(r)) {
                            ui.label(format!("Original detach sequence · release {} · {} bound fragments", program.source.contact_release, program.fragments.len()));
                        } else if let Some(release) = prop.guarded_release {
                            ui.label(format!("Original release threshold {release} · no matching sequence action markers"));
                        } else if let Some(program) = prop.barrel.as_ref().filter(|r| r.source.sequence_key == rockport_assets::impact_fragments::SEQUENCE) {
                            ui.label(format!("Original impact sequence · {} bound fragments", program.fragments.len()));
                            if rockport_assets::impact_fragments::uses_impact_dust(prop.collision_key) {
                                ui.label("Impact emits wooddust1 and hitdust1 from their original markers.");
                            }
                        } else if let Some(program) = prop.barrel.as_ref().filter(|r| rockport_assets::impact_fragments::street_actions(r.source.sequence_key).is_some()) {
                            if program.source.sequence_key == rockport_assets::impact_fragments::SHELTER {
                                ui.label("Impact breaks the shelter into six pieces. Glass panels emit shards on contact.");
                            } else {
                                ui.label(format!("Release threshold {} · six fragments · glass, dust and coin sounds", program.source.contact_release));
                            }
                        } else if let Some(barrel) = &prop.barrel {
                            ui.label(format!("Original barrel sequence · release {} · {} bound fragments · original water emitters · original BMW impact/release sounds", barrel.source.contact_release, barrel.fragments.len()));
                        } else if prop.destruction.is_some() {
                            ui.label("Storefront sequence · original glass SFX and glasstrail1 where dependencies resolve");
                        } else {
                            ui.label("No supported detach sequence. BMW contact audio resolves from the original material mapping at runtime.");
                        }
                    } else {
                        ui.label("Decoded placement mesh · collision, material and original behavior unverified");
                    }
                }
                if !self.testing.preview_report.is_empty() {
                    ui.collapsing("Last preview resource diagnostics", |ui| {
                        egui::ScrollArea::vertical().max_height(160.).show(ui, |ui| { ui.monospace(&self.testing.preview_report); });
                    });
                }
                ui.add_enabled_ui(!playing, |ui| {
                    ui.add(egui::Slider::new(&mut self.testing.distance, 5. ..=1250.).text("Target distance (m)"));
                    place_target = ui.add_enabled(catalog_entry.is_some_and(|entry| entry.can_preview()), egui::Button::new("Load preview / set impact target")).clicked();
                    reset_object = ui.add_enabled(can_reset, egui::Button::new("Reset selected object")).clicked();
                    reset_scene = ui.button("Reset scene (undoable)").clicked();
                });
                if ui.add_enabled(self.session.is_some(), egui::Button::new("Reset BMW and target")).clicked() {
                    self.action = Some(Action::RestartImpact);
                }
                ui.collapsing("Impact results", |ui| {
                    if let Some(result) = &snapshot {
                        if ui.button("Record current run").clicked() {
                            self.testing.results.push(result.clone());
                        }
                        ui.monospace(format!("{result:#}"));
                    }
                    ui.label(format!("{} recorded runs", self.testing.results.len()));
                    if let Some(last) = self.testing.results.last() {
                        ui.collapsing("Last recorded run", |ui| { ui.monospace(format!("{last:#}")); });
                    }
                    export = ui.add_enabled(!self.testing.results.is_empty(), egui::Button::new("Export JSON")).clicked();
                });
            });
        if export {
            let path = self
                .store
                .as_ref()
                .map_or_else(|| PathBuf::from("."), |store| store.directory.clone())
                .join(format!("impact-results-{}.json", Uuid::new_v4()));
            match serde_json::to_vec_pretty(&self.testing.results)
                .map_err(|e| e.to_string())
                .and_then(|bytes| std::fs::write(&path, bytes).map_err(|e| e.to_string()))
            {
                Ok(()) => self.message(format!("Impact results exported to {}", path.display())),
                Err(e) => self.message(e),
            }
        }
        let result = if reset_scene {
            let baseline = grounds::document(&catalog);
            self.selection = None;
            self.editor.edit("Reset Testing Grounds", |doc| {
                doc.project.layers = baseline.project.layers;
                doc.layers = baseline.layers;
                Ok(())
            })
        } else if place_target {
            self.place_impact_target()
        } else if reset_object {
            self.reset_gallery_object()
        } else {
            Ok(())
        };
        if reset_scene {
            self.layer = self.editor.document().project.layers.first().map(|l| l.id);
        }
        if let Err(e) = result {
            self.message(e);
        }
    }

    fn place_impact_target(&mut self) -> Result<()> {
        let entry = self
            .testing
            .asset_index
            .and_then(|index| self.catalog.as_ref()?.entries.get(index))
            .ok_or("Select a catalog asset")?;
        // Resolve dependencies before inserting a document entity. A failed preview leaves
        // the resource visible in the catalog and reports the precise decoder diagnostic.
        let (meshes, report) = entry.load_preview().inspect_err(|error| {
            self.testing.preview_report.clone_from(error);
        })?;
        self.testing.preview_report = report;
        let preview_min_y = meshes
            .iter()
            .flat_map(|mesh| {
                mesh.indices
                    .iter()
                    .map(|&index| mesh.vertices[index as usize].position[1])
            })
            .fold(f32::INFINITY, f32::min);
        let doc = self.editor.document();
        let (layer, spawn) = doc
            .layers
            .values()
            .filter(|layer| layer.include_in_play)
            .find_map(|layer| {
                layer
                    .entities
                    .iter()
                    .find_map(|entity| entity.components.get(SPAWN))
                    .map(|component| (layer.id, component))
            })
            .ok_or("Impact lane needs an active BMW spawn")?;
        let pose = spawn.value()?;
        let position: [f32; 3] =
            serde_json::from_value(pose["position"].clone()).map_err(|e| e.to_string())?;
        let yaw = pose["yaw"].as_f64().ok_or("BMW spawn yaw is missing")? as f32;
        let position =
            Vec3::from(position) + Vec3::new(-yaw.sin(), 0., -yaw.cos()) * self.testing.distance;
        if !position.is_finite()
            || position.x.abs() >= grounds::HALF_SIZE
            || position.z.abs() >= grounds::HALF_SIZE
        {
            return Err("Impact target would be outside the testing surface".into());
        }
        let mut entity = grounds::impact_target(entry, position.x, position.z);
        if entry.prop.is_none() && preview_min_y.is_finite() {
            let pose = json!({"position": [position.x, -preview_min_y, position.z], "rotation": [0., 0., 0., 1.]});
            entity
                .extra
                .insert("testing_initial_transform".into(), pose.clone());
            entity
                .components
                .insert(TRANSFORM.into(), Component::new(pose));
        }
        let selection = Selection {
            layer,
            entity: entity.id,
            point: None,
        };
        self.editor.edit("Set impact target", |doc| {
            let is_target =
                |e: &Entity| e.extra.get("impact_target").and_then(|v| v.as_bool()) == Some(true);
            let previous: Vec<_> = doc
                .layers
                .values()
                .filter(|layer| layer.include_in_play && layer.entities.iter().any(is_target))
                .map(|layer| layer.id)
                .collect();
            for id in previous {
                doc.editable_layer(id)?.entities.retain(|e| !is_target(e));
            }
            doc.editable_layer(layer)?.entities.push(entity);
            Ok(())
        })?;
        self.selection = Some(selection);
        Ok(())
    }

    fn reset_gallery_object(&mut self) -> Result<()> {
        let selection = self.selection.ok_or("Select a gallery object")?;
        let mut entity = self
            .selected_entity()
            .ok_or("Selected object is absent")?
            .clone();
        let initial = entity
            .extra
            .get("testing_initial_transform")
            .cloned()
            .ok_or("Selected object has no generated initial position")?;
        entity
            .components
            .insert(TRANSFORM.into(), Component::new(initial));
        self.editor.edit("Reset gallery object", |doc| {
            let entity_slot = doc
                .editable_layer(selection.layer)?
                .entities
                .iter_mut()
                .find(|e| e.id == selection.entity)
                .ok_or("Selected object is absent")?;
            *entity_slot = entity;
            Ok(())
        })
    }
}
