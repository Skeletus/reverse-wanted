use nfsmw_render::{Driver, DrivingInput};
use rockport_assets::{catalog::Catalog, vehicles::CIVILIAN};
use rockport_document::{Document, SceneKind};
use rockport_runtime::{project, traffic_grounds};

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_automatic_traffic_streaming() -> Result<(), Box<dyn std::error::Error>> {
    use rockport_runtime::npc_motion::RouteFollower;
    use rockport_runtime::traffic_population::FIELD;
    use rockport_world::navigation::Network;

    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let network = Network::load_installed(&root)?;
    let mut document = Document::default();
    document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
    document.add_layer("Main");
    let catalog = Catalog { entries: Vec::new() };
    document.project.extra.insert(FIELD.into(), serde_json::json!({"enabled": false}));
    let mut disabled = project::prepare(&root, &document, &catalog)?;
    disabled.driver.headless_stream_poll();
    assert_eq!(disabled.driver.traffic_population().capacity, 0);
    drop(disabled);

    document.project.extra.insert(FIELD.into(), serde_json::json!({"density": 1.0}));
    let mut prepared = project::prepare(&root, &document, &catalog)?;
    let driver = &mut prepared.driver;
    driver.presentation_started();
    assert_eq!(driver.traffic_models().filter(|model| model.available).count(), 20);
    let mut peak = 0;
    let mut traveled = 0.;
    for (start, goal, speed) in [
        (10068, 6361, 300. / 3.6),
        (3872, 3008, 27.),
        (10111, 360, 33.),
        (10068, 10070, 22.),
    ] {
        let route = network.route_with_native_rules(start, goal, &Default::default())?.unwrap();
        let follower = RouteFollower::new(&network, &route).unwrap();
        let mut along = 0.;
        let mut tick = 0;
        let mut nearby_peak = 0;
        let mut route_peak = 0;
        let mut nearest = f32::INFINITY;
        let mut integration_drift = 0.0_f32;
        let mut regions = std::collections::BTreeSet::new();
        let mut histories = std::collections::HashMap::new();
        let mut windows = 0;
        let mut reversals = 0;
        let mut flagged = std::collections::HashSet::new();
        let mut recovering = 0;
        let mut steer_delta = 0_f32;
        while let Some((position, yaw)) = follower.spawn_at(along) {
            let warming = start == 10111 && tick < 2400;
            let current_speed = if warming { 0. } else { speed };
            let reference = position + glam::Vec3::Y;
            driver.vehicle.state.position = reference;
            driver.vehicle.state.yaw = yaw;
            driver.vehicle.state.speed = current_speed;
            driver.vehicle.state.velocity = nfsmw_vehicle::forward(yaw) * current_speed;
            driver.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
            if tick % 4 == 0 {
                // The route fixture owns the observer pose. Native BMW integration
                // can restore its persistent body between the reference and the poll.
                integration_drift = integration_drift.max(driver.vehicle.state.position.distance(reference));
                driver.vehicle.state.position = reference;
                driver.vehicle.state.yaw = yaw;
                driver.vehicle.state.speed = current_speed;
                driver.vehicle.state.velocity = nfsmw_vehicle::forward(yaw) * current_speed;
                driver.update_visuals(nfsmw_vehicle::FIXED_DT * 4.);
                driver.headless_stream_poll();
                let stats = driver.traffic_population();
                if let Some(region) = driver.traffic_region() {
                    regions.insert(region.to_owned());
                }
                assert!(stats.active <= stats.capacity);
                assert_eq!(stats.spawned - stats.retired, stats.active as u64);
                assert_eq!(stats.active, driver.traffic_decisions().count());
                let frame = driver.frame();
                nfsmw_render::validate_driving_frame(&frame, prepared.scene.meshes.len())?;
                assert_eq!(frame.civilian_lights.len(), stats.active);
                for ((_, lights), car) in frame.civilian_lights.iter().zip(driver.traffic_decisions()) {
                    assert_eq!(lights.reverse, car.state.gear < 0);
                }
                peak = peak.max(stats.active);
                let mut nearby = 0;
                let mut on_route = 0;
                for car in driver.traffic_decisions() {
                    // Track the same spawn through retirement and pool reuse.
                    let history = histories.entry(car.vehicle_id)
                        .or_insert_with(std::collections::VecDeque::<(glam::Vec3, f32, bool)>::new);
                    recovering += usize::from(car.recovering);
                    if let Some(&(_, steering, false)) = history.back() {
                        if !car.incident && !car.recovering {
                            steer_delta = steer_delta.max((car.state.steering_angle - steering).abs());
                        }
                    }
                    if history.len() == 60 {
                        let (forward, _, incident) = history.pop_front().unwrap();
                        if !incident && !car.incident && !history.iter().any(|s| s.2) {
                            windows += 1;
                            reversals += usize::from(forward.dot(car.forward) < -0.5);
                            if forward.dot(car.forward) < -0.5 && flagged.insert(car.vehicle_id) {
                                eprintln!("m79-turn,tick={tick},id={},speed={},position={:?},forward={:?},target={:?}",
                                    car.vehicle_id, car.state.speed, car.position, car.forward, car.target);
                            }
                        }
                    }
                    history.push_back((car.forward, car.state.steering_angle, car.incident));
                    let distance = car.position.distance(position);
                    nearest = nearest.min(distance);
                    if distance < 150. {
                        nearby += 1;
                        on_route += usize::from(car.target.is_some_and(|target| {
                            route.lanes.iter().any(|lane| lane / 2 == target.lane / 2)
                        }));
                    }
                }
                nearby_peak = nearby_peak.max(nearby);
                route_peak = route_peak.max(on_route);
            }
            along += current_speed * nfsmw_vehicle::FIXED_DT;
            if warming && tick < 240 && tick % 4 == 0 {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            if tick % 30 == 0 {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            tick += 1;
            assert!(tick < 100_000, "streaming stalled at {along} m");
        }
        eprintln!("m79,{start},{goal},windows_2s={windows},heading_over120={reversals},recovery_samples={recovering},max_steer_delta_rad={steer_delta:.4}");
        traveled += along;
        eprintln!("{start}->{goal}: {along:.0} m, peak nearby {nearby_peak}, peak on route {route_peak}, {:?}",
            driver.traffic_population());
        eprintln!("closest {nearest:.1} m, profiles {regions:?}, max BMW integration drift {integration_drift:.1} m");
        if start == 10068 || start == 3872 || start == 10111 {
            assert!(route_peak > 0, "no automatic traffic on {start}->{goal}");
        }
    }
    let stats = driver.traffic_population();
    let models: Vec<_> = driver.traffic_models().collect();
    eprintln!("model counts {models:?}");
    assert!(models.iter().filter(|model| model.spawned > 0).count() >= 6);
    assert!(models.iter().any(|model| model.name.starts_with("SEMI") && model.spawned > 0));
    assert_eq!(models.iter().map(|model| model.spawned).sum::<u64>(), stats.spawned);
    assert_eq!(stats.reasons.iter().sum::<u64>(), stats.rejected);
    eprintln!("traffic sweep {traveled:.0} m, peak {peak}, {stats:?}");
    assert!(peak >= 5 && stats.spawned > 12 && stats.retired > 0);
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_civilian_routes() -> Result<(), Box<dyn std::error::Error>> {
    validate_civilian_routes(
        &[
            ("TRAFTAXI", 10068, 10070),
            ("TRAFMINIVAN", 10111, 360),
            ("SEMI", 10118, 10068),
            ("TRAF4DSEDA", 3872, 6361),
        ],
        72000,
    )
}

#[test]
#[ignore = "extended Rockport stress route, requires NFS_MW_ROOT"]
fn installed_civilian_city_stress() -> Result<(), Box<dyn std::error::Error>> {
    validate_civilian_routes(&[("TRAF4DSEDA", 3872, 3008)], 72000)
}

#[test]
#[ignore = "routing the entire powered catalog requires NFS_MW_ROOT"]
fn installed_all_powered_civilians_drive() -> Result<(), Box<dyn std::error::Error>> {
    let mut routes: Vec<_> = CIVILIAN
        .iter()
        .filter(|row| row.role == rockport_assets::vehicles::Role::Powered)
        .map(|row| (row.name, 10068, 10070))
        .collect();
    routes.sort_unstable();
    validate_civilian_routes(&routes, 14400)
}

fn validate_civilian_routes(
    routes: &[(&str, u32, u32)],
    max_ticks: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = Document::default();
    document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
    document.add_layer("Main");
    let catalog = Catalog {
        entries: Vec::new(),
    };
    for &(name, start, goal) in routes {
        document
            .project
            .extra
            .insert(traffic_grounds::TARGET_FIELD.into(), name.into());
        document.project.extra.insert(
            traffic_grounds::DRIVE_FIELD.into(),
            serde_json::json!({ "start": start, "goal": goal, "autonomous": false }),
        );
        let mut prepared = project::prepare(&root, &document, &catalog)?;
        nfsmw_render::validate_scene_options(&prepared.scene, &Default::default())?;
        let driver = &mut prepared.driver;
        let spawn = driver.vehicle.state.position;
        for tick in 0..max_ticks {
            driver.headless_stream_poll();
            if tick == 360 {
                assert!(
                    driver.vehicle.state.position.distance(spawn) > 0.1,
                    "{name} manual {}",
                    driver.telemetry()
                );
                driver.set_civilian_autonomy(true);
            }
            driver.step(
                DrivingInput {
                    throttle: 1.,
                    ..Default::default()
                },
                nfsmw_vehicle::FIXED_DT,
            );
            if driver.vehicle.state.speed.abs() < 0.3
                && driver
                    .civilian_target()
                    .is_some_and(|target| target.remaining < 3. && target.offset < 3.)
            {
                break;
            }
            if tick % 30 == 0 {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        }
        eprintln!(
            "{name} {start}→{goal} {:?} {}",
            driver.civilian_target(),
            driver.telemetry()
        );
        assert!(
            driver.vehicle.state.speed.abs() < 0.3
                && driver
                    .civilian_target()
                    .is_some_and(|target| target.remaining < 3. && target.offset < 3.),
            "{name} {start}→{goal}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_catalog_and_parked_collision_lane() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let grounds = traffic_grounds::preview(&root)?;
    assert!(grounds.unavailable.is_empty(), "{:?}", grounds.unavailable);
    assert_eq!(grounds.displays.len(), CIVILIAN.len());
    nfsmw_render::validate_scene_options(&grounds.scene, &Default::default())?;
    let mut document = Document::default();
    document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
    document.add_layer("Main");
    let catalog = Catalog {
        entries: Vec::new(),
    };
    let collision_keys: std::collections::BTreeMap<_, _> = grounds
        .displays
        .iter()
        .map(|row| (row.definition.collection, row.profile.collision_key))
        .collect();
    let mut missed = Vec::new();
    for row in grounds.displays {
        assert!(row.dimensions.iter().all(|value| *value > 0.));
        let name = row.definition.name;
        assert!(
            row.parked_collision,
            "{name}: parked collision geometry unavailable"
        );
        let _ = row.profile.drivetrain()?;
        let towed = row.profile.towed_collection.map(|key| collision_keys[&key]);
        document
            .project
            .extra
            .insert(traffic_grounds::TARGET_FIELD.into(), name.into());
        let mut prepared = project::prepare(&root, &document, &catalog)?;
        nfsmw_render::validate_scene_options(&prepared.scene, &Default::default())?;
        let hit = (0..840).any(|_| {
            prepared.driver.step(
                DrivingInput {
                    throttle: 1.,
                    ..Default::default()
                },
                nfsmw_vehicle::FIXED_DT,
            );
            prepared
                .driver
                .vehicle
                .static_contacts()
                .iter()
                .any(|contact| {
                    (contact.resource == row.profile.collision_key
                        || Some(contact.resource) == towed)
                        && contact.triangle_id & 0x8000_0000 != 0
                        && contact.normal.z > 0.1
                        && contact.normal_impulse > 0.
                })
        });
        if !hit {
            missed.push(name);
            continue;
        }
        eprintln!(
            "{name} · {} collision parts · frontal contact",
            row.collision_parts
        );
    }
    assert!(
        missed.is_empty(),
        "Parked targets without a frontal impact {missed:?}"
    );
    eprintln!(
        "Validated all {} displays and parked targets",
        CIVILIAN.len()
    );
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_traffic_follows_and_brakes_for_bmw() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = Document::default();
    document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
    document.add_layer("Main");
    document.project.extra.insert(traffic_grounds::SCENARIO_FIELD.into(), serde_json::json!([
        { "vehicle": "TRAFTAXI", "start": 10068, "goal": 10070 },
        { "vehicle": "TRAF4DSEDA", "start": 10068, "goal": 10070, "offset": 24. }
    ]));
    let catalog = Catalog { entries: Vec::new() };
    let mut prepared = project::prepare(&root, &document, &catalog)?;
    nfsmw_render::validate_scene_options(&prepared.scene, &Default::default())?;
    let initial: Vec<_> = prepared.driver.traffic_decisions().collect();
    assert_eq!(initial.len(), 2);
    let direction = (initial[1].position - initial[0].position).normalize();
    document.project.extra.get_mut(traffic_grounds::SCENARIO_FIELD).unwrap()[1]["offset"] =
        serde_json::json!(9.);
    let mut following = project::prepare(&root, &document, &catalog)?;
    for _ in 0..180 {
        following.driver.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
    }
    let follower = following.driver.traffic_decisions().next().unwrap();
    assert!(follower.lead.is_some(), "rear civilian should follow the lead civilian");
    assert!(follower.position.distance(initial[0].position) > 1.);
    document.project.extra.get_mut(traffic_grounds::SCENARIO_FIELD).unwrap()[1]["offset"] =
        serde_json::json!(24.);
    let position = initial[0].position + direction * 10.;
    let mut spawn = rockport_document::Entity::new("Stopped BMW");
    spawn.components.insert(
        rockport_document::SPAWN.into(),
        rockport_document::Component::new(serde_json::json!({
            "position": position.to_array(), "yaw": (-direction.x).atan2(-direction.z)
        })),
    );
    document.layers.values_mut().next().unwrap().entities.push(spawn);
    prepared = project::prepare(&root, &document, &catalog)?;
    let driver = &mut prepared.driver;
    for _ in 0..600 {
        driver.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
    }
    let after: Vec<_> = driver.traffic_decisions().collect();
    assert!(after[0].lead.is_some(), "rear civilian should detect the stopped BMW: {initial:?} -> {after:?}; BMW {:?}", driver.vehicle.state.position);
    assert!(after[0].position.distance(driver.vehicle.state.position) > 3.);
    assert!(after[0].position.distance(initial[0].position) > 1.);
    assert!(after[1].position.distance(initial[1].position) > 10.);
    document.layers.values_mut().next().unwrap().entities.clear();
    let cars = document.project.extra.get_mut(traffic_grounds::SCENARIO_FIELD).unwrap();
    cars[1]["offset"] = serde_json::json!(10.);
    cars[1]["stationary"] = serde_json::json!(true);
    let mut blocked = project::prepare(&root, &document, &catalog)?;
    let blocker = blocked.driver.traffic_decisions().nth(1).unwrap().position;
    let simulation_start = std::time::Instant::now();
    for _ in 0..600 {
        blocked.driver.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
    }
    eprintln!(
        "blocked-lane fixture: 600 ticks, {:.2} ms wall time, {:.2} simulated seconds",
        simulation_start.elapsed().as_secs_f64() * 1_000.,
        600. * f64::from(nfsmw_vehicle::FIXED_DT)
    );
    let mut decisions = blocked.driver.traffic_decisions();
    let queue = decisions.next().unwrap();
    assert_eq!(decisions.next().unwrap().position, blocker);
    assert!(queue.lead.is_some());
    assert!(queue.position.distance(blocker) > 3.);
    assert!(queue.target_speed < 2.);
    document.project.extra.get_mut(traffic_grounds::SCENARIO_FIELD).unwrap()[1]["offset"] =
        serde_json::json!(24.);
    let mut crossing = project::prepare(&root, &document, &catalog)?;
    let car = crossing.driver.traffic_decisions().next().unwrap();
    let side = car.forward.cross(glam::Vec3::Y);
    let crossing_direction = -side;
    crossing.driver.vehicle.state.position = car.position + car.forward * 6. + side * 4.;
    crossing.driver.vehicle.state.yaw = (-crossing_direction.x).atan2(-crossing_direction.z);
    crossing.driver.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
    let decision = crossing.driver.traffic_decisions().next().unwrap();
    assert!(decision.yielding, "{decision:?}");
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn benchmark_dense_traffic() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let catalog = Catalog { entries: Vec::new() };
    use rockport_runtime::npc_motion::RouteFollower;
    use rockport_world::navigation::{Network, Route};
    let network = Network::load_installed(&root)?;
    let mut document = Document::default();
    document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
    document.add_layer("Main");
    let seed = serde_json::json!({ "vehicle": "TRAFTAXI", "start": 10068, "goal": 10070 });
    document.project.extra.insert(traffic_grounds::SCENARIO_FIELD.into(), serde_json::json!([seed.clone()]));
    let anchor = project::prepare(&root, &document, &catalog)?;
    let first = anchor.driver.traffic_decisions().next().unwrap().position;
    let mut points = vec![first, anchor.driver.vehicle.state.position];
    let mut cars = vec![seed];
    let mut lanes: Vec<_> = network.lanes_with_bounds().collect();
    lanes.sort_by(|(_, a, b), (_, c, d)| {
        first.distance_squared(first.clamp(*a, *b)).total_cmp(&first.distance_squared(first.clamp(*c, *d)))
    });
    'lanes: for (lane, min, max) in lanes {
        if first.distance_squared(first.clamp(min, max)) > 600. * 600. {
            break;
        }
        let Some(route) = RouteFollower::new(&network, &Route { lanes: vec![lane.id], cost: 0. }) else { continue };
        for offset in (0..500).step_by(6) {
            let Some((point, _)) = route.spawn_at(offset as f32) else { break };
            if points.iter().any(|other| other.distance(point) < 5.5)
                || anchor.driver.world.ground_height(point, 2., 3.).is_none()
            {
                continue;
            }
            points.push(point);
            cars.push(serde_json::json!({
                "vehicle": "TRAFTAXI", "start": lane.id, "goal": lane.id, "offset": offset,
            }));
            if cars.len() == 64 { break 'lanes; }
        }
    }
    drop(anchor);
    assert_eq!(cars.len(), 64, "resident fixture capacity");
    for count in [16, 32, 64] {
        document.project.extra.insert(traffic_grounds::SCENARIO_FIELD.into(), serde_json::json!(cars[..count]));
        let load = std::time::Instant::now();
        let mut prepared = project::prepare(&root, &document, &catalog)?;
        let load_seconds = load.elapsed().as_secs_f64();
        assert_eq!(prepared.driver.traffic_decisions().count(), count);
        let mut ticks = Vec::with_capacity(1200);
        for _ in 0..1200 {
            let start = std::time::Instant::now();
            prepared.driver.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
            ticks.push(start.elapsed().as_secs_f64() * 1000.);
        }
        let total: f64 = ticks.iter().sum();
        ticks.sort_by(f64::total_cmp);
        eprintln!(
            "{count} NPCs: load {load_seconds:.3} s, 1200 ticks {total:.2} ms, p50/p95/p99 {:.3}/{:.3}/{:.3} ms",
            ticks[599], ticks[1139], ticks[1187],
        );
        assert!(prepared.driver.traffic_decisions().all(|car| car.position.is_finite()));
    }
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_vehicle_impacts_at_300_kmh() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let catalog = Catalog { entries: Vec::new() };
    for (vehicle, heading, speed) in [
        ("TRAFTAXI", 0., 300.),
        ("TRAFGARB", 0., 300.),
        ("SEMIA", 180., 300.),
        ("SEMILOG", 90., 150.),
        ("TRAF4DSEDA", 90., 150.),
    ] {
        let mut document = Document::default();
        document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
        document.add_layer("Main");
        document.project.extra.insert(traffic_grounds::SCENARIO_SPEED_FIELD.into(), serde_json::json!(speed));
        document.project.extra.insert(traffic_grounds::SCENARIO_FIELD.into(), serde_json::json!([
            { "vehicle": vehicle, "start": 10068, "goal": 10070, "stationary": true,
              "heading_degrees": heading }
        ]));
        let mut prepared = project::prepare(&root, &document, &catalog)?;
        let driver = &mut prepared.driver;
        assert!((driver.vehicle.state.velocity.length() * 3.6 - speed).abs() < 0.01);
        let start = driver.traffic_decisions().next().unwrap().position;
        let mut contact_speed = None;
        let mut displacement: f32 = 0.;
        let mut minimum_up: f32 = 1.;
        let mut lift: f32 = 0.;
        for _ in 0..120 {
            let incoming = driver.vehicle.state.velocity.length() * 3.6;
            driver.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
            let target = driver.traffic_decisions().next().unwrap();
            if target.incident {
                contact_speed.get_or_insert(incoming);
            }
            displacement = displacement.max(target.position.distance(start));
            minimum_up = minimum_up.min(target.state.pitch.cos() * target.state.roll.cos());
            lift = lift.max(target.position.y - start.y);
            assert!(driver.vehicle.state.velocity.is_finite() && target.position.is_finite());
            if let Some(road) = driver.world.ground_height(target.position, 1., 6.) {
                assert!(target.position.y >= road - 0.2, "{vehicle} chassis below road: {:?}", target.position);
            }
        }
        eprintln!("{vehicle}, {speed} km/h launch, {heading} degrees: incoming={contact_speed:?} km/h, displacement={displacement:.3} m, minimum up={minimum_up:.3}, lift={lift:.3} m");
        assert!(contact_speed.is_some_and(|incoming| incoming > speed * 0.9) && displacement > 0.1, "{vehicle}");
        if vehicle == "SEMILOG" {
            assert!(lift < 0.5 && minimum_up > 0.9, "side impact launched the log truck");
        }
        if vehicle == "TRAF4DSEDA" {
            assert!(minimum_up < 0. && lift > 0.5, "side impact should lift and roll the sedan");
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_civilian_chain_and_secondary_wall_impact() -> Result<(), Box<dyn std::error::Error>> {
    use glam::Vec3;
    use nfsmw_vehicle::{CollisionWorld, Triangle};
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = Document::default();
    document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
    document.add_layer("Main");
    let cars: Vec<_> = [0., 8., 16.].into_iter().map(|offset| serde_json::json!({
        "vehicle": "TRAFTAXI", "start": 10068, "goal": 10070, "offset": offset, "stationary": true,
        "speed_kmh": if offset == 0. { 180. } else { 0. }
    })).collect();
    document.project.extra.insert(traffic_grounds::SCENARIO_FIELD.into(), serde_json::json!(cars));
    let catalog = Catalog { entries: Vec::new() };
    let mut prepared = project::prepare(&root, &document, &catalog)?;
    let driver = &mut prepared.driver;
    let start: Vec<_> = driver.traffic_decisions().collect();
    let ahead = start[0].forward;
    let side = ahead.cross(Vec3::Y);
    let ground = driver.world.ground_height(start[0].position, 4., 4.).unwrap();
    let origin = Vec3::new(start[0].position.x, ground, start[0].position.z);
    let [a, b, c, d] = [
        origin - side * 40. - ahead * 40., origin + side * 40. - ahead * 40.,
        origin + side * 40. + ahead * 40., origin - side * 40. + ahead * 40.,
    ];
    let wall = start[2].position + ahead * 6.;
    let l = wall - side * 20. - Vec3::Y * 4.;
    let r = wall + side * 20. - Vec3::Y * 4.;
    let top = Vec3::Y * 10.;
    let floor = [Triangle::new(a, c, b), Triangle::new(a, d, c)];
    driver.world = CollisionWorld::new(floor.to_vec())?;
    driver.world.set_static_geometry(floor.into_iter().chain([
        Triangle::new(l, r, r + top), Triangle::new(l, r + top, l + top),
    ]).enumerate().map(|(id, triangle)| nfsmw_vehicle::static_collision::CollisionTriangle {
        triangle, owner: None, sector: 0, resource: 0, triangle_id: id as u32, material: 0,
    }).collect())?;
    let mut loader = rockport_assets::sector::SectorLoader::new(&root)?;
    let mut source = loader.load_prop_registrations(154)?.into_iter()
        .find(|source| source.collision_key == rockport_assets::destruction::CRASH_BARREL_COLLISION)
        .ok_or("original crash barrel absent")?;
    let prop_id = source.identity.registration_offset as u64;
    let prop_center = start[2].position + ahead * 3.5;
    source.original_pose = glam::Mat4::from_translation(prop_center - source.local_center);
    driver.props.sync([source], 0.);
    driver.props.take_render_updates();
    let mut release_tick = None;
    let mut release_count = 0;
    let mut fragments = 0;
    let tick = nfsmw_vehicle::FIXED_DT;
    let mut first_hit = [None; 3];
    let mut wall_hit = None;
    for i in 0..360 {
        driver.step(DrivingInput::default(), tick);
        for hit in &driver.props.last_report.impacts {
            if hit.id == prop_id && hit.released {
                release_count += 1;
                release_tick.get_or_insert(i);
            }
        }
        fragments += driver.props.take_render_updates().iter()
            .filter(|update| matches!(update, nfsmw_render::SceneUpdate::Load { .. }))
            .count();
        for (idx, car) in driver.traffic_decisions().enumerate() {
            assert!(car.state.velocity.is_finite() && car.state.angular_velocity.is_finite());
            if car.incident && car.state.velocity.length() > 1. {
                first_hit[idx].get_or_insert(i);
            }
            if idx == 2 && car.obstacle.is_some() {
                wall_hit.get_or_insert(i);
            }
        }
    }
    eprintln!("chain activation ticks {first_hit:?}, last car secondary wall tick {wall_hit:?}");
    assert!(first_hit[1] < first_hit[2] && first_hit[1].is_some());
    assert!(wall_hit.is_some() && wall_hit > first_hit[2]);
    eprintln!("civilian released original barrel on tick {release_tick:?}, fragment uploads {fragments}");
    assert_eq!(release_count, 1);
    assert_eq!(fragments, 2);
    assert!(release_tick.is_some() && release_tick >= first_hit[2] && release_tick <= wall_hit);
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_bmw_pushes_stopped_taxi_under_throttle() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = Document::default();
    document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
    document.add_layer("Main");
    document.project.extra.insert(traffic_grounds::SCENARIO_FIELD.into(), serde_json::json!([
        { "vehicle": "TRAFTAXI", "start": 10068, "goal": 10070, "stationary": true }
    ]));
    let mut prepared = project::prepare(&root, &document, &Catalog { entries: Vec::new() })?;
    let driver = &mut prepared.driver;
    let target = driver.traffic_decisions().next().unwrap();
    let start = target.position;
    let forward = target.forward;
    let mut approach = start + forward * 5.25;
    approach.y = driver.world.ground_height(approach, 4., 4.).unwrap();
    driver.vehicle.diagnostic_place_native(approach, target.state.yaw + std::f32::consts::PI)?;
    driver.vehicle.diagnostic_initial_motion(-forward * 5., glam::Vec3::ZERO)?;
    for _ in 0..240 {
        driver.step(DrivingInput { throttle: 1., ..Default::default() }, nfsmw_vehicle::FIXED_DT);
    }
    let travel = (start - driver.traffic_decisions().next().unwrap().position).dot(forward);
    eprintln!("Taxi travel along BMW approach after two seconds: {travel:.3} m");
    assert!(travel > 1., "stopped taxi only moved {travel} m");
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_civilian_resumes_route_after_a_light_impact() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = Document::default();
    document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
    document.add_layer("Main");
    document.project.extra.insert(traffic_grounds::SCENARIO_FIELD.into(), serde_json::json!([
        { "vehicle": "TRAFTAXI", "start": 10068, "goal": 10070 },
    ]));
    let catalog = Catalog { entries: Vec::new() };
    let mut prepared = project::prepare(&root, &document, &catalog)?;
    let driver = &mut prepared.driver;
    let bmw_start = driver.vehicle.state;
    let target = driver.traffic_decisions().next().unwrap();
    let mut approach = target.position - target.forward * 5.25;
    approach.y = driver.world.ground_height(approach, 4., 4.).unwrap();
    driver.vehicle.diagnostic_place_native(approach, target.state.yaw)?;
    driver.vehicle.diagnostic_initial_motion(target.forward * (45. / 3.6), glam::Vec3::ZERO)?;
    let mut hit = None;
    let mut recovered = None;
    for tick in 0..1200 {
        driver.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
        let car = driver.traffic_decisions().next().unwrap();
        if hit.is_none() && car.incident {
            hit = Some(tick);
            driver.vehicle.diagnostic_place_native(bmw_start.position, bmw_start.yaw)?;
        }
        if hit.is_some() && !car.incident && car.state.speed > 0.5 && car.target_speed > 0.5 {
            recovered = Some(tick);
            break;
        }
    }
    eprintln!("light impact tick {hit:?}, route control resumed {recovered:?}, final {:?}", driver.traffic_decisions().next().unwrap());
    assert!(hit.is_some() && recovered > hit);
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_simultaneous_civilian_impacts_share_one_tick() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = Document::default();
    document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
    document.add_layer("Main");
    let cars: Vec<_> = [(0., 0., 300.), (5., 0., 0.), (10., 180., 300.)].into_iter()
        .map(|(offset, heading, speed)| serde_json::json!({
            "vehicle": "TRAFTAXI", "start": 10068, "goal": 10070,
            "offset": offset, "stationary": true, "heading_degrees": heading, "speed_kmh": speed,
        })).collect();
    document.project.extra.insert(traffic_grounds::SCENARIO_FIELD.into(), serde_json::json!(cars));
    let catalog = Catalog { entries: Vec::new() };
    let mut prepared = project::prepare(&root, &document, &catalog)?;
    let driver = &mut prepared.driver;
    let mut arrived = false;
    for tick in 0..12 {
        let before: Vec<_> = driver.traffic_decisions().map(|car| car.state.velocity.length()).collect();
        driver.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
        let after: Vec<_> = driver.traffic_decisions().collect();
        if after[1].incident {
            let left_loss = before[0] - after[0].state.velocity.length();
            let right_loss = before[2] - after[2].state.velocity.length();
            eprintln!("opposed impacts tick {tick}, left and right speed losses {left_loss:.1}, {right_loss:.1} m/s");
            assert!(left_loss > 10. && right_loss > 10.);
            assert!(after[1].state.velocity.length() < 25.);
            arrived = true;
            break;
        }
    }
    assert!(arrived);
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_civilian_collision_matrix() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut failures = Vec::new();
    for model in CIVILIAN.iter().filter(|m| m.role == rockport_assets::vehicles::Role::Powered) {
        let mut document = Document::default();
        document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
        document.add_layer("Main");
        document.project.extra.insert(traffic_grounds::SCENARIO_FIELD.into(), serde_json::json!([
            { "vehicle": model.name, "start": 10068, "goal": 10070, "stationary": true }
        ]));
        let mut prepared = project::prepare(&root, &document, &Catalog { entries: Vec::new() })?;
        let driver = &mut prepared.driver;
        let setup = driver.traffic_decisions().next().unwrap();
        assert!(setup.mass_kg > 0. && setup.inertia.min_element() > 0. && setup.local_com.is_finite());
        eprintln!("body,{},{},{:?},{:?}", model.name, setup.mass_kg, setup.local_com.to_array(), setup.inertia.to_array());
        for speed in [10., 50., 100., 200., 300.] {
            driver.reset();
            let car = driver.traffic_decisions().next().unwrap();
            let start = car.position;
            let mut origin = start + car.forward * 8. + car.forward.cross(glam::Vec3::Y) * 0.7;
            origin.y = driver.world.ground_height(origin, 5., 5.).unwrap();
            driver.vehicle.diagnostic_place_native(origin, car.state.yaw + std::f32::consts::PI)?;
            driver.vehicle.diagnostic_initial_motion(-car.forward * (speed / 3.6), glam::Vec3::ZERO)?;
            let mut hit = None;
            let mut yaw = 0_f32;
            let mut rise = 0_f32;
            let mut travel = 0_f32;
            for tick in 0..360 {
                driver.step(DrivingInput { throttle: 1., ..Default::default() }, nfsmw_vehicle::FIXED_DT);
                let car = driver.traffic_decisions().next().unwrap();
                if car.incident { hit.get_or_insert(tick); }
                yaw = yaw.max(car.state.angular_velocity.y.abs());
                rise = rise.max(car.position.y - start.y);
                travel = travel.max(car.position.distance(start));
                assert!(car.position.is_finite() && car.state.angular_velocity.is_finite());
            }
            eprintln!("matrix,{},{speed},{hit:?},{travel:.4},{rise:.4},{yaw:.4}", model.name);
            if hit.is_none() || travel < 0.01 { failures.push((model.name, speed)); }
        }
    }
    assert!(failures.is_empty(), "missing response {failures:?}");
    Ok(())
}

#[test]
#[ignore = "requires installed traffic art and effect profiles via NFS_MW_ROOT"]
fn installed_traffic_effect_controls_and_cleanup() -> Result<(), Box<dyn std::error::Error>> {
    use rockport_runtime::{session::RuntimeSession, traffic_grounds::EffectPreview};

    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    for name in ["TRAFTAXI", "SEMIA"] {
        let mut document = Document::default();
        document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
        document.add_layer("Main");
        document.project.extra.insert(traffic_grounds::SCENARIO_FIELD.into(), serde_json::json!([
            { "vehicle": name, "start": 10068, "goal": 10070, "stationary": true },
            { "vehicle": "TRAF4DSEDA", "start": 10068, "goal": 10070, "offset": 24., "stationary": true }
        ]));
        let mut prepared = project::prepare(&root, &document, &Catalog { entries: Vec::new() })?;
        prepared.driver.presentation_started();
        let mut session = RuntimeSession::new(prepared.driver, &document)?;
        session.resume();
        let batches = |session: &mut RuntimeSession<_>| {
            session.scene_updates().into_iter().find_map(|update| match update {
                nfsmw_render::SceneUpdate::Particles { batches } => Some(batches),
                _ => None,
            }).unwrap_or_default()
        };
        assert_eq!(session.traffic_effect_controls(), Some((true, true)));
        session.set_traffic_effects(false, true, EffectPreview::Reverse);
        let frame = session.frame().unwrap();
        nfsmw_render::validate_driving_frame(&frame, prepared.scene.meshes.len())?;
        assert_eq!(frame.civilian_lights.len(), 2);
        let (range, lamps) = &frame.civilian_lights[0];
        assert!(lamps.reverse);
        assert!(!frame.civilian_lights[1].1.reverse);
        assert!(range.start > 0 && range.end == frame.civilian_lights[1].0.start);
        let optics = frame.mesh_transforms[range.clone()].iter().filter(|t|
            prepared.scene.meshes[t.mesh_index].name.ends_with("::CIVILIAN_OPTICS")).count();
        assert_eq!(optics, if name == "SEMIA" { 2 } else { 1 }, "{name}");
        assert!(batches(&mut session).iter().all(|batch| batch.texture_key != 0x77c1_1101));

        session.set_traffic_effects(false, true, EffectPreview::Brake);
        let frame = session.frame().unwrap();
        assert_eq!(frame.civilian_lights[0].1.brake, 1.);
        assert!(!frame.civilian_lights[0].1.reverse);
        assert_eq!(frame.civilian_lights[1].1.brake, 0.);
        session.set_traffic_effects(false, true, EffectPreview::SignalLeft);
        assert_eq!(session.frame().unwrap().civilian_lights[0].1.signal, -1);
        session.set_traffic_effects(false, true, EffectPreview::SignalRight);
        assert_eq!(session.frame().unwrap().civilian_lights[0].1.signal, 1);
        assert_eq!(session.frame().unwrap().civilian_lights[1].1.signal, 0);

        session.set_traffic_effects(false, true, EffectPreview::Skid);
        for _ in 0..12 {
            session.advance(1. / 120., DrivingInput::default());
        }
        assert!(batches(&mut session).iter().any(|batch| batch.mesh.name == "civilian skid marks"),
            "{name}: skid marks");

        session.set_traffic_effects(false, true, EffectPreview::Impact);
        for _ in 0..24 {
            session.advance(1. / 120., DrivingInput::default());
        }
        assert!(batches(&mut session).iter().any(|batch| batch.texture_key == 0xc55cfa87),
            "{name}: impact sparks");

        session.set_traffic_effects(true, false, EffectPreview::Horn);
        assert_eq!(session.traffic_effect_controls(), Some((true, false)));
        assert!(session.frame().unwrap().civilian_lights.is_empty());
        assert!(batches(&mut session).is_empty(), "{name}: visuals left after disable");
    }
    Ok(())
}

#[test]
#[ignore = "requires installed traffic art and handling profiles via NFS_MW_ROOT"]
fn installed_manual_civilian_lights_follow_pedal_and_gear() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = Document::default();
    document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
    document.add_layer("Main");
    document.project.extra.insert(traffic_grounds::TARGET_FIELD.into(), "TRAFTAXI".into());
    document.project.extra.insert(traffic_grounds::DRIVE_FIELD.into(),
        serde_json::json!({ "start": 10068, "goal": 10070, "autonomous": false }));
    let mut prepared = project::prepare(&root, &document, &Catalog { entries: Vec::new() })?;
    let driver = &mut prepared.driver;
    for (shift_delta, brake, reverse) in [(-1, 0.7, true), (0, 0., true), (1, 0.4, false)] {
        driver.step(DrivingInput { brake, shift_delta, ..Default::default() }, nfsmw_vehicle::FIXED_DT);
        let frame = driver.frame();
        nfsmw_render::validate_driving_frame(&frame, prepared.scene.meshes.len())?;
        assert!(frame.brakes.is_empty());
        assert_eq!(frame.civilian_lights.len(), 1);
        let (range, lights) = &frame.civilian_lights[0];
        assert_eq!(*range, 0..frame.mesh_transforms.len());
        assert_eq!(lights.brake, brake);
        assert_eq!(lights.reverse, reverse);
    }
    driver.reset();
    assert_eq!(driver.frame().civilian_lights[0].1.brake, 0.);
    Ok(())
}
