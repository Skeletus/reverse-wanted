//! Original collision collection keys -> checked VPAK surface layouts.
//! No render texture inference or invented coefficients are used here.
use nfsmw_vehicle::{native_ground::SurfaceProfile, native_tire_inputs::surface_profile};
use rockport_assets::attribute_layout::AttributeIndex;
use std::{collections::HashMap, error::Error};

pub const FALLBACK_SURFACE_KEY: u32 = 0x90a4d09a;
const UNKNOWN_SURFACE_KEY: u32 = 0x5a0a54bd;
const SURFACE_CLASS: u32 = 0xfb111fef;

fn profile(attributes: &AttributeIndex<'_>, key: u32) -> Result<SurfaceProfile, Box<dyn Error>> {
    let (layout, _) = attributes.layout(key, SURFACE_CLASS, 0xf8)?;
    let (tire, hold_seconds) = surface_profile(layout)?;
    Ok(SurfaceProfile {
        key,
        tire,
        hold_seconds,
    })
}

pub(crate) struct GroundMaterials<'a> {
    attributes: AttributeIndex<'a>,
    fallback: SurfaceProfile,
    unknown: SurfaceProfile,
}

impl<'a> GroundMaterials<'a> {
    pub(crate) fn new(attributes: &'a [u8]) -> Result<Self, Box<dyn Error>> {
        let attributes = AttributeIndex::new(attributes, &[SURFACE_CLASS])?;
        let fallback = profile(&attributes, FALLBACK_SURFACE_KEY)?;
        let unknown = profile(&attributes, UNKNOWN_SURFACE_KEY)?;
        Ok(Self {
            attributes,
            fallback,
            unknown,
        })
    }

    pub(crate) fn resolve(
        &self,
        keys: impl IntoIterator<Item = u32>,
    ) -> Result<HashMap<u32, SurfaceProfile>, Box<dyn Error>> {
        let mut profiles = HashMap::from([(FALLBACK_SURFACE_KEY, self.fallback)]);
        for key in keys {
            if let std::collections::hash_map::Entry::Vacant(entry) = profiles.entry(key) {
                // Native455960 rejects zero before lookup. Native6e95e0
                // substitutes the original unknown collection on lookup miss.
                let selected = if key == 0 || !self.attributes.contains_record(key, SURFACE_CLASS) {
                    self.unknown
                } else {
                    profile(&self.attributes, key)?
                };
                entry.insert(selected);
            }
        }
        Ok(profiles)
    }
}

/// Resolve original collision materials with the native fallback on lookup miss.
/// Malformed or ambiguous collections still fail validation.
pub fn load(
    attributes: &[u8],
    keys: impl IntoIterator<Item = u32>,
) -> Result<HashMap<u32, SurfaceProfile>, Box<dyn Error>> {
    GroundMaterials::new(attributes)?.resolve(keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires original installed attributes"]
    fn original_world_material_keys_and_null_collection() {
        let root = std::env::var("NFS_MW_ROOT")
            .or_else(|_| std::env::var("NFSMW_GAME_ROOT"))
            .expect("set NFS_MW_ROOT");
        let mut attributes =
            std::fs::read(std::path::Path::new(&root).join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        // Complete collision material key set from the 720-section inventory.
        let keys = [
            0, 0x02fc0fc9, 0x121453e7, 0x19db2f1e, 0x1a20e734, 0x33199393, 0x35187254, 0x3830babb,
            0x3e25caab, 0x52e42012, 0x58ec09dd, 0x6ca26f9b, 0x772fb736, 0x999acd78, 0xa3840311,
            0xba404853, 0xc1c577d6, 0xd929e923,
        ];
        let profiles = load(&attributes, keys).unwrap();
        for key in keys {
            assert_eq!(
                profiles[&key].key,
                if key == 0 || key == 0x33199393 {
                    UNKNOWN_SURFACE_KEY
                } else {
                    key
                }
            );
        }
        // A genuine collection's malformed pointer must still fail. Null-key
        // handling must not turn arbitrary layout errors into fallback support.
        let v_start = u32::from_le_bytes(attributes[32..36].try_into().unwrap()) as usize;
        let needle = [0x6ca26f9bu32.to_le_bytes(), SURFACE_CLASS.to_le_bytes()].concat();
        let record = attributes[v_start..]
            .windows(8)
            .position(|b| b == needle)
            .unwrap();
        attributes[v_start + record + 28..v_start + record + 32].fill(0);
        assert_eq!(
            load(&attributes, [0x6ca26f9b]).unwrap_err().to_string(),
            "unexpected class pointer placeholder"
        );
        // Even an all-null request must validate the fallback's carrier.
        assert!(load(b"invalid", [0]).is_err());
    }
}
