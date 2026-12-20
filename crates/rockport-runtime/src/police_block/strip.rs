//! A local-space trigger follows the same inclined surface as the drawn mesh.
use glam::{Mat4, Vec3};
use nfsmw_render::{Mesh, Texture, Vertex, TRAFFIC_SLOT_PREFIX};
use nfsmw_vehicle::{CollisionWorld, Vehicle};

const HALF_SPAN: f32 = 1.65;

pub(super) struct Strip {
    pub pose: Mat4,
    inverse: Mat4,
    previous: [Option<Vec3>; 4],
}

impl Strip {
    pub fn place(world: &CollisionWorld, mut center: Vec3, across: Vec3) -> Option<Self> {
        center.y = world.ground_height(center, 2., 3.)?;
        let endpoint = |sign: f32| {
            let p = center + across * (sign * HALF_SPAN);
            Some(p.with_y(world.ground_height(p, 0.45, 0.45)?))
        };
        let left = endpoint(-1.)?;
        let right = endpoint(1.)?;
        if ((left.y + right.y) * 0.5 - center.y).abs() > 0.08 {
            return None;
        }
        let side = (right - left).normalize();
        let back = side.cross(Vec3::Y).normalize();
        let up = back.cross(side);
        let pose = Mat4::from_cols(
            side.extend(0.),
            up.extend(0.),
            back.extend(0.),
            center.extend(1.),
        );
        Some(Self {
            pose,
            inverse: pose.inverse(),
            previous: [None; 4],
        })
    }

    pub fn apply(&mut self, vehicle: &mut Vehicle) -> bool {
        let mut crossed = false;
        for (index, foot) in vehicle.tire_footprints().into_iter().enumerate() {
            let current = foot.map(|p| self.inverse.transform_point3(p));
            let previous = std::mem::replace(&mut self.previous[index], current);
            let Some(point) = current else { continue };
            if crosses(previous.unwrap_or(point), point) {
                vehicle.puncture_tire(index);
                crossed = true;
            }
        }
        crossed
    }
}

fn crosses(a: Vec3, b: Vec3) -> bool {
    let d = b - a;
    // Missed simulation or a teleport must not trace a wheel across the city.
    if d.length_squared() > 12. * 12. {
        return false;
    }
    let t = if d.z.abs() > 1e-6 {
        (-a.z / d.z).clamp(0., 1.)
    } else {
        1.
    };
    let p = (a + t * d).abs();
    p.x <= HALF_SPAN && p.y <= 0.22 && p.z <= 0.24
}

// Original low-poly game art. Use the dynamic slot path to submit a transform
// only while deployed. Reflective bands remain readable on dark road surfaces.
pub(super) fn mesh() -> Mesh {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut quad = |points: [Vec3; 4], color| {
        let i = vertices.len() as u32;
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize()
            .to_array();
        vertices.extend(points.map(|p| Vertex {
            position: p.to_array(),
            normal,
            uv: [0.; 2],
            color,
        }));
        indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    };
    let x = Vec3::X * HALF_SPAN;
    let z = Vec3::Z * 0.22;
    let y = Vec3::Y * 0.085;
    let dark = [0.06, 0.065, 0.075, 1.];
    quad([y - x - z, y - x + z, y + x + z, y + x - z], dark);
    for s in [1., -1.] {
        let a = (z - x) * s;
        let b = (z + x) * s;
        quad([a, b, b + y, a + y], dark);
        for i in 0..12 {
            let p = a + (b - a) * (i as f32 / 12.) + y + Vec3::Y * 0.006;
            let step = (b - a) / 24.;
            let across = -s * z * 0.4 + step * 0.3;
            quad(
                [p, p + step, p + step + across, p + across],
                [1., 0.52, 0.025, 1.],
            );
        }
    }
    for i in 0..14 {
        let p = y + x * ((i as f32 + 0.5) / 7. - 1.);
        let corners = [Vec3::Z, Vec3::X, -Vec3::Z, -Vec3::X];
        for j in 0..4 {
            let a = corners[j];
            let b = corners[(j + 1) % 4];
            let tip = p + Vec3::Y * 0.2;
            quad(
                [p + a * 0.09, p + b * 0.09, tip + b * 0.01, tip + a * 0.01],
                [0.8, 0.86, 0.91, 1.],
            );
        }
    }
    Mesh {
        environment: None,
        name: format!("{TRAFFIC_SLOT_PREFIX}police/strip"),
        vertices,
        indices,
        tint: [1.; 4],
        transparent: false,
        texture: Texture {
            width: 1,
            height: 1,
            rgba: vec![255; 4].into(),
        },
    }
}

#[test]
fn sweep_checks_grounded_wheel_path_and_respects_escape_gap() {
    let fast = Vec3::Z * 1.8;
    assert!(crosses(-fast, fast));
    assert!(crosses(fast, -fast));
    assert!(crosses(-fast, Vec3::X * 1.5));
    assert!(!crosses(-fast + Vec3::X * 2., fast + Vec3::X * 2.));
    assert!(!crosses(-fast + Vec3::Y, fast + Vec3::Y));
    assert!(!crosses(-fast * 10., fast * 10.));
}
