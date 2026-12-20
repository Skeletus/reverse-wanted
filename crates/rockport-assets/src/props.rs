//! Evidence-gated original cone/pylon catalog; immutable assets, no simulation.
use crate::destruction::{CHEVRON_SIGN_ATTRIBUTE, CHEVRON_SIGN_COLLISION, CHEVRON_SIGN_SOLID};
use crate::prop_resources::CollisionResource;
use glam::{Mat3, Mat4, Quat, Vec3};
use nfsmw_formats::{props, scenery};
use std::{collections::BTreeMap, error::Error, sync::Arc};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub const CONE_ATTRIBUTE_KEY: u32 = 0x390c_a828;
pub const BARREL_ATTRIBUTE_KEY: u32 = 0x66e5_1513;
pub const TIRE_ATTRIBUTE_KEY: u32 = 0x89b6_d9fa;
pub const TIRE_PILE_COLLISION_KEY: u32 = 0x761d_32e0;
const SMACKABLE_CLASS: u32 = 0xce70_d7db;

/// Raw per-collection values used by the free-roam damage ledger. The
/// interpretation of field 6db7d192 is provisional (PURSUIT-CAREER.md).
pub fn pursuit_prop_values(attributes: &[u8]) -> Result<BTreeMap<u32, u32>> {
    let index = crate::attribute_layout::AttributeIndex::new(attributes, &[SMACKABLE_CLASS])?;
    let mut values = BTreeMap::new();
    for key in index.collection_keys(SMACKABLE_CLASS) {
        if let Some(value) = index.inherited_word(key, SMACKABLE_CLASS, 0x6db7_d192)? {
            values.insert(key, value);
        }
    }
    Ok(values)
}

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
    /// Shared verified unpinned generic-smackable resource contract.
    GenericMovable,
    /// Original wtr_barrel_seq source with native bounds-fallback collision.
    WaterCrashBarrel,
    ChevronSign,
    PinnedMetalPost,
    BreakableGlass,
    CoinRelease,
    FixedPropaneBase,
}

const STRIPED_DRUM_ATTRIBUTE: u32 = 0xae27_4928;
pub const STRIPED_DRUM_COLLISION: u32 = 0x03d2_89bb;
const STRIPED_DRUM_SOLID: u32 = 0x9a14_4e3e;
const OIL_BARREL_COLLISION: u32 = 0x5cb6_117a;
const RUSTY_BARREL_COLLISION: u32 = 0x7ab7_59f8;

/// The oil_drum sequence cannot bind part actions without a solid hierarchy.
fn oil_drum_model(collision: u32) -> Option<(u32, &'static str)> {
    match collision {
        STRIPED_DRUM_COLLISION => Some((STRIPED_DRUM_SOLID, "XO_BarrelRedW_1b_WH_00")),
        OIL_BARREL_COLLISION => Some((0xbea6_d013, "XO_OilBarrelA_1b_00")),
        RUSTY_BARREL_COLLISION => Some((0xfb1c_5ea9, "XO_BarrelRustyA_1b_RB_0")),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub struct OriginalProp {
    /// Verified resource contract; full effects acceptance is reported separately.
    pub destruction: Option<Arc<crate::destruction::StorefrontResources>>,
    pub barrel: Option<Arc<crate::destruction::BarrelResources>>,
    /// Release threshold for a controller whose action markers all miss. Zero means unpinned.
    pub guarded_release: Option<f32>,
    /// Verified source compound contacts, independent of destruction programs.
    pub compound: Option<Arc<CompoundPropCollision>>,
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
    /// Body-local difference between the registered and promoted center offsets.
    pub placement_center_delta: Vec3,
    pub mass: f32,
    /// Native smackable field1f989f01 (+1c), valid only for the admitted unpinned profile.
    pub vehicle_unaffected: bool,
    pub explosion_force_scale: f32,
    /// IsWooshable from the original smackable layout, read by the drive-by audio manager.
    pub is_wooshable: bool,
    pub gravity_y: f32,
    pub local_inertia: Vec3,
    /// Authored visual scale remains baked into meshes; it is not invented collider scaling.
    pub visual_scale: Vec3,
    pub flags: u32,
    pub effect_references: Vec<u32>,
}

impl OriginalProp {
    pub fn placed_center(&self) -> Vec3 {
        self.local_center + self.placement_center_delta
    }
}

/// 66b520 centers the trigger using the raw registration matrix. Its orientation
/// passes through 667e70 and 63b790 before 696d90 seeds the body quaternion.
fn scaled_body_pose(q: [f32; 4], center: Vec3) -> Option<(Quat, Vec3)> {
    use nfsmw_vehicle::native_rigidbody::{
        native_matrix_quaternion, native_orientation_matrix, native_transform,
    };
    let registration = native_orientation_matrix(q);
    let promoted = native_orientation_matrix(native_matrix_quaternion(&registration));
    let body = Quat::from_array(native_matrix_quaternion(&promoted));
    if !body.is_finite() || (body.length_squared() - 1.).abs() > 0.001 {
        return None;
    }
    let native_rotation = body.normalize();
    let rigid = Mat3::from_quat(native_rotation);
    let original = Mat3::from_mat4(Mat4::from_cols_array(&promoted));
    if !original.abs_diff_eq(rigid, 0.001) {
        return None;
    }
    let [x, y, z, w] = native_rotation.to_array();
    let rotation = Quat::from_xyzw(-z, -y, -x, w);
    let [x, y, z] = native_transform([center.z, center.y, center.x], &registration);
    let placed_offset = rotation.conjugate() * Vec3::new(z, y, x);
    Some((rotation, placed_offset - center))
}

// Some scaled placements encode scale before rotation. Project a well-conditioned
// draw matrix onto its nearest proper rotation, keeping the actual drawn center.
// This host fallback never puts stretch or shear into the contact solver.
fn scaled_draw_pose(draw: Mat3, center: Vec3) -> Option<(Quat, Vec3)> {
    if !draw.is_finite() || !center.is_finite() || draw.determinant() <= 0. {
        return None;
    }
    let mut axes = draw;
    for _ in 0..5 {
        axes = (axes + axes.inverse().transpose()) * 0.5;
    }
    if !axes.is_finite() || !(axes.transpose() * axes).abs_diff_eq(Mat3::IDENTITY, 0.0001) {
        return None;
    }
    let rotation = Quat::from_mat3(&axes).normalize();
    Some((rotation, rotation.conjugate() * (draw * center) - center))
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
    pub explosion_force_scale: f32,
    /// IsWooshable from the original smackable layout, read by the drive-by audio manager.
    pub is_wooshable: bool,
    pub gravity_y: f32,
    pub local_inertia: Vec3,
    pub inertia_multiplier: Vec3,
    pub attribute_layout_offset: usize,
    pub effect_references: Vec<u32>,
}

/// Host-only scene instances use a separate ID range from offsets, fragments and authored objects.
pub const SCENERY_BODY_ID: usize = 1usize << 60;

pub struct PropCatalog {
    handles: Vec<props::SceneryHandle>,
    pub archetypes: BTreeMap<u32, PropArchetype>,
    pub destruction: Arc<crate::destruction::StorefrontResources>,
    generic_profiles: BTreeMap<u32, PropArchetype>,
    generic_shapes: BTreeMap<u32, (Vec3, Vec3, usize)>,
    barrels: BTreeMap<u32, Arc<crate::destruction::BarrelResources>>,
    post_models: BTreeMap<(u32, u32), Arc<crate::destruction::BarrelResources>>,
    impact_programs: BTreeMap<(u32, u32, u32), Arc<crate::destruction::BarrelResources>>,
    impact_errors: BTreeMap<(u32, u32, u32), String>,
    barrel_profiles: BTreeMap<u32, PropArchetype>,
    additional_boxes: BTreeMap<u32, Option<Arc<CompoundPropCollision>>>,
    hierarchy_solids: std::collections::BTreeSet<u32>,
    guarded_models: BTreeMap<(u32, u32, u32), f32>,
    guarded_only_profiles: std::collections::BTreeSet<u32>,
    guarded_profile_errors: BTreeMap<u32, String>,
    oil_controller_profiles: std::collections::BTreeSet<u32>,
    compounds: BTreeMap<u32, Arc<CompoundPropCollision>>,
}

#[derive(Clone, Debug)]
pub struct CompoundPropCollision {
    pub boxes: Vec<BarrelCollisionBox>,
    pub ground_points_native: Vec<Vec3>,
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
    index: &'a crate::attribute_layout::AttributeIndex<'a>,
    v: &'a [u8],
    key: u32,
}
impl AttributeFields<'_> {
    fn inherited_field(&self, key: u32) -> Result<(usize, u32)> {
        let mut name = self.key;
        let mut seen = Vec::new();
        while name != 0 && seen.len() < 16 {
            if seen.contains(&name) {
                return Err("cyclic prop attribute inheritance".into());
            }
            seen.push(name);
            let record = self.index.record(name, SMACKABLE_CLASS)?;
            region(self.v, record, 32)?;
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
    fn inertia_multiplier(&self) -> Result<Vec3> {
        let (slot, flags) = self.inherited_field(0xfb19_212f)?;
        if !matches!(flags, 6 | 7)
            && !(flags == 5
                && matches!(self.key, 0x1220_b451 | 0x48527f4e | 0xd94f8a1d | 0x084d25c6))
        {
            return Err("unsupported prop inertia field encoding".into());
        }
        let data = self.index.relocated(slot, 12)?;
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
    fn explosion_force_scale(&self) -> Result<f32> {
        let (at, flags) = self.inherited_field(0x360552da)?;
        if flags != 0x00200002 {
            return Err("unsupported explosion-force scale encoding".into());
        }
        scalar(self.v, at)
    }
    fn gravity_y(&self) -> Result<f32> {
        let (slot, flags) = self.inherited_field(0x7c90_bb38)?;
        if !(flags == 8 || (matches!(self.key, 0xd94f8a1d | 0x084d25c6) && flags == 7)) {
            return Err("unsupported prop rigidbodyspecs reference encoding".into());
        }
        let reference = self.index.relocated(slot, 12)?;
        let class = word(reference, 0)?;
        let name = word(reference, 4)?;
        if class != 0x7c90_bb38 || name != 0xce70_d7db {
            return Err("unsupported prop rigidbodyspecs collection".into());
        }
        let (layout, _) = self.index.layout(name, class, 0xfe)?;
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
            let header = self.index.relocated(slot, 8)?;
            let count = u16::from_le_bytes(header[..2].try_into()?) as usize;
            let capacity = u16::from_le_bytes(header[2..4].try_into()?) as usize;
            if count > capacity || count > 128 || word(header, 4)? != 32 {
                return Err("unsupported prop effect array bounds".into());
            }
            let array = self.index.relocated(slot, 8 + count * 32)?;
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
    box_record_with_limit(row, 2.)
}

fn box_record_with_limit(row: &[u8], max_half_extent: f32) -> Result<(Vec3, Vec3)> {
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
    if native_half.min_element() <= 0. || native_half.max_element() > max_half_extent {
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

/// 672050 visits only immediate children; 66a890 excludes child flag 0x20.
/// When no child or root primitive is registered, 6a6e30 builds the body's
/// bounds box. This is the native fallback, not recursive flattening of markers.
fn barrel_fallback_bounds(parts: &[crate::destruction::CollisionPart]) -> Result<(Vec3, Vec3)> {
    let root = parts.first().ok_or("missing barrel collision root")?;
    if root.flags != 0x40
        || root.quaternion_i16 != [0, 0, 0, 32767]
        || root.translation_i16 != [0, 0, 0]
        || root.child_link < 0
        || root.child_count == 0
    {
        return Err("unsupported barrel root collision contract".into());
    }
    let start = root.child_link as usize;
    let children = parts
        .get(start..start + usize::from(root.child_count))
        .ok_or("barrel child range outside collision resource")?;
    if children.iter().any(|p| p.flags & 0x20 == 0) {
        return Err("barrel has admitted child collision instead of native bounds fallback".into());
    }
    let half = Vec3::from_array(root.half_extents_i16.map(|v| f32::from(v) * 0.001));
    if half.min_element() <= 0. {
        return Err("invalid barrel root half extents".into());
    }
    let center = Vec3::from_array(root.center_i16.map(|v| f32::from(v) * 0.001));
    Ok((
        Vec3::new(half.z, half.y, half.x).max(Vec3::splat(0.025)),
        Vec3::new(center.z, center.y, center.x),
    ))
}

#[derive(Clone, Debug)]
pub struct BarrelCollisionBox {
    pub source_index: usize,
    /// Native physics axes, relative to the selected fragment body's center.
    pub local_center_native: Vec3,
    pub half_extents_native: Vec3,
    pub rotation_native: Quat,
    pub world_enabled: bool,
    pub dynamic_enabled: bool,
    /// Separate 66a890 -> 697120 ground-point list, not this box primitive.
    pub extra_geometry: bool,
}

/// Native 672050 immediate-child selection and 6a6da0 box admission. The source
/// collision model is selected by its sequence marker; descendants are not
/// recursively flattened. Extra geometry remains an explicit separate path.
pub fn barrel_fragment_boxes(
    parts: &[crate::destruction::CollisionPart],
    marker_key: u32,
) -> Result<Vec<BarrelCollisionBox>> {
    let mut roots = parts
        .iter()
        .enumerate()
        .filter(|(_, part)| part.marker_key == marker_key);
    let (root_index, _) = roots
        .next()
        .ok_or("barrel fragment collision marker absent")?;
    if marker_key == 0 || roots.next().is_some() {
        return Err("unsupported barrel fragment collision selection".into());
    }
    immediate_child_boxes(parts, root_index)
}

pub(crate) fn immediate_child_boxes(
    parts: &[crate::destruction::CollisionPart],
    root_index: usize,
) -> Result<Vec<BarrelCollisionBox>> {
    let root = parts
        .get(root_index)
        .ok_or("compound root outside resource")?;
    if root.child_link < 0 || root.child_count == 0 {
        return Err("compound source has no immediate children".into());
    }
    let start = root.child_link as usize;
    let children = parts
        .get(start..start + usize::from(root.child_count))
        .ok_or("barrel fragment child range outside resource")?;
    let mut boxes = Vec::new();
    for (ordinal, child) in children.iter().enumerate() {
        if child.flags & 0x20 != 0 || child.flags & 0x0e == 0 {
            continue;
        }
        if child.flags & 0x40 == 0 || child.flags & 1 != 0 {
            return Err("unsupported barrel fragment primitive contract".into());
        }
        let half = Vec3::from_array(child.half_extents_i16.map(|v| f32::from(v) * 0.001));
        let q = child.quaternion_i16.map(|v| f32::from(v) / 32767.);
        let rotation = Quat::from_array(q);
        if half.min_element() <= 0. || (rotation.length_squared() - 1.).abs() > 0.001 {
            return Err("invalid barrel fragment primitive dimensions or rotation".into());
        }
        boxes.push(BarrelCollisionBox {
            source_index: start + ordinal,
            local_center_native: Vec3::from_array(
                child.translation_i16.map(|v| f32::from(v) * 0.001),
            ),
            half_extents_native: half,
            // 66a890 converts quantized shorts directly; 5ca910 does not
            // normalize before constructing the native matrix.
            rotation_native: rotation,
            world_enabled: child.flags & 2 != 0,
            dynamic_enabled: child.flags & 4 != 0,
            extra_geometry: child.flags & 0x10 != 0,
        });
    }
    if boxes.is_empty() {
        return Err("barrel fragment has no admitted box primitives".into());
    }
    Ok(boxes)
}

/// 66a730 selects float4 point lists by child byte +17. In the child branch
/// 66a890 passes the list directly to 697120/696b40: points are already relative
/// to the selected body's center, so applying the child pose again is incorrect.
pub fn barrel_fragment_ground_points(
    resource: &crate::destruction::BarrelResources,
    marker_key: u32,
) -> Result<Vec<Vec3>> {
    let boxes = barrel_fragment_boxes(&resource.collision_parts, marker_key)?;
    selected_ground_points(&resource.collision_parts, &resource.collision_tail, &boxes)
}

/// 672050/66a890 use a detached shard as the traversal root. A shard with
/// only excluded children keeps its own centered box and native thickness floor.
pub fn glass_fragment_collision(
    resource: &crate::destruction::BarrelResources,
    part: &crate::destruction::CollisionPart,
) -> Result<Option<CompoundPropCollision>> {
    if part.flags != 0x6e || part.raw_byte_17 != 255 || part.half_extents_i16.iter().any(|v| *v < 0)
    {
        return Err("unsupported detached glass root".into());
    }
    if part.child_count == 0 {
        return Ok(None);
    }
    let start = usize::try_from(part.child_link)?;
    let children = resource
        .collision_parts
        .get(start..start + usize::from(part.child_count))
        .ok_or("invalid detached glass children")?;
    if children.iter().all(|p| p.flags & 0x20 != 0) {
        return Ok(None);
    }
    let index = resource
        .collision_parts
        .iter()
        .position(|p| p.source_offset == part.source_offset)
        .ok_or("missing glass root")?;
    let boxes = immediate_child_boxes(&resource.collision_parts, index)?;
    let ground_points_native = if boxes.iter().any(|b| b.extra_geometry) {
        selected_ground_points(&resource.collision_parts, &resource.collision_tail, &boxes)?
    } else {
        Vec::new()
    };
    Ok(Some(CompoundPropCollision {
        boxes,
        ground_points_native,
    }))
}
pub(crate) fn selected_ground_points(
    parts: &[crate::destruction::CollisionPart],
    tail: &[u8],
    boxes: &[BarrelCollisionBox],
) -> Result<Vec<Vec3>> {
    ground_points_in_frame(parts, tail, boxes, None)
}

pub(crate) fn ground_points_in_frame(
    parts: &[crate::destruction::CollisionPart],
    tail: &[u8],
    boxes: &[BarrelCollisionBox],
    direct_root: Option<&crate::destruction::CollisionPart>,
) -> Result<Vec<Vec3>> {
    let count = word(tail, 0)? as usize;
    if count > 64 {
        return Err("barrel ground point list count exceeds bound".into());
    }
    let mut cursor = 16;
    let mut lists = Vec::with_capacity(count);
    for _ in 0..count {
        let n = word(tail, cursor)? as usize;
        if n == 0 || n > 256 {
            return Err("unsupported barrel ground point count".into());
        }
        // On disk the pointer/link fields are zero; loader relocation is not
        // accepted as a different file layout.
        if region(tail, cursor + 4, 12)? != [0; 12] {
            return Err("runtime-relocated barrel ground points unsupported".into());
        }
        cursor += 16;
        let bytes = region(tail, cursor, n * 16)?;
        let mut points = Vec::with_capacity(n);
        for p in bytes.chunks_exact(16) {
            let xyz = Vec3::new(scalar(p, 0)?, scalar(p, 4)?, scalar(p, 8)?);
            points.push(if let Some(root) = direct_root {
                // 66aa6a/5c8cc0 construct the inverse rigid part frame. 4fa510
                // multiplies the original homogeneous vector, retaining its own w.
                let q = root
                    .quaternion_i16
                    .map(|component| f32::from(component) / 32767.);
                let native = nfsmw_vehicle::native_rigidbody::native_orientation_matrix(q);
                let t = Vec3::from_array(root.translation_i16.map(|v| f32::from(v) * 0.001));
                let v = xyz - t * scalar(p, 12)?;
                Vec3::new(
                    v.dot(Vec3::new(native[0], native[1], native[2])),
                    v.dot(Vec3::new(native[4], native[5], native[6])),
                    v.dot(Vec3::new(native[8], native[9], native[10])),
                )
            } else {
                xyz
            });
        }
        lists.push(points);
        cursor += n * 16;
    }
    if !tail[cursor..].iter().all(|v| *v == 0) {
        return Err("unsupported trailing barrel point data".into());
    }
    let mut points = Vec::new();
    for collider in boxes.iter().filter(|c| c.extra_geometry) {
        let child = &parts[collider.source_index];
        let index = child.raw_byte_17 as i8;
        if index < 0 {
            return Err("barrel extra point index is negative".into());
        }
        let list = lists
            .get(index as usize)
            .ok_or("barrel extra point index outside lists")?;
        points.extend_from_slice(list);
    }
    if points.is_empty() {
        return Err("barrel fragment ground points absent".into());
    }
    Ok(points)
}

/// 672050 visits the registered root's immediate children once. Grandchildren
/// are relevant if a child later becomes a detached root, not at this stage.
fn ordinary_box_collision(
    resource: &crate::prop_resources::CollisionResource,
) -> Result<(Vec3, Vec3, Option<Arc<CompoundPropCollision>>)> {
    box_collision(resource, false)
}

fn box_collision(
    resource: &CollisionResource,
    allow_planar_root: bool,
) -> Result<(Vec3, Vec3, Option<Arc<CompoundPropCollision>>)> {
    let root = resource.parts.first().ok_or("empty collision resource")?;
    if !matches!(root.flags, 0x40 | 0x44 | 0x4e | 0x56 | 0x60)
        || root.quaternion_i16 != [0, 0, 0, 32767]
        || root.translation_i16 != [0; 3]
        || root
            .half_extents_i16
            .iter()
            .any(|v| *v < 0 || (*v == 0 && !allow_planar_root))
        || root.child_link != if root.child_count == 0 { -1 } else { 1 }
    {
        return Err("unsupported collision root".into());
    }
    let children = resource
        .parts
        .get(1..1 + usize::from(root.child_count))
        .ok_or("invalid root children")?;
    if children
        .iter()
        .any(|c| c.flags & 0x20 == 0 && c.flags & 0x10 != 0 && c.flags & 0xe == 0)
    {
        return Err("standalone point-only child unsupported".into());
    }
    let boxes = if children
        .iter()
        .any(|c| c.flags & 0x20 == 0 && c.flags & 0xe != 0)
    {
        immediate_child_boxes(&resource.parts, 0)?
    } else if root.flags & 0xe == 0 {
        Vec::new()
    } else {
        vec![BarrelCollisionBox {
            source_index: 0,
            local_center_native: Vec3::ZERO,
            rotation_native: Quat::IDENTITY,
            half_extents_native: Vec3::from_array(root.half_extents_i16.map(|v| v as f32 * 0.001)),
            world_enabled: root.flags & 2 != 0,
            dynamic_enabled: root.flags & 4 != 0,
            extra_geometry: root.flags & 0x10 != 0,
        }]
    };
    let compound = if boxes.is_empty() {
        None
    } else {
        let ground_points_native = if boxes.iter().any(|b| b.extra_geometry) {
            selected_ground_points(&resource.parts, &resource.tail, &boxes)?
        } else {
            Vec::new()
        };
        Some(Arc::new(CompoundPropCollision {
            boxes,
            ground_points_native,
        }))
    };
    let xyz = |v: [i16; 3]| Vec3::new(v[2] as f32, v[1] as f32, v[0] as f32) * 0.001;
    Ok((
        xyz(root.half_extents_i16).max(Vec3::splat(0.025)),
        xyz(root.center_i16),
        compound,
    ))
}

fn tire_pile_collision(
    resource: &crate::prop_resources::CollisionResource,
) -> Result<(Vec3, Vec3, CompoundPropCollision)> {
    let parts = &resource.parts;
    if parts.len() != 8
        || parts.iter().map(|p| p.flags).collect::<Vec<_>>()
            != [0x40, 0x6e, 0x56, 0x56, 0x6e, 0x56, 0x56, 0x60]
        || parts.iter().map(|p| p.marker_key).collect::<Vec<_>>()
            != [0, 0x863c_2522, 0, 0, 0x8395_a1c1, 0, 0, 0xe94f_3264]
    {
        return Err("unsupported tire-pile collision topology".into());
    }
    let root = &parts[0];
    if root.child_link != 1
        || root.child_count != 7
        || root.quaternion_i16 != [0, 0, 0, 32767]
        || root.translation_i16 != [0, 0, 0]
    {
        return Err("unsupported tire-pile source root".into());
    }
    let boxes = immediate_child_boxes(parts, 0)?;
    if boxes.iter().map(|b| b.source_index).collect::<Vec<_>>() != [2, 3, 5, 6]
        || boxes
            .iter()
            .any(|b| !b.dynamic_enabled || !b.world_enabled || !b.extra_geometry)
        || boxes
            .iter()
            .enumerate()
            .any(|(i, b)| parts[b.source_index].raw_byte_17 != i as u8)
        || resource.tail.len() != 592
        || word(&resource.tail, 0)? != 4
    {
        return Err("unsupported tire-pile contact channels".into());
    }
    let ground_points_native = selected_ground_points(parts, &resource.tail, &boxes)?;
    if ground_points_native.len() != 32 {
        return Err("unsupported tire-pile terrain probes".into());
    }
    let convert = |v: [i16; 3]| Vec3::new(v[2] as f32, v[1] as f32, v[0] as f32) * 0.001;
    let half = convert(root.half_extents_i16);
    if half.min_element() <= 0. {
        return Err("invalid tire-pile body bounds".into());
    }
    Ok((
        half.max(Vec3::splat(0.025)),
        convert(root.center_i16),
        CompoundPropCollision {
            boxes,
            ground_points_native,
        },
    ))
}

impl PropCatalog {
    pub fn barrel_resources(
        &self,
    ) -> impl Iterator<Item = &Arc<crate::destruction::BarrelResources>> {
        self.barrels
            .values()
            .chain(self.post_models.values())
            .chain(self.impact_programs.values())
    }

    pub fn from_sources(track: &[u8], attributes: &[u8]) -> Result<Self> {
        let _profile = nfsmw_render::profile::span("assets.prop_catalog_build");
        let index = crate::attribute_layout::AttributeIndex::new(
            attributes,
            &[SMACKABLE_CLASS, 0x7c90_bb38],
        )?;
        let handles = props::parse_scenery_handles(track)?;
        let (layout, layout_offset) = index.layout(CONE_ATTRIBUTE_KEY, SMACKABLE_CLASS, 32)?;
        let mass = scalar(layout, 0x14)?;
        if scalar(layout, 0x18)? != 0. {
            return Err("dynamically pinned prop profile unsupported".into());
        }
        let vehicle_unaffected = match layout[0x1c] {
            0 => false,
            1 => true,
            _ => return Err("invalid original prop vehicle-response Boolean".into()),
        };
        if layout[0x1d] > 1 {
            return Err("invalid original prop drive-by sound Boolean".into());
        }
        if mass <= 1e-6 || mass > 10000. {
            return Err("invalid original cone mass".into());
        }
        let fields = AttributeFields {
            index: &index,
            v: index.v,
            key: CONE_ATTRIBUTE_KEY,
        };
        fields.validate_full_body()?;
        let gravity_y = fields.gravity_y()?;
        let inertia_multiplier = fields.inertia_multiplier()?;
        let effect_references = fields.effect_references()?;
        // Admission follows the same native resource contract as the recovered
        // cone path, never visual-name substrings. The original response Boolean
        // selects unaffected or two-way contact. Pinned, scripted and alternate
        // sequence profiles remain visible but physically unsupported.
        let mut generic_profiles = BTreeMap::new();
        let mut oil_controller_profiles = std::collections::BTreeSet::new();
        let mut guarded_profile_errors = BTreeMap::new();
        let mut guarded_only_profiles = std::collections::BTreeSet::new();
        let mut guarded_sources = BTreeMap::new();
        for offset in (0..fields.v.len().saturating_sub(32)).step_by(4) {
            if word(fields.v, offset + 4)? != SMACKABLE_CLASS
                || word(fields.v, offset + 28)? != 0xeffe_cadd
            {
                continue;
            }
            let key = word(fields.v, offset)?;
            if key == CONE_ATTRIBUTE_KEY {
                continue;
            }
            let candidate = (|| -> Result<PropArchetype> {
                let (candidate_layout, at) = index.layout(key, SMACKABLE_CLASS, 32)?;
                // 6778f0 promotes through the collision transform even without
                // a controller; 6e9f20 explicitly treats sequence key zero as a
                // no-op. Keep unknown nonzero headers outside this contract.
                // The oil controller transitions on explosion or WORLD_DETACHED.
                // Zero-release bodies remain unpinned on ordinary BMW contact.
                // Reject hierarchy-bearing instances before admission below.
                let oil_controller = word(candidate_layout, 0)? == 0x22f9_3294
                    && word(candidate_layout, 4)? == 0xe6df_6c51
                    && word(candidate_layout, 8)? == 0x9b35_1a25
                    && candidate_layout[12..20] == [0; 8];
                let release = scalar(candidate_layout, 0x18)?;
                let fixed_base = key == 0xfcfb2505
                    && candidate_layout[..20] == [0; 20]
                    && release == -1.
                    && candidate_layout[0x1c..] == [1, 0, 0, 0];
                let sequence = word(candidate_layout, 8)?;
                let fragment_profile = sequence == crate::impact_fragments::SEQUENCE
                    && candidate_layout[..20] == layout[..20]
                    && crate::impact_fragments::BINDINGS
                        .iter()
                        .any(|&(a, _, _)| a == key);
                let wood_profile = crate::wood_impact::header(key).is_some_and(|expected| {
                    candidate_layout[..12]
                        .chunks_exact(4)
                        .map(|word| u32::from_le_bytes(word.try_into().unwrap()))
                        .eq(expected)
                }) && release == if key == 0xe5dfe1af { 500. } else { 0. };
                let detach_fragments = oil_controller
                    && crate::impact_fragments::DETACH_BINDINGS
                        .iter()
                        .any(|&(attribute, _, _)| attribute == key);
                let thin = crate::thin_props::source_sequence(key) == Some(sequence);
                let guarded = (thin
                    || detach_fragments
                    || wood_profile
                    || fragment_profile
                    || crate::guarded_props::BINDINGS
                        .iter()
                        .any(|&(a, _, _, q)| a == key && q == sequence))
                    && candidate_layout[12..20] == [0; 8]
                    && release >= 0.;
                let ordinary = (oil_controller
                    || candidate_layout[..20] == layout[..20]
                    || candidate_layout[..20] == [0; 20])
                    && release == 0.;
                if (!guarded && !ordinary && !fixed_base)
                    || candidate_layout[0x1c] > 1
                    || candidate_layout[0x1d] > 1
                    || candidate_layout[0x1e..] != [0, 0]
                {
                    return Err("different generic prop behavior contract".into());
                }
                if guarded {
                    guarded_sources.insert(key, (sequence, release));
                    if !ordinary {
                        guarded_only_profiles.insert(key);
                    }
                }
                let mass = scalar(candidate_layout, 0x14)?;
                if mass <= 1e-6 || mass > 10000. {
                    return Err("unsupported generic mass".into());
                }
                let candidate_fields = AttributeFields {
                    index: fields.index,
                    v: fields.v,
                    key,
                };
                candidate_fields.validate_full_body()?;
                if oil_controller {
                    oil_controller_profiles.insert(key);
                }
                Ok(PropArchetype {
                    kind: if fixed_base {
                        PropKind::FixedPropaneBase
                    } else {
                        PropKind::GenericMovable
                    },
                    model_name: "",
                    collision_key: 0,
                    collision_file_offset: 0,
                    half_extents: Vec3::ZERO,
                    local_center: Vec3::ZERO,
                    mass,
                    vehicle_unaffected: candidate_layout[0x1c] == 1,
                    explosion_force_scale: candidate_fields.explosion_force_scale()?,
                    is_wooshable: candidate_layout[0x1d] == 1,
                    gravity_y: candidate_fields.gravity_y()?,
                    local_inertia: Vec3::ZERO,
                    inertia_multiplier: candidate_fields.inertia_multiplier()?,
                    attribute_layout_offset: at,
                    effect_references: candidate_fields.effect_references()?,
                })
            })();
            match candidate {
                Ok(profile) => {
                    generic_profiles.insert(key, profile);
                }
                Err(error) if guarded_sources.contains_key(&key) => {
                    guarded_profile_errors.insert(key, error.to_string());
                }
                Err(_) => {}
            }
        }
        let mut generic_shapes = BTreeMap::new();
        let mut archetypes = BTreeMap::new();
        let resources = crate::prop_resources::PropResources::from_track(track)?;
        for (&key, entries) in &resources.collisions {
            let Some(resource) = CollisionResource::selected(entries) else {
                continue;
            };
            let [part] = resource.parts.as_slice() else {
                continue;
            };
            if let Ok((half, center)) =
                box_record_with_limit(&part.raw, f32::from(i16::MAX) * 0.001)
            {
                generic_shapes.insert(key, (half, center, resource.file_offset));
            }
            let (kind, model_name) = match key {
                0x1d7d_816e => (PropKind::TrafficCone, "XO_TrafficConeA_1b_00"),
                0x2eb0_fbcb => (PropKind::RoadworkPylon, "XO_RWPilonA_1b_00"),
                _ => continue,
            };
            let (half_extents, local_center) = box_record(&part.raw)?;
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
                        collision_file_offset: resource.file_offset,
                        half_extents,
                        local_center,
                        mass,
                        vehicle_unaffected,
                        explosion_force_scale: fields.explosion_force_scale()?,
                        is_wooshable: layout[0x1d] == 1,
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
        if archetypes.len() != 2 {
            return Err("original cone/pylon collision resources missing".into());
        }
        let mut barrels = BTreeMap::new();
        let mut barrel_profiles = BTreeMap::new();
        let mut compounds = BTreeMap::new();
        for (collision, solid, name) in [
            (0xaf11_a480, 0x193d_e0f2, "XO_WaterBarrelA_1b_00"),
            (0xd52d_2ff3, 0xf56f_2900, "XO_CrashBarrelA_1b_00"),
            (
                CHEVRON_SIGN_COLLISION,
                CHEVRON_SIGN_SOLID,
                "XS_ChevrCnrA_1_00",
            ),
        ]
        .into_iter()
        .chain(crate::destruction::GLASS_MODELS.iter().copied())
        .chain(crate::destruction::COIN_MODELS.iter().copied())
        .chain([
            (0xb5e8e9b5, 0x157f7079, "XO_BusShelterB_1b_00"),
            (0x8a06adbc, 0xc434de72, "XO_PhoneB_1b_00"),
        ]) {
            let resource = Arc::new(crate::destruction::BarrelResources::from_bound_index(
                &resources, &index, solid, collision,
            )?);
            let chevron = collision == CHEVRON_SIGN_COLLISION;
            let glass = resource.source.key == crate::destruction::GLASS_ATTRIBUTE;
            let coin = crate::destruction::uses_coin_release(resource.source.key);
            let street =
                crate::impact_fragments::street_actions(resource.source.sequence_key).is_some();
            let (half, center) = if glass || coin || street {
                let collider = CollisionResource::selected(&resources.collisions[&collision])
                    .ok_or("missing glass collider")?;
                let (half, center, shape) = box_collision(collider, glass)?;
                if let Some(shape) = shape {
                    compounds.insert(collision, shape);
                }
                (half, center)
            } else if chevron {
                let root = &resource.root_collision;
                if root.flags != 0x40
                    || root.quaternion_i16 != [0, 0, 0, 32767]
                    || root.translation_i16 != [0; 3]
                    || root.child_link != 1
                    || root.child_count != 4
                    || resource.collision_parts.len() != 5
                {
                    return Err("unsupported chevron root layout".into());
                }
                let boxes = immediate_child_boxes(&resource.collision_parts, 0)?;
                if boxes.len() != 1
                    || boxes[0].source_index != 1
                    || !boxes[0].world_enabled
                    || !boxes[0].dynamic_enabled
                    || boxes[0].extra_geometry
                {
                    return Err("unsupported chevron intact contact channels".into());
                }
                compounds.insert(
                    collision,
                    Arc::new(CompoundPropCollision {
                        boxes,
                        ground_points_native: Vec::new(),
                    }),
                );
                let xyz = |v: [i16; 3]| Vec3::new(v[2] as f32, v[1] as f32, v[0] as f32) * 0.001;
                (xyz(root.half_extents_i16), xyz(root.center_i16))
            } else {
                barrel_fallback_bounds(&resource.collision_parts)?
            };
            let profile = &resource.source;
            let multiplier = profile.inertia_multiplier;
            let squared = (half * 2.).powf(2.);
            let inertia = Vec3::new(
                squared.y + squared.z,
                squared.x + squared.z,
                squared.x + squared.y,
            ) * (1. / 12.)
                * profile.mass
                * 2.
                * Vec3::new(multiplier.z, multiplier.y, multiplier.x);
            if !inertia.is_finite() || inertia.min_element() <= 0. {
                return Err("invalid barrel inertia".into());
            }
            let fields = AttributeFields {
                index: fields.index,
                v: fields.v,
                key: profile.key,
            };
            fields.validate_full_body()?;
            // Keep the existing recovered contact-spec gate, including gravity.
            if fields.gravity_y()? != profile.gravity_y {
                return Err("barrel body specification mismatch".into());
            }
            let (spec, _) = index.layout(SMACKABLE_CLASS, 0x7c90_bb38, 0x100)?;
            if spec[..12] != [0; 12] || spec[0xb0..0xb8] != [0; 8] || spec[0xff] != 0 {
                return Err(
                    "barrel collision padding differs from verified zero-padding profile".into(),
                );
            }
            for (i, fragment) in resource.fragments.iter().enumerate() {
                if street {
                    crate::impact_fragments::collision(&resource, i)?;
                } else if glass {
                    glass_fragment_collision(&resource, &fragment.resource.collision)?;
                    if fragment.profile.key != 0xfe7c4618 || fragment.resource.action_words[6] != 0
                    {
                        return Err("unexpected glass shard attribute or launch action".into());
                    }
                } else if chevron {
                    let part = &fragment.resource.collision;
                    // These detached roots are boxes with all three channels.
                    // Index -1 means there is no separate terrain point list.
                    if part.flags != 0x6e
                        || part.child_count != 0
                        || part.child_link != -1
                        || part.raw[23] != 0xff
                        || part.half_extents_i16.iter().any(|n| *n <= 0)
                    {
                        return Err("unsupported detached chevron collision".into());
                    }
                } else {
                    barrel_fragment_boxes(&resource.collision_parts, fragment.resource.marker_key)?;
                    barrel_fragment_ground_points(&resource, fragment.resource.marker_key)?;
                }
            }
            barrel_profiles.insert(
                collision,
                PropArchetype {
                    kind: if street {
                        PropKind::GenericMovable
                    } else if coin {
                        PropKind::CoinRelease
                    } else if glass {
                        PropKind::BreakableGlass
                    } else if chevron {
                        PropKind::ChevronSign
                    } else {
                        PropKind::WaterCrashBarrel
                    },
                    model_name: name,
                    collision_key: collision,
                    collision_file_offset: resource.root_collision.source_offset,
                    half_extents: half,
                    local_center: center,
                    mass: profile.mass,
                    vehicle_unaffected: profile.vehicle_unaffected,
                    explosion_force_scale: profile.explosion_force_scale,
                    is_wooshable: profile.raw_layout_bool_1d,
                    gravity_y: profile.gravity_y,
                    local_inertia: inertia,
                    inertia_multiplier: multiplier,
                    attribute_layout_offset: profile.layout_file_offset,
                    effect_references: fields.effect_references()?,
                },
            );
            barrels.insert(collision, resource);
        }
        let tire = generic_profiles
            .get(&TIRE_ATTRIBUTE_KEY)
            .ok_or("verified tire profile is unavailable")?;
        let (tire_layout, _) = index.layout(TIRE_ATTRIBUTE_KEY, SMACKABLE_CLASS, 32)?;
        if tire_layout[..20] != [0; 20] || tire.mass != 100. || !tire.vehicle_unaffected {
            return Err("unsupported tire-pile behavior profile".into());
        }
        // 699ea0 padding and 6bb4d0 terrain-path selection, independently of
        // the source's absence of a destruction/controller program.
        let (spec, _) = index.layout(SMACKABLE_CLASS, 0x7c90_bb38, 0x100)?;
        if spec[..12] != [0; 12] || spec[0xb0..0xb8] != [0; 8] || spec[0xff] != 0 {
            return Err("unsupported tire-pile contact specification".into());
        }
        let mut guarded_models = BTreeMap::new();
        for &(attribute, solid, collision, sequence) in crate::guarded_props::BINDINGS {
            if let Some(&(key, release)) = guarded_sources.get(&attribute) {
                if key == sequence
                    && crate::guarded_props::all_actions_miss(&resources, solid, collision, key)
                {
                    guarded_models.insert((attribute, solid, collision), release);
                }
            }
        }
        let variants = resources
            .collisions
            .get(&TIRE_PILE_COLLISION_KEY)
            .ok_or("original tire-pile collision missing")?;
        let tire_resource =
            CollisionResource::selected(variants).ok_or("ambiguous tire-pile collision")?;
        let (half, center, compound) = tire_pile_collision(tire_resource)?;
        generic_shapes.insert(
            TIRE_PILE_COLLISION_KEY,
            (half, center, tire_resource.file_offset),
        );
        compounds.insert(TIRE_PILE_COLLISION_KEY, Arc::new(compound));
        for key in [OIL_BARREL_COLLISION, RUSTY_BARREL_COLLISION] {
            let (solid, _) = oil_drum_model(key).unwrap();
            let variants = resources
                .collisions
                .get(&key)
                .ok_or("oil drum collision missing")?;
            let Some(resource) = CollisionResource::selected(variants) else {
                return Err("ambiguous oil drum collision".into());
            };
            if resources.hierarchies.contains_key(&solid) {
                return Err("oil drum has an unhandled destruction hierarchy".into());
            }
            let root = resource.parts.first().ok_or("empty oil drum collision")?;
            let xyz = |v: [i16; 3]| Vec3::new(v[2] as f32, v[1] as f32, v[0] as f32) * 0.001;
            if root.quaternion_i16 != [0, 0, 0, 32767]
                || root.translation_i16 != [0; 3]
                || root.half_extents_i16.iter().any(|v| *v <= 0)
            {
                return Err("unsupported oil drum root pose or bounds".into());
            }
            let boxes = if key == OIL_BARREL_COLLISION {
                if root.flags != 0x40
                    || root.child_count != 1
                    || root.child_link != 1
                    || resource.parts.len() != 2
                    || resource.parts[1].flags != 0x56
                {
                    return Err("unsupported oil barrel child layout".into());
                }
                immediate_child_boxes(&resource.parts, 0)?
            } else {
                // 672050 falls through to 66a890(root, child=false). This
                // resource's identity rotation and zero translation leave
                // its already body-centered point list unchanged.
                if root.flags != 0x56
                    || root.child_count != 0
                    || root.child_link != -1
                    || resource.parts.len() != 1
                {
                    return Err("unsupported rusty barrel root channels".into());
                }
                vec![BarrelCollisionBox {
                    source_index: 0,
                    local_center_native: Vec3::ZERO,
                    half_extents_native: Vec3::from_array(
                        root.half_extents_i16.map(|v| v as f32 * 0.001),
                    ),
                    rotation_native: Quat::IDENTITY,
                    world_enabled: true,
                    dynamic_enabled: true,
                    extra_geometry: true,
                }]
            };
            let ground_points_native =
                selected_ground_points(&resource.parts, &resource.tail, &boxes)?;
            generic_shapes.insert(
                key,
                (
                    xyz(root.half_extents_i16),
                    xyz(root.center_i16),
                    resource.file_offset,
                ),
            );
            compounds.insert(
                key,
                Arc::new(CompoundPropCollision {
                    boxes,
                    ground_points_native,
                }),
            );
        }
        let mut post_models = BTreeMap::new();
        let sign_template = Arc::clone(&barrels[&CHEVRON_SIGN_COLLISION]);
        for &(solid, collision) in crate::metal_posts::BINDINGS {
            let variants = resources
                .collisions
                .get(&collision)
                .ok_or("metal post collision absent")?;
            let Some(resource) = CollisionResource::selected(variants) else {
                return Err("ambiguous metal post collision".into());
            };
            let (half, center, compound) = ordinary_box_collision(resource)?;
            let root = &resource.parts[0];
            if let Some(compound) = compound {
                compounds.insert(collision, compound);
            }
            let mut body = barrel_profiles[&CHEVRON_SIGN_COLLISION].clone();
            body.kind = PropKind::PinnedMetalPost;
            body.model_name = "";
            body.collision_key = collision;
            body.collision_file_offset = root.source_offset;
            body.local_center = center;
            body.half_extents = half;
            let square = (half * 2.).powf(2.);
            let m = body.inertia_multiplier;
            body.local_inertia = Vec3::new(
                square.y + square.z,
                square.x + square.z,
                square.x + square.y,
            ) * (1. / 12.)
                * body.mass
                * 2.
                * Vec3::new(m.z, m.y, m.x);
            barrel_profiles.insert(collision, body);
            if resources.hierarchies.contains_key(&solid) {
                let program = crate::destruction::BarrelResources::from_bound_index(
                    &resources, &index, solid, collision,
                )?;
                for fragment in &program.fragments {
                    let part = &fragment.resource.collision;
                    if part.flags != 0x6e
                        || part.child_count != 0
                        || part.child_link != -1
                        || part.raw_byte_17 != 255
                        || part.half_extents_i16.iter().any(|n| *n <= 0)
                    {
                        return Err("unsupported metal post fragment collider".into());
                    }
                }
                post_models.insert((solid, collision), Arc::new(program));
                continue;
            }
            post_models.insert(
                (solid, collision),
                Arc::new(crate::destruction::BarrelResources {
                    source: sign_template.source.clone(),
                    solid_key: solid,
                    collision_key: collision,
                    hierarchy: None,
                    sequence_file_offset: sign_template.sequence_file_offset,
                    sequence_entries: sign_template.sequence_entries.clone(),
                    root_collision: root.clone(),
                    collision_parts: resource.parts.clone(),
                    collision_tail: resource.tail.clone(),
                    fragments: Vec::new(),
                }),
            );
        }
        // Other unpinned resources use exactly the same native traversal.
        // Register geometry independently; actual admission also requires a
        // supported attribute profile and a solid without a destruction hierarchy.
        let mut additional_boxes = BTreeMap::new();
        for (&collision, variants) in &resources.collisions {
            if generic_shapes.contains_key(&collision)
                || compounds.contains_key(&collision)
                || barrel_profiles.contains_key(&collision)
            {
                continue;
            }
            let Some(resource) = CollisionResource::selected(variants) else {
                continue;
            };
            // 672050 finds no admitted primitive for the condo gate. 6a6e30 builds
            // its fallback from the body bounds already floored to 25 mm by 688660.
            let planar_gate = collision == 0x5ebbfe60
                && resource.parts.first().is_some_and(|root| {
                    root.flags == 0x40 && root.half_extents_i16[0] == 0 && root.child_count == 2
                })
                && resource.parts.len() == 3
                && resource.parts[1..].iter().all(|child| child.flags == 0x6e);
            // Both suspended cables have a planar root and seven excluded
            // immediate children. The same native body-bounds fallback applies.
            let planar_cable = matches!(collision, 0x9c64013b | 0xdacd8a4e)
                && resource.parts.first().is_some_and(|r| {
                    r.flags == 0x40 && r.half_extents_i16[2] == 0 && r.child_count == 7
                })
                && resource.parts.len() == 8
                && resource.parts[1..].iter().all(|c| c.flags & 0x20 != 0);
            let shape = if planar_gate || planar_cable {
                box_collision(resource, true)
            } else {
                ordinary_box_collision(resource)
            };
            if let Ok((half, center, shape)) = shape {
                generic_shapes.insert(collision, (half, center, resource.file_offset));
                additional_boxes.insert(collision, shape);
            }
        }
        let mut impact_programs = BTreeMap::new();
        let mut impact_errors = BTreeMap::new();
        for &(attribute, solid, collision) in crate::thin_props::BINDINGS {
            let key = (attribute, solid, collision);
            let result = (|| -> Result<_> {
                let (sequence, _) = guarded_sources
                    .get(&attribute)
                    .ok_or("thin source behavior unresolved")?;
                if !generic_profiles.contains_key(&attribute)
                    || !generic_shapes.contains_key(&collision)
                {
                    return Err("thin source body or collision unresolved".into());
                }
                let count = match *sequence {
                    crate::thin_props::TREE_SEQUENCE | crate::thin_props::SHRUB_SEQUENCE => 12,
                    crate::thin_props::CABLE_SEQUENCE => 7,
                    crate::thin_props::HEAD_SEQUENCE => 3,
                    crate::thin_props::LIGHT_SEQUENCE => 13,
                    _ => return Err("invalid thin prop sequence".into()),
                };
                let program = crate::destruction::BarrelResources::from_index(
                    &resources, &index, solid, collision, attribute, *sequence, count,
                )?;
                for index in 0..program.fragments.len() {
                    crate::impact_fragments::collision(&program, index)?;
                }
                Ok(Arc::new(program))
            })();
            match result {
                Ok(program) => {
                    impact_programs.insert(key, program);
                }
                Err(error) => {
                    impact_errors.insert(key, error.to_string());
                }
            }
        }
        for &(attribute, solid, collision) in crate::wood_impact::BINDINGS {
            let sequence = crate::wood_impact::header(attribute).unwrap()[2];
            let action_count = crate::wood_impact::action_count(sequence).unwrap();
            let key = (attribute, solid, collision);
            let result = (|| -> Result<_> {
                if !generic_profiles.contains_key(&attribute)
                    || !generic_shapes.contains_key(&collision)
                {
                    return Err("wood impact source body or collision shape is unresolved".into());
                }
                let program = crate::destruction::BarrelResources::from_index(
                    &resources,
                    &index,
                    solid,
                    collision,
                    attribute,
                    sequence,
                    action_count,
                )?;
                if program.fragments.len() != crate::wood_impact::bound_fragments(collision)
                    || program
                        .fragments
                        .last()
                        .is_some_and(|f| f.resource.action_words[7] != 1)
                {
                    return Err("wood fragment or teardown binding differs".into());
                }
                for index in 0..program.fragments.len() {
                    crate::wood_impact::validate_child(&program, index, &resources)?;
                    crate::impact_fragments::collision(&program, index)?;
                }
                Ok(Arc::new(program))
            })();
            match result {
                Ok(program) => {
                    impact_programs.insert(key, program);
                }
                Err(error) => {
                    impact_errors.insert(key, error.to_string());
                }
            }
        }
        for (&(attribute, solid, collision), sequence, action_count) in
            crate::impact_fragments::BINDINGS
                .iter()
                .map(|b| (b, crate::impact_fragments::SEQUENCE, 13))
                .chain(
                    crate::impact_fragments::DETACH_BINDINGS
                        .iter()
                        .map(|b| (b, crate::impact_fragments::DETACH_SEQUENCE, 15)),
                )
        {
            let key = (attribute, solid, collision);
            let result = (|| -> Result<_> {
                if !generic_profiles.contains_key(&attribute)
                    || !generic_shapes.contains_key(&collision)
                {
                    return Err("impact source body or collider not recovered".into());
                }
                let program = crate::destruction::BarrelResources::from_index(
                    &resources,
                    &index,
                    solid,
                    collision,
                    attribute,
                    sequence,
                    action_count,
                )?;
                if program.fragments.is_empty()
                    || program
                        .fragments
                        .last()
                        .is_none_or(|f| f.resource.action_words[7] != 1)
                {
                    return Err("impact source teardown marker unbound".into());
                }
                for i in 0..program.fragments.len() {
                    crate::impact_fragments::collision(&program, i)?;
                }
                Ok(Arc::new(program))
            })();
            match result {
                Ok(program) => {
                    impact_programs.insert(key, program);
                }
                Err(error) => {
                    impact_errors.insert(key, error.to_string());
                }
            }
        }
        Ok(Self {
            handles,
            post_models,
            impact_programs,
            impact_errors,
            guarded_models,
            guarded_only_profiles,
            guarded_profile_errors,
            oil_controller_profiles,
            additional_boxes,
            hierarchy_solids: resources.hierarchies.keys().copied().collect(),
            archetypes,
            generic_profiles,
            generic_shapes,
            barrels,
            barrel_profiles,
            compounds,
            destruction: Arc::new(crate::destruction::StorefrontResources::from_index(
                track, &index,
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
        self.records_for_scenery(disk_section, bytes, base, &scenes)
    }

    fn placed_profile(
        &self,
        attribute: u32,
        collision: u32,
        half: Vec3,
        center: Vec3,
        at: usize,
    ) -> PropArchetype {
        let mut profile = self.generic_profiles[&attribute].clone();
        if attribute == STRIPED_DRUM_ATTRIBUTE {
            profile.model_name = oil_drum_model(collision).unwrap().1;
        }
        profile.collision_key = collision;
        profile.collision_file_offset = at;
        profile.half_extents = half;
        profile.local_center = center;
        let squared = (half * 2.) * (half * 2.);
        profile.local_inertia = Vec3::new(
            squared.y + squared.z,
            squared.x + squared.z,
            squared.x + squared.y,
        ) * (1. / 12.)
            * profile.mass
            * 2.
            * Vec3::new(
                profile.inertia_multiplier.z,
                profile.inertia_multiplier.y,
                profile.inertia_multiplier.x,
            );

        profile
    }

    // A subset of the same sidewalk solids occurs without a 34027 registration.
    // Reuse only exact, unambiguous model/solid bindings from registered copies.
    // Keep these host additions distinguishable from real offsets and handles.
    fn add_street_scenery(
        &self,
        disk_section: u32,
        scenes: &[scenery::Scenery],
        claimed: &std::collections::HashSet<(u32, usize)>,
        result: &mut Vec<OriginalProp>,
    ) {
        for scene in scenes {
            for (i, p) in scene.placements.iter().enumerate() {
                let model = &scene.models[p.model_index];
                let (attribute, collision) = match (model.keys[0], model.name.as_str()) {
                    (0x8a1e34f8, "XO_BusSignPostA_1b_00") => (0x014a1c7d, 0xf8f423b2),
                    (0x25dfb2ca, "XO_Dumpster_1b_00") => (0xb50963ea, 0xf52b1011),
                    (0x752b308e, "XO_FlatTire_1b_LR_00") => (0x89b6d9fa, 0xdeb5a220),
                    (0x6bb85cfd, "XO_LawnChairA_1b_CK_00") => (0xc6cecf83, 0x25496dc0),
                    (0xc58ec13f, "XO_ParkingMeter_1b_00") => (0xe01b8839, 0x72b5220a),
                    (0xe59e2929, "XO_PatioTableLB_1b_00") => (0xbeec7818, 0x82272e3b),
                    (0x64a734ff, "XO_PatioTable_1b_ARR_00") => (0xbeec7818, 0x8b282016),
                    (0x43eca41b, "XO_Popmachine_Rush_1b_0") => (0x13750f5f, 0x21f233e2),
                    (0x10e0247b, "XO_PortAPotty_1b_MS_00") => (0x61f84e5c, 0xddc80425),
                    (0xf4610ab0, "XO_SandwichBoardA_1b_00") => (0x9663ad06, 0x7d96bbdd),
                    (0x415b4771, "XO_SandwichBoardB_1b_00") => (0x9663ad06, 0x9688e411),
                    (0x3393b8e2, "XO_Sawhorse_1b_00") => (0x9663ad06, 0xd4a1f964),
                    (0xc886f0d0, "XO_SidewalkRailing_1b_0") => (0xf8d2d772, 0x06541c93),
                    (0x2100cbab, "XO_TrashCanA_1b_00") => (0x47cc52b6, 0xa170506d),
                    (0x62cbeb8a, "XO_TrashCan_1b_00") => (0x47cc52b6, 0xf8f2cdd5),
                    (0x8903845c, "XS_DoNotEnter_1b_00") => (0x014a1c7d, 0x0ea5e0d9),
                    (0x4d6814da, "XS_DoNotPass_1b_LZ_00") => (0x014a1c7d, 0x759e1fba),
                    (0x93f6ad76, "XS_MedianPoleGreen_1b_C") => (0x014a1c7d, 0x45452039),
                    (0xc64c3118, "XS_MedianPole_1b_00") => (0x014a1c7d, 0xb8fcc952),
                    (0xcfcb0a9d, "XS_MedianPole_1b_LZ_00") => (0x014a1c7d, 0x04138448),
                    (0x704ce833, "XS_Speed35_1b_00") => (0x014a1c7d, 0xc5c264c8),
                    (0x5c8ebd14, "XS_Speed45_1b_00") => (0x014a1c7d, 0xc5c264c8),
                    (0xc7ed6230, "XS_Speed50_1b_00") => (0x014a1c7d, 0x1c092f64),
                    (0x48d091f5, "XS_Speed55_1b_00") => (0x014a1c7d, 0x0ea5e0d9),
                    (0xb42f3711, "XS_Speed60_1b_00") => (0x014a1c7d, 0x0ea5e0d9),
                    (0x921f9cb2, "XS_StopSignA_1b_00") => (0x014a1c7d, 0x489bc09d),
                    (0xdf19d973, "XS_StopSignB_1b_00") => (0x014a1c7d, 0xf20f14c4),
                    (0x632a1b92, "XS_WarnDeer_1b_00") => (0x014a1c7d, 0xc8f94d11),
                    (0x1b631187, "XS_WarnGradCurveR_1b_00") => (0x014a1c7d, 0xc8f94d11),
                    (0x1cf015ae, "XS_WarnTrucks_1b_00") => (0x014a1c7d, 0xc8f94d11),
                    (0xebecb228, "XS_WeightLimit16_1b_00") => (0x014a1c7d, 0xc5c264c8),
                    (0xc3b65e31, "XS_Yeild_1b_00") => (0x014a1c7d, 0xbf7c9cd5),
                    (0x3d6601b2, "XO_BikeRack_1b_00") => (0xf8d2d772, 0xd1e5167e),
                    (0xc0141071, "XO_Bike_1b_00") => (0x163ef67f, 0x86c3093d),
                    (0xaf73e9fb, "XO_BusShelterD_1b_00") => (0xe92cf739, 0xe0af64a7),
                    (0x55356007, "XO_CampusChair01_1b_00") => (0xbe35a64a, 0x4b18f131),
                    (0x6f543fc9, "XO_GarbageBagA_1a_00") => (0xd96c718e, 0xe53d9ab1),
                    (0x47f5d7a1, "XO_GarbageBagB_1a_MK_00") => (0xd96c718e, 0x1c45ee5f),
                    (0x89052659, "XO_GarbageBinA_1b_00") => (0xb50963ea, 0x7d6ead3c),
                    (0xd5ff631a, "XO_GarbageBinB_1b_00") => (0xb50963ea, 0xf4f4d3bb),
                    (0x22f99fdb, "XO_GarbageBinC_1b_00") => (0xb50963ea, 0x222b4d8a),
                    (0xfec979e0, "XO_GarbageBinGreen_1b_M") => (0x4617c838, 0x49128d90),
                    (0x9f8ce645, "XO_ParkBenchA_1b_00") => (0xd7115df4, 0xcc1d9870),
                    (0xc434de72, "XO_PhoneB_1b_00") => (0xa98d0cb7, 0x8a06adbc),
                    (0xffb53e21, "XO_PicnicTableA_1b_BK_0") => (0x08758c56, 0x66dd6b9c),
                    _ => continue,
                };
                if i > u16::MAX as usize
                    || claimed.contains(&(scene.section_id, i))
                    || !scenery::placement_visible_in_view(p.flags, 0x12)
                {
                    continue;
                }
                let binding = (attribute, model.keys[0], collision);
                if self.impact_errors.contains_key(&binding) {
                    continue;
                }
                let profile = if let Some(profile) = self.barrel_profiles.get(&collision) {
                    profile.clone()
                } else {
                    let Some(&(half, center, at)) = self.generic_shapes.get(&collision) else {
                        continue;
                    };
                    if !self.generic_profiles.contains_key(&attribute) {
                        continue;
                    }
                    self.placed_profile(attribute, collision, half, center, at)
                };
                if !profile.local_inertia.is_finite() || profile.local_inertia.min_element() <= 0. {
                    continue;
                }
                if profile.kind == PropKind::PinnedMetalPost
                    && !self.post_models.contains_key(&(model.keys[0], collision))
                {
                    continue;
                }
                let basis = Mat3::from_cols(Vec3::X, -Vec3::Z, Vec3::Y);
                let draw = basis
                    * Mat3::from_cols_array(&p.matrix.map(|v| v as f32 / 8192.))
                    * basis.transpose();
                let Some((rotation, delta)) = scaled_draw_pose(draw, profile.local_center) else {
                    continue;
                };
                let [x, y, z] = p.translation;
                let scale = Vec3::new(
                    draw.x_axis.length(),
                    draw.y_axis.length(),
                    draw.z_axis.length(),
                );
                let scaled = (scale - Vec3::ONE).abs().max_element() > 0.001;
                let identity = NativePropIdentity {
                    disk_section,
                    scene_id: scene.section_id,
                    placement_index: i,
                    registration_offset: SCENERY_BODY_ID | (scene.source_offset << 16) | i,
                    registration_index: usize::MAX,
                    scenery_handle: u32::MAX,
                };
                result.push(OriginalProp {
                    identity,
                    kind: profile.kind,
                    model_name: model.name.clone(),
                    solid_keys: model.keys,
                    collision_key: collision,
                    attribute_key: attribute,
                    original_pose: Mat4::from_rotation_translation(rotation, Vec3::new(x, z, -y)),
                    visual_scale: scale,
                    placement_center_delta: if scaled { delta } else { Vec3::ZERO },
                    half_extents: profile.half_extents,
                    local_center: profile.local_center,
                    mass: profile.mass,
                    gravity_y: profile.gravity_y,
                    vehicle_unaffected: profile.vehicle_unaffected,
                    explosion_force_scale: profile.explosion_force_scale,
                    is_wooshable: profile.is_wooshable,
                    local_inertia: profile.local_inertia,
                    effect_references: profile.effect_references,
                    flags: 0,
                    destruction: None,
                    barrel: self
                        .barrels
                        .get(&collision)
                        .or_else(|| self.post_models.get(&(model.keys[0], collision)))
                        .or_else(|| self.impact_programs.get(&binding))
                        .cloned(),
                    compound: self
                        .compounds
                        .get(&collision)
                        .cloned()
                        .or_else(|| self.additional_boxes.get(&collision).cloned().flatten()),
                    guarded_release: self.guarded_models.get(&binding).copied(),
                });
            }
        }
    }

    pub(crate) fn records_for_scenery(
        &self,
        disk_section: u32,
        bytes: &[u8],
        base: usize,
        scenes: &[scenery::Scenery],
    ) -> Result<PropSector> {
        let mut result = Vec::new();
        let mut diagnostics = Vec::new();
        let mut claimed = std::collections::HashSet::new();
        for group in props::parse(bytes, base)? {
            if group.relocation_marker != 0 {
                return Err("runtime-relocated prop asset unsupported".into());
            }
            for record in group.records {
                if let Some(h) = self.handles.get(record.scenery_handle as usize) {
                    claimed.insert((h.scene_id as u32, h.placement_index as usize));
                }
                if let Some(reason) = self.guarded_profile_errors.get(&record.attribute_key) {
                    diagnostics.push(format!("unsupported movable body profile: registration={} attribute={:08x}: {reason}", record.source_offset, record.attribute_key));
                    continue;
                }
                let chevron = record.attribute_key == CHEVRON_SIGN_ATTRIBUTE
                    && record.collision_key == CHEVRON_SIGN_COLLISION;
                let street = self.barrels.get(&record.collision_key).is_some_and(|r| {
                    r.source.key == record.attribute_key
                        && crate::impact_fragments::street_actions(r.source.sequence_key).is_some()
                });
                let coin = self.barrels.get(&record.collision_key).is_some_and(|r| {
                    r.source.key == record.attribute_key
                        && crate::destruction::uses_coin_release(r.source.key)
                });
                let glass = record.attribute_key == crate::destruction::GLASS_ATTRIBUTE
                    && self
                        .barrel_profiles
                        .get(&record.collision_key)
                        .is_some_and(|p| p.kind == PropKind::BreakableGlass);
                let post = record.attribute_key == CHEVRON_SIGN_ATTRIBUTE
                    && self
                        .barrel_profiles
                        .get(&record.collision_key)
                        .is_some_and(|p| p.kind == PropKind::PinnedMetalPost);
                if record.attribute_key == STRIPED_DRUM_ATTRIBUTE
                    && oil_drum_model(record.collision_key).is_none()
                {
                    continue;
                }
                if record.attribute_key != CONE_ATTRIBUTE_KEY
                    && record.attribute_key != BARREL_ATTRIBUTE_KEY
                    && !coin
                    && !street
                    && !glass
                    && !chevron
                    && !post
                    && !self.generic_profiles.contains_key(&record.attribute_key)
                {
                    continue;
                }
                if record.flags & 0x40000 != 0 {
                    diagnostics.push(format!(
                        "prop registration {} retained outside ordinary-load mask 0x40000",
                        record.source_offset
                    ));
                    continue;
                }
                if self.compounds.contains_key(&record.collision_key)
                    && record.attribute_key != TIRE_ATTRIBUTE_KEY
                    && !(record.attribute_key == STRIPED_DRUM_ATTRIBUTE
                        && oil_drum_model(record.collision_key).is_some())
                    && !coin
                    && !street
                    && !glass
                    && !chevron
                    && !post
                {
                    diagnostics.push(format!("unsupported compound attribute/collision pair: attribute={:08x} collision={:08x}", record.attribute_key, record.collision_key));
                    continue;
                }
                let generic;
                let archetype = if record.attribute_key == CONE_ATTRIBUTE_KEY {
                    self.archetypes
                        .get(&record.collision_key)
                        .ok_or("cone attribute references unsupported collision resource")?
                } else if record.attribute_key == BARREL_ATTRIBUTE_KEY
                    || coin
                    || street
                    || glass
                    || chevron
                    || post
                {
                    let Some(profile) = self.barrel_profiles.get(&record.collision_key) else {
                        diagnostics.push(format!(
                            "unsupported barrel collision {:08x} at {}",
                            record.collision_key, record.source_offset
                        ));
                        continue;
                    };
                    profile
                } else {
                    let Some(&(half, center, at)) = self.generic_shapes.get(&record.collision_key)
                    else {
                        diagnostics.push(format!("unsupported generic collision: attribute={:08x} collision={:08x} registration={}", record.attribute_key, record.collision_key, record.source_offset));
                        continue;
                    };
                    let profile = self.placed_profile(
                        record.attribute_key,
                        record.collision_key,
                        half,
                        center,
                        at,
                    );
                    if !profile.local_inertia.is_finite()
                        || profile.local_inertia.min_element() <= 0.
                    {
                        diagnostics.push(format!(
                            "unsupported generic inertia product: registration={}",
                            record.source_offset
                        ));
                        continue;
                    }
                    generic = profile;
                    &generic
                };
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
                let binding = (record.attribute_key, model.keys[0], record.collision_key);
                if archetype.kind == PropKind::FixedPropaneBase
                    && binding != (0xfcfb2505, 0x65570cef, 0xea742239)
                {
                    continue;
                }
                if let Some(reason) = self.impact_errors.get(&binding) {
                    diagnostics.push(format!(
                        "unsupported impact fragment: registration={}: {reason}",
                        record.source_offset
                    ));
                    continue;
                }
                if (glass || coin || street)
                    && self.barrels[&record.collision_key].solid_key != model.keys[0]
                {
                    return Err("scripted registration solid mismatch".into());
                }
                let impact_program = self.impact_programs.get(&binding);
                let additional_box = self.additional_boxes.get(&record.collision_key);
                let guarded_release = self
                    .guarded_models
                    .get(&(record.attribute_key, model.keys[0], record.collision_key))
                    .copied();
                if !coin
                    && impact_program.is_none()
                    && guarded_release.is_none()
                    && self.guarded_only_profiles.contains(&record.attribute_key)
                {
                    continue;
                }
                if !coin
                    && impact_program.is_none()
                    && guarded_release.is_none()
                    && (additional_box.is_some()
                        || self.oil_controller_profiles.contains(&record.attribute_key))
                    && self.hierarchy_solids.contains(&model.keys[0])
                {
                    diagnostics.push(format!(
                        "unresolved movable hierarchy: registration={}",
                        record.source_offset
                    ));
                    continue;
                }
                let post_resource = self.post_models.get(&(model.keys[0], record.collision_key));
                if post && post_resource.is_none() {
                    continue;
                }
                if record.attribute_key == STRIPED_DRUM_ATTRIBUTE
                    && model.keys[0] != oil_drum_model(record.collision_key).unwrap().0
                {
                    continue;
                }
                if (!archetype.model_name.is_empty() && model.name != archetype.model_name)
                    || handle.flags & 0x10 != 0
                {
                    if post || archetype.kind == PropKind::GenericMovable {
                        diagnostics.push(format!(
                            "unsupported hidden generic prop: registration={}",
                            record.source_offset
                        ));
                        continue;
                    }
                    return Err("unsupported hidden or mismatched original prop archetype".into());
                }
                let p = placement.translation;
                let physics_position = Vec3::new(-p[1], p[2], p[0]);
                if physics_position.distance(Vec3::from_array(record.position)) > 0.001 {
                    if post || archetype.kind == PropKind::GenericMovable {
                        diagnostics.push(format!(
                            "unsupported generic position mismatch: registration={}",
                            record.source_offset
                        ));
                        continue;
                    }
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
                let scaled = (lengths - Vec3::ONE).abs().max_element() > 0.001;
                let (rotation, placement_center_delta) = if scaled {
                    let Some(pose) = scaled_body_pose(record.rotation, archetype.local_center)
                        .or_else(|| scaled_draw_pose(render_rotation, archetype.local_center))
                    else {
                        diagnostics.push(format!(
                            "unsupported prop scale: disk={disk_section} scene={} instance={} attribute={:08x} row=0x{:x} scale={lengths:?}; native promoted matrix exceeds rigid solver tolerance",
                            scene.section_id, handle.placement_index, record.attribute_key, record.source_offset
                        ));
                        continue;
                    };
                    let (rotation, relative_center) = pose;
                    let pivot_difference = Vec3::from_array(record.position) - physics_position;
                    let pivot_difference =
                        Vec3::new(pivot_difference.z, pivot_difference.y, pivot_difference.x);
                    (
                        rotation,
                        relative_center + rotation.conjugate() * pivot_difference,
                    )
                } else {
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
                        if post || archetype.kind == PropKind::GenericMovable {
                            diagnostics.push(format!(
                                "unsupported generic shear/reflection: registration={}",
                                record.source_offset
                            ));
                            continue;
                        }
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
                        if post || archetype.kind == PropKind::GenericMovable {
                            diagnostics.push(format!(
                            "unsupported generic native/scenery rotation mismatch: registration={}",
                            record.source_offset
                        ));
                            continue;
                        }
                        return Err(format!(
                        "prop native/scenery rotation mismatch: disk={disk_section} scene={} instance={} native={native_rotation:?} scenery={rotation:?}",
                        scene.section_id, handle.placement_index
                    ).into());
                    }
                    (rotation, Vec3::ZERO)
                };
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
                    guarded_release,
                    destruction: None,
                    barrel: self
                        .barrels
                        .get(&record.collision_key)
                        .filter(|_| {
                            record.attribute_key == BARREL_ATTRIBUTE_KEY
                                || street
                                || coin
                                || glass
                                || chevron
                        })
                        .or(post_resource.filter(|_| post))
                        .or(impact_program)
                        .cloned(),
                    compound: self
                        .compounds
                        .get(&record.collision_key)
                        .cloned()
                        .or_else(|| additional_box.cloned().flatten()),
                    identity,
                    kind: archetype.kind,
                    model_name: model.name.clone(),
                    solid_keys: model.keys,
                    collision_key: record.collision_key,
                    attribute_key: record.attribute_key,
                    original_pose,
                    half_extents: archetype.half_extents,
                    local_center: archetype.local_center,
                    placement_center_delta,
                    mass: archetype.mass,
                    vehicle_unaffected: archetype.vehicle_unaffected,
                    explosion_force_scale: archetype.explosion_force_scale,
                    is_wooshable: archetype.is_wooshable,
                    gravity_y: archetype.gravity_y,
                    local_inertia: archetype.local_inertia,
                    visual_scale: lengths,
                    flags: record.flags,
                    effect_references: archetype.effect_references.clone(),
                });
            }
        }
        self.add_street_scenery(disk_section, scenes, &claimed, &mut result);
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
                guarded_release: None,
                destruction: Some(Arc::clone(resource)),
                barrel: None,
                compound: None,
                identity: placement.identity,
                kind: PropKind::StorefrontWindow,
                model_name: placement.model_name,
                solid_keys: placement.solid_keys,
                collision_key: placement.registration.collision_key,
                attribute_key: placement.registration.attribute_key,
                original_pose: placement.original_pose,
                half_extents: half,
                local_center: Vec3::new(center[2], center[1], center[0]),
                placement_center_delta: Vec3::ZERO,
                mass: resource.source.mass,
                vehicle_unaffected: resource.source.vehicle_unaffected,
                explosion_force_scale: resource.source.explosion_force_scale,
                is_wooshable: resource.source.raw_layout_bool_1d,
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
    fn scaled_draw_pose_preserves_center_and_rejects_invalid_frames() {
        let center = Vec3::new(0.25, 0.8, -0.5);
        let axes = Mat3::from_rotation_y(1.2);
        let scale = Mat3::from_diagonal(Vec3::new(1.1, 0.93, 1.05));
        for draw in [scale * axes, axes * scale] {
            let (rotation, delta) = scaled_draw_pose(draw, center).unwrap();
            assert!(Mat3::from_quat(rotation).abs_diff_eq(axes, 1e-5));
            assert!((rotation * (center + delta)).abs_diff_eq(draw * center, 1e-5));
        }
        for draw in [Mat3::ZERO, -axes, Mat3::NAN] {
            assert!(scaled_draw_pose(draw, center).is_none());
        }
    }
    #[test]
    fn scaled_registration_uses_native_physical_matrix_independently_of_draw_scale() {
        let center = Vec3::new(0.125, -0.25, 0.75);
        // A nonunit scalar with a zero vector is exactly identity under 5ca910.
        assert_eq!(
            scaled_body_pose([0., 0., 0., 1.2], center),
            Some((Quat::IDENTITY, Vec3::ZERO))
        );
        // The trace-negative path selects each dominant axis in native coordinates.
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            let (orientation, delta) =
                scaled_body_pose(axis.extend(0.).to_array(), center).unwrap();
            let expected = Quat::from_xyzw(-axis.z, -axis.y, -axis.x, 0.);
            assert!(expected.dot(orientation).abs() > 0.99999);
            assert!(delta.abs_diff_eq(Vec3::ZERO, 1e-6));
        }
        assert!(scaled_body_pose([0., 1.1, 0., 0.5], center).is_none());
    }
    #[test]
    fn barrel_marker_children_do_not_become_intact_colliders() {
        let mut root = [0; 48];
        root[6..8].copy_from_slice(&32767_i16.to_le_bytes());
        root[14..16].copy_from_slice(&0x40_u16.to_le_bytes());
        root[22] = 1;
        root[30..32].copy_from_slice(&1_i16.to_le_bytes());
        for at in [16, 18, 20] {
            root[at..at + 2].copy_from_slice(&600_i16.to_le_bytes());
        }
        let mut marker = root;
        marker[14..16].copy_from_slice(&0x60_u16.to_le_bytes());
        marker[22] = 0;
        marker[30..32].copy_from_slice(&(-1_i16).to_le_bytes());
        let mut parts = vec![
            crate::destruction::collision_part(&root, 0).unwrap(),
            crate::destruction::collision_part(&marker, 48).unwrap(),
        ];
        assert!(barrel_fallback_bounds(&parts).is_ok());
        // An actually admitted child changes native control flow; reject it,
        // rather than quietly retaining the previously selected bounds box.
        parts[1].flags = 0x44;
        assert!(barrel_fallback_bounds(&parts).is_err());
        parts[1].flags = 0x60;
        parts[0].child_link = 2;
        assert!(barrel_fallback_bounds(&parts).is_err());
    }

    #[test]
    #[ignore = "requires original installation via NFS_MW_ROOT"]
    fn barrel_fragment_channels_are_selected_from_immediate_children() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let resources = crate::prop_resources::PropResources::from_track(&track).unwrap();
        let parts = &resources.collisions[&0xd52d_2ff3][0].parts;
        let body = barrel_fragment_boxes(parts, 0x863c_2522).unwrap();
        assert_eq!(
            body.iter().map(|p| p.source_index).collect::<Vec<_>>(),
            [4, 5, 6]
        );
        assert_eq!(body.iter().filter(|p| p.dynamic_enabled).count(), 3);
        assert_eq!(body.iter().filter(|p| p.world_enabled).count(), 1);
        assert_eq!(body.iter().filter(|p| p.extra_geometry).count(), 1);
        assert!((body[1].rotation_native.y.abs() - 0.5_f32.sqrt()).abs() < 0.0001);
        let lid = barrel_fragment_boxes(parts, 0x8395_a1c1).unwrap();
        assert_eq!(
            lid.iter().map(|p| p.source_index).collect::<Vec<_>>(),
            [7, 8]
        );
        assert_eq!(lid.iter().filter(|p| p.dynamic_enabled).count(), 1);
        assert_eq!(lid.iter().filter(|p| p.world_enabled).count(), 1);
        assert!((lid[0].local_center_native.y + 0.055).abs() < 0.0001);
        assert!(barrel_fragment_boxes(parts, 0xcb4c_faf6).is_err());
        let mut invalid = parts.clone();
        invalid[4].flags = 0x84;
        assert!(barrel_fragment_boxes(&invalid, 0x863c_2522).is_err());
        let attributes = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
        let mut crash = crate::destruction::BarrelResources::from_sources(
            &track,
            &attributes,
            0xf56f_2900,
            0xd52d_2ff3,
        )
        .unwrap();
        let body_points = barrel_fragment_ground_points(&crash, 0x863c_2522).unwrap();
        let lid_points = barrel_fragment_ground_points(&crash, 0x8395_a1c1).unwrap();
        assert_eq!(body_points.len(), 13);
        assert_eq!(lid_points.len(), 7);
        assert!(body_points[0].y < -0.8);
        assert!(lid_points[0].y < -0.19 && lid_points[0].y > -0.20);
        crash.collision_parts[6].raw_byte_17 = 2;
        assert!(barrel_fragment_ground_points(&crash, 0x863c_2522).is_err());
        crash.collision_parts[6].raw_byte_17 = 0;
        crash.collision_tail.truncate(20);
        assert!(barrel_fragment_ground_points(&crash, 0x863c_2522).is_err());
    }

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
        row[18..20].copy_from_slice(&3000_i16.to_le_bytes());
        assert!(box_record(&row).is_err());
        assert!(box_record_with_limit(&row, f32::from(i16::MAX) * 0.001).is_ok());
        row[22] = 1;
        assert!(box_record_with_limit(&row, f32::from(i16::MAX) * 0.001).is_err());
        assert!(box_record(&row).is_err());
    }

    #[test]
    #[ignore = "requires original installation via NFS_MW_ROOT"]
    fn tire_pile_uses_four_filtered_children_and_32_terrain_probes() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let mut resources = crate::prop_resources::PropResources::from_track(&track).unwrap();
        let resource = &mut resources
            .collisions
            .get_mut(&TIRE_PILE_COLLISION_KEY)
            .unwrap()[0];
        let (half, center, compound) = tire_pile_collision(resource).unwrap();
        assert!((half - Vec3::new(0.362, 0.515, 0.489)).abs().max_element() < 1e-6);
        assert!((center - Vec3::new(0.181, 0.515, 0.)).abs().max_element() < 1e-6);
        assert_eq!(
            compound
                .boxes
                .iter()
                .map(|b| b.source_index)
                .collect::<Vec<_>>(),
            [2, 3, 5, 6]
        );
        assert!(compound
            .boxes
            .iter()
            .all(|b| b.world_enabled && b.dynamic_enabled));
        assert_eq!(compound.ground_points_native.len(), 32);
        resource.parts[1].flags = 0x4e;
        assert!(tire_pile_collision(resource).is_err());
        resource.parts[1].flags = 0x6e;
        resource.parts[2].raw_byte_17 = 3;
        assert!(tire_pile_collision(resource).is_err());
        resource.parts[2].raw_byte_17 = 0;
        resource.tail.truncate(20);
        assert!(tire_pile_collision(resource).is_err());
    }

    #[test]
    #[ignore = "requires original installation via NFS_MW_ROOT"]
    fn original_catalog_census_and_scaled_registrations() {
        use std::io::{Read, Seek, SeekFrom};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let attributes = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
        let catalog = PropCatalog::from_sources(&track, &attributes).unwrap();
        // Parked car bodies and their self-typed debris link to a different body spec.
        let (parked_spec, _) =
            crate::attribute_layout::record_layout(&attributes, 0x4def9a87, 0x7c90bb38, 0x101)
                .unwrap();
        assert_eq!(scalar(parked_spec, 0xf0).unwrap(), -20.);
        assert_eq!(scalar(parked_spec, 0x40).unwrap(), 0.2);
        assert_eq!(scalar(parked_spec, 0xe8).unwrap(), 0.5);
        assert!(!catalog.generic_profiles.contains_key(&0x90c07483));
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
            (cone_offset + 0x1d, vec![2]),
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
        let mut scaled = BTreeMap::<String, usize>::new();
        let mut windows = 0;
        let mut cones = 0;
        let mut generic = 0;
        let mut fixed_bases = 0;
        let mut compounds = 0;
        let mut barrels = 0;
        let mut chevrons = 0;
        let mut striped_drums = 0;
        let mut oil_drums = [0; 2];
        let mut metal_posts = 0;
        let mut glass_placements = 0;
        let mut coin_placements = 0;
        let mut wood_placements = 0;
        let mut wood_fragments = BTreeMap::new();
        let mut street = BTreeMap::new();
        let mut impact_placements = 0;
        let mut thin_placements = BTreeMap::<u32, usize>::new();
        let mut no_driveby_guarded = BTreeMap::<u32, usize>::new();
        for section in directory {
            stream
                .seek(SeekFrom::Start(section.stream_offset as u64))
                .unwrap();
            let mut bytes = vec![0; section.stream_bytes];
            stream.read_exact(&mut bytes).unwrap();
            let batch = catalog
                .sector_records_with_diagnostics(section.id, &bytes, section.stream_offset)
                .unwrap();
            total += batch
                .props
                .iter()
                .filter(|p| p.identity.registration_offset & SCENERY_BODY_ID == 0)
                .count();
            diagnostics += batch
                .diagnostics
                .iter()
                .filter(|d| {
                    d.starts_with("unsupported prop scale") && d.contains("attribute=390ca828")
                })
                .count();
            for prop in batch.props {
                if prop.identity.registration_offset & SCENERY_BODY_ID != 0 {
                    continue;
                }
                assert!(prop.original_pose.is_finite());
                if let Some(threshold) = prop.guarded_release.filter(|_| !prop.is_wooshable) {
                    assert_eq!(threshold, 1.);
                    assert_eq!(prop.mass, 100.);
                    assert!(prop.vehicle_unaffected);
                    *no_driveby_guarded.entry(prop.collision_key).or_default() += 1;
                }
                if let Some(program) = prop
                    .barrel
                    .as_ref()
                    .filter(|p| crate::thin_props::is_sequence(p.source.sequence_key))
                {
                    assert_eq!(program.solid_key, prop.solid_keys[0]);
                    assert_eq!(program.collision_key, prop.collision_key);
                    assert!(
                        prop.placed_center().is_finite() && prop.local_inertia.min_element() > 0.
                    );
                    *thin_placements.entry(prop.collision_key).or_default() += 1;
                    continue;
                }
                if (prop.visual_scale - Vec3::ONE).abs().max_element() > 0.001 {
                    *scaled.entry(prop.model_name.clone()).or_default() += 1;
                    assert!(prop.placed_center().is_finite());
                    assert!((prop.original_pose.determinant() - 1.).abs() < 0.001);
                } else {
                    assert_eq!(prop.placement_center_delta, Vec3::ZERO);
                }
                assert!(prop.local_inertia.min_element() > 0.);
                if let Some(program) = prop
                    .barrel
                    .as_ref()
                    .filter(|r| crate::wood_impact::action_count(r.source.sequence_key).is_some())
                {
                    assert_eq!(
                        program.fragments.len(),
                        crate::wood_impact::bound_fragments(prop.collision_key)
                    );
                    if !program.fragments.is_empty() {
                        *wood_fragments.entry(prop.collision_key).or_insert(0usize) += 1;
                    }
                    assert_eq!(
                        program.source.contact_release,
                        if program.source.key == 0xe5dfe1af {
                            500.
                        } else {
                            0.
                        }
                    );
                    assert_eq!(program.source.mass, prop.mass);
                    assert!(prop.vehicle_unaffected);
                    let full_squared = (prop.half_extents * 2.).powf(2.);
                    let [x, y, z] = program.source.inertia_multiplier.to_array();
                    let expected = Vec3::new(
                        full_squared.y + full_squared.z,
                        full_squared.x + full_squared.z,
                        full_squared.x + full_squared.y,
                    ) * (1. / 12.)
                        * prop.mass
                        * 2.
                        * Vec3::new(z, y, x);
                    assert!(prop.local_inertia.abs_diff_eq(expected, 1e-3));
                    wood_placements += usize::from(program.fragments.is_empty());
                    continue;
                }
                if prop.kind == PropKind::CoinRelease {
                    let program = prop.barrel.as_ref().unwrap();
                    assert!(program.fragments.is_empty());
                    assert_eq!(program.source.key, prop.attribute_key);
                    coin_placements += 1;
                    continue;
                }
                if prop.kind == PropKind::BreakableGlass {
                    let program = prop.barrel.as_ref().unwrap();
                    assert_eq!(program.source.sequence_key, 0xd6e6c98f);
                    assert!(program
                        .fragments
                        .iter()
                        .all(|f| f.profile.key == 0xfe7c4618));
                    assert_eq!(program.source.contact_release, 150.);
                    glass_placements += 1;
                    continue;
                }
                if let Some(program) = prop
                    .barrel
                    .as_ref()
                    .filter(|r| crate::impact_fragments::uses_bound_fragments(r))
                {
                    assert!(!program.fragments.is_empty());
                    assert_eq!(program.solid_key, prop.solid_keys[0]);
                    if crate::impact_fragments::street_actions(program.source.sequence_key)
                        .is_some()
                    {
                        assert_eq!(program.fragments.len(), 6);
                        assert!(prop.vehicle_unaffected);
                        assert_eq!(
                            (prop.mass, program.source.contact_release),
                            if program.source.sequence_key == crate::impact_fragments::SHELTER {
                                (100., 0.)
                            } else {
                                (500., 20000.)
                            }
                        );
                        *street.entry(prop.collision_key).or_insert(0usize) += 1;
                    }
                    impact_placements += 1;
                    continue;
                }
                if prop.kind == PropKind::PinnedMetalPost {
                    metal_posts += 1;
                    let sequence = prop.barrel.as_ref().unwrap();
                    assert_eq!(sequence.source.sequence_key, 0x55333229);
                    assert_eq!(sequence.solid_key, prop.solid_keys[0]);
                    assert_eq!(sequence.source.contact_release, 1.);
                    let expected = match sequence.solid_key {
                        0x1127cbca => 2,
                        0xc3b65e31 => 1,
                        _ => 0,
                    };
                    assert_eq!(sequence.fragments.len(), expected);
                    continue;
                }
                if prop.kind == PropKind::ChevronSign {
                    chevrons += 1;
                    assert_eq!(prop.solid_keys[0], CHEVRON_SIGN_SOLID);
                    assert_eq!(prop.mass, 250.);
                    assert_eq!(prop.compound.as_ref().unwrap().boxes.len(), 1);
                    let detach = prop.barrel.as_ref().unwrap();
                    assert_eq!(detach.source.contact_release, 1.);
                    assert_eq!(detach.fragments.len(), 3);
                    continue;
                }
                if prop.collision_key == STRIPED_DRUM_COLLISION {
                    striped_drums += 1;
                    assert_eq!(prop.solid_keys[0], STRIPED_DRUM_SOLID);
                    assert_eq!(prop.mass, 100.);
                    assert!(prop.vehicle_unaffected);
                    assert!(prop.barrel.is_none() && prop.compound.is_none());
                    continue;
                }
                if matches!(
                    prop.collision_key,
                    OIL_BARREL_COLLISION | RUSTY_BARREL_COLLISION
                ) {
                    let rusty = prop.collision_key == RUSTY_BARREL_COLLISION;
                    oil_drums[usize::from(rusty)] += 1;
                    let compound = prop.compound.as_ref().unwrap();
                    assert_eq!(compound.boxes.len(), 1);
                    assert_eq!(
                        compound.ground_points_native.len(),
                        if rusty { 16 } else { 12 }
                    );
                    assert_eq!(prop.mass, 100.);
                    assert!(prop.vehicle_unaffected && prop.barrel.is_none());
                    continue;
                }
                if let Some(compound) = prop
                    .compound
                    .as_ref()
                    .filter(|_| prop.collision_key == TIRE_PILE_COLLISION_KEY)
                {
                    compounds += 1;
                    assert_eq!(prop.attribute_key, TIRE_ATTRIBUTE_KEY);
                    assert_eq!(prop.collision_key, TIRE_PILE_COLLISION_KEY);
                    assert_eq!(compound.boxes.len(), 4);
                    assert_eq!(compound.ground_points_native.len(), 32);
                    assert!(prop.barrel.is_none() && prop.destruction.is_none());
                    assert!(prop.vehicle_unaffected);
                    assert_eq!(prop.mass, 100.);
                }
                if prop.destruction.is_some() {
                    windows += 1;
                    assert_eq!(prop.effect_references.len(), 4);
                    assert!(!prop.vehicle_unaffected);
                } else if let Some(barrel) = &prop.barrel {
                    barrels += 1;
                    assert_eq!(prop.kind, PropKind::WaterCrashBarrel);
                    assert_eq!(prop.mass, 700.);
                    assert_eq!(barrel.source.contact_release, 10000.);
                    assert!(prop.vehicle_unaffected);
                    let expected = if prop.collision_key == 0xaf11_a480 {
                        0
                    } else {
                        2
                    };
                    assert_eq!(barrel.fragments.len(), expected);
                } else if prop.kind == PropKind::FixedPropaneBase {
                    fixed_bases += 1;
                    assert_eq!(
                        (prop.solid_keys[0], prop.collision_key, prop.mass),
                        (0x65570cef, 0xea742239, 500.)
                    );
                } else if prop.attribute_key == CONE_ATTRIBUTE_KEY {
                    cones += 1;
                    assert_eq!(prop.effect_references.len(), 3);
                    assert!(prop.vehicle_unaffected);
                } else {
                    generic += 1;
                    assert_eq!(prop.kind, PropKind::GenericMovable);
                    assert_eq!(
                        prop.vehicle_unaffected,
                        !matches!(prop.attribute_key, 0x1375_0f5f | 0xb509_63ea)
                    );
                    assert!(prop.mass > 0.);
                }
            }
        }
        let expected_scaled = [
            ("XO_BwBinoculars_1b_00", 2),
            ("XO_CampusChair01_1b_00", 41),
            ("XO_GarbageBagA_1a_00", 12),
            ("XO_GarbageBinA_1b_00", 2),
            ("XO_ParkBenchA_1b_00", 24),
            ("XO_ParkingArm_1b_LR_00", 4),
            ("XO_PatioTableLB_1b_00", 4),
            ("XO_PicnicTableA_1b_BK_0", 7),
            ("XO_RWPilonA_1b_00", 10),
            ("XO_RoadsignA_1b_00", 1),
            ("XO_Speakerbox_1b_00", 15),
            ("XS_ChevrCnrA_1_00", 8),
            ("XS_MedianPole_1b_00", 12),
            ("XS_MedianPole_1b_LZ_00", 7),
            ("XS_OrangeBumper_1b_00", 3),
            ("XS_StopSignB_1b_00", 2),
            ("XT_PlanterRoundPalm_1b_", 16),
            ("XW_OilLinkGateA_1b_BK_0", 5),
            ("XW_PrisonWallC_1a_00", 2),
            ("XW_PrisonWallS_1a_00", 2),
        ];
        assert_eq!(
            scaled,
            expected_scaled
                .into_iter()
                .map(|(name, count)| (name.to_owned(), count))
                .collect()
        );
        assert_eq!(
            no_driveby_guarded,
            BTreeMap::from([
                (0x8e73f29b, 17),
                (0x0ca673c9, 39),
                (0x7334af6e, 34),
                (0x76308e15, 7),
                (0xd8a4cfc3, 65),
                (0xfe12c9f0, 10),
            ])
        );
        assert_eq!(cones, 294);
        assert_eq!(generic, 4459);
        assert_eq!(fixed_bases, 6);
        assert_eq!(coin_placements, 303);
        assert_eq!(glass_placements, 29);
        assert_eq!(street, BTreeMap::from([(0xb5e8e9b5, 85), (0x8a06adbc, 62)]));
        assert_eq!(impact_placements, 1599);
        assert_eq!(wood_placements, 69);
        assert_eq!(thin_placements.values().sum::<usize>(), 2904);
        for &(_, _, collider) in crate::thin_props::BINDINGS {
            assert!(
                thin_placements.contains_key(&collider),
                "no installed placement for {collider:08x}"
            );
        }
        assert_eq!(
            wood_fragments,
            BTreeMap::from([
                (0xdd9eeec4, 53),
                (0x82272e3b, 61),
                (0x8b282016, 53),
                (0x1759b831, 104),
                (0xcc1d9870, 295),
                (0x02087825, 5),
                (0x423ee0cb, 10),
                (0x5a9aa529, 4),
                (0xd8acce5e, 11),
                (0xe0af64a7, 49)
            ])
        );
        assert_eq!(metal_posts, 1514);
        assert_eq!(barrels, 415);
        assert_eq!(compounds, 141);
        assert_eq!(chevrons, 184);
        assert_eq!(striped_drums, 279);
        assert_eq!(oil_drums, [40, 130]);
        assert_eq!(
            total,
            cones
                + windows
                + generic
                + fixed_bases
                + coin_placements
                + wood_placements
                + wood_fragments.values().sum::<usize>()
                + glass_placements
                + impact_placements
                + thin_placements.values().sum::<usize>()
                + barrels
                + chevrons
                + striped_drums
                + oil_drums.iter().sum::<usize>()
                + metal_posts
        );
        assert_eq!(windows, 2);
        assert_eq!(diagnostics, 0);
    }
}
