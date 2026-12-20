//! Matched inputs through the actual player assembly and fixed-step solver.
use super::*;
use glam::Vec3;
use nfsmw_vehicle::{CollisionWorld, Input, Triangle, Vehicle, FIXED_DT};

#[derive(Debug, PartialEq)]
struct Run {
    speed_kmh: f32,
    height_m: f32,
    corner_x: f32,
    braking_kmh: f32,
    nitrous: Option<f32>,
}

fn drive(vehicle: &mut Vehicle, ground: &CollisionWorld, spray: bool) -> Run {
    let gas = Input {
        throttle: 1.,
        ..Default::default()
    };
    let mut tick = |input| {
        let pedals = vehicle.prepare_player_input(input);
        vehicle.step(pedals, FIXED_DT, ground);
        assert!(!vehicle.telemetry.boundary_blocked);
        assert!(vehicle.state.position.is_finite());
        vehicle.state
    };
    // Launch, accelerate, open nitrous from t=3 to 4.5s, then brake in a turn.
    for i in 0..839 {
        tick(Input {
            nitrous: spray && (360..540).contains(&i),
            ..gas
        });
    }
    let straight = tick(gas);
    for _ in 0..120 {
        tick(Input { steer: 0.6, ..gas });
    }
    let mut braking = Input {
        brake: 0.48,
        steer: 0.28,
        ..Default::default()
    };
    let corner = tick(braking);
    for _ in 0..118 {
        tick(braking);
    }
    braking.steer = 0.;
    let end = tick(braking);
    Run {
        speed_kmh: straight.speed * 3.6,
        height_m: straight.position.y,
        corner_x: corner.position.x,
        braking_kmh: end.speed * 3.6,
        nitrous: vehicle.nitrous_remaining(),
    }
}

#[test]
#[ignore = "uses local VLT profiles, meshes, collision shapes and engine data"]
fn installed_performance_effects() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let source = Source::open(&root)?;
    let attributes = std::fs::read(root.join("GLOBAL/attributes.bin"))?;
    let handling = crate::native_handling::read(&root, &attributes, 0)?
        .0
        .into_config();
    let road = |x: f32, z: f32| Vec3::new(x, 0., z);
    let world = CollisionWorld::new(vec![
        Triangle::new(road(-200., -500.), road(-200., 100.), road(200., -500.)),
        Triangle::new(road(200., -500.), road(-200., 100.), road(200., 100.)),
    ])?;
    let test = |selection: &Selection, spray| -> Result<Run, Box<dyn Error>> {
        let (unit, _) = selection.assemble(&root, &source)?;
        let mut vehicle =
            unit.unwrap()
                .build_vehicle(&world, (Vec3::ZERO, 0.), handling.clone(), true)?;
        let initial = vehicle.nitrous_remaining();
        let run = drive(&mut vehicle, &world, spray);
        vehicle.reset();
        assert_eq!(vehicle.nitrous_remaining(), initial);
        Ok(run)
    };
    let cars = rockport_assets::garage::catalog(&root)?;
    let mut errors = Vec::new();
    let mut packages = 0;
    let mut markers = 0;
    for car in cars {
        packages += car.upgrades.len();
        if let Err(reason) = check_car(&car, &test, &mut markers) {
            errors.push(format!("{}: {reason}", car.model));
        }
    }
    eprintln!("{packages} packages, {markers} individual Junkman applications");
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    Ok(())
}

fn check_car(
    car: &rockport_assets::garage::Car,
    test: &impl Fn(&Selection, bool) -> Result<Run, Box<dyn Error>>,
    markers: &mut usize,
) -> Result<(), Box<dyn Error>> {
    let detail = car.model == "GTI";
    let stock = Selection {
        model: car.model.clone(),
        automatic: true,
        ..Default::default()
    };
    let factory = test(&stock, true)?;
    assert_eq!(factory.nitrous, None);
    if detail {
        assert_eq!(test(&stock, false)?, factory);
    }
    eprintln!("{} stock {factory:?}", car.model);
    let mut fitted = stock.clone();
    let mut previous = BTreeMap::new();
    let changes = |a: &Run, b: &Run| {
        (a.speed_kmh - b.speed_kmh).abs() > 0.001
            || (a.braking_kmh - b.braking_kmh).abs() > 0.001
            || (a.corner_x - b.corner_x).abs() > 0.0001
            || (a.height_m - b.height_m).abs() > 0.00001
    };
    for item in &car.upgrades {
        let mut selected = stock.clone();
        selected.upgrades.insert(item.part.clone(), item.level);
        let run = test(&selected, true)?;
        if detail {
            eprintln!("{} {} {run:?}", item.part, item.level);
        }
        if !changes(&run, previous.get(&item.part).unwrap_or(&factory)) {
            return Err(format!("inert stage {item:?}").into());
        }
        fitted.upgrades.insert(item.part.clone(), item.level);
        previous.insert(item.part.clone(), run);
    }
    let best = test(&fitted, true)?;
    let no_spray = test(&fitted, false)?;
    eprintln!(
        "{} fully upgraded, NOS off {:.2}, NOS on {:.2} km/h",
        car.model, no_spray.speed_kmh, best.speed_kmh
    );
    if detail {
        assert_eq!(fitted.upgrades.len(), 7);
        assert!(best.speed_kmh > no_spray.speed_kmh);
    }
    assert_eq!(no_spray.nitrous, Some(1.));
    assert!(best.nitrous.is_some_and(|x| (0.0..1.).contains(&x)));
    for part in fitted.upgrades.keys() {
        let mut special = fitted.clone();
        special.junkman.insert(part.clone());
        let run = test(&special, true)?;
        if detail {
            eprintln!("Junkman {part} {run:?}");
        }
        if !changes(&run, &best) {
            return Err(format!("inert Junkman category {part}").into());
        }
        *markers += 1;
    }
    fitted.junkman = fitted.upgrades.keys().cloned().collect();
    test(&fitted, true)?;
    if !detail {
        return Ok(());
    }
    fitted.junkman.clear();
    for slider in [
        "steering",
        "handling",
        "brakes",
        "ride_height",
        "aerodynamics",
        "nitrous",
        "turbo",
    ] {
        let mut run = |setting| -> Result<Run, Box<dyn Error>> {
            let t = &mut fitted.tuning;
            *t = Tuning::default();
            *match slider {
                "steering" => &mut t.steering,
                "handling" => &mut t.handling,
                "brakes" => &mut t.brakes,
                "ride_height" => &mut t.ride_height,
                "aerodynamics" => &mut t.aerodynamics,
                "nitrous" => &mut t.nitrous,
                "turbo" => &mut t.turbo,
                _ => unreachable!(),
            } = setting;
            test(&fitted, true)
        };
        let (low, high) = (run(-5)?, run(5)?);
        eprintln!("{slider} -5 {low:?}\n{slider} +5 {high:?}");
        assert!(
            changes(&low, &high) && changes(&low, &best) && changes(&high, &best),
            "inert slider {slider}"
        );
        if slider == "nitrous" {
            assert!(low.nitrous > high.nitrous);
        }
        if slider == "ride_height" {
            assert!(high.height_m - low.height_m > 0.04);
        }
    }
    Ok(())
}
