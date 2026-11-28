//! Original 0x34027 environmental object registration records.
//!
//! Framing: 6829d0 -> 6828d0 -> 681620; collision lookup: 681540/681340;
//! attribute lookup and scenery handle: 681620/723c90. See analysis/m6.3/.
//! The registration records do not by themselves establish dynamic behavior.
use crate::{chunk::Chunks, u32le, Error, Result};

#[derive(Debug, Clone)]
pub struct PropRegistration {
    /// Absolute original file offset of this 64-byte record.
    pub source_offset: usize,
    pub index: usize,
    /// Stored float4 rotation, preserved without normalization or conversion.
    pub rotation: [f32; 4],
    /// Original physics coordinates; scenery coordinates convert as [-y, z, x].
    pub position: [f32; 3],
    /// Fourth position word retained without assigning scale semantics.
    pub position_word_w: u32,
    pub raw_word_20: u32,
    pub collision_key: u32,
    pub attribute_key: u32,
    pub scenery_handle: u32,
    pub raw_word_30: u32,
    pub flags: u32,
    /// Disk bytes at the native runtime pointer slot; never dereferenced.
    pub runtime_slot_38: u32,
    pub raw_word_3c: u32,
}

#[derive(Debug, Clone)]
pub struct PropRegistrations {
    pub source_offset: usize,
    /// Native signed scene identifier from aligned header +8, not disk ownership.
    pub scene_id: i16,
    pub header_words: [u32; 4],
    pub relocation_marker: u8,
    pub trailing_bytes: usize,
    pub records: Vec<PropRegistration>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SceneryHandle {
    pub scene_id: i16,
    pub placement_index: i16,
    pub flags: u8,
    pub raw_byte_5: u8,
}

/// Global 0x34108 handle table: 7311f0 binds payload directly, and 723c90
/// resolves a handle with stride six. Signed indices remain explicit so invalid
/// or sentinel records cannot silently become large unsigned placement indices.
pub fn parse_scenery_handles(bytes: &[u8]) -> Result<Vec<SceneryHandle>> {
    let mut table = None;
    for chunk in Chunks::new(bytes) {
        let chunk = chunk?;
        if chunk.id != 0x34108 {
            continue;
        }
        if table.is_some() || !chunk.payload.len().is_multiple_of(6) {
            return Err(Error("duplicate or truncated scenery handle table"));
        }
        table = Some(
            chunk
                .payload
                .chunks_exact(6)
                .map(|row| SceneryHandle {
                    scene_id: i16::from_le_bytes([row[0], row[1]]),
                    placement_index: i16::from_le_bytes([row[2], row[3]]),
                    flags: row[4],
                    raw_byte_5: row[5],
                })
                .collect(),
        );
    }
    table.ok_or(Error("scenery handle table missing"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SceneryGroup {
    pub id: u16,
    pub key: u32,
}

/// 728c00 registers the packed 34109 records. Their members index the
/// six-byte 34108 handle table. Membership carries no default activation state.
pub fn scenery_groups(
    bytes: &[u8],
    handles: &[SceneryHandle],
) -> Result<std::collections::BTreeMap<(u32, usize), Vec<SceneryGroup>>> {
    let mut memberships = std::collections::BTreeMap::new();
    let mut seen = false;
    for chunk in Chunks::new(bytes) {
        let chunk = chunk?;
        if chunk.id != 0x34109 {
            continue;
        }
        if seen {
            return Err(Error("duplicate scenery group table"));
        }
        seen = true;
        let mut remaining = chunk.payload;
        while !remaining.is_empty() {
            let header = remaining
                .get(..20)
                .ok_or(Error("truncated scenery group header"))?;
            let group = SceneryGroup {
                id: u16::from_le_bytes([header[12], header[13]]),
                key: u32le(header, 8)?,
            };
            let count = usize::try_from(i16::from_le_bytes([header[14], header[15]]))
                .map_err(|_| Error("negative scenery group count"))?;
            let members_end = 20 + count * 2;
            let stride = (members_end + 3) & !3;
            let record = remaining
                .get(..stride)
                .ok_or(Error("truncated scenery group members"))?;
            for raw in record[20..members_end].chunks_exact(2) {
                let index = u16::from_le_bytes([raw[0], raw[1]]) as usize;
                let handle = handles
                    .get(index)
                    .ok_or(Error("scenery group handle outside table"))?;
                if handle.scene_id >= 0 && handle.placement_index >= 0 {
                    memberships
                        .entry((handle.scene_id as u32, handle.placement_index as usize))
                        .or_insert_with(Vec::new)
                        .push(group);
                }
            }
            remaining = &remaining[stride..];
        }
    }
    Ok(memberships)
}

fn finite_word(bytes: &[u8], offset: usize) -> Result<f32> {
    let value = f32::from_bits(u32le(bytes, offset)?);
    if !value.is_finite() {
        return Err(Error("nonfinite prop transform"));
    }
    Ok(value)
}

/// Parse bounded top-level 0x34027 chunks in a disk section.
/// Absolute offsets preserve the native 16-byte header alignment. No placements
/// are synthesized, and resource keys remain unresolved references.
pub fn parse(bytes: &[u8], file_offset: usize) -> Result<Vec<PropRegistrations>> {
    let mut result = Vec::new();
    for chunk in Chunks::new(bytes) {
        let chunk = chunk?;
        if chunk.id != 0x34027 {
            continue;
        }
        let source_offset = file_offset
            .checked_add(chunk.offset)
            .ok_or(Error("prop chunk offset overflow"))?;
        let payload_offset = source_offset
            .checked_add(8)
            .ok_or(Error("prop payload offset overflow"))?;
        let padding = (16 - payload_offset % 16) % 16;
        let header = chunk
            .payload
            .get(padding..padding + 16)
            .ok_or(Error("truncated prop header"))?;
        let scene_id = i16::from_le_bytes([header[8], header[9]]);
        let count = i16::from_le_bytes([header[12], header[13]]);
        if count < 0 {
            return Err(Error("negative prop record count"));
        }
        let count = count as usize;
        let records_start = padding + 16;
        let records_size = count
            .checked_mul(64)
            .ok_or(Error("prop record size overflow"))?;
        let records_end = records_start
            .checked_add(records_size)
            .ok_or(Error("prop record range overflow"))?;
        let rows = chunk
            .payload
            .get(records_start..records_end)
            .ok_or(Error("truncated prop records"))?;
        let mut header_words = [0; 4];
        for (i, word) in header_words.iter_mut().enumerate() {
            *word = u32le(header, i * 4)?;
        }
        let mut records = Vec::with_capacity(count);
        for (index, row) in rows.chunks_exact(64).enumerate() {
            let mut rotation = [0.; 4];
            for (i, value) in rotation.iter_mut().enumerate() {
                *value = finite_word(row, i * 4)?;
            }
            let mut position = [0.; 3];
            for (i, value) in position.iter_mut().enumerate() {
                *value = finite_word(row, 16 + i * 4)?;
            }
            records.push(PropRegistration {
                source_offset: payload_offset
                    .checked_add(records_start)
                    .and_then(|base| base.checked_add(index * 64))
                    .ok_or(Error("prop record offset overflow"))?,
                index,
                rotation,
                position,
                position_word_w: u32le(row, 0x1c)?,
                raw_word_20: u32le(row, 0x20)?,
                collision_key: u32le(row, 0x24)?,
                attribute_key: u32le(row, 0x28)?,
                scenery_handle: u32le(row, 0x2c)?,
                raw_word_30: u32le(row, 0x30)?,
                flags: u32le(row, 0x34)?,
                runtime_slot_38: u32le(row, 0x38)?,
                raw_word_3c: u32le(row, 0x3c)?,
            });
        }
        result.push(PropRegistrations {
            source_offset,
            scene_id,
            header_words,
            relocation_marker: header[14],
            trailing_bytes: chunk.payload.len() - records_end,
            records,
        });
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_groups_resolve_only_bounded_handle_indices() {
        let handle = SceneryHandle {
            scene_id: 8,
            placement_index: 5,
            flags: 0,
            raw_byte_5: 0,
        };
        let mut chunk = 0x34109u32.to_le_bytes().to_vec();
        chunk.extend(24u32.to_le_bytes());
        let mut record = [0u8; 24];
        record[8..12].copy_from_slice(&0x87de8337u32.to_le_bytes());
        record[12..14].copy_from_slice(&71u16.to_le_bytes());
        record[14..16].copy_from_slice(&1i16.to_le_bytes());
        chunk.extend(record);
        let groups = scenery_groups(&chunk, &[handle]).unwrap();
        assert_eq!(
            groups[&(8, 5)],
            [SceneryGroup {
                id: 71,
                key: 0x87de8337
            }]
        );
        assert!(scenery_groups(&chunk, &[]).is_err());
        chunk[22..24].copy_from_slice(&(-1i16).to_le_bytes());
        assert!(scenery_groups(&chunk, &[handle]).is_err());
    }

    fn fixture(base: usize) -> Vec<u8> {
        let padding = (16 - (base + 8) % 16) % 16;
        let mut payload = vec![0x11; padding + 16 + 64];
        let header = &mut payload[padding..padding + 16];
        header.fill(0);
        header[8..10].copy_from_slice(&131_i16.to_le_bytes());
        header[12..14].copy_from_slice(&1_i16.to_le_bytes());
        let row = &mut payload[padding + 16..];
        row.fill(0);
        for (i, value) in [0_f32, 1., 0., 0., -2_147.879, 152.34215, 976.42786, 1.]
            .into_iter()
            .enumerate()
        {
            row[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        for (i, value) in [
            0x1d7d_816e_u32,
            0x1d7d_816e,
            0x390c_a828,
            0x2863,
            0x2ed,
            0x4010_8000,
            0,
            0x7fc0_0123,
        ]
        .into_iter()
        .enumerate()
        {
            row[32 + i * 4..36 + i * 4].copy_from_slice(&value.to_le_bytes());
        }
        let mut bytes = 0x34027_u32.to_le_bytes().to_vec();
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&payload);
        bytes
    }

    #[test]
    fn alignment_identity_and_raw_metadata() {
        for base in 0..16 {
            let parsed = parse(&fixture(base), base).unwrap();
            let group = &parsed[0];
            let row = &group.records[0];
            assert_eq!(group.source_offset, base);
            assert_eq!(group.scene_id, 131);
            assert_eq!(row.source_offset % 16, 0);
            assert_eq!(row.position, [-2_147.879, 152.34215, 976.42786]);
            assert_eq!(row.collision_key, 0x1d7d_816e);
            assert_eq!(row.attribute_key, 0x390c_a828);
            assert_eq!(row.scenery_handle, 0x2863);
            assert_eq!(row.raw_word_30, 0x2ed);
            assert_eq!(row.flags, 0x4010_8000);
            assert_eq!(row.raw_word_3c, 0x7fc0_0123);
            assert_eq!(group.trailing_bytes, 0);
        }
    }

    #[test]
    fn rejects_truncation_counts_and_nonfinite_transform() {
        let bytes = fixture(0);
        for length in 1..bytes.len() {
            assert!(parse(&bytes[..length], 0).is_err());
        }
        let mut bytes = fixture(0);
        bytes[28..30].copy_from_slice(&(-1_i16).to_le_bytes());
        assert!(parse(&bytes, 0).is_err());
        let mut bytes = fixture(0);
        bytes[48..52].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(parse(&bytes, 0).is_err());
        assert!(parse(&fixture(0), usize::MAX).is_err());
    }

    #[test]
    fn handle_table_signed_indices_flags_and_bounds() {
        let mut bytes = 0x34108_u32.to_le_bytes().to_vec();
        bytes.extend_from_slice(&6_u32.to_le_bytes());
        bytes.extend_from_slice(&[0x83, 0, 0xff, 0xff, 0x10, 0x80]);
        assert_eq!(
            parse_scenery_handles(&bytes).unwrap(),
            [SceneryHandle {
                scene_id: 131,
                placement_index: -1,
                flags: 0x10,
                raw_byte_5: 0x80,
            }]
        );
        assert!(parse_scenery_handles(&bytes[..13]).is_err());
        let mut duplicate = bytes.clone();
        duplicate.extend_from_slice(&bytes);
        assert!(parse_scenery_handles(&duplicate).is_err());
        bytes[4..8].copy_from_slice(&5_u32.to_le_bytes());
        assert!(parse_scenery_handles(&bytes[..13]).is_err());
        assert!(parse_scenery_handles(&[]).is_err());
    }

    #[test]
    #[ignore = "requires locally installed assets and NFS_MW_ROOT"]
    fn original_registration_census() {
        use std::io::{Read, Seek, SeekFrom};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let handles = parse_scenery_handles(&track).unwrap();
        assert_eq!(handles.len(), 22340);
        let mut stream = std::fs::File::open(root.join("TRACKS/STREAML2RA.BUN")).unwrap();
        let directory =
            crate::scenery::directory(&track, stream.metadata().unwrap().len() as usize).unwrap();
        let mut total = 0;
        let mut cones = 0;
        let mut pylons = 0;
        for section in directory {
            let mut bytes = vec![0; section.stream_bytes];
            stream
                .seek(SeekFrom::Start(section.stream_offset as u64))
                .unwrap();
            stream.read_exact(&mut bytes).unwrap();
            let scenery = crate::scenery::parse(&bytes, section.stream_offset).unwrap();
            for group in parse(&bytes, section.stream_offset).unwrap() {
                assert_eq!(group.relocation_marker, 0);
                for row in group.records {
                    total += 1;
                    assert_eq!(row.runtime_slot_38, 0);
                    if row.attribute_key == 0x390c_a828 {
                        let handle = handles[row.scenery_handle as usize];
                        assert!(handle.scene_id >= 0 && handle.placement_index >= 0);
                        let scene = scenery
                            .iter()
                            .find(|scene| scene.section_id == handle.scene_id as u32)
                            .unwrap();
                        let placement = &scene.placements[handle.placement_index as usize];
                        let model = &scene.models[placement.model_index];
                        let p = placement.translation;
                        let physics = [-p[1], p[2], p[0]];
                        for (actual, expected) in row.position.iter().zip(physics) {
                            assert!((actual - expected).abs() < 0.0005);
                        }
                        match row.collision_key {
                            0x1d7d_816e => {
                                assert_eq!(model.name, "XO_TrafficConeA_1b_00");
                                cones += 1;
                            }
                            0x2eb0_fbcb => {
                                assert_eq!(model.name, "XO_RWPilonA_1b_00");
                                pylons += 1;
                            }
                            _ => panic!("unexpected cone-class collision model"),
                        }
                    }
                }
            }
        }
        assert_eq!((total, cones, pylons), (13484, 145, 149));
    }
}
