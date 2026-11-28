//! Repeated installed-asset impacts through Drive and the editor session lifecycle.
#[path = "support/m63_fixture.rs"]
mod fixture;
use glam::{Mat4, Vec3};
use nfsmw_render::{Driver, DrivingInput, SceneUpdate};
use nfsmw_vehicle::FIXED_DT;
use rockport_assets::catalog::Catalog;
use rockport_runtime::{drive::Drive, project, session::RuntimeSession, testing_grounds};
use serde_json::json;
use std::{
    collections::BTreeSet,
    fs,
    io::Write,
    path::Path,
    time::{Duration, Instant},
};

fn check(drive: &Drive) -> fixture::Result<()> {
    let mut ids = BTreeSet::new();
    for prop in &drive.props.bodies {
        if !ids.insert(prop.id)
            || !prop
                .body
                .position
                .iter()
                .chain(&prop.body.velocity)
                .chain(&prop.body.angular_velocity)
                .chain(&prop.body.quaternion)
                .all(|v| v.is_finite())
        {
            return Err(format!("duplicate or invalid dynamic body {}", prop.id).into());
        }
    }
    if !drive.vehicle.state.position.is_finite() || !drive.vehicle.state.velocity.is_finite() {
        return Err("nonfinite BMW state".into());
    }
    for update in drive.props.render_updates() {
        if let SceneUpdate::InstanceTransforms { id, transforms } = update {
            let mut instances = BTreeSet::new();
            for t in transforms {
                let m = Mat4::from_cols_array_2d(&t.matrix);
                if !instances.insert((t.scene, t.instance))
                    || !m.is_finite()
                    || m.determinant().abs() < 1e-8
                    || !m.inverse().is_finite()
                    || m.x_axis.w != 0.
                    || m.y_axis.w != 0.
                    || m.z_axis.w != 0.
                    || m.w_axis.w != 1.
                {
                    return Err(format!(
                        "invalid rendered prop {id}/{}: {:?}",
                        t.instance, t.matrix
                    )
                    .into());
                }
            }
        }
    }
    Ok(())
}

fn run_ticks(
    drive: &mut Drive,
    ticks: usize,
    name: &str,
    out: &mut fs::File,
) -> fixture::Result<BTreeSet<u64>> {
    let mut contacted = BTreeSet::new();
    for tick in 0..ticks {
        let approach_speed_kmh = drive.vehicle.state.velocity.length() * 3.6;
        let start = Instant::now();
        drive.step(DrivingInput::default(), FIXED_DT);
        let tick_us = start.elapsed().as_secs_f64() * 1e6;
        check(drive)?;
        let report = &drive.props.last_report;
        let contact_archetypes = report
            .impacts
            .iter()
            .filter_map(|hit| drive.props.originals.get(&hit.id))
            .map(|source| source.model_name.as_str())
            .collect::<BTreeSet<_>>()
            .len();
        contacted.extend(report.impacts.iter().map(|hit| hit.id));
        if report.impacts.iter().any(|hit| !hit.impulse.is_finite()) {
            return Err(format!("invalid impulse in {name} at tick {tick}").into());
        }
        writeln!(
            out,
            "{}",
            json!({"case":name,"tick":tick,"tick_us":tick_us,
            "bodies":drive.props.bodies.len(),"awake":drive.props.bodies.iter().filter(|p|p.body.awake).count(),
            "candidates":report.broadphase_candidates,"hits":report.narrowphase_hits,
            "contacts":report.impacts.len(),"contact_archetypes":contact_archetypes,"world_contacts":report.world_contacts.len(),
            "rejected":report.rejected_ids,"blocked":report.residency_blocked_ids,
            "vehicle_position":drive.vehicle.state.position.to_array(),
            "vehicle_approach_kmh":approach_speed_kmh,
            "vehicle_speed_kmh":drive.vehicle.state.velocity.length() * 3.6,
            "vehicle_prop_delta_omega":report.impacts.iter().map(|hit|hit.vehicle_delta_angular_velocity.y.abs()).sum::<f32>(),
            "vehicle_prop_impulse":report.impacts.iter().map(|hit|hit.vehicle_linear_impulse.length()).sum::<f32>(),
            "contacted":contacted.len()})
        )?;
        if tick % 120 == 0 {
            out.flush()?;
        }
    }
    out.flush()?;
    Ok(contacted)
}

fn original(root: &Path, out: &mut fs::File) -> fixture::Result<()> {
    for (sector, registration) in [
        (171, None),
        (744, None),
        (474, Some(212886320)),
        (841, Some(275751744)),
    ] {
        let mut f = if let Some(registration) = registration {
            fixture::load_registration(root, sector, registration)?
        } else {
            fixture::load(root, sector)?
        };
        let position = f.drive.vehicle.state.position;
        let yaw = f.drive.vehicle.state.yaw;
        f.drive.enable_audio(root)?;
        for cycle in 0..30 {
            f.drive.props.reset();
            f.drive.vehicle.diagnostic_place_native(position, yaw)?;
            f.drive
                .vehicle
                .diagnostic_initial_motion(f.toward * (250. / 3.6), Vec3::ZERO)?;
            let name = format!("original-{sector}-{cycle}");
            if !run_ticks(&mut f.drive, 360, &name, out)?
                .contains(&(f.source.identity.registration_offset as u64))
            {
                return Err(format!("{name} missed the selected original prop").into());
            }
        }
    }
    Ok(())
}

fn grounds(root: &Path, output: &Path, out: &mut fs::File, roadside: bool) -> fixture::Result<()> {
    let mut catalog = Catalog::load(root)?;
    let cone = "XO_TrafficConeA_1b_00";
    let pylon = "XO_RWPilonA_1b_00";
    let water = "XO_WaterBarrelA_1b_00";
    let crash = "XO_CrashBarrelA_1b_00";
    let chevron = "XS_ChevrCnrA_1_00";
    let drum = "XO_BarrelRedW_1b_WH_00";
    // Decode each fixture resource once. CatalogEntry already supports decoded
    // previews; project preparation still uses the same IDs and mesh bytes.
    // This keeps repeated whole-sector preview IO out of dense tick timings.
    let fixture_names: &[_] = if roadside {
        &[chevron, drum]
    } else {
        &[cone, pylon, water, crash]
    };
    for &name in fixture_names {
        let index = catalog
            .entries
            .iter()
            .position(|entry| entry.catalog_visible() && entry.name == name)
            .ok_or_else(|| format!("installed catalog lacks {name}"))?;
        let meshes = catalog.entries[index].load_meshes()?;
        catalog.entries[index].meshes = meshes;
    }
    let cases = [
        (cone, 1),
        (cone, 10),
        (cone, 25),
        (cone, 50),
        (cone, 100),
        (pylon, 1),
        (pylon, 10),
        (pylon, 25),
        (pylon, 50),
        (pylon, 100),
        ("mixed", 25),
        ("simultaneous", 4),
        (water, 1),
        (crash, 1),
    ];
    let roadside_cases = [(chevron, 1), (drum, 1), (chevron, 25), (drum, 50)];
    let cases: &[_] = if roadside { &roadside_cases } else { &cases };
    for &(name, count) in cases {
        let mut doc = testing_grounds::document(&catalog);
        let lane = doc.project.layers[0].id;
        doc.project.layers.retain(|layer| layer.id == lane);
        doc.layers.retain(|id, _| *id == lane);
        for index in 0..count {
            let selected = if name == "mixed" || name == "simultaneous" {
                [cone, pylon, water, crash][index % 4]
            } else {
                name
            };
            let entry = catalog
                .entries
                .iter()
                .find(|entry| entry.catalog_visible() && entry.name == selected)
                .ok_or_else(|| format!("installed catalog lacks {selected}"))?;
            let (x, z) = if name == "simultaneous" {
                ((index as f32 - 1.5) * 0.4, 640.)
            } else {
                (0., 640. - index as f32 * 4.)
            };
            let mut entity = testing_grounds::asset_entity(entry, format!("stress-{index}"), x, z);
            entity.id = uuid::Uuid::from_u128(0x1000 + index as u128);
            doc.editable_layer(lane)?.entities.push(entity);
        }
        if name == "mixed" {
            rockport_document::storage::Store::save_as(&output.join("testing-scene"), root, &doc)?;
        }
        if name == "simultaneous" {
            rockport_document::storage::Store::save_as(
                &output.join("simultaneous-scene"),
                root,
                &doc,
            )?;
        }
        let mut prepared = project::prepare(root, &doc, &catalog)?;
        if prepared.blocked() || prepared.requires_acceptance() {
            return Err("blocked stress scene".into());
        }
        let mut visuals = project::LayerVisuals::default();
        let (updates, errors) =
            visuals.update(&doc, &catalog, testing_grounds::SPAWN_POSITION, true, 0);
        if !errors.is_empty() {
            return Err(format!("visual errors: {errors:?}").into());
        }
        // Explicit headless acknowledgement, distinct from GPU validation.
        let ids: Vec<_> = updates
            .iter()
            .filter_map(|update| match update {
                SceneUpdate::Load { id, .. } | SceneUpdate::PreparedLoad { id, .. } => Some(*id),
                _ => None,
            })
            .collect();
        prepared.driver.sectors_ready(&ids);
        if name == "mixed" || name == water || name == crash {
            prepared.driver.enable_audio(root)?;
        }
        for _ in 0..180 {
            prepared.driver.step(DrivingInput::default(), FIXED_DT);
        }
        let yaw = prepared.driver.vehicle.state.yaw;
        let mut position = prepared.driver.vehicle.state.position;
        if roadside && count == 1 {
            // Begin isolated approaches close enough to measure the selected
            // speed at contact before the unpowered BMW has time to coast down.
            position += nfsmw_vehicle::forward(yaw) * 7.;
        }
        let speeds: &[_] = if roadside && count == 1 {
            &[60., 120., 180., 250., 60., 120., 180., 250.]
        } else {
            &[250.; 3]
        };
        for (cycle, &speed) in speeds.iter().enumerate() {
            prepared.driver.reset();
            prepared
                .driver
                .vehicle
                .diagnostic_place_native(position, yaw)?;
            prepared.driver.vehicle.diagnostic_initial_motion(
                nfsmw_vehicle::forward(yaw) * (speed / 3.6),
                Vec3::ZERO,
            )?;
            let label = format!("grounds-{name}-{count}-{speed}-{cycle}");
            let contacted = run_ticks(&mut prepared.driver, 960, &label, out)?;
            if contacted.is_empty() {
                return Err(format!("{label} made no prop contact").into());
            }
            if roadside && count == 1 {
                let props = &prepared.driver.props;
                let (&id, source) = props.originals.first_key_value().ok_or("missing target")?;
                if !contacted.contains(&id) {
                    return Err(format!("{label} missed its original target").into());
                }
                let body = props.bodies.iter().find(|body| body.id == id);
                if name == chevron && body.is_some() {
                    return Err(format!("{label} left the original sign body intact").into());
                }
                if name == drum {
                    let body = body.ok_or("striped drum disappeared after contact")?;
                    let start = source
                        .original_pose
                        .transform_point3(source.placed_center());
                    if Vec3::from(body.body.position).distance(start) <= 0.1 {
                        return Err(format!("{label} did not displace the drum").into());
                    }
                }
            }
            if (name == cone || name == pylon)
                && prepared
                    .driver
                    .props
                    .bodies
                    .iter()
                    .any(|body| body.body.position[1] < -1.)
            {
                return Err(
                    format!("{label}: movable prop fell through the authored floor").into(),
                );
            }
            writeln!(
                out,
                "{}",
                json!({"case":label,"inspection":prepared.driver.props.inspection()})
            )?;
        }
        // Use the same ECS session owner as Play/Stop in the editor.
        let mut session = RuntimeSession::new(prepared.driver, &doc)?;
        let entities = session.inspect().entities;
        session.pause();
        assert_eq!(session.advance(1., DrivingInput::default()), 0);
        session.step_once()?;
        session.resume();
        session.advance(FIXED_DT as f64, DrivingInput::default());
        assert_eq!(session.inspect().entities, entities);
        session.stop();
        assert_eq!(session.inspect().entities, 0);
        assert!(session.frame().is_none());
        writeln!(
            out,
            "{}",
            json!({"case":format!("session-{name}-{count}"),"entities_before":entities,"entities_after_stop":session.inspect().entities})
        )?;
        out.flush()?;
    }
    Ok(())
}

fn streaming(root: &Path, out: &mut fs::File) -> fixture::Result<()> {
    let mut loader = rockport_assets::sector::SectorLoader::new(root)?;
    let mut anchors = Vec::new();
    for sector in [171, 744, 757, 771] {
        let source = loader
            .load_prop_registrations(sector)?
            .into_iter()
            .next()
            .ok_or("streaming sector lacks registered props")?;
        anchors.push((sector, source.original_pose.w_axis.truncate()));
    }
    let mut f = fixture::load(root, 171)?;
    f.drive.enable_rockport(root, &mut f.scene)?;
    for cycle in 0..5 {
        for &(sector, anchor) in &anchors {
            f.drive.vehicle.diagnostic_place_native(anchor, 0.)?;
            let start = Instant::now();
            loop {
                f.drive.headless_stream_poll();
                if f.drive.streaming_ready() && f.drive.sector_resident(sector) {
                    break;
                }
                if start.elapsed() > Duration::from_secs(90) {
                    return Err(format!("streaming timeout at {sector}").into());
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            if let Some(height) = f.drive.world.ground_height(anchor + Vec3::Y * 5., 0.5, 20.) {
                f.drive
                    .vehicle
                    .diagnostic_place_native(Vec3::new(anchor.x, height, anchor.z), 0.)?;
            }
            f.drive
                .vehicle
                .diagnostic_initial_motion(nfsmw_vehicle::forward(0.) * (250. / 3.6), Vec3::ZERO)?;
            let label = format!("stream-{cycle}-{sector}");
            for frame in 0..60 {
                f.drive.headless_stream_poll();
                run_ticks(&mut f.drive, 4, &format!("{label}-{frame}"), out)?;
            }
            writeln!(
                out,
                "{}",
                json!({"case":label,"admission_ms":start.elapsed().as_secs_f64()*1000.,
                "originals":f.drive.props.originals.len(),"bodies":f.drive.props.bodies.len(),
                "status":f.drive.status(),"scope":"headless original sector admission then two seconds of actual high speed simulation; diagnostic reposition between anchors"})
            )?;
            out.flush()?;
        }
    }
    Ok(())
}

fn main() -> fixture::Result<()> {
    let root =
        std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?);
    let output = std::path::PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("new output directory required")?,
    );
    if output.exists()
        || output
            .parent()
            .ok_or("parent")?
            .canonicalize()?
            .starts_with(root.canonicalize()?)
    {
        return Err("output must be new and outside installation".into());
    }
    fs::create_dir(&output)?;
    let mut out = fs::File::create(output.join("ticks.jsonl"))?;
    let mode = std::env::args()
        .nth(2)
        .ok_or("original, grounds, roadside, streaming or tunnel required")?;
    match mode.as_str() {
        "original" => original(&root, &mut out)?,
        "grounds" => grounds(&root, &output, &mut out, false)?,
        "roadside" => grounds(&root, &output, &mut out, true)?,
        "streaming" => streaming(&root, &mut out)?,
        "tunnel" => {
            let (_, mut drive, _) = rockport_runtime::drive::load_at(
                &root,
                Some((Vec3::new(1713.98, 229.13, -4314.65), -1.15)),
            )?;
            let start = drive.vehicle.state.position;
            let triangles = drive.world.triangle_count();
            drive.vehicle.diagnostic_initial_motion(
                nfsmw_vehicle::forward(-1.15) * (30. / 3.6),
                Vec3::ZERO,
            )?;
            run_ticks(&mut drive, 240, "original-tunnel-749", &mut out)?;
            let end = drive.vehicle.state.position;
            if end.distance(start) < 1. || end.y < start.y - 10. || drive.boundary_steps != 0 {
                return Err(
                    "tunnel traversal did not retain moving, resident ground contact".into(),
                );
            }
            writeln!(
                out,
                "{}",
                json!({"case":"original-tunnel-749", "start":start.to_array(),
                "end":end.to_array(),"distance":end.distance(start),"boundary_steps":drive.boundary_steps,
                "triangles_before":triangles,"triangles_after":drive.world.triangle_count(),"telemetry":drive.telemetry()})
            )?;
        }
        _ => return Err("unknown stress mode".into()),
    }
    fs::write(
        output.join("completed.json"),
        serde_json::to_vec_pretty(
            &json!({"mode":mode,"completed":true,"seed":"deterministic fixed poses and diagnostic initial speeds","gpu":"headless"}),
        )?,
    )?;
    nfsmw_render::profile::flush();
    Ok(())
}
