//! Read-only, evidence-gated storefront destruction resources.
//!
//! Resource discovery is not runtime admission or full M6.3C acceptance. Child
//! flags 0x6e, original planar sheets and sequence dispatch require their own
//! native consumers. Existing cone/pylon admission is deliberately separate.
use crate::props::NativePropIdentity;
use glam::{Mat3, Mat4, Quat, Vec3};
use nfsmw_formats::{chunk::Chunks, prop_hierarchy, prop_sequence, props, scenery, world_mesh};
use std::{collections::BTreeSet, error::Error};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub const STOREFRONT_ATTRIBUTE: u32 = 0xcc71_2dd6;
pub const STOREFRONT_SOLID: u32 = 0x94cd_ab18;
pub const STOREFRONT_COLLISION: u32 = 0xb49b_5a9f;
pub const GLASS_FRAGMENT_ATTRIBUTE: u32 = 0xfe7c_4618;
const SMACKABLE_CLASS: u32 = 0xce70_d7db;
const SEQUENCE_KEY: u32 = 0xd6e6_c98f;

#[derive(Debug, Clone)]
pub struct AttributeProfile {
    pub key: u32,
    pub layout_file_offset: usize,
    pub sequence_key: u32,
    pub mass: f32,
    /// Native fixed-contact release scalar, not an assumed fracture threshold.
    pub contact_release: f32,
    pub vehicle_unaffected: bool,
    pub raw_layout_bool_1d: bool,
    pub inertia_multiplier: Vec3,
    pub gravity_y: f32,
    /// Native field c141f7f8, kept named by key until lifecycle use is established.
    pub field_c141f7f8: f32,
}
#[derive(Debug, Clone)]
pub struct CollisionPart {
    pub source_offset: usize,
    pub raw: [u8; 48],
    pub quaternion_i16: [i16; 4],
    pub translation_i16: [i16; 3],
    pub half_extents_i16: [i16; 3],
    pub center_i16: [i16; 3],
    pub flags: u16,
    pub child_count: u8,
    pub raw_byte_17: u8,
    pub child_link: i16,
    pub marker_key: u32,
}
#[derive(Debug, Clone)]
pub struct FragmentResource {
    pub marker_key: u32,
    pub solid_key: u32,
    /// Native disk action words, in original execution order.
    pub action_words: [u32; 12],
    pub collision: CollisionPart,
    /// Native physics axes, including 688660's recovered 0.025 half-extent floor.
    pub native_half_extents: Vec3,
    /// Native integration inertia from mass, dimensions and inherited multiplier.
    pub native_local_inertia: Vec3,
}
#[derive(Debug, Clone)]
pub struct SequenceEntry {
    pub tag: u32,
    pub key: u32,
    pub source_offset: usize,
    pub payload: Vec<u8>,
}
#[derive(Debug, Clone)]
pub struct StorefrontResources {
    pub source: AttributeProfile,
    pub fragment: AttributeProfile,
    pub hierarchy: prop_hierarchy::PropHierarchy,
    pub sequence_file_offset: usize,
    pub sequence_entries: Vec<SequenceEntry>,
    pub fragment_sequence_file_offset: usize,
    pub fragment_sequence_entries: Vec<SequenceEntry>,
    pub root_collision: CollisionPart,
    pub collision_parts: Vec<CollisionPart>,
    pub fragments: Vec<FragmentResource>,
    pub geometry_section: scenery::Section,
    handles: Vec<props::SceneryHandle>,
}
#[derive(Debug, Clone)]
pub struct StorefrontPlacement {
    pub identity: NativePropIdentity,
    pub original_pose: Mat4,
    pub registration: props::PropRegistration,
    pub model_name: String,
    pub solid_keys: [u32; 4],
}
#[derive(Debug, Clone)]
pub struct GeometryBinding {
    pub key: u32,
    pub name: String,
    pub source_offset: usize,
    pub vertices: usize,
    pub indices: usize,
}
fn region(bytes: &[u8], at: usize, length: usize) -> Result<&[u8]> {
    Ok(bytes
        .get(at..at.checked_add(length).ok_or("destruction range overflow")?)
        .ok_or("destruction resource outside carrier")?)
}
fn word(bytes: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(region(bytes, at, 4)?.try_into()?))
}
fn scalar(bytes: &[u8], at: usize) -> Result<f32> {
    let value = f32::from_bits(word(bytes, at)?);
    if !value.is_finite() {
        return Err("nonfinite destruction parameter".into());
    }
    Ok(value)
}
fn boolean(value: u8) -> Result<bool> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err("invalid destruction Boolean".into()),
    }
}

/// Resolve one required inherited sparse field, retaining the established VPAK
/// relocation profile. This does not broaden the existing cone-only reader.
fn inherited_field(
    bytes: &[u8],
    mut key: u32,
    field: u32,
    length: usize,
) -> Result<(Vec<u8>, u32)> {
    if bytes.len() > 64 * 1024 * 1024 || bytes.get(..4) != Some(b"VPAK") || word(bytes, 4)? != 1 {
        return Err("unsupported destruction attributes".into());
    }
    let a = region(bytes, word(bytes, 28)? as usize, word(bytes, 20)? as usize)?;
    let v = region(bytes, word(bytes, 32)? as usize, word(bytes, 24)? as usize)?;
    let mut seen = BTreeSet::new();
    while key != 0 && seen.len() < 16 {
        if !seen.insert(key) {
            return Err("cyclic destruction attributes".into());
        }
        let needle = [key.to_le_bytes(), SMACKABLE_CLASS.to_le_bytes()].concat();
        let mut matches = v.windows(8).enumerate().filter(|(_, b)| *b == needle);
        let p = matches
            .next()
            .ok_or("destruction attribute record missing")?
            .0;
        if matches.next().is_some() {
            return Err("ambiguous destruction attributes".into());
        }
        let n = word(v, p + 12)? as usize;
        let prefix = word(v, p + 24)? as usize;
        if n > 1024 || prefix > 1024 || word(v, p + 16)? != 0 || word(v, p + 20)? as usize != n {
            return Err("unsupported destruction attribute record".into());
        }
        let start = p + 32 + prefix * 4;
        let rows = region(v, start, n * 12)?;
        let mut found = None;
        for (i, r) in rows.chunks_exact(12).enumerate() {
            if word(r, 0)? == field && found.replace((start + i * 12 + 4, word(r, 8)?)).is_some() {
                return Err("duplicate destruction field".into());
            }
        }
        if let Some((slot, flags)) = found {
            if flags & 0x00200000 != 0 {
                if length != 4 {
                    return Err("unexpected immediate destruction field".into());
                }
                return Ok((region(v, slot, 4)?.to_vec(), flags));
            }
            if word(v, slot)? != 0xeffecadd {
                return Err("invalid destruction relocation placeholder".into());
            }
            let mut cursor = 0;
            let mut target = None;
            while cursor < v.len() {
                let n = word(v, cursor + 4)? as usize;
                if n < 8 {
                    return Err("invalid destruction attribute chunk".into());
                }
                let chunk = region(v, cursor, n)?;
                if &chunk[..4] == b"NrtP" {
                    if !(n - 8).is_multiple_of(12) {
                        return Err("invalid destruction relocation stride".into());
                    }
                    let mut section = None;
                    for r in chunk[8..].chunks_exact(12) {
                        let flag = word(r, 4)?;
                        if flag & 0xffff == 2 {
                            section = Some(flag >> 16);
                        }
                        if section == Some(0)
                            && flag & 0xffff == 3
                            && word(r, 0)? as usize == slot
                            && (flag != 0x10003 || target.replace(word(r, 8)? as usize).is_some())
                        {
                            return Err("unsupported destruction relocation".into());
                        }
                    }
                }
                cursor += n;
            }
            return Ok((
                region(a, target.ok_or("missing destruction relocation")?, length)?.to_vec(),
                flags,
            ));
        }
        key = word(v, p + 8)?;
    }
    Err("required destruction field absent".into())
}
fn profile(bytes: &[u8], key: u32) -> Result<AttributeProfile> {
    let (layout, offset) = crate::attribute_layout::record_layout(bytes, key, SMACKABLE_CLASS, 32)?;
    let mass = scalar(layout, 20)?;
    let release = scalar(layout, 24)?;
    if mass <= 0. || release < 0. {
        return Err("invalid destruction mass or release".into());
    }
    let (raw, flags) = inherited_field(bytes, key, 0xfb19212f, 12)?;
    if flags != 7 {
        return Err("unsupported destruction inertia field".into());
    }
    let inertia = Vec3::new(scalar(&raw, 0)?, scalar(&raw, 4)?, scalar(&raw, 8)?);
    if inertia.min_element() <= 0. || !(inertia * mass).is_finite() {
        return Err("invalid destruction inertia".into());
    }
    let (simple, flags) = inherited_field(bytes, key, 0xee0011e3, 4)?;
    if flags != 0x00200003 || word(&simple, 0)? != 0 {
        return Err("unsupported simple destruction body".into());
    }
    let (reference, flags) = inherited_field(bytes, key, 0x7c90bb38, 12)?;
    if flags != 8
        || word(&reference, 0)? != 0x7c90bb38
        || word(&reference, 4)? != 0xce70d7db
        || word(&reference, 8)? != 0
    {
        return Err("unsupported destruction body specification".into());
    }
    let (spec, _) = crate::attribute_layout::record_layout(
        bytes,
        word(&reference, 4)?,
        word(&reference, 0)?,
        0xfe,
    )?;
    if spec[0xfd] != 0 {
        return Err("pinned destruction body unsupported".into());
    }
    let gravity = scalar(spec, 0xf0)?;
    if gravity >= 0. {
        return Err("unsupported destruction gravity".into());
    }
    let (lifetime, flags) = inherited_field(bytes, key, 0xc141f7f8, 4)?;
    if flags != 0x00200002 {
        return Err("unsupported destruction lifetime encoding".into());
    }
    let lifetime = scalar(&lifetime, 0)?;
    if lifetime < 0. {
        return Err("invalid destruction lifetime field".into());
    }
    Ok(AttributeProfile {
        key,
        layout_file_offset: offset,
        sequence_key: word(layout, 8)?,
        mass,
        contact_release: release,
        vehicle_unaffected: boolean(layout[28])?,
        raw_layout_bool_1d: boolean(layout[29])?,
        inertia_multiplier: inertia,
        gravity_y: gravity,
        field_c141f7f8: lifetime,
    })
}
fn collision_part(bytes: &[u8], offset: usize) -> Result<CollisionPart> {
    let raw: [u8; 48] = region(bytes, 0, 48)?.try_into()?;
    let i16at = |at| i16::from_le_bytes([raw[at], raw[at + 1]]);
    Ok(CollisionPart {
        source_offset: offset,
        raw,
        quaternion_i16: [i16at(0), i16at(2), i16at(4), i16at(6)],
        translation_i16: [i16at(8), i16at(10), i16at(12)],
        half_extents_i16: [i16at(16), i16at(18), i16at(20)],
        center_i16: [i16at(24), i16at(26), i16at(28)],
        flags: i16at(14) as u16,
        child_count: raw[22],
        raw_byte_17: raw[23],
        child_link: i16at(30),
        marker_key: word(&raw, 40)?,
    })
}
impl StorefrontResources {
    pub fn from_sources(track: &[u8], attributes: &[u8]) -> Result<Self> {
        let source = profile(attributes, STOREFRONT_ATTRIBUTE)?;
        let fragment = profile(attributes, GLASS_FRAGMENT_ATTRIBUTE)?;
        if source.sequence_key != SEQUENCE_KEY {
            return Err("unsupported storefront sequence".into());
        }
        let hierarchy = prop_hierarchy::parse(track)?
            .into_iter()
            .find(|h| h.root_solid_key == STOREFRONT_SOLID)
            .ok_or("storefront hierarchy missing")?;
        if hierarchy.parts.len() != 8 || hierarchy.parts[0].solid_key != STOREFRONT_SOLID {
            return Err("unsupported storefront hierarchy profile".into());
        }
        let mut markers = BTreeSet::new();
        for p in &hierarchy.parts {
            if !markers.insert(p.marker_key) || p.raw_word_08 != 0 {
                return Err("unsupported storefront nested parts".into());
            }
        }
        let sequences = prop_sequence::parse(track, 0)?;
        let mut found = sequences.iter().filter(|s| {
            s.entries
                .iter()
                .any(|e| e.tag == 0x694e0000 && e.key == source.sequence_key)
        });
        let sequence = found.next().ok_or("storefront sequence missing")?;
        if found.next().is_some() {
            return Err("duplicate storefront sequence".into());
        }
        let mut found_fragment = sequences.iter().filter(|s| {
            s.entries
                .iter()
                .any(|e| e.tag == 0x694e0000 && e.key == fragment.sequence_key)
        });
        let fragment_sequence = found_fragment
            .next()
            .ok_or("glass fragment sequence missing")?;
        if found_fragment.next().is_some() {
            return Err("duplicate glass fragment sequence".into());
        }
        let mut collision_parts = None;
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
                let absolute = parent.offset + child.offset + 16;
                let pad = (16 - absolute % 16) % 16;
                let header = region(child.payload, pad, 16)?;
                if word(header, 0)? != STOREFRONT_COLLISION {
                    continue;
                }
                let n = word(header, 4)? as usize;
                if n != 12 || word(header, 8)? != 0 || word(header, 12)? != 0 {
                    return Err("unsupported storefront collision profile".into());
                }
                let raw = region(child.payload, pad + 16, n * 48)?;
                let mut parts = Vec::new();
                for (i, row) in raw.chunks_exact(48).enumerate() {
                    parts.push(collision_part(row, absolute + pad + 16 + i * 48)?);
                }
                if collision_parts.replace(parts).is_some() {
                    return Err("duplicate storefront collision model".into());
                }
            }
        }
        let collision_parts = collision_parts.ok_or("storefront collision missing")?;
        if collision_parts[0].flags != 0x40 || collision_parts[0].marker_key != 0 {
            return Err("unsupported storefront root collider".into());
        }
        let mut fragments = Vec::new();
        let mut lists = 0;
        let mut action_count = 0;
        for entry in &sequence.entries {
            if entry.tag >> 16 != 0x656c {
                continue;
            }
            lists += 1;
            for action in entry.actions()? {
                action_count += 1;
                if action.type_key == 0xc1af4fdd {
                    if action.payload.len() != 32 {
                        return Err("unsupported storefront effect action".into());
                    }
                    continue;
                }
                if action.type_key != 0x2554c48a || action.payload.len() != 48 {
                    return Err("unsupported storefront action type".into());
                }
                let mut words = [0; 12];
                for (i, w) in words.iter_mut().enumerate() {
                    *w = word(action.payload, i * 4)?;
                }
                if words[0] != action.type_key || words[1] != words[2] {
                    return Err("unsupported storefront fragment binding".into());
                }
                let Some(part) = hierarchy.parts.iter().find(|p| p.marker_key == words[1]) else {
                    continue;
                };
                if words[3] != GLASS_FRAGMENT_ATTRIBUTE
                    || words[4..7] != [0, 0, 0]
                    || words[7] > 1
                    || words[8..] != [0, 0, 0, 0]
                {
                    return Err("unsupported storefront fragment action parameters".into());
                }
                let mut matched = collision_parts
                    .iter()
                    .filter(|p| p.marker_key == part.marker_key);
                let collision = matched
                    .next()
                    .ok_or("fragment collision marker missing")?
                    .clone();
                if matched.next().is_some()
                    || collision.flags != 0x6e
                    || collision.quaternion_i16 != [0, 0, 0, 32767]
                    || collision.half_extents_i16.iter().any(|n| *n < 0)
                {
                    return Err("unsupported storefront fragment collider".into());
                }
                if fragments
                    .iter()
                    .any(|f: &FragmentResource| f.marker_key == part.marker_key)
                {
                    return Err("duplicate storefront fragment action".into());
                }
                // 688660 floors each original signed-short dimension after mm
                // conversion; zero-thickness source sheets remain raw above.
                let native_half_extents =
                    Vec3::from_array(collision.half_extents_i16.map(|n| n as f32 * 0.001))
                        .max(Vec3::splat(0.025));
                let full = native_half_extents * 2.;
                let full_squared = full * full;
                let native_local_inertia = Vec3::new(
                    full_squared.y + full_squared.z,
                    full_squared.x + full_squared.z,
                    full_squared.x + full_squared.y,
                ) * (1. / 12.)
                    * fragment.mass
                    * 2.
                    * fragment.inertia_multiplier;
                if !native_local_inertia.is_finite() || native_local_inertia.min_element() <= 0. {
                    return Err("invalid fragment inertia product".into());
                }
                fragments.push(FragmentResource {
                    marker_key: part.marker_key,
                    solid_key: part.solid_key,
                    action_words: words,
                    collision,
                    native_half_extents,
                    native_local_inertia,
                });
            }
        }
        if lists != 1
            || action_count != 20
            || fragments.len() != 6
            || fragments[..5].iter().any(|f| f.action_words[7] != 0)
            || fragments[5].action_words[7] != 1
        {
            return Err("unsupported storefront action order".into());
        }
        let geometry_section = scenery::directory(track, usize::MAX)?
            .into_iter()
            .find(|s| s.id == 2268)
            .ok_or("storefront geometry owner missing")?;
        Ok(Self {
            source,
            fragment,
            hierarchy,
            sequence_file_offset: sequence.file_offset,
            sequence_entries: sequence
                .entries
                .iter()
                .map(|e| SequenceEntry {
                    tag: e.tag,
                    key: e.key,
                    source_offset: e.file_offset,
                    payload: e.payload.to_vec(),
                })
                .collect(),
            root_collision: collision_parts[0].clone(),
            fragment_sequence_file_offset: fragment_sequence.file_offset,
            fragment_sequence_entries: fragment_sequence
                .entries
                .iter()
                .map(|e| SequenceEntry {
                    tag: e.tag,
                    key: e.key,
                    source_offset: e.file_offset,
                    payload: e.payload.to_vec(),
                })
                .collect(),
            collision_parts,
            fragments,
            geometry_section,
            handles: props::parse_scenery_handles(track)?,
        })
    }
    /// Verify supplied original geometry-owner bytes; no replacement meshes.
    pub fn validate_geometry(&self, bytes: &[u8]) -> Result<Vec<GeometryBinding>> {
        if bytes.len() != self.geometry_section.stream_bytes {
            return Err("wrong storefront geometry region length".into());
        }
        let solids = world_mesh::parse(bytes, self.geometry_section.stream_offset)?;
        let mut bindings = Vec::new();
        for part in &self.hierarchy.parts {
            let mut matches = solids.iter().filter(|s| s.key == part.solid_key);
            let solid = matches.next().ok_or("storefront part mesh missing")?;
            if matches.next().is_some() {
                return Err("duplicate storefront mesh".into());
            }
            let mesh = world_mesh::decode(solid)?;
            let vertices = mesh.streams.iter().map(|s| s.vertices.len()).sum();
            let indices = mesh.draws.iter().map(|d| d.indices.len()).sum();
            if vertices == 0 || indices == 0 {
                return Err("empty storefront mesh".into());
            }
            bindings.push(GeometryBinding {
                key: solid.key,
                name: solid.name.to_owned(),
                source_offset: solid.offset,
                vertices,
                indices,
            });
        }
        Ok(bindings)
    }
    pub fn sector_records(
        &self,
        disk_section: u32,
        bytes: &[u8],
        base: usize,
    ) -> Result<Vec<StorefrontPlacement>> {
        let scenes = scenery::parse(bytes, base)?;
        let mut result = Vec::new();
        for group in props::parse(bytes, base)? {
            for row in group
                .records
                .into_iter()
                .filter(|r| r.attribute_key == STOREFRONT_ATTRIBUTE)
            {
                if row.collision_key != STOREFRONT_COLLISION
                    || row.flags & 0x40000 != 0
                    || row.runtime_slot_38 != 0
                {
                    return Err("unsupported storefront registration".into());
                }
                let handle = self
                    .handles
                    .get(row.scenery_handle as usize)
                    .ok_or("storefront handle outside table")?;
                if handle.scene_id < 0 || handle.placement_index < 0 || handle.flags & 0x10 != 0 {
                    return Err("unsupported storefront handle".into());
                }
                let mut scene = scenes
                    .iter()
                    .filter(|s| s.section_id == handle.scene_id as u32);
                let s = scene.next().ok_or("storefront scenery owner missing")?;
                if scene.next().is_some() {
                    return Err("ambiguous storefront scene".into());
                }
                let p = s
                    .placements
                    .get(handle.placement_index as usize)
                    .ok_or("storefront placement outside scene")?;
                let model = s
                    .models
                    .get(p.model_index)
                    .ok_or("storefront model outside scene")?;
                if model.keys[0] != STOREFRONT_SOLID {
                    return Err("storefront original solid mismatch".into());
                }
                let xyz = p.translation;
                if Vec3::new(-xyz[1], xyz[2], xyz[0]).distance(Vec3::from_array(row.position))
                    > 0.001
                {
                    return Err("storefront placement transform mismatch".into());
                }
                let matrix = Mat3::from_cols_array(&p.matrix.map(|n| n as f32 / 8192.));
                let basis = Mat3::from_cols(Vec3::X, -Vec3::Z, Vec3::Y);
                let matrix = basis * matrix * basis.transpose();
                if (matrix.determinant() - 1.).abs() > 0.001
                    || (matrix.transpose() * matrix - Mat3::IDENTITY)
                        .to_cols_array()
                        .iter()
                        .any(|n| n.abs() > 0.001)
                {
                    return Err("unsupported storefront scale/shear".into());
                }
                let rotation = Quat::from_mat3(&matrix).normalize();
                let q = row.rotation;
                let native = Quat::from_xyzw(-q[2], -q[1], -q[0], q[3]);
                if (native.length_squared() - 1.).abs() > 0.001
                    || rotation.dot(native.normalize()).abs() < 0.9999
                {
                    return Err("storefront registration rotation mismatch".into());
                }
                let identity = NativePropIdentity {
                    disk_section,
                    scene_id: s.section_id,
                    placement_index: handle.placement_index as usize,
                    registration_offset: row.source_offset,
                    registration_index: row.index,
                    scenery_handle: row.scenery_handle,
                };
                if result.iter().any(|p: &StorefrontPlacement| {
                    p.identity.scene_id == identity.scene_id
                        && p.identity.placement_index == identity.placement_index
                }) {
                    return Err("duplicate storefront placement".into());
                }
                result.push(StorefrontPlacement {
                    identity,
                    model_name: model.name.clone(),
                    solid_keys: model.keys,
                    original_pose: Mat4::from_rotation_translation(
                        rotation,
                        Vec3::new(xyz[0], xyz[2], -xyz[1]),
                    ),
                    registration: row,
                });
            }
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn truncated_resource_inputs_fail_closed() {
        assert!(StorefrontResources::from_sources(&[], &[]).is_err());
        assert!(collision_part(&[0; 47], 0).is_err());
        assert!(profile(b"VPAK", STOREFRONT_ATTRIBUTE).is_err());
    }
    #[test]
    #[ignore = "requires installed original game and NFS_MW_ROOT"]
    fn original_storefront_resources_and_mutations() {
        use std::io::{Read, Seek, SeekFrom};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let attrs = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
        let resource = StorefrontResources::from_sources(&track, &attrs).unwrap();
        assert_eq!(resource.fragments.len(), 6);
        assert_eq!(resource.source.mass, 100.);
        assert_eq!(resource.fragment.inertia_multiplier, Vec3::splat(1.5));
        assert!(!resource.fragment.vehicle_unaffected);
        assert_eq!(resource.source.contact_release, 150.);
        let mut stream = std::fs::File::open(root.join("TRACKS/STREAML2RA.BUN")).unwrap();
        let mut geometry = vec![0; resource.geometry_section.stream_bytes];
        stream
            .seek(SeekFrom::Start(
                resource.geometry_section.stream_offset as u64,
            ))
            .unwrap();
        stream.read_exact(&mut geometry).unwrap();
        assert_eq!(resource.validate_geometry(&geometry).unwrap().len(), 8);
        assert!(resource
            .validate_geometry(&geometry[..geometry.len() - 1])
            .is_err());
        let mut total = 0;
        for section in scenery::directory(&track, stream.metadata().unwrap().len() as usize)
            .unwrap()
            .into_iter()
            .filter(|s| [757, 771].contains(&s.id))
        {
            let mut bytes = vec![0; section.stream_bytes];
            stream
                .seek(SeekFrom::Start(section.stream_offset as u64))
                .unwrap();
            stream.read_exact(&mut bytes).unwrap();
            let records = resource
                .sector_records(section.id, &bytes, section.stream_offset)
                .unwrap();
            assert_eq!(records.len(), 1);
            total += records.len();
            let offset = records[0].registration.source_offset - section.stream_offset + 36;
            bytes[offset..offset + 4].fill(0);
            assert!(resource
                .sector_records(section.id, &bytes, section.stream_offset)
                .is_err());
        }
        assert_eq!(total, 2);
        for value in [f32::NAN, -1., 0.] {
            let mut mutated = attrs.clone();
            let p = resource.fragment.layout_file_offset + 20;
            mutated[p..p + 4].copy_from_slice(&value.to_le_bytes());
            assert!(StorefrontResources::from_sources(&track, &mutated).is_err());
        }
        let mut mutated = attrs.clone();
        mutated[resource.source.layout_file_offset + 28] = 2;
        assert!(StorefrontResources::from_sources(&track, &mutated).is_err());
        let mut mutated = track.clone();
        let p = resource.fragments[0].collision.source_offset + 14;
        mutated[p..p + 2].fill(0);
        assert!(StorefrontResources::from_sources(&mutated, &attrs).is_err());
    }
}
