use super::*;
use crate::npc_motion::RouteFollower;
use nfsmw_vehicle::{forward, FIXED_DT};
use rockport_world::navigation::Route;

fn patrol_fixture(lane: u32, model: &str, heat: u8) -> Result<Drive, Box<dyn Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut doc = rockport_document::Document::default();
    doc.project.world_profile = rockport_document::SceneKind::PursuitTestingGrounds
        .profile()
        .into();
    doc.project.extra.insert(
        crate::police_driving::FIELD.into(),
        serde_json::json!({
            "lane": lane, "speed_kmh": 0., "units": [model], "initial_heat": heat
        }),
    );
    let catalog = rockport_assets::catalog::Catalog {
        entries: Vec::new(),
    };
    Ok(crate::project::prepare(&root, &doc, &catalog)?.driver)
}

fn highway_fixture(model: &str, heat: u8) -> Result<(Drive, RouteFollower), Box<dyn Error>> {
    let (lane, end) = (10019, 11893);
    let mut drive = patrol_fixture(lane, model, heat)?;
    let network = drive.police_scenario.as_ref().unwrap().network.clone();
    let route = network
        .route_with_native_rules(lane, end, &Default::default())?
        .unwrap();
    let road = RouteFollower::new(&network, &route).unwrap();
    // Make the same collision sectors available to both timed runs.
    let midpoint = road.spawn_at(230.).unwrap().0;
    drive.vehicle.state.position = midpoint;
    drive.camera_eye = midpoint;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        drive.stream_tick();
        drive.headless_stream_poll();
        if drive.streaming_ready() {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "loading pursuit corridor"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    drive.world = drive.streaming.as_ref().unwrap().collision_world()?;
    Ok((drive, road))
}

#[test]
#[ignore = "requires installed Rockport via NFS_MW_ROOT"]
fn installed_high_speed_pursuit() -> Result<(), Box<dyn Error>> {
    use crate::police_driving::{ChasePath, Controller};
    let (mut drive, road) = highway_fixture("COPGTOGHOST", 4)?;
    let scenario = drive.police_scenario.as_mut().unwrap();
    let network = scenario.network.clone();
    let car = &mut scenario.cars[0];
    let unit = car.patrol.status.unit;
    let (spawn, yaw) = road.spawn_at(8.).unwrap();
    car.vehicle.diagnostic_place_native(spawn, yaw)?;
    assert!(car.vehicle.request_native_gear(5));
    car.vehicle.scenario_initial_speed(162. / 3.6)?;
    // The observed target travels at constant speed. The cruiser drives the
    // installed road under its own steering, drivetrain and suspension.
    let mut run = |enabled, kmh: f32, ticks| {
        let speed = kmh / 3.6;
        car.vehicle.reset();
        let mut driver = Controller::staggered(0);
        driver.begin_ambient_pursuit();
        let mut predictor = crate::police_prediction::Predictor::default();
        let mut peak = 0_f32;
        let mut gap = 0.;
        let mut contacts = 0;
        for tick in 0..ticks {
            let t = tick as f32 * FIXED_DT;
            let (position, yaw) = road.spawn_at(83. + t * speed).unwrap();
            let target = nfsmw_vehicle::State {
                position,
                yaw,
                speed,
                velocity: forward(yaw) * speed,
                ..crate::police_prediction::tests::car()
            };
            predictor.update(&network, target, FIXED_DT);
            let path = ChasePath::observed(&predictor.forecast, 0.);
            let mut orders = [Order::TRAIL];
            let candidate = Candidate {
                state: car.vehicle.state,
                heavy: false,
                recovering: false,
                role: Role::Trail,
            };
            police_coordination::approach_limits(target, &[candidate], &mut orders);
            driver.assign(orders[0]);
            let input = driver.step(
                &mut car.vehicle,
                unit,
                target,
                position + Vec3::Y * 0.5,
                scenario.target_acceleration,
                &network,
                &drive.world,
                &[],
                FIXED_DT,
                t + FIXED_DT,
                orders[0],
                4,
                path,
                enabled,
            );
            car.vehicle
                .step_with_pursuit_assist(input, FIXED_DT, &drive.world, driver.assist_mps2);
            let state = car.vehicle.state;
            contacts += usize::from(car.vehicle.telemetry.collided);
            peak = peak.max(state.speed * 3.6);
            gap = (position + target.velocity * FIXED_DT).distance(state.position);
        }
        eprintln!(
            "target={kmh} boost={enabled} peak={peak:.1} km/h gap={gap:.1} m contacts={contacts}"
        );
        assert_eq!(contacts, 0);
        (peak, gap)
    };
    let (_, before) = run(false, 212., 720);
    let (peak, after) = run(true, 212., 720);
    assert!(peak > 260. && after < 15. && after < before - 20.);
    let (_, before) = run(false, 300., 600);
    let (peak, after) = run(true, 300., 600);
    assert!(peak > 350. && peak < 375. && after < before - 80.);

    // Exercise the full radio, tactical, and physics path with a powered BMW.
    let (position, yaw) = road.spawn_at(83.).unwrap();
    drive.vehicle.diagnostic_place_native(position, yaw)?;
    assert!(drive.vehicle.request_native_gear(5));
    drive.vehicle.scenario_initial_speed(212. / 3.6)?;
    drive.reset();
    let car = &mut drive.police_scenario.as_mut().unwrap().cars[0];
    car.controller.begin_ambient_pursuit();
    car.controller.sight.confirm();
    let mut peak_assist = 0_f32;
    for _ in 0..480 {
        drive.step(
            DrivingInput {
                throttle: 0.85,
                ..Default::default()
            },
            FIXED_DT,
        );
        peak_assist = peak_assist.max(drive.police_debug().next().unwrap().assist_mps2);
    }
    let car = drive.police_debug().next().unwrap();
    let player = drive.vehicle.state;
    let gap = car.position.distance(player.position);
    eprintln!(
        "4s BMW={:.1} km/h cop={:.1} km/h gap={gap:.1} m peak boost={peak_assist:.1} m/s²",
        player.speed * 3.6,
        car.speed_kmh
    );
    assert!(player.speed * 3.6 > 240. && peak_assist > 10. && gap < 40.);
    Ok(())
}

#[test]
fn police_impacts_require_a_pursuit_and_separate_hard_contacts() {
    let mut dispatch = PoliceDispatch::default();
    dispatch.record_impact(0., 30.);
    assert_eq!(dispatch.status.player_damage, 0.);
    dispatch.status.phase = crate::police_spawn::Phase::Pursuing;
    dispatch.record_impact(0., 3.);
    assert_eq!(dispatch.status.player_damage, 0.);
    dispatch.record_impact(0., 18.);
    let first = dispatch.status.player_damage;
    assert!((0.55..0.61).contains(&first));
    dispatch.record_impact(0.1, 18.);
    assert_eq!(dispatch.status.player_damage, first);
    dispatch.record_impact(0.5, 25.);
    assert!(dispatch.wrecked());
    assert_eq!(dispatch.status.player_damage, 1.);
}

#[test]
#[ignore = "requires installed Rockport via NFS_MW_ROOT"]
fn installed_high_speed_ram() -> Result<(), Box<dyn Error>> {
    use crate::police_spawn::Phase;
    for (model, heat, cop_kmh, player_kmh, gap, lateral) in [
        ("COPGTOGHOST", 4, 195., 212., 42., 0.),
        ("COPGTOGHOST", 4, 285., 300., 38., 0.),
        ("COPMIDSIZE", 1, 162., 212., 35., 1.25),
    ] {
        let (mut drive, road) = highway_fixture(model, heat)?;
        let (spawn, yaw) = road.spawn_at(8.).unwrap();
        let car = &mut drive.police_scenario.as_mut().unwrap().cars[0];
        car.vehicle
            .diagnostic_place_native(spawn + forward(yaw).cross(Vec3::Y) * lateral, yaw)?;
        assert!(car.vehicle.request_native_gear(5));
        car.vehicle.scenario_initial_speed(cop_kmh / 3.6)?;
        let (spawn, yaw) = road.spawn_at(8. + gap).unwrap();
        drive.vehicle.diagnostic_place_native(spawn, yaw)?;
        assert!(drive.vehicle.request_native_gear(5));
        drive.vehicle.scenario_initial_speed(player_kmh / 3.6)?;
        drive.reset();
        // Use the free-roam contact and outcome paths with deterministic
        // initial positions and the same installed road and vehicle models.
        let scenario = drive.police_scenario.as_mut().unwrap();
        let mut dispatch = PoliceDispatch::default();
        dispatch.status.phase = Phase::Patrolling;
        dispatch.begin(
            &mut scenario.cars[0],
            crate::police_spawn::Reason::WitnessedSpeeding,
        );
        scenario.dispatch = Some(dispatch);
        let gas = DrivingInput {
            throttle: 1.,
            ..Default::default()
        };
        let mut hit = false;
        let mut final_ticks = 0;
        let mut lifted = 0;
        let mut approach = None;
        for tick in 0..480 {
            let cop = drive.police_scenario.as_ref().unwrap().cars[0]
                .vehicle
                .state;
            let player = drive.vehicle.state;
            let separation = cop.position.distance(player.position);
            drive.step(gas, FIXED_DT);
            let scenario = drive.police_scenario.as_ref().unwrap();
            let car = &scenario.cars[0];
            let controller = &car.controller;
            let input = controller.last_input;
            if separation < 20. {
                approach.get_or_insert(cop.speed);
                final_ticks += 1;
                lifted += usize::from(input.throttle < 0.99 || input.brake > 0.);
            }
            if tick % 30 == 0 || separation < 20. && input.throttle < 0.99 {
                eprintln!("t={:.2} gap={separation:.1} cop={:.1}/{:.1} BMW={:.1} gas={:.2} brake={:.2} assist={:.1} {} {}",
                    drive.elapsed, cop.speed*3.6, controller.speed*3.6, player.speed*3.6,
                    input.throttle, input.brake, controller.assist_mps2, controller.mode, controller.assignment.reason);
            }
            if controller.assignment.cooldown == police_coordination::CONTACT_COOLDOWN {
                let relative = (cop.velocity - player.velocity).dot(forward(player.yaw));
                let kick = (drive.vehicle.state.velocity - player.velocity).length();
                let damage = drive.ambient_police_status().unwrap().player_damage;
                eprintln!("ram t={:.2} cop={:.1} BMW={:.1} closing={:.1} km/h delta_v={kick:.2} m/s damage={damage:.3} lifted={lifted}/{final_ticks}",
                    drive.elapsed, cop.speed*3.6, player.speed*3.6, relative*3.6);
                assert!(scenario.orders[0].fast_ram());
                assert!(final_ticks >= 10 && lifted == 0);
                assert!(cop.speed >= approach.unwrap() - 0.5);
                assert!(relative > 15. && kick > 5. && damage > 0.1);
                assert_eq!(drive.hud_frame().police_damage, Some(damage));
                hit = true;
                break;
            }
        }
        assert!(hit, "missed a clear approach at {player_kmh} km/h");
        drive.step(gas, FIXED_DT);
        let scenario = drive.police_scenario.as_ref().unwrap();
        assert!(!scenario.orders[0].fast_ram());
        // Exercise the terminal outcome with additional independent impulse
        // samples. A single hit should leave the BMW driveable.
        for _ in 0..2 {
            drive.elapsed += 0.5;
            let dispatch = drive
                .police_scenario
                .as_mut()
                .unwrap()
                .dispatch
                .as_mut()
                .unwrap();
            dispatch.record_impact(drive.elapsed, 20.);
            if dispatch.wrecked() {
                break;
            }
        }
        drive.step(gas, FIXED_DT);
        let status = drive.ambient_police_status().unwrap();
        assert_eq!(
            status.last_outcome,
            Some(crate::pursuit_director::Phase::Wrecked)
        );
        assert_eq!(status.phase, Phase::Waiting);
        assert_eq!(drive.audio_throttle, 0.);
        assert_eq!(drive.hud_frame().police_damage, Some(1.));
        drive.elapsed += 3.;
        drive.step(gas, FIXED_DT);
        assert_eq!(drive.hud_frame().police_damage, Some(0.));
        assert!(drive.audio_throttle > 0.);
    }
    Ok(())
}

#[test]
#[ignore = "requires installed Rockport via NFS_MW_ROOT"]
fn installed_high_speed_reacquisition() -> Result<(), Box<dyn Error>> {
    for (heat, model, silence, gap, start_speed) in [
        (1, "COPMIDSIZE", 0, 146., 12.),
        (4, "COPGTOGHOST", 420, 120., 45.),
    ] {
        let (mut drive, road) = highway_fixture(model, heat)?;
        let (spawn, yaw) = road.spawn_at(8.).unwrap();
        let scenario = drive.police_scenario.as_mut().unwrap();
        scenario.air = None;
        let car = &mut scenario.cars[0];
        car.vehicle.diagnostic_place_native(spawn, yaw)?;
        if start_speed > 40. {
            assert!(car.vehicle.request_native_gear(5));
        }
        car.vehicle.scenario_initial_speed(start_speed)?;
        let (start, yaw) = road.spawn_at(8. + gap).unwrap();
        drive.vehicle.diagnostic_place_native(start, yaw)?;
        assert!(drive.vehicle.request_native_gear(5));
        drive.vehicle.scenario_initial_speed(212. / 3.6)?;
        drive.reset();
        let car = &mut drive.police_scenario.as_mut().unwrap().cars[0];
        car.controller.begin_ambient_pursuit();
        car.controller.sight.confirm();
        let mut blind = 0_f32;
        let mut reacquired = None;
        let mut peak = 0_f32;
        let mut thrust = 0_f32;
        let mut progress = 0_f32;
        let mut contacts = 0;
        let mut last_fix = start;
        let mut widest = gap;
        let mut first_boost = None;
        for tick in 0..600 {
            // Heat 1 genuinely runs outside sight range. At Heat 4 drop all
            // ground observations for 3.5 s after the first confirmed fix.
            if (1..=silence).contains(&tick) {
                drive.police_scenario.as_mut().unwrap().cars[0]
                    .controller
                    .sight = Default::default();
            }
            drive.step(
                DrivingInput {
                    throttle: 0.85,
                    ..Default::default()
                },
                FIXED_DT,
            );
            let s = drive.police_scenario.as_ref().unwrap();
            let car = drive.police_debug().next().unwrap();
            contacts += usize::from(car.collided);
            widest = widest.max(car.position.distance(drive.vehicle.state.position));
            let fix = s.director.as_ref().unwrap().last_seen.unwrap().position;
            if !s.tracking {
                blind = blind.max(s.command.unseen);
                thrust = thrust.max(car.assist_mps2);
                if car.assist_mps2 > 10. {
                    first_boost.get_or_insert(s.command.unseen);
                }
                peak = peak.max(car.speed_kmh);
                if s.orders[0].fast_search() {
                    progress = progress.max(car.assignment.point.unwrap().distance(start));
                }
                assert_eq!(fix, last_fix, "radio fix changed without a new sighting");
            } else {
                last_fix = fix;
                if blind > 0. && reacquired.is_none() {
                    reacquired = Some(drive.elapsed);
                }
            }
            if tick % 60 == 59 {
                eprintln!("t={:.2} tracking={} target={:.1} km/h cop={:.1}/{:.1} boost={:.1} gap={:.1} {} {}",
                    drive.elapsed, s.tracking, drive.vehicle.state.speed * 3.6, car.speed_kmh, car.requested_kmh, car.assist_mps2,
                    car.position.distance(drive.vehicle.state.position), car.mode, car.assignment.reason);
            }
        }
        let car = drive.police_debug().next().unwrap();
        let remaining = car.position.distance(drive.vehicle.state.position);
        eprintln!("{model} blind={blind:.2} reacquired={reacquired:?} boost delay={first_boost:?} peak={peak:.1} thrust={thrust:.1} progress={progress:.1} gap={gap:.1}->{widest:.1}->{remaining:.1} contacts={contacts}");
        assert!(first_boost.is_some_and(|delay| delay < 0.2));
        assert!(blind > 0.1 && reacquired.is_some() && thrust > 20.);
        assert!(remaining < widest - 15. && contacts == 0);
        if silence > 0 {
            assert!(blind >= 3.5 && progress > 220. && peak > 280.);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires installed Rockport via NFS_MW_ROOT"]
fn installed_patrol_encounters() -> Result<(), Box<dyn Error>> {
    let mut drive = patrol_fixture(10068, "COPMIDSIZE", 1)?;
    let road = RouteFollower::new(
        &drive.police_scenario.as_ref().unwrap().network,
        &Route {
            lanes: vec![10068],
            cost: 0.,
        },
    )
    .unwrap();
    // Start with a faster suspect on an uphill road. The final two
    // encounters give the head-on cruiser different turning clearances.
    for (opposed, gap, across) in [
        (false, -33., 0.),
        (true, 48., -5.),
        (true, -8., -5.),
        (true, -8., -3.),
    ] {
        drive.reset();
        let (player, yaw) = road.spawn_at(60.).unwrap();
        let heading = forward(yaw);
        let side = heading.cross(Vec3::Y);
        let (p, mut cop_yaw) = road.spawn_at(60. + gap).unwrap();
        if opposed {
            cop_yaw += std::f32::consts::PI;
        }
        let cop = p + across * side;
        drive.vehicle.diagnostic_place_native(player, yaw)?;
        drive.vehicle.scenario_initial_speed(34.)?;
        let car = &mut drive.police_scenario.as_mut().unwrap().cars[0];
        car.vehicle.diagnostic_place_native(cop, cop_yaw)?;
        car.vehicle.scenario_initial_speed(12.)?;
        car.controller.begin_ambient_pursuit();
        car.controller.sight.confirm();
        let mut turn_start = None;
        let mut aligned = None;
        let mut blocked = false;
        let mut nearest = f32::INFINITY;
        let mut escape_speed = f32::INFINITY;
        let mut reversed = false;
        let mut full = 0;
        let mut speed = 0.;
        for tick in 0..600 {
            drive.step(
                DrivingInput {
                    throttle: 0.6,
                    ..Default::default()
                },
                FIXED_DT,
            );
            let car = &drive.police_scenario.as_ref().unwrap().cars[0];
            let pose = car.vehicle.state;
            let mode = car.controller.mode;
            let input = car.controller.last_input;
            let angle = forward(pose.yaw).dot(heading);
            let elapsed = tick as f32 * FIXED_DT;
            if elapsed < 2. {
                nearest = nearest.min(pose.position.distance(drive.vehicle.state.position));
                escape_speed = escape_speed.min(drive.vehicle.state.speed);
            }
            reversed |= pose.speed < -1.;
            if input.steer.abs() > 0.45 {
                turn_start.get_or_insert(elapsed);
            }
            if mode == "Blocking oncoming target" {
                blocked = true;
            }
            if angle > 0.8 && pose.speed > 5. && input.throttle > 0.5 {
                aligned.get_or_insert(elapsed);
            }
            if tick < 120 && input.throttle == 1. {
                full += 1;
            }
            if tick == 119 {
                speed = pose.speed;
            }
        }
        let finish = drive.police_scenario.as_ref().unwrap().cars[0]
            .vehicle
            .state;
        let along = finish.velocity.dot(heading);
        eprintln!("gap={gap} across={across}, full={full}/120, speed={speed:.2}, turn={turn_start:?} aligned={aligned:?} block={blocked} closest={nearest:.2} escape={escape_speed:.2} reversed={reversed} forward={along:.2}");
        if !opposed {
            assert!(full >= 110 && speed > 20.);
        } else if gap < 0. {
            assert!(turn_start.is_some_and(|t| t <= 0.15));
            assert!(aligned.is_some_and(|t| t < 3.8) && along > 10.);
            assert_eq!(reversed, across == -3.);
        } else {
            assert!(blocked && nearest < 5. && escape_speed < 30.);
        }
    }
    Ok(())
}
