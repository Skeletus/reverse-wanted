//! Original storefront approach: no synthetic ground or collider subtraction.
use glam::Vec3;
use nfsmw_render::{
    Driver, DrivingFrame, DrivingInput, MeshTransform, Options, ParticleBatch,
    ParticleCaptureFrame, Scene, SceneUpdate,
};
use nfsmw_vehicle::{static_collision::Primitive, FIXED_DT};
use rockport_assets::sector::SectorLoader;
use rockport_runtime::drive;
use serde_json::json;
use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn particles(drive: &drive::Drive, frame: &DrivingFrame) -> Vec<ParticleBatch> {
    let forward = (Vec3::from(frame.camera_target) - Vec3::from(frame.camera_eye)).normalize();
    let right = forward.cross(Vec3::from(frame.camera_up)).normalize();
    let up = right.cross(forward).normalize();
    match drive.props.particle_render_updates(right, up) {
        SceneUpdate::Particles { batches } => batches,
        _ => unreachable!("particle frame contract"),
    }
}

fn snapshot(scene: &Scene, drive: &drive::Drive) -> (DrivingFrame, Vec<usize>) {
    let mut frame = drive.frame();
    let mut hidden = Vec::new();
    let matrices: BTreeMap<_, _> = drive
        .props
        .render_updates()
        .into_iter()
        .flat_map(|u| match u {
            SceneUpdate::InstanceTransforms { transforms, .. } => transforms
                .into_iter()
                .map(|t| ((t.scene, t.instance), (t.matrix, t.visible)))
                .collect::<Vec<_>>(),
            _ => vec![],
        })
        .collect();
    for (mesh_index, mesh) in scene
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
            if *visible {
                frame.mesh_transforms.push(MeshTransform {
                    mesh_index,
                    matrix: *matrix,
                });
            } else {
                hidden.push(mesh_index);
            }
        }
    }
    // Preserve the actual runtime chase camera, including its obstacle response.
    (frame, hidden)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let output = PathBuf::from(
        args.get(1)
            .ok_or("OUTPUT_NEW_DIR SECTOR SPEED_KMH OFFSET SIDE [--control] [--capture]")?,
    );
    let sector: u32 = args.get(2).ok_or("sector")?.parse()?;
    let kmh: f32 = args.get(3).ok_or("speed")?.parse()?;
    let offset: f32 = args.get(4).ok_or("offset")?.parse()?;
    let side: f32 = args.get(5).ok_or("side +/-1")?.parse()?;
    if ![757, 771].contains(&sector)
        || !kmh.is_finite()
        || !(0. ..=250.).contains(&kmh)
        || !offset.is_finite()
        || offset.abs() > 2.
        || side.abs() != 1.
    {
        return Err("invalid diagnostic parameters".into());
    }
    if output.exists()
        || output
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("fresh output directory required".into());
    }
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(std::path::Path::new("."));
    if fs::canonicalize(parent)?.starts_with(fs::canonicalize(&root)?) {
        return Err("original installation is read-only".into());
    }
    fs::create_dir(&output)?;
    let control = args.iter().any(|a| a == "--control");
    let capture = args.iter().any(|a| a == "--capture");
    let load_started = Instant::now();
    let mut loader = SectorLoader::new(&root)?;
    let source = loader
        .load_prop_registrations(sector)?
        .into_iter()
        .find(|p| p.destruction.is_some())
        .ok_or("original storefront absent")?;
    let origin = source.original_pose.transform_point3(Vec3::ZERO);
    let center = source
        .original_pose
        .transform_point3(source.placed_center());
    let mut toward = source.original_pose.transform_vector3(Vec3::Z) * side;
    toward.y = 0.;
    toward = toward.normalize();
    let yaw = (-toward.x).atan2(-toward.z);
    // Overlapping AABBs select757 at window771's exact position. Choose a
    // nearby original-ground spawn whose existing loader selects the true owner,
    // then reposition the diagnostic BMW at the exact source approach below.
    let inventory = loader.streaming_inventory()?;
    let mut loaded = None;
    let mut load_anchor = origin;
    for delta in [
        Vec3::ZERO,
        -Vec3::X * 10.,
        Vec3::X * 10.,
        -Vec3::Z * 10.,
        Vec3::Z * 10.,
        -Vec3::X * 25.,
        Vec3::X * 25.,
        -Vec3::Z * 25.,
        Vec3::Z * 25.,
    ] {
        let candidate = origin + delta;
        let nearest = inventory
            .iter()
            .min_by(|a, b| {
                let distance = |s: &rockport_assets::sector::SectorInfo| {
                    candidate
                        .distance_squared(candidate.clamp(s.bounds_min.into(), s.bounds_max.into()))
                };
                distance(a).total_cmp(&distance(b))
            })
            .map(|s| s.id);
        if nearest != Some(sector) {
            continue;
        }
        match drive::load_at(&root, Some((candidate, yaw))) {
            Ok(value) => {
                loaded = Some(value);
                load_anchor = candidate;
                break;
            }
            Err(error) => eprintln!("original owner{sector} spawn{candidate:?} rejected: {error}"),
        }
    }
    let mut full_stream_ground = false;
    if loaded.is_none() {
        // Sector placement ownership does not imply ownership of nearby road
        // ground. Use the existing full-world residency pipeline, without
        // advancing physics while the actual neighbor resources are loading.
        let seed = Vec3::new(780.4828, 207.5664, -3656.0872);
        let (mut scene, mut runtime, report) = drive::load_at(&root, Some((seed, yaw)))?;
        runtime.enable_rockport(&root, &mut scene)?;
        runtime.vehicle.diagnostic_place_native(origin, yaw)?;
        let mut resident = BTreeMap::new();
        let started = Instant::now();
        loop {
            let mut ready = Vec::new();
            for update in runtime.take_scene_updates() {
                match update {
                    SceneUpdate::Load { id, scene: world } => {
                        resident.insert(id, world);
                        ready.push(id);
                    }
                    SceneUpdate::PreparedLoad { id, .. } => {
                        resident.insert(id, loader.load(id)?.0);
                        ready.push(id);
                    }
                    SceneUpdate::Unload { id } => {
                        resident.remove(&id);
                    }
                    _ => {}
                }
            }
            runtime.sectors_ready(&ready);
            if runtime.streaming_ready() && runtime.sector_resident(sector) {
                break;
            }
            if started.elapsed() > Duration::from_secs(60) {
                return Err("original-world streaming did not become ready".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        for (_, world) in resident {
            scene.meshes.extend(world.meshes);
        }
        full_stream_ground = true;
        load_anchor = seed;
        loaded = Some((scene, runtime, report));
    }
    let (mut scene, mut drive, _) = loaded.ok_or("original-world admission failed")?;
    let load_ms = load_started.elapsed().as_secs_f64() * 1000.;
    let id = source.identity.registration_offset as u64;
    if !drive.props.originals.contains_key(&id) {
        return Err("requested original placement is not resident".into());
    }
    if control {
        let sources: Vec<_> = drive
            .props
            .originals
            .values()
            .filter(|p| p.destruction.is_none())
            .cloned()
            .collect();
        drive.props.sync(sources, 0.);
    }
    let triangles = drive.world.triangle_count();
    let mut position = center - toward * 3. + Vec3::Y.cross(toward) * offset;
    position.y = drive
        .world
        .ground_height(position + Vec3::Y * 3., 0.5, 8.)
        .ok_or("no original ground at approach")?;
    drive.vehicle.diagnostic_place_native(position, yaw)?;
    let front = drive
        .vehicle
        .static_collision_primitives_world()
        .into_iter()
        .map(|p| match p {
            Primitive::Box {
                center,
                rotation,
                half,
            } => center.dot(toward) + (rotation.conjugate() * toward).abs().dot(half),
            Primitive::Sphere { center, radius } => center.dot(toward) + radius,
        })
        .fold(f32::NEG_INFINITY, f32::max);
    let (_, rotation, _) = source.original_pose.to_scale_rotation_translation();
    let back = center.dot(toward)
        - (rotation.conjugate() * toward)
            .abs()
            .dot(source.half_extents);
    position += toward * (back - front - 0.002);
    position.y = drive
        .world
        .ground_height(position + Vec3::Y * 3., 0.5, 8.)
        .ok_or("no ground after contact alignment")?;
    drive.vehicle.diagnostic_place_native(position, yaw)?;
    // Keep actual settled chassis pose; do not erase static responses.
    for _ in 0..120 {
        drive.step(DrivingInput::default(), FIXED_DT);
    }
    drive.props.reset();
    let _ = drive.props.take_render_updates();
    let settled = drive.vehicle.state.position;
    // Neutral braking stops a0.1m/s car before a2mmgap. This labeled low-speed
    // fixture starts the actual chassis0.5mm into the pane after road settling.
    // It still uses the original collision primitives and actual Drive contact.
    let low_contact_at_start = kmh <= 0.36;
    if low_contact_at_start {
        let front = drive
            .vehicle
            .static_collision_primitives_world()
            .into_iter()
            .map(|p| match p {
                Primitive::Box {
                    center,
                    rotation,
                    half,
                } => center.dot(toward) + (rotation.conjugate() * toward).abs().dot(half),
                Primitive::Sphere { center, radius } => center.dot(toward) + radius,
            })
            .fold(f32::NEG_INFINITY, f32::max);
        drive
            .vehicle
            .diagnostic_place_native(settled + toward * (back - front + 0.0005), yaw)?;
    }
    drive
        .vehicle
        .diagnostic_initial_motion(toward * (kmh / 3.6), Vec3::ZERO)?;
    let initial_yaw = drive.vehicle.state.yaw;
    let initial_body = drive
        .vehicle
        .diagnostic_native_body()
        .ok_or("native body absent")?;
    let (before, hidden_meshes) = snapshot(&scene, &drive);
    let before_particles = particles(&drive, &before);
    let mut frames = vec![ParticleCaptureFrame {
        label: "before".to_owned(),
        frame: before,
        hud: drive.hud_frame(),
        particles: before_particles,
        hidden_meshes,
    }];
    let mut trace = Vec::new();
    let mut first_release = None;
    let mut contacts = 0;
    let mut fragment_loads = 0;
    let mut peak_yaw = 0_f32;
    let mut peak_heading = 0_f32;
    let mut step_us = Vec::new();
    for tick in 0..360 {
        let step_started = Instant::now();
        drive.step(DrivingInput::default(), FIXED_DT);
        step_us.push(step_started.elapsed().as_secs_f64() * 1_000_000.);
        for update in drive.props.take_render_updates() {
            if let SceneUpdate::Load { scene: loaded, .. } = update {
                fragment_loads += 1;
                let start = scene.meshes.len();
                scene.meshes.extend(loaded.meshes);
                // These meshes did not exist in earlier frames.
                for frame in &mut frames {
                    frame.hidden_meshes.extend(start..scene.meshes.len());
                }
            }
        }
        let hits:Vec<_>=drive.props.last_report.impacts.iter().map(|h|json!({"id":h.id,"released":h.released,"point":h.point.to_array(),"normal":h.normal.to_array(),"relative_velocity":h.relative_velocity.to_array(),"normal_impulse":h.impulse,"vehicle_impulse":h.vehicle_linear_impulse.to_array(),"prop_impulse":h.prop_linear_impulse.to_array(),"solver_iterations":h.solver_iterations,"vehicle_delta_angular_velocity":h.vehicle_delta_angular_velocity.to_array(),"prop_delta_angular_velocity":h.prop_delta_angular_velocity.to_array()})).collect();
        for h in &drive.props.last_report.impacts {
            if h.id == id {
                contacts += 1;
                if h.released && first_release.is_none() {
                    first_release = Some(tick);
                }
            }
        }
        let static_contacts:Vec<_>=drive.vehicle.static_contacts().iter().map(|c|json!({"sector":c.sector,"resource":c.resource,"triangle":c.triangle_id,"material":c.material,"owner":c.owner,"point":c.point.to_array(),"normal":c.normal.to_array(),"normal_impulse":c.normal_impulse})).collect();
        let bodies:Vec<_>=drive.props.bodies.iter().filter(|p|p.id&(1u64<<62)!=0).map(|p|json!({"id":p.id,"position":p.body.position,"velocity":p.body.velocity,"angular_velocity":p.body.angular_velocity,"mass":1./p.body.inverse_mass,"inertia":p.body.local_inertia})).collect();
        let state = &drive.vehicle.state;
        if !state.position.is_finite() || !state.velocity.is_finite() {
            return Err("nonfinite vehicle state".into());
        }
        peak_yaw = peak_yaw.max(state.angular_velocity.y.abs());
        peak_heading = peak_heading.max((state.yaw - initial_yaw).abs());
        trace.push(json!({"tick":tick,"position":state.position.to_array(),"velocity":state.velocity.to_array(),"yaw":state.yaw,"angular_velocity":state.angular_velocity.to_array(),"impacts":hits,"static_contacts":static_contacts,"fragments":bodies,"boundary_blocked":drive.vehicle.telemetry.boundary_blocked}));
        if first_release.is_some_and(|first| [0, 1, 12, 60, 180].contains(&(tick - first))) {
            let (frame, hidden_meshes) = snapshot(&scene, &drive);
            let batches = particles(&drive, &frame);
            frames.push(ParticleCaptureFrame {
                label: format!("tick-{tick:03}"),
                frame,
                hud: drive.hud_frame(),
                particles: batches,
                hidden_meshes,
            });
        }
    }
    let hidden=drive.props.render_updates().iter().any(|u|matches!(u,SceneUpdate::InstanceTransforms{transforms,..} if transforms.iter().any(|t|t.scene==source.identity.scene_id && t.instance==source.identity.placement_index && !t.visible)));
    let summary = json!({"scope":"Original installed placement and full Drive step. No original-game parity; retained CARP may obstruct approach. Headless visibility feedback absent, so native invisible cleanup is not evaluated here.","sector":sector,"registration":id,"vehicle_mass":1./initial_body.inverse_mass,"vehicle_inertia":initial_body.local_inertia,"source_mass":source.mass,"source_inertia":source.local_inertia.to_array(),"full_stream_ground":full_stream_ground,"load_anchor":load_anchor.to_array(),"load_preload_ms":load_ms,"drive_step_mean_us":step_us.iter().sum::<f64>()/step_us.len() as f64,"drive_step_max_us":step_us.iter().copied().fold(0.,f64::max),"original_position":origin.to_array(),"speed_kmh":kmh,"offset":offset,"side":side,"control_windows_filtered":control,"initial_aligned_position":position.to_array(),"settled_position":settled.to_array(),"settling_drift":settled.distance(position),"low_contact_at_start":low_contact_at_start,"source_contacts":contacts,"first_release_tick":first_release,"fragment_loads":fragment_loads,"source_hidden":hidden,"peak_yaw_rate":peak_yaw,"peak_heading_change":peak_heading,"static_triangle_count_before":triangles,"static_triangle_count_after":drive.world.triangle_count(),"inspection":drive.props.inspection(),"capture_requested":capture,"capture_particle_frames":frames.iter().map(|f|json!({"label":f.label,"batches":f.particles.len(),"quads":f.particles.iter().map(|b|b.mesh.vertices.len()/4).sum::<usize>()})).collect::<Vec<_>>()});
    fs::write(
        output.join("summary.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;
    fs::write(
        output.join("telemetry.json"),
        serde_json::to_vec_pretty(&trace)?,
    )?;
    println!("{summary}");
    if capture {
        if first_release.is_none() {
            return Err("no actual release: refusing to label frames destruction captures".into());
        }
        nfsmw_render::capture_driving_frames_with_particles(
            scene,
            Options {
                capture_dir: Some(output),
                width: 1280,
                height: 720,
                // A flattened world plus car-local vertices spans kilometres;
                // bounds-scaled defaults would clip this close inspection view.
                camera_limits: Some(nfsmw_render::CameraLimits {
                    near: 0.05,
                    far: 10000.,
                    min_distance: 0.1,
                    max_distance: 20000.,
                }),
                ..Default::default()
            },
            frames,
            drive.hud_assets(),
        )?;
    }
    Ok(())
}
