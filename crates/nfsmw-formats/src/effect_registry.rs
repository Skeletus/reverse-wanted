//! Original 8003b500 / 3b502 / 3b503 effect registry framing.
//!
//! Native 4c42f0 registers descriptors by category through 4bfce0; 45d380
//! resolves list ordinals. These ordinals are NOT audio sample indices.
//! Item words remain uninterpreted until their individual consumers are recovered.
use crate::{chunk, Error, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub file_offset: usize,
    pub category: u8,
    /// Encounter order within this category in the supplied carrier.
    pub ordinal: usize,
    /// Includes an on-disk pointer slot that the original loader overwrites.
    /// Never dereference it or use it to locate the following item chunk.
    pub raw_header: [u8; 20],
    pub items: Vec<[u16; 8]>,
}

/// Decode the observed three registry categories with bounded chunk traversal.
/// Cross-carrier loading order is deliberately outside this reader's contract.
pub fn parse(bytes: &[u8]) -> Result<Vec<Descriptor>> {
    let mut result = Vec::new();
    let mut ordinals = [0usize; 3];
    chunk::walk(bytes, 16, 1_000_000, |container, _| {
        if container.id != 0x8003_b500 {
            return Ok(());
        }
        let mut children = chunk::Chunks::new(container.payload);
        while let Some(header) = children.next() {
            let header = header?;
            if header.id != 0x3b502 || header.payload.len() != 20 {
                return Err(Error("invalid effect registry descriptor"));
            }
            let raw_header: [u8; 20] = header.payload.try_into().unwrap();
            let category = raw_header[8];
            if category > 2 {
                return Err(Error("unsupported effect registry category"));
            }
            let items = children
                .next()
                .ok_or(Error("missing effect registry items"))??;
            if items.id != 0x3b503 || items.payload.len() != usize::from(raw_header[9]) * 16 {
                return Err(Error("effect registry item count mismatch"));
            }
            if result.len() == 65_536 {
                return Err(Error("effect registry descriptor cap"));
            }
            let ordinal = ordinals[usize::from(category)];
            ordinals[usize::from(category)] += 1;
            result.push(Descriptor {
                file_offset: container.offset + 8 + header.offset,
                category,
                ordinal,
                raw_header,
                items: items
                    .payload
                    .chunks_exact(16)
                    .map(|row| {
                        std::array::from_fn(|i| u16::from_le_bytes([row[i * 2], row[i * 2 + 1]]))
                    })
                    .collect(),
            });
        }
        Ok(())
    })?;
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
    fn pair(category: u8) -> Vec<u8> {
        let mut header = [0u8; 20];
        header[8] = category;
        header[9] = 1;
        // Serialized pointer is deliberately unusable; adjacency owns the data.
        header[16..20].fill(0xff);
        let mut bytes = chunk(0x3b502, &header);
        bytes.extend(chunk(0x3b503, &[0x12; 16]));
        bytes
    }
    #[test]
    fn category_ordinals_follow_encounter_order_across_containers() {
        let mut bytes = chunk(0x8003_b500, &pair(0));
        let mut second = pair(1);
        second.extend(pair(0));
        bytes.extend(chunk(0x8003_b500, &second));
        let records = parse(&bytes).unwrap();
        assert_eq!(
            records
                .iter()
                .map(|r| (r.category, r.ordinal))
                .collect::<Vec<_>>(),
            [(0, 0), (1, 0), (0, 1)]
        );
        assert_eq!(records[0].file_offset, 8);
        assert_eq!(records[0].items, [[0x1212; 8]]);
    }
    #[test]
    fn malformed_pairs_and_unknown_categories_are_rejected() {
        let valid = chunk(0x8003_b500, &pair(0));
        for end in 1..valid.len() {
            assert!(parse(&valid[..end]).is_err(), "prefix {end}");
        }
        assert!(parse(&chunk(0x8003_b500, &pair(3))).is_err());
        let mut wrong_count = pair(0);
        wrong_count[17] = 2;
        assert!(parse(&chunk(0x8003_b500, &wrong_count)).is_err());
        assert!(parse(&chunk(0x8003_b500, &chunk(0x3b503, &[]))).is_err());
    }
    #[test]
    #[ignore = "requires installed original game"]
    fn installed_registry_preserves_all_three_categories() {
        let root = std::env::var("NFS_MW_ROOT").expect("NFS_MW_ROOT");
        let bytes = std::fs::read(std::path::Path::new(&root).join("GLOBAL/InGameB.bun")).unwrap();
        let records = parse(&bytes).unwrap();
        assert_eq!(records.len(), 720);
        for (category, count) in [(0, 608), (1, 90), (2, 22)] {
            let selected: Vec<_> = records.iter().filter(|r| r.category == category).collect();
            assert_eq!(selected.len(), count);
            assert_eq!(selected.last().unwrap().ordinal, count - 1);
        }
        assert_eq!(records[0].file_offset, 0xd10d8);
    }
}
