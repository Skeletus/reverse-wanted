//! Replay a short high-heat chase from the installed player testing ground.
//! Pass --capture to save GPU checkpoints in target/pursuit-support.
use nfsmw_render::{Driver, DrivingInput};
use rockport_assets::catalog::Catalog;
use rockport_document::{Document, SceneKind};
use rockport_runtime::{police_driving, project};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let mut doc = Document::default();
    doc.project.world_profile = SceneKind::PursuitTestingGrounds.profile().into();
    doc.project.extra.insert(
        police_driving::FIELD.into(),
        serde_json::json!({
            "lane": 10068, "speed_kmh": 76., "initial_heat": 5,
            "units": ["COPGTOGHOST","COPSPORT","COPGTO","COPGHOST","COPSUV"]
        }),
    );
    let play = project::prepare(
        &root,
        &doc,
        &Catalog {
            entries: Vec::new(),
        },
    )?;
    let mut drive = play.driver;
    let dt = nfsmw_vehicle::FIXED_DT;
    let checkpoints = [
        ("start", 0),
        ("air", 450),
        ("approach", 360),
        ("crest", 280),
        ("block", 200),
        ("pass", 135),
        ("exit", 270),
        ("close", 112),
        ("beyond", 205),
    ];
    let mut previous = None;
    let mut deployed = false;
    let mut air_report = false;
    let mut advance = |drive: &mut rockport_runtime::drive::Drive, index: usize| {
        for tick in 0..checkpoints[index].1 {
            drive.step(
                DrivingInput {
                    throttle: if index >= 3 { 0.83 } else { 0.32 },
                    ..Default::default()
                },
                dt,
            );
            if tick % 4 == 0 {
                drive.update_visuals(dt * 4.);
            }
            let status = drive.pursuit_diagnostics().unwrap();
            let support = status.support;
            let map = drive.hud_frame().map.unwrap();
            assert_eq!(support.airborne, map.air.is_some());
            assert_eq!(support.roadblock, map.roadblock.is_some());
            assert_eq!(support.spikes, map.spikes);
            deployed |= support.spikes && support.roadblock && support.block_units > 0;
            air_report |= support.air_sight;
            let now = (
                support.plan,
                support.airborne,
                support.air_sight,
                support.block_units,
                support.spikes,
                status.active,
            );
            if previous != Some(now) {
                eprintln!(
                    "stage {index}, tick {tick}, speed {:.1} m/s, {support:?}",
                    drive.hud_frame().speed_mps
                );
                previous = Some(now);
            }
        }
        if index + 1 == checkpoints.len() {
            assert!(deployed, "expected a staffed roadblock with a strip");
            assert!(air_report, "expected independent helicopter sight");
        }
        Ok(())
    };
    if std::env::args().any(|arg| arg == "--capture") {
        let options = nfsmw_render::Options {
            width: 1280,
            height: 720,
            capture_dir: Some("target/pursuit-support".into()),
            ..Default::default()
        };
        return nfsmw_render::capture_streaming_driver(
            play.scene,
            options,
            drive,
            checkpoints.map(|(label, _)| label.to_string()).to_vec(),
            advance,
            |_| true,
        );
    }
    drive.presentation_started();
    for i in 0..checkpoints.len() {
        advance(&mut drive, i)?;
        drive.headless_stream_poll();
        nfsmw_render::validate_driving_frame(&drive.frame(), play.scene.meshes.len())?;
    }
    drive.reset();
    let map = drive.hud_frame().map.unwrap();
    assert!(map.air.is_none() && map.roadblock.is_none() && !map.spikes);
    Ok(())
}
