use glam::{Mat4, Vec3};
use nfsmw_render::{Driver, DrivingFrame, DrivingInput, Scene};
use nfsmw_vehicle::FIXED_DT;
use rockport_assets::catalog::Catalog;
use rockport_document::{Document, SceneKind};
use rockport_runtime::{project, traffic_grounds};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn scenario() -> Document {
    let mut document = Document::default();
    document.project.world_profile = SceneKind::TrafficTestingGrounds.profile().into();
    document.add_layer("Main");
    document
}

fn part(scene: &Scene, frame: &DrivingFrame, prefix: &str) -> Mat4 {
    let transform = frame
        .mesh_transforms
        .iter()
        .find(|m| scene.meshes[m.mesh_index].name.starts_with(prefix))
        .unwrap_or_else(|| panic!("Missing {prefix}"));
    Mat4::from_cols_array_2d(&transform.matrix)
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_all_trailers_pivot_on_the_cab_and_settle_after_a_turn() -> Result<()> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut doc = scenario();
    doc.project.extra.insert(
        traffic_grounds::DRIVE_FIELD.into(),
        serde_json::json!({"start":10068, "goal":10070, "autonomous":false}),
    );
    let pin = Vec3::new(0., 0.927, 2.942);
    for (suffix, offset) in [
        ("A", 7.306),
        ("B", 8.305),
        ("CON", 7.070),
        ("CRATE", 7.070),
        ("CMT", 7.070),
        ("LOG", 6.394),
    ] {
        doc.project.extra.insert(
            traffic_grounds::TARGET_FIELD.into(),
            format!("SEMI{suffix}").into(),
        );
        let mut play = project::prepare(&root, &doc, &Catalog { entries: vec![] })?;
        let name = format!("TRAILER{suffix}_KIT00_");
        let tire = format!("{name}FRONT_TIRE_A");
        let body = format!("{name}BODY_A");
        let scene = &play.scene;
        let driver = &mut play.driver;
        let mut centers = Vec::new();
        for mesh in scene.meshes.iter().filter(|m| m.name.starts_with(&tire)) {
            centers.extend(mesh.vertices.iter().map(|v| Vec3::from(v.position)));
        }
        let low = centers
            .iter()
            .copied()
            .fold(Vec3::splat(f32::INFINITY), Vec3::min);
        let high = centers
            .iter()
            .copied()
            .fold(Vec3::splat(f32::NEG_INFINITY), Vec3::max);
        let axle = (low + high) * 0.5;
        let bogie = match suffix {
            "A" => 3.25,
            "B" => 4.4,
            _ => 5.9,
        };
        assert!(
            low.y.abs() < 0.01 && axle.x.abs() < 0.05 && (axle.z - offset - bogie).abs() < 0.02,
            "{suffix} tire bounds {low:?}..{high:?}"
        );
        let mut peak = 0_f32;
        let mut last = 0_f32;
        for tick in 0..540 {
            driver.step(
                DrivingInput {
                    throttle: 1.,
                    steering: if (180..300).contains(&tick) { 0.22 } else { 0. },
                    ..Default::default()
                },
                FIXED_DT,
            );
            if tick % 10 != 0 {
                continue;
            }
            let frame = driver.frame();
            let cab = part(scene, &frame, "SEMI_KIT00_BODY_A");
            let tow = part(scene, &frame, &body);
            assert!(
                cab.transform_point3(pin)
                    .distance(tow.transform_point3(pin))
                    < 0.002
            );
            let relative = cab.inverse() * tow;
            let rear = relative.transform_vector3(Vec3::Z);
            last = rear.x.atan2(rear.z).abs();
            assert!(last <= 80.55_f32.to_radians() && rear.y.abs() <= 11_f32.to_radians().sin());
            peak = peak.max(last);
        }
        eprintln!(
            "SEMI{suffix} swing peak {:.2}°, final {:.2}°",
            peak.to_degrees(),
            last.to_degrees()
        );
        assert!(
            peak > 0.01 && last < peak,
            "{suffix} trailer failed to follow cab"
        );
        driver.reset();
        let frame = driver.frame();
        assert_eq!(
            part(scene, &frame, "SEMI_KIT00_BODY_A"),
            part(scene, &frame, &body)
        );
    }
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_traffic_detects_the_trailer_before_the_cab() -> Result<()> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut doc = scenario();
    let catalog = Catalog { entries: vec![] };
    let convoy = |offset: f32| {
        serde_json::json!([
            {"vehicle":"TRAFTAXI", "start":10068, "goal":10070},
            {"vehicle":"SEMILOG", "start":10068, "goal":10070, "offset":offset, "stationary":true}
        ])
    };
    doc.project
        .extra
        .insert(traffic_grounds::SCENARIO_FIELD.into(), convoy(9.));
    let error = project::prepare(&root, &doc, &catalog)
        .err()
        .expect("taxi inside the trailer");
    assert!(error.to_string().contains("overlaps"), "{error}");
    doc.project
        .extra
        .insert(traffic_grounds::SCENARIO_FIELD.into(), convoy(18.5));
    let mut play = project::prepare(&root, &doc, &catalog)?;
    play.driver.step(DrivingInput::default(), FIXED_DT);
    let mut cars = play.driver.traffic_decisions();
    let taxi = cars.next().unwrap();
    let cab = cars.next().unwrap();
    let lead = taxi
        .lead
        .expect("trailer should be within the 12 m detection range");
    assert!(cab.position.distance(taxi.position) > 12.);
    assert!(lead.distance(taxi.position) <= 12. && taxi.target_speed < 2.);
    assert!(!taxi.incident && !cab.incident);
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_released_logs_can_hit_a_vehicle_alongside() -> Result<()> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    for vehicle in ["SEMILOG", "SEMICRATE"] {
        let mut doc = scenario();
        doc.project.extra.insert(
            traffic_grounds::SCENARIO_FIELD.into(),
            serde_json::json!([
                {"vehicle":vehicle, "start":10068, "goal":10070, "stationary":true, "offset":8.},
                {"vehicle":"TRAFTAXI", "start":10068, "goal":10070, "stationary":true, "lateral_offset_m":-4.75}
            ]),
        );
        doc.project
            .extra
            .insert(traffic_grounds::SCENARIO_SPEED_FIELD.into(), 180.into());
        let mut play = project::prepare(&root, &doc, &Catalog { entries: vec![] })?;
        let mut truck_hit = None;
        let mut taxi_hit = None;
        for tick in 0..180 {
            play.driver.step(DrivingInput::default(), FIXED_DT);
            let mut cars = play.driver.traffic_decisions();
            let truck = cars.next().unwrap();
            let taxi = cars.next().unwrap();
            if truck.incident {
                truck_hit.get_or_insert(tick);
            }
            if taxi.incident {
                taxi_hit.get_or_insert(tick);
            }
        }
        eprintln!("{vehicle} rear hit {truck_hit:?}, adjacent taxi hit {taxi_hit:?}");
        assert!(truck_hit.is_some());
        if vehicle == "SEMILOG" {
            assert!(
                taxi_hit > truck_hit,
                "the released load should reach the taxi"
            );
        } else {
            assert!(
                taxi_hit.is_none(),
                "a fixed deck must leave the taxi untouched"
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_trailer_rear_impact_releases_only_independent_loads() -> Result<()> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut missed = Vec::new();
    for suffix in ["LOG", "B", "CRATE", "CMT", "CON"] {
        let mut doc = scenario();
        doc.project.extra.insert(
            traffic_grounds::SCENARIO_FIELD.into(),
            serde_json::json!([{
                "vehicle":format!("SEMI{suffix}"), "start":10068, "goal":10070, "stationary":true
            }]),
        );
        doc.project
            .extra
            .insert(traffic_grounds::SCENARIO_SPEED_FIELD.into(), 180.into());
        let mut play = project::prepare(&root, &doc, &Catalog { entries: vec![] })?;
        let d = &mut play.driver;
        let body = format!("TRAILER{suffix}_KIT00_BODY_A");
        let cargo = format!("TRAILER{suffix}_KIT00_ATTACHMENT1_A");
        let separated = |frame: DrivingFrame| {
            let load = part(&play.scene, &frame, &cargo);
            assert!(load.is_finite());
            !load.abs_diff_eq(part(&play.scene, &frame, &body), 1e-4)
        };
        assert!(!separated(d.frame()));
        let mut first = None;
        for tick in 0..240 {
            d.step(DrivingInput::default(), FIXED_DT);
            let car = d.traffic_decisions().next().unwrap();
            if car.incident {
                first.get_or_insert(tick);
            }
            assert!(d.vehicle.state.velocity.is_finite() && car.position.is_finite());
        }
        eprintln!("SEMI{suffix} rear impact tick {first:?}");
        if !first.is_some_and(|t| t > 0) || separated(d.frame()) != matches!(suffix, "LOG" | "B") {
            missed.push(suffix);
        }
        d.reset();
        assert!(!separated(d.frame()));
    }
    assert!(
        missed.is_empty(),
        "unexpected rear approach or release on {missed:?}"
    );
    Ok(())
}
