use super::*;
use crate::pursuit_grounds::FLEET;
use nfsmw_vehicle::{Triangle, FIXED_DT};

fn pavement() -> CollisionWorld {
    let a = Vec3::new(-350., 0., -450.);
    let b = Vec3::new(350., 0., -450.);
    let c = Vec3::new(-350., 0., 450.);
    let d = Vec3::new(350., 0., 450.);
    CollisionWorld::new(vec![Triangle::new(a, c, b), Triangle::new(c, d, b)]).unwrap()
}

fn bend() -> Route {
    // 200 m straight, 60 m right-hand bend and a long run to the finish.
    let mut road = vec![Vec3::ZERO];
    for n in 0..=30 {
        let t = std::f32::consts::FRAC_PI_2 * n as f32 / 30.;
        road.push(Vec3::new(60. * (1. - t.cos()), 0., -200. - 60. * t.sin()));
    }
    road.push(Vec3::new(300., 0., -260.));
    Route::new(road, false).unwrap()
}

#[test]
fn catch_up_curves_have_bounded_signed_outputs_and_fade_at_the_finish() {
    assert_eq!(catch_up_pressure(0., Difficulty::Easy, false, 500.), 0.75);
    assert_eq!(
        catch_up_pressure(0.75, Difficulty::Hard, false, -75.),
        -0.75
    );
    assert_eq!(
        catch_up_pressure(0.75, Difficulty::Normal, false, 187.5),
        0.625
    );
    assert_eq!(
        catch_up_pressure(0.75, Difficulty::Easy, true, 187.5),
        0.625
    );
    assert_eq!(catch_up_pressure(1., Difficulty::Hard, false, 1000.), 0.25);
}

#[test]
fn skill_and_pressure_affect_approach_without_changing_car_limits() {
    let mut driver = Driver::new(1);
    let car = &FLEET[0];
    driver.configure(80, false);
    let base = driver.commitment(Difficulty::Normal, 0.);
    assert_eq!(base, driver.commitment(Difficulty::Normal, 200.));
    driver.configure(80, true);
    assert!(driver.commitment(Difficulty::Normal, 100.) > base);
    assert!(driver.commitment(Difficulty::Normal, -100.) < base);
    let easy = Pace::new(car, driver.commitment(Difficulty::Easy, 0.));
    let hard = Pace::new(car, driver.commitment(Difficulty::Hard, 0.));
    let road = bend();
    assert_eq!(hard.ceiling, easy.ceiling);
    assert!(hard.preview(&road, 130., 44., 0.1) > easy.preview(&road, 130., 44., 0.1));
    assert!(hard.preview(&road, 130., 44., 0.1) < hard.ceiling);
    assert!(hard.preview(&road, 130., 44., 0.1) > hard.preview(&road, 205., 44., 0.1));
    assert_eq!(hard.preview(&road, 450., 44., 0.1), hard.ceiling);
}

#[test]
fn pass_uses_free_side_and_yields_if_both_sides_blocked() {
    let world = pavement();
    let road = bend();
    let car = &FLEET[0];
    let vehicle = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap();
    let mut state = vehicle.state;
    state.speed = 28.;
    state.velocity.z = -28.;
    let driver = Driver::new(0);
    let body = |x, z| TrafficBody {
        state: State {
            position: Vec3::new(x, 0., z),
            ..vehicle.state
        },
        half_length: 2.5,
        half_width: 1.,
        lane: Some(1),
        blocked: true,
    };
    let plan = |traffic: &[TrafficBody]| {
        driver.choose_line(
            &road,
            0.,
            19.,
            0.,
            state,
            Vec3::NEG_Z,
            Mode::Sprint,
            traffic,
            &world,
            car,
            Pace::new(car, 0.7),
        )
    };
    let lead = body(0., -35.);
    let left = body(-3.5, 0.);
    let right = body(3.5, 0.);
    assert!(plan(&[lead, left]).offset > 2.);
    assert!(plan(&[lead, right]).offset < -2.);
    let blocked = plan(&[lead, left, right]);
    assert!(blocked.offset.abs() < 0.1);
    assert!(blocked.speed < state.speed);
}

#[test]
fn narrow_divider_changes_line_before_contact() {
    let mut world = pavement();
    let road = bend();
    let mut state = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap().state;
    state.speed = 44.;
    state.velocity.z = -44.;
    // Narrow vertical divider occupies the right edge of the car only.
    let a = Vec3::new(0.85, 0., -60.);
    let b = Vec3::new(1.40, 0., -60.);
    let c = Vec3::new(1.15, 4., -60.);
    world
        .set_static_geometry(vec![nfsmw_vehicle::static_collision::CollisionTriangle {
            triangle: Triangle::new(a, b, c),
            sector: 0,
            resource: 0,
            triangle_id: 0x80000000,
            owner: None,
            material: 0,
        }])
        .unwrap();
    let unit = &FLEET[1];
    let plan = Driver::new(1).choose_line(
        &road,
        0.,
        26.,
        0.,
        state,
        Vec3::NEG_Z,
        Mode::Drag,
        &[],
        &world,
        unit,
        Pace::new(unit, 0.7),
    );
    assert!(plan.offset.abs() > 2.);
    assert_eq!(plan.action, "Avoid");
}

#[test]
fn jump_lip_is_not_a_barrier_or_a_stop() {
    let mut world = pavement();
    let road = Route::new(
        vec![
            Vec3::ZERO,
            Vec3::new(0., 0., -60.),
            Vec3::new(0., -6., -69.),
            Vec3::new(0., -6., -180.),
        ],
        false,
    )
    .unwrap();
    let mut state = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap().state;
    state.position.z = -30.;
    state.speed = 25.;
    let a = Vec3::new(-8., -6., -62.);
    let b = Vec3::new(8., -6., -62.);
    let c = Vec3::new(0., 0., -62.);
    world
        .set_static_geometry(vec![nfsmw_vehicle::static_collision::CollisionTriangle {
            triangle: Triangle::new(a, b, c),
            sector: 0,
            resource: 0,
            triangle_id: 0x80000000,
            owner: None,
            material: 0,
        }])
        .unwrap();
    assert!(!wall_distance(&world, &road, 30., state, 1., 0.).is_finite());
    let pace = Pace::new(&FLEET[0], 0.5);
    assert!(pace.preview(&road, 30., 25., 0.1) >= 25.);
}

#[test]
fn exposed_edge_selects_higher_side_of_banked_takeoff() {
    let route = Route::new(vec![Vec3::ZERO, Vec3::NEG_Z * 100.], false).unwrap();
    for bank in [-0.04, 0.04] {
        let upper = |x, z| Vec3::new(x, x * bank, z);
        let a = upper(-10., 0.);
        let b = upper(10., 0.);
        let c = upper(-10., -40.);
        let d = upper(10., -40.);
        let mut world = CollisionWorld::new(vec![
            Triangle::new(a, c, b),
            Triangle::new(b, c, d),
            Triangle::new(
                Vec3::new(-10., -4., -40.),
                Vec3::new(0., -4., -80.),
                Vec3::new(10., -4., -40.),
            ),
        ])
        .unwrap();
        world
            .set_static_geometry(vec![nfsmw_vehicle::static_collision::CollisionTriangle {
                triangle: Triangle::new(c.with_y(0.08), d.with_y(0.08), Vec3::new(0., -4., -40.)),
                sector: 0,
                resource: 0,
                triangle_id: 0x80000000,
                owner: None,
                material: 0,
            }])
            .unwrap();
        assert_eq!(
            takeoff_plan(&world, &route, 0., 25., 3.),
            Some(Takeoff::Banked(3. * bank.signum()))
        );
        assert_eq!(takeoff_plan(&world, &route, 0., 7., 3.), None);
    }
}

#[test]
#[ignore = "requires installed NFS_MW_ROOT track and vehicles"]
fn installed_reverse_circuit_landing() -> Result<(), Box<dyn std::error::Error>> {
    installed_drive("race_bin_02/5_1_1_r_Circuit", "FORDGT", Difficulty::Normal)
}

#[test]
fn recovery_commands_reverse_then_brakes_for_obstacle() {
    let world = pavement();
    let route = bend();
    let car = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap();
    let mut driver = Driver::new(0);
    let mut run = |bodies: &[TrafficBody]| {
        driver.step(
            &car,
            &FLEET[0],
            &route,
            0.,
            0.,
            Difficulty::Normal,
            Mode::Sprint,
            bodies,
            &world,
            FIXED_DT,
        )
    };
    assert!((0..360).any(|_| run(&[]).throttle < 0.));
    let body = TrafficBody {
        state: State {
            position: Vec3::Z * 5.,
            ..car.state
        },
        half_length: 2.5,
        half_width: 1.,
        lane: None,
        blocked: true,
    };
    assert_eq!(run(&[body]).brake, 1.);
    assert_eq!(car.state.position, Vec3::ZERO);
}

#[allow(clippy::too_many_arguments)]
fn drive(
    car: &mut Vehicle,
    unit: &Unit,
    road: &Route,
    world: &CollisionWorld,
    mode: Mode,
    difficulty: Difficulty,
    bodies: &[TrafficBody],
    course: Option<&crate::racing::Course>,
) -> (f32, f32) {
    let mut distance = road.project(car.state.position, course.map_or(0., |c| c.grid_distance));
    let mut max_error = 0_f32;
    let mut driver = Driver::new(0);
    let mut gate = 0;
    if let Some(c) = course {
        let s = &c.src;
        driver.configure(
            s.skills.first().copied().unwrap_or(s.difficulty_level),
            s.catch_up,
        );
        driver.boss = s.boss;
    }
    let mut last_progress = 0.;
    let mut last_time = 0.;
    let mut min_gap = f32::INFINITY;
    let trace = std::env::var_os("RACE_TRACE").is_some();
    let probe = std::env::var("RACE_PROBE")
        .ok()
        .and_then(|s| s.parse::<f32>().ok());
    for tick in 0..((road.length() / 6. + 30.) / FIXED_DT) as usize {
        driver.progress = distance / road.length();
        let input = driver.step(
            car, unit, road, distance, 0., difficulty, mode, bodies, world, FIXED_DT,
        );
        let prev = car.state.position;
        car.step(input, FIXED_DT, world);
        let pos = car.state.position;
        distance = road.project(pos, distance);
        if let Some(c) = course {
            let control = c.gates[gate];
            distance = distance.min(control.distance + 4.);
            if control.crossing(prev, pos).is_some() {
                distance = control.distance;
                gate += 1;
            }
        }
        let error = pos.with_y(0.).distance(road.sample(distance).with_y(0.));
        max_error = max_error.max(error);
        let secs = tick as f32 * FIXED_DT;
        for body in bodies {
            if (body.state.position - pos)
                .dot(forward(body.state.yaw))
                .abs()
                < 4.6
            {
                let offset = (body.state.position - pos)
                    .dot(forward(body.state.yaw).cross(Vec3::Y))
                    .abs();
                min_gap = min_gap.min(offset);
            }
        }
        if trace && probe.is_some_and(|d| (distance - d).abs() < 12.) && tick % 15 == 0 {
            let loads = car.native_wheel_loads();
            let speeds = car
                .native_wheel_diagnostics()
                .map(|a| a.map(|w| w.omega_rad_s));
            eprintln!("Wheels {secs:.2} d={distance:.1} gear={} pedal={:.1} speed={:.1} loads={loads:.0?} omega={speeds:.1?} lateral={:.1} desired={:.1} hit={}",
                car.state.gear,input.throttle,car.state.speed,(pos-road.sample(distance)).dot(road.tangent(distance).cross(Vec3::Y)),driver.offset,car.telemetry.collided);
        }
        if trace && tick % 60 == 0 {
            if driver.mode == "Wall" {
                let channels = [-7., -5., -3., 0., 3., 5., 7.].map(|offset| {
                    wall_distance(
                        world,
                        road,
                        distance,
                        car.state,
                        unit.dimensions[0] * 0.5,
                        offset,
                    )
                });
                eprintln!(
                    "Half-width {:.1} m, offset {:.1} m, wall distances {channels:?}",
                    road.width(distance),
                    driver.offset
                );
            }
            eprintln!("{secs:.1} s {distance:.1} m lateral {error:.1} v {:.1} -> {:.1} steer {:.2} yaw {:.2} pitch {:.2} {} {:?} aim {:?}",
                car.state.speed, driver.target_speed, input.steer, car.state.yaw, car.state.pitch,
                driver.mode, pos, driver.aim);
        }
        if course.map_or(distance >= road.length() - 0.25, |c| gate == c.gates.len()) {
            eprintln!(
                "{} {difficulty:?} finished {:.1} m in {secs:.1}s, peak error {max_error:.1}m",
                unit.id,
                road.length()
            );
            assert!(
                min_gap >= unit.dimensions[0] * 0.5 + 1.,
                "overlap at {min_gap} m"
            );
            return (secs, max_error);
        }
        if distance > last_progress + 3. {
            last_progress = distance;
            last_time = secs;
        }
        if secs - last_time > 12. {
            break;
        }
    }
    panic!("{} stalled at {distance:.1}/{:.1} m {:?} heading {:.2}, target {:?}, ground {:?}, gate {gate}, action {}",
        unit.id, road.length(), car.state.position, car.state.yaw, driver.aim, car.telemetry, driver.mode);
}

#[test]
#[ignore = "requires NFS_MW_ROOT"]
fn installed_rivals_drive_same_solver() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let source = Source::open(&root)?;
    let index = source.attributes()?;
    let bytes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let handling = crate::native_handling::read(&root, &bytes, 0)?
        .0
        .into_config();
    let world = pavement();
    let road = bend();
    let mut failures = Vec::new();
    for (n, &id) in CARS.iter().enumerate() {
        let work = || -> Result<(), Box<dyn std::error::Error>> {
            let (unit, _) = installed(&source, &index, id)?;
            let mut car = unit.vehicle(&world, (Vec3::ZERO, 0.), handling.clone())?;
            assert!(car.ai_steering_lock_radians().is_some());
            if n < 4 {
                let (time, max_error) = drive(
                    &mut car,
                    &unit,
                    &road,
                    &world,
                    Mode::Sprint,
                    Difficulty::Normal,
                    &[],
                    None,
                );
                assert!(time < 32. && max_error < 6., "{id} {time} {max_error}");
            } else {
                for _ in 0..360 {
                    car.step(
                        Input {
                            throttle: 1.,
                            ..Input::default()
                        },
                        FIXED_DT,
                        &world,
                    );
                }
                assert!(car.state.speed > 2., "{id}: {}", car.state.speed);
            }
            Ok(())
        };
        if let Err(e) = work() {
            failures.push(format!("{id}: {e}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

#[test]
#[ignore = "requires NFS_MW_ROOT"]
fn installed_pass_stalled_starter_from_second_row() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let source = Source::open(&root)?;
    let (unit, _) = installed(&source, &source.attributes()?, "RX8")?;
    let bytes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let handling = crate::native_handling::read(&root, &bytes, 0)?
        .0
        .into_config();
    let world = pavement();
    let road = Route::new(vec![Vec3::ZERO, Vec3::NEG_Z * 360.], false)?;
    let mut car = unit.vehicle(&world, (Vec3::Z * 14., 0.), handling)?;
    let player = TrafficBody {
        state: State {
            position: Vec3::ZERO,
            ..car.state
        },
        half_length: 2.4,
        half_width: 1.,
        lane: None,
        blocked: false,
    };
    let mut driver = Driver::new(1);
    for _ in 0..600 {
        let input = driver.step(
            &car,
            &unit,
            &road,
            (-car.state.position.z).max(0.),
            0.,
            Difficulty::Normal,
            Mode::Sprint,
            &[player],
            &world,
            FIXED_DT,
        );
        car.step(input, FIXED_DT, &world);
        let pos = car.state.position;
        if pos.z.abs() < 4.6 {
            assert!(
                pos.x.abs() > 1. + 0.5 * unit.dimensions[0],
                "grid overlap {pos:?}"
            );
        }
    }
    assert!(
        car.state.position.z < -12.,
        "stalled at {:?} {}",
        car.state.position,
        driver.mode
    );
    Ok(())
}

#[test]
#[ignore = "requires NFS_MW_ROOT"]
fn installed_pass_on_drag_strip() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let source = Source::open(&root)?;
    let (unit, _) = installed(&source, &source.attributes()?, CARS[0])?;
    let bytes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let handling = crate::native_handling::read(&root, &bytes, 0)?
        .0
        .into_config();
    let world = pavement();
    let road = Route::new(vec![Vec3::ZERO, Vec3::NEG_Z * 360.], false)?;
    let mut car = unit.vehicle(&world, (Vec3::ZERO, 0.), handling)?;
    let stopped = TrafficBody {
        state: State {
            position: Vec3::NEG_Z * 180.,
            ..car.state
        },
        half_length: 2.4,
        half_width: 1.,
        lane: Some(1),
        blocked: true,
    };
    let (_, error) = drive(
        &mut car,
        &unit,
        &road,
        &world,
        Mode::Drag,
        Difficulty::Hard,
        &[stopped],
        None,
    );
    assert!(error < 5.);
    Ok(())
}

/// Isolate the driver and full force solver from streaming timing by loading
/// the sectors traversed by one route, including the event's barriers.
/// No player, traffic or dynamic props are spawned.
#[test]
#[ignore = "requires NFS_MW_ROOT"]
fn installed_course_drive() -> Result<(), Box<dyn std::error::Error>> {
    let id = std::env::var("RACE_EVENT").unwrap_or_else(|_| "race_bin_15/15_2_1_sprint".into());
    let name = std::env::var("RACE_CAR").unwrap_or_else(|_| CARS[0].into());
    let difficulty = match std::env::var("RACE_DIFFICULTY").as_deref() {
        Ok("Hard") => Difficulty::Hard,
        Ok("Easy") => Difficulty::Easy,
        _ => Difficulty::Normal,
    };
    installed_drive(&id, &name, difficulty)
}

#[test]
#[ignore = "requires NFS_MW_ROOT"]
fn installed_fordgt_easy_sprint() -> Result<(), Box<dyn std::error::Error>> {
    installed_drive("race_bin_10/10_2_1_sprint", "FORDGT", Difficulty::Easy)
}

#[test]
#[ignore = "requires NFS_MW_ROOT"]
fn installed_narrow_lane_bends() -> Result<(), Box<dyn std::error::Error>> {
    installed_drive("race_bin_07/7_2_3_p2p", "CORVETTEC6R", Difficulty::Normal)
}

#[test]
#[ignore = "requires NFS_MW_ROOT"]
fn installed_narrow_entrance_recovery() -> Result<(), Box<dyn std::error::Error>> {
    installed_drive("race_bin_01/4_2_1_sprint", "911TURBO", Difficulty::Hard)
}

#[test]
#[ignore = "requires NFS_MW_ROOT"]
fn installed_elevated_ramp_gap() -> Result<(), Box<dyn std::error::Error>> {
    installed_drive("race_bin_04/4_5_2_speedtrap", "FORDGT", Difficulty::Easy)
}

fn installed_drive(
    id: &str,
    name: &str,
    difficulty: Difficulty,
) -> Result<(), Box<dyn std::error::Error>> {
    use rockport_assets::sector::{SectorInfo, SectorLoader};
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let source = Source::open(&root)?;
    let (unit, _) = installed(&source, &source.attributes()?, name)?;
    let bytes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let handling = crate::native_handling::read(&root, &bytes, 0)?
        .0
        .into_config();
    let course = crate::racing::Course::load(&root, id)?;
    let road = &course.route;
    let mut loader = SectorLoader::new(&root)?;
    let mut scene = nfsmw_formats::collision::CollisionGeometry::default();
    let mut low = Vec3::splat(f32::INFINITY);
    let mut high = Vec3::splat(f32::NEG_INFINITY);
    for sector in loader.streaming_inventory()? {
        let a = Vec3::from(sector.bounds_min);
        let b = Vec3::from(sector.bounds_max);
        if !road
            .points
            .iter()
            .any(|&p| p.clamp(a, b).distance_squared(p) < 45. * 45.)
        {
            continue;
        }
        let part = loader.collision_geometry(sector.id)?;
        scene.triangles.extend(part.triangles);
        scene.walls.extend(part.walls);
        low = low.min(a);
        high = high.max(b);
    }
    let bounds = SectorInfo {
        id: 0,
        bounds_min: low.to_array(),
        bounds_max: high.to_array(),
    };
    let world = crate::ground_world::build(scene, &bounds, &bytes, vec![], vec![])?;
    if let Some(at) = std::env::var("RACE_PROBE")
        .ok()
        .and_then(|s| s.parse::<f32>().ok())
    {
        for i in -15..=5 {
            let d = at + 4. * i as f32;
            let heights = [-9., -7., -5., -3., -1., 0., 1., 3., 5., 7., 9.].map(|offset| {
                let p = point(road, d, offset);
                world
                    .ground_height(p, 5., 5.)
                    .map_or(f32::NAN, |height| height - p.y)
            });
            eprintln!("Section {d:.0} {:.1} {heights:.1?}", road.width(d));
        }
    }
    let mut car = unit.vehicle(&world, course.supported_grid(1, &world), handling)?;
    let mut faces = Vec::new();
    course.furniture(&mut nfsmw_render::Scene { meshes: vec![] }, &mut faces, 2);
    let world = if faces.is_empty() {
        world
    } else {
        let mut custom = CollisionWorld::unloaded();
        custom.set_static_geometry(faces)?;
        CollisionWorld::from_sectors(vec![world.into(), custom.into()])?
    };
    if let Some(d) = std::env::var("RACE_PROBE")
        .ok()
        .and_then(|s| s.parse::<f32>().ok())
    {
        let p = road.sample(d);
        let forward = road.tangent(d);
        let bounds = Vec3::new(6., 2., 6.);
        for face in world.static_triangles_near(p - bounds, p + bounds) {
            let t = face.triangle;
            let coords = [t.a, t.b, t.c].map(|x| {
                let q = x - p;
                [q.dot(forward.cross(Vec3::Y)), q.y, q.dot(forward)]
            });
            eprintln!(
                "Contact resource {:x} shape {:x} {coords:.1?}",
                face.resource, face.triangle_id
            );
        }
    }
    eprintln!("Racing {id} on {} m of road", road.length());
    let _ = drive(
        &mut car,
        &unit,
        road,
        &world,
        course.event.mode,
        difficulty,
        &[],
        Some(&course),
    );
    Ok(())
}
