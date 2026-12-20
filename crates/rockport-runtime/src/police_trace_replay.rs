use super::*;
use rockport_assets::vehicles::{Source, POLICE};
use rockport_document::SceneKind;
use rockport_world::navigation::Network;

struct Observation {
    ms: u32,
    cop: Vec3,
    target: Vec3,
    cop_velocity: Vec3,
    target_velocity: Vec3,
    request: f32,
    aim: Vec3,
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_recorded_pursuit() -> Result<(), Box<dyn Error>> {
    run_replay(Replay::Integrated, 0, 305096, 308031, 7)
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_original_pursuit_commands() -> Result<(), Box<dyn Error>> {
    run_replay(Replay::OriginalCommands, 0, 305096, 308031, 7)
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_original_pursuit_states() -> Result<(), Box<dyn Error>> {
    run_replay(Replay::OriginalStates, 0, 305096, 308031, 7)
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_four_cruiser_pursuit_states() -> Result<(), Box<dyn Error>> {
    // Longest sequence from each unit with at most 650 ms between pose samples.
    for (unit, start, end, count) in [
        (0, 305096, 316034, 23),
        (1, 306578, 314314, 17),
        (2, 316036, 329240, 28),
        (3, 332090, 336748, 11),
    ] {
        run_replay(Replay::OriginalStates, unit, start, end, count)?;
    }
    Ok(())
}

#[derive(PartialEq)]
enum Replay {
    Integrated,
    OriginalCommands,
    OriginalStates,
}

fn run_replay(
    replay: Replay,
    unit_id: u8,
    begin: u32,
    end: u32,
    count: usize,
) -> Result<(), Box<dyn Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let network = Network::load_installed(&root)?;
    let original =
        include_str!("../../../analysis/rockport-engine/police-pursuit/original-offroad.csv");
    let mut samples = Vec::new();
    for row in original.lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let ms: u32 = fields[0].parse()?;
        if fields[2].parse::<u8>()? == unit_id && (begin..=end).contains(&ms) {
            // The editor maps the authored road's native XYZ to ZYX.
            let vec = |i: usize| -> Result<Vec3, std::num::ParseFloatError> {
                Ok(Vec3::new(
                    fields[i + 2].parse()?,
                    fields[i + 1].parse()?,
                    fields[i].parse()?,
                ))
            };
            samples.push(Observation {
                ms,
                cop: vec(5)?,
                target: vec(8)?,
                cop_velocity: vec(11)?,
                target_velocity: vec(14)?,
                request: fields[17].parse()?,
                aim: vec(18)?,
            });
        }
    }
    assert_eq!(samples.len(), count);
    let first = &samples[0];
    let lane = network
        .recover_pursuit_lane(first.cop, first.cop_velocity)
        .ok_or("recorded initial pose outside road network")?;
    let yaw = |v: Vec3| (-v.x).atan2(-v.z);
    let start = (first.cop, yaw(first.cop_velocity));
    let LoadedWorld {
        driver: mut drive,
        mut scene,
        rockport_loader,
        ..
    } = load_world(&root, Some(start), SceneKind::Rockport, &[]).or_else(|err| {
        // Overlapping display sectors can contain no physical road. In that
        // case bootstrap the streaming host at the normal supported game spawn.
        // The measured cruiser is placed below, after the corridor loads.
        if err.to_string() == "spawn has no ground" {
            load_world(&root, None, SceneKind::Rockport, &[])
        } else {
            Err(err)
        }
    })?;
    drive.enable_rockport_with_loader(&root, &mut scene, rockport_loader.unwrap())?;
    drive.vehicle.state.position = first.cop.lerp(samples.last().unwrap().cop, 0.5);
    // The replay moves the measured car independently of the stationary
    // camera. Preload the complete recorded corridor through the same
    // residency planner and publication barrier used during play.
    let corridor: Vec<_> = samples.iter().map(|s| (s.cop, s.cop_velocity)).collect();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        let stream = drive.streaming.as_mut().unwrap();
        let at = drive.vehicle.state.position;
        stream.tick_with_pursuit(at, Vec3::ZERO, at, &corridor);
        let ids: Vec<_> = stream.take_updates().into_iter().filter_map(|u| match u {
            nfsmw_render::SceneUpdate::Load { id, .. }
            | nfsmw_render::SceneUpdate::PreparedLoad { id, .. } => Some(id),
            _ => None,
        }).collect();
        stream.mark_visual_ready(&ids);
        if stream.ready() {
            drive.world = stream.collision_world()?;
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "corridor sectors failed to load"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let world = &drive.world;
    let source = Source::open(&root)?;
    let attrs = source.attributes()?;
    let target_accel = drive.pursuit_target_acceleration(&attrs, None)?;
    let definition = POLICE
        .into_iter()
        .find(|car| car.name == "COPMIDSIZE")
        .unwrap();
    let (unit, _) = crate::pursuit_grounds::Unit::installed(&source, &attrs, definition)?;
    let bytes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let mut handling = crate::native_handling::read(&root, &bytes, 0)?
        .0
        .into_config();
    handling.ai_steering = true;
    let mut car = unit.vehicle(world, start, handling)?;
    // Rust's reported position uses the road-level chassis reference.
    let cop_height = first.cop.y - car.state.position.y;
    let target_height = first.target.y
        - world
            .ground_height(first.target, 1., 5.)
            .ok_or("recorded target lacks ground")?;
    let drivetrain = rockport_assets::vehicles::profile(&attrs, definition)?
        .drivetrain()?
        .ok_or("police drivetrain missing")?;
    let wheel_rpm = first.cop_velocity.length() * 60. / (std::f32::consts::TAU * unit.radius);
    let ordinal = drivetrain
        .ratios
        .iter()
        .enumerate()
        .skip(2)
        .find(|(_, ratio)| wheel_rpm * drivetrain.final_drive * **ratio < drivetrain.limiter_rpm)
        .ok_or("no forward gear supports recorded initial speed")?
        .0;
    if ordinal > 2 {
        assert!(car.request_native_gear(ordinal));
    }
    car.diagnostic_initial_motion(first.cop_velocity, Vec3::ZERO)?;
    let mut controller = crate::police_driving::Controller::staggered(0);
    controller.begin_ambient_pursuit();
    eprintln!(
        "Native start lane {}, road offset {:.2} m, sector {}, gear {}, reference heights {:.3}/{:.3} m",
        lane.lane, lane.offset_m, drive.initial_sector, car.state.gear, cop_height, target_height
    );
    for s in &samples {
        eprintln!(
            "Sample {} native height {:.3}, reconstructed ground {:?}",
            s.ms,
            s.cop.y,
            world.ground_height(s.cop, 1., 5.)
        );
    }
    let mut target = drive.vehicle.state;
    let dt = nfsmw_vehicle::FIXED_DT;
    let mut tick = 0;
    let mut input = Input::default();
    let mut first_contact = None;
    let mut close_matches = 0;
    if replay == Replay::OriginalStates {
        eprintln!("pose_timestamp_ms,original_request_mps,rust_request_mps,original_bearing_deg,rust_bearing_deg,aim_difference_deg,close_selected,road_visible,road_tangent_x,road_tangent_z,road_offset_m,mode,observed_unit");
    } else {
        eprintln!("original_timestamp_ms,simulated_s,original_unit_mps,rust_unit_mps,original_gap_m,rust_gap_m,position_error_m,original_request_mps,rust_request_mps,throttle,brake,steer,gear,contact_ticks,boundary_ticks,original_aim_deg,rust_aim_deg,mode");
    }
    for (index, sample) in samples.iter().enumerate() {
        let mut contact_ticks = 0;
        let mut boundary_ticks = 0;
        let prev = &samples[index.saturating_sub(1)];
        let end = (sample.ms - first.ms) as f32 * 0.001;
        while (tick as f32 + 0.5) * dt <= end {
            let t = tick as f32 * dt;
            let fraction = ((t * 1000. - (prev.ms - first.ms) as f32)
                / (sample.ms - prev.ms) as f32)
                .clamp(0., 1.);
            target.position = prev.target.lerp(sample.target, fraction) - Vec3::Y * target_height;
            target.velocity = prev.target_velocity.lerp(sample.target_velocity, fraction);
            target.yaw = yaw(target.velocity);
            target.speed = target.velocity.length();
            if replay == Replay::OriginalCommands {
                controller.replay_command = Some((
                    prev.aim.lerp(sample.aim, fraction) - Vec3::Y * cop_height,
                    prev.request + fraction * (sample.request - prev.request),
                ));
            }
            if replay == Replay::OriginalStates {
                let position = prev.cop.lerp(sample.cop, fraction) - Vec3::Y * cop_height;
                let velocity = prev.cop_velocity.lerp(sample.cop_velocity, fraction);
                car.diagnostic_place_native(position, yaw(velocity))?;
                car.diagnostic_initial_motion(velocity, Vec3::ZERO)?;
                car.telemetry.grounded = true;
            }
            input = controller.step(
                &mut car,
                unit,
                target,
                target.position + Vec3::Y * target_height,
                target_accel,
                &network,
                world,
                &[],
                dt,
                t + dt,
                crate::police_coordination::Order::TRAIL,
                2,
                None,
                false,
            );
            if replay != Replay::OriginalStates {
                car.step(input, dt, world);
            }
            contact_ticks += usize::from(car.telemetry.collided);
            boundary_ticks += usize::from(car.telemetry.boundary_blocked);
            if car.telemetry.collided && first_contact.is_none() {
                first_contact = Some(t);
                eprintln!("First reconstructed contact {t:.3} s, pose {:?}, speed {:.3} m/s, request {:.3} m/s, steer {:.3}", car.state.position, car.state.velocity.length(), controller.speed, input.steer);
            }
            tick += 1;
        }
        let state = car.state;
        let reference_position = state.position + Vec3::Y * cop_height;
        assert!(state.position.is_finite() && state.velocity.is_finite());
        let bearing = |velocity: Vec3, delta: Vec3| {
            velocity
                .with_y(0.)
                .angle_between(delta.with_y(0.))
                .to_degrees()
        };
        let original_angle = bearing(sample.cop_velocity, sample.aim - sample.cop);
        let rust_angle = if tick == 0 {
            String::new()
        } else {
            format!(
                "{:.3}",
                bearing(state.velocity, controller.last_command_aim - state.position)
            )
        };
        if replay == Replay::OriginalStates {
            if tick == 0 {
                continue;
            }
            if let Some(road) = controller.aim.filter(|road| road.offset > 5.) {
                if let Some((left, right, height)) = controller.replay_road(&network, state.position) {
                    let facing = nfsmw_vehicle::forward(state.yaw);
                    let ahead = (road.point - state.position).dot(facing);
                    eprintln!("road-association {} unit {unit_id} lane {} route_offset={:.2} edges={left:.2}/{right:.2} height={height:.2} aim_ahead={ahead:.2} mode={}", sample.ms, road.lane, road.offset, controller.mode);
                }
            }
            if unit_id == 0 && sample.ms == 312031 {
                let road = controller.aim.expect("wide Rockport road route");
                let (left, right, height) = controller.replay_road(&network, state.position)
                    .expect("authored road profile");
                assert!(road.offset > 5. && left > 0. && right > 0. && height.abs() < 1.);
                assert_eq!(controller.mode, "Pursuing");
            }
            if unit_id == 2 && sample.ms == 321634 {
                let (left, right, _) = controller
                    .replay_road(&network, state.position)
                    .expect("authored road profile");
                assert!(left < 0. || right < 0.);
                assert_eq!(controller.mode, "Rejoining road");
            }
            let (close, visible, tangent, offset) = controller.replay_projection();
            close_matches += usize::from(close);
            let tangent = tangent.unwrap_or(Vec3::ZERO);
            let difference = bearing(
                sample.aim - sample.cop,
                controller.last_command_aim - state.position,
            );
            if unit_id == 3 && matches!(sample.ms, 336614 | 336748) {
                assert!(difference < 10., "lead cruiser lost the bend at {} ms", sample.ms);
            }
            if unit_id == 2 && matches!(sample.ms, 321634 | 327106 | 327638 | 328024) {
                // The command was held from the preceding Think. Bound the
                // approach and exit as well as the turn, without assuming
                // that the pose and command were captured simultaneously.
                let relative = (controller.speed / sample.request - 1.).abs();
                assert!(difference < 15. && relative < if sample.ms == 328024 { 0.2 } else { 0.1 },
                    "at {} ms: aim {difference} degrees, relative request error {relative}", sample.ms);
            }
            eprintln!("{},{:.3},{:.3},{original_angle:.3},{rust_angle},{difference:.3},{close},{visible},{:.4},{:.4},{:.3},{},{unit_id}",
                sample.ms, sample.request, controller.speed, tangent.x, tangent.z, offset.length(), controller.mode);
            continue;
        }
        assert!(
            state
                .velocity
                .with_y(0.)
                .dot(sample.cop_velocity.with_y(0.))
                > 0.,
            "reversed against recorded pursuit direction at {} ms",
            sample.ms
        );
        eprintln!(
            "{},{:.4},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{},{contact_ticks},{boundary_ticks},{original_angle:.3},{rust_angle},{}",
            sample.ms,
            tick as f32 * dt,
            sample.cop_velocity.length(),
            state.velocity.length(),
            sample.cop.distance(sample.target),
            reference_position.distance(sample.target),
            reference_position.distance(sample.cop),
            sample.request, controller.speed, input.throttle, input.brake, input.steer, state.gear,
            controller.mode
        );
    }
    if replay == Replay::OriginalStates {
        assert!(close_matches * 10 >= (samples.len() - 1) * 9,
            "unit {unit_id} selected close pursuit at {close_matches} of {} recorded close-action poses", samples.len() - 1);
    } else {
        let last = samples.last().unwrap();
        let finish = car.state.position + Vec3::Y * cop_height;
        let position_error = finish.distance(last.cop);
        let speed_error = (car.state.velocity.length() - last.cop_velocity.length()).abs();
        assert!(finish.distance(last.target) < first.cop.distance(first.target));
        assert!(position_error <= 15. && speed_error <= 5.,
            "recorded pursuit ended {position_error:.2} m from the original, speed error {speed_error:.2} m/s");
    }
    Ok(())
}
