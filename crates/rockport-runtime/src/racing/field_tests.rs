//! End-to-end fixed-step regression. Preload collision along the whole track
//! so that wall-clock rendering speed cannot change what is resident.
use super::*;
use crate::racing::{self, Mode, Settings};
use rockport_assets::{
    catalog::Catalog,
    sector::{SectorInfo, SectorLoader},
};
use rockport_document::{Document, SceneKind};

fn run(id: &str, seconds: usize, parked: bool) -> Result<(), Box<dyn Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let event = racing::catalog(&root)?
        .into_iter()
        .find(|e| e.id == id)
        .ok_or("event missing")?;
    let mut doc = Document::default();
    let config = Settings {
        event: id.into(),
        rivals: event.cars(),
        traffic: false,
        police: false,
        ..Default::default()
    };
    doc.project.world_profile = SceneKind::RaceTestingGrounds.profile().into();
    doc.project
        .extra
        .insert(racing::FIELD.into(), serde_json::to_value(&config)?);
    let mut drive = crate::project::prepare(&root, &doc, &Catalog { entries: vec![] })?.driver;
    drive.streaming = None;
    let route = racing::preview(&root, id)?;
    let mut loader = SectorLoader::new(&root)?;
    let mut collision = nfsmw_formats::collision::CollisionGeometry::default();
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);
    for sector in loader.streaming_inventory()? {
        let a = Vec3::from(sector.bounds_min);
        let b = Vec3::from(sector.bounds_max);
        if !route
            .points
            .iter()
            .any(|&p| p.clamp(a, b).distance_squared(p) < 45. * 45.)
        {
            continue;
        }
        let part = loader.collision_geometry(sector.id)?;
        collision.triangles.extend(part.triangles);
        collision.walls.extend(part.walls);
        low = low.min(a);
        high = high.max(b);
    }
    let bounds = SectorInfo {
        id: 0,
        bounds_min: low.to_array(),
        bounds_max: high.to_array(),
    };
    let bytes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    drive.replace_collision_world(crate::ground_world::build(
        collision,
        &bounds,
        &bytes,
        vec![],
        vec![],
    )?);
    let limit = crate::powertrain::read(&bytes)?.0.rpm_limit;
    let mut pilot = racing::tests::Pilot::new(&root)?;
    let mut next_shift = 0;
    let start = std::time::Instant::now();
    for tick in 0..seconds * 120 {
        let input = if parked {
            DrivingInput {
                handbrake: true,
                ..Default::default()
            }
        } else if event.mode != Mode::Drag {
            pilot.controls(&drive)
        } else {
            let shift = drive.vehicle.state.engine_rpm > 0.93 * limit && tick >= next_shift;
            if shift {
                next_shift = tick + 48;
            }
            DrivingInput {
                throttle: 1.,
                shift_delta: if shift { 1 } else { 0 },
                ..Default::default()
            }
        };
        drive.step(input, nfsmw_vehicle::FIXED_DT);
        if tick % 2400 == 0 || drive.race.as_ref().unwrap().complete() {
            let status = drive.race_status().unwrap();
            eprintln!(
                "FIELD {id} {:.1}s wall {:.2}s {} {:?}",
                status.elapsed,
                start.elapsed().as_secs_f32(),
                status.phase,
                status
                    .participants
                    .iter()
                    .map(|p| (
                        &p.name,
                        p.rank,
                        p.distance as i32,
                        p.speed_kmh as i32,
                        &p.action
                    ))
                    .collect::<Vec<_>>()
            );
            if drive.race.as_ref().unwrap().complete() {
                let result = drive.hud_frame().race.unwrap();
                assert!(result.results);
                if parked {
                    assert_eq!(result.phase, "Knocked out");
                    assert_eq!(result.rows[0].rank, config.rivals.len() + 1);
                } else if result.rows[0].finish.is_none() {
                    return Err(format!("{id} {}", result.phase).into());
                }
                drive.reset();
                assert_eq!(drive.hud_frame().race.unwrap().countdown, 3.);
                return Ok(());
            }
        }
    }
    Err(format!("{id} did not reach results").into())
}

#[test]
#[ignore = "requires NFS_MW_ROOT and complete course collision"]
fn installed_knockout_field() -> Result<(), Box<dyn Error>> {
    run("race_bin_15/15_3_1_knockout", 240, true)
}

#[test]
#[ignore = "requires NFS_MW_ROOT and complete course collision"]
fn installed_drag_field() -> Result<(), Box<dyn Error>> {
    run("race_bin_09/9_7_1_drag", 90, false)
}

#[test]
#[ignore = "requires NFS_MW_ROOT and complete course collision"]
fn installed_road_fields() -> Result<(), Box<dyn Error>> {
    let ids = [
        "race_bin_15/15_2_1_sprint",
        "race_bin_15/15_1_1_circuit",
        "race_bin_13/13_5_1_speedtrap",
        "race_bin_14/14_4_1_tollbooth",
        "race_bin_15/15_3_1_knockout",
    ];
    let mut errors = Vec::new();
    for id in ids {
        if let Err(e) = run(id, 480, false) {
            errors.push(e.to_string());
        }
    }
    assert!(errors.is_empty(), "{errors:?}");
    Ok(())
}

/// Run the ordinary streamer and acknowledge CPU scene updates in lieu of a
/// GPU. Let ambient dispatch decide whether officers witness the player's run.
#[test]
#[ignore = "requires the full NFS_MW_ROOT installation and streamed Rockport"]
fn installed_streamed_sprint() -> Result<(), Box<dyn Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let event = racing::catalog(&root)?
        .into_iter()
        .find(|e| e.id == "race_bin_15/15_2_1_sprint")
        .ok_or("missing sprint")?;
    let settings = Settings {
        rivals: event.cars(),
        event: event.id,
        traffic: true,
        police: true,
        ..Default::default()
    };
    let mut doc = Document::default();
    doc.project.world_profile = SceneKind::RaceTestingGrounds.profile().into();
    doc.project
        .extra
        .insert(racing::FIELD.into(), serde_json::to_value(settings)?);
    let mut drive = crate::project::prepare(&root, &doc, &Catalog { entries: vec![] })?.driver;
    let mut pilot = racing::tests::Pilot::new(&root)?;
    let start = std::time::Instant::now();
    let grid = drive.vehicle.state.position;
    let mut max_distance = 0_f32;
    for tick in 0..120 * 240 {
        if tick % 12 == 0 {
            drive.headless_stream_poll();
            while !drive.streaming_ready() {
                if start.elapsed().as_secs() > 240 {
                    return Err("stream timed out".into());
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
                drive.headless_stream_poll();
            }
        }
        let input = pilot.controls(&drive);
        drive.step(input, nfsmw_vehicle::FIXED_DT);
        if tick % 1200 == 0 || drive.race.as_ref().unwrap().complete() {
            let status = drive.race_status().unwrap();
            let cops = drive.ambient_police_status().unwrap();
            let traffic = drive.traffic_population();
            max_distance = max_distance.max(status.participants[0].distance);
            eprintln!(
                "STREAM {:.2}s {:.0}m {} civilians {} patrols {} pursuits {} {:?}",
                status.elapsed,
                status.participants[0].distance,
                status.phase,
                traffic.spawned,
                cops.spawned,
                cops.started,
                cops.phase
            );
            assert!(status
                .participants
                .iter()
                .all(|p| p.position.is_finite() && p.position.y > -100.));
            if drive.race.as_ref().unwrap().complete() {
                break;
            }
        }
    }
    assert!(max_distance > 500.);
    assert!(drive.traffic_population().spawned > 0);
    assert!(drive.ambient_police_status().unwrap().spawned > 0);
    drive.reset();
    assert_eq!(drive.vehicle.state.position, grid);
    assert_eq!(drive.race_status().unwrap().elapsed, 0.);
    Ok(())
}
