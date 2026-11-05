//! Source-backed glass Effects/registry join. Loaded outside the audio callback.
use super::{EnvironmentRequest, MAX_LAYERS};
use crate::{
    audio_assets::AudioVlt,
    audio_environment_event::{collision_packet, EnvironmentOwnerControls, EnvironmentRandom},
};
use nfsmw_formats::effect_registry::{self, Descriptor};
use std::{collections::BTreeSet, path::Path};
pub struct GlassAudioProfile {
    descriptors: Vec<Descriptor>,
    gain_q15: i32,
    counter: u32,
    random: EnvironmentRandom,
    initial_seed: u32,
    strength_curve: [f32; 4],
}
fn word(b: &[u8], at: usize) -> Result<u32, String> {
    Ok(u32::from_le_bytes(
        b.get(at..at.checked_add(4).ok_or("attribute overflow")?)
            .ok_or("truncated effect attribute")?
            .try_into()
            .unwrap(),
    ))
}
fn field(v: &AudioVlt<'_>, mut node: u32, class: u32, key: u32) -> Result<Option<usize>, String> {
    let mut seen = BTreeSet::new();
    while node != 0 && seen.len() < 64 && seen.insert(node) {
        let r = v.record(node, class)?;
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
impl GlassAudioProfile {
    /// RNG seed is explicit host session policy; original global stream sharing
    /// and all other sound consumers' random draws are not reproduced.
    pub fn load(root: &Path, seed: u32) -> Result<Self, String> {
        let data = std::fs::read(root.join("GLOBAL/attributes.bin")).map_err(|e| e.to_string())?;
        let v = AudioVlt::parse(&data)?;
        let record = v.record(0xa816216e, 0xebcee74c)?;
        let curve_slot = field(&v, 0xa816216e, 0xebcee74c, 0x15e6552f)?
            .ok_or("missing original glass audio strength curve")?;
        let curve_at = v.resolve(0, curve_slot, 16)?;
        let mut strength_curve = [0.; 4];
        for (i, coefficient) in strength_curve.iter_mut().enumerate() {
            *coefficient = f32::from_bits(word(v.a, curve_at + i * 4)?);
            if !coefficient.is_finite() {
                return Err("invalid glass audio strength curve".into());
            }
        }
        let layout = v.resolve(0, record + 28, 16)?;
        if word(v.a, layout)? != 0xfbffb107 || word(v.a, layout + 4)? != 0x5f2f4074 {
            return Err("unverified glass sound class/reference".into());
        }
        let node = word(v.a, layout + 4)?;
        let class = word(v.a, layout)?;
        let slot = field(&v, node, class, 0xc15856df)?.ok_or("missing glass descriptor array")?;
        let at = v.resolve(0, slot, 8)?;
        let capacity = u16::from_le_bytes(v.a[at..at + 2].try_into().unwrap()) as usize;
        let count = u16::from_le_bytes(v.a[at + 2..at + 4].try_into().unwrap()) as usize;
        if count == 0 || count > capacity || capacity > 64 || word(v.a, at + 4)? != 4 {
            return Err("invalid glass descriptor array".into());
        }
        v.resolve(0, slot, 8 + capacity * 4)?;
        // This declared profile supports the recovered single intensity array.
        // Reject a changed source with additional bands rather than flatten it.
        for key in [0xdadb5580, 0xc9218f8c, 0xefbca3c9] {
            if let Some(slot) = field(&v, node, class, key)? {
                let p = v.resolve(0, slot, 8)?;
                if u16::from_le_bytes(v.a[p + 2..p + 4].try_into().unwrap()) != 0 {
                    return Err("unsupported glass intensity band".into());
                }
            }
        }
        let gain_slot = field(&v, node, class, 0xfcc8e754)?.ok_or("missing original glass gain")?;
        let gain_at = v.resolve(0, gain_slot, 8)?;
        let gain_q15 = i32::from(i16::from_le_bytes(
            v.a[gain_at..gain_at + 2].try_into().unwrap(),
        ));
        if !(0..=32767).contains(&gain_q15) {
            return Err("invalid glass gain".into());
        }
        let registry = effect_registry::parse(
            &std::fs::read(root.join("GLOBAL/InGameB.bun")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        let mut descriptors = Vec::new();
        for i in 0..count {
            let ordinal = word(v.a, at + 8 + i * 4)? as usize;
            let descriptor = registry
                .iter()
                .find(|d| d.category == 0 && d.ordinal == ordinal)
                .ok_or("missing glass registry ordinal")?;
            if descriptor.items.is_empty()
                || descriptor.items.len() > MAX_LAYERS
                || descriptor.items.iter().any(|row| row[0] >> 8 != 0)
            {
                return Err("unsupported glass registry layers".into());
            }
            descriptors.push(descriptor.clone());
        }
        Ok(Self {
            descriptors,
            gain_q15,
            counter: 0,
            random: EnvironmentRandom::new(seed),
            initial_seed: seed,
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
        self.counter = 0;
        self.random = EnvironmentRandom::new(self.initial_seed);
    }
    pub fn descriptor_ordinals(&self) -> Vec<usize> {
        self.descriptors.iter().map(|d| d.ordinal).collect()
    }
    /// `owner` describes explicit host spatial controls before original inherited
    /// Effects gain. Strength0 suppresses the native audio branch. No velocity
    /// to-strength curve is guessed here; the dispatcher supplies its result.
    pub fn prepare_glass(
        &mut self,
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
            return Err("invalid glass audio context".into());
        }
        if strength <= 0. {
            return Ok(None);
        }
        self.counter = self.counter.wrapping_add(1);
        let descriptor = &self.descriptors[self.counter as usize % self.descriptors.len()];
        owner.gain_q15 = owner.gain_q15.wrapping_mul(self.gain_q15) >> 15;
        let mut packets = [[0; 10]; MAX_LAYERS];
        for (i, packet) in packets.iter_mut().enumerate().take(descriptor.items.len()) {
            *packet = collision_packet(descriptor, i, owner, &mut self.random)?;
        }
        Ok(Some(EnvironmentRequest {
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
    #[test]
    #[ignore = "requires installed original glass Effects and collision registry"]
    fn original_glass_join_cycle_and_session_reset() {
        let root = std::env::var("NFS_MW_ROOT")
            .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let mut profile = GlassAudioProfile::load(Path::new(&root), 0).unwrap();
        assert_eq!(profile.descriptor_ordinals(), [111, 112, 113]);
        let owner = EnvironmentOwnerControls {
            gain_q15: 32767,
            pitch_offset_q12: 0,
            pan_offset: 0,
            raw_control7: 0,
        };
        assert!(profile
            .prepare_glass([0.; 3], 0., owner, [1.; 2])
            .unwrap()
            .is_none());
        let first = profile
            .prepare_glass([1., 2., 3.], 1., owner, [1.; 2])
            .unwrap()
            .unwrap();
        assert_eq!(first.count, 7);
        assert_eq!(
            first.packets[..first.count]
                .iter()
                .map(|p| p[1])
                .collect::<Vec<_>>(),
            [78, 84, 87, 84, 87, 84, 87]
        );
        profile.reset();
        let repeat = profile
            .prepare_glass([1., 2., 3.], 1., owner, [1.; 2])
            .unwrap()
            .unwrap();
        assert_eq!(first.packets, repeat.packets);
    }
}
