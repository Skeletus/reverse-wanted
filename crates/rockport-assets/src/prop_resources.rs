//! Complete bounded original prop resource index, independent of runtime admission.
//! Typed references preserve original action words; decoding does not execute them.
use crate::destruction::{collision_part, CollisionPart, SequenceEntry};
use nfsmw_formats::{chunk::Chunks, prop_hierarchy, prop_sequence};
use std::{collections::BTreeMap, error::Error, sync::Arc};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug)]
pub struct CollisionResource {
    pub table_offset: usize,
    pub file_offset: usize,
    pub parts: Vec<CollisionPart>,
    /// Additional primitive payload is retained, never discarded as padding.
    pub tail: Vec<u8>,
}

/// 6870e0 retains the first child for a key in one 8003b900 table.
/// 681340 searches resident tables in runtime order, which a file alone cannot establish.
pub(crate) fn first_in_one_table<T>(entries: &[T], table: impl Fn(&T) -> usize) -> Option<&T> {
    let first = entries.first()?;
    let owner = table(first);
    entries
        .iter()
        .all(|entry| table(entry) == owner)
        .then_some(first)
}

impl CollisionResource {
    pub(crate) fn selected(entries: &[Self]) -> Option<&Self> {
        first_in_one_table(entries, |entry| entry.table_offset)
    }
}

#[derive(Debug, Clone)]
pub enum ActionReference {
    Effect {
        resource_tag: u32,
        marker_key: u32,
        words: [u32; 8],
    },
    Part {
        source_marker: u32,
        target_marker: u32,
        attribute_key: u32,
        words: [u32; 12],
    },
    Unsupported {
        type_key: u32,
        payload: Vec<u8>,
    },
}

#[derive(Debug)]
pub struct SequenceResource {
    pub file_offset: usize,
    pub entries: Vec<SequenceEntry>,
    /// Ordered lists keyed by the original entry tag, not by a guessed event.
    pub actions: BTreeMap<u32, Vec<ActionReference>>,
}

#[derive(Debug)]
pub struct PropResources {
    /// Original controller name key -> containing entry table. Two L2RA tables
    /// each have two named controllers with different state-machine roots.
    pub sequences: BTreeMap<u32, Arc<SequenceResource>>,
    pub hierarchies: BTreeMap<u32, prop_hierarchy::PropHierarchy>,
    pub collisions: BTreeMap<u32, Vec<CollisionResource>>,
}

fn word(b: &[u8], p: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        b.get(p..p.checked_add(4).ok_or("resource offset overflow")?)
            .ok_or("truncated prop resource")?
            .try_into()?,
    ))
}

fn action_reference(action: prop_sequence::Action<'_>) -> ActionReference {
    match (action.type_key, action.payload.len()) {
        (0xc1af_4fdd, 32) => {
            let words = std::array::from_fn(|i| {
                u32::from_le_bytes(action.payload[i * 4..i * 4 + 4].try_into().unwrap())
            });
            ActionReference::Effect {
                resource_tag: words[1],
                marker_key: words[2],
                words,
            }
        }
        (0x2554_c48a, 48) => {
            let words = std::array::from_fn(|i| {
                u32::from_le_bytes(action.payload[i * 4..i * 4 + 4].try_into().unwrap())
            });
            ActionReference::Part {
                source_marker: words[1],
                target_marker: words[2],
                attribute_key: words[3],
                words,
            }
        }
        _ => ActionReference::Unsupported {
            type_key: action.type_key,
            payload: action.payload.to_vec(),
        },
    }
}

impl PropResources {
    pub fn from_track(track: &[u8]) -> Result<Self> {
        let mut sequences = BTreeMap::new();
        for sequence in prop_sequence::parse(track, 0)? {
            let mut keys = Vec::new();
            for name in sequence
                .entries
                .iter()
                .filter(|entry| entry.tag >> 16 == 0x694e)
            {
                if !sequence.entries.iter().any(|descriptor| {
                    descriptor.tag >> 16 == 0x6545
                        && descriptor.key == name.key
                        && word(descriptor.payload, 0).ok() == Some(name.tag)
                }) {
                    return Err("sequence controller name has no matching descriptor".into());
                }
                keys.push(name.key);
            }
            if keys.is_empty() {
                return Err("sequence has no original controller identity".into());
            }
            let mut actions = BTreeMap::new();
            for entry in &sequence.entries {
                if entry.tag >> 16 == 0x656c
                    && actions
                        .insert(
                            entry.tag,
                            entry.actions()?.into_iter().map(action_reference).collect(),
                        )
                        .is_some()
                {
                    return Err("duplicate sequence action tag".into());
                }
            }
            let resource = SequenceResource {
                file_offset: sequence.file_offset,
                entries: sequence
                    .entries
                    .into_iter()
                    .map(|e| SequenceEntry {
                        tag: e.tag,
                        key: e.key,
                        source_offset: e.file_offset,
                        payload: e.payload.to_vec(),
                    })
                    .collect(),
                actions,
            };
            let resource = Arc::new(resource);
            for key in keys {
                if sequences.insert(key, Arc::clone(&resource)).is_some() {
                    return Err("duplicate sequence controller identity".into());
                }
            }
        }
        let hierarchies = prop_hierarchy::parse(track)?
            .into_iter()
            .map(|h| (h.root_solid_key, h))
            .collect();
        let mut collisions = BTreeMap::new();
        for parent in Chunks::new(track) {
            let parent = parent?;
            if parent.id != 0x8003_b900 {
                continue;
            }
            for child in Chunks::new(parent.payload) {
                let child = child?;
                if child.id != 0x3b901 {
                    continue;
                }
                let absolute = parent.offset + child.offset + 16;
                let pad = (16 - absolute % 16) % 16;
                let key = word(child.payload, pad)?;
                let n = word(child.payload, pad + 4)? as usize;
                let length = n.checked_mul(48).ok_or("collision count overflow")?;
                let start = pad + 16;
                let end = start
                    .checked_add(length)
                    .ok_or("collision range overflow")?;
                let bytes = child
                    .payload
                    .get(start..end)
                    .ok_or("truncated collision records")?;
                let parts = bytes
                    .chunks_exact(48)
                    .enumerate()
                    .map(|(i, r)| collision_part(r, absolute + start + i * 48))
                    .collect::<Result<Vec<_>>>()?;
                collisions
                    .entry(key)
                    .or_insert_with(Vec::new)
                    .push(CollisionResource {
                        table_offset: parent.offset,
                        file_offset: absolute + pad,
                        parts,
                        tail: child.payload[end..].to_vec(),
                    });
            }
        }
        Ok(Self {
            sequences,
            hierarchies,
            collisions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_or_wrong_length_action_remains_opaque() {
        for (type_key, size) in [(1, 32), (0xc1af_4fdd, 31), (0x2554_c48a, 47)] {
            let bytes = vec![0x7f; size];
            assert!(
                matches!(action_reference(prop_sequence::Action { type_key, payload: &bytes }),
                ActionReference::Unsupported { payload, .. } if payload == bytes)
            );
        }
    }
    #[test]
    #[ignore = "requires NFS_MW_ROOT original assets"]
    fn installed_water_barrel_retains_non_storefront_actions() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let resources = PropResources::from_track(&track).unwrap();
        assert_eq!(resources.sequences.len(), 75);
        assert!(Arc::ptr_eq(
            &resources.sequences[&0x471f0cf7],
            &resources.sequences[&0xcf670e7b]
        ));
        let dumpster = &resources.collisions[&0xf52b_1011];
        assert_eq!(
            dumpster.iter().map(|r| r.parts.len()).collect::<Vec<_>>(),
            [4, 1]
        );
        assert_eq!(
            CollisionResource::selected(dumpster).unwrap().file_offset,
            0x121bd0
        );

        let water = &resources.sequences[&0x5a9d_ccc6];
        let actions = &water.actions[&0x656c_0000];
        assert_eq!(actions.len(), 8);
        assert!(matches!(
            actions[0],
            ActionReference::Effect {
                marker_key: 0xcb4c_faf6,
                ..
            }
        ));
        assert!(
            matches!(actions[2], ActionReference::Part { attribute_key: 0, words, .. } if words[10] == 1)
        );
        assert_eq!(resources.collisions[&0xaf11_a480][0].parts.len(), 2);
        assert_eq!(resources.collisions[&0xd52d_2ff3][0].parts.len(), 9);
    }
}
