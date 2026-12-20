//! Hiding spot and safehouse markers for the driving view.
use super::*;
use nfsmw_render::{Mesh, Texture, Vertex, TRAFFIC_SLOT_PREFIX};

fn structure(name: &str) -> Mesh {
    Mesh {
        environment: None,
        name: format!("{TRAFFIC_SLOT_PREFIX}pursuit/{name}"),
        vertices: Vec::new(),
        indices: Vec::new(),
        texture: Texture {
            width: 1,
            height: 1,
            rgba: vec![255; 4].into(),
        },
        tint: [1.; 4],
        transparent: false,
    }
}

fn beams(mesh: &mut Mesh) -> impl FnMut(Vec3, Vec3, f32, [f32; 4]) + '_ {
    |center: Vec3, half: Vec3, tilt: f32, color| {
        let rotation = glam::Quat::from_rotation_z(tilt);
        for i in 0..3 {
            for sign in [-1., 1.] {
                let axis = [Vec3::X, Vec3::Y, Vec3::Z];
                let n = axis[i] * sign;
                let a = axis[(i + 1) % 3] * sign;
                let b = axis[(i + 2) % 3];
                let first = mesh.vertices.len() as u32;
                for corner in [n - a - b, n + a - b, n + a + b, n - a + b] {
                    mesh.vertices.push(Vertex {
                        position: (center + rotation * (corner * half)).to_array(),
                        normal: (rotation * n).to_array(),
                        uv: [0.; 2],
                        color,
                    });
                }
                mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|j| first + j));
            }
        }
    }
}

pub(super) fn beacon(home: bool) -> Mesh {
    let mut mesh = structure(if home { "home" } else { "shelter" });
    let mut beam = beams(&mut mesh);
    let color = if home {
        [0.14, 2.0, 0.35, 1.]
    } else {
        [0.05, 1.35, 2., 1.]
    };
    beam(
        Vec3::ZERO,
        Vec3::new(0.72, 0.72, 0.035),
        0.,
        [0.02, 0.04, 0.06, 1.],
    );
    for sign in [-1., 1.] {
        if home {
            beam(
                Vec3::new(0.26 * sign, 0.32, 0.),
                Vec3::new(0.4, 0.095, 0.06),
                -sign * 0.7,
                color,
            );
        } else {
            beam(
                Vec3::X * 0.34 * sign,
                Vec3::new(0.12, 0.52, 0.06),
                0.,
                color,
            );
        }
        // A pointer remains visible even when the center is inside the player arrow.
        beam(
            Vec3::new(0.16 * sign, -1., 0.),
            Vec3::new(0.25, 0.08, 0.06),
            sign * 0.65,
            color,
        );
    }
    if home {
        beam(-Vec3::Y * 0.21, Vec3::new(0.43, 0.26, 0.06), 0., color);
    } else {
        beam(Vec3::ZERO, Vec3::new(0.28, 0.11, 0.06), 0., color);
    }
    drop(beam);
    mesh
}
