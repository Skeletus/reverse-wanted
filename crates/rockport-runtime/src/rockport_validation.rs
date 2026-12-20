//! Installed-world diagnostics. Teleport residency sweeps are explicitly not driving routes.
use glam::Vec3;
use nfsmw_render::{Driver, DrivingInput, Options, SceneUpdate};
use rockport_assets::sector::{SectorInfo, SectorLoader};
use std::{
    error::Error,
    io::Write,
    path::Path,
    time::{Duration, Instant},
};

fn center(s: &SectorInfo) -> Vec3 {
    (Vec3::from_array(s.bounds_min) + Vec3::from_array(s.bounds_max)) * 0.5
}

/// Deterministic farthest-point sampling in original scenery bounds, not invented districts.
fn representatives(inventory: &[SectorInfo], count: usize) -> Vec<u32> {
    let mut chosen = vec![141];
    while chosen.len() < count.min(inventory.len()) {
        let next = inventory
            .iter()
            .filter(|s| !chosen.contains(&s.id))
            .max_by(|a, b| {
                let score = |s: &SectorInfo| {
                    chosen
                        .iter()
                        .filter_map(|id| inventory.iter().find(|v| v.id == *id))
                        .map(|v| {
                            let d = center(s) - center(v);
                            d.x * d.x + d.z * d.z
                        })
                        .fold(f32::INFINITY, f32::min)
                };
                score(a).total_cmp(&score(b)).then(b.id.cmp(&a.id))
            });
        let Some(next) = next else {
            break;
        };
        chosen.push(next.id);
    }
    chosen
}

fn publish_headless(stream: &mut crate::streaming::Streaming) {
    let ids: Vec<_> = stream
        .take_updates()
        .iter()
        .filter_map(|u| match u {
            SceneUpdate::Load { id, .. } | SceneUpdate::PreparedLoad { id, .. } => Some(*id),
            SceneUpdate::Unload { .. }
            | SceneUpdate::LookAhead { .. }
            | SceneUpdate::Visibility { .. }
            | SceneUpdate::InstanceTransforms { .. }
            | SceneUpdate::Particles { .. } => None,
        })
        .collect();
    stream.mark_visual_ready(&ids);
}

pub(crate) fn run(root: &Path, destination: &Path, options: Options) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(destination)?;
    let mut loader = SectorLoader::new(root)?;
    let raw_inventory_count = loader.inventory()?.len();
    let inventory = loader.streaming_inventory()?;
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let mut ground_audit = std::io::BufWriter::new(std::fs::File::create(
        destination.join("ground-build-all-sectors.csv"),
    )?);
    writeln!(ground_audit,"sector,status,build_ms,original_triangles,convex_records,material_keys,probes,missing_contacts,height_mismatches,material_overlap_mismatches,nonfinite_normals,error")?;
    let mut ground_failures = 0;
    let mut audit = std::io::BufWriter::new(std::fs::File::create(
        destination.join("visual-decode-all-sectors.csv"),
    )?);
    writeln!(
        audit,
        "sector,status,decode_ms,meshes,vertices,indices,source_payload_bytes,error"
    )?;
    let mut decode_failures = 0;
    let mut limitations = std::io::BufWriter::new(std::fs::File::create(
        destination.join("instance-exclusions-and-material-limitations.tsv"),
    )?);
    writeln!(limitations, "disk_sector\tdiagnostic")?;
    for sector in &inventory {
        let start = Instant::now();
        match loader.load(sector.id) {
            Ok((scene, report, _)) => {
                for line in report.lines().filter(|l| {
                    l.contains("omitted")
                        || l.contains("not submitted")
                        || l.contains("unresolved primary")
                        || l.contains("lower-detail fallback")
                }) {
                    writeln!(limitations, "{}\t{}", sector.id, line.replace('\t', " "))?;
                }
                writeln!(
                    audit,
                    "{},ok,{},{},{},{},{},",
                    sector.id,
                    start.elapsed().as_millis(),
                    scene.meshes.len(),
                    scene.meshes.iter().map(|m| m.vertices.len()).sum::<usize>(),
                    scene.meshes.iter().map(|m| m.indices.len()).sum::<usize>(),
                    nfsmw_render::scene_payload_bytes(&scene)
                )?;
            }
            Err(error) => {
                decode_failures += 1;
                eprintln!("Full-world visual decode sector {}: {error}", sector.id);
                writeln!(
                    audit,
                    "{},error,{},0,0,0,0,{}",
                    sector.id,
                    start.elapsed().as_millis(),
                    error.to_string().replace([',', '\n', '\r'], ";")
                )?;
            }
        }
        audit.flush()?;
        let start = Instant::now();
        match loader.collision_geometry(sector.id) {
            Err(error) => {
                ground_failures += 1;
                writeln!(
                    ground_audit,
                    "{},parse_error,{},0,0,0,0,0,0,0,0,{}",
                    sector.id,
                    start.elapsed().as_millis(),
                    error.to_string().replace([',', '\n', '\r'], ";")
                )?;
            }
            Ok(geometry) => {
                let triangles = geometry.triangles.len();
                let convex = geometry.unsupported_convex_records;
                let materials = geometry
                    .triangles
                    .iter()
                    .map(|t| t.material_key)
                    .collect::<std::collections::HashSet<_>>()
                    .len();
                let eligible: Vec<_> = geometry
                    .triangles
                    .iter()
                    .filter_map(|t| {
                        let [a, b, c] = t.vertices.map(|p| Vec3::new(p[2], p[1], p[0]));
                        let normal = (b - a).cross(c - a);
                        (t.flags & 8 == 0
                            && normal.length_squared() > 1e-6
                            && normal.normalize_or_zero().y.abs() > 0.4)
                            .then_some(((a + b + c) / 3., t.material_key))
                    })
                    .collect();
                let probes: Vec<_> = eligible
                    .iter()
                    .step_by((eligible.len() / 128).max(1))
                    .take(128)
                    .copied()
                    .collect();
                // Only one sector world is retained here; render obstacles are irrelevant
                // to the original strip/material audit and are deliberately omitted.
                match crate::ground_world::build(geometry, sector, &attributes, vec![], vec![]) {
                    Err(error) => {
                        ground_failures += 1;
                        writeln!(
                            ground_audit,
                            "{},build_error,{},{triangles},{convex},{materials},0,0,0,0,0,{}",
                            sector.id,
                            start.elapsed().as_millis(),
                            error.replace([',', '\n', '\r'], ";")
                        )?;
                    }
                    Ok(world) => {
                        let mut missing = 0;
                        let mut heights = 0;
                        let mut overlaps = 0;
                        let mut normals = 0;
                        for &(point, key) in &probes {
                            match world.ground_contact_with_surface(point, 0.05, 0.05) {
                                None => missing += 1,
                                Some((hit, profile)) => {
                                    normals +=
                                        usize::from(!Vec3::from_array(hit.normal).is_finite());
                                    overlaps += usize::from(profile.is_none_or(|p| p.key != key));
                                    heights += usize::from(
                                        world.ground_height(point, 0.05, 0.05).is_none_or(|h| {
                                            !h.is_finite() || (h - point.y).abs() > 0.051
                                        }),
                                    );
                                }
                            }
                        }
                        ground_failures += usize::from(missing > 0 || heights > 0 || normals > 0);
                        writeln!(ground_audit,"{},ok,{},{triangles},{convex},{materials},{},{missing},{heights},{overlaps},{normals},",sector.id,start.elapsed().as_millis(),probes.len())?;
                    }
                }
            }
        }
        ground_audit.flush()?;
    }
    let streaming_inventory = loader.streaming_inventory()?;
    let selected = representatives(&streaming_inventory, 12);
    let initial = loader.load(141)?.0;
    drop(loader);
    let mut stream = crate::streaming::Streaming::new(root, initial)?;
    let mut csv = std::io::BufWriter::new(std::fs::File::create(
        destination.join("streaming-teleport-revisit.csv"),
    )?);
    writeln!(csv,"pass,waypoint_sector,x,y,z,settled,wall_ms,resident_sectors,visual_source_bytes,collision_triangles,loads,unloads,active_bounds,process_working_set_bytes,stream_error")?;
    let mut failures = decode_failures + ground_failures;
    let mut max_resident = 0;
    let mut max_bytes = 0;
    for pass in 0..2 {
        for id in selected.iter().chain(std::iter::once(&141)) {
            let position = center(
                streaming_inventory
                    .iter()
                    .find(|s| s.id == *id)
                    .ok_or("missing sample")?,
            );
            let start = Instant::now();
            loop {
                stream.tick(position, Vec3::ZERO);
                publish_headless(&mut stream);
                if stream.ready() || start.elapsed() > Duration::from_secs(90) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            let settled = stream.ready();
            failures += usize::from(!settled || stream.error.is_some());
            max_resident = max_resident.max(stream.resident.len());
            max_bytes = max_bytes.max(stream.resident_bytes());
            let triangles: usize = stream.resident.values().map(|v| v.triangle_count()).sum();
            let active = stream
                .active_sectors(position)
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(";");
            writeln!(
                csv,
                "{pass},{id},{},{},{},{settled},{},{},{},{triangles},{},{},{active},{},{}",
                position.x,
                position.y,
                position.z,
                start.elapsed().as_millis(),
                stream.resident.len(),
                stream.resident_bytes(),
                stream.loads,
                stream.unloads,
                working_set(),
                stream.error.as_deref().unwrap_or("").replace(',', ";")
            )?;
            csv.flush()?;
        }
    }
    let streaming_checkpoint_failures = failures - decode_failures - ground_failures;
    drop(stream);
    continuous_seams(root, destination)?;
    let mut capture_results = Vec::new();
    // Spatial extremes can be decorative scenery at altitude. Select capture
    // sectors from the original road-material survey when it is available.
    let survey =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../analysis/m6.1.5/ground-candidates.tsv");
    let capture_inventory = if let Ok(text) = std::fs::read_to_string(survey) {
        let ids: std::collections::HashSet<u32> = text
            .lines()
            .skip(1)
            .filter_map(|l| {
                let c: Vec<_> = l.split('\t').collect();
                (c.len() >= 6 && c[4] == "6ca26f9b")
                    .then(|| c[0].parse().ok())
                    .flatten()
            })
            .collect();
        inventory
            .iter()
            .filter(|s| ids.contains(&s.id))
            .cloned()
            .collect::<Vec<_>>()
    } else {
        inventory.clone()
    };
    let capture_ids = representatives(&capture_inventory, 6);
    for id in &capture_ids {
        let dir = destination.join(format!("sector-{id}"));
        let mut command = std::process::Command::new(std::env::current_exe()?);
        command
            .args(["--game-root"])
            .arg(root)
            .arg("--rockport-sector-capture")
            .arg(id.to_string())
            .arg(&dir)
            .arg("--no-audio");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        let output = command.output()?;
        failures += usize::from(!output.status.success());
        std::fs::create_dir_all(&dir)?;
        std::fs::write(
            dir.join("process.log"),
            [output.stdout, output.stderr].concat(),
        )?;
        capture_results.push(format!("sector {id}: exit={}", output.status));
    }
    let capture_failures =
        failures - decode_failures - ground_failures - streaming_checkpoint_failures;
    let _ = options;
    std::fs::write(destination.join("RESULTS.txt"),format!(
        "M6.1.5 deterministic installed-world validation\nRaw scenery inventory: {raw_inventory_count} sectors; audited runtime spatial registry: {} sectors. Spatial farthest-point samples: {selected:?}.\nVisual decode errors={decode_failures}; ground parse/build/probe sector failures={ground_failures}; streaming checkpoints with timeout or sticky error={streaming_checkpoint_failures}; capture process failures={capture_failures}. These are failed checks, not distinct sectors. Capture samples={capture_ids:?}.\nTwo teleport sweeps with return to141: peak resident={max_resident}, peak visual source payload={max_bytes} bytes. CSV reports actual process working set where supported; source payload is NOT GPU allocation or total CPU memory. Collision triangle counts include resident sector aggregation. Publication is simulated after CPU preparation; GPU upload latency/memory is NOT measured by the sweep.\n{}\nCaptures use individual original sectors and short physical driving traces from triangle-centroid spawns. They do NOT establish district identity, highway/tunnel/bridge classification, complete sector coverage, or continuous interdistrict traversal. Geometry gaps and guards are retained in traces rather than concealed. Unsupported convex geometry and original spatial precedence remain limitations.\n",streaming_inventory.len(),capture_results.join("\n")))?;
    if failures != 0 {
        return Err(format!("{failures} validation checks failed; see RESULTS.txt").into());
    }
    Ok(())
}

/// Physical attempts across decoded shared triangle edges. Inputs are constant and
/// outcomes are measured, including failures; this is not a waypoint teleport route.
pub(crate) fn continuous_seams(root: &Path, destination: &Path) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(destination)?;
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../analysis/m6.1.5/seam-candidates.tsv");
    if !source.exists() {
        std::fs::write(destination.join("continuous-seams.txt"),"NOT RUN: original collision shared-edge candidate file absent. No continuous interdistrict traversal claim.\n")?;
        return Ok(());
    }
    let data = std::fs::read_to_string(&source)?;
    let (mut scene, mut drive, _) = crate::drive::load(root)?;
    drive.enable_rockport(root, &mut scene)?;
    let mut summary = std::io::BufWriter::new(std::fs::File::create(
        destination.join("continuous-seams.txt"),
    )?);
    writeln!(summary,"Original collision shared-edge attempts: diagnostic initial spawn only, then ordinary physics inputs; no velocity injection. CPU-prepared streaming publication is simulated; these are not GPU timing tests. Passing an edge plane alone is not district coverage.")?;
    // Stable spatially spread choices, seeded by a former-allowlist boundary.
    // Reject very close centroids: they rarely leave room for a whole BMW.
    let old: std::collections::HashSet<u32> =
        include_str!("../../../analysis/m4/rosewood-sectors.tsv")
            .lines()
            .filter_map(|l| l.split('\t').next()?.parse().ok())
            .collect();
    let mut candidates: Vec<_> = data
        .lines()
        .skip(1)
        .filter_map(|line| {
            let c: Vec<_> = line.split('\t').collect();
            if c.len() < 11 {
                return None;
            }
            let id_a = c[0].parse::<u32>().ok()?;
            let id_b = c[1].parse::<u32>().ok()?;
            let a = Vec3::new(c[2].parse().ok()?, c[3].parse().ok()?, c[4].parse().ok()?);
            let b = Vec3::new(c[5].parse().ok()?, c[6].parse().ok()?, c[7].parse().ok()?);
            let e = Vec3::new(c[8].parse().ok()?, c[9].parse().ok()?, c[10].parse().ok()?);
            if a.distance(b) < 6. || (a.y - b.y).abs() > 2. {
                return None;
            }
            Some((
                line,
                id_a.min(id_b),
                id_a.max(id_b),
                e,
                old.contains(&id_a) != old.contains(&id_b),
            ))
        })
        .collect();
    candidates.sort_by(|a, b| {
        b.4.cmp(&a.4)
            .then(a.1.cmp(&b.1))
            .then(a.2.cmp(&b.2))
            .then(a.0.cmp(b.0))
    });
    let mut selected = Vec::new();
    if !candidates.is_empty() {
        selected.push(candidates.remove(0));
    }
    while selected.len() < 6 && !candidates.is_empty() {
        let index = (0..candidates.len())
            .max_by(|&a, &b| {
                let score = |i: usize| {
                    selected
                        .iter()
                        .map(|s| s.3.distance_squared(candidates[i].3))
                        .fold(f32::INFINITY, f32::min)
                };
                score(a).total_cmp(&score(b)).then(b.cmp(&a))
            })
            .unwrap();
        let chosen = candidates.remove(index);
        candidates.retain(|c| (c.1, c.2) != (chosen.1, chosen.2));
        selected.push(chosen);
    }
    for (case, (line, _, _, _, _)) in selected.into_iter().enumerate() {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() < 11 {
            return Err("seam candidate requires11 columns".into());
        }
        let sa: u32 = c[0].parse()?;
        let sb: u32 = c[1].parse()?;
        let point = |offset: usize| -> Result<Vec3, Box<dyn Error>> {
            Ok(Vec3::new(
                c[offset].parse()?,
                c[offset + 1].parse()?,
                c[offset + 2].parse()?,
            ))
        };
        let a = point(2)?;
        let b = point(5)?;
        let edge = point(8)?;
        for (direction, start, end) in [("forward", a, b), ("reverse", b, a)] {
            let delta = end - start;
            let heading = Vec3::new(delta.x, 0., delta.z).normalize_or_zero();
            if heading.length_squared() < 0.5 {
                continue;
            }
            let yaw = (-heading.x).atan2(-heading.z);
            drive
                .vehicle
                .diagnostic_place_native(start + Vec3::Y, yaw)?;
            let wait = Instant::now();
            loop {
                drive.headless_stream_poll();
                if drive.streaming_ready() || wait.elapsed() > Duration::from_secs(90) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            if !drive.streaming_ready() {
                writeln!(
                    summary,
                    "case{case} {sa}->{sb} {direction}: streaming timeout"
                )?;
                continue;
            }
            let spawn = match nfsmw_vehicle::Vehicle::spawn_with_config(
                &drive.world,
                start,
                yaw,
                drive.vehicle.config,
            ) {
                Ok(v) => v.state.position,
                Err(error) => {
                    writeln!(
                        summary,
                        "case{case} {sa}->{sb} {direction}: unsupported spawn: {error}"
                    )?;
                    continue;
                }
            };
            drive.vehicle.diagnostic_place_native(spawn, yaw)?;
            drive.reset();
            let mut trace = std::io::BufWriter::new(std::fs::File::create(
                destination.join(format!("continuous-seam-{case}-{sa}-{sb}-{direction}.csv")),
            )?);
            writeln!(trace,"tick,x,y,z,speed_kmh,grounded,query_failures,edge_signed_distance,boundary,obstacle,stream_ready")?;
            let initial_side = (spawn - edge).dot(heading);
            let mut crossed = false;
            let mut guards = 0;
            let mut invalid = 0;
            let mut path_length = 0.;
            let mut previous = spawn;
            for tick in 0..1200 {
                drive.headless_stream_poll();
                drive.step(
                    DrivingInput {
                        throttle: if tick < 120 { 0. } else { 1. },
                        ..Default::default()
                    },
                    nfsmw_vehicle::FIXED_DT,
                );
                let s = &drive.vehicle.state;
                if !s.position.is_finite() {
                    return Err("nonfinite seam drive".into());
                }
                path_length += s.position.distance(previous);
                previous = s.position;
                let wheels = drive
                    .vehicle
                    .native_wheel_diagnostics()
                    .ok_or("native wheels absent")?;
                let grounded = wheels.iter().filter(|w| w.grounded).count();
                let missing = wheels
                    .iter()
                    .filter(|w| w.query_valid == Some(false))
                    .count();
                invalid += missing;
                let side = (s.position - edge).dot(heading);
                crossed |= initial_side < 0. && side > 2. && grounded >= 3;
                let boundary = drive.vehicle.telemetry.boundary_blocked;
                let obstacle = drive.vehicle.telemetry.collided;
                guards += usize::from(boundary || obstacle);
                writeln!(
                    trace,
                    "{tick},{},{},{},{},{grounded},{missing},{side},{boundary},{obstacle},{}",
                    s.position.x,
                    s.position.y,
                    s.position.z,
                    s.speed * 3.6,
                    drive.streaming_ready()
                )?;
            }
            writeln!(summary,"case{case} sectors{sa}/{sb} {direction}: spawn={spawn:?}; edge={edge:?}; initial_side={initial_side}; crossed_shared_edge_plane_with_3_wheels={crossed}; path_m={path_length}; guard_ticks={guards}; invalid_query_samples={invalid}; final={:?}; {}",drive.vehicle.state.position,drive.telemetry())?;
            summary.flush()?;
        }
    }
    Ok(())
}

#[cfg(windows)]
fn working_set() -> u64 {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-Command",
            &format!("(Get-Process -Id {}).WorkingSet64", std::process::id()),
        ])
        .creation_flags(0x08000000)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}
#[cfg(not(windows))]
fn working_set() -> u64 {
    0
}

pub(crate) fn capture_sector(
    root: &Path,
    destination: &Path,
    mut options: Options,
    id: u32,
) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(destination)?;
    let mut loader = SectorLoader::new(root)?;
    let bounds = loader
        .inventory()?
        .into_iter()
        .find(|s| s.id == id)
        .ok_or("unknown capture sector")?;
    let geometry = loader.collision_geometry(id)?;
    let mut candidates = Vec::new();
    for t in &geometry.triangles {
        if t.flags & 8 != 0 || t.material_key != 0x6ca26f9b {
            continue;
        }
        let [a, b, c] = t.vertices.map(|p| Vec3::new(p[2], p[1], p[0]));
        let n = (b - a).cross(c - a);
        if n.normalize_or_zero().y.abs() < 0.98 || n.length() < 16. {
            continue;
        }
        let edge = [b - a, c - b, a - c]
            .into_iter()
            .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            .unwrap();
        candidates.push((n.length(), (a + b + c) / 3., (-edge.x).atan2(-edge.z)));
    }
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
    let sector = loader.load(id)?.0;
    let surfaces = crate::streaming::surfaces(&sector);
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let world = crate::ground_world::build(
        geometry,
        &bounds,
        &attributes,
        surfaces.support,
        surfaces.obstacles,
    )?;
    let (mut scene, mut drive, _) = crate::drive::load(root)?;
    // Existing helper reindexes the original BMW parts; remove its empty diagnostic mesh.
    drive.diagnostic_ground_scene(&mut scene, &[])?;
    scene.meshes.pop();
    scene.meshes.extend(sector.meshes);
    let pose = candidates
        .iter()
        .find_map(|(_, p, yaw)| {
            nfsmw_vehicle::Vehicle::spawn_with_config(&world, *p, *yaw, drive.vehicle.config)
                .ok()
                .map(|v| (v.state.position, *yaw))
        })
        .ok_or("no supported original triangle-centroid spawn")?;
    drive.world = world;
    drive.vehicle.diagnostic_place_native(pose.0, pose.1)?;
    drive.reset();
    let mut csv = std::io::BufWriter::new(std::fs::File::create(
        destination.join("physical-drive.csv"),
    )?);
    writeln!(
        csv,
        "tick,time_s,x,y,z,speed_kmh,grounded,query_failures,boundary,obstacle"
    )?;
    let mut frames = Vec::new();
    let mut guards = 0;
    let mut failures = 0;
    for tick in 0..1440 {
        drive.step(
            DrivingInput {
                throttle: if tick < 120 { 0. } else { 1. },
                ..Default::default()
            },
            nfsmw_vehicle::FIXED_DT,
        );
        let s = &drive.vehicle.state;
        if !s.position.is_finite() || !s.velocity.is_finite() {
            return Err("nonfinite physical trace".into());
        }
        let wheels = drive
            .vehicle
            .native_wheel_diagnostics()
            .ok_or("native wheel diagnostics missing")?;
        let grounded = wheels.iter().filter(|w| w.grounded).count();
        let invalid = wheels
            .iter()
            .filter(|w| w.query_valid == Some(false))
            .count();
        failures += invalid;
        let boundary = drive.vehicle.telemetry.boundary_blocked;
        let obstacle = drive.vehicle.telemetry.collided;
        guards += usize::from(boundary || obstacle);
        writeln!(
            csv,
            "{tick},{},{},{},{},{},{grounded},{invalid},{boundary},{obstacle}",
            tick as f32 * nfsmw_vehicle::FIXED_DT,
            s.position.x,
            s.position.y,
            s.position.z,
            s.speed * 3.6
        )?;
        if [119, 359, 1439].contains(&tick) {
            frames.push((
                format!("sector-{id}-tick-{tick}"),
                drive.frame(),
                drive.hud_frame(),
            ));
        }
    }
    std::fs::write(destination.join("physical-results.txt"),format!("Original sector {id}; initial supported centroid pose {:?},yaw={};1440 actual physics ticks,120 neutral then1320 throttle1.0; displacement={:?}; guard_ticks={guards}; invalid_query_samples={failures}. Single-sector static residency; no claim of intersector route or streaming GPU test.\n",pose.0,pose.1,drive.vehicle.state.position-pose.0))?;
    options.capture_dir = Some(destination.into());
    nfsmw_render::capture_driving_frames(scene, options, frames, drive.hud_assets())
}

/// Real renderer/GPU streaming teleport checkpoints, separate from physical routes.
pub(crate) fn capture_streaming(
    root: &Path,
    destination: &Path,
    mut options: Options,
) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(destination)?;
    let mut loader = SectorLoader::new(root)?;
    let inventory = loader.streaming_inventory()?;
    let survey =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../analysis/m6.1.5/ground-candidates.tsv");
    let text = std::fs::read_to_string(survey)?;
    let road_ids: std::collections::HashSet<u32> = text
        .lines()
        .skip(1)
        .filter_map(|l| {
            let c: Vec<_> = l.split('\t').collect();
            (c.len() >= 6 && c[4] == "6ca26f9b")
                .then(|| c[0].parse().ok())
                .flatten()
        })
        .collect();
    let roads: Vec<_> = inventory
        .iter()
        .filter(|s| road_ids.contains(&s.id))
        .cloned()
        .collect();
    let ids = representatives(&roads, 6);
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let (mut scene, mut drive, _) = crate::drive::load(root)?;
    let original_pose = (drive.vehicle.state.position, drive.vehicle.state.yaw);
    let mut checkpoints = Vec::new();
    let mut manifest =
        std::io::BufWriter::new(std::fs::File::create(destination.join("checkpoints.tsv"))?);
    writeln!(manifest, "label\tsector\tx\ty\tz\tyaw\tscope")?;
    for id in ids {
        let pose = if id == 141 {
            original_pose
        } else {
            let bounds = inventory
                .iter()
                .find(|s| s.id == id)
                .ok_or("GPU checkpoint bounds absent")?;
            let geometry = loader.collision_geometry(id)?;
            let mut candidates: Vec<_> = geometry
                .triangles
                .iter()
                .filter_map(|t| {
                    let [a, b, c] = t.vertices.map(|p| Vec3::new(p[2], p[1], p[0]));
                    let cross = (b - a).cross(c - a);
                    if t.flags & 8 != 0
                        || t.material_key != 0x6ca26f9b
                        || cross.length() < 16.
                        || cross.normalize_or_zero().y.abs() < 0.98
                    {
                        return None;
                    }
                    let edge = [b - a, c - b, a - c]
                        .into_iter()
                        .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
                        .unwrap();
                    Some((cross.length(), (a + b + c) / 3., (-edge.x).atan2(-edge.z)))
                })
                .collect();
            candidates.sort_by(|a, b| b.0.total_cmp(&a.0));
            let sector = loader.load(id)?.0;
            let surfaces = crate::streaming::surfaces(&sector);
            let world = crate::ground_world::build(
                geometry,
                bounds,
                &attributes,
                surfaces.support,
                surfaces.obstacles,
            )?;
            candidates
                .iter()
                .find_map(|(_, position, yaw)| {
                    nfsmw_vehicle::Vehicle::spawn_with_config(
                        &world,
                        *position,
                        *yaw,
                        drive.vehicle.config,
                    )
                    .ok()
                    .map(|v| (v.state.position, *yaw))
                })
                .ok_or_else(|| format!("sector{id}: no four-wheel-supported road GPU checkpoint"))?
        };
        checkpoints.push((format!("stream-sector-{id}"), id, pose));
    }
    let last = checkpoints.last().cloned().ok_or("no GPU checkpoints")?;
    checkpoints.push(("return-141".into(), 141, original_pose));
    checkpoints.push((format!("revisit-{}", last.1), last.1, last.2));
    checkpoints.push(("return-141-again".into(), 141, original_pose));
    for (label, id, (p, yaw)) in &checkpoints {
        writeln!(
            manifest,
            "{label}\t{id}\t{}\t{}\t{}\t{yaw}\tteleported_supported_pose_real_gpu_streaming",
            p.x, p.y, p.z
        )?;
    }
    manifest.flush()?;
    drop(loader);
    drive.enable_rockport(root, &mut scene)?;
    let labels = checkpoints.iter().map(|c| c.0.clone()).collect();
    options.capture_dir = Some(destination.into());
    std::fs::write(destination.join("SCOPE.txt"),"Real persistent renderer, original BMW/scenery, asynchronous sector decode and actual GPU upload/publication/eviction. Checkpoints are initial diagnostic placements at original four-wheel-supported road poses; no continuous-driving claim. Revisit checkpoints test residency/resource reuse. Grounded physics is measured separately in physical-drive and continuous-seam traces. Failed textures or sectors remain errors.\n")?;
    nfsmw_render::capture_streaming_driver(
        scene,
        options,
        drive,
        labels,
        move |drive, index| {
            let (_, _, (position, yaw)) = checkpoints[index];
            drive.vehicle.diagnostic_place_native(position, yaw)?;
            drive.reset();
            Ok(())
        },
        |drive| drive.streaming_ready(),
    )
}

/// Bounded physical tests of original shared collision edges across the retired
/// geographic allowlist. Failed candidate attempts remain in the evidence.
pub(crate) fn boundary_seams(root: &Path, destination: &Path) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(destination)?;
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../analysis/m6.1.5/seam-candidates.tsv");
    let data = std::fs::read_to_string(source)?;
    let old: std::collections::HashSet<u32> =
        include_str!("../../../analysis/m4/rosewood-sectors.tsv")
            .lines()
            .filter_map(|l| l.split('\t').next()?.parse().ok())
            .collect();
    let mut rows = Vec::new();
    for line in data.lines().skip(1) {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() < 11 {
            continue;
        }
        let a: u32 = c[0].parse()?;
        let b: u32 = c[1].parse()?;
        if old.contains(&a) == old.contains(&b) {
            continue;
        }
        let point = |i: usize| -> Result<Vec3, Box<dyn Error>> {
            Ok(Vec3::new(
                c[i].parse()?,
                c[i + 1].parse()?,
                c[i + 2].parse()?,
            ))
        };
        let priority = if (a.min(b), a.max(b)) == (961, 972) {
            0
        } else if (a.min(b), a.max(b)) == (475, 1645) {
            1
        } else {
            2
        };
        rows.push((
            priority,
            a,
            b,
            point(2)?,
            point(5)?,
            point(8)?,
            line.to_owned(),
        ));
    }
    rows.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then(a.1.cmp(&b.1))
            .then(a.2.cmp(&b.2))
            .then(a.6.cmp(&b.6))
    });
    let mut loader = SectorLoader::new(root)?;
    let inventory = loader.streaming_inventory()?;
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let (mut scene, mut drive, _) = crate::drive::load(root)?;
    drive.enable_rockport(root, &mut scene)?;
    let mut summary =
        std::io::BufWriter::new(std::fs::File::create(destination.join("RESULTS.txt"))?);
    writeln!(summary,"Original shared-edge physical boundary tests. Legacy allowlist membership differs for every selected pair. Initial pose only is placed; no velocity injection or physics modification. CPU streaming publication simulated. Full-throttle pulses target3m/s; stop after30 consecutive ticks>=3m beyond original edge with>=3grounded wheels and target-sector surface support. Any boundary/obstacle guard fails the attempt. No long-distance or GPU continuity claim.")?;
    let mut successful_pairs = std::collections::HashSet::new();
    for (case, (_, sa, sb, a, b, edge, row)) in rows.into_iter().take(64).enumerate() {
        if successful_pairs.contains(&(sa, sb)) {
            continue;
        }
        let ga = loader.collision_geometry(sa)?;
        let gb = loader.collision_geometry(sb)?;
        let triangle = |g: &nfsmw_formats::collision::CollisionGeometry, p: Vec3| {
            g.triangles.iter().find_map(|t| {
                let v = t.vertices.map(|v| Vec3::new(v[2], v[1], v[0]));
                (((v[0] + v[1] + v[2]) / 3.).distance_squared(p) < 0.0001).then_some(v)
            })
        };
        let Some(ta) = triangle(&ga, a) else {
            writeln!(
                summary,
                "case{case}: original triangleA not recovered; {row}"
            )?;
            continue;
        };
        let Some(tb) = triangle(&gb, b) else {
            writeln!(
                summary,
                "case{case}: original triangleB not recovered; {row}"
            )?;
            continue;
        };
        let shared: Vec<_> = ta
            .into_iter()
            .filter(|p| tb.iter().any(|q| p.distance_squared(*q) < 0.0007))
            .collect();
        if shared.len() != 2 {
            writeln!(
                summary,
                "case{case}: exact shared edge not recovered; {row}"
            )?;
            continue;
        }
        let tangent = shared[1] - shared[0];
        let mut edge_normal = Vec3::new(-tangent.z, 0., tangent.x).normalize_or_zero();
        if edge_normal.dot(b - a) < 0. {
            edge_normal = -edge_normal;
        }
        let bounds_a = inventory
            .iter()
            .find(|s| s.id == sa)
            .ok_or("boundary sectorA unavailable")?;
        let bounds_b = inventory
            .iter()
            .find(|s| s.id == sb)
            .ok_or("boundary sectorB unavailable")?;
        let wa = crate::ground_world::build(ga, bounds_a, &attributes, vec![], vec![])?;
        let wb = crate::ground_world::build(gb, bounds_b, &attributes, vec![], vec![])?;
        writeln!(
            summary,
            "case{case}: original={row}; exact_edge={shared:?}; A_to_B_normal={edge_normal:?}"
        )?;
        let mut passed = 0;
        for (direction, start, end, normal, target_world) in [
            ("forward", a, b, edge_normal, &wb),
            ("reverse", b, a, -edge_normal, &wa),
        ] {
            let delta = end - start;
            let heading = Vec3::new(delta.x, 0., delta.z).normalize_or_zero();
            let yaw = (-heading.x).atan2(-heading.z);
            drive
                .vehicle
                .diagnostic_place_native(start + Vec3::Y, yaw)?;
            let warmup = Instant::now();
            loop {
                drive.headless_stream_poll();
                if drive.streaming_ready() || warmup.elapsed() > Duration::from_secs(90) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            if !drive.streaming_ready() {
                writeln!(summary, "case{case} {direction}: FAIL streaming timeout")?;
                continue;
            }
            let spawn = match nfsmw_vehicle::Vehicle::spawn_with_config(
                &drive.world,
                start,
                yaw,
                drive.vehicle.config,
            ) {
                Ok(v) => v.state.position,
                Err(e) => {
                    writeln!(
                        summary,
                        "case{case} {direction}: FAIL unsupported initial footprint/body: {e}"
                    )?;
                    continue;
                }
            };
            if (spawn - edge).dot(normal) >= 0. {
                writeln!(
                    summary,
                    "case{case} {direction}: FAIL initial pose not on source side"
                )?;
                continue;
            }
            drive.vehicle.diagnostic_place_native(spawn, yaw)?;
            drive.reset();
            let mut trace = std::io::BufWriter::new(std::fs::File::create(
                destination.join(format!("case-{case}-{sa}-{sb}-{direction}.csv")),
            )?);
            writeln!(trace,"tick,x,y,z,speed_mps,edge_distance,grounded,query_failures,target_surface,throttle,brake,steering,boundary,obstacle,w0_key,w1_key,w2_key,w3_key")?;
            let target = end + heading * 8.;
            let mut consecutive = 0;
            let mut pass = false;
            let mut reason = "10s limit";
            let mut travelled = 0.;
            let mut previous = spawn;
            for tick in 0..1200 {
                drive.headless_stream_poll();
                let delta = target - drive.vehicle.state.position;
                let wanted = (-delta.x).atan2(-delta.z);
                let error = (wanted - drive.vehicle.state.yaw + std::f32::consts::PI)
                    .rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                let input = if tick < 120 {
                    DrivingInput::default()
                } else {
                    DrivingInput {
                        throttle: if drive.vehicle.state.speed < 3. {
                            1.
                        } else {
                            0.
                        },
                        brake: if drive.vehicle.state.speed > 3.5 {
                            0.3
                        } else {
                            0.
                        },
                        steering: (error * 2.).clamp(-1., 1.),
                        ..Default::default()
                    }
                };
                drive.step(input, nfsmw_vehicle::FIXED_DT);
                let s = &drive.vehicle.state;
                if !s.position.is_finite() {
                    return Err("nonfinite boundary drive".into());
                }
                travelled += s.position.distance(previous);
                previous = s.position;
                let wheels = drive
                    .vehicle
                    .native_wheel_diagnostics()
                    .ok_or("native wheel data absent")?;
                let grounded = wheels.iter().filter(|w| w.grounded).count();
                let invalid = wheels
                    .iter()
                    .filter(|w| w.query_valid == Some(false))
                    .count();
                let side = (s.position - edge).dot(normal);
                let target_surface = target_world.ground_height(s.position, 0.7, 1.5).is_some();
                let boundary = drive.vehicle.telemetry.boundary_blocked;
                let obstacle = drive.vehicle.telemetry.collided;
                let keys = wheels
                    .iter()
                    .map(|w| format!("{:08x}", w.surface_material_id.unwrap_or(0)))
                    .collect::<Vec<_>>()
                    .join(",");
                writeln!(trace,"{tick},{},{},{},{},{side},{grounded},{invalid},{target_surface},{},{},{},{boundary},{obstacle},{keys}",s.position.x,s.position.y,s.position.z,s.speed,input.throttle,input.brake,input.steering)?;
                if boundary || obstacle {
                    reason = "boundary/obstacle guard";
                    break;
                }
                consecutive = if side >= 3. && grounded >= 3 && target_surface {
                    consecutive + 1
                } else {
                    0
                };
                if consecutive >= 30 {
                    pass = true;
                    reason = "30 grounded target-sector ticks beyond original shared edge";
                    break;
                }
            }
            passed += usize::from(pass);
            writeln!(summary,"case{case} {sa}/{sb} {direction}: {} {reason}; initial={spawn:?}; final={:?}; distance_m={travelled}; {}",if pass{"PASS"}else{"FAIL"},drive.vehicle.state.position,drive.telemetry())?;
            summary.flush()?;
        }
        if passed == 2 {
            successful_pairs.insert((sa, sb));
        }
        if successful_pairs.len() >= 2 {
            break;
        }
    }
    writeln!(
        summary,
        "Bidirectional passing original boundary pairs={successful_pairs:?}"
    )?;
    summary.flush()?;
    if successful_pairs.is_empty() {
        return Err("no bidirectional old-boundary seam passed; all failures retained".into());
    }
    Ok(())
}

/// Matched-coordinate defect reproduction: original asset layers, ordinary
/// physical driving, then real GPU streaming captures at identical start poses.
pub(crate) fn fidelity_checkpoints(
    root: &Path,
    destination: &Path,
    source: &Path,
    mut options: Options,
) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(destination)?;
    let text = std::fs::read_to_string(source)?;
    std::fs::write(destination.join("checkpoints.tsv"), &text)?;
    let mut checkpoints = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let c: Vec<_> = line.split('\t').collect();
        if c.len() < 6 {
            return Err("checkpoint format: label sector x y z yaw".into());
        }
        let id: u32 = c[1].parse()?;
        let position = Vec3::new(c[2].parse()?, c[3].parse()?, c[4].parse()?);
        let yaw: f32 = c[5].parse()?;
        if !position.is_finite() || !yaw.is_finite() {
            return Err("nonfinite checkpoint".into());
        }
        checkpoints.push((c[0].to_owned(), id, position, yaw));
    }
    let mut loader = SectorLoader::new(root)?;
    let mut assets =
        std::io::BufWriter::new(std::fs::File::create(destination.join("asset-layers.csv"))?);
    writeln!(assets,"checkpoint,sector,kind,sample_x,sample_z,height,normal_y,resource,triangle,flags_or_material")?;
    let mut errors =
        std::io::BufWriter::new(std::fs::File::create(destination.join("asset-errors.txt"))?);
    for (label, id, p, _) in &checkpoints {
        match loader.load(*id) {
            Ok((scene, _, _)) => {
                for mesh in &scene.meshes {
                    for (index, indices) in mesh.indices.chunks_exact(3).enumerate() {
                        let v = [indices[0], indices[1], indices[2]]
                            .map(|i| Vec3::from_array(mesh.vertices[i as usize].position));
                        let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
                        // Record actual triangle intersections, including layers above
                        // the nominal road. No height correction or geometry filtering.
                        for dx in [-10., -5., 0., 5., 10.] {
                            for dz in [-10., -5., 0., 5., 10.] {
                                let q = *p + Vec3::new(dx, 0., dz);
                                if let Some(y) = triangle_height(v, q) {
                                    writeln!(
                                        assets,
                                        "{label},{id},visual,{},{},{y},{},{},{index},",
                                        q.x,
                                        q.z,
                                        n.y,
                                        mesh.name.replace(',', ";")
                                    )?;
                                }
                            }
                        }
                        let lo = v[0].min(v[1]).min(v[2]);
                        let hi = v[0].max(v[1]).max(v[2]);
                        if n.y.abs() < 0.6
                            && p.x >= lo.x - 2.5
                            && p.x <= hi.x + 2.5
                            && p.z >= lo.z - 2.5
                            && p.z <= hi.z + 2.5
                            && hi.y > p.y + 0.35
                            && lo.y < p.y + 2.
                        {
                            writeln!(assets,"{label},{id},obstacle_bbox_candidate,{},{},{},{},{},{index},bbox_only_not_contact_proof",p.x,p.z,hi.y,n.y,mesh.name.replace(',',";"))?;
                        }
                    }
                }
            }
            Err(e) => writeln!(errors, "{label} sector{id} visual decode FAILED: {e}")?,
        }
        match loader.collision_geometry(*id) {
            Ok(g) => {
                for (index, t) in g.triangles.iter().enumerate() {
                    let v = t.vertices.map(|p| Vec3::new(p[2], p[1], p[0]));
                    let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
                    for dx in [-10., -5., 0., 5., 10.] {
                        for dz in [-10., -5., 0., 5., 10.] {
                            let q = *p + Vec3::new(dx, 0., dz);
                            if let Some(y) = triangle_height(v, q) {
                                writeln!(assets,"{label},{id},original_collision,{},{},{y},{},model-{},{}-instance-{},flags-{}-material-{:08x}",q.x,q.z,n.y,t.model_id,index,t.instance_index,t.flags,t.material_key)?;
                            }
                        }
                    }
                }
            }
            Err(e) => writeln!(errors, "{label} sector{id} collision decode FAILED: {e}")?,
        }
        assets.flush()?;
        errors.flush()?;
    }
    let inventory = loader.streaming_inventory()?;
    let mut obstacle_log = std::io::BufWriter::new(std::fs::File::create(
        destination.join("legacy-obstacle-attribution.csv"),
    )?);
    writeln!(obstacle_log,"checkpoint,sector,resource,triangle,forward_offset,body_sphere_along,contact_x,contact_y,contact_z,sphere_distance,normal_y")?;
    for (label, _, position, yaw) in &checkpoints {
        for sector in &inventory {
            let lo = Vec3::from_array(sector.bounds_min);
            let hi = Vec3::from_array(sector.bounds_max);
            if position.x < lo.x - 20.
                || position.x > hi.x + 20.
                || position.z < lo.z - 20.
                || position.z > hi.z + 20.
            {
                continue;
            }
            let scene = match loader.load(sector.id) {
                Ok((s, _, _)) => s,
                Err(e) => {
                    writeln!(
                        errors,
                        "{label} nearby sector{} visual decode FAILED: {e}",
                        sector.id
                    )?;
                    continue;
                }
            };
            for mesh in &scene.meshes {
                if mesh.name.contains(":XT_") || mesh.name.contains(":XS_") {
                    continue;
                }
                for (index, indices) in mesh.indices.chunks_exact(3).enumerate() {
                    let v = [indices[0], indices[1], indices[2]]
                        .map(|i| Vec3::from_array(mesh.vertices[i as usize].position));
                    let n = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
                    if n.y.abs() >= 0.6 {
                        continue;
                    }
                    let lo = v[0].min(v[1]).min(v[2]);
                    let hi = v[0].max(v[1]).max(v[2]);
                    if position.x < lo.x - 3.5
                        || position.x > hi.x + 3.5
                        || position.z < lo.z - 3.5
                        || position.z > hi.z + 3.5
                    {
                        continue;
                    }
                    for advance in [0., 0.05, 0.1, 0.25, 0.5, 1.] {
                        let pose = *position + nfsmw_vehicle::forward(*yaw) * advance;
                        for along in [-1.25, 0., 1.25] {
                            let center =
                                pose + nfsmw_vehicle::forward(*yaw) * along + Vec3::Y * 0.85;
                            let contact = triangle_closest(v, center);
                            let distance = contact.distance(center);
                            if contact.y > pose.y + 0.35 && distance < 0.82 {
                                writeln!(obstacle_log,"{label},{},{},{index},{advance},{along},{},{},{},{distance},{}",sector.id,mesh.name.replace(',',";"),contact.x,contact.y,contact.z,n.y)?;
                            }
                        }
                    }
                }
            }
        }
        obstacle_log.flush()?;
        errors.flush()?;
    }
    drop(loader);
    let (mut scene, mut drive, _) = crate::drive::load(root)?;
    drive.enable_rockport(root, &mut scene)?;
    let mut results = std::io::BufWriter::new(std::fs::File::create(
        destination.join("physical-results.txt"),
    )?);
    for (label, id, position, yaw) in &checkpoints {
        drive.vehicle.diagnostic_place_native(*position, *yaw)?;
        drive.reset();
        let start = Instant::now();
        loop {
            drive.headless_stream_poll();
            if drive.streaming_ready() || start.elapsed() > Duration::from_secs(90) {
                break;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        writeln!(results,"{label} source_sector={id},ready={},source_resident={},initial={position:?},yaw={yaw}; {}",drive.streaming_ready(),drive.sector_resident(*id),drive.telemetry())?;
        let mut trace = std::io::BufWriter::new(std::fs::File::create(
            destination.join(format!("{label}-physical.csv")),
        )?);
        writeln!(trace,"tick,x,y,z,speed_mps,grounded,invalid_queries,boundary,obstacle,stream_ready,w0_contact_y,w1_contact_y,w2_contact_y,w3_contact_y,w0_material,w1_material,w2_material,w3_material")?;
        for tick in 0..720 {
            drive.headless_stream_poll();
            let input = if tick < 120 {
                DrivingInput::default()
            } else {
                DrivingInput {
                    throttle: if drive.vehicle.state.speed < 3. {
                        1.
                    } else {
                        0.
                    },
                    brake: if drive.vehicle.state.speed > 3.5 {
                        0.3
                    } else {
                        0.
                    },
                    ..Default::default()
                }
            };
            drive.step(input, nfsmw_vehicle::FIXED_DT);
            let s = &drive.vehicle.state;
            let wheels = drive
                .vehicle
                .native_wheel_diagnostics()
                .ok_or("native wheels missing")?;
            let ys = wheels
                .iter()
                .map(|w| {
                    w.contact_point
                        .map(|p| p[1])
                        .unwrap_or(f32::NAN)
                        .to_string()
                })
                .collect::<Vec<_>>()
                .join(",");
            let keys = wheels
                .iter()
                .map(|w| format!("{:08x}", w.surface_material_id.unwrap_or(0)))
                .collect::<Vec<_>>()
                .join(",");
            writeln!(
                trace,
                "{tick},{},{},{},{},{},{},{},{},{},{ys},{keys}",
                s.position.x,
                s.position.y,
                s.position.z,
                s.speed,
                wheels.iter().filter(|w| w.grounded).count(),
                wheels
                    .iter()
                    .filter(|w| w.query_valid == Some(false))
                    .count(),
                drive.vehicle.telemetry.boundary_blocked,
                drive.vehicle.telemetry.collided,
                drive.streaming_ready()
            )?;
        }
        writeln!(
            results,
            "{label} FINAL displacement={:?}; {}",
            drive.vehicle.state.position - *position,
            drive.telemetry()
        )?;
        results.flush()?;
    }
    drop(drive);
    drop(scene);
    let (mut scene, mut drive, _) = crate::drive::load(root)?;
    drive.enable_rockport(root, &mut scene)?;
    let labels = checkpoints.iter().map(|c| c.0.clone()).collect();
    options.capture_dir = Some(destination.into());
    std::fs::write(destination.join("SCOPE.txt"),"Matched exact-coordinate diagnostics. Asset-layer intersections use original decoded triangles in the nominated sector; neighboring sectors may supply additional runtime layers. Obstacle bbox candidates are conservative ownership clues, not contact proof.720 actual physical ticks each(120neutral,600 throttle pulses target3m/s) preserve all guards/contact failures. GPU captures then return to the identical initial poses in one real streamed renderer. Initial placement is diagnostic; no matched original-game camera captures are claimed.\n")?;
    nfsmw_render::capture_streaming_driver(
        scene,
        options,
        drive,
        labels,
        move |drive, index| {
            let (_, _, position, yaw) = checkpoints[index];
            drive.vehicle.diagnostic_place_native(position, yaw)?;
            drive.reset();
            Ok(())
        },
        |drive| drive.streaming_ready(),
    )
}

fn triangle_height(v: [Vec3; 3], p: Vec3) -> Option<f32> {
    let [a, b, c] = v;
    let denominator = (b.z - c.z) * (a.x - c.x) + (c.x - b.x) * (a.z - c.z);
    if denominator.abs() < 1e-8 {
        return None;
    }
    let u = ((b.z - c.z) * (p.x - c.x) + (c.x - b.x) * (p.z - c.z)) / denominator;
    let w = ((c.z - a.z) * (p.x - c.x) + (a.x - c.x) * (p.z - c.z)) / denominator;
    let q = 1. - u - w;
    if u >= -1e-5 && w >= -1e-5 && q >= -1e-5 {
        Some(u * a.y + w * b.y + q * c.y)
    } else {
        None
    }
}

/// Diagnostic copy of the existing point/triangle distance calculation. Used
/// only for source ownership attribution; it cannot change vehicle contacts.
fn triangle_closest([a, b, c]: [Vec3; 3], p: Vec3) -> Vec3 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0. && d2 <= 0. {
        return a;
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0. && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0. && d1 >= 0. && d3 <= 0. {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0. && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0. && d2 >= 0. && d6 <= 0. {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0. && d4 - d3 >= 0. && d5 - d6 >= 0. {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let den = 1. / (va + vb + vc);
    a + ab * (vb * den) + ac * (vc * den)
}
