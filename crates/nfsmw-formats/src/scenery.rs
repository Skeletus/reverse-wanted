//! Rockport stream directory and scenery records. See analysis/m2/sector-findings.md.
//! Unknown fields are deliberately not assigned gameplay semantics.
use crate::{chunk::Chunks, u32le, Error, Result};

#[derive(Debug, Clone)]
pub struct Section {
    pub id: u32,
    pub stream_offset: usize,
    pub stream_bytes: usize,
}

/// Read the 92-byte entries of the 0x34110 chunk and validate disk ranges.
pub fn directory(track: &[u8], stream_length: usize) -> Result<Vec<Section>> {
    let mut found = None;
    for chunk in Chunks::new(track) {
        let chunk = chunk?;
        if chunk.id != 0x34110 {
            continue;
        }
        if found.is_some() {
            return Err(Error("duplicate stream directory"));
        }
        if !chunk.payload.len().is_multiple_of(92) || chunk.payload.len() / 92 > 65536 {
            return Err(Error("invalid stream directory length"));
        }
        let mut entries = Vec::new();
        for row in chunk.payload.chunks_exact(92) {
            let start = u32le(row, 0x14)? as usize;
            let length = u32le(row, 0x18)? as usize;
            let end = start
                .checked_add(length)
                .ok_or(Error("stream range overflow"))?;
            if !start.is_multiple_of(2048) || end > stream_length {
                return Err(Error("stream section outside file or unaligned"));
            }
            let id = u16::from_le_bytes([row[8], row[9]]) as u32;
            if entries.iter().any(|e: &Section| e.id == id) {
                return Err(Error("duplicate section identifier"));
            }
            entries.push(Section {
                id,
                stream_offset: start,
                stream_bytes: length,
            });
        }
        found = Some(entries);
    }
    found.ok_or(Error("stream directory missing"))
}

#[derive(Debug, Clone)]
pub struct Model {
    pub name: String,
    /// Four native solid keys. Runtime LOD selection is not implemented here.
    pub keys: [u32; 4],
    /// Raw little-endian words at model offsets 0x38, 0x3c, 0x40, 0x44.
    /// Retained losslessly; no physics or runtime-pointer semantics are assigned.
    pub raw_tail: [u32; 4],
}

#[derive(Debug, Clone)]
pub struct Placement {
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
    pub flags: u32,
    /// Opaque disk word at placement +0x1c; not a collision reference contract.
    pub raw_word_1c: u32,
    pub translation: [f32; 3],
    /// Native signed fixed-point matrix, in stored order; scale is 1/8192.
    pub matrix: [i16; 9],
    pub model_index: usize,
}

/// Original 729120 placement predicate, after 4fae40 builds a view mask.
/// This is only the static flags gate; frustum, events and LOD are separate.
/// Evidence: analysis/rockport-engine/tunnel-obstruction-fix/native/.
pub fn placement_visible_in_view(mut flags: u32, view_mask: u32) -> bool {
    if flags & 0x0800_0040 != 0 {
        flags |= 0x0800_0040;
    }
    ((flags ^ 0xffff_ff60) & view_mask & 0x0800_00ff) == 0
}

impl Placement {
    /// Row-vector affine transform. Confirmed against original streetlight mesh
    /// positions and stored world AABBs; native corroboration is documented separately.
    pub fn transform_point(&self, point: [f32; 3]) -> [f32; 3] {
        let mut world = self.translation;
        for (column, value) in world.iter_mut().enumerate() {
            for (row, coordinate) in point.iter().enumerate() {
                *value += coordinate * self.matrix[row * 3 + column] as f32 / 8192.0;
            }
        }
        world
    }
}

#[derive(Debug, Clone)]
pub struct Scenery {
    pub source_offset: usize,
    /// Scene identifier; need not equal the containing disk section identifier.
    pub section_id: u32,
    pub models: Vec<Model>,
    pub placements: Vec<Placement>,
}

fn floats3(bytes: &[u8], offset: usize) -> Result<[f32; 3]> {
    let mut values = [0.0; 3];
    for (n, v) in values.iter_mut().enumerate() {
        *v = f32::from_bits(u32le(bytes, offset + n * 4)?);
        if !v.is_finite() {
            return Err(Error("nonfinite scenery coordinate"));
        }
    }
    Ok(values)
}

/// Parse scenery containers in one bounded disk section. Absolute base preserves
/// the original 16-byte placement alignment even for separately read sections.
pub fn parse(bytes: &[u8], base_offset: usize) -> Result<Vec<Scenery>> {
    let mut scenes = Vec::new();
    for container in Chunks::new(bytes) {
        let container = container?;
        if container.id != 0x80034100 {
            continue;
        }
        let source_offset = base_offset
            .checked_add(container.offset)
            .ok_or(Error("offset overflow"))?;
        let mut section_id = None;
        let mut models = None;
        let mut placements = None;
        for child in Chunks::new(container.payload) {
            let child = child?;
            match child.id {
                0x34101 => {
                    if section_id.is_some() {
                        return Err(Error("duplicate scenery header"));
                    }
                    let start = source_offset
                        .checked_add(16)
                        .and_then(|v| v.checked_add(child.offset))
                        .ok_or(Error("offset overflow"))?;
                    let padding = (16 - start % 16) % 16;
                    section_id = Some(u32le(child.payload, padding + 12)?);
                }
                0x34102 => {
                    if models.is_some() || !child.payload.len().is_multiple_of(72) {
                        return Err(Error("invalid scenery models"));
                    }
                    let mut rows = Vec::new();
                    for row in child.payload.chunks_exact(72) {
                        let name_end = row[..24].iter().position(|b| *b == 0).unwrap_or(24);
                        let name = std::str::from_utf8(&row[..name_end])
                            .map_err(|_| Error("invalid scenery model name"))?
                            .to_owned();
                        let mut keys = [0; 4];
                        for (n, key) in keys.iter_mut().enumerate() {
                            *key = u32le(row, 24 + n * 4)?;
                        }
                        let mut raw_tail = [0; 4];
                        for (n, word) in raw_tail.iter_mut().enumerate() {
                            *word = u32le(row, 0x38 + n * 4)?;
                        }
                        rows.push(Model {
                            name,
                            keys,
                            raw_tail,
                        });
                    }
                    models = Some(rows);
                }
                0x34103 => {
                    if placements.is_some() {
                        return Err(Error("duplicate scenery placements"));
                    }
                    let payload_offset = source_offset
                        .checked_add(16)
                        .and_then(|v| v.checked_add(child.offset))
                        .ok_or(Error("offset overflow"))?;
                    let padding = (16 - payload_offset % 16) % 16;
                    let records = child
                        .payload
                        .get(padding..)
                        .ok_or(Error("truncated placement alignment"))?;
                    if !records.len().is_multiple_of(64) || records.len() / 64 > 1_000_000 {
                        return Err(Error("invalid placement record length"));
                    }
                    let mut rows = Vec::new();
                    for row in records.chunks_exact(64) {
                        let bounds_min = floats3(row, 0)?;
                        let bounds_max = floats3(row, 12)?;
                        if (0..3).any(|n| bounds_min[n] > bounds_max[n]) {
                            return Err(Error("inverted placement bounds"));
                        }
                        let translation = floats3(row, 32)?;
                        let mut matrix = [0; 9];
                        for (n, value) in matrix.iter_mut().enumerate() {
                            *value = i16::from_le_bytes([row[44 + n * 2], row[45 + n * 2]]);
                        }
                        rows.push(Placement {
                            bounds_min,
                            bounds_max,
                            translation,
                            matrix,
                            flags: u32le(row, 24)?,
                            raw_word_1c: u32le(row, 28)?,
                            model_index: u16::from_le_bytes([row[62], row[63]]) as usize,
                        });
                    }
                    placements = Some(rows);
                }
                _ => {}
            }
        }
        let models = models.unwrap_or_default();
        let placements = placements.unwrap_or_default();
        if placements.iter().any(|p| p.model_index >= models.len()) {
            return Err(Error("placement model index outside model table"));
        }
        scenes.push(Scenery {
            source_offset,
            section_id: section_id.ok_or(Error("scenery header missing"))?,
            models,
            placements,
        });
    }
    Ok(scenes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_placement_view_masks_distinguish_player_and_auxiliary_views() {
        // Player views 1/2 unconditionally carry mask 0x12 (4fae40).
        assert!(!placement_visible_in_view(0x0008_8042, 0x12)); // Highlands RFL
        assert!(!placement_visible_in_view(0x0000_8042, 0x12)); // Highway 4 RFL
        assert!(placement_visible_in_view(0x2000_02e0, 0x12)); // authored road
        assert!(placement_visible_in_view(0, 0x12)); // no name-based rejection
        assert!(!placement_visible_in_view(0x10, 0x12));
        // Required-present bit 0x20 and the native 0x40/0x08000000 alias
        // are independent of player-view rejection bits.
        assert!(!placement_visible_in_view(0, 0x20));
        assert!(placement_visible_in_view(0x20, 0x20));
        assert!(placement_visible_in_view(0x40, 0x0800_0040));
        assert!(placement_visible_in_view(0x0800_0000, 0x0800_0040));
        assert!(!placement_visible_in_view(0, 0x40));
        assert!(placement_visible_in_view(0x0000_8042, 0x40));
    }
    fn chunk(id: u32, payload: &[u8]) -> Vec<u8> {
        let mut bytes = id.to_le_bytes().to_vec();
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(payload);
        bytes
    }
    #[test]
    fn rejects_stream_ranges_and_partial_records() {
        let mut row = [0; 92];
        row[8..12].copy_from_slice(&141u32.to_le_bytes());
        row[20..24].copy_from_slice(&2048u32.to_le_bytes());
        row[24..28].copy_from_slice(&128u32.to_le_bytes());
        let bytes = chunk(0x34110, &row);
        assert_eq!(directory(&bytes, 2176).unwrap()[0].id, 141);
        assert!(directory(&bytes, 2175).is_err());
        assert!(directory(&chunk(0x34110, &row[..91]), 2176).is_err());
    }
    #[test]
    fn rejects_unresolved_model_reference() {
        let header = chunk(0x34101, &[0; 60]);
        let mut payload = header;
        // Container header 8 + header chunk68 + placement header8 =84; pad12.
        let mut rows = vec![0; 12 + 64];
        rows[12 + 44..12 + 46].copy_from_slice(&8192i16.to_le_bytes());
        payload.extend_from_slice(&chunk(0x34103, &rows));
        assert!(parse(&chunk(0x80034100, &payload), 0).is_err());
    }

    #[test]
    fn preserves_raw_model_tail_without_interpretation() {
        let mut payload = chunk(0x34101, &[0; 60]);
        let mut model = [0; 72];
        model[..4].copy_from_slice(b"test");
        // Include a NaN-shaped word: this field is opaque, not a validated float.
        let tail = [0x7fc0_0123_u32, 0xcc91_ddbe, 0x0123_4567, 0xfedc_ba98];
        for (n, word) in tail.iter().enumerate() {
            model[0x38 + n * 4..0x3c + n * 4].copy_from_slice(&word.to_le_bytes());
        }
        payload.extend_from_slice(&chunk(0x34102, &model));
        let scenes = parse(&chunk(0x80034100, &payload), 0).unwrap();
        assert_eq!(scenes[0].models[0].name, "test");
        assert_eq!(scenes[0].models[0].raw_tail, tail);
        assert_eq!(scenes[0].models[0].keys, [0; 4]);
        assert!(scenes[0].placements.is_empty());
    }

    #[test]
    fn preserves_raw_placement_word_without_activation_semantics() {
        let mut payload = chunk(0x34101, &[0; 60]);
        payload.extend_from_slice(&chunk(0x34102, &[0; 72]));
        let mut records = vec![0; 12 + 64];
        records[12 + 28..12 + 32].copy_from_slice(&0xabcd_1234_u32.to_le_bytes());
        payload.extend_from_slice(&chunk(0x34103, &records));
        let scenes = parse(&chunk(0x80034100, &payload), 0).unwrap();
        assert_eq!(scenes[0].placements[0].raw_word_1c, 0xabcd_1234);
        assert_eq!(scenes[0].placements[0].flags, 0);
        assert_eq!(scenes[0].placements[0].model_index, 0);
    }

    #[test]
    #[ignore = "requires locally installed assets and NFS_MW_ROOT"]
    fn original_sector_141() {
        use std::io::{Read, Seek, SeekFrom};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("NFS_MW_ROOT"));
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let mut stream = std::fs::File::open(root.join("TRACKS/STREAML2RA.BUN")).unwrap();
        let entries = directory(&track, stream.metadata().unwrap().len() as usize).unwrap();
        assert_eq!(entries.len(), 720);
        let selected = entries.iter().find(|s| s.id == 141).unwrap();
        let mut bytes = vec![0; selected.stream_bytes];
        stream
            .seek(SeekFrom::Start(selected.stream_offset as u64))
            .unwrap();
        stream.read_exact(&mut bytes).unwrap();
        let scenes = parse(&bytes, selected.stream_offset).unwrap();
        assert_eq!(scenes.len(), 2);
        assert_eq!(scenes.iter().map(|s| s.models.len()).sum::<usize>(), 35);
        assert_eq!(scenes.iter().map(|s| s.placements.len()).sum::<usize>(), 65);
        assert_eq!([scenes[0].section_id, scenes[1].section_id], [141, 101]);
        assert_eq!(scenes[1].models[0].keys[0], 0x2fc6951b);
        assert_eq!(
            scenes[1].placements[1].matrix,
            [4892, -6571, 0, 6571, 4892, 0, 0, 0, 8192]
        );
    }
}
