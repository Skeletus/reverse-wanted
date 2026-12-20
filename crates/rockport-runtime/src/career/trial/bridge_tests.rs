//! Drive the installed BMW on both sides of the finale's scripted handoff.
use super::{crossed, point, Gate};
use crate::{drive, racing::BridgeDoor};
use glam::Vec3;
use nfsmw_formats::event_barriers::career::catalog;
use nfsmw_vehicle::{CollisionWorld, Input, Vehicle, FIXED_DT};
use std::{error::Error, path::PathBuf, sync::Arc};

fn normal(marker: Gate) -> Vec3 {
    let (s, c) = marker.heading_deg.to_radians().sin_cos();
    Vec3::new(c, 0., -s)
}

#[derive(Default, Debug)]
struct Run {
    crossed_at_kmh: Option<f32>,
    lower_gate: bool,
    airborne: bool,
    landed: bool,
    distance: f32,
    height: f32,
}

fn run(
    car: &mut Vehicle,
    world: &CollisionWorld,
    gate: Gate,
    lower: Gate,
    direction: Vec3,
    approach: f32,
    throttle: f32,
) -> Result<Run, String> {
    let origin = point(gate) - approach * direction;
    let yaw = (-direction.x).atan2(-direction.z);
    let y = world
        .ground_height(origin, 15., 32.)
        .ok_or("missing approach surface")?;
    let admitted = Vehicle::spawn_with_config(world, origin.with_y(y + 0.3), yaw, car.config)?;
    car.diagnostic_place_native(admitted.state.position, yaw)?;
    let mut result = Run::default();
    for tick in 0..1800 {
        let before = car.state.position;
        let input = car.prepare_player_input(Input {
            throttle: if tick > 120 { throttle } else { 0. },
            ..Default::default()
        });
        car.step(input, FIXED_DT, world);
        let p = car.state.position;
        assert!(p.is_finite() && car.state.velocity.is_finite());
        if crossed(gate, before, p) && (p - before).dot(direction) > 0. {
            result
                .crossed_at_kmh
                .get_or_insert(car.state.velocity.length() * 3.6);
        }
        result.lower_gate |= crossed(lower, before, p);
        result.distance = (p - point(gate)).dot(direction);
        result.height = p.y;
        if result.crossed_at_kmh.is_some() {
            result.airborne |= !car.telemetry.grounded;
            result.landed |= result.airborne && car.telemetry.grounded;
        }
        if result.distance > 80. {
            break;
        }
    }
    Ok(result)
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT track, career and BMW"]
fn installed_bridge_run() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let finale = catalog(
        &std::fs::read(root.join("GLOBAL/gameplay.bin"))?,
        &std::fs::read(root.join("GLOBAL/GLOBALB.BUN"))?,
    )?
    .finale;
    let mut loader = rockport_assets::sector::SectorLoader::new(&root)?;
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let (door, win, lose) = (point(finale.barrier), point(finale.win), point(finale.lose));
    let direction = (lose - win).with_y(0.).normalize();
    assert!(normal(finale.win).dot(direction) > 0.99);
    assert!(normal(finale.lose).dot(direction) > 0.99);
    for gate in [finale.win, finale.lose] {
        assert_eq!(gate.width, 50.);
        let n = normal(gate);
        let inside = |x, y| {
            let p = point(gate) + n.cross(Vec3::Y) * x + Vec3::Y * y;
            crossed(gate, p - n, p + n)
        };
        assert!(inside(24.9, 11.9) && inside(-24.9, -11.9));
        assert!(!inside(25.1, 0.) && !inside(0., -12.1));
    }
    // Preload the collision corridor so decoding latency cannot change a run.
    let mut sectors = Vec::new();
    for s in loader.streaming_inventory()? {
        let (min, max) = (Vec3::from(s.bounds_min), Vec3::from(s.bounds_max));
        if !(-2..18).any(|i| {
            let p = door.lerp(lose, i as f32 / 15.);
            p.distance(p.clamp(min, max)) < 130.
        }) {
            continue;
        }
        let geometry = loader.collision_geometry(s.id)?;
        if geometry.triangles.is_empty() && geometry.walls.is_empty() {
            continue;
        }
        sectors.push(Arc::new(crate::ground_world::build(
            geometry,
            &s,
            &attributes,
            vec![],
            vec![],
        )?));
    }
    let mut vehicle = drive::load(&root)?.1.vehicle;
    let mut door_state = BridgeDoor::load(&root)?;
    let mut blocked = sectors.clone();
    blocked.extend(door_state.closed_collision());
    let closed = CollisionWorld::from_sectors(blocked)?;
    let entry = normal(finale.barrier);
    let stopped = run(
        &mut vehicle,
        &closed,
        finale.barrier,
        finale.lose,
        entry,
        30.,
        1.,
    )?;
    door_state.open = true;
    sectors.extend(door_state.closed_collision());
    let open = CollisionWorld::from_sectors(sectors)?;
    let passed = run(
        &mut vehicle,
        &open,
        finale.barrier,
        finale.lose,
        entry,
        30.,
        1.,
    )?;
    // Deliberately keep the physical car running past the movie handoff.
    let jump = run(
        &mut vehicle,
        &open,
        finale.win,
        finale.lose,
        direction,
        180.,
        1.,
    )?;
    let short = run(
        &mut vehicle,
        &open,
        finale.win,
        finale.lose,
        direction,
        25.,
        0.5,
    )?;
    eprintln!("Door {stopped:?} -> {passed:?}. Jump {jump:?}. Short {short:?}");
    assert!(stopped.distance < 10. && passed.distance > 30.);
    assert!(passed.crossed_at_kmh.is_some());
    assert!(jump.crossed_at_kmh.is_some_and(|v| v > 150.));
    assert!(jump.airborne && jump.landed && !jump.lower_gate && jump.distance > 75.);
    assert!(short.crossed_at_kmh.is_some() && short.lower_gate && short.height < win.y);
    Ok(())
}
