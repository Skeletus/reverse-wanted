//! All controls, typography and gradients share one atlas and draw call.
use super::{lettering::*, Layout, Rect, Screen};
use bytemuck::{Pod, Zeroable};
use wgpu::util::{DeviceExt, TextureDataOrder};

pub(super) type Color = [f32; 4];
const MAX_VERTICES: usize = 6 * 512;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 2],
    uv: [f32; 2],
    color: Color,
}

pub(crate) struct Overlay {
    pipeline: wgpu::RenderPipeline,
    atlas: wgpu::BindGroup,
    vertices: wgpu::Buffer,
    staging: Vec<Vertex>,
}

impl Overlay {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Self {
        let label = Some("studio overlay");
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label,
            source: wgpu::ShaderSource::Wgsl(include_str!("overlay.wgsl").into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label,
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs",
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x4],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs",
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
        });

        // Box-filter the coverage once. Small button captions have a stable
        // stroke weight even when rendered at a fraction of the design size.
        let mut mask = atlas();
        let mut start = 0;
        let mut size = SIDE as usize;
        let levels = 5;
        for _ in 1..levels {
            let end = mask.len();
            for row in (0..size).step_by(2) {
                for column in (0..size).step_by(2) {
                    let i = start + row * size + column;
                    let sum = [i, i + 1, i + size, i + size + 1]
                        .map(|p| u16::from(mask[p]))
                        .iter()
                        .sum::<u16>();
                    mask.push(((sum + 2) / 4) as u8);
                }
            }
            start = end;
            size /= 2;
        }
        let image = device.create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label,
                size: wgpu::Extent3d {
                    width: SIDE,
                    height: SIDE,
                    depth_or_array_layers: 1,
                },
                mip_level_count: levels,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::R8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            TextureDataOrder::LayerMajor,
            &mask,
        );
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let atlas = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(
                        &image.create_view(&Default::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let vertices = device.create_buffer(&wgpu::BufferDescriptor {
            label,
            size: (MAX_VERTICES * std::mem::size_of::<Vertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            pipeline,
            atlas,
            vertices,
            staging: Vec::with_capacity(MAX_VERTICES),
        }
    }

    pub(crate) fn draw(
        &mut self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: [u32; 2],
        screen: Screen<'_>,
        opacity: f32,
    ) {
        self.staging.clear();
        Canvas {
            l: Layout::new(size),
            opacity,
            vertices: &mut self.staging,
        }
        .paint(screen);
        debug_assert!(self.staging.len() <= MAX_VERTICES);
        queue.write_buffer(&self.vertices, 0, bytemuck::cast_slice(&self.staging));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("studio overlay"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.atlas, &[]);
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        pass.draw(0..self.staging.len() as u32, 0..1);
    }
}

pub(super) struct Canvas<'a> {
    pub l: Layout,
    pub opacity: f32,
    vertices: &'a mut Vec<Vertex>,
}

impl Canvas<'_> {
    fn quad(
        &mut self,
        [x, y, w, h]: Rect,
        skew: f32,
        [u, v, s, t]: Rect,
        top: Color,
        bottom: Color,
    ) {
        for [i, j] in [[0., 0.], [1., 0.], [0., 1.], [0., 1.], [1., 0.], [1., 1.]] {
            let mut color = if j == 0. { top } else { bottom };
            color[3] *= self.opacity;
            self.vertices.push(Vertex {
                position: [
                    (x + i * w + (0.5 - j) * skew) * 2. / self.l.w - 1.,
                    1. - (y + j * h) * 2. / self.l.h,
                ],
                uv: [(u + s * i) / (SIDE as f32), (v + t * j) / (SIDE as f32)],
                color,
            });
        }
    }
    pub fn band(&mut self, rect: Rect, skew: f32, color: Color) {
        self.quad(rect, skew, [64., 64., 0., 0.], color, color);
    }
    pub fn gradient(&mut self, y: f32, h: f32, from: f32, to: f32) {
        self.quad(
            [0., y, self.l.w, h],
            0.,
            [64., 64., 0., 0.],
            [0., 0., 0., from],
            [0., 0., 0., to],
        );
    }
    /// The rectangle provides cap height and maximum width. 'anchor' is
    /// 0/0.5/1 for left/center/right; the italic is a shear about mid-cap.
    pub fn text(&mut self, [x, y, w, h]: Rect, anchor: f32, c: Color, label: &str) {
        let bytes = label.bytes().take(64).map(|b| b.to_ascii_uppercase());
        let spacing = if h < 19. { 2.6 } else { 1.65 };
        let width = bytes.clone().map(|b| glyph(b).0 + spacing).sum::<f32>() - spacing;
        if width <= 0. {
            return;
        }
        let y = (y * self.l.scale).round() / self.l.scale;
        let sy = (h * self.l.scale).round().max(1.) / (self.l.scale * CAP);
        let sx = (w / width).min(if h < 19. { sy } else { sy * 0.9 });
        let lean = if h < 19. { 0. } else { 0.195 };
        let mut pen = x + anchor * (w - width * sx);
        let pad = BORDER / SCALE;
        for b in bytes {
            let (advance, path) = glyph(b);
            if !path.is_empty() {
                let [u, v] = origin(b).map(|v| v as f32);
                let extent = (advance + 2. * pad) * SCALE;
                let height = (CAP + 2. * pad) * sy;
                self.quad(
                    [pen - pad * sx, y - pad * sy, extent * sx / SCALE, height],
                    height * lean,
                    [u, v, extent, (CAP + 2. * pad) * SCALE],
                    c,
                    c,
                );
            }
            pen += (advance + spacing) * sx;
        }
    }
}
