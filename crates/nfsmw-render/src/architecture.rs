//! World finishes are identified from the primary atlas, independently of
//! object names. A single model often contains six or more different finishes.
use super::{Mesh, Surface};

// Normalized UV layouts of the most frequently reused mixed sheets. Each
// comes from the original image, never a world location or sector number.
pub(super) fn details(m: &Mesh) -> [f32; 4] {
    let atlas = m.name.rsplit_once('@').map(|(_, a)| a);
    let template = match (atlas, m.texture.width, m.texture.height) {
        (Some("ARC_LB_BBUILDING01"), 256, 256) => 1.,
        (Some("ARC_SHOPFRONT_BA_LZ"), 256, 128) => 2.,
        (Some("ARC_LB_STRIP"), 128, 128) => 3.,
        (Some("ARC_LB_STRIPB"), 128, 128) => 4.,
        _ => 0.,
    };
    [template, 0., 0., 0.]
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Cladding {
    Brick = 21,
    Stone,
    Plaster,
    Roof,
    Wood,
    Alloy,
    Canvas,
    Store,
    Cement,
}

impl Cladding {
    pub fn params(self, glazed: bool) -> [f32; 4] {
        let (metal, rough) = match self {
            Self::Brick => (0., 0.86),
            Self::Stone => (0., 0.82),
            Self::Plaster => (0., 0.89),
            Self::Roof => (0., 0.8),
            Self::Wood => (0., 0.71),
            // Weathered metal and painted panels have a mostly insulating finish.
            Self::Alloy => (0.32, 0.55),
            Self::Canvas => (0., 0.95),
            Self::Store => (0., 0.64),
            Self::Cement => (0., 0.91),
        };
        let channel = self as u8 + if glazed { 10 } else { 0 };
        [metal, rough, 0., channel as f32]
    }
}

pub(super) fn classify(key: &str, atlas: &str) -> Surface {
    use Cladding::*;
    let key = key.strip_suffix(":M63").unwrap_or(key);
    let draw = key.rsplit(':').next().unwrap_or(key);
    let texture = atlas.strip_suffix(":M63").unwrap_or(atlas);
    let name = if texture.is_empty() { draw } else { texture };
    let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
    let building = key.contains(":XB_") || key.contains(":BUILDING:");
    let wall = key.contains(":XW_");
    let terrain = key.contains(":TRN_");
    // Only the loader's tagged format-5 draws carry a pane mask instead
    // of opacity. Keep this test ahead of every generic keyword rule.
    let glazed = building && draw == "GLASSREFLECT" && !atlas.is_empty();
    if !building && !key.contains("::") {
        if has(&["COBBLE", "CURB", "_KERB", "CONC_WALK"])
            || name.starts_with("KERB")
            || draw.starts_with("XW_CURBCEMENT")
            || (has(&["SIDEWALK"]) && !has(&["RAIL"]))
            || (terrain && has(&["OLDCONCRETE", "PAINTEDCONCRETE", "SAFEHOUSE_CONCRETE"]))
        {
            return Surface::Concrete;
        }
        if terrain && !has(&["GRAVEL", "SAND", "GRASS", "PAVATRANS"]) {
            // TPK identifiers truncate the suffix of directional lane sheets.
            if has(&["MARKING", "ROADLINE", "CROSSWALK"])
                || (has(&["PAVEMENT"]) && (draw.contains("_PED") || draw.contains("DIAL_")))
            {
                return Surface::Marking;
            }
            if has(&[
                "ASPH",
                "PAVEMENT",
                "TARMAC",
                "CARWASHROAD",
                "RO_GENFILL_CRK",
                "CAMPUS_PKD_LOT",
                "CAMPUS_PKD_STALLS",
                "PARKING LOT",
                "PARKINGLOT",
                "RDP_BASICROAD",
            ]) {
                return Surface::Asphalt;
            }
        }
    }
    if !(building || wall || terrain) {
        // Keep vehicle and prop classification independent of the world library.
        return if key.contains("METAL")
            || key.contains("CHROME")
            || key.contains("STEEL")
            || key.contains("GUARDRAIL")
        {
            Surface::Metal
        } else {
            Surface::Base
        };
    }
    let finish = if has(&[
        "STOREFRONT",
        "SHOPFRONT",
        "STOREWINDOW",
        "STRIPMALL_WINDOW",
        "SHOPWINDOW",
    ]) {
        Store
    } else if has(&["AWNING", "CANVAS", "TARP", "ARC_LB_STRIP", "FABRIC"]) && !glazed {
        Canvas
    } else if has(&[
        "METAL",
        "GALV",
        "STEEL",
        "GUARDRAIL",
        "GARDRAIL",
        "CHAIN_FENCE",
        "FENCE_SPIKE",
        "IRON",
        "CHAINLINK",
        "CHNLINK",
        "RUST",
        "CORRUG",
        "CORTIN",
        "RAILING",
        "PIPE_",
        "CROSSBEAM",
        "DOOR_WAREHOUSE",
        "GARAGEDOOR",
    ]) {
        Alloy
    } else if has(&["ROOF", "SHINGLE"]) && !has(&["OVERPASS"]) {
        Roof
    } else if has(&["BRICK", "BBUILDING", "WALLBRK", "CHIMNEY", "LB_WALLR"])
        || matches!(
            name,
            "ARC_LB_WALLP"
                | "ARC_LB_WALLW01"
                | "ARC_CITYEASTBLD1WINDOWQ"
                | "ARC_CITYEASTBLD4WINDOWQ"
                | "ARC_CITYEASTBLD5WINDOWB"
                | "ARC_CITYEASTBLD6WINDOWB"
                | "ARC_CITYEASTBLD7WIN2QUA"
                | "ARC_CITYEASTBLD8WIN1QUA"
                | "ARC_CITYEASTBLD9WINTYPE"
                | "ARC_CITYEASTBLD11WIN1QU"
                | "ARC_CITYEASTBLD11WIN2QU"
                | "ARC_CITYEASTBLD12WINDOW"
        )
        || key.contains(":XW_DAIRYPLANTBRICK")
    {
        Brick
    } else if has(&[
        "STONE",
        "WALLROCK",
        "FRATRETWALL",
        "PARKWALL",
        "FOUNDATION",
        "STWL02",
    ]) {
        Stone
    } else if has(&[
        "WOOD",
        "BOARDWALK",
        "FENCEWHITE",
        "PICKETFENCE",
        "FENCESLATS",
        "TIMBER",
        "BARN_",
        "DOOR",
        "COLONIALHSE",
        "HOUSEWHITE",
    ]) {
        Wood
    } else if has(&[
        "CONC",
        "CEMENT",
        "BARRIER",
        "ARC_STRIPMALL_SKIRTA",
        "OVERPASS",
        "PILLAR",
        "STAIRS",
        "HIGHWAY_WALL",
    ]) {
        Cement
    } else if building
        || has(&[
            "ARC_WALL",
            "CONDOWALL",
            "ARC_HOUSE",
            "ARC_BUILDING",
            "STUCCO",
            "PLASTER",
        ])
    {
        Plaster
    } else {
        return Surface::Base;
    };
    if glazed {
        Surface::Glazed(finish)
    } else {
        Surface::Wall(finish)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Cladding::*;
    #[test]
    fn primary_atlas_identifies_sheet_contents() {
        for (name, surface) in [
            (
                "101:1:XB_MST:glassreflect@ARC_LB_BBUILDING01",
                Surface::Glazed(Brick),
            ),
            (
                "101:1:XB_MST:glassreflect@ARC_SHOPFRONT_BA_LZ",
                Surface::Glazed(Store),
            ),
            ("101:1:XB_MST:brick@ARC_LB_STRIPB", Surface::Wall(Canvas)),
            (
                "101:1:XB_MST:brick@ARC_COLONIALHSE1ROOF",
                Surface::Wall(Roof),
            ),
            ("101:1:XB_MST:brick@ARC_WOOD_DOOR_WH", Surface::Wall(Wood)),
            ("101:1:XB_MST:glassreflect", Surface::Wall(Plaster)),
            (
                "101:1:XW_SIDEWALKRAILING:brick@OBJ_METALRAILING",
                Surface::Wall(Alloy),
            ),
            (
                "101:1:XW_CONCRETE:brick@ARC_STONEWALL",
                Surface::Wall(Stone),
            ),
            (
                "101:1:TRN_ROAD:SPEC_TER_Conc_Walk1@TER_CONC_WALK1",
                Surface::Concrete,
            ),
            (
                "101:1:TRN_ROAD:PavementA_WDiaL_01@TRNS_ALL_LB_PAVEMENTA_W",
                Surface::Marking,
            ),
            ("101:1:TRN_ROAD:RO_GENFILL_CRK", Surface::Asphalt),
            ("101:1:XO_SPEAKERBOX:OBJ_SpeakerBox_01:m63", Surface::Base),
            (
                "101:1:XO_SAWHORSE:ARC_Campus_PKD_LotRamp:m63",
                Surface::Base,
            ),
            (
                "101:1:XW_FENCE:XW_CurbCementA_Walls10345@ARC_IP_FDTY_B_RJ",
                Surface::Concrete,
            ),
            ("101:1:TRN_ROAD:ARC_Campus_PKD_Stalls", Surface::Asphalt),
            ("101:1:TRN_ROAD:ARC_BarrierConcrete", Surface::Wall(Cement)),
        ] {
            assert_eq!(Surface::classify(name), surface, "{name}");
        }
    }
}
