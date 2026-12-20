//! Rockport forward renderer. Coordinates are right handed, Y up.
//! Lighting and orbit controls are viewer functionality, not reconstructed game behavior.
//! Vertex colors modulate diffuse texture RGBA; original material shaders remain approximate.
mod architecture;
mod environment;
mod environment_bank;
mod environment_geometry;
mod eaves;
mod botany;
mod forest;
mod remaining;
mod trunks;
mod surfaces;
mod surface_audit;
pub use surface_audit::{audit_surfaces, SurfaceDraw};
pub use forest::{audit_near_forest, ForestAudit};
mod skyline;
pub use environment_geometry::audit_environment_geometry;
mod environment_model;
mod environment_signs;
pub use environment::{environment_enabled, environment_treatment, EnvironmentAlpha, EnvironmentSource};
mod architecture_maps;
mod window_trim;
mod benchmark;
mod civilian;
mod emergency;
pub use civilian::CivilianLightStats;
mod foliage;
mod ground_cover;
pub use ground_cover::{shrub_inventory, ShrubCounts};
mod terrain;
pub use terrain::clearance::TerrainClearance;
mod vegetation;
mod vehicle_maps;
pub mod chase_projection;
pub mod graphics;
pub use graphics::ColorGrading;
pub mod weather;
pub mod hud;
pub mod menu;
pub mod profile;
mod studio;
pub use studio::Showroom;
use graphics::{Graphics, Surface, HDR};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap, VecDeque},
    error::Error,
    fs,
    hash::{Hash, Hasher},
    io::Write,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use wgpu::util::DeviceExt;
use winit::{
    dpi::PhysicalSize,
    event::{ElementState, Event, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowBuilder},
};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    /// Linear per-vertex RGBA multiplier. Use white to preserve unmodulated materials.
    pub color: [f32; 4],
}
#[derive(Clone, Debug)]
pub struct Texture {
    pub width: u32,
    pub height: u32,
    /// Shared immutable pixels: cloned scene draws do not duplicate texture memory.
    pub rgba: Arc<[u8]>,
}
#[derive(Clone, Debug)]
pub struct Mesh {
    /// Present only for imported world geometry. Never part of collision or source byte accounting.
    pub environment: Option<EnvironmentSource>,
    pub name: String,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub texture: Texture,
    pub tint: [f32; 4],
    pub transparent: bool,
}

/// Native race scenery uses the unlit transparent passes. The four tint
/// channels carry the descriptor's UV constants until GPU material upload.
/// All colour modulation for these two passes comes from the vertex stream.
pub fn track_barrier_mesh(label: &str, texture: Texture, additive: bool, uv: [f32; 4]) -> Mesh {
    let pass = if additive { BARRIER_ADD } else { BARRIER_ALPHA };
    Mesh {
        name: format!("{pass}{label}"),
        texture,
        tint: uv,
        transparent: true,
        environment: None,
        vertices: Vec::new(),
        indices: Vec::new(),
    }
}
const BARRIER_ADD: &str = "Race additive | ";
const BARRIER_ALPHA: &str = "Race alpha | ";

#[derive(Clone, Debug)]
pub struct Scene {
    pub meshes: Vec<Mesh>,
}
#[derive(Clone, Debug)]
pub struct CameraPose {
    pub target: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}
/// Absolute viewer-space distances. Omission preserves the M1 bounds-scaled defaults.
#[derive(Clone, Copy, Debug)]
pub struct CameraLimits {
    pub near: f32,
    pub far: f32,
    pub min_distance: f32,
    pub max_distance: f32,
}
#[derive(Clone, Debug)]
pub struct Options {
    /// Optional PC installation supplying regional weather and rain exclusions.
    pub weather_root: Option<PathBuf>,
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub capture_dir: Option<PathBuf>,
    pub self_test: bool,
    pub initial_camera: Option<CameraPose>,
    pub camera_limits: Option<CameraLimits>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            weather_root: std::env::var_os("NFS_MW_ROOT").map(PathBuf::from),
            title: "BMW M3 GTR — independent Rust viewer".into(),
            width: 1280,
            height: 800,
            capture_dir: None,
            self_test: false,
            initial_camera: None,
            camera_limits: None,
        }
    }
}

#[derive(Clone, Debug)]
struct Camera {
    target: Vec3,
    yaw: f32,
    pitch: f32,
    distance: f32,
    limits: CameraLimits,
    vertical_fov_degrees: f32,
    up: Vec3,
    native_fov_turns: Option<u16>,
    recording_fov: bool,
    motion: Option<ChaseMotion>,
}
impl Camera {
    fn new(center: Vec3, radius: f32) -> Self {
        Self {
            target: center,
            yaw: 0.85,
            pitch: 0.27,
            distance: radius * 2.75,
            vertical_fov_degrees: 45.,
            up: Vec3::Y,
            native_fov_turns: None,
            recording_fov: false,
            motion: None,
            limits: CameraLimits {
                near: radius * 0.005,
                far: radius * 100.0,
                min_distance: radius * 0.15,
                max_distance: radius * 25.0,
            },
        }
    }
    fn configured(center: Vec3, radius: f32, options: &Options) -> Result<Self> {
        let mut camera = Self::new(center, radius);
        if let Some(limits) = options.camera_limits {
            if ![
                limits.near,
                limits.far,
                limits.min_distance,
                limits.max_distance,
            ]
            .iter()
            .all(|v| v.is_finite())
                || limits.near <= 0.0
                || limits.far <= limits.near
                || limits.min_distance <= 0.0
                || limits.max_distance < limits.min_distance
            {
                return Err("camera limits must be finite, positive and ordered".into());
            }
            camera.limits = limits;
            camera.distance = camera
                .distance
                .clamp(limits.min_distance, limits.max_distance);
        }
        if let Some(pose) = &options.initial_camera {
            if !pose.target.iter().all(|v| v.is_finite())
                || !pose.yaw.is_finite()
                || !pose.pitch.is_finite()
                || !pose.distance.is_finite()
                || pose.pitch.abs() > 1.48
                || pose.distance < camera.limits.min_distance
                || pose.distance > camera.limits.max_distance
            {
                return Err(
                    "camera pose must be finite, have |pitch| <= 1.48, and distance within limits"
                        .into(),
                );
            }
            camera.target = pose.target.into();
            camera.yaw = pose.yaw;
            camera.pitch = pose.pitch;
            camera.distance = pose.distance;
        }
        if !camera.matrix(1.0).is_finite() {
            return Err("camera pose or projection produces a non-finite matrix".into());
        }
        Ok(camera)
    }
    fn eye(&self) -> Vec3 {
        self.target
            + Vec3::new(
                self.yaw.sin() * self.pitch.cos(),
                self.pitch.sin(),
                self.yaw.cos() * self.pitch.cos(),
            ) * self.distance
    }
    fn matrix(&self, aspect: f32) -> Mat4 {
        self.projection(aspect) * Mat4::look_at_rh(self.eye(), self.target, self.up)
    }
    fn relative_matrix(&self, aspect: f32) -> Mat4 {
        self.projection(aspect) * Mat4::look_at_rh(Vec3::ZERO, self.target - self.eye(), self.up)
    }
    fn projection(&self, aspect: f32) -> Mat4 {
        if let Some(angle) = self.native_fov_turns {
            let projection = if self.recording_fov {
                chase_projection::recording_matrix(angle, aspect, self.limits.near, self.limits.far)
            } else {
                chase_projection::matrix(angle, aspect, self.limits.near, self.limits.far)
            };
            return projection;
        }
        Mat4::perspective_rh(
            self.vertical_fov_degrees.to_radians(),
            aspect,
            self.limits.near,
            self.limits.far,
        )
    }
    fn orbit(&mut self, dx: f32, dy: f32) {
        self.yaw -= dx * 0.007;
        self.pitch = (self.pitch + dy * 0.007).clamp(-1.48, 1.48);
    }
    fn zoom(&mut self, amount: f32) {
        self.distance = (self.distance * (-amount * 0.12).exp())
            .clamp(self.limits.min_distance, self.limits.max_distance);
    }
    fn pan(&mut self, dx: f32, dy: f32) {
        let right = (self.target - self.eye())
            .normalize()
            .cross(Vec3::Y)
            .normalize();
        let up = right.cross((self.target - self.eye()).normalize());
        self.target += (-right * dx + up * dy) * self.distance * 0.0015;
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CameraUniform {
    matrix: [[f32; 4]; 4],
    eye: [f32; 4],
    wind: [f32; 4],
    weather: [f32; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ModelUniform {
    signals: [f32; 4],
    matrix: [[f32; 4]; 4],
    normal: [[f32; 4]; 4],
}

#[derive(Clone, Copy)]
struct Bounds {
    center: Vec3,
    extent: Vec3,
}
fn indexed_bounds(mesh: &Mesh) -> Bounds {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = Vec3::splat(f32::NEG_INFINITY);
    for &index in &mesh.indices {
        let p = Vec3::from_array(mesh.vertices[index as usize].position);
        lo = lo.min(p);
        hi = hi.max(p);
    }
    Bounds {
        center: (lo + hi) * 0.5,
        extent: (hi - lo) * 0.5,
    }
}
struct Frustum {
    planes: [Vec4; 6],
}
impl Frustum {
    fn new(matrix: Mat4) -> Self {
        let rows = matrix.transpose();
        // WGPU/D3D clip volume: -w<=x,y<=w and 0<=z<=w.
        let planes = [
            rows.w_axis + rows.x_axis,
            rows.w_axis - rows.x_axis,
            rows.w_axis + rows.y_axis,
            rows.w_axis - rows.y_axis,
            rows.z_axis,
            rows.w_axis - rows.z_axis,
        ]
        .map(|p| p / p.truncate().length());
        Self { planes }
    }
    fn intersects(&self, bounds: Bounds) -> bool {
        self.planes.iter().all(|p| {
            p.truncate().dot(bounds.center) + p.w + p.truncate().abs().dot(bounds.extent) >= -0.01
        })
    }
}
#[derive(Clone, Copy, Default)]
struct DrawStats {
    resident: usize,
    visible: usize,
    triangles: u64,
    rock_instances: usize,
    rock_draws: usize,
    rock_triangles: u64,
    crowns: usize,
    close_crowns: usize,
    crown_triangles: u64,
}
#[derive(Default)]
struct DrawBatch {
    commands: Vec<DrawCommand>,
    bundle: Option<wgpu::RenderBundle>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
struct DrawCommand {
    vertices: wgpu::Id<wgpu::Buffer>,
    indices: wgpu::Id<wgpu::Buffer>,
    model: wgpu::Id<wgpu::Buffer>,
    material: wgpu::Id<wgpu::BindGroup>,
    lod: stream_lod::Draw,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Unlit {
    Alpha,
    Additive,
    Arrow,
}
struct GpuMesh {
    model_lods: Option<[u32; 3]>,
    close_detail: bool,
    wheel: bool,
    coarse: u32,
    optics: Option<Box<civilian::Optics>>,
    emergency: emergency::Geometry,
    rain_faces: Box<[weather::Face]>,
    spot_axis: Vec3,
    brake: f32,
    surface: Surface,
    world_scene: Option<u32>,
    prop_instance: Option<(u32, usize)>,
    prop_visible: bool,
    traffic_slot: bool,
    model_buffer: wgpu::Buffer,
    model_group: wgpu::BindGroup,
    model_matrix: Mat4,
    vertices: Arc<wgpu::Buffer>,
    indices: Arc<wgpu::Buffer>,
    count: u32,
    material: Arc<wgpu::BindGroup>,
    transparent: bool,
    unlit: Option<Unlit>,
    center: Vec3,
    bounds: Bounds,
}
impl GpuMesh {
    fn detail_visible(&self, eye: Vec3, range: f32) -> bool {
        !self.close_detail || ((eye - self.bounds.center).abs() - self.bounds.extent)
            .max(Vec3::ZERO).length_squared() < range * range
    }

    fn caster_range(&self, eye: Vec3) -> std::ops::Range<u32> {
        if let Some([near, mid, far]) = self.model_lods {
            return near + mid..near + mid + far;
        }
        if self.coarse != 0 && self.surface == Surface::Foliage {
            return self.count..self.count + self.coarse;
        }
        self.index_range(eye)
    }
    // Both index lists reference the same displaced vertices. Distance to
    // the box keeps the near representation on long roadside cuts.
    fn index_range(&self, eye: Vec3) -> std::ops::Range<u32> {
        if let Some(lods) = self.model_lods {
            let center = self.model_matrix.transform_point3(self.bounds.center);
            return environment::lod_range(lods, self.bounds.extent.length(), center.distance(eye));
        }
        // Keep the folds of a whole grove stable in the main view. The
        // cheaper four-corner cards suffice for shadows and reflections.
        if self.coarse != 0 && self.surface != Surface::Foliage {
            let gap = ((eye - self.bounds.center).abs() - self.bounds.extent).max(Vec3::ZERO);
            if gap.length_squared() > 112. * 112. {
                return self.count..self.count + self.coarse;
            }
        }
        0..self.count
    }
    fn set_coarse(&mut self, count: u32) {
        self.coarse = count;
        self.count -= count;
    }
}
/// Validated and batched immutable world data. Construction performs all CPU
/// geometry batching and texture hashing; callers may run it on an asset worker.
/// Private fields prevent unvalidated data from bypassing the upload checks.
#[derive(Debug)]
pub struct PreparedScene {
    terrain: terrain::Terrain,
    cover: ground_cover::Habitat,
    maps: vegetation::Maps,
    scene: Scene,
    bytes: u64,
    fingerprints: TextureFingerprints,
}
/// Polygon counts for the terrain part of a prepared renderer payload.
/// Both index lists share a vertex buffer. Instances use a global library.
#[derive(Default, Debug)]
pub struct TerrainStats {
    pub draws: usize,
    pub input_triangles: usize,
    pub near_triangles: usize,
    pub far_triangles: usize,
    pub displaced_vertices: usize,
    pub protected_vertices: usize,
    pub instances: usize,
    pub extra_bytes: usize,
    pub max_offset: f32,
}
/// Run the production terrain worker in isolation for the map-wide audit.
pub fn terrain_stats(scene: Scene, clearance: &TerrainClearance) -> Result<TerrainStats> {
    validate(&scene)?;
    let mut batches = batch_streamed_scene(scene);
    let prepared = terrain::build(&mut batches, clearance);
    validate(&batches)?;
    for site in &prepared.sites {
        let radius = site.axes.iter().map(|a| a.length_squared()).sum::<f32>().sqrt();
        if clearance.distance(site.center) < radius + 2.0 {
            return Err(format!("outcrop intrudes on driving clearance at {:?}", site.center).into());
        }
    }
    Ok(prepared.stats)
}
impl PreparedScene {
    pub fn payload_bytes(&self) -> u64 {
        self.bytes
    }
    pub fn mesh_count(&self) -> usize {
        self.scene.meshes.len()
    }

    /// Drop only decorative geometry and the largest panel mip if admitting
    /// this sector would otherwise block publication of a driving surface.
    /// Keep terrain ranges aligned with the surviving mesh indices.
    fn reduce_optional_detail(&mut self) {
        let mut index = 0;
        self.terrain.coarse.retain(|_| {
            let keep = !self.scene.meshes[index].name.ends_with(":DETAIL");
            index += 1;
            keep
        });
        self.scene.meshes.retain(|m| !m.name.ends_with(":DETAIL"));
        for mesh in &mut self.scene.meshes {
            if environment_signs::reconstructed(mesh) {
                let key = vegetation::key(mesh, Surface::classify(&mesh.name), &mut self.fingerprints);
                let levels = self.maps.take(key, &mesh.texture);
                if let Some(smaller) = levels.get(1) {
                    mesh.texture = smaller.clone();
                }
            }
        }
        (self.bytes, self.maps, self.fingerprints) = prepare_materials(&self.scene);
    }
}

fn enhance_environment(scene: &mut Scene) {
    build_environment(scene, |_| {});
}

fn build_environment(scene: &mut Scene, inspect: impl FnOnce(&Scene)) {
    if environment_enabled() {
        environment::mark_paving_edges(scene);
        environment_model::replace(scene);
        let eaves = eaves::Pending::collect(scene);
        let skins = surfaces::Original::collect(scene);
        environment_geometry::enhance(scene);
        eaves.rebuild(scene);
        remaining::rebuild(scene);
        skyline::rebuild(scene);
        environment_signs::enhance(scene);
        inspect(scene);
        skins.rebuild(scene);
    }
}

// Original trunk contours locate the branch sockets even on merged draws.
// Replace the supporting wood only once those positions have been recorded.
fn prepare_trees(scene: &mut Scene) -> Vec<forest::Site> {
    let trees = forest::collect(scene);
    if environment_enabled() {
        trunks::rebuild(scene);
    }
    trees
}
pub fn prepare_stream_scene(scene: Scene) -> Result<PreparedScene> {
    prepare_stream_scene_with_clearance(scene, &TerrainClearance::default())
}
/// The driving world supplies the installed support index, including road
/// decks and tunnel interiors owned by other scenery packages.
pub fn prepare_stream_scene_with_clearance(
    scene: Scene, clearance: &TerrainClearance,
) -> Result<PreparedScene> {
    {
        let _span = profile::span("render.validate_stream_scene");
        validate(&scene)?;
    }
    // Inspect original draw names before material batching merges different terrain.
    let mut cover = ground_cover::Habitat::authored(&scene);
    let mut scene = scene;
    enhance_environment(&mut scene);
    cover.trees = prepare_trees(&mut scene);
    let mut scene = {
        let _span = profile::span("render.batch_stream_scene");
        batch_streamed_scene(scene)
    };
    let mut terrain = terrain::build(&mut scene, clearance);
    vegetation::stand_lods(&mut scene, &mut terrain.coarse);
    cover.ground(&scene, &terrain.coarse);
    let (bytes, maps, fingerprints) = prepare_materials(&scene);
    Ok(PreparedScene { terrain, cover, maps, scene, bytes, fingerprints })
}

fn prepare_materials(scene: &Scene) -> (u64, vegetation::Maps, TextureFingerprints) {
    let mut bytes = {
        let _span = profile::span("render.scene_payload_bytes");
        payload_bytes(scene, true)
    };
    let mut maps = vegetation::Maps::default();
    let fingerprints = {
        let _span = profile::span("render.prepare_texture_fingerprints");
        let mut cache = TextureFingerprints::new();
        for mesh in &scene.meshes {
            let surface = Surface::classify(&mesh.name);
            let key = vegetation::key(mesh, surface, &mut cache);
            bytes += maps.prepare(key, &mesh.texture);
        }
        cache
    };
    (bytes, maps, fingerprints)
}

/// Independent sector uploads. Replacing an ID releases its previous resources.
/// The initial scene remains resident and its mesh-transform indices never change.
pub enum SceneUpdate {
    /// Local driving motion in metres and metres/second, for texture prefetch.
    LookAhead {
        position: [f32; 3],
        velocity: [f32; 3],
    },
    /// Complete bounded environmental particle frame; empty batches clear draws.
    Particles {
        batches: Vec<ParticleBatch>,
    },
    Load {
        id: u32,
        scene: Scene,
    },
    PreparedLoad {
        id: u32,
        prepared: PreparedScene,
    },
    Unload {
        id: u32,
    },
    /// Original scenery identifiers selected by native visibility metadata.
    /// These are scene IDs, not the containing disk resource section IDs.
    Visibility {
        scene_ids: Vec<u32>,
    },
    /// Session-owned deltas for original prop draws, addressed before batching.
    InstanceTransforms {
        id: u32,
        transforms: Vec<InstanceTransform>,
    },
}
#[derive(Clone, Debug)]
pub struct ParticleBatch {
    pub texture_key: u32,
    pub mesh: Mesh,
    /// Original material SRCALPHA/ONE versus SRCALPHA/INVSRCALPHA.
    pub additive: bool,
}

const MAX_PARTICLE_TEXTURES: usize = 12;

fn reserve_particle_textures<T>(
    cache: &mut BTreeMap<u32, T>,
    active: &std::collections::HashSet<u32>,
) {
    // Reserve space for the whole frame before uploading any new texture.
    // Inactive meshes can stay warm only in the slots left over.
    let mut spare = MAX_PARTICLE_TEXTURES - active.len();
    if cache.len() <= spare {
        return;
    }
    cache.retain(|key, _| {
        if active.contains(key) {
            true
        } else if spare > 0 {
            spare -= 1;
            true
        } else {
            false
        }
    });
}

#[derive(Clone, Debug)]
pub struct InstanceTransform {
    pub scene: u32,
    pub instance: usize,
    pub matrix: [[f32; 4]; 4],
    pub visible: bool,
}

#[cfg(test)]
mod prop_render_tests {
    use super::*;
    #[test]
    fn dynamic_draws_are_not_merged_or_duplicated() {
        let texture = Texture {
            width: 1,
            height: 1,
            rgba: vec![255; 4].into(),
        };
        let make = |name: &str| Mesh {
            environment: None,
            name: name.into(),
            vertices: vec![
                Vertex {
                    position: [0.; 3],
                    normal: [0., 1., 0.],
                    uv: [0.; 2],
                    color: [1.; 4]
                };
                3
            ],
            indices: vec![0, 1, 2],
            texture: texture.clone(),
            tint: [1.; 4],
            transparent: false,
        };
        let original = Scene {
            meshes: vec![
                make("171:0:road:0"),
                make("171:1:road:0"),
                make("171:2:cone:0:m63"),
                make("171:3:cone:0:m63"),
            ],
        };
        let batched = batch_streamed_scene(original);
        assert_eq!(batched.meshes.len(), 3);
        assert_eq!(
            batched
                .meshes
                .iter()
                .map(|m| m.indices.len())
                .sum::<usize>(),
            12
        );
        assert_eq!(
            batched
                .meshes
                .iter()
                .filter(|m| prop_instance(&m.name).is_some())
                .count(),
            2
        );
        assert_eq!(world_scene_id("171:2:cone:0:m63"), Some(171));
    }
    #[test]
    fn particle_cache_reuses_active_meshes_across_texture_turnover() {
        let capacity = MAX_PARTICLE_TEXTURES as u32;
        let mut cache = BTreeMap::new();
        for start in 0..100 {
            let active = (start..start + capacity).collect();
            reserve_particle_textures(&mut cache, &active);
            for &key in &active {
                let uploaded = cache.entry(key).or_insert(start);
                assert_eq!(*uploaded, (key + 1).saturating_sub(capacity));
            }
            assert_eq!(cache.len(), MAX_PARTICLE_TEXTURES);
            reserve_particle_textures(&mut cache, &Default::default());
            assert_eq!(cache.len(), MAX_PARTICLE_TEXTURES);
        }
    }

    #[test]
    fn particle_cache_evicts_only_as_many_inactive_meshes_as_needed() {
        let capacity = MAX_PARTICLE_TEXTURES as u32;
        let mut cache = (0..capacity).map(|key| (key, ())).collect();
        reserve_particle_textures(&mut cache, &[0, capacity - 1, capacity].into());
        assert_eq!(cache.len(), MAX_PARTICLE_TEXTURES - 1);
        assert!(cache.contains_key(&0));
        assert!(cache.contains_key(&(capacity - 1)));
    }

    #[test]
    fn latest_particle_frame_clears_previous_draws_independently_of_sectors() {
        let updates = latest_scene_updates(vec![
            SceneUpdate::Particles {
                batches: Vec::new(),
            },
            SceneUpdate::Unload { id: 171 },
            SceneUpdate::Particles {
                batches: Vec::new(),
            },
        ]);
        assert_eq!(updates.len(), 2);
        assert!(matches!(updates[0], SceneUpdate::Unload { id: 171 }));
        assert!(matches!(updates[1], SceneUpdate::Particles { .. }));
    }
    #[test]
    fn eviction_discards_old_pose_updates_but_keeps_latest_snapshot() {
        let transform = || SceneUpdate::InstanceTransforms {
            id: 171,
            transforms: Vec::new(),
        };
        let result = latest_scene_updates(vec![transform(), SceneUpdate::Unload { id: 171 }]);
        assert_eq!(result.len(), 1);
        assert!(matches!(result[0], SceneUpdate::Unload { id: 171 }));
        assert_eq!(
            latest_scene_updates(vec![transform(), transform()]).len(),
            1
        );
    }
}
/// A worker load can become stale before its queued update reaches the GPU.
/// Preserve each ID's last mutation so an earlier upload cannot resurrect a
/// sector evicted later in the same batch. Unload followed by reload is valid.
fn latest_scene_updates(updates: Vec<SceneUpdate>) -> Vec<SceneUpdate> {
    let mut seen = std::collections::HashSet::new();
    let mut motion_seen = false;
    let mut visibility_seen = false;
    let mut particles_seen = false;
    let mut transforms_seen = std::collections::HashSet::new();
    let mut latest = Vec::new();
    for update in updates.into_iter().rev() {
        let retain = match &update {
            SceneUpdate::LookAhead { .. } => !std::mem::replace(&mut motion_seen, true),
            SceneUpdate::Particles { .. } => {
                let retain = !particles_seen;
                particles_seen = true;
                retain
            }
            SceneUpdate::Load { id, .. }
            | SceneUpdate::PreparedLoad { id, .. }
            | SceneUpdate::Unload { id } => seen.insert(*id),
            SceneUpdate::Visibility { .. } => {
                let retain = !visibility_seen;
                visibility_seen = true;
                retain
            }
            SceneUpdate::InstanceTransforms { id, .. } => {
                !seen.contains(id) && transforms_seen.insert(*id)
            }
        };
        if retain {
            latest.push(update);
        }
    }
    latest.reverse();
    latest
}
mod mip_upload;
mod stream_lod;
use mip_upload::Refinements;
struct GpuSector {
    refinements: Refinements,
    shadow_batches: [RefCell<Vec<graphics::ShadowBatch>>; 2],
    rocks: Vec<terrain::Site>,
    cover: ground_cover::Habitat,
    shared: UploadedTextures,
    custom: bool,
    meshes: Vec<GpuMesh>,
    bytes: u64,
}
// A sector is published atomically after every original draw has reached the GPU.
struct PendingGpuSector {
    refinements: Refinements,
    terrain: terrain::Terrain,
    cover: ground_cover::Habitat,
    maps: vegetation::Maps,
    remaining: VecDeque<Mesh>,
    meshes: Vec<GpuMesh>,
    bytes: u64,
    cpu_bytes: u64,
    textures: UploadedTextures,
    fingerprints: TextureFingerprints,
}
struct UploadQueue<T> {
    sectors: BTreeMap<u32, T>,
    order: VecDeque<u32>,
}
impl<T> Default for UploadQueue<T> {
    fn default() -> Self {
        Self {
            sectors: BTreeMap::new(),
            order: VecDeque::new(),
        }
    }
}
impl<T> UploadQueue<T> {
    fn remove(&mut self, id: u32) -> Option<T> {
        self.order.retain(|queued| *queued != id);
        self.sectors.remove(&id)
    }
    fn insert(&mut self, id: u32, value: T) {
        self.remove(id);
        self.order.push_back(id);
        self.sectors.insert(id, value);
    }
    fn front(&self) -> Option<u32> {
        self.order.front().copied()
    }
}
const STREAM_UPLOAD_BUDGET: std::time::Duration = std::time::Duration::from_millis(2);
// Keep the 2 ms deadline authoritative for typical meshes. A low fixed
// ceiling left most of the budget unused on small material batches.
const STREAM_UPLOAD_MESH_LIMIT: usize = 48;
fn upload_budget_allows(uploaded: usize, elapsed: std::time::Duration) -> bool {
    uploaded < STREAM_UPLOAD_MESH_LIMIT && (uploaded == 0 || elapsed < STREAM_UPLOAD_BUDGET)
}
const MAX_STREAMED_SECTORS: usize = 64;
const MAX_STREAMED_BYTES: u64 = 512 * 1024 * 1024;

type TextureKey = (u32, u32, u64, vegetation::Filter);
type UploadedTextures = HashMap<TextureKey, Vec<(Texture, Arc<wgpu::TextureView>, u64)>>;
type TextureFingerprints = HashMap<(usize, u32, u32, usize), TextureKey>;
fn texture_key(t: &Texture, fingerprints: &mut TextureFingerprints) -> TextureKey {
    // Cache only for one immutable scene upload/accounting pass. Arc allocations
    // stay alive throughout that pass, so pointer reuse cannot alias another image.
    let identity = (t.rgba.as_ptr() as usize, t.width, t.height, t.rgba.len());
    *fingerprints.entry(identity).or_insert_with(|| {
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        t.rgba.hash(&mut hash);
        (t.width, t.height, hash.finish(), vegetation::Filter::Source)
    })
}
/// Geometry, uniforms and unique uncompressed RGBA payloads; excludes driver/GPU overhead.
pub fn scene_payload_bytes(scene: &Scene) -> u64 {
    // World residency and gameplay use decoded source size, independent of
    // material choices. Renderer-only variants are budgeted after batching.
    payload_bytes(scene, false)
}
fn payload_bytes(scene: &Scene, filtered: bool) -> u64 {
    let mut textures: HashMap<TextureKey, Vec<Texture>> = HashMap::new();
    let mut opaque = HashMap::new();
    let mut bytes = 0;
    let mut fingerprints = TextureFingerprints::new();
    for m in &scene.meshes {
        bytes += (m.vertices.len() * std::mem::size_of::<Vertex>()
            + m.indices.len() * 4
            + std::mem::size_of::<ModelUniform>()
            + 16) as u64;
        // The world planner originally counted format-5 images with opaque
        // alpha. Two uses of an atlas (cutout and reflective) can otherwise
        // merge or split when only its visual mask changes. Recreate that
        // fingerprint once per masked source, only for world accounting.
        let texture = if !filtered && m.name.contains('@') && matches!(Surface::classify(&m.name), Surface::Glazed(_)) {
            let t = &m.texture;
            &*opaque.entry((t.rgba.as_ptr(), t.width, t.height)).or_insert_with(|| {
                let mut value = t.clone();
                for pixel in Arc::make_mut(&mut value.rgba).chunks_exact_mut(4) {
                    pixel[3] = 255;
                }
                value
            })
        } else {
            &m.texture
        };
        let key = if filtered {
            vegetation::key(m, Surface::classify(&m.name), &mut fingerprints)
        } else {
            texture_key(texture, &mut fingerprints)
        };
        let bucket = textures.entry(key).or_default();
        if !bucket
            .iter()
            .any(|t| Arc::ptr_eq(&t.rgba, &texture.rgba) || t.rgba == texture.rgba)
        {
            bytes += texture.rgba.len() as u64;
            bucket.push(texture.clone());
        }
    }
    bytes
}
#[derive(Hash, PartialEq, Eq)]
struct BatchKey {
    surface_layer: u8,
    folded_crown: bool,
    treatment: &'static str,
    terrain: Option<terrain::Kind>,
    surface: Surface,
    world_scene: Option<u32>,
    texture: TextureKey,
    tint: [u32; 4],
    tile_x: i32,
    tile_z: i32,
}
fn world_scene_id(name: &str) -> Option<u32> {
    let (prefix, _) = name.split_once(':')?;
    prefix.parse().ok()
}
fn prop_instance(name: &str) -> Option<(u32, usize)> {
    if !name.ends_with(":m63") && !name.ends_with(":breaker") {
        return None;
    }
    let mut fields = name.split(':');
    Some((fields.next()?.parse().ok()?, fields.next()?.parse().ok()?))
}
fn world_scene_visible(
    owner: Option<u32>,
    active: Option<&std::collections::HashSet<u32>>,
) -> bool {
    match active {
        None => true,
        Some(ids) => owner.is_some_and(|id| ids.contains(&id)),
    }
}
/// Static world draws may share one buffer/bind group per material and 128 m tile.
/// Transparent draws retain independent depth sorting; initial vehicle meshes never enter here.
fn batch_streamed_scene(scene: Scene) -> Scene {
    let mut batches: Vec<Mesh> = Vec::new();
    let mut by_material: HashMap<BatchKey, Vec<usize>> = HashMap::new();
    let mut fingerprints = TextureFingerprints::new();
    for mut mesh in scene.meshes {
        // Preserve the original submission exactly once. Its vertices remain in
        // the original world pose; the session later supplies a pose delta.
        let surface = Surface::classify(&mesh.name);
        if mesh.environment.as_ref().is_some_and(|s| s.model_lods.is_some()) {
            batches.push(mesh);
            continue;
        }
        if matches!(surface, Surface::Shrub | Surface::Reeds) && prop_instance(&mesh.name).is_none() {
            continue;
        }
        if !mesh.name.ends_with(":DETAIL") { vegetation::add_sprays(&mut mesh, surface); }
        if matches!(surface, Surface::Glazed(_)) {
            window_trim::add(&mut mesh);
        }
        if prop_instance(&mesh.name).is_some() || matches!(surface, Surface::Lamp | Surface::ParkLantern | Surface::TunnelSpot) {
            batches.push(mesh);
            continue;
        }
        let center = indexed_bounds(&mesh).center;
        let key = BatchKey {
            surface_layer: if environment_enabled() {environment::surface_layer(&mesh)} else {0},
            folded_crown: mesh.name.contains(":treecards:STAND"),
            treatment: if environment_enabled() { environment_treatment(&mesh) } else { "source" },
            terrain: terrain::kind(&mesh),
            surface,
            world_scene: world_scene_id(&mesh.name),
            texture: texture_key(&mesh.texture, &mut fingerprints),
            tint: mesh.tint.map(f32::to_bits),
            tile_x: (center.x / 128.).floor() as i32,
            tile_z: (center.z / 128.).floor() as i32,
        };
        let candidates = by_material.entry(key).or_default();
        let existing = if mesh.transparent {
            None
        } else {
            candidates.iter().copied().find(|&i| {
                !batches[i].transparent
                    && (Arc::ptr_eq(&batches[i].texture.rgba, &mesh.texture.rgba)
                        || batches[i].texture.rgba == mesh.texture.rgba)
            })
        };
        let index = existing.unwrap_or_else(|| {
            let index = batches.len();
            batches.push(Mesh {
                environment: mesh.environment.clone(),
                name: mesh.name.clone(),
                vertices: Vec::new(),
                indices: Vec::new(),
                texture: mesh.texture.clone(),
                tint: mesh.tint,
                transparent: mesh.transparent,
            });
            candidates.push(index);
            index
        });
        let batch = &mut batches[index];
        // Meshes may refer to a large shared model vertex pool. Upload only the
        // vertices used by this draw; preserve every normal/UV/color component.
        let mut remap = HashMap::new();
        batch.indices.reserve(mesh.indices.len());
        for &source in &mesh.indices {
            let dest = *remap.entry(source).or_insert_with(|| {
                let dest = batch.vertices.len() as u32;
                batch.vertices.push(mesh.vertices[source as usize]);
                dest
            });
            batch.indices.push(dest);
        }
    }
    Scene { meshes: batches }
}
fn validate_stream_budget(count: usize, bytes: u64) -> Result<()> {
    if count > MAX_STREAMED_SECTORS || bytes > MAX_STREAMED_BYTES {
        return Err(format!("sector GPU budget exceeded: {count} sectors, {bytes} bytes (limits {MAX_STREAMED_SECTORS}, {MAX_STREAMED_BYTES})").into());
    }
    Ok(())
}
type UploadedScene = (Vec<GpuMesh>, Vec<terrain::Site>, ground_cover::Habitat);

const WORLD_SHADER: &str = concat!(
    include_str!("lighting.wgsl"), include_str!("civilian.wgsl"), include_str!("architecture.wgsl"),
    include_str!("terrain/rock.wgsl"), include_str!("finish.wgsl"), include_str!("light_range.wgsl"),
    include_str!("shader.wgsl"), include_str!("terrain/instance.wgsl"), include_str!("environment.wgsl"),
    include_str!("facades.wgsl"), include_str!("forest.wgsl"), include_str!("surface_detail.wgsl"),
    include_str!("weather/wet.wgsl")
);

struct WorldPipelines {
    graphics: Graphics,
    outcrops: terrain::instances::Outcrops,
    forest: Option<forest::Renderer>,
    opaque: wgpu::RenderPipeline,
    transparent: wgpu::RenderPipeline,
    particle_alpha: wgpu::RenderPipeline,
    particle_additive: wgpu::RenderPipeline,
    arrow: wgpu::RenderPipeline,
}
pub struct Renderer {
    frame_timer: Option<profile::GpuTimer>,
    studio: Option<Box<studio::Studio>>,
    studio_msaa: bool,
    targets: graphics::Targets,
    world: std::cell::OnceCell<WorldPipelines>,
    building: Cell<Option<std::thread::JoinHandle<WorldPipelines>>>,
    scene_upload: Option<std::thread::JoinHandle<std::result::Result<UploadedScene, String>>>,
    studio_car: studio::Car,
    hud_visible: bool,
    rocks: Vec<terrain::Site>,
    cover: ground_cover::Habitat,
    hud: Option<hud::HudRenderer>,
    surface: wgpu::Surface<'static>,
    device: Arc<wgpu::Device>,
    queue: Arc<wgpu::Queue>,
    config: wgpu::SurfaceConfiguration,
    particle_meshes: BTreeMap<u32, GpuMesh>,
    camera_buffer: wgpu::Buffer,
    camera_group: wgpu::BindGroup,
    depth: wgpu::TextureView,
    depth_size: [u32; 2],
    meshes: Vec<GpuMesh>,
    sectors: BTreeMap<u32, GpuSector>,
    look_ahead: Option<mip_upload::LookAhead>,
    stream_epoch: std::time::Instant,
    deferred_mips: u8,
    active_world_scenes: Option<std::collections::HashSet<u32>>,
    pending_uploads: UploadQueue<PendingGpuSector>,
    model_layout: Arc<wgpu::BindGroupLayout>,
    material_layout: Arc<wgpu::BindGroupLayout>,
    camera: Camera,
    initial: Camera,
    adapter: String,
    draw_stats: Cell<DrawStats>,
    rendered_props: RefCell<Vec<(u32, usize)>>,
    draw_batches: RefCell<Vec<DrawBatch>>,
    frame_ms: Cell<f64>,
}

fn validate(scene: &Scene) -> Result<(Vec3, f32)> {
    validate_meshes(&scene.meshes)
}

fn validate_meshes(meshes: &[Mesh]) -> Result<(Vec3, f32)> {
    if meshes.is_empty() {
        return Err("scene has no meshes".into());
    }
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for m in meshes {
        if m.vertices.is_empty() || m.indices.is_empty() || m.indices.len() % 3 != 0 {
            return Err(format!("{} has no valid triangle list", m.name).into());
        }
        if m.vertices.len() > u32::MAX as usize
            || m.indices.len() > u32::MAX as usize
            || m.indices.iter().any(|&i| i as usize >= m.vertices.len())
        {
            return Err(format!("{} index out of bounds", m.name).into());
        }
        if m.texture.width == 0
            || m.texture.height == 0
            || (m.texture.width as usize)
                .checked_mul(m.texture.height as usize)
                .and_then(|n| n.checked_mul(4))
                != Some(m.texture.rgba.len())
        {
            return Err(format!("{} invalid RGBA texture", m.name).into());
        }
        if !m.tint.iter().all(|n| n.is_finite()) {
            return Err("nonfinite tint".into());
        }
        for v in &m.vertices {
            if !v
                .position
                .iter()
                .chain(v.normal.iter())
                .chain(v.uv.iter())
                .chain(v.color.iter())
                .all(|n| n.is_finite())
            {
                return Err(format!("{} nonfinite vertex", m.name).into());
            }
            min = min.min(Vec3::from(v.position));
            max = max.max(Vec3::from(v.position));
        }
    }
    Ok(((min + max) * 0.5, (max - min).length().max(0.01) * 0.5))
}

pub fn validate_scene_options(scene: &Scene, options: &Options) -> Result<()> {
    let (center, radius) = validate(scene)?;
    Camera::configured(center, radius, options)?;
    Ok(())
}
impl Renderer {
    /// Start world shaders and procedural material maps on the same device as
    /// the interactive studio. Viewers and offline captures retain eager startup.
    pub async fn new_loading(window: Arc<Window>, options: &Options) -> Result<Self> {
        Self::new_with_bounds(window, Scene { meshes: Vec::new() }, options, Vec3::ZERO, 1., true).await
    }

    pub fn world_ready(&mut self) -> Result<bool> {
        if self.building.get_mut().as_ref().is_some_and(|job| !job.is_finished()) {
            return Ok(false);
        }
        if let Some(job) = self.building.take() {
            let mut world = job.join().map_err(|_| "world renderer initialization failed")?;
            world.graphics.freeze_clock(true);
            let _ = self.world.set(world);
        }
        Ok(true)
    }

    // Non-studio consumers can still use a loading renderer directly. Their
    // first world operation waits for initialization only if it is outstanding.
    fn world(&self) -> &WorldPipelines {
        self.world.get_or_init(|| {
            self.building.take().expect("world initialization")
                .join().expect("world renderer initialization failed")
        })
    }

    fn world_mut(&mut self) -> &mut WorldPipelines {
        self.world();
        self.world.get_mut().unwrap()
    }

    fn resize_targets(&mut self) {
        self.targets = graphics::Targets::new(&self.device, self.depth_size);
        if let Some(world) = self.world.get_mut() {
            world.graphics.resize();
        }
        if let Some(studio) = &mut self.studio {
            studio.resize(&self.device, &self.targets);
        }
    }

    pub async fn new(window: Arc<Window>, scene: Scene, options: &Options) -> Result<Self> {
        let (center, radius) = validate(&scene)?;
        Self::new_with_bounds(window, scene, options, center, radius, false).await
    }

    /// Initialize the device and viewport before streamed geometry is available.
    pub async fn new_empty(window: Arc<Window>, options: &Options) -> Result<Self> {
        Self::new_with_bounds(window, Scene { meshes: Vec::new() }, options, Vec3::ZERO, 1., false).await
    }

    async fn new_with_bounds(
        window: Arc<Window>,
        scene: Scene,
        options: &Options,
        center: Vec3,
        radius: f32,
        background: bool,
    ) -> Result<Self> {
        let camera = Camera::configured(center, radius, options)?;
        // Probing OpenGL alongside the native backends can crash on hybrid Windows GPUs.
        let default_backends = if cfg!(target_os = "windows") {
            wgpu::Backends::PRIMARY
        } else {
            wgpu::Backends::all()
        };
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::util::backend_bits_from_env().unwrap_or(default_backends),
            ..Default::default()
        });
        let surface = instance.create_surface(window.clone())?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .ok_or("no compatible GPU adapter")?;
        let adapter_info = format!("{:?}", adapter.get_info());
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("NFS independent viewer"),
                    required_features: (adapter.features() & wgpu::Features::TEXTURE_COMPRESSION_BC)
                    | if profile::enabled() || std::env::var_os("ROCKPORT_GRAPHICS_BENCH").is_some() {
                        adapter.features() & wgpu::Features::TIMESTAMP_QUERY
                    } else {
                        wgpu::Features::empty()
                    },
                    required_limits: wgpu::Limits::default(),
                },
                None,
            )
            .await?;
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        let camera_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("camera"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let model_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("model transform"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let material_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("material"),
            entries: &[
                // Previous complete mip tail. The two views alias one texture.
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let camera_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("camera"),
            size: std::mem::size_of::<CameraUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let camera_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("camera"),
            layout: &camera_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(),
            }],
        });
        let depth = Self::depth(&device, &config);
        let targets = graphics::Targets::new(&device, [config.width, config.height]);
        let (device, queue) = (Arc::new(device), Arc::new(queue));
        let (material_layout, model_layout) = (Arc::new(material_layout), Arc::new(model_layout));
        let build = {
            let weather_root = options.weather_root.clone();
            let device = Arc::clone(&device);
            let queue = Arc::clone(&queue);
            let config = config.clone();
            let model_layout = Arc::clone(&model_layout);
            let material_layout = Arc::clone(&material_layout);
            move || {
                let _span = profile::span("startup.world_pipelines");
                let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("viewer lighting"),
                    source: wgpu::ShaderSource::Wgsl(WORLD_SHADER.into()),
                });
                let graphics=Graphics::new(&device,&queue,&config,[&camera_layout,&material_layout,&model_layout],&shader,weather_root.as_deref());
                let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("viewer"),
                    bind_group_layouts: &[&camera_layout, &material_layout, &model_layout, &graphics.layout],
                    push_constant_ranges: &[],
                });
                let make_pipeline = |transparent, unlit: Option<Unlit>| {
                    let particle = unlit.is_some();
                    let additive = matches!(unlit, Some(Unlit::Additive | Unlit::Arrow));
                    // The resolve pass fills sky through uncovered alpha. An additive
                    // arrow adds light but contributes no sky coverage.
                    let write_mask = if unlit == Some(Unlit::Arrow) { wgpu::ColorWrites::COLOR } else { wgpu::ColorWrites::ALL };
                    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label: Some(if transparent { "transparent" } else { "opaque" }), layout: Some(&layout),
                    vertex: wgpu::VertexState { module: &shader, entry_point: "vs_main", buffers: &[wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<Vertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x4] }] },
                    fragment: Some(wgpu::FragmentState { module: &shader, entry_point: if particle { "fs_particle" } else { "fs_main" }, targets: &[Some(wgpu::ColorTargetState { format:HDR, blend: if additive { Some(wgpu::BlendState { color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::SrcAlpha, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add }, alpha: wgpu::BlendComponent::OVER }) } else if transparent { Some(wgpu::BlendState::ALPHA_BLENDING) } else { None }, write_mask }),Some(wgpu::ColorTargetState{format:HDR,blend:None,write_mask:if particle||transparent{wgpu::ColorWrites::empty()}else{wgpu::ColorWrites::ALL}})] }),
                    primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
                    depth_stencil: Some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth32Float, depth_write_enabled: !transparent, depth_compare: wgpu::CompareFunction::LessEqual, stencil: Default::default(), bias: Default::default() }), multisample: Default::default(), multiview: None,
                })
                };
                let opaque = make_pipeline(false, None);
                let transparent = make_pipeline(true, None);
                let particle_alpha = make_pipeline(true, Some(Unlit::Alpha));
                let particle_additive = make_pipeline(true, Some(Unlit::Additive));
                let arrow = make_pipeline(true, Some(Unlit::Arrow));
                let outcrops = terrain::instances::Outcrops::new(&device, &queue,
                    [&camera_layout, &material_layout, &model_layout, &graphics.layout], &shader);
                let forest = environment_enabled().then(|| forest::Renderer::new(&device,
                    [&camera_layout, &material_layout, &model_layout, &graphics.layout], &shader));
                WorldPipelines { graphics, outcrops, forest, opaque, transparent, particle_alpha, particle_additive, arrow }
            }
        };
        let world = std::cell::OnceCell::new();
        let building = if background {
            Some(std::thread::Builder::new().name("rockport-materials".into()).spawn(build)?)
        } else {
            world.get_or_init(build);
            None
        };
        let (meshes, rocks, cover) = Self::upload_scene(&device, &queue, &model_layout, &material_layout, scene)?;
        Ok(Self {
            frame_timer: profile::GpuTimer::new(&device),
            targets,
            world,
            building: Cell::new(building),
            scene_upload: None,
            studio: None,
            studio_msaa: studio::supports_msaa(&adapter),
            studio_car: studio::Car::default(),
            hud_visible: true,
            rocks,
            cover,
            hud: None,
            surface,
            device,
            queue,
            config: config.clone(),
            particle_meshes: BTreeMap::new(),
            camera_buffer,
            camera_group,
            depth,
            depth_size: [config.width, config.height],
            meshes,
            sectors: BTreeMap::new(),
            look_ahead: None,
            stream_epoch: std::time::Instant::now(),
            deferred_mips: 0,
            active_world_scenes: None,
            pending_uploads: UploadQueue::default(),
            model_layout,
            material_layout,
            initial: camera.clone(),
            camera,
            adapter: adapter_info,
            draw_stats: Cell::new(DrawStats::default()),
            rendered_props: RefCell::new(Vec::new()),
            draw_batches: Default::default(),
            frame_ms: Cell::new(0.),
        })
    }
    fn upload_scene(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        model_layout: &wgpu::BindGroupLayout,
        material_layout: &wgpu::BindGroupLayout,
        mut scene: Scene,
    ) -> Result<UploadedScene> {
        let _span = profile::span("render.upload_scene");
        let mut cover = ground_cover::Habitat::authored(&scene);
        enhance_environment(&mut scene);
        cover.trees = prepare_trees(&mut scene);
        let mut terrain = terrain::build(&mut scene, &TerrainClearance::default());
        vegetation::stand_lods(&mut scene, &mut terrain.coarse);
        cover.ground(&scene, &terrain.coarse);
        graphics::smooth_panels(&mut scene.meshes);
        for mesh in &mut scene.meshes {
            let surface = Surface::classify(&mesh.name);
            if !mesh.name.ends_with(":DETAIL") { vegetation::add_sprays(mesh, surface); }
            if matches!(surface, Surface::Glazed(_)) {
                window_trim::add(mesh);
            }
        }
        let mut textures = UploadedTextures::new();
        let mut fingerprints = TextureFingerprints::new();
        vehicle_maps::prepare(device, queue, &scene.meshes, &mut textures, &mut fingerprints);
        let mut meshes: Vec<GpuMesh> = Vec::with_capacity(scene.meshes.len());
        let mut traffic = HashMap::<&str, (usize, &Mesh)>::new();
        for mesh in &scene.meshes {
            if mesh.name.starts_with(TRAFFIC_SLOT_PREFIX) {
                if let Some(&(index, original)) = traffic.get(mesh.name.as_str()) {
                    if mesh.indices != original.indices
                        || bytemuck::cast_slice::<Vertex, u8>(&mesh.vertices)
                            != bytemuck::cast_slice::<Vertex, u8>(&original.vertices)
                        || mesh.tint != original.tint
                        || mesh.transparent != original.transparent
                        || mesh.texture.width != original.texture.width
                        || mesh.texture.height != original.texture.height
                        || mesh.texture.rgba != original.texture.rgba
                    {
                        return Err(format!("conflicting traffic mesh {}", mesh.name).into());
                    }
                    let template = &meshes[index];
                    let (model_buffer, model_group) = Self::model_binding(device, model_layout);
                    meshes.push(GpuMesh {
                        model_lods: None,
                        close_detail: false,
                        wheel: template.wheel,
                        coarse: 0,
                        optics: template.optics.clone(),
                        emergency: template.emergency.clone(),
                        rain_faces: Box::default(),
                        spot_axis: template.spot_axis,
                        surface: template.surface,
                        world_scene: None,
                        prop_instance: None,
                        prop_visible: false,
                        traffic_slot: true,
                        model_buffer,
                        model_group,
                        brake: 0.,
                        model_matrix: Mat4::IDENTITY,
                        vertices: Arc::clone(&template.vertices),
                        indices: Arc::clone(&template.indices),
                        count: template.count,
                        material: Arc::clone(&template.material),
                        transparent: template.transparent,
                        unlit: None,
                        center: template.center,
                        bounds: template.bounds,
                    });
                    continue;
                }
                traffic.insert(&mesh.name, (meshes.len(), mesh));
            }
            meshes.push(Self::upload_mesh(
                    device,
                    queue,
                    model_layout,
                    material_layout,
                    mesh,
                    &mut textures,
                    &mut fingerprints,
                    &mut vegetation::Maps::default(),
                    None,
                )?);
        }
        for (mesh, count) in meshes.iter_mut().zip(terrain.coarse) {
            mesh.set_coarse(count);
        }
        Ok((meshes, terrain.sites, cover))
    }
    fn upload_mesh(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        model_layout: &wgpu::BindGroupLayout,
        material_layout: &wgpu::BindGroupLayout,
        m: &Mesh,
        textures: &mut UploadedTextures,
        fingerprints: &mut TextureFingerprints,
        maps: &mut vegetation::Maps,
        mut stream: Option<(&mut Refinements, usize)>,
    ) -> Result<GpuMesh> {
        if m.texture.width > device.limits().max_texture_dimension_2d
            || m.texture.height > device.limits().max_texture_dimension_2d
        {
            return Err(format!("{} texture exceeds GPU limit", m.name).into());
        }
        let surface = Surface::classify(&m.name);
        let key = vegetation::key(m, surface, fingerprints);
        let bucket = textures.entry(key).or_default();
        let slot = match bucket
            .iter()
            .position(|(t, _, _)| Arc::ptr_eq(&t.rgba, &m.texture.rgba) || t.rgba == m.texture.rgba)
        {
            Some(slot) => slot,
            None => {
                let mut levels = maps.take(key, &m.texture);
                let tex = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(&m.name),
                    size: wgpu::Extent3d {
                        width: levels[0].width,
                        height: levels[0].height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: levels.len() as u32,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8UnormSrgb,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                let base = if stream.is_some() {
                    mip_upload::base_level(&levels)
                } else { 0 };
                for (i, level) in levels.iter().enumerate().skip(base).rev() {
                    queue.write_texture(
                        wgpu::ImageCopyTexture {
                            mip_level: i as u32,
                            ..tex.as_image_copy()
                        },
                        &level.rgba,
                        wgpu::ImageDataLayout {
                            offset: 0,
                            bytes_per_row: Some(level.width * 4),
                            rows_per_image: Some(level.height),
                        },
                        wgpu::Extent3d {
                            width: level.width,
                            height: level.height,
                            depth_or_array_layers: 1,
                        },
                    );
                }
                let view = Arc::new(mip_upload::view(&tex, base));
                let bytes = levels.iter().map(|t| t.rgba.len() as u64).sum();
                if base > 0 {
                    levels.truncate(base);
                    stream.as_mut().unwrap().0.add(key, bucket.len(), tex, levels);
                }
                bucket.push((m.texture.clone(), view, bytes));
                bucket.len() - 1
            }
        };
        let view = &bucket[slot].1;
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("material repeat"),
            anisotropy_clamp: if m.name.contains("::") {
                8
            } else if surface.is_architecture() || matches!(
                surface,
                Surface::Asphalt | Surface::Marking | Surface::Concrete | Surface::Bark | Surface::Turf | Surface::Rock
            ) {
                4
            } else if surface == Surface::Foliage {
                2
            } else {
                1
            },
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let mut detail = if let Some(kind) = terrain::kind(m) {
            [kind.detail(), 0., 0., 0.]
        } else if surface.is_architecture() {
            architecture::details(m)
        } else {
            vehicle_maps::projectors(m, surface)
        };
        if environment_enabled() && m.environment.is_some() {
            environment::set_parameters(m, &mut detail);
            environment::apply_surface(m, &mut detail);
        }
        let unlit = if m.name.starts_with(BARRIER_ADD) {
            Some(Unlit::Arrow)
        } else if m.name.starts_with(BARRIER_ALPHA) {
            Some(Unlit::Alpha)
        } else {
            None
        };
        let diffuse = if unlit.is_some() {
            detail = m.tint;
            [1.;4]
        } else {
            m.tint
        };
        let substrate = weather::substrate(m, surface);
        let retention = weather::retention(surface, substrate);
        let streaming = [0., 0., substrate, retention];
        let tint = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("tint"),
            contents: bytemuck::cast_slice(&[diffuse, surface.params(), detail, streaming]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let material = mip_upload::bind(device, material_layout, view, view, &sampler, &tint);
        if let Some((upgrades, index)) = stream {
            upgrades.track(key, slot, index, sampler, tint);
        }
        let mesh_center = m
            .vertices
            .iter()
            .map(|v| Vec3::from(v.position))
            .sum::<Vec3>()
            / m.vertices.len() as f32;
        let (model_buffer, model_group) = Self::model_binding(device, model_layout);
        Ok(GpuMesh {
            model_lods: m.environment.as_ref().and_then(|s| s.model_lods),
            close_detail: m.name.ends_with(":DETAIL"),
            wheel: m.name.split_once("::").is_some_and(|(part, _)| {
                part.ends_with("_TIRE_A") || part.ends_with("_BRAKE_A")
            }),
            coarse: 0,
            optics: (surface == Surface::Civilian).then(|| Box::new(civilian::Optics::new(m))),
            emergency: emergency::Geometry::new(m, surface),
            rain_faces: weather::faces(m, surface, retention),
            spot_axis: Vec3::from_array(m.vertices[0].normal),
            surface,
            world_scene: world_scene_id(&m.name),
            prop_instance: prop_instance(&m.name),
            prop_visible: !m.name.starts_with(TRAFFIC_SLOT_PREFIX),
            traffic_slot: m.name.starts_with(TRAFFIC_SLOT_PREFIX),
            model_buffer,
            model_group,
            brake: 0.,
            model_matrix: Mat4::IDENTITY,
            vertices: Arc::new(device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&m.name),
                contents: bytemuck::cast_slice(&m.vertices),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            })),
            indices: Arc::new(device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&m.name),
                contents: bytemuck::cast_slice(&m.indices),
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            })),
            // Keep transform slots and prop identities without drawing legacy cards.
            count: if matches!(surface, Surface::Shrub | Surface::Reeds) { 0 } else { m.indices.len() as u32 },
            material: Arc::new(material),
            transparent: m.transparent || matches!(surface, Surface::Glass | Surface::Lens),
            unlit,
            center: mesh_center,
            bounds: m.environment.as_ref().and_then(|s| s.model_bounds)
                .map(|(center, extent)| Bounds { center: center.into(), extent: extent.into() })
                .unwrap_or_else(|| indexed_bounds(m)),
        })
    }

    fn model_binding(device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> (wgpu::Buffer, wgpu::BindGroup) {
        let identity = ModelUniform {
            signals: [0.; 4],
            matrix: Mat4::IDENTITY.to_cols_array_2d(),
            normal: Mat4::IDENTITY.to_cols_array_2d(),
        };
        let model_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("model transform"),
            contents: bytemuck::bytes_of(&identity),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let model_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("model transform"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: model_buffer.as_entire_binding(),
            }],
        });
        (model_buffer, model_group)
    }
    fn update_particles(&mut self, batches: Vec<ParticleBatch>) -> Result<()> {
        if batches.len() > MAX_PARTICLE_TEXTURES
            || batches.iter().map(|b| b.mesh.vertices.len()).sum::<usize>() > 4096
            || batches.iter().map(|b| b.mesh.indices.len()).sum::<usize>() > 6144
        {
            return Err("environment particle frame exceeds the texture or geometry budget".into());
        }
        let mut keys = std::collections::HashSet::new();
        for batch in &batches {
            if !keys.insert(batch.texture_key) {
                return Err("duplicate particle texture batch".into());
            }
            validate_meshes(std::slice::from_ref(&batch.mesh))?;
        }
        reserve_particle_textures(&mut self.particle_meshes, &keys);
        for mesh in self.particle_meshes.values_mut() {
            mesh.count = 0;
        }
        for batch in batches {
            let m = batch.mesh;
            let blend = if batch.additive { Unlit::Additive } else { Unlit::Alpha };
            if let std::collections::btree_map::Entry::Vacant(entry) =
                self.particle_meshes.entry(batch.texture_key)
            {
                let mut gpu = Self::upload_mesh(
                    &self.device,
                    &self.queue,
                    &self.model_layout,
                    &self.material_layout,
                    &m,
                    &mut UploadedTextures::new(),
                    &mut TextureFingerprints::new(),
                    &mut vegetation::Maps::default(),
                    None,
                )?;
                gpu.unlit = Some(blend);
                entry.insert(gpu);
            }
            let gpu = self
                .particle_meshes
                .get_mut(&batch.texture_key)
                .expect("inserted particle mesh");
            if gpu.unlit != Some(blend) {
                return Err("particle material changed".into());
            }
            let vertices = bytemuck::cast_slice(&m.vertices);
            let indices = bytemuck::cast_slice(&m.indices);
            if vertices.len() as u64 > gpu.vertices.size() {
                gpu.vertices = self
                    .device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("particle vertices"),
                        contents: vertices,
                        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    }).into();
            } else {
                self.queue.write_buffer(&gpu.vertices, 0, vertices);
            }
            if indices.len() as u64 > gpu.indices.size() {
                gpu.indices = self
                    .device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("particle indices"),
                        contents: indices,
                        usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                    }).into();
            } else {
                self.queue.write_buffer(&gpu.indices, 0, indices);
            }
            gpu.count = m.indices.len() as u32;
            gpu.bounds = indexed_bounds(&m);
            gpu.center = gpu.bounds.center;
        }
        Ok(())
    }
    fn resident_bytes(&self, custom: Option<bool>) -> u64 {
        let mut seen = std::collections::HashSet::new();
        let mut bytes = 0;
        for sector in self.sectors.values().filter(|s| custom.is_none_or(|c| c == s.custom)) {
            bytes += sector.bytes;
            for (_, view, size) in sector.shared.values().flatten() {
                if !seen.insert(Arc::as_ptr(view)) {
                    bytes -= size;
                }
            }
        }
        bytes
    }
    pub fn scene_updates(&mut self, updates: Vec<SceneUpdate>) -> Result<()> {
        let updates = latest_scene_updates(updates);
        // Eviction cancels both partial GPU work and its CPU texture cache.
        for update in &updates {
            if let SceneUpdate::Visibility { scene_ids } = update {
                let visible = scene_ids.iter().copied().collect();
                if self.active_world_scenes.as_ref() != Some(&visible) {
                    let meshes = self.meshes.iter().chain(self.sectors.values().flat_map(|s| &s.meshes));
                    self.world().graphics.rain.cover.changed(meshes.filter(|mesh| {
                        world_scene_visible(mesh.world_scene, self.active_world_scenes.as_ref())
                            != world_scene_visible(mesh.world_scene, Some(&visible))
                    }));
                    self.active_world_scenes = Some(visible);
                }
            }
            if let SceneUpdate::Unload { id } = update {
                let _span = profile::span("render.sector_evict");
                self.pending_uploads.remove(*id);
                if let Some(old) = self.sectors.remove(id) {
                    self.world().graphics.far.invalidate();
                    self.world().graphics.rain.cover.changed(old.meshes.iter());
                }
                if profile::enabled() {
                    profile::event("render.sector_evict_id", id.to_string());
                }
            }
        }
        for update in updates {
            let (id, prepared) = match update {
                SceneUpdate::LookAhead { position, velocity } => {
                    self.look_ahead = mip_upload::LookAhead::new(position.into(), velocity.into());
                    continue;
                }
                SceneUpdate::Particles { batches } => {
                    self.update_particles(batches)?;
                    continue;
                }
                SceneUpdate::InstanceTransforms { id, transforms } => {
                    let mut seen = std::collections::HashSet::new();
                    for t in &transforms {
                        let m = Mat4::from_cols_array_2d(&t.matrix);
                        if !seen.insert((t.scene, t.instance))
                            || !m.is_finite()
                            || m.determinant().abs() < 1e-8
                            || !m.inverse().is_finite()
                            || m.x_axis.w != 0.
                            || m.y_axis.w != 0.
                            || m.z_axis.w != 0.
                            || m.w_axis.w != 1.
                        {
                            return Err(format!(
                                "invalid original prop transform: sector={id} scene={} instance={} matrix={:?}",
                                t.scene, t.instance, t.matrix
                            ).into());
                        }
                    }
                    for t in transforms {
                        let matrix = Mat4::from_cols_array_2d(&t.matrix);
                        self.cover.transform((t.scene, t.instance), matrix, t.visible);
                        if let Some(sector) = self.sectors.get_mut(&id) {
                            sector.cover.transform((t.scene, t.instance), matrix, t.visible);
                        }
                        let uniform = ModelUniform {
                            // Original props leave their authored pose on impact.
                            signals: [f32::from(matrix != Mat4::IDENTITY), 0., 0., 0.],
                            matrix: t.matrix,
                            normal: matrix.inverse().transpose().to_cols_array_2d(),
                        };
                        let sector_meshes = self
                            .sectors
                            .get_mut(&id)
                            .into_iter()
                            .flat_map(|s| s.meshes.iter_mut());
                        for mesh in self.meshes.iter_mut().chain(sector_meshes) {
                            if mesh.prop_instance == Some((t.scene, t.instance)) {
                                let was_static = mesh.prop_visible && mesh.model_matrix == Mat4::IDENTITY;
                                if was_static != (t.visible && matrix == Mat4::IDENTITY) {
                                    if let Some(world) = self.world.get() {
                                        world.graphics.far.invalidate();
                                        world.graphics.rain.cover.changed(std::iter::once(&*mesh));
                                    }
                                }
                                mesh.prop_visible = t.visible;
                                if mesh.model_matrix == matrix {
                                    continue;
                                }
                                self.queue.write_buffer(
                                    &mesh.model_buffer,
                                    0,
                                    bytemuck::bytes_of(&uniform),
                                );
                                mesh.model_matrix = matrix;
                            }
                        }
                    }
                    continue;
                }
                SceneUpdate::Load { id, scene } => (id, prepare_stream_scene(scene)?),
                SceneUpdate::PreparedLoad { id, prepared } => (id, prepared),
                SceneUpdate::Unload { .. } | SceneUpdate::Visibility { .. } => continue,
            };
            let mut prepared = prepared;
            {
                if profile::enabled() {
                    profile::event(
                        "render.sector_load_begin",
                        format!("id={id};draws={}", prepared.scene.meshes.len()),
                    );
                }
                if prepared.scene.meshes.iter().any(|m| {
                    m.texture.width > self.device.limits().max_texture_dimension_2d
                        || m.texture.height > self.device.limits().max_texture_dimension_2d
                }) {
                    return Err("stream texture exceeds GPU limit".into());
                }
                self.pending_uploads.remove(id);
                // Reserve complete GPU payload plus the CPU batch retained during upload.
                // Existing sector replacement allocation also remains inside this bound.
                let custom = id & 0x80000000 != 0;
                let resident = self.resident_bytes(Some(custom));
                let pending = self
                    .pending_uploads
                    .sectors
                    .iter()
                    .filter(|(key, _)| (**key & 0x80000000 != 0) == custom)
                    .map(|(_, s)| s.bytes + s.cpu_bytes)
                    .sum::<u64>();
                let count = self
                    .sectors
                    .keys()
                    .chain(self.pending_uploads.sectors.keys())
                    .copied()
                    .chain([id])
                    .filter(|key| (*key & 0x80000000 != 0) == custom)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len();
                let limit = if custom {128 * 1024 * 1024} else {MAX_STREAMED_BYTES};
                if environment_enabled() && resident + pending + prepared.bytes * 2 > limit {
                    prepared.reduce_optional_detail();
                    eprintln!("Rockport environment: reduced optional detail in sector {id} for stream budget");
                }
                let PreparedScene { terrain, cover, maps, scene, bytes, fingerprints } = prepared;
                if custom {
                    if resident + pending + bytes * 2 > 128 * 1024 * 1024 {
                        return Err("Custom instance upload budget exceeded (128 MiB)".into());
                    }
                } else {
                    validate_stream_budget(count, resident + pending + bytes * 2)?;
                }
                self.pending_uploads.insert(
                    id,
                    PendingGpuSector {
                        refinements: Default::default(),
                        terrain,
                        cover,
                        maps,
                        remaining: scene.meshes.into(),
                        meshes: Vec::new(),
                        bytes,
                        cpu_bytes: bytes,
                        textures: UploadedTextures::new(),
                        fingerprints,
                    },
                );
                if profile::enabled() {
                    profile::event(
                        "render.sector_queued",
                        format!("id={id};reserved_bytes={}", bytes * 2),
                    );
                }
            }
        }
        Ok(())
    }
    pub fn pump_stream_uploads(&mut self) -> Result<Vec<u32>> {
        let _span = profile::span("render.upload_chunk");
        let start = std::time::Instant::now();
        let mut uploaded = 0usize;
        let mut ready = Vec::new();
        // A continuous run of large geometry batches must not starve texture
        // refinement. Charge the same deadline and still advance one mesh.
        let mip_first = self.deferred_mips >= 3;
        if mip_first {
            self.refine_texture(start);
            self.deferred_mips = 0;
        }
        while upload_budget_allows(uploaded, start.elapsed()) {
            let Some(id) = self.pending_uploads.front() else {
                break;
            };
            let pending = self
                .pending_uploads
                .sectors
                .get_mut(&id)
                .expect("queued upload");
            if pending.meshes.is_empty() {
                pending.maps.reuse(&self.sectors, &mut pending.textures);
            }
            if let Some(mesh) = pending.remaining.pop_front() {
                let mut gpu = Self::upload_mesh(
                    &self.device,
                    &self.queue,
                    &self.model_layout,
                    &self.material_layout,
                    &mesh,
                    &mut pending.textures,
                    &mut pending.fingerprints,
                    &mut pending.maps,
                    (id & 0x8000_0000 == 0).then_some((&mut pending.refinements, pending.meshes.len())),
                )?;
                gpu.set_coarse(pending.terrain.coarse[pending.meshes.len()]);
                pending.meshes.push(gpu);
                uploaded += 1;
            }
            if pending.remaining.is_empty() {
                let mut complete = self.pending_uploads.remove(id).expect("completed upload");
                complete.textures.retain(|key, _| key.3 != vegetation::Filter::Source);
                if profile::enabled() {
                    profile::event(
                        "render.sector_ready",
                        format!(
                            "id={id};bytes={};draws={}",
                            complete.bytes,
                            complete.meshes.len()
                        ),
                    );
                }
                {
                    let _span = profile::span("render.sector_insert");
                    if id & 0x8000_0000 == 0 {
                        complete.cover.join_boundary(&self.cover);
                        for sector in self.sectors.values().filter(|s| !s.custom) {
                            complete.cover.join_boundary(&sector.cover);
                        }
                    }
                    self.world().graphics.far.invalidate();
                    let replaced = self.sectors.get(&id).into_iter().flat_map(|s| &s.meshes);
                    self.world().graphics.rain.cover.changed(complete.meshes.iter().chain(replaced));
                    self.sectors.insert(
                        id,
                        GpuSector {
                            refinements: complete.refinements,
                            shadow_batches: Default::default(),
                            rocks: complete.terrain.sites,
                            cover: complete.cover,
                            shared: complete.textures,
                            custom: id & 0x8000_0000 != 0,
                            meshes: complete.meshes,
                            bytes: complete.bytes,
                        },
                    );
                }
                ready.push(id);
            }
        }
        if !mip_first && self.sectors.values().any(|s| !s.refinements.is_empty()) {
            if start.elapsed() + std::time::Duration::from_micros(250) < STREAM_UPLOAD_BUDGET {
                self.refine_texture(start);
                self.deferred_mips = 0;
            } else {
                self.deferred_mips += 1;
            }
        }
        if profile::enabled() && uploaded > 0 {
            profile::event(
                "render.upload_chunk_progress",
                format!(
                    "meshes={uploaded};pending_sectors={}",
                    self.pending_uploads.sectors.len()
                ),
            );
        }
        Ok(ready)
    }
    fn depth(device: &wgpu::Device, c: &wgpu::SurfaceConfiguration) -> wgpu::TextureView {
        device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("depth"),
                size: wgpu::Extent3d {
                    width: c.width,
                    height: c.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default())
    }
    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width > 0 && size.height > 0 {
            self.config.width = size.width;
            self.config.height = size.height;
            self.surface.configure(&self.device, &self.config);
            self.depth = Self::depth(&self.device, &self.config);
            self.depth_size = [size.width, size.height];
            self.resize_targets();
        }
    }
    /// Reconfigure only between frames. Drivers without an immediate or mailbox
    /// mode can still fall back to the platform's guaranteed FIFO swap chain.
    pub fn set_vsync(&mut self, enabled: bool) {
        let mode = if enabled {
            wgpu::PresentMode::Fifo
        } else {
            wgpu::PresentMode::AutoNoVsync
        };
        if self.config.present_mode != mode {
            self.config.present_mode = mode;
            self.surface.configure(&self.device, &self.config);
        }
    }
    fn draw(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        let eye = self.camera.eye();
        let settings = self.graphics();
        let limit_sq = settings.scenery_distance * settings.scenery_distance;
        let frustum = Frustum::new(
            self.camera
                .matrix(self.config.width as f32 / self.config.height as f32),
        );
        // Keep initial scene meshes and their historical transparent sort centers intact.
        let mut order: Vec<(&GpuMesh, f32)> = self
            .meshes
            .iter()
            .filter(|m| m.detail_visible(eye, settings.detail_distance))
            .filter(|m| m.prop_visible && ((!m.traffic_slot && m.unlit.is_none() && m.optics.is_none() && m.surface != Surface::Emergency) || frustum.intersects(Bounds {
                center: m.model_matrix.transform_point3(m.bounds.center),
                extent: Vec3::splat(m.bounds.extent.length()),
            })))
            .filter(|m| m.optics.is_none() || m.model_matrix.transform_point3(m.bounds.center)
                .distance_squared(eye) < 190. * 190.)
            .map(|m| {
                (
                    m,
                    m.model_matrix
                        .transform_point3(m.center)
                        .distance_squared(eye),
                )
            })
            .collect();
        order.extend(
            self.particle_meshes
                .values()
                .filter(|m| settings.particles && m.count > 0 && frustum.intersects(m.bounds))
                .map(|m| (m, m.center.distance_squared(eye))),
        );
        let mut resident = order.len();
        for sector in self.sectors.values() {
            resident += sector.meshes.len();
            for m in &sector.meshes {
                let moved_prop = m.prop_instance.is_some() && m.model_matrix != Mat4::IDENTITY;
                let bounds = if moved_prop {
                    let linear = glam::Mat3::from_mat4(m.model_matrix);
                    Bounds {
                        center: m.model_matrix.transform_point3(m.bounds.center),
                        extent: linear.x_axis.abs() * m.bounds.extent.x
                            + linear.y_axis.abs() * m.bounds.extent.y
                            + linear.z_axis.abs() * m.bounds.extent.z,
                    }
                } else {
                    m.bounds
                };
                if m.prop_visible
                    && m.detail_visible(eye, settings.detail_distance)
                    && (sector.custom
                        || moved_prop
                        || world_scene_visible(m.world_scene, self.active_world_scenes.as_ref()))
                    && frustum.intersects(bounds)
                    && (limit_sq.is_infinite() || sector.custom
                        || ((bounds.center - eye).abs() - bounds.extent).max(Vec3::ZERO)
                            .length_squared() <= limit_sq)
                {
                    order.push((m, bounds.center.distance_squared(eye)));
                }
            }
        }
        {
            let mut submitted = self.rendered_props.borrow_mut();
            submitted.clear();
            submitted.extend(order.iter().filter_map(|(mesh, _)| mesh.prop_instance));
            submitted.sort_unstable();
            submitted.dedup();
        }
        order.sort_by(|(a, da), (b, db)| {
            a.transparent.cmp(&b.transparent).then_with(|| {
                if a.transparent {
                    db.total_cmp(da)
                } else if !self.sectors.is_empty() {
                    da.total_cmp(db)
                } else {
                    std::cmp::Ordering::Equal
                }
            })
        });
        let forest = self.world().forest.as_ref().map(|trees| trees.prepare(self, &frustum)).unwrap_or_default();
        let rocks = self.light_scene(encoder, &frustum, &forest);
        if profile::enabled() {
            profile::event("render.draw_calls", format!(
                "scene={};traffic={}",
                order.len(), order.iter().filter(|(mesh, _)| mesh.traffic_slot).count(),
            ));
        }
        // Traffic instances share geometry, so the model buffer also identifies
        // the draw. Its contents can change without rebuilding a bundle.
        // Reuse only exact runs in the sorted visibility list. A changing run
        // draws directly, avoiding bundle compilation during camera motion.
        const BATCH_SIZE: usize = 128;
        let mut cached = self.draw_batches.borrow_mut();
        cached.resize_with(order.len().div_ceil(BATCH_SIZE), DrawBatch::default);
        let mut triangles = rocks.triangles + forest.triangles;
        for (batch, draws) in cached.iter_mut().zip(order.chunks(BATCH_SIZE)) {
            let mut changed = batch.commands.len() != draws.len();
            batch.commands.truncate(draws.len());
            for (i, (mesh, _)) in draws.iter().enumerate() {
                let command = DrawCommand {
                    vertices: mesh.vertices.global_id(),
                    indices: mesh.indices.global_id(),
                    model: mesh.model_buffer.global_id(),
                    material: mesh.material.global_id(),
                    lod: mesh.main_draw(eye, &settings),
                };
                triangles += command.lod.indices() as u64 / 3;
                if let Some(old) = batch.commands.get_mut(i) {
                    changed |= *old != command;
                    *old = command;
                } else {
                    batch.commands.push(command);
                }
            }
            if !changed {
                if batch.bundle.is_none() {
                    batch.bundle = Some(self.encode_draw_bundle(draws, &batch.commands));
                }
            } else {
                batch.bundle = None;
            }
        }
        self.draw_stats.set(DrawStats {
            resident,
            visible: order.len(),
            triangles,
            crowns: forest.total,
            close_crowns: forest.close,
            crown_triangles: forest.triangles,
            rock_instances: rocks.instances,
            rock_draws: rocks.draws,
            rock_triangles: rocks.triangles,
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("HDR scene"),
            color_attachments: [
                &self.targets.color,
                &self.targets.normals,
            ]
            .map(|view| Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })).as_slice(),
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        self.world().outcrops.draw(&rocks, &mut pass, &self.camera_group, Some(&self.world().graphics.group));
        if let Some(trees) = &self.world().forest {
            trees.draw(self, &forest, &mut pass, None);
        }
        for (batch, draws) in cached.iter().zip(order.chunks(BATCH_SIZE)) {
            if let Some(bundle) = &batch.bundle {
                pass.execute_bundles(std::iter::once(bundle));
            } else {
                self.encode_draws(&mut pass, draws, &batch.commands);
            }
        }
        self.world().graphics.cover.draw(&mut pass, &self.world().graphics.group, false);
        self.world().graphics.rain.draw(&mut pass);
        drop(pass);
        self.world().graphics.resolve(self, encoder, view);
        if let Some(hud) = self.hud.as_ref().filter(|_| self.hud_visible) {
            hud.draw(encoder, view);
        }
    }
    fn encode_draw_bundle(&self, draws: &[(&GpuMesh, f32)], commands: &[DrawCommand]) -> wgpu::RenderBundle {
        let mut bundle =
            self.device
                .create_render_bundle_encoder(&wgpu::RenderBundleEncoderDescriptor {
                    label: Some("resident mesh draws"),
                    color_formats: &[Some(HDR),Some(HDR)],
                    depth_stencil: Some(wgpu::RenderBundleDepthStencil {
                        format: wgpu::TextureFormat::Depth32Float,
                        depth_read_only: false,
                        stencil_read_only: true,
                    }),
                    sample_count: 1,
                    multiview: None,
                });
        self.encode_draws(&mut bundle, draws, commands);
        bundle.finish(&wgpu::RenderBundleDescriptor { label: None })
    }

    fn encode_draws<'a>(
        &'a self,
        encoder: &mut impl wgpu::util::RenderEncoder<'a>,
        draws: &[(&'a GpuMesh, f32)],
        commands: &[DrawCommand],
    ) {
        encoder.set_bind_group(0, &self.camera_group, &[]);
        let world = self.world();
        encoder.set_bind_group(3, &world.graphics.group, &[]);
        let mut pipeline = None;
        let mut material = None;
        let mut geometry = None;
        for (&(mesh, _), command) in draws.iter().zip(commands) {
            let kind = (mesh.unlit, mesh.transparent);
            if pipeline != Some(kind) {
                encoder.set_pipeline(match kind {
                    (Some(Unlit::Additive), _) => &world.particle_additive,
                    (Some(Unlit::Arrow), _) => &world.arrow,
                    (Some(Unlit::Alpha), _) => &world.particle_alpha,
                    (None, true) => &world.transparent,
                    (None, false) => &world.opaque,
                });
                pipeline = Some(kind);
            }
            let material_id = command.material;
            if material != Some(material_id) {
                encoder.set_bind_group(1, &mesh.material, &[]);
                material = Some(material_id);
            }
            encoder.set_bind_group(2, &mesh.model_group, &[]);
            let geometry_ids = (command.vertices, command.indices);
            if geometry != Some(geometry_ids) {
                encoder.set_vertex_buffer(0, mesh.vertices.slice(..));
                encoder.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
                geometry = Some(geometry_ids);
            }
            command.lod.submit(|indices, instances| {
                encoder.draw_indexed(indices, 0, instances);
            });
        }
    }
    /// Device/queue are shared with the editor UI; no second graphics backend.
    pub fn replace_scene(&mut self, scene: Scene) -> Result<()> {
        let uploaded = Self::upload_scene(
            &self.device,
            &self.queue,
            &self.model_layout,
            &self.material_layout,
            scene,
        )?;
        self.install_scene(uploaded);
        Ok(())
    }
    /// Build the traffic pool and other initial resources while the preview
    /// remains drawable. Streamed updates still use the bounded upload queue.
    pub fn start_scene_upload(&mut self, scene: Scene) -> Result<()> {
        if self.scene_upload.is_some() {
            return Err("initial scene upload already pending".into());
        }
        let device = Arc::clone(&self.device);
        let queue = Arc::clone(&self.queue);
        let model = Arc::clone(&self.model_layout);
        let material = Arc::clone(&self.material_layout);
        self.scene_upload = Some(std::thread::Builder::new()
            .name("rockport-initial-scene".into())
            .spawn(move || Self::upload_scene(&device, &queue, &model, &material, scene)
                .map_err(|e| e.to_string()))?);
        Ok(())
    }
    pub fn poll_scene_upload(&mut self) -> Result<bool> {
        if self.scene_upload.as_ref().is_some_and(|job| !job.is_finished()) {
            return Ok(false);
        }
        if let Some(job) = self.scene_upload.take() {
            self.install_scene(job.join().map_err(|_| "scene upload failed")??);
        }
        Ok(true)
    }
    fn install_scene(&mut self, uploaded: UploadedScene) {
        if let Some(world) = self.world.get() {
            world.graphics.far.invalidate();
            world.graphics.rain.reset();
        }
        (self.meshes, self.rocks, self.cover) = uploaded;
        self.draw_batches.get_mut().clear();
        self.particle_meshes.clear();
        self.sectors.clear();
        self.look_ahead = None;
        self.deferred_mips = 0;
        self.active_world_scenes = None;
        self.pending_uploads = UploadQueue::default();
        self.studio_car = studio::Car::default();
        self.hud = None;
    }
    pub fn adapter_name(&self) -> &str {
        &self.adapter
    }
    pub fn set_default_fov(&mut self, degrees: f32) {
        self.camera.vertical_fov_degrees = degrees;
    }
    pub fn has_pending_uploads(&self) -> bool {
        self.pending_uploads.front().is_some()
    }
    pub fn pending_upload_count(&self) -> usize {
        self.pending_uploads.sectors.len()
    }
    pub fn set_hud_visible(&mut self, visible: bool) {
        self.hud_visible = visible;
    }
    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }
    pub fn format(&self) -> wgpu::TextureFormat {
        self.config.format
    }
    pub fn surface_frame(&self) -> std::result::Result<wgpu::SurfaceTexture, wgpu::SurfaceError> {
        self.surface.get_current_texture()
    }
    pub fn set_hud(&mut self, assets: Option<hud::HudAssets>) -> Result<()> {
        self.hud = assets
            .map(|a| hud::HudRenderer::new(&self.device, &self.queue, self.config.format, a))
            .transpose()?;
        Ok(())
    }
    pub fn set_free_camera(&mut self, eye: [f32; 3], target: [f32; 3]) {
        let delta = Vec3::from(eye) - Vec3::from(target);
        self.camera.target = target.into();
        self.camera.distance = delta.length().max(0.01);
        self.camera.yaw = delta.x.atan2(delta.z);
        self.camera.pitch = (delta.y / self.camera.distance).clamp(-1., 1.).asin();
        self.camera.up = Vec3::Y;
        self.camera.native_fov_turns = None;
        self.camera.recording_fov = false;
        self.camera.motion = None;
    }
    pub fn view_projection(&self, size: [u32; 2]) -> [[f32; 4]; 4] {
        self.camera
            .matrix(size[0].max(1) as f32 / size[1].max(1) as f32)
            .to_cols_array_2d()
    }
    pub fn capture_texture(&self, texture: &wgpu::Texture, path: &std::path::Path) -> Result<()> {
        let size = texture.size();
        let stride = (size.width * 4).div_ceil(256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("viewport readback"),
            size: stride as u64 * size.height as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::ImageCopyBuffer {
                buffer: &buffer,
                layout: wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: Some(size.height),
                },
            },
            size,
        );
        self.queue.submit(Some(encoder.finish()));
        let slice = buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device.poll(wgpu::Maintain::Wait);
        rx.recv()??;
        let bytes = slice.get_mapped_range();
        let mut rgba = Vec::with_capacity((size.width * size.height * 4) as usize);
        for row in bytes.chunks(stride as usize) {
            rgba.extend_from_slice(&row[..size.width as usize * 4]);
        }
        if matches!(
            texture.format(),
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        ) {
            for pixel in rgba.chunks_exact_mut(4) {
                pixel.swap(0, 2);
            }
        }
        #[cfg(debug_assertions)]
        if path.extension().is_some_and(|ext| ext == "rgba") {
            // The standalone validation tour keeps its video segment at
            // one resolution. Stream the readback directly to disk.
            use std::io::Write;
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)?
                .write_all(&rgba)?;
            drop(bytes);
            buffer.unmap();
            return Ok(());
        }
        image::save_buffer(
            path,
            &rgba,
            size.width,
            size.height,
            image::ColorType::Rgba8,
        )?;
        drop(bytes);
        buffer.unmap();
        Ok(())
    }
    /// Render the unchanged world/HUD passes into an externally owned viewport.
    /// Instances submitted by the latest scene pass; not an occlusion query.
    pub fn rendered_props(&self) -> Vec<(u32, usize)> {
        self.rendered_props.borrow().clone()
    }
    fn set_target_size(&mut self, size: [u32; 2]) -> [u32; 2] {
        let previous = [self.config.width, self.config.height];
        self.config.width = size[0].max(1);
        self.config.height = size[1].max(1);
        if self.depth_size != [self.config.width, self.config.height] {
            self.depth = Self::depth(&self.device, &self.config);
            self.depth_size = [self.config.width, self.config.height];
            self.resize_targets();
        }
        previous
    }
    pub fn render_target(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        hud_state: hud::HudState,
    ) {
        self.world_mut().graphics.freeze_clock(false);
        let previous = self.set_target_size(size);
        let uniform = CameraUniform {
            matrix: self
                .camera
                .relative_matrix(self.config.width as f32 / self.config.height as f32)
                .to_cols_array_2d(),
            eye: self.camera.eye().extend(1.).to_array(),
            wind: [0.; 4],
            weather: [0.; 4],
        };
        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&uniform));
        self.hud_frame(hud_state);
        if let Some(timer) = &mut self.frame_timer {
            timer.begin(encoder, &self.device, &self.queue);
        }
        self.draw(encoder, view);
        if let Some(timer) = &mut self.frame_timer {
            timer.end(encoder);
        }
        self.config.width = previous[0];
        self.config.height = previous[1];
    }
    pub fn render(&mut self) -> std::result::Result<(), wgpu::SurfaceError> {
        self.render_with_fade(1.)
    }
    pub fn render_with_fade(&mut self, opacity: f32) -> std::result::Result<(), wgpu::SurfaceError> {
        self.world_mut().graphics.freeze_clock(opacity < 1.);
        let started = std::time::Instant::now();
        if profile::enabled() {
            let buffer_bytes: u64 = self
                .meshes
                .iter()
                .chain(
                    self.sectors
                        .values()
                        .flat_map(|sector| sector.meshes.iter()),
                )
                .chain(self.particle_meshes.values())
                .map(|mesh| mesh.vertices.size() + mesh.indices.size() + mesh.model_buffer.size())
                .sum();
            profile::event("render.resources", format!(
                "mesh_buffer_bytes={buffer_bytes};streamed_payload_bytes={};pending_reserved_bytes={};particle_textures={}",
                self.resident_bytes(None),
                self.pending_uploads.sectors.values().map(|sector| sector.bytes + sector.cpu_bytes).sum::<u64>(),
                self.particle_meshes.len(),
            ));
        }
        let uniform = CameraUniform {
            matrix: self
                .camera
                .relative_matrix(self.config.width as f32 / self.config.height as f32)
                .to_cols_array_2d(),
            eye: self.camera.eye().extend(1.0).to_array(),
            wind: [0.; 4],
            weather: [0.; 4],
        };
        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&uniform));
        let frame = {
            let _span = profile::span("render.surface_acquire");
            self.surface.get_current_texture()?
        };
        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let _span = profile::span("render.draw_encode");
            self.draw(&mut encoder, &view);
            if opacity < 1. {
                self.fade_gameplay(&mut encoder, &view, opacity);
            }
        }
        {
            let _span = profile::span("render.submit");
            self.queue.submit(Some(encoder.finish()));
        }
        {
            let _span = profile::span("render.present");
            frame.present();
        }
        self.frame_ms.set(started.elapsed().as_secs_f64() * 1000.);
        Ok(())
    }
    fn record_input(&self, directory: Option<&std::path::Path>, action: &str) {
        if let Some(directory) = directory {
            let result = (|| -> std::io::Result<()> {
                let mut file = fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(directory.join("input-events.log"))?;
                writeln!(
                    file,
                    "OS event: {action}; camera={:?}; matrix={:?}",
                    self.camera,
                    self.camera
                        .matrix(self.config.width as f32 / self.config.height as f32)
                        .to_cols_array()
                )
            })();
            if let Err(error) = result {
                eprintln!("input log: {error}");
            }
        }
    }
    /// Read one full frame without PNG compression or diagnostic files.
    pub fn capture_rgba(&self) -> Result<Vec<u8>> {
        // A screenshot key can arrive before the next requested redraw.
        // Upload the current camera so metadata and pixels describe the same state.
        let uniform = CameraUniform {
            matrix: self
                .camera
                .relative_matrix(self.config.width as f32 / self.config.height as f32)
                .to_cols_array_2d(),
            eye: self.camera.eye().extend(1.0).to_array(),
            wind: [0.; 4],
            weather: [0.; 4],
        };
        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&uniform));
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("capture"),
            size: wgpu::Extent3d {
                width: self.config.width,
                height: self.config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let stride = (self.config.width * 4).div_ceil(256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("capture readback"),
            size: stride as u64 * self.config.height as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.draw(&mut encoder, &texture.create_view(&Default::default()));
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::ImageCopyBuffer {
                buffer: &buffer,
                layout: wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: Some(self.config.height),
                },
            },
            texture.size(),
        );
        self.queue.submit(Some(encoder.finish()));
        let slice = buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        {
            let _span = profile::span("capture.explicit_gpu_wait");
            self.device.poll(wgpu::Maintain::Wait);
            rx.recv()??;
        }
        let data = slice.get_mapped_range();
        let mut rgba =
            Vec::with_capacity(self.config.width as usize * self.config.height as usize * 4);
        for row in data.chunks(stride as usize) {
            rgba.extend_from_slice(&row[..self.config.width as usize * 4]);
        }
        if matches!(
            self.config.format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        ) {
            for p in rgba.chunks_exact_mut(4) {
                p.swap(0, 2);
            }
        }
        drop(data);
        buffer.unmap();
        Ok(rgba)
    }
    pub fn capture(&self, directory: &std::path::Path, name: &str) -> Result<()> {
        let _capture = profile::span("capture.total");
        profile::event("capture.begin", name);
        let rgba = self.capture_rgba()?;
        image::save_buffer(
            directory.join(format!("{name}.png")),
            &rgba,
            self.config.width,
            self.config.height,
            image::ColorType::Rgba8,
        )?;
        let stats = self.draw_stats.get();
        fs::write(directory.join(format!("{name}-trees.txt")), format!(
            "Visible 3D crowns: {}\nClose crowns: {}\nBranch and leaf triangles: {}\n",
            stats.crowns, stats.close_crowns, stats.crown_triangles
        ))?;
        let (candidates, selected, end) = self.world().graphics.scenery_lights.get();
        fs::write(directory.join(format!("{name}-lighting.txt")), format!(
            "Scenery lights: {selected}/{candidates}\nBudgeted light fade end: {end:.1} m\nSettings: {:?}\n", self.graphics()
        ))?;
        fs::write(directory.join(format!("{name}-cover.txt")), self.world().graphics.cover.report())?;
        fs::write(directory.join(format!("{name}-civilian.txt")), format!("{:?}\n", self.civilian_light_stats()))?;
        let selected = self.active_world_scenes.as_ref().map(|ids| {
            let mut ids: Vec<_> = ids.iter().copied().collect();
            ids.sort_unstable();
            ids
        });
        fs::write(directory.join(format!("{name}-visibility.txt")), format!(
            "Selected original scenery IDs (None means unfiltered static viewer): {selected:?}\nResident streamed meshes admitted by scenery selection before frustum: {}\n",
            self.sectors.values().flat_map(|s| &s.meshes).filter(|m| world_scene_visible(m.world_scene, self.active_world_scenes.as_ref())).count()
        ))?;
        fs::write(directory.join(format!("{name}-render.txt")), format!("Resident meshes: {}\nVisible meshes: {}\nCulled streamed meshes: {}\nVisible triangles: {}\nOutcrop instances: {}\nOutcrop draws: {}\nOutcrop triangles: {}\nLast render CPU wall time including surface wait/submission: {:.3} ms\n",stats.resident,stats.visible,stats.resident-stats.visible,stats.triangles,stats.rock_instances,stats.rock_draws,stats.rock_triangles,self.frame_ms.get()))?;
        fs::write(directory.join(format!("{name}-streaming.txt")), format!("Resident streamed sectors: {}\nStreamed mesh count: {}\nStreamed GPU payload bytes (excluding allocation overhead): {}\nSector IDs: {:?}\nPending upload sectors: {}\nPending GPU plus CPU reserved bytes: {}\n", self.sectors.len(), self.sectors.values().map(|s| s.meshes.len()).sum::<usize>(), self.resident_bytes(None), self.sectors.keys().collect::<Vec<_>>(),self.pending_uploads.sectors.len(),self.pending_uploads.sectors.values().map(|s|s.bytes+s.cpu_bytes).sum::<u64>()))?;
        fs::write(directory.join(format!("{name}.txt")), format!("GPU: {}\nCapture: {}\nScripted captures exercise renderer/simulation code; they do not inject OS input or establish original-game equivalence.\nCamera: {:?}\nView-projection (column-major): {:?}\nMeshes: {}\nTriangles: {}\n", self.adapter, name, self.camera, self.camera.matrix(self.config.width as f32 / self.config.height as f32).to_cols_array(), self.meshes.len(), self.meshes.iter().map(|m| m.count as u64 / 3).sum::<u64>()))?;
        Ok(())
    }
}

/// Starts a real OS window. Left drag orbits; right/middle drag pans; wheel zooms;
/// arrows orbit; +/- zoom; R resets; Escape closes; F12 saves a screenshot.
/// `self_test` presents and captures five scripted camera states before exiting.
pub fn run(scene: Scene, options: Options) -> Result<()> {
    let (center, radius) = validate(&scene)?;
    Camera::configured(center, radius, &options)?;
    if options.width == 0 || options.height == 0 {
        return Err("window dimensions must be positive".into());
    }
    if options.self_test && options.capture_dir.is_none() {
        return Err("self_test requires capture_dir".into());
    }
    if let Some(path) = &options.capture_dir {
        fs::create_dir_all(path)?;
    }
    let event_loop = EventLoop::new()?;
    let window = Arc::new(
        WindowBuilder::new()
            .with_title(format!(
                "{} | Drag: orbit · Right drag: pan · Wheel: zoom · R: reset",
                options.title
            ))
            .with_inner_size(PhysicalSize::new(options.width, options.height))
            .build(&event_loop)?,
    );
    let mut renderer = pollster::block_on(Renderer::new(window.clone(), scene, &options))?;
    println!("GPU: {}", renderer.adapter);
    let errors = Arc::new(Mutex::new(None::<String>));
    let final_errors = errors.clone();
    let mut left = false;
    let mut pan = false;
    let mut cursor = None::<(f64, f64)>;
    let mut frames = 0u32;
    let mut capture_number = 0u32;
    event_loop.run(move |event, target| {
        target.set_control_flow(ControlFlow::Wait);
        match event {
            Event::WindowEvent { window_id, event } if window_id == window.id() => match event {
                WindowEvent::CloseRequested => target.exit(),
                WindowEvent::Resized(size) => {
                    renderer.resize(size);
                    window.request_redraw();
                }
                WindowEvent::MouseInput { state, button, .. } => {
                    if button == MouseButton::Left {
                        left = state == ElementState::Pressed;
                    }
                    if button == MouseButton::Right || button == MouseButton::Middle {
                        pan = state == ElementState::Pressed;
                    }
                }
                WindowEvent::CursorMoved { position, .. } => {
                    if let Some((x, y)) = cursor {
                        let dx = (position.x - x) as f32;
                        let dy = (position.y - y) as f32;
                        if left {
                            renderer.camera.orbit(dx, dy);
                        }
                        if pan {
                            renderer.camera.pan(dx, dy);
                        }
                        if left || pan {
                            renderer.record_input(
                                options.capture_dir.as_deref(),
                                if pan { "mouse-pan" } else { "mouse-orbit" },
                            );
                            window.request_redraw();
                        }
                    }
                    cursor = Some((position.x, position.y));
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    renderer.camera.zoom(match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(p) => p.y as f32 / 50.0,
                    });
                    renderer.record_input(options.capture_dir.as_deref(), "wheel-zoom");
                    window.request_redraw();
                }
                WindowEvent::Focused(false) => {
                    left = false;
                    pan = false;
                    cursor = None;
                }
                WindowEvent::KeyboardInput { event, .. }
                    if event.state == ElementState::Pressed =>
                {
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::Escape) => target.exit(),
                        PhysicalKey::Code(KeyCode::KeyR) => {
                            renderer.camera = renderer.initial.clone()
                        }
                        PhysicalKey::Code(KeyCode::ArrowLeft) => renderer.camera.orbit(-12.0, 0.0),
                        PhysicalKey::Code(KeyCode::ArrowRight) => renderer.camera.orbit(12.0, 0.0),
                        PhysicalKey::Code(KeyCode::ArrowUp) => renderer.camera.orbit(0.0, -12.0),
                        PhysicalKey::Code(KeyCode::ArrowDown) => renderer.camera.orbit(0.0, 12.0),
                        PhysicalKey::Code(KeyCode::KeyA) => renderer.camera.pan(-12.0, 0.0),
                        PhysicalKey::Code(KeyCode::KeyD) => renderer.camera.pan(12.0, 0.0),
                        PhysicalKey::Code(KeyCode::KeyW) => renderer.camera.pan(0.0, -12.0),
                        PhysicalKey::Code(KeyCode::KeyS) => renderer.camera.pan(0.0, 12.0),
                        PhysicalKey::Code(KeyCode::Equal | KeyCode::NumpadAdd) => {
                            renderer.camera.zoom(1.0)
                        }
                        PhysicalKey::Code(KeyCode::Minus | KeyCode::NumpadSubtract) => {
                            renderer.camera.zoom(-1.0)
                        }
                        PhysicalKey::Code(KeyCode::F12 | KeyCode::KeyP) => {
                            if let Some(path) = &options.capture_dir {
                                capture_number += 1;
                                if let Err(e) =
                                    renderer.capture(path, &format!("manual-{capture_number:03}"))
                                {
                                    eprintln!("capture: {e}");
                                }
                            }
                        }
                        _ => {}
                    }
                    renderer.record_input(
                        options.capture_dir.as_deref(),
                        &format!("key-{:?}", event.physical_key),
                    );
                    window.request_redraw();
                }
                WindowEvent::RedrawRequested => {
                    let label = if options.self_test {
                        match frames {
                            0 => Some("01-initial"),
                            1 => {
                                renderer.camera.orbit(100.0, -15.0);
                                Some("02-orbit")
                            }
                            2 => {
                                renderer.camera.zoom(1.6);
                                Some("03-zoom")
                            }
                            3 => {
                                renderer.camera.pan(40.0, 20.0);
                                Some("04-pan")
                            }
                            4 => {
                                renderer.camera = renderer.initial.clone();
                                Some("05-reset")
                            }
                            _ => None,
                        }
                    } else {
                        None
                    };
                    match renderer.render() {
                        Ok(()) => {
                            if let Some(label) = label {
                                if let Err(e) = renderer.capture(
                                    options
                                        .capture_dir
                                        .as_ref()
                                        .expect("validated capture directory"),
                                    label,
                                ) {
                                    *errors.lock().expect("error lock") = Some(e.to_string());
                                    target.exit();
                                }
                            }
                            frames += 1;
                            if options.self_test {
                                if frames >= 5 {
                                    target.exit();
                                } else {
                                    window.request_redraw();
                                }
                            }
                        }
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            renderer.resize(window.inner_size());
                            window.request_redraw();
                        }
                        Err(wgpu::SurfaceError::OutOfMemory) => {
                            *errors.lock().expect("error lock") = Some("GPU out of memory".into());
                            target.exit();
                        }
                        Err(wgpu::SurfaceError::Timeout) => {
                            window.request_redraw();
                        }
                    }
                }
                _ => {}
            },
            Event::Resumed => window.request_redraw(),
            _ => {}
        }
    })?;
    if let Some(error) = final_errors.lock().expect("error lock").take() {
        return Err(error.into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relative_projection_preserves_panel_depth_order_at_city_coordinates() {
        let mut camera = Camera::new(Vec3::new(373., 167., -2468.), 3.);
        camera.distance = 3.;
        camera.limits.near = 0.05;
        camera.limits.far = 1500.;
        for yaw in [0., 0.54, 1.8, 3.14, 4.5] {
            camera.yaw = yaw;
            let offset = camera.target - camera.eye();
            let vp = camera.relative_matrix(16. / 9.);
            let depth = |p: Vec3| {
                let clip = vp * p.extend(1.);
                clip.z / clip.w
            };
            assert!(depth(offset - offset.normalize() * 0.0005) < depth(offset));
            let clip = camera.matrix(16. / 9.) * camera.target.extend(1.);
            assert!((depth(offset) - clip.z / clip.w).abs() < 0.0002);
        }
    }

    #[test]
    fn orbit_pan_zoom_reset_are_finite_and_bounded() {
        let initial = Camera::new(Vec3::ZERO, 3.0);
        let mut c = initial.clone();
        let base = c.matrix(1.6);
        c.orbit(100.0, -20.0);
        assert_ne!(base, c.matrix(1.6));
        let distance = c.distance;
        c.zoom(2.0);
        assert!(c.distance < distance);
        c.pan(25.0, 20.0);
        assert_ne!(c.target, initial.target);
        c.orbit(0.0, 1e9);
        c.zoom(1e9);
        assert!(c.matrix(1.6).is_finite());
        assert!(c.distance >= c.limits.min_distance);
        c = initial;
        assert_eq!(base, c.matrix(1.6));
    }
    #[test]
    fn sector_camera_can_inspect_at_road_level_without_changing_m1_defaults() {
        let center = Vec3::new(330.0, 170.0, -2470.0);
        let default = Camera::configured(center, 150.0, &Options::default()).unwrap();
        assert_eq!(default.distance, 412.5);
        assert_eq!(default.limits.near, 0.75);
        let options = Options {
            initial_camera: Some(CameraPose {
                target: [330.0, 171.5, -2470.0],
                yaw: 0.5,
                pitch: 0.02,
                distance: 3.0,
            }),
            camera_limits: Some(CameraLimits {
                near: 0.05,
                far: 1500.0,
                min_distance: 0.1,
                max_distance: 2000.0,
            }),
            ..Options::default()
        };
        let mut camera = Camera::configured(center, 150.0, &options).unwrap();
        assert!(camera.matrix(1.6).is_finite());
        assert_eq!(camera.distance, 3.0);
        camera.zoom(1e9);
        assert_eq!(camera.distance, 0.1);
        camera.zoom(-1e9);
        assert_eq!(camera.distance, 2000.0);
    }
    #[test]
    fn invalid_camera_settings_are_rejected_before_gpu_use() {
        for limits in [
            CameraLimits {
                near: 0.0,
                far: 100.0,
                min_distance: 1.0,
                max_distance: 10.0,
            },
            CameraLimits {
                near: 1.0,
                far: 1.0,
                min_distance: 1.0,
                max_distance: 10.0,
            },
            CameraLimits {
                near: 0.1,
                far: f32::NAN,
                min_distance: 1.0,
                max_distance: 10.0,
            },
            CameraLimits {
                near: 0.1,
                far: 100.0,
                min_distance: 10.0,
                max_distance: 1.0,
            },
        ] {
            let options = Options {
                camera_limits: Some(limits),
                ..Options::default()
            };
            assert!(Camera::configured(Vec3::ZERO, 3.0, &options).is_err());
        }
        for (target, pitch, distance) in [
            ([f32::INFINITY, 0.0, 0.0], 0.0, 1.0),
            ([0.0; 3], 1.57, 1.0),
            ([0.0; 3], 0.0, 0.0),
        ] {
            let options = Options {
                initial_camera: Some(CameraPose {
                    target,
                    yaw: 0.0,
                    pitch,
                    distance,
                }),
                ..Options::default()
            };
            assert!(Camera::configured(Vec3::ZERO, 3.0, &options).is_err());
        }
    }
    #[test]
    fn invalid_scenes_are_rejected_before_gpu_use() {
        assert!(validate(&Scene { meshes: vec![] }).is_err());
        let mesh = Mesh {
            environment: None,
            name: "bounds-test".into(),
            vertices: vec![Vertex {
                position: [0.0; 3],
                normal: [0.0, 1.0, 0.0],
                uv: [0.0; 2],
                color: [1.0; 4],
            }],
            indices: vec![0, 0, 1],
            texture: Texture {
                width: 1,
                height: 1,
                rgba: vec![255; 4].into(),
            },
            tint: [1.0; 4],
            transparent: false,
        };
        assert!(validate(&Scene {
            meshes: vec![mesh.clone()]
        })
        .is_err());
        let mut colored = mesh;
        colored.indices = vec![0, 0, 0];
        assert!(validate(&Scene {
            meshes: vec![colored.clone()]
        })
        .is_ok());
        colored.vertices[0].color[2] = f32::NAN;
        assert!(validate(&Scene {
            meshes: vec![colored]
        })
        .is_err());
    }
}
/// Driving controls. Positive steering is left; the simulation defines brake/reverse policy.
#[derive(Clone, Copy, Debug, Default)]
pub struct DrivingInput {
    pub throttle: f32,
    pub brake: f32,
    pub steering: f32,
    pub handbrake: bool,
    /// Held while requesting a shot from an installed nitrous tank.
    pub nitrous: bool,
    /// Held chase-camera controls. Positive lateral input looks to the car's left.
    pub look_side: i8,
    pub look_back: bool,
    /// One physical shift press consumed by this fixed tick: +1 up (E), -1 down (Q),
    /// or 0. This is an action, not a held control; catch-up ticks do not repeat it.
    pub shift_delta: i8,
}
#[derive(Clone, Debug)]
pub struct MeshTransform {
    pub mesh_index: usize,
    /// Affine column-major matrix, applied to the uploaded mesh's vertices.
    pub matrix: [[f32; 4]; 4],
}

/// Pooled meshes are drawn only when a driving frame supplies a transform.
pub const TRAFFIC_SLOT_PREFIX: &str = "population-slot/";

/// Controls sampled on the simulation tick. Solar activation belongs to the
/// renderer so paused editor views also follow changes of hour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CivilianLights {
    pub brake: f32,
    pub reverse: bool,
    /// -1 left, 1 right, 0 dark (including the dark phase of a flash).
    pub signal: i8,
    pub damaged_left: bool,
    pub tunnel: f32,
}

#[derive(Clone, Debug)]
pub struct DrivingFrame {
    /// Translation during chase. Cinematic and classic views leave this disabled.
    pub camera_motion: Option<ChaseMotion>,
    /// Ranges index the submitted transform list, independent of GPU mesh ordering.
    pub brakes: Vec<(std::ops::Range<usize>, f32)>,
    pub civilian_lights: Vec<(std::ops::Range<usize>, CivilianLights)>,
    pub mesh_transforms: Vec<MeshTransform>,
    pub camera_eye: [f32; 3],
    pub camera_target: [f32; 3],
    /// Vertical projection angle supplied by the chase-camera controller.
    pub camera_vertical_fov_degrees: f32,
    pub camera_up: [f32; 3],
    pub camera_native_fov_turns: Option<u16>,
    /// Verified WidescreenFix Scaling1 projection used by the supplied recording.
    pub camera_recording_fov: bool,
    pub speed_kmh: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct ChaseMotion {
    pub anchor: Vec3,
    pub velocity: Vec3,
}
/// Physics lives in the caller. The renderer supplies bounded 120 Hz steps.
pub trait Driver: 'static {
    fn weather_audio(&mut self, _sample: weather::WeatherSample) {}
    fn reset(&mut self);
    fn step(&mut self, input: DrivingInput, dt: f32);
    fn frame(&self) -> DrivingFrame;
    /// Contiguous, car-local meshes of the current player in the initial scene.
    fn player_meshes(&self) -> std::ops::Range<usize> {
        0..0
    }
    fn player_name(&self) -> &'static str {
        "PLAYER VEHICLE"
    }
    /// The gameplay assembly raises the sprung parts to the full-droop reference.
    fn player_suspension_rest(&self) -> f32 {
        0.
    }
    fn career(&self) -> Option<menu::Career> {
        None
    }
    /// Visual controllers receive one admitted presentation delta independently
    /// of the number of fixed physics ticks. Offline fixtures may remain fixed.
    fn presentation_started(&mut self) {}
    /// Switch between the selected classic chase profile and Modern Chase.
    fn toggle_chase_camera(&mut self) {}
    /// Audio/lifecycle notification only. It must not advance vehicle physics.
    fn presentation_paused(&mut self, _paused: bool) {}
    fn update_visuals(&mut self, _dt: f32) {}
    /// The unconsumed fraction of a fixed step samples the two latest poses.
    fn present_interpolated(&mut self, dt: f32, _fraction: f32) {
        self.update_visuals(dt);
    }
    /// Installed original artwork and recovered package layout, uploaded once.
    fn hud_assets(&self) -> Option<hud::HudAssets> {
        None
    }
    /// Actual simulated drivetrain state; no HUD state feeds back into physics.
    fn hud_frame(&self) -> hud::HudState {
        hud::HudState::default()
    }
    /// Sector updates are consumed on the render thread. Initial mesh indices remain stable.
    fn sectors_ready(&mut self, _ids: &[u32]) {}
    /// Presentation feedback for original visibility-dependent effect retirement.
    fn rendered_props(&mut self, _instances: &[(u32, usize)]) {}
    /// Pose/visibility restoration after upload acknowledgement, before drawing.
    fn residency_scene_updates(&self) -> Vec<SceneUpdate> {
        Vec::new()
    }
    fn take_scene_updates(&mut self) -> Vec<SceneUpdate> {
        Vec::new()
    }
    /// One line of caller-defined telemetry; written alongside driving captures.
    fn telemetry(&self) -> String {
        String::new()
    }
    /// Short driving feedback shown in the window title.
    fn status(&self) -> &'static str {
        ""
    }
}

/// Capture explicitly supplied simulated poses with the same world/HUD passes
/// as gameplay. Diagnostic fixtures are owned and labeled by the caller.
pub fn capture_driving_frames(
    scene: Scene,
    options: Options,
    frames: Vec<(String, DrivingFrame, hud::HudState)>,
    assets: Option<hud::HudAssets>,
) -> Result<()> {
    capture_driving_frames_with_particles(
        scene,
        options,
        frames
            .into_iter()
            .map(|(label, frame, hud)| ParticleCaptureFrame {
                label,
                frame,
                hud,
                particles: Vec::new(),
                hidden_meshes: Vec::new(),
            })
            .collect(),
        assets,
    )
}

/// Capture-only visibility is explicit; singular transform matrices are invalid.
pub struct ParticleCaptureFrame {
    pub label: String,
    pub frame: DrivingFrame,
    pub hud: hud::HudState,
    pub particles: Vec<ParticleBatch>,
    pub hidden_meshes: Vec<usize>,
}
/// Snapshot the original particle batches through the same unlit material pass.
pub fn capture_driving_frames_with_particles(
    scene: Scene,
    options: Options,
    frames: Vec<ParticleCaptureFrame>,
    assets: Option<hud::HudAssets>,
) -> Result<()> {
    let directory = options
        .capture_dir
        .as_ref()
        .ok_or("snapshot capture requires capture_dir")?;
    fs::create_dir_all(directory)?;
    let event_loop = EventLoop::new()?;
    let window = Arc::new(
        WindowBuilder::new()
            .with_title(&options.title)
            .with_visible(false)
            .with_inner_size(PhysicalSize::new(options.width, options.height))
            .build(&event_loop)?,
    );
    let mut renderer = pollster::block_on(Renderer::new(window, scene, &options))?;
    renderer.camera.vertical_fov_degrees = 50.;
    if let Some(assets) = assets {
        renderer.hud = Some(hud::HudRenderer::new(
            &renderer.device,
            &renderer.queue,
            renderer.config.format,
            assets,
        )?);
    }
    for ParticleCaptureFrame {
        label,
        frame,
        hud,
        particles,
        hidden_meshes,
    } in frames
    {
        if label.is_empty()
            || !label
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        {
            return Err(
                "capture label must contain only ASCII letters, digits, dash or underscore".into(),
            );
        }
        renderer.driving_frame(&frame)?;
        for mesh in &mut renderer.meshes {
            mesh.prop_visible = true;
        }
        for index in hidden_meshes {
            renderer
                .meshes
                .get_mut(index)
                .ok_or("capture hidden mesh index out of bounds")?
                .prop_visible = false;
        }
        renderer.update_particles(particles)?;
        renderer.hud_frame(hud);
        renderer.capture(directory, &label)?;
    }
    Ok(())
}

/// Capture caller-selected diagnostic checkpoints through one persistent renderer.
/// Only completed GPU uploads acknowledge residency. Selection may reposition a
/// diagnostic vehicle. ROCKPORT_DRIVE_FRAMES optionally drives from each checkpoint.
pub fn capture_streaming_driver<D: Driver>(
    scene: Scene,
    options: Options,
    mut driver: D,
    labels: Vec<String>,
    mut select: impl FnMut(&mut D, usize) -> Result<()>,
    ready: impl Fn(&D) -> bool,
) -> Result<()> {
    let directory = options
        .capture_dir
        .as_ref()
        .ok_or("streaming capture requires capture_dir")?;
    for label in &labels {
        if label.is_empty()
            || !label
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        {
            return Err(
                "capture label must contain only ASCII letters, digits, dash or underscore".into(),
            );
        }
    }
    fs::create_dir_all(directory)?;
    let mut telemetry = fs::File::create(directory.join("driving-streaming-telemetry.log"))?;
    writeln!(telemetry, "Diagnostic checkpoint selection; one persistent GPU renderer. Residency is acknowledged only after actual GPU uploads. Checkpoints are not continuous-driving evidence.")?;
    let event_loop = EventLoop::new()?;
    let window = Arc::new(
        WindowBuilder::new()
            .with_title(&options.title)
            .with_visible(false)
            .with_inner_size(PhysicalSize::new(options.width, options.height))
            .build(&event_loop)?,
    );
    let mut renderer = pollster::block_on(Renderer::new(window, scene, &options))?;
    renderer.camera.vertical_fov_degrees = 50.;
    if let Ok(hour) = std::env::var("ROCKPORT_CAPTURE_HOUR") {
        let quality = match std::env::var("ROCKPORT_CAPTURE_QUALITY").as_deref() {
            Ok("low") => graphics::Quality::Low,
            Ok("high") => graphics::Quality::High,
            _ => graphics::Quality::Balanced,
        };
        renderer.set_graphics(graphics::GraphicsSettings {
            hour: hour.parse()?,
            sun_offset_degrees: std::env::var("ROCKPORT_CAPTURE_SUN_OFFSET")
                .unwrap_or_else(|_| "0".into()).parse()?,
            wetness: std::env::var("ROCKPORT_CAPTURE_WETNESS").unwrap_or_else(|_| "0".into()).parse()?,
            cycle_minutes: 0.,
            quality,
            ..Default::default()
        });
    }
    if let Some(assets) = driver.hud_assets() {
        renderer.hud = Some(hud::HudRenderer::new(
            &renderer.device,
            &renderer.queue,
            renderer.config.format,
            assets,
        )?);
    }
    driver.presentation_started();
    let mut asset_errors = Vec::new();
    for (index, label) in labels.iter().enumerate() {
        select(&mut driver, index)?;
        let start = std::time::Instant::now();
        loop {
            renderer.scene_updates(driver.take_scene_updates())?;
            let completed = renderer.pump_stream_uploads()?;
            if !completed.is_empty() {
                driver.sectors_ready(&completed);
                renderer.scene_updates(driver.residency_scene_updates())?;
            }
            if ready(&driver) && renderer.pending_uploads.front().is_none() {
                break;
            }
            if start.elapsed() >= std::time::Duration::from_secs(90) {
                writeln!(telemetry, "{label}\ttimeout\t{}", driver.telemetry())?;
                telemetry.flush()?;
                return Err(format!(
                    "streaming capture {label} did not become ready within 90 seconds"
                )
                .into());
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let ready_ms = start.elapsed().as_secs_f64() * 1000.;
        driver.update_visuals(1. / 120.);
        renderer.driving_frame(&driver.frame())?;
        renderer.hud_frame(driver.hud_frame());
        // A static inspection pose changes only the camera. Retain the driver's
        // sector selection and time for repeatable before/after measurements.
        let inspection = std::env::var("ROCKPORT_CAPTURE_VIEW").ok();
        if let Some(view) = &inspection {
            let values = view.split_whitespace().map(str::parse::<f32>)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let [x, y, z, tx, ty, tz] = values[..] else {
                return Err("ROCKPORT_CAPTURE_VIEW requires eye XYZ and target XYZ".into());
            };
            let fov = renderer.camera.native_fov_turns;
            let recording = renderer.camera.recording_fov;
            renderer.set_free_camera([x,y,z], [tx,ty,tz]);
            if recording && std::env::var_os("ROCKPORT_RECORDING_FOV").is_some() {
                renderer.camera.native_fov_turns = fov;
                renderer.camera.recording_fov = true;
            }
            renderer.hud = None;
        }
        renderer.capture(directory, label)?;
        if std::env::var_os("ROCKPORT_COMPARE_GRADING").is_some() {
            renderer.compare_grading(directory, label)?;
        }
        if std::env::var_os("ROCKPORT_GRAPHICS_BENCH").is_some() {
            let inspect = std::env::var_os("ROCKPORT_INSPECT_CAR").is_some();
            if !inspect || index == 0 {
                renderer.benchmark_view(directory, label)?;
            }
            if inspection.is_none() {
                let camera = renderer.camera.clone();
                renderer.inspect_view(directory, label, &driver.frame(), inspect)?;
                renderer.camera = camera;
            }
        }
        let state = driver.telemetry();
        fs::write(directory.join(format!("{label}-vehicle.txt")), &state)?;
        if let Ok(frames) = std::env::var("ROCKPORT_DRIVE_FRAMES") {
            renderer.capture_approach(directory, label, &mut driver, frames.parse()?)?;
        }
        let status = driver.status();
        writeln!(
            telemetry,
            "{label}\tready_ms={ready_ms:.3}\tstatus={status}\t{state}"
        )?;
        telemetry.flush()?;
        // Keep later geographic/revisit evidence even after a quarantined asset
        // fails. The diagnostic still returns failure; sticky status is logged.
        if status.to_ascii_lowercase().contains("asset error") {
            asset_errors.push(format!("{label}: {status}"));
        }
    }
    if asset_errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "streaming capture asset errors: {}",
            asset_errors.join("; ")
        )
        .into())
    }
}

pub fn validate_driving_frame(frame: &DrivingFrame, mesh_count: usize) -> Result<()> {
    let eye = Vec3::from(frame.camera_eye);
    let target = Vec3::from(frame.camera_target);
    let up = Vec3::from(frame.camera_up);
    let direction = eye - target;
    if !eye.is_finite()
        || !target.is_finite()
        || !direction.length_squared().is_finite()
        || direction.length_squared() < 1e-8
        || !up.is_finite()
        || direction.cross(up).length_squared() < 1e-8
        || !frame.speed_kmh.is_finite()
        || !frame.camera_vertical_fov_degrees.is_finite()
        || frame.camera_vertical_fov_degrees <= 0.
        || frame.camera_vertical_fov_degrees >= 180.
        || frame
            .camera_native_fov_turns
            .is_some_and(|f| f == 0 || f >= 32768)
        || (frame.camera_recording_fov && frame.camera_native_fov_turns.is_none())
    {
        return Err("driving frame has an invalid camera or speed".into());
    }
    if frame.civilian_lights.iter().any(|(indices, s)| {
        indices.start >= indices.end
            || indices.end > frame.mesh_transforms.len()
            || !(0.0..=1.0).contains(&s.brake)
            || !(0.0..=1.0).contains(&s.tunnel)
            || !(-1..=1).contains(&s.signal)
    }) || frame.brakes.iter().any(|(indices, pedal)| {
        indices.start > indices.end
            || indices.end > frame.mesh_transforms.len()
            || !(0.0..=1.0).contains(pedal)
    }) {
        return Err("invalid vehicle light controls".into());
    }
    let mut used = std::collections::HashSet::new();
    for transform in &frame.mesh_transforms {
        let m = Mat4::from_cols_array_2d(&transform.matrix);
        if transform.mesh_index >= mesh_count
            || !used.insert(transform.mesh_index)
            || !m.is_finite()
            || m.determinant().abs() < 1e-8
            || !m.inverse().is_finite()
            || m.x_axis.w != 0.0
            || m.y_axis.w != 0.0
            || m.z_axis.w != 0.0
            || m.w_axis.w != 1.0
        {
            return Err(
                "driving frame has an invalid, duplicate, singular or non-affine mesh transform"
                    .into(),
            );
        }
    }
    Ok(())
}
impl Renderer {
    pub fn hud_frame(&mut self, state: hud::HudState) {
        if let Some(hud) = &mut self.hud {
            hud.update(&self.queue, [self.config.width, self.config.height], state);
        }
    }
    pub fn driving_frame(&mut self, frame: &DrivingFrame) -> Result<()> {
        validate_driving_frame(frame, self.meshes.len())?;
        for mesh in self.meshes.iter_mut().filter(|mesh| mesh.traffic_slot && mesh.prop_visible) {
            mesh.prop_visible = false;
        }
        let mut previous_uniform: Option<ModelUniform> = None;
        for (index, transform) in frame.mesh_transforms.iter().enumerate() {
            let m = &mut self.meshes[transform.mesh_index];
            if m.traffic_slot {
                m.prop_visible = true;
            }
            let matrix = Mat4::from_cols_array_2d(&transform.matrix);
            if let Some(optics) = &mut m.optics {
                optics.state = frame.civilian_lights.iter()
                    .find(|(range, _)| range.contains(&index))
                    .map(|(_, lights)| *lights);
            }
            let brake = if m.surface == Surface::Tail {
                frame.brakes.iter()
                    .find(|(range, _)| range.contains(&index))
                    .map_or(0., |(_, value)| *value)
            } else {
                0.
            };
            if m.model_matrix == matrix && m.brake == brake {
                continue;
            }
            m.brake = brake;
            let signals = m.optics.as_ref().map_or([brake, 0., 0., 0.], |o| o.signals.get());
            if previous_uniform.as_ref().is_none_or(|uniform| {
                uniform.matrix != transform.matrix || uniform.signals != signals
            }) {
                previous_uniform = Some(ModelUniform {
                    signals,
                    matrix: transform.matrix,
                    normal: matrix.inverse().transpose().to_cols_array_2d(),
                });
            }
            self.queue
                .write_buffer(&m.model_buffer, 0, bytemuck::bytes_of(previous_uniform.as_ref().unwrap()));
            m.model_matrix = matrix;
        }
        let delta = Vec3::from(frame.camera_eye) - Vec3::from(frame.camera_target);
        self.camera.target = frame.camera_target.into();
        self.camera.distance = delta.length();
        self.camera.yaw = delta.x.atan2(delta.z);
        self.camera.pitch = (delta.y / self.camera.distance).asin();
        self.camera.vertical_fov_degrees = frame.camera_vertical_fov_degrees;
        self.camera.up = frame.camera_up.into();
        self.camera.native_fov_turns = frame.camera_native_fov_turns;
        self.camera.recording_fov = frame.camera_recording_fov;
        self.camera.motion = frame.camera_motion;
        self.world().graphics.rain.track(frame);
        Ok(())
    }
}

#[derive(Default)]
struct HeldDrivingKeys {
    held: std::collections::HashSet<KeyCode>,
    shifts: VecDeque<i8>,
}
impl HeldDrivingKeys {
    fn key_event(&mut self, code: KeyCode, state: ElementState, repeat: bool) {
        if state == ElementState::Pressed {
            let initial_press = self.held.insert(code);
            if initial_press && !repeat {
                match code {
                    KeyCode::KeyE => self.shifts.push_back(1),
                    KeyCode::KeyQ => self.shifts.push_back(-1),
                    _ => {}
                }
            }
        } else {
            self.held.remove(&code);
        }
    }
    fn clear(&mut self) {
        self.held.clear();
        self.shifts.clear();
    }
    fn input(&mut self) -> DrivingInput {
        let held = |a, b| self.held.contains(&a) || self.held.contains(&b);
        DrivingInput {
            throttle: held(KeyCode::KeyW, KeyCode::ArrowUp) as u8 as f32,
            brake: held(KeyCode::KeyS, KeyCode::ArrowDown) as u8 as f32,
            steering: held(KeyCode::KeyA, KeyCode::ArrowLeft) as u8 as f32
                - held(KeyCode::KeyD, KeyCode::ArrowRight) as u8 as f32,
            handbrake: self.held.contains(&KeyCode::Space),
            nitrous: self.held.contains(&KeyCode::ShiftLeft),
            look_side: i8::from(self.held.contains(&KeyCode::KeyJ))
                - i8::from(self.held.contains(&KeyCode::KeyL)),
            look_back: self.held.contains(&KeyCode::KeyK),
            shift_delta: self.shifts.pop_front().unwrap_or(0),
        }
    }
}
/// Deterministic smoke-test controls. These are test inputs, not original-game evidence.
fn scripted_input(step: u64) -> DrivingInput {
    let mut input = DrivingInput::default();
    match step {
        0..=359 => input.throttle = 1.0,
        360..=599 => input.brake = 1.0,
        600..=959 => {
            input.throttle = 0.7;
            input.steering = 0.6;
        }
        960..=1199 => input.handbrake = true,
        1200..=1559 => input.brake = 1.0,
        _ => {}
    }
    input
}

/// Admit at most twelve 120 Hz steps after an event-loop delay. Discarded wall
/// time is telemetry, never a larger physics timestep or an unbounded catch-up.
fn bounded_frame_time(elapsed: f64) -> (f64, f64) {
    let admitted = elapsed.clamp(0.0, 0.1);
    (admitted, (elapsed - admitted).max(0.0))
}

/// Run a simulation with WASD/arrows, Q/E shifts, Space handbrake, R reset, F12/P capture and Esc quit.
/// Focus loss clears held keys and queued shifts and pauses simulation. Scripted mode ignores focus and runs
/// 13 seconds of deterministic controls followed by reset, recording captures and telemetry.
pub fn run_driving<D: Driver>(
    scene: Scene,
    options: Options,
    mut driver: D,
    scripted: bool,
) -> Result<()> {
    let (center, radius) = validate(&scene)?;
    Camera::configured(center, radius, &options)?;
    if options.width == 0 || options.height == 0 {
        return Err("window dimensions must be positive".into());
    }
    if scripted && options.capture_dir.is_none() {
        return Err("scripted driving requires capture_dir".into());
    }
    validate_driving_frame(&driver.frame(), scene.meshes.len())?;
    driver.presentation_started();
    if let Some(path) = &options.capture_dir {
        fs::create_dir_all(path)?;
    }
    let mut telemetry = options
        .capture_dir
        .as_ref()
        .map(|p| fs::File::create(p.join("driving-telemetry.log")))
        .transpose()?;
    if let Some(log) = &mut telemetry {
        writeln!(log,"Independent Rust simulation. Scripted inputs are not OS input or evidence of native physics equivalence.")?;
    }
    let event_loop = EventLoop::new()?;
    let window = Arc::new(
        WindowBuilder::new()
            .with_title(&options.title)
            .with_inner_size(PhysicalSize::new(options.width, options.height))
            .build(&event_loop)?,
    );
    let mut renderer = pollster::block_on(Renderer::new(window.clone(), scene, &options))?;
    println!("GPU: {}", renderer.adapter);
    // Driving profile fitted to the supplied 16:9 reference. Keep M1/M2 at 45°.
    renderer.camera.vertical_fov_degrees = 50.;
    if let Some(assets) = driver.hud_assets() {
        renderer.hud = Some(hud::HudRenderer::new(
            &renderer.device,
            &renderer.queue,
            renderer.config.format,
            assets,
        )?);
    }
    renderer.scene_updates(driver.take_scene_updates())?;
    {
        let _span = profile::span("startup.drain_stream_uploads");
        while renderer.pending_uploads.front().is_some() {
            let completed = renderer.pump_stream_uploads()?;
            if !completed.is_empty() {
                driver.sectors_ready(&completed);
                renderer.scene_updates(driver.residency_scene_updates())?;
            }
        }
    }
    renderer.driving_frame(&driver.frame())?;
    renderer.hud_frame(driver.hud_frame());
    let errors = Arc::new(Mutex::new(None::<String>));
    let final_errors = errors.clone();
    let mut held = HeldDrivingKeys::default();
    let mut focused = window.has_focus();
    let mut visible = true;
    let mut last = std::time::Instant::now();
    let mut accumulator = 0.0f64;
    let mut step = 0u64;
    let mut captures = 0u32;
    let mut first_frame = true;
    let profile_frames = std::env::var("NFS_MW_PROFILE_FRAMES")
        .ok()
        .and_then(|v| v.parse::<u64>().ok());
    let profile_input = std::env::var("NFS_MW_PROFILE_INPUT").ok();
    driver.presentation_paused(!(scripted || profile_input.is_some() || focused && visible));
    let mut frame_number = 0u64;
    const DT: f64 = 1.0 / 120.0;
    event_loop.run(move |event,target| {
        target.set_control_flow(if (focused && visible) || scripted || profile_input.is_some() { ControlFlow::Poll } else { ControlFlow::Wait });
        let result = (|| -> Result<()> {
            match event {
                Event::WindowEvent {window_id,event} if window_id == window.id() => match event {
                    WindowEvent::CloseRequested => target.exit(),
                    WindowEvent::Resized(size) => { visible = size.width > 0 && size.height > 0; renderer.resize(size); driver.presentation_paused(!(scripted || profile_input.is_some() || focused && visible)); last=std::time::Instant::now(); accumulator=0.0; window.request_redraw(); }
                    WindowEvent::Focused(value) => { focused=value; held.clear(); driver.presentation_paused(!(scripted || profile_input.is_some() || focused && visible)); accumulator=0.0; last=std::time::Instant::now(); window.request_redraw(); }
                    WindowEvent::KeyboardInput {event,..} => if let PhysicalKey::Code(code)=event.physical_key {
                        held.key_event(code,event.state,event.repeat);
                        if event.state == ElementState::Pressed && !event.repeat {
                            match code {
                                KeyCode::Escape => target.exit(),
                                KeyCode::KeyR => { driver.reset(); held.clear(); accumulator=0.0; last=std::time::Instant::now(); renderer.scene_updates(driver.take_scene_updates())?; renderer.driving_frame(&driver.frame())?; renderer.hud_frame(driver.hud_frame()); }
                                KeyCode::F12 | KeyCode::KeyP => if let Some(path)=&options.capture_dir { captures+=1; let label=format!("manual-{captures:03}"); renderer.scene_updates(driver.take_scene_updates())?; renderer.driving_frame(&driver.frame())?; renderer.hud_frame(driver.hud_frame()); renderer.capture(path,&label)?; fs::write(path.join(format!("{label}-vehicle.txt")),driver.telemetry())?; },
                                _ => {},
                            }
                        }
                    },
                    WindowEvent::RedrawRequested => {
                        let now=std::time::Instant::now();
                        let gap_ms=(now-last).as_secs_f64()*1000.0;
                        let mut dropped_ms=0.0;
                        if !first_frame {
                            if scripted { accumulator=DT*4.0; }
                            else if (focused && visible) || profile_input.is_some() { let (admitted,dropped)=bounded_frame_time((now-last).as_secs_f64()); dropped_ms=dropped*1000.0; accumulator+=admitted; }
                        }
                        last=now;
                        let mut steps=0;
                        let physics_span=profile::span("frame.physics");
                        while accumulator+1e-10>=DT && steps<12 {
                            let input=if scripted || profile_input.as_deref()==Some("scripted") { scripted_input(step) } else if profile_input.as_deref()==Some("idle") { DrivingInput::default() } else { held.input() };
                            driver.step(input,DT as f32); step+=1; steps+=1; accumulator=(accumulator-DT).max(0.0);
                            if let Some(log)=&mut telemetry { let _span=profile::span("telemetry.write"); writeln!(log,"step={step} t={:.6} input={input:?} {}",step as f64*DT,driver.telemetry())?; }
                        }
                        drop(physics_span);
                        if steps==12 { dropped_ms+=accumulator*1000.0; accumulator=0.0; }
                        { let _span=profile::span("frame.scene_updates"); renderer.scene_updates(driver.take_scene_updates())?; }
                        let completed = renderer.pump_stream_uploads()?;
                        if !completed.is_empty() {
                            driver.sectors_ready(&completed);
                            renderer.scene_updates(driver.residency_scene_updates())?;
                        }
                        // Original663d30 ->642e60 ->64a680 updates the camera
                        // once with scheduler duration after the physics batch.
                        // Use admitted simulated duration, not wall time/stalls.
                        let visual_dt = steps as f32 * DT as f32;
                        if !first_frame { driver.present_interpolated(visual_dt, (accumulator / DT) as f32); }
                        let frame={ let _span=profile::span("frame.driver_frame"); driver.frame() };
                        { let _span=profile::span("frame.driving_upload"); renderer.driving_frame(&frame)?; renderer.hud_frame(driver.hud_frame()); }
                        window.set_title(&format!("{} | {:.0} km/h | WASD/arrows · Q/E shifts · Space handbrake · R reset · F12 capture | {}{}",options.title,frame.speed_kmh,driver.status(),if !focused&&!scripted {" | PAUSED"} else {""}));
                        match renderer.render() {
                            Ok(()) => {
                                driver.rendered_props(&renderer.rendered_props());
                                driver.weather_audio(renderer.weather_sample());
                            },
                            Err(wgpu::SurfaceError::Lost|wgpu::SurfaceError::Outdated)=>renderer.resize(window.inner_size()),
                            Err(wgpu::SurfaceError::Timeout)=>{},
                            Err(wgpu::SurfaceError::OutOfMemory)=>return Err("GPU out of memory".into()),
                        }
                        if scripted {
                            let label=match step {0=>Some("01-initial"),360=>Some("02-accelerate"),600=>Some("03-brake"),960=>Some("04-steer"),1200=>Some("05-handbrake"),1560=>Some("06-reverse"),_=>None};
                            if let Some(label)=label { let path=options.capture_dir.as_ref().unwrap(); renderer.capture(path,label)?; fs::write(path.join(format!("{label}-vehicle.txt")),driver.telemetry())?; }
                            if step>=1560 { driver.reset(); renderer.scene_updates(driver.take_scene_updates())?; renderer.driving_frame(&driver.frame())?; renderer.hud_frame(driver.hud_frame()); renderer.render().map_err(|e|format!("reset render: {e}"))?; let path=options.capture_dir.as_ref().unwrap(); renderer.capture(path,"07-reset")?; fs::write(path.join("07-reset-vehicle.txt"),driver.telemetry())?; target.exit(); }
                        }
                        profile::frame(now.elapsed().as_secs_f64()*1000.0,gap_ms,steps,dropped_ms);
                        frame_number+=1;
                        if profile_frames.is_some_and(|limit| frame_number>=limit) { target.exit(); }
                        first_frame=false;
                    },
                    _=>{},
                },
                Event::AboutToWait if (focused && visible) || scripted || profile_input.is_some() => window.request_redraw(),
                Event::Resumed=>window.request_redraw(),
                _=>{},
            }
            Ok(())
        })();
        if let Err(error)=result { *errors.lock().expect("error lock")=Some(error.to_string()); target.exit(); }
    })?;
    profile::flush();
    if let Some(error) = final_errors.lock().expect("error lock").take() {
        return Err(error.into());
    }
    Ok(())
}

#[cfg(test)]
mod driving_tests {
    use super::*;
    #[test]
    fn long_frame_delay_never_expands_fixed_step_or_unbounded_catchup() {
        for delay in [0.0, 1.0 / 120.0, 0.1, 1.0, 2.0, 60.0] {
            let (admitted, dropped) = bounded_frame_time(delay);
            assert!(admitted <= 0.1);
            assert!((admitted + dropped - delay).abs() < 1e-9);
            assert!((admitted / (1.0 / 120.0)).round() <= 12.0);
        }
        assert_eq!(bounded_frame_time(2.0), (0.1, 1.9));
    }

    #[test]
    fn key_aliases_remain_held_independently_and_opposing_steering_cancels() {
        let mut keys = HeldDrivingKeys::default();
        keys.held
            .extend([KeyCode::KeyW, KeyCode::ArrowUp, KeyCode::KeyA]);
        assert_eq!(keys.input().throttle, 1.0);
        assert_eq!(keys.input().steering, 1.0);
        keys.held.remove(&KeyCode::KeyW);
        assert_eq!(keys.input().throttle, 1.0);
        keys.held.insert(KeyCode::KeyD);
        assert_eq!(keys.input().steering, 0.0);
        keys.clear();
        assert_eq!(keys.input().throttle, 0.0);
    }
    #[test]
    fn shifts_preserve_press_order_until_simulation_ticks_consume_them() {
        let mut keys = HeldDrivingKeys::default();
        // Multiple render/event iterations may occur before a physics tick.
        keys.key_event(KeyCode::KeyE, ElementState::Pressed, false);
        keys.key_event(KeyCode::KeyE, ElementState::Released, false);
        keys.key_event(KeyCode::KeyQ, ElementState::Pressed, false);
        keys.key_event(KeyCode::KeyQ, ElementState::Released, false);
        keys.key_event(KeyCode::KeyE, ElementState::Pressed, false);
        assert_eq!(keys.input().shift_delta, 1);
        assert_eq!(keys.input().shift_delta, -1);
        assert_eq!(keys.input().shift_delta, 1);
        assert_eq!(keys.input().shift_delta, 0);
    }
    #[test]
    fn held_or_repeated_shift_key_never_repeats_during_catchup() {
        let mut keys = HeldDrivingKeys::default();
        keys.key_event(KeyCode::KeyW, ElementState::Pressed, false);
        keys.key_event(KeyCode::KeyE, ElementState::Pressed, false);
        keys.key_event(KeyCode::KeyE, ElementState::Pressed, true);
        // Also reject duplicated non-repeat presses without an intervening release.
        keys.key_event(KeyCode::KeyE, ElementState::Pressed, false);
        for tick in 0..12 {
            let input = keys.input();
            assert_eq!(input.shift_delta, if tick == 0 { 1 } else { 0 });
            assert_eq!(input.throttle, 1.0);
        }
        keys.key_event(KeyCode::KeyE, ElementState::Released, false);
        keys.key_event(KeyCode::KeyE, ElementState::Pressed, false);
        assert_eq!(keys.input().shift_delta, 1);
    }
    #[test]
    fn focus_or_reset_clear_discards_pending_and_held_controls() {
        let mut keys = HeldDrivingKeys::default();
        keys.key_event(KeyCode::KeyQ, ElementState::Pressed, false);
        keys.key_event(KeyCode::KeyW, ElementState::Pressed, false);
        keys.clear();
        assert_eq!(keys.input().shift_delta, 0);
        assert_eq!(keys.input().throttle, 0.0);
        // An OS repeat after focus change does not become a new shift press.
        keys.key_event(KeyCode::KeyQ, ElementState::Pressed, true);
        assert_eq!(keys.input().shift_delta, 0);
        keys.key_event(KeyCode::KeyQ, ElementState::Released, false);
        keys.key_event(KeyCode::KeyQ, ElementState::Pressed, false);
        assert_eq!(keys.input().shift_delta, -1);
    }
    #[test]
    fn malformed_simulation_frames_are_rejected_before_gpu_upload() {
        let mut frame = DrivingFrame {
            brakes: Vec::new(),
            civilian_lights: Vec::new(),
            mesh_transforms: vec![MeshTransform {
                mesh_index: 0,
                matrix: Mat4::IDENTITY.to_cols_array_2d(),
            }],
            camera_eye: [0.0, 2.0, 5.0],
            camera_target: [0.0; 3],
            camera_vertical_fov_degrees: 50.,
            camera_up: Vec3::Y.to_array(),
            camera_native_fov_turns: None,
            camera_recording_fov: false,
            camera_motion: None,
            speed_kmh: 0.0,
        };
        assert!(validate_driving_frame(&frame, 1).is_ok());
        frame.brakes = vec![(0..1, 1.)];
        assert!(validate_driving_frame(&frame, 1).is_ok());
        for signal in [(0..2, 1.), (0..1, f32::NAN), (0..1, -0.1), (0..1, 1.1)] {
            frame.brakes[0] = signal;
            assert!(validate_driving_frame(&frame, 1).is_err());
        }
        frame.brakes.clear();
        let lights = CivilianLights { signal: -1, ..Default::default() };
        frame.civilian_lights.push((0..1, lights));
        assert!(validate_driving_frame(&frame, 1).is_ok());
        for bad in [
            (0..2, lights), (1..1, lights),
            (0..1, CivilianLights { brake: f32::NAN, ..lights }),
            (0..1, CivilianLights { tunnel: 1.01, ..lights }),
            (0..1, CivilianLights { signal: 2, ..lights }),
        ] {
            frame.civilian_lights[0] = bad;
            assert!(validate_driving_frame(&frame, 1).is_err());
        }
        frame.civilian_lights.clear();
        for angle in [f32::NAN, f32::INFINITY, 0., -1., 180.] {
            frame.camera_vertical_fov_degrees = angle;
            assert!(validate_driving_frame(&frame, 1).is_err());
        }
        frame.camera_vertical_fov_degrees = 50.;
        frame.mesh_transforms[0].matrix = Mat4::ZERO.to_cols_array_2d();
        assert!(validate_driving_frame(&frame, 1).is_err());
        frame.mesh_transforms[0].matrix = Mat4::IDENTITY.to_cols_array_2d();
        frame.mesh_transforms[0].mesh_index = 1;
        assert!(validate_driving_frame(&frame, 1).is_err());
        frame.mesh_transforms[0].mesh_index = 0;
        frame.camera_eye = [0.0, 2.0, 0.0];
        assert!(validate_driving_frame(&frame, 1).is_err());
    }
    #[test]
    fn inverse_transpose_keeps_transformed_normals_perpendicular() {
        let transform = Mat4::from_rotation_y(0.7) * Mat4::from_scale(Vec3::new(2.0, 3.0, 0.5));
        let tangent = Vec3::new(1.0, 1.0, 0.0);
        let normal = Vec3::new(1.0, -1.0, 0.0);
        assert!(
            transform
                .transform_vector3(tangent)
                .dot(transform.inverse().transpose().transform_vector3(normal))
                .abs()
                < 1e-5
        );
    }
}
#[cfg(test)]
mod streaming_tests {
    use super::*;
    #[test]
    fn latest_motion_supersedes_prefetch_direction_even_when_stopping() {
        let motion = |speed| SceneUpdate::LookAhead {
            position: [0.; 3],
            velocity: [speed, 0., 0.],
        };
        let updates = latest_scene_updates(vec![motion(30.), SceneUpdate::Unload { id: 141 }, motion(0.)]);
        assert!(matches!(&updates[..], [
            SceneUpdate::Unload { id: 141 },
            SceneUpdate::LookAhead { velocity, .. }
        ] if *velocity == [0.; 3]));
    }
    #[test]
    fn pending_upload_replacement_and_eviction_cancel_all_old_work() {
        let mut queue = UploadQueue::default();
        queue.insert(141, vec![1, 2, 3]);
        queue.insert(142, vec![4, 5]);
        assert_eq!(queue.front(), Some(141));
        queue.insert(141, vec![9]);
        assert_eq!(queue.front(), Some(142));
        assert_eq!(queue.sectors.get(&141), Some(&vec![9]));
        assert_eq!(queue.remove(142), Some(vec![4, 5]));
        assert_eq!(queue.front(), Some(141));
        assert_eq!(queue.remove(141), Some(vec![9]));
        assert_eq!(queue.front(), None);
        assert!(queue.sectors.is_empty());
    }
    #[test]
    fn upload_budget_bounds_work_and_guarantees_one_draw_progress() {
        use std::time::Duration;
        assert!(upload_budget_allows(0, Duration::from_secs(1)));
        assert!(upload_budget_allows(7, Duration::from_micros(1999)));
        assert!(!upload_budget_allows(1, Duration::from_millis(2)));
        assert!(upload_budget_allows(8, Duration::ZERO));
        assert!(!upload_budget_allows(STREAM_UPLOAD_MESH_LIMIT, Duration::ZERO));
        // A single expensive GPU allocation can exceed the soft budget. The
        // scheduler must stop afterwards rather than drain a whole sector.
        assert!(!upload_budget_allows(1, Duration::from_millis(110)));
    }
    #[test]
    fn pending_cpu_and_reserved_gpu_payload_both_count_toward_budget() {
        let resident = MAX_STREAMED_BYTES - 300;
        let pending_cpu = 100;
        let pending_gpu = 100;
        assert!(validate_stream_budget(2, resident + pending_cpu + pending_gpu).is_ok());
        assert!(validate_stream_budget(2, resident + pending_cpu + pending_gpu + 101).is_err());
        assert!(validate_stream_budget(MAX_STREAMED_SECTORS + 1, 0).is_err());
    }

    #[test]
    fn texture_deduplication_preserves_content_and_dimensions() {
        let mesh = Mesh {
            environment: None,
            name: "test".into(),
            vertices: vec![
                Vertex {
                    position: [0.; 3],
                    normal: [0., 1., 0.],
                    uv: [0.; 2],
                    color: [1.; 4]
                };
                3
            ],
            indices: vec![0, 1, 2],
            texture: Texture {
                width: 2,
                height: 1,
                rgba: vec![255; 8].into(),
            },
            tint: [1.; 4],
            transparent: false,
        };
        let one = Scene {
            meshes: vec![mesh.clone()],
        };
        let mut two = Scene {
            meshes: vec![mesh.clone(), mesh],
        };
        assert!(Arc::ptr_eq(
            &two.meshes[0].texture.rgba,
            &two.meshes[1].texture.rgba
        ));
        // One shared texture allocation, independently owned geometry and uniforms.
        assert_eq!(scene_payload_bytes(&two), 2 * scene_payload_bytes(&one) - 8);
        Arc::make_mut(&mut two.meshes[1].texture.rgba)[0] = 0;
        assert_eq!(two.meshes[0].texture.rgba[0], 255);
        assert!(!Arc::ptr_eq(
            &two.meshes[0].texture.rgba,
            &two.meshes[1].texture.rgba
        ));
        assert_eq!(scene_payload_bytes(&two), 2 * scene_payload_bytes(&one));
        Arc::make_mut(&mut two.meshes[1].texture.rgba)[0] = 255;
        two.meshes[1].texture.width = 1;
        two.meshes[1].texture.height = 2;
        assert_eq!(scene_payload_bytes(&two), 2 * scene_payload_bytes(&one));
    }
    #[test]
    fn streaming_payload_and_sector_budgets_are_bounded() {
        assert!(validate_stream_budget(64, MAX_STREAMED_BYTES).is_ok());
        assert!(validate_stream_budget(65, 0).is_err());
        assert!(validate_stream_budget(1, MAX_STREAMED_BYTES + 1).is_err());
    }
}
#[cfg(test)]
mod culling_tests {
    use super::*;
    #[test]
    fn zero_to_one_frustum_keeps_crossing_boxes_and_rejects_all_six_outside_planes() {
        let f = Frustum::new(Mat4::IDENTITY);
        let box_at = |x, y, z, e| Bounds {
            center: Vec3::new(x, y, z),
            extent: Vec3::splat(e),
        };
        assert!(f.intersects(box_at(0., 0., 0.5, 0.1)));
        for (x, y, z) in [
            (2., 0., 0.5),
            (-2., 0., 0.5),
            (0., 2., 0.5),
            (0., -2., 0.5),
            (0., 0., -0.5),
            (0., 0., 1.5),
        ] {
            assert!(!f.intersects(box_at(x, y, z, 0.1)));
        }
        assert!(f.intersects(box_at(1.05, 0., 0.5, 0.1)));
        assert!(f.intersects(box_at(0., 0., -0.05, 0.1)));
        assert!(f.intersects(box_at(0., 0., 1.05, 0.1)));
        // Bounding box surrounds the whole view despite all its corners being outside.
        assert!(f.intersects(box_at(0., 0., 0.5, 100.)));
    }
    #[test]
    fn perspective_frustum_follows_world_space_camera_orientation() {
        let eye = Vec3::new(300., 165., -2400.);
        let forward = Vec3::new(-0.6, 0., -0.8);
        let f = Frustum::new(
            Mat4::perspective_rh(50f32.to_radians(), 16. / 9., 0.05, 1500.)
                * Mat4::look_at_rh(eye, eye + forward, Vec3::Y),
        );
        let bounds = |position| Bounds {
            center: position,
            extent: Vec3::splat(1.),
        };
        assert!(f.intersects(bounds(eye + forward * 100.)));
        assert!(!f.intersects(bounds(eye - forward * 100.)));
        assert!(!f.intersects(bounds(eye + forward * 1600.)));
        assert!(!f.intersects(bounds(eye + forward * 10. + Vec3::Y * 100.)));
    }
    #[test]
    fn draw_bounds_use_only_referenced_vertices_not_shared_solid_pool() {
        let vertex = |position| Vertex {
            position,
            normal: [0., 1., 0.],
            uv: [0.; 2],
            color: [1.; 4],
        };
        let mesh = Mesh {
            environment: None,
            name: "bounds".into(),
            vertices: vec![
                vertex([0., 0., 0.]),
                vertex([2., 0., 0.]),
                vertex([0., 2., 0.]),
                vertex([10000.; 3]),
            ],
            indices: vec![0, 1, 2],
            texture: Texture {
                width: 1,
                height: 1,
                rgba: vec![255; 4].into(),
            },
            tint: [1.; 4],
            transparent: false,
        };
        let b = indexed_bounds(&mesh);
        assert_eq!(b.center, Vec3::new(1., 1., 0.));
        assert_eq!(b.extent, Vec3::new(1., 1., 0.));
    }
}
#[cfg(test)]
mod batching_tests {
    use super::*;
    #[test]
    fn pane_masks_do_not_change_world_residency() {
        let mut building = mesh(0.);
        building.name = "101:1:XB_SHOP:glassreflect@ARC_SHOPFRONT_BA_LZ".into();
        let mut cutout = building.clone();
        cutout.name = "101:2:XO_SIGN:decal".into();
        Arc::make_mut(&mut cutout.texture.rgba)[3] = 68;
        for pixel in Arc::make_mut(&mut building.texture.rgba).chunks_exact_mut(4) {
            pixel[3] = 255;
        }
        let mut scene = Scene { meshes: vec![building, cutout] };
        let original = scene_payload_bytes(&scene);
        scene.meshes[0].texture = scene.meshes[1].texture.clone();
        assert_eq!(scene_payload_bytes(&scene), original);
        assert_eq!(scene.meshes[0].texture.rgba[3], 68);
    }
    fn mesh(x: f32) -> Mesh {
        Mesh {
            environment: None,
            name: "world:TRN_batch".into(),
            vertices: vec![
                Vertex {
                    position: [x, 0., 0.],
                    normal: [0., 1., 0.],
                    uv: [0.1, 0.2],
                    color: [0.2, 0.4, 0.6, 1.],
                },
                Vertex {
                    position: [x + 2., 0., 0.],
                    normal: [0., 0., 1.],
                    uv: [0.3, 0.4],
                    color: [1., 0.8, 0.6, 1.],
                },
                Vertex {
                    position: [x, 2., 0.],
                    normal: [1., 0., 0.],
                    uv: [0.5, 0.6],
                    color: [0.1, 0.3, 0.5, 0.7],
                },
                Vertex {
                    position: [10000.; 3],
                    normal: [1.; 3],
                    uv: [1.; 2],
                    color: [1.; 4],
                },
            ],
            indices: vec![0, 1, 2, 2, 1, 0],
            texture: Texture {
                width: 2,
                height: 1,
                rgba: vec![255; 8].into(),
            },
            tint: [1.; 4],
            transparent: false,
        }
    }
    fn indexed_vertices(mesh: &Mesh) -> Vec<Vertex> {
        mesh.indices
            .iter()
            .map(|&i| mesh.vertices[i as usize])
            .collect()
    }
    #[test]
    fn stream_budget_sheds_only_optional_trim_and_keeps_terrain_alignment() {
        let mut detail = mesh(6.);
        detail.name = "101:0:ENV:DETAIL".into();
        let mut b = mesh(9.);
        b.name = "102:3:building:wall".into();
        let mut prepared = prepare_stream_scene(Scene {
            meshes: vec![mesh(0.), detail, b],
        }).unwrap();
        let bytes = prepared.bytes;
        assert_eq!(prepared.scene.meshes.len(), 3);
        prepared.terrain.coarse = vec![1,2,3];
        prepared.reduce_optional_detail();
        assert_eq!(prepared.terrain.coarse, [1,3]);
        assert_eq!(prepared.scene.meshes.len(), 2);
        assert_eq!(prepared.scene.meshes[1].name, "102:3:building:wall");
        assert!(prepared.bytes < bytes);
    }
    #[test]
    fn same_batch_eviction_drops_stale_upload_but_later_reload_survives() {
        // Reproduce teleport startup: the initial prepared 141 upload is queued,
        // then CPU streaming evicts it before the renderer sees either message.
        let prepared = prepare_stream_scene(Scene {
            meshes: vec![mesh(0.)],
        })
        .unwrap();
        let updates = latest_scene_updates(vec![
            SceneUpdate::PreparedLoad { id: 141, prepared },
            SceneUpdate::Visibility {
                scene_ids: vec![101],
            },
            SceneUpdate::Load {
                id: 1653,
                scene: Scene {
                    meshes: vec![mesh(0.)],
                },
            },
            SceneUpdate::Unload { id: 141 },
            SceneUpdate::Visibility {
                scene_ids: vec![1613, 1653],
            },
        ]);
        assert_eq!(updates.len(), 3);
        assert!(matches!(&updates[0], SceneUpdate::Load { id: 1653, .. }));
        assert!(matches!(&updates[1], SceneUpdate::Unload { id: 141 }));
        assert!(
            matches!(&updates[2], SceneUpdate::Visibility { scene_ids } if scene_ids == &[1613, 1653])
        );
        assert!(!updates.iter().any(|u| matches!(
            u,
            SceneUpdate::Load { id: 141, .. } | SceneUpdate::PreparedLoad { id: 141, .. }
        )));

        let reload = latest_scene_updates(vec![
            SceneUpdate::Unload { id: 141 },
            SceneUpdate::Load {
                id: 141,
                scene: Scene {
                    meshes: vec![mesh(0.)],
                },
            },
        ]);
        assert_eq!(reload.len(), 1);
        assert!(matches!(&reload[0], SceneUpdate::Load { id: 141, .. }));
    }
    #[test]
    fn native_visibility_cannot_merge_near_and_far_scene_geometry() {
        // Disk resources may contain multiple scenery IDs with identical
        // materials and overlapping tiles. A visibility list selecting 101
        // must never submit the overlapping 141 scene through a shared batch.
        let mut near = mesh(0.);
        near.name = "101:0:TRN_ROAD:asphalt".into();
        let mut far = near.clone();
        far.name = "141:1:PAN_TERRAIN:asphalt".into();
        let mut neighbor = near.clone();
        neighbor.name = "101:2:TRN_ROAD:asphalt".into();
        let prepared = prepare_stream_scene(Scene {
            meshes: vec![near.clone(), far, neighbor.clone()],
        })
        .unwrap();
        assert_eq!(prepared.mesh_count(), 2);
        let active = std::collections::HashSet::from([101]);
        let visible: Vec<_> = prepared
            .scene
            .meshes
            .iter()
            .filter(|m| world_scene_visible(world_scene_id(&m.name), Some(&active)))
            .collect();
        assert_eq!(visible.len(), 1);
        let expected: Vec<_> = [near, neighbor].iter().flat_map(indexed_vertices).collect();
        assert_eq!(
            bytemuck::cast_slice::<Vertex, u8>(&indexed_vertices(visible[0])),
            bytemuck::cast_slice::<Vertex, u8>(&expected)
        );
        assert!(prepared
            .scene
            .meshes
            .iter()
            .all(|m| world_scene_visible(world_scene_id(&m.name), None)));
        assert!(!world_scene_visible(Some(141), Some(&active)));
        assert!(!world_scene_visible(None, Some(&active)));
        assert!(!world_scene_visible(
            Some(101),
            Some(&std::collections::HashSet::new())
        ));
        assert_eq!(world_scene_id("101"), None);
        assert_eq!(world_scene_id("BMW:body"), None);
    }
    #[test]
    fn leaf_clusters_stay_inside_the_authored_crown_and_skip_backdrops() {
        let mut tree = mesh(0.);
        tree.name = "101:6:XT_CT_FALLTREES_1B_JG_00:treeleaves".into();
        tree.vertices[3].position = [2., 2., 1.];
        tree.indices = vec![0, 1, 2, 2, 1, 3];
        let original = indexed_vertices(&tree);
        let bounds = indexed_bounds(&tree);
        let mut backdrop = tree.clone();
        backdrop.name = "101:36:XT_CT_TREELINE1_1B_00:treecards".into();
        vegetation::add_sprays(&mut backdrop, Surface::Foliage);
        assert_eq!(backdrop.indices, tree.indices);
        vegetation::add_sprays(&mut tree, Surface::Foliage);
        assert_eq!(tree.indices.len(), 12);
        assert_eq!(indexed_bounds(&tree).center, bounds.center);
        assert_eq!(indexed_bounds(&tree).extent, bounds.extent);
        assert_eq!(
            bytemuck::cast_slice::<Vertex, u8>(&original),
            bytemuck::cast_slice::<Vertex, u8>(&indexed_vertices(&tree)[..6])
        );
        assert!(tree.vertices[4..].iter().all(|v| v.color[3] < 0.));
    }
    #[test]
    fn different_filters_share_source_budget_but_have_separate_gpu_chains() {
        let mut road = mesh(0.);
        // Remove the fixture's unused sentinel vertex before comparing sizes.
        road.vertices.truncate(3);
        road.name = "101:6:TRN_ROAD_:PavementA_PED".into();
        let mut tree = road.clone();
        tree.name = "101:7:XT_CT_TREELINE1_1B_00:treecards".into();
        let scene = Scene { meshes: vec![road,tree] };
        let source_bytes = scene_payload_bytes(&scene);
        let prepared = prepare_stream_scene(scene).unwrap();
        // A 2x1 RGBA source is shared by the loader. GPU filtering needs
        // another 8-byte copy plus two different 1x1 mip texels.
        assert_eq!(prepared.payload_bytes(), source_bytes + 16);
    }
    #[test]
    fn worker_preparation_preserves_every_triangle_attribute_and_payload() {
        fn assert_send<T: Send>() {}
        assert_send::<PreparedScene>();
        let original = Scene {
            meshes: vec![mesh(0.), mesh(60.), mesh(300.)],
        };
        let expected: Vec<_> = original.meshes.iter().flat_map(indexed_vertices).collect();
        let old_path = batch_streamed_scene(original.clone());
        let prepared = prepare_stream_scene(original).unwrap();
        let actual: Vec<_> = prepared
            .scene
            .meshes
            .iter()
            .flat_map(indexed_vertices)
            .collect();
        assert_eq!(
            bytemuck::cast_slice::<Vertex, u8>(&expected),
            bytemuck::cast_slice::<Vertex, u8>(&actual)
        );
        assert_eq!(prepared.mesh_count(), old_path.meshes.len());
        assert_eq!(prepared.payload_bytes(), scene_payload_bytes(&old_path));
        for (new, old) in prepared.scene.meshes.iter().zip(&old_path.meshes) {
            assert_eq!(new.indices, old.indices);
            assert_eq!(new.texture.rgba, old.texture.rgba);
            assert_eq!(new.tint, old.tint);
            assert_eq!(new.transparent, old.transparent);
        }
        // Every immutable pixel allocation has an existing fingerprint before
        // render-thread upload starts, so texture_key performs no RGBA hashing.
        for mesh in &prepared.scene.meshes {
            let t = &mesh.texture;
            assert!(prepared.fingerprints.contains_key(&(
                t.rgba.as_ptr() as usize,
                t.width,
                t.height,
                t.rgba.len()
            )));
        }
    }
    #[test]
    fn worker_preparation_rejects_invalid_geometry_and_pixels() {
        let mut invalid = mesh(0.);
        invalid.indices[0] = u32::MAX;
        assert!(prepare_stream_scene(Scene {
            meshes: vec![invalid]
        })
        .is_err());
        let mut invalid = mesh(0.);
        invalid.texture.height = 999;
        assert!(prepare_stream_scene(Scene {
            meshes: vec![invalid]
        })
        .is_err());
        assert!(prepare_stream_scene(Scene { meshes: vec![] }).is_err());
    }
    #[test]
    fn coarse_forest_keeps_each_crowns_outer_vertices_after_batching() {
        let mut stand = mesh(0.);
        stand.name = "101:12:PAN_CT_TREESA_03:treecards:STAND".into();
        stand.vertices.truncate(3);
        stand.vertices.extend_from_within(0..3);
        stand.indices = vec![5,4,1,4,2,1,1,2,3,2,0,3];
        let mut ordinary = stand.clone();
        ordinary.name = "101:12:XT_TREE:treecards".into();
        let mut movable = stand.clone();
        movable.name = "101:22:XO_CT_CAMPUSSMACKTREE:treecards:STAND:m63".into();
        assert_eq!(prop_instance(&movable.name), Some((101, 22)));
        assert_eq!(Surface::classify(&movable.name), Surface::Foliage);
        let mut scene = batch_streamed_scene(Scene { meshes: vec![stand.clone(), ordinary, stand, movable] });
        assert_eq!(scene.meshes.len(), 3);
        let mut coarse = [0; 3];
        vegetation::stand_lods(&mut scene, &mut coarse);
        assert_eq!(coarse, [12,0,0]);
        let forest = &scene.meshes[0];
        assert_eq!(forest.vertices.len(),12);
        assert_eq!(&forest.indices[24..], &[0,1,4,1,5,4, 6,7,10,7,11,10]);
        assert_eq!(scene.meshes[2].indices, [5,4,1,4,2,1,1,2,3,2,0,3]);
    }
    #[test]
    fn batching_compacts_and_preserves_every_indexed_vertex_attribute() {
        let scene = Scene {
            meshes: vec![mesh(0.), mesh(60.)],
        };
        let expected: Vec<_> = scene.meshes.iter().flat_map(indexed_vertices).collect();
        let original_bytes = scene_payload_bytes(&scene);
        let result = batch_streamed_scene(scene);
        assert_eq!(result.meshes.len(), 1);
        let m = &result.meshes[0];
        assert_eq!(m.vertices.len(), 6);
        assert_eq!(m.indices, vec![0, 1, 2, 2, 1, 0, 3, 4, 5, 5, 4, 3]);
        assert_eq!(
            bytemuck::cast_slice::<Vertex, u8>(&indexed_vertices(m)),
            bytemuck::cast_slice::<Vertex, u8>(&expected)
        );
        let bounds = indexed_bounds(m);
        assert_eq!(bounds.center, Vec3::new(31., 1., 0.));
        assert_eq!(bounds.extent, Vec3::new(31., 1., 0.));
        assert!(scene_payload_bytes(&result) < original_bytes);
    }
    #[test]
    fn batching_keeps_materials_spatial_tiles_and_transparent_draws_separate() {
        let a = mesh(0.);
        let mut tint = a.clone();
        tint.tint[0] = 2.;
        let mut pixels = a.clone();
        Arc::make_mut(&mut pixels.texture.rgba)[0] = 0;
        let mut dimensions = a.clone();
        dimensions.texture.width = 1;
        dimensions.texture.height = 2;
        let mut glass = a.clone();
        glass.transparent = true;
        let result = batch_streamed_scene(Scene {
            meshes: vec![
                a.clone(),
                a,
                tint,
                pixels,
                dimensions,
                mesh(300.),
                glass.clone(),
                glass,
            ],
        });
        assert_eq!(result.meshes.len(), 7);
        assert_eq!(result.meshes.iter().filter(|m| m.transparent).count(), 2);
        assert_eq!(result.meshes[0].indices.len(), 12);
        assert!(result
            .meshes
            .iter()
            .all(|m| m.indices.iter().all(|&i| (i as usize) < m.vertices.len())));
    }
}
