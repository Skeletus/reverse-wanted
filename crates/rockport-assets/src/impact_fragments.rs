//! Registered attribute, solid and collision triples for the original genericsmackable
//! sequence with bound fragments. The asset loader rechecks each action and marker.
pub const SEQUENCE: u32 = 0xf028_f877;
pub(crate) const BINDINGS: &[(u32, u32, u32)] = &[
    (0x08758c56, 0x2f4faffe, 0x8501b0f8), // Do-not-enter gate
    (0x1220b451, 0xe933d55f, 0x39606d64), // Parking arm
    (0x1220b451, 0x3b470174, 0xcc2ef899), // Railroad crossing arm
    (0x04cb7a9c, 0x74fa87cb, 0xe06019c8), // XW_FratPicket_1b_00
    (0x08758c56, 0xffb53e21, 0x66dd6b9c), // XO_PicnicTableA_1b_BK_0
    (0x1220b451, 0xe4614a67, 0xba0a9f07), // XO_TollBoothArm_1b_DW_0
    (0x52e42012, 0x61e93f56, 0xef719022), // XO_CanneryWall_1b_00
    (0x786ef95d, 0x670d4098, 0x0a3289e6), // XO_BoxesA_1b_00
    (0x786ef95d, 0x2ac3332a, 0x10b9c668), // XO_BoxesA2_1b_00
    (0x786ef95d, 0x77bd6feb, 0xa087affb), // XO_BoxesA3_1b_00
    (0x9663ad06, 0x3393b8e2, 0xd4a1f964), // XO_Sawhorse_1b_00
    (0x9663ad06, 0xd894a12e, 0xf2dcb8b4), // XO_RoadsignA_1b_00
    (0xb50963ea, 0x25dfb2ca, 0xf52b1011), // XO_Dumpster_1b_00
    (0xe081e645, 0xcdc2f37f, 0xfb2f8861), // XO_BarBQA_1b_00
    (0xe431296c, 0xb4077d59, 0x498c7d0b), // XO_BoxesB_1b_00
    (0xe431296c, 0x1705080b, 0xb962c732), // XO_BoxesB2_1b_00
    (0xe431296c, 0x504119ad, 0xcc6b735d), // XO_BoxesC3_1b_00
    (0xe431296c, 0x0101ba1a, 0xd7b740f5), // XO_BoxesC_1b_00
    (0xe431296c, 0x0346dcec, 0xdfa37e96), // XO_BoxesC2_1b_00
];

pub fn uses_impact_dust(collision: u32) -> bool {
    matches!(collision, 0x8501b0f8 | 0x39606d64 | 0xcc2ef899)
}

/// Original oil_drum Default -> WORLD_DETACHED / EXPLOSION sequence.
pub const DETACH_SEQUENCE: u32 = 0x9b35_1a25;
pub(crate) const DETACH_BINDINGS: &[(u32, u32, u32)] = &[
    (0x6d9d6530, 0xcb091172, 0x5ebbfe60), // Condo gate
    (0xe01b8839, 0xf7491521, 0x6df95f83), // Binoculars
    (0xe466f8c4, 0xca89600e, 0x44822cf8), // Prison wall D01
    (0xe466f8c4, 0x17839ccf, 0xf02cf35a), // Prison wall D02
];

pub const SHELTER: u32 = 0x1fee2f7e;
pub const BOOTH: u32 = 0x87c94184;
pub fn street_actions(sequence: u32) -> Option<usize> {
    match sequence {
        SHELTER => Some(12),
        BOOTH => Some(20),
        _ => None,
    }
}

pub fn uses_bound_fragments(resource: &crate::destruction::BarrelResources) -> bool {
    crate::thin_props::is_sequence(resource.source.sequence_key)
        || street_actions(resource.source.sequence_key).is_some()
        || resource.source.sequence_key == SEQUENCE
        || is_detach_program(resource)
        || crate::wood_impact::bound_fragments(resource.collision_key) != 0
}

pub fn is_detach_program(resource: &crate::destruction::BarrelResources) -> bool {
    resource.source.sequence_key == DETACH_SEQUENCE
        && DETACH_BINDINGS.contains(&(
            resource.source.key,
            resource.solid_key,
            resource.collision_key,
        ))
}

/// Contact boxes and terrain probes for a selected detached fragment, in its own body frame.
pub fn collision(
    program: &crate::destruction::BarrelResources,
    index: usize,
) -> Result<Option<crate::props::CompoundPropCollision>, Box<dyn std::error::Error>> {
    use crate::props::{BarrelCollisionBox, CompoundPropCollision};
    use glam::{Quat, Vec3};
    let part = &program
        .fragments
        .get(index)
        .ok_or("impact fragment index outside program")?
        .resource
        .collision;
    let parts = &program.collision_parts;
    let root_index = parts
        .iter()
        .position(|p| p.source_offset == part.source_offset)
        .ok_or("impact fragment collision absent")?;
    let children = if part.child_count == 0 {
        &[][..]
    } else {
        let start = usize::try_from(part.child_link)?;
        parts
            .get(start..start + usize::from(part.child_count))
            .ok_or("impact fragment children outside resource")?
    };
    if children
        .iter()
        .any(|p| p.flags & 0x20 == 0 && p.flags & 0x10 != 0 && p.flags & 0xe == 0)
    {
        return Err("detached point-only child requires its native terrain primitive".into());
    }
    let boxes = if children
        .iter()
        .any(|p| p.flags & 0x20 == 0 && p.flags & 0xe != 0)
    {
        crate::props::immediate_child_boxes(parts, root_index)?
    } else if part.flags & 0xe == 0 {
        return Ok(None);
    } else {
        if part.flags & 0x40 == 0
            || part.flags & 1 != 0
            || part.half_extents_i16.iter().any(|v| *v < 0)
            || part.half_extents_i16.iter().filter(|&&v| v > 0).count() < 2
            || (part.half_extents_i16.contains(&0)
                && part.flags != 0x6e
                && !(program.collision_key == 0xdacd8a4e && part.flags == 0x64))
        {
            return Err("unsupported impact fragment direct primitive".into());
        }
        vec![BarrelCollisionBox {
            source_index: root_index,
            local_center_native: Vec3::ZERO,
            rotation_native: Quat::IDENTITY,
            half_extents_native: Vec3::from_array(part.half_extents_i16.map(|v| v as f32 * 0.001)),
            world_enabled: part.flags & 2 != 0,
            dynamic_enabled: part.flags & 4 != 0,
            extra_geometry: part.flags & 0x10 != 0,
        }]
    };
    let ground_points_native = if boxes.iter().any(|b| b.extra_geometry) {
        crate::props::ground_points_in_frame(
            parts,
            &program.collision_tail,
            &boxes,
            (boxes.len() == 1 && boxes[0].source_index == root_index).then_some(part),
        )?
    } else {
        Vec::new()
    };
    Ok(Some(CompoundPropCollision {
        boxes,
        ground_points_native,
    }))
}
