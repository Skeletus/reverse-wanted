//! Session-owned original props. No document or original asset is mutated.
//! Host physics is provisional; see analysis/m6.3/DYNAMIC-PHYSICS.md.
use crate::destruction::{DestructionCommand, StorefrontProgram, StorefrontSequence};
use crate::fragment_effects::{FragmentEffectProgram, FragmentEffectState};
use glam::{Mat4, Quat, Vec3};
use nfsmw_render::{InstanceTransform, Scene, SceneUpdate};
use nfsmw_vehicle::native_prop_release::PinState;
use nfsmw_vehicle::{
    dynamic_props::{DynamicBody, PropImpact, StepReport, VehicleFeedback},
    native_rigidbody::{NativeForceAccumulator, NativeRigidBody},
};
use rockport_assets::destruction::StorefrontResources;
use rockport_assets::props::OriginalProp;
use std::collections::{BTreeMap, BTreeSet};
use std::{path::Path, sync::Arc};

const MAX_DESTRUCTION_OWNERS: usize = 2 + crate::project_props::MAX_AUTHORED_PROPS;
const FRAGMENT_RENDER_BASE: u32 = 0xd000_0000;

/// Original sequence request. Consumers must resolve its resource and marker
/// semantics; an unresolved request is never replaced by a generic effect.
#[derive(Clone, Debug)]
pub struct PropEffectRequest {
    pub owner: u64,
    pub identity: rockport_assets::props::NativePropIdentity,
    pub source_body_pose: Mat4,
    /// Retain the actual contact context for original event-vector consumers.
    /// No guessed velocity/gain conversion is performed at the queue boundary.
    pub impact: Option<PropImpact>,
    pub world_contact: Option<nfsmw_vehicle::static_collision::Contact>,
    pub collision_root_index: usize,
    pub resolved_pose: Option<Mat4>,
    pub resolved_vector: Option<Vec3>,
    pub simulation_tick: u64,
    pub time_seconds: f64,
    pub action_index: usize,
    pub resource_name: String,
    pub marker_key: u32,
    pub raw_words: [u32; 8],
}
struct DestructionPreload {
    resources: Arc<StorefrontResources>,
    program: Arc<StorefrontProgram>,
    fragment_program: Arc<FragmentEffectProgram>,
    scenes: Vec<Scene>,
}
struct FragmentInstance {
    owner: u64,
    render_id: u32,
    scene_id: u32,
    local_center: Vec3,
    source_pose_inverse: Mat4,
    gpu_ready: bool,
    rendered: Option<bool>,
    invisible_ticks: u32,
    invisible_duration: f32,
    collision_root_index: usize,
    effect_state: FragmentEffectState,
}
#[derive(Default)]
pub struct PropRuntime {
    pub bodies: Vec<DynamicBody>,
    pub originals: BTreeMap<u64, OriginalProp>,
    impacted: BTreeSet<u64>,
    hidden: BTreeSet<u64>,
    departed: BTreeMap<u64, (f32, bool)>,
    pub last_report: StepReport,
    authored: BTreeMap<u64, OriginalProp>,
    pending_authored: BTreeMap<u64, OriginalProp>,
    authored_uuids: BTreeMap<u64, uuid::Uuid>,
    destruction_preload: Option<DestructionPreload>,
    sequences: BTreeMap<u64, StorefrontSequence>,
    destruction_slots: BTreeMap<u64, u32>,
    fragments: BTreeMap<u64, FragmentInstance>,
    pending_fragment_updates: Vec<SceneUpdate>,
    effect_requests: Vec<PropEffectRequest>,
    destruction_diagnostics: BTreeMap<u64, String>,
    simulation_ticks: u64,
    particles: Option<crate::environment_particles::EnvironmentParticles>,
    particle_textures:
        BTreeMap<u32, rockport_assets::destruction_particle_textures::ParticleTexture>,
}

fn body(source: &OriginalProp) -> DynamicBody {
    let (_, rotation, _) = source.original_pose.to_scale_rotation_translation();
    let mut body = NativeRigidBody {
        position: source
            .original_pose
            .transform_point3(source.local_center)
            .to_array(),
        velocity: [0.; 3],
        angular_velocity: [0.; 3],
        quaternion: rotation.to_array(),
        orientation: [0.; 16],
        world_inverse_inertia: [0.; 16],
        local_inertia: source.local_inertia.to_array(),
        local_com_offset: [0.; 3],
        inverse_mass: source.mass.recip(),
        forces: NativeForceAccumulator::default(),
        awake: false,
    };
    body.refresh_orientation();
    let mut dynamic = DynamicBody::new(
        source.identity.registration_offset as u64,
        body,
        source.half_extents,
    );
    dynamic.vehicle_feedback = if source.vehicle_unaffected {
        VehicleFeedback::Unaffected
    } else {
        VehicleFeedback::TwoWay
    };
    if let Some(resources) = &source.destruction {
        // The caller admits only the recovered initially pinned storefront
        // owner profile; positive thresholds alone do not classify other props.
        dynamic.pin = Some(PinState {
            pinned: true,
            threshold: resources.source.contact_release,
        });
    }
    dynamic
}
impl PropRuntime {
    /// Preload original resources before GPU-ready source admission. This enables
    /// the explicitly inspected destruction preview; unresolved effects remain
    /// queued original requests rather than fabricated playback.
    pub fn preload_destruction(
        &mut self,
        root: &Path,
        resources: Arc<StorefrontResources>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if !self.sequences.is_empty() || !self.fragments.is_empty() {
            return Err("cannot replace destruction resources during an active session".into());
        }
        let program = Arc::new(StorefrontProgram::from_resources(&resources)?);
        let fragment_program = Arc::new(FragmentEffectProgram::from_resources(&resources)?);
        let scenes = rockport_assets::destruction_visuals::load(root, &resources)?;
        if scenes.len() != resources.fragments.len() {
            return Err("original fragment visual/profile mismatch".into());
        }
        let particles = crate::environment_particles::EnvironmentParticles::new(
            rockport_assets::particles::load(root)?,
        )?;
        let particle_textures = rockport_assets::destruction_particle_textures::load(root)?;
        self.destruction_preload = Some(DestructionPreload {
            resources,
            program,
            fragment_program,
            scenes,
        });
        self.particles = Some(particles);
        self.particle_textures = particle_textures;
        Ok(())
    }
    pub fn take_effect_requests(&mut self) -> Vec<PropEffectRequest> {
        std::mem::take(&mut self.effect_requests)
    }
    pub fn take_named_effect_requests(&mut self, name: &str) -> Vec<PropEffectRequest> {
        let (selected, pending) = std::mem::take(&mut self.effect_requests)
            .into_iter()
            .partition(|request: &PropEffectRequest| request.resource_name == name);
        self.effect_requests = pending;
        selected
    }
    fn admit_destruction(&mut self, id: u64, source: &OriginalProp) -> bool {
        let Some(resources) = &source.destruction else {
            return true;
        };
        let Some(preload) = &self.destruction_preload else {
            self.destruction_diagnostics.insert(
                id,
                "destruction not admitted: original resources not preloaded".into(),
            );
            return false;
        };
        if resources.source.key != preload.resources.source.key
            || source.gravity_y != preload.resources.fragment.gravity_y
        {
            self.destruction_diagnostics.insert(
                id,
                "destruction profile does not match preloaded resources".into(),
            );
            return false;
        }
        let Some(slot) = (0..MAX_DESTRUCTION_OWNERS as u32)
            .find(|slot| !self.destruction_slots.values().any(|used| used == slot))
        else {
            self.destruction_diagnostics
                .insert(id, "destruction owner capacity reached".into());
            return false;
        };
        self.destruction_slots.insert(id, slot);
        self.sequences.insert(
            id,
            StorefrontSequence::new(source.identity, Arc::clone(&preload.program), true),
        );
        true
    }
    fn remove_fragment_owner(&mut self, owner: u64) {
        if let Some(particles) = &mut self.particles {
            particles.remove_owner(owner);
        }
        let removed: Vec<_> = self
            .fragments
            .iter()
            .filter(|(_, f)| f.owner == owner)
            .map(|(id, f)| (*id, f.render_id))
            .collect();
        for (id, render_id) in removed {
            self.fragments.remove(&id);
            self.bodies.retain(|body| body.id != id);
            self.pending_fragment_updates
                .push(SceneUpdate::Unload { id: render_id });
        }
        self.sequences.remove(&owner);
        self.destruction_slots.remove(&owner);
        self.destruction_diagnostics.remove(&owner);
        self.effect_requests
            .retain(|request| request.owner != owner);
    }
    fn spawn_fragment(
        &mut self,
        owner: u64,
        fragment_index: usize,
        source: &OriginalProp,
        parent_body_pose: Mat4,
    ) -> bool {
        let Some(preload) = &self.destruction_preload else {
            return false;
        };
        let Some(slot) = self.destruction_slots.get(&owner) else {
            return false;
        };
        let Some(fragment) = preload.resources.fragments.get(fragment_index) else {
            return false;
        };
        let Some(original_scene) = preload.scenes.get(fragment_index) else {
            return false;
        };
        let Some(collision_root_index) = preload
            .resources
            .collision_parts
            .iter()
            .position(|part| part.source_offset == fragment.collision.source_offset)
        else {
            return false;
        };
        let render_id = FRAGMENT_RENDER_BASE + slot * 8 + fragment_index as u32;
        let id = (1u64 << 62) | render_id as u64;
        if self.fragments.contains_key(&id) {
            return false;
        }
        let physics_to_render =
            |v: [i16; 3]| Vec3::new(v[2] as f32, v[1] as f32, v[0] as f32) * 0.001;
        // 620b90 child translation is relative to the parent's BODY-centered
        // transform. RenderConn separately subtracts the child's source center.
        let translation = physics_to_render(fragment.collision.translation_i16);
        let center = physics_to_render(fragment.collision.center_i16);
        let q = fragment.collision.quaternion_i16.map(|n| n as f32 / 32767.);
        let child_rotation = Quat::from_xyzw(-q[2], -q[1], -q[0], q[3]);
        let pose = parent_body_pose * Mat4::from_rotation_translation(child_rotation, translation);
        let (_, rotation, position) = pose.to_scale_rotation_translation();
        let inertia = fragment.native_local_inertia;
        let half = fragment.native_half_extents;
        let mut native = NativeRigidBody {
            position: position.to_array(),
            velocity: [0.; 3],
            angular_velocity: [0.; 3],
            quaternion: rotation.to_array(),
            orientation: [0.; 16],
            world_inverse_inertia: [0.; 16],
            local_inertia: [inertia.z, inertia.y, inertia.x],
            local_com_offset: [0.; 3],
            inverse_mass: preload.resources.fragment.mass.recip(),
            forces: NativeForceAccumulator::default(),
            awake: true,
        };
        native.refresh_orientation();
        let mut body = DynamicBody::new(id, native, Vec3::new(half.z, half.y, half.x));
        body.vehicle_feedback = if preload.resources.fragment.vehicle_unaffected {
            VehicleFeedback::Unaffected
        } else {
            VehicleFeedback::TwoWay
        };
        body.pin = Some(PinState {
            pinned: false,
            threshold: preload.resources.fragment.contact_release,
        });
        let mut scene = original_scene.clone();
        for mesh in &mut scene.meshes {
            mesh.name = format!(
                "{}:{}:{}:m63",
                source.identity.scene_id, render_id, mesh.name
            );
            for vertex in &mut mesh.vertices {
                vertex.position = source
                    .original_pose
                    .transform_point3(Vec3::from(vertex.position))
                    .to_array();
                vertex.normal = source
                    .original_pose
                    .transform_vector3(Vec3::from(vertex.normal))
                    .normalize_or_zero()
                    .to_array();
            }
        }
        self.pending_fragment_updates.push(SceneUpdate::Load {
            id: render_id,
            scene,
        });
        self.bodies.push(body);
        self.fragments.insert(
            id,
            FragmentInstance {
                owner,
                render_id,
                scene_id: source.identity.scene_id,
                local_center: center,
                source_pose_inverse: source.original_pose.inverse(),
                gpu_ready: false,
                rendered: None,
                invisible_ticks: 0,
                invisible_duration: preload.resources.fragment.field_c141f7f8,
                collision_root_index,
                effect_state: FragmentEffectState::default(),
            },
        );
        true
    }
    fn destroy_released(&mut self, id: u64, impact: &PropImpact) {
        let Some(source) = self.originals.get(&id).cloned() else {
            return;
        };
        let Some(body) = self.bodies.iter().find(|b| b.id == id) else {
            return;
        };
        let parent_body_pose = Mat4::from_rotation_translation(
            Quat::from_array(body.body.quaternion),
            Vec3::from(body.body.position),
        );
        let Some(sequence) = self.sequences.get_mut(&id) else {
            return;
        };
        let commands = sequence.world_detached();
        for command in commands {
            match command {
                DestructionCommand::Effect {
                    action_index,
                    resource_name,
                    marker_key,
                    raw_words,
                } => {
                    // EPlayObjectEffect resolves only this body's immediate
                    // children. A missing marker is a completed native no-op,
                    // not an unsupported effect waiting for a consumer.
                    let Some(preload) = &self.destruction_preload else {
                        continue;
                    };
                    let Some((resolved_pose, resolved_vector)) =
                        crate::prop_effect_dispatch::resolve_script_effect(
                            &preload.resources,
                            parent_body_pose,
                            marker_key,
                            &raw_words,
                            false,
                        )
                    else {
                        continue;
                    };
                    if self.effect_requests.len() < MAX_DESTRUCTION_OWNERS * 10 {
                        self.effect_requests.push(PropEffectRequest {
                            owner: id,
                            identity: source.identity,
                            source_body_pose: parent_body_pose,
                            impact: Some(impact.clone()),
                            world_contact: None,
                            collision_root_index: 0,
                            resolved_pose: Some(resolved_pose),
                            resolved_vector: Some(resolved_vector),
                            simulation_tick: self.simulation_ticks,
                            time_seconds: self.simulation_ticks as f64 / 120.,
                            action_index,
                            resource_name,
                            marker_key,
                            raw_words,
                        });
                    }
                }
                DestructionCommand::Fragment {
                    fragment_index,
                    marker_key,
                    ..
                } => {
                    let success =
                        self.spawn_fragment(id, fragment_index, &source, parent_body_pose);
                    let result = self
                        .sequences
                        .get_mut(&id)
                        .expect("admitted sequence")
                        .fragment_spawn_result(marker_key, success);
                    if matches!(result, Ok(Some(DestructionCommand::HideSource { .. }))) {
                        self.hidden.insert(id);
                        self.bodies.retain(|body| body.id != id);
                        self.sequences
                            .get_mut(&id)
                            .expect("admitted sequence")
                            .owner_teardown();
                    }
                }
                DestructionCommand::MissingFragmentMarker { .. } => {}
                DestructionCommand::HideSource { .. } => {
                    unreachable!("hide is acknowledged after successful native fragment creation")
                }
            }
        }
        self.bodies.sort_by_key(|body| body.id);
    }

    pub fn add_authored(&mut self, sources: Vec<(uuid::Uuid, OriginalProp)>) {
        for (uuid, source) in sources {
            let id = source.identity.registration_offset as u64;
            self.authored_uuids.insert(id, uuid);
            self.pending_authored.insert(id, source);
        }
    }
    pub fn mark_visual_ready(&mut self, ids: &[u32], now: f32) {
        for fragment in self.fragments.values_mut() {
            if ids.contains(&fragment.render_id) {
                fragment.gpu_ready = true;
            }
        }
        let ready: Vec<_> = self
            .pending_authored
            .iter()
            .filter(|(_, p)| ids.contains(&p.identity.disk_section))
            .map(|(id, _)| *id)
            .collect();
        for id in ready {
            self.authored
                .insert(id, self.pending_authored.remove(&id).expect("pending prop"));
        }
        self.sync(self.originals.values().cloned().collect::<Vec<_>>(), now);
    }
    /// GPU-ready ownership only. Stable file offsets are independent of ECS IDs.
    pub fn sync(&mut self, sources: impl IntoIterator<Item = OriginalProp>, now: f32) {
        let mut sources: BTreeMap<_, _> = sources
            .into_iter()
            .map(|p| (p.identity.registration_offset as u64, p))
            .collect();
        sources.extend(self.authored.iter().map(|(id, p)| (*id, p.clone())));
        let removed: Vec<_> = self
            .originals
            .keys()
            .filter(|id| !sources.contains_key(id))
            .copied()
            .collect();
        for id in removed {
            let changed = self.impacted.remove(&id) | self.hidden.remove(&id);
            self.departed.insert(id, (now, changed));
            self.originals.remove(&id);
            self.remove_fragment_owner(id);
        }
        self.bodies
            .retain(|b| sources.contains_key(&b.id) || self.fragments.contains_key(&b.id));
        for (id, source) in sources {
            if self.originals.contains_key(&id) {
                continue;
            }
            // Native unload stores hidden bits, not moved rigid-body trajectories.
            let hidden = self
                .departed
                .remove(&id)
                .is_some_and(|(time, changed)| changed && now <= time + 180.);
            if hidden {
                self.hidden.insert(id);
            } else if self.admit_destruction(id, &source) {
                self.bodies.push(body(&source));
            }
            self.originals.insert(id, source);
        }
        self.bodies.sort_by_key(|b| b.id);
        // This supported catalog has294 registrations; metadata remains bounded
        // even when all original sectors have been visited.
        self.departed.retain(|_, (time, _)| now <= *time + 180.);
    }
    /// Single-view host adapter for the native actually-rendered-frame test.
    /// Explicit GPU completion protects pending uploads; headless runs retain
    /// unknown visibility and never invent an invisible countdown.
    pub fn rendered_props(&mut self, rendered: &[(u32, usize)]) {
        let rendered: BTreeSet<_> = rendered.iter().copied().collect();
        for fragment in self.fragments.values_mut() {
            if fragment.gpu_ready {
                let visible = rendered.contains(&(fragment.scene_id, fragment.render_id as usize));
                fragment.rendered = Some(visible);
                if visible {
                    fragment.invisible_ticks = 0;
                }
            }
        }
    }
    fn retire_invisible_fragments(&mut self) {
        let mut expired = Vec::new();
        for (id, fragment) in &mut self.fragments {
            match fragment.rendered {
                Some(true) => fragment.invisible_ticks = 0,
                Some(false) => {
                    fragment.invisible_ticks = fragment.invisible_ticks.saturating_add(1);
                    // Integer fixed ticks avoid accumulating timer rounding;
                    // this is the 120 Hz host scheduling of the source duration.
                    if fragment.invisible_ticks as f64 / 120. >= fragment.invisible_duration as f64
                    {
                        expired.push((*id, fragment.render_id));
                    }
                }
                None => {}
            }
        }
        for (id, render_id) in expired {
            self.fragments.remove(&id);
            self.bodies.retain(|body| body.id != id);
            self.pending_fragment_updates
                .push(SceneUpdate::Unload { id: render_id });
        }
    }
    pub fn record(&mut self, report: StepReport) {
        self.retire_invisible_fragments();
        self.simulation_ticks = self.simulation_ticks.saturating_add(1);
        for sequence in self.sequences.values_mut() {
            sequence.tick();
        }
        for fragment in self.fragments.values_mut() {
            fragment.effect_state.tick();
        }
        // These are actual host solver responses, not overlap notifications.
        // Positive speculative swept impulses remain a documented timing adapter:
        // the source notification happens at its own native collision time.
        for impact in &report.impacts {
            self.fragment_contact(
                impact.id,
                impact.relative_velocity,
                impact.prop_linear_impulse.length(),
                Some(impact.clone()),
                None,
            );
        }
        for (id, contact) in &report.world_contacts {
            self.fragment_contact(
                *id,
                contact.relative_velocity,
                contact.normal_impulse,
                None,
                Some(contact.clone()),
            );
        }
        let mut released = BTreeMap::new();
        for impact in &report.impacts {
            if let Some(source) = self.originals.get(&impact.id) {
                if source.destruction.is_none() || impact.released {
                    self.impacted.insert(impact.id);
                }
                if source.destruction.is_some() && impact.released {
                    released.entry(impact.id).or_insert_with(|| impact.clone());
                }
            }
        }
        for (id, impact) in released {
            self.destroy_released(id, &impact);
        }
        self.advance_particles();
        self.last_report = report;
    }
    fn advance_particles(&mut self) {
        let Some(particles) = &mut self.particles else {
            return;
        };
        self.effect_requests.retain(|request| {
            if request.resource_name != "glasstrail1" {
                return true;
            }
            let (Some(pose), Some(vector)) = (request.resolved_pose, request.resolved_vector)
            else {
                return true;
            };
            // Explicit reproducible host seed ownership. The original engine
            // shares RNG with other effects; this does not claim that ordering.
            let seed = (request.owner as u32).wrapping_mul(0x9e3779b9)
                ^ (request.simulation_tick as u32).rotate_left(11)
                ^ (request.collision_root_index as u32).rotate_left(23)
                ^ request.action_index as u32;
            if let Err(error) = particles.spawn_glass_owned(request.owner, pose, vector, seed) {
                self.destruction_diagnostics.insert(
                    request.owner,
                    format!("original glasstrail1 rejected: {error}"),
                );
            }
            false
        });
        particles.tick();
    }
    /// Full transient frame; empty batches explicitly clear the renderer.
    /// Camera changes affect billboard orientation only, never simulation state.
    pub fn particle_render_updates(&self, camera_right: Vec3, camera_up: Vec3) -> SceneUpdate {
        let sprites = self
            .particles
            .as_ref()
            .map(|p| p.sprites())
            .unwrap_or_default();
        SceneUpdate::Particles {
            batches: crate::particle_render::batches(
                &sprites,
                &self.particle_textures,
                camera_right,
                camera_up,
            ),
        }
    }
    fn fragment_contact(
        &mut self,
        id: u64,
        velocity: Vec3,
        impulse: f32,
        impact: Option<PropImpact>,
        world_contact: Option<nfsmw_vehicle::static_collision::Contact>,
    ) {
        let Some(fragment) = self.fragments.get_mut(&id) else {
            return;
        };
        let Some(preload) = &self.destruction_preload else {
            return;
        };
        if !fragment
            .effect_state
            .impact(&preload.fragment_program, velocity, impulse)
        {
            return;
        }
        let Some(body) = self.bodies.iter().find(|body| body.id == id) else {
            return;
        };
        let Some(source) = self.originals.get(&fragment.owner) else {
            return;
        };
        let pose = Mat4::from_rotation_translation(
            Quat::from_array(body.body.quaternion),
            Vec3::from(body.body.position),
        );
        for action in &preload.fragment_program.actions {
            let Some((resolved_pose, resolved_vector)) =
                crate::prop_effect_dispatch::resolve_script_effect_from_part(
                    &preload.resources,
                    fragment.collision_root_index,
                    pose,
                    action.marker_key,
                    &action.raw_words,
                    false,
                )
            else {
                continue;
            };
            if self.effect_requests.len() >= MAX_DESTRUCTION_OWNERS * 16 {
                break;
            }
            self.effect_requests.push(PropEffectRequest {
                owner: fragment.owner,
                identity: source.identity,
                source_body_pose: pose,
                impact: impact.clone(),
                world_contact: world_contact.clone(),
                collision_root_index: fragment.collision_root_index,
                resolved_pose: Some(resolved_pose),
                resolved_vector: Some(resolved_vector),
                simulation_tick: self.simulation_ticks,
                time_seconds: self.simulation_ticks as f64 / 120.,
                action_index: action.action_index,
                resource_name: action.resource_name.clone(),
                marker_key: action.marker_key,
                raw_words: action.raw_words,
            });
        }
    }
    pub fn reset(&mut self) {
        let owners: Vec<_> = self.destruction_slots.keys().copied().collect();
        for owner in owners {
            self.remove_fragment_owner(owner);
        }
        self.effect_requests.clear();
        if let Some(particles) = &mut self.particles {
            particles.clear();
        }
        self.simulation_ticks = 0;
        self.bodies.clear();
        let sources: Vec<_> = self
            .originals
            .iter()
            .map(|(id, source)| (*id, source.clone()))
            .collect();
        for (id, source) in sources {
            if self.admit_destruction(id, &source) {
                self.bodies.push(body(&source));
            }
        }
        self.bodies.sort_by_key(|body| body.id);
        self.impacted.clear();
        self.hidden.clear();
        self.departed.clear();
        self.last_report = StepReport::default();
    }
    pub fn render_updates(&self) -> Vec<SceneUpdate> {
        let bodies: BTreeMap<_, _> = self.bodies.iter().map(|b| (b.id, b)).collect();
        let mut updates: BTreeMap<u32, Vec<InstanceTransform>> = BTreeMap::new();
        for (id, source) in &self.originals {
            let matrix = if !self.impacted.contains(id) {
                Mat4::IDENTITY
            } else {
                bodies.get(id).map_or(Mat4::IDENTITY, |b| {
                    Mat4::from_rotation_translation(
                        Quat::from_array(b.body.quaternion),
                        Vec3::from(b.body.position),
                    ) * Mat4::from_translation(-source.local_center)
                        * source.original_pose.inverse()
                })
            };
            updates
                .entry(source.identity.disk_section)
                .or_default()
                .push(InstanceTransform {
                    scene: source.identity.scene_id,
                    instance: source.identity.placement_index,
                    matrix: matrix.to_cols_array_2d(),
                    visible: !self.hidden.contains(id),
                });
        }
        for (id, fragment) in &self.fragments {
            if let Some(body) = bodies.get(id) {
                let matrix = Mat4::from_rotation_translation(
                    Quat::from_array(body.body.quaternion),
                    Vec3::from(body.body.position),
                ) * Mat4::from_translation(-fragment.local_center)
                    * fragment.source_pose_inverse;
                updates
                    .entry(fragment.render_id)
                    .or_default()
                    .push(InstanceTransform {
                        scene: fragment.scene_id,
                        instance: fragment.render_id as usize,
                        matrix: matrix.to_cols_array_2d(),
                        visible: true,
                    });
            }
        }
        updates
            .into_iter()
            .map(|(id, transforms)| SceneUpdate::InstanceTransforms { id, transforms })
            .collect()
    }
    /// Only the upload/update owner drains one-shot fragment Load/Unload commands.
    /// The immutable residency path continues publishing current transforms.
    pub fn take_render_updates(&mut self) -> Vec<SceneUpdate> {
        let mut pending = std::mem::take(&mut self.pending_fragment_updates);
        pending.extend(self.render_updates());
        pending
    }
    pub fn inspection(&self) -> Vec<String> {
        let bodies: BTreeMap<_, _> = self.bodies.iter().map(|b| (b.id, b)).collect();
        let mut lines: Vec<_> = self.originals.iter().map(|(id, p)| {
            let state = if self.hidden.contains(id) { "awaiting sector reset" } else if !self.impacted.contains(id) { "intact" }
                else if bodies.get(id).is_some_and(|b| b.body.awake) { "moving" } else { "sleeping" };
            format!("{} | {:?} | disk {} scene {} instance {} | UUID {:?} | attr {:08x} collision {:08x} | mass {} half {:?} inertia {:?} | vehicle unaffected {} | {state} | position {:?} rotation {:?} | v {:?} w {:?} | effects {:x?}",
                p.model_name,p.kind,p.identity.disk_section,p.identity.scene_id,p.identity.placement_index,
                self.authored_uuids.get(id),p.attribute_key,p.collision_key,p.mass,p.half_extents,p.local_inertia,p.vehicle_unaffected,
                bodies.get(id).map(|b|b.body.position),bodies.get(id).map(|b|b.body.quaternion),
                bodies.get(id).map(|b|b.body.velocity),bodies.get(id).map(|b|b.body.angular_velocity),p.effect_references)
        }).collect();
        for (id, sequence) in &self.sequences {
            lines.push(format!("M6.3C owner {id}: {:?}, pinned {}, fragments {}, pending effect requests {}; supported consumers: original glass SFX and resolved fragment glasstrail1; shared box contact adapter is provisional; sequence duration is not debris lifetime", sequence.phase(), sequence.pinned(),
                self.fragments.values().filter(|f| f.owner == *id).count(), self.effect_requests.iter().filter(|r| r.owner == *id).count()));
        }
        if let Some(particles) = &self.particles {
            lines.push(format!("Original glasstrail1: {} active particles, {} capacity drops, {} source nonpositive-rate emitter suppressions; bounded host120Hz scheduler", particles.active_count(), particles.capacity_drops, particles.suppressed_nonpositive_rate));
        }
        for (id, fragment) in &self.fragments {
            lines.push(format!("glass fragment {id}: owner {}, collision part {}, IMPACT_1 sequence {:?}, v {:?}, w {:?}, rendered {:?}, invisible {:.3}s; original glasstrail1 requires its immediate child marker", fragment.owner, fragment.collision_root_index, fragment.effect_state,
                bodies.get(id).map(|b| b.body.velocity), bodies.get(id).map(|b| b.body.angular_velocity),fragment.rendered,fragment.invisible_ticks as f32/120.));
        }
        lines.extend(
            self.destruction_diagnostics
                .iter()
                .map(|(id, text)| format!("prop {id}: {text}")),
        );
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rockport_assets::props::{NativePropIdentity, PropKind};
    fn source() -> OriginalProp {
        OriginalProp {
            destruction: None,
            identity: NativePropIdentity {
                disk_section: 171,
                scene_id: 171,
                placement_index: 7,
                registration_offset: 1024,
                registration_index: 0,
                scenery_handle: 5,
            },
            kind: PropKind::TrafficCone,
            model_name: "synthetic lifecycle fixture".into(),
            solid_keys: [0; 4],
            collision_key: 0,
            attribute_key: 0,
            original_pose: Mat4::from_rotation_translation(
                Quat::from_rotation_y(0.7),
                Vec3::new(100., 2., -50.),
            ),
            half_extents: Vec3::splat(0.3),
            local_center: Vec3::Y * 0.3,
            mass: 100.,
            vehicle_unaffected: true,
            gravity_y: -13.,
            local_inertia: Vec3::splat(10.),
            visual_scale: Vec3::ONE,
            flags: 0,
            effect_references: vec![],
        }
    }
    #[test]
    fn identity_admission_and_sync_never_duplicate_or_reset_motion() {
        let mut runtime = PropRuntime::default();
        runtime.sync([source()], 0.);
        assert_eq!(runtime.bodies.len(), 1);
        assert_eq!(
            runtime.bodies[0].vehicle_feedback,
            VehicleFeedback::Unaffected
        );
        assert!(!runtime.bodies[0].body.awake);
        runtime.bodies[0].body.position[0] += 3.;
        let position = runtime.bodies[0].body.position;
        runtime.sync([source(), source()], 1.);
        assert_eq!(runtime.bodies.len(), 1);
        assert_eq!(runtime.bodies[0].body.position, position);
        assert_eq!(runtime.originals.len(), 1);
    }
    #[test]
    fn native_hidden_cache_expires_on_reload_and_reset_discards_temporary_state() {
        let mut runtime = PropRuntime::default();
        runtime.sync([source()], 0.);
        runtime.impacted.insert(1024);
        runtime.sync([], 1.);
        assert!(runtime.bodies.is_empty());
        runtime.sync([source()], 180.);
        assert!(runtime.hidden.contains(&1024));
        assert!(runtime.bodies.is_empty());
        runtime.reset();
        assert_eq!(runtime.bodies.len(), 1);
        assert!(runtime.hidden.is_empty());
        runtime.impacted.insert(1024);
        runtime.sync([], 200.);
        runtime.sync([source()], 381.);
        assert!(!runtime.hidden.contains(&1024));
        assert_eq!(runtime.bodies.len(), 1);
    }
    #[test]
    fn untouched_draw_delta_is_exact_identity_and_center_offset_is_not_doubled() {
        let mut runtime = PropRuntime::default();
        runtime.sync([source()], 0.);
        let transforms = runtime.render_updates();
        let SceneUpdate::InstanceTransforms { transforms, .. } = &transforms[0] else {
            panic!()
        };
        assert_eq!(transforms[0].matrix, Mat4::IDENTITY.to_cols_array_2d());
        runtime.impacted.insert(1024);
        runtime.bodies[0].body.position[0] += 4.;
        let updates = runtime.render_updates();
        let SceneUpdate::InstanceTransforms { transforms, .. } = &updates[0] else {
            panic!()
        };
        let delta = Mat4::from_cols_array_2d(&transforms[0].matrix);
        let original = source().original_pose.transform_point3(Vec3::ZERO);
        assert!(
            delta
                .transform_point3(original)
                .distance(original + Vec3::X * 4.)
                < 0.0001
        );
    }

    #[test]
    fn fragment_invisibility_requires_gpu_ack_and_real_feedback_and_preserves_cones() {
        let mut runtime = PropRuntime::default();
        runtime.sync([source()], 0.);
        let render_id = FRAGMENT_RENDER_BASE;
        let id = (1u64 << 62) | render_id as u64;
        let mut fragment_body = body(&source());
        fragment_body.id = id;
        runtime.bodies.push(fragment_body);
        runtime.fragments.insert(
            id,
            FragmentInstance {
                owner: 1024,
                render_id,
                scene_id: 171,
                local_center: Vec3::ZERO,
                source_pose_inverse: Mat4::IDENTITY,
                gpu_ready: false,
                rendered: None,
                invisible_ticks: 0,
                invisible_duration: 0.025,
                collision_root_index: 0,
                effect_state: FragmentEffectState::default(),
            },
        );
        runtime.rendered_props(&[]);
        for _ in 0..100 {
            runtime.record(StepReport::default());
        }
        assert!(runtime.fragments.contains_key(&id));
        runtime.mark_visual_ready(&[render_id], 1.);
        // GPU-ready alone is not visibility evidence in a headless loop.
        for _ in 0..10 {
            runtime.record(StepReport::default());
        }
        assert_eq!(runtime.fragments[&id].rendered, None);
        runtime.rendered_props(&[(171, render_id as usize)]);
        for _ in 0..100 {
            runtime.record(StepReport::default());
        }
        assert_eq!(runtime.fragments[&id].invisible_ticks, 0);
        runtime.rendered_props(&[]);
        runtime.record(StepReport::default());
        let paused_ticks = runtime.fragments[&id].invisible_ticks;
        // Render feedback during Pause does not advance simulation time.
        for _ in 0..100 {
            runtime.rendered_props(&[]);
        }
        assert_eq!(runtime.fragments[&id].invisible_ticks, paused_ticks);
        for _ in 0..3 {
            runtime.record(StepReport::default());
        }
        assert!(!runtime.fragments.contains_key(&id));
        assert_eq!(runtime.bodies.len(), 1);
        assert_eq!(runtime.bodies[0].id, 1024);
        assert!(!runtime.hidden.contains(&1024));
        assert_eq!(
            runtime
                .take_render_updates()
                .iter()
                .filter(|u| matches!(u, SceneUpdate::Unload { id } if *id == render_id))
                .count(),
            1
        );
        runtime.reset();
        assert!(runtime.fragments.is_empty());
        assert_eq!(runtime.bodies.len(), 1);
    }
    fn impact(id: u64, released: bool) -> StepReport {
        StepReport {
            impacts: vec![PropImpact {
                id,
                fraction: 0.5,
                point: Vec3::new(1., 2., 3.),
                normal: Vec3::X,
                relative_normal_speed: 1.,
                relative_velocity: Vec3::X,
                impulse: 1.,
                vehicle_linear_impulse: Vec3::ZERO,
                prop_linear_impulse: Vec3::ZERO,
                vehicle_delta_angular_velocity: Vec3::ZERO,
                prop_delta_angular_velocity: Vec3::ZERO,
                solver_iterations: 1,
                released,
            }],
            ..StepReport::default()
        }
    }
    #[test]
    #[ignore = "requires installed original game and NFS_MW_ROOT"]
    fn original_window_fragment_render_and_streaming_lifecycle() {
        use std::io::{Read, Seek, SeekFrom};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let attrs = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
        let catalog = rockport_assets::props::PropCatalog::from_sources(&track, &attrs).unwrap();
        let mut file = std::fs::File::open(root.join("TRACKS/STREAML2RA.BUN")).unwrap();
        let directory =
            nfsmw_formats::scenery::directory(&track, file.metadata().unwrap().len() as usize)
                .unwrap();
        let section = directory.iter().find(|s| s.id == 757).unwrap();
        let mut bytes = vec![0; section.stream_bytes];
        file.seek(SeekFrom::Start(section.stream_offset as u64))
            .unwrap();
        file.read_exact(&mut bytes).unwrap();
        let original = catalog
            .sector_records(section.id, &bytes, section.stream_offset)
            .unwrap()
            .into_iter()
            .find(|p| p.destruction.is_some())
            .unwrap();
        let id = original.identity.registration_offset as u64;
        let pose = original.original_pose;
        let mut runtime = PropRuntime::default();
        runtime
            .preload_destruction(&root, Arc::clone(&catalog.destruction))
            .unwrap();
        runtime.sync([original.clone()], 0.);
        assert_eq!(runtime.bodies.len(), 1);
        assert!(runtime.bodies[0].pin.unwrap().pinned);
        runtime.record(impact(id, false));
        assert!(!runtime.impacted.contains(&id));
        runtime.sync([], 1.);
        runtime.sync([original.clone()], 2.);
        assert!(!runtime.hidden.contains(&id));
        assert_eq!(runtime.bodies.len(), 1);
        // Actual kernel pin release is independently tested. This adapter test
        // consumes its once-only report and checks source/render ownership.
        runtime.bodies[0].pin.as_mut().unwrap().pinned = false;
        runtime.record(impact(id, true));
        assert!(runtime.hidden.contains(&id));
        assert_eq!(runtime.fragments.len(), 6);
        assert_eq!(runtime.bodies.len(), 6);
        assert!(runtime.bodies.iter().all(|b| b.id != id
            && b.body.velocity == [0.; 3]
            && b.body.angular_velocity == [0.; 3]
            && !b.pin.unwrap().pinned
            && b.vehicle_feedback == VehicleFeedback::TwoWay));
        let updates = runtime.take_render_updates();
        assert_eq!(
            updates
                .iter()
                .filter(|u| matches!(u, SceneUpdate::Load { .. }))
                .count(),
            6
        );
        for update in &updates {
            if let SceneUpdate::Load {
                id: render_id,
                scene,
            } = update
            {
                let transforms = updates
                    .iter()
                    .find_map(|u| match u {
                        SceneUpdate::InstanceTransforms { id, transforms } if id == render_id => {
                            Some(transforms)
                        }
                        _ => None,
                    })
                    .unwrap();
                let delta = Mat4::from_cols_array_2d(&transforms[0].matrix);
                for mesh in &scene.meshes {
                    for vertex in &mesh.vertices {
                        let before = Vec3::from(vertex.position);
                        // Original independently quantized parent/child centers
                        // can differ by ~1 mm; no duplicate child offset occurs.
                        assert!(delta.transform_point3(before).distance(before) < 0.003);
                    }
                }
            }
        }
        let effects = runtime.take_effect_requests();
        assert_eq!(effects.len(), 1);
        assert_eq!(effects[0].resource_name, "sfx_glass_shatter");
        assert!(effects[0].resolved_pose.is_some() && effects[0].resolved_vector.is_some());
        assert!(effects.iter().all(|r| r.owner == id
            && r.impact.as_ref().unwrap().point == Vec3::new(1., 2., 3.)
            && r.impact.as_ref().unwrap().relative_velocity == Vec3::X
            && r.simulation_tick == 2));
        runtime.record(impact(id, true));
        runtime.sync([original.clone()], 3.);
        assert_eq!(runtime.bodies.len(), 6);
        assert!(runtime.take_effect_requests().is_empty());
        assert!(runtime
            .take_render_updates()
            .iter()
            .all(|u| !matches!(u, SceneUpdate::Load { .. })));
        assert_eq!(runtime.originals[&id].original_pose, pose);
        // Six real fragment owners receive an actual response. Only the four
        // whose own child range contains732ca00f may emit their original trail.
        let world_id = *runtime
            .fragments
            .iter()
            .find(|(_, f)| f.collision_root_index == 2)
            .unwrap()
            .0;
        let mut fragment_report = StepReport::default();
        for fragment_id in runtime
            .fragments
            .keys()
            .copied()
            .filter(|id| *id != world_id)
        {
            let mut event = impact(fragment_id, false).impacts.remove(0);
            event.relative_velocity = Vec3::Y * 2.;
            event.prop_linear_impulse = Vec3::Y;
            fragment_report.impacts.push(event);
        }
        fragment_report.world_contacts.push((
            world_id,
            nfsmw_vehicle::static_collision::Contact {
                owner: None,
                point: Vec3::new(7., 8., 9.),
                normal: Vec3::Y,
                penetration: 0.,
                relative_velocity: Vec3::Y * -2.,
                normal_impulse: 1.,
                tangent_impulse: Vec3::ZERO,
                linear_impulse: Vec3::Y,
                separation: 0.,
                normal_velocity_target: 0.,
                center_of_mass: Vec3::ZERO,
                angular_impulse: Vec3::ZERO,
                position_correction: Vec3::ZERO,
                solver_iterations: 1,
                sector: 757,
                resource: 1,
                triangle_id: 2,
                material: 3,
            },
        ));
        // Inspect the transport boundary before restoring its actual consumer.
        let particle_consumer = runtime.particles.take();
        runtime.record(fragment_report.clone());
        let fragment_effects = runtime.take_effect_requests();
        assert_eq!(fragment_effects.len(), 4);
        assert!(fragment_effects.iter().all(|r| r.owner == id
            && r.resource_name == "glasstrail1"
            && r.marker_key == 0x732ca00f
            && r.resolved_pose.is_some()
            && r.resolved_vector.is_some()));
        assert_eq!(
            fragment_effects
                .iter()
                .filter(|r| r.world_contact.is_some() && r.impact.is_none())
                .count(),
            1
        );
        runtime.particles = particle_consumer;
        runtime.effect_requests = fragment_effects;
        runtime.advance_particles();
        assert!(runtime.take_effect_requests().is_empty());
        assert_eq!(
            runtime
                .particles
                .as_ref()
                .unwrap()
                .suppressed_nonpositive_rate,
            4
        );
        runtime.record(fragment_report);
        assert!(runtime.take_effect_requests().is_empty());
        for _ in 0..10 {
            runtime.record(StepReport::default());
        }
        assert!(runtime.particles.as_ref().unwrap().active_count() > 0);
        assert_eq!(
            runtime
                .particles
                .as_ref()
                .unwrap()
                .suppressed_nonpositive_rate,
            4
        );
        runtime.reset();
        assert_eq!(runtime.particles.as_ref().unwrap().active_count(), 0);
        assert_eq!(runtime.bodies.len(), 1);
        assert!(runtime.fragments.is_empty() && runtime.hidden.is_empty());
        assert_eq!(
            runtime
                .take_render_updates()
                .iter()
                .filter(|u| matches!(u, SceneUpdate::Unload { .. }))
                .count(),
            6
        );
        runtime.bodies[0].pin.as_mut().unwrap().pinned = false;
        runtime.record(impact(id, true));
        runtime.take_render_updates();
        runtime.sync([], 10.);
        assert!(
            runtime.bodies.is_empty()
                && runtime.fragments.is_empty()
                && runtime.sequences.is_empty()
        );
        assert_eq!(
            runtime
                .take_render_updates()
                .iter()
                .filter(|u| matches!(u, SceneUpdate::Unload { .. }))
                .count(),
            6
        );
        runtime.sync([original.clone()], 11.);
        assert!(runtime.hidden.contains(&id) && runtime.bodies.is_empty());
        runtime.sync([], 12.);
        runtime.sync([original], 193.);
        assert_eq!(runtime.bodies.len(), 1);
        assert!(runtime.bodies[0].pin.unwrap().pinned);
    }
    #[test]
    #[ignore = "requires installed original game and NFS_MW_ROOT"]
    fn simultaneous_original_windows_have_distinct_fragments_and_reset() {
        use std::io::{Read, Seek, SeekFrom};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let attrs = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
        let catalog = rockport_assets::props::PropCatalog::from_sources(&track, &attrs).unwrap();
        let mut file = std::fs::File::open(root.join("TRACKS/STREAML2RA.BUN")).unwrap();
        let directory =
            nfsmw_formats::scenery::directory(&track, file.metadata().unwrap().len() as usize)
                .unwrap();
        let mut originals = Vec::new();
        for sector_id in [757, 771] {
            let section = directory.iter().find(|s| s.id == sector_id).unwrap();
            let mut bytes = vec![0; section.stream_bytes];
            file.seek(SeekFrom::Start(section.stream_offset as u64))
                .unwrap();
            file.read_exact(&mut bytes).unwrap();
            let candidates: Vec<_> = catalog
                .sector_records(section.id, &bytes, section.stream_offset)
                .unwrap()
                .into_iter()
                .filter(|p| p.destruction.is_some())
                .collect();
            assert_eq!(
                candidates.len(),
                1,
                "expected one original storefront in sector {sector_id}"
            );
            originals.extend(candidates);
        }
        assert_eq!(originals.len(), 2);
        let ids: Vec<_> = originals
            .iter()
            .map(|p| p.identity.registration_offset as u64)
            .collect();
        assert_ne!(ids[0], ids[1]);
        let mut runtime = PropRuntime::default();
        runtime
            .preload_destruction(&root, Arc::clone(&catalog.destruction))
            .unwrap();
        runtime.sync(originals, 0.);
        assert_eq!(runtime.bodies.len(), 2);
        for body in &mut runtime.bodies {
            body.pin.as_mut().unwrap().pinned = false;
        }
        let mut report = impact(ids[0], true);
        report.impacts.extend(impact(ids[1], true).impacts);
        runtime.record(report.clone());
        assert_eq!(runtime.fragments.len(), 12);
        assert_eq!(runtime.bodies.len(), 12);
        let updates = runtime.take_render_updates();
        let loads: std::collections::BTreeSet<_> = updates
            .iter()
            .filter_map(|update| match update {
                SceneUpdate::Load { id, .. } => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(loads.len(), 12);
        assert_eq!(
            updates
                .iter()
                .filter(|u| matches!(u, SceneUpdate::Load { .. }))
                .count(),
            12
        );
        let requests = runtime.take_effect_requests();
        for id in ids {
            assert_eq!(requests.iter().filter(|r| r.owner == id).count(), 1);
        }
        runtime.record(report);
        assert_eq!(runtime.fragments.len(), 12);
        assert!(runtime.take_effect_requests().is_empty());
        assert!(runtime
            .take_render_updates()
            .iter()
            .all(|u| !matches!(u, SceneUpdate::Load { .. })));
        runtime.reset();
        assert!(runtime.fragments.is_empty() && runtime.hidden.is_empty());
        assert_eq!(runtime.bodies.len(), 2);
        assert_eq!(runtime.particles.as_ref().unwrap().active_count(), 0);
        let unloads: std::collections::BTreeSet<_> = runtime
            .take_render_updates()
            .into_iter()
            .filter_map(|u| match u {
                SceneUpdate::Unload { id } => Some(id),
                _ => None,
            })
            .collect();
        assert_eq!(unloads, loads);
    }
}
