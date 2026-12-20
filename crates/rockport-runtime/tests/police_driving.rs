use nfsmw_render::{Driver, DrivingInput};
use rockport_assets::{catalog::Catalog, vehicles::POLICE};
use rockport_document::{Document, SceneKind};
use rockport_runtime::{police_driving, project};

// A headless run can advance many seconds of driving during a single
// sector decode. Do not count a fall through an unloaded road as travel.
fn wait_for_road(driver: &mut rockport_runtime::drive::Drive, lane: u32) -> Result<(), Box<dyn std::error::Error>> {
    let loading = std::time::Instant::now();
    driver.headless_stream_poll();
    while !driver.streaming_ready() {
        if loading.elapsed() > std::time::Duration::from_secs(90) {
            return Err(format!("lane {lane}: pursuit sectors did not become ready").into());
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
        driver.headless_stream_poll();
    }
    Ok(())
}

#[test]
#[ignore = "two-minute installed Rockport pursuit with a simulated civilian target"]
fn installed_sustained_fleet() -> Result<(), Box<dyn std::error::Error>> {
    sustained_pursuit(10068, 6361, 3, "TRAFTAXI", 0.)?;
    sustained_pursuit(3872, 3008, 2, "TRAF4DSEDA", 0.)
}

#[test]
#[ignore = "two-minute installed pursuits with ambient traffic"]
fn installed_sustained_traffic() -> Result<(), Box<dyn std::error::Error>> {
    sustained_pursuit(10068, 6361, 5, "TRAFTAXI", 0.85)?;
    sustained_pursuit(3872, 3008, 4, "TRAF4DSEDA", 0.4)
}

fn sustained_pursuit(lane: u32, goal: u32, heat: u8, model: &str, density: f32) -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut doc = Document::default();
    doc.project.world_profile = SceneKind::PursuitTestingGrounds.profile().into();
    doc.project.extra.insert(
        police_driving::FIELD.into(),
        serde_json::json!({
            "lane": lane, "speed_kmh": 48., "initial_heat": heat,
            "traffic": density > 0.,
            "units": ["COPMIDSIZE", "COPGTO", "COPSUV", "COPSPORT"],
            "civilian_target": {"vehicle": model, "goal": goal}
        }),
    );
    if density > 0. {
        doc.project.extra.insert(
            rockport_runtime::traffic_population::FIELD.into(),
            serde_json::json!({"enabled": true, "density": density}),
        );
    }
    let mut play = project::prepare(&root, &doc, &Catalog { entries: vec![] })?;
    let driver = &mut play.driver;
    driver.presentation_started();
    // Start the prolonged measurement with the same road and traffic
    // sectors available, regardless of competing loader threads. Continue
    // streaming normally as the convoy moves away from the start.
    wait_for_road(driver, lane)?;
    driver.request_reinforcement();
    let dt = nfsmw_vehicle::FIXED_DT;
    let mut peak = 0;
    let mut close = 0;
    let mut moving = 0;
    let mut tracking = 0;
    let mut held = 0;
    let mut longest_hold = 0;
    let mut rejoining = 0;
    let mut worst_gap = 0_f32;
    let trace = std::env::var_os("M8_TRACE").is_some();
    let mut elapsed = std::time::Duration::ZERO;
    for tick in 0..(120. / dt).round() as usize {
        let start = std::time::Instant::now();
        driver.step(DrivingInput::default(), dt);
        elapsed += start.elapsed();
        if tick % 8 == 0 {
            driver.update_visuals(8. * dt);
            driver.headless_stream_poll();
        }
        let civilian = driver.traffic_decisions().next().expect("civilian target");
        let target = civilian.position;
        let mut nearest = f32::INFINITY;
        let mut active = 0;
        for car in driver.police_debug() {
            if trace && tick % 60 == 0 {
                eprintln!("chase,{lane},{tick},{},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1},{},{:?},{:?},{:?}",
                    car.unit, target.x, target.y, target.z, civilian.state.speed,
                    car.position.x, car.position.y, car.position.z, car.speed_kmh / 3.6,
                    car.requested_kmh / 3.6, car.position.distance(target), car.mode,
                    car.aim.map(|a| a.lane), car.goal_lane, car.assignment.role);
            }
            assert!(car.position.is_finite() && car.speed_kmh.is_finite());
            assert!((car.position.y - target.y).abs() < 100.,
                "{} at {:?} left the map at tick {tick}, target {target:?}", car.unit, car.position);
            active += 1;
            nearest = nearest.min(car.position.distance(target));
            rejoining += usize::from(car.mode == "Rejoining road");
        }
        peak = peak.max(active);
        close += usize::from(nearest < 30.);
        if civilian.state.speed > 5. {
            moving += 1;
            tracking += usize::from(nearest < 30.);
        }
        // With the installed containment goals the convoy can stop the
        // target before the old five-second moving sample is available.
        let bust = driver.pursuit_diagnostics().unwrap().bust_progress;
        if civilian.state.speed.abs() < 1. && nearest < 8. && bust >= 1. {
            held += 1;
            longest_hold = longest_hold.max(held);
        } else {
            held = 0;
        }
        worst_gap = worst_gap.max(nearest);
        if tick % 1200 == 0 {
            eprintln!("tick {tick} target {target:?} active {active} nearest {nearest:.1} m");
        }
    }
    eprintln!("peak {peak}, within 30 m {:.2} s, largest gap {worst_gap:.1} m, rejoining {:.2} car-seconds, step time {elapsed:?}", close as f32 * dt, rejoining as f32 * dt);
    eprintln!("{lane} Heat {heat}: moving above 5 m/s {:.2} s, tracked within 30 m while moving {:.2} s", moving as f32 * dt, tracking as f32 * dt);
    assert!(close as f32 * dt > 10.);
    let stopped_early = moving as f32 * dt < 10. && tracking > moving / 2
        && longest_hold as f32 * dt > 10.;
    assert!(tracking as f32 * dt > 5. || stopped_early,
        "neither tracked while moving nor held after an early bust, longest hold {longest_hold} ticks");
    if lane == 10068 {
        assert!(peak >= 2);
    }
    Ok(())
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_director_reinforces_rockport_corridors() -> Result<(), Box<dyn std::error::Error>> {
    use rockport_runtime::pursuit_director::Decision;

    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let catalog = Catalog { entries: Vec::new() };
    let dt = nfsmw_vehicle::FIXED_DT;
    for (lane, civilian_goal, traffic, expected_arrivals) in [
        (10068, None, true, Some(3)),
        (10111, Some(360), false, Some(1)),
        (361, Some(10110), false, Some(1)),
        (3872, Some(3008), false, None),
    ] {
        let mut doc = Document::default();
        doc.project.world_profile = SceneKind::PursuitTestingGrounds.profile().into();
        doc.project.extra.insert(
            police_driving::FIELD.into(),
            serde_json::json!({
                "lane": lane, "speed_kmh": 34., "traffic": traffic, "initial_heat": 1,
                "units": ["COPMIDSIZE", "COPSUV", "COPGTO", "COPSPORT"],
                "civilian_target": civilian_goal.map(|goal| serde_json::json!({"vehicle": "TRAFTAXI", "goal": goal})),
            }),
        );
        let mut play = project::prepare(&root, &doc, &catalog)
            .map_err(|error| format!("lane {lane}: {error}"))?;
        let driver = &mut play.driver;
        driver.presentation_started();
        driver.request_reinforcement();
        assert_eq!(driver.pursuit_diagnostics().unwrap().decision, Decision::AtLimit);
        driver.force_heat_escalation();
        driver.force_heat_escalation();
        driver.request_reinforcement();
        let mut peak = 1;
        for tick in 0..(25. / dt).ceil() as usize {
            driver.step(DrivingInput::default(), dt);
            if tick % 8 == 0 {
                driver.update_visuals(dt * 8.);
                driver.headless_stream_poll();
            }
            let status = driver.pursuit_diagnostics().unwrap();
            assert_eq!(status.active + status.reserve, 4, "lane {lane}: {status:?}");
            peak = peak.max(status.active);
            if status.arrivals > 0 {
                assert!(tick as f32 * dt >= 5. - dt, "lane {lane}: early reinforcement");
            }
            if expected_arrivals.is_some_and(|count| status.arrivals >= count) {
                break;
            }
        }
        let status = driver.pursuit_diagnostics().unwrap();
        eprintln!("lane {lane}, target goal {civilian_goal:?}, traffic {traffic}: peak {peak}, {status:?}");
        if let Some(expected) = expected_arrivals {
            assert_eq!(status.arrivals, expected, "lane {lane}: {status:?}");
        }
        if status.arrivals == 0 {
            assert_eq!(status.decision, Decision::WaitingForPlacement);
            assert!(status.arrival_in.is_some());
        } else {
            assert!(peak >= 2);
            assert_eq!(driver.police_debug().nth(1).unwrap().unit, "COPSUV");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_police_pursue_a_driven_player() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut doc = Document::default();
    doc.project.world_profile = SceneKind::PursuitTestingGrounds.profile().into();
    let catalog = Catalog {
        entries: Vec::new(),
    };
    for units in POLICE.chunks(3) {
        let names: Vec<_> = units.iter().map(|unit| unit.name).collect();
        doc.project.extra.insert(
            police_driving::FIELD.into(),
            serde_json::json!({
                "lane": 10068,
                "speed_kmh": 12.,
                "units": names,
            }),
        );
        let mut play = project::prepare(&root, &doc, &catalog)?;
        let driver = &mut play.driver;
        let target_at_start = driver.vehicle.state.position;
        let starts: Vec<_> = driver.police_debug().map(|car| car.position).collect();
        let mut peak = vec![0.0_f32; starts.len()];
        let mut moved = peak.clone();
        let mut routed = vec![false; starts.len()];
        let mut target_travel = 0.0_f32;
        let mut nearest = f32::INFINITY;
        driver.presentation_started();
        for tick in 0..1100 {
            driver.step(
                DrivingInput {
                    throttle: if tick < 320 { 0.65 } else { 0. },
                    brake: if tick >= 320 && driver.vehicle.state.speed > 4. {
                        0.22
                    } else {
                        0.
                    },
                    ..Default::default()
                },
                nfsmw_vehicle::FIXED_DT,
            );
            target_travel =
                target_travel.max(driver.vehicle.state.position.distance(target_at_start));
            for (index, car) in driver.police_debug().enumerate() {
                assert!(car.position.is_finite() && car.speed_kmh.is_finite());
                routed[index] |= !car.route.is_empty();
                peak[index] = peak[index].max(car.speed_kmh);
                moved[index] = moved[index].max(car.position.distance(starts[index]));
                nearest = nearest.min(car.position.distance(driver.vehicle.state.position));
            }
            if tick % 8 == 0 {
                driver.update_visuals(nfsmw_vehicle::FIXED_DT * 8.);
                driver.headless_stream_poll();
            }
        }
        eprintln!("{names:?}: peak km/h {peak:?}, travel m {moved:?}, target {target_travel:.1} m, nearest {nearest:.1} m");
        assert!(target_travel > 6.);
        assert!(nearest < 12.);
        assert_eq!(driver.police_debug().count(), names.len());
        assert!(routed.into_iter().all(|value| value));
        assert!(peak.into_iter().all(|value| value > 8.));
        assert!(moved.into_iter().all(|value| value > 6.));
        nfsmw_render::validate_driving_frame(&driver.frame(), play.scene.meshes.len())?;
        driver.reset();
        for (car, start) in driver.police_debug().zip(starts) {
            assert!(car.position.distance(start) < 0.01);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_rockport_pursuit_corridors() -> Result<(), Box<dyn std::error::Error>> {
    use rockport_runtime::npc_motion::RouteFollower;
    use rockport_world::navigation::Network;

    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let network = Network::load_installed(&root)?;
    let dt = nfsmw_vehicle::FIXED_DT;
    let catalog = Catalog {
        entries: Vec::new(),
    };
    for (start, goal, initial_kmh, traffic) in [
        (10068, 6361, 300., false),
        (10111, 360, 48., false),
        (361, 10110, 48., false),
        (10068, 10070, 48., false),
        (3872, 3008, 45., false),
        (10068, 10070, 0., true),
    ] {
        let route = network
            .route_with_native_rules(start, goal, &Default::default())?
            .unwrap();
        let mut reference = RouteFollower::new(&network, &route).unwrap();
        let mut police_reference = reference.clone();
        let full_tunnel = matches!(start, 10111 | 361) || (goal == 10070 && !traffic);
        let mut doc = Document::default();
        doc.project.world_profile = SceneKind::PursuitTestingGrounds.profile().into();
        if traffic {
            doc.project.extra.insert(
                rockport_runtime::traffic_population::FIELD.into(),
                serde_json::json!({"density": 1.0}),
            );
        }
        doc.project.extra.insert(
            police_driving::FIELD.into(),
            serde_json::json!({
                "lane": start, "speed_kmh": initial_kmh, "units": ["COPSUV"], "traffic": traffic,
            }),
        );
        let mut play = project::prepare(&root, &doc, &catalog)
            .map_err(|error| format!("{start}->{goal}: {error}"))?;
        let driver = &mut play.driver;
        assert!((driver.vehicle.state.speed * 3.6 - initial_kmh).abs() < 0.1);
        let police_start = driver.police_debug().next().unwrap().position;
        let mut max_travel = 0.0_f32;
        let mut max_target_travel = 0.0_f32;
        let player_start = driver.vehicle.state.position;
        let mut traffic_peak = 0;
        let mut modes = std::collections::BTreeSet::new();
        let mut previous_mode = "";
        let mut rejoin_transitions = 0;
        let mut player_remaining = f32::INFINITY;
        let mut police_remaining = f32::INFINITY;
        let mut police_curvature = 0.0_f32;
        let mut police_lanes = std::collections::BTreeSet::new();
        driver.presentation_started();
        wait_for_road(driver, start)?;
        if traffic {
            for tick in 0..720 {
                driver.step(DrivingInput::default(), dt);
                if tick % 4 == 0 {
                    driver.update_visuals(dt * 4.);
                    driver.headless_stream_poll();
                }
                if tick % 20 == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
            }
        }
        let ticks = if start == 3872 {
            6000
        } else if full_tunnel {
            4100
        } else {
            1800
        };
        for tick in 0..ticks {
            let state = driver.vehicle.state;
            let aim = reference.target(state.position, state.speed, 2.3);
            let forward = nfsmw_vehicle::forward(state.yaw);
            let bearing = (aim.point - state.position).with_y(0.).normalize_or_zero();
            let error = forward.cross(bearing).y.atan2(forward.dot(bearing));
            let limit = (5.5 / aim.curvature.max(0.012))
                .sqrt()
                .min(19.)
                .min((6. * (aim.remaining - 3.).max(0.)).sqrt());
            driver.step(
                DrivingInput {
                    steering: (error * 1.45).clamp(-1., 1.),
                    throttle: ((limit - state.speed) * 0.16).clamp(0.001, 0.85),
                    brake: ((state.speed - limit) * 0.15).clamp(0., 0.9),
                    shift_delta: if state.engine_rpm > 7100. {
                        1
                    } else if state.engine_rpm < 1900. && state.gear > 1 {
                        -1
                    } else {
                        0
                    },
                    ..Default::default()
                },
                dt,
            );
            let car = driver.police_debug().next().unwrap();
            assert!(car.position.is_finite() && car.prediction.iter().all(|p| p.is_finite()));
            assert!(driver.vehicle.state.velocity.y > -50. && car.position.y > police_start.y - 150.,
                "corridor {start}->{goal} lost road support at tick {tick}, player {:?} police {:?}",
                driver.vehicle.state.position, car.position);
            max_travel = max_travel.max(car.position.distance(police_start));
            max_target_travel =
                max_target_travel.max(driver.vehicle.state.position.distance(player_start));
            modes.insert(car.mode);
            if previous_mode == "Rejoining road" && car.mode == "Pursuing" {
                rejoin_transitions += 1;
                if rejoin_transitions == 1 {
                    eprintln!(
                        "{start}->{goal} tick {tick}: {previous_mode} -> {} at {:.1} km/h on lane {:?}",
                        car.mode, car.speed_kmh, car.aim.map(|aim| aim.lane)
                    );
                }
            }
            previous_mode = car.mode;
            if tick % 4 == 0 {
                if aim.offset < 7. {
                    player_remaining = player_remaining.min(aim.remaining);
                }
                let police_aim = police_reference.target(car.position, car.speed_kmh / 3.6, 3.);
                if police_aim.offset < 7. {
                    police_remaining = police_remaining.min(police_aim.remaining);
                    police_curvature = police_curvature.max(police_aim.curvature);
                    police_lanes.insert(police_aim.lane);
                }
                driver.update_visuals(dt * 4.);
                wait_for_road(driver, start)?;
                traffic_peak = traffic_peak.max(driver.traffic_population().active);
            }
        }
        eprintln!("{start}->{goal} at {initial_kmh} km/h: police traveled {max_travel:.1} m from start, player {max_target_travel:.1} m, traffic peak {traffic_peak}, {modes:?}, endpoint remaining police/player {police_remaining:.0}/{player_remaining:.0} m");
        assert!(
            max_travel > 10. && max_target_travel > 10.,
            "corridor {start}->{goal}"
        );
        assert!(modes.contains("Pursuing"), "corridor {start}->{goal}");
        if start == 3872 {
            eprintln!("City chase returned directly from road rejoining {rejoin_transitions} times");
            eprintln!(
                "City chase used {} reference lanes with peak curvature {police_curvature:.3} 1/m",
                police_lanes.len()
            );
            assert!(police_lanes.len() >= 4 && police_curvature > 0.03);
        }
        if full_tunnel {
            assert!(
                police_remaining < 12. && player_remaining < 6.,
                "tunnel {start}->{goal}"
            );
        }
        if traffic {
            assert!(traffic_peak >= 6 && modes.contains("Yielding"));
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_police_recovers_after_player_contact() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut doc = Document::default();
    doc.project.world_profile = SceneKind::PursuitTestingGrounds.profile().into();
    doc.project.extra.insert(
        police_driving::FIELD.into(),
        serde_json::json!({
            "lane": 10068,
            "speed_kmh": 12.,
            "units": ["COPSUV"],
            "civilian_target": {"vehicle": "TRAFTAXI", "goal": 10070},
        }),
    );
    let mut play = project::prepare(
        &root,
        &doc,
        &Catalog {
            entries: Vec::new(),
        },
    )?;
    let drive = &mut play.driver;
    let dt = nfsmw_vehicle::FIXED_DT;
    let mut hit = None;
    let mut recovered = None;
    let target_start = drive.traffic_decisions().next().unwrap().position;
    drive.vehicle.scenario_initial_speed(18.)?;
    for tick in 0..1200 {
        drive.step(
            DrivingInput {
                throttle: if hit.is_none() { 0.1 } else { 0.001 },
                brake: if hit.is_some() { 0.8 } else { 0. },
                ..Default::default()
            },
            dt,
        );
        let car = drive.police_debug().next().unwrap();
        assert!(car.position.is_finite());
        if car.collided
            && drive.vehicle.telemetry.collided
            && car.position.distance(drive.vehicle.state.position) < 7.
        {
            hit.get_or_insert((tick, car.position));
        }
        if let Some((hit_tick, at_hit)) = hit {
            if tick > hit_tick + 20
                && !car.collided
                && car.mode == "Pursuing"
                && car.position.distance(at_hit) > 8.
                && car.speed_kmh > 10.
            {
                recovered = Some(tick);
                break;
            }
        }
    }
    let target = drive.traffic_decisions().next().unwrap().position;
    eprintln!(
        "SUV contact {hit:?}, resumption tick {recovered:?}, target movement {:.1} m",
        target.distance(target_start)
    );
    assert!(target.distance(target_start) > 5.);
    assert!(hit.is_some() && recovered.is_some());
    Ok(())
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_coordination_assigns_and_tracks_tactical_goals(
) -> Result<(), Box<dyn std::error::Error>> {
    use rockport_runtime::police_coordination::{Role, Tactic};

    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let catalog = Catalog { entries: vec![] };
    let dt = nfsmw_vehicle::FIXED_DT;
    let network = rockport_world::navigation::Network::load_installed(&root)?;
    let origin = glam::Vec3::from(network.lane(10068).unwrap().points[0]);
    let side_lane = network
        .lanes_with_bounds()
        .filter(|(lane, _, _)| {
            network.native_adjacent_lane_offsets(lane.id).is_some()
                && lane
                    .points
                    .windows(2)
                    .map(|pair| glam::Vec3::from(pair[0]).distance(pair[1].into()))
                    .sum::<f32>()
                    > 72.
        })
        .min_by(|(a, _, _), (b, _, _)| {
            let distance = |lane: &rockport_world::navigation::Lane| {
                origin.distance_squared(lane.points[0].into())
            };
            distance(a).total_cmp(&distance(b))
        })
        .expect("authored multilane road")
        .0
        .id;
    for (lane, speed, heat, density, tactic) in [
        (10068, 48., None, 0., Tactic::Intercept),
        (10068, 55., Some(2), 0.85, Tactic::Intercept),
        (10111, 35., Some(1), 0.3, Tactic::Auto),
        (361, 65., Some(3), 0.6, Tactic::Auto),
        (10068, 60., Some(4), 0.5, Tactic::Auto),
        (10068, 72., Some(5), 1., Tactic::Auto),
        (side_lane, 40., None, 0., Tactic::Flank),
        (side_lane, 35., None, 0., Tactic::Contain),
    ] {
        let mut doc = Document::default();
        doc.project.world_profile = SceneKind::PursuitTestingGrounds.profile().into();
        doc.project.extra.insert(
            police_driving::FIELD.into(),
            serde_json::json!({
                "lane": lane, "speed_kmh": speed, "traffic": density > 0., "initial_heat": heat,
                "tactic": tactic, "units": ["COPMIDSIZE", "COPSUV", "COPGTO"],
            }),
        );
        doc.project.extra.insert(
            rockport_runtime::traffic_population::FIELD.into(),
            serde_json::json!({
                "enabled": density > 0., "density": density,
            }),
        );
        let mut play =
            project::prepare(&root, &doc, &catalog).map_err(|e| format!("lane {lane}: {e}"))?;
        let driver = &mut play.driver;
        driver.presentation_started();
        let mut lead_ticks = 0;
        let mut contain_ticks = 0;
        let mut side_ticks = 0;
        let mut recover_ticks = 0;
        let mut peak_units = 0;
        let mut resident_traffic = 0;
        for tick in 0..(8. / dt).ceil() as usize {
            driver.step(
                DrivingInput {
                    throttle: 0.25,
                    ..Default::default()
                },
                dt,
            );
            if tick % 8 == 0 {
                driver.update_visuals(dt * 8.);
                driver.headless_stream_poll();
            }
            let mut lead = 0;
            let mut contact = 0;
            peak_units = peak_units.max(driver.police_debug().count());
            resident_traffic = resident_traffic.max(driver.traffic_decisions().count());
            for car in driver.police_debug() {
                let order = car.assignment;
                assert!(car.position.is_finite() && car.speed_kmh.is_finite());
                assert!(order.point.is_none_or(|point| point.is_finite()));
                lead += usize::from(order.role == Role::Lead);
                contain_ticks += usize::from(order.tactic == Tactic::Contain);
                contact += usize::from(order.role == Role::Contact);
                side_ticks += usize::from(matches!(order.role, Role::Left | Role::Right));
                recover_ticks += usize::from(order.role == Role::Recover);
                if order.role == Role::Lead {
                    assert!(order.point.is_some() && order.transitions > 0);
                }
            }
            assert!(lead <= 1 && contact <= 1);
            lead_ticks += lead;
        }
        eprintln!("lane {lane}, initial {speed} km/h, Heat {heat:?}, density {density}: {lead_ticks} lead, {side_ticks} side, {recover_ticks} recovery ticks, {peak_units} police, {resident_traffic} traffic");
        if tactic == Tactic::Intercept {
            assert!(
                lead_ticks > 0,
                "lane {lane}, Heat {heat:?} never formed an intercept"
            );
        }
        if matches!(tactic, Tactic::Flank | Tactic::Contain) {
            assert!(side_ticks > 0, "lane {lane} did not assign {tactic:?}");
        }
        if heat == Some(1) {
            // 0x4437c5 accepts a nonempty group below the Heat 1 speed
            // threshold. Its sole member receives the forward circle slot.
            assert_eq!(peak_units, 1);
            assert!(contain_ticks > 0 && lead_ticks > 0);
        }
        driver.reset();
        assert!(driver
            .police_debug()
            .all(|car| car.assignment.transitions == 0));
    }
    Ok(())
}
