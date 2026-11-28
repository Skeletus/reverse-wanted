//! Installed catalog sweep through the editor's authored impact lane and shared BMW driver.
use nfsmw_render::{Driver, DrivingInput, SceneUpdate};
use rockport_assets::catalog::Catalog;
use rockport_runtime::{project, project_props, testing_grounds};

#[test]
#[ignore = "requires installed original assets via NFS_MW_ROOT"]
fn drive_and_restore_every_admitted_catalog_target() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let catalog = Catalog::load(&root)?;
    let mut failures = Vec::new();
    let mut pairs = std::collections::BTreeSet::new();
    let mut tested = 0;
    let selected_solid = std::env::var("M63_IMPACT_TARGET_SOLID")
        .ok()
        .map(|value| u32::from_str_radix(value.trim_start_matches("0x"), 16))
        .transpose()?;
    let thin_only = std::env::var_os("M63_THIN_PROPS_ONLY").is_some();
    let fragment_programs_only = std::env::var_os("M63_IMPACT_FRAGMENTS_ONLY").is_some();
    let detach_only = std::env::var_os("M63_DETACH_FRAGMENTS_ONLY").is_some();
    let guarded_non_woosh_only = std::env::var_os("M63_GUARDED_NON_WOOSH_ONLY").is_some();
    let entries: Vec<_> = catalog
        .entries
        .iter()
        .filter(|entry| entry.catalog_visible() && entry.prop.is_some())
        // Suspended cables use the nearby pole's area stimulus. A direct vehicle
        // strike in an isolated lane cannot exercise that native trigger.
        .filter(|entry| {
            !entry
                .prop
                .as_ref()
                .and_then(|p| p.barrel.as_ref())
                .is_some_and(|r| {
                    r.source.sequence_key == rockport_assets::thin_props::CABLE_SEQUENCE
                })
        })
        .filter(|entry| {
            !thin_only
                || entry.prop.as_ref().is_some_and(|p| {
                    matches!(
                        p.attribute_key,
                        0xd94f8a1d | 0x084d25c6 | 0x48527f4e | 0x2fa42b88 | 0x66ab94c3 | 0x4c83e0a3
                    )
                })
        })
        .filter(|entry| {
            !detach_only
                || entry
                    .prop
                    .as_ref()
                    .and_then(|p| p.barrel.as_ref())
                    .is_some_and(|r| rockport_assets::impact_fragments::is_detach_program(r))
        })
        .filter(|entry| {
            selected_solid.is_none_or(|key| {
                entry
                    .prop
                    .as_ref()
                    .is_some_and(|prop| prop.solid_keys[0] == key)
            })
        })
        .filter(|entry| {
            !fragment_programs_only
                || entry
                    .prop
                    .as_ref()
                    .and_then(|prop| prop.barrel.as_ref())
                    .is_some_and(|r| {
                        r.source.sequence_key == rockport_assets::impact_fragments::SEQUENCE
                    })
        })
        .filter(|entry| {
            !guarded_non_woosh_only
                || entry
                    .prop
                    .as_ref()
                    .is_some_and(|prop| !prop.is_wooshable && prop.guarded_release.is_some())
        })
        .collect();
    // Parallel lanes amortize original BMW/texture preparation. Each target
    // gets its own unobstructed approach and a fresh session reset.
    // Thirty-two lanes 48 m apart fit inside the 1,600 m authored surface.
    for group in entries.chunks(32) {
        let mut doc = testing_grounds::document(&catalog);
        let lane = doc.project.layers[0].id;
        for layer in doc.layers.values_mut().filter(|l| l.id != lane) {
            layer.include_in_play = false;
        }
        let mut targets = Vec::new();
        for (i, entry) in group.iter().enumerate() {
            let x = (i as f32 - (group.len() - 1) as f32 * 0.5) * 48.;
            let target = testing_grounds::impact_target(entry, x, 620.);
            targets.push((entry, target.id, x));
            doc.editable_layer(lane)?.entities.push(target);
        }
        let draw_ids = project_props::draw_ids(&doc);
        let bytes = doc.bytes();
        let mut play = project::prepare(&root, &doc, &catalog)?;
        assert!(
            !play.requires_acceptance() && !play.blocked(),
            "{:?}",
            play.diagnostics
        );
        let mut visuals = project::LayerVisuals::default();
        let (updates, errors) =
            visuals.update(&doc, &catalog, testing_grounds::SPAWN_POSITION, true, 0);
        assert!(errors.is_empty(), "{errors:?}");
        let ids: Vec<_> = updates
            .iter()
            .filter_map(|u| match u {
                SceneUpdate::Load { id, .. } => Some(*id),
                _ => None,
            })
            .collect();
        play.driver.sectors_ready(&ids);
        for (entry, target_id, x) in targets {
            let prop = entry.prop.as_ref().unwrap();
            pairs.insert((prop.attribute_key, prop.collision_key));
            let draw_id = draw_ids[&target_id];
            let body_id = (1_u64 << 63) | u64::from(draw_id);
            let lane_start = testing_grounds::SPAWN_POSITION + glam::Vec3::X * x;
            play.driver
                .vehicle
                .diagnostic_place_native(lane_start, 0.)?;
            assert!(updates
                .iter()
                .any(|u| matches!(u, SceneUpdate::Load {id, ..} if *id == draw_id)));

            let initial = play
                .driver
                .props
                .bodies
                .iter()
                .find(|b| b.id == body_id)
                .ok_or("target absent")?
                .body
                .clone();
            let mut contacts = 0;
            let mut releases = 0;
            let mut fragment_uploads = 0;
            let mut coin_sprite_visible = false;
            play.driver.props.take_render_updates();
            for _ in 0..840 {
                play.driver.step(
                    DrivingInput {
                        throttle: 1.,
                        ..Default::default()
                    },
                    nfsmw_vehicle::FIXED_DT,
                );
                contacts += play
                    .driver
                    .props
                    .last_report
                    .impacts
                    .iter()
                    .filter(|hit| hit.id == body_id)
                    .count();
                releases += play
                    .driver
                    .props
                    .last_report
                    .impacts
                    .iter()
                    .filter(|hit| hit.id == body_id && hit.released)
                    .count();
                if prop.kind == rockport_assets::props::PropKind::CoinRelease
                    && releases > 0
                    && !coin_sprite_visible
                {
                    if let SceneUpdate::Particles { batches } = play
                        .driver
                        .props
                        .particle_render_updates(glam::Vec3::X, glam::Vec3::Y)
                    {
                        coin_sprite_visible = batches.iter().any(|batch| {
                            batch.texture_key == 0x8d746d76 && !batch.mesh.vertices.is_empty()
                        });
                    }
                }
                fragment_uploads += play
                    .driver
                    .props
                    .take_render_updates()
                    .iter()
                    .filter(|u| matches!(u, SceneUpdate::Load { .. }))
                    .count();
                assert!(
                    play.driver.vehicle.state.position.is_finite()
                        && play.driver.vehicle.state.velocity.is_finite(),
                    "{}: invalid BMW state",
                    entry.name
                );
                assert!(
                    play.driver.props.bodies.iter().all(|b| b
                        .body
                        .position
                        .iter()
                        .chain(&b.body.velocity)
                        .chain(&b.body.angular_velocity)
                        .all(|v| v.is_finite())),
                    "{}: invalid body",
                    entry.name
                );
            }
            if let Some(threshold) = prop.guarded_release {
                assert_eq!(
                    releases,
                    usize::from(threshold > 0.),
                    "{} pin release",
                    entry.name
                );
                assert_eq!(fragment_uploads, 0, "{} missing markers", entry.name);
            }
            if prop.kind == rockport_assets::props::PropKind::FixedPropaneBase {
                let fixed = play
                    .driver
                    .props
                    .bodies
                    .iter()
                    .find(|body| body.id == body_id)
                    .unwrap();
                assert_eq!(fixed.body.position, initial.position);
                assert_eq!(fixed.body.quaternion, initial.quaternion);
                assert_eq!(fixed.pin.map(|p| (p.pinned, p.threshold)), Some((true, 0.)));
                assert_eq!((releases, fragment_uploads), (0, 0));
            }
            if let Some(resource) = &prop.barrel {
                assert_eq!(
                    releases,
                    usize::from(resource.source.contact_release > 0.),
                    "{} pin release",
                    entry.name
                );
                assert_eq!(
                    fragment_uploads,
                    resource.fragments.len(),
                    "{} bound debris",
                    entry.name
                );
            }
            if prop.kind == rockport_assets::props::PropKind::CoinRelease {
                assert!(coin_sprite_visible, "{} coin sprite", entry.name);
            }
            play.driver.reset();
            let restored = play
                .driver
                .props
                .bodies
                .iter()
                .find(|b| b.id == body_id)
                .ok_or("target missing after reset")?;
            if let Some(threshold) = prop.guarded_release {
                assert_eq!(
                    restored.pin.as_ref().map(|pin| (pin.pinned, pin.threshold)),
                    (threshold > 0.).then_some((true, threshold))
                );
            }
            assert_eq!(restored.body.position, initial.position);
            assert_eq!(restored.body.quaternion, initial.quaternion);
            assert_eq!(restored.body.velocity, [0.; 3]);
            assert_eq!(play.driver.vehicle.state.position, lane_start);
            assert_eq!(doc.bytes(), bytes);
            if contacts == 0 {
                failures.push(entry.name.clone());
            }
            tested += 1;
            println!(
                "target={} resource={:08x}/{:08x} contacts={contacts} releases={releases} fragments={fragment_uploads}",
                entry.name, prop.attribute_key, prop.collision_key
            );
        }
    }
    if selected_solid.is_some() {
        assert_eq!(tested, 1);
    } else if fragment_programs_only {
        assert!(tested >= 15);
    }
    if thin_only && selected_solid.is_none() {
        assert_eq!(pairs.len(), 21, "direct-impact models in Testing Grounds");
    }
    if guarded_non_woosh_only {
        assert_eq!(pairs.len(), 6);
    }
    if detach_only {
        assert_eq!(pairs.len(), 4);
    }
    assert!(tested > 0);
    println!("tested={tested} distinct_pairs={}", pairs.len());
    assert!(failures.is_empty(), "uncontacted targets: {failures:?}");
    Ok(())
}
