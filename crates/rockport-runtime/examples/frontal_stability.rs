//! Actual installed BMW on an explicitly synthetic flat road and finite wall.
//! Numerical integration evidence, not original-world or original-game parity.
use glam::Vec3;
use nfsmw_render::{Driver, DrivingInput};
use nfsmw_vehicle::{static_collision::CollisionTriangle, CollisionWorld, Triangle, FIXED_DT};
use std::{fs, io::Write, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let output = PathBuf::from(std::env::args_os().nth(1).ok_or("output directory")?);
    fs::create_dir_all(&output)?;
    let (_, mut drive, _) = rockport_runtime::drive::load(&root)?;
    let a = Vec3::new(-100., 0., -100.);
    let b = Vec3::new(100., 0., -100.);
    let c = Vec3::new(100., 0., 100.);
    let d = Vec3::new(-100., 0., 100.);
    drive.world = CollisionWorld::new(vec![Triangle::new(a, b, c), Triangle::new(a, c, d)])?;
    let mut summary = fs::File::create(output.join("summary.tsv"))?;
    let mut trace = fs::File::create(output.join("telemetry.tsv"))?;
    writeln!(summary,"case\tspeed_before\tspeed_after_first_contact\tmax_yaw\theading_change\tnormal_impulse\tangular_impulse_approx\tmax_penetration\tfinal_speed\tcontact_count\tangular_impulse_exact")?;
    writeln!(trace,"case\ttick\tposition\tquaternion\tvelocity\tangular_velocity\tworld_com\tcontacts_in_order\tbody_forces\twheels")?;
    for (name, speed, yaw, start_x, wall_low, wall_high, duplicate, throttle, ticks) in [
        ("centered30", 30. / 3.6, 0., 0., -20., 20., false, 0., 240),
        ("centered90", 90. / 3.6, 0., 0., -20., 20., false, 0., 240),
        ("centered180", 50., 0., 0., -20., 20., false, 0., 240),
        ("centered220", 220. / 3.6, 0., 0., -20., 20., false, 0., 240),
        ("slight_left", 50., 0., 0., -20., 0.6, false, 0., 240),
        ("slight_right", 50., 0., 0., -0.6, 20., false, 0., 240),
        ("strong_left", 50., 0., 0., -20., -0.4, false, 0., 240),
        ("strong_right", 50., 0., 0., 0.4, 20., false, 0., 240),
        (
            "oblique_left",
            50.,
            std::f32::consts::FRAC_PI_4,
            0.,
            -20.,
            20.,
            false,
            0.,
            240,
        ),
        (
            "oblique_right",
            50.,
            -std::f32::consts::FRAC_PI_4,
            0.,
            -20.,
            20.,
            false,
            0.,
            240,
        ),
        (
            "side_left",
            25.,
            std::f32::consts::FRAC_PI_2,
            0.,
            -20.,
            20.,
            false,
            0.,
            240,
        ),
        (
            "side_right",
            25.,
            -std::f32::consts::FRAC_PI_2,
            0.,
            -20.,
            20.,
            false,
            0.,
            240,
        ),
        ("sector_duplicate", 50., 0., 0., -20., 20., true, 0., 240),
        ("persistent", 2., 0., 0., -20., 20., false, 1., 600),
    ] {
        let a = Vec3::new(wall_low, -3., 0.);
        let b = Vec3::new(wall_high, -3., 0.);
        let c = Vec3::new(wall_high, 8., 0.);
        let d = Vec3::new(wall_low, 8., 0.);
        let mut faces: Vec<_> = [Triangle::new(a, b, c), Triangle::new(a, c, d)]
            .into_iter()
            .enumerate()
            .map(|(i, triangle)| CollisionTriangle {
                owner: None,
                triangle,
                sector: 1,
                resource: 0,
                triangle_id: 0x80000000 | i as u32,
                material: 0,
            })
            .collect();
        if duplicate {
            let copies: Vec<_> = faces
                .iter()
                .map(|f| CollisionTriangle { sector: 2, ..*f })
                .collect();
            faces.extend(copies);
        }
        drive.world.set_static_geometry(faces)?;
        drive
            .vehicle
            .diagnostic_place_native(Vec3::new(start_x, 0., 6.), yaw)?;
        let nearest = drive
            .vehicle
            .static_collision_primitives_world()
            .iter()
            .map(|p| match p {
                nfsmw_vehicle::static_collision::Primitive::Box {
                    center,
                    rotation,
                    half,
                } => center.z - (rotation.conjugate() * Vec3::Z).abs().dot(*half),
                nfsmw_vehicle::static_collision::Primitive::Sphere { center, radius } => {
                    center.z - radius
                }
            })
            .fold(f32::INFINITY, f32::min);
        drive
            .vehicle
            .diagnostic_place_native(Vec3::new(start_x, 0., 6. - nearest + 0.08), yaw)?;
        // Settle vertically before imparting the initial straight-line motion.
        for _ in 0..120 {
            drive.step(DrivingInput::default(), FIXED_DT);
        }
        drive
            .vehicle
            .diagnostic_initial_motion(Vec3::new(0., 0., -speed), Vec3::ZERO)?;
        let initial_yaw = drive.vehicle.state.yaw;
        let mut first_speed = None;
        let mut max_yaw = 0f32;
        let mut impulse = 0.;
        let mut angular = Vec3::ZERO;
        let mut angular_exact = Vec3::ZERO;
        let mut max_pen = 0f32;
        let mut count = 0;
        for tick in 0..ticks {
            drive.step(
                DrivingInput {
                    throttle,
                    ..Default::default()
                },
                FIXED_DT,
            );
            let state = drive.vehicle.state;
            let pose = drive.vehicle.native_pose_diagnostics().unwrap();
            let com = Vec3::from(pose.world_com);
            let contacts = drive.vehicle.static_contacts();
            if !contacts.is_empty() && first_speed.is_none() {
                first_speed = Some(state.velocity.length());
            }
            max_yaw = max_yaw.max(state.angular_velocity.y.abs());
            count += contacts.len();
            for contact in contacts {
                impulse += contact.normal_impulse;
                angular += (contact.point - com)
                    .cross(contact.normal * contact.normal_impulse + contact.tangent_impulse);
                angular_exact += contact.angular_impulse;
                max_pen = max_pen.max(contact.penetration);
            }
            writeln!(
                trace,
                "{name}\t{tick}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}\t{:?}",
                state.position,
                pose.quaternion,
                state.velocity,
                state.angular_velocity,
                com,
                contacts,
                drive.vehicle.native_body_diagnostics(),
                drive.vehicle.native_wheel_diagnostics()
            )?;
        }
        let state = drive.vehicle.state;
        let heading = state.yaw - initial_yaw;
        writeln!(summary,"{name}\t{speed}\t{}\t{max_yaw}\t{heading}\t{impulse}\t{angular:?}\t{max_pen}\t{}\t{count}\t{angular_exact:?}",first_speed.unwrap_or(f32::NAN),state.velocity.length())?;
        if count == 0 || !state.position.is_finite() || !state.velocity.is_finite() {
            return Err(format!("invalid/no-contact fixture {name}").into());
        }
    }
    Ok(())
}
