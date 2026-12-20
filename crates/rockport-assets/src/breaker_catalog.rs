//! Pursuit-breaker membership for the installed L2RA track.
//!
//! 0x34146 has no link to the affected placements. Marker order and nearby
//! registered assemblies identify the family. Within that family we match
//! 0x34102 model names and 0x34103 placement origins, including components
//! in other stream sections. The installed test checks the assignments against
//! the independent 0x34108 handle table and 0x34027 collision registrations.

use glam::Vec3;

/// Sections containing one or more registered parts in the supported PC track.
/// These are disk section IDs, not the scene IDs of their contents.
pub const SECTIONS: &[u32] = &[
    142, 149, 158, 159, 169, 176, 248, 257, 356, 357, 405, 422, 470, 472, 474, 475, 478, 644, 651,
    769, 861, 913, 969, 1010, 1352, 1569, 1570, 1608, 1666, 1673, 1747, 1756, 1763, 1864, 1909,
    1949, 1956, 2006, 2021,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum Kind {
    Amphitheatre,
    Boat,
    Gate,
    Donut,
    DriveIn,
    FishingHouse,
    GasStation,
    RadioTower,
    Porch,
    Scaffold,
    PoliceGround,
    Rio,
    Greenhouse,
    WaterTower,
    Tire,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum Part {
    Support,
    Roof,
    Rolling,
    Pump,
    Mast,
    Hull,
    Tower,
    Base,
    Sign,
    Glass,
    Deck,
}

use Kind::*;
use Part::*;

// Full draw names come from the render solid. The scenery table has a
// 23-byte name limit and uses mixed case. Collision and attribute IDs below
// identify the corresponding physical registrations, independent of LOD.
// Police ground and radio stations share visual solids with different bindings.
type Binding = (Kind, Part, &'static str, u32, u32);
#[rustfmt::skip]
const BINDINGS: &[Binding] = &[
    // Kind,          part,    solid name,                         attribute,   collision
    (Amphitheatre, Base,    "XO_TC_LIGHTSUPPORTBASE_1B_00",     0x296b5428, 0xb8492d66),
    (Amphitheatre, Base,    "XO_TC_LIGHTSUPPORTBASEL_1B_00",    0x296b5428, 0xbc767f69),
    (Amphitheatre, Base,    "XO_TC_LIGHTSUPPORTBASER_1B_00",    0x296b5428, 0x8c54ccb2),
    (Amphitheatre, Sign,    "XO_TC_LIGHTSUPPORTTOPLEFT_1B_00",  0xd1e53048, 0xf9cd6325),
    (Amphitheatre, Sign,    "XO_TC_LIGHTSUPPORTTOPMID_1B_00",   0xd1e53048, 0xc0c3cb18),
    (Amphitheatre, Sign,    "XO_TC_LIGHTSUPPORTTOPR_1B_00",     0xd1e53048, 0xc1dfec2d),
    (Boat,         Support, "XO_BOATSUPPORT_A_CK_1B_00",        0xaf1648f0, 0x52f0e459),
    (Boat,         Hull,    "XO_SAILBOATC_CK_1B_00",            0x2b4bd3c1, 0xeba727d7),
    (Boat,         Mast,    "XO_SAILBOATCMAST_1B_00",           0xf8d00edf, 0xbbe05726),
    (Gate,         Base,    "XS_HICKLEY_SIGNLOWER_1B_00",       0x098f6db1, 0x02b9c1ca),
    (Gate,         Sign,    "XS_HICKLEY_SIGNUPPER_1B_0",        0x15d08c1d, 0xa28dc101),
    (Donut,        Support, "XO_DONUTSHOPPOST_MD_00",           0xce09d880, 0xe5f47882),
    (Donut,        Roof,    "XO_DONUTSHOPROOF_MD_00",           0xf1a2688a, 0x866cfdf6),
    (Donut,        Rolling, "XB_ROLLINGDONUT_1B_BK_00",         0xb5e1e552, 0x3ffff3fa),
    (DriveIn,      Sign,    "XO_DRIVEINSCREEN_1B_00",           0xf93cd579, 0x8c9b71c9),
    (FishingHouse, Support, "XO_SHACK_POST_1B_JG_00",           0xce09d880, 0x7d939a7d),
    (FishingHouse, Roof,    "XO_SHACK_ROOF_1B_JG_00",           0xaaaed1dc, 0x3c818a02),
    (GasStation,   Support, "XB_BLUESTRIPGASPILLAR_1B_00",      0x7a52aed8, 0xc299ac64),
    (GasStation,   Pump,    "XO_GASPUMPJF_1B_00",               0x75cb7771, 0xde004cb6),
    (GasStation,   Roof,    "XO_BLUESTRIPGASD_ROOF_1A_00",      0xf30b497b, 0x969bfe7b),
    (RadioTower,   Base,    "XO_RADIOTOWERLOWER_1B_LB_00",      0x261d6959, 0x2e060d4b),
    (RadioTower,   Tower,   "XO_RADIOTOWERHIGHER_1B_LB_00",     0x15d08c1d, 0x55948bf6),
    (Porch,        Support, "XB_SEAFOODPLACESUPPORT_1B_00",     0xce09d880, 0xc116669d),
    (Porch,        Roof,    "XB_SEAFOODPLACEPATIOA_1B_00",      0xaaaed1dc, 0x3cc579ac),
    (Scaffold,     Support, "XO_BEACHSCAFFOLD_1B_00",           0xc847b910, 0x777284ad),
    (Scaffold,     Support, "XO_BEACHSCAFFOLDL_1B_00",          0xc847b910, 0x8cede98e),
    (Scaffold,     Roof,    "XO_COLLASPEFLOOR_1B_00",           0x4e54b0b4, 0x962aeed1),
    (Scaffold,     Deck,    "XO_BEACHMOMENTC_1B_00",            0xeeed0303, 0x920299d9),
    (PoliceGround, Support, "XO_BEACHSCAFFOLDL_1B_00",          0xc847b910, 0x8cede98e),
    (PoliceGround, Roof,    "XO_COLLASPEFLOORL_1B_00",          0x4e54b0b4, 0xba219efd),
    (PoliceGround, Base,    "XO_RADIOTOWERLOWER_1B_LB_00",      0x251a6eb6, 0xf5fee05d),
    (PoliceGround, Tower,   "XO_RADIOTOWERHIGHER_1B_LB_00",     0x15d08c1d, 0x82f32a03),
    (Rio,          Support, "XO_BEACHSCAFFOLDL_1B_00",          0xc847b910, 0x8cede98e),
    (Rio,          Deck,    "XS_SCAFFOLD_2B_LR_00",             0xf05d6596, 0x3ad19719),
    (Rio,          Base,    "XS_RIOBOTTOMLEFT_1B_00",           0x251a6eb6, 0x47b77a2f),
    (Rio,          Base,    "XS_RIOBOTTOMRIGHT_1B_00",          0x251a6eb6, 0xd6324c88),
    (Rio,          Sign,    "XS_RIOTOP_1B_00",                  0x15d08c1d, 0xdc3b0b40),
    (Greenhouse,   Glass,   "XB_GREENHOUSEA_1B_CK_00",         0x757bea88, 0x0217d1bc),
    (WaterTower,   Tower,   "XO_ROSEWATERTOWERB_1B_DW_00",      0xc06a183f, 0x002a0e3f),
    (Tire,         Support, "XB_CT_TIRESHOPPOST_1B_00",         0xce09d880, 0x68469917),
    (Tire,         Roof,    "XB_CT_TIRESHOPAWNING_1B_00",       0xf1a2688a, 0x6ec75999),
    (Tire,         Rolling, "XO_ROLLINGTIRE_1B_BK_00",          0xb5e1e552, 0x06ca915f),
];

fn binding(kind: Option<Kind>, model: &str) -> Option<&'static Binding> {
    // Sector mesh names contain scene:placement:solid:material.
    let name = model.split(':').nth(2).unwrap_or(model);
    if !matches!(
        name.as_bytes(),
        [
            b'X' | b'x',
            b'O' | b'o' | b'B' | b'b' | b'S' | b's',
            b'_',
            ..
        ]
    ) {
        return None;
    }
    BINDINGS.iter().find(|&&(owner, _, solid, _, _)| {
        kind.is_none_or(|wanted| owner == wanted)
            && (solid.eq_ignore_ascii_case(name)
                || (name.len() == 23
                    && solid
                        .as_bytes()
                        .get(..23)
                        .is_some_and(|s| s.eq_ignore_ascii_case(name.as_bytes()))))
    })
}

/// Filter potential dynamic draws before batching. Actual membership also
/// requires the marker and placement check in Kind::part.
pub fn is_breaker_model(model: &str) -> bool {
    binding(None, model).is_some()
}

/// Default registration. Use Kind::collision for the raised police antenna.
pub fn collision(model: &str) -> Option<u32> {
    binding(None, model).map(|b| b.4)
}

impl Kind {
    /// Zero-based order within the 0xec90a22a subset of track marker rows.
    pub fn from_marker(ordinal: usize) -> Option<Self> {
        Some(match ordinal {
            0 => Amphitheatre,
            1..=2 => Boat,
            3..=4 => Gate,
            5..=6 => Donut,
            7 => DriveIn,
            8 => FishingHouse,
            9..=17 => GasStation,
            18 | 21 => RadioTower,
            19..=20 => Porch,
            22..=28 => Scaffold,
            29 => PoliceGround,
            30 => Rio,
            31..=32 => Greenhouse,
            33..=35 => WaterTower,
            36 => Tire,
            _ => return None,
        })
    }

    /// WM scene stem in `NIS/Scene_<stem>_BundleB.bun`. Several CARP controllers
    /// share alternatives, so select by assembled site, not first occurrence.
    pub fn camera(self) -> &'static str {
        match self {
            Amphitheatre => "WMAmphitheatre",
            Boat => "WMBoat",
            Gate => "WMGate",
            Donut | Tire => "WMTorusRoofShop",
            DriveIn => "WMDriveIn",
            FishingHouse => "WMFishingHouse",
            GasStation => "WMGasStation",
            // The moment markers in 0x34146 pair the ground-mounted towers
            // (18 and 21) with WMPoliceGround. The police building's raised
            // assembly (29) has the WMRadioTower camera.
            RadioTower => "WMPoliceGround",
            Porch => "WMPorch",
            Scaffold => "WMConsScaffold",
            PoliceGround => "WMRadioTower",
            Rio => "WMStripMall",
            Greenhouse => "WMTrailerPark",
            WaterTower => "WMWaterTower",
        }
    }

    /// Both positions are in renderer axes. A placement's authored origin,
    /// not the potentially offset center of one material draw, is required.
    pub fn part(self, model: &str, marker: Vec3, origin: Vec3) -> Option<Part> {
        let part = binding(Some(self), model)?.1;
        let offset = origin - marker;
        // The two mast assemblies have vertically separated upper segments.
        // Limit lateral range independently so a neighbouring pole stays put.
        let (radius, height) = match (self, part) {
            (PoliceGround, Tower) => (5., 46.),
            (RadioTower, Tower) => (5., 36.),
            (Amphitheatre, _) => (26., 15.),
            (Gate, _) => (12., 21.),
            (WaterTower, _) => (4., 15.),
            // Exclude unregistered horizontal braces, rear posts and the
            // neighbouring permanent slab on the construction sites.
            (Scaffold, Support) => (9.5, 2.),
            (Scaffold, _) => (7., 12.),
            _ => (11., 12.),
        };
        let lateral_sq = offset.x * offset.x + offset.z * offset.z;
        (lateral_sq <= radius * radius && offset.y.abs() <= height).then_some(part)
    }

    /// Zero indicates a part unrelated to this assembly.
    pub fn attribute(self, part: Part) -> u32 {
        BINDINGS
            .iter()
            .find(|b| b.0 == self && b.1 == part)
            .map_or(0, |b| b.3)
    }

    pub fn collision(self, model: &str) -> Option<u32> {
        binding(Some(self), model).map(|b| b.4)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_solid_names_and_scenery_prefixes_agree() {
        for &(kind, part, name, attribute, key) in BINDINGS {
            let short = &name[..name.len().min(23)];
            assert!(is_breaker_model(&format!("142:0:{name}:paint")));
            assert_eq!(kind.collision(short), Some(key));
            assert_eq!(
                kind.part(&short.to_lowercase(), Vec3::ZERO, Vec3::ZERO),
                Some(part)
            );
            assert_eq!(kind.attribute(part), attribute);
        }
        assert_eq!(Kind::from_marker(37), None);
        assert_eq!(collision("XB_DonutShop_1b_BK_00"), None);
        assert!(!is_breaker_model("XO_RoseWaterTower_1b_EA"));
        assert!(!is_breaker_model("SHADOW_BlueStripGasD_Ro"));
        assert_eq!(
            GasStation.part("XO_GasPumpJF_1b_00", Vec3::ZERO, Vec3::NAN),
            None
        );
        assert_eq!(
            GasStation.part("XO_GasPumpJF_1b_00", Vec3::ZERO, Vec3::X * 50.),
            None
        );
        assert_eq!(
            RadioTower.part("XO_RadioTowerHigher_1b_", Vec3::ZERO, Vec3::Y * 34.),
            Some(Tower)
        );
        assert_eq!(
            Scaffold.part("XO_BeachScaffold_1b_00", Vec3::ZERO, Vec3::Y * 10.),
            None
        );
    }

    #[test]
    #[ignore = "requires installed original assets via NFS_MW_ROOT"]
    fn installed_breaker_registrations_and_scenes() {
        use nfsmw_formats::{chunk::Chunks, props, scenery};
        use std::{
            collections::{BTreeMap, BTreeSet},
            fs::File,
            io::{Read, Seek, SeekFrom},
        };
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let mut markers = Vec::new();
        for chunk in Chunks::new(&track)
            .map(Result::unwrap)
            .filter(|c| c.id == 0x34146)
        {
            let pad = (16 - (chunk.offset + 8) % 16) % 16;
            for row in chunk.payload[pad..].chunks_exact(48) {
                if row[8..12] == 0xec90_a22au32.to_le_bytes() {
                    let kind = Kind::from_marker(markers.len()).unwrap();
                    let f = |i| f32::from_le_bytes(row[i..i + 4].try_into().unwrap());
                    let camera = root.join(format!("NIS/Scene_{}_BundleB.bun", kind.camera()));
                    assert!(camera.is_file(), "{camera:?}");
                    markers.push((kind, Vec3::new(f(16), f(24), -f(20))));
                }
            }
        }
        assert_eq!(markers.len(), 37);
        let handles = props::parse_scenery_handles(&track).unwrap();
        let mut stream = File::open(root.join("TRACKS/STREAML2RA.BUN")).unwrap();
        let mut sections = BTreeSet::new();
        let mut counts = [0; 37];
        // Deliberately scan the entire directory. The production section list
        // should not be able to hide a missing or incorrectly grouped component.
        for section in
            scenery::directory(&track, stream.metadata().unwrap().len() as usize).unwrap()
        {
            let mut bytes = vec![0; section.stream_bytes];
            stream
                .seek(SeekFrom::Start(section.stream_offset as u64))
                .unwrap();
            stream.read_exact(&mut bytes).unwrap();
            let mut registrations = BTreeMap::new();
            for group in props::parse(&bytes, section.stream_offset).unwrap() {
                for row in group.records {
                    let h = handles[row.scenery_handle as usize];
                    registrations.insert(
                        (h.scene_id as u32, h.placement_index as usize),
                        (row.attribute_key, row.collision_key),
                    );
                }
            }
            for scene in scenery::parse(&bytes, section.stream_offset).unwrap() {
                for (i, p) in scene.placements.iter().enumerate() {
                    let model = &scene.models[p.model_index].name;
                    if !is_breaker_model(model) {
                        continue;
                    }
                    let [x, y, z] = p.translation;
                    let origin = Vec3::new(x, z, -y);
                    let mut matched = false;
                    for (ordinal, &(kind, marker)) in markers.iter().enumerate() {
                        let Some(part) = kind.part(model, marker, origin) else {
                            continue;
                        };
                        assert!(!matched, "duplicate assignment for {model} at {origin}");
                        matched = true;
                        let actual = registrations.get(&(scene.section_id, i)).copied();
                        assert_eq!(
                            actual,
                            Some((kind.attribute(part), kind.collision(model).unwrap())),
                            "site {ordinal} model {model}"
                        );
                        counts[ordinal] += 1;
                        sections.insert(section.id);
                    }
                }
            }
        }
        assert_eq!(sections.into_iter().collect::<Vec<_>>(), SECTIONS);
        assert_eq!(
            counts,
            [
                6, 8, 8, 2, 2, 6, 6, 1, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 2, 4, 4, 2, 4, 6, 4, 5, 5, 5,
                6, 6, 9, 1, 1, 1, 1, 1, 6
            ]
        );
    }
}
