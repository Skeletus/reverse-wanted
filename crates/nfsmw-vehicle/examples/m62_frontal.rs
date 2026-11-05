//! Synthetic-plane solver isolation. BMW child dimensions replay verified asset
//! values; full installed-asset/native-force-loop validation is a separate task.
use glam::{EulerRot, Quat, Vec3};
use nfsmw_vehicle::{
    native_rigidbody::{
        native_model_half_extents, native_racer_inertia, NativeForceAccumulator, NativeRigidBody,
    },
    static_collision::{resolve_compound, CollisionTriangle, Primitive},
    Triangle,
};
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::PathBuf,
};

fn shapes(symmetry: bool, mirror: bool) -> Vec<Primitive> {
    let mut out = vec![
        Primitive::Box {
            center: Vec3::new(-0.004, -0.244, -0.001),
            rotation: Quat::IDENTITY,
            half: Vec3::new(0.934, 0.376, 2.289),
        },
        Primitive::Box {
            center: Vec3::new(0., 0.384, -0.968),
            rotation: Quat::IDENTITY,
            half: Vec3::new(0.598, 0.232, 1.308),
        },
    ];
    for center in [
        [0.747, -0.440, 2.105],
        [-0.759, -0.440, 2.107],
        [0.747, -0.050, 2.105],
        [-0.759, -0.050, 2.107],
        [0.466, 0.486, 0.207],
        [-0.469, 0.486, 0.208],
    ] {
        let radius = f32::from_bits(if center[1] > 0.4 {
            0x3e7244a8
        } else {
            0x3ea83dea
        });
        out.push(Primitive::Sphere {
            center: Vec3::from_array(center),
            radius,
        });
    }
    for shape in &mut out {
        match shape {
            Primitive::Box { center, .. } => {
                if symmetry {
                    center.x = 0.;
                }
                if mirror {
                    center.x = -center.x;
                }
            }
            Primitive::Sphere { center, .. } => {
                if symmetry {
                    center.x = if center.x > 0. { 0.753 } else { -0.753 };
                    if center.y < 0.4 {
                        center.z = 2.106;
                    }
                }
                if mirror {
                    center.x = -center.x;
                }
            }
        }
    }
    out
}
fn wall(min: f32, max: f32, rotation: Quat, origin: Vec3) -> Vec<CollisionTriangle> {
    let p = [
        Vec3::new(min, -50., 0.),
        Vec3::new(max, -50., 0.),
        Vec3::new(max, 50., 0.),
        Vec3::new(min, 50., 0.),
    ]
    .map(|p| origin + rotation * p);
    [[0, 1, 2], [0, 2, 3]]
        .into_iter()
        .enumerate()
        .map(|(i, v)| CollisionTriangle {
            owner: None,
            triangle: Triangle::new(p[v[0]], p[v[1]], p[v[2]]),
            sector: 0,
            resource: 0,
            triangle_id: 0x80000000 | i as u32,
            material: 0,
        })
        .collect()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("provide output directory")?;
    fs::create_dir_all(&output)?;
    let mut trace = BufWriter::new(File::create(output.join("solver-telemetry.tsv"))?);
    let mut summary = BufWriter::new(File::create(output.join("solver-summary.tsv"))?);
    writeln!(trace,"case\tkmh\ttick\tposition\tquaternion\tvelocity\tomega\tcontacts\timpulse\tyaw_impulse\tdetails")?;
    writeln!(
        summary,
        "case\tkmh\tmax_abs_yaw_rad_s\tfinal_heading_degrees\tfinal_speed\tcontacts"
    )?;
    for kmh in [30., 90., 180., 220.] {
        for (name, symmetry, mirror, angle, lo, hi, reverse, duplicate, world_yaw, persistent) in [
            (
                "bmw_center",
                false,
                false,
                0.,
                -50.,
                50.,
                false,
                false,
                0.,
                false,
            ),
            (
                "bmw_mirror",
                false,
                true,
                0.,
                -50.,
                50.,
                false,
                false,
                0.,
                false,
            ),
            (
                "symmetric",
                true,
                false,
                0.,
                -50.,
                50.,
                false,
                false,
                0.,
                false,
            ),
            (
                "symmetric_reversed",
                true,
                false,
                0.,
                -50.,
                50.,
                true,
                false,
                0.,
                false,
            ),
            (
                "bmw_reversed",
                false,
                false,
                0.,
                -50.,
                50.,
                true,
                false,
                0.,
                false,
            ),
            (
                "bmw_duplicate",
                false,
                false,
                0.,
                -50.,
                50.,
                false,
                true,
                0.,
                false,
            ),
            (
                "bmw_diagonal",
                false,
                false,
                0.,
                -50.,
                50.,
                false,
                false,
                0.8,
                false,
            ),
            (
                "right_corner",
                false,
                false,
                0.,
                0.,
                50.,
                false,
                false,
                0.,
                false,
            ),
            (
                "left_corner",
                false,
                true,
                0.,
                -50.,
                0.,
                false,
                false,
                0.,
                false,
            ),
            (
                "oblique_right",
                false,
                false,
                0.2,
                -50.,
                50.,
                false,
                false,
                0.,
                false,
            ),
            (
                "oblique_left",
                false,
                true,
                -0.2,
                -50.,
                50.,
                false,
                false,
                0.,
                false,
            ),
            (
                "persistent",
                false,
                false,
                0.,
                -50.,
                50.,
                false,
                false,
                0.,
                true,
            ),
        ] {
            let origin = Vec3::new(353.7359, 166., -2509.679);
            let world_q = Quat::from_rotation_y(world_yaw);
            let mut primitives = shapes(symmetry, mirror);
            let mut geometry = wall(lo, hi, world_q, origin);
            if reverse {
                primitives.reverse();
                geometry.reverse();
            }
            if duplicate {
                geometry.extend(geometry.clone());
            }
            let mut body = NativeRigidBody {
                position: (origin - world_q * Vec3::Z * 2.55).to_array(),
                velocity: (world_q * Vec3::Z * (kmh / 3.6)).to_array(),
                angular_velocity: [0.; 3],
                quaternion: (world_q * Quat::from_rotation_y(angle)).to_array(),
                orientation: [0.; 16],
                world_inverse_inertia: [0.; 16],
                local_inertia: native_racer_inertia(
                    1300.,
                    native_model_half_extents([938, 621, 2284]),
                    [1., 2., 1.],
                ),
                local_com_offset: [0.; 3],
                inverse_mass: 1. / 1300.,
                forces: NativeForceAccumulator::default(),
                awake: true,
            };
            body.refresh_orientation();
            let mut maximum: f32 = 0.;
            let mut count = 0;
            for tick in 0..if persistent { 300 } else { 120 } {
                body.forces = NativeForceAccumulator::default();
                if persistent {
                    body.forces.force = (world_q * Vec3::Z * 10000.).to_array();
                }
                let previous = body.clone();
                body.integrate(1. / 120.);
                let contacts =
                    resolve_compound(&mut body, &previous, &primitives, &geometry, 1. / 120.);
                maximum = maximum.max(body.angular_velocity[1].abs());
                count += contacts.len();
                let mut impulse = Vec3::ZERO;
                let mut angular = Vec3::ZERO;
                for c in &contacts {
                    let j = c.normal * c.normal_impulse + c.tangent_impulse;
                    impulse += j;
                    angular += (c.point - Vec3::from_array(previous.position)).cross(j);
                }
                writeln!(
                    trace,
                    "{name}\t{kmh}\t{tick}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{:?}\t{}\t{:?}",
                    body.position,
                    body.quaternion,
                    body.velocity,
                    body.angular_velocity,
                    contacts.len(),
                    impulse,
                    angular.y,
                    contacts
                )?;
            }
            let q = world_q.conjugate() * Quat::from_array(body.quaternion);
            let (yaw, _, _) = q.to_euler(EulerRot::YXZ);
            writeln!(
                summary,
                "{name}\t{kmh}\t{maximum}\t{}\t{}\t{count}",
                yaw.to_degrees(),
                Vec3::from_array(body.velocity).length()
            )?;
        }
    }
    Ok(())
}
