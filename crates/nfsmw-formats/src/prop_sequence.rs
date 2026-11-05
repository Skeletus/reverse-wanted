//! Bounded disk framing for original 3b811 CARP prop sequence resources.
//! This reader preserves action payloads; it does not invent VM semantics.
use crate::{chunk, u32le, Error, Result};

#[derive(Debug)]
pub struct Sequence<'a> {
    pub file_offset: usize,
    pub entries: Vec<Entry<'a>>,
}
#[derive(Debug)]
pub struct Entry<'a> {
    pub tag: u32,
    pub key: u32,
    pub file_offset: usize,
    pub payload: &'a [u8],
}
#[derive(Debug)]
pub struct Action<'a> {
    pub type_key: u32,
    pub payload: &'a [u8],
}

fn range(bytes: &[u8], offset: usize, length: usize) -> Result<&[u8]> {
    bytes
        .get(
            offset
                ..offset
                    .checked_add(length)
                    .ok_or(Error("sequence range overflow"))?,
        )
        .ok_or(Error("sequence range outside resource"))
}

impl Entry<'_> {
    /// The el-prefixed action-list carrier, retaining opaque action types.
    pub fn actions(&self) -> Result<Vec<Action<'_>>> {
        if self.tag >> 16 != 0x656c {
            return Err(Error("entry is not a sequence action list"));
        }
        let count = u32le(self.payload, 0)? as usize;
        if count > 4096 {
            return Err(Error("sequence action count cap"));
        }
        let table = range(self.payload, 16, count * 16)?;
        table
            .chunks_exact(16)
            .enumerate()
            .map(|(i, row)| {
                if u32le(row, 12)? != 0 {
                    return Err(Error("unsupported sequence action reserved word"));
                }
                let start = (16 + i * 16)
                    .checked_add(u32le(row, 8)? as usize)
                    .ok_or(Error("sequence action offset overflow"))?;
                Ok(Action {
                    type_key: u32le(row, 0)?,
                    payload: range(self.payload, start, u32le(row, 4)? as usize)?,
                })
            })
            .collect()
    }
}

pub fn parse(bytes: &[u8], file_base: usize) -> Result<Vec<Sequence<'_>>> {
    let mut sequences = Vec::new();
    chunk::walk(bytes, 16, 1_000_000, |chunk, _| {
        if chunk.id != 0x3b811 {
            return Ok(());
        }
        if sequences.len() == 4096 {
            return Err(Error("prop sequence count cap"));
        }
        let payload_base = file_base
            .checked_add(chunk.offset)
            .and_then(|n| n.checked_add(8))
            .ok_or(Error("prop sequence file offset overflow"))?;
        let mut pad = (16 - payload_base % 16) % 16;
        if u32le(chunk.payload, pad)? != 0x4341_5250 {
            pad += 16;
        }
        let carp = chunk
            .payload
            .get(pad..)
            .ok_or(Error("missing sequence CARP"))?;
        if u32le(carp, 0)? != 0x4341_5250 || u32le(carp, 4)? != 0x1a {
            return Err(Error("unsupported sequence CARP header"));
        }
        let count = u32le(carp, 8)? as usize;
        let table = (u32le(carp, 12)? as usize)
            .checked_mul(16)
            .ok_or(Error("sequence table overflow"))?;
        if count > 4096 {
            return Err(Error("sequence entry count cap"));
        }
        range(carp, table, count * 16)?;
        let mut entries = Vec::with_capacity(count);
        for i in 0..count {
            let at = table + i * 16;
            let flags = u32le(carp, at + 4)?;
            if flags & 2 == 0 {
                return Err(Error("runtime sequence pointer in disk resource"));
            }
            let start = at
                .checked_add(u32le(carp, at + 12)? as usize)
                .ok_or(Error("sequence entry offset overflow"))?;
            let payload = range(carp, start, (flags >> 8) as usize)?;
            let entry = Entry {
                tag: u32le(carp, at)?,
                key: u32le(carp, at + 8)?,
                file_offset: payload_base
                    .checked_add(pad)
                    .and_then(|n| n.checked_add(start))
                    .ok_or(Error("sequence entry file offset overflow"))?,
                payload,
            };
            if entry.tag >> 16 == 0x656c {
                entry.actions()?;
            }
            entries.push(entry);
        }
        sequences.push(Sequence {
            file_offset: payload_base - 8,
            entries,
        });
        Ok(())
    })?;
    Ok(sequences)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_action_offsets_and_counts_are_rejected() {
        let mut payload = [0u8; 48];
        payload[0..4].copy_from_slice(&1u32.to_le_bytes());
        payload[16..20].copy_from_slice(&0xc1af_4fddu32.to_le_bytes());
        payload[20..24].copy_from_slice(&16u32.to_le_bytes());
        payload[24..28].copy_from_slice(&16u32.to_le_bytes());
        fn entry(p: &[u8]) -> Entry<'_> {
            Entry {
                tag: 0x656c_0000,
                key: 0,
                file_offset: 0,
                payload: p,
            }
        }
        assert_eq!(entry(&payload).actions().unwrap()[0].type_key, 0xc1af_4fdd);
        for end in 0..payload.len() {
            assert!(entry(&payload[..end]).actions().is_err());
        }
        payload[24..28].fill(0xff);
        assert!(entry(&payload).actions().is_err());
    }
    #[test]
    #[ignore = "requires installed original game"]
    fn installed_glass_sequence_retains_original_action_types() {
        let root = std::env::var("NFS_MW_ROOT").expect("NFS_MW_ROOT");
        let bytes = std::fs::read(std::path::Path::new(&root).join("TRACKS/L2RA.BUN")).unwrap();
        let sequences = parse(&bytes, 0).unwrap();
        assert_eq!(sequences.len(), 73);
        let glass = sequences
            .iter()
            .find(|s| s.entries.iter().any(|e| e.key == 0xd6e6_c98f))
            .unwrap();
        let mut types = std::collections::BTreeMap::new();
        for entry in &glass.entries {
            if entry.tag >> 16 == 0x656c {
                for action in entry.actions().unwrap() {
                    *types.entry(action.type_key).or_insert(0) += 1;
                }
            }
        }
        assert_eq!(types.get(&0xc1af_4fdd), Some(&10));
        assert_eq!(types.get(&0x2554_c48a), Some(&10));
        assert!(parse(&bytes, usize::MAX).is_err());
    }
}
