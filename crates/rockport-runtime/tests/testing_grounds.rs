use nfsmw_render::{Driver, DrivingInput};
use rockport_assets::catalog::Catalog;
use rockport_document::{storage::Store, SceneKind};
use rockport_runtime::{project, testing_grounds};

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn isolated_testing_ground_can_drive_and_reset() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let catalog = Catalog::load(&root)?;
    let mut doc = testing_grounds::document(&catalog);
    let pairs: Vec<_> = catalog
        .entries
        .iter()
        .filter(|entry| entry.registered_archetype())
        .collect();
    assert_eq!(pairs.len(), 265);
    assert_eq!(
        pairs
            .iter()
            .map(|entry| entry.original.as_ref().unwrap().placement_count)
            .sum::<usize>(),
        13_484
    );
    let mut by_sector = std::collections::BTreeMap::new();
    for entry in &pairs {
        let source = entry.original.as_ref().unwrap();
        let [record] = source.registrations.as_slice() else {
            panic!("registered pair has no unique representative")
        };
        assert_eq!(
            entry.id,
            format!(
                "nfsmw-registration/{:08x}/{:08x}",
                record.attribute_key, record.collision_key
            )
        );
        assert!(entry.can_preview());
        by_sector
            .entry(source.sector.unwrap())
            .or_insert_with(Vec::new)
            .push((*entry, source));
        if let Some(prop) = &entry.prop {
            let entity = testing_grounds::asset_entity(entry, entry.name.clone(), 0., 620.);
            let authored = rockport_runtime::project_props::source(&entity, &catalog, 0xc000_0000)?;
            assert_eq!(prop.identity.registration_offset, record.source_offset);
            assert_eq!(
                (authored.attribute_key, authored.collision_key),
                (record.attribute_key, record.collision_key)
            );
        }
    }
    let models: Vec<_> = catalog
        .entries
        .iter()
        .filter(|e| e.registered_model())
        .collect();
    assert_eq!(
        models.len(),
        280,
        "installed registered scenery variants changed"
    );
    for entry in &models {
        let source = entry.original.as_ref().unwrap();
        by_sector
            .entry(source.sector.unwrap())
            .or_default()
            .push((*entry, source));
    }
    // Exercise the original sector decoder once per owner, avoiding repeated sector
    // I/O when several catalog rows use the same scene.
    let mut loader = rockport_assets::sector::SectorLoader::new(&root)?;
    let mut previews = 0;
    for (sector, entries) in by_sector {
        let (scene, _, _) = loader.load(sector)?;
        for (entry, source) in entries {
            let prefix = format!("{}:{}:", source.scene, source.placement.unwrap());
            let inverse = source.pose.inverse();
            let mut vertices = 0;
            for mesh in scene
                .meshes
                .iter()
                .filter(|mesh| mesh.name.starts_with(&prefix))
            {
                for &index in &mesh.indices {
                    let p = mesh.vertices[index as usize].position;
                    assert!(
                        inverse.transform_point3(p.into()).is_finite(),
                        "{}",
                        entry.id
                    );
                    vertices += 1;
                }
            }
            assert!(
                vertices > 0,
                "catalog preview {} missing in sector {sector}",
                entry.id
            );
            previews += 1;
        }
    }
    assert_eq!(previews, pairs.len() + models.len());
    eprintln!(
        "Verified {} registered pairs and {} registered model variants with placed geometry",
        pairs.len(),
        models.len()
    );
    let originals = catalog
        .entries
        .iter()
        .filter(|entry| entry.catalog_visible())
        .collect::<Vec<_>>();
    assert_eq!(
        originals.len(),
        17_126,
        "installed scenery census changed; reconcile inventory"
    );
    let grouped: Vec<_> = originals
        .iter()
        .copied()
        .filter(|entry| entry.grouped_model())
        .collect();
    assert_eq!(grouped.len(), 290);
    assert_eq!(
        grouped
            .iter()
            .flat_map(|entry| entry.original.as_ref().unwrap().group_placements.values())
            .sum::<usize>(),
        22_340
    );
    let group_only: Vec<_> = grouped
        .into_iter()
        .filter(|entry| !entry.registered_model())
        .collect();
    assert_eq!(group_only.len(), 10);
    for entry in group_only {
        let source = entry.original.as_ref().unwrap();
        assert!(!source.representative_groups.is_empty());
        if entry.name.starts_with("XO_TrackBarrier") {
            let (world, _, _) = loader.load(source.sector.unwrap())?;
            let prefix = format!("{}:{}:", source.scene, source.placement.unwrap());
            assert!(
                world
                    .meshes
                    .iter()
                    .all(|mesh| !mesh.name.starts_with(&prefix)),
                "catalog event preview leaked into free roam: {}",
                entry.name
            );
        }
        let (meshes, _) = entry.load_preview()?;
        assert!(
            meshes.iter().any(|mesh| !mesh.indices.is_empty()),
            "{}",
            entry.id
        );
        let target = testing_grounds::impact_target(entry, 0., 620.);
        assert!(target.components.contains_key(rockport_document::VISUAL));
        assert!(!target.components.contains_key(rockport_document::PROP));
    }
    drop(loader);
    assert!(
        originals.iter().all(|entry| entry.meshes.is_empty()),
        "catalog browsing must not decode all meshes"
    );
    assert!(
        doc.layers
            .values()
            .map(|layer| layer.entities.len())
            .sum::<usize>()
            <= 41
    );
    let yellow_candidates = originals
        .iter()
        .filter(|entry| {
            entry.name.contains("WaterBarrel")
                || entry.name.contains("CrashBarrel")
                || entry.name.contains("YellowBarrier")
        })
        .collect::<Vec<_>>();
    assert!(
        !yellow_candidates.is_empty(),
        "candidate resources must remain discoverable"
    );
    for entry in yellow_candidates {
        assert!(entry.original.as_ref().unwrap().placement_count > 0);
        if entry.name == "XO_WaterBarrelA_1b_00" || entry.name == "XO_CrashBarrelA_1b_00" {
            assert!(entry.prop.as_ref().is_some_and(|p| p.barrel.is_some()));
        } else {
            // YellowBarrier is not automatically the recovered barrel profile.
            assert!(entry.prop.is_none());
        }
    }
    for name in [
        "XO_WaterBarrelA_1b_00",
        "XO_CrashBarrelA_1b_00",
        "XW_YellowBarrierA_1b_MS",
    ] {
        let candidate = originals
            .iter()
            .find(|entry| entry.name == name)
            .ok_or("Expected barrel/barrier catalog candidate absent")?;
        if name == "XO_WaterBarrelA_1b_00" {
            let records = &candidate.original.as_ref().unwrap().registrations;
            let record = records
                .iter()
                .find(|record| record.attribute_key == 0x66e51513)
                .ok_or("Water barrel registration metadata absent")?;
            assert_eq!(record.mass, Some(700.));
            assert_eq!(record.release, Some(10000.));
            assert_eq!(record.sequence_key, Some(0x5a9dccc6));
            assert_eq!(record.collision_key, 0xaf11a480);
            assert_eq!(record.collision_records, Some(2));
            assert_eq!(record.vehicle_response_raw, Some(1));
        }
        let (meshes, report) = candidate.load_preview()?;
        assert!(
            !meshes.is_empty(),
            "candidate lazy preview must resolve original geometry"
        );
        assert!(
            !report.is_empty(),
            "preview must expose source renderer limitations"
        );
        assert!(meshes
            .iter()
            .flat_map(|mesh| &mesh.vertices)
            .all(|vertex| vertex.position.iter().all(|v| v.is_finite())));
    }
    let entry = catalog
        .entries
        .iter()
        .find(|entry| {
            entry.registered_archetype()
                && entry
                    .prop
                    .as_ref()
                    .is_some_and(|prop| prop.kind == rockport_assets::props::PropKind::TrafficCone)
        })
        .ok_or("Installed cone absent")?;
    let lane = doc.project.layers[0].id;
    let mut target = testing_grounds::asset_entity(entry, "Test cone".into(), 0., 620.);
    target.extra.insert("impact_target".into(), true.into());
    let target_id = target.id;
    doc.editable_layer(lane)?.entities.push(target);
    assert_eq!(doc.scene_kind(), Some(SceneKind::PropTestingGrounds));
    assert!(doc.play_diagnostics().is_empty());
    let mut prepared = project::prepare(&root, &doc, &catalog)?;
    assert!(!prepared.blocked());
    assert!(!prepared.requires_acceptance());
    assert!(!prepared.driver.streaming_ready());
    assert_eq!(prepared.driver.world.triangle_count(), 2);
    assert_eq!(
        prepared.driver.vehicle.state.position,
        testing_grounds::SPAWN_POSITION
    );
    let mut visuals = project::LayerVisuals::default();
    let (updates, errors) =
        visuals.update(&doc, &catalog, testing_grounds::SPAWN_POSITION, true, 0);
    assert!(errors.is_empty());
    let ids = updates
        .iter()
        .filter_map(|update| match update {
            nfsmw_render::SceneUpdate::Load { id, .. } => Some(*id),
            _ => None,
        })
        .collect::<Vec<_>>();
    prepared.driver.sectors_ready(&ids);
    assert!(!prepared.driver.props.originals.is_empty());
    assert!(prepared
        .driver
        .props
        .originals
        .values()
        .all(|p| p.identity.disk_section >= 0xc000_0000));
    let target_body_id =
        (1u64 << 63) | u64::from(rockport_runtime::project_props::draw_ids(&doc)[&target_id]);
    let mut contacted = false;
    let mut landed = false;
    for _ in 0..840 {
        prepared.driver.step(
            DrivingInput {
                throttle: 1.,
                ..Default::default()
            },
            nfsmw_vehicle::FIXED_DT,
        );
        contacted |= prepared
            .driver
            .props
            .last_report
            .impacts
            .iter()
            .any(|hit| hit.id == target_body_id);
        landed |= prepared
            .driver
            .props
            .last_report
            .world_contacts
            .iter()
            .any(|(id, contact)| *id == target_body_id && contact.normal.y > 0.4);
    }
    assert!(contacted, "expected real solver contact with the cone");
    assert!(
        landed,
        "the authored test floor must also collide with movable props"
    );
    assert!(prepared
        .driver
        .props
        .bodies
        .iter()
        .find(|body| body.id == target_body_id)
        .is_some_and(|body| body.body.position[1] > -1.));
    assert!(prepared.driver.vehicle.state.position.z < testing_grounds::SPAWN_POSITION.z - 10.);
    assert_eq!(prepared.driver.boundary_steps, 0);
    prepared.driver.reset();
    assert_eq!(
        prepared.driver.vehicle.state.position,
        testing_grounds::SPAWN_POSITION
    );

    let directory = std::env::temp_dir().join(format!("rockport-testing-{}", doc.project.id));
    let (_, saved) = Store::save_as(&directory, &root, &doc)?;
    let (_, reopened) = Store::open(&directory, &root)?;
    std::fs::remove_dir_all(&directory)?;
    assert_eq!(saved.bytes(), reopened.bytes());
    assert!(!project::prepare(&root, &reopened, &catalog)?.blocked());
    Ok(())
}
