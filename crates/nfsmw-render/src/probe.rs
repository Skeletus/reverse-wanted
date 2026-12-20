//! Rolling environment capture. One face per frame after initialization.
//! Only resident world geometry participates, so cars cannot reflect themselves.
use super::*;
pub(super) struct Probe {
    filter: wgpu::RenderPipeline,
    levels: Vec<Vec<(wgpu::TextureView, wgpu::BindGroup)>>,
    pub sampler: wgpu::Sampler,
    pub view: wgpu::TextureView,
    faces: Vec<(wgpu::TextureView, wgpu::Buffer, wgpu::BindGroup)>,
    depth: wgpu::TextureView,
    pipeline: wgpu::RenderPipeline,
    next: Cell<usize>,
    previous: Cell<Option<(Vec3, f32)>>,
}
impl Probe {
    pub fn new(
        d: &wgpu::Device,
        camera: &wgpu::BindGroupLayout,
        layout: &wgpu::PipelineLayout,
        shader: &wgpu::ShaderModule,
    ) -> Self {
        let texture = d.create_texture(&wgpu::TextureDescriptor {
            label: Some("local reflections"),
            size: wgpu::Extent3d {
                width: 256,
                height: 256,
                depth_or_array_layers: 6,
            },
            format: HDR,
            mip_level_count: 8,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::Cube),
            ..Default::default()
        });
        // Downsample premultiplied linear radiance and sky coverage together.
        // Each rolling face updates only its own 128..2 mip chain.
        let shader_filter = d.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("probe filter"),
            source: wgpu::ShaderSource::Wgsl(include_str!("vehicle_maps.wgsl").into()),
        });
        let filter = d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("probe roughness pyramid"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader_filter,
                entry_point: "vs",
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader_filter,
                entry_point: "mip",
                targets: &[Some(HDR.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
        });
        let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
            min_filter: wgpu::FilterMode::Linear,
            mag_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let level = |face, mip| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_array_layer: face,
                array_layer_count: Some(1),
                base_mip_level: mip,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let layout_filter = filter.get_bind_group_layout(0);
        let levels = (0..6)
            .map(|face| {
                (1..8)
                    .map(|mip| {
                        let group = d.create_bind_group(&wgpu::BindGroupDescriptor {
                            label: Some("probe mip"),
                            layout: &layout_filter,
                            entries: &[
                                view_entry(0, &level(face, mip - 1)),
                                wgpu::BindGroupEntry {
                                    binding: 1,
                                    resource: wgpu::BindingResource::Sampler(&sampler),
                                },
                            ],
                        });
                        (level(face, mip), group)
                    })
                    .collect()
            })
            .collect();
        let faces = (0..6)
            .map(|i| {
                let face = level(i, 0);
                let buffer = d.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("probe camera"),
                    size: std::mem::size_of::<CameraUniform>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let group = d.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("probe"),
                    layout: camera,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: buffer.as_entire_binding(),
                    }],
                });
                (face, buffer, group)
            })
            .collect();
        let depth = target(
            d,
            [256; 2],
            wgpu::TextureFormat::Depth32Float,
            "probe depth",
        );
        let pipeline=d.create_render_pipeline(&wgpu::RenderPipelineDescriptor{
 label:Some("local radiance"),layout:Some(layout),
 vertex:wgpu::VertexState{module:shader,entry_point:"vs_world",buffers:&[wgpu::VertexBufferLayout{array_stride:std::mem::size_of::<Vertex>() as u64,step_mode:wgpu::VertexStepMode::Vertex,attributes:&wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x2,3=>Float32x4]}]},
 fragment:Some(wgpu::FragmentState{module:shader,entry_point:"fs_probe",targets:&[Some(HDR.into())]}),primitive:Default::default(),
 depth_stencil:Some(wgpu::DepthStencilState{format:wgpu::TextureFormat::Depth32Float,depth_write_enabled:true,depth_compare:wgpu::CompareFunction::Less,stencil:Default::default(),bias:Default::default()}),
 multisample:Default::default(),multiview:None});
        Self {
            view,
            filter,
            levels,
            sampler,
            faces,
            depth,
            pipeline,
            next: Cell::new(0),
            previous: Cell::new(None),
        }
    }
    pub fn update(
        &self,
        r: &Renderer,
        encoder: &mut wgpu::CommandEncoder,
        sun: Vec3,
        cfg: GraphicsSettings,
        wind: [f32; 4],
    ) {
        if cfg.quality == Quality::Low || cfg.reflections == 0. {
            self.previous.set(None);
            return;
        }
        let eye = r.camera.eye();
        let pos = if r.camera.distance < 12. {
            // Keep all six faces centered on the tracked body. Chase-camera
            // look-ahead, suspension bounce of the camera and inspection
            // orbits must not relocate the probe independently of the car.
            let target = r.camera.target;
            r.meshes
                .iter()
                .filter(|m| m.prop_visible && !m.traffic_slot && m.surface == Surface::Paint)
                .map(|m| m.model_matrix.w_axis.truncate())
                .find(|center| center.distance_squared(target) < 4.0 * 4.0)
                .map_or(target + Vec3::Y * 0.75, |center| center + Vec3::Y * 1.1)
        } else {
            eye
        };
        let reset = self
            .previous
            .replace(Some((pos, cfg.hour)))
            .is_none_or(|(old, t)| old.distance(pos) > 18. || (t - cfg.hour).abs() > 0.2);
        let count = if reset {
            6
        } else if cfg.quality == Quality::High {
            2
        } else {
            1
        };
        for _ in 0..count {
            let i = self.next.get();
            self.next.set((i + 1) % 6);
            let (face, buf, group) = &self.faces[i];
            let forward = [
                Vec3::X,
                Vec3::NEG_X,
                Vec3::Y,
                Vec3::NEG_Y,
                Vec3::Z,
                Vec3::NEG_Z,
            ][i];
            let up = match i {
                2 => Vec3::NEG_Z,
                3 => Vec3::Z,
                _ => Vec3::Y,
            };
            let matrix = Mat4::from_scale(Vec3::new(-1., 1., 1.))
                * Mat4::perspective_rh(std::f32::consts::FRAC_PI_2, 1., 0.3, 125.)
                * Mat4::look_at_rh(pos, pos + forward, up);
            let frustum = Frustum::new(matrix);
            r.queue.write_buffer(
                buf,
                0,
                bytemuck::bytes_of(&CameraUniform {
                    matrix: matrix.to_cols_array_2d(),
                    eye: sun.extend(cfg.sun).to_array(),
                    wind,
                    weather: cfg.weather(),
                }),
            );
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("reflection face"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: face,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, group, &[]);
            for mesh in r
                .meshes
                .iter()
                .chain(r.sectors.values().flat_map(|s| s.meshes.iter()))
            {
                if mesh.world_scene.is_none()
                    || mesh.transparent
                    || !mesh.prop_visible
                    || mesh.model_matrix != Mat4::IDENTITY
                    || !mesh.detail_visible(eye, r.graphics().detail_distance)
                    || !frustum.intersects(mesh.bounds)
                {
                    continue;
                }
                pass.set_bind_group(1, &mesh.material, &[]);
                pass.set_bind_group(2, &mesh.model_group, &[]);
                pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(mesh.caster_range(eye), 0, 0..1);
            }
            drop(pass);
            for (view, group) in &self.levels[i] {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("filter probe face"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                pass.set_pipeline(&self.filter);
                pass.set_bind_group(0, group, &[]);
                pass.draw(0..3, 0..1);
            }
        }
    }
}
