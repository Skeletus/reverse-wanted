//! Reproducible M6.1 original-geometry diagnostics; no original parity claim.
use glam::Vec3;
use nfsmw_render::{Driver, DrivingInput, Options};
use nfsmw_vehicle::FIXED_DT;
use std::{collections::BTreeMap, error::Error, io::Write, path::Path};

pub(crate) fn run(root: &Path, destination: &Path, options: Options) -> Result<(), Box<dyn Error>> {
    run_impl(root, destination, options, false)
}
pub(crate) fn run_neighbors(
    root: &Path,
    destination: &Path,
    options: Options,
) -> Result<(), Box<dyn Error>> {
    run_impl(root, destination, options, true)
}
fn run_impl(
    root: &Path,
    destination: &Path,
    mut options: Options,
    neighbors: bool,
) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(destination)?;
    let mut loader = nfsmw_sector_viewer::scene::SectorLoader::new(root)?;
    let geometry = loader.collision_geometry(141)?;
    let mut survey = std::io::BufWriter::new(std::fs::File::create(
        destination.join("original141-triangles.csv"),
    )?);
    writeln!(survey,"triangle,instance,model,material_key,flags,strip_flags,cx,cy,cz,nx,ny,nz,area_m2,slope_degrees,query_candidate")?;
    let mut materials = BTreeMap::<u32, usize>::new();
    let mut level = 0;
    let mut gentle = 0;
    let mut steep = 0;
    let mut candidates = Vec::new();
    for (i, t) in geometry.triangles.iter().enumerate() {
        let [a, b, c] = t.vertices.map(|p| Vec3::new(p[2], p[1], p[0]));
        let cross = (b - a).cross(c - a);
        let area = cross.length() * 0.5;
        let mut normal = cross.normalize_or_zero();
        if normal.y < 0. {
            normal = -normal;
        }
        let center = (a + b + c) / 3.;
        let slope = normal.y.clamp(-1., 1.).acos().to_degrees();
        let candidate = t.flags & 8 == 0 && area > 1e-6;
        if candidate && slope < 12. && area > 8. {
            candidates.push((center, normal, slope, t.material_key));
        }
        if candidate {
            *materials.entry(t.material_key).or_default() += 1;
            if slope < 1. {
                level += 1;
            } else if slope < 12. {
                gentle += 1;
            } else {
                steep += 1;
            }
        }
        writeln!(
            survey,
            "{i},{},{},{:08x},{},{},{},{},{},{},{},{},{},{},{}",
            t.instance_index,
            t.model_id,
            t.material_key,
            t.flags,
            t.strip_flags,
            center.x,
            center.y,
            center.z,
            normal.x,
            normal.y,
            normal.z,
            area,
            slope,
            u8::from(candidate)
        )?;
    }
    let (mut scene, mut drive, mut report) = crate::drive::load(root)?;
    if neighbors {
        let allowlist = include_str!("../../../analysis/m4/rosewood-sectors.tsv");
        if !allowlist.lines().any(|line| line.starts_with("143\t")) {
            return Err("diagnostic neighbor143 outside existing allowlist".into());
        }
        let bounds = loader
            .inventory()?
            .into_iter()
            .find(|s| s.id == 143)
            .ok_or("neighbor bounds missing")?;
        let geometry = loader.collision_geometry(143)?;
        let (neighbor_scene, _, _) = loader.load(143)?;
        let mut obstacles = Vec::new();
        for mesh in &neighbor_scene.meshes {
            if mesh.name.contains(":XT_") || mesh.name.contains(":XS_") {
                continue;
            }
            for tri in mesh.indices.chunks_exact(3) {
                let p = |i: u32| Vec3::from_array(mesh.vertices[i as usize].position);
                obstacles.push(nfsmw_vehicle::Triangle::new(
                    p(tri[0]),
                    p(tri[1]),
                    p(tri[2]),
                ));
            }
        }
        let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
        let neighbor =
            crate::ground_world::build(geometry, &bounds, &attributes, vec![], obstacles)?;
        drive.world = nfsmw_vehicle::CollisionWorld::from_sectors(vec![
            std::sync::Arc::new(drive.world),
            std::sync::Arc::new(neighbor),
        ])?;
        scene.meshes.extend(neighbor_scene.meshes);
        report.push_str("\nDIAGNOSTIC resident neighbors141+143: both existing Rosewood allowlist sectors, original bounds/materials/obstacles preserved. Static diagnostic residency, not a streaming timing test; no map expansion.\n");
    }
    let mut frames = Vec::new();
    let mut summary = String::new();
    let spawn = drive.vehicle.state.position;
    let yaw = drive.vehicle.state.yaw;
    let mut cases = vec![
        (
            "stationary".to_string(),
            DrivingInput::default(),
            spawn,
            yaw,
        ),
        (
            "accelerate".into(),
            DrivingInput {
                throttle: 1.,
                ..Default::default()
            },
            spawn,
            yaw,
        ),
        (
            "steer".into(),
            DrivingInput {
                throttle: 1.,
                steering: 0.3,
                ..Default::default()
            },
            spawn,
            yaw,
        ),
    ];
    let mut slope_added = false;
    let mut material_added = false;
    for (center, normal, slope, key) in candidates {
        let direction = Vec3::new(-normal.x, 0., -normal.z).normalize_or_zero();
        let candidate_yaw = if direction.length_squared() > 0. {
            (-direction.x).atan2(-direction.z)
        } else {
            yaw
        };
        let Ok(probe) = nfsmw_vehicle::Vehicle::spawn_with_config(
            &drive.world,
            center,
            candidate_yaw,
            drive.vehicle.config,
        ) else {
            continue;
        };
        if !slope_added && (1.0..12.).contains(&slope) {
            let down_yaw = candidate_yaw + std::f32::consts::PI;
            if nfsmw_vehicle::Vehicle::spawn_with_config(
                &drive.world,
                center,
                down_yaw,
                drive.vehicle.config,
            )
            .is_ok()
            {
                cases.push((
                    "original_uphill_candidate".into(),
                    DrivingInput {
                        throttle: 1.,
                        ..Default::default()
                    },
                    probe.state.position,
                    candidate_yaw,
                ));
                cases.push((
                    "original_downhill_candidate".into(),
                    DrivingInput {
                        throttle: 1.,
                        ..Default::default()
                    },
                    probe.state.position,
                    down_yaw,
                ));
                summary.push_str(&format!("Selected slope candidate: centroid={center:?}, slope_degrees={slope}, material={key:08x}; initial four-wheel support and body clearance checked.\n"));
                slope_added = true;
            }
        }
        if !material_added && key != 0x6ca26f9b {
            cases.push((
                format!("original_material_{key:08x}"),
                DrivingInput::default(),
                probe.state.position,
                candidate_yaw,
            ));
            material_added = true;
        }
        if slope_added && material_added {
            break;
        }
    }
    if !slope_added {
        summary.push_str(
            "SKIPPED chosen uphill/downhill fixture: no eligible four-wheel-supported centroid.\n",
        );
    }
    if !material_added {
        summary.push_str("SKIPPED alternate material fixture: no eligible supported centroid.\n");
    }
    if neighbors {
        cases.retain(|case| case.0 == "original_downhill_candidate");
        for case in &mut cases {
            case.0 = "original_downhill_resident_neighbors".into();
        }
    }
    for (case, input, position, yaw) in cases {
        drive.vehicle.diagnostic_place_native(position, yaw)?;
        drive.reset();
        let mut file = std::io::BufWriter::new(std::fs::File::create(
            destination.join(format!("{case}.csv")),
        )?);
        let mut header="time_s,px,py,pz,qx,qy,qz,qw,vx,vy,vz,vertical_acceleration,airborne_duration,grounded_count,boundary,collision".to_string();
        for i in 0..4 {
            header.push_str(&format!(",w{i}_grounded,w{i}_query_valid,w{i}_retained_valid,w{i}_contact_x,w{i}_contact_y,w{i}_contact_z,w{i}_normal_x,w{i}_normal_y,w{i}_normal_z,w{i}_signed_distance,w{i}_compression,w{i}_vertical_velocity,w{i}_surface_key,w{i}_longitudinal_force,w{i}_lateral_force,w{i}_normal_load"));
        }
        writeln!(file, "{header}")?;
        let mut airborne = 0.;
        let mut max_airborne = 0.0_f32;
        let mut guards = 0;
        let mut max_accel = 0.0_f32;
        let mut contact_counts = [0usize; 5];
        let mut invalid_force = 0;
        let mut driving_start = position;
        let total_ticks = if case.contains("hill") { 360 } else { 480 };
        let capture_tick = if case.contains("hill") { 359 } else { 239 };
        for tick in 0..total_ticks {
            let before = drive.vehicle.state.velocity.y;
            drive.step(
                if tick < 120 {
                    DrivingInput::default()
                } else {
                    input
                },
                FIXED_DT,
            );
            let state = &drive.vehicle.state;
            if tick == 119 {
                driving_start = state.position;
            }
            let pose = drive
                .vehicle
                .native_pose_diagnostics()
                .ok_or("native pose missing")?;
            if !state.position.is_finite()
                || !state.velocity.is_finite()
                || !state.angular_velocity.is_finite()
            {
                return Err(format!("{case}: nonfinite body").into());
            }
            let wheels = drive
                .vehicle
                .native_wheel_diagnostics()
                .ok_or("native wheels missing")?;
            let contacts = wheels.iter().filter(|w| w.grounded).count();
            contact_counts[contacts] += 1;
            airborne = if contacts == 0 {
                airborne + FIXED_DT
            } else {
                0.
            };
            max_airborne = max_airborne.max(airborne);
            let acceleration = (state.velocity.y - before) / FIXED_DT;
            max_accel = max_accel.max(acceleration.abs());
            let blocked = drive.vehicle.telemetry.boundary_blocked;
            let collided = drive.vehicle.telemetry.collided;
            guards += usize::from(blocked || collided);
            let mut row = vec![(tick as f32 * FIXED_DT).to_string()];
            row.extend(state.position.to_array().map(|x| x.to_string()));
            row.extend(pose.quaternion.map(|x| x.to_string()));
            row.extend(state.velocity.to_array().map(|x| x.to_string()));
            row.extend([
                acceleration.to_string(),
                airborne.to_string(),
                contacts.to_string(),
                u8::from(blocked).to_string(),
                u8::from(collided).to_string(),
            ]);
            for w in wheels {
                if !w.grounded
                    && (w.longitudinal_force_n.abs() > 1e-4 || w.lateral_force_n.abs() > 1e-4)
                {
                    invalid_force += 1;
                }
                row.extend([
                    u8::from(w.grounded).to_string(),
                    u8::from(w.query_valid.unwrap_or(false)).to_string(),
                    u8::from(w.contact_valid).to_string(),
                ]);
                row.extend(
                    w.contact_point
                        .unwrap_or([f32::NAN; 3])
                        .map(|x| x.to_string()),
                );
                row.extend(
                    w.contact_normal
                        .unwrap_or([f32::NAN; 3])
                        .map(|x| x.to_string()),
                );
                row.extend([
                    w.signed_contact_distance_m.unwrap_or(f32::NAN).to_string(),
                    w.compression_m.to_string(),
                    w.wheel_point_velocity_mps[1].to_string(),
                    format!("{:08x}", w.surface_material_id.unwrap_or(0)),
                    w.longitudinal_force_n.to_string(),
                    w.lateral_force_n.to_string(),
                    w.normal_load_n.to_string(),
                ]);
            }
            writeln!(file, "{}", row.join(","))?;
            if tick == capture_tick {
                frames.push((format!("{case}-capture"), drive.frame(), drive.hud_frame()));
            }
        }
        let displacement = drive.vehicle.state.position - driving_start;
        summary.push_str(&format!("{case}:drive_displacement={displacement:?};{total_ticks} ticks; grounded-count histogram0..4={contact_counts:?}; max_airborne_s={max_airborne}; max_abs_vertical_acceleration={max_accel}; guard_ticks={guards}; ungrounded_nonzero_tire_force_samples={invalid_force}\n"));
    }
    let scope_note = if neighbors {
        "Resident-neighbor diagnostic uses original141+143 collision and visual geometry, existing allowlist/bounds/materials and the existing render-based obstacle path. Zero-velocity reset,120 neutral settling ticks followed by240 throttle ticks; capture is the actual state at3seconds. This full route is preserved even when collision guards occur; it is not claimed to stop before guards or establish a clean downhill baseline. See DOWNHILL-QUERY-AUDIT.md for single-sector coverage diagnosis and remaining road-edge/obstacle limitations. Static residency does not validate asynchronous streaming timing. No matched original-game measurements, velocity/force injections, or scripted jumps. NaN denotes unavailable contact."
    } else {
        "All driving traces use original141 geometry at the established BMW spawn or explicitly surveyed, four-wheel-supported diagnostic pose; zero-velocity resets,120 neutral settling ticks followed by360 specified input ticks (240 for bounded slopes). GPU frames are real physics states at2s (ordinary cases) or3s (bounded slopes). Slopes stop at3s, before earlier first guards at3.483s downhill/3.633s uphill; earlier-full-route-results.txt preserves adverse4s evidence. Triangle centroids/slopes are candidate locations, not proof of traversable vehicle routes. No matched original-game telemetry was captured. Curb crossings, deliberate one/two-wheel loss, controlled jump and landing, and material-transition driving are not established by these traces. Unresolved convex geometry remains excluded from original triangle decoding. NaN in optional telemetry denotes no available contact. No velocity/force injections or scripted jumps."
    };
    std::fs::write(destination.join("RESULTS.txt"),format!("{report}\nOriginal141 native collision triangle survey: total={}, instances={}, unsupported_convex={}. Query-eligible level(<1deg)={level}, gentle(1..12deg)={gentle}, steep(>=12deg)={steep}; material counts={materials:08x?}\n{summary}\n{scope_note}\n",geometry.triangles.len(),geometry.instances,geometry.unsupported_convex_records))?;
    options.capture_dir = Some(destination.into());
    nfsmw_render::capture_driving_frames(scene, options, frames, drive.hud_assets())
}
