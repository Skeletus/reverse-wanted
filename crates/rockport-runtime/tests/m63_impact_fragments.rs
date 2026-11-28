use rockport_assets::props::{NativePropIdentity, PropCatalog};
use rockport_runtime::destruction::{
    DestructionCommand, SequencePhase, StorefrontProgram, StorefrontSequence,
};
use std::{collections::BTreeSet, path::PathBuf, sync::Arc};

#[test]
#[ignore = "requires installed assets via NFS_MW_ROOT"]
fn installed_impact_programs_bind_their_original_fragments_once(
) -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
    let attrs = std::fs::read(root.join("GLOBAL/attributes.bin"))?;
    let catalog = PropCatalog::from_sources(&track, &attrs)?;
    let mut tested = BTreeSet::new();
    for r in catalog
        .barrel_resources()
        .filter(|r| r.source.sequence_key == rockport_assets::impact_fragments::SEQUENCE)
    {
        assert!(tested.insert(r.solid_key));
        let program = StorefrontProgram::from_barrel_resources(r)
            .map_err(|reason| format!("{:08x}: {reason}", r.solid_key))?;
        let identity = NativePropIdentity {
            disk_section: 0,
            scene_id: 0,
            placement_index: 0,
            registration_offset: 0,
            registration_index: 0,
            scenery_handle: 0,
        };
        let mut sequence =
            StorefrontSequence::new(identity, Arc::new(program), r.source.contact_release > 0.);
        assert!(sequence.world_detached().is_empty());
        assert_eq!(sequence.phase(), SequencePhase::Default);
        let mut markers = Vec::new();
        let mut effects = Vec::new();
        for action in sequence.impact_1() {
            match action {
                DestructionCommand::Fragment {
                    fragment_index,
                    marker_key,
                    solid_key,
                    ..
                } => {
                    let fragment = &r.fragments[fragment_index];
                    assert_eq!(fragment_index, markers.len());
                    assert_eq!(solid_key, fragment.resource.solid_key);
                    assert_eq!(marker_key, fragment.resource.marker_key);
                    let hide = sequence.fragment_spawn_result(marker_key, true)?;
                    assert_eq!(hide.is_some(), fragment.resource.action_words[7] == 1);
                    let shape = rockport_assets::impact_fragments::collision(r, fragment_index)?;
                    if r.solid_key == 0x74fa87cb
                        && fragment.resource.collision.half_extents_i16[0] == 0
                    {
                        let exact = &shape.as_ref().unwrap().boxes[0];
                        assert_eq!(exact.half_extents_native.x, 0.);
                        assert!(exact.world_enabled && exact.dynamic_enabled);
                        assert_eq!(fragment.resource.native_half_extents.x, 0.025);
                    }
                    if r.solid_key == 0xcdc2f37f && marker_key == 0x863c2522 {
                        assert_eq!(solid_key, 0x7da39108);
                        assert_eq!(fragment.resource.collision.translation_i16, [27, -246, 0]);
                    }
                    if r.solid_key == 0xffb53e21 && marker_key == 0x8395a1c1 {
                        let points = shape.unwrap().ground_points_native;
                        assert_eq!(points.len(), 16);
                        assert_eq!(points[0].to_array(), [0.9119873, -0.037517846, -1.0238037]);
                    }
                    markers.push(marker_key);
                }
                DestructionCommand::MissingFragmentMarker { .. } => {}
                DestructionCommand::Effect {
                    action_index,
                    resource_name,
                    marker_key,
                    ..
                } => {
                    effects.push((action_index, resource_name, marker_key));
                }
                _ => panic!("unexpected bound effect in {:08x}", r.solid_key),
            }
        }
        assert_eq!(markers.len(), r.fragments.len());
        let expected_effects = if matches!(r.solid_key, 0x2f4faffe | 0xe933d55f | 0x3b470174) {
            vec![
                (3, "wooddust1".to_owned(), 0x7f05c3a0),
                (4, "hitdust1".to_owned(), 0xe94f3264),
            ]
        } else {
            Vec::new()
        };
        assert_eq!(effects, expected_effects);
        assert!(sequence.source_hide_requested());
        assert!(sequence.impact_1().is_empty());
        sequence.reset();
        assert!(!sequence.source_hide_requested());
        assert_eq!(sequence.phase(), SequencePhase::Default);
        println!(
            "impact_program={:08x} collider={:08x} fragments={}",
            r.solid_key,
            r.collision_key,
            markers.len()
        );
    }
    assert!(tested.contains(&0x25dfb2ca));
    assert_eq!(tested.len(), 19);
    Ok(())
}
