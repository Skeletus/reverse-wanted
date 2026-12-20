//! Shared mesh templates. Local y = 0 is the root, y = 1 the crown.
//! Cutout leaves, woody stems and ribbon grasses all use the same vertex layout.
use super::*;

pub const MEADOW: usize = 0;
pub const BUSH: usize = 3;
pub const COUNT: usize = 6;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Point {
    p: [f32; 3],
    n: [f32; 3],
    uv: [f32; 2],
    // 0 blade, 1 stem, 2 individual leaf, 3 spray
    part: f32,
    tone: f32,
}

fn point(p: Vec3, n: Vec3, u: f32, v: f32, part: f32, tone: f32) -> Point {
    Point {
        p: p.into(),
        n: n.into(),
        uv: [u, v],
        part,
        tone,
    }
}
fn radial(a: f32) -> Vec3 {
    Vec3::new(a.cos(), 0., a.sin())
}

fn grass(count: u32, segments: u32) -> Vec<Point> {
    let mut mesh = Vec::new();
    for i in 0..count {
        let dir = radial(i as f32 * 2.39996 + unit(i ^ 43) * 0.93);
        let side = dir.cross(Vec3::Y);
        let seed = unit(i ^ 155);
        let foot = dir * (0.1 + 0.45 * unit(i ^ 211));
        let length = 0.55 + 0.65 * unit(i ^ 373);
        let curl = 0.24 + 0.56 * unit(i ^ 31);
        let width = (0.014 + 0.022 * seed)
            * match segments {
                3 => 1.,
                2 => 1.38,
                _ => 2.2,
            };
        let vertex = |step: u32, x: f32| {
            let h = step as f32 / segments as f32;
            let center =
                foot + dir * (curl * h * h) + Vec3::Y * (length * h - 0.38 * curl * h * h * h);
            let tangent = side + dir * (0.5 * h);
            let p = center + tangent * x * width * (1. - 0.55 * h);
            point(
                p,
                (dir * (0.38 + h) + Vec3::Y + side * (x * 0.5)).normalize(),
                x,
                h,
                0.,
                seed,
            )
        };
        for k in 0..segments {
            let a = vertex(k, -1.);
            let b = vertex(k, 1.);
            if k + 1 == segments {
                mesh.extend([a, b, vertex(k + 1, 0.)]);
            } else {
                let c = vertex(k + 1, -1.);
                let d = vertex(k + 1, 1.);
                mesh.extend([a, b, c, b, d, c]);
            }
        }
    }
    mesh
}

#[path = "shrub_atlas.rs"]
mod shrub_atlas;
#[path = "shrub_mesh.rs"]
mod shrub_mesh;
use shrub_mesh::shrub;
pub fn library() -> [Vec<Point>; COUNT] {
    [
        grass(24, 3),
        grass(11, 2),
        grass(5, 1),
        shrub(0),
        shrub(1),
        shrub(2),
    ]
}

// In both maps RG stores a signed tangent slope and B stores albedo variation.
// A is roughness on turf and coverage on the leaf atlas.
const N: usize = 1024;
fn byte(x: f32) -> u8 {
    (255. * x.clamp(0., 1.)).round() as u8
}
pub fn turf(d: &wgpu::Device, q: &wgpu::Queue) -> wgpu::TextureView {
    let mut height = vec![0f32; N * N];
    for (i, v) in height.iter_mut().enumerate() {
        *v = unit(i as u32) * 0.25;
    }
    // Short overlapping blades and bits of thatch. Wrap all strokes at tile edges.
    let idx = |x: i32, y: i32| ((y as usize) & (N - 1)) * N + ((x as usize) & (N - 1));
    for i in 0..44000 {
        let x = unit(i + 37) * N as f32;
        let y = unit(i + 75001) * N as f32;
        let a = unit(i + 150000) * 6.283185 + 0.54 * (x * 0.06).sin();
        let (dy, dx) = a.sin_cos();
        let length = 6 + (25. * unit(i + 250000)) as i32;
        let strength = unit(i + 350000) * 0.43 + 0.38;
        for j in 0..length {
            let t = j as f32 / length as f32;
            let bend = 3. * t * t;
            let p = idx(
                (x + dx * j as f32 - dy * bend) as i32,
                (y + dy * j as f32 + dx * bend) as i32,
            );
            height[p] = strength * (1. - 0.45 * t) + 0.19;
        }
    }
    let mut data = Vec::with_capacity(N * N * 4);
    for y in 0..N as i32 {
        for x in 0..N as i32 {
            let h = height[idx(x, y)];
            let slope =
                |a, b| byte(0.5 + 0.45 * (height[idx(x - a, y - b)] - height[idx(x + a, y + b)]));
            data.extend([
                slope(1, 0),
                slope(0, 1),
                byte(0.22 + 0.65 * h),
                byte(0.96 - 0.27 * h),
            ]);
        }
    }
    graphics::detail_texture(d, q, "Meadow thatch", N, data)
}

fn atlas() -> Vec<u8> {
    let mut data = vec![0u8; 4 * N * N];
    let half = N / 2;
    // Left half is one serrated leaf with a raised midrib and branching veins.
    for j in 0..N {
        let y = j as f32 / N as f32;
        let w = (y * std::f32::consts::PI).sin().powf(0.81) * (0.96 - 0.20 * y)
            + 0.022 * (y * 114.).sin();
        for i in 0..half {
            let x = 2. * i as f32 / half as f32 - 1. + 0.077 * (y * 5.2).sin();
            let v = (y - x.abs() * (0.23 - 0.05 * y) + 0.029 * x) * 37.;
            let grain = unit((j * N + i) as u32) - 0.5;
            let vein = (1. - v.sin().abs() * 5.).max(0.);
            let rib = (1. - x.abs() * 31.).max(0.);
            let tone = 0.39 + 0.22 * y - 0.12 * x.abs() + 0.13 * vein + 0.27 * rib + 0.12 * grain;
            let k = 4 * (j * N + i);
            data[k..k + 4].copy_from_slice(&[
                byte(0.5 + x * 0.21 + 0.12 * rib * x.signum()),
                byte(0.52 + 0.16 * vein * v.sin().signum() + 0.09 * grain),
                byte(tone),
                byte(120. * (w - x.abs())),
            ]);
        }
    }
    shrub_atlas::sprays(&mut data);
    // Keep slope and color independent of the amount of empty space in
    // each mip texel. The mask pass uses the same filtered alpha as shading.
    for texel in data.chunks_exact_mut(4) {
        let alpha = texel[3] as u16;
        for v in &mut texel[..3] {
            *v = ((*v as u16 * alpha + 127) / 255) as u8;
        }
    }
    data
}

pub fn materials(d: &wgpu::Device, q: &wgpu::Queue) -> (wgpu::BindGroupLayout, wgpu::BindGroup) {
    let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty,
        count: None,
    };
    let layout = d.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("Vegetation library"),
        entries: &[
            entry(
                0,
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
            ),
            entry(
                1,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            ),
        ],
    });
    let atlas = graphics::detail_texture(d, q, "Shrub cutouts", N, atlas());
    let sampler = d.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::FilterMode::Linear,
        lod_max_clamp: 7.,
        ..Default::default()
    });
    let group = d.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("Vegetation library"),
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&atlas),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    });
    (layout, group)
}
