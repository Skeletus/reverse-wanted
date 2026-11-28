//! Actual BMW/original-placement frames and telemetry. No original-game parity.
#[path = "support/m63_fixture.rs"]
mod fixture;
use glam::{Mat4, Vec3};
use nfsmw_render::{Driver, DrivingFrame, DrivingInput, MeshTransform, Options, SceneUpdate};
use nfsmw_vehicle::FIXED_DT;
use serde_json::json;
use std::{collections::BTreeMap, fs, path::PathBuf, time::Instant};

fn frame(f: &fixture::Fixture) -> DrivingFrame {
    let mut frame = f.drive.frame();
    let matrices: BTreeMap<_, _> = f
        .drive
        .props
        .render_updates()
        .into_iter()
        .flat_map(|update| match update {
            SceneUpdate::InstanceTransforms { transforms, .. } => transforms
                .into_iter()
                .map(|t| ((t.scene, t.instance), (t.matrix, t.visible)))
                .collect::<Vec<_>>(),
            _ => vec![],
        })
        .collect();
    for (mesh_index, mesh) in f
        .scene
        .meshes
        .iter()
        .enumerate()
        .filter(|(_, m)| m.name.ends_with(":m63"))
    {
        let mut words = mesh.name.split(':');
        let key = words
            .next()
            .and_then(|w| w.parse().ok())
            .zip(words.next().and_then(|w| w.parse().ok()));
        if let Some((matrix, visible)) = key.and_then(|k| matrices.get(&k)) {
            frame.mesh_transforms.push(MeshTransform {
                mesh_index,
                matrix: if *visible {
                    *matrix
                } else {
                    Mat4::from_scale(Vec3::ZERO).to_cols_array_2d()
                },
            });
        }
    }
    let origin = f.source.original_pose.transform_point3(Vec3::ZERO);
    let side = Vec3::Y.cross(f.toward);
    frame.camera_eye = (origin + f.toward * 4. - side * 6. + Vec3::Y * 3.5).to_array();
    frame.camera_target = (origin + Vec3::Y * 0.6).to_array();
    frame.camera_up = Vec3::Y.to_array();
    frame.camera_vertical_fov_degrees = 55.;
    frame.camera_native_fov_turns = None;
    frame.camera_recording_fov = false;
    frame
}
fn main() -> fixture::Result<()> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let args: Vec<_> = std::env::args().collect();
    let output = PathBuf::from(
        args.get(1)
            .ok_or("usage: OUTPUT_NEW_DIR [sector=171] [speed_kmh=60] [--telemetry-only]")?,
    );
    let sector = args.get(2).map_or(Ok(171), |v| v.parse::<u32>())?;
    let kmh = args.get(3).map_or(Ok(60.), |v| v.parse::<f32>())?;
    if !kmh.is_finite() || !(1. ..=250.).contains(&kmh) {
        return Err("speed outside diagnostic range".into());
    }
    if output.exists()
        || output
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("output must be fresh with no parent traversal".into());
    }
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(std::path::Path::new("."));
    if fs::canonicalize(parent)?.starts_with(fs::canonicalize(&root)?) {
        return Err("output cannot be in original installation".into());
    }
    fs::create_dir(&output)?;
    let registration = args
        .windows(2)
        .find(|pair| pair[0] == "--registration")
        .map(|pair| pair[1].parse::<usize>())
        .transpose()?;
    let mut f = if let Some(registration) = registration {
        fixture::load_registration(&root, sector, registration)?
    } else {
        fixture::load(&root, sector)?
    };
    let id = f.source.identity.registration_offset as u64;
    f.drive
        .vehicle
        .diagnostic_initial_motion(f.toward * (kmh / 3.6), Vec3::ZERO)?;
    let mut frames = vec![("before".to_owned(), frame(&f), f.drive.hud_frame())];
    let mut trace = Vec::new();
    let mut impact = None;
    let mut cost = Vec::new();
    let simulation_started = Instant::now();
    let mut max_displacement = 0_f32;
    let initial = f
        .drive
        .props
        .bodies
        .iter()
        .find(|p| p.id == id)
        .ok_or("source body absent")?
        .body
        .position;
    for tick in 0..360 {
        let before = f.drive.vehicle.state.velocity;
        let start = Instant::now();
        f.drive.step(DrivingInput::default(), FIXED_DT);
        cost.push(start.elapsed().as_secs_f64() * 1000.);
        let prop = f
            .drive
            .props
            .bodies
            .iter()
            .find(|p| p.id == id)
            .ok_or("source body lost")?;
        let rb = &prop.body;
        if !Vec3::from(rb.position).is_finite()
            || !Vec3::from(rb.velocity).is_finite()
            || !f.drive.vehicle.state.position.is_finite()
        {
            return Err("nonfinite original-world state".into());
        }
        max_displacement = max_displacement.max(Vec3::from(rb.position).distance(initial.into()));
        let hits:Vec<_>=f.drive.props.last_report.impacts.iter().map(|hit|json!({"id":hit.id,"fraction":hit.fraction,"point":hit.point.to_array(),"normal":hit.normal.to_array(),"relative_speed":hit.relative_normal_speed,"impulse":hit.impulse})).collect();
        let target_hit = f
            .drive
            .props
            .last_report
            .impacts
            .iter()
            .any(|hit| hit.id == id && hit.impulse > 0.);
        trace.push(json!({"tick":tick,"vehicle_position":f.drive.vehicle.state.position.to_array(),"vehicle_velocity_before":before.to_array(),"vehicle_velocity":f.drive.vehicle.state.velocity.to_array(),"prop_position":rb.position,"prop_velocity":rb.velocity,"prop_angular_velocity":rb.angular_velocity,"prop_quaternion":rb.quaternion,"awake":rb.awake,"impacts":hits,"world_contacts":f.drive.props.last_report.world_contacts.len(),"residency_blocked":f.drive.props.last_report.residency_blocked_ids,"boundary_blocked":f.drive.vehicle.telemetry.boundary_blocked}));
        if impact.is_none() && target_hit {
            impact = Some(tick);
            frames.push((format!("contact-{tick:03}"), frame(&f), f.drive.hud_frame()));
        }
        if let Some(first) = impact {
            let elapsed = tick - first;
            if [1, 4, 12, 30, 60, 120, 240].contains(&elapsed) {
                frames.push((
                    format!("after-{elapsed:03}"),
                    frame(&f),
                    f.drive.hud_frame(),
                ));
            }
        }
    }
    let simulation_duration_ms = simulation_started.elapsed().as_secs_f64() * 1000.;
    let max_step_us_after_warmup = cost.iter().skip(30).copied().fold(0_f64, f64::max) * 1000.;
    cost.sort_by(f64::total_cmp);
    let summary = json!({"scope":"Actual installed BMW full native driving pipeline and exact original-world prop placement; host prop solver provisional; no original-executable comparison.","requested_sector":sector,"owner_sector":f.source.identity.disk_section,"scene":f.source.identity.scene_id,"instance":f.source.identity.placement_index,"id":id,"model":f.source.model_name,"collision_key":format!("{:08x}",f.source.collision_key),"mass":f.source.mass,"gravity_y":f.source.gravity_y,"original_position":f.source.original_pose.w_axis.to_array(),"initial_speed_kmh":kmh,"first_impact_tick":impact,"max_displacement":max_displacement,"drive_step_ms_median":cost[cost.len()/2],"drive_step_ms_p95":cost[cost.len()*95/100],"frames":frames.len(),"rendered":!args.iter().any(|a|a=="--telemetry-only")});
    fs::write(
        output.join("telemetry.json"),
        serde_json::to_vec_pretty(&trace)?,
    )?;
    fs::write(
        output.join("timing.json"),
        serde_json::to_vec_pretty(
            &json!({"simulation_duration_ms":simulation_duration_ms,"max_step_us_after_warmup":max_step_us_after_warmup,"warmup_ticks":30,"scope":"Full Drive::step wall time including existing vehicle/world; not isolated incremental prop cost"}),
        )?,
    )?;
    fs::write(
        output.join("summary.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;
    println!("{summary}");
    if impact.is_none() || max_displacement < 0.01 {
        return Err("original placement did not receive an impulse and move".into());
    }
    if !args.iter().any(|a| a == "--telemetry-only") {
        let capture_started = Instant::now();
        let hud = f.drive.hud_assets();
        nfsmw_render::capture_driving_frames(
            f.scene,
            Options {
                title: "M6.3 original-world prop impact".into(),
                width: 1280,
                height: 720,
                capture_dir: Some(output.clone()),
                ..Default::default()
            },
            frames,
            hud,
        )?;
        fs::write(
            output.join("capture-timing.json"),
            serde_json::to_vec_pretty(
                &json!({"capture_duration_ms":capture_started.elapsed().as_secs_f64()*1000.}),
            )?,
        )?;
    }
    Ok(())
}
