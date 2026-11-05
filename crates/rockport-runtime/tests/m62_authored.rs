//! Installed integration: original authored wall geometry on a deliberately
//! synthetic road isolates ownership/response from the original world's walls.
//! The separate project-preparation test uses the real streamed Rockport world.
use glam::{Quat, Vec3};
use nfsmw_render::DrivingInput;
use nfsmw_vehicle::{CollisionWorld, Triangle};
use rockport_assets::{catalog::Catalog, sector::SectorLoader};
use rockport_document::{Component, Document, Entity, COLLIDER, TRANSFORM};
use rockport_runtime::{
    drive, project, project_colliders,
    session::{RuntimeSession, SessionState, FIXED_DT},
};
use serde_json::json;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};
use uuid::Uuid;

fn original_wall_document() -> (PathBuf, Document, Uuid, u32) {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT"));
    let mut loader = SectorLoader::new(&root).unwrap();
    let geometry = loader.collision_geometry(141).unwrap();
    let (index, wall) = geometry
        .walls
        .iter()
        .enumerate()
        .filter(|(_, w)| {
            let a = Vec3::from(w.vertices[0]);
            let b = Vec3::from(w.vertices[2]);
            w.activation_group == 0
                && (a.y - b.y).abs() >= 2.
                && Vec3::new(a.x, 0., a.z).distance(Vec3::new(b.x, 0., b.z)) >= 12.
        })
        .max_by(|(_, a), (_, b)| a.reciprocal_length.total_cmp(&b.reciprocal_length))
        .expect("unconditional original wall at least 12 m long and 2 m high");
    let a = Vec3::new(
        wall.vertices[0][2],
        wall.vertices[0][1],
        wall.vertices[0][0],
    );
    let b = Vec3::new(
        wall.vertices[2][2],
        wall.vertices[2][1],
        wall.vertices[2][0],
    );
    let origin = Vec3::new((a.x + b.x) * 0.5, a.y.min(b.y), (a.z + b.z) * 0.5);
    let edge = Vec3::new(b.x - a.x, 0., b.z - a.z).normalize();
    // Constrain the mapping to yaw so an antiparallel edge cannot choose an
    // arbitrary 180-degree axis that would invert the wall vertically.
    let rotation = Quat::from_rotation_y(edge.z.atan2(edge.x));
    let mut document = Document::default();
    let layer = document.add_layer("Original authored wall fixture");
    let mut entity = Entity::new("Original CARP wall instance, explicitly relocated");
    let owner = entity.id;
    entity.components.insert(COLLIDER.into(),Component::new(json!({"geometry":"original-carp-instance","sector":141,"instance":wall.instance_index,"origin":origin.to_array()})));
    entity.components.insert(
        TRANSFORM.into(),
        Component::new(json!({"position":[0.,0.,0.],"rotation":rotation.to_array()})),
    );
    document
        .layers
        .get_mut(&layer)
        .unwrap()
        .entities
        .push(entity);
    document.validate().unwrap();
    (root, document, owner, 0x8000_0000 | (index as u32 * 2))
}

fn synthetic_support() -> CollisionWorld {
    let a = Vec3::new(-100., 0., -100.);
    let b = Vec3::new(100., 0., -100.);
    let c = Vec3::new(100., 0., 100.);
    let d = Vec3::new(-100., 0., 100.);
    CollisionWorld::new(vec![Triangle::new(a, b, c), Triangle::new(a, c, d)]).unwrap()
}

#[test]
#[ignore = "requires original installed NFS_MW_ROOT assets"]
fn authored_original_wall_contacts_keep_uuid_and_session_lifecycle() {
    let (root, document, owner, wall_id) = original_wall_document();
    let before = document.bytes();
    let prepared = project_colliders::prepare(&root, &document);
    assert!(
        prepared.diagnostics.is_empty(),
        "{:?}",
        prepared.diagnostics
    );
    assert_eq!(prepared.supported_entities, vec![owner]);
    // Isolate exactly one original rectangle from the fully validated instance.
    // This is an original-wall/synthetic-road fixture, not full-world driving.
    let faces: Vec<_> = prepared
        .colliders
        .into_iter()
        .flat_map(|(_, v)| v)
        .filter(|t| t.triangle_id == wall_id || t.triangle_id == wall_id + 1)
        .collect();
    assert_eq!(faces.len(), 2);
    assert!(faces.iter().all(|t| t.owner == Some(*owner.as_bytes())));
    let (_, mut driver, _) = drive::load(&root).unwrap();
    driver.world = synthetic_support();
    driver.set_custom_colliders(faces).unwrap();
    driver
        .vehicle
        .diagnostic_place_native(Vec3::new(0., 0., 6.), 0.)
        .unwrap();
    driver
        .vehicle
        .diagnostic_initial_motion(Vec3::new(0., 0., -12.), Vec3::ZERO)
        .unwrap();
    let driver = driver.into_prepared().unwrap().activate();
    assert_eq!(
        driver
            .world
            .static_triangles_near(Vec3::splat(-50.), Vec3::splat(50.))
            .iter()
            .filter(|t| t.owner == Some(*owner.as_bytes()))
            .count(),
        2
    );
    let mut session = RuntimeSession::new(driver, &document).unwrap();
    session.pause();
    let pose = session.collision_inspection(false, 20.).chassis_bounds;
    assert_eq!(session.advance(1., DrivingInput::default()), 0);
    assert_eq!(session.inspect().ticks, 0);
    assert_eq!(
        session.collision_inspection(false, 20.).chassis_bounds,
        pose
    );
    session.step_once().unwrap();
    assert_eq!(session.inspect().ticks, 1);
    assert_eq!(session.inspect().simulated_seconds, FIXED_DT);
    session.resume();
    let mut impact = false;
    for _ in 0..180 {
        assert_eq!(session.advance(FIXED_DT, DrivingInput::default()), 1);
        let snapshot = session.collision_inspection(false, 20.);
        impact |= snapshot.contacts.iter().any(|c| {
            c.owner == Some(*owner.as_bytes())
                && c.triangle_id & 0x8000_0000 != 0
                && c.normal_impulse > 0.
        });
        let bounds = snapshot.chassis_bounds.unwrap();
        assert!(bounds.iter().all(|p| p.is_finite()));
        let center = bounds.iter().copied().sum::<Vec3>() / 8.;
        assert!(center.z > -0.5, "authored wall was crossed: {center:?}");
    }
    assert!(
        impact,
        "no impulse-bearing original authored wall contact with UUID owner"
    );
    session.pause();
    let tick = session.inspect().ticks;
    let pose = session.collision_inspection(false, 20.).chassis_bounds;
    assert_eq!(session.advance(5., DrivingInput::default()), 0);
    assert_eq!(session.inspect().ticks, tick);
    assert_eq!(
        session.collision_inspection(false, 20.).chassis_bounds,
        pose
    );
    session.stop();
    assert_eq!(session.inspect().state, SessionState::Stopped);
    assert!(session.collision_inspection(true, 20.).contacts.is_empty());
    assert!(session
        .collision_inspection(true, 20.)
        .chassis_bounds
        .is_none());
    assert_eq!(document.bytes(), before);
}

#[test]
#[ignore = "requires original installed NFS_MW_ROOT assets"]
fn shared_project_preparation_retains_authored_colliders_after_stream_publication() {
    let (root, document, owner, _) = original_wall_document();
    let before = document.bytes();
    // No visual component is authored; an empty catalog is intentional and
    // demonstrates that collision does not require a guessed visual match.
    let catalog = Catalog {
        entries: Vec::new(),
    };
    let prepared = project::prepare(&root, &document, &catalog).unwrap();
    assert!(!prepared.blocked());
    assert!(
        !prepared
            .diagnostics
            .iter()
            .any(|d| d.code.starts_with("collider.")),
        "{:?}",
        prepared.diagnostics
    );
    let mut driver = prepared.driver.into_prepared().unwrap().activate();
    let authored_count = |driver: &drive::Drive| {
        driver
            .world
            .static_triangles_near(Vec3::splat(-500.), Vec3::splat(500.))
            .iter()
            .filter(|t| t.owner == Some(*owner.as_bytes()))
            .count()
    };
    let expected = authored_count(&driver);
    assert!(expected >= 2);
    let initial_count = driver.world.triangle_count();
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        assert!(
            Instant::now() < deadline,
            "headless initial streaming did not settle"
        );
        driver.headless_stream_poll();
        assert_eq!(
            authored_count(&driver),
            expected,
            "published world dropped authored geometry"
        );
        if driver.streaming_ready() && driver.world.triangle_count() != initial_count {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(driver.sector_resident(141));
    assert_ne!(
        driver.world.triangle_count(),
        initial_count,
        "fixture did not exercise streamed-world replacement"
    );
    assert_eq!(authored_count(&driver), expected);
    assert_eq!(document.bytes(), before);
}
