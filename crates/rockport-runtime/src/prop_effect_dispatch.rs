//! EPlayObjectEffect63aa10 admission/marker transform for unattached actions.
//! 620c60/66a6a0 search the immediate child range and return its first match.
use glam::{Mat4, Quat, Vec3};
use rockport_assets::destruction::{CollisionPart, StorefrontResources};

/// Input pose and output pose/vector use the engine's render/world axes.
/// `source_effects_blocked` is original object virtual+24 eligibility state;
/// it must be captured when the action executes, before later source hiding.
/// Nonzero attachment keys (word4) remain unsupported and produce no request.
pub fn resolve_script_effect(
    resources: &StorefrontResources,
    source_body_pose: Mat4,
    marker_key: u32,
    raw_words: &[u32; 8],
    source_effects_blocked: bool,
) -> Option<(Mat4, Vec3)> {
    resolve_script_effect_from_part(
        resources,
        0,
        source_body_pose,
        marker_key,
        raw_words,
        source_effects_blocked,
    )
}

/// Fragment objects retain the aggregate collision resource but use their own
/// collision part as the immediate-child search root (620c60/66a6a0).
pub fn resolve_script_effect_from_part(
    resources: &StorefrontResources,
    collision_root_index: usize,
    source_body_pose: Mat4,
    marker_key: u32,
    raw_words: &[u32; 8],
    source_effects_blocked: bool,
) -> Option<(Mat4, Vec3)> {
    resolve_parts(
        &resources.collision_parts,
        collision_root_index,
        source_body_pose,
        marker_key,
        raw_words,
        source_effects_blocked,
    )
}

pub(crate) fn resolve_parts(
    parts: &[CollisionPart],
    root_index: usize,
    source: Mat4,
    marker: u32,
    raw: &[u32; 8],
    blocked: bool,
) -> Option<(Mat4, Vec3)> {
    if raw[0] != 0xc1af4fdd
        || raw[2] != marker
        || raw[4] != 0
        || (raw[6] == 0 && blocked)
        || !source.is_finite()
    {
        return None;
    }
    let scalar = f32::from_bits(raw[3]);
    if !scalar.is_finite() {
        return None;
    }
    let vector = Vec3::Y * scalar.clamp(0., 1.);
    if marker == 0 {
        return Some((source, vector));
    }
    let pose = marker_pose(parts, root_index, source, marker)?;
    Some((pose, pose.transform_vector3(vector)))
}

pub(crate) fn marker_pose(
    parts: &[CollisionPart],
    root_index: usize,
    source: Mat4,
    marker: u32,
) -> Option<Mat4> {
    if marker == 0 {
        return Some(source);
    }
    let root = parts.get(root_index)?;
    let start = usize::try_from(root.child_link).ok()?;
    let children = parts.get(start..start.checked_add(usize::from(root.child_count))?)?;
    let part = children.iter().find(|p| p.marker_key == marker)?;
    let translation = Vec3::new(
        part.translation_i16[2] as f32,
        part.translation_i16[1] as f32,
        part.translation_i16[0] as f32,
    ) * 0.001;
    let q = part.quaternion_i16.map(|v| v as f32 / 32767.);
    let rotation = Quat::from_xyzw(-q[2], -q[1], -q[0], q[3]);
    // Invalid/unsupported source rotations are diagnosed by refusing admission,
    // not repaired with an invented normalized orientation.
    if (rotation.length_squared() - 1.).abs() > 0.001 {
        return None;
    }
    Some(source * Mat4::from_rotation_translation(rotation, translation))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn part(marker: u32, x: i16) -> CollisionPart {
        CollisionPart {
            source_offset: 0,
            raw: [0; 48],
            quaternion_i16: [0, 0, 0, 32767],
            translation_i16: [0, 0, x],
            half_extents_i16: [0; 3],
            center_i16: [0; 3],
            flags: 0,
            child_count: 0,
            raw_byte_17: 0,
            child_link: -1,
            marker_key: marker,
        }
    }
    fn raw(marker: u32) -> [u32; 8] {
        [0xc1af4fdd, 0, marker, 1f32.to_bits(), 0, 1, 0, 0]
    }
    #[test]
    fn repeated_marker_uses_first_immediate_child_only() {
        let mut root = part(0, 0);
        root.child_link = 1;
        root.child_count = 4;
        let parts = [
            root,
            part(7, 1000),
            part(7, 2000),
            part(7, 3000),
            part(7, 4000),
        ];
        let (pose, vector) = resolve_parts(&parts, 0, Mat4::IDENTITY, 7, &raw(7), false).unwrap();
        assert_eq!(pose.w_axis.truncate(), Vec3::X);
        assert_eq!(vector, Vec3::Y);
    }
    #[test]
    fn absent_or_outside_child_range_never_falls_back() {
        let mut root = part(0, 0);
        root.child_link = 1;
        root.child_count = 1;
        let parts = [root, part(8, 1000), part(7, 2000)];
        assert!(resolve_parts(&parts, 0, Mat4::IDENTITY, 7, &raw(7), false).is_none());
        assert!(resolve_parts(&parts, 0, Mat4::IDENTITY, 9, &raw(9), false).is_none());
    }
    #[test]
    fn fragment_root_resolves_its_own_nested_marker() {
        let mut source = part(0, 0);
        source.child_link = 1;
        source.child_count = 1;
        let mut fragment = part(8, 0);
        fragment.child_link = 2;
        fragment.child_count = 1;
        let parts = [source, fragment, part(7, 2000)];
        assert!(resolve_parts(&parts, 0, Mat4::IDENTITY, 7, &raw(7), false).is_none());
        let (pose, _) = resolve_parts(&parts, 1, Mat4::IDENTITY, 7, &raw(7), false).unwrap();
        assert_eq!(pose.w_axis.truncate(), Vec3::X * 2.);
    }
    #[test]
    fn source_origin_scalar_and_eligibility_are_explicit() {
        let source = Mat4::from_translation(Vec3::new(1., 2., 3.));
        assert_eq!(
            resolve_parts(&[], 0, source, 0, &raw(0), false),
            Some((source, Vec3::Y))
        );
        assert!(resolve_parts(&[], 0, source, 0, &raw(0), true).is_none());
        let mut bypass = raw(0);
        bypass[6] = 1;
        assert!(resolve_parts(&[], 0, source, 0, &bypass, true).is_some());
        bypass[4] = 1;
        assert!(resolve_parts(&[], 0, source, 0, &bypass, false).is_none());
    }
}
