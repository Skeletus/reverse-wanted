//! Original PC InGameB textures referenced by the bounded glass emitter set.
//! GLOBALB's 3bd00 atlas aliases are not substituted for these direct TPK keys.
use nfsmw_formats::{plain_tpk, texture::Limits};
use nfsmw_render::Texture;
use std::{collections::BTreeMap, error::Error, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub const KEYS: [u32; 3] = [0x0384_c271, 0x8aa1_2c5f, 0xc967_8ba8];
pub const WATER_KEYS: [u32; 3] = [0x0384_c271, 0xa8f0_5a25, 0xcd72_1cc9];

#[derive(Clone, Debug)]
pub struct ParticleTexture {
    pub key: u32,
    pub name: String,
    pub texture: Texture,
    pub descriptor_offset: usize,
    /// Original 124-byte descriptor; retained for additional native consumers.
    pub raw_descriptor: [u8; 124],
    /// Native material consumer 6c6cc0, descriptor byte0x55.
    pub raw_alpha_test: u8,
    /// Native 6c6cc0:1=SRCALPHA/INVSRCALPHA,2=SRCALPHA/ONE.
    pub raw_blend: u8,
}

pub fn load(root: &Path) -> Result<BTreeMap<u32, ParticleTexture>> {
    let path = root.join("GLOBAL/InGameB.bun");
    if path.metadata()?.len() > 32 * 1024 * 1024 {
        return Err("particle texture carrier exceeds cap".into());
    }
    decode(&std::fs::read(path)?)
}

pub fn decode(bytes: &[u8]) -> Result<BTreeMap<u32, ParticleTexture>> {
    decode_selected(bytes, &KEYS)
}

pub fn load_water(root: &Path) -> Result<BTreeMap<u32, ParticleTexture>> {
    let path = root.join("GLOBAL/InGameB.bun");
    if path.metadata()?.len() > 32 * 1024 * 1024 {
        return Err("particle texture carrier exceeds cap".into());
    }
    decode_water(&std::fs::read(path)?)
}

pub fn load_selected(root: &Path, keys: &[u32]) -> Result<BTreeMap<u32, ParticleTexture>> {
    let path = root.join("GLOBAL/InGameB.bun");
    if path.metadata()?.len() > 32 * 1024 * 1024 {
        return Err("particle texture carrier exceeds cap".into());
    }
    decode_selected(&std::fs::read(path)?, keys)
}
pub fn load_coin(root: &Path) -> Result<BTreeMap<u32, ParticleTexture>> {
    load_selected(root, &[0x8d746d76])
}
pub fn load_wood_dust(root: &Path) -> Result<BTreeMap<u32, ParticleTexture>> {
    let path = root.join("GLOBAL/InGameB.bun");
    if path.metadata()?.len() > 32 * 1024 * 1024 {
        return Err("particle texture carrier exceeds cap".into());
    }
    decode_selected(&std::fs::read(path)?, &[0xfbbc7865])
}
pub fn decode_water(bytes: &[u8]) -> Result<BTreeMap<u32, ParticleTexture>> {
    decode_selected(bytes, &WATER_KEYS)
}

fn decode_selected(bytes: &[u8], keys: &[u32]) -> Result<BTreeMap<u32, ParticleTexture>> {
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("particle texture carrier exceeds cap".into());
    }
    let mut out = BTreeMap::new();
    for t in plain_tpk::parse_selected_at(bytes, 0, Some(keys), Limits::default())? {
        let expected = match t.key {
            0x9e64_79bb => ("FX_DEBRIS02_BLEND", 64, 64, 1),
            0x1c96_0c2e => ("FX_SMK03_BLEND", 32, 32, 1),
            0x82a1_92ac => ("FX_SMK01_BLEND", 32, 32, 1),
            0x5bf6_1d64 => ("FX_WATER01_BLEND", 32, 32, 1),
            0xcf9b_cf6d => ("FX_SMK02_BLEND", 32, 32, 1),
            0x8176_e13f => ("FX_GLOW01_ADDITIVE", 64, 64, 2),
            0xf5ea_96e6 => ("FX_WATER03_BLEND", 32, 32, 1),
            0xea4db8eb => ("FX_SPARK01_ADDITIVE_ANI", 64, 64, 2),
            0xc55cfa87 => ("FX_SPARK01_ADDITIVE", 32, 32, 2),
            0xfbbc7865 => ("FX_GRASS01_BLEND_ANIM", 64, 64, 1),
            0x8d746d76 => ("FX_BEAN_BLEND", 32, 32, 1),
            0x0384_c271 => ("FX_SMK06_BLEND", 32, 32, 1),
            0x8aa1_2c5f => ("FX_GLASS01_BLEND_ANIM", 128, 128, 1),
            0xc967_8ba8 => ("FX_SPARK02_ADDITIVE", 32, 32, 2),
            0xa8f0_5a25 => ("FX_WATER02_BLEND", 64, 64, 1),
            0xcd72_1cc9 => ("FX_SPARK03_ADDITIVE", 32, 32, 2),
            _ => return Err("unexpected selected particle texture".into()),
        };
        let end = t
            .descriptor_offset
            .checked_add(124)
            .ok_or("particle descriptor overflow")?;
        let raw: [u8; 124] = bytes
            .get(t.descriptor_offset..end)
            .ok_or("particle descriptor bounds")?
            .try_into()?;
        if (t.name.as_str(), t.width, t.height, raw[0x56]) != expected || raw[0x55] != 2 {
            return Err("unsupported original particle texture profile".into());
        }
        let value = ParticleTexture {
            key: t.key,
            name: t.name,
            texture: Texture {
                width: u32::from(t.width),
                height: u32::from(t.height),
                rgba: t.rgba.into(),
            },
            descriptor_offset: t.descriptor_offset,
            raw_alpha_test: raw[0x55],
            raw_blend: raw[0x56],
            raw_descriptor: raw,
        };
        if out.insert(t.key, value).is_some() {
            return Err("ambiguous original particle texture".into());
        }
    }
    if out.len() != keys.len() {
        return Err("missing original particle texture".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_empty_carrier() {
        assert!(decode(&[]).is_err());
    }

    #[test]
    #[ignore = "requires installed original assets via NFS_MW_ROOT"]
    fn installed_original_textures_and_profile_mutation() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("NFS_MW_ROOT"));
        let bytes = std::fs::read(root.join("GLOBAL/InGameB.bun")).unwrap();
        let textures = decode(&bytes).unwrap();
        assert_eq!(textures.len(), 3);
        for t in textures.values() {
            assert_eq!(
                t.texture.rgba.len(),
                (t.texture.width * t.texture.height * 4) as usize
            );
            assert!(t.texture.rgba.chunks_exact(4).any(|p| p[3] != 0));
            let mut mutated = bytes.clone();
            mutated[t.descriptor_offset + 0x56] = 9;
            assert!(decode(&mutated).is_err());
        }
        assert_eq!(textures[&0x0384_c271].descriptor_offset, 0x24c);
        assert_eq!(textures[&0x8aa1_2c5f].descriptor_offset, 0xc78);
        assert_eq!(textures[&0xc967_8ba8].descriptor_offset, 0x1340);
    }

    #[test]
    #[ignore = "requires installed original assets via NFS_MW_ROOT"]
    fn installed_water_textures_and_material_contract() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("NFS_MW_ROOT"));
        let bytes = std::fs::read(root.join("GLOBAL/InGameB.bun")).unwrap();
        let textures = decode_water(&bytes).unwrap();
        assert_eq!(textures.len(), 3);
        assert_eq!(textures[&0xa8f0_5a25].descriptor_offset, 3936);
        assert_eq!(textures[&0xcd72_1cc9].descriptor_offset, 5176);
        for t in textures.values() {
            assert!(t.texture.rgba.chunks_exact(4).any(|p| p[3] != 0));
            let mut changed = bytes.clone();
            changed[t.descriptor_offset + 0x56] = 9;
            assert!(decode_water(&changed).is_err());
        }
    }
}
