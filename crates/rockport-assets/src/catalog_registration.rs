//! Metadata only: raw registration/handle joins and checked smackable layouts.
use nfsmw_formats::{chunk::Chunks, props};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct RegistrationMetadata {
    pub source_offset: usize,
    pub attribute_key: u32,
    pub collision_key: u32,
    pub flags: u32,
    pub sequence_key: Option<u32>,
    pub mass: Option<f32>,
    pub release: Option<f32>,
    pub vehicle_response_raw: Option<u8>,
    pub layout_offset: Option<usize>,
    pub collision_records: Option<u32>,
    pub diagnostics: Vec<String>,
}

type JoinedRegistrations = BTreeMap<(u32, usize), Vec<RegistrationMetadata>>;

pub(super) struct Index<'a> {
    pub(super) groups: BTreeMap<(u32, usize), Vec<props::SceneryGroup>>,
    handles: Vec<props::SceneryHandle>,
    attributes: Result<crate::attribute_layout::AttributeIndex<'a>, String>,
    layouts: BTreeMap<u32, Result<([u8; 32], usize), String>>,
    collisions: BTreeMap<u32, Vec<(usize, u32)>>,
}

fn word(bytes: &[u8], at: usize) -> Result<u32, Box<dyn std::error::Error>> {
    Ok(u32::from_le_bytes(
        bytes
            .get(at..at.checked_add(4).ok_or("collision range overflow")?)
            .ok_or("collision header outside resource")?
            .try_into()?,
    ))
}

impl<'a> Index<'a> {
    pub(super) fn new(
        track: &[u8],
        attributes: &'a [u8],
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut collisions = BTreeMap::<u32, Vec<(usize, u32)>>::new();
        for parent in Chunks::new(track) {
            let parent = parent?;
            if parent.id != 0x8003b900 {
                continue;
            }
            for child in Chunks::new(parent.payload) {
                let child = child?;
                if child.id != 0x3b901 {
                    continue;
                }
                let absolute = parent.offset + 8 + child.offset + 8;
                let padding = (16 - absolute % 16) % 16;
                let key = word(child.payload, padding)?;
                let count = word(child.payload, padding + 4)?;
                let length = (count as usize)
                    .checked_mul(48)
                    .and_then(|n| n.checked_add(padding + 16))
                    .ok_or("collision records overflow")?;
                if length > child.payload.len() {
                    continue;
                }
                collisions
                    .entry(key)
                    .or_default()
                    .push((parent.offset, count));
            }
        }
        let handles = props::parse_scenery_handles(track)?;
        Ok(Self {
            groups: props::scenery_groups(track, &handles)?,
            handles,
            attributes: crate::attribute_layout::AttributeIndex::new(attributes, &[0xce70d7db])
                .map_err(|error| error.to_string()),
            layouts: BTreeMap::new(),
            collisions,
        })
    }

    pub(super) fn records(
        &mut self,
        bytes: &[u8],
        base: usize,
    ) -> Result<JoinedRegistrations, Box<dyn std::error::Error>> {
        let mut joined = JoinedRegistrations::new();
        for group in props::parse(bytes, base)? {
            for record in group.records {
                let Some(handle) = self.handles.get(record.scenery_handle as usize) else {
                    continue;
                };
                if handle.scene_id < 0 || handle.placement_index < 0 {
                    continue;
                }
                let layout = self.layouts.entry(record.attribute_key).or_insert_with(|| {
                    let attributes = self.attributes.as_ref().map_err(Clone::clone)?;
                    attributes
                        .layout(record.attribute_key, 0xce70d7db, 32)
                        .map(|(layout, offset)| {
                            (layout.try_into().expect("checked 32-byte layout"), offset)
                        })
                        .map_err(|error| error.to_string())
                });
                let mut metadata = RegistrationMetadata {
                    source_offset: record.source_offset,
                    attribute_key: record.attribute_key,
                    collision_key: record.collision_key,
                    flags: record.flags,
                    sequence_key: None,
                    mass: None,
                    release: None,
                    vehicle_response_raw: None,
                    layout_offset: None,
                    collision_records: self
                        .collisions
                        .get(&record.collision_key)
                        .and_then(|entries| selected_count(entries)),
                    diagnostics: Vec::new(),
                };
                match layout {
                    Ok((layout, at)) => {
                        metadata.sequence_key = Some(u32::from_le_bytes(layout[8..12].try_into()?));
                        let mass = f32::from_le_bytes(layout[20..24].try_into()?);
                        let release = f32::from_le_bytes(layout[24..28].try_into()?);
                        metadata.mass = mass.is_finite().then_some(mass);
                        metadata.release = release.is_finite().then_some(release);
                        metadata.vehicle_response_raw = Some(layout[28]);
                        metadata.layout_offset = Some(*at);
                        if !mass.is_finite() || !release.is_finite() {
                            metadata.diagnostics.push(
                                "Nonfinite attribute scalar; raw profile requires investigation"
                                    .into(),
                            );
                        }
                        if release > 0. {
                            metadata.diagnostics.push("Positive fixed-contact release: pinned transition requires an implementation; unpinned response byte is not sufficient".into());
                        }
                    }
                    Err(error) => metadata
                        .diagnostics
                        .push(format!("Smackable layout unresolved: {error}")),
                }
                if let Some(counts) = self
                    .collisions
                    .get(&record.collision_key)
                    .filter(|counts| counts.len() > 1)
                {
                    metadata.diagnostics.push(format!("Collision key has {} resource entries (table offset, record count) {counts:?}. Native loader keeps the first entry for a key within each table.", counts.len()));
                }
                match metadata.collision_records {
                    Some(count) if count > 1 => metadata.diagnostics.push(format!("Selected original collision resource has {count} records. Contact geometry depends on native child masks and hierarchy.")),
                    None if self.collisions.contains_key(&record.collision_key) => metadata.diagnostics.push("Collision key occurs in several resource tables. Selection depends on table residency order.".into()),
                    None => metadata.diagnostics.push("Collision resource header/record count unresolved in global table".into()),
                    _ => {}
                }
                if group.relocation_marker != 0 || record.runtime_slot_38 != 0 {
                    metadata
                        .diagnostics
                        .push("Unexpected runtime relocation bytes; metadata only".into());
                }
                joined
                    .entry((handle.scene_id as u32, handle.placement_index as usize))
                    .or_default()
                    .push(metadata);
            }
        }
        Ok(joined)
    }
}

fn selected_count(entries: &[(usize, u32)]) -> Option<u32> {
    crate::prop_resources::first_in_one_table(entries, |entry| entry.0).map(|entry| entry.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_collision_resources_follow_native_table_precedence() {
        fn chunk(id: u32, payload: &[u8]) -> Vec<u8> {
            let mut bytes = id.to_le_bytes().to_vec();
            bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            bytes.extend_from_slice(payload);
            bytes
        }
        let key = 0x12345678u32;
        let mut children = Vec::new();
        for count in [1u32, 2] {
            let padding = (16 - (16 + children.len()) % 16) % 16;
            let mut payload = vec![0; padding + 16 + 48 * count as usize];
            payload[padding..padding + 4].copy_from_slice(&key.to_le_bytes());
            payload[padding + 4..padding + 8].copy_from_slice(&count.to_le_bytes());
            children.extend(chunk(0x3b901, &payload));
        }
        let mut track = chunk(0x8003b900, &children);
        track.extend(chunk(0x34108, &[]));
        let index =
            Index::new(&track, &[]).expect("valid duplicate resources cannot fail discovery");
        assert_eq!(index.collisions[&key], [(0, 1), (0, 2)]);
        assert_eq!(selected_count(&index.collisions[&key]), Some(1));
        assert_eq!(selected_count(&[(0, 2), (72, 1)]), None);
    }
}
