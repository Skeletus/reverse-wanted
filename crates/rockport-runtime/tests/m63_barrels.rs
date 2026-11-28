//! Installed original barrel resources through the shared solver/sequence path.
//! Force-free diagnostic approaches are not original-game trajectory evidence.
use glam::{Mat4, Quat, Vec3};
use nfsmw_render::SceneUpdate;
use nfsmw_vehicle::{
    dynamic_props, native_rigidbody::NativeForceAccumulator, static_collision::Primitive,
    CollisionWorld, FIXED_DT,
};
use rockport_assets::{
    destruction::{CRASH_BARREL_COLLISION, WATER_BARREL_COLLISION},
    sector::SectorLoader,
};
use rockport_runtime::props::PropRuntime;
use serde_json::json;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn source_visible(runtime: &PropRuntime, sector: u32) -> bool {
    runtime.render_updates().iter().any(|u| matches!(u, SceneUpdate::InstanceTransforms {id,transforms} if *id==sector && transforms.iter().any(|t|t.visible)))
}

#[test]
#[ignore = "requires installed original assets via NFS_MW_ROOT"]
fn original_barrel_release_sequence_reset_and_streaming() -> Result<()> {
    let root =
        std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?);
    let (_, mut drive, _) = rockport_runtime::drive::load(&root)?;
    drive.vehicle.diagnostic_place_native(Vec3::ZERO, 0.)?;
    let template = drive
        .vehicle
        .diagnostic_native_body()
        .ok_or("BMW native body absent")?;
    let response = drive
        .vehicle
        .diagnostic_collision_response()
        .ok_or("BMW response absent")?;
    let q = Quat::from_array(template.quaternion);
    let p = Vec3::from(template.position);
    let world_primitives = drive.vehicle.static_collision_primitives_world();
    let primitives: Vec<_> = world_primitives
        .iter()
        .map(|s| match *s {
            Primitive::Box {
                center,
                rotation,
                half,
            } => Primitive::Box {
                center: q.conjugate() * (center - p),
                rotation: q.conjugate() * rotation,
                half,
            },
            Primitive::Sphere { center, radius } => Primitive::Sphere {
                center: q.conjugate() * (center - p),
                radius,
            },
        })
        .collect();
    let toward = nfsmw_vehicle::forward(0.);
    let side = Vec3::Y.cross(toward);
    let front = world_primitives
        .iter()
        .map(|s| match *s {
            Primitive::Box {
                center,
                rotation,
                half,
            } => center.dot(toward) + (rotation.conjugate() * toward).abs().dot(half),
            Primitive::Sphere { center, radius } => center.dot(toward) + radius,
        })
        .fold(f32::NEG_INFINITY, f32::max);
    let height = world_primitives
        .iter()
        .map(|s| match *s {
            Primitive::Box { center, .. } | Primitive::Sphere { center, .. } => center.y,
        })
        .sum::<f32>()
        / world_primitives.len() as f32;
    let world = CollisionWorld::empty_resident_sector(Vec3::splat(-10000.), Vec3::splat(10000.))?;
    let mut loader = SectorLoader::new(&root)?;
    let catalog = loader.prop_catalog();
    let mut runtime = PropRuntime::default();
    runtime.preload_barrels(&root, catalog.barrel_resources().cloned())?;
    let mut cases = Vec::new();
    for (sector, key, fragment_count) in [
        (154, CRASH_BARREL_COLLISION, 2),
        (2048, WATER_BARREL_COLLISION, 0),
    ] {
        let native_source = loader
            .load_prop_registrations(sector)?
            .into_iter()
            .find(|s| s.collision_key == key)
            .ok_or("original barrel registration absent")?;
        runtime.sync([native_source.clone()], 0.);
        assert_eq!(runtime.bodies.len(), 1);
        assert_eq!(
            Vec3::from(runtime.bodies[0].body.position),
            native_source
                .original_pose
                .transform_point3(native_source.local_center)
        );
        assert!(runtime.bodies[0].pin.as_ref().unwrap().pinned);
        runtime.sync([], 0.);
        for speed in [5_f32, 20., 60., 120.] {
            for (name, lateral, angle) in [
                ("centered", 0., 0.),
                ("lateral", 0.65, 0.),
                ("oblique", 0., 0.6),
            ] {
                let rotation = Quat::from_rotation_y(angle);
                let extent = (rotation.conjugate() * toward)
                    .abs()
                    .dot(native_source.half_extents);
                let target = toward * (front + extent + 0.08) + side * lateral + Vec3::Y * height;
                let mut source = native_source.clone();
                source.original_pose = Mat4::from_rotation_translation(
                    rotation,
                    target - rotation * source.local_center,
                );
                let id = source.identity.registration_offset as u64;
                runtime.sync([source.clone()], 1000.);
                runtime.reset();
                let initial = runtime.bodies[0].body.clone();
                let mut car = template.clone();
                car.velocity = (toward * (speed / 3.6)).to_array();
                car.angular_velocity = [0.; 3];
                car.forces = NativeForceAccumulator::default();
                car.awake = true;
                let mut releases = 0;
                let mut contacts = 0;
                let mut loads = 0;
                let mut effects = Vec::new();
                let mut hits = Vec::new();
                let mut peak_yaw = 0_f32;
                let mut peak_particle_quads = 0_usize;
                for tick in 0..480 {
                    let old = car.clone();
                    car.integrate(FIXED_DT);
                    let report = dynamic_props::step_with_vehicle_response(
                        &mut runtime.bodies,
                        &mut car,
                        &old,
                        &primitives,
                        &world,
                        FIXED_DT,
                        0.,
                        response,
                    );
                    for hit in &report.impacts {
                        if hit.id == id {
                            contacts += 1;
                            releases += usize::from(hit.released);
                            hits.push(json!({"tick":tick,"released":hit.released,"normal_speed":hit.relative_normal_speed,"impulse":hit.impulse,"vehicle_impulse":hit.vehicle_linear_impulse.to_array(),"prop_impulse":hit.prop_linear_impulse.to_array(),"vehicle_delta_omega":hit.vehicle_delta_angular_velocity.to_array()}));
                        }
                    }
                    runtime.record(report);
                    for update in runtime.take_render_updates() {
                        if let SceneUpdate::Load { .. } = update {
                            loads += 1;
                        }
                    }
                    effects.extend(runtime.take_effect_requests().into_iter().map(|r|json!({"name":r.resource_name,"marker":format!("{:08x}",r.marker_key),"action":r.action_index})));
                    if let SceneUpdate::Particles { batches } =
                        runtime.particle_render_updates(Vec3::X, Vec3::Y)
                    {
                        peak_particle_quads = peak_particle_quads
                            .max(batches.iter().map(|b| b.mesh.vertices.len() / 4).sum());
                    }
                    peak_yaw = peak_yaw.max(car.angular_velocity[1].abs());
                    assert!(
                        Vec3::from(car.position).is_finite()
                            && Vec3::from(car.velocity).is_finite()
                    );
                    assert!(runtime
                        .bodies
                        .iter()
                        .all(|b| Vec3::from(b.body.position).is_finite()
                            && Vec3::from(b.body.velocity).is_finite()
                            && Vec3::from(b.body.angular_velocity).is_finite()));
                }
                assert!(contacts > 0, "{key:08x} {speed} {name}: no actual contact");
                let should_release = speed >= 60.;
                assert_eq!(
                    releases,
                    usize::from(should_release),
                    "{key:08x} {speed} {name}: once-only release"
                );
                assert_eq!(
                    loads,
                    if should_release { fragment_count } else { 0 },
                    "fragment uploads"
                );
                assert_eq!(
                    source_visible(&runtime, sector),
                    !(should_release && fragment_count > 0)
                );
                assert!(
                    effects.len() <= usize::from(should_release),
                    "effect request replay"
                );
                assert!(
                    effects.iter().all(|e| e["name"] == "waterbarrel_sm1"),
                    "no generic effect substitution"
                );
                assert_eq!(
                    !effects.is_empty() || peak_particle_quads > 0,
                    should_release,
                    "original water request or consumed particle output"
                );
                let bodies:Vec<_>=runtime.bodies.iter().map(|b|json!({"id":b.id,"mass":1./b.body.inverse_mass,"position":b.body.position,"velocity":b.body.velocity,"rotation":b.body.quaternion,"omega":b.body.angular_velocity})).collect();
                cases.push(json!({"collision_key":format!("{key:08x}"),"model":source.model_name,"source_sector":sector,"speed_kmh":speed,"approach":name,"contacts":contacts,"releases":releases,"fragment_uploads":loads,"effect_requests":effects,"peak_particle_quads":peak_particle_quads,"peak_bmw_yaw_rate":peak_yaw,"final_bmw_velocity":car.velocity,"bodies":bodies,"hits":hits}));
                runtime.sync([], 1001.);
                assert!(runtime.bodies.is_empty() && runtime.originals.is_empty());
                runtime.sync([source.clone()], 1002.);
                if should_release {
                    assert!(!source_visible(&runtime, sector));
                    assert!(runtime.bodies.is_empty());
                }
                runtime.sync([], 1003.);
                runtime.sync([source.clone()], 1184.);
                assert_eq!(runtime.bodies.len(), 1);
                assert!(source_visible(&runtime, sector));
                assert_eq!(runtime.bodies[0].body.position, initial.position);
                assert_eq!(runtime.bodies[0].body.quaternion, initial.quaternion);
                runtime.bodies[0].body.position[0] += 5.;
                runtime.reset();
                assert_eq!(runtime.bodies[0].body.position, initial.position);
                assert_eq!(runtime.bodies[0].body.velocity, [0.; 3]);
                assert!(runtime.bodies[0].pin.as_ref().unwrap().pinned);
                runtime.sync([], 2000.);
            }
        }
    }
    if let Some(path) = std::env::var_os("M63_BARREL_REPORT") {
        let path = std::path::PathBuf::from(path);
        if path.exists()
            || path
                .parent()
                .ok_or("report needs parent")?
                .canonicalize()?
                .starts_with(root.canonicalize()?)
        {
            return Err("report must be new and outside original installation".into());
        }
        std::fs::write(
            path,
            serde_json::to_vec_pretty(
                &json!({"scope":"Installed BMW and barrel resources; force-free synthetic 120Hz approaches with aligned centers. Original-world pose admission and native hidden-state cache tested separately. Not matched original-game parity.","cases":cases}),
            )?,
        )?;
    }
    Ok(())
}

#[test]
#[ignore = "requires installed original assets via NFS_MW_ROOT"]
fn testing_grounds_authored_barrels_use_shared_release_and_reset() -> Result<()> {
    use nfsmw_render::{Driver, DrivingInput};
    use rockport_assets::catalog::Catalog;
    use rockport_runtime::{project, testing_grounds};
    let root =
        std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?);
    let catalog = Catalog::load(&root)?;
    for (name, expected_fragments) in [("XO_CrashBarrelA_1b_00", 2), ("XO_WaterBarrelA_1b_00", 0)] {
        let entry = catalog
            .entries
            .iter()
            .find(|e| e.catalog_visible() && e.name == name)
            .ok_or("barrel missing from full catalog")?;
        assert!(entry.prop.as_ref().is_some_and(|p| p.barrel.is_some()));
        let mut doc = testing_grounds::document(&catalog);
        let layer = doc.project.layers[0].id;
        let mut target = testing_grounds::asset_entity(entry, name.into(), 0., 620.);
        target.extra.insert("impact_target".into(), true.into());
        let target_id = target.id;
        doc.editable_layer(layer)?.entities.push(target);
        let bytes = doc.bytes();
        let mut prepared = project::prepare(&root, &doc, &catalog)?;
        assert!(!prepared.blocked() && !prepared.requires_acceptance());
        let mut visuals = project::LayerVisuals::default();
        let (updates, errors) =
            visuals.update(&doc, &catalog, testing_grounds::SPAWN_POSITION, true, 0);
        assert!(errors.is_empty());
        let ids: Vec<_> = updates
            .iter()
            .filter_map(|u| match u {
                SceneUpdate::Load { id, .. } => Some(*id),
                _ => None,
            })
            .collect();
        prepared.driver.sectors_ready(&ids);
        let id =
            (1_u64 << 63) | u64::from(rockport_runtime::project_props::draw_ids(&doc)[&target_id]);
        let source = prepared
            .driver
            .props
            .originals
            .get(&id)
            .ok_or("authored barrel not admitted")?
            .clone();
        let initial = prepared
            .driver
            .props
            .bodies
            .iter()
            .find(|b| b.id == id)
            .unwrap()
            .body
            .clone();
        assert!(source.barrel.is_some());
        let mut releases = 0;
        let mut contacts = 0;
        let mut fragment_loads = 0;
        for _ in 0..840 {
            prepared.driver.step(
                DrivingInput {
                    throttle: 1.,
                    ..Default::default()
                },
                FIXED_DT,
            );
            for impact in &prepared.driver.props.last_report.impacts {
                if impact.id == id {
                    contacts += 1;
                    releases += usize::from(impact.released);
                }
            }
            for update in prepared.driver.props.take_render_updates() {
                if let SceneUpdate::Load { .. } = update {
                    fragment_loads += 1;
                }
            }
        }
        assert!(contacts > 0, "{name}: test lane never contacted target");
        assert_eq!(releases, 1, "{name}: release absent or replayed");
        assert_eq!(fragment_loads, expected_fragments);
        prepared.driver.reset();
        assert_eq!(
            prepared.driver.vehicle.state.position,
            testing_grounds::SPAWN_POSITION
        );
        let restored = prepared
            .driver
            .props
            .bodies
            .iter()
            .find(|b| b.id == id)
            .ok_or("target absent after reset")?;
        assert_eq!(restored.body.position, initial.position);
        assert_eq!(restored.body.velocity, [0.; 3]);
        assert!(restored.pin.as_ref().unwrap().pinned);
        assert_eq!(
            doc.bytes(),
            bytes,
            "runtime must not change authored document"
        );
    }
    Ok(())
}
