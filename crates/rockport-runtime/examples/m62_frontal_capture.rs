//! Actual simulated BMW impact frames on an explicitly synthetic flat road/wall.
//! No post-impact pose is injected: captures retain the exact state of Drive::step.
use glam::Vec3;
use nfsmw_render::{Driver, DrivingFrame, DrivingInput, Mesh, Options, Texture, Vertex};
use nfsmw_vehicle::{static_collision::CollisionTriangle, Triangle, FIXED_DT};
use rockport_runtime::{collision_inspection::CollisionInspection, drive};
use serde_json::json;
use std::{fs, path::PathBuf};

fn fixed_camera(mut frame: DrivingFrame, origin: Vec3) -> DrivingFrame {
    // Identical observer for before/after; this frame-only override cannot feed
    // back into the native vehicle, contact solver, or suspension.
    frame.camera_eye = (origin + Vec3::new(7., 6., 6.)).to_array();
    frame.camera_target = (origin + Vec3::new(0., 0.8, -1.)).to_array();
    frame.camera_up = Vec3::Y.to_array();
    frame.camera_vertical_fov_degrees = 52.;
    frame.camera_native_fov_turns = None;
    frame.camera_recording_fov = false;
    frame
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("new output directory required")?,
    );
    if output.exists() {
        return Err("capture output must be new".into());
    }
    if output
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("parent components are not allowed".into());
    }
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(std::path::Path::new("."));
    if fs::canonicalize(parent)?.starts_with(fs::canonicalize(&root)?) {
        return Err("output must be outside original installation".into());
    }
    fs::create_dir(&output)?;
    let (mut scene, mut drive, _) = drive::load(&root)?;
    drive.diagnostic_flat_scene(&mut scene)?;
    let initial = drive.vehicle.state.position;
    drive.vehicle.diagnostic_place_native(initial, 0.)?;
    for _ in 0..240 {
        drive.step(DrivingInput::default(), FIXED_DT);
    }
    let origin = drive.vehicle.state.position;
    let front_z = drive
        .vehicle
        .static_collision_primitives_world()
        .iter()
        .map(|primitive| match primitive {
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
    let wall = Vec3::new(origin.x, origin.y, front_z - 0.05);
    let p = [
        wall + Vec3::new(-12., 0., 0.),
        wall + Vec3::new(12., 0., 0.),
        wall + Vec3::new(12., 3., 0.),
        wall + Vec3::new(-12., 3., 0.),
    ];
    let faces = [[0, 1, 2], [0, 2, 3]];
    drive.world.set_static_geometry(
        faces
            .iter()
            .enumerate()
            .map(|(i, ids)| CollisionTriangle {
                owner: None,
                triangle: Triangle::new(p[ids[0]], p[ids[1]], p[ids[2]]),
                sector: u32::MAX,
                resource: u32::MAX,
                triangle_id: 0x8000_0000 | i as u32,
                material: 0,
            })
            .collect(),
    )?;
    scene.meshes.push(Mesh {
        environment: None,
        name: "SYNTHETIC frontal impact wall; not original Rockport".into(),
        vertices: p
            .iter()
            .enumerate()
            .map(|(i, p)| Vertex {
                position: p.to_array(),
                normal: Vec3::Z.to_array(),
                uv: [[0., 0.], [12., 0.], [12., 1.5], [0., 1.5]][i],
                color: [1.; 4],
            })
            .collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: Texture {
            width: 2,
            height: 2,
            rgba: vec![
                220, 180, 25, 255, 45, 45, 45, 255, 45, 45, 45, 255, 220, 180, 25, 255,
            ]
            .into(),
        },
        tint: [1.; 4],
        transparent: false,
    });
    drive
        .vehicle
        .diagnostic_initial_motion(Vec3::new(0., 0., -50.), Vec3::ZERO)?;
    let mut frames = vec![(
        "approach-180kmh".to_owned(),
        fixed_camera(drive.frame(), origin),
        drive.hud_frame(),
    )];
    let mut previous = (fixed_camera(drive.frame(), origin), drive.hud_frame());
    let mut trace = Vec::new();
    let mut impact_tick = None;
    for tick in 0..240usize {
        let velocity_before_tick = drive.vehicle.state.velocity;
        let yaw_before_tick = drive.vehicle.state.yaw;
        drive.step(DrivingInput::default(), FIXED_DT);
        let mut snapshot = CollisionInspection::default();
        snapshot.capture_vehicle(&drive.vehicle);
        let state = drive.vehicle.state;
        let impulse = snapshot.net_impulse;
        let angular_impulse = snapshot.net_angular_impulse;
        let integrated_velocity_before_collision = drive
            .vehicle
            .native_body_diagnostics()
            .map(|d| d.integrated_velocity);
        trace.push(json!({"tick":tick,"seconds":(tick+1) as f32*FIXED_DT,"position":state.position.to_array(),"velocity_before_tick":velocity_before_tick.to_array(),"yaw_before_tick":yaw_before_tick,"integrated_velocity_before_collision":integrated_velocity_before_collision,"yaw":state.yaw,"velocity":state.velocity.to_array(),"angular_velocity":state.angular_velocity.to_array(),"com":snapshot.world_com.map(|v|v.to_array()),"net_impulse":impulse.to_array(),"net_angular_impulse":angular_impulse.to_array(),"contacts":snapshot.contacts.iter().map(|c|json!({"point":c.point.to_array(),"first_solve_com":c.center_of_mass.to_array(),"position_correction":c.position_correction.to_array(),"solver_iterations":c.solver_iterations,"normal":c.normal.to_array(),"penetration":c.penetration,"relative_velocity":c.relative_velocity.to_array(),"normal_impulse":c.normal_impulse,"linear_impulse":c.linear_impulse.to_array(),"separation":c.separation,"normal_velocity_target":c.normal_velocity_target,"tangent_impulse":c.tangent_impulse.to_array(),"angular_impulse":c.angular_impulse.to_array(),"triangle":c.triangle_id})).collect::<Vec<_>>(),"wheels":snapshot.wheels.map(|w|w.map(|w|json!({"grounded":w.grounded,"compression":w.compression_m,"load":w.normal_load_n}))),"boundary":drive.vehicle.telemetry.boundary_blocked}));
        if impact_tick.is_none() && snapshot.contacts.iter().any(|c| c.normal_impulse > 0.) {
            impact_tick = Some(tick);
            frames.push((
                if tick == 0 {
                    "preimpact-initial-condition".into()
                } else {
                    format!("preimpact-tick-{}", tick - 1)
                },
                previous.0.clone(),
                previous.1,
            ));
            frames.push((
                format!("impact-tick-{tick}"),
                fixed_camera(drive.frame(), origin),
                drive.hud_frame(),
            ));
        }
        if let Some(first) = impact_tick {
            let since = tick - first;
            if [1, 4, 12, 60, 120].contains(&since) {
                frames.push((
                    format!("after-{since:03}-ticks"),
                    fixed_camera(drive.frame(), origin),
                    drive.hud_frame(),
                ));
            }
        }
        previous = (fixed_camera(drive.frame(), origin), drive.hud_frame());
        if !state.position.is_finite()
            || !state.velocity.is_finite()
            || !state.angular_velocity.is_finite()
        {
            return Err("nonfinite impact state".into());
        }
    }
    fs::write(
        output.join("telemetry.json"),
        serde_json::to_vec_pretty(&trace)?,
    )?;
    fs::write(output.join("SCOPE.txt"),format!("Actual installed BMW native Drive::step and full suspension/drivetrain on SYNTHETIC flat support and symmetric finite wall. Settled240ticks, then one declared initialvelocity50m/s(180kmh) and zero angularvelocity, yaw0. No pose resets after initial motion; every image is retained actual simulation frame. First impulse tick={impact_tick:?}. Fixed observer camera only. Initial world position {origin:?}; wall {wall:?}, initial forward primitive clearance 0.05m so impact occurs before drivetrain deceleration. Source labels u32MAX are synthetic. No original-world geometry or original-executable parity claim.\n"))?;
    if impact_tick.is_none() {
        return Err("no impulse-bearing collision in fixture".into());
    }
    let options = Options {
        title: "M6.2 actual frontal impact — synthetic wall".into(),
        width: 1280,
        height: 720,
        capture_dir: Some(output),
        ..Default::default()
    };
    nfsmw_render::capture_driving_frames(scene, options, frames, drive.hud_assets())
}
