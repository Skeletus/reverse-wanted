//! Complete scenery metadata census. This is a discovery boundary, not a prop taxonomy.
use super::{CatalogEntry, OriginalSource};
use glam::{Mat3, Mat4, Vec3};
use nfsmw_formats::scenery;
use std::{
    collections::BTreeMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

pub(super) fn discover(
    root: &Path,
    legacy: &mut Vec<CatalogEntry>,
    mut loader: crate::sector::SectorLoader,
) -> Result<(), Box<dyn std::error::Error>> {
    let _profile = nfsmw_render::profile::span("assets.catalog_discovery");
    let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
    let mut stream = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let sections = scenery::directory(&track, stream.metadata()?.len() as usize)?;
    let mut found = BTreeMap::<String, CatalogEntry>::new();
    let props = loader.prop_catalog();
    loader.clear_decoded_cache();
    let preview_cache = std::sync::Arc::new(std::sync::Mutex::new(super::PreviewCache {
        loader,
        last: None,
    }));
    let mut registered_pairs = BTreeMap::new();
    let attributes = std::fs::read(root.join("GLOBAL/attributes.bin"))?;
    let mut metadata = super::registration::Index::new(&track, &attributes)?;
    let mut record =
        |bytes: &[u8], base, sector: Option<u32>| -> Result<(), Box<dyn std::error::Error>> {
            let scenes = scenery::parse(bytes, base)?;
            let registrations = if let Some(sector) = sector {
                props
                    .records_for_scenery(sector, bytes, base, &scenes)?
                    .props
            } else {
                Vec::new()
            };
            let original_registrations = metadata.records(bytes, base)?;
            let supported_by_offset: BTreeMap<_, _> = registrations
                .iter()
                .map(|prop| (prop.identity.registration_offset, prop))
                .collect();
            for scene in scenes {
                let mut placements_by_model = vec![Vec::new(); scene.models.len()];
                for (ordinal, placement) in scene.placements.iter().enumerate() {
                    placements_by_model
                        .get_mut(placement.model_index)
                        .ok_or("invalid scenery model index")?
                        .push((ordinal, placement));
                }
                for (model_index, model) in scene.models.iter().enumerate() {
                    let hex_name = model
                        .name
                        .as_bytes()
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>();
                    let keys = model
                        .keys
                        .iter()
                        .map(|v| format!("{v:08x}"))
                        .collect::<Vec<_>>()
                        .join(",");
                    let tail = model.raw_tail[1..]
                        .iter()
                        .map(|v| format!("{v:08x}"))
                        .collect::<Vec<_>>()
                        .join(",");
                    let id = format!("nfsmw-scenery/{hex_name}/{keys}/{tail}");
                    let entry = found.entry(id.clone()).or_insert_with(|| {
                        catalog_entry(id, root, scene.section_id, model, &preview_cache)
                    });
                    for (ordinal, placement) in placements_by_model[model_index].iter().copied() {
                        let key = (scene.section_id, ordinal);
                        let records = original_registrations
                            .get(&key)
                            .map(Vec::as_slice)
                            .unwrap_or(&[]);
                        let supported = records.iter().find_map(|record| {
                            supported_by_offset.get(&record.source_offset).copied()
                        });
                        let groups = metadata.groups.get(&key).map(Vec::as_slice).unwrap_or(&[]);
                        consider_placement(
                            entry, sector, model, key, placement, records, supported, groups,
                        );
                        for record in records {
                            let pair = (record.attribute_key, record.collision_key);
                            let entry = registered_pairs.entry(pair).or_insert_with(|| {
                                catalog_entry(
                                    format!("nfsmw-registration/{:08x}/{:08x}", pair.0, pair.1),
                                    root,
                                    scene.section_id,
                                    model,
                                    &preview_cache,
                                )
                            });
                            consider_placement(
                                entry,
                                sector,
                                model,
                                key,
                                placement,
                                std::slice::from_ref(record),
                                supported_by_offset.get(&record.source_offset).copied(),
                                groups,
                            );
                        }
                    }
                }
            }
            Ok(())
        };
    record(&track, 0, None)?;
    let mut bytes = Vec::new();
    for section in sections {
        if section.stream_bytes > 64 * 1024 * 1024 {
            // The installed 2500 texture pack exceeds 64 MiB. Inspect its framing
            // without loading texture payloads simply to discover scenery metadata.
            let mut at = section.stream_offset;
            let end = at
                .checked_add(section.stream_bytes)
                .ok_or("catalog section overflow")?;
            while at < end {
                stream.seek(SeekFrom::Start(at as u64))?;
                let mut header = [0u8; 8];
                stream.read_exact(&mut header)?;
                let id = u32::from_le_bytes(header[..4].try_into()?);
                let size = u32::from_le_bytes(header[4..].try_into()?) as usize + 8;
                let next = at.checked_add(size).ok_or("catalog chunk overflow")?;
                if next > end {
                    return Err("catalog chunk outside section".into());
                }
                if id == 0x80034100 {
                    if size > 64 * 1024 * 1024 {
                        return Err("scenery metadata exceeds bounded decoder".into());
                    }
                    stream.seek(SeekFrom::Start(at as u64))?;
                    bytes.resize(size, 0);
                    stream.read_exact(&mut bytes)?;
                    record(&bytes, at, Some(section.id))?;
                }
                at = next;
            }
            continue;
        }
        stream.seek(SeekFrom::Start(section.stream_offset as u64))?;
        bytes.resize(section.stream_bytes, 0);
        stream.read_exact(&mut bytes)?;
        record(&bytes, section.stream_offset, Some(section.id))?;
    }
    legacy.extend(registered_pairs.into_values());
    legacy.extend(found.into_values());
    Ok(())
}

fn catalog_entry(
    id: String,
    root: &Path,
    scene: u32,
    model: &scenery::Model,
    preview_cache: &std::sync::Arc<std::sync::Mutex<super::PreviewCache>>,
) -> CatalogEntry {
    CatalogEntry {
        id,
        name: model.name.clone(),
        meshes: Vec::new(),
        bounds: [Vec3::ZERO; 2],
        prop: None,
        original: Some(OriginalSource {
            preview_cache: preview_cache.clone(),
            root: root.into(),
            sector: None,
            scene,
            placement: None,
            pose: Mat4::IDENTITY,
            solid_keys: model.keys,
            placement_count: 0,
            registrations: Vec::new(),
            group_placements: BTreeMap::new(),
            representative_groups: Vec::new(),
        }),
    }
}

#[allow(clippy::too_many_arguments)]
fn consider_placement(
    entry: &mut CatalogEntry,
    sector: Option<u32>,
    model: &scenery::Model,
    (scene, ordinal): (u32, usize),
    placement: &scenery::Placement,
    records: &[super::RegistrationMetadata],
    prop: Option<&crate::props::OriginalProp>,
    groups: &[nfsmw_formats::props::SceneryGroup],
) {
    let source = entry.original.as_mut().unwrap();
    source.placement_count += 1;
    for group in groups {
        *source.group_placements.entry(*group).or_default() += 1;
    }
    let current_rank = (
        entry.prop.is_some(),
        !source.registrations.is_empty(),
        source.sector.is_some(),
        !source.representative_groups.is_empty(),
    );
    let candidate_rank = (
        prop.is_some(),
        !records.is_empty(),
        sector.is_some(),
        !groups.is_empty(),
    );
    if source.placement.is_some() && candidate_rank <= current_rank {
        return;
    }
    entry.name.clone_from(&model.name);
    source.solid_keys = model.keys;
    source.sector = sector;
    source.scene = scene;
    source.placement = Some(ordinal);
    source.registrations = records.to_vec();
    source.representative_groups = groups.to_vec();
    entry.prop = prop.cloned();
    source.pose = prop.map(|prop| prop.original_pose).unwrap_or_else(|| {
        let axes = Mat3::from_cols(Vec3::X, Vec3::NEG_Z, Vec3::Y);
        let matrix = axes
            * Mat3::from_cols_array(&placement.matrix.map(|x| x as f32 / 8192.))
            * axes.inverse();
        // Keep authored scale in the preview vertices.
        let rotation = Mat3::from_cols(
            matrix.x_axis.normalize_or_zero(),
            matrix.y_axis.normalize_or_zero(),
            matrix.z_axis.normalize_or_zero(),
        );
        let mut pose = Mat4::from_mat3(rotation);
        pose.w_axis = (axes * Vec3::from(placement.translation)).extend(1.);
        pose
    });
}
