//! Session-owned original props. No document or original asset is mutated.
//! Host physics is provisional; see analysis/m6.3/DYNAMIC-PHYSICS.md.
use crate::destruction::{DestructionCommand, StorefrontProgram, StorefrontSequence};
use crate::fragment_effects::{FragmentEffectProgram, FragmentEffectState};
use glam::{Affine3A, Mat4, Quat, Vec3};
use nfsmw_render::{InstanceTransform, Scene, SceneUpdate};
use nfsmw_vehicle::native_prop_release::PinState;
use nfsmw_vehicle::{
    dynamic_props::{DynamicBody, PropImpact, StepReport, VehicleFeedback},
    native_rigidbody::{NativeForceAccumulator, NativeRigidBody},
};
use rockport_assets::destruction::{BarrelResources, StorefrontResources};
use rockport_assets::props::OriginalProp;
use std::collections::{BTreeMap, BTreeSet};
use std::{path::Path, sync::Arc};

const MAX_DESTRUCTION_OWNERS: usize = 512 + crate::project_props::MAX_AUTHORED_PROPS;
const FRAGMENT_RENDER_BASE: u32 = 0xd000_0000;

/// Original sequence request. Consumers must resolve its resource and marker
/// semantics; an unresolved request is never replaced by a generic effect.
#[derive(Clone, Debug)]
pub struct PropEffectRequest {
    pub owner: u64,
    /// The body at the effect marker, including an independently moving fragment.
    pub emitter_body: u64,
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
struct BarrelPreload {
    program: Arc<StorefrontProgram>,
    scenes: Vec<Scene>,
    fragment_programs: BTreeMap<u32, FragmentEffectProgram>,
}
struct FragmentInstance {
    owner: u64,
    attribute_key: u32,
    mass: f32,
    render_id: u32,
    scene_id: u32,
    local_center: Vec3,
    source_pose_inverse: Mat4,
    fixed_pose: Option<Mat4>,
    explosion_force_scale: f32,
    gpu_ready: bool,
    rendered: Option<bool>,
    invisible_ticks: u32,
    invisible_duration: f32,
    collision_root_index: usize,
    effect_state: FragmentEffectState,
}
enum SequenceTrigger {
    Impact,
    Detached,
    Stimulus(u32, u32),
}
struct Expansion {
    owner: u64,
    origin: Vec3,
    radius: f32,
    end: f32,
    speed: f32,
    affect_source: bool,
}
// The explosion supplies no sweep vector to 48b5d0. Work in the target box's
// coordinates. When the center lies inside the box the native routine picks
// the face with the least penetration (native X/Y/Z ties, render Z/Y/X).
fn expansion_contact(local: Vec3, half: Vec3, radius: f32) -> Option<(Vec3, Vec3)> {
    let clearance = half - local.abs();
    let closest = local.clamp(-half, half);
    let distance = closest - local;
    if distance.length_squared() > 0. {
        let length = distance.length();
        return (length < radius).then(|| (closest, distance / length));
    }
    let axis = if clearance.z <= clearance.y && clearance.z <= clearance.x {
        2
    } else if clearance.y <= clearance.x {
        1
    } else {
        0
    };
    let depth = clearance[axis] + radius;
    if depth <= 0. {
        return None;
    }
    let mut outward = Vec3::ZERO;
    outward[axis] = if local[axis] > 0. { 1. } else { -1. };
    Some((local + outward * depth, -outward))
}
#[derive(Default)]
pub struct PropRuntime {
    streamed_prop_sectors: Option<Vec<u32>>,
    restore_render_defaults: bool,
    pub bodies: Vec<DynamicBody>,
    pub(crate) traffic_contact_radii: Vec<f32>,
    pub originals: BTreeMap<u64, OriginalProp>,
    impacted: BTreeSet<u64>,
    hidden: BTreeSet<u64>,
    departed: BTreeMap<u64, (f32, bool)>,
    pub last_report: StepReport,
    pub(crate) impact_test: Option<crate::testing_grounds::ImpactTest>,
    authored: BTreeMap<u64, OriginalProp>,
    pending_authored: BTreeMap<u64, OriginalProp>,
    authored_uuids: BTreeMap<u64, uuid::Uuid>,
    destruction_preload: Option<DestructionPreload>,
    barrel_preloads: BTreeMap<(u32, u32), BarrelPreload>,
    sequences: BTreeMap<u64, StorefrontSequence>,
    destruction_slots: BTreeMap<u64, u32>,
    fragments: BTreeMap<u64, FragmentInstance>,
    pending_fragment_updates: Vec<SceneUpdate>,
    effect_requests: Vec<PropEffectRequest>,
    barrel_release_audio: Vec<PropEffectRequest>,
    expansions: Vec<Expansion>,
    destruction_diagnostics: BTreeMap<u64, String>,
    simulation_ticks: u64,
    particles: Option<crate::environment_particles::EnvironmentParticles>,
    breaker_emitters: BTreeMap<&'static str, Vec<u32>>,
    particle_textures:
        BTreeMap<u32, rockport_assets::destruction_particle_textures::ParticleTexture>,
}

fn body(source: &OriginalProp) -> DynamicBody {
    let (_, rotation, _) = source.original_pose.to_scale_rotation_translation();
    let mut body = NativeRigidBody {
        position: source
            .original_pose
            .transform_point3(source.placed_center())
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
    if let Some(resources) = source
        .barrel
        .as_ref()
        .filter(|r| r.source.contact_release > 0.)
    {
        dynamic.pin = Some(PinState {
            pinned: true,
            threshold: resources.source.contact_release,
        });
    }
    if let Some(threshold) = source.guarded_release.filter(|r| *r > 0.) {
        dynamic.pin = Some(PinState {
            pinned: true,
            threshold,
        });
    }
    // 684df0 pins promoted owners with a negative DETACH_FORCE at zero.
    // 488f70 only releases a pinned owner for a strictly positive threshold.
    if source.kind == rockport_assets::props::PropKind::FixedPropaneBase {
        dynamic.pin = Some(PinState {
            pinned: true,
            threshold: 0.,
        });
    }
    if let Some(collision) = &source.compound {
        apply_original_compound_collision(&mut dynamic, collision);
    }
    dynamic
}
/// Install already validated original child masks and body-local terrain probes.
/// Body mass/inertia and renderer origin remain those of the original source.
pub fn apply_original_compound_collision(
    body: &mut DynamicBody,
    collision: &rockport_assets::props::CompoundPropCollision,
) {
    let convert = |part: &rockport_assets::props::BarrelCollisionBox| {
        let c = part.local_center_native;
        let h = part.half_extents_native;
        let q = part.rotation_native;
        nfsmw_vehicle::static_collision::Primitive::Box {
            center: Vec3::new(c.z, c.y, c.x),
            rotation: Quat::from_xyzw(-q.z, -q.y, -q.x, q.w),
            half: Vec3::new(h.z, h.y, h.x),
        }
    };
    body.contact_shapes = Some(
        collision
            .boxes
            .iter()
            .filter(|p| p.dynamic_enabled)
            .map(convert)
            .collect(),
    );
    body.world_shapes = Some(
        collision
            .boxes
            .iter()
            .filter(|p| p.world_enabled)
            .map(convert)
            .collect(),
    );
    body.ground_probes = (!collision.ground_points_native.is_empty()).then(|| {
        collision
            .ground_points_native
            .iter()
            .map(|p| Vec3::new(p.z, p.y, p.x))
            .collect()
    });
}
impl PropRuntime {
    /// Each detached fragment carries its own original smackable collection.
    pub(crate) fn contact_attribute(&self, id: u64) -> Option<(u32, f32)> {
        self.originals
            .get(&id)
            .map(|p| (p.attribute_key, p.mass))
            .or_else(|| self.fragments.get(&id).map(|p| (p.attribute_key, p.mass)))
    }

    pub fn preload_barrels(
        &mut self,
        root: &Path,
        resources: impl IntoIterator<Item = Arc<BarrelResources>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if !self.sequences.is_empty() || !self.fragments.is_empty() {
            return Err("cannot replace barrel resources during an active session".into());
        }
        let mut preloads = BTreeMap::new();
        let resources: Vec<_> = resources.into_iter().collect();
        let needs_impact_dust = resources
            .iter()
            .any(|r| rockport_assets::impact_fragments::uses_impact_dust(r.collision_key));
        let has_woody_plants = resources.iter().any(|r| {
            matches!(
                r.source.sequence_key,
                rockport_assets::thin_props::TREE_SEQUENCE
                    | rockport_assets::thin_props::SHRUB_SEQUENCE
            )
        });
        let needs_sparks = resources
            .iter()
            .any(|r| r.source.sequence_key == rockport_assets::thin_props::LIGHT_SEQUENCE);
        let needs_large_sparks = resources
            .iter()
            .any(|r| r.source.sequence_key == rockport_assets::thin_props::CABLE_SEQUENCE);
        let needs_wood_dust = has_woody_plants
            || resources.iter().any(|r| {
                rockport_assets::impact_fragments::street_actions(r.source.sequence_key).is_some()
                    || rockport_assets::wood_impact::source_dust(r.collision_key) != (false, false)
            });
        let keys: Vec<_> = resources
            .iter()
            .flat_map(|r| r.fragments.iter().map(|f| f.resource.solid_key))
            .collect();
        let mut visuals = rockport_assets::barrel_visuals::load_solids(root, &keys)?.into_iter();
        for resource in resources {
            let program = Arc::new(StorefrontProgram::from_barrel_resources(&resource)?);
            let mut fragment_programs = BTreeMap::new();
            for child in &resource.fragments {
                if rockport_assets::wood_impact::action_count(resource.source.sequence_key)
                    .is_some()
                    || (resource.source.sequence_key == rockport_assets::impact_fragments::SHELTER
                        && matches!(child.profile.sequence_key, 0xc8873d22 | 0xd7115df4))
                {
                    fragment_programs.insert(
                        child.profile.key,
                        StorefrontProgram::fragment_effects(child)?,
                    );
                }
            }
            let scenes: Vec<_> = visuals.by_ref().take(resource.fragments.len()).collect();
            if scenes.len() != resource.fragments.len() {
                return Err("barrel fragment visual/profile mismatch".into());
            }
            preloads.insert(
                (resource.solid_key, resource.collision_key),
                BarrelPreload {
                    program,
                    scenes,
                    fragment_programs,
                },
            );
        }
        if self.barrel_preloads.is_empty() && !preloads.is_empty() {
            if self.particles.is_none() {
                self.particles = Some(crate::environment_particles::EnvironmentParticles::new(
                    rockport_assets::particles::load(root)?,
                )?);
                self.particle_textures =
                    rockport_assets::destruction_particle_textures::load(root)?;
            }
            self.particles
                .as_mut()
                .expect("particle preload")
                .add_water_profiles(rockport_assets::particles::load_water(root)?)?;
            self.particles
                .as_mut()
                .expect("particle preload")
                .add_coin_profiles(rockport_assets::particles::load_coin(root)?)?;
            self.particle_textures.extend(
                rockport_assets::destruction_particle_textures::load_coin(root)?,
            );
            self.particle_textures.extend(
                rockport_assets::destruction_particle_textures::load_water(root)?,
            );
        }
        if (needs_wood_dust || needs_impact_dust)
            && !self.particle_textures.contains_key(&0xfbbc7865)
        {
            self.particles
                .as_mut()
                .ok_or("wood dust requires particle simulation")?
                .add_wood_profiles(rockport_assets::particles::load_wood_dust(root)?)?;
            self.particle_textures
                .extend(rockport_assets::destruction_particle_textures::load_wood_dust(root)?);
        }
        for (needed, texture, emitters, load) in [
            (
                needs_sparks,
                0xc55cfa87,
                rockport_assets::particles::SPARK_EMITTERS.as_slice(),
                rockport_assets::particles::load_light_sparks as fn(&Path) -> _,
            ),
            (
                needs_large_sparks,
                0xea4db8eb,
                rockport_assets::particles::LARGE_SPARK_EMITTERS.as_slice(),
                rockport_assets::particles::load_large_sparks as fn(&Path) -> _,
            ),
        ] {
            if needed && !self.particle_textures.contains_key(&texture) {
                let profiles = load(root)?;
                self.particles
                    .as_mut()
                    .ok_or("missing particle simulation")?
                    .add_shared_group(profiles, emitters)?;
                self.particle_textures.extend(
                    rockport_assets::destruction_particle_textures::load_selected(
                        root,
                        &[texture],
                    )?,
                );
            }
        }
        self.barrel_preloads = preloads;
        Ok(())
    }
    /// Preload original resources before GPU-ready source admission. This enables
    /// the explicitly inspected destruction preview; unresolved effects remain
    /// queued original requests rather than fabricated playback.
    pub fn preload_destruction(
        &mut self,
        root: &Path,
        resources: Arc<StorefrontResources>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if !self.barrel_preloads.is_empty() {
            return Err("load storefront resources before barrel resources to preserve shared particle profiles".into());
        }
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
    pub(crate) fn take_barrel_release_audio_requests(&mut self) -> Vec<PropEffectRequest> {
        std::mem::take(&mut self.barrel_release_audio)
    }
    pub fn take_named_effect_requests(&mut self, name: &str) -> Vec<PropEffectRequest> {
        self.take_matching_effects(|candidate| candidate == name)
    }
    pub(crate) fn take_sequence_sounds(&mut self) -> Vec<PropEffectRequest> {
        self.take_matching_effects(|name| {
            matches!(
                name,
                "sfx_glass_shatter"
                    | "sfx_tollbooth_brk"
                    | "sfx_coin_spray"
                    | "sfx_tree_brk"
                    | "sfx_shrub_brk"
                    | rockport_assets::wood_impact::EFFECT_NAME
            )
        })
    }
    fn take_matching_effects(&mut self, matches: impl Fn(&str) -> bool) -> Vec<PropEffectRequest> {
        let (selected, pending) = std::mem::take(&mut self.effect_requests)
            .into_iter()
            .partition(|request: &PropEffectRequest| matches(&request.resource_name));
        self.effect_requests = pending;
        selected
    }
    fn admit_destruction(&mut self, id: u64, source: &OriginalProp) -> bool {
        if let Some(resource) = &source.barrel {
            let Some(preload) = self
                .barrel_preloads
                .get(&(resource.solid_key, resource.collision_key))
            else {
                self.destruction_diagnostics
                    .insert(id, "barrel resources not preloaded".into());
                return false;
            };
            // Fragment-free sequences never request render IDs. Keep the finite
            // fragment slot pool available to owners that can actually spawn debris.
            if !resource.fragments.is_empty()
                && !rockport_assets::thin_props::is_sequence(resource.source.sequence_key)
                && !rockport_assets::impact_fragments::uses_bound_fragments(resource)
            {
                let Some(slot) = (0..MAX_DESTRUCTION_OWNERS as u32)
                    .find(|slot| !self.destruction_slots.values().any(|used| used == slot))
                else {
                    self.destruction_diagnostics
                        .insert(id, "destruction owner capacity reached".into());
                    return false;
                };
                self.destruction_slots.insert(id, slot);
            }
            self.sequences.insert(
                id,
                StorefrontSequence::new(
                    source.identity,
                    Arc::clone(&preload.program),
                    resource.source.contact_release > 0.,
                ),
            );
            return true;
        }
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
        self.expansions.retain(|pulse| pulse.owner != owner);
        self.sequences.remove(&owner);
        self.destruction_slots.remove(&owner);
        self.destruction_diagnostics.remove(&owner);
        self.effect_requests
            .retain(|request| request.owner != owner);
        self.barrel_release_audio
            .retain(|request| request.owner != owner);
    }
    fn spawn_fragment(
        &mut self,
        owner: u64,
        fragment_index: usize,
        source: &OriginalProp,
        parent_body_pose: Mat4,
    ) -> bool {
        // Reserve impact debris IDs only when the source actually breaks. Dense
        // streamed neighborhoods can contain many untouched boxes and signs.
        if source.barrel.as_ref().is_some_and(|r| {
            rockport_assets::thin_props::is_sequence(r.source.sequence_key)
                || rockport_assets::impact_fragments::uses_bound_fragments(r)
        }) && !self.destruction_slots.contains_key(&owner)
        {
            let occupied: BTreeSet<_> = self.destruction_slots.values().copied().collect();
            let Some(slot) = (0..MAX_DESTRUCTION_OWNERS as u32).find(|n| !occupied.contains(n))
            else {
                self.destruction_diagnostics
                    .insert(owner, "destruction owner capacity reached".into());
                return false;
            };
            self.destruction_slots.insert(owner, slot);
        }
        let Some(slot) = self.destruction_slots.get(&owner) else {
            return false;
        };
        let (fragment, profile, original_scene, parts) = if let Some(resource) = &source.barrel {
            let Some(preload) = self
                .barrel_preloads
                .get(&(resource.solid_key, resource.collision_key))
            else {
                return false;
            };
            let Some(fragment) = resource.fragments.get(fragment_index) else {
                return false;
            };
            let Some(scene) = preload.scenes.get(fragment_index) else {
                return false;
            };
            (
                &fragment.resource,
                &fragment.profile,
                scene,
                &resource.collision_parts,
            )
        } else {
            let Some(preload) = &self.destruction_preload else {
                return false;
            };
            let Some(fragment) = preload.resources.fragments.get(fragment_index) else {
                return false;
            };
            let Some(scene) = preload.scenes.get(fragment_index) else {
                return false;
            };
            (
                fragment,
                &preload.resources.fragment,
                scene,
                &preload.resources.collision_parts,
            )
        };
        let Some(collision_root_index) = parts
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
        let no_physics = fragment.action_words[10] != 0;
        let inherit = f32::from_bits(fragment.action_words[6]);
        let motion = if inherit > 0. {
            self.bodies.iter().find(|b| b.id == owner).map(|b| {
                (
                    (Vec3::from(b.body.velocity) * inherit).to_array(),
                    (Vec3::from(b.body.angular_velocity) * inherit).to_array(),
                )
            })
        } else {
            None
        };
        let (velocity, angular_velocity) = motion.unwrap_or_default();
        let inertia = fragment.native_local_inertia;
        let half = fragment.native_half_extents;
        let mut native = NativeRigidBody {
            position: position.to_array(),
            velocity,
            angular_velocity,
            quaternion: rotation.to_array(),
            orientation: [0.; 16],
            world_inverse_inertia: [0.; 16],
            local_inertia: [inertia.z, inertia.y, inertia.x],
            local_com_offset: [0.; 3],
            inverse_mass: profile.mass.recip(),
            forces: NativeForceAccumulator::default(),
            awake: true,
        };
        native.refresh_orientation();
        let mut body = DynamicBody::new(id, native, Vec3::new(half.z, half.y, half.x));
        body.vehicle_feedback = if profile.vehicle_unaffected {
            VehicleFeedback::Unaffected
        } else {
            VehicleFeedback::TwoWay
        };
        body.pin = Some(PinState {
            pinned: false,
            threshold: profile.contact_release,
        });
        if let Some(resource) = source.barrel.as_ref().filter(|r| {
            rockport_assets::thin_props::is_sequence(r.source.sequence_key)
                || rockport_assets::impact_fragments::uses_bound_fragments(r)
        }) {
            match rockport_assets::impact_fragments::collision(resource, fragment_index) {
                Ok(Some(shape)) => apply_original_compound_collision(&mut body, &shape),
                Ok(None) => {}
                Err(error) => {
                    self.destruction_diagnostics
                        .insert(owner, error.to_string());
                    return false;
                }
            }
        } else if let Some(resource) = source
            .barrel
            .as_ref()
            .filter(|r| r.source.key == rockport_assets::destruction::GLASS_ATTRIBUTE)
        {
            match rockport_assets::props::glass_fragment_collision(resource, &fragment.collision) {
                Ok(Some(shape)) => apply_original_compound_collision(&mut body, &shape),
                Ok(None) => {}
                Err(error) => {
                    self.destruction_diagnostics
                        .insert(owner, error.to_string());
                    return false;
                }
            }
        } else if let Some(resource) = source
            .barrel
            .as_ref()
            .filter(|r| r.source.key != rockport_assets::destruction::CHEVRON_SIGN_ATTRIBUTE)
        {
            let boxes = match rockport_assets::props::barrel_fragment_boxes(
                &resource.collision_parts,
                fragment.marker_key,
            ) {
                Ok(boxes) => boxes,
                Err(error) => {
                    self.destruction_diagnostics.insert(
                        owner,
                        format!("barrel fragment collision rejected: {error}"),
                    );
                    return false;
                }
            };
            let convert = |part: &rockport_assets::props::BarrelCollisionBox| {
                let c = part.local_center_native;
                let h = part.half_extents_native;
                let q = part.rotation_native;
                nfsmw_vehicle::static_collision::Primitive::Box {
                    center: Vec3::new(c.z, c.y, c.x),
                    rotation: Quat::from_xyzw(-q.z, -q.y, -q.x, q.w),
                    half: Vec3::new(h.z, h.y, h.x),
                }
            };
            body.contact_shapes = Some(
                boxes
                    .iter()
                    .filter(|p| p.dynamic_enabled)
                    .map(convert)
                    .collect(),
            );
            body.world_shapes = Some(
                boxes
                    .iter()
                    .filter(|p| p.world_enabled)
                    .map(convert)
                    .collect(),
            );
            body.ground_probes = match rockport_assets::props::barrel_fragment_ground_points(
                resource,
                fragment.marker_key,
            ) {
                Ok(points) => Some(
                    points
                        .into_iter()
                        .map(|p| Vec3::new(p.z, p.y, p.x))
                        .collect(),
                ),
                Err(error) => {
                    self.destruction_diagnostics.insert(
                        owner,
                        format!("barrel fragment ground probes rejected: {error}"),
                    );
                    return false;
                }
            };
        }
        if profile.simple_body {
            body.simple_body = true;
            // 684df0 initializes flags 0x20b. SRB and RB pair contact flags are clear.
            body.contact_shapes = Some(Vec::new());
        }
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
        if !no_physics {
            self.bodies.push(body);
        }
        self.fragments.insert(
            id,
            FragmentInstance {
                owner,
                attribute_key: profile.key,
                mass: profile.mass,
                render_id,
                scene_id: source.identity.scene_id,
                fixed_pose: no_physics.then_some(pose),
                explosion_force_scale: profile.explosion_force_scale,
                local_center: center,
                source_pose_inverse: Mat4::from(
                    Affine3A::from_mat4(source.original_pose).inverse(),
                ),
                gpu_ready: false,
                rendered: None,
                invisible_ticks: 0,
                invisible_duration: profile.field_c141f7f8,
                collision_root_index,
                effect_state: FragmentEffectState::default(),
            },
        );
        true
    }
    fn dispatch_sequence(
        &mut self,
        id: u64,
        impact: Option<&PropImpact>,
        trigger: SequenceTrigger,
    ) {
        if self
            .sequences
            .get(&id)
            .is_none_or(|s| s.phase() != crate::destruction::SequencePhase::Default)
        {
            return;
        }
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
        let commands = match trigger {
            SequenceTrigger::Impact => sequence.impact_1(),
            SequenceTrigger::Detached => sequence.world_detached(),
            SequenceTrigger::Stimulus(system, event) => sequence.stimulus(system, event),
        };
        if commands.is_empty() {
            return;
        }
        let mut signals = Vec::new();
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
                    let parts = if let Some(resource) = &source.barrel {
                        &resource.collision_parts
                    } else if let Some(preload) = &self.destruction_preload {
                        &preload.resources.collision_parts
                    } else {
                        continue;
                    };
                    let Some((resolved_pose, resolved_vector)) =
                        crate::prop_effect_dispatch::resolve_parts(
                            parts,
                            0,
                            parent_body_pose,
                            marker_key,
                            &raw_words,
                            false,
                        )
                    else {
                        continue;
                    };
                    if self.effect_requests.len() < MAX_DESTRUCTION_OWNERS * 10 {
                        let request = PropEffectRequest {
                            emitter_body: id,
                            owner: id,
                            identity: source.identity,
                            source_body_pose: parent_body_pose,
                            impact: impact.cloned(),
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
                        };
                        // One original Effects dispatch has independent particle
                        // and sound consumers. Consuming one must not erase the other.
                        if matches!(
                            request.resource_name.as_str(),
                            "waterbarrel_sm1" | "hitcoin1"
                        ) && self.barrel_release_audio.len() < MAX_DESTRUCTION_OWNERS
                        {
                            self.barrel_release_audio.push(request.clone());
                        }
                        self.effect_requests.push(request);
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
                DestructionCommand::WakeOwner => {
                    if let Some(target) = self.bodies.iter_mut().find(|b| b.id == id) {
                        target.body.awake = true;
                        target.quiet_ticks = 0;
                        self.impacted.insert(id);
                    }
                }
                DestructionCommand::AreaStimulus {
                    system,
                    stimulus,
                    radius_bits,
                } => {
                    let radius = f32::from_bits(radius_bits);
                    for target in &self.bodies {
                        if self
                            .originals
                            .get(&target.id)
                            .and_then(|p| p.barrel.as_ref())
                            .is_some_and(|r| {
                                r.source.sequence_key == rockport_assets::thin_props::CABLE_SEQUENCE
                            })
                            && Vec3::from(target.body.position)
                                .distance_squared(parent_body_pose.w_axis.truncate())
                                < radius * radius
                        {
                            signals.push((target.id, system, stimulus));
                        }
                    }
                }
                DestructionCommand::Explosion { marker_key, words } => {
                    if let Some(pose) = source.barrel.as_ref().and_then(|r| {
                        crate::prop_effect_dispatch::marker_pose(
                            &r.collision_parts,
                            0,
                            parent_body_pose,
                            marker_key,
                        )
                    }) {
                        let speed = f32::from_bits(words[2]);
                        let end = f32::from_bits(words[3]);
                        let radius = f32::from_bits(words[4]);
                        let lifetime = end / speed;
                        if speed > 0.
                            && radius < end
                            && (2. / 120. ..=30.).contains(&lifetime)
                            && words[9] == 0
                        {
                            self.expansions.push(Expansion {
                                owner: id,
                                origin: pose.w_axis.truncate(),
                                speed,
                                end,
                                radius,
                                affect_source: words[5] != 0,
                            });
                        }
                    }
                }
                DestructionCommand::MissingFragmentMarker { .. } => {}
                DestructionCommand::HideSource { .. } => {
                    unreachable!("hide is acknowledged after successful native fragment creation")
                }
            }
        }
        self.bodies.sort_by_key(|body| body.id);
        for (target, system, event) in signals {
            self.dispatch_sequence(target, None, SequenceTrigger::Stimulus(system, event));
        }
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
        if ready.is_empty() {
            return;
        }
        for id in ready {
            self.authored
                .insert(id, self.pending_authored.remove(&id).expect("pending prop"));
        }
        self.sync(self.originals.values().cloned().collect::<Vec<_>>(), now);
    }
    /// Original registrations are immutable during sector residency. Only rebuild
    /// body ownership when the sorted set of ready sector IDs changes.
    pub(crate) fn sync_stream(
        &mut self,
        sectors: &BTreeMap<u32, Vec<OriginalProp>>,
        ready: impl Fn(u32) -> bool + Copy,
        now: f32,
    ) {
        let ids = sectors.keys().copied().filter(|id| ready(*id));
        if self
            .streamed_prop_sectors
            .as_ref()
            .is_some_and(|last| ids.clone().eq(last.iter().copied()))
        {
            self.departed.retain(|_, (time, _)| now <= *time + 180.);
            return;
        }
        let ids: Vec<_> = ids.collect();
        self.sync(ids.iter().flat_map(|id| sectors[id].iter().cloned()), now);
        self.streamed_prop_sectors = Some(ids);
    }
    /// GPU-ready ownership only. Stable file offsets are independent of ECS IDs.
    pub fn sync(&mut self, sources: impl IntoIterator<Item = OriginalProp>, now: f32) {
        self.streamed_prop_sectors = None;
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
        // Retain only the original reload-expiry window; source residency is
        // owned by streaming, so expanded catalogs do not accumulate bodies.
        self.departed.retain(|_, (time, _)| now <= *time + 180.);
    }
    /// Single-view host adapter for the native actually-rendered-frame test.
    /// Explicit GPU completion protects pending uploads; headless runs retain
    /// unknown visibility and never invent an invisible countdown.
    pub fn rendered_props(&mut self, rendered: &[(u32, usize)]) {
        if self.fragments.is_empty() {
            return;
        }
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
        if nfsmw_render::profile::enabled() {
            let awake = self.bodies.iter().filter(|prop| prop.body.awake).count();
            let particles = self.particles.as_ref().map_or(0, |p| p.active_count());
            let contact_shapes: usize = self
                .bodies
                .iter()
                .map(|prop| prop.contact_shapes.as_ref().map_or(1, Vec::len))
                .sum();
            let world_shapes: usize = self
                .bodies
                .iter()
                .map(|prop| prop.world_shapes.as_ref().map_or(1, Vec::len))
                .sum();
            let invalid_bodies: Vec<_> = self
                .bodies
                .iter()
                .filter(|prop| {
                    !prop
                        .body
                        .position
                        .iter()
                        .chain(&prop.body.velocity)
                        .chain(&prop.body.angular_velocity)
                        .chain(&prop.body.quaternion)
                        .all(|value| value.is_finite())
                })
                .map(|prop| prop.id)
                .collect();
            nfsmw_render::profile::event(
                "props.tick",
                format!(
                    "tick={};bodies={};awake={awake};contact_shapes={contact_shapes};world_shapes={world_shapes};candidates={};hits={};impacts={};world_contacts={};fragments={};particles={particles};pending_updates={};effect_requests={};invalid_bodies={invalid_bodies:?};rejected={:?};residency_blocked={:?}",
                    self.simulation_ticks,
                    self.bodies.len(),
                    report.broadphase_candidates,
                    report.narrowphase_hits,
                    report.impacts.len(),
                    report.world_contacts.len(),
                    self.fragments.len(),
                    self.pending_fragment_updates.len(),
                    self.effect_requests.len(),
                    report.rejected_ids,
                    report.residency_blocked_ids,
                ),
            );
            for hit in &report.impacts {
                nfsmw_render::profile::event(
                    "props.impact",
                    format!(
                        "tick={};id={};impulse={};relative_normal_speed={};solver_iterations={};released={}",
                        self.simulation_ticks,
                        hit.id,
                        hit.impulse,
                        hit.relative_normal_speed,
                        hit.solver_iterations,
                        hit.released,
                    ),
                );
            }
        }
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
        let is_impact_program = |source: &OriginalProp| {
            source.barrel.as_ref().is_some_and(|r| {
                matches!(
                    r.source.sequence_key,
                    rockport_assets::impact_fragments::SEQUENCE
                        | rockport_assets::impact_fragments::SHELTER
                        | rockport_assets::thin_props::HEAD_SEQUENCE
                ) || rockport_assets::wood_impact::action_count(r.source.sequence_key).is_some()
            })
        };
        let qualifies = |source: &OriginalProp, velocity: Vec3, impulse: f32| {
            if source.barrel.as_ref().is_some_and(|r| {
                r.source.sequence_key == rockport_assets::thin_props::HEAD_SEQUENCE
            }) {
                // 6772c0 admits the first IMPACT tier at exactly 1 m/s.
                impulse > 0. && velocity.is_finite() && velocity.length_squared() >= 1.
            } else {
                crate::fragment_effects::qualifying_impact(velocity, impulse)
            }
        };
        let mut notifications = BTreeMap::new();
        for impact in &report.impacts {
            if let Some(source) = self.originals.get(&impact.id) {
                let impact_trigger = is_impact_program(source);
                if (source.destruction.is_none()
                    && source.barrel.is_none()
                    && !source.guarded_release.is_some_and(|r| r > 0.))
                    || impact.released
                    || impact_trigger
                {
                    self.impacted.insert(impact.id);
                }
                if (impact_trigger
                    && qualifies(
                        source,
                        impact.relative_velocity,
                        impact.prop_linear_impulse.length(),
                    ))
                    || (!impact_trigger
                        && (source.destruction.is_some() || source.barrel.is_some())
                        && impact.released)
                {
                    notifications
                        .entry(impact.id)
                        .or_insert((Some(impact), impact_trigger));
                }
            }
        }
        for (id, contact) in &report.world_contacts {
            if self.originals.get(id).is_some_and(|source| {
                is_impact_program(source)
                    && qualifies(source, contact.relative_velocity, contact.normal_impulse)
            }) {
                notifications.entry(*id).or_insert((None, true));
            }
        }
        for (id, (impact, impact_trigger)) in notifications {
            self.dispatch_sequence(
                id,
                impact,
                if impact_trigger {
                    SequenceTrigger::Impact
                } else {
                    SequenceTrigger::Detached
                },
            );
        }
        self.advance_expansions();
        self.advance_particles();
        self.last_report = report;
    }
    // 677100 supplies the velocity deficit along the contact normal. The host
    // collision adapter supplies the nearest point on the admitted oriented boxes.
    fn advance_expansions(&mut self) {
        if self.expansions.is_empty() {
            return;
        }
        let mut notifications = BTreeSet::new();
        for pulse in &mut self.expansions {
            for target in &mut self.bodies {
                if !pulse.affect_source && target.id == pulse.owner {
                    continue;
                }
                let position = Vec3::from(target.body.position);
                let broad_radius = target.half.length() + pulse.radius;
                if position.distance_squared(pulse.origin) >= broad_radius * broad_radius {
                    continue;
                }
                let scale = self
                    .fragments
                    .get(&target.id)
                    .map(|f| f.explosion_force_scale)
                    .or_else(|| {
                        self.originals
                            .get(&target.id)
                            .map(|p| p.explosion_force_scale)
                    })
                    .unwrap_or(0.);
                if scale <= 0. {
                    continue;
                }
                let orientation = Quat::from_array(target.body.quaternion);
                let local = orientation.conjugate() * (pulse.origin - position);
                let Some((point, local_normal)) =
                    expansion_contact(local, target.half, pulse.radius)
                else {
                    continue;
                };
                let lever = orientation * point;
                let normal = orientation * local_normal;
                notifications.insert(target.id);
                if target.pin.is_some_and(|pin| pin.pinned) {
                    continue;
                }
                let speed = (Vec3::from(target.body.velocity)
                    + Vec3::from(target.body.angular_velocity).cross(lever))
                .dot(normal);
                let deficit = pulse.speed * scale - speed;
                if deficit > 0. {
                    target.body.velocity =
                        (Vec3::from(target.body.velocity) + normal * deficit).to_array();
                    target.body.awake = true;
                    // SimpleRigidBody::ResolveForce(force, point) ignores the lever.
                    if target.simple_body {
                        continue;
                    }
                    let impulse = normal * deficit / target.body.inverse_mass;
                    let torque = lever.cross(impulse);
                    let omega = Vec3::from(nfsmw_vehicle::native_rigidbody::native_transform(
                        torque.to_array(),
                        &target.body.world_inverse_inertia,
                    ));
                    target.body.angular_velocity =
                        (Vec3::from(target.body.angular_velocity) + omega).to_array();
                }
            }
        }
        self.expansions.retain_mut(|pulse| {
            pulse.radius += pulse.speed / 120.;
            pulse.radius <= pulse.end
        });
        for id in notifications {
            self.dispatch_sequence(id, None, SequenceTrigger::Stimulus(0xe9df3d6a, 0xab556d39));
        }
    }
    fn advance_particles(&mut self) {
        let Some(particles) = &mut self.particles else {
            return;
        };
        self.effect_requests.retain(|request| {
            use rockport_assets::particles::*;
            let group: &[u32] = match request.resource_name.as_str() {
                // Consume the original event without spawning or deferring it.
                "leaffall1" => return false,
                "sprkdir_lg1" => &LARGE_SPARK_EMITTERS,
                "sprkdir_md1" => &SPARK_EMITTERS,
                "wooddust1" => &WOOD_DUST_EMITTERS,
                "hitdust1" => &HIT_DUST_EMITTERS,
                "hitcoin1" => &COIN_EMITTERS,
                "waterbarrel_sm1" => &WATER_EMITTERS,
                "glasstrail1" => &GLASS_EMITTERS,
                _ => return true,
            };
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
            let result = particles.spawn_group_owned(request.owner, pose, vector, seed, group);
            if let Err(error) = result {
                self.destruction_diagnostics.insert(
                    request.owner,
                    format!("original {} rejected: {error}", request.resource_name),
                );
            }
            false
        });
        particles.tick();
    }
    pub(crate) fn preload_breaker_particles(
        &mut self,
        root: &Path,
    ) -> Result<(), Box<dyn std::error::Error>> {
        use rockport_assets::{destruction_particle_textures as textures, particles as assets};
        if !self.breaker_emitters.is_empty() {
            return Ok(());
        }
        let groups = assets::load_breakers(root)?;
        let texture_keys: BTreeSet<_> = groups
            .iter()
            .flat_map(|(_, group)| group.iter().map(assets::ParticleProfile::texture_key))
            .filter(|key| !self.particle_textures.contains_key(key))
            .collect();
        let textures =
            textures::load_selected(root, &texture_keys.into_iter().collect::<Vec<_>>())?;
        if self.particles.is_none() {
            self.particles = Some(crate::environment_particles::EnvironmentParticles::new(
                assets::load(root)?,
            )?);
        }
        let particles = self.particles.as_mut().unwrap();
        let mut emitters = BTreeMap::new();
        for (name, profiles) in groups {
            // exp_lg2 references two profiles five times. Share their bytes
            // without merging the five authored instances.
            let keys = profiles.iter().map(|p| p.key).collect::<Vec<_>>();
            particles.add_shared_group(profiles, &keys)?;
            emitters.insert(name, keys);
        }
        self.particle_textures.extend(textures);
        self.breaker_emitters = emitters;
        Ok(())
    }

    /// ESpawnExplosion is a physical stimulus. Its associated visible effects
    /// arrive separately as named triggers in the same CARP action.
    pub(crate) fn breaker_expansion(
        &mut self,
        origin: Vec3,
        pulse: crate::breaker_sequence::Pulse,
    ) {
        let crate::breaker_sequence::Pulse { speed, radius, end } = pulse;
        if speed > 0. && radius >= 0. && radius < end && (2. / 120. ..=30.).contains(&(end / speed))
        {
            self.expansions.push(Expansion {
                owner: u64::MAX,
                origin,
                radius,
                end,
                speed,
                affect_source: true,
            });
        }
    }

    pub(crate) fn breaker_effect(
        &mut self,
        name: &str,
        position: Vec3,
        seed: u32,
        stop_after: f32,
    ) {
        let (Some(system), Some(group)) = (&mut self.particles, self.breaker_emitters.get(name))
        else {
            return;
        };
        let owner = (1u64 << 61) | u64::from(seed);
        let _ = system.spawn_group_until(
            owner,
            Mat4::from_translation(position),
            Vec3::Y,
            seed,
            group,
            stop_after,
        );
    }

    pub(crate) fn preload_traffic_particles(
        &mut self,
        root: &Path,
    ) -> Result<(), Box<dyn std::error::Error>> {
        use rockport_assets::{destruction_particle_textures as textures, particles as assets};
        if self.particles.is_none() {
            self.particles = Some(crate::environment_particles::EnvironmentParticles::new(
                assets::load(root)?,
            )?);
            self.particle_textures = textures::load(root)?;
        }
        let particles = self.particles.as_mut().unwrap();
        if !self.particle_textures.contains_key(&0xfbbc7865) {
            particles.add_wood_profiles(assets::load_wood_dust(root)?)?;
            self.particle_textures
                .extend(textures::load_wood_dust(root)?);
        }
        if !self.particle_textures.contains_key(&0xc55cfa87) {
            particles
                .add_shared_group(assets::load_light_sparks(root)?, &assets::SPARK_EMITTERS)?;
            self.particle_textures
                .extend(textures::load_selected(root, &[0xc55cfa87])?);
        }
        Ok(())
    }

    pub(crate) fn remove_traffic_particles(&mut self, id: usize) {
        if let Some(particles) = &mut self.particles {
            particles.remove_owner((1u64 << 63) | id as u64);
        }
    }

    pub(crate) fn traffic_particles(
        &mut self,
        id: usize,
        position: Vec3,
        velocity: Vec3,
        seed: u32,
        group: &[u32],
    ) {
        if let Some(particles) = &mut self.particles {
            let owner = (1u64 << 63) | id as u64;
            let _ = particles.spawn_group_owned(
                owner,
                glam::Mat4::from_translation(position),
                velocity.try_normalize().unwrap_or(Vec3::Y),
                seed,
                group,
            );
        }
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
        let Some(source) = self.originals.get(&fragment.owner) else {
            return;
        };
        let (program, parts) = if let Some(resource) = &source.barrel {
            if resource.source.key == rockport_assets::destruction::GLASS_ATTRIBUTE {
                let Some(preload) = &self.destruction_preload else {
                    return;
                };
                (preload.fragment_program.as_ref(), &resource.collision_parts)
            } else {
                let Some(program) = self
                    .barrel_preloads
                    .get(&(resource.solid_key, resource.collision_key))
                    .and_then(|preload| preload.fragment_programs.get(&fragment.attribute_key))
                else {
                    return;
                };
                (program, &resource.collision_parts)
            }
        } else {
            let Some(preload) = &self.destruction_preload else {
                return;
            };
            (
                preload.fragment_program.as_ref(),
                &preload.resources.collision_parts,
            )
        };
        if !fragment.effect_state.impact(program, velocity, impulse) {
            return;
        }
        let Some(body) = self.bodies.iter().find(|body| body.id == id) else {
            return;
        };
        let pose = Mat4::from_rotation_translation(
            Quat::from_array(body.body.quaternion),
            Vec3::from(body.body.position),
        );
        for action in &program.actions {
            let Some((resolved_pose, resolved_vector)) = crate::prop_effect_dispatch::resolve_parts(
                parts,
                fragment.collision_root_index,
                pose,
                action.marker_key,
                &action.raw_words,
                false,
            ) else {
                continue;
            };
            if self.effect_requests.len() >= MAX_DESTRUCTION_OWNERS * 16 {
                break;
            }
            self.effect_requests.push(PropEffectRequest {
                emitter_body: id,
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
        if let Some(test) = &mut self.impact_test {
            test.reset();
        }
        let owners: Vec<_> = self.sequences.keys().copied().collect();
        for owner in owners {
            self.remove_fragment_owner(owner);
        }
        self.expansions.clear();
        self.effect_requests.clear();
        self.barrel_release_audio.clear();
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
        self.restore_render_defaults |= !self.impacted.is_empty() || !self.hidden.is_empty();
        self.impacted.clear();
        self.hidden.clear();
        self.departed.clear();
        self.last_report = StepReport::default();
    }
    pub fn render_updates(&self) -> Vec<SceneUpdate> {
        self.instance_updates(self.originals.keys())
    }

    pub(crate) fn changed_render_updates(&self) -> Vec<SceneUpdate> {
        self.instance_updates(self.impacted.union(&self.hidden))
    }

    fn instance_updates<'a>(&'a self, ids: impl Iterator<Item = &'a u64>) -> Vec<SceneUpdate> {
        let body = |id: &u64| {
            self.bodies
                .binary_search_by_key(id, |b| b.id)
                .ok()
                .map(|i| &self.bodies[i])
        };
        let mut updates: BTreeMap<u32, Vec<InstanceTransform>> = BTreeMap::new();
        for id in ids {
            let Some(source) = self.originals.get(id) else {
                continue;
            };
            let matrix = if !self.impacted.contains(id) {
                Mat4::IDENTITY
            } else {
                body(id).map_or(Mat4::IDENTITY, |b| {
                    Mat4::from_rotation_translation(
                        Quat::from_array(b.body.quaternion),
                        Vec3::from(b.body.position),
                    ) * Mat4::from_translation(-source.placed_center())
                        // Source placements are affine. The general Mat4 inverse
                        // can round homogeneous w away from exactly one, causing
                        // the renderer to reject valid tilted props after impact.
                        * Mat4::from(Affine3A::from_mat4(source.original_pose).inverse())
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
            let pose = fragment.fixed_pose.or_else(|| {
                body(id).map(|body| {
                    Mat4::from_rotation_translation(
                        Quat::from_array(body.body.quaternion),
                        Vec3::from(body.body.position),
                    )
                })
            });
            if let Some(pose) = pose {
                let matrix = pose
                    * Mat4::from_translation(-fragment.local_center)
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
        if std::mem::take(&mut self.restore_render_defaults) {
            pending.extend(self.render_updates());
        } else {
            pending.extend(self.changed_render_updates());
        }
        pending
    }
    pub(crate) fn update_impact_destruction(&mut self) {
        if let Some(test) = &mut self.impact_test {
            test.destroyed |= self
                .sequences
                .get(&test.body_id)
                .is_some_and(|s| s.phase() != crate::destruction::SequencePhase::Default);
            test.particles_emitted |= self
                .particles
                .as_ref()
                .is_some_and(|particles| particles.has_owner_particles(test.body_id));
            test.fragments = test.fragments.max(
                self.fragments
                    .values()
                    .filter(|fragment| fragment.owner == test.body_id)
                    .count(),
            );
        }
    }

    pub(crate) fn impact_snapshot(&self) -> Option<serde_json::Value> {
        let test = self.impact_test.as_ref()?;
        let source = self.originals.get(&test.body_id);
        let body = self.bodies.iter().find(|b| b.id == test.body_id);
        let displacement = source.zip(body).map(|(source, body)| {
            (Vec3::from(body.body.position)
                - source
                    .original_pose
                    .transform_point3(source.placed_center()))
            .to_array()
        });
        Some(serde_json::json!({
            "asset_id": test.asset,
            "test_speed_kmh": test.speed,
            "contact_detected": test.speed.is_some(),
            "vehicle_linear_impulse_ns": test.vehicle_impulse,
            "vehicle_angular_velocity_delta": test.vehicle_angular_delta,
            "prop_displacement_m": displacement,
            "prop_rotation_quaternion": body.map(|b| b.body.quaternion),
            "prop_linear_velocity": body.map(|b| b.body.velocity),
            "prop_angular_velocity": body.map(|b| b.body.angular_velocity),
            "runtime_state": if test.destroyed { "destroyed" }
                else if body.is_some() { "resident" }
                else if test.body_id == 0 { "visual only" }
                else { "pending visual admission" },
            "destruction_triggered": test.destroyed,
            "active_fragments": self.fragments.values().filter(|f| f.owner == test.body_id).count(),
            "debris_spawned": test.fragments,
            "audio_requests_accepted": test.audio_requests,
            "audio_played": serde_json::Value::Null,
            "particles_emitted": test.particles_emitted,
            "runtime_errors": test.errors.iter().chain(self.destruction_diagnostics.get(&test.body_id)).collect::<Vec<_>>(),
            "original_game_parity": "unmeasured"
        }))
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
            lines.push(format!("M6.3C owner {id}: {:?}, pinned {}, fragments {}, pending effect requests {}; resource-specific glass/water consumers; host contact adapter is provisional; sequence duration is not debris lifetime", sequence.phase(), sequence.pinned(),
                self.fragments.values().filter(|f| f.owner == *id).count(), self.effect_requests.iter().filter(|r| r.owner == *id).count()));
        }
        if let Some(particles) = &self.particles {
            lines.push(format!("Original glass/water emitters: {} active particles, {} capacity drops, {} source nonpositive-rate emitter suppressions; bounded host120Hz scheduler", particles.active_count(), particles.capacity_drops, particles.suppressed_nonpositive_rate));
        }
        for (id, fragment) in &self.fragments {
            lines.push(format!("original fragment {id}: owner {}, collision part {}, effect state {:?}, v {:?}, w {:?}, rendered {:?}, invisible {:.3}s", fragment.owner, fragment.collision_root_index, fragment.effect_state,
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

    #[test]
    #[ignore = "requires installed original assets via NFS_MW_ROOT"]
    fn installed_breaker_particles_use_named_emitters_and_stop() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut runtime = PropRuntime::default();
        runtime.preload_breaker_particles(&root).unwrap();
        runtime.preload_traffic_particles(&root).unwrap();
        runtime.preload_breaker_particles(&root).unwrap();
        assert_eq!(runtime.breaker_emitters.len(), 14);
        assert_eq!(
            runtime.breaker_emitters["exp_lg2"],
            [0xd6598640, 0x14ee7562, 0xd6598640, 0xd6598640, 0x14ee7562],
        );
        runtime.breaker_effect("ESpawnExplosion", Vec3::ZERO, 1, 0.);
        runtime.advance_particles();
        assert_eq!(runtime.particles.as_ref().unwrap().active_count(), 0);
        for (effect, texture) in [
            ("exp_gasstation", 0xcf9b_cf6d),
            ("dustbillow_lg1", 0x1c96_0c2e),
            ("sprkdir_lg1", 0xc967_8ba8),
            ("fountain1", 0xf5ea_96e6),
            ("waterbarrel_lg1", 0xa8f0_5a25),
            ("glasstrail1", 0x8aa1_2c5f),
        ] {
            let stop = if effect == "fountain1" {
                7.9533 - 1.62
            } else {
                0.
            };
            runtime.breaker_effect(effect, Vec3::Y, 42, stop);
            let particles = runtime.particles.as_mut().unwrap();
            let mut seen = false;
            for _ in 0..60 {
                particles.tick();
                seen |= particles.sprites().iter().any(|s| s.texture_key == texture);
            }
            assert!(
                seen && runtime.particle_textures.contains_key(&texture),
                "{effect}"
            );
            for _ in 0..1200 {
                particles.tick();
            }
            assert_eq!(particles.active_count(), 0, "{effect} failed to stop");
        }
    }
    #[test]
    fn explosion_contacts_oriented_box_faces_edges_and_interior() {
        let half = Vec3::new(1., 2., 3.);
        assert!(expansion_contact(Vec3::new(2., 0., 0.), half, 1.).is_none());
        let (point, normal) = expansion_contact(Vec3::new(1.3, 2.4, 0.), half, 0.6).unwrap();
        assert!(point.abs_diff_eq(Vec3::new(1., 2., 0.), 1e-5));
        assert!(normal.abs_diff_eq(Vec3::new(-0.6, -0.8, 0.), 1e-5));
        let (point, normal) = expansion_contact(Vec3::new(0.1, 0., 0.), half, 0.5).unwrap();
        assert_eq!(normal, -Vec3::X);
        assert_eq!(point, Vec3::new(1.5, 0., 0.));
    }
    fn source() -> OriginalProp {
        OriginalProp {
            guarded_release: None,
            destruction: None,
            barrel: None,
            compound: None,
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
            placement_center_delta: Vec3::ZERO,
            mass: 100.,
            vehicle_unaffected: true,
            explosion_force_scale: 1.,
            is_wooshable: true,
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
    #[ignore = "requires installed original wood sequences, collision profiles and Rockport registrations"]
    fn wood_impact_sound_dispatches_once_per_registration_and_reset(
    ) -> Result<(), Box<dyn std::error::Error>> {
        use rockport_assets::wood_impact::{action_count, EFFECT_NAME, SOUND_ACTION};
        use std::io::{Read, Seek, SeekFrom};
        let root = std::path::PathBuf::from(
            std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?,
        );
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
        let attributes = std::fs::read(root.join("GLOBAL/attributes.bin"))?;
        let catalog = rockport_assets::props::PropCatalog::from_sources(&track, &attributes)?;
        let mut runtime = PropRuntime::default();
        runtime.preload_barrels(
            &root,
            catalog
                .barrel_resources()
                .filter(|r| action_count(r.source.sequence_key).is_some())
                .cloned(),
        )?;
        let mut stream = nfsmw_formats::pack::Reader::open(root.join("TRACKS/STREAML2RA.BUN"))?;
        let directory =
            nfsmw_formats::scenery::directory(&track, stream.logical_len() as usize)?;
        let mut count = 0;
        let mut tested_wood_fragments = BTreeSet::new();
        for section in directory {
            stream.seek(SeekFrom::Start(section.stream_offset as u64))?;
            let mut bytes = vec![0; section.stream_bytes];
            stream.read_exact(&mut bytes)?;
            for prop in catalog.sector_records(section.id, &bytes, section.stream_offset)? {
                if !prop
                    .barrel
                    .as_ref()
                    .is_some_and(|r| action_count(r.source.sequence_key).is_some())
                {
                    continue;
                }
                let id = prop.identity.registration_offset as u64;
                let fragment_count =
                    rockport_assets::wood_impact::bound_fragments(prop.collision_key);
                if fragment_count != 0 && !tested_wood_fragments.insert(prop.collision_key) {
                    continue;
                }
                let (wood_dust, hit_dust) =
                    rockport_assets::wood_impact::source_dust(prop.collision_key);
                let pinned = prop.barrel.as_ref().unwrap().source.contact_release > 0.;
                let center = prop.original_pose.transform_point3(prop.placed_center());
                runtime.sync([prop], 0.);
                assert_eq!(runtime.bodies.len(), 1);
                assert_eq!(runtime.bodies[0].pin.is_some(), pinned);
                let mut contact = impact(id, false);
                contact.impacts[0].prop_linear_impulse = Vec3::X;
                for _ in 0..2 {
                    contact.impacts[0].relative_velocity = Vec3::X;
                    runtime.record(contact.clone());
                    assert!(runtime.take_effect_requests().is_empty());
                    contact.impacts[0].relative_velocity = Vec3::X * 1.1;
                    runtime.record(contact.clone());
                    let effects = runtime.take_effect_requests();
                    assert_eq!(effects.len(), 1);
                    let e = &effects[0];
                    assert_eq!(
                        (e.resource_name.as_str(), e.marker_key, e.raw_words),
                        (EFFECT_NAME, 0, SOUND_ACTION)
                    );
                    assert!(e
                        .resolved_pose
                        .unwrap()
                        .w_axis
                        .truncate()
                        .abs_diff_eq(center, 0.001));
                    assert_eq!(e.resolved_vector, Some(Vec3::Y));
                    assert_eq!(runtime.fragments.len(), fragment_count);
                    assert_eq!(runtime.hidden.contains(&id), fragment_count != 0);
                    runtime.record(contact.clone());
                    assert!(runtime.take_effect_requests().is_empty());
                    if wood_dust || hit_dust {
                        for _ in 0..8 {
                            runtime.record(StepReport::default());
                        }
                        let sprites = runtime.particles.as_ref().unwrap().sprites();
                        for key in [0x0384c271, 0xfbbc7865]
                            .into_iter()
                            .filter(|&key| key != 0xfbbc7865 || wood_dust)
                        {
                            assert!(sprites
                                .iter()
                                .any(|s| s.texture_key == key && s.center.is_finite()));
                        }
                    }
                    for child_id in runtime.fragments.keys().copied().collect::<Vec<_>>() {
                        let mut child_contact = contact.clone();
                        child_contact.impacts[0].id = child_id;
                        runtime.record(child_contact.clone());
                        let sounds = runtime.take_effect_requests();
                        assert_eq!(sounds.len(), 1);
                        assert_eq!(sounds[0].resource_name, EFFECT_NAME);
                        assert_ne!(sounds[0].collision_root_index, 0);
                        runtime.record(child_contact);
                        assert!(runtime.take_effect_requests().is_empty());
                    }
                    runtime.reset();
                    assert_eq!(runtime.bodies.len(), 1);
                    assert!(runtime.fragments.is_empty() && runtime.hidden.is_empty());
                    runtime.take_render_updates();
                }
                count += usize::from(fragment_count == 0);
            }
        }
        assert_eq!(count, 69);
        assert_eq!(tested_wood_fragments.len(), 10);
        Ok(())
    }

    #[test]
    #[ignore = "requires NFS_MW_ROOT installed original BMW and Rockport assets"]
    fn every_scaled_registration_contacts_original_bmw_primitives(
    ) -> Result<(), Box<dyn std::error::Error>> {
        use nfsmw_vehicle::{dynamic_props, static_collision::Primitive, CollisionWorld, FIXED_DT};
        let root = std::path::PathBuf::from(
            std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?,
        );
        let (_, drive, _) = crate::drive::load(&root)?;
        let initial = drive.vehicle.diagnostic_native_body().ok_or("BMW body")?;
        let response = drive
            .vehicle
            .diagnostic_collision_response()
            .ok_or("BMW response")?;
        let inverse = Quat::from_array(initial.quaternion).conjugate();
        let local = |point: Vec3| inverse * (point - Vec3::from(initial.position));
        let shapes: Vec<_> = drive
            .vehicle
            .static_collision_primitives_world()
            .into_iter()
            .map(|shape| match shape {
                Primitive::Box {
                    center,
                    rotation,
                    half,
                } => Primitive::Box {
                    center: local(center),
                    rotation: inverse * rotation,
                    half,
                },
                Primitive::Sphere { center, radius } => Primitive::Sphere {
                    center: local(center),
                    radius,
                },
            })
            .collect();
        let aim = shapes
            .iter()
            .find_map(|shape| match shape {
                Primitive::Box { center, .. } => Some(*center),
                _ => None,
            })
            .ok_or("BMW primary box")?;
        let mut loader = rockport_assets::sector::SectorLoader::new(&root)?;
        let mut world = CollisionWorld::unloaded();
        world.set_residency_bounds(Vec3::splat(-20000.), Vec3::splat(20000.))?;
        let mut hits = 0;
        for sector in loader.streaming_inventory()? {
            for source in loader.load_prop_registrations(sector.id)? {
                if (source.visual_scale - Vec3::ONE).abs().max_element() <= 0.001 {
                    continue;
                }
                let target = body(&source);
                let offset = target
                    .contact_shapes
                    .as_ref()
                    .and_then(|list| list.first())
                    .map_or(Vec3::ZERO, |s| match s {
                        Primitive::Box { center, .. } | Primitive::Sphere { center, .. } => *center,
                    });
                let center = Vec3::from(target.body.position)
                    + Quat::from_array(target.body.quaternion) * offset;
                let mut targets = [target];
                let mut car = initial.clone();
                car.quaternion = Quat::IDENTITY.to_array();
                car.position =
                    (center - aim - Vec3::Z * (10. + source.half_extents.length())).to_array();
                car.velocity = (Vec3::Z * (60. / 3.6)).to_array();
                car.angular_velocity = [0.; 3];
                car.refresh_orientation();
                car.awake = true;
                let mut hit = false;
                for _ in 0..240 {
                    let old = car.clone();
                    car.integrate(FIXED_DT);
                    let report = dynamic_props::step_with_vehicle_response(
                        &mut targets,
                        &mut car,
                        &old,
                        &shapes,
                        &world,
                        FIXED_DT,
                        source.gravity_y,
                        response,
                    );
                    if report.impacts.iter().any(|impact| impact.impulse > 0.) {
                        hit = true;
                        break;
                    }
                }
                assert!(
                    hit,
                    "{} 0x{:x}",
                    source.model_name, source.identity.registration_offset
                );
                assert!(Vec3::from(car.velocity).is_finite());
                assert!(Vec3::from(targets[0].body.angular_velocity).is_finite());
                hits += 1;
            }
        }
        assert!(
            hits >= 256,
            "scaled BMW contact coverage regressed to {hits}"
        );
        println!("All {hits} admitted scaled registrations contacted the original BMW primitives.");
        Ok(())
    }

    #[test]
    fn scaled_placement_moves_baked_vertices_about_registered_center() {
        let mut placed = source();
        placed.original_pose =
            Mat4::from_rotation_translation(Quat::from_rotation_y(0.8), Vec3::X * 15.);
        placed.placement_center_delta = Vec3::new(-0.2, 0.1, 0.3);
        placed.visual_scale = Vec3::new(0.8, 1.4, 1.1);
        let center = placed
            .original_pose
            .transform_point3(placed.placed_center());
        let mut runtime = PropRuntime::default();
        runtime.sync([placed], 0.);
        let body = &mut runtime.bodies[0].body;
        assert!(Vec3::from_array(body.position).abs_diff_eq(center, 1e-5));
        body.position = (center + Vec3::X).to_array();
        runtime.record(impact(1024, false));
        let updates = runtime.render_updates();
        let SceneUpdate::InstanceTransforms { transforms, .. } = &updates[0] else {
            panic!()
        };
        let delta = Mat4::from_cols_array_2d(&transforms[0].matrix);
        assert!(delta.abs_diff_eq(Mat4::from_translation(Vec3::X), 1e-5));
        runtime.reset();
        assert!(Vec3::from_array(runtime.bodies[0].body.position).abs_diff_eq(center, 1e-5));
    }

    #[test]
    fn untouched_props_use_uploaded_identity_and_reset_restores_it_once() {
        let mut runtime = PropRuntime::default();
        runtime.sync([source()], 0.);
        assert!(runtime.take_render_updates().is_empty());
        runtime.record(impact(1024, false));
        assert!(!runtime.take_render_updates().is_empty());
        runtime.reset();
        let updates = runtime.take_render_updates();
        let [SceneUpdate::InstanceTransforms { transforms, .. }] = updates.as_slice() else {
            panic!("missing reset transform");
        };
        assert_eq!(transforms[0].matrix, Mat4::IDENTITY.to_cols_array_2d());
        assert!(transforms[0].visible);
        assert!(runtime.take_render_updates().is_empty());
    }

    #[test]
    fn tilted_original_cone_keeps_exact_affine_render_contract_after_impact() {
        // Installed sector 474, registration 212886320. A general Mat4 inverse
        // yields homogeneous w=1.0000001 for this finite rigid source pose.
        let mut placed = source();
        placed.original_pose = Mat4::from_cols_array(&[
            0.7183797,
            0.04383976,
            -0.6942685,
            0.,
            -0.09373631,
            0.9950108,
            -0.034161463,
            0.,
            0.68930703,
            0.08961907,
            0.7189049,
            0.,
            1991.6943,
            114.862,
            -725.43506,
            1.,
        ]);
        placed.local_center = Vec3::Y * 0.37;
        let original_point = placed.original_pose.transform_point3(Vec3::ZERO);
        let mut runtime = PropRuntime::default();
        runtime.sync([placed], 0.);
        runtime.bodies[0].body.position[0] += 1.;
        runtime.record(impact(1024, false));
        let updates = runtime.render_updates();
        let SceneUpdate::InstanceTransforms { transforms, .. } = &updates[0] else {
            panic!()
        };
        let delta = Mat4::from_cols_array_2d(&transforms[0].matrix);
        assert_eq!(
            [
                delta.x_axis.w,
                delta.y_axis.w,
                delta.z_axis.w,
                delta.w_axis.w
            ],
            [0., 0., 0., 1.]
        );
        assert!(delta.inverse().is_finite());
        assert!(
            delta
                .transform_point3(original_point)
                .distance(original_point + Vec3::X)
                < 0.001
        );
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
                attribute_key: source().attribute_key,
                mass: source().mass,
                render_id,
                scene_id: 171,
                local_center: Vec3::ZERO,
                source_pose_inverse: Mat4::IDENTITY,
                fixed_pose: None,
                explosion_force_scale: 0.,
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
    #[test]
    #[ignore = "requires installed Rockport scenery, original fragment models and effects"]
    fn thin_controller_detaches_light_and_signals_only_cables_inside_radius(
    ) -> Result<(), Box<dyn std::error::Error>> {
        use rockport_assets::thin_props::{
            CABLE_SEQUENCE, HEAD_SEQUENCE, LIGHT_SEQUENCE, SHRUB_SEQUENCE, TREE_SEQUENCE,
        };
        use std::io::{Read, Seek, SeekFrom};
        let root = std::path::PathBuf::from(
            std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?,
        );
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
        let attributes = std::fs::read(root.join("GLOBAL/attributes.bin"))?;
        let catalog = rockport_assets::props::PropCatalog::from_sources(&track, &attributes)?;
        let mut runtime = PropRuntime::default();
        runtime.preload_barrels(
            &root,
            catalog
                .barrel_resources()
                .filter(|r| rockport_assets::thin_props::is_sequence(r.source.sequence_key))
                .cloned(),
        )?;
        let tree_audio = crate::audio_environment::GlassAudioProfile::load_tree_break(&root, 1)?;
        assert_eq!(tree_audio.descriptor_ordinals(), [519, 520, 521]);
        let shrub_audio = crate::audio_environment::GlassAudioProfile::load_shrub_break(&root, 1)?;
        assert!(!shrub_audio.descriptor_ordinals().is_empty());
        let mut stream = nfsmw_formats::pack::Reader::open(root.join("TRACKS/STREAML2RA.BUN"))?;
        let mut found = BTreeMap::new();
        for section in nfsmw_formats::scenery::directory(&track, stream.logical_len() as usize)?
        {
            stream.seek(SeekFrom::Start(section.stream_offset as u64))?;
            let mut bytes = vec![0; section.stream_bytes];
            stream.read_exact(&mut bytes)?;
            for p in catalog.sector_records(section.id, &bytes, section.stream_offset)? {
                let Some(r) = &p.barrel else {
                    continue;
                };
                if rockport_assets::thin_props::is_sequence(r.source.sequence_key)
                    && (r.source.sequence_key != LIGHT_SEQUENCE || r.collision_key == 0xb1a4176b)
                {
                    found.entry(r.source.sequence_key).or_insert(p);
                }
            }
            if found.len() == 5 {
                break;
            }
        }
        assert_eq!(found.len(), 5);
        let id = |p: &OriginalProp| p.identity.registration_offset as u64;
        let lamp = id(&found[&LIGHT_SEQUENCE]);
        let cable = id(&found[&CABLE_SEQUENCE]);
        let tree = id(&found[&TREE_SEQUENCE]);
        let shrub = id(&found[&SHRUB_SEQUENCE]);
        let mut edge = found[&CABLE_SEQUENCE].clone();
        edge.identity.registration_offset = usize::MAX;
        let boundary = id(&edge);
        runtime.sync(found.values().cloned().chain([edge]), 0.);
        for b in &mut runtime.bodies {
            let x = if b.id == lamp {
                0.
            } else if b.id == cable {
                19.99
            } else if b.id == boundary {
                20.
            } else {
                100.
            };
            b.body.position = [x, 0., 0.];
            if b.id == lamp {
                b.body.velocity = [3., 0., 0.];
                b.body.angular_velocity = [0., 0., 2.];
            }
        }
        let head = id(&found[&HEAD_SEQUENCE]);
        let mut head_impact = impact(head, false);
        head_impact.impacts[0].relative_velocity = Vec3::X;
        head_impact.impacts[0].prop_linear_impulse = Vec3::X;
        runtime.record(head_impact);
        assert!(runtime.bodies.iter().any(|b| b.id == head && b.body.awake));
        runtime.record(impact(cable, true));
        assert!(runtime.fragments.is_empty());
        // Observe inheritance before the same fixed tick's expanding spheres
        // apply their own forces to the newly spawned bodies.
        runtime.dispatch_sequence(lamp, None, SequenceTrigger::Detached);
        assert!(
            runtime.hidden.contains(&lamp) && runtime.hidden.contains(&cable),
            "{:?}",
            runtime.destruction_diagnostics
        );
        assert!(!runtime.hidden.contains(&boundary));
        assert!(runtime.bodies.iter().all(|b| b.id != lamp && b.id != cable));
        let inherited = runtime
            .bodies
            .iter()
            .find(|b| {
                runtime
                    .fragments
                    .get(&b.id)
                    .is_some_and(|f| f.owner == lamp)
                    && b.body.angular_velocity == [0., 0., 2.]
            })
            .expect("rotating detached lamp body");
        assert_eq!(inherited.body.velocity, [3., 0., 0.]);
        assert!(inherited
            .contact_shapes
            .as_ref()
            .is_some_and(|s| !s.is_empty()));
        // Drop the detached original rotating compound onto registered terrain.
        // The remote vehicle is excluded so every reported impact comes from the part.
        use nfsmw_vehicle::{
            dynamic_props,
            static_collision::{CollisionTriangle, Primitive},
            CollisionWorld, Triangle,
        };
        let mut world = CollisionWorld::unloaded();
        world.set_residency_bounds(Vec3::splat(-1000.), Vec3::splat(1000.))?;
        world.set_static_geometry(vec![CollisionTriangle {
            owner: None,
            triangle: Triangle::new(
                Vec3::new(-100., 0., -100.),
                Vec3::new(100., 0., -100.),
                Vec3::new(0., 0., 100.),
            ),
            sector: 1,
            resource: 1,
            triangle_id: 0,
            material: 0,
        }])?;
        let mut falling = inherited.clone();
        falling.body.position = [0., falling.half.length() + 1., 0.];
        let mut remote = falling.body.clone();
        remote.position = [200., 0., 0.];
        let previous = remote.clone();
        let mut terrain_hit = false;
        for _ in 0..480 {
            let report = dynamic_props::step(
                std::slice::from_mut(&mut falling),
                &mut remote,
                &previous,
                &[Primitive::Box {
                    center: Vec3::ZERO,
                    rotation: Quat::IDENTITY,
                    half: Vec3::ONE,
                }],
                &world,
                1. / 120.,
                found[&LIGHT_SEQUENCE].gravity_y,
            );
            assert!(
                report.rejected_ids.is_empty()
                    && report.impacts.is_empty()
                    && report.residency_blocked_ids.is_empty()
            );
            terrain_hit |= report
                .world_contacts
                .iter()
                .any(|(id, c)| *id == falling.id && c.normal.y > 0. && c.normal_impulse > 0.);
        }
        assert!(terrain_hit && falling.body.position.iter().all(|v| v.is_finite()));
        assert_ne!(falling.body.quaternion, inherited.body.quaternion);
        for (owner, name) in [(tree, "sfx_tree_brk"), (shrub, "sfx_shrub_brk")] {
            runtime.record(impact(owner, true));
            assert!(
                runtime.hidden.contains(&owner),
                "{:?}",
                runtime.destruction_diagnostics
            );
            assert!(runtime
                .take_sequence_sounds()
                .iter()
                .any(|r| r.resource_name == name));
        }
        for (id, fragment) in &runtime.fragments {
            if fragment.fixed_pose.is_some() {
                assert!(!runtime.bodies.iter().any(|b| b.id == *id));
            }
        }
        assert!(runtime
            .fragments
            .values()
            .any(|f| f.fixed_pose.is_some() && f.owner == tree));
        assert!(
            runtime.destruction_diagnostics.is_empty(),
            "{:?}",
            runtime.destruction_diagnostics
        );
        runtime.reset();
        assert_eq!(runtime.bodies.len(), 6);
        assert!(
            runtime.fragments.is_empty()
                && runtime.expansions.is_empty()
                && runtime.hidden.is_empty()
        );
        Ok(())
    }
    #[test]
    #[ignore = "requires installed street object sequences, visuals and particles"]
    fn street_effects() -> Result<(), Box<dyn std::error::Error>> {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut loader = rockport_assets::sector::SectorLoader::new(&root)?;
        let mut runtime = PropRuntime::default();
        runtime.preload_barrels(
            &root,
            loader
                .prop_catalog()
                .barrel_resources()
                .filter(|r| {
                    rockport_assets::impact_fragments::street_actions(r.source.sequence_key)
                        .is_some()
                })
                .cloned(),
        )?;
        for (sector, solid, booth) in [(146, 0x157f7079, false), (143, 0xc434de72, true)] {
            let source = loader
                .load_prop_registrations(sector)?
                .into_iter()
                .find(|p| p.solid_keys[0] == solid)
                .unwrap();
            let id = source.identity.registration_offset as u64;
            let center = source
                .original_pose
                .transform_point3(source.placed_center());
            runtime.sync([source], 0.);
            runtime.record(impact(id, false));
            assert!(runtime.fragments.is_empty());
            let mut event = impact(id, booth);
            event.impacts[0].relative_velocity = Vec3::X * 15.;
            event.impacts[0].prop_linear_impulse = Vec3::X;
            runtime.record(event.clone());
            assert_eq!(runtime.fragments.len(), 6);
            assert!(runtime.hidden.contains(&id));
            let sounds = runtime.take_sequence_sounds();
            assert_eq!(sounds.len(), if booth { 2 } else { 1 });
            assert_eq!(sounds[0].resource_name, "sfx_tollbooth_brk");
            assert!(sounds[0]
                .resolved_pose
                .unwrap()
                .w_axis
                .truncate()
                .abs_diff_eq(center, 0.001));
            if booth {
                assert_eq!(sounds[1].resource_name, "sfx_coin_spray");
            } else {
                let (&panel, _) = runtime
                    .fragments
                    .iter()
                    .find(|(_, f)| f.attribute_key == 0xc8873d22)
                    .unwrap();
                event.impacts[0].id = panel;
                runtime.record(event);
            }
            let mut textures = BTreeSet::new();
            for _ in 0..30 {
                runtime.record(StepReport::default());
                textures.extend(
                    runtime
                        .particles
                        .as_ref()
                        .unwrap()
                        .sprites()
                        .iter()
                        .map(|s| s.texture_key),
                );
            }
            assert!(textures.contains(&0x8aa12c5f), "{textures:x?}");
            assert!(
                textures.contains(if booth { &0xfbbc7865 } else { &0x0384c271 }),
                "{textures:x?}"
            );
            assert!(runtime.take_effect_requests().is_empty());
            runtime.reset();
            assert!(runtime.fragments.is_empty());
            assert_eq!(runtime.bodies.len(), 1);
        }
        Ok(())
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
