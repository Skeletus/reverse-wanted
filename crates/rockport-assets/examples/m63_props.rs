//! Reproducible read-only export of the evidence-gated runtime prop catalog.
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::PathBuf,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("usage: m63_props <game-root>")?,
    );
    let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
    let attributes = std::fs::read(root.join("GLOBAL/attributes.bin"))?;
    let catalog = rockport_assets::props::PropCatalog::from_sources(&track, &attributes)?;
    let mut stream = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let directory = nfsmw_formats::scenery::directory(&track, stream.metadata()?.len() as usize)?;
    println!(
        "disk_section,scene_id,placement_index,registration_offset,registration_index,scenery_handle,model_name,solid_key,collision_key,attribute_key,classification,source_asset,placement_source,collision_representation,mass,gravity_y,half_extents_renderer,local_center_renderer,inertia_renderer,original_pose_column_major,destruction_behavior,effect_refs,streaming_owner,confidence,implementation_support,vehicle_unaffected,visual_scale_renderer,placed_center_renderer"
    );
    let mut count = 0;
    let mut unsupported = 0;
    eprintln!("sectors={}", directory.len());
    for section in directory {
        stream.seek(SeekFrom::Start(section.stream_offset as u64))?;
        let mut bytes = vec![0; section.stream_bytes];
        stream.read_exact(&mut bytes)?;
        let batch =
            catalog.sector_records_with_diagnostics(section.id, &bytes, section.stream_offset)?;
        unsupported += batch.diagnostics.len();
        for diagnostic in batch.diagnostics {
            eprintln!("{diagnostic}");
        }
        for prop in batch.props {
            let metal_post = prop.kind == rockport_assets::props::PropKind::PinnedMetalPost;
            let glass = prop.kind == rockport_assets::props::PropKind::BreakableGlass;
            let detach = prop
                .barrel
                .as_ref()
                .filter(|r| rockport_assets::impact_fragments::is_detach_program(r));
            let impact = prop
                .barrel
                .as_ref()
                .filter(|r| r.source.sequence_key == rockport_assets::impact_fragments::SEQUENCE);
            let coin = prop.kind == rockport_assets::props::PropKind::CoinRelease;
            let wood = prop.barrel.as_ref().is_some_and(|r| {
                rockport_assets::wood_impact::action_count(r.source.sequence_key).is_some()
            });
            let wood_parts = rockport_assets::wood_impact::bound_fragments(prop.collision_key);
            let fixed = prop.kind == rockport_assets::props::PropKind::FixedPropaneBase;
            let thin = prop
                .barrel
                .as_ref()
                .filter(|p| rockport_assets::thin_props::is_sequence(p.source.sequence_key));
            let street = prop.barrel.as_ref().filter(|r| {
                rockport_assets::impact_fragments::street_actions(r.source.sequence_key).is_some()
            });
            let classification = if street.is_some() {
                "street_furniture_sequence"
            } else if thin.is_some() {
                "verified_registered_thin_sequence"
            } else if fixed {
                "verified_fixed_propane_base"
            } else if detach.is_some() {
                "verified_detach_fragments"
            } else if wood {
                if wood_parts == 0 {
                    "verified_wood_impact_sound"
                } else {
                    "verified_wood_impact_fragments"
                }
            } else if coin {
                "verified_coin_release"
            } else if impact.is_some() {
                "verified_impact_fragments"
            } else if glass {
                "verified_breakable_glass"
            } else if prop.guarded_release.is_some_and(|r| r > 0.) {
                "verified_pinned_movable"
            } else if metal_post {
                "verified_pinned_metal_post_sequence"
            } else if prop.kind == rockport_assets::props::PropKind::ChevronSign {
                "verified_pinned_chevron_sequence"
            } else if prop.barrel.is_some() {
                "verified_pinned_barrel_sequence"
            } else if prop.destruction.is_some() {
                "verified_breakable_resource_contract"
            } else {
                "verified_movable"
            };
            let post_destruction;
            let destruction = if let Some(program) = thin.or(street) {
                post_destruction = format!(
                    "original_sequence_{:08x}_{}_bound_fragments",
                    program.source.sequence_key,
                    program.fragments.len()
                );
                post_destruction.as_str()
            } else if fixed {
                "original_fixed_no_sequence"
            } else if let Some(resource) = detach {
                post_destruction = format!(
                    "original_detach_sequence_{}_bound_fragments",
                    resource.fragments.len()
                );
                post_destruction.as_str()
            } else if wood && wood_parts > 0 {
                post_destruction = format!("original_wood_impact_{}_bound_fragments", wood_parts);
                post_destruction.as_str()
            } else if wood {
                "original_impact_sound_no_bound_fragments"
            } else if coin {
                "original_hitcoin1_release"
            } else if let Some(resource) = impact {
                post_destruction = format!(
                    "original_impact_sequence_{}_bound_fragments",
                    resource.fragments.len()
                );
                post_destruction.as_str()
            } else if glass {
                post_destruction = format!(
                    "original_glass_sequence_{}_bound_shards",
                    prop.barrel
                        .as_ref()
                        .ok_or("missing glass program")?
                        .fragments
                        .len()
                );
                post_destruction.as_str()
            } else if prop.guarded_release.is_some() {
                "original_sequence_no_bound_actions"
            } else if metal_post {
                let fragments = prop
                    .barrel
                    .as_ref()
                    .ok_or("missing metal post sequence")?
                    .fragments
                    .len();
                if fragments == 0 {
                    "original_metal_post_release_no_bound_fragments"
                } else {
                    post_destruction =
                        format!("original_metal_post_release_{fragments}_bound_fragments");
                    post_destruction.as_str()
                }
            } else if prop.kind == rockport_assets::props::PropKind::ChevronSign {
                "original_chevron_sequence_three_fragments_partial_effects"
            } else if let Some(barrel) = &prop.barrel {
                if barrel.fragments.is_empty() {
                    "original_barrel_sequence_no_bound_fragments_partial_effects"
                } else {
                    "original_barrel_sequence_two_fragments_partial_effects"
                }
            } else if prop.destruction.is_some() {
                "original_storefront_sequence_six_fragments_partial_effects"
            } else if prop.attribute_key == 0xae27_4928 {
                "no_hierarchy_bound_fragments"
            } else {
                "not_implemented"
            };
            let id = prop.identity;
            let collision_representation =
                if prop.kind == rockport_assets::props::PropKind::ChevronSign {
                    "original_masked_child_box"
                } else if let Some(shape) = &prop.compound {
                    if shape.ground_points_native.is_empty() {
                        "original_masked_contact_boxes"
                    } else {
                        "original_masked_child_boxes_and_terrain_probes"
                    }
                } else {
                    "original_root_box"
                };
            let floats = |v: &[f32]| {
                v.iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let effects = prop
                .effect_references
                .iter()
                .map(|x| format!("{x:08x}"))
                .collect::<Vec<_>>()
                .join(" ");
            let placement_source =
                if prop.identity.registration_offset & rockport_assets::props::SCENERY_BODY_ID != 0
                {
                    "host_matching_solid"
                } else {
                    "34027+exact34108_handle"
                };
            let confidence = if placement_source == "host_matching_solid" {
                "inferred_from_registered_copy"
            } else {
                "native_registration_and_asset_join"
            };
            let support = if (prop.visual_scale - glam::Vec3::ONE).abs().max_element() > 0.001 {
                "scaled_visual_rigid_pose"
            } else {
                "unit_scale_catalog_supported"
            };
            println!(
                "{},{},{},{},{},{},{},{:08x},{:08x},{:08x},{classification},TRACKS/STREAML2RA.BUN,{placement_source},{collision_representation},{},{},{},{},{},{},{destruction},{},{},{confidence},{support},{},{},{}",
                id.disk_section,
                id.scene_id,
                id.placement_index,
                id.registration_offset,
                id.registration_index,
                id.scenery_handle,
                prop.model_name,
                prop.solid_keys[0],
                prop.collision_key,
                prop.attribute_key,
                prop.mass,
                prop.gravity_y,
                floats(&prop.half_extents.to_array()),
                floats(&prop.local_center.to_array()),
                floats(&prop.local_inertia.to_array()),
                floats(&prop.original_pose.to_cols_array()),
                effects,
                id.disk_section,
                prop.vehicle_unaffected,
                floats(&prop.visual_scale.to_array()),
                floats(&prop.placed_center().to_array())
            );
            count += 1;
        }
    }
    eprintln!("supported={count} unsupported_configurations={unsupported}");
    Ok(())
}
