//! Renderer-only environment pack. Keep the source mesh intact for streaming,
//! collision, picking and placement identity.
use super::{architecture::Cladding, Mesh, Scene, Surface, TerrainClearance, Vec3};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnvironmentAlpha {
    Opaque,
    Cutout,
    Glazing,
}

#[derive(Clone, Debug)]
pub struct EnvironmentSource {
    pub catalog_id: Arc<str>,
    pub disk: u32,
    pub scene: u32,
    pub placement: usize,
    pub solid: u32,
    pub draw: u32,
    pub atlas: Arc<str>,
    pub texture_key: u32,
    pub fingerprint: [u8; 32],
    pub alpha: EnvironmentAlpha,
    pub local_to_world: glam::Mat4,
    pub model_lods: Option<[u32; 3]>,
    pub model_bounds: Option<([f32; 3], [f32; 3])>,
}

pub fn environment_enabled() -> bool {
    static ACTIVE: OnceLock<bool> = OnceLock::new();
    *ACTIVE.get_or_init(|| match std::env::var("ROCKPORT_ENVIRONMENT").as_deref() {
        Ok("current") => false,
        Ok("remastered") => true,
        _ => super::environment_bank::validated(),
    })
}

// The TPK truncates all three GrungA names to the same 23 bytes. Match the
// diffuse key, including unnamed material draws and the North Junction apron.
// A train-yard silo also uses the image as vertical cladding.
fn industrial_ground(mesh: &Mesh) -> bool {
    !mesh.transparent
        && mesh.environment.as_ref().is_some_and(|src| {
            src.texture_key == 0xa11b_04fb && src.alpha == EnvironmentAlpha::Opaque
        })
        && mesh.name.split(':').nth(2).is_some_and(|solid| {
            solid.starts_with("TRN_") || solid.starts_with("SHADOW_")
        })
}

// Bake distance to the actual paving in this sector, including split curb
// edges. Only the renderer's opaque vertex alpha is spare. No auxiliary
// stream, collision queries or dependencies on neighbouring sector loads.
pub(super) fn mark_paving_edges(scene: &mut Scene) {
    if !scene.meshes.iter().any(industrial_ground) {
        return;
    }
    let mut paving = Vec::new();
    for mesh in &scene.meshes {
        if mesh.transparent
            || !mesh.name.contains(":TRN_")
            || !matches!(
                Surface::classify(&mesh.name),
                Surface::Asphalt | Surface::Concrete | Surface::Marking
            )
        {
            continue;
        }
        for tri in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]]
                .map(|i| Vec3::from(mesh.vertices[i as usize].position));
            let n = (b - a).cross(c - a);
            if n.y.abs() > 0.8 * n.length() {
                paving.push([a, b, c]);
            }
        }
    }
    let edges = TerrainClearance::new(paving);
    for mesh in &mut scene.meshes {
        if industrial_ground(mesh) {
            for &i in &mesh.indices {
                let vertex = &mut mesh.vertices[i as usize];
                vertex.color[3] = edges.distance(vertex.position.into());
            }
        }
    }
}

/// The planned treatment is independent of whether this session enables the pack.
pub fn environment_treatment(mesh: &Mesh) -> &'static str {
    if mesh.name.ends_with(":DETAIL") {
        return "close-detail";
    }
    let Some(source) = &mesh.environment else {
        return "source";
    };
    if source.model_lods.is_some() || super::environment_model::has_replacement(mesh) {
        return "replacement-model";
    }
    if industrial_ground(mesh) {
        return "industrial-ground";
    }
    let atlas = source.atlas.to_ascii_uppercase();
    let name = mesh.name.to_ascii_uppercase();
    let solid = name.split(':').nth(2).unwrap_or("");
    let has = |keywords: &[&str]| keywords.iter().any(|k| atlas.contains(k));
    if solid.starts_with("XO_TIREPILE") && atlas == "XO_TIRE" {
        return "weathered-prop";
    }
    // Parked car shells share some source packs with the traffic fleet.
    if atlas.starts_with("OBJ_CAR_") || atlas == "WINDOW_MASK" || atlas == "XO_TIRE" {
        return "source";
    }
    if solid.starts_with("TRN_") {
        if source.texture_key == 0x78fc_e082 && source.alpha == EnvironmentAlpha::Opaque && !mesh.transparent {
            return "rail-bed";
        }
        if matches!(
            atlas.as_str(),
            "TRNS_POND_01" | "ANM_WATERA_" | "SKY_POND_REFLECTION"
        ) {
            return "water";
        }
        if has(&["GRAVEL", "SAND"]) {
            return "gravel";
        }
        if has(&["DIRT", "SOIL", "FORESTFLOOR"]) {
            return "soil";
        }
    }
    if (solid.starts_with("XS_") || atlas.starts_with("SGN_"))
        && !has(&[
            "METAL", "BEAM", "POLE", "BORDER", "BACK", "SUPPORT", "LIGHT",
        ])
    {
        return "sign";
    }
    match Surface::classify(&mesh.name) {
        // These are transition sheets or decorations. Preserve the original
        // cutout coverage and the authored blend at terrain boundaries.
        Surface::Base if atlas.starts_with("TRNS_") && has(&["CLIFF"]) => "rock",
        Surface::Base if atlas.starts_with("TRNS_") && has(&["GRAVEL", "BEACHTRANS"]) => "gravel",
        Surface::Base if atlas == "TRN_MULCH01" => "soil",
        Surface::Base if atlas == "TRNS_POND_LILYPADS_01" => "vegetation",
        Surface::Base if atlas == "TRN_WATERFALL_A" || atlas.starts_with("TRNS_WATERBREAK_") => {
            "foam"
        }
        Surface::Base if atlas == "TRN_CT_HILLS" => "backdrop-foliage",
        Surface::Base if atlas == "TRN_CONSTRUCTIONSITEA_L" => "gravel",
        Surface::Base if atlas == "WAL_BRIDGERAIL" => "metal",
        Surface::Base if atlas == "TUN_TILE" => "stone",
        Surface::Base if atlas == "RO_GEN_INTERSECTION" => "asphalt",
        Surface::Base if atlas == "TRN_TENNISCOURT" => "weathered-prop",
        Surface::Base if atlas.starts_with("ADS_") || atlas == "TRN_STADNUMBERS_SA" => {
            "illuminated-art"
        }
        Surface::Asphalt | Surface::Marking => "asphalt",
        Surface::Concrete if has(&["COBBLE", "PAVER"]) => "stone",
        Surface::Concrete => "concrete",
        Surface::Wall(kind) | Surface::Glazed(kind) => match kind {
            Cladding::Brick => "brick",
            Cladding::Cement => "concrete",
            Cladding::Stone => "stone",
            Cladding::Wood => "wood",
            Cladding::Roof => "roof",
            Cladding::Alloy
                if has(&["CORRUG", "SIDING", "WAREHOUSE", "INDUSTR", "GALV", "SHEET"]) =>
            {
                "siding"
            }
            Cladding::Alloy => "metal",
            Cladding::Plaster => "plaster",
            Cladding::Canvas => "awning",
            Cladding::Store => "storefront",
        },
        Surface::Metal => "metal",
        Surface::Bark => "bark",
        Surface::Foliage | Surface::Shrub | Surface::Reeds => "vegetation",
        Surface::Turf => "grass",
        Surface::Rock => "rock",
        Surface::Lamp | Surface::ParkLantern | Surface::TunnelSpot => "luminaire",
        Surface::Neon => "illuminated-art",
        Surface::Base if has(&["TRUNK", "BARK"]) => "bark",
        Surface::Base if has(&["PLANK", "WOOD", "CRATE", "PICKET", "BEACHFENCE"]) => "wood",
        Surface::Base
            if has(&[
                "CROSSBEAM",
                "SGN_BACK",
                "SGN_FWY_BORDER",
                "TUNNEL_LIGHT",
                "STREETLIGHT",
                "POLE",
                "RAILING",
                "FIREESCAPE",
                "METAL",
                "ALUM",
                "STEEL",
                "GRDRAIL",
                "GUARDRAIL",
                "CHAIN",
                "PIPE",
                "RUST",
                "IRON",
                "PARKINGMETER",
                "FIREHYDRANT",
            ]) =>
        {
            "metal"
        }
        Surface::Base if has(&["CONC", "CEMENT", "ROADDIVIDER", "FOUNDATION"]) => "concrete",
        Surface::Base if has(&["WAREHOUSE", "REFINERY"]) => "siding",
        Surface::Base
            if has(&[
                "CARDBOARD",
                "ORANGEWHITE",
                "BARREL",
                "TRASHCAN",
                "PATIOTABLE",
                "PARKBENCH",
                "SHOEBOX",
            ]) =>
        {
            "weathered-prop"
        }
        Surface::Base if has(&["TRAFFICLIGHT", "BLINK"]) => "luminaire",
        Surface::Base if has(&["TIMBER"]) => "wood",
        Surface::Base if has(&["BRICK"]) => "brick",
        Surface::Base if has(&["FLAG", "CLOTH", "BANNER"]) => "fabric",
        Surface::Base
            if has(&[
                "FENCE",
                "GATE",
                "BRIDGEBEAM",
                "TUNNEL_BEAM",
                "BIKERACK",
                "BIKEWHEEL",
                "TURBINE",
                "LGT_",
                "LIGHTBACK_",
                "SEWERA",
            ]) =>
        {
            "metal"
        }
        Surface::Base if has(&["ROOF"]) => "roof",
        Surface::Base if has(&["GLASSPANE", "_GLASS_"]) => "glazing",
        Surface::Base
            if has(&[
                "PLBG",
                "BIN",
                "NEWSPAPER",
                "PYLON",
                "PLAS",
                "SAWHORSE",
                "LAWNCHAIR",
                "MAILBOX",
                "PAYPHONE",
                "TRASH",
                "RECYCLE",
                "POPMACHINE",
            ]) =>
        {
            "weathered-prop"
        }
        Surface::Base
            if has(&[
                "OVERPASS",
                "TUNNEL_WALL",
                "FOOTBRIDGE",
                "TUNNE",
                "BRIDGETYPE",
                "STAIRS",
                "STWL",
                "WALL",
                "SEWERGRND",
            ]) =>
        {
            "concrete"
        }
        Surface::Base if atlas.starts_with("ORG_") => "backdrop-foliage",
        Surface::Base if super::skyline::tower(&atlas) => "skyline-tower",
        Surface::Base if atlas.starts_with("PAN_") => "skyline",
        Surface::Base if atlas.starts_with("ARC_") => "architectural-trim",
        Surface::Base if atlas.starts_with("OBJ_") => "weathered-prop",
        Surface::Base if has(&["GRASS", "GRUNGA"]) => "soil",
        Surface::Base if has(&["PAVEMENT", "PARKING"]) => "asphalt",
        Surface::Base if atlas == "SGN_LIGHT_001" => "luminaire",
        _ => "source",
    }
}

#[derive(serde::Deserialize, PartialEq)]
pub(super) struct Layer {
    id: String,
    kind: String,
    metres: [f32; 2],
}
pub(super) fn library() -> &'static [Layer] {
    static LIBRARY: OnceLock<Vec<Layer>> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        serde_json::from_str(include_str!("../../../tools/environment-library.json")).unwrap()
    })
}
pub(super) fn set_parameters(mesh: &Mesh, details: &mut [f32; 4]) {
    let kind = environment_treatment(mesh);
    // Negative values distinguish window uses from measured positive atlas
    // templates. Do not put apartment interiors in a warehouse or a garage.
    if let Some(src) = &mesh.environment {
        if details[0] == 0. && matches!(Surface::classify(&mesh.name), Surface::Glazed(_)) {
            let name = mesh.name.to_ascii_uppercase();
            let has = |parts: &[&str]| parts.iter().any(|s| name.contains(s));
            details[0] = if has(&[":XB_GREENHOUSEA_"]) && src.atlas.as_ref()=="ARC_WINDOWHIGHLIGHTS_RB" {
                -6.
            } else if has(&["TOLLBOOTH", "GARAGE", "BOOTH", "SHED", "CANOPY", "PARKADE"]) {
                -5.
            } else if has(&[
                "WHOUSE",
                "WHSE",
                "WAREHOUSE",
                "FACTORY",
                "OLDBRICK",
                "OLDMETAL",
                "OLDCONCRET",
                "XB_TY_",
                "INDUSTR",
                "_WH_",
                "POWERPLANT",
            ]) {
                -3.
            } else if has(&[
                "COLONIAL", "HSE", "HOUSE", "FRAT", "CONDO", "HOTEL", "APART", "RESIDENT", "SLUM",
                "DORM",
            ]) {
                -2.
            } else if src.atlas.contains("STORE") || src.atlas.contains("SHOP") {
                -4.
            } else {
                0.
            };
        }
        if kind == "vegetation" && mesh.name.contains(":treecards") {
            details[0] = if mesh.name.contains(":treecards:STAND") { -8. } else { -7. };
        }
    }
    if super::prop_instance(&mesh.name).is_some()
        && matches!(
            Surface::classify(&mesh.name),
            Surface::Base | Surface::Metal
        )
    {
        details[0] = -1.;
    }
    if mesh
        .environment
        .as_ref()
        .is_some_and(|src| src.atlas.as_ref() == "ARC_LB_WALLPK")
    {
        details[0] = 5.;
    }
    let scan = match kind {
        "industrial-ground" | "rail-bed" => "gravel",
        _ => kind,
    };
    if let Some((i, layer)) = library().iter().enumerate().find(|(_, l)| l.kind == scan) {
        details[1..3].copy_from_slice(&layer.metres);
        match kind {
            "industrial-ground" | "rail-bed" => {
                details[0] = i as f32;
                details[3] = if kind == "rail-bed" { -117. } else { -116. };
            }
            _ => details[3] = -(i as f32 + 1.),
        }
    } else {
        details[3] = match kind {
            "sign" => -101.,
            "water" => -102.,
            "storefront" => -103.,
            "awning" => -104.,
            "luminaire" => -105.,
            "illuminated-art" => -106.,
            "weathered-prop" => -107.,
            "fabric" => -108.,
            "glazing" => -109.,
            "backdrop-foliage" => -110.,
            "skyline" => -111.,
            "skyline-tower" => -115.,
            "architectural-trim" => -112.,
            "vegetation" => -113.,
            "foam" => -114.,
            _ => 0.,
        };
    }
}

// Keep different material treatments out of the same spatial batch, even
// when an industrial facade and a roadside barrier share an image.
pub(super) fn surface_layer(mesh: &Mesh) -> u8 {
    let Some(src) = &mesh.environment else { return 0 };
    if mesh.name.contains(":RESCULPT:") {
        return match src.atlas.as_ref() {
            "ORG_CEDAR_TRUNK_JG" | "ORG_TREE_CYPRESSTRUNK" | "ORG_REDWOOD_TRUNK"
            | "ORG_CYPRESSBARK_C_MM" | "ORG_SPRUCE_TRUNK_JG" | "ORG_CT_PALMTREEBARK" => 25,
            "ORG_CT_POPLARBARK" | "ORG_WILLOWBARK_A_MM" | "ORG_CT_FALLTREE2_TRUNK" => 26,
            "ORG_BIRCHBARK_B_LL" | "ORG_BIRCHBASE_B_LL" => 27,
            _ => 24,
        };
    }
    if !super::surfaces::eligible(mesh) {return 0}
    match Surface::classify(&mesh.name) {
        Surface::Wall(kind) | Surface::Glazed(kind) => match kind {
            Cladding::Brick => 28,
            Cladding::Stone | Cladding::Cement | Cladding::Roof | Cladding::Plaster => 29,
            Cladding::Wood | Cladding::Store | Cladding::Canvas => 30,
            Cladding::Alloy => 31,
        },
        // Some masonry strips and wall meshes are authored as scenery.
        // Only the upright architectural subset passes eligible() above.
        Surface::Base => match environment_treatment(mesh) {
            "siding" | "metal" => 31,
            "glazing" => 30,
            _ => 29,
        },
        _ => 0,
    }
}

pub(super) fn apply_surface(mesh:&Mesh, details:&mut [f32;4]) {
    let layer=surface_layer(mesh);
    if layer>=24 {
        // Pack the optional array index in the integral part. Keep the
        // original scan scale for installations with the older library.
        details[1]=-(layer as f32*8.+details[1]);
        if layer < 28 && mesh.environment.as_ref().is_some_and(|src| matches!(src.atlas.as_ref(),
            "ORG_MAPLEBARK_A_LL" | "ORG_MAPLEBASS_A_LL" | "ORG_BIRCHBARK_B_LL" | "ORG_BIRCHBASE_B_LL"
        )) {
            details[0] = -9.; // Continuous bark projection across the root material boundary.
        }
        if super::prop_instance(&mesh.name).is_some() { details[2]= -details[2]-1.; }
    }
}

pub(super) fn lod_range(
    [near, mid, far]: [u32; 3],
    radius: f32,
    distance: f32,
) -> std::ops::Range<u32> {
    let size = radius / distance.max(0.01);
    if size >= 0.06 {
        0..near
    } else if size >= 0.016 {
        near..near + mid
    } else {
        near + mid..near + mid + far
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(name: &str, atlas: &str) -> Mesh {
        Mesh {
            name: name.to_owned(),
            texture: super::super::Texture {
                width: 1,
                height: 1,
                rgba: Arc::from([255; 4]),
            },
            vertices: vec![],
            indices: vec![],
            tint: [1.; 4],
            transparent: false,
            environment: Some(EnvironmentSource {
                catalog_id: "unit-test".into(),
                disk: 1,
                scene: 1,
                placement: 1,
                solid: 1,
                draw: 0,
                texture_key: 1,
                alpha: EnvironmentAlpha::Opaque,
                fingerprint: [1; 32],
                local_to_world: glam::Mat4::IDENTITY,
                atlas: atlas.into(),
                model_lods: None,
                model_bounds: None,
            }),
        }
    }
    #[test]
    fn industrial_ground_uses_the_diffuse_key_across_draw_aliases() {
        let mut mesh = fixture(
            "1841:2:TRN_CP_IT_TERRAIN_A_02_CHOP_R1_R0:SPEC_TRNS_GrungA_LD_GrungA@TRNS_GRUNGA_LD_GRUNGA_0",
            "TRNS_GRUNGA_LD_GRUNGA_0",
        );
        mesh.environment.as_mut().unwrap().texture_key = 0xa11b_04fb;
        assert_eq!(Surface::classify(&mesh.name), Surface::Base);
        let mut details = [0.; 4];
        set_parameters(&mesh, &mut details);
        assert_eq!(details, [13., 1.5, 1.5, -116.]);
        assert_eq!(library()[13].id, "Gravel025");
        for (name, expected) in [
            ("475:1:TRN_CP_ASYLUM_STRIPMALLA_CHOP_P5_R1:Material--3299807", true),
            ("1701:378:SHADOW_CP_NORTHJUNCTIONA:SPEC_GrungA_LD_GrungA_01", true),
            ("1543:2:XO_TRAINYARDSILOS_1A_WH_00:brick", false),
        ] {
            mesh.name = name.into();
            assert_eq!(environment_treatment(&mesh) == "industrial-ground", expected);
        }
        mesh.name = "1841:1:TRN_CP_IT_ROAD_A_10_CHOP_R1_R0:SPEC_TrainTracks".into();
        mesh.environment.as_mut().unwrap().texture_key = 0x78fc_e082;
        mesh.environment.as_mut().unwrap().atlas = "TRNS_GRUNGA_LC_GRUNGA_R".into();
        assert_eq!(environment_treatment(&mesh), "rail-bed");
        set_parameters(&mesh, &mut details);
        assert_eq!(details, [13., 1.5, 1.5, -117.]);
        for key in [0x78fc_e082, 0xed2d_0063, 0x2f02_52a5, 0x156e_7175] {
            mesh.environment.as_mut().unwrap().texture_key = key;
            assert!(!industrial_ground(&mesh));
        }
    }

    #[test]
    fn industrial_edge_weights_only_change_opaque_render_alpha() {
        let mut yard = fixture("1:1:TRN_YARD:ground", "TRNS_GRUNGA_LD_GRUNGA_0");
        yard.environment.as_mut().unwrap().texture_key = 0xa11b_04fb;
        let mut walk = fixture("1:2:TRN_WALK:slab@TRNS_ALL_LZ_SIDEWALKA_0", "TRNS_ALL_LZ_SIDEWALKA_0");
        let vertex = |position: Vec3| crate::Vertex {
            position: position.into(),
            normal: Vec3::Y.into(),
            uv: [4.001953, -2.03125],
            color: [0.3, 0.3, 0.29, 1.],
        };
        walk.vertices = [Vec3::ZERO, Vec3::X, Vec3::Z].map(vertex).to_vec();
        walk.indices = vec![0, 1, 2];
        yard.vertices = [Vec3::X * 0.5, -Vec3::Z * 2., Vec3::Y * 5.].map(vertex).to_vec();
        yard.indices = vec![0, 1, 2];
        let mut scene = Scene { meshes: vec![yard.clone(), walk] };
        mark_paving_edges(&mut scene);
        let marked = &scene.meshes[0];
        assert_eq!(marked.indices, yard.indices);
        assert_eq!(marked.vertices.len(), yard.vertices.len());
        for ((v, old), distance) in marked.vertices.iter().zip(yard.vertices).zip([0., 2., 5.]) {
            assert_eq!(v.position, old.position);
            assert_eq!(v.normal, old.normal);
            assert_eq!(v.uv, old.uv);
            assert_eq!(v.color, [0.3, 0.3, 0.29, distance]);
        }
        assert!(scene.meshes[1].vertices.iter().all(|v| v.color[3] == 1.));
    }

    #[test]
    fn water_is_never_inferred_from_road_or_sign_text() {
        let mut mesh = fixture("1:1:TRN_RIVER_ROAD:watersea", "ANM_WATERA_");
        assert_eq!(environment_treatment(&mesh), "water");
        mesh.environment.as_mut().unwrap().atlas = "TRNS_WATERBREAK_A".into();
        assert_ne!(environment_treatment(&mesh), "water");
        mesh.name = "1:1:XS_FWY_RIVER:lettering".into();
        assert_eq!(environment_treatment(&mesh), "sign");
        mesh.environment = None;
        assert_eq!(environment_treatment(&mesh), "source");
    }
    #[test]
    fn room_uses_follow_building_and_utility_glass_is_excluded() {
        for (solid, atlas, id) in [
            ("XB_COLONIALHSE3_1A_00", "ARC_COLONIALHSE1WINDOW2", -2.),
            ("XB_TY_OLDBUILDINGC_1B_WH_00", "ARC_OLDBRICKC_WINA_LL", -3.),
            ("XB_TOLLBOOTH", "ARC_TOLLBOOTHMW_EA", -5.),
            ("XB_COLONIALHSE1", "ARC_COLONIALHSE1GARAGE2", -5.),
        ] {
            let m = fixture(&format!("1:1:{solid}:glassreflect@{atlas}"), atlas);
            let mut details = [0.; 4];
            set_parameters(&m, &mut details);
            assert_eq!(details[0], id);
        }
    }
    #[test]
    fn custom_layers_match_the_shader_cladding_order() {
        let spec: Vec<Layer> =
            serde_json::from_str(include_str!("../../../tools/environment-facades.json")).unwrap();
        let names = spec.iter().map(|l| l.kind.as_str()).collect::<Vec<_>>();
        assert_eq!(
            names,
            [
                "brick",
                "stone",
                "plaster",
                "roof",
                "wood",
                "siding",
                "awning",
                "storefront",
                "concrete",
                "bark"
            ]
        );
        assert_eq!(library().len() + spec.len(), 24);
    }
    #[test]
    fn terrain_edges_and_scenery_use_specific_finishes() {
        for (id, atlas, treatment) in [
            ("SHADOW_HIGHLANDSBANKS", "TRNS_CLIFFD_LE_CLIFFD_G", "rock"),
            ("TRN_WATERBREAK01", "TRNS_WATERBREAK_A", "foam"),
            ("XO_TIREPILEA_1B_00", "XO_TIRE", "weathered-prop"),
            ("XO_MINIVAN_1B_00", "XO_TIRE", "source"),
            ("XO_MINIVAN_1B_00", "WINDOW_MASK", "source"),
        ] {
            let mesh = fixture(&format!("1:1:{id}:mask"), atlas);
            assert_eq!(environment_treatment(&mesh), treatment);
        }
    }
    #[test]
    fn uv_masks_and_art_do_not_share_paving_slots() {
        let mut details = [2., 0., 0., 0.];
        let m = fixture(
            "1:1:XB_ROW:glassreflect@ARC_SHOPFRONT_BA_LZ",
            "ARC_SHOPFRONT_BA_LZ",
        );
        set_parameters(&m, &mut details);
        assert_eq!(details, [2., 0., 0., -103.]);
        let brick = fixture(
            "1:1:XB_ROW:glassreflect@ARC_LB_BBUILDING01",
            "ARC_LB_BBUILDING01",
        );
        let mut details = [1., 0., 0., 0.];
        set_parameters(&brick, &mut details);
        assert_eq!(details, [1., 1.05, 1.05, -3.]);
        assert_eq!(library().len(), 14);
    }
    #[test]
    fn detailed_material_layers_follow_the_installed_order_and_keep_the_scan_scale() {
        let spec:Vec<Layer>=serde_json::from_str(include_str!("../../../tools/environment-surfaces.json")).unwrap();
        assert_eq!(spec.iter().map(|layer|layer.kind.as_str()).collect::<Vec<_>>(),["maple","cedar","poplar","birch","clay","aggregate","enamel","zinc"]);
        for (name,atlas,layer) in [
            ("1:1:XT_FALL:RESCULPT:Trunk","ORG_TREE_DEC1TRUNK",24),
            ("1:1:XT_CEDARM:RESCULPT:Trunk","ORG_CEDAR_TRUNK_JG",25),
            ("1:1:XT_BIRCHA:RESCULPT:Trunk","ORG_BIRCHBARK_B_LL",27),
            ("1:1:XB_SHOP:BRICK@ARC_LB_BRICKWALL","ARC_LB_BRICKWALL",28),
            ("1:1:XW_REFINERYWALLA8M_1B_LL_00:wall_Walls10397@ARC_REFINERY_WALL02","ARC_REFINERY_WALL02",31),
            ("1:1:XT_FALL:Trunk","ORG_TREE_DEC1TRUNK",0),
            ("1:1:XB_SHOP:SIGN@SGN_SHOP","SGN_SHOP",0),
            ("1:1:TRN_ROAD_:PavementA_PED","ARC_CONCRETE_A",0),
        ] {
            let mut mesh=fixture(name,atlas);
            mesh.indices=vec![0,1,2];
            let mut details=[0.;4];
            set_parameters(&mesh,&mut details);
            let old=details;
            apply_surface(&mesh,&mut details);
            assert_eq!(surface_layer(&mesh),layer,"{name}");
            if layer!=0 {
                assert_eq!((-details[1]/8.) as u8,layer);
                assert!(((-details[1]/8.).fract()*8.-old[1]).abs()<0.00002);
            } else {assert_eq!(old,details)}
        }
    }
    #[test]
    fn lod_indices_do_not_overlap() {
        let counts = [66, 30, 12];
        assert_eq!(lod_range(counts, 1., 1.), 0..66);
        assert_eq!(lod_range(counts, 1., 24.), 66..96);
        assert_eq!(lod_range(counts, 1., 80.), 96..108);
    }
}
