//! Installed end-to-end tests use the same editor preparation and ECS as Play.
use nfsmw_render::DrivingInput;
use rockport_assets::catalog::Catalog;
use rockport_document::{Document, SceneKind};
use rockport_runtime::{
    project,
    racing::{self, Mode, Settings},
    session::{RuntimeSession, FIXED_DT},
};
use std::{error::Error, path::PathBuf, time::Instant};

#[test]
fn reject_invalid_race_settings_before_world_load() {
    let mut doc = Document::default();
    doc.project.world_profile = SceneKind::RaceTestingGrounds.profile().into();
    doc.project.extra.insert(
        racing::FIELD.into(),
        serde_json::json!({"difficulty":"invalid"}),
    );
    assert!(project::prepare(
        std::path::Path::new("."),
        &doc,
        &Catalog { entries: vec![] }
    )
    .is_err());
}

#[test]
#[ignore = "Requires NFS_MW_ROOT and full streamed Rockport data"]
fn installed_race_sessions() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?);
    let events = racing::catalog(&root)?;
    let requested = std::env::var("RACE_EVENT").ok();
    let ids = [
        "race_bin_15/15_2_1_sprint",
        "race_bin_15/15_1_1_circuit",
        "race_bin_14/14_3_1_lapknockout",
        "race_bin_13/13_5_1_speedtrap",
        "race_bin_09/9_7_1_drag",
        "race_bin_14/14_4_1_tollbooth",
    ];
    let mut errors = Vec::new();
    for id in requested
        .as_deref()
        .map(|id| vec![id])
        .unwrap_or_else(|| ids.to_vec())
    {
        let event = events
            .iter()
            .find(|event| event.id == id)
            .ok_or_else(|| format!("missing {id}"))?;
        let config = Settings {
            event: id.into(),
            rivals: event.cars(),
            traffic: event.traffic,
            police: event.police,
            ..Default::default()
        };
        let mut doc = Document::default();
        doc.project.world_profile = SceneKind::RaceTestingGrounds.profile().into();
        doc.project
            .extra
            .insert(racing::FIELD.into(), serde_json::to_value(&config)?);
        let setup = Instant::now();
        let play = match project::prepare_transfer(&root, &doc, &Catalog { entries: vec![] }) {
            Ok(transfer) => transfer.activate(),
            Err(e) => {
                errors.push(format!("{id} {e}"));
                continue;
            }
        };
        let grid = play.driver.race_status().unwrap();
        assert_eq!(grid.participants.len(), config.rivals.len() + 1);
        let mut session = RuntimeSession::new(play.driver, &doc)?;
        loop {
            let ids = session
                .scene_updates()
                .into_iter()
                .filter_map(|u| match u {
                    nfsmw_render::SceneUpdate::Load { id, .. }
                    | nfsmw_render::SceneUpdate::PreparedLoad { id, .. } => Some(id),
                    _ => None,
                })
                .collect::<Vec<_>>();
            session.sectors_ready(&ids);
            if session.streaming_ready() {
                break;
            }
            if setup.elapsed().as_secs() > 90 {
                return Err(format!("{id} road loading timed out").into());
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        let mut cpu = std::time::Duration::ZERO;
        for step in 0..240 {
            let start = Instant::now();
            let ticks = session.advance(
                6. * FIXED_DT,
                DrivingInput {
                    throttle: 1.,
                    ..Default::default()
                },
            );
            cpu += start.elapsed();
            if step == 49 {
                let held = session.race_status().unwrap();
                assert_eq!(held.elapsed, 0.);
                for (a, b) in held.participants.iter().zip(&grid.participants) {
                    assert_eq!(a.position, b.position);
                }
                session.pause();
                session.advance(0.1, Default::default());
                assert_eq!(session.race_status().unwrap().elapsed, 0.);
                session.resume();
            }
            let ids = session
                .scene_updates()
                .into_iter()
                .filter_map(|u| match u {
                    nfsmw_render::SceneUpdate::Load { id, .. }
                    | nfsmw_render::SceneUpdate::PreparedLoad { id, .. } => Some(id),
                    _ => None,
                })
                .collect::<Vec<_>>();
            session.sectors_ready(&ids);
            session.present(ticks);
            let hud = session.hud_frame();
            assert!(hud.race.is_some());
            if step == 76 {
                let frame = session.frame().unwrap();
                assert!(frame
                    .mesh_transforms
                    .iter()
                    .all(|t| t.mesh_index < play.scene.meshes.len()));
                assert_eq!(
                    hud.map.unwrap().rivals.iter().flatten().count(),
                    config.rivals.len()
                );
            }
            if event.mode == Mode::Drag && hud.race.unwrap().results {
                break;
            }
        }
        let status = session.race_status().unwrap();
        let police = session.ambient_police_status();
        assert_eq!(police.is_some(), config.police);
        let stats = session.traffic_population();
        println!(
            "POPULATION {id} civilians {} patrols {} pursuits {}",
            stats.spawned,
            police.map_or(0, |p| p.spawned),
            police.map_or(0, |p| p.started)
        );
        println!(
            "SESSION {id} wall {:.1}s simulation {:.1}s tick {:.2}ms {} {:?}",
            setup.elapsed().as_secs_f32(),
            status.elapsed,
            cpu.as_secs_f32() * 1000. / ((status.elapsed + 3.) * 120.),
            status.phase,
            status
                .participants
                .iter()
                .map(|p| (&p.name, p.distance as i32, p.speed_kmh as i32, &p.action))
                .collect::<Vec<_>>()
        );
        if status.participants.iter().enumerate().any(|(i, p)| {
            !p.position.is_finite()
                || (p.position - grid.participants[i].position)
                    .with_y(0.)
                    .length()
                    < 5.
                || p.distance < 5.
        }) {
            errors.push(format!("{id}: a car did not launch"));
        }
        session.reset_race();
        assert_eq!(session.race_status().unwrap().elapsed, 0.);
        assert_eq!(session.hud_frame().race.unwrap().countdown, 3.);
        session.stop();
        assert!(session.race_status().is_none());
    }
    assert!(errors.is_empty(), "{errors:?}");
    Ok(())
}

#[test]
#[ignore = "Requires NFS_MW_ROOT and streamed Rockport collision and traffic"]
fn installed_drag_traffic() -> Result<(), Box<dyn Error>> {
    use nfsmw_render::Driver;
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?);
    let event = racing::catalog(&root)?
        .into_iter()
        .find(|e| e.id == "race_bin_09/9_7_1_drag")
        .ok_or("missing drag event")?;
    let settings = Settings {
        rivals: event.cars(),
        event: event.id,
        traffic: true,
        police: false,
        ..Default::default()
    };
    let mut doc = Document::default();
    doc.project.world_profile = SceneKind::RaceTestingGrounds.profile().into();
    doc.project
        .extra
        .insert(racing::FIELD.into(), serde_json::to_value(settings)?);
    let mut drive = project::prepare(&root, &doc, &Catalog { entries: vec![] })?.driver;
    let start = Instant::now();
    let mut next_shift = 0;
    for i in 0..120 * 80 {
        if i % 12 == 0 {
            drive.headless_stream_poll();
            while !drive.streaming_ready() {
                if start.elapsed().as_secs() > 150 {
                    return Err("stream timed out".into());
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
                drive.headless_stream_poll();
            }
        }
        let shift = i >= next_shift && drive.vehicle.state.engine_rpm > 7800.;
        if shift {
            next_shift = i + 48;
        }
        drive.step(
            DrivingInput {
                throttle: 1.,
                shift_delta: i8::from(shift),
                ..Default::default()
            },
            nfsmw_vehicle::FIXED_DT,
        );
        if i % 120 == 0 && drive.hud_frame().race.unwrap().results {
            break;
        }
    }
    let stats = drive.traffic_population();
    let status = drive.race_status().unwrap();
    println!(
        "SCRIPTED {} spawned, {} active after {:.2}s, {:.1} m, {}",
        stats.spawned, stats.active, status.elapsed, status.participants[0].distance, status.phase
    );
    assert!(stats.spawned > 0);
    assert!(status.participants[0].distance > 100.);
    assert!(drive.hud_frame().race.unwrap().results);
    drive.reset();
    assert_eq!(drive.traffic_population().active, 0);
    Ok(())
}
