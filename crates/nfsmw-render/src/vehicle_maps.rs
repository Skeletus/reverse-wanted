//! Reconstruct high-contrast vehicle atlases once on upload, then build
//! linear-light mip chains. Keep the decoded source for cache identity.
use super::*;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

pub(super) fn prepare(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    meshes: &[Mesh],
    cache: &mut UploadedTextures,
    fingerprints: &mut TextureFingerprints,
) {
    let mut inputs: Vec<(&Texture, TextureKey, u32)> = Vec::new();
    for mesh in meshes
        .iter()
        .filter(|m| m.name.contains("::") && !m.name.starts_with(TRAFFIC_SLOT_PREFIX))
    {
        let t = &mesh.texture;
        if t.width.min(t.height) < 2
            || t.width.max(t.height) > device.limits().max_texture_dimension_2d
        {
            continue;
        }
        let key = texture_key(t, fingerprints);
        let scale = match Surface::classify(&mesh.name) {
            Surface::Paint if mesh.name.contains("::BODY_TOP::") => 4096,
            Surface::Head | Surface::Tail => 1024,
            _ => 0,
        };
        if let Some(entry) = inputs.iter_mut().find(|(prev, k, _)| {
            *k == key && (Arc::ptr_eq(&prev.rgba, &t.rgba) || prev.rgba == t.rgba)
        }) {
            entry.2 = entry.2.max(scale);
        } else {
            inputs.push((t, key, scale));
        }
    }
    if inputs.is_empty() {
        return;
    }
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("vehicle surface resampling"),
        source: wgpu::ShaderSource::Wgsl(include_str!("vehicle_maps.wgsl").into()),
    });
    let pipeline = |entry: &'static str| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(entry),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs",
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: entry,
                targets: &[Some(FORMAT.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
        })
    };
    let mip = pipeline("mip");
    let vinyl = pipeline("vinyl");
    let optic = pipeline("optic");
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    for (input, key, goal) in inputs {
        let limit = device.limits().max_texture_dimension_2d;
        let factor = (goal.min(limit) / input.width.max(input.height)).clamp(1, 8);
        let size = wgpu::Extent3d {
            width: input.width * factor,
            height: input.height * factor,
            depth_or_array_layers: 1,
        };
        let levels = size.width.max(size.height).ilog2() + 1;
        let create = |size, levels| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("filtered vehicle atlas"),
                size,
                mip_level_count: levels,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_DST
                    | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
        };
        let atlas = create(size, levels);
        let src_size = wgpu::Extent3d {
            width: input.width,
            height: input.height,
            depth_or_array_layers: 1,
        };
        let original = (factor > 1).then(|| create(src_size, 1));
        queue.write_texture(
            original.as_ref().unwrap_or(&atlas).as_image_copy(),
            &input.rgba,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(input.width * 4),
                rows_per_image: None,
            },
            src_size,
        );
        let level = |i| {
            atlas.create_view(&wgpu::TextureViewDescriptor {
                base_mip_level: i,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        for i in u32::from(original.is_none())..levels {
            let (src, pass_pipeline) = if i == 0 {
                (
                    original.as_ref().unwrap().create_view(&Default::default()),
                    if goal == 4096 { &vinyl } else { &optic },
                )
            } else {
                (level(i - 1), &mip)
            };
            let dest = level(i);
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pass_pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&src),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&sampler),
                    },
                ],
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("vehicle atlas level"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &dest,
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
            pass.set_pipeline(pass_pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.draw(0..3, 0..1);
        }
        cache
            .entry(key)
            .or_default()
            .push((input.clone(), Arc::new(atlas.create_view(&Default::default())), 0));
    }
    queue.submit(Some(encoder.finish()));
}

// KIT00 packs two concave reflector fans and the indicator into one draw.
// Read their two apex UVs from the mesh so mirroring and placement never
// move the emitters off the reflectors. Other layouts use texture emission.
pub(super) fn projectors(m: &Mesh, surface: Surface) -> [f32; 4] {
    if surface != Surface::Head || !m.name.starts_with("BMWM3GTRE46_KIT00_") {
        return [0.; 4];
    }
    let mut count = vec![0u32; m.vertices.len()];
    for &i in &m.indices {
        count[i as usize] += 1;
    }
    let mut centers: Vec<_> = m
        .vertices
        .iter()
        .zip(count)
        .filter(|(v, n)| *n >= 6 && v.uv[0] < 0.75)
        .map(|(v, n)| (n, v.uv))
        .collect();
    centers.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
    if centers.len() < 2 {
        return [0.; 4];
    }
    let mut pair = [centers[0].1, centers[1].1];
    pair.sort_by(|a, b| a[0].total_cmp(&b[0]));
    if std::env::var_os("ROCKPORT_INSPECT_CAR").is_some() {
        eprintln!("{} reflector centers {pair:?}", m.name);
    }
    [pair[0][0], pair[0][1], pair[1][0], pair[1][1]]
}
