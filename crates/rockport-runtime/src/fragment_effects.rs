//! Original glasswindow_frag_seq Default -> IMPACT_1 -> Damage start actions.
//! Native6772c0 requires point speed >1m/s. Mapping host solved contacts to that
//! notification is an adapter; speculative contacts alone do not qualify.
use glam::Vec3;
use rockport_assets::destruction::StorefrontResources;
pub(crate) fn qualifying_impact(velocity: Vec3, impulse: f32) -> bool {
    velocity.is_finite() && impulse.is_finite() && impulse > 0. && velocity.length() > 1.
}
pub const IMPACT_1: u32 = 0x4867478b;
#[derive(Clone, Debug)]
pub struct FragmentEffectAction {
    pub action_index: usize,
    pub resource_name: String,
    pub marker_key: u32,
    pub raw_words: [u32; 8],
}
#[derive(Clone, Debug)]
pub struct FragmentEffectProgram {
    pub actions: Vec<FragmentEffectAction>,
    pub duration_ticks: u32,
}
fn words(b: &[u8]) -> Result<Vec<u32>, String> {
    if !b.len().is_multiple_of(4) {
        return Err("fragment sequence word stride".into());
    }
    Ok(b.chunks_exact(4)
        .map(|x| u32::from_le_bytes(x.try_into().unwrap()))
        .collect())
}
impl FragmentEffectProgram {
    pub fn from_resources(resources: &StorefrontResources) -> Result<Self, String> {
        if resources.fragment.sequence_key != 0xa82f4fcb {
            return Err("unsupported fragment sequence identity".into());
        }
        let entry = |tag| {
            let mut it = resources
                .fragment_sequence_entries
                .iter()
                .filter(|e| e.tag == tag);
            let first = it.next().ok_or("fragment sequence entry missing")?;
            if it.next().is_some() {
                return Err("duplicate fragment sequence entry");
            }
            Ok(first)
        };
        if entry(0x694e0000)?.payload != b"glasswindow_frag_seq\0" {
            return Err("fragment sequence name mismatch".into());
        }
        if words(&entry(0x65530000)?.payload)?
            != [
                0xea4f1c8f, 0xea4f1c8f, 2, 0x819df67c, 0xea4f1c8f, 0x65540000, 0x65540001,
            ]
            || words(&entry(0x65540001)?.payload)?
                != [
                    2, 0, IMPACT_1, 0xab556d39, 0x819df67c, 0x65410000, 0x819df67c, 0x65410000,
                ]
            || words(&entry(0x65540000)?.payload)? != [0, 0]
        {
            return Err("unsupported fragment state transitions".into());
        }
        let action = words(&entry(0x65410000)?.payload)?;
        if action.len() != 6
            || action[0] != 0xf108dff3
            || action[1] != 1
            || action[2] != 0
            || action[4] != 0x669c6d75
            || action[5] != 0x656c0000
        {
            return Err("unsupported fragment action timing".into());
        }
        let ticks = f32::from_bits(action[3]) * 120.;
        if !ticks.is_finite() || ticks < 1. || ticks > u32::MAX as f32 || ticks.fract() != 0. {
            return Err("unsupported fragment duration".into());
        }
        let list = entry(action[5])?;
        let native = nfsmw_formats::prop_sequence::Entry {
            tag: list.tag,
            key: list.key,
            file_offset: list.source_offset,
            payload: &list.payload,
        };
        let raw = native.actions().map_err(|e| e.to_string())?;
        if raw.len() != 7 {
            return Err("unsupported fragment command count".into());
        }
        let mut actions = Vec::new();
        for (index, action) in raw.into_iter().enumerate() {
            let w = words(action.payload)?;
            if index < 4 {
                if action.type_key != 0xc1af4fdd
                    || w.len() != 8
                    || w[0] != action.type_key
                    || w[4] != 0
                {
                    return Err("unsupported fragment effect action".into());
                }
                let name = entry(w[1])?;
                if name.payload != b"glasstrail1\0" {
                    return Err("unsupported original fragment effect".into());
                }
                actions.push(FragmentEffectAction {
                    action_index: index,
                    resource_name: "glasstrail1".into(),
                    marker_key: w[2],
                    raw_words: w.try_into().unwrap(),
                });
            } else {
                if action.type_key != 0x2554c48a
                    || w.len() != 12
                    || w[0] != action.type_key
                    || w[1] != w[2]
                    || w[3] != 0xfe7c4618
                {
                    return Err("unsupported secondary fragment action".into());
                }
                // These commands have no local child marker in the declared six
                // glass fragments. Do not spawn from the source's sibling range.
                for fragment in &resources.fragments {
                    let root = &fragment.collision;
                    if root.child_count == 0 {
                        continue;
                    }
                    let start = usize::try_from(root.child_link)
                        .map_err(|_| "invalid fragment child link")?;
                    let children = resources
                        .collision_parts
                        .get(start..start + usize::from(root.child_count))
                        .ok_or("fragment child range")?;
                    if children.iter().any(|p| p.marker_key == w[1]) {
                        return Err(
                            "secondary fragment resource requires additional implementation".into(),
                        );
                    }
                }
            }
        }
        Ok(Self {
            actions,
            duration_ticks: ticks as u32,
        })
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FragmentEffectState {
    #[default]
    Default,
    Active {
        remaining_ticks: u32,
    },
    Damaged,
}
impl FragmentEffectState {
    /// A positive solved impulse is the host admission requirement. Speed is
    /// pre-solver contact-point speed, not COM speed or accumulated damage.
    pub fn impact(
        &mut self,
        program: &FragmentEffectProgram,
        velocity: Vec3,
        impulse: f32,
    ) -> bool {
        if *self != Self::Default || !qualifying_impact(velocity, impulse) {
            return false;
        }
        *self = Self::Active {
            remaining_ticks: program.duration_ticks,
        };
        true
    }
    pub fn tick(&mut self) {
        if let Self::Active { remaining_ticks } = self {
            if *remaining_ticks <= 1 {
                *self = Self::Damaged;
            } else {
                *remaining_ticks -= 1;
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn impact_requires_actual_response_and_strict_point_speed() {
        let p = FragmentEffectProgram {
            actions: vec![],
            duration_ticks: 360,
        };
        let mut s = FragmentEffectState::default();
        assert!(!s.impact(&p, Vec3::X, 1.));
        assert!(!s.impact(&p, Vec3::X * 2., 0.));
        assert!(s.impact(&p, Vec3::X * 1.001, 0.1));
        assert!(!s.impact(&p, Vec3::X * 100., 100.));
        for _ in 0..360 {
            s.tick();
        }
        assert_eq!(s, FragmentEffectState::Damaged);
        assert!(!s.impact(&p, Vec3::X * 100., 100.));
    }
    #[test]
    #[ignore = "requires installed original fragment sequence"]
    fn original_four_fragment_marker_owners_are_resolved() {
        let root = std::env::var("NFS_MW_ROOT")
            .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let root = std::path::Path::new(&root);
        let r = StorefrontResources::from_sources(
            &std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap(),
            &std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap(),
        )
        .unwrap();
        let p = FragmentEffectProgram::from_resources(&r).unwrap();
        assert_eq!(p.duration_ticks, 360);
        let mut owners = Vec::new();
        for fragment in &r.fragments {
            let index = r
                .collision_parts
                .iter()
                .position(|part| part.source_offset == fragment.collision.source_offset)
                .unwrap();
            let count = p
                .actions
                .iter()
                .filter(|a| {
                    crate::prop_effect_dispatch::resolve_script_effect_from_part(
                        &r,
                        index,
                        glam::Mat4::IDENTITY,
                        a.marker_key,
                        &a.raw_words,
                        false,
                    )
                    .is_some()
                })
                .count();
            if count > 0 {
                assert_eq!(count, 1);
                owners.push(index);
            }
        }
        owners.sort_unstable();
        assert_eq!(owners, [2, 3, 4, 5]);
        assert!(p
            .actions
            .iter()
            .all(|a| crate::prop_effect_dispatch::resolve_script_effect(
                &r,
                glam::Mat4::IDENTITY,
                a.marker_key,
                &a.raw_words,
                false
            )
            .is_none()));
    }
}
