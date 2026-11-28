use crate::prop_resources::{ActionReference, PropResources};

// Exact registration, root solid, collision and source sequence from L2RA.
// Recheck the actual immediate-child branches before admitting a binding.
pub(crate) const BINDINGS: &[(u32, u32, u32, u32)] = &[
    (0x4617c838, 0xfec979e0, 0x49128d90, 0x5a9dccc6),
    (0x47cc52b6, 0x62cbeb8a, 0xf8f2cdd5, 0x9b351a25),
    (0x97324dad, 0xa075eb24, 0x14a9e0b3, 0x9b351a25),
    (0x97324dad, 0xfc9e04e6, 0x159c4421, 0x9b351a25),
    (0x97324dad, 0x12e60973, 0x23cb1786, 0x9b351a25),
    (0x60009ce5, 0xa03d3b6f, 0xa1e2e347, 0xf028f877),
    (0x600c9c69, 0x1f0b6ae1, 0xfb1a3b11, 0xf028f877),
    (0xc03eab8c, 0x1b7affcf, 0x071e612d, 0x9b351a25),
    (0xc03eab8c, 0xbdd5cde8, 0x389d8576, 0x9b351a25),
    (0xe01b8839, 0xede6dd6a, 0x4e781fe8, 0x9b351a25),
    (0xc071fa7b, 0x310ae330, 0x8e73f29b, 0x9b351a25),
    (0xe466f8c4, 0x7255f4bf, 0x0ca673c9, 0x9b351a25),
    (0xe466f8c4, 0x9c9b62bf, 0x7334af6e, 0x9b351a25),
    (0xe466f8c4, 0x33a768db, 0x76308e15, 0x9b351a25),
    (0xe466f8c4, 0xb0598dde, 0xd8a4cfc3, 0x9b351a25),
    (0xe466f8c4, 0x64039ccb, 0xfe12c9f0, 0x9b351a25),
    (0xec8ff7fc, 0x6a76f2dc, 0x9bfe9ba6, 0xb06e3aa2),
];

pub(crate) fn all_actions_miss(
    resources: &PropResources,
    solid: u32,
    collision: u32,
    sequence: u32,
) -> bool {
    let Some(collider) = resources
        .collisions
        .get(&collision)
        .and_then(|entries| crate::prop_resources::CollisionResource::selected(entries))
    else {
        return false;
    };
    let Some(root) = collider.parts.first() else {
        return false;
    };
    let start = if root.child_count == 0 {
        0
    } else if let Ok(index) = usize::try_from(root.child_link) {
        index
    } else {
        return false;
    };
    let Some(children) = collider
        .parts
        .get(start..start + usize::from(root.child_count))
    else {
        return false;
    };
    let siblings = if let Some(h) = resources.hierarchies.get(&solid) {
        let Some(node) = h.parts.first() else {
            return false;
        };
        let first = (node.raw_hierarchy_word >> 24) as usize;
        let count = ((node.raw_hierarchy_word >> 16) & 255) as usize;
        let Some(children) = h.parts.get(first..first + count) else {
            return false;
        };
        children
    } else {
        &[]
    };
    let Some(script) = resources.sequences.get(&sequence) else {
        return false;
    };
    let Some(list) = script.actions.get(&0x656c0000) else {
        return false;
    };
    let marker_missing = |key| key != 0 && !children.iter().any(|p| p.marker_key == key);
    script.actions.len() == 1
        && !list.is_empty()
        && list.iter().all(|action| match action {
            ActionReference::Effect { marker_key, .. } => marker_missing(*marker_key),
            ActionReference::Part {
                source_marker,
                target_marker,
                ..
            } => {
                !siblings.iter().any(|p| p.marker_key == *source_marker)
                    || marker_missing(*target_marker)
            }
            ActionReference::Unsupported {
                type_key: 0x31bbbae2,
                payload,
            } if payload.len() == 48 => {
                marker_missing(u32::from_le_bytes(payload[4..8].try_into().unwrap()))
            }
            _ => false,
        })
}
