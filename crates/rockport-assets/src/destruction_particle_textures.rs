//! Original PC InGameB textures referenced by the bounded glass emitter set.
//! GLOBALB's 3bd00 atlas aliases are not substituted for these direct TPK keys.
use nfsmw_formats::{plain_tpk, texture::Limits};
use nfsmw_render::Texture;
use std::{collections::BTreeMap, error::Error, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub const KEYS: [u32; 3] = [0x0384_c271, 0x8aa1_2c5f, 0xc967_8ba8];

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
    if bytes.len() > 32 * 1024 * 1024 {
        return Err("particle texture carrier exceeds cap".into());
    }
    let mut out = BTreeMap::new();
    for t in plain_tpk::parse_selected_at(bytes, 0, Some(&KEYS), Limits::default())? {
        let expected = match t.key {
            0x0384_c271 => ("FX_SMK06_BLEND", 32, 32, 1),
            0x8aa1_2c5f => ("FX_GLASS01_BLEND_ANIM", 128, 128, 1),
            0xc967_8ba8 => ("FX_SPARK02_ADDITIVE", 32, 32, 2),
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
    if out.len() != KEYS.len() {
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
}
