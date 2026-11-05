//! Evidence-gated original cone/pylon catalog; immutable assets, no simulation.
use glam::{Mat3, Mat4, Quat, Vec3};
use nfsmw_formats::{chunk::Chunks, props, scenery};
use std::{collections::BTreeMap, error::Error, sync::Arc};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub const CONE_ATTRIBUTE_KEY: u32 = 0x390c_a828;
const SMACKABLE_CLASS: u32 = 0xce70_d7db;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NativePropIdentity {
    pub disk_section: u32,
    pub scene_id: u32,
    pub placement_index: usize,
    pub registration_offset: usize,
    pub registration_index: usize,
    pub scenery_handle: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    TrafficCone,
    RoadworkPylon,
    StorefrontWindow,
}

#[derive(Clone, Debug)]
pub struct OriginalProp {
    /// Verified resource contract; full effects acceptance is reported separately.
    pub destruction: Option<Arc<crate::destruction::StorefrontResources>>,
    pub identity: NativePropIdentity,
    pub kind: PropKind,
    pub model_name: String,
    pub solid_keys: [u32; 4],
    pub collision_key: u32,
    pub attribute_key: u32,
    /// Original body-origin pose in renderer axes. Vertices remain baked;
    /// rendering applies current_pose * original_pose.inverse(), initially identity.
    pub original_pose: Mat4,
    pub half_extents: Vec3,
    /// Explicit model +18/+1a/+1c center, converted into renderer body-local axes.
    pub local_center: Vec3,
    pub mass: f32,
    /// Native smackable field1f989f01 (+1c), valid only for the admitted unpinned profile.
    pub vehicle_unaffected: bool,
    pub gravity_y: f32,
    pub local_inertia: Vec3,
    /// Authored visual scale remains baked into meshes; it is not invented collider scaling.
    pub visual_scale: Vec3,
    pub flags: u32,
    pub effect_references: Vec<u32>,
}

#[derive(Clone, Debug)]
pub struct PropArchetype {
    pub kind: PropKind,
    pub model_name: &'static str,
    pub collision_key: u32,
    pub collision_file_offset: usize,
    pub half_extents: Vec3,
    pub local_center: Vec3,
    pub mass: f32,
    pub vehicle_unaffected: bool,
    pub gravity_y: f32,
    pub local_inertia: Vec3,
    pub inertia_multiplier: Vec3,
    pub attribute_layout_offset: usize,
    pub effect_references: Vec<u32>,
}

pub struct PropCatalog {
    handles: Vec<props::SceneryHandle>,
    pub archetypes: BTreeMap<u32, PropArchetype>,
    pub destruction: Arc<crate::destruction::StorefrontResources>,
}

#[derive(Default)]
pub struct PropSector {
    pub props: Vec<OriginalProp>,
    pub diagnostics: Vec<String>,
}

fn region(data: &[u8], offset: usize, length: usize) -> Result<&[u8]> {
    Ok(data
        .get(offset..offset.checked_add(length).ok_or("prop range overflow")?)
        .ok_or("prop asset range outside carrier")?)
}
fn word(data: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(region(data, offset, 4)?.try_into()?))
}
fn signed(data: &[u8], offset: usize) -> Result<i16> {
    Ok(i16::from_le_bytes(region(data, offset, 2)?.try_into()?))
}
fn scalar(data: &[u8], offset: usize) -> Result<f32> {
    let value = f32::from_bits(word(data, offset)?);
    if !value.is_finite() {
        return Err("nonfinite original prop attribute".into());
    }
    Ok(value)
}

struct AttributeFields<'a> {
    a: &'a [u8],
    v: &'a [u8],
}
impl<'a> AttributeFields<'a> {
    fn new(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() > 64 * 1024 * 1024 || bytes.get(..4) != Some(b"VPAK") || word(bytes, 4)? != 1
        {
            return Err("unsupported prop attributes carrier".into());
        }
        Ok(Self {
            a: region(bytes, word(bytes, 28)? as usize, word(bytes, 20)? as usize)?,
            v: region(bytes, word(bytes, 32)? as usize, word(bytes, 24)? as usize)?,
        })
    }
    fn record(&self, key: u32) -> Result<usize> {
        let mut needle = key.to_le_bytes().to_vec();
        needle.extend_from_slice(&SMACKABLE_CLASS.to_le_bytes());
        let mut matches = self.v.windows(8).enumerate().filter(|(_, b)| *b == needle);
        let record = matches.next().ok_or("prop attribute collection missing")?.0;
        if matches.next().is_some() {
            return Err("ambiguous prop attribute collection".into());
        }
        region(self.v, record, 32)?;
        Ok(record)
    }
    fn inherited_field(&self, key: u32) -> Result<(usize, u32)> {
        let mut name = CONE_ATTRIBUTE_KEY;
        let mut seen = Vec::new();
        while name != 0 && seen.len() < 16 {
            if seen.contains(&name) {
                return Err("cyclic prop attribute inheritance".into());
            }
            seen.push(name);
            let record = self.record(name)?;
            let count = word(self.v, record + 12)? as usize;
            let prefix = word(self.v, record + 24)? as usize;
            if count > 1024 || prefix > 1024 {
                return Err("prop attribute field cap".into());
            }
            let start = record + 32 + prefix * 4;
            let fields = region(self.v, start, count * 12)?;
            let mut found = None;
            for (i, row) in fields.chunks_exact(12).enumerate() {
                if word(row, 0)? == key
                    && found.replace((start + i * 12 + 4, word(row, 8)?)).is_some()
                {
                    return Err("duplicate prop attribute field".into());
                }
            }
            if let Some(field) = found {
                return Ok(field);
            }
            name = word(self.v, record + 8)?;
        }
        Err("required inherited prop attribute absent".into())
    }
    fn relocated(&self, slot: usize, length: usize) -> Result<&[u8]> {
        if word(self.v, slot)? != 0xeffe_cadd {
            return Err("invalid prop field relocation placeholder".into());
        }
        let mut cursor = 0;
        let mut target = None;
        while cursor < self.v.len() {
            let size = word(self.v, cursor + 4)? as usize;
            if size < 8 {
                return Err("invalid prop attribute chunk length".into());
            }
            let chunk = region(self.v, cursor, size)?;
            if &chunk[..4] == b"NrtP" {
                if !(size - 8).is_multiple_of(12) {
                    return Err("invalid prop relocation stride".into());
                }
                let mut source = None;
                for row in chunk[8..].chunks_exact(12) {
                    let flags = word(row, 4)?;
                    if flags & 0xffff == 2 {
                        source = Some(flags >> 16);
                    }
                    if source == Some(0)
                        && flags & 0xffff == 3
                        && word(row, 0)? as usize == slot
                        && (flags != 0x10003 || target.replace(word(row, 8)? as usize).is_some())
                    {
                        return Err("unsupported prop attribute relocation".into());
                    }
                }
            }
            cursor += size;
        }
        region(
            self.a,
            target.ok_or("prop field relocation absent")?,
            length,
        )
    }
    fn inertia_multiplier(&self) -> Result<Vec3> {
        let (slot, flags) = self.inherited_field(0xfb19_212f)?;
        if flags != 7 {
            return Err("unsupported prop inertia field encoding".into());
        }
        let data = self.relocated(slot, 12)?;
        let multiplier = Vec3::new(scalar(data, 0)?, scalar(data, 4)?, scalar(data, 8)?);
        if multiplier.min_element() <= 0. {
            return Err("unsupported nonpositive prop inertia multiplier".into());
        }
        Ok(multiplier)
    }
    fn validate_full_body(&self) -> Result<()> {
        let (slot, flags) = self.inherited_field(0xee00_11e3)?;
        if flags != 0x0020_0003 || word(self.v, slot)? != 0 {
            return Err("SimpleRigidBody prop selection unsupported".into());
        }
        Ok(())
    }
    fn gravity_y(&self, attributes: &[u8]) -> Result<f32> {
        let (slot, flags) = self.inherited_field(0x7c90_bb38)?;
        if flags != 8 {
            return Err("unsupported prop rigidbodyspecs reference encoding".into());
        }
        let reference = self.relocated(slot, 12)?;
        let class = word(reference, 0)?;
        let name = word(reference, 4)?;
        if class != 0x7c90_bb38 || name != 0xce70_d7db {
            return Err("unsupported prop rigidbodyspecs collection".into());
        }
        let (layout, _) = crate::attribute_layout::record_layout(attributes, name, class, 0xfe)?;
        if layout[0xfd] != 0 {
            return Err("permanently pinned prop profile unsupported".into());
        }
        // Verified 6982a0 dynamic-pair coefficients for the supported smackables.
        // Fail closed if a different contact model would require new simulation.
        if [0x30, 0x34, 0x38]
            .into_iter()
            .any(|offset| scalar(layout, offset).ok() != Some(1.))
            || scalar(layout, 0x3c)? != 0.
        {
            return Err("unsupported prop dynamic-contact response".into());
        }
        let gravity = scalar(layout, 0xf0)?;
        if !(-100. ..0.).contains(&gravity) {
            return Err("unsupported prop gravity".into());
        }
        Ok(gravity)
    }
    fn effect_references(&self) -> Result<Vec<u32>> {
        let mut effects = Vec::new();
        for key in [0x1891_5735, 0xd9c6_cdfd, 0xe316_7336] {
            let (slot, flags) = self.inherited_field(key)?;
            if flags & 0x0002_0000 == 0 {
                return Err("unsupported prop effect array encoding".into());
            }
            let header = self.relocated(slot, 8)?;
            let count = u16::from_le_bytes(header[..2].try_into()?) as usize;
            let capacity = u16::from_le_bytes(header[2..4].try_into()?) as usize;
            if count > capacity || count > 128 || word(header, 4)? != 32 {
                return Err("unsupported prop effect array bounds".into());
            }
            let array = self.relocated(slot, 8 + count * 32)?;
            for row in array[8..].chunks_exact(32) {
                if word(row, 12)? != 0xebce_e74c {
                    return Err("unsupported prop effect reference class".into());
                }
                let effect = word(row, 16)?;
                if !effects.contains(&effect) {
                    effects.push(effect);
                }
            }
        }
        Ok(effects)
    }
}

/// Decode only the verified one-box cone/pylon shape profile. Unknown children,
/// primitive flags, local rotations or invalid extents are errors, not fallbacks.
fn box_record(row: &[u8]) -> Result<(Vec3, Vec3)> {
    region(row, 0, 48)?;
    if signed(row, 0)? != 0
        || signed(row, 2)? != 0
        || signed(row, 4)? != 0
        || signed(row, 6)? != 32767
        || region(row, 8, 6)? != [0; 6]
        || signed(row, 14)? != 0x40
        || row[22] != 0
        || signed(row, 30)? != -1
    {
        return Err("unsupported original prop box layout".into());
    }
    let native_half = Vec3::new(
        signed(row, 16)? as f32,
        signed(row, 18)? as f32,
        signed(row, 20)? as f32,
    ) * 0.001;
    if native_half.min_element() <= 0. || native_half.max_element() > 2. {
        return Err("invalid cone/pylon half extents".into());
    }
    let native_center = Vec3::new(
        signed(row, 24)? as f32,
        signed(row, 26)? as f32,
        signed(row, 28)? as f32,
    ) * 0.001;
    Ok((
        Vec3::new(native_half.z, native_half.y, native_half.x).max(Vec3::splat(0.025)),
        Vec3::new(native_center.z, native_center.y, native_center.x),
    ))
}

impl PropCatalog {
    pub fn from_sources(track: &[u8], attributes: &[u8]) -> Result<Self> {
        let handles = props::parse_scenery_handles(track)?;
        let (layout, layout_offset) = crate::attribute_layout::record_layout(
            attributes,
            CONE_ATTRIBUTE_KEY,
            SMACKABLE_CLASS,
            32,
        )?;
        let mass = scalar(layout, 0x14)?;
        if scalar(layout, 0x18)? != 0. {
            return Err("dynamically pinned prop profile unsupported".into());
        }
        let vehicle_unaffected = match layout[0x1c] {
            0 => false,
            1 => true,
            _ => return Err("invalid original prop vehicle-response Boolean".into()),
        };
        if mass <= 1e-6 || mass > 10000. {
            return Err("invalid original cone mass".into());
        }
        let fields = AttributeFields::new(attributes)?;
        fields.validate_full_body()?;
        let gravity_y = fields.gravity_y(attributes)?;
        let inertia_multiplier = fields.inertia_multiplier()?;
        let effect_references = fields.effect_references()?;
        let mut archetypes = BTreeMap::new();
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
                let payload_absolute = parent.offset + 8 + child.offset + 8;
                let padding = (16 - payload_absolute % 16) % 16;
                let header = region(child.payload, padding, 16)?;
                let key = word(header, 0)?;
                let (kind, model_name) = match key {
                    0x1d7d_816e => (PropKind::TrafficCone, "XO_TrafficConeA_1b_00"),
                    0x2eb0_fbcb => (PropKind::RoadworkPylon, "XO_RWPilonA_1b_00"),
                    _ => continue,
                };
                if word(header, 4)? != 1 {
                    return Err("unsupported cone/pylon collision model count".into());
                }
                let (half_extents, local_center) =
                    box_record(region(child.payload, padding + 16, 48)?)?;
                let full = half_extents * 2.;
                let full_squared = full * full;
                let local_inertia = Vec3::new(
                    full_squared.y + full_squared.z,
                    full_squared.x + full_squared.z,
                    full_squared.x + full_squared.y,
                ) * (1. / 12.)
                    * mass
                    * 2.
                    * inertia_multiplier;
                if !local_inertia.is_finite() || local_inertia.min_element() <= 0. {
                    return Err("invalid original prop inertia".into());
                }
                if archetypes
                    .insert(
                        key,
                        PropArchetype {
                            kind,
                            model_name,
                            collision_key: key,
                            collision_file_offset: payload_absolute + padding,
                            half_extents,
                            local_center,
                            mass,
                            vehicle_unaffected,
                            gravity_y,
                            local_inertia,
                            inertia_multiplier,
                            attribute_layout_offset: layout_offset,
                            effect_references: effect_references.clone(),
                        },
                    )
                    .is_some()
                {
                    return Err("duplicate cone/pylon collision model".into());
                }
            }
        }
        if archetypes.len() != 2 {
            return Err("original cone/pylon collision resources missing".into());
        }
        Ok(Self {
            handles,
            archetypes,
            destruction: Arc::new(crate::destruction::StorefrontResources::from_sources(
                track, attributes,
            )?),
        })
    }

    pub fn sector_records(
        &self,
        disk_section: u32,
        bytes: &[u8],
        base: usize,
    ) -> Result<Vec<OriginalProp>> {
        Ok(self
            .sector_records_with_diagnostics(disk_section, bytes, base)?
            .props)
    }

    pub fn sector_records_with_diagnostics(
        &self,
        disk_section: u32,
        bytes: &[u8],
        base: usize,
    ) -> Result<PropSector> {
        let scenes = scenery::parse(bytes, base)?;
        let mut result = Vec::new();
        let mut diagnostics = Vec::new();
        for group in props::parse(bytes, base)? {
            if group.relocation_marker != 0 {
                return Err("runtime-relocated prop asset unsupported".into());
            }
            for record in group.records {
                if record.attribute_key != CONE_ATTRIBUTE_KEY {
                    continue;
                }
                if record.flags & 0x40000 != 0 {
                    diagnostics.push(format!(
                        "prop registration {} retained outside ordinary-load mask 0x40000",
                        record.source_offset
                    ));
                    continue;
                }
                let archetype = self
                    .archetypes
                    .get(&record.collision_key)
                    .ok_or("cone attribute references unsupported collision resource")?;
                let handle = self
                    .handles
                    .get(record.scenery_handle as usize)
                    .ok_or("prop scenery handle outside table")?;
                if handle.scene_id < 0 || handle.placement_index < 0 || record.runtime_slot_38 != 0
                {
                    return Err("unsupported prop scenery handle or runtime slot".into());
                }
                let mut matching = scenes
                    .iter()
                    .filter(|s| s.section_id == handle.scene_id as u32);
                let scene = matching
                    .next()
                    .ok_or("prop scenery scene missing in disk owner")?;
                if matching.next().is_some() {
                    return Err("ambiguous prop scenery scene".into());
                }
                let placement = scene
                    .placements
                    .get(handle.placement_index as usize)
                    .ok_or("prop placement outside scenery")?;
                let model = &scene.models[placement.model_index];
                if model.name != archetype.model_name || handle.flags & 0x10 != 0 {
                    return Err("unsupported hidden or mismatched original prop archetype".into());
                }
                let p = placement.translation;
                let physics_position = Vec3::new(-p[1], p[2], p[0]);
                if physics_position.distance(Vec3::from_array(record.position)) > 0.001 {
                    return Err("prop registration/scenery position mismatch".into());
                }
                let m = Mat3::from_cols_array(&placement.matrix.map(|v| v as f32 / 8192.));
                let basis = Mat3::from_cols(Vec3::X, -Vec3::Z, Vec3::Y);
                let render_rotation = basis * m * basis.transpose();
                let lengths = Vec3::new(
                    render_rotation.x_axis.length(),
                    render_rotation.y_axis.length(),
                    render_rotation.z_axis.length(),
                );
                if lengths.min_element() <= 0.001 || lengths.max_element() > 10. {
                    return Err("invalid original prop visual scale".into());
                }
                if (lengths - Vec3::ONE).abs().max_element() > 0.001 {
                    diagnostics.push(format!(
                        "unsupported prop scale preserved visually: disk={disk_section} scene={} instance={} scale={lengths:?}; native nonunit quaternion behavior unrecovered",
                        scene.section_id, handle.placement_index
                    ));
                    continue;
                }
                let unit_rotation = Mat3::from_cols(
                    render_rotation.x_axis / lengths.x,
                    render_rotation.y_axis / lengths.y,
                    render_rotation.z_axis / lengths.z,
                );
                if unit_rotation.determinant() < 0.999
                    || unit_rotation.x_axis.dot(unit_rotation.y_axis).abs() > 0.001
                    || unit_rotation.x_axis.dot(unit_rotation.z_axis).abs() > 0.001
                    || unit_rotation.y_axis.dot(unit_rotation.z_axis).abs() > 0.001
                {
                    return Err("unsupported sheared/reflected prop placement".into());
                }
                let rotation = Quat::from_mat3(&unit_rotation).normalize();
                // Native physics->renderer is X/Z reflection. Quaternion vector
                // components are axial: negate the reflected xyz, preserve w.
                let q = record.rotation;
                let native_rotation = Quat::from_xyzw(-q[2], -q[1], -q[0], q[3]);
                if (native_rotation.length_squared() - 1.).abs() > 0.001
                    || rotation.dot(native_rotation.normalize()).abs() < 0.9999
                {
                    return Err(format!(
                        "prop native/scenery rotation mismatch: disk={disk_section} scene={} instance={} native={native_rotation:?} scenery={rotation:?}",
                        scene.section_id, handle.placement_index
                    ).into());
                }
                let original_pose =
                    Mat4::from_rotation_translation(rotation, Vec3::new(p[0], p[2], -p[1]));
                let identity = NativePropIdentity {
                    disk_section,
                    scene_id: scene.section_id,
                    placement_index: handle.placement_index as usize,
                    registration_offset: record.source_offset,
                    registration_index: record.index,
                    scenery_handle: record.scenery_handle,
                };
                if result.iter().any(|p: &OriginalProp| {
                    p.identity.scene_id == identity.scene_id
                        && p.identity.placement_index == identity.placement_index
                }) {
                    return Err("duplicate original prop visual ownership".into());
                }
                result.push(OriginalProp {
                    destruction: None,
                    identity,
                    kind: archetype.kind,
                    model_name: model.name.clone(),
                    solid_keys: model.keys,
                    collision_key: record.collision_key,
                    attribute_key: record.attribute_key,
                    original_pose,
                    half_extents: archetype.half_extents,
                    local_center: archetype.local_center,
                    mass: archetype.mass,
                    vehicle_unaffected: archetype.vehicle_unaffected,
                    gravity_y: archetype.gravity_y,
                    local_inertia: archetype.local_inertia,
                    visual_scale: lengths,
                    flags: record.flags,
                    effect_references: archetype.effect_references.clone(),
                });
            }
        }
        for placement in self.destruction.sector_records(disk_section, bytes, base)? {
            let resource = &self.destruction;
            let raw = &resource.root_collision;
            let native_half = Vec3::from_array(raw.half_extents_i16.map(|n| n as f32 * 0.001))
                .max(Vec3::splat(0.025));
            let half = Vec3::new(native_half.z, native_half.y, native_half.x);
            let center = raw.center_i16.map(|n| n as f32 * 0.001);
            let full = half * 2.;
            let squared = full * full;
            let multiplier = resource.source.inertia_multiplier;
            let inertia = Vec3::new(
                squared.y + squared.z,
                squared.x + squared.z,
                squared.x + squared.y,
            ) * (1. / 12.)
                * resource.source.mass
                * 2.
                * Vec3::new(multiplier.z, multiplier.y, multiplier.x);
            if !inertia.is_finite() || inertia.min_element() <= 0. {
                return Err("invalid storefront inertia".into());
            }
            diagnostics.push(format!("storefront {}: original destruction resources; environmental effect playback acceptance tracked separately", placement.identity.registration_offset));
            result.push(OriginalProp {
                destruction: Some(Arc::clone(resource)),
                identity: placement.identity,
                kind: PropKind::StorefrontWindow,
                model_name: placement.model_name,
                solid_keys: placement.solid_keys,
                collision_key: placement.registration.collision_key,
                attribute_key: placement.registration.attribute_key,
                original_pose: placement.original_pose,
                half_extents: half,
                local_center: Vec3::new(center[2], center[1], center[0]),
                mass: resource.source.mass,
                vehicle_unaffected: resource.source.vehicle_unaffected,
                gravity_y: resource.source.gravity_y,
                local_inertia: inertia,
                visual_scale: Vec3::ONE,
                flags: placement.registration.flags,
                effect_references: resource
                    .sequence_entries
                    .iter()
                    .filter(|e| e.tag >> 16 == 0x6353)
                    .map(|e| e.key)
                    .collect(),
            });
        }
        Ok(PropSector {
            props: result,
            diagnostics,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_shape_has_no_fallback() {
        assert!(box_record(&[]).is_err());
        assert!(box_record(&[0; 48]).is_err());
        let mut row = [0; 48];
        row[6..8].copy_from_slice(&32767_i16.to_le_bytes());
        row[14..16].copy_from_slice(&0x40_i16.to_le_bytes());
        row[30..32].copy_from_slice(&(-1_i16).to_le_bytes());
        assert!(box_record(&row).is_err());
        for offset in [16, 18, 20] {
            row[offset..offset + 2].copy_from_slice(&263_i16.to_le_bytes());
        }
        assert!(box_record(&row).is_ok());
        row[22] = 1;
        assert!(box_record(&row).is_err());
    }

    #[test]
    #[ignore = "requires original installation via NFS_MW_ROOT"]
    fn original_catalog_284_supported_and_ten_scaled_diagnostics() {
        use std::io::{Read, Seek, SeekFrom};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let attributes = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
        let catalog = PropCatalog::from_sources(&track, &attributes).unwrap();
        let (_, response_offset) =
            crate::attribute_layout::record_layout(&attributes, 0xce70_d7db, 0x7c90_bb38, 0x40)
                .unwrap();
        for (field, value) in [(0x30, 2_f32), (0x34, f32::NAN), (0x38, -1.), (0x3c, 0.5)] {
            let mut invalid = attributes.clone();
            invalid[response_offset + field..response_offset + field + 4]
                .copy_from_slice(&value.to_le_bytes());
            assert!(PropCatalog::from_sources(&track, &invalid).is_err());
        }
        let cone_offset = catalog.archetypes[&0x1d7d_816e].attribute_layout_offset;
        let mut two_way = attributes.clone();
        two_way[cone_offset + 0x1c] = 0;
        let two_way_catalog = PropCatalog::from_sources(&track, &two_way).unwrap();
        assert!(two_way_catalog
            .archetypes
            .values()
            .all(|p| !p.vehicle_unaffected));
        assert_eq!(
            two_way_catalog.archetypes[&0x1d7d_816e].local_inertia,
            catalog.archetypes[&0x1d7d_816e].local_inertia
        );
        for (offset, bytes) in [
            (cone_offset + 0x1c, vec![2]),
            (cone_offset + 0x18, 1_f32.to_le_bytes().to_vec()),
            (response_offset + 0xfd, vec![1]),
        ] {
            let mut invalid = attributes.clone();
            invalid[offset..offset + bytes.len()].copy_from_slice(&bytes);
            assert!(PropCatalog::from_sources(&track, &invalid).is_err());
        }
        assert_eq!(catalog.archetypes[&0x1d7d_816e].mass, 100.);
        assert!(catalog.archetypes.values().all(|p| p.vehicle_unaffected));
        assert_eq!(catalog.archetypes[&0x1d7d_816e].gravity_y, -13.);
        assert_eq!(
            catalog.archetypes[&0x1d7d_816e].inertia_multiplier,
            Vec3::splat(1.5)
        );
        assert!((catalog.archetypes[&0x1d7d_816e].local_center.y - 0.370).abs() < 1e-6);
        assert!((catalog.archetypes[&0x2eb0_fbcb].local_center.y - 0.705).abs() < 1e-6);
        let mut stream = std::fs::File::open(root.join("TRACKS/STREAML2RA.BUN")).unwrap();
        let directory =
            scenery::directory(&track, stream.metadata().unwrap().len() as usize).unwrap();
        let mut total = 0;
        let mut diagnostics = 0;
        let mut windows = 0;
        for section in directory {
            stream
                .seek(SeekFrom::Start(section.stream_offset as u64))
                .unwrap();
            let mut bytes = vec![0; section.stream_bytes];
            stream.read_exact(&mut bytes).unwrap();
            let batch = catalog
                .sector_records_with_diagnostics(section.id, &bytes, section.stream_offset)
                .unwrap();
            total += batch.props.len();
            diagnostics += batch
                .diagnostics
                .iter()
                .filter(|d| d.starts_with("unsupported prop scale"))
                .count();
            for prop in batch.props {
                assert!(prop.original_pose.is_finite());
                assert!(prop.local_inertia.min_element() > 0.);
                if prop.destruction.is_some() {
                    windows += 1;
                    assert_eq!(prop.effect_references.len(), 4);
                    assert!(!prop.vehicle_unaffected);
                } else {
                    assert_eq!(prop.effect_references.len(), 3);
                    assert!(prop.vehicle_unaffected);
                }
            }
        }
        assert_eq!(total - windows, 284);
        assert_eq!(windows, 2);
        assert_eq!(diagnostics, 10);
    }
}
