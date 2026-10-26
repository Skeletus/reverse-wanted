//! Installed FEng textures and geometry, composited after the world pass.
//! Layout and animation are supplied by the recovered package adapter; this
//! module neither manufactures artwork nor modifies simulated vehicle state.
use crate::{Result, Texture};
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

#[derive(Clone, Copy, Debug, Default)]
pub struct HudState {
    pub speed_mps: f32,
    pub rpm: f32,
    /// Logical gear: reverse -1, neutral 0, forward 1 and above.
    pub gear: i32,
    /// Absent until a simulated nitrous reservoir exists.
    pub nitrous: Option<f32>,
}

/// Original 0x569730 chooses the next authored dial range with strict bounds.
pub fn tachometer_range(engine_range_rpm: f32) -> f32 {
    if engine_range_rpm < 7000. {
        7000.
    } else if engine_range_rpm < 8000. {
        8000.
    } else if engine_range_rpm < 9000. {
        9000.
    } else {
        10000.
    }
}

/// Ordinary 0x57a670 needle command, in FEng degrees. No display smoothing.
pub fn tachometer_degrees(rpm: f32, engine_range_rpm: f32) -> f32 {
    let mut angle = (rpm / tachometer_range(engine_range_rpm)).clamp(0., 1.) * 228. + 66.;
    if angle > 360. {
        angle -= 360.;
    }
    if angle < 0. {
        angle = 360. - angle;
    }
    angle
}

#[derive(Clone, Debug)]
pub struct HudAssets {
    pub textures: Vec<Texture>,
    /// Original logical viewport; geometry is in its pixel coordinates.
    pub viewport: [f32; 2],
    pub elements: Vec<HudElement>,
}

#[derive(Clone, Debug)]
pub struct HudElement {
    pub texture: usize,
    /// TL, TR, BR, BL in original viewport coordinates.
    pub positions: [[f32; 2]; 4],
    pub uv: [[f32; 2]; 4],
    pub color: [f32; 4],
    pub binding: HudBinding,
}

#[derive(Clone, Debug)]
pub enum HudBinding {
    Static,
    /// Original discrete needle/fill texture sequence, indexed by RPM.
    RpmFrames {
        textures: Vec<usize>,
        minimum: f32,
        maximum: f32,
    },
    /// Original needle geometry rotated about its package pivot.
    RpmRotation {
        pivot: [f32; 2],
        minimum: f32,
        maximum: f32,
        degrees: [f32; 2],
    },
    /// A fixed digit cell, least significant digit has place 0.
    SpeedDigit {
        textures: [usize; 10],
        place: u32,
        mph: bool,
        hide_leading_zero: bool,
    },
    Gear {
        reverse: usize,
        neutral: usize,
        forward: Vec<usize>,
    },
    Nitrous,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct HudVertex {
    position: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
}

fn frame_index(value: f32, minimum: f32, maximum: f32, count: usize) -> usize {
    if count < 2 || !value.is_finite() || maximum <= minimum {
        return 0;
    }
    (((value - minimum) / (maximum - minimum)).clamp(0., 1.) * (count - 1) as f32).floor() as usize
}

fn resolve(element: &HudElement, state: HudState) -> Option<(usize, [[f32; 2]; 4])> {
    let mut texture = element.texture;
    let mut positions = element.positions;
    match &element.binding {
        HudBinding::Static => {}
        HudBinding::RpmFrames {
            textures,
            minimum,
            maximum,
        } => {
            texture = *textures.get(frame_index(state.rpm, *minimum, *maximum, textures.len()))?;
        }
        HudBinding::RpmRotation {
            pivot,
            minimum,
            maximum,
            degrees,
        } => {
            let fraction = ((state.rpm - minimum) / (maximum - minimum)).clamp(0., 1.);
            let (sin, cos) = (degrees[0] + fraction * (degrees[1] - degrees[0]))
                .to_radians()
                .sin_cos();
            for p in &mut positions {
                let x = p[0] - pivot[0];
                let y = p[1] - pivot[1];
                *p = [pivot[0] + x * cos - y * sin, pivot[1] + x * sin + y * cos];
            }
        }
        HudBinding::SpeedDigit {
            textures,
            place,
            mph,
            hide_leading_zero,
        } => {
            // 0x57a540 uses these original constants and truncating 0x7c4b80.
            let units = if *mph { 2.236_99 } else { 3.6 };
            let speed = (state.speed_mps.abs() * units).trunc().max(0.) as u32;
            let divisor = 10_u32.checked_pow(*place)?;
            if *hide_leading_zero && *place > 0 && speed < divisor {
                return None;
            }
            texture = textures[((speed / divisor) % 10) as usize];
        }
        HudBinding::Gear {
            reverse,
            neutral,
            forward,
        } => {
            texture = if state.gear < 0 {
                *reverse
            } else if state.gear == 0 {
                *neutral
            } else {
                *forward.get((state.gear - 1) as usize)?
            };
        }
        HudBinding::Nitrous => {
            let fraction = state.nitrous?.clamp(0., 1.);
            positions[1][0] = positions[0][0] + (positions[1][0] - positions[0][0]) * fraction;
            positions[2][0] = positions[3][0] + (positions[2][0] - positions[3][0]) * fraction;
        }
    }
    Some((texture, positions))
}

fn validate_assets(assets: &HudAssets) -> Result<()> {
    if assets.viewport.iter().any(|v| !v.is_finite() || *v <= 0.) {
        return Err("invalid HUD viewport".into());
    }
    let valid_index = |i: usize| i < assets.textures.len();
    for element in &assets.elements {
        if !valid_index(element.texture)
            || !element
                .positions
                .iter()
                .flatten()
                .chain(element.uv.iter().flatten())
                .chain(element.color.iter())
                .all(|v| v.is_finite())
        {
            return Err("invalid original HUD element".into());
        }
        let valid = match &element.binding {
            HudBinding::Static | HudBinding::Nitrous => true,
            HudBinding::RpmFrames {
                textures,
                minimum,
                maximum,
            } => {
                !textures.is_empty()
                    && textures.iter().all(|&i| valid_index(i))
                    && minimum.is_finite()
                    && maximum.is_finite()
                    && maximum > minimum
            }
            HudBinding::RpmRotation {
                pivot,
                minimum,
                maximum,
                degrees,
            } => {
                pivot.iter().chain(degrees).all(|v| v.is_finite())
                    && minimum.is_finite()
                    && maximum.is_finite()
                    && maximum > minimum
            }
            HudBinding::SpeedDigit {
                textures, place, ..
            } => *place < 3 && textures.iter().all(|&i| valid_index(i)),
            HudBinding::Gear {
                reverse,
                neutral,
                forward,
            } => {
                valid_index(*reverse)
                    && valid_index(*neutral)
                    && !forward.is_empty()
                    && forward.iter().all(|&i| valid_index(i))
            }
        };
        if !valid {
            return Err("invalid original HUD dynamic binding".into());
        }
    }
    Ok(())
}

pub(crate) struct HudRenderer {
    assets: HudAssets,
    groups: Vec<wgpu::BindGroup>,
    pipeline: wgpu::RenderPipeline,
    vertices: wgpu::Buffer,
    draws: Vec<(usize, u32)>,
}

impl HudRenderer {
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        assets: HudAssets,
    ) -> Result<Self> {
        validate_assets(&assets)?;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("original HUD texture"),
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
            ],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("HUD linear clamp"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let mut groups = Vec::new();
        for image in &assets.textures {
            if image.width == 0
                || image.height == 0
                || image.width > device.limits().max_texture_dimension_2d
                || image.height > device.limits().max_texture_dimension_2d
                || image.rgba.len() != image.width as usize * image.height as usize * 4
            {
                return Err("invalid original HUD texture".into());
            }
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("installed HUD image"),
                size: wgpu::Extent3d {
                    width: image.width,
                    height: image.height,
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
                texture.as_image_copy(),
                &image.rgba,
                wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(image.width * 4),
                    rows_per_image: Some(image.height),
                },
                texture.size(),
            );
            let view = texture.create_view(&Default::default());
            groups.push(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("HUD image"),
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&sampler),
                    },
                ],
            }));
        }
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("original HUD compositor"),
            source: wgpu::ShaderSource::Wgsl(include_str!("hud.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("HUD"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("HUD alpha overlay"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<HudVertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x2,2=>Float32x4],
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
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
        let vertices = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("HUD dynamic quads"),
            contents: &vec![
                0_u8;
                assets.elements.len().max(1) * 6 * std::mem::size_of::<HudVertex>()
            ],
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        Ok(Self {
            assets,
            groups,
            pipeline,
            vertices,
            draws: Vec::new(),
        })
    }

    pub(crate) fn update(&mut self, queue: &wgpu::Queue, size: [u32; 2], state: HudState) {
        self.draws.clear();
        let mut vertices = Vec::with_capacity(self.assets.elements.len() * 6);
        // Preserve the logical viewport's proportions and its bottom-right anchor.
        let scale = size[1] as f32 / self.assets.viewport[1];
        let offset = [size[0] as f32 - self.assets.viewport[0] * scale, 0.];
        for element in &self.assets.elements {
            let Some((texture, positions)) = resolve(element, state) else {
                continue;
            };
            if texture >= self.groups.len() {
                continue;
            }
            self.draws.push((texture, vertices.len() as u32));
            for i in [0, 1, 2, 0, 2, 3] {
                vertices.push(HudVertex {
                    position: [
                        (positions[i][0] * scale + offset[0]) / size[0] as f32 * 2. - 1.,
                        1. - (positions[i][1] * scale + offset[1]) / size[1] as f32 * 2.,
                    ],
                    uv: element.uv[i],
                    color: element.color,
                });
            }
        }
        if !vertices.is_empty() {
            queue.write_buffer(&self.vertices, 0, bytemuck::cast_slice(&vertices));
        }
    }
    pub(crate) fn draw(&self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        if self.draws.is_empty() {
            return;
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("original HUD"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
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
        pass.set_vertex_buffer(0, self.vertices.slice(..));
        for &(texture, first) in &self.draws {
            pass.set_bind_group(0, &self.groups[texture], &[]);
            pass.draw(first..first + 6, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn element(binding: HudBinding) -> HudElement {
        HudElement {
            texture: 0,
            positions: [[0., 0.], [10., 0.], [10., 10.], [0., 10.]],
            uv: [[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            color: [1.; 4],
            binding,
        }
    }
    fn digit(place: u32, mph: bool) -> HudElement {
        element(HudBinding::SpeedDigit {
            textures: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
            place,
            mph,
            hide_leading_zero: true,
        })
    }
    #[test]
    fn original_speed_digits_truncate_and_hide_leading_zeroes() {
        let state = HudState {
            speed_mps: 123.9 / 3.6,
            ..Default::default()
        };
        assert_eq!(resolve(&digit(2, false), state).unwrap().0, 1);
        assert_eq!(resolve(&digit(1, false), state).unwrap().0, 2);
        assert_eq!(resolve(&digit(0, false), state).unwrap().0, 3);
        let reverse = HudState {
            speed_mps: -state.speed_mps,
            ..state
        };
        assert_eq!(resolve(&digit(0, false), reverse).unwrap().0, 3);
        let creeping = HudState {
            speed_mps: 0.99 / 3.6,
            ..state
        };
        assert_eq!(resolve(&digit(0, false), creeping).unwrap().0, 0);
        assert!(resolve(&digit(1, false), creeping).is_none());
        assert!(resolve(&digit(2, false), creeping).is_none());
    }
    #[test]
    fn actual_gear_selects_original_glyph_without_shift_animation() {
        let gear = element(HudBinding::Gear {
            reverse: 10,
            neutral: 11,
            forward: vec![1, 2, 3, 4, 5, 6],
        });
        for (value, glyph) in [(-1, 10), (0, 11), (1, 1), (6, 6)] {
            assert_eq!(
                resolve(
                    &gear,
                    HudState {
                        gear: value,
                        ..Default::default()
                    }
                )
                .unwrap()
                .0,
                glyph
            );
        }
        assert!(resolve(
            &gear,
            HudState {
                gear: 7,
                ..Default::default()
            }
        )
        .is_none());
    }
    #[test]
    fn absent_nitrous_is_not_drawn_as_a_fictitious_reservoir() {
        assert!(resolve(&element(HudBinding::Nitrous), HudState::default()).is_none());
    }
    #[test]
    fn invalid_dynamic_texture_references_fail_before_gpu_upload() {
        let assets = HudAssets {
            textures: vec![],
            viewport: [640., 480.],
            elements: vec![digit(0, false)],
        };
        assert!(validate_assets(&assets).is_err());
    }
    #[test]
    fn original_tachometer_uses_next_strict_range_and_absolute_degrees() {
        assert_eq!(tachometer_range(6999.), 7000.);
        assert_eq!(tachometer_range(7000.), 8000.);
        assert_eq!(tachometer_range(8000.), 9000.);
        assert_eq!(tachometer_range(8500.), 9000.);
        assert_eq!(tachometer_range(9000.), 10000.);
        assert_eq!(tachometer_degrees(0., 8500.), 66.);
        assert_eq!(tachometer_degrees(9000., 8500.), 294.);
        assert_eq!(tachometer_degrees(99999., 8500.), 294.);
        assert_eq!(tachometer_degrees(-1., 8500.), 66.);
        assert!((tachometer_degrees(8500., 8500.) - 281.33334).abs() < 0.0001);
    }
}
