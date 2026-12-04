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
        SceneKind::Rockport => Vec3::new(380., 180., -2440.),
        SceneKind::PropTestingGrounds => Vec3::new(17., 18., 690.),
        SceneKind::TrafficTestingGrounds => Vec3::new(49., 38., 708.),
    }
}

impl App {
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
            SceneKind::Rockport => Ok((
                Scene { meshes: Vec::new() },
                Some(Streaming::new_editor(root)?),
                None,
            )),
            SceneKind::PropTestingGrounds => Ok((grounds::preview(root)?, None, None)),
            SceneKind::TrafficTestingGrounds => {
                let grounds = rockport_runtime::traffic_grounds::preview(root)?;
                Ok((grounds.scene, None, Some(TrafficDisplay {
                    displays: grounds.displays,
                    unavailable: grounds.unavailable,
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

    pub(super) fn traffic_panel(&mut self, ctx: &egui::Context) {
        let Some(traffic) = &self.testing.traffic else {
            return;
        };
        let selected = &mut self.testing.traffic_vehicle;
        if !traffic.displays.iter().any(|row| *selected == Some(row.definition.name)) {
            *selected = traffic.displays.first().map(|row| row.definition.name);
        }
        let mut focus = None;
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
                    self.action = Some(Action::Play);
                }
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
                                let known_effect = p.destruction.is_some() || matches!(p.kind, PropKind::WaterCrashBarrel | PropKind::BreakableGlass | PropKind::CoinRelease);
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
