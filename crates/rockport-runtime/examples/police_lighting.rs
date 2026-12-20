//! cargo run --offline -p rockport-runtime --example police_lighting -- target/pursuit-night
//! Default lane 6561 is a residential street. Append 10068 for the tunnel.
//! Append a group number after the lane (e.g. 6561 2) for front and rear
//! inspections only. Groups 1–3 cover all nine installed ground units.
//! Set ROCKPORT_CAPTURE_HOUR=13 for daylight, ROCKPORT_GRAPHICS_BENCH=1 for GPU timing.
use glam::{Mat4, Vec3};
use nfsmw_render::{Driver, DrivingFrame, DrivingInput, Options, SceneUpdate};
use rockport_assets::catalog::Catalog;
use rockport_document::{Document, SceneKind};
use rockport_runtime::{drive::Drive, police_driving, project};
use std::{env, path::PathBuf};

const GROUPS: [[&str; 4]; 3] = [
    ["COPGTOGHOST", "COPSUV", "COPMIDSIZE", "COPSPORT"],
    ["COPGHOST", "COPSUVL", "COPGTO", "COPSPORTGHOST"],
    ["COPMIDSIZE", "COPSUV", "COPSPORTHENCH", "COPGTO"],
];

// The paired shots suppress only lamp presentation. The normal driver retains
// all simulation, streaming, time and per-mesh state across the comparison.
struct Inspection {
    drive: Drive,
    lamps: Vec<Option<(usize, usize)>>, // unit slot, LED bank
    off: bool,
    detail: bool,
}

impl Driver for Inspection {
    fn reset(&mut self) {
        self.drive.reset()
    }
    fn step(&mut self, input: DrivingInput, dt: f32) {
        self.drive.step(input, dt)
    }
    fn presentation_started(&mut self) {
        self.drive.presentation_started()
    }
    fn take_scene_updates(&mut self) -> Vec<SceneUpdate> {
        self.drive.take_scene_updates()
    }
    fn sectors_ready(&mut self, ids: &[u32]) {
        self.drive.sectors_ready(ids)
    }
    fn residency_scene_updates(&self) -> Vec<SceneUpdate> {
        self.drive.residency_scene_updates()
    }
    fn status(&self) -> &'static str {
        self.drive.status()
    }
    fn telemetry(&self) -> String {
        self.drive.telemetry()
    }
    fn frame(&self) -> DrivingFrame {
        let mut frame = self.drive.frame();
        if self.detail {
            frame.camera_vertical_fov_degrees = 34.;
            frame.camera_native_fov_turns = None;
            frame.camera_recording_fov = false;
        }
        if self.off {
            for transform in &mut frame.mesh_transforms {
                if self.lamps[transform.mesh_index].is_some() {
                    transform.matrix[3][1] -= 3000.;
                }
            }
        }
        frame
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let out = env::args_os().nth(1).ok_or("supply a capture directory")?;
    if env::var_os("ROCKPORT_CAPTURE_HOUR").is_none() {
        env::set_var("ROCKPORT_CAPTURE_HOUR", "22");
    }
    let bench = env::var_os("ROCKPORT_GRAPHICS_BENCH").is_some();
    let lane = env::args().nth(2).map_or(Ok(6561), |s| s.parse::<u32>())?;
    let group = env::args().nth(3).map(|s| s.parse::<usize>()).transpose()?;
    let units = match group {
        None => GROUPS[0],
        Some(i @ 1..=3) => GROUPS[i - 1],
        _ => return Err("choose a fleet inspection group from 1 to 3".into()),
    };
    let mut doc = Document::default();
    doc.project.world_profile = SceneKind::PursuitTestingGrounds.profile().into();
    doc.project.extra.insert(
        police_driving::FIELD.into(),
        serde_json::json!({
            "lane": lane, "speed_kmh": 28., "units": units
        }),
    );
    let play = project::prepare(&root, &doc, &Catalog { entries: vec![] })?;
    let options = Options {
        width: 1280,
        height: 720,
        capture_dir: Some(out.into()),
        ..Default::default()
    };
    // Fixed 120 Hz ticks between shots. A zero interval preserves the exact
    // pose for comparisons, including the active LED bank and headlamps.
    let mut shots = vec![
        ("arrival", 0),
        ("front", 0),
        ("tail-1", 288),
        ("tail-1-off", 0),
        ("tail-2", 16),
        ("tail-2-off", 0),
        ("approach", 56),
        ("closing", 120),
        ("fleet", 128),
        ("fleet-off", 0),
        ("rear-1", 0),
        ("rear-1-off", 0),
        ("rear-2", 8),
        ("rear-3", 8),
        ("rear-4", 8),
        ("rear-5", 8),
        ("chase", 8),
    ];
    let labels = if group.is_some() {
        shots = [("front", 0), ("back", 0)].repeat(units.len());
        units
            .iter()
            .flat_map(|u| [format!("{u}-front"), format!("{u}-rear")])
            .collect()
    } else {
        shots.iter().map(|(name, _)| name.to_string()).collect()
    };
    // The initial poses are separated by 10 m and each car has one bank
    // illuminated. Align each camera with its car's actual pitch and yaw.
    let lamps = play
        .scene
        .meshes
        .iter()
        .map(|mesh| {
            let (model, _) = mesh.name.strip_suffix("::flash")?.split_once("::")?;
            let slot = units.iter().position(|&unit| model == unit)?;
            Some((slot, usize::from(mesh.vertices[0].color[0] < 0.5)))
        })
        .collect();
    let mut seen = [[false; 2]; 4];
    nfsmw_render::capture_streaming_driver(
        play.scene,
        options,
        Inspection {
            drive: play.driver,
            lamps,
            off: false,
            detail: false,
        },
        labels,
        |rig, index| {
            let (name, steps) = shots[index];
            rig.off = name.ends_with("-off");
            rig.detail = matches!(name, "front" | "back");
            let dt = nfsmw_vehicle::FIXED_DT;
            for tick in 0..steps {
                rig.step(
                    DrivingInput {
                        throttle: 0.06,
                        ..Default::default()
                    },
                    dt,
                );
                if tick % 4 == 3 {
                    rig.drive.update_visuals(4. * dt);
                }
            }
            let frame = rig.frame();
            let bmw = rig.drive.vehicle.state.position;
            let mut active = [0; 2];
            let mut poses = [None; 4];
            for part in &frame.mesh_transforms {
                if let Some((slot, bank)) = rig.lamps[part.mesh_index] {
                    if (part.matrix[3][1] - bmw.y).abs() < 100. {
                        active[bank] += 1;
                        seen[slot][bank] = true;
                        poses[slot] = Some(Mat4::from_cols_array_2d(&part.matrix));
                    }
                }
            }
            if rig.off {
                assert_eq!(active, [0, 0]);
            }
            let mut body = Mat4::from_cols_array_2d(&frame.mesh_transforms[0].matrix);
            let (eye, target) = if rig.detail {
                let slot = if group.is_some() { index / 2 } else { 2 };
                let end = if name == "front" { -1. } else { 1. };
                body = poses[slot].ok_or("inspection unit has no active lens")?;
                let h = if units[slot].starts_with("COPSUV") {
                    1.65
                } else {
                    1.1
                };
                (Vec3::new(1.2, h + 0.6, 4.8 * end), Vec3::new(0., h, 0.))
            } else if name.starts_with("rear") {
                (Vec3::new(-2.4, 1.4, 4.2), Vec3::new(0., 0.65, 0.8))
            } else if name.starts_with("tail") {
                (Vec3::new(1.8, 1.2, 4.), Vec3::new(0., 0.65, 0.9))
            } else if name == "chase" {
                (Vec3::new(0., 2.1, 6.6), Vec3::new(0., 0.85, -3.4))
            } else if name == "closing" {
                (Vec3::new(-1.8, 2.05, -2.6), Vec3::new(0., 1., 5.))
            } else {
                (Vec3::new(-4.5, 2.8, -5.), Vec3::new(0., 0.6, 5.))
            };
            let eye = body.transform_point3(eye);
            let target = body.transform_point3(target);
            env::set_var(
                "ROCKPORT_CAPTURE_VIEW",
                format!(
                    "{} {} {} {} {} {}",
                    eye.x, eye.y, eye.z, target.x, target.y, target.z
                ),
            );
            if bench && name.starts_with("fleet") {
                env::set_var("ROCKPORT_GRAPHICS_BENCH", "1");
            } else {
                env::remove_var("ROCKPORT_GRAPHICS_BENCH");
            }
            let ranges: Vec<_> = rig
                .drive
                .police_debug()
                .map(|c| c.position.distance(bmw))
                .collect();
            eprintln!(
                "{name}: BMW {:.1} km/h, ranges {ranges:.1?} m, red/blue lenses {active:?}",
                frame.speed_kmh
            );
            if name == "fleet" {
                assert!(
                    active[0] > 0 && active[1] > 0,
                    "expected both banks in the fleet"
                );
                assert!(
                    ranges.iter().filter(|&&r| r < 20.).count() >= 2,
                    "expected close pursuit"
                );
            }
            Ok(())
        },
        |rig| rig.drive.streaming_ready(),
    )?;
    if group.is_none() {
        for (unit, banks) in units.into_iter().zip(seen) {
            assert_eq!(banks, [true, true], "{unit} did not alternate");
        }
    }
    Ok(())
}
