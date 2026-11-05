//! Installed glasstrail1 emitter profiles. No invented emitter defaults.
use std::{error::Error, path::Path};

pub const GLASS_EMITTERS: [u32; 4] = [0x969a_c15a, 0x746d_82d5, 0xf4c0_ddc9, 0x2c6f_c730];
pub const GLASS_GROUP: u32 = 0xb14a_8cf9;

#[derive(Clone, Debug)]
pub struct ParticleProfile {
    pub key: u32,
    pub source_offset: usize,
    /// Exact dense B30B18AF bytes; offsets are documented in PARTICLE-NATIVE.md.
    pub raw: [u8; 0x118],
}
impl ParticleProfile {
    pub fn word(&self, offset: usize) -> u32 {
        u32::from_le_bytes(
            self.raw[offset..offset + 4]
                .try_into()
                .expect("profile offset"),
        )
    }
    pub fn scalar(&self, offset: usize) -> f32 {
        f32::from_bits(self.word(offset))
    }
    pub fn vector(&self, offset: usize) -> [f32; 4] {
        std::array::from_fn(|i| self.scalar(offset + 4 * i))
    }
    pub fn texture_key(&self) -> u32 {
        self.word(0x98)
    }
}

pub fn load(root: &Path) -> Result<Vec<ParticleProfile>, Box<dyn Error>> {
    decode(&std::fs::read(root.join("GLOBAL/attributes.bin"))?)
}

pub fn decode(data: &[u8]) -> Result<Vec<ParticleProfile>, Box<dyn Error>> {
    let (group, _) = crate::attribute_layout::record_layout(data, GLASS_GROUP, 0xaba8_6e60, 0x88)?;
    // Native group dense +00 is capacity/count, +04 stride; references start +08.
    if u16::from_le_bytes(group[2..4].try_into()?) != 4
        || u32::from_le_bytes(group[4..8].try_into()?) != 12
    {
        return Err("unsupported glasstrail1 group layout".into());
    }
    let mut profiles = Vec::new();
    for (i, key) in GLASS_EMITTERS.into_iter().enumerate() {
        let row = &group[8 + i * 12..20 + i * 12];
        if u32::from_le_bytes(row[0..4].try_into()?) != 0xb30b_18af
            || u32::from_le_bytes(row[4..8].try_into()?) != key
        {
            return Err("unsupported glasstrail1 emitter reference".into());
        }
        let (layout, source_offset) =
            crate::attribute_layout::record_layout(data, key, 0xb30b_18af, 0x118)?;
        let profile = ParticleProfile {
            key,
            source_offset,
            raw: layout.try_into()?,
        };
        for offset in (0..0x90).step_by(4).chain([
            0xa4, 0xa8, 0xb8, 0xbc, 0xc0, 0xc4, 0xcc, 0xd0, 0xd4, 0xd8, 0xdc, 0xe8, 0xec, 0xf0,
            0xf4, 0xf8, 0x100, 0x104, 0x108,
        ]) {
            if !profile.scalar(offset).is_finite() {
                return Err("nonfinite original particle field".into());
            }
        }
        if profile.word(0xc8) != 0
            || profile.word(0x10c) != 0
            || profile.raw[0x114] != 0
            || profile.scalar(0xbc) <= 0.
            || profile.scalar(0xcc) != 0.
            || profile.scalar(0xf4) != 0.
        {
            return Err("unsupported glasstrail1 emission/orientation profile".into());
        }
        profiles.push(profile);
    }
    Ok(profiles)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires installed original game"]
    fn installed_glass_emitters_are_exact_and_bounded() {
        let profiles = load(Path::new(r"D:\NFS MW\Need for Speed Most Wanted 2005")).unwrap();
        assert_eq!(
            profiles.iter().map(|p| p.key).collect::<Vec<_>>(),
            GLASS_EMITTERS
        );
        assert_eq!(
            profiles
                .iter()
                .map(ParticleProfile::texture_key)
                .collect::<Vec<_>>(),
            [0x8aa12c5f, 0x0384c271, 0xc9678ba8, 0x8aa12c5f]
        );
    }
}
