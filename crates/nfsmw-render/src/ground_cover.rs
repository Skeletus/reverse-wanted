//! Sector-local visual replacements. The original meshes supply placement only.
//! Dynamic props keep their runtime identity and follow the original transform.
use super::*;
use glam::{Vec2, Vec3Swizzles, Vec4Swizzles};
use graphics::{GraphicsSettings, Quality};
#[path = "plant_library.rs"]
mod library;
#[path = "shrub_space.rs"]
mod shrub_space;
pub(super) use library::turf;
use library::{BUSH, COUNT, MEADOW};

const TILE: f32 = 8.;
const CAP: usize = 40000;
type Tile = (i32, i32);
fn tile(p: Vec3) -> Tile {
    ((p.x / TILE).floor() as i32, (p.z / TILE).floor() as i32)
}
fn hash(mut x: u32) -> u32 {
    x = (x ^ (x >> 16)).wrapping_mul(0x7feb352d);
    x = (x ^ (x >> 15)).wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}
fn unit(x: u32) -> f32 {
    (hash(x) >> 8) as f32 / 16777216.
}

#[derive(Debug, Clone, Copy)]
struct Face {
    shelf: bool,
    a: Vec3,
    u: Vec3,
    v: Vec3,
    normal: Vec3,
    owner: Option<u32>,
}
impl Face {
    fn height(&self, xz: Vec2) -> Option<f32> {
        let d = xz - self.a.xz();
        let inv = 1. / self.u.xz().perp_dot(self.v.xz());
        let b = d.perp_dot(self.v.xz()) * inv;
        let c = self.u.xz().perp_dot(d) * inv;
        (b >= 0. && c >= 0. && b + c <= 1.).then_some(self.a.y + b * self.u.y + c * self.v.y)
    }
}

#[derive(Debug)]
struct Patch {
    indices: Vec<usize>,
    low: f32,
    high: f32,
}
#[derive(Debug)]
struct Stem {
    root: Vec3,
    normal: Vec3,
    size: Vec3,
    seed: f32,
    rank: f32,
    bend: Vec2,
    owner: Option<u32>,
    model: usize,
}
type Prop = (u32, usize);
#[derive(Debug)]
struct Stand {
    stems: Vec<Stem>,
    hedge: bool,
    prop: Option<Prop>,
    pose: Mat4,
    visible: bool,
}

#[derive(Debug, Default)]
pub(super) struct Habitat {
    pub(super) trees: Vec<forest::Site>,
    faces: Vec<Face>,
    bins: HashMap<Tile, Patch>,
    live: RefCell<HashMap<Tile, Vec<Stem>>>,
    stands: RefCell<Vec<Stand>>,
    guards: shrub_space::Guards,
    shrub_bounds: Option<(Vec2, Vec2)>,
}

// DEINST batches can interleave faces, split a draw at 1,000 triangles
// or contain multiple card fans per archetype. Recover the individual
// planting footprints before measuring any dimensions.
fn planting_indices<'a>(
    m: &'a Mesh,
    name: &str,
    model: usize,
) -> (std::borrow::Cow<'a, [u32]>, usize) {
    let source = std::borrow::Cow::Borrowed(m.indices.as_slice());
    if model == MEADOW {
        return (source, 6);
    }
    let total = m.indices.len() / 3;
    if name.contains("HEDGE") {
        // Keep the original triangle-pair ordering of top quads.
        let per = if name.contains("HEDGECURVED") {
            16
        } else if name.contains("HEDGEMUL_D") {
            22
        } else {
            28
        };
        return (
            source,
            if name.contains("DEINST") && total % per == 0 {
                3 * per
            } else {
                m.indices.len().max(3)
            },
        );
    }
    let n = if name.contains("BUSHB_1C") {
        if total == 8 {
            4
        } else {
            8
        }
    } else if name.contains("BUSHGROUP") {
        if name.contains("TREECARDS") {
            4
        } else {
            12
        }
    } else if !name.contains("DEINST") {
        return (source, m.indices.len().max(3));
    } else if name.contains("BUSH_FOREST") {
        22
    } else if name.contains("CT_BUSH_") {
        10
    } else if name.contains("GC_BUSH_") || (name.contains("BUSHRED") && total % 24 != 0) {
        14
    } else if name.contains("BUSHRED") {
        24
    } else {
        16
    };
    let mut faces: Vec<_> = m
        .indices
        .chunks_exact(3)
        .map(|t| [t[0], t[1], t[2]])
        .collect();
    // Index ranges refer to the packed vertices of each original plant.
    // A final triangle of the first fan may follow all the other fans.
    faces.sort_unstable_by_key(|t| t[0].min(t[1]).min(t[2]));
    (
        std::borrow::Cow::Owned(faces.into_iter().flatten().collect()),
        3 * n,
    )
}

// Large forest cards represent thickets. Grow the canes from the ground
// once, with shorter outer crowns, instead of stacking shrubs vertically.
fn thicket(root: Vec3, span: Vec3, mut place: impl FnMut(Vec3, Vec3)) {
    let salt = hash(root.x.to_bits()) ^ hash(root.z.to_bits()).rotate_left(9);
    let reach = span.xz() * 0.96;
    let height = (span.y * 0.97).min(2.15 + span.y * 0.44).min(5.2);
    let count = if reach.max_element() < 2.7 {
        1
    } else {
        ((reach.x * reach.y / 4.5).ceil() as u32).clamp(3, 40)
    };
    let pitch = (reach.x * reach.y / count as f32).sqrt();
    for i in 0..count {
        let k = hash(salt ^ i);
        let a = 2.39996 * i as f32 + unit(salt) * 6.283185 + 0.73 * (unit(k ^ 542) - 0.5);
        let radius = ((i as f32 + 0.49 * unit(k ^ 144)) / count as f32).sqrt();
        let w = if count == 1 {
            reach
        } else {
            (reach * 0.79)
                .min(Vec2::new(1.19 + 0.4 * unit(k ^ 37), 1.19 + 0.4 * unit(k ^ 92)) * pitch)
        }
        .min(Vec2::splat(3.25));
        let offset = if i == 0 {
            Vec2::ZERO
        } else {
            Vec2::new(a.cos(), a.sin()) * (reach - w) * (0.5 * radius)
        };
        let factor = if i == 0 {
            1.
        } else {
            (0.78 + 0.32 * unit(k ^ 271) - 0.39 * radius * radius).min(1.)
        };
        let h = (height * factor).min(w.max_element() * 1.43);
        place(
            root + Vec3::new(offset.x, 0., offset.y),
            Vec3::new(w.x, h, w.y),
        );
    }
}

impl Stand {
    fn new(m: &Mesh, model: usize) -> Self {
        let name = m.name.to_ascii_uppercase();
        let owner = world_scene_id(&m.name);
        let mut stems = Vec::new();
        let mut place = |root: Vec3, size: Vec3| {
            let key = hash(root.x.to_bits()) ^ hash(root.z.to_bits()).rotate_left(8);
            let variant = if name.contains("BUSHRED") {
                1.
            } else if name.contains("YELLOWFLOWERS") {
                2.
            } else if name.contains("MULL") {
                3.
            } else {
                0.
            };
            stems.push(Stem {
                root,
                normal: Vec3::Y,
                size,
                owner,
                model,
                seed: unit(key) + variant,
                rank: 0.,
                bend: Vec2::ZERO,
            });
        };
        let (indices, group) = planting_indices(m, &name, model);
        let vertex = |i: u32| Vec3::from(m.vertices[i as usize].position);
        for ids in indices.chunks(group) {
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = -lo;
            for &i in ids {
                lo = lo.min(vertex(i));
                hi = hi.max(vertex(i));
            }
            let span = (hi - lo).max(Vec3::splat(0.12));
            let root = (hi + lo) * 0.5 - Vec3::Y * span.y * 0.5;
            if model == MEADOW {
                // Replace each painted grass ribbon along its lower edge.
                let mut points = ids.iter().map(|&i| vertex(i)).collect::<Vec<_>>();
                points.sort_by(|a, b| a.y.total_cmp(&b.y));
                let a = points[0];
                let b = points
                    .iter()
                    .copied()
                    .filter(|p| p.y < a.y + span.y * 0.55)
                    .max_by(|u, v| u.distance_squared(a).total_cmp(&v.distance_squared(a)))
                    .unwrap_or(a);
                let count = (a.distance(b) * 3.4).ceil().clamp(1., 48.) as usize;
                for i in 0..count {
                    let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
                    place(
                        p,
                        Vec3::new(0.42, span.y * (0.72 + 0.25 * unit(p.z.to_bits())), 0.42),
                    );
                }
                continue;
            }
            if name.contains("HEDGE") {
                // Top quads follow the bends and grades of the authored hedge.
                // Reconstruct a row of intersecting crowns for each segment.

                for quad in ids.chunks_exact(6) {
                    let [a, b, c] = [quad[0], quad[1], quad[2]].map(vertex);
                    if (b - a).cross(c - a).normalize_or_zero().y.abs() < 0.68 {
                        continue;
                    }
                    let Some(d) = quad[3..]
                        .iter()
                        .copied()
                        .map(vertex)
                        .find(|&p| p != a && p != b && p != c)
                    else {
                        continue;
                    };
                    let center = (a + b + c + d) * 0.25;
                    if center.y < lo.y + span.y * 0.22 {
                        continue;
                    }
                    let mut corners = [b, c, d];
                    corners
                        .sort_by(|u, v| a.distance_squared(*u).total_cmp(&a.distance_squared(*v)));
                    let [short, long, opposite] = corners;
                    let start = (a + short) * 0.5;
                    let end = (long + opposite) * 0.5;
                    let width = (a.distance(short) + long.distance(opposite)) * 0.5;
                    if width < 0.15 || end.distance(start) < 0.15 {
                        continue;
                    }
                    let bottom = |p: Vec3| {
                        ids.iter()
                            .copied()
                            .map(vertex)
                            .filter(|v| v.y < p.y - 0.12)
                            .min_by(|a, b| {
                                a.xz()
                                    .distance_squared(p.xz())
                                    .total_cmp(&b.xz().distance_squared(p.xz()))
                            })
                            .map_or(lo.y, |v| v.y)
                    };
                    let h0 = (start.y - bottom(start)).max(0.45);
                    let h1 = (end.y - bottom(end)).max(0.45);
                    let count =
                        (start.distance(end) / (width * 0.43).clamp(0.32, 0.83)).ceil() as usize;
                    for i in 0..count {
                        let t = (i as f32 + 0.5) / count as f32;
                        let p = start.lerp(end, t);
                        let h = h0 + (h1 - h0) * t;
                        let w = width.min(2.7) * (0.91 + unit(p.x.to_bits()) * 0.085);
                        place(
                            p - Vec3::Y * h,
                            Vec3::new(w, h * (0.90 + unit(p.z.to_bits()) * 0.10), w),
                        );
                    }
                }
                // A partial draw can have walls with no planting surface.
                continue;
            }
            thicket(root, span, &mut place);
        }
        Self {
            stems,
            hedge: name.contains("HEDGE"),
            prop: prop_instance(&m.name),
            pose: Mat4::IDENTITY,
            visible: true,
        }
    }
}

/// Inventory of replacement crowns before camera culling, one row per sector.
#[derive(Debug, Default)]
pub struct ShrubCounts {
    pub sector: u32,
    pub bush_draws: usize,
    pub hedge_draws: usize,
    pub max_bush_span: f32,
    pub crowns: usize,
    pub max_width: f32,
    pub max_height: f32,
}

/// Exercise the sector worker and all boundary pairs without keeping decoded
/// textures resident. The survey treats every road and sign as loaded.
pub fn shrub_inventory(
    scenes: impl IntoIterator<Item = Result<(u32, Scene)>>,
) -> Result<Vec<ShrubCounts>> {
    let mut sectors = Vec::new();
    for entry in scenes {
        let (sector, scene) = entry?;
        let mut counts = ShrubCounts {
            sector,
            ..Default::default()
        };
        let habitat = Habitat::authored(&scene);
        for m in &scene.meshes {
            if Surface::classify(&m.name) != Surface::Shrub {
                continue;
            }
            if m.name.contains("HEDGE") {
                counts.hedge_draws += 1;
                continue;
            }
            counts.bush_draws += 1;
            let name = m.name.to_ascii_uppercase();
            let (indices, stride) = planting_indices(m, &name, BUSH);
            for ids in indices.chunks(stride) {
                let mut lo = Vec3::splat(f32::INFINITY);
                let mut hi = -lo;
                for &id in ids {
                    let p = Vec3::from(m.vertices[id as usize].position);
                    lo = lo.min(p);
                    hi = hi.max(p);
                }
                counts.max_bush_span = counts.max_bush_span.max((hi - lo).max_element());
            }
        }
        for (_, other) in &sectors {
            habitat.join_boundary(other);
        }
        sectors.push((counts, habitat));
    }
    let mut rows = Vec::new();
    for (mut counts, habitat) in sectors {
        for s in habitat
            .stands
            .into_inner()
            .into_iter()
            .flat_map(|s| s.stems)
            .filter(|s| s.model == BUSH)
        {
            if !s.root.is_finite() || !s.size.is_finite() || s.size.min_element() <= 0. {
                return Err(format!("invalid shrub in sector {}", counts.sector).into());
            }
            counts.crowns += 1;
            counts.max_width = counts.max_width.max(s.size.x.max(s.size.z));
            counts.max_height = counts.max_height.max(s.size.y);
        }
        rows.push(counts);
    }
    Ok(rows)
}

impl Habitat {
    #[cfg(test)]
    pub fn new(scene: &Scene) -> Self {
        let mut out = Self::authored(scene);
        out.ground(scene, &vec![0; scene.meshes.len()]);
        out
    }
    pub fn authored(scene: &Scene) -> Self {
        let mut out = Self::default();
        for m in &scene.meshes {
            let surface = Surface::classify(&m.name);
            if matches!(surface, Surface::Shrub | Surface::Reeds) {
                let kind = if surface == Surface::Shrub {
                    BUSH
                } else {
                    MEADOW
                };
                let stand = Stand::new(m, kind);
                if kind == BUSH {
                    for s in &stand.stems {
                        let p = s.root.xz();
                        let (lo, hi) = out.shrub_bounds.get_or_insert((p, p));
                        *lo = lo.min(p);
                        *hi = hi.max(p);
                    }
                }
                out.stands.get_mut().push(stand);
            } else {
                out.guards.add(m, surface);
            }
        }
        out.guards.trim(&out);
        out
    }

    // Original pavement and signs can live on another scenery disk.
    // Only intersecting sectors do work, once at publication.
    pub(super) fn join_boundary(&self, other: &Self) {
        self.guards.trim(other);
        other.guards.trim(self);
    }

    // Infill roots follow the displaced near mesh. The cover draw radius is
    // shorter than the distance at which the cliff changes index lists.
    pub fn ground(&mut self, scene: &Scene, coarse: &[u32]) {
        for (m, &tail) in scene.meshes.iter().zip(coarse) {
            let shelf = matches!(terrain::kind(m), Some(terrain::Kind::Transition));
            if m.transparent || (!shelf && Surface::classify(&m.name) != Surface::Turf) {
                continue;
            }
            let end = m.indices.len() - tail as usize;
            for tri in m.indices[..end].chunks_exact(3) {
                let [a, b, c] =
                    [tri[0], tri[1], tri[2]].map(|i| Vec3::from(m.vertices[i as usize].position));
                let (u, v) = (b - a, c - a);
                let mut normal = u.cross(v).normalize_or_zero();
                if normal.y.abs() < if shelf { 0.81 } else { 0.52 } {
                    continue;
                }
                if normal.y < 0. {
                    normal = -normal;
                }
                let lo = tile(a.min(b).min(c));
                let hi = tile(a.max(b).max(c));
                if hi.0.saturating_sub(lo.0) > 64 || hi.1.saturating_sub(lo.1) > 64 {
                    continue;
                }
                for x in lo.0..=hi.0 {
                    for z in lo.1..=hi.1 {
                        let patch = self.bins.entry((x, z)).or_insert_with(|| Patch {
                            indices: Vec::new(),
                            low: a.y,
                            high: a.y,
                        });
                        patch.low = patch.low.min(a.y.min(b.y).min(c.y));
                        patch.high = patch.high.max(a.y.max(b.y).max(c.y));
                        patch.indices.push(self.faces.len());
                    }
                }
                self.faces.push(Face {
                    shelf,
                    a,
                    u,
                    v,
                    normal,
                    owner: world_scene_id(&m.name),
                });
            }
        }
    }

    pub fn transform(&mut self, id: Prop, pose: Mat4, visible: bool) {
        for tree in self.trees.iter_mut().filter(|tree| tree.prop == Some(id)) {
            tree.pose = pose;
            tree.visible = visible;
        }
        for stand in self
            .stands
            .get_mut()
            .iter_mut()
            .filter(|s| s.prop == Some(id))
        {
            stand.pose = pose;
            stand.visible = visible;
        }
    }
    fn seed(&self, key: Tile, indices: &[usize]) -> Vec<Stem> {
        let mut plants = Vec::new();
        let base = Vec2::new(key.0 as f32, key.1 as f32) * TILE;
        let salt = hash(key.0 as u32) ^ hash(key.1 as u32).rotate_left(13);
        for &index in indices {
            let f = self.faces[index];
            // Jittered metric lattice aligned across triangle and tile seams.
            let rate = 4.;
            let a = f.a.xz();
            let b = a + f.u.xz();
            let c = a + f.v.xz();
            let lo = ((a.min(b).min(c) - base) * rate)
                .max(Vec2::ZERO)
                .floor()
                .as_ivec2();
            let hi = ((a.max(b).max(c) - base) * rate)
                .min(Vec2::splat(TILE * rate))
                .ceil()
                .as_ivec2();
            for i in lo.x..hi.x {
                for j in lo.y..hi.y {
                    let h = hash(salt ^ ((i * 64 + j) as u32));
                    let xz = base + Vec2::new(i as f32 + unit(h), j as f32 + unit(h ^ 86)) / rate;
                    let Some(y) = f.height(xz) else { continue };
                    let p = Vec3::new(xz.x, y, xz.y);
                    let patch = (p.x * 0.81 + p.z * 0.45).sin() * (p.z * 1.55 - p.x * 0.27).cos();
                    if f.shelf && (patch < 0.14 || unit(h ^ 37) > 0.48) {
                        continue;
                    }

                    let height = (0.19 + unit(h ^ 21) * 0.23) * (1. + 0.36 * patch);
                    plants.push(Stem {
                        root: p,
                        normal: f.normal,
                        owner: f.owner,
                        model: MEADOW,
                        seed: unit(h ^ 17),
                        size: Vec3::new(0.26, height, 0.26),
                        bend: Vec2::ZERO,
                        rank: unit(h ^ 45) * 1.15,
                    });
                }
            }
        }
        plants
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Instance {
    root: [f32; 4],
    normal: [f32; 4],
    width_bend: [f32; 4],
    mask: f32,
}

// Invert the density curve so each tuft fades over its own last five
// metres, including the ones thinned out well inside the draw distance.
fn grass_range(rank: f32, density: f32, range: f32) -> f32 {
    range * ((1. - rank / density) / 0.81).clamp(0., 1.).sqrt()
}

#[derive(Default)]
struct State {
    batches: [Vec<Instance>; COUNT],
    bent: usize,
}
impl State {
    fn push(
        &mut self,
        plant: &mut Stem,
        pose: Mat4,
        dist: f32,
        fade: f32,
        dt: f32,
        cars: &[[f32; 4]],
    ) {
        let p = pose.transform_point3(plant.root);
        let mut push = Vec2::ZERO;
        for c in cars.chunks_exact(2) {
            if c[0][3] <= 0. {
                continue;
            }
            let delta = p - Vec4::from(c[0]).truncate();
            if delta.y.abs() > 1.85 || delta.length_squared() > 30. {
                continue;
            }
            let forward = Vec4::from(c[1]).xz();
            let side = Vec2::new(forward.y, -forward.x);
            let x = delta.xz().dot(side);
            let z = delta.xz().dot(forward);
            let depth = (1. - 1.9 * (x.abs() - c[0][3]).max(z.abs() - c[1][3])).clamp(0., 1.);
            push += side * x.signum() * depth;
        }
        if push != Vec2::ZERO || plant.bend != Vec2::ZERO {
            plant.bend += (push - plant.bend)
                * (1. - (-dt * if push == Vec2::ZERO { 3.4 } else { 27. }).exp());
            if plant.bend.length_squared() < 0.00001 {
                plant.bend = Vec2::ZERO
            } else if plant.bend.length_squared() > 0.01 {
                self.bent += 1
            }
        }
        let model = plant.model;
        let seed = plant.seed.fract();
        let (near, mid) = if model == BUSH {
            (6.5 + seed * 2., 26. + seed * 6.)
        } else {
            (6. + seed * 2., 14. + seed * 3.)
        };
        let (first, limit) = if dist < near { (0, near) } else { (1, mid) };
        let up = pose.transform_vector3(plant.normal).normalize_or_zero();
        let w = plant.size * fade;
        for (lod, mask) in vegetation::lod_masks(dist, limit).into_iter().enumerate() {
            if mask != 0. {
                self.batches[model + first + lod].push(Instance {
                    root: p.extend(w.y).into(),
                    normal: up.extend(plant.seed).into(),
                    width_bend: [w.x, w.z, plant.bend.x, plant.bend.y],
                    mask,
                });
            }
        }
    }
}
pub(super) struct Cover {
    lit: wgpu::RenderPipeline,
    depth: wgpu::RenderPipeline,
    materials: wgpu::BindGroup,
    templates: wgpu::Buffer,
    ranges: [std::ops::Range<u32>; COUNT],
    buffer: wgpu::Buffer,
    state: RefCell<State>,
}
impl Cover {
    pub fn new(
        d: &wgpu::Device,
        q: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        shadow: &wgpu::BindGroupLayout,
    ) -> Self {
        let (plant_layout, materials) = library::materials(d, q);
        let mut geometry = Vec::new();
        let ranges = library::library().map(|points| {
            let first = geometry.len() as u32;
            geometry.extend(points);
            first..geometry.len() as u32
        });
        let templates = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Meadow and shrub templates"),
            contents: bytemuck::cast_slice(&geometry),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let shader = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Ground cover"),
            source: wgpu::ShaderSource::Wgsl(
                concat!(
                    include_str!("lighting.wgsl"),
                    include_str!("civilian.wgsl"),
                    include_str!("light_range.wgsl"),
                    include_str!("ground_cover.wgsl")
                )
                .into(),
            ),
        });
        let pipeline = |sun: bool| {
            let bindings = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Instanced vegetation"),
                bind_group_layouts: &[if sun { shadow } else { layout }, &plant_layout],
                push_constant_ranges: &[],
            });
            let targets = [Some(HDR.into()), Some(HDR.into())];
            d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Instanced vegetation"),
                layout: Some(&bindings),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: if sun { "depth" } else { "main_view" },
                    buffers: &[
                    wgpu::VertexBufferLayout {
                        array_stride:std::mem::size_of::<library::Point>() as u64,
                        step_mode:wgpu::VertexStepMode::Vertex,
                        attributes:&wgpu::vertex_attr_array![3=>Float32x3,4=>Float32x3,5=>Float32x2,6=>Float32,7=>Float32],
                    },
                    wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Instance>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x4,8=>Float32],
                    }],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: if sun {"mask"}else{"shade"},
                    targets: if sun {&[]}else{&targets},
                }),
                primitive: Default::default(),
                multisample: Default::default(),
                multiview: None,
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: true,
                    depth_compare: wgpu::CompareFunction::LessEqual,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
            })
        };
        Self {
            templates,
            ranges,
            materials,
            lit: pipeline(false),
            depth: pipeline(true),
            buffer: d.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Visible ground cover"),
                // CAP counts plants. At most two adjacent LODs share a root.
                size: (2 * CAP * std::mem::size_of::<Instance>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            state: Default::default(),
        }
    }

    pub fn update(&self, r: &Renderer, cfg: GraphicsSettings, dt: f32, contact: &[[f32; 4]; 8]) {
        let mut state = self.state.borrow_mut();
        state.bent = 0;
        for b in &mut state.batches {
            b.clear();
        }
        let dt = dt.clamp(0., 0.065);
        let density = cfg.vegetation_density.clamp(0., 2.);
        let eye = r.camera.eye();
        let frustum = Frustum::new(
            r.camera
                .matrix(r.config.width as f32 / r.config.height as f32),
        );
        let range = match cfg.quality {
            Quality::Low => 19.,
            Quality::Balanced => 32.,
            Quality::High => 45.,
        };
        let (ex, ez) = tile(eye);
        let radius = (range / TILE).ceil() as i32;
        let mut left = CAP;
        let habitats = || std::iter::once(&r.cover).chain(r.sectors.values().map(|s| &s.cover));
        // Authored plants have priority over optional terrain infill.
        for habitat in habitats() {
            let initial = std::ptr::eq(habitat, &r.cover);
            for stand in habitat.stands.borrow_mut().iter_mut().filter(|s| s.visible) {
                if !initial
                    && !world_scene_visible(
                        stand.stems.first().and_then(|s| s.owner),
                        r.active_world_scenes.as_ref(),
                    )
                {
                    continue;
                }
                for stem in &mut stand.stems {
                    let p = stand.pose.transform_point3(stem.root);
                    let dist = p.distance(eye);
                    let far = if stem.model == BUSH {
                        145. + 8. * stem.size.y
                    } else {
                        range + 22.
                    };
                    if dist > far
                        || left == 0
                        || !frustum.intersects(Bounds {
                            center: p + Vec3::Y * stem.size.y * 0.5,
                            extent: stem.size * 0.74 + Vec3::splat(0.36),
                        })
                    {
                        continue;
                    }
                    state.push(
                        stem,
                        stand.pose,
                        dist,
                        ((far - dist) * 0.1).min(1.),
                        dt,
                        if dist < 18. { contact } else { &[] },
                    );
                    left -= 1;
                }
            }
        }
        for habitat in habitats() {
            if habitat.bins.is_empty() || density == 0. {
                continue;
            }
            let initial = std::ptr::eq(habitat, &r.cover);
            let mut live = habitat.live.borrow_mut();
            live.retain(|&(x, z), _| (x - ex).abs() <= radius + 1 && (z - ez).abs() <= radius + 1);
            for x in ex - radius..=ex + radius {
                for z in ez - radius..=ez + radius {
                    let key = (x, z);
                    let Some(patch) = habitat.bins.get(&key) else {
                        continue;
                    };
                    let mid = Vec2::new(x as f32 + 0.5, z as f32 + 0.5) * TILE;
                    let bounds = Bounds {
                        center: Vec3::new(mid.x, (patch.low + patch.high) * 0.5, mid.y),
                        extent: Vec3::new(TILE * 0.5, (patch.high - patch.low) * 0.5, TILE * 0.5)
                            + Vec3::splat(0.9),
                    };
                    if mid.distance_squared(eye.xz()) > (range + 6.).powi(2)
                        || !frustum.intersects(bounds)
                    {
                        continue;
                    }
                    let near_car = contact.chunks_exact(2).any(|c| {
                        c[0][3] > 0. && Vec4::from(c[0]).xz().distance_squared(mid) < 11. * 11.
                    });
                    let plants = live
                        .entry(key)
                        .or_insert_with(|| habitat.seed(key, &patch.indices));
                    let mut last = None;
                    let mut visible =
                        initial || world_scene_visible(None, r.active_world_scenes.as_ref());
                    for plant in plants {
                        let d2 = plant.root.distance_squared(eye);
                        let far = grass_range(plant.rank, density, range);
                        if left == 0 || d2 >= far * far {
                            continue;
                        }
                        if last != plant.owner {
                            last = plant.owner;
                            visible = initial
                                || world_scene_visible(last, r.active_world_scenes.as_ref());
                        }
                        if !visible
                            || !frustum.intersects(Bounds {
                                center: plant.root,
                                extent: Vec3::splat(0.65),
                            })
                        {
                            continue;
                        }
                        let d = d2.sqrt();
                        state.push(
                            plant,
                            Mat4::IDENTITY,
                            d,
                            ((far - d) * 0.2).min(1.),
                            dt,
                            if near_car { contact } else { &[] },
                        );
                        left -= 1;
                    }
                }
            }
        }
        let mut offset = 0;
        for batch in &state.batches {
            if batch.is_empty() {
                continue;
            }
            let bytes = bytemuck::cast_slice(batch);
            r.queue.write_buffer(&self.buffer, offset, bytes);
            offset += bytes.len() as u64;
        }
    }
    pub fn draw<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        group: &'a wgpu::BindGroup,
        shadow: bool,
    ) {
        let state = self.state.borrow();
        if state.batches.iter().all(Vec::is_empty) {
            return;
        }
        pass.set_pipeline(if shadow { &self.depth } else { &self.lit });
        pass.set_bind_group(0, group, &[]);
        pass.set_bind_group(1, &self.materials, &[]);
        pass.set_vertex_buffer(0, self.templates.slice(..));
        pass.set_vertex_buffer(1, self.buffer.slice(..));
        let mut start = 0;
        for (i, batch) in state.batches.iter().enumerate() {
            let end = start + batch.len() as u32;
            if end > start && !(shadow && matches!(i, 2 | 5)) {
                pass.draw(self.ranges[i].clone(), start..end);
            }
            start = end;
        }
    }

    pub fn report(&self) -> String {
        let s = self.state.borrow();
        format!(
            "instances [grass near, mid, far, shrub near, mid, far]={:?} bent={}\n",
            s.batches.each_ref().map(Vec::len),
            s.bent
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mesh(name: &str, points: &[[f32; 3]], indices: Vec<u32>) -> Mesh {
        Mesh {
            environment: None,
            name: name.into(),
            vertices: points
                .iter()
                .map(|&position| Vertex {
                    position,
                    normal: [0., 1., 0.],
                    uv: [0.; 2],
                    color: [1.; 4],
                })
                .collect(),
            indices,
            texture: Texture {
                width: 1,
                height: 1,
                rgba: vec![255; 4].into(),
            },
            tint: [1.; 4],
            transparent: false,
        }
    }

    #[test]
    fn grass_thins_continuously_at_its_own_density_cutoff() {
        for range in [19., 32., 45.] {
            for density in [0.25, 1., 2.] {
                assert_eq!(grass_range(0., density, range), range);
                assert_eq!(grass_range(density, density, range), 0.);
                let rank = density * (1. - 0.81 * 0.5 * 0.5);
                let far = grass_range(rank, density, range);
                assert!((far - range * 0.5).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn adjacent_plant_lods_share_one_root_and_complementary_masks() {
        for (model, near, mid) in [(MEADOW, 6., 14.), (BUSH, 6.5, 26.)] {
            let mut stem = Stem {
                root: Vec3::Z,
                normal: Vec3::Y,
                size: Vec3::ONE,
                seed: 0.,
                rank: 0.,
                bend: Vec2::ZERO,
                owner: None,
                model,
            };
            for (lod, limit) in [near, mid].into_iter().enumerate() {
                let mut state = State::default();
                state.push(&mut stem, Mat4::IDENTITY, limit * 0.875, 1., 0., &[]);
                let a = state.batches[model + lod][0];
                let b = state.batches[model + lod + 1][0];
                assert_eq!(a.root, b.root);
                assert_eq!(a.normal, b.normal);
                assert_eq!(a.width_bend, b.width_bend);
                assert_eq!((a.mask, b.mask), (0.5, -0.5));
                assert_eq!(state.batches.iter().map(Vec::len).sum::<usize>(), 2);
            }
        }
    }

    #[test]
    fn grass_stays_on_original_slope_and_reloads_deterministically() {
        let scene = Scene {
            meshes: vec![mesh(
                "141:3:TRN_CT_PROPS:grasstype1",
                &[[0.; 3], [8., 4., 0.], [0., 0., 8.]],
                vec![0, 1, 2],
            )],
        };
        let h = Habitat::new(&scene);
        let roots = || {
            h.seed((0, 0), &[0])
                .into_iter()
                .map(|p| p.root)
                .collect::<Vec<_>>()
        };
        let first = roots();
        assert!(first.len() > 400);
        assert!(first
            .iter()
            .all(|p| (p.y - p.x * 0.5).abs() < 0.001 && p.x + p.z <= 8.));
        assert_eq!(first, roots());
        assert_eq!(tile(Vec3::new(-0.2, 0., -8.1)), (-1, -2));
    }

    #[test]
    fn replacement_omits_render_cards_and_keeps_the_stone_base() {
        let make = |name| mesh(name, &[[0.; 3], [1., 1., 0.], [0., 1., 1.]], vec![0, 1, 2]);
        let scene = Scene {
            meshes: vec![
                make("120:169:XW_HEDGESTADIUM_1B_00:XW_HedgeStadium2_Walls10358"),
                make("120:169:XW_HEDGESTADIUM_1B_00:XW_HedgeStadium_Walls10357"),
                make("120:1:XT_GRASSPATCH_1B_00:treecards"),
                make("120:2:XT_HEDGEMUL_C_1B_AP_00:XW_CurbCementA_Organics10239"),
            ],
        };
        let h = Habitat::new(&scene);
        assert_eq!(h.stands.borrow().len(), 2);
        let batches = batch_streamed_scene(scene);
        assert_eq!(batches.meshes.len(), 2);
        assert!(batches
            .meshes
            .iter()
            .all(|m| m.name.contains("Curb") || m.name.contains("Stadium2")));
    }

    #[test]
    fn grouped_bushes_keep_the_gap_and_prop_pose() {
        let points = [
            [0.; 3],
            [1., 1., 0.],
            [0., 1., 1.],
            [35., 0., 0.],
            [36., 1., 0.],
            [35., 1., 1.],
        ];
        let scene = Scene {
            meshes: vec![mesh(
                "709:12:XT_BUSH_FOREST_1A_DEINST1:treeleaves:m63",
                &points,
                [vec![0, 1, 2].repeat(22), vec![3, 4, 5].repeat(22)].concat(),
            )],
        };
        let mut h = Habitat::new(&scene);
        let pose = Mat4::from_translation(Vec3::X);
        h.transform((709, 12), pose, false);
        let stands = h.stands.borrow();
        assert_eq!(stands[0].stems.len(), 2);
        assert_eq!(stands[0].stems[1].root.x - stands[0].stems[0].root.x, 35.);
        assert!(!stands[0].visible);
        assert_eq!(stands[0].pose, pose);
    }

    #[test]
    fn interleaved_asylum_fans_do_not_plant_the_gap() {
        let mut points = Vec::new();
        for x in [3318., 3413.] {
            for (dx, dz) in [(-4., 0.), (0., 2.), (4., 0.)] {
                points.extend([[x + dx, 86., dz], [x + dx, 94., dz]]);
            }
        }
        // The last face belongs to the first fan in the original draw.
        let bush = mesh(
            "1722:38:XT_BUSHB_1C_AL_00_DEINST1_Q22:treeleaves",
            &points,
            vec![
                2, 3, 0, 4, 2, 3, 3, 5, 4, 6, 7, 8, 8, 9, 6, 10, 6, 9, 9, 11, 10, 0, 1, 2,
            ],
        );
        let stand = Stand::new(&bush, BUSH);
        for x in [3318., 3413.] {
            assert!(stand.stems.iter().any(|s| (s.root.x - x).abs() < 0.01));
        }
        for s in &stand.stems {
            let dx = (s.root.x - 3318.).abs().min((s.root.x - 3413.).abs());
            assert!(dx + 0.5 * s.size.x <= 4.);
            assert!((s.root.z - 1.).abs() + 0.5 * s.size.z <= 1.);
            assert!(s.root.y == 86. && s.root.y + s.size.y <= 94.);
        }
    }

    #[test]
    fn crowns_follow_the_pavement_edge_and_clear_signs_across_streamed_sectors() {
        let stand = |x: f32| {
            Habitat::new(&Scene {
                meshes: vec![mesh(
                    "7:1:XT_BUSH_FOREST_1A_JG_00:treeleaves",
                    &[[x - 1., 0., -1.], [x + 1., 2.2, -1.], [x, 0., 1.]],
                    vec![0, 1, 2],
                )],
            })
        };
        let road = |y: f32| {
            Habitat::new(&Scene {
                meshes: vec![mesh(
                    "9:1:TRN_ROAD_:PavementA_PED",
                    &[[-5., y, -5.], [0., y, -5.], [0., y, 5.]],
                    vec![0, 1, 2],
                )],
            })
        };
        let sign = Habitat::new(&Scene {
            meshes: vec![mesh(
                "8:1:XS_GP_NORTHBAY_1B_EA_00:NorthBay_Signs11484",
                &[[0., 1.7, -0.1], [2., 1.7, 0.1], [1., 3., 0.]],
                vec![0, 1, 2],
            )],
        });
        let curb = stand(1.);
        let size = || curb.stands.borrow()[0].stems[0].size;
        let original = size();
        road(12.).join_boundary(&curb);
        assert_eq!(size(), original);
        let pavement = road(0.);
        curb.join_boundary(&pavement);
        assert!(size().x < original.x && size().x * 0.5 + 0.42 < 1.);
        sign.join_boundary(&curb);
        let trimmed = size();
        assert!(trimmed.y < 1.7);
        let reverse = stand(1.);
        reverse.join_boundary(&sign);
        reverse.join_boundary(&pavement);
        assert_eq!(reverse.stands.borrow()[0].stems[0].size, trimmed);
        let blocked = stand(-1.);
        pavement.join_boundary(&blocked);
        assert!(blocked.stands.borrow()[0].stems.is_empty());
    }

    #[test]
    fn parking_fill_under_a_raised_hedge_is_not_a_lane() {
        let hedge = mesh(
            "920:95:XW_HEDGESTADIUM_1B_00:XW_HedgeStadium_Walls10357",
            &[
                [0., 1.5, 0.],
                [5., 1.5, 0.],
                [5., 1.5, 1.],
                [0., 1.5, 1.],
                [0., 0., 0.],
                [5., 0., 0.],
            ],
            vec![0, 1, 2, 0, 2, 3, 0, 1, 4, 1, 4, 5],
        );
        let planted = Habitat::new(&Scene {
            meshes: vec![hedge],
        });
        let count = || planted.stands.borrow()[0].stems.len();
        let original = count();
        assert!(original > 0);
        let pavement = |name| {
            Habitat::new(&Scene {
                meshes: vec![mesh(
                    name,
                    &[[-1., 0., -2.], [10., 0., -2.], [-1., 0., 12.]],
                    vec![0, 1, 2],
                )],
            })
        };
        pavement("960:10:TRN_CT_PROPS_BUSSTATION:ARC_Campus_PKD_Lot.tga").join_boundary(&planted);
        pavement("462:1:TRN_TC_COLLEGEHIGHWAYA_CHOP_D22_R0:SPEC_Ro_GENfill_Crk")
            .join_boundary(&planted);
        assert_eq!(count(), original);
        pavement("960:12:TRN_ROAD_:PavementA_PED").join_boundary(&planted);
        assert_eq!(count(), 0);
    }

    #[test]
    fn roads_have_no_particle_or_vegetation_work() {
        let scene = Scene {
            meshes: vec![mesh(
                "120:1:TRN_ROAD_:PavementA_PED",
                &[[0.; 3], [8., 0., 0.], [0., 0., 8.]],
                vec![0, 1, 2],
            )],
        };
        let h = Habitat::new(&scene);
        assert!(h.faces.is_empty() && h.bins.is_empty() && h.stands.borrow().is_empty());
    }
}
