//! Installed original placements through the full BMW runtime; no parity claim.
#[path = "../examples/support/m63_fixture.rs"]
mod fixture;
use glam::Vec3;
use nfsmw_render::{Driver, DrivingInput};
use nfsmw_vehicle::FIXED_DT;

#[test]
#[ignore = "requires NFS_MW_ROOT installed assets"]
fn every_playable_rockport_placement_publishes_restores_and_evicts() -> fixture::Result<()> {
    use rockport_assets::sector::SectorLoader;
    use std::collections::{BTreeMap, BTreeSet};

    let root =
        std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?);
    let (_, mut drive, _) = rockport_runtime::drive::load(&root)?;
    let mut loader = SectorLoader::new(&root)?;
    let sector_ids: Vec<_> = loader.streaming_inventory()?.iter().map(|s| s.id).collect();
    let mut placements = BTreeSet::new();
    let mut supplemental = 0;
    let mut models = BTreeSet::new();
    let mut pairs = BTreeSet::new();
    let runtime = &mut drive.props;
    assert_eq!(sector_ids.len(), 605);
    for sector in sector_ids {
        let sources = loader.load_prop_registrations(sector)?;
        if sources.is_empty() {
            continue;
        }
        let mut centers = BTreeMap::new();
        for source in &sources {
            let id = source.identity.registration_offset as u64;
            supplemental += usize::from(
                source.identity.registration_offset & rockport_assets::props::SCENERY_BODY_ID != 0,
            );
            assert!(placements.insert(id), "duplicate registration {id}");
            centers.insert(
                id,
                source
                    .original_pose
                    .transform_point3(source.placed_center()),
            );
            models.insert((source.model_name.clone(), source.solid_keys[0]));
            pairs.insert((source.attribute_key, source.collision_key));
        }
        runtime.sync(sources, 0.);
        assert_eq!(runtime.bodies.len(), centers.len(), "sector {sector}");
        for body in &mut runtime.bodies {
            body.body.position[0] += 1.;
            body.body.velocity[0] = 5.;
        }
        runtime.reset();
        assert_eq!(
            runtime.bodies.len(),
            centers.len(),
            "reset in sector {sector}"
        );
        for body in &runtime.bodies {
            assert_eq!(
                Vec3::from(body.body.position),
                centers[&body.id],
                "registration {}",
                body.id
            );
            assert_eq!(body.body.velocity, [0.; 3]);
        }
        runtime.sync([], 1.);
        assert!(runtime.originals.is_empty() && runtime.bodies.is_empty());
    }
    println!(
        "placements={} supplemental={supplemental} models={} pairs={}",
        placements.len(),
        models.len(),
        pairs.len()
    );
    assert_eq!(supplemental, 482);
    assert_eq!(
        (placements.len(), models.len(), pairs.len()),
        (13_354, 213, 198)
    );
    Ok(())
}

#[test]
#[ignore = "requires installed street furniture and streamed Rockport sectors"]
fn street_furniture_at_original_placements() -> fixture::Result<()> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut failures = Vec::new();
    for (sector, registration, kmh, breaks) in [
        (146, 159817472, 60., true),
        (141, 157291264, 60., false),
        (146, 159816896, 100., true),
        (162, 169910000, 60., true),
        (1608, 510196384, 60., false),
    ] {
        let mut f = fixture::load_registration(&root, sector, registration)?;
        let id = registration as u64;
        let start = f.drive.vehicle.state.position;
        f.drive
            .vehicle
            .diagnostic_initial_motion(f.toward * (kmh / 3.6), Vec3::ZERO)?;
        let mut hit = false;
        let mut peak = 0f32;
        for _ in 0..120 {
            f.drive.step(DrivingInput::default(), FIXED_DT);
            hit |= f
                .drive
                .props
                .last_report
                .impacts
                .iter()
                .any(|i| i.id == id && i.impulse > 0.);
            let car = &f.drive.vehicle.state;
            assert!(car.velocity.is_finite() && car.position.is_finite());
            peak = peak.max(car.velocity.length() * 3.6);
        }
        let removed = !f.drive.props.bodies.iter().any(|b| b.id == id);
        println!("{} sector={sector} registration={id} hit={hit} removed={removed} peak_kmh={peak} travel_m={}",f.source.model_name,start.distance(f.drive.vehicle.state.position));
        if !hit || peak >= kmh + 10. || removed != breaks {
            failures.push(registration);
        }
        f.drive.props.reset();
        assert!(f
            .drive
            .props
            .bodies
            .iter()
            .any(|b| b.id == id && b.body.velocity == [0.; 3]));
    }
    assert!(failures.is_empty(), "{failures:?}");
    Ok(())
}

#[test]
#[ignore = "requires NFS_MW_ROOT installed assets; loads two original sectors"]
fn original_world_impacts_and_restoration() -> fixture::Result<()> {
    let root =
        std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?);
    for sector in [171, 744] {
        for kmh in [20., 60., 120., 180.] {
            let mut f = fixture::load(&root, sector)?;
            assert!(!f.scene.meshes.is_empty());
            let id = f.source.identity.registration_offset as u64;
            let source = f
                .drive
                .props
                .bodies
                .iter()
                .find(|p| p.id == id)
                .unwrap()
                .body
                .clone();
            assert!(!source.awake);
            f.drive
                .vehicle
                .diagnostic_initial_motion(f.toward * (kmh / 3.6), Vec3::ZERO)?;
            let mut impacted = false;
            let mut displacement = 0_f32;
            for _ in 0..240 {
                f.drive.step(DrivingInput::default(), FIXED_DT);
                impacted |= f
                    .drive
                    .props
                    .last_report
                    .impacts
                    .iter()
                    .any(|hit| hit.id == id && hit.impulse > 0.);
                let body = &f
                    .drive
                    .props
                    .bodies
                    .iter()
                    .find(|p| p.id == id)
                    .unwrap()
                    .body;
                assert!(Vec3::from(body.position).is_finite());
                assert!(Vec3::from(body.velocity).is_finite());
                assert!(Vec3::from(body.angular_velocity).is_finite());
                assert!(f.drive.vehicle.state.position.is_finite());
                displacement =
                    displacement.max(Vec3::from(body.position).distance(source.position.into()));
            }
            assert!(
                impacted && displacement > 0.01,
                "sector {sector}, {kmh} km/h: hit={impacted}, moved={displacement}"
            );
            f.drive.props.reset();
            let reset = &f
                .drive
                .props
                .bodies
                .iter()
                .find(|p| p.id == id)
                .unwrap()
                .body;
            assert_eq!(reset.position, source.position);
            assert_eq!(reset.velocity, [0.; 3]);
            assert!(!reset.awake);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires NFS_MW_ROOT installed Rockport sectors"]
fn original_roadside_registrations_contact_at_high_speed() -> fixture::Result<()> {
    use rockport_assets::props::PropKind;
    let root =
        std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?);
    for (sector, registration) in [(154, 165615584), (242, 177735216)] {
        let mut f = fixture::load_registration(&root, sector, registration)?;
        let id = registration as u64;
        for _ in 0..2 {
            let mut contacted = false;
            let mut peak_drum_spin = 0_f32;
            let position = f.drive.vehicle.state.position;
            let yaw = f.drive.vehicle.state.yaw;
            f.drive
                .vehicle
                .diagnostic_initial_motion(f.toward * (250. / 3.6), Vec3::ZERO)?;
            for _ in 0..60 {
                f.drive.step(DrivingInput::default(), FIXED_DT);
                contacted |= f
                    .drive
                    .props
                    .last_report
                    .impacts
                    .iter()
                    .any(|hit| hit.id == id);
                assert!(f.drive.vehicle.state.position.is_finite());
                assert!(f.drive.vehicle.state.velocity.is_finite());
                assert!(!f.drive.vehicle.telemetry.boundary_blocked);
                if let Some(body) = f.drive.props.bodies.iter().find(|body| body.id == id) {
                    peak_drum_spin =
                        peak_drum_spin.max(Vec3::from(body.body.angular_velocity).length());
                }
            }
            assert!(contacted, "original registration {registration} was missed");
            let intact = f.drive.props.bodies.iter().any(|body| body.id == id);
            assert_eq!(intact, f.source.kind != PropKind::ChevronSign);
            if intact {
                assert!(peak_drum_spin > 0.01, "drum did not rotate after impact");
            }
            f.drive.props.reset();
            f.drive.vehicle.diagnostic_place_native(position, yaw)?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires NFS_MW_ROOT original registration and scenery assets"]
fn every_admitted_generic_resource_restores_original_pose_and_releases_residency(
) -> fixture::Result<()> {
    use rockport_assets::props::{PropCatalog, PropKind};
    use std::io::{Read, Seek, SeekFrom};
    let root =
        std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?);
    let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
    let attributes = std::fs::read(root.join("GLOBAL/attributes.bin"))?;
    let catalog = PropCatalog::from_sources(&track, &attributes)?;
    let mut stream = std::fs::File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let mut representatives = std::collections::BTreeMap::new();
    for section in nfsmw_formats::scenery::directory(&track, stream.metadata()?.len() as usize)? {
        stream.seek(SeekFrom::Start(section.stream_offset as u64))?;
        let mut bytes = vec![0; section.stream_bytes];
        stream.read_exact(&mut bytes)?;
        for source in catalog.sector_records(section.id, &bytes, section.stream_offset)? {
            if source.kind == PropKind::GenericMovable && source.barrel.is_none() {
                representatives
                    .entry((source.attribute_key, source.collision_key))
                    .or_insert(source);
            }
        }
    }
    assert_eq!(representatives.len(), 83);
    assert!(representatives
        .contains_key(&(0xae27_4928, rockport_assets::props::STRIPED_DRUM_COLLISION,)));
    for source in representatives.into_values() {
        let mut runtime = rockport_runtime::props::PropRuntime::default();
        runtime.sync([source.clone()], 0.);
        assert_eq!(runtime.bodies.len(), 1);
        let original = runtime.bodies[0].body.clone();
        if let Some(shape) = &source.compound {
            let body = &runtime.bodies[0];
            assert_eq!(
                body.contact_shapes.as_ref().unwrap().len(),
                shape
                    .boxes
                    .iter()
                    .filter(|part| part.dynamic_enabled)
                    .count()
            );
            assert_eq!(
                body.world_shapes.as_ref().unwrap().len(),
                shape.boxes.iter().filter(|part| part.world_enabled).count()
            );
            assert_eq!(
                body.ground_probes.as_ref().map_or(0, Vec::len),
                shape.ground_points_native.len()
            );
            assert_eq!(
                body.pin.as_ref().map(|pin| pin.threshold),
                source.guarded_release.filter(|r| *r > 0.)
            );
        }
        if !source.vehicle_unaffected {
            // Solver passivity fixture with original prop mass/inertia/shape;
            // full BMW original-pose scenarios are exported separately.
            use glam::Quat;
            use nfsmw_vehicle::{dynamic_props, static_collision::Primitive, CollisionWorld};
            let energy = |b: &nfsmw_vehicle::native_rigidbody::NativeRigidBody| {
                let w = Quat::from_array(b.quaternion).conjugate() * Vec3::from(b.angular_velocity);
                0.5 * (Vec3::from(b.velocity).length_squared() / b.inverse_mass
                    + (w * w).dot(b.local_inertia.into()))
            };
            let mut world = CollisionWorld::unloaded();
            world.set_residency_bounds(Vec3::splat(-1000.), Vec3::splat(1000.))?;
            for speed in [20., 60., 120., 180.] {
                for lateral in [0., source.half_extents.x * 0.6] {
                    let mut props = runtime.bodies.clone();
                    props[0].body.position = [lateral, 0., 0.];
                    props[0].body.quaternion = Quat::IDENTITY.to_array();
                    props[0].body.refresh_orientation();
                    let mut old = original.clone();
                    old.position = [0., 0., -(2. + source.half_extents.z + 0.01)];
                    old.quaternion = Quat::IDENTITY.to_array();
                    old.inverse_mass = 1. / 1300.;
                    old.local_inertia = [5525., 6500., 1625.];
                    old.velocity = [0., 0., speed / 3.6];
                    old.awake = true;
                    old.refresh_orientation();
                    let mut car = old.clone();
                    car.integrate(FIXED_DT);
                    let before = energy(&car);
                    let momentum = Vec3::from(car.velocity) / car.inverse_mass;
                    let report = dynamic_props::step(
                        &mut props,
                        &mut car,
                        &old,
                        &[Primitive::Box {
                            center: Vec3::ZERO,
                            rotation: Quat::IDENTITY,
                            half: Vec3::new(1., 0.5, 2.),
                        }],
                        &world,
                        FIXED_DT,
                        0.,
                    );
                    assert_eq!(
                        report.impacts.len(),
                        1,
                        "{} at {speed}, lateral {lateral}",
                        source.model_name
                    );
                    let prop = &props[0].body;
                    assert!(Vec3::from(prop.velocity).is_finite());
                    assert!(Vec3::from(prop.angular_velocity).is_finite());
                    assert!(energy(&car) + energy(prop) <= before * 1.00001);
                    let after = Vec3::from(car.velocity) / car.inverse_mass
                        + Vec3::from(prop.velocity) / prop.inverse_mass;
                    assert!(after.distance(momentum) < 0.1);
                }
            }
        }
        assert_eq!(
            Vec3::from(original.position),
            source
                .original_pose
                .transform_point3(source.placed_center())
        );
        assert_eq!(
            runtime.bodies[0].vehicle_feedback,
            if source.vehicle_unaffected {
                nfsmw_vehicle::dynamic_props::VehicleFeedback::Unaffected
            } else {
                nfsmw_vehicle::dynamic_props::VehicleFeedback::TwoWay
            }
        );
        runtime.bodies[0].body.position[0] += 5.;
        runtime.bodies[0].body.velocity = [1., 2., 3.];
        runtime.bodies[0].body.awake = true;
        runtime.reset();
        assert_eq!(runtime.bodies[0].body.position, original.position);
        assert_eq!(runtime.bodies[0].body.quaternion, original.quaternion);
        assert_eq!(runtime.bodies[0].body.velocity, [0.; 3]);
        assert!(!runtime.bodies[0].body.awake);
        runtime.sync([], 1.);
        assert!(runtime.bodies.is_empty());
        assert!(runtime.originals.is_empty());
        runtime.sync([source], 2.);
        assert_eq!(runtime.bodies.len(), 1);
        assert_eq!(runtime.bodies[0].body.position, original.position);
    }
    Ok(())
}
