//! Installed environmental emitter profiles and their original group bindings.
use std::{error::Error, path::Path};

pub const GLASS_EMITTERS: [u32; 4] = [0x969a_c15a, 0x746d_82d5, 0xf4c0_ddc9, 0x2c6f_c730];
pub const GLASS_GROUP: u32 = 0xb14a_8cf9;
pub const COIN_EMITTERS: [u32; 2] = [0x12939cf4, 0x746d82d5];
pub const WOOD_DUST_EMITTERS: [u32; 2] = [0x746d82d5, 0xd32a536a];
pub const HIT_DUST_EMITTERS: [u32; 1] = [0x746d82d5];
pub const SPARK_EMITTERS: [u32; 3] = [0xe1fc8a96, 0xbddb97e4, 0x087456de];
pub const LARGE_SPARK_EMITTERS: [u32; 3] = [0x384dcc64, 0xeb53451f, 0xb54ff087];
pub const WATER_GROUP: u32 = 0x898e_e059;
pub const WATER_EFFECT: u32 = 0x9379_3a27;
pub const WATER_EMITTERS: [u32; 4] = [0xff86_e59c, 0x5a29_7789, 0x3283_9674, 0x6cff_6f55];
/// Inherited Effects/default a9402c33, evaluated by 768980 as a Horner cubic.
/// Stored coefficient order is constant, linear, quadratic, cubic.
pub const WATER_STRENGTH_COEFFICIENTS: [f32; 4] = [0., 1., 0., 0.];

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
    decode_group(data, GLASS_GROUP, GLASS_EMITTERS)
}

pub fn load_water(root: &Path) -> Result<Vec<ParticleProfile>, Box<dyn Error>> {
    decode_water(&std::fs::read(root.join("GLOBAL/attributes.bin"))?)
}

pub fn decode_water(data: &[u8]) -> Result<Vec<ParticleProfile>, Box<dyn Error>> {
    let profiles = decode_group(data, WATER_GROUP, WATER_EMITTERS)?;
    for p in &profiles {
        // These resources use the ordinary vector velocity/acceleration branch,
        // no animated atlas, and explicit one-shot termination. Acceleration is
        // nonzero: a consumer must retain dense +70/+10, not the glass shortcut.
        if p.word(0x90) != 0
            || p.word(0x94) != 0
            || p.scalar(0xf0) != 0.
            || p.scalar(0x108) != 0.
            || p.raw[0x112] != 1
        {
            return Err("unsupported water-barrel particle motion profile".into());
        }
    }
    Ok(profiles)
}

pub fn load_coin(root: &Path) -> Result<Vec<ParticleProfile>, Box<dyn Error>> {
    decode_group(
        &std::fs::read(root.join("GLOBAL/attributes.bin"))?,
        0x102985e8,
        COIN_EMITTERS,
    )
}

pub fn load_wood_dust(root: &Path) -> Result<Vec<ParticleProfile>, Box<dyn Error>> {
    let data = std::fs::read(root.join("GLOBAL/attributes.bin"))?;
    let wood = decode_group(&data, 0x1c27e839, WOOD_DUST_EMITTERS)?;
    let hit = decode_group(&data, 0xa6d64ac8, HIT_DUST_EMITTERS)?;
    if wood[0].raw != hit[0].raw
        || wood[1].texture_key() != 0xfbbc7865
        || wood[1].word(0x90) != 4
        || wood[1].word(0x94) != 0x10a
    {
        return Err("unsupported wood dust emitter or texture atlas".into());
    }
    Ok(wood)
}

pub fn load_light_sparks(root: &Path) -> Result<Vec<ParticleProfile>, Box<dyn Error>> {
    decode_group(
        &std::fs::read(root.join("GLOBAL/attributes.bin"))?,
        0x8566e9e3,
        SPARK_EMITTERS,
    )
}

pub fn load_large_sparks(root: &Path) -> Result<Vec<ParticleProfile>, Box<dyn Error>> {
    decode_group(
        &std::fs::read(root.join("GLOBAL/attributes.bin"))?,
        0xb6db8816,
        LARGE_SPARK_EMITTERS,
    )
}

fn decode_group<const N: usize>(
    data: &[u8],
    key: u32,
    emitters: [u32; N],
) -> Result<Vec<ParticleProfile>, Box<dyn Error>> {
    let attributes =
        crate::attribute_layout::AttributeIndex::new(data, &[0xaba8_6e60, 0xb30b_18af])?;
    let profiles = read_group(&attributes, key)?;
    if !profiles.iter().map(|p| p.key).eq(emitters) {
        return Err("unsupported original emitter reference".into());
    }
    Ok(profiles)
}

/// CARP particle names and their lowercase Attrib hashes in the Effects
/// collection. Resolve the actual groups and emitter order at load time.
const BREAKER_EFFECTS: &[(&str, u32)] = &[
    ("dustfall_md1", 0xb6d4_e7f3),
    ("dustfall_lg1", 0xf99c_8d72),
    ("dust_exp_lg1", 0x294e_68dd),
    ("dustbillow_lg1", 0x953f_c63c),
    ("dustbillow_md1", 0xf2e2_9ed9),
    ("waterbarrel_lg1", 0x5622_bef4),
    ("sprkdir_lg1", 0xc101_294d),
    ("glasstrail1", 0xed9d_bd4d),
    ("firearea1", 0xa824_e021),
    ("exp_lg2", 0xd106_3a9c),
    ("exp_gasstation", 0x0a1e_fbed),
    ("fountain1", 0x06ad_bcb7),
    ("hitdust1", 0x8249_2b58),
    ("wooddust1", 0xe2ff_9bc0),
];

pub fn load_breakers(
    root: &Path,
) -> Result<Vec<(&'static str, Vec<ParticleProfile>)>, Box<dyn Error>> {
    const EFFECTS: u32 = 0xebce_e74c;
    const GROUP: u32 = 0xaba8_6e60;
    let data = std::fs::read(root.join("GLOBAL/attributes.bin"))?;
    let index =
        crate::attribute_layout::AttributeIndex::new(&data, &[EFFECTS, GROUP, 0xb30b_18af])?;
    let mut groups = Vec::with_capacity(BREAKER_EFFECTS.len());
    for &(name, id) in BREAKER_EFFECTS {
        let reference = index
            .inherited_field(id, EFFECTS, GROUP, 8)?
            .ok_or_else(|| format!("missing breaker effect reference {name}"))?;
        if reference[..4] != GROUP.to_le_bytes() {
            return Err(format!("invalid breaker effect group for {name}").into());
        }
        let key = u32::from_le_bytes(reference[4..].try_into()?);
        let profiles = read_group(&index, key)?;
        // Unit event vectors drive all of these references at full strength.
        let coefficients = index
            .inherited_field(id, EFFECTS, 0xa940_2c33, 16)?
            .ok_or("missing effect strength")?;
        let strength: f32 = coefficients
            .chunks_exact(4)
            .map(|v| f32::from_le_bytes(v.try_into().unwrap()))
            .sum();
        if !strength.is_finite()
            || strength < 1.
            || profiles.iter().any(|p| {
                !matches!(p.word(0x90), 0 | 2 | 4)
                    || !(0. ..=32.).contains(&p.scalar(0xb8))
                    || !(0. ..=200.).contains(&p.scalar(0xc4))
            })
        {
            return Err(format!("unsupported breaker effect {name}").into());
        }
        groups.push((name, profiles));
    }
    Ok(groups)
}

fn read_group(
    attributes: &crate::attribute_layout::AttributeIndex<'_>,
    key: u32,
) -> Result<Vec<ParticleProfile>, Box<dyn Error>> {
    let (group, _) = attributes.layout(key, 0xaba8_6e60, 0x88)?;
    // Native group dense +00 is capacity/count, +04 stride; references start +08.
    let count = usize::from(u16::from_le_bytes(group[2..4].try_into()?));
    if count == 0
        || count > (group.len() - 8) / 12
        || u32::from_le_bytes(group[4..8].try_into()?) != 12
    {
        return Err("unsupported original particle group layout".into());
    }
    let mut profiles = Vec::new();
    for row in group[8..].chunks_exact(12).take(count) {
        if u32::from_le_bytes(row[0..4].try_into()?) != 0xb30b_18af {
            return Err("unsupported original emitter reference".into());
        }
        let key = u32::from_le_bytes(row[4..8].try_into()?);
        let (layout, source_offset) = attributes.layout(key, 0xb30b_18af, 0x118)?;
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
        let forward_speed = profile.scalar(0xf0);
        let speed_base = forward_speed - forward_speed * profile.scalar(0x100);
        if profile.word(0xc8) != 0
            // 509b30 selects the alternate direction generator at +10c
            // only on the nonzero forward-speed branch. The spark uses
            // ordinary vector velocity (+f0 == 0).
            || (profile.word(0x10c) != 0 && speed_base != 0.)
            || profile.raw[0x114] != 0
            || profile.scalar(0xbc) <= 0.
            || profile.scalar(0xcc) != 0.
            || profile.scalar(0xf4) != 0.
        {
            return Err("unsupported original emission/orientation profile".into());
        }
        profiles.push(profile);
    }
    Ok(profiles)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires original assets via NFS_MW_ROOT"]
    fn installed_breaker_effects_bind_existing_textures() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let groups = load_breakers(&root).unwrap();
        let mut keys = std::collections::BTreeSet::new();
        for (name, profiles) in groups {
            for p in profiles {
                keys.insert(p.texture_key());
                assert_eq!(p.scalar(0xb8) == 0., name == "fountain1", "{name}");
            }
        }
        let keys = keys.into_iter().collect::<Vec<_>>();
        let textures =
            crate::destruction_particle_textures::load_selected(&root, &keys).unwrap();
        assert_eq!(textures.len(), 14);
        assert_eq!(textures[&0x8176_e13f].name, "FX_GLOW01_ADDITIVE");
    }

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

    #[test]
    #[ignore = "requires installed original game"]
    fn installed_water_emitters_retain_acceleration_and_original_textures() {
        let root = Path::new(r"D:\NFS MW\Need for Speed Most Wanted 2005");
        let data = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
        let profiles = decode_water(&data).unwrap();
        assert_eq!(
            profiles.iter().map(|p| p.key).collect::<Vec<_>>(),
            WATER_EMITTERS
        );
        assert_eq!(
            profiles
                .iter()
                .map(ParticleProfile::texture_key)
                .collect::<Vec<_>>(),
            [0xa8f05a25, 0x0384c271, 0xcd721cc9, 0xa8f05a25]
        );
        assert_eq!(profiles[0].vector(0x70), [0., 0., -3., 0.]);
        assert_eq!(profiles[0].vector(0x10), [0., 0., -2., 0.]);
        for p in profiles {
            let mut changed = data.clone();
            changed[p.source_offset + 0x114] = 1;
            assert!(decode_water(&changed).is_err());
        }
    }
}
