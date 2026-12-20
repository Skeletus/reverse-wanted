//! PC L2RA breaker controllers. The CARP data describes *when* to release
//! individual rigid bodies, show effects and start an NIS. Their subsequent
//! trajectories are simulated. No frame-by-frame transform data is stored here.
use glam::{Quat, Vec3};
use nfsmw_formats::prop_hierarchy::PropHierarchy;
use rockport_assets::{
    attribute_layout::AttributeIndex,
    destruction::{CollisionPart, SequenceEntry},
    prop_resources::{ActionReference, PropResources, SequenceResource},
};
use std::collections::{BTreeMap, BTreeSet};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const SMACKABLE: u32 = 0xce70_d7db;
const START: u32 = 0x669c_6d75;
const END: u32 = 0x4cf5_d439;
const GROUND_COLLISION: u32 = 0x2bf7_4e61;

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub at: f32,
    /// EBreakerStopCops parameters, interpreted here in metres and seconds.
    pub radius: f32,
    pub seconds: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Fragment {
    pub at: f32,
    pub marker: u32,
    pub attribute: u32,
    pub solid: u32,
    /// Source-model coordinates in renderer axes, metres.
    pub local_center: Vec3,
    pub half_extents: Vec3,
    pub rotation: Quat,
    pub mass: f32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pulse {
    pub speed: f32,
    pub radius: f32,
    pub end: f32,
}

#[derive(Clone, Debug)]
enum Action {
    Effect {
        name: String,
        marker: u32,
        handle: u32,
    },
    StopEffect(u32),
    Release {
        marker: u32,
        attribute: u32,
        hide: bool,
    },
    Explosion {
        marker: u32,
        pulse: Pulse,
    },
    Hide,
    Wake,
}

#[derive(Clone, Debug)]
pub struct Program {
    pub name: String,
    pub duration: f32,
    pub mass: f32,
    pub release_threshold: f32,
    pub triggers: Vec<u32>,
    shots: BTreeMap<String, Shot>,
    events: Vec<(f32, Action)>,
}

impl Program {
    /// Several site types share one controller. Always select the named
    /// moment and its own EBreakerStopCops on the same action list.
    pub fn shot(&self, scene: &str) -> Option<Shot> {
        self.shots.get(scene).copied()
    }

    #[cfg(test)]
    pub fn effects(&self) -> impl Iterator<Item = (f32, &str)> {
        self.effect_markers().map(|(time, _, name)| (time, name))
    }

    pub fn effect_markers(&self) -> impl Iterator<Item = (f32, u32, &str)> {
        self.events.iter().filter_map(|(time, event)| match event {
            Action::Effect { name, marker, .. } => Some((*time, *marker, name.as_str())),
            _ => None,
        })
    }

    /// The water fountain supplies a named effect handle, followed by
    /// EStopObjectEffect on the same handle near the end of the sequence.
    pub fn effect_stop(&self, marker: u32, at: f32) -> Option<f32> {
        let handle = self.events.iter().find_map(|(time, event)| match event {
            Action::Effect {
                marker: key,
                handle,
                ..
            } if *key == marker && *time == at && *handle != 0 => Some(*handle),
            _ => None,
        })?;
        self.events.iter().find_map(|(time, event)| match event {
            Action::StopEffect(key) if *key == handle && *time >= at => Some(*time),
            _ => None,
        })
    }

    pub fn explosions(&self) -> impl Iterator<Item = (f32, u32, Pulse)> + '_ {
        self.events.iter().filter_map(|(time, event)| match event {
            Action::Explosion { marker, pulse } => Some((*time, *marker, *pulse)),
            _ => None,
        })
    }

    pub fn fragments(&self) -> impl Iterator<Item = (f32, u32, u32)> + '_ {
        self.events.iter().filter_map(|(time, event)| match event {
            Action::Release {
                marker, attribute, ..
            } => Some((*time, *marker, *attribute)),
            _ => None,
        })
    }

    pub fn release_at(&self) -> Option<f32> {
        self.events.iter().find_map(|(time, event)| {
            matches!(event, Action::Release { .. } | Action::Wake | Action::Hide).then_some(*time)
        })
    }

    pub fn hide_at(&self) -> Option<f32> {
        self.events.iter().find_map(|(time, event)| {
            matches!(event, Action::Hide | Action::Release { hide: true, .. }).then_some(*time)
        })
    }
}

pub struct Catalog {
    programs: BTreeMap<u32, Program>,
    masses: BTreeMap<u32, f32>,
    hierarchies: BTreeMap<u32, PropHierarchy>,
    collisions: BTreeMap<u32, Vec<CollisionPart>>,
}

impl Catalog {
    pub fn load(track: &[u8], attributes: &[u8]) -> Result<Self> {
        let index = AttributeIndex::new(attributes, &[SMACKABLE])?;
        let resources = PropResources::from_track(track)?;
        let mut programs = BTreeMap::new();
        let mut masses = BTreeMap::new();
        // Enumerate candidates in the VPAK relocation section. Require a valid
        // collection and resolved layout before accepting its sequence link.
        let start = word(attributes, 32)? as usize;
        let size = word(attributes, 24)? as usize;
        let v = attributes
            .get(start..)
            .and_then(|b| b.get(..size))
            .ok_or("bad VPAK section")?;
        for row in v.windows(8).filter(|r| r[4..] == SMACKABLE.to_le_bytes()) {
            let attribute = word(row, 0)?;
            let Ok((layout, _)) = index.layout(attribute, SMACKABLE, 32) else {
                continue;
            };
            let mass = scalar(layout, 20)?;
            if mass <= 0. {
                continue;
            }
            masses.insert(attribute, mass);
            let key = word(layout, 8)?;
            let Some(resource) = resources.sequences.get(&key) else {
                continue;
            };
            let threshold = scalar(layout, 24)?;
            programs.insert(attribute, compile(resource, key, mass, threshold)?);
        }
        let mut collisions = BTreeMap::new();
        for (key, variants) in resources.collisions {
            // 6870e0 selects the first registration inside one table.
            if let Some(first) = variants.first() {
                if variants
                    .iter()
                    .all(|c| c.table_offset == first.table_offset)
                {
                    collisions.insert(key, variants.into_iter().next().unwrap().parts);
                }
            }
        }
        Ok(Self {
            programs,
            masses,
            hierarchies: resources.hierarchies,
            collisions,
        })
    }

    pub fn get(&self, attribute: u32) -> Option<&Program> {
        self.programs.get(&attribute)
    }

    fn child(&self, collision: u32, marker: u32) -> Option<&CollisionPart> {
        let parts = self.collisions.get(&collision)?;
        let root = parts.first()?;
        if marker == 0 {
            return Some(root);
        }
        let start = usize::try_from(root.child_link).ok()?;
        let children = parts.get(start..start + usize::from(root.child_count))?;
        children.iter().find(|p| p.marker_key == marker)
    }

    pub fn marker(&self, collision: u32, marker: u32) -> Option<Vec3> {
        let root = self.child(collision, 0)?;
        let offset = self.child(collision, marker)?;
        Some(meters(root.center_i16) + meters(offset.translation_i16))
    }

    pub fn parts(&self, root_solid: u32, collision: u32, program: &Program) -> Vec<Fragment> {
        let Some(hierarchy) = self.hierarchies.get(&root_solid) else {
            return Vec::new();
        };
        let Some(root) = hierarchy.parts.first() else {
            return Vec::new();
        };
        // Child marker keys repeat on secondary branches (donut roof,
        // water tower). Each release belongs to the direct owner only.
        let start = (root.raw_hierarchy_word >> 24) as usize;
        let count = ((root.raw_hierarchy_word >> 16) & 0xff) as usize;
        let Some(children) = hierarchy.parts.get(start..start + count) else {
            return Vec::new();
        };
        let mut released = BTreeSet::new();
        program
            .fragments()
            .filter_map(|(at, marker, attribute)| {
                let visual = children.iter().find(|v| v.marker_key == marker)?;
                let part = self.child(collision, marker)?;
                let mass = *self.masses.get(&attribute)?;
                let [x, y, z, w] = part.quaternion_i16.map(|x| f32::from(x) / 32767.);
                let rotation = Quat::from_xyzw(-z, -y, -x, w);
                let half = meters(part.half_extents_i16);
                if (rotation.length_squared() - 1.).abs() > 0.002
                    || half.min_element() < 0.
                    || !released.insert(marker)
                {
                    return None;
                }
                Some(Fragment {
                    at,
                    marker,
                    attribute,
                    solid: visual.solid_key,
                    local_center: meters(part.center_i16),
                    half_extents: half.max(Vec3::splat(0.025)),
                    rotation: rotation.normalize(),
                    mass,
                })
            })
            .collect()
    }
}

fn meters([x, y, z]: [i16; 3]) -> Vec3 {
    Vec3::new(f32::from(z), f32::from(y), f32::from(x)) * 0.001
}

fn word(bytes: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        bytes
            .get(at..at + 4)
            .ok_or("short breaker record")?
            .try_into()?,
    ))
}

fn scalar(bytes: &[u8], at: usize) -> Result<f32> {
    let value = f32::from_bits(word(bytes, at)?);
    if !value.is_finite() {
        return Err("nonfinite breaker field".into());
    }
    Ok(value)
}

fn string(entry: &SequenceEntry) -> Result<&str> {
    let s = entry
        .payload
        .strip_suffix(&[0])
        .ok_or("unterminated breaker string")?;
    if s.len() > 128 || !s.is_ascii() || s.contains(&0) {
        return Err("bad breaker string".into());
    }
    Ok(std::str::from_utf8(s)?)
}

/// Action headers carry named hooks, timed offsets, then parallel list
/// references. START and END resolve on the action clock (644c80, 645bc0).
fn timeline(bytes: &[u8]) -> Result<(f32, Vec<(f32, u32)>)> {
    let hooks = word(bytes, 4)? as usize;
    let count = hooks
        .checked_add(word(bytes, 8)? as usize)
        .ok_or("action count overflow")?;
    let duration = scalar(bytes, 12)?;
    if count > 1024 || bytes.len() != 16 + count * 8 || !(0.0..=600.).contains(&duration) {
        return Err("bad breaker action header".into());
    }
    let mut result = Vec::with_capacity(count);
    for i in 0..count {
        let key = word(bytes, 16 + i * 4)?;
        let at = if i < hooks {
            match key {
                START => 0.,
                END => duration,
                _ => continue,
            }
        } else {
            f32::from_bits(key)
        };
        if !(0.0..=600.).contains(&at) {
            return Err("invalid breaker action time".into());
        }
        let list = word(bytes, 16 + (count + i) * 4)?;
        result.push((at, list));
    }
    Ok((duration, result))
}

fn compile(
    resource: &SequenceResource,
    key: u32,
    mass: f32,
    release_threshold: f32,
) -> Result<Program> {
    let entry = |tag: u32| {
        resource
            .entries
            .iter()
            .find(|e| e.tag == tag)
            .ok_or("missing CARP entry")
    };
    let descriptor = resource
        .entries
        .iter()
        .find(|e| e.tag >> 16 == 0x6545 && e.key == key)
        .ok_or("missing breaker controller")?;
    let descriptor = &descriptor.payload;
    let name = string(entry(word(descriptor, 0)?)?)?.to_string();
    let mut program = Program {
        name,
        mass,
        release_threshold,
        duration: 0.,
        triggers: Vec::new(),
        shots: BTreeMap::new(),
        events: Vec::new(),
    };
    let mut actions = BTreeSet::new();
    // Bind only the selected controller. Donut and seafood roofs each
    // share a CARP table with an independent detached-fragment script.
    let states = word(descriptor, 4)? as usize;
    if states > 128 || descriptor.len() != 8 + states * 8 {
        return Err("bad controller table".into());
    }
    for i in 0..states {
        let group = entry(word(descriptor, 8 + (states + i) * 4)?)?;
        if group.key == GROUND_COLLISION {
            continue;
        }
        let state = &group.payload;
        let n = word(state, 8)? as usize;
        if n > 256 || state.len() != 12 + n * 8 {
            return Err("bad breaker state table".into());
        }
        for j in 0..n {
            let table = &entry(word(state, 12 + (n + j) * 4)?)?.payload;
            let count = word(table, 0)? as usize;
            if count > 256 || table.len() != 8 + count * 12 {
                return Err("bad breaker transitions".into());
            }
            for k in 0..count {
                let trigger = word(table, 8 + k * 4)?;
                if !program.triggers.contains(&trigger) {
                    program.triggers.push(trigger);
                }
                actions.insert(word(table, 12 + count * 4 + k * 8)?);
            }
        }
    }
    // Collect candidate cues for a site activation, not an interpreter for
    // arbitrary CARP messages. Shared controllers are gated by shot name and
    // the actual model's hierarchy, including marker-missing variants.
    for tag in actions {
        let (duration, lists) = timeline(&entry(tag)?.payload)?;
        program.duration = program.duration.max(duration);
        for (at, list) in lists {
            program.duration = program.duration.max(at);
            let commands = resource
                .actions
                .get(&list)
                .ok_or("missing breaker event list")?;
            let mut scene = None;
            let mut stop = None;
            for command in commands {
                let event = match command {
                    // Some generic controllers carry a null effect slot.
                    ActionReference::Effect {
                        resource_tag: 0, ..
                    } => continue,
                    ActionReference::Effect {
                        resource_tag,
                        marker_key,
                        words,
                    } => Action::Effect {
                        name: string(entry(*resource_tag)?)?.to_string(),
                        marker: *marker_key,
                        handle: words[4],
                    },
                    ActionReference::Part {
                        source_marker,
                        attribute_key,
                        words,
                        ..
                    } => {
                        if *source_marker == 0 || *attribute_key == 0 {
                            continue;
                        }
                        Action::Release {
                            marker: *source_marker,
                            attribute: *attribute_key,
                            hide: words[7] != 0,
                        }
                    }
                    ActionReference::Unsupported { type_key, payload } => match *type_key {
                        0x6666_6dc8 => {
                            scene = Some(string(entry(word(payload, 8)?)?)?);
                            continue;
                        }
                        0xdda7_829b => {
                            let radius = scalar(payload, 4)?;
                            let seconds = scalar(payload, 8)?;
                            if !(0.0..=100.).contains(&radius) || !(0.0..=60.).contains(&seconds) {
                                return Err("invalid breaker stop parameters".into());
                            }
                            stop = Some(Shot {
                                at,
                                radius,
                                seconds,
                            });
                            continue;
                        }
                        0x31bb_bae2 if word(payload, 36)? == 0 => Action::Explosion {
                            marker: word(payload, 4)?,
                            pulse: Pulse {
                                speed: scalar(payload, 8)?,
                                end: scalar(payload, 12)?,
                                radius: scalar(payload, 16)?,
                            },
                        },
                        0x3338_efb8 => Action::StopEffect(word(payload, 4)?),
                        0x0713_d2fa => Action::Hide,
                        0x8e60_a642 => Action::Wake,
                        _ => continue,
                    },
                };
                if program.events.len() >= 4096 {
                    return Err("breaker event cap exceeded".into());
                }
                program.events.push((at, event));
            }
            if let (Some(scene), Some(stop)) = (scene, stop) {
                program.shots.insert(scene.into(), stop);
            }
        }
    }
    program.events.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(program)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hook_and_timed_lists_are_parallel_and_bounded() {
        let mut bytes: Vec<u8> = [
            0,
            2,
            1,
            4f32.to_bits(),
            END,
            START,
            0.75f32.to_bits(),
            8,
            9,
            10,
        ]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();
        assert_eq!(
            timeline(&bytes).unwrap(),
            (4., vec![(4., 8), (0., 9), (0.75, 10)])
        );
        for n in 0..bytes.len() {
            assert!(timeline(&bytes[..n]).is_err());
        }
        bytes[24..28].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(timeline(&bytes).is_err());
        bytes[8..12].fill(0xff);
        assert!(timeline(&bytes).is_err());
    }

    #[test]
    #[ignore = "requires installed PC track via NFS_MW_ROOT"]
    fn installed_breaker_controllers() -> Result<()> {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
        let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
        let catalog = Catalog::load(&track, &attributes)?;
        let gas = catalog.get(0xf30b497b).unwrap();
        assert_eq!(gas.name, "gasstationroof_seq");
        assert_eq!(gas.mass, 100_000.);
        assert!(gas.effects().any(|(t, n)| t > 0. && n == "exp_gasstation"));
        let shot = gas.shot("WMGasStation").unwrap();
        assert!((shot.at - 1. / 15.).abs() < 0.0001);
        assert_eq!((shot.radius, shot.seconds), (16., 5.));
        let radio = catalog.get(0x261d6959).unwrap();
        assert!(radio.shot("WMGasStation").is_none());
        assert_eq!(radio.shot("WMGate").unwrap().radius, 24.);
        assert_eq!(radio.shot("WMRadioTower").unwrap().radius, 20.);
        assert!(radio.shot("WMAmphitheatre").unwrap().at > radio.shot("WMStripMall").unwrap().at);
        let water = catalog.get(0xc06a183f).unwrap();
        let (at, marker, _) = water
            .effect_markers()
            .find(|(_, _, name)| *name == "fountain1")
            .unwrap();
        assert!((at - 1.62).abs() < 0.001);
        assert!((water.effect_stop(marker, at).unwrap() - 7.9533).abs() < 0.001);
        assert!(catalog.marker(0x002a0e3f, marker).is_some());
        let roof = catalog.get(0xf1a2688a).unwrap();
        assert_eq!(roof.name, "donutshoproof_seq");
        assert!(roof.triggers.contains(&0x758df920));
        assert!(!roof.triggers.contains(&0x4867478b));
        assert!(roof.shot("WMTorusRoofShop").is_some());
        assert!(catalog
            .get(0xa8a927e2)
            .unwrap()
            .shot("WMTorusRoofShop")
            .is_none());
        for (attr, solid, collision, count) in [
            (0xf30b497b, 0x19796724, 0x969bfe7b, 11),
            (0xc06a183f, 0x8aaebdbf, 0x002a0e3f, 12),
            (0xf1a2688a, 0xa13882ce, 0x866cfdf6, 3),
            (0xf1a2688a, 0x06362591, 0x6ec75999, 2),
            (0xf93cd579, 0x3076d507, 0x8c9b71c9, 8),
        ] {
            let p = catalog.get(attr).unwrap();
            let parts = catalog.parts(solid, collision, p);
            assert_eq!(parts.len(), count, "{}", p.name);
            for part in parts {
                assert!(part.mass > 0. && part.half_extents.min_element() > 0.);
                assert!(part.rotation.is_normalized() && part.local_center.is_finite());
                assert!(catalog.marker(collision, part.marker).is_some());
            }
        }
        Ok(())
    }
}
