use nfsmw_render::{Driver, DrivingInput};
use rockport_assets::{catalog::Catalog, vehicles::CIVILIAN};
use rockport_document::{Document, SceneKind};
use rockport_runtime::{project, traffic_grounds};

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
