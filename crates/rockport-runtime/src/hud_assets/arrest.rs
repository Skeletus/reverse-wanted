//! Runtime bindings for the compressed arrest camera package.
use super::*;
use nfsmw_render::hud::ArrestAssets;

const NOISE: u32 = 0xa404_248a;
const CAMERA_TEXTURES: [u32; 4] = [NOISE, 0x2558_3114, 0x475a_90f5, 0xb25c_0ba0];

fn package(ingame: &[u8]) -> Result<Vec<u8>> {
    compressed_screen(ingame, 0x41d3_1390, "BUSTED_OVERLAY.fng")
}

// The shared HUD sampler clamps UVs. A small block of the installed 32×32
// tile lets both animated noise layers fit well within the HUD quad budget.
fn noise_block(tile: plain_tpk::Texture) -> Result<Texture> {
    if (tile.width, tile.height, tile.rgba.len()) != (32, 32, 32 * 32 * 4) {
        return Err("unexpected arrest camera noise dimensions".into());
    }
    let n = ArrestAssets::NOISE_REPEAT;
    let mut rgba = Vec::with_capacity(tile.rgba.len() * n * n);
    for _ in 0..n {
        for row in tile.rgba.chunks_exact(32 * 4) {
            for _ in 0..n {
                rgba.extend_from_slice(row);
            }
        }
    }
    Ok(Texture {
        width: 32 * n as u32,
        height: 32 * n as u32,
        rgba: rgba.into(),
    })
}

pub(super) fn load(
    root: &Path,
    ingame: &[u8],
    language: &[u8],
    textures: &mut Vec<Texture>,
    indices: &BTreeMap<u32, usize>,
) -> Result<ArrestAssets> {
    let layout = package(ingame)?;
    let mut bindings = indices.clone();
    let keys: Vec<_> = CAMERA_TEXTURES
        .into_iter()
        .filter(|key| *key == NOISE || !bindings.contains_key(key))
        .collect();
    for t in source(root, "GLOBAL/InGameA.bun", &keys)? {
        bindings.insert(t.key, textures.len());
        textures.push(if t.key == NOISE {
            noise_block(t)?
        } else {
            texture(t)
        });
    }
    ArrestAssets::load(&layout, &bindings, language)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_or_truncated_camera_data() {
        assert!(package(&[]).is_err());
        let mut data = 0x30210u32.to_le_bytes().to_vec();
        data.extend(4u32.to_le_bytes());
        data.extend(0x41d3_1390u32.to_le_bytes());
        assert!(package(&data).is_err());
    }

    #[test]
    #[ignore = "requires installed original assets via NFS_MW_ROOT"]
    fn original_camera_texture_bindings() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let ingame = fs::read(root.join("GLOBAL/InGameB.bun")).unwrap();
        let language = fs::read(root.join("LANGUAGES/English.bin")).unwrap();
        let mut textures = Vec::new();
        let mut indices = BTreeMap::new();
        for (path, key) in [
            ("GLOBAL/GLOBALA.BUN", 0xc6af_dd7e),
            ("GLOBAL/InGameA.bun", 0x2e73_a206),
        ] {
            for t in source(&root, path, &[key]).unwrap() {
                indices.insert(t.key, textures.len());
                textures.push(texture(t));
            }
        }
        let assets = load(&root, &ingame, &language, &mut textures, &indices).unwrap();
        assert_eq!(textures.len(), 6);
        assert!(assets.valid_indices(6));
        assert!(!assets.valid_indices(5));
    }
}
