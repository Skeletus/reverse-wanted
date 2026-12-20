//! Bounded scenery lighting. Positions and the shadow cache stay in world space.
use super::*;

const SIDE: usize = 32;
const CELL: f32 = 32.;
const THROW: f32 = 22.; // shader attenuation reaches zero at sqrt(480)
const FAR_SIZE: u32 = 1536;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct StreetGrid {
    cells: [[u32; 4]; SIDE * SIDE],
    lights: [LocalLight; 128],
}

impl StreetGrid {
    // Each bit covers the entire footprint, including offscreen bulbs whose
    // pool intersects the camera. Never truncate a list at a tile boundary.
    pub(super) fn build(
        &mut self,
        eye: Vec3,
        settings: GraphicsSettings,
        mut bulbs: Vec<(f32, LocalLight)>,
    ) -> (usize, f32) {
        let budget = match settings.quality {
            Quality::Low => 32,
            Quality::Balanced => 96,
            Quality::High => 128,
        };
        let mut end = settings.lighting_distance;
        if bulbs.len() > budget {
            // Fade to zero at the first excluded light even in a dense block.
            // Two lights swapping rank at the cap then both have zero weight.
            let (_, outside, _) = bulbs.select_nth_unstable_by(budget, |a, b| a.0.total_cmp(&b.0));
            end = end.min(outside.0.sqrt());
            bulbs.truncate(budget);
        }
        let cell =
            |relative: f32| ((relative / CELL + SIDE as f32 * 0.5).floor() as usize).min(SIDE - 1);
        for (i, &(d2, mut light)) in bulbs.iter().enumerate() {
            let t = ((end - d2.sqrt()) / (end * 0.25).max(0.01)).clamp(0., 1.);
            light.direction[3] = t * t * (3. - 2. * t);
            self.lights[i] = light;
            let delta = Vec4::from(light.position).truncate() - eye;
            for z in cell(delta.z - THROW)..=cell(delta.z + THROW) {
                for x in cell(delta.x - THROW)..=cell(delta.x + THROW) {
                    self.cells[z * SIDE + x][i / 32] |= 1 << (i % 32);
                }
            }
        }
        (bulbs.len(), end)
    }
}

#[derive(Clone, Copy)]
struct Projection {
    center: Vec3,
    sun: Vec3,
    distance: f32,
    vp: Mat4,
}

impl Projection {
    fn covers(self, eye: Vec3, sun: Vec3, distance: f32) -> bool {
        self.distance == distance
            && self.center.distance_squared(eye) < (distance * 0.07).powi(2)
            && self.sun.distance_squared(sun) < 0.00065_f32.powi(2)
    }
}

// Snap in the light basis, independent of camera yaw. The depth interval
// includes offscreen buildings between the receiver and a low setting sun.
pub(super) fn projection(center: Vec3, sun: Vec3, radius: f32, size: u32, depth: f32) -> Mat4 {
    let basis = Mat4::look_at_rh(Vec3::ZERO, -sun, Vec3::Y);
    let texel = 2. * radius / size as f32;
    let snapped = (basis.transform_vector3(center) / texel).round() * texel;
    Mat4::orthographic_rh(-radius, radius, -radius, radius, 0.1, 2. * depth)
        * Mat4::from_translation(-snapped - Vec3::Z * depth)
        * basis
}

pub(crate) struct FarShadow {
    pub(super) depth: wgpu::TextureView,
    camera: wgpu::Buffer,
    group: wgpu::BindGroup,
    cached: Cell<Option<Projection>>,
}

impl FarShadow {
    pub(super) fn new(d: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> Self {
        let camera = d.create_buffer(&wgpu::BufferDescriptor {
            label: Some("distant sun camera"),
            size: std::mem::size_of::<CameraUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("distant sun camera"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera.as_entire_binding(),
            }],
        });
        Self {
            depth: target(
                d,
                [FAR_SIZE; 2],
                wgpu::TextureFormat::Depth32Float,
                "distant sun",
            ),
            camera,
            group,
            cached: Cell::new(None),
        }
    }

    pub(crate) fn invalidate(&self) {
        self.cached.set(None);
    }

    pub(super) fn update(
        &self,
        r: &Renderer,
        encoder: &mut wgpu::CommandEncoder,
        settings: GraphicsSettings,
        wind: [f32; 4],
    ) -> Mat4 {
        let eye = r.camera.eye();
        let sun = settings.direction();
        let distance = settings.shadow_distance;
        if settings.quality == Quality::Low || sun.y <= 0. || settings.sun <= 0. {
            return Mat4::IDENTITY;
        }
        if let Some(old) = self.cached.get().filter(|c| c.covers(eye, sun, distance)) {
            return old.vp;
        }

        let radius = 1.1 * distance;
        let vp = projection(eye, sun, radius, FAR_SIZE, distance + 180.);
        self.cached.set(Some(Projection {
            center: eye,
            sun,
            distance,
            vp,
        }));
        r.queue.write_buffer(
            &self.camera,
            0,
            bytemuck::bytes_of(&CameraUniform {
                matrix: vp.to_cols_array_2d(),
                eye: eye.extend(1.).to_array(),
                wind,
                weather: settings.weather(),
            }),
        );
        draw_cascade(r, encoder, vp, None);
        vp
    }
}

// Mip promotion invalidates just the batches referencing the changed view.
#[derive(Default)]
pub(crate) struct ShadowBatch {
    visible: u64,
    coarse: u64,
    commands: Option<wgpu::RenderBundle>,
}
impl ShadowBatch {
    pub(crate) const WIDTH: usize = u64::BITS as usize;
}

fn encode_caster<'a>(pass: &mut impl wgpu::util::RenderEncoder<'a>, m: &'a GpuMesh, eye: Vec3) {
    pass.set_bind_group(1, &m.material, &[]);
    pass.set_bind_group(2, &m.model_group, &[]);
    pass.set_vertex_buffer(0, m.vertices.slice(..));
    pass.set_index_buffer(m.indices.slice(..), wgpu::IndexFormat::Uint32);
    pass.draw_indexed(m.caster_range(eye), 0, 0..1);
}

pub(super) fn draw_cascade(
    r: &Renderer,
    encoder: &mut wgpu::CommandEncoder,
    vp: Mat4,
    rocks: Option<(&terrain::instances::Frame, &forest::Frame)>,
) {
    let g = &r.world().graphics;
    let eye = r.camera.eye();
    let far = rocks.is_none();
    let (camera, depth) = if far {
        (&g.far.group, &g.far.depth)
    } else {
        (&g.shadow_group, &g.shadow)
    };
    let frustum = Frustum::new(vp);
    let min_extent = 1.1 * r.graphics().shadow_distance / FAR_SIZE as f32;
    let casts = |m: &GpuMesh| {
        if m.transparent || !m.prop_visible || m.count == 0 || (m.close_detail && far) || !m.detail_visible(eye, r.graphics().detail_distance) {
            return false;
        }
        if far && (m.model_matrix != Mat4::IDENTITY || m.bounds.extent.max_element() < min_extent) {
            return false;
        }
        let bounds = if m.model_matrix == Mat4::IDENTITY {
            m.bounds
        } else {
            Bounds {
                center: m.model_matrix.transform_point3(m.bounds.center),
                extent: Vec3::splat(m.bounds.extent.length()),
            }
        };
        frustum.intersects(bounds)
    };
    let mut caches = Vec::with_capacity(r.sectors.len());
    for sector in r.sectors.values() {
        let mut cache = sector.shadow_batches[far as usize].borrow_mut();
        let chunks = sector.meshes.chunks(ShadowBatch::WIDTH);
        cache.resize_with(chunks.len(), ShadowBatch::default);
        for (batch, meshes) in cache.iter_mut().zip(chunks) {
            let (mut visible, mut coarse) = (0u64, 0u64);
            for (i, m) in meshes.iter().enumerate() {
                if casts(m) {
                    visible |= 1 << i;
                    if m.caster_range(eye).start != 0 {
                        coarse |= 1 << i;
                    }
                }
            }
            if (visible, coarse) == (batch.visible, batch.coarse) {
                continue;
            }
            batch.visible = visible;
            batch.coarse = coarse;
            batch.commands = (visible != 0).then(|| {
                let mut bundle =
                    r.device
                        .create_render_bundle_encoder(&wgpu::RenderBundleEncoderDescriptor {
                            label: Some("sector shadow casters"),
                            color_formats: &[],
                            depth_stencil: Some(wgpu::RenderBundleDepthStencil {
                                format: wgpu::TextureFormat::Depth32Float,
                                depth_read_only: false,
                                stencil_read_only: true,
                            }),
                            sample_count: 1,
                            multiview: None,
                        });
                bundle.set_pipeline(&g.shadow_pipeline);
                bundle.set_bind_group(0, camera, &[]);
                while visible != 0 {
                    encode_caster(&mut bundle, &meshes[visible.trailing_zeros() as usize], eye);
                    visible &= visible - 1;
                }
                bundle.finish(&wgpu::RenderBundleDescriptor { label: None })
            });
        }
        caches.push(cache);
    }
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(if far {
            "distant scenery shadows"
        } else {
            "directional shadows"
        }),
        color_attachments: &[],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: depth,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
    });
    pass.set_pipeline(&g.shadow_pipeline);
    pass.set_bind_group(0, camera, &[]);
    for m in &r.meshes {
        if (!far || m.world_scene.is_some() || r.sectors.is_empty()) && casts(m) {
            encode_caster(&mut pass, m, eye);
        }
    }
    pass.execute_bundles(
        caches
            .iter()
            .flat_map(|c| c.iter().filter_map(|b| b.commands.as_ref())),
    );
    if let Some((rocks, trees)) = rocks {
        r.world().outcrops.draw(rocks, &mut pass, camera, None);
        if let Some(forest) = &r.world().forest {
            forest.draw(r, trees, &mut pass, Some(camera));
        }
        g.cover.draw(&mut pass, camera, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bulb(p: Vec3) -> (f32, LocalLight) {
        (
            p.length_squared(),
            LocalLight {
                position: p.extend(3.).to_array(),
                direction: [0., -1., 0., 0.],
            },
        )
    }

    #[test]
    fn street_grid_covers_edges_and_word_boundaries() {
        let mut grid = StreetGrid::zeroed();
        let settings = GraphicsSettings {
            lighting_distance: 480.,
            quality: Quality::High,
            ..Default::default()
        };
        let mut lights = vec![bulb(Vec3::new(-0.5, 0., 0.5)); 127];
        lights.push(bulb(Vec3::new(-479., 0., 0.)));
        assert_eq!(grid.build(Vec3::ZERO, settings, lights), (128, 480.));
        for x in [15, 16] {
            for z in [15, 16] {
                assert_eq!(
                    grid.cells[z * SIDE + x],
                    [u32::MAX, u32::MAX, u32::MAX, u32::MAX >> 1]
                );
            }
        }
        assert_eq!(grid.cells[16 * SIDE][3], 1 << 31);
        assert!(grid.lights[127].direction[3] < 0.001);
        assert_eq!(grid.lights[0].direction[3], 1.);
        assert!(
            std::mem::size_of::<Lighting>()
                <= wgpu::Limits::default().max_uniform_buffer_binding_size as usize
        );
    }

    #[test]
    fn street_budget_fades_before_replacement_at_speed() {
        for (quality, cap) in [
            (Quality::Low, 32),
            (Quality::Balanced, 96),
            (Quality::High, 128),
        ] {
            let settings = GraphicsSettings {
                quality,
                ..Default::default()
            };
            let mut grid = StreetGrid::zeroed();
            let mut lights = vec![bulb(Vec3::X * 30.); cap - 1];
            lights.extend([bulb(Vec3::X * 180.), bulb(Vec3::Z * 180.)]);
            assert_eq!(grid.build(Vec3::ZERO, settings, lights), (cap, 180.));
            assert_eq!(
                grid.lights[..cap]
                    .iter()
                    .filter(|l| l.direction[3] == 0.)
                    .count(),
                1
            );
        }
        let mut grid = StreetGrid::zeroed();
        let step = 300. / 3.6 / 60.;
        let mut old = 0.;
        for i in 0..70 {
            grid.build(
                Vec3::ZERO,
                GraphicsSettings::default(),
                vec![bulb(Vec3::Z * (360. - step * i as f32))],
            );
            let w = grid.lights[0].direction[3];
            assert!((0.0..0.024).contains(&(w - old)));
            old = w;
        }
        assert_eq!(old, 1.);
    }

    #[test]
    fn cached_projection_has_room_for_motion_in_all_directions() {
        let center = Vec3::new(373., 166., -2468.);
        for hour in [6.01, 12., 15.5, 17.99] {
            let sun = GraphicsSettings {
                hour,
                ..Default::default()
            }
            .direction();
            for distance in [80., 280., 400.] {
                let vp = projection(center, sun, distance * 1.1, FAR_SIZE, distance + 180.);
                let cached = Projection {
                    center,
                    sun,
                    distance,
                    vp,
                };
                for axis in [
                    Vec3::X,
                    Vec3::Y,
                    Vec3::Z,
                    -Vec3::X,
                    -Vec3::Y,
                    -Vec3::Z,
                    sun,
                    -sun,
                ] {
                    let eye = center + axis * distance * 0.069;
                    assert!(cached.covers(eye, sun, distance));
                    let clip = vp.transform_point3(eye + axis * distance);
                    assert!(
                        clip.x.abs() < 0.98 && clip.y.abs() < 0.98 && (0.0..1.0).contains(&clip.z)
                    );
                    assert!(!cached.covers(center + axis * distance * 0.071, sun, distance));
                }
                assert!(!cached.covers(center, -sun, distance));
                assert!(!cached.covers(center, sun, distance + 1.));
            }
        }
    }

    #[test]
    fn graphics_distance_limits_are_finite() {
        let s = GraphicsSettings {
            lighting_distance: f32::NAN,
            shadow_distance: 900.,
            ..Default::default()
        }
        .bounded();
        assert_eq!(s.lighting_distance, 360.);
        assert_eq!(s.shadow_distance, 400.);
    }
}
