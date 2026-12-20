//! One tree library shared by all sectors. Camera and sun share the same
//! instance upload. Off-camera casters use the cheaper twig geometry.
use crate::{botany, vegetation, world_scene_visible, Bounds, Frustum, Vertex, HDR};
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4};
use std::{mem::size_of, ops::Range};
use wgpu::util::DeviceExt;

const GROUPS: usize = 16; // maple, poplar, fir and bare, two variants, two densities

// The far limits match the end of tree_uses_card in shader.wgsl.
fn distances(tall: bool) -> (f32, f32) {
    if tall {
        (32., 146.)
    } else {
        (16., 54.)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Instance {
    center: [f32; 4],
    x: [f32; 4],
    y: [f32; 4],
    z: [f32; 4],
    foot: [f32; 4],
}

#[derive(Default)]
pub(crate) struct Frame {
    pub total: usize,
    pub close: usize,
    pub triangles: u64,
    buffer: Option<wgpu::Buffer>,
    camera: [Range<u32>; GROUPS],
    sun: [Range<u32>; GROUPS],
}

pub(crate) struct Renderer {
    lit: wgpu::RenderPipeline,
    shadow: wgpu::RenderPipeline,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    ranges: [Range<u32>; GROUPS],
}

impl Renderer {
    pub(crate) fn new(
        device: &wgpu::Device,
        layouts: [&wgpu::BindGroupLayout; 4],
        shader: &wgpu::ShaderModule,
    ) -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut ranges = std::array::from_fn(|_| 0..0);
        for group in 0..12 {
            let (v, faces) = botany::tree(group / 4, (group / 2) % 2, group % 2 == 0);
            let start = indices.len() as u32;
            let base = vertices.len() as u32;
            indices.extend(faces.iter().map(|i| i + base));
            ranges[group] = start..indices.len() as u32;
            if group < 4 {
                let start = indices.len() as u32;
                for t in faces.chunks_exact(3) {
                    if v[t[0] as usize].color[3] == 0. {
                        indices.extend(t.iter().map(|i| i + base));
                    }
                }
                ranges[12 + group] = start..indices.len() as u32;
            }
            vertices.extend(v);
        }
        let pipeline = |shadow: bool| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Tree instances"),
                bind_group_layouts: if shadow { &layouts[..1] } else { &layouts },
                push_constant_ranges: &[],
            });
            let targets = [Some(HDR.into()), Some(HDR.into())];
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor{
                label:Some(if shadow{"Botanical shadows"}else{"Botanical crowns"}),
                layout:Some(&layout),
                vertex:wgpu::VertexState{module:shader,entry_point:if shadow {"vs_tree_shadow"} else {"vs_tree"},
                    buffers:&[
                        wgpu::VertexBufferLayout{array_stride:size_of::<Vertex>() as u64,step_mode:wgpu::VertexStepMode::Vertex,
                        attributes:&wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x2,3=>Float32x4]},
                        wgpu::VertexBufferLayout{array_stride:size_of::<Instance>() as u64,step_mode:wgpu::VertexStepMode::Instance,
                        attributes:&wgpu::vertex_attr_array![4=>Float32x4,5=>Float32x4,6=>Float32x4,7=>Float32x4,8=>Float32x4]},
                    ]},
                fragment:Some(wgpu::FragmentState{module:shader,
                    entry_point:if shadow {"fs_tree_shadow"} else {"fs_tree"},
                    targets:if shadow {&[]} else {&targets}}),
                primitive:wgpu::PrimitiveState::default(),
                depth_stencil:Some(wgpu::DepthStencilState{format:wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled:true,depth_compare:wgpu::CompareFunction::LessEqual,stencil:Default::default(),
                    bias:if shadow{wgpu::DepthBiasState{constant:2,slope_scale:1.4,clamp:0.}}else{Default::default()}}),
                multisample:Default::default(), multiview:None,
            })
        };
        Self {
            lit: pipeline(false),
            shadow: pipeline(true),
            vertices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Tree branch and blade vertices"),
                contents: bytemuck::cast_slice(&vertices),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            indices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Tree branches and blades"),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            }),
            ranges,
        }
    }

    pub(crate) fn prepare(&self, r: &crate::Renderer, view: &Frustum) -> Frame {
        let eye = r.camera.eye();
        let sun = r
            .graphics()
            .casts_shadows()
            .then(|| Frustum::new(r.shadow_matrix()));
        let sites = r.cover.trees.iter().chain(r.sectors.values().flat_map(|s| {
            s.cover.trees.iter().filter(|t| {
                s.custom
                    || t.pose != glam::Mat4::IDENTITY
                    || world_scene_visible(Some(t.owner), r.active_world_scenes.as_ref())
            })
        }));
        let mut camera: [Vec<Instance>; GROUPS] = Default::default();
        let mut shadow: [Vec<Instance>; GROUPS] = Default::default();
        let mut frame = Frame::default();
        for site in sites.filter(|s| s.visible) {
            let center = site.pose.transform_point3(site.center);
            let extent = if site.prop.is_some() {
                let m = glam::Mat3::from_mat4(site.pose);
                m.x_axis.abs() * site.size.x
                    + m.y_axis.abs() * site.size.y
                    + m.z_axis.abs() * site.size.z
            } else {
                site.size
            };
            let gap = ((eye - center).abs() - extent).max(Vec3::ZERO).length();
            let (close_limit, far_limit) = distances(site.tall);
            // The tip bends toward the original trunk at its base. Include
            // this displacement and wind when rejecting a whole instance.
            let graft = site.base.distance(site.center - Vec3::Y * site.size.y);
            if gap > far_limit + graft + 0.3 {
                continue;
            }
            let bounds = Bounds {
                center,
                extent: Vec3::splat(site.size.length() + graft + 0.3),
            };
            let visible = view.intersects(bounds);
            let caster = sun.as_ref().is_some_and(|s| s.intersects(bounds));
            if !visible && !caster {
                continue;
            }
            let seed = site.seed;
            let (s, c) = (seed * std::f32::consts::PI).sin_cos();
            // Rotate the template inside the original footprint. Rotating
            // the scaled crown can swing its long axis out over the road.
            let x = site.pose.transform_vector3(Vec3::new(c, 0., s) * site.size);
            let y = site.pose.transform_vector3(Vec3::Y * site.size.y);
            let z = site
                .pose
                .transform_vector3(Vec3::new(-s, 0., c) * site.size);
            let base = site.pose.transform_point3(site.base) - center + y;
            let mut instance = Instance {
                center: center.extend(1.).into(),
                x: x.extend(1. + 0.075 * seed).into(),
                y: y.extend(1. - 0.14 * seed).into(),
                z: z.extend(1. - 0.09 * seed).into(),
                foot: Vec4::from((base, if site.tall { 3. } else { site.species as f32 })).into(),
            };
            let group = if site.bare { 12 } else { site.species * 4 } + usize::from(seed > 0.) * 2;
            if caster {
                shadow[group + 1].push(instance);
            }
            if visible {
                let limit = close_limit.min(site.size.max_element() * 3.8);
                let masks = vegetation::lod_masks(gap, limit);
                for (lod, mask) in masks.into_iter().enumerate() {
                    if mask != 0. {
                        instance.center[3] = mask;
                        camera[group + lod].push(instance);
                    }
                }
                frame.close += usize::from(masks[0] != 0.);
                frame.total += 1;
            }
        }
        if frame.total == 0 && shadow.iter().all(Vec::is_empty) {
            return frame;
        }
        let mut instances = Vec::new();
        for i in 0..GROUPS {
            frame.triangles += (camera[i].len() * self.ranges[i].len() / 3) as u64;
            let start = instances.len() as u32;
            instances.append(&mut camera[i]);
            frame.camera[i] = start..instances.len() as u32;
            let start = instances.len() as u32;
            instances.append(&mut shadow[i]);
            frame.sun[i] = start..instances.len() as u32;
        }
        frame.buffer = Some(
            r.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("Visible tree transforms"),
                    contents: bytemuck::cast_slice(&instances),
                    usage: wgpu::BufferUsages::VERTEX,
                }),
        );
        frame
    }

    pub(crate) fn draw<'a>(
        &'a self,
        r: &'a crate::Renderer,
        frame: &'a Frame,
        pass: &mut wgpu::RenderPass<'a>,
        sun: Option<&'a wgpu::BindGroup>,
    ) {
        let Some(buffer) = &frame.buffer else { return };
        let ranges = if let Some(camera) = sun {
            pass.set_pipeline(&self.shadow);
            pass.set_bind_group(0, camera, &[]);
            &frame.sun
        } else {
            pass.set_pipeline(&self.lit);
            pass.set_bind_group(0, &r.camera_group, &[]);
            r.world().outcrops.bind_defaults(pass);
            pass.set_bind_group(3, &r.world().graphics.group, &[]);
            &frame.camera
        };
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.set_vertex_buffer(1, buffer.slice(..));
        pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint32);
        for (index, instances) in ranges.iter().enumerate() {
            if !instances.is_empty() {
                pass.draw_indexed(self.ranges[index].clone(), 0, instances.clone());
            }
        }
    }
}
