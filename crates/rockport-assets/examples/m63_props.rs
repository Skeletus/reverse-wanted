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
    println!("disk_section,scene_id,placement_index,registration_offset,registration_index,scenery_handle,model_name,solid_key,collision_key,attribute_key,classification,source_asset,placement_source,collision_representation,mass,gravity_y,half_extents_renderer,local_center_renderer,inertia_renderer,original_pose_column_major,destruction_behavior,effect_refs,streaming_owner,confidence,implementation_support");
    let mut count = 0;
    let mut unsupported = 0;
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
            let id = prop.identity;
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
            println!("{},{},{},{},{},{},{},{:08x},{:08x},{:08x},verified_movable,TRACKS/STREAML2RA.BUN,34027+exact34108_handle,single_original_box,{},{},{},{},{},{},not_yet_recovered,{},{},native_registration_and_asset_join,unit_scale_catalog_supported", id.disk_section,id.scene_id,id.placement_index,id.registration_offset,id.registration_index,id.scenery_handle,prop.model_name,prop.solid_keys[0],prop.collision_key,prop.attribute_key,prop.mass,prop.gravity_y,floats(&prop.half_extents.to_array()),floats(&prop.local_center.to_array()),floats(&prop.local_inertia.to_array()),floats(&prop.original_pose.to_cols_array()),effects,id.disk_section);
            count += 1;
        }
    }
    eprintln!("supported={count} unsupported_configurations={unsupported}");
    Ok(())
}
