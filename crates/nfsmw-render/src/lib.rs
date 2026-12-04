//! Minimal, independent GPU viewer. Coordinates are right handed, Y up.
//! Lighting and orbit controls are viewer functionality, not reconstructed game behavior.
//! Vertex colors modulate diffuse texture RGBA; original material shaders remain approximate.
pub mod chase_projection;
pub mod hud;
pub mod profile;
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
    pub name: String,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub texture: Texture,
    pub tint: [f32; 4],
    pub transparent: bool,
}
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
        if let Some(angle) = self.native_fov_turns {
            let projection = if self.recording_fov {
                chase_projection::recording_matrix(angle, aspect, self.limits.near, self.limits.far)
            } else {
                chase_projection::matrix(angle, aspect, self.limits.near, self.limits.far)
            };
            return projection * Mat4::look_at_rh(self.eye(), self.target, self.up);
        }
        Mat4::perspective_rh(
            self.vertical_fov_degrees.to_radians(),
            aspect,
            self.limits.near,
            self.limits.far,
        ) * Mat4::look_at_rh(self.eye(), self.target, self.up)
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
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ModelUniform {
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
}
#[derive(Default)]
struct DrawBatch {
    commands: Vec<(wgpu::Id<wgpu::Buffer>, wgpu::Id<wgpu::Buffer>, u32)>,
    bundle: Option<wgpu::RenderBundle>,
}

struct GpuMesh {
    world_scene: Option<u32>,
    prop_instance: Option<(u32, usize)>,
    prop_visible: bool,
    model_buffer: wgpu::Buffer,
    model_group: wgpu::BindGroup,
    model_matrix: Mat4,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    count: u32,
    material: wgpu::BindGroup,
    transparent: bool,
    particle_blend: Option<bool>,
    center: Vec3,
    bounds: Bounds,
}
/// Validated and batched immutable world data. Construction performs all CPU
/// geometry batching and texture hashing; callers may run it on an asset worker.
/// Private fields prevent unvalidated data from bypassing the upload checks.
#[derive(Debug)]
pub struct PreparedScene {
    scene: Scene,
    bytes: u64,
    fingerprints: TextureFingerprints,
}
impl PreparedScene {
    pub fn payload_bytes(&self) -> u64 {
        self.bytes
    }
    pub fn mesh_count(&self) -> usize {
        self.scene.meshes.len()
    }
}
pub fn prepare_stream_scene(scene: Scene) -> Result<PreparedScene> {
    {
        let _span = profile::span("render.validate_stream_scene");
        validate(&scene)?;
    }
    let scene = {
        let _span = profile::span("render.batch_stream_scene");
        batch_streamed_scene(scene)
    };
    let bytes = {
        let _span = profile::span("render.scene_payload_bytes");
        scene_payload_bytes(&scene)
    };
    let fingerprints = {
        let _span = profile::span("render.prepare_texture_fingerprints");
        let mut cache = TextureFingerprints::new();
        for mesh in &scene.meshes {
            texture_key(&mesh.texture, &mut cache);
        }
        cache
    };
    Ok(PreparedScene {
        scene,
        bytes,
        fingerprints,
    })
}

/// Independent sector uploads. Replacing an ID releases its previous resources.
/// The initial scene remains resident and its mesh-transform indices never change.
pub enum SceneUpdate {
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
    let mut visibility_seen = false;
    let mut particles_seen = false;
    let mut transforms_seen = std::collections::HashSet::new();
    let mut latest = Vec::new();
    for update in updates.into_iter().rev() {
        let retain = match &update {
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
struct GpuSector {
    custom: bool,
    meshes: Vec<GpuMesh>,
    bytes: u64,
}
// A sector is published atomically after every original draw has reached the GPU.
struct PendingGpuSector {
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
const STREAM_UPLOAD_MESH_LIMIT: usize = 8;
fn upload_budget_allows(uploaded: usize, elapsed: std::time::Duration) -> bool {
    uploaded < STREAM_UPLOAD_MESH_LIMIT && (uploaded == 0 || elapsed < STREAM_UPLOAD_BUDGET)
}
const MAX_STREAMED_SECTORS: usize = 64;
const MAX_STREAMED_BYTES: u64 = 512 * 1024 * 1024;

type TextureKey = (u32, u32, u64);
type UploadedTextures = HashMap<TextureKey, Vec<(Texture, wgpu::TextureView)>>;
type TextureFingerprints = HashMap<(usize, u32, u32, usize), TextureKey>;
fn texture_key(t: &Texture, fingerprints: &mut TextureFingerprints) -> TextureKey {
    // Cache only for one immutable scene upload/accounting pass. Arc allocations
    // stay alive throughout that pass, so pointer reuse cannot alias another image.
    let identity = (t.rgba.as_ptr() as usize, t.width, t.height, t.rgba.len());
    *fingerprints.entry(identity).or_insert_with(|| {
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        t.rgba.hash(&mut hash);
        (t.width, t.height, hash.finish())
    })
}
/// Geometry, uniforms and unique uncompressed RGBA payloads; excludes driver/GPU overhead.
pub fn scene_payload_bytes(scene: &Scene) -> u64 {
    let mut textures: HashMap<TextureKey, Vec<&Texture>> = HashMap::new();
    let mut bytes = 0;
    let mut fingerprints = TextureFingerprints::new();
    for m in &scene.meshes {
        bytes += (m.vertices.len() * std::mem::size_of::<Vertex>()
            + m.indices.len() * 4
            + std::mem::size_of::<ModelUniform>()
            + 16) as u64;
        let bucket = textures
            .entry(texture_key(&m.texture, &mut fingerprints))
            .or_default();
        if !bucket
            .iter()
            .any(|t| Arc::ptr_eq(&t.rgba, &m.texture.rgba) || t.rgba == m.texture.rgba)
        {
            bytes += m.texture.rgba.len() as u64;
            bucket.push(&m.texture);
        }
    }
    bytes
}
#[derive(Hash, PartialEq, Eq)]
struct BatchKey {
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
    if !name.ends_with(":m63") {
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
    for mesh in scene.meshes {
        // Preserve the original submission exactly once. Its vertices remain in
        // the original world pose; the session later supplies a pose delta.
        if prop_instance(&mesh.name).is_some() {
            batches.push(mesh);
            continue;
        }
        let center = indexed_bounds(&mesh).center;
        let key = BatchKey {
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
pub struct Renderer {
    hud: Option<hud::HudRenderer>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    opaque: wgpu::RenderPipeline,
    transparent: wgpu::RenderPipeline,
    particle_alpha: wgpu::RenderPipeline,
    particle_additive: wgpu::RenderPipeline,
    particle_meshes: BTreeMap<u32, GpuMesh>,
    camera_buffer: wgpu::Buffer,
    camera_group: wgpu::BindGroup,
    depth: wgpu::TextureView,
    depth_size: [u32; 2],
    meshes: Vec<GpuMesh>,
    sectors: BTreeMap<u32, GpuSector>,
    active_world_scenes: Option<std::collections::HashSet<u32>>,
    pending_uploads: UploadQueue<PendingGpuSector>,
    model_layout: wgpu::BindGroupLayout,
    material_layout: wgpu::BindGroupLayout,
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
    pub async fn new(window: Arc<Window>, scene: Scene, options: &Options) -> Result<Self> {
        let (center, radius) = validate(&scene)?;
        Self::new_with_bounds(window, scene, options, center, radius).await
    }

    /// Initialize the device and viewport before streamed geometry is available.
    pub async fn new_empty(window: Arc<Window>, options: &Options) -> Result<Self> {
        Self::new_with_bounds(window, Scene { meshes: Vec::new() }, options, Vec3::ZERO, 1.).await
    }

    async fn new_with_bounds(
        window: Arc<Window>,
        scene: Scene,
        options: &Options,
        center: Vec3,
        radius: f32,
    ) -> Result<Self> {
        let camera = Camera::configured(center, radius, options)?;
        let instance = wgpu::Instance::default();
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
                    required_features: wgpu::Features::empty(),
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
                visibility: wgpu::ShaderStages::VERTEX,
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
                    visibility: wgpu::ShaderStages::FRAGMENT,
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
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("viewer lighting"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("viewer"),
            bind_group_layouts: &[&camera_layout, &material_layout, &model_layout],
            push_constant_ranges: &[],
        });
        let make_pipeline = |transparent, particle, additive| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label: Some(if transparent { "transparent" } else { "opaque" }), layout: Some(&layout),
            vertex: wgpu::VertexState { module: &shader, entry_point: "vs_main", buffers: &[wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<Vertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x4] }] },
            fragment: Some(wgpu::FragmentState { module: &shader, entry_point: if particle { "fs_particle" } else { "fs_main" }, targets: &[Some(wgpu::ColorTargetState { format, blend: if additive { Some(wgpu::BlendState { color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::SrcAlpha, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add }, alpha: wgpu::BlendComponent::OVER }) } else if transparent { Some(wgpu::BlendState::ALPHA_BLENDING) } else { None }, write_mask: wgpu::ColorWrites::ALL })] }),
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth32Float, depth_write_enabled: !transparent, depth_compare: wgpu::CompareFunction::LessEqual, stencil: Default::default(), bias: Default::default() }), multisample: Default::default(), multiview: None,
        })
        };
        let opaque = make_pipeline(false, false, false);
        let transparent = make_pipeline(true, false, false);
        let particle_alpha = make_pipeline(true, true, false);
        let particle_additive = make_pipeline(true, true, true);
        let meshes = Self::upload_scene(&device, &queue, &model_layout, &material_layout, scene)?;
        let depth = Self::depth(&device, &config);
        Ok(Self {
            hud: None,
            surface,
            device,
            queue,
            config: config.clone(),
            opaque,
            transparent,
            particle_alpha,
            particle_additive,
            particle_meshes: BTreeMap::new(),
            camera_buffer,
            camera_group,
            depth,
            depth_size: [config.width, config.height],
            meshes,
            sectors: BTreeMap::new(),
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
        scene: Scene,
    ) -> Result<Vec<GpuMesh>> {
        let _span = profile::span("render.upload_scene");
        let mut textures = UploadedTextures::new();
        let mut fingerprints = TextureFingerprints::new();
        scene
            .meshes
            .iter()
            .map(|m| {
                Self::upload_mesh(
                    device,
                    queue,
                    model_layout,
                    material_layout,
                    m,
                    &mut textures,
                    &mut fingerprints,
                )
            })
            .collect()
    }
    fn upload_mesh(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        model_layout: &wgpu::BindGroupLayout,
        material_layout: &wgpu::BindGroupLayout,
        m: &Mesh,
        textures: &mut UploadedTextures,
        fingerprints: &mut TextureFingerprints,
    ) -> Result<GpuMesh> {
        if m.texture.width > device.limits().max_texture_dimension_2d
            || m.texture.height > device.limits().max_texture_dimension_2d
        {
            return Err(format!("{} texture exceeds GPU limit", m.name).into());
        }
        let bucket = textures
            .entry(texture_key(&m.texture, fingerprints))
            .or_default();
        let slot = match bucket
            .iter()
            .position(|(t, _)| Arc::ptr_eq(&t.rgba, &m.texture.rgba) || t.rgba == m.texture.rgba)
        {
            Some(slot) => slot,
            None => {
                let tex = device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(&m.name),
                    size: wgpu::Extent3d {
                        width: m.texture.width,
                        height: m.texture.height,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8UnormSrgb,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                });
                queue.write_texture(
                    tex.as_image_copy(),
                    &m.texture.rgba,
                    wgpu::ImageDataLayout {
                        offset: 0,
                        bytes_per_row: Some(m.texture.width * 4),
                        rows_per_image: Some(m.texture.height),
                    },
                    tex.size(),
                );
                let view = tex.create_view(&Default::default());
                bucket.push((m.texture.clone(), view));
                bucket.len() - 1
            }
        };
        let view = &bucket[slot].1;
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("bilinear repeat"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let tint = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("tint"),
            contents: bytemuck::cast_slice(&m.tint),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let material = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(&m.name),
            layout: material_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: tint.as_entire_binding(),
                },
            ],
        });
        let mesh_center = m
            .vertices
            .iter()
            .map(|v| Vec3::from(v.position))
            .sum::<Vec3>()
            / m.vertices.len() as f32;
        let identity = ModelUniform {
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
            layout: model_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: model_buffer.as_entire_binding(),
            }],
        });
        Ok(GpuMesh {
            world_scene: world_scene_id(&m.name),
            prop_instance: prop_instance(&m.name),
            prop_visible: true,
            model_buffer,
            model_group,
            model_matrix: Mat4::IDENTITY,
            vertices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&m.name),
                contents: bytemuck::cast_slice(&m.vertices),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            }),
            indices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(&m.name),
                contents: bytemuck::cast_slice(&m.indices),
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            }),
            count: m.indices.len() as u32,
            material,
            transparent: m.transparent,
            particle_blend: None,
            center: mesh_center,
            bounds: indexed_bounds(m),
        })
    }
    fn update_particles(&mut self, batches: Vec<ParticleBatch>) -> Result<()> {
        // Five glass/water textures, plus coin, wood dust, leaf and two light spark textures.
        const MAX_PARTICLE_TEXTURES: usize = 10;
        if batches.len() > MAX_PARTICLE_TEXTURES
            || batches.iter().map(|b| b.mesh.vertices.len()).sum::<usize>() > 4096
            || batches.iter().map(|b| b.mesh.indices.len()).sum::<usize>() > 6144
        {
            return Err("environment particle frame exceeds the texture or geometry budget".into());
        }
        let new_keys = batches
            .iter()
            .filter(|b| !self.particle_meshes.contains_key(&b.texture_key))
            .count();
        if self.particle_meshes.len() + new_keys > MAX_PARTICLE_TEXTURES {
            return Err("environment particle texture cache exceeds the texture budget".into());
        }
        let mut keys = std::collections::HashSet::new();
        for batch in &batches {
            if !keys.insert(batch.texture_key) {
                return Err("duplicate particle texture batch".into());
            }
            validate_meshes(std::slice::from_ref(&batch.mesh))?;
        }
        for mesh in self.particle_meshes.values_mut() {
            mesh.count = 0;
        }
        for batch in batches {
            let m = batch.mesh;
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
                )?;
                gpu.particle_blend = Some(batch.additive);
                entry.insert(gpu);
            }
            let gpu = self
                .particle_meshes
                .get_mut(&batch.texture_key)
                .expect("inserted particle mesh");
            if gpu.particle_blend != Some(batch.additive) {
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
                    });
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
                    });
            } else {
                self.queue.write_buffer(&gpu.indices, 0, indices);
            }
            gpu.count = m.indices.len() as u32;
            gpu.bounds = indexed_bounds(&m);
            gpu.center = gpu.bounds.center;
        }
        Ok(())
    }
    pub fn scene_updates(&mut self, updates: Vec<SceneUpdate>) -> Result<()> {
        let updates = latest_scene_updates(updates);
        // Eviction cancels both partial GPU work and its CPU texture cache.
        for update in &updates {
            if let SceneUpdate::Visibility { scene_ids } = update {
                self.active_world_scenes = Some(scene_ids.iter().copied().collect());
            }
            if let SceneUpdate::Unload { id } = update {
                let _span = profile::span("render.sector_evict");
                self.pending_uploads.remove(*id);
                self.sectors.remove(id);
                if profile::enabled() {
                    profile::event("render.sector_evict_id", id.to_string());
                }
            }
        }
        for update in updates {
            let (id, prepared) = match update {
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
                        let uniform = ModelUniform {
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
            let PreparedScene {
                scene,
                bytes,
                fingerprints,
            } = prepared;
            {
                if profile::enabled() {
                    profile::event(
                        "render.sector_load_begin",
                        format!("id={id};draws={}", scene.meshes.len()),
                    );
                }
                if scene.meshes.iter().any(|m| {
                    m.texture.width > self.device.limits().max_texture_dimension_2d
                        || m.texture.height > self.device.limits().max_texture_dimension_2d
                }) {
                    return Err("stream texture exceeds GPU limit".into());
                }
                self.pending_uploads.remove(id);
                // Reserve complete GPU payload plus the CPU batch retained during upload.
                // Existing sector replacement allocation also remains inside this bound.
                let custom = id & 0x80000000 != 0;
                let resident = self
                    .sectors
                    .iter()
                    .filter(|(key, _)| (**key & 0x80000000 != 0) == custom)
                    .map(|(_, s)| s.bytes)
                    .sum::<u64>();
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
        while upload_budget_allows(uploaded, start.elapsed()) {
            let Some(id) = self.pending_uploads.front() else {
                break;
            };
            let pending = self
                .pending_uploads
                .sectors
                .get_mut(&id)
                .expect("queued upload");
            if let Some(mesh) = pending.remaining.pop_front() {
                pending.meshes.push(Self::upload_mesh(
                    &self.device,
                    &self.queue,
                    &self.model_layout,
                    &self.material_layout,
                    &mesh,
                    &mut pending.textures,
                    &mut pending.fingerprints,
                )?);
                uploaded += 1;
            }
            if pending.remaining.is_empty() {
                let complete = self.pending_uploads.remove(id).expect("completed upload");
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
                    self.sectors.insert(
                        id,
                        GpuSector {
                            custom: id & 0x8000_0000 != 0,
                            meshes: complete.meshes,
                            bytes: complete.bytes,
                        },
                    );
                }
                ready.push(id);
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
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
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
        }
    }
    fn draw(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        let eye = self.camera.eye();
        let frustum = Frustum::new(
            self.camera
                .matrix(self.config.width as f32 / self.config.height as f32),
        );
        // Keep initial scene meshes and their historical transparent sort centers intact.
        let mut order: Vec<(&GpuMesh, f32)> = self
            .meshes
            .iter()
            .filter(|m| m.prop_visible)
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
                .filter(|m| m.count > 0 && frustum.intersects(m.bounds))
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
                    && (sector.custom
                        || moved_prop
                        || world_scene_visible(m.world_scene, self.active_world_scenes.as_ref()))
                    && frustum.intersects(bounds)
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
        self.draw_stats.set(DrawStats {
            resident,
            visible: order.len(),
            triangles: order.iter().map(|(m, _)| m.count as u64 / 3).sum(),
        });
        // Each uploaded mesh owns unique vertex and index buffers. Their contents
        // and model uniforms can change without changing the draw commands.
        // Reuse only exact runs in the sorted visibility list. A changing run
        // draws directly, avoiding bundle compilation during camera motion.
        const BATCH_SIZE: usize = 128;
        let mut cached = self.draw_batches.borrow_mut();
        cached.resize_with(order.len().div_ceil(BATCH_SIZE), DrawBatch::default);
        for (batch, draws) in cached.iter_mut().zip(order.chunks(BATCH_SIZE)) {
            let keys = draws.iter().map(|(mesh, _)| {
                (
                    mesh.vertices.global_id(),
                    mesh.indices.global_id(),
                    mesh.count,
                )
            });
            if batch.commands.iter().copied().eq(keys.clone()) {
                if batch.bundle.is_none() {
                    batch.bundle = Some(self.encode_draw_bundle(draws));
                }
            } else {
                batch.bundle = None;
                batch.commands.clear();
                batch.commands.extend(keys);
            }
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("BMW viewer"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.035,
                        g: 0.047,
                        b: 0.066,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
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
        for (batch, draws) in cached.iter().zip(order.chunks(BATCH_SIZE)) {
            if let Some(bundle) = &batch.bundle {
                pass.execute_bundles(std::iter::once(bundle));
            } else {
                self.encode_draws(&mut pass, draws);
            }
        }
        drop(pass);
        if let Some(hud) = &self.hud {
            hud.draw(encoder, view);
        }
    }
    fn encode_draw_bundle(&self, draws: &[(&GpuMesh, f32)]) -> wgpu::RenderBundle {
        let mut bundle =
            self.device
                .create_render_bundle_encoder(&wgpu::RenderBundleEncoderDescriptor {
                    label: Some("resident mesh draws"),
                    color_formats: &[Some(self.config.format)],
                    depth_stencil: Some(wgpu::RenderBundleDepthStencil {
                        format: wgpu::TextureFormat::Depth32Float,
                        depth_read_only: false,
                        stencil_read_only: true,
                    }),
                    sample_count: 1,
                    multiview: None,
                });
        self.encode_draws(&mut bundle, draws);
        bundle.finish(&wgpu::RenderBundleDescriptor { label: None })
    }

    fn encode_draws<'a>(
        &'a self,
        encoder: &mut impl wgpu::util::RenderEncoder<'a>,
        draws: &[(&'a GpuMesh, f32)],
    ) {
        encoder.set_bind_group(0, &self.camera_group, &[]);
        let mut pipeline = None;
        for &(mesh, _) in draws {
            let kind = (mesh.particle_blend, mesh.transparent);
            if pipeline != Some(kind) {
                encoder.set_pipeline(match kind {
                    (Some(true), _) => &self.particle_additive,
                    (Some(false), _) => &self.particle_alpha,
                    (None, true) => &self.transparent,
                    (None, false) => &self.opaque,
                });
                pipeline = Some(kind);
            }
            encoder.set_bind_group(1, &mesh.material, &[]);
            encoder.set_bind_group(2, &mesh.model_group, &[]);
            encoder.set_vertex_buffer(0, mesh.vertices.slice(..));
            encoder.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
            encoder.draw_indexed(0..mesh.count, 0, 0..1);
        }
    }
    /// Device/queue are shared with the editor UI; no second graphics backend.
    pub fn replace_scene(&mut self, scene: Scene) -> Result<()> {
        self.meshes = Self::upload_scene(
            &self.device,
            &self.queue,
            &self.model_layout,
            &self.material_layout,
            scene,
        )?;
        self.draw_batches.get_mut().clear();
        self.particle_meshes.clear();
        self.sectors.clear();
        self.active_world_scenes = None;
        self.pending_uploads = UploadQueue::default();
        self.hud = None;
        Ok(())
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
    pub fn render_target(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        hud_state: hud::HudState,
    ) {
        let previous = [self.config.width, self.config.height];
        self.config.width = size[0].max(1);
        self.config.height = size[1].max(1);
        if self.depth_size != [self.config.width, self.config.height] {
            self.depth = Self::depth(&self.device, &self.config);
            self.depth_size = [self.config.width, self.config.height];
        }
        let uniform = CameraUniform {
            matrix: self
                .camera
                .matrix(self.config.width as f32 / self.config.height as f32)
                .to_cols_array_2d(),
            eye: self.camera.eye().extend(1.).to_array(),
        };
        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&uniform));
        self.hud_frame(hud_state);
        self.draw(encoder, view);
        self.config.width = previous[0];
        self.config.height = previous[1];
    }
    pub fn render(&mut self) -> std::result::Result<(), wgpu::SurfaceError> {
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
                self.sectors.values().map(|sector| sector.bytes).sum::<u64>(),
                self.pending_uploads.sectors.values().map(|sector| sector.bytes + sector.cpu_bytes).sum::<u64>(),
                self.particle_meshes.len(),
            ));
        }
        let uniform = CameraUniform {
            matrix: self
                .camera
                .matrix(self.config.width as f32 / self.config.height as f32)
                .to_cols_array_2d(),
            eye: self.camera.eye().extend(1.0).to_array(),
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
    pub fn capture(&self, directory: &std::path::Path, name: &str) -> Result<()> {
        let _capture = profile::span("capture.total");
        profile::event("capture.begin", name);
        // A screenshot key can arrive before the next requested redraw.
        // Upload the current camera so metadata and pixels describe the same state.
        let uniform = CameraUniform {
            matrix: self
                .camera
                .matrix(self.config.width as f32 / self.config.height as f32)
                .to_cols_array_2d(),
            eye: self.camera.eye().extend(1.0).to_array(),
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
        image::save_buffer(
            directory.join(format!("{name}.png")),
            &rgba,
            self.config.width,
            self.config.height,
            image::ColorType::Rgba8,
        )?;
        drop(data);
        buffer.unmap();
        let stats = self.draw_stats.get();
        let selected = self.active_world_scenes.as_ref().map(|ids| {
            let mut ids: Vec<_> = ids.iter().copied().collect();
            ids.sort_unstable();
            ids
        });
        fs::write(directory.join(format!("{name}-visibility.txt")), format!(
            "Selected original scenery IDs (None means unfiltered static viewer): {selected:?}\nResident streamed meshes admitted by scenery selection before frustum: {}\n",
            self.sectors.values().flat_map(|s| &s.meshes).filter(|m| world_scene_visible(m.world_scene, self.active_world_scenes.as_ref())).count()
        ))?;
        fs::write(directory.join(format!("{name}-render.txt")), format!("Resident meshes: {}\nVisible meshes: {}\nCulled streamed meshes: {}\nVisible triangles: {}\nLast render CPU wall time including surface wait/submission: {:.3} ms\n",stats.resident,stats.visible,stats.resident-stats.visible,stats.triangles,self.frame_ms.get()))?;
        fs::write(directory.join(format!("{name}-streaming.txt")), format!("Resident streamed sectors: {}\nStreamed mesh count: {}\nStreamed GPU payload bytes (excluding allocation overhead): {}\nSector IDs: {:?}\nPending upload sectors: {}\nPending GPU plus CPU reserved bytes: {}\n", self.sectors.len(), self.sectors.values().map(|s| s.meshes.len()).sum::<usize>(), self.sectors.values().map(|s| s.bytes).sum::<u64>(), self.sectors.keys().collect::<Vec<_>>(),self.pending_uploads.sectors.len(),self.pending_uploads.sectors.values().map(|s|s.bytes+s.cpu_bytes).sum::<u64>()))?;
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
#[derive(Clone, Debug)]
pub struct DrivingFrame {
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
/// Physics lives in the caller. The renderer supplies bounded 120 Hz steps.
pub trait Driver: 'static {
    fn reset(&mut self);
    fn step(&mut self, input: DrivingInput, dt: f32);
    fn frame(&self) -> DrivingFrame;
    /// Visual controllers receive one admitted presentation delta independently
    /// of the number of fixed physics ticks. Offline fixtures may remain fixed.
    fn presentation_started(&mut self) {}
    /// Audio/lifecycle notification only. It must not advance vehicle physics.
    fn presentation_paused(&mut self, _paused: bool) {}
    fn update_visuals(&mut self, _dt: f32) {}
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
/// diagnostic vehicle; this function does not advance physics or prove driving.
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
        renderer.capture(directory, label)?;
        let state = driver.telemetry();
        fs::write(directory.join(format!("{label}-vehicle.txt")), &state)?;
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
        for transform in &frame.mesh_transforms {
            let m = &mut self.meshes[transform.mesh_index];
            let matrix = Mat4::from_cols_array_2d(&transform.matrix);
            if m.model_matrix == matrix {
                continue;
            }
            let uniform = ModelUniform {
                matrix: transform.matrix,
                normal: matrix.inverse().transpose().to_cols_array_2d(),
            };
            self.queue
                .write_buffer(&m.model_buffer, 0, bytemuck::bytes_of(&uniform));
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
                        if !first_frame { driver.update_visuals(visual_dt); }
                        let frame={ let _span=profile::span("frame.driver_frame"); driver.frame() };
                        { let _span=profile::span("frame.driving_upload"); renderer.driving_frame(&frame)?; renderer.hud_frame(driver.hud_frame()); }
                        window.set_title(&format!("{} | {:.0} km/h | WASD/arrows · Q/E shifts · Space handbrake · R reset · F12 capture | {}{}",options.title,frame.speed_kmh,driver.status(),if !focused&&!scripted {" | PAUSED"} else {""}));
                        match renderer.render() {
                            Ok(()) => { driver.rendered_props(&renderer.rendered_props()); },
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
            speed_kmh: 0.0,
        };
        assert!(validate_driving_frame(&frame, 1).is_ok());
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
        assert!(!upload_budget_allows(8, Duration::ZERO));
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
    fn mesh(x: f32) -> Mesh {
        Mesh {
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
