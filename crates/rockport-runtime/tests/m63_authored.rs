use nfsmw_render::{Driver, DrivingInput, SceneUpdate};
use rockport_assets::catalog::Catalog;
use rockport_document::{Component, Document, Entity, COLLIDER, PROP, TRANSFORM};
use rockport_runtime::{
    project, project_props,
    session::{RuntimeSession, SessionState, FIXED_DT},
};
use serde_json::json;

#[test]
fn unsupported_authored_props_fail_closed() {
    let mut doc = Document::default();
    let layer = doc.add_layer("Props");
    let mut entity = Entity::new("Unknown");
    entity
        .components
        .insert(PROP.into(), Component::new(json!({"asset":"unknown"})));
    entity.components.insert(
        TRANSFORM.into(),
        Component::new(json!({"position":[0.,0.,0.],"rotation":[0.,0.,0.,1.]})),
    );
    doc.layers.get_mut(&layer).unwrap().entities.push(entity);
    let before = doc.bytes();
    let (props, diagnostics) = project_props::prepare(&doc, &Catalog { entries: vec![] });
    assert!(props.is_empty());
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, "prop.unsupported");
    assert_eq!(doc.bytes(), before);
}

#[test]
#[ignore = "requires original installed NFS_MW_ROOT assets"]
fn original_authored_prop_uses_shared_runtime_and_discardable_uuid_session() {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT"));
    let catalog = Catalog::load(&root).unwrap();
    let entry = catalog
        .entries
        .iter()
        .find(|entry| entry.prop.is_some())
        .expect("verified cone or pylon catalog");
    let mut doc = Document::default();
    let layer = doc.add_layer("Original movable props");
    let mut entity = Entity::new("Authored original cone");
    let uuid = entity.id;
    entity
        .components
        .insert(PROP.into(), Component::new(json!({"asset":entry.id})));
    entity.components.insert(
        TRANSFORM.into(),
        Component::new(json!({"position":[0.,0.,0.],"rotation":[0.,0.,0.,1.]})),
    );
    doc.layers
        .get_mut(&layer)
        .unwrap()
        .entities
        .push(entity.clone());
    let before = doc.bytes();
    let (props, diagnostics) = project_props::prepare(&doc, &catalog);
    assert!(diagnostics.is_empty());
    assert_eq!(props.len(), 1);
    assert_eq!(props[0].0, uuid);
    assert_eq!(props[0].1.mass, entry.prop.as_ref().unwrap().mass);
    let draw_id = project_props::draw_ids(&doc)[&uuid];
    let runtime_id = props[0].1.identity.registration_offset as u64;
    let mut invalid = entity.clone();
    invalid
        .components
        .insert(COLLIDER.into(), Component::new(json!({})));
    assert!(project_props::source(&invalid, &catalog, draw_id).is_err());
    let mut visuals = project::LayerVisuals::default();
    let (updates, errors) = visuals.update(&doc, &catalog, glam::Vec3::ZERO, true, 0);
    assert!(errors.is_empty());
    assert!(updates.iter().any(|u|matches!(u,SceneUpdate::Load{id,scene} if *id==draw_id && scene.meshes.iter().all(|m|m.name.starts_with("0:0:")&&m.name.ends_with(":m63")))));
    let prepared = project::prepare(&root, &doc, &catalog).unwrap();
    assert!(!prepared.blocked());
    let driver = prepared.driver;
    assert!(!driver.props.originals.contains_key(&runtime_id));
    let mut driver = driver.into_prepared().unwrap().activate();
    Driver::sectors_ready(&mut driver, &[draw_id]);
    assert!(driver.props.originals.contains_key(&runtime_id));
    driver.props.sync(Vec::new(), 0.);
    assert!(driver.props.originals.contains_key(&runtime_id));
    let initial_center = driver
        .props
        .bodies
        .iter()
        .find(|b| b.id == runtime_id)
        .unwrap()
        .body
        .position;
    driver
        .props
        .bodies
        .iter_mut()
        .find(|b| b.id == runtime_id)
        .unwrap()
        .body
        .position[0] += 10.;
    driver.props.reset();
    assert_eq!(
        driver
            .props
            .bodies
            .iter()
            .find(|b| b.id == runtime_id)
            .unwrap()
            .body
            .position,
        initial_center
    );
    assert_eq!(
        driver
            .world
            .static_triangles_near(glam::Vec3::splat(-100.), glam::Vec3::splat(100.))
            .iter()
            .filter(|t| t.owner == Some(*uuid.as_bytes()))
            .count(),
        0
    );
    let mut session = RuntimeSession::new(driver, &doc).unwrap();
    session.pause();
    let original_state = session.prop_inspection();
    assert_eq!(session.advance(1., DrivingInput::default()), 0);
    assert_eq!(session.prop_inspection(), original_state);
    session.step_once().unwrap();
    assert_eq!(session.inspect().ticks, 1);
    session.resume();
    assert_eq!(session.advance(FIXED_DT, DrivingInput::default()), 1);
    session.stop();
    assert_eq!(session.inspect().state, SessionState::Stopped);
    assert!(session.prop_inspection().is_empty());
    assert_eq!(doc.bytes(), before);
}
