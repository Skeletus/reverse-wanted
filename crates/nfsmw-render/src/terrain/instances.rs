//! Shared rock geometry. A single instance upload feeds both camera and sun.
use super::{stone, Site};
use crate::{graphics::Quality, Bounds, Frustum, Renderer, HDR};
use bytemuck::{Pod, Zeroable};
use std::{mem::size_of, ops::Range};
use wgpu::util::DeviceExt;

const CAP: usize = 4096;
const GROUPS: usize = stone::VARIANTS * 3;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Instance {
    center_morph: [f32; 4],
    axes_tint: [[f32; 4]; 3],
}

struct Batch {
    group: usize,
    camera: Range<u32>,
    shadow: Range<u32>,
}

#[derive(Default)]
pub(crate) struct Frame {
    pub triangles: u64,
    pub instances: usize,
    pub draws: usize,
    batches: Vec<Batch>,
}

pub(crate) struct Outcrops {
    lit: wgpu::RenderPipeline,
    depth: wgpu::RenderPipeline,
    material: wgpu::BindGroup,
    identity: wgpu::BindGroup,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    stream: wgpu::Buffer,
    ranges: [Range<u32>; GROUPS],
}

fn material(d: &wgpu::Device, q: &wgpu::Queue, layout: &wgpu::BindGroupLayout) -> wgpu::BindGroup {
    let texture = d.create_texture_with_data(
        q,
        &wgpu::TextureDescriptor {
            label: Some("Outcrop white"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        Default::default(),
        &[255; 4],
    );
    let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::FilterMode::Linear,
        anisotropy_clamp: 4,
        ..Default::default()
    });
    let params = d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("Outcrop parameters"),
        contents: bytemuck::cast_slice(&[
            [1f32; 4],
            [0., 0.85, 0., 30.],
            [1., 0., 0., 0.],
            [0., 0., crate::weather::STONE, 0.],
        ]),
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let view = texture.create_view(&Default::default());
    crate::mip_upload::bind(d, layout, &view, &view, &sampler, &params)
}

// Projected half-size in pixels. Before each switch move the added vertices
// onto the next coarser edges, so silhouettes do not jump at the thresholds.
fn level(px: f32) -> Option<(usize, f32)> {
    let (lod, low, high) = if px >= 46. {
        (0, 46., 72.)
    } else if px >= 14. {
        (1, 14., 24.)
    } else if px >= 1.5 {
        (2, 1.5, 4.)
    } else {
        return None;
    };
    let t = ((high - px) / (high - low)).clamp(0., 1.);
    Some((lod, t * t * (3. - 2. * t)))
}

impl Outcrops {
    // Shared neutral bindings for geometry with instance-local transforms.
    pub(crate) fn bind_defaults<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>) {
        pass.set_bind_group(1, &self.material, &[]);
        pass.set_bind_group(2, &self.identity, &[]);
    }
    pub(crate) fn new(
        d: &wgpu::Device,
        q: &wgpu::Queue,
        layouts: [&wgpu::BindGroupLayout; 4],
        shader: &wgpu::ShaderModule,
    ) -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let ranges = std::array::from_fn(|group| {
            let (points, faces) = stone::build(group / 3, group % 3);
            let first = indices.len() as u32;
            indices.extend(faces.iter().map(|i| i + vertices.len() as u32));
            vertices.extend(points);
            first..indices.len() as u32
        });
        let pipeline = |shadow: bool| {
            let layout = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Outcrops"),
                bind_group_layouts: if shadow { &layouts[..1] } else { &layouts },
                push_constant_ranges: &[],
            });
            let targets = [Some(HDR.into()), Some(HDR.into())];
            d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(if shadow { "Outcrop shadows" } else { "Outcrops" }),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: shader,
                    entry_point: if shadow { "vs_outcrop_shadow" } else { "vs_outcrop" },
                    buffers: &[
                        wgpu::VertexBufferLayout {
                            array_stride: size_of::<stone::Point>() as u64,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x3,3=>Float32x3],
                        },
                        wgpu::VertexBufferLayout {
                            array_stride: size_of::<Instance>() as u64,
                            step_mode: wgpu::VertexStepMode::Instance,
                            attributes: &wgpu::vertex_attr_array![4=>Float32x4,5=>Float32x4,6=>Float32x4,7=>Float32x4],
                        },
                    ],
                },
                fragment: (!shadow).then_some(wgpu::FragmentState {
                    module: shader, entry_point: "fs_main", targets: &targets,
                }),
                primitive: wgpu::PrimitiveState {cull_mode: Some(wgpu::Face::Back), ..Default::default()},
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: true,
                    depth_compare: wgpu::CompareFunction::LessEqual,
                    stencil: Default::default(),
                    bias: if shadow { wgpu::DepthBiasState {constant:2, slope_scale:1.4, clamp:0.} } else {Default::default()},
                }),
                multisample: Default::default(),
                multiview: None,
            })
        };
        Self {
            lit: pipeline(false),
            depth: pipeline(true),
            material: material(d, q, layouts[1]),
            identity: Renderer::model_binding(d, layouts[2]).1,
            vertices: d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Outcrop vertices"),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            indices: d.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Outcrop indices"),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            }),
            stream: d.create_buffer(&wgpu::BufferDescriptor {
                label: Some("Outcrop placements"),
                size: (CAP * size_of::<Instance>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            ranges,
        }
    }

    pub(crate) fn prepare<'a>(
        &self,
        r: &Renderer,
        sites: impl Iterator<Item = &'a Site>,
        frustum: &Frustum,
    ) -> Frame {
        let eye = r.camera.eye();
        let aspect = r.config.width as f32 / r.config.height as f32;
        let quality = r.graphics().quality;
        let scale = match quality {
            Quality::Low => 0.55,
            Quality::Balanced => 1.,
            Quality::High => 1.4,
        };
        let focal =
            r.camera.projection(aspect).y_axis.y.abs() * r.config.height as f32 * 0.5 * scale;
        let sun = Frustum::new(r.shadow_matrix());
        let shadows = quality != Quality::Low && r.graphics().hour > 6. && r.graphics().hour < 18.;
        let range = 255. * scale;
        let mut selected = Vec::new();
        for site in sites {
            let d2 = eye.distance_squared(site.center);
            if d2 >= range * range {
                continue;
            }
            let [x, y, z] = site.axes;
            let half = x
                .length_squared()
                .max(y.length_squared())
                .max(z.length_squared());
            // Pull distant instances back into the supporting formation before
            // the range cut. Close LOD switches still use projected size.
            let remaining = 1. - d2 / (range * range);
            let pixels = (focal * (half / d2.max(0.01)).sqrt())
                .min(1.5 + remaining * (14. + 85. * remaining));
            let Some((lod, morph)) = level(pixels) else {
                continue;
            };
            let bounds = Bounds {
                center: site.center,
                extent: x.abs() + y.abs() + z.abs(),
            };
            let camera = frustum.intersects(bounds);
            let shadow = shadows && sun.intersects(bounds);
            // Put the intersection of the two frusta in the middle. Both
            // passes can then draw contiguous, overlapping instance ranges.
            let pass = match (camera, shadow) {
                (true, false) => 0,
                (true, true) => 1,
                (false, true) => 2,
                _ => continue,
            };
            let priority = if camera { pixels } else { pixels * 0.5 };
            selected.push(((site.variant * 3 + lod) * 3 + pass, priority, site, morph));
        }
        if selected.len() > CAP {
            selected.select_nth_unstable_by(CAP, |a, b| b.1.total_cmp(&a.1));
            selected.truncate(CAP);
        }
        selected.sort_unstable_by_key(|item| item.0);
        let mut counts = [[0u32; 3]; GROUPS];
        let mut data = Vec::with_capacity(selected.len());
        for (key, _, site, morph) in selected {
            counts[key / 3][key % 3] += 1;
            data.push(Instance {
                center_morph: site.center.extend(morph).into(),
                axes_tint: std::array::from_fn(|i| site.axes[i].extend(site.tint[i]).into()),
            });
        }
        if !data.is_empty() {
            r.queue
                .write_buffer(&self.stream, 0, bytemuck::cast_slice(&data));
        }
        Frame::from_counts(counts, &self.ranges)
    }

    pub(crate) fn draw<'a>(
        &'a self,
        frame: &Frame,
        pass: &mut wgpu::RenderPass<'a>,
        camera: &'a wgpu::BindGroup,
        lighting: Option<&'a wgpu::BindGroup>,
    ) {
        if frame.batches.is_empty() {
            return;
        }
        if let Some(group) = lighting {
            pass.set_pipeline(&self.lit);
            self.bind_defaults(pass);
            pass.set_bind_group(3, group, &[]);
        } else {
            pass.set_pipeline(&self.depth);
        }
        pass.set_bind_group(0, camera, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_vertex_buffer(1, self.stream.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        for batch in &frame.batches {
            let range = if lighting.is_some() {
                &batch.camera
            } else {
                &batch.shadow
            };
            if !range.is_empty() {
                pass.draw_indexed(self.ranges[batch.group].clone(), 0, range.clone());
            }
        }
    }
}

impl Frame {
    fn from_counts(counts: [[u32; 3]; GROUPS], ranges: &[Range<u32>; GROUPS]) -> Self {
        let mut frame = Self::default();
        let mut start = 0;
        for (group, [lit, both, depth]) in counts.into_iter().enumerate() {
            let end = start + lit + both + depth;
            if start == end {
                continue;
            }
            let camera = start..start + lit + both;
            let shadow = start + lit..end;
            frame.draws += usize::from(!camera.is_empty());
            frame.instances += camera.len();
            frame.triangles += (camera.len() * ranges[group].len() / 3) as u64;
            frame.batches.push(Batch {
                group,
                camera,
                shadow,
            });
            start = end;
        }
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projected_size_selects_a_fully_morphed_mesh_at_each_switch() {
        assert_eq!(level(1.49), None);
        for (lod, lower, upper) in [(0, 46., 72.), (1, 14., 24.), (2, 1.5, 4.)] {
            assert_eq!(level(lower), Some((lod, 1.)));
            assert_eq!(level((lower + upper) * 0.5), Some((lod, 0.5)));
            assert_eq!(level(upper), Some((lod, 0.)));
            if lod < 2 {
                assert_eq!(level(lower - 0.01), Some((lod + 1, 0.)));
            }
        }
    }

    #[test]
    fn shared_upload_counts_only_primary_view_and_keeps_offscreen_casters() {
        let mut counts = [[0; 3]; GROUPS];
        counts[0] = [2, 3, 1];
        counts[4] = [0, 0, 2];
        counts[8] = [1, 0, 0];
        let ranges = std::array::from_fn(|i| 0..3 * [1152, 288, 72][i % 3]);
        let frame = Frame::from_counts(counts, &ranges);
        assert_eq!(frame.instances, 6);
        assert_eq!(frame.draws, 2);
        assert_eq!(frame.triangles, 5 * 1152 + 72);
        assert_eq!(frame.batches[0].camera, 0..5);
        assert_eq!(frame.batches[0].shadow, 2..6);
        assert_eq!(frame.batches[1].shadow, 6..8);
        assert_eq!(frame.batches[2].camera, 8..9);
    }
}
