//! Installed-data field endurance sweep. See docs/rockport-engine/M9-MATRIX.md.
use super::*;
use crate::racing::{self, Difficulty, Event, Mode, Settings};
use rockport_assets::{
    catalog::Catalog,
    sector::{SectorInfo, SectorLoader},
};
use rockport_document::{Document, SceneKind};
use serde_json::{json, Value};
use std::{
    io::Write,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
    time::Instant,
};

#[derive(Default, Copy, Clone)]
struct Watch {
    best: f32,
    last: f32,
    longest: f32,
    at: Vec3,
}

struct Session {
    drive: Drive,
    length: f32,
    limit: f32,
}

fn prepare(root: &Path, event: &Event, difficulty: Difficulty) -> Result<Session, Box<dyn Error>> {
    let config = Settings {
        event: event.id.clone(),
        rivals: event.cars(),
        traffic: true,
        police: true,
        difficulty,
        ..Default::default()
    };
    let mut doc = Document::default();
    doc.project.world_profile = SceneKind::RaceTestingGrounds.profile().into();
    doc.project
        .extra
        .insert(racing::FIELD.into(), serde_json::to_value(&config)?);
    let mut drive = crate::project::prepare(root, &doc, &Catalog { entries: vec![] })?.driver;
    // Keep the streamer present for admission checks. Replace just the static
    // collision layers, retaining production custom geometry in Drive.
    assert!(drive.streaming.is_some());
    let points = drive.race.as_ref().unwrap().test_route_points();
    let length = points.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
    let mut loader = SectorLoader::new(root)?;
    let mut collision = nfsmw_formats::collision::CollisionGeometry::default();
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);
    for sector in loader.streaming_inventory()? {
        let a = Vec3::from(sector.bounds_min);
        let b = Vec3::from(sector.bounds_max);
        if points
            .iter()
            .any(|&p| p.clamp(a, b).distance_squared(p) < 175. * 175.)
        {
            let part = loader.collision_geometry(sector.id)?;
            collision.triangles.extend(part.triangles);
            collision.walls.extend(part.walls);
            low = low.min(a);
            high = high.max(b);
        }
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
    Ok(Session {
        drive,
        length,
        limit,
    })
}

fn run(
    root: &Path,
    event: &Event,
    difficulty: Difficulty,
    session: &mut Session,
) -> Result<Value, Box<dyn Error>> {
    let drive = &mut session.drive;
    let length = session.length;
    drive.race.as_mut().unwrap().set_test_difficulty(difficulty);
    let initial = drive.traffic_population().spawned;
    let mut pilot = racing::tests::Pilot::new(root)?;
    let seconds = 80 + (length * f32::from(event.laps) / 14.).ceil() as usize;
    let grid = drive.vehicle.state.position;
    let mut watch = [Watch::default(); 4];
    let mut next_shift = 0;
    let mut next_tap = 0;
    let mut taps = 0;
    let mut stop = "timeout";
    let mut error = None;
    let start = Instant::now();
    let mut ticks = 0;
    'race: for tick in 0..seconds * 120 {
        ticks = tick + 1;
        // Sample the actual chase camera and run the admissions normally
        // driven by take_scene_updates, omitting GPU and mesh streaming.
        if tick % 12 == 0 {
            drive.present_interpolated(0.1, 1.);
            drive.population_tick();
            drive.police_population_tick();
        }
        let mut input = pilot.field_controls(drive);
        if event.mode == Mode::Drag {
            let engine = drive.vehicle.state.engine_rpm / session.limit;
            if tick >= next_shift {
                input.shift_delta = if engine > 0.93 {
                    1
                } else if drive.vehicle.state.gear > 1 && engine < 0.44 {
                    -1
                } else {
                    0
                };
                if input.shift_delta != 0 {
                    next_shift = tick + 48;
                }
            }
            if tick < next_tap {
                input.steering = 0.;
            } else if input.steering != 0. {
                taps += 1;
                next_tap = tick + 36;
            }
        }
        drive.step(input, nfsmw_vehicle::FIXED_DT);
        if drive.race.as_ref().unwrap().complete() {
            stop = "result";
            break;
        }
        if tick % 120 != 119 {
            continue;
        }
        let status = drive.race_status().unwrap();
        let hud = drive.hud_frame().race.unwrap();
        if tick >= 1200 && hud.countdown > 0. {
            stop = "grid";
            break;
        }
        for (i, p) in status.participants.iter().enumerate() {
            if !p.position.is_finite()
                || !p.distance.is_finite()
                || !p.speed_kmh.is_finite()
                || p.position.y < -100.
            {
                stop = "invalid_pose";
                error = Some(format!(
                    "slot {i} at {}s {:?} {}",
                    status.elapsed, p.position, p.distance
                ));
                break 'race;
            }
            let w = &mut watch[i];
            if hud.rows[i].finish.is_some() || hud.rows[i].retired.is_some() {
                continue;
            }
            if p.distance > w.best + 10. {
                w.best = p.distance;
                w.last = status.elapsed;
            }
            if status.elapsed - w.last > w.longest {
                w.longest = status.elapsed - w.last;
                w.at = p.position;
            }
        }
        if watch[0].longest >= 35. && !matches!(event.mode, Mode::Tollbooth | Mode::Speedtrap) {
            stop = "stalled";
            break;
        }
    }
    let sim = start.elapsed().as_secs_f32();
    let status = drive.race_status().unwrap();
    let hud = drive.hud_frame().race.unwrap();
    let cops = drive.ambient_police_status().ok_or("dispatch missing")?;
    let fired = drive
        .race
        .as_ref()
        .unwrap()
        .spawned
        .iter()
        .filter(|&&s| s)
        .count();
    let traffic = drive.traffic_population();
    let mut rows = Vec::new();
    for (i, p) in status.participants.iter().enumerate() {
        let w = watch[i];
        let row = &hud.rows[i];
        rows.push(json!({
            "slot": i, "car": p.name, "rank": p.rank, "lap": p.lap,
            "gate": p.checkpoint, "m": p.distance.round() as i32, "kmh": p.speed_kmh.round() as i32,
            "at": p.position.round().as_ivec3().to_array(), "action": p.action,
            "finish": row.finish, "retired": row.retired, "score": row.score,
            "stall": w.longest.round() as u32, "near": w.at.round().as_ivec3().to_array(),
            "pending": (row.finish.is_none() && row.retired.is_none()).then(|| (hud.elapsed - w.last).round() as u32),
        }));
    }
    assert_eq!(rows.len(), usize::from(event.opponents) + 1);
    assert_eq!(hud.results, stop == "result");
    drive.reset();
    assert_eq!(drive.vehicle.state.position, grid);
    assert_eq!(drive.race_status().unwrap().elapsed, 0.);
    assert_eq!(drive.hud_frame().race.unwrap().countdown, 3.);
    Ok(json!({
        "stop": stop, "phase": hud.phase, "elapsed": hud.elapsed, "sim_wall": sim,
        "progress": hud.progress, "length": length.round() as u32, "laps": hud.laps,
        "gates": hud.gates, "passed": hud.passed, "cameras": hud.cameras,
        "traffic": traffic.spawned - initial, "patrols": cops.spawned, "pursuits": cops.started,
        "scripted": drive.race.as_ref().unwrap().course.src.traffic_spawns.len(),
        "fired": fired, "taps": taps, "ticks": ticks, "error": error,
        "cars": rows,
    }))
}

fn sweep(
    root: &Path,
    event: &Event,
    index: usize,
    file: &Mutex<std::fs::File>,
    errors: &AtomicUsize,
) {
    let levels = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];
    let mut session = None;
    for offset in 0..3 {
        let d = levels[(index + offset) % 3];
        let timer = Instant::now();
        let fresh = session.is_none();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if session.is_none() {
                session = Some(prepare(root, event, d)?);
            }
            run(root, event, d, session.as_mut().unwrap())
        }));
        let mut value = match result {
            Ok(Ok(v)) => v,
            Ok(Err(err)) => json!({"stop":"error","error":err.to_string()}),
            Err(err) => {
                let msg = err
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or(err.downcast_ref::<&str>().copied());
                json!({"stop":"panic","error":msg})
            }
        };
        if value["stop"] != "result" {
            errors.fetch_add(1, Ordering::Relaxed);
        }
        if !value["error"].is_null() || value["stop"] == "panic" {
            session = None;
        }
        value["id"] = json!(event.id);
        value["mode"] = json!(event.mode.label());
        value["level"] = json!(d);
        value["start"] = json!(offset + 1);
        value["fresh"] = json!(fresh);
        value["wall"] = json!(timer.elapsed().as_secs_f32());
        writeln!(file.lock().unwrap(), "{value}").unwrap();
    }
}

#[test]
#[ignore = "requires NFS_MW_ROOT and M9_MATRIX output path"]
fn installed_matrix() -> Result<(), Box<dyn Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let file = Mutex::new(std::fs::File::create(
        std::env::var_os("M9_MATRIX").ok_or("set M9_MATRIX")?,
    )?);
    let workers: usize = std::env::var("M9_WORKERS")
        .unwrap_or_else(|_| "2".into())
        .parse()?;
    let ids = std::env::var("M9_IDS").unwrap_or_default();
    let events = racing::catalog(&root)?;
    for id in ids.split(',').filter(|_| !ids.is_empty()) {
        if !events.iter().any(|e| id == e.id) {
            return Err(format!("Event not in catalog: {id}").into());
        }
    }
    let mut queue = vec![];
    for (i, e) in events.iter().enumerate() {
        if !ids.is_empty() && !ids.split(',').any(|id| id == e.id) {
            continue;
        }
        queue.push((e, i));
    }
    assert!(!queue.is_empty() && workers > 0);
    let index = AtomicUsize::new(0);
    let errors = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..workers.min(queue.len()) {
            std::thread::Builder::new()
                .stack_size(8 * 1024 * 1024)
                .spawn_scoped(scope, || {
                    while let Some(&(e, i)) = queue.get(index.fetch_add(1, Ordering::Relaxed)) {
                        sweep(&root, e, i, &file, &errors);
                    }
                })
                .unwrap();
        }
    });
    assert_eq!(
        errors.load(Ordering::Relaxed),
        0,
        "see M9_MATRIX for non-results"
    );
    Ok(())
}
