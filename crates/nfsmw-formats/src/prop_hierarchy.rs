//! Original scenery part-to-solid tables (0x8003410b / 0x3410c).
//!
//! Records bind sequence part markers to original solids. Hierarchy words remain
//! raw: this decoder does not invent transforms, visibility, or destruction.
//! Evidence: analysis/m6.3/destruction-effects/inventory/hierarchies.json.
use crate::{chunk::Chunks, u32le, Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropPart {
    pub source_offset: usize,
    pub marker_key: u32,
    pub solid_key: u32,
    pub raw_word_08: u32,
    pub raw_hierarchy_word: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropHierarchy {
    pub source_offset: usize,
    pub root_solid_key: u32,
    /// Duplicate marker keys can occur in distinct hierarchy branches.
    pub parts: Vec<PropPart>,
}

/// Decode one leaf payload with an absolute payload offset for diagnostics.
pub fn parse_payload(bytes: &[u8], source_offset: usize) -> Result<PropHierarchy> {
    let root_solid_key = u32le(bytes, 0)?;
    let count = u32le(bytes, 4)? as usize;
    let expected = count
        .checked_mul(16)
        .and_then(|n| n.checked_add(8))
        .ok_or(Error("prop hierarchy count overflow"))?;
    if expected != bytes.len() {
        return Err(Error("prop hierarchy count does not match payload"));
    }
    source_offset
        .checked_add(expected)
        .ok_or(Error("prop hierarchy source offset overflow"))?;
    let mut parts = Vec::with_capacity(count);
    for index in 0..count {
        let at = 8 + index * 16;
        parts.push(PropPart {
            source_offset: source_offset + at,
            marker_key: u32le(bytes, at)?,
            solid_key: u32le(bytes, at + 4)?,
            raw_word_08: u32le(bytes, at + 8)?,
            raw_hierarchy_word: u32le(bytes, at + 12)?,
        });
    }
    Ok(PropHierarchy {
        source_offset,
        root_solid_key,
        parts,
    })
}

/// Read the original top-level hierarchy container without scanning arbitrary
/// bytes for signatures. Other top-level chunks remain opaque.
pub fn parse(bytes: &[u8]) -> Result<Vec<PropHierarchy>> {
    let mut result = Vec::new();
    let mut keys = std::collections::BTreeSet::new();
    for chunk in Chunks::new(bytes) {
        let chunk = chunk?;
        if chunk.id != 0x8003_410b {
            continue;
        }
        for leaf in Chunks::new(chunk.payload) {
            let leaf = leaf?;
            if leaf.id != 0x0003_410c {
                return Err(Error("unsupported prop hierarchy child"));
            }
            let offset = chunk
                .offset
                .checked_add(16)
                .and_then(|n| n.checked_add(leaf.offset))
                .ok_or(Error("prop hierarchy source offset overflow"))?;
            let hierarchy = parse_payload(leaf.payload, offset)?;
            if !keys.insert(hierarchy.root_solid_key) {
                return Err(Error("duplicate prop hierarchy root"));
            }
            result.push(hierarchy);
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(id: u32, payload: &[u8]) -> Vec<u8> {
        let mut bytes = id.to_le_bytes().to_vec();
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(payload);
        bytes
    }

    fn payload() -> Vec<u8> {
        [
            0x12345678_u32,
            2,
            11,
            21,
            0,
            0x0102ff00,
            11,
            22,
            7,
            0x03000101,
        ]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect()
    }

    #[test]
    fn preserves_original_part_identity_and_raw_hierarchy() {
        let bytes = chunk(0x8003410b, &chunk(0x3410c, &payload()));
        let rows = parse(&bytes).unwrap();
        assert_eq!(rows[0].source_offset, 16);
        assert_eq!(rows[0].root_solid_key, 0x12345678);
        assert_eq!(rows[0].parts[0].source_offset, 24);
        assert_eq!(
            rows[0].parts[1],
            PropPart {
                source_offset: 40,
                marker_key: 11,
                solid_key: 22,
                raw_word_08: 7,
                raw_hierarchy_word: 0x03000101,
            }
        );
        // Duplicate marker names are retained, never silently collapsed.
        assert_eq!(rows[0].parts.len(), 2);
    }

    #[test]
    fn rejects_malformed_counts_truncation_and_ambiguous_roots() {
        let data = payload();
        for n in 0..data.len() {
            assert!(parse_payload(&data[..n], 0).is_err());
        }
        let mut trailing = data.clone();
        trailing.push(0);
        assert!(parse_payload(&trailing, 0).is_err());
        let mut huge = data.clone();
        huge[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(parse_payload(&huge, 0).is_err());
        assert!(parse_payload(&data, usize::MAX).is_err());
        let mut duplicates = chunk(0x3410c, &data);
        duplicates.extend_from_slice(&chunk(0x3410c, &data));
        assert!(parse(&chunk(0x8003410b, &duplicates)).is_err());
        assert!(parse(&chunk(0x8003410b, &chunk(1, &data))).is_err());
        let framed = chunk(0x8003410b, &chunk(0x3410c, &data));
        assert!(parse(&framed[..framed.len() - 1]).is_err());
    }

    #[test]
    #[ignore = "requires locally installed assets and NFS_MW_ROOT"]
    fn original_storefront_part_and_placement_joins() {
        use std::io::{Read, Seek, SeekFrom};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let hierarchies = parse(&track).unwrap();
        assert_eq!(hierarchies.len(), 133);
        let storefront = hierarchies
            .iter()
            .find(|h| h.root_solid_key == 0x94cdab18)
            .unwrap();
        assert_eq!(storefront.source_offset, 0x7a430);
        assert_eq!(storefront.parts.len(), 8);
        for (i, marker) in [
            0x863c2522, 0x8395a1c1, 0x4832ae9d, 0x4c1b1e37, 0x159241e3, 0x42e62a86,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(storefront.parts[i + 1].marker_key, marker);
            assert_eq!(storefront.parts[i + 1].solid_key, 0xb9585380 + i as u32);
            assert_eq!(storefront.parts[i + 1].raw_hierarchy_word, 0x08000001);
        }
        let handles = crate::props::parse_scenery_handles(&track).unwrap();
        let mut stream = std::fs::File::open(root.join("TRACKS/STREAML2RA.BUN")).unwrap();
        let directory =
            crate::scenery::directory(&track, stream.metadata().unwrap().len() as usize).unwrap();
        let geometry = directory.iter().find(|s| s.id == 2268).unwrap();
        let mut geometry_bytes = vec![0; geometry.stream_bytes];
        stream
            .seek(SeekFrom::Start(geometry.stream_offset as u64))
            .unwrap();
        stream.read_exact(&mut geometry_bytes).unwrap();
        let solids = crate::world_mesh::parse(&geometry_bytes, geometry.stream_offset).unwrap();
        for i in 0..7 {
            let solid = solids.iter().find(|s| s.key == 0xb9585380 + i).unwrap();
            assert_eq!(solid.name, format!("CAMPUS_BREAKDOOR_FRAG{:02}", i + 1));
            let mesh = crate::world_mesh::decode(solid).unwrap();
            assert!(mesh.streams.iter().any(|s| !s.vertices.is_empty()));
            assert!(mesh.draws.iter().any(|d| !d.indices.is_empty()));
        }
        let mut found = 0;
        for section in directory.into_iter().filter(|s| [757, 771].contains(&s.id)) {
            let mut bytes = vec![0; section.stream_bytes];
            stream
                .seek(SeekFrom::Start(section.stream_offset as u64))
                .unwrap();
            stream.read_exact(&mut bytes).unwrap();
            let scenery = crate::scenery::parse(&bytes, section.stream_offset).unwrap();
            for group in crate::props::parse(&bytes, section.stream_offset).unwrap() {
                for row in group
                    .records
                    .into_iter()
                    .filter(|r| r.attribute_key == 0xcc712dd6)
                {
                    let handle = handles[row.scenery_handle as usize];
                    assert!(handle.scene_id >= 0 && handle.placement_index >= 0);
                    let scene = scenery
                        .iter()
                        .find(|s| s.section_id == handle.scene_id as u32)
                        .unwrap();
                    let placement = &scene.placements[handle.placement_index as usize];
                    let model = &scene.models[placement.model_index];
                    assert_eq!(model.name, "XO_Campus_BreakDoor01_1");
                    assert_eq!(model.keys[0], storefront.root_solid_key);
                    assert_eq!(row.collision_key, 0xb49b5a9f);
                    found += 1;
                }
            }
        }
        assert_eq!(found, 2);
    }
}
