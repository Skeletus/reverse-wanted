//! The studio borrows the resident player's local meshes and material bindings.
//! Only the transient depth and HDR attachments are overwritten. Its camera,
//! lights, and time never enter the driving uniforms or the rolling street probe.
use super::*;
use menu::Screen;
mod camera;

pub(super) const SHOTS: u64 = 6;
pub(super) const SHOT_SECONDS: f32 = 2.65;

pub(super) fn supports_msaa(adapter: &wgpu::Adapter) -> bool {
    use wgpu::TextureFormatFeatureFlags as Flags;
    adapter
        .get_texture_format_features(HDR)
        .flags
        .contains(Flags::MULTISAMPLE_X4 | Flags::MULTISAMPLE_RESOLVE)
        && adapter
            .get_texture_format_features(wgpu::TextureFormat::Depth32Float)
            .flags
            .contains(Flags::MULTISAMPLE_X4)
}

// Resolve the direct and mirrored car sequentially, sharing one pair of
// multisample attachments. Above 1080p keep the existing edge filter alone.
struct Msaa {
    opaque: wgpu::RenderPipeline,
    transparent: wgpu::RenderPipeline,
    targets: Option<(wgpu::TextureView, wgpu::TextureView)>,
}

impl Msaa {
    fn prepare(&mut self, device: &wgpu::Device, [width, height]: [u32; 2]) {
        if width.saturating_mul(height) > 1920 * 1080 {
            return;
        }
        self.targets.get_or_insert_with(|| {
            let create = |format| {
                device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some("Showroom vehicle MSAA"),
                        size: wgpu::Extent3d {
                            width,
                            height,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 4,
                        dimension: wgpu::TextureDimension::D2,
                        format,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                        view_formats: &[],
                    })
                    .create_view(&Default::default())
            };
            (create(HDR), create(wgpu::TextureFormat::Depth32Float))
        });
    }
}

/// Camera destinations for the player-facing interface. Pause indices follow
/// the two-column reading order of the cards, starting in the upper left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Showroom {
    Main,
    Settings,
    Loading,
    Play(usize),
    Garage(usize),
    Inspect(u8),
    Blacklist(usize),
    Progression(usize),
    Front,
    Side,
    Rear,
    Wheel,
    Paint,
    Spoiler,
    Hood,
}

#[derive(Default)]
pub(super) struct Car {
    meshes: std::ops::Range<usize>,
    lift: f32,
    sag: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniform {
    vp: [[f32; 4]; 4],
    inverse: [[f32; 4]; 4],
    eye: [f32; 4],
    tint: [f32; 4],
    right: [f32; 4],
    viewport: [f32; 4],
    offsets: [f32; 4],
    print: [f32; 4],
}

pub(super) struct Studio {
    preview: Option<(Car, Vec<GpuMesh>)>,
    director: camera::Director,
    overlay: menu::Overlay,
    uniform: wgpu::Buffer,
    scene: wgpu::BindGroup,
    opaque: wgpu::RenderPipeline,
    transparent: wgpu::RenderPipeline,
    msaa: Option<Msaa>,
    composite: wgpu::RenderPipeline,
    inputs: wgpu::BindGroup,
    fade: wgpu::RenderPipeline,
}

impl Car {
    fn from_meshes(all: &[GpuMesh], meshes: std::ops::Range<usize>) -> Result<Self> {
        let parts = all
            .get(meshes.clone())
            .ok_or("invalid studio player mesh range")?;
        let bottom = |part: &GpuMesh| part.bounds.center.y - part.bounds.extent.y;
        let ground = parts
            .iter()
            .filter(|p| p.surface == Surface::Tread)
            .map(bottom)
            .reduce(f32::min)
            .or_else(|| parts.iter().map(bottom).reduce(f32::min))
            .unwrap_or(0.);
        Ok(Car {
            meshes,
            lift: -ground,
            sag: 0.,
        })
    }
}

impl Renderer {
    pub fn set_studio_car(&mut self, meshes: std::ops::Range<usize>) -> Result<()> {
        self.studio_car = Car::from_meshes(&self.meshes, meshes)?;
        Ok(())
    }
    pub fn set_studio_suspension(&mut self, travel: f32) {
        self.studio_car.sag = travel;
    }

    /// Retain one local-space preview without replacing the paused drive, HUD
    /// or its streamed sectors. Clear it to borrow the resident player again.
    pub fn set_showroom_preview(&mut self, scene: Option<Scene>) -> Result<()> {
        let Some(scene) = scene else {
            if let Some(studio) = &mut self.studio {
                studio.preview = None;
            }
            return Ok(());
        };
        validate(&scene)?;
        let (meshes, _, _) = Self::upload_scene(
            &self.device,
            &self.queue,
            &self.model_layout,
            &self.material_layout,
            scene,
        )?;
        let car = Car::from_meshes(&meshes, 0..meshes.len())?;
        self.prepare_studio().preview = Some((car, meshes));
        Ok(())
    }

    /// Draw the room into a renderer-format target before host UI composition.
    /// This path works while world shaders and scene uploads are in flight.
    #[allow(clippy::too_many_arguments)]
    pub fn render_showroom_target(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        shot: Showroom,
        elapsed_seconds: f32,
        motion: bool,
        opacity: f32,
    ) {
        if let Some(world) = self.world.get_mut() {
            world.graphics.freeze_clock(true);
        }
        let previous = self.set_target_size(size);
        self.prepare_studio();
        let s = self.studio.as_mut().unwrap();
        if let Some(msaa) = &mut s.msaa {
            msaa.prepare(&self.device, self.depth_size);
        }
        let car = s.preview.as_ref().map_or(&self.studio_car, |(car, _)| car);
        let info = s.director.showroom_uniform(
            shot,
            elapsed_seconds,
            motion,
            car,
            self.depth_size,
            opacity,
        );
        self.encode_studio(encoder, view, &info, true);
        [self.config.width, self.config.height] = previous;
    }

    pub fn render_studio(
        &mut self,
        screen: Screen<'_>,
        opacity: f32,
    ) -> std::result::Result<(), wgpu::SurfaceError> {
        let frame = self.surface_frame()?;
        if let Some(world) = self.world.get_mut() {
            world.graphics.freeze_clock(true);
        }
        self.draw_studio(&frame.texture, screen, opacity);
        frame.present();
        Ok(())
    }
    pub fn capture_studio(&mut self, screen: Screen<'_>, path: &std::path::Path) -> Result<()> {
        let texture = self.studio_target([self.config.width, self.config.height]);
        self.draw_studio(&texture, screen, 1.);
        self.capture_texture(&texture, path)
    }
    pub fn capture_showroom(
        &mut self,
        shot: Showroom,
        size: [u32; 2],
        path: &std::path::Path,
    ) -> Result<()> {
        let texture = self.studio_target(size);
        let target = texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.render_showroom_target(&mut encoder, &target, size, shot, 0., false, 1.);
        self.queue.submit([encoder.finish()]);
        self.capture_texture(&texture, path)
    }
    fn studio_target(&self, [width, height]: [u32; 2]) -> wgpu::Texture {
        self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Showroom capture"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    }
    fn prepare_studio(&mut self) -> &mut Studio {
        let targets = &self.targets;
        self.studio.get_or_insert_with(|| {
            Box::new(Studio::new(
                &self.device,
                &self.queue,
                self.config.format,
                &self.material_layout,
                targets,
                self.studio_msaa,
            ))
        })
    }
    pub(super) fn fade_gameplay(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        opacity: f32,
    ) {
        let studio = self.prepare_studio();
        let mut pass = screen_pass(encoder, view, wgpu::LoadOp::Load);
        pass.set_pipeline(&studio.fade);
        let k = opacity.clamp(0., 1.) as f64;
        pass.set_blend_constant(wgpu::Color {
            r: k,
            g: k,
            b: k,
            a: 1.,
        });
        pass.draw(0..3, 0..1);
    }
    fn draw_studio(&mut self, target: &wgpu::Texture, screen: Screen<'_>, opacity: f32) {
        self.prepare_studio();
        let s = self.studio.as_mut().unwrap();
        let size = [target.width(), target.height()];
        let info = s.director.uniform(screen, &self.studio_car, size, opacity);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let view = target.create_view(&Default::default());
        self.encode_studio(&mut encoder, &view, &info, false);
        self.studio.as_mut().unwrap().overlay.draw(
            &self.queue,
            &mut encoder,
            &view,
            size,
            screen,
            opacity,
        );
        self.queue.submit(Some(encoder.finish()));
    }
    fn encode_studio(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        info: &Uniform,
        preview: bool,
    ) {
        let s = self.studio.as_ref().unwrap();
        let hdr = &self.targets;
        self.queue
            .write_buffer(&s.uniform, 0, bytemuck::bytes_of(info));
        let eye = Vec4::from(info.eye).truncate();
        let meshes = match &s.preview {
            Some((_, meshes)) if preview => meshes.as_slice(),
            _ => &self.meshes[self.studio_car.meshes.clone()],
        };
        let mut pieces: Vec<_> = meshes.iter().collect();
        pieces.sort_by(|a, b| {
            a.transparent.cmp(&b.transparent).then_with(|| {
                if a.transparent {
                    b.center
                        .distance_squared(eye)
                        .total_cmp(&a.center.distance_squared(eye))
                } else {
                    std::cmp::Ordering::Equal
                }
            })
        });
        // Re-project the actual car through the floor. The two views occupy
        // attachment slots normally used for street color and normals.
        for (mirror, view) in [&hdr.color, &hdr.normals].into_iter().enumerate() {
            let mut color = attachment(view, wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT));
            let mut depth = &self.depth;
            let mut opaque = &s.opaque;
            let mut transparent = &s.transparent;
            if let Some(msaa) = s.msaa.as_ref().filter(|_| preview) {
                if let Some((image, z)) = &msaa.targets {
                    color.view = image;
                    color.resolve_target = Some(view);
                    color.ops.store = wgpu::StoreOp::Discard;
                    depth = z;
                    opaque = &msaa.opaque;
                    transparent = &msaa.transparent;
                }
            }
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Showroom vehicle"),
                color_attachments: &[Some(color)],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &s.scene, &[]);
            pass.set_pipeline(opaque);
            let mut glass = false;
            for m in &pieces {
                if m.transparent && !glass {
                    pass.set_pipeline(transparent);
                    glass = true;
                }
                pass.set_bind_group(1, &m.material, &[]);
                pass.set_vertex_buffer(0, m.vertices.slice(..));
                pass.set_index_buffer(m.indices.slice(..), wgpu::IndexFormat::Uint32);
                let id = (mirror as u32) * 2 + u32::from(m.wheel);
                pass.draw_indexed(0..m.count, 0, id..id + 1);
            }
        }
        {
            let mut pass = screen_pass(encoder, view, wgpu::LoadOp::Clear(wgpu::Color::BLACK));
            pass.set_pipeline(&s.composite);
            pass.set_bind_group(0, &s.scene, &[]);
            pass.set_bind_group(1, &s.inputs, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

fn attachment(
    view: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPassColorAttachment<'_> {
    wgpu::RenderPassColorAttachment {
        view,
        resolve_target: None,
        ops: wgpu::Operations {
            load,
            store: wgpu::StoreOp::Store,
        },
    }
}
fn screen_pass<'a>(
    encoder: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPass<'a> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("Showroom composite"),
        color_attachments: &[Some(attachment(view, load))],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
    })
}

impl Studio {
    pub(super) fn resize(&mut self, device: &wgpu::Device, hdr: &graphics::Targets) {
        if let Some(msaa) = &mut self.msaa {
            msaa.targets = None;
        }
        self.inputs = Self::inputs(device, &self.composite, hdr);
    }

    fn inputs(
        d: &wgpu::Device,
        pipeline: &wgpu::RenderPipeline,
        hdr: &graphics::Targets,
    ) -> wgpu::BindGroup {
        d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Showroom direct and reflected radiance"),
            layout: &pipeline.get_bind_group_layout(1),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&hdr.color),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&hdr.normals),
                },
            ],
        })
    }
    fn new(
        d: &wgpu::Device,
        q: &wgpu::Queue,
        format: wgpu::TextureFormat,
        materials: &wgpu::BindGroupLayout,
        hdr: &graphics::Targets,
        supports_msaa: bool,
    ) -> Self {
        let uniform = d.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Studio camera and rig"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let prints: [&[u8]; 4] = [
            include_bytes!("studio/play.png"),
            include_bytes!("studio/garage.png"),
            include_bytes!("studio/progression.png"),
            include_bytes!("studio/settings.png"),
        ];
        let atlas = d.create_texture(&wgpu::TextureDescriptor {
            label: Some("Rockport screen prints"),
            size: wgpu::Extent3d {
                width: 887,
                height: 1774,
                depth_or_array_layers: prints.len() as u32,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (layer, bytes) in prints.into_iter().enumerate() {
            let print = image::load_from_memory(bytes)
                .expect("embedded studio print")
                .into_rgba8();
            assert_eq!(print.dimensions(), (atlas.width(), atlas.height()));
            let mut dst = atlas.as_image_copy();
            dst.origin.z = layer as u32;
            q.write_texture(
                dst,
                &print,
                wgpu::ImageDataLayout {
                    bytes_per_row: Some(4 * atlas.width()),
                    ..Default::default()
                },
                wgpu::Extent3d {
                    depth_or_array_layers: 1,
                    ..atlas.size()
                },
            );
        }
        let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let shader = |source: &'static str| {
            d.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Showroom"),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            })
        };
        let vehicle = shader(concat!(
            include_str!("lighting.wgsl"),
            include_str!("finish.wgsl"),
            include_str!("studio/rig.wgsl"),
            include_str!("studio/vehicle.wgsl")
        ));
        let room = shader(concat!(
            include_str!("lighting.wgsl"),
            include_str!("studio/rig.wgsl"),
            include_str!("studio/room.wgsl")
        ));
        let scene_layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Showroom rig and art"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let image_entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let images = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Vehicle and mirror images"),
            entries: &[image_entry(0), image_entry(1)],
        });
        let resolve = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Showroom resolve"),
            bind_group_layouts: &[&scene_layout, &images],
            push_constant_ranges: &[],
        });
        let fullscreen = |entry: &'static str, blend| {
            d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: (entry == "compose").then_some(&resolve),
                vertex: wgpu::VertexState {
                    module: &room,
                    entry_point: "screen",
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &room,
                    entry_point: entry,
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview: None,
            })
        };
        let fade = fullscreen(
            "black",
            Some(wgpu::BlendState {
                color: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::Zero,
                    dst_factor: wgpu::BlendFactor::Constant,
                    operation: wgpu::BlendOperation::Add,
                },
                alpha: wgpu::BlendComponent::REPLACE,
            }),
        );
        let composite = fullscreen("compose", None);
        let inputs = Self::inputs(d, &composite, hdr);
        let scene = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Showroom lights"),
            layout: &scene_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(
                        &atlas.create_view(&Default::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let layout = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Local vehicle"),
            bind_group_layouts: &[&scene_layout, materials],
            push_constant_ranges: &[],
        });
        let car = |glass: bool, count| {
            d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("Showroom vehicle"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &vehicle,
                    entry_point: "vertex",
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32x4
                        ],
                    }],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &vehicle,
                    entry_point: "finish",
                    targets: &[Some(wgpu::ColorTargetState {
                        format: HDR,
                        blend: glass.then_some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: !glass,
                    depth_compare: wgpu::CompareFunction::LessEqual,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count,
                    ..Default::default()
                },
                multiview: None,
            })
        };
        Self {
            preview: None,
            director: Default::default(),
            overlay: menu::Overlay::new(d, q, format),
            uniform,
            scene,
            opaque: car(false, 1),
            transparent: car(true, 1),
            msaa: supports_msaa.then(|| Msaa {
                opaque: car(false, 4),
                transparent: car(true, 4),
                targets: None,
            }),
            composite,
            inputs,
            fade,
        }
    }
}
