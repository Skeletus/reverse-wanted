//! Each sector owns its remaining mip work. Dropping a sector cancels all
//! of its transfers. Only completed chains can be shared by another sector.
use super::*;

const ROW_BUDGET: usize = 1024 * 1024;
const FADE_SECONDS: f32 = 0.12;
const MATERIAL_BUDGET: usize = 16;

#[derive(Clone, Copy)]
pub(super) struct LookAhead {
    position: Vec3,
    direction: Vec3,
    distance: f32,
}

impl LookAhead {
    pub fn new(position: Vec3, velocity: Vec3) -> Option<Self> {
        let speed = velocity.length();
        if !position.is_finite() || !speed.is_finite() || speed < 1. {
            return None;
        }
        Some(Self {
            position,
            direction: velocity / speed,
            distance: (speed * 1.5).min(150.),
        })
    }

    // Sweep the near-vehicle footprint along the actual direction of travel.
    // Use the box, not only the centre of a long strip across a junction.
    fn approach(self, b: Bounds) -> f32 {
        let along = (b.center - self.position).dot(self.direction);
        if along + b.extent.dot(self.direction.abs()) < 0. {
            return 0.;
        }
        let point = self.position + self.direction * along.clamp(0., self.distance);
        let gap = ((point - b.center).abs() - b.extent).max(Vec3::ZERO);
        (1. - gap.length() / 32.).max(0.)
    }
}

fn score(surface: Surface, b: Bounds, eye: Vec3, visible: bool, path: Option<LookAhead>) -> f32 {
    let weight = match surface {
        Surface::Asphalt | Surface::Marking => 3.,
        Surface::Concrete | Surface::Turf | Surface::Rock => 2.,
        _ => 1.,
    };
    // Limit projected coverage. A panorama enclosing the camera used to
    // outrank anything on the actual road by arbitrarily many orders.
    let gap = ((b.center - eye).abs() - b.extent).max(Vec3::ZERO).length();
    let coverage = (b.extent.length() / (1. + gap)).min(1.);
    let current = (0.02 + coverage) * if visible { 1. } else { 0.2 };
    let next = if weight > 1. {
        path.map_or(0., |p| p.approach(b))
    } else {
        0.
    };
    weight * (current + next)
}

pub(super) fn base_level(levels: &[Texture]) -> usize {
    levels
        .iter()
        .position(|t| t.width.max(t.height) <= 256)
        .unwrap_or(0)
}

pub(super) fn view(texture: &wgpu::Texture, base: usize) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor {
        base_mip_level: base as u32,
        ..Default::default()
    })
}

pub(super) fn bind(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    view: &wgpu::TextureView,
    previous: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
    tint: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("scenery material"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: tint.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(previous),
            },
        ],
    })
}

struct Chain {
    texture: wgpu::Texture,
    levels: Vec<Texture>,
    row: usize,
    fade_end: f32,
    publishing: Option<(Arc<wgpu::TextureView>, usize)>,
    users: Vec<(usize, wgpu::Sampler, wgpu::Buffer)>,
}

#[derive(Default)]
pub(super) struct Refinements(HashMap<(TextureKey, usize), Chain>);

impl Refinements {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn contains(&self, key: TextureKey) -> bool {
        self.0.contains_key(&(key, 0)) || self.0.keys().any(|(k, _)| *k == key)
    }
    pub fn add(
        &mut self,
        key: TextureKey,
        slot: usize,
        texture: wgpu::Texture,
        levels: Vec<Texture>,
    ) {
        self.0.insert(
            (key, slot),
            Chain {
                texture,
                levels,
                row: 0,
                fade_end: 0.,
                publishing: None,
                users: Vec::new(),
            },
        );
    }
    pub fn track(
        &mut self,
        key: TextureKey,
        slot: usize,
        index: usize,
        sampler: wgpu::Sampler,
        tint: wgpu::Buffer,
    ) {
        if let Some(chain) = self.0.get_mut(&(key, slot)) {
            chain.users.push((index, sampler, tint));
        }
    }
}

impl Renderer {
    pub(super) fn refine_texture(&mut self, start: std::time::Instant) {
        let _span = profile::span("render.refine_mip");
        let now = self.stream_epoch.elapsed().as_secs_f32();
        let eye = self.camera.eye();
        let frustum = Frustum::new(
            self.camera
                .matrix(self.config.width as f32 / self.config.height as f32),
        );
        let mut best = None;
        let mut priority = 0.;
        'sector: for (&id, sector) in &self.sectors {
            for (&key, chain) in &sector.refinements.0 {
                // Finish an expanded view before starting another one. Never
                // replace the previous sampler until its fade has completed.
                if chain.publishing.is_some() {
                    best = Some((id, key));
                    break 'sector;
                }
                if now < chain.fade_end {
                    continue;
                }
                for &(idx, _, _) in &chain.users {
                    let m = &sector.meshes[idx];
                    if !m.prop_visible {
                        continue;
                    }
                    let active =
                        world_scene_visible(m.world_scene, self.active_world_scenes.as_ref());
                    let visible = active && frustum.intersects(m.bounds);
                    let mut score = score(m.surface, m.bounds, eye, visible, self.look_ahead);
                    if !active {
                        score *= 0.4;
                    }
                    if chain.row != 0 {
                        score *= 1.15;
                    }
                    if score > priority {
                        best = Some((id, key));
                        priority = score;
                    }
                }
            }
        }
        let Some((id, key)) = best else { return };
        let sector = self.sectors.get_mut(&id).unwrap();
        let chain = sector.refinements.0.get_mut(&key).unwrap();
        let base = chain.levels.len() - 1;
        if chain.publishing.is_none() {
            let level = &chain.levels[base];
            let stride = level.width as usize * 4;
            let rows = (ROW_BUDGET / stride)
                .max(1)
                .min(level.height as usize - chain.row);
            self.queue.write_texture(
                wgpu::ImageCopyTexture {
                    mip_level: base as u32,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: chain.row as u32,
                        z: 0,
                    },
                    ..chain.texture.as_image_copy()
                },
                &level.rgba[chain.row * stride..(chain.row + rows) * stride],
                wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(stride as u32),
                    rows_per_image: None,
                },
                wgpu::Extent3d {
                    width: level.width,
                    height: rows as u32,
                    depth_or_array_layers: 1,
                },
            );
            chain.row += rows;
            if chain.row != level.height as usize {
                return;
            }
            // Queue ordering makes the expanded view safe after the final row.
            chain.publishing = Some((Arc::new(view(&chain.texture, base)), 0));
        }
        let previous = &mut sector.shared.get_mut(&key.0).unwrap()[key.1].1;
        let (view, next_user) = chain.publishing.as_mut().unwrap();
        let now = self.stream_epoch.elapsed().as_secs_f32();
        chain.fade_end = now + FADE_SECONDS;
        for (idx, sampler, tint) in chain.users.iter().skip(*next_user).take(MATERIAL_BUDGET) {
            if start.elapsed() >= STREAM_UPLOAD_BUDGET {
                return;
            }
            // Update only stream.xy, leaving the material's wet properties intact.
            self.queue
                .write_buffer(tint, 48, bytemuck::cast_slice(&[now, chain.fade_end]));
            sector.meshes[*idx].material = Arc::new(bind(
                &self.device,
                &self.material_layout,
                view,
                previous,
                sampler,
                tint,
            ));
            for cache in &mut sector.shadow_batches {
                if let Some(batch) = cache.get_mut().get_mut(*idx / graphics::ShadowBatch::WIDTH) {
                    *batch = Default::default();
                }
            }
            *next_user += 1;
        }
        if *next_user < chain.users.len() {
            return;
        }
        *previous = chain.publishing.take().unwrap().0;
        chain.row = 0;
        chain.levels.pop();
        if base == 0 {
            sector.refinements.0.remove(&key);
        }
    }
}

#[test]
fn first_view_is_complete_and_small() {
    let chain = [1024, 512, 256, 128].map(|width| Texture {
        width,
        height: width / 2,
        rgba: Arc::from([]),
    });
    assert_eq!(base_level(&chain), 2);
    assert_eq!(base_level(&chain[..1]), 0);
    assert_eq!(base_level(&chain[2..]), 0);
}

#[test]
fn route_prefetch_tracks_speed_turns_and_braking_instead_of_camera_yaw() {
    let eye = Vec3::Y * 2.;
    let strip = |x| Bounds {
        center: Vec3::X * x,
        extent: Vec3::new(8., 1., 3.),
    };
    let priority = |speed, x| {
        score(
            Surface::Asphalt,
            strip(x),
            eye,
            false,
            LookAhead::new(Vec3::ZERO, Vec3::X * speed),
        )
    };
    assert!(priority(60., 85.) > priority(15., 85.));
    assert!(priority(60., 85.) > priority(60., -85.));
    assert!(priority(-60., -85.) > priority(-60., 85.));
    assert_eq!(priority(60., -85.), priority(0., -85.));
    assert_eq!(priority(250., 200.), priority(0., 200.));
    assert!(LookAhead::new(eye, Vec3::NAN).is_none());
    assert!(LookAhead::new(eye, Vec3::ZERO).is_none());
}

#[test]
fn nearby_ground_beats_a_panorama_enclosing_the_camera() {
    let eye = Vec3::ZERO;
    let path = LookAhead::new(eye, Vec3::X * 48.);
    let panorama = score(
        Surface::Base,
        Bounds {
            center: eye,
            extent: Vec3::splat(1_000.),
        },
        eye,
        true,
        path,
    );
    for surface in [
        Surface::Asphalt,
        Surface::Marking,
        Surface::Concrete,
        Surface::Turf,
        Surface::Rock,
    ] {
        let b = Bounds {
            center: Vec3::X * 64.,
            extent: Vec3::new(15., 1., 8.),
        };
        assert!(score(surface, b, eye, true, path) > panorama);
    }
}
