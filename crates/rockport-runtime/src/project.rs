//! Shared project preparation for editor and standalone. No implicit acceptance.
use crate::drive::{self, Drive};
use glam::{Mat4, Quat, Vec3};
use nfsmw_render::{Scene, SceneUpdate};
use rockport_assets::catalog::Catalog;
use rockport_document::{Diagnostic, Document, Severity, PROP, SPAWN, TRANSFORM, VISUAL};
use std::path::Path;

pub struct PreparedPlay {
    pub scene: Scene,
    pub driver: Drive,
    pub diagnostics: Vec<Diagnostic>,
    pub requested_spawn: Option<[f32; 3]>,
    pub actual_spawn: [f32; 3],
    pub document: Document,
}
impl PreparedPlay {
    pub fn requires_acceptance(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == Severity::Acknowledgement)
    }
    pub fn blocked(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == Severity::Error)
    }
}
/// CPU preparation result, free of window/GPU/audio-device ownership.
pub struct PreparedPlayTransfer {
    scene: Scene,
    driver: crate::drive::PreparedDrive,
    diagnostics: Vec<Diagnostic>,
    requested_spawn: Option<[f32; 3]>,
    actual_spawn: [f32; 3],
    document: Document,
}
impl PreparedPlayTransfer {
    pub fn activate(self) -> PreparedPlay {
        PreparedPlay {
            scene: self.scene,
            driver: self.driver.activate(),
            diagnostics: self.diagnostics,
            requested_spawn: self.requested_spawn,
            actual_spawn: self.actual_spawn,
            document: self.document,
        }
    }
}
pub fn prepare_transfer(
    root: &Path,
    document: &Document,
    catalog: &Catalog,
) -> Result<PreparedPlayTransfer, String> {
    let prepared = prepare(root, document, catalog)?;
    Ok(PreparedPlayTransfer {
        scene: prepared.scene,
        driver: prepared.driver.into_prepared()?,
        diagnostics: prepared.diagnostics,
        requested_spawn: prepared.requested_spawn,
        actual_spawn: prepared.actual_spawn,
        document: prepared.document,
    })
}

pub fn prepare(
    root: &Path,
    document: &Document,
    catalog: &Catalog,
) -> Result<PreparedPlay, String> {
    let mut diagnostics = document.play_diagnostics();
    if diagnostics.iter().any(|d| d.severity == Severity::Error) {
        return Err(diagnostics
            .iter()
            .map(|d| format!("{}: {}", d.code, d.message))
            .collect::<Vec<_>>()
            .join("\n"));
    }
    let mut spawn = None;
    for layer in document.layers.values().filter(|l| l.include_in_play) {
        for entity in &layer.entities {
            if let Some(component) = entity.components.get(SPAWN) {
                let v = component.value()?;
                let position: [f32; 3] = serde_json::from_value(
                    v.get("position").ok_or("spawn position absent")?.clone(),
                )
                .map_err(|e| e.to_string())?;
                let yaw = v
                    .get("yaw")
                    .and_then(|v| v.as_f64())
                    .ok_or("spawn yaw absent")? as f32;
                if !Vec3::from(position).is_finite() || !yaw.is_finite() {
                    return Err("nonfinite spawn".into());
                }
                spawn = Some((Vec3::from(position), yaw));
            }
        }
    }
    let kind = document.scene_kind().ok_or("Unsupported scene profile")?;
    let testing = kind == rockport_document::SceneKind::PropTestingGrounds;
    if testing && spawn.is_none() {
        spawn = Some((crate::testing_grounds::SPAWN_POSITION, 0.));
    }
    let traffic_target = if kind == rockport_document::SceneKind::TrafficTestingGrounds {
        let name = document.project.extra
            .get(crate::traffic_grounds::TARGET_FIELD)
            .and_then(serde_json::Value::as_str)
            .ok_or("select a parked collision target in Traffic Testing Grounds")?;
        if spawn.is_none() {
            spawn = Some((crate::traffic_grounds::START, 0.));
        }
        Some(crate::traffic_grounds::parked_target(root, name)
            .map_err(|error| format!("parked target {name}: {error}"))?)
    } else {
        None
    };
    let (authored_props, prop_diagnostics) = crate::project_props::prepare(document, catalog);
    let drive::LoadedWorld {
        mut scene,
        mut driver,
        rockport_loader,
        ..
    } = drive::load_world(root, spawn, kind, &authored_props)
        .map_err(|e| format!("spawn/world validation: {e}"))?;
    driver.set_recording_projection(true);
    driver
        .vehicle
        .set_native_transmission_mode(nfsmw_vehicle::native_manual::TransmissionMode::Manual);
    let actual_spawn = driver.vehicle.state.position.to_array();
    if let Some((requested, _)) = spawn {
        if requested.distance(driver.vehicle.state.position) > 1e-5 {
            diagnostics.push(Diagnostic {
                code: "spawn.height_adjustment".into(),
                severity: Severity::Acknowledgement,
                entity: None,
                message: format!(
                    "Requested {:?}; constructor admits {:?}. Explicit acceptance required.",
                    requested.to_array(),
                    actual_spawn
                ),
            });
        }
    }
    for layer in document.layers.values().filter(|l| l.include_in_play) {
        for entity in &layer.entities {
            if let Err(error) = entity_scene(entity, catalog) {
                diagnostics.push(Diagnostic {
                    code: "asset.unavailable".into(),
                    severity: Severity::Acknowledgement,
                    entity: Some(entity.id),
                    message: error,
                });
            }
        }
    }
    if let Some(loader) = rockport_loader {
        driver.enable_rockport_with_loader(root, &mut scene, loader)?;
    }
    diagnostics.extend(prop_diagnostics);
    if testing {
        let targets = document
            .layers
            .values()
            .filter(|layer| layer.include_in_play)
            .flat_map(|layer| &layer.entities)
            .filter(|entity| {
                entity
                    .extra
                    .get("impact_target")
                    .and_then(|value| value.as_bool())
                    == Some(true)
            });
        for target in targets.take(1) {
            let asset = target
                .components
                .get(PROP)
                .or_else(|| target.components.get(VISUAL))
                .and_then(|component| component.value().ok())
                .and_then(|value| value["asset"].as_str().map(str::to_owned));
            if let Some(asset) = asset {
                let body_id = authored_props
                    .iter()
                    .find(|(id, _)| *id == target.id)
                    .map_or(0, |(_, prop)| prop.identity.registration_offset as u64);
                driver.props.impact_test =
                    Some(crate::testing_grounds::ImpactTest::new(asset, body_id));
            }
        }
    }
    driver.props.add_authored(authored_props);
    let colliders = crate::project_colliders::prepare(root, document);
    diagnostics.retain(|d| d.code != "collider.not_implemented");
    diagnostics.extend(colliders.diagnostics);
    let mut faces: Vec<_> = colliders.colliders.into_iter().flat_map(|(_, faces)| faces).collect();
    if let Some((target, target_faces)) = traffic_target {
        scene.meshes.extend(target.meshes);
        faces.extend(target_faces);
    }
    driver.set_custom_colliders(faces)?;
    Ok(PreparedPlay {
        scene,
        driver,
        diagnostics,
        requested_spawn: spawn.map(|s| s.0.to_array()),
        actual_spawn,
        document: document.clone(),
    })
}
pub fn entity_scene(
    entity: &rockport_document::Entity,
    catalog: &Catalog,
) -> Result<Option<Scene>, String> {
    if entity.components.contains_key(PROP) {
        crate::project_props::source(entity, catalog, 0xc000_0000)?;
    }
    let Some(visual) = entity
        .components
        .get(PROP)
        .or_else(|| entity.components.get(VISUAL))
    else {
        return Ok(None);
    };
    let value = visual.value()?;
    let reference = value
        .get("asset")
        .and_then(|v| v.as_str())
        .ok_or("visual asset reference absent")?;
    let transform = entity
        .components
        .get(TRANSFORM)
        .ok_or("visual transform absent")?
        .value()?;
    let position: [f32; 3] =
        serde_json::from_value(transform.get("position").ok_or("position absent")?.clone())
            .map_err(|e| e.to_string())?;
    let rotation: [f32; 4] =
        serde_json::from_value(transform.get("rotation").ok_or("rotation absent")?.clone())
            .map_err(|e| e.to_string())?;
    let q = Quat::from_array(rotation);
    if !q.is_finite() || (q.length_squared() - 1.).abs() > 0.001 {
        return Err("rotation must be a unit quaternion".into());
    }
    catalog
        .instance(
            reference,
            Mat4::from_rotation_translation(q, position.into()),
            &entity.id.to_string(),
        )
        .map(Some)
}
/// Own visual residency never participates in Rockport native scene visibility.
struct ResidentVisual {
    id: u32,
    bytes: u64,
}
pub struct LayerVisuals {
    resident: std::collections::BTreeMap<uuid::Uuid, ResidentVisual>,
    next: u32,
    revision: u64,
    settled_view: Option<(Vec3, bool)>,
}
impl Default for LayerVisuals {
    fn default() -> Self {
        Self {
            resident: Default::default(),
            next: 0x80000000,
            revision: u64::MAX,
            settled_view: None,
        }
    }
}
impl LayerVisuals {
    pub fn update(
        &mut self,
        document: &Document,
        catalog: &Catalog,
        eye: Vec3,
        play: bool,
        revision: u64,
    ) -> (Vec<SceneUpdate>, Vec<String>) {
        let mut updates = Vec::new();
        let mut errors = Vec::new();
        let changed = self.revision != revision;
        if !changed && self.settled_view == Some((eye, play)) {
            return (updates, errors);
        }
        self.settled_view = None;
        if changed {
            for (_, resident) in std::mem::take(&mut self.resident) {
                updates.push(SceneUpdate::Unload { id: resident.id });
            }
            self.revision = revision;
        }
        let mut wanted = std::collections::HashSet::new();
        let prop_draw_ids = crate::project_props::draw_ids(document);
        let mut bytes = 0u64;
        for layer in
            document
                .layers
                .values()
                .filter(|l| if play { l.include_in_play } else { l.visible })
        {
            for entity in &layer.entities {
                let prop = entity.components.contains_key(PROP);
                if !prop && !entity.components.contains_key(VISUAL) {
                    continue;
                }
                let limit = if self.resident.contains_key(&entity.id) {
                    650.
                } else {
                    450.
                };
                if !(play && prop) && Vec3::from(entity.position()).distance(eye) > limit {
                    continue;
                }
                // GPU ownership and its payload size survive until revision or
                // eviction. Reopening the original sector here would decode an
                // already resident prop on every editor/standalone frame.
                let (payload, scene) = if let Some(resident) = self.resident.get(&entity.id) {
                    (resident.bytes, None)
                } else {
                    match entity_scene(entity, catalog) {
                        Ok(Some(scene)) => (nfsmw_render::scene_payload_bytes(&scene), Some(scene)),
                        Ok(None) => continue,
                        Err(error) => {
                            errors.push(error);
                            continue;
                        }
                    }
                };
                bytes += payload;
                if bytes > 64 * 1024 * 1024 {
                    errors.push("Custom visual budget exceeded (64 MiB payload); remaining objects not rendered".into());
                    continue;
                }
                wanted.insert(entity.id);
                if let Some(scene) = scene {
                    let id = if prop {
                        prop_draw_ids[&entity.id]
                    } else {
                        let id = self.next;
                        self.next = self.next.checked_add(1).expect("visual handle exhausted");
                        id
                    };
                    self.resident
                        .insert(entity.id, ResidentVisual { id, bytes: payload });
                    updates.push(SceneUpdate::Load { id, scene });
                }
            }
        }
        let evict: Vec<_> = self
            .resident
            .keys()
            .filter(|id| !wanted.contains(id))
            .copied()
            .collect();
        for entity in evict {
            if let Some(resident) = self.resident.remove(&entity) {
                updates.push(SceneUpdate::Unload { id: resident.id });
            }
        }
        if errors.is_empty() {
            self.settled_view = Some((eye, play));
        }
        (updates, errors)
    }
}

struct ProjectDriver {
    driver: Drive,
    document: Document,
    catalog: Catalog,
    visuals: LayerVisuals,
}

impl nfsmw_render::Driver for ProjectDriver {
    fn reset(&mut self) {
        self.driver.reset();
    }
    fn step(&mut self, input: nfsmw_render::DrivingInput, dt: f32) {
        self.driver.step(input, dt);
    }
    fn frame(&self) -> nfsmw_render::DrivingFrame {
        self.driver.frame()
    }
    fn presentation_started(&mut self) {
        self.driver.presentation_started();
    }
    fn presentation_paused(&mut self, paused: bool) {
        self.driver.presentation_paused(paused);
    }
    fn update_visuals(&mut self, dt: f32) {
        self.driver.update_visuals(dt);
    }
    fn hud_assets(&self) -> Option<nfsmw_render::hud::HudAssets> {
        self.driver.hud_assets()
    }
    fn hud_frame(&self) -> nfsmw_render::hud::HudState {
        self.driver.hud_frame()
    }
    fn sectors_ready(&mut self, ids: &[u32]) {
        self.driver.sectors_ready(ids);
    }
    fn residency_scene_updates(&self) -> Vec<SceneUpdate> {
        self.driver.residency_scene_updates()
    }
    fn rendered_props(&mut self, instances: &[(u32, usize)]) {
        self.driver.rendered_props(instances);
    }
    fn take_scene_updates(&mut self) -> Vec<SceneUpdate> {
        let mut updates = self.driver.take_scene_updates();
        let (extra, errors) = self.visuals.update(
            &self.document,
            &self.catalog,
            self.driver.vehicle.state.position,
            true,
            0,
        );
        updates.extend(extra);
        for e in errors {
            eprintln!("{e}");
        }
        updates
    }
    fn telemetry(&self) -> String {
        self.driver.telemetry()
    }
    fn status(&self) -> &'static str {
        self.driver.status()
    }
}

pub fn run_cli(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::{IsTerminal, Write};
    let mut root = std::env::var_os("NFS_MW_ROOT")
        .or_else(|| std::env::var_os("NFSMW_GAME_ROOT"))
        .map(std::path::PathBuf::from);
    let mut project = None;
    let mut validate = false;
    let mut audio = true;
    let mut at = 0;
    while at < args.len() {
        match args[at].as_str() {
            "--project" => {
                at += 1;
                project = Some(std::path::PathBuf::from(
                    args.get(at).ok_or("--project requires a path")?,
                ));
            }
            "--game-root" => {
                at += 1;
                root = Some(std::path::PathBuf::from(
                    args.get(at).ok_or("--game-root requires a path")?,
                ));
            }
            "--validate-project" => validate = true,
            "--no-audio" => audio = false,
            other => return Err(format!("unsupported project option: {other}").into()),
        }
        at += 1;
    }
    let root = root.ok_or("set NFS_MW_ROOT or --game-root")?;
    let project = project.ok_or("--project required")?;
    let directory = if project.is_file() {
        project.parent().ok_or("project parent absent")?.to_owned()
    } else {
        project
    };
    let document = rockport_document::storage::read_project(&directory)?;
    let catalog = Catalog::load(&root)?;
    let mut prepared = prepare(&root, &document, &catalog)?;
    for diagnostic in &prepared.diagnostics {
        println!(
            "{:?} {}: {}",
            diagnostic.severity, diagnostic.code, diagnostic.message
        );
    }
    if prepared.blocked() {
        return Err("project cannot run".into());
    }
    if validate {
        println!(
            "Project structurally valid; {} session acknowledgements required",
            prepared.diagnostics.len()
        );
        return Ok(());
    }
    if prepared.requires_acceptance() {
        if !std::io::stdin().is_terminal() {
            return Err("explicit acceptance required; refusing noninteractive launch".into());
        }
        print!("Accept these omissions/height adjustments for this session? Type YES: ");
        std::io::stdout().flush()?;
        let mut line = String::new();
        std::io::stdin().read_line(&mut line)?;
        if line.trim() != "YES" {
            return Err("launch cancelled".into());
        }
    }
    if audio {
        if let Err(e) = prepared.driver.enable_audio(&root) {
            eprintln!("Audio unavailable: {e}");
        }
    }
    let options = nfsmw_render::Options {
        title: "Rockport Engine — project runtime".into(),
        width: 1280,
        height: 720,
        camera_limits: Some(nfsmw_render::CameraLimits {
            near: 0.05,
            far: 1500.,
            min_distance: 0.1,
            max_distance: 2000.,
        }),
        ..Default::default()
    };
    let session_document = document.clone();
    let driver = ProjectDriver {
        driver: prepared.driver,
        document,
        catalog,
        visuals: LayerVisuals::default(),
    };
    rockport_desktop::driving::run_driving(
        prepared.scene,
        options,
        crate::session::SessionDriver::new(driver, &session_document)?,
        false,
    )
}

#[cfg(test)]
mod visual_residency_tests {
    use super::*;
    use rockport_assets::catalog::CatalogEntry;

    #[test]
    fn resident_visual_does_not_redecode_and_revision_releases_ownership() {
        let mut catalog = Catalog {
            entries: vec![CatalogEntry {
                id: "fixture/visual".into(),
                name: "resident visual".into(),
                original: None,
                prop: None,
                bounds: [Vec3::ZERO, Vec3::ONE],
                meshes: crate::testing_grounds::terrain().0.meshes,
            }],
        };
        let mut document = Document::default();
        let lane = document.add_layer("visuals");
        let entity =
            crate::testing_grounds::asset_entity(&catalog.entries[0], "resident".into(), 0., 0.);
        let entity_id = entity.id;
        document
            .layers
            .get_mut(&lane)
            .unwrap()
            .entities
            .push(entity);
        let mut visuals = LayerVisuals::default();
        let (updates, errors) = visuals.update(&document, &catalog, Vec3::ZERO, false, 0);
        assert!(errors.is_empty());
        assert!(matches!(updates.as_slice(), [SceneUpdate::Load { .. }]));
        let resident = &visuals.resident[&entity_id];
        let draw_id = resident.id;
        assert!(resident.bytes > 0);

        // A second decode would fail now. Existing GPU ownership must not
        // depend on reopening the source until the document changes.
        catalog.entries[0].meshes.clear();
        for _ in 0..10 {
            let (updates, errors) = visuals.update(&document, &catalog, Vec3::ZERO, false, 0);
            assert!(updates.is_empty());
            assert!(errors.is_empty());
        }
        let (updates, errors) = visuals.update(&document, &catalog, Vec3::X * 600., false, 0);
        assert!(updates.is_empty());
        assert!(errors.is_empty());
        let (updates, errors) = visuals.update(&document, &catalog, Vec3::ZERO, false, 1);
        assert!(matches!(updates.as_slice(), [SceneUpdate::Unload { id }] if *id == draw_id));
        assert_eq!(errors.len(), 1);
        assert!(visuals.resident.is_empty());
    }
}
