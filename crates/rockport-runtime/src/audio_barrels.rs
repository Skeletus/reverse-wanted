//! Original smackable contact sounds, material severity ranges and Stitch registry layers.
//! Resource reads and inheritance traversal are prepared outside the audio callback.
use super::{EnvironmentRequest, MAX_LAYERS};
use crate::{
    audio_assets::AudioVlt,
    audio_environment_event::{collision_packet, EnvironmentOwnerControls, EnvironmentRandom},
};
use nfsmw_formats::effect_registry::{self, Descriptor};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
pub struct BarrelAudioProfile {
    description_flags: u32,
    descriptors: Vec<Vec<Descriptor>>,
    severity_range: [f32; 2],
    gain_q15: [i32; 4],
    selection: StitchSelection,
    strength_curve: [f32; 4],
}
struct StitchSelection {
    counter: u32,
    random: EnvironmentRandom,
    initial_seed: u32,
}
impl StitchSelection {
    fn new(seed: u32) -> Self {
        Self {
            counter: 0,
            random: EnvironmentRandom::new(seed),
            initial_seed: seed,
        }
    }
    fn reset(&mut self) {
        *self = Self::new(self.initial_seed);
    }
}
fn word(b: &[u8], at: usize) -> Result<u32, String> {
    Ok(u32::from_le_bytes(
        b.get(at..at.checked_add(4).ok_or("attribute overflow")?)
            .ok_or("truncated effect attribute")?
            .try_into()
            .unwrap(),
    ))
}
type Records = BTreeMap<(u32, u32), usize>;
fn field(
    records: &Records,
    v: &AudioVlt<'_>,
    mut node: u32,
    class: u32,
    key: u32,
) -> Result<Option<usize>, String> {
    let mut seen = BTreeSet::new();
    while node != 0 && seen.len() < 64 && seen.insert(node) {
        let r = *records
            .get(&(node, class))
            .ok_or("missing original collision audio record")?;
        let count = word(v.v, r + 12)? as usize;
        let prefix = word(v.v, r + 24)? as usize;
        if count > 1024 || prefix > 1024 {
            return Err("invalid effect attribute bounds".into());
        }
        for at in (r + 32 + prefix * 4..r + 32 + prefix * 4 + count * 12).step_by(12) {
            if word(v.v, at)? == key {
                return Ok(Some(at + 4));
            }
        }
        node = word(v.v, r + 8)?;
    }
    if node != 0 {
        return Err("cyclic effect inheritance".into());
    }
    Ok(None)
}
fn material_rows(
    records: &Records,
    v: &AudioVlt<'_>,
    attribute: u32,
    material_field: u32,
) -> Result<impl ExactSizeIterator<Item = usize> + Clone, String> {
    let slot = field(records, v, attribute, 0xce70d7db, material_field)?
        .ok_or("missing prop contact effects")?;
    let at = v.resolve(0, slot, 8)?;
    let count = (word(v.a, at)? >> 16) as usize;
    let capacity = (word(v.a, at)? & 65535) as usize;
    if count > capacity || capacity > 64 || word(v.a, at + 4)? != 32 {
        return Err("invalid prop material rows".into());
    }
    v.resolve(0, slot, 8 + capacity * 32)?;
    Ok((0..count).map(move |i| at + 8 + i * 32))
}

#[derive(Default)]
struct WorldContactSounds {
    /// The same inherited data row is shared by all owners that reference it.
    owners: BTreeMap<(u32, u32), BTreeMap<u32, usize>>,
    sounds: BTreeMap<usize, Option<BarrelAudioProfile>>,
    surface_parents: BTreeMap<u32, u32>,
}
impl WorldContactSounds {
    fn load(
        records: &Records,
        v: &AudioVlt<'_>,
        registry: &[Descriptor],
        seed: u32,
    ) -> Result<Self, String> {
        let mut world = Self::default();
        for (&(node, class), &at) in records {
            if class == 0xfb111fef {
                world.surface_parents.insert(node, word(v.v, at + 8)?);
            }
            if class != 0xce70d7db {
                continue;
            }
            for material_field in [0xe3167336, 0xd9c6cdfd] {
                let Ok(rows) = material_rows(records, v, node, material_field) else {
                    continue;
                };
                let mut materials = BTreeMap::new();
                for row in rows {
                    let material = word(v.a, row + 4)?;
                    materials.entry(material).or_insert(row);
                    world.sounds.entry(row).or_insert_with(|| {
                        BarrelAudioProfile::from_row(records, v, registry, row, seed).ok()
                    });
                }
                world.owners.insert((node, material_field), materials);
            }
        }
        Ok(world)
    }
    fn resolve(
        &self,
        attribute: u32,
        material_field: u32,
        mut material: u32,
    ) -> Option<&BarrelAudioProfile> {
        let rows = self.owners.get(&(attribute, material_field))?;
        // 6a7820 initializes the default, then walks surface collection
        // parents using 6e9700 until the first explicit material match.
        for _ in 0..64 {
            if let Some(row) = rows.get(&material) {
                return self.sounds.get(row)?.as_ref();
            }
            let Some(&parent) = self.surface_parents.get(&material) else {
                break;
            };
            if parent == 0 {
                break;
            }
            material = parent;
        }
        self.sounds.get(rows.get(&0xeec2271a)?)?.as_ref()
    }
}

/// Preloaded once outside the simulation and audio callback. The observer at
/// 6a83b0 tries the owner-specific release effect before the 69baf0 observer.
pub(crate) struct PropContactAudio {
    profiles: BTreeMap<u32, BarrelAudioProfile>,
    release_profiles: BTreeMap<u32, BarrelAudioProfile>,
    world: WorldContactSounds,
    selection: StitchSelection,
}
impl PropContactAudio {
    pub(crate) fn load(root: &Path, seed: u32) -> Result<Self, String> {
        let data = std::fs::read(root.join("GLOBAL/attributes.bin")).map_err(|e| e.to_string())?;
        let v = AudioVlt::parse(&data)?;
        let registry = effect_registry::parse(
            &std::fs::read(root.join("GLOBAL/InGameB.bun")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let mut records = Records::new();
        // Sound records can consist entirely of sparse fields; those records
        // carry the sentinel at +28 without a merged-layout relocation.
        for at in (0..v.v.len().saturating_sub(31)).step_by(4) {
            if word(v.v, at + 28)? != 0xeffe_cadd {
                continue;
            }
            let node = word(v.v, at)?;
            let class = word(v.v, at + 4)?;
            if matches!(class, 0xce70d7db | 0xebcee74c | 0xfbffb107 | 0xfb111fef)
                && records.insert((node, class), at).is_some()
            {
                return Err("ambiguous original collision audio layout".into());
            }
        }
        let world = WorldContactSounds::load(&records, &v, &registry, seed)?;
        let mut profiles = BTreeMap::new();
        let mut release_profiles = BTreeMap::new();
        for &(attribute, class) in records.keys() {
            if class != 0xce70d7db {
                continue;
            }
            let Ok(regular) = BarrelAudioProfile::from_attribute(
                &records, &v, &registry, attribute, 0x18915735, seed,
            ) else {
                continue;
            };
            let Ok(release_field) = field(&records, &v, attribute, class, 0xd177bdaa) else {
                continue;
            };
            if release_field.is_some() {
                // Keep owners with an unresolved release override out of this
                // adapter rather than playing their regular sound on release.
                let Ok(special) = BarrelAudioProfile::from_attribute(
                    &records, &v, &registry, attribute, 0xd177bdaa, seed,
                ) else {
                    continue;
                };
                release_profiles.insert(attribute, special);
            }
            profiles.insert(attribute, regular);
        }
        Ok(Self {
            profiles,
            release_profiles,
            world,
            selection: StitchSelection::new(seed),
        })
    }
    pub(crate) fn reset(&mut self) {
        self.selection.reset();
    }
    pub(crate) fn prepare(
        &mut self,
        attribute: u32,
        hit: &nfsmw_vehicle::dynamic_props::PropImpact,
        fixed: bool,
        masses: [f32; 2],
    ) -> Result<Option<EnvironmentRequest>, String> {
        let Some(regular) = self.profiles.get(&attribute) else {
            return Ok(None);
        };
        let speed = hit.relative_velocity.length();
        // 698db7..698e73 sets the same side-specific flag used by WORLD_DETACHED.
        // 6a83b0 uses relative contact speed as the release scalar and delegates
        // to the ordinary observer if that material effect was not dispatched.
        let special = self
            .release_profiles
            .get(&attribute)
            .filter(|profile| hit.released && speed * speed > 1. && profile.normalized(speed) > 0.);
        let (profile, strength) = if let Some(profile) = special {
            (
                profile,
                profile
                    .strength_for_magnitude(profile.normalized(speed))
                    .ok_or("invalid special release strength")?,
            )
        } else {
            (
                regular,
                regular.contact_strength(speed, hit.impulse, fixed, masses[0], masses[1])?,
            )
        };
        self.selection
            .centered(profile, hit.point.to_array(), strength)
    }
    pub(crate) fn prepare_traffic_impact(
        &mut self, position: glam::Vec3, delta_speed: f32,
    ) -> Result<Option<EnvironmentRequest>, String> {
        // Generic installed metal impact row, pending the native chassis material selector.
        let Some(profile) = self.profiles.get(&0xba404853) else {
            return Ok(None);
        };
        let strength = profile.contact_strength(delta_speed, delta_speed, false, 1., 1.)?;
        self.selection.centered(profile, position.to_array(), strength)
    }

    pub(crate) fn prepare_world(
        &mut self,
        attribute: u32,
        mass: f32,
        contact: &nfsmw_vehicle::static_collision::Contact,
    ) -> Result<Option<EnvironmentRequest>, String> {
        if contact.normal_impulse <= 0. || contact.relative_velocity.length_squared() <= 1. {
            return Ok(None);
        }
        // Native CARP rectangle response 699410 and terrain-probe response
        // 697ce0 populate packet kinds 2 and 3 respectively.
        let field = if contact.triangle_id & 0x8000_0000 != 0 {
            0xe3167336
        } else {
            0xd9c6cdfd
        };
        let Some(profile) = self.world.resolve(attribute, field, contact.material) else {
            return Ok(None);
        };
        let strength = profile.contact_strength(
            contact.relative_velocity.length(),
            contact.normal_impulse,
            false,
            mass,
            mass,
        )?;
        self.selection
            .centered(profile, contact.point.to_array(), strength)
    }
}
impl BarrelAudioProfile {
    pub fn load(root: &Path, seed: u32) -> Result<Self, String> {
        PropContactAudio::load(root, seed)?
            .profiles
            .remove(&0x66e51513)
            .ok_or_else(|| "missing supported original barrel audio profile".into())
    }
    fn from_attribute(
        records: &Records,
        v: &AudioVlt<'_>,
        registry: &[Descriptor],
        attribute: u32,
        material_field: u32,
        seed: u32,
    ) -> Result<Self, String> {
        let rows = material_rows(records, v, attribute, material_field)?;
        let car = rows
            .clone()
            .find(|p| word(v.a, *p + 4).ok() == Some(0x99da6531))
            .or_else(|| {
                let mut rows = rows;
                let row = rows.next()?;
                (rows.next().is_none() && word(v.a, row + 4).ok() == Some(0xeec2271a))
                    .then_some(row)
            })
            .ok_or("missing prop carbody row")?;
        Self::from_row(records, v, registry, car, seed)
    }
    fn from_row(
        records: &Records,
        v: &AudioVlt<'_>,
        registry: &[Descriptor],
        row: usize,
        seed: u32,
    ) -> Result<Self, String> {
        if word(v.a, row)? != 0xfb111fef || word(v.a, row + 12)? != 0xebcee74c {
            return Err("unsupported carbody material or Effects class".into());
        }
        let effect = word(v.a, row + 16)?;
        let severity_range =
            [24, 28].map(|i| f32::from_le_bytes(v.a[row + i..row + i + 4].try_into().unwrap()));
        if !severity_range.iter().all(|v| v.is_finite()) || severity_range[1] <= severity_range[0] {
            return Err("invalid carbody contact severity bounds".into());
        }
        let record = *records
            .get(&(effect, 0xebcee74c))
            .ok_or("missing original carbody Effects record")?;
        let curve_slot = field(records, v, effect, 0xebcee74c, 0x15e6552f)?
            .ok_or("missing original audio strength curve")?;
        let curve_at = v.resolve(0, curve_slot, 16)?;
        let mut strength_curve = [0.; 4];
        for (i, coefficient) in strength_curve.iter_mut().enumerate() {
            *coefficient = f32::from_bits(word(v.a, curve_at + i * 4)?);
            if !coefficient.is_finite() {
                return Err("invalid prop audio strength curve".into());
            }
        }
        let layout = v.resolve(0, record + 28, 16)?;
        if word(v.a, layout)? != 0xfbffb107 || word(v.a, layout + 4)? == 0 {
            return Err("unverified prop sound class/reference".into());
        }
        let node = word(v.a, layout + 4)?;
        let class = word(v.a, layout)?;
        let mut descriptors = Vec::new();
        for key in [0xc15856df, 0xdadb5580, 0xc9218f8c, 0xefbca3c9] {
            let Some(slot) = field(records, v, node, class, key)? else {
                break;
            };
            let at = v.resolve(0, slot, 8)?;
            let capacity = u16::from_le_bytes(v.a[at..at + 2].try_into().unwrap()) as usize;
            let count = u16::from_le_bytes(v.a[at + 2..at + 4].try_into().unwrap()) as usize;
            if count == 0 {
                break;
            }
            if count > capacity || capacity > 64 || word(v.a, at + 4)? != 4 {
                return Err("invalid prop intensity array".into());
            }
            v.resolve(0, slot, 8 + capacity * 4)?;
            let mut choices = Vec::with_capacity(count);
            for i in 0..count {
                let ordinal = word(v.a, at + 8 + i * 4)? as usize;
                let d = registry
                    .iter()
                    .find(|d| d.category == 0 && d.ordinal == ordinal)
                    .ok_or("missing prop registry ordinal")?;
                if d.items.is_empty()
                    || d.items.len() > MAX_LAYERS
                    || d.items.iter().any(|r| r[0] >> 8 != 0)
                {
                    return Err("unsupported prop registry layers".into());
                }
                choices.push(d.clone());
            }
            descriptors.push(choices);
        }
        // 4c3e80 returns before selection when the first intensity array is absent.
        let gain_slot = field(records, v, node, class, 0xfcc8e754)?.ok_or("missing prop gains")?;
        let gain_at = v.resolve(0, gain_slot, 8)?;
        let gain_q15 = [0, 1, 2, 3].map(|i| {
            i32::from(i16::from_le_bytes(
                v.a[gain_at + i * 2..gain_at + i * 2 + 2]
                    .try_into()
                    .unwrap(),
            ))
        });
        if gain_q15[..descriptors.len()]
            .iter()
            .any(|g| !(0..=32767).contains(g))
        {
            return Err("invalid prop gain".into());
        }
        Ok(Self {
            description_flags: super::description_flags(
                v,
                field(records, v, node, class, 0x09925106)?,
            )?,
            descriptors,
            severity_range,
            gain_q15,
            selection: StitchSelection::new(seed),
            strength_curve,
        })
    }
    /// Native768980 cubic of incoming vector magnitude, clamped0..1.
    pub fn strength_for_magnitude(&self, magnitude: f32) -> Option<f32> {
        if !magnitude.is_finite() || magnitude < 0. {
            return None;
        }
        let [a, b, c, d] = self.strength_curve;
        Some((((magnitude * d + c) * magnitude + b) * magnitude + a).clamp(0., 1.))
    }
    pub fn reset(&mut self) {
        self.selection.reset();
    }
    pub fn descriptor_ordinals(&self) -> [Vec<usize>; 2] {
        [0, 1].map(|i| {
            self.descriptors
                .get(i)
                .into_iter()
                .flatten()
                .map(|d| d.ordinal)
                .collect()
        })
    }
    fn normalized(&self, scalar: f32) -> f32 {
        let [min, max] = self.severity_range;
        ((scalar - min) / (max - min)).clamp(0., 1.)
    }
    /// Native698c37/698cb1: fixed recipient uses the other body's inverse mass.
    /// Native6a7bd0 requires relative speed squared >1, then normalizes by the material row.
    pub fn contact_strength(
        &self,
        speed: f32,
        impulse: f32,
        fixed: bool,
        mass: f32,
        other_mass: f32,
    ) -> Result<f32, String> {
        if [speed, impulse, mass, other_mass]
            .iter()
            .any(|x| !x.is_finite() || *x < 0.)
        {
            return Err("invalid prop contact scalar".into());
        }
        let mass = if fixed { other_mass } else { mass };
        if speed * speed <= 1. || mass <= 0. {
            return Ok(0.);
        }
        let normalized = self.normalized(impulse / mass);
        if normalized <= 0. {
            return Ok(0.);
        }
        self.strength_for_magnitude(normalized)
            .ok_or_else(|| "invalid prop effect strength".into())
    }
    /// `owner` describes explicit host spatial controls before original inherited
    /// Effects gain. Strength0 suppresses the native audio branch. No velocity
    /// to-strength curve is guessed here; the dispatcher supplies its result.
    pub fn prepare_barrel(
        &mut self,
        world_position: [f32; 3],
        strength: f32,
        owner: EnvironmentOwnerControls,
        stereo_gain: [f32; 2],
    ) -> Result<Option<EnvironmentRequest>, String> {
        self.selection.prepare(
            &self.descriptors,
            self.description_flags,
            &self.gain_q15,
            world_position,
            strength,
            owner,
            stereo_gain,
        )
    }
}
impl StitchSelection {
    fn centered(
        &mut self,
        profile: &BarrelAudioProfile,
        position: [f32; 3],
        strength: f32,
    ) -> Result<Option<EnvironmentRequest>, String> {
        let owner = EnvironmentOwnerControls {
            gain_q15: 32767,
            pitch_offset_q12: 0,
            pan_offset: 0,
            raw_control7: 0,
        };
        self.prepare(
            &profile.descriptors,
            profile.description_flags,
            &profile.gain_q15,
            position,
            strength,
            owner,
            [1.; 2],
        )
    }
    fn prepare(
        &mut self,
        descriptors: &[Vec<Descriptor>],
        description_flags: u32,
        gain_q15: &[i32; 4],
        world_position: [f32; 3],
        strength: f32,
        mut owner: EnvironmentOwnerControls,
        stereo_gain: [f32; 2],
    ) -> Result<Option<EnvironmentRequest>, String> {
        if !strength.is_finite()
            || world_position.iter().any(|v| !v.is_finite())
            || stereo_gain
                .iter()
                .any(|v| !v.is_finite() || *v < 0. || *v > 1.)
        {
            return Err("invalid prop audio context".into());
        }
        if strength <= 0. || descriptors.is_empty() {
            return Ok(None);
        }
        self.counter = self.counter.wrapping_add(1);
        let band = (strength.clamp(0., 1.) * (descriptors.len() - 1) as f32 + 0.5) as usize;
        let choices = &descriptors[band];
        let descriptor = &choices[self.counter as usize % choices.len()];
        owner.gain_q15 = owner.gain_q15.wrapping_mul(gain_q15[band]) >> 15;
        let mut packets = [[0; 10]; MAX_LAYERS];
        for (i, packet) in packets.iter_mut().enumerate().take(descriptor.items.len()) {
            *packet = collision_packet(descriptor, i, owner, &mut self.random)?;
        }
        let mut layer_priority = [0; MAX_LAYERS];
        for (priority, row) in layer_priority.iter_mut().zip(&descriptor.items) {
            *priority = row[7] as u8;
        }
        Ok(Some(EnvironmentRequest {
            intensity: (strength.clamp(0., 1.) * 127.) as u8,
            layer_priority,
            description_flags,
            packets,
            count: descriptor.items.len(),
            stereo_gain,
            world_position,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> BarrelAudioProfile {
        BarrelAudioProfile {
            description_flags: 2,
            descriptors: Default::default(),
            gain_q15: [23000, 27000, 0, 0],
            severity_range: [1., 10.],
            selection: StitchSelection::new(1),
            strength_curve: [0., 2., -1., 0.],
        }
    }
    #[test]
    fn native_barrel_contact_thresholds_fixed_mass_and_curve() {
        let p = fixture();
        assert_eq!(
            p.contact_strength(1., 7000., false, 700., 1500.).unwrap(),
            0.
        );
        assert_eq!(
            p.contact_strength(2., 700., false, 700., 1500.).unwrap(),
            0.
        );
        assert_eq!(
            p.contact_strength(2., 7000., false, 700., 1500.).unwrap(),
            1.
        );
        assert_eq!(
            p.contact_strength(2., 1500., true, 700., 1500.).unwrap(),
            0.
        );
        assert_eq!(
            p.contact_strength(2., 15000., true, 700., 1500.).unwrap(),
            1.
        );
        assert!((p.contact_strength(2., 3850., false, 700., 1500.).unwrap() - 0.75).abs() < 1e-6);
        assert!(p
            .contact_strength(f32::NAN, 7000., false, 700., 1500.)
            .is_err());
    }
    #[test]
    #[ignore = "requires installed original barrel Effects, registry and bank"]
    fn original_barrel_mapping_bands_reset_and_offline_pcm() {
        let root = std::env::var("NFS_MW_ROOT")
            .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let mut p = BarrelAudioProfile::load(Path::new(&root), 1).unwrap();
        assert_eq!(
            p.descriptor_ordinals(),
            [vec![602, 603, 604], vec![605, 606, 607]]
        );
        let owner = EnvironmentOwnerControls {
            gain_q15: 32767,
            pitch_offset_q12: 0,
            pan_offset: 0,
            raw_control7: 0,
        };
        assert!(p
            .prepare_barrel([0.; 3], 0., owner, [1.; 2])
            .unwrap()
            .is_none());
        let low = p
            .prepare_barrel([0.; 3], 0.499, owner, [1.; 2])
            .unwrap()
            .unwrap();
        assert_eq!(
            low.packets[..low.count]
                .iter()
                .map(|p| p[1])
                .collect::<Vec<_>>(),
            [152, 169, 168, 170]
        );
        p.reset();
        let high = p
            .prepare_barrel([0.; 3], 0.5, owner, [1.; 2])
            .unwrap()
            .unwrap();
        assert_eq!(
            high.packets[..high.count]
                .iter()
                .map(|p| p[1])
                .collect::<Vec<_>>(),
            [97, 134, 170, 168, 168, 152, 153]
        );
        p.reset();
        let repeat = p
            .prepare_barrel([0.; 3], 0.5, owner, [1.; 2])
            .unwrap()
            .unwrap();
        assert_eq!(high.packets, repeat.packets);
        let (mut renderer, sender) =
            crate::audio_environment::EnvironmentRenderer::load(Path::new(&root), 48000).unwrap();
        for request in [low, high] {
            assert!(sender.publish(request));
            renderer.begin_buffer();
            let mut energy = 0.;
            for _ in 0..48000 * 8 {
                let frame = renderer.next_stereo();
                assert!(frame.iter().all(|v| v.is_finite()));
                energy += frame[0] * frame[0];
            }
            assert!(energy > 0.);
            assert_eq!(renderer.active_voices(), 0);
        }
    }
    #[test]
    #[ignore = "requires installed original smackable attributes, registry and ABK"]
    fn installed_prop_contact_profiles_render_all_registry_variants() {
        let root = std::env::var("NFS_MW_ROOT")
            .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let mut catalog = PropContactAudio::load(Path::new(&root), 1).unwrap();
        let (mut renderer, sender) =
            crate::audio_environment::EnvironmentRenderer::load(Path::new(&root), 48000).unwrap();
        let controls = EnvironmentOwnerControls {
            gain_q15: 32767,
            pitch_offset_q12: 0,
            pan_offset: 0,
            raw_control7: 0,
        };
        // Offline admission is broad enough to include currently unplaced
        // smackable records. Exercise every supported profile and every band.
        assert_eq!(catalog.profiles.len(), 181);
        assert_eq!(catalog.release_profiles.len(), 12);
        assert_eq!(catalog.world.owners.len(), 362);
        assert_eq!(catalog.world.sounds.len(), 158);
        assert!(catalog.world.sounds.values().all(Option::is_some));
        let contact_profiles = catalog
            .profiles
            .iter_mut()
            .chain(catalog.release_profiles.iter_mut())
            .map(|(&key, profile)| (key, profile));
        let world_profiles = catalog
            .world
            .sounds
            .iter_mut()
            .map(|(&row, profile)| (row as u32, profile.as_mut().unwrap()));
        let mut rendered_variants = 0;
        for (key, profile) in contact_profiles.chain(world_profiles) {
            let band_count = profile.descriptors.len();
            for band in 0..band_count {
                let strength = if band_count == 1 {
                    1.
                } else {
                    (band as f32 / (band_count - 1) as f32).max(0.01)
                };
                for _ in 0..profile.descriptors[band].len() {
                    let request = profile
                        .prepare_barrel([0.; 3], strength, controls, [1.; 2])
                        .unwrap()
                        .unwrap();
                    assert!(sender.publish(request));
                    renderer.begin_buffer();
                    let mut audible = false;
                    for _ in 0..48000 * 8 {
                        let [l, r] = renderer.next_stereo();
                        assert!(l.is_finite() && r.is_finite());
                        audible |= l != 0. || r != 0.;
                        if renderer.active_voices() == 0 && audible {
                            break;
                        }
                    }
                    assert!(audible, "silent attribute {key:08x}, band {band}");
                    assert_eq!(renderer.active_voices(), 0);
                    rendered_variants += 1;
                }
            }
        }
        assert_eq!(rendered_variants, 1449 + 1092);
        assert!(catalog.profiles[&0x7038527a].descriptors.is_empty());
        let cone = &catalog.profiles[&0x390ca828];
        assert_eq!(cone.severity_range, [1., 16.]);
        assert_eq!(catalog.profiles[&0xeb88e132].severity_range, [1., 10.]);
        assert_eq!(catalog.profiles[&0x93e91d61].descriptors.len(), 3);
        assert_eq!(catalog.profiles[&0xe431296c].descriptors.len(), 1);
        let post = &catalog.profiles[&0x014a1c7d];
        let post_release = &catalog.release_profiles[&0x014a1c7d];
        assert_eq!(post.severity_range, [1., 15.]);
        assert_eq!(post_release.severity_range, [0., 8.]);
        assert_eq!(
            post.descriptor_ordinals(),
            post_release.descriptor_ordinals()
        );
        let mut hit = nfsmw_vehicle::dynamic_props::PropImpact {
            id: 1,
            fraction: 0.5,
            point: glam::Vec3::X,
            normal: glam::Vec3::Z,
            relative_normal_speed: 8.,
            relative_velocity: glam::Vec3::Z * 8.,
            impulse: 0.,
            vehicle_linear_impulse: glam::Vec3::ZERO,
            prop_linear_impulse: glam::Vec3::ZERO,
            vehicle_delta_angular_velocity: glam::Vec3::ZERO,
            prop_delta_angular_velocity: glam::Vec3::ZERO,
            solver_iterations: 1,
            released: true,
        };
        // A zero-impulse fixture isolates the native choice of scalar.
        assert!(catalog
            .prepare(0x014a1c7d, &hit, false, [250., 1300.])
            .unwrap()
            .is_some());
        hit.released = false;
        assert!(catalog
            .prepare(0x014a1c7d, &hit, false, [250., 1300.])
            .unwrap()
            .is_none());
        // A child surface absent from this array must take its parent's
        // explicit row before the collection's default row.
        let surface = |key| catalog.world.resolve(0xa13753eb, 0xd9c6cdfd, key).unwrap();
        assert!(std::ptr::eq(surface(0x7026749c), surface(0x6ca26f9b)));
        assert!(!std::ptr::eq(surface(0x7026749c), surface(0xeec2271a)));
        // Cone has the same world sound reference but different original
        // normalization ranges for a terrain probe and a CARP rectangle.
        let terrain = catalog
            .world
            .resolve(0x390ca828, 0xd9c6cdfd, 0xeec2271a)
            .unwrap();
        let wall = catalog
            .world
            .resolve(0x390ca828, 0xe3167336, 0xeec2271a)
            .unwrap();
        assert_eq!(terrain.severity_range, [1., 5.]);
        assert_eq!(wall.severity_range, [1., 16.]);
        let mut contact = nfsmw_vehicle::static_collision::Contact {
            owner: None,
            point: glam::Vec3::X,
            normal: glam::Vec3::Y,
            penetration: 0.,
            relative_velocity: -glam::Vec3::Y * 10.,
            normal_impulse: 500.,
            tangent_impulse: glam::Vec3::ZERO,
            linear_impulse: glam::Vec3::Y * 500.,
            separation: 0.,
            normal_velocity_target: 0.,
            center_of_mass: glam::Vec3::ZERO,
            angular_impulse: glam::Vec3::ZERO,
            position_correction: glam::Vec3::ZERO,
            solver_iterations: 1,
            sector: 1,
            resource: 1,
            triangle_id: 0,
            material: 0xeec2271a,
        };
        catalog.reset();
        let ground_audio = catalog
            .prepare_world(0x390ca828, 100., &contact)
            .unwrap()
            .unwrap();
        catalog.reset();
        contact.triangle_id = 0x8000_0000;
        let wall_audio = catalog
            .prepare_world(0x390ca828, 100., &contact)
            .unwrap()
            .unwrap();
        // Check the dispatcher against the corresponding material band's packets.
        let expected = |profile: &BarrelAudioProfile| {
            let mut selection = StitchSelection::new(1);
            let strength = profile
                .contact_strength(10., 500., false, 100., 100.)
                .unwrap();
            selection
                .centered(profile, contact.point.to_array(), strength)
                .unwrap()
                .unwrap()
        };
        assert_eq!(
            ground_audio.packets,
            expected(
                catalog
                    .world
                    .resolve(0x390ca828, 0xd9c6cdfd, contact.material)
                    .unwrap()
            )
            .packets
        );
        assert_eq!(
            wall_audio.packets,
            expected(
                catalog
                    .world
                    .resolve(0x390ca828, 0xe3167336, contact.material)
                    .unwrap()
            )
            .packets
        );
    }
    #[test]
    #[ignore = "requires original waterbarrel_sm1 sound registry and bank"]
    fn original_water_release_audio_mapping_and_offline_pcm() {
        let root = std::env::var("NFS_MW_ROOT")
            .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let mut p =
            crate::audio_environment::GlassAudioProfile::load_barrel_release(Path::new(&root), 1)
                .unwrap();
        assert_eq!(p.descriptor_ordinals(), [117, 118, 119]);
        assert_eq!(p.strength_for_magnitude(0.5), Some(0.5));
        let owner = EnvironmentOwnerControls {
            gain_q15: 32767,
            pitch_offset_q12: 0,
            pan_offset: 0,
            raw_control7: 0,
        };
        let request = p
            .prepare_glass([0.; 3], 1., owner, [1.; 2])
            .unwrap()
            .unwrap();
        assert_eq!(
            request.packets[..request.count]
                .iter()
                .map(|p| p[1])
                .collect::<Vec<_>>(),
            [53, 52, 52]
        );
        p.reset();
        assert_eq!(
            request.packets,
            p.prepare_glass([0.; 3], 1., owner, [1.; 2])
                .unwrap()
                .unwrap()
                .packets
        );
        let (mut renderer, sender) =
            crate::audio_environment::EnvironmentRenderer::load(Path::new(&root), 48000).unwrap();
        assert!(sender.publish(request));
        renderer.begin_buffer();
        let mut energy = 0.;
        for _ in 0..48000 * 8 {
            let frame = renderer.next_stereo();
            assert!(frame.iter().all(|v| v.is_finite()));
            energy += frame[0] * frame[0];
        }
        assert!(energy > 0.);
        assert_eq!(renderer.active_voices(), 0);
    }
}
