//! Exact registration triples with recovered wood effects and collision-bound fragment actions.
pub(crate) const BINDINGS: &[(u32, u32, u32)] = &[
    (0xddea5fea, 0xa1f1e554, 0xc46a6f30),
    (0xddea5fea, 0x8c7f1050, 0xdff2e849),
    (0xe92cf739, 0x7627f3c6, 0x5f18277a),
    (0xfb038822, 0x02251d46, 0x12b39048),
    (0xfb038822, 0xfcca43bc, 0x3be9da3c),
    (0xe5dfe1af, 0xa8d926b9, 0x02087825),
    (0xe5dfe1af, 0xb8d319c6, 0x423ee0cb),
    (0xe92cf739, 0x8f498dea, 0x5a9aa529),
    (0xe92cf739, 0x1c3db11f, 0xd8acce5e),
    (0xe92cf739, 0xaf73e9fb, 0xe0af64a7),
    (0xddea5fea, 0xb5b01073, 0xdd9eeec4),
    (0xbeec7818, 0xe59e2929, 0x82272e3b),
    (0xbeec7818, 0x64a734ff, 0x8b282016),
    (0xd7115df4, 0x87a25476, 0x1759b831),
    (0xd7115df4, 0x9f8ce645, 0xcc1d9870),
];
pub const SOUND_ACTION: [u32; 8] = [0xc1af4fdd, 0x63530001, 0, 0x3f800000, 0, 0, 0, 0];
pub const EFFECT_KEY: u32 = 0x3e26e870;
pub const EFFECT_NAME: &str = "sfx_wd_furn_brk";

pub fn action_count(sequence: u32) -> Option<usize> {
    match sequence {
        0xddea5fea => Some(14),
        0x4f57926a => Some(12),
        0xf9cc659f => Some(8),
        0xd7115df4 => Some(10),
        _ => None,
    }
}

pub(crate) fn header(attribute: u32) -> Option<[u32; 3]> {
    match attribute {
        0xddea5fea => Some([0x281412bc, 0x9ee03aa9, 0xddea5fea]),
        0xe92cf739 | 0xe5dfe1af => Some([0x6bb2061a, 0xcd2d9622, 0x4f57926a]),
        0xfb038822 | 0xbeec7818 => Some([0xcc8aff5b, 0x8fa58b73, 0xf9cc659f]),
        0xd7115df4 => Some([0x01d37912, 0x39bf6dac, 0xd7115df4]),
        _ => None,
    }
}

pub fn bound_fragments(collision: u32) -> usize {
    match collision {
        0xdd9eeec4 | 0x82272e3b | 0x8b282016 | 0x02087825 => 2,
        0x423ee0cb => 3,
        0x1759b831 | 0xe0af64a7 => 5,
        0xcc1d9870 | 0x5a9aa529 | 0xd8acce5e => 4,
        _ => 0,
    }
}

pub fn source_dust(collision: u32) -> (bool, bool) {
    match collision {
        0xcc1d9870 | 0x423ee0cb => (true, true),
        0xd8acce5e => (true, false),
        0x02087825 => (false, true),
        _ => (false, false),
    }
}

pub fn dust_binding(sequence: u32, action: &[u32; 8]) -> Option<(u32, &'static [u8])> {
    let first = match sequence {
        0xd7115df4 => 0x63530002,
        0x4f57926a => 0x63530003,
        _ => return None,
    };
    match *action {
        [0xc1af4fdd, tag, 0x7f05c3a0, 0x3f800000, 0, 1, 0, 0] if tag == first => {
            Some((0xe2ff9bc0, b"wooddust1\0"))
        }
        [0xc1af4fdd, tag, 0xe94f3264, 0x3f800000, 0, 1, 0, 0] if tag == first + 1 => {
            Some((0x82492b58, b"hitdust1\0"))
        }
        _ => None,
    }
}

pub(crate) fn validate_child(
    program: &crate::destruction::BarrelResources,
    index: usize,
    resources: &crate::prop_resources::PropResources,
) -> Result<(), Box<dyn std::error::Error>> {
    use crate::prop_resources::ActionReference;
    let child = &program.fragments[index];
    let sequence = resources
        .sequences
        .get(&child.profile.sequence_key)
        .ok_or("missing secondary wood controller")?;
    let count =
        action_count(child.profile.sequence_key).ok_or("unknown secondary wood controller")?;
    let actions = sequence
        .actions
        .get(&0x656c0000)
        .ok_or("missing secondary wood actions")?;
    if sequence.actions.len() != 1
        || actions.len() != count
        || !matches!(actions.first(), Some(ActionReference::Effect {words, ..}) if *words == SOUND_ACTION)
        || !sequence.entries.iter().any(|e| {
            e.tag == 0x63530001 && e.key == EFFECT_KEY && e.payload == b"sfx_wd_furn_brk\0"
        })
    {
        return Err("secondary wood sound differs from owner-relative contract".into());
    }
    let root = &child.resource.collision;
    let children = if root.child_count == 0 {
        &[][..]
    } else {
        let first = usize::try_from(root.child_link)?;
        program
            .collision_parts
            .get(first..first + usize::from(root.child_count))
            .ok_or("invalid detached wood child range")?
    };
    for action in &actions[1..] {
        let marker = match action {
            ActionReference::Effect { marker_key, .. } => *marker_key,
            ActionReference::Part { target_marker, .. } => *target_marker,
            _ => return Err("unrecovered secondary wood action".into()),
        };
        if marker == 0 || children.iter().any(|p| p.marker_key == marker) {
            return Err("secondary wood action resolves an additional marker".into());
        }
    }
    Ok(())
}
