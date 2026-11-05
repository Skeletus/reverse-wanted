//! Installed BMW + original world + wheel/suspension integration scenarios.
use glam::{Quat, Vec3};
use nfsmw_render::{Driver, DrivingInput};
use nfsmw_vehicle::{forward, FIXED_DT};
use std::{fs, io::Write, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("output directory required")?,
    );
    fs::create_dir_all(&output)?;
    let (_, mut drive, _) = rockport_runtime::drive::load(&root)?;
    let initial = drive.vehicle.state.position;
    let sources = drive
        .world
        .static_triangles_near(initial - Vec3::splat(100.), initial + Vec3::splat(100.));
    let mut selected = None;
    for s in sources.iter().filter(|s| s.triangle_id & 0x8000_0000 != 0) {
        let t = s.triangle;
        let n = (t.b - t.a).cross(t.c - t.a).normalize_or_zero();
        if n.y.abs() > 0.01 || (t.b - t.a).cross(t.c - t.a).length() < 8. {
            continue;
        }
        let middle = (t.a + t.b + t.c) / 3.;
        for sign in [-1., 1.] {
            let n = n * sign;
            let p = middle + n * 4.;
            let Some(y) = drive
                .world
                .ground_height(Vec3::new(p.x, initial.y + 2., p.z), 3., 12.)
            else {
                continue;
            };
            if y + 0.8 < t.a.y.min(t.b.y).min(t.c.y) || y + 0.8 > t.a.y.max(t.b.y).max(t.c.y) {
                continue;
            }
            selected = Some((*s, Vec3::new(middle.x, y, middle.z), n));
            break;
        }
        if selected.is_some() {
            break;
        }
    }
    let (source, anchor, n) = selected.ok_or("no suitable original road-adjacent wall fixture")?;
    let mut report = fs::File::create(output.join("driving-results.txt"))?;
    writeln!(report,"Original sector141 geometry + installed BMW native drivetrain/suspension; provisional collision adapter. Source {:?}, anchor {:?}, normal {:?}",source,anchor,n)?;
    let mut trace = fs::File::create(output.join("driving-telemetry.tsv"))?;
    writeln!(trace,"case\ttick\tposition\tquaternion\tvelocity\tomega\tcontacts\tcontact_details\twheels\tsuspension")?;
    let mut failures = 0;
    let mut timings = Vec::new();
    for (name, speed, heading, oblique, throttle, ticks) in [
        ("frontal_low", 2., 0., 0., 0.4, 90),
        ("frontal_high", 80., 0., 0., 0., 90),
        ("frontal_180kmh", 50., 0., 0., 0., 240),
        ("rear", 10., std::f32::consts::PI, 0., 0., 90),
        ("left_side", 10., std::f32::consts::FRAC_PI_2, 0., 0., 90),
        ("right_side", 10., -std::f32::consts::FRAC_PI_2, 0., 0., 90),
        ("oblique", 20., 0., 0.5, 0., 90),
        ("wall_slide", 20., 0., 2., 0., 120),
        ("persistent_acceleration", 2., 0., 0., 1., 600),
        ("airborne_then_landing", 10., 0., 0., 0., 360),
    ] {
        let toward = -n;
        let yaw = (-toward.x).atan2(-toward.z) + heading;
        let q = Quat::from_rotation_y(yaw + std::f32::consts::PI);
        let half = Vec3::new(0.938, 0.621, 2.284);
        let extent = (q * Vec3::X).dot(n).abs() * half.x + (q * Vec3::Z).dot(n).abs() * half.z;
        let mut position = anchor + n * (extent + 0.08);
        position.y = drive
            .world
            .ground_height(position + Vec3::Y * 2., 0.2, 5.)
            .ok_or("fixture has no support")?;
        drive.vehicle.diagnostic_place_native(position, yaw)?;
        let separation = drive
            .vehicle
            .static_collision_primitives_world()
            .iter()
            .map(|shape| match shape {
                nfsmw_vehicle::static_collision::Primitive::Box {
                    center,
                    rotation,
                    half,
                } => (*center - anchor).dot(n) - (rotation.conjugate() * n).abs().dot(*half),
                nfsmw_vehicle::static_collision::Primitive::Sphere { center, radius } => {
                    (*center - anchor).dot(n) - radius
                }
            })
            .fold(f32::INFINITY, f32::min);
        position += n * (0.08 - separation);
        if name == "airborne_then_landing" {
            position.y += 1.;
        }
        drive.vehicle.diagnostic_place_native(position, yaw)?;
        let tangent = Vec3::Y.cross(n);
        drive
            .vehicle
            .diagnostic_initial_motion((-n + tangent * oblique).normalize() * speed, Vec3::ZERO)?;
        let mut impacts = 0;
        let mut max_pen = 0f32;
        let mut max_omega = 0f32;
        for tick in 0..ticks {
            let start = std::time::Instant::now();
            drive.step(
                DrivingInput {
                    throttle,
                    ..Default::default()
                },
                FIXED_DT,
            );
            timings.push(start.elapsed().as_nanos());
            let state = drive.vehicle.state;
            let contacts = drive.vehicle.static_contacts();
            impacts += contacts.len();
            for c in contacts {
                max_pen = max_pen.max(c.penetration);
            }
            max_omega = max_omega.max(state.angular_velocity.length());
            if !state.position.is_finite()
                || !state.velocity.is_finite()
                || !state.angular_velocity.is_finite()
            {
                return Err("nonfinite body".into());
            }
            writeln!(
                trace,
                "{name}\t{tick}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{:?}\t{:?}\t{:?}",
                state.position,
                drive.vehicle.native_pose_diagnostics().unwrap().quaternion,
                state.velocity,
                state.angular_velocity,
                contacts.len(),
                contacts,
                drive.vehicle.native_wheel_diagnostics(),
                drive.vehicle.suspension_displacements()
            )?;
        }
        let state = drive.vehicle.state;
        // Acceptance thresholds, not response coefficients: sustained contact
        // must settle rather than hide growing velocity behind a frozen pose.
        let settled = !matches!(name, "persistent_acceleration" | "airborne_then_landing")
            || (state.velocity.length() < 2. && state.angular_velocity.length() < 2.);
        let ok = impacts > 0 && max_pen < 0.03 && settled;
        failures += usize::from(!ok);
        writeln!(report,"{name}: contacts={impacts} max_penetration={max_pen} max_omega={max_omega} final_position={:?} final_velocity={:?} final_omega={:?} settled={settled} forward={:?} pass={ok}",state.position,state.velocity,state.angular_velocity,forward(state.yaw))?;
    }
    let mut loader = rockport_assets::sector::SectorLoader::new(&root)?;
    let inventory = loader.streaming_inventory()?;
    let attributes = fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    for (name, ids, p, tangent) in [
        (
            "highlands",
            vec![749],
            Vec3::new(1713.98, 225.654, -4314.65),
            Vec3::new(0.913, 0., 0.408),
        ),
        (
            "highway4",
            vec![944, 1053],
            Vec3::new(151.33, 219.214, -2030.25),
            Vec3::new(0.717, 0., 0.697),
        ),
    ] {
        let mut sectors = Vec::new();
        for id in ids {
            let info = inventory
                .iter()
                .find(|s| s.id == id)
                .ok_or("tunnel sector")?;
            sectors.push(std::sync::Arc::new(rockport_world::ground_world::build(
                loader.collision_geometry(id)?,
                info,
                &attributes,
                vec![],
                vec![],
            )?));
        }
        drive.world = nfsmw_vehicle::CollisionWorld::from_sectors(sectors)?;
        for sign in [-1., 1.] {
            let direction = tangent * sign;
            let mut position = p - direction * 6.;
            position.y = drive
                .world
                .ground_height(position + Vec3::Y, 0.2, 3.)
                .ok_or("tunnel support")?;
            drive
                .vehicle
                .diagnostic_place_native(position, (-direction.x).atan2(-direction.z))?;
            drive
                .vehicle
                .diagnostic_initial_motion(direction * 12., Vec3::ZERO)?;
            let mut impacts = 0;
            let mut wall_impacts = 0;
            let mut boundaries = 0;
            for tick in 0..180 {
                drive.step(
                    DrivingInput {
                        throttle: 0.35,
                        ..Default::default()
                    },
                    FIXED_DT,
                );
                let state = drive.vehicle.state;
                let contacts = drive.vehicle.static_contacts();
                impacts += contacts.len();
                wall_impacts += contacts
                    .iter()
                    .filter(|c| c.triangle_id & 0x8000_0000 != 0 || c.normal.y.abs() < 0.6)
                    .count();
                boundaries += usize::from(drive.vehicle.telemetry.boundary_blocked);
                writeln!(
                    trace,
                    "{name}-{sign}\t{tick}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{:?}\t{:?}\t{:?}",
                    state.position,
                    drive.vehicle.native_pose_diagnostics().unwrap().quaternion,
                    state.velocity,
                    state.angular_velocity,
                    contacts.len(),
                    contacts,
                    drive.vehicle.native_wheel_diagnostics(),
                    drive.vehicle.suspension_displacements()
                )?;
            }
            let progress = (drive.vehicle.state.position - position).dot(direction);
            // A horizontal initial placement on a sloped road can touch support.
            // Wall and steep-face contacts remain failures.
            let ok = wall_impacts == 0 && boundaries == 0 && progress > 10.;
            failures += usize::from(!ok);
            writeln!(report,"tunnel-{name}-{sign}: contacts={impacts} wall_contacts={wall_impacts} boundaries={boundaries} progress={progress} pass={ok}")?;
        }
    }
    timings.sort_unstable();
    writeln!(
        report,
        "full native driving tick ns p50={} p95={} max={} samples={}",
        timings[timings.len() / 2],
        timings[timings.len() * 95 / 100],
        timings[timings.len() - 1],
        timings.len()
    )?;
    writeln!(
        report,
        "failures={failures}; no matched original executable measurements"
    )?;
    if failures > 0 {
        return Err(format!("{failures} driving checks failed").into());
    }
    Ok(())
}
