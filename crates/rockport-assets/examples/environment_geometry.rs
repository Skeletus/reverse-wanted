//! Audit the actual remastered geometry and directional panel passes on
//! each installed sector. Usage is in analysis/remaster/geometry/README.md.
//! --remaining PATH lists XB_ placements without shell work. --buildings PATH
//! records the source and final triangle counts of modified draws. --stands PATH
//! lists stand source draws and unreplaced row atlases. terrain_fringe is
//! the subset of source rows on terrain regardless of replacement status.
//! Bytes count vertex/index buffers before batching,
//! excluding texture and LOD costs. All deltas subtract the original draw.
use nfsmw_render::{
    audit_environment_geometry, environment_treatment, graphics::material_role, Mesh, Vertex,
};
use rockport_assets::sector::SectorLoader;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs::File,
    io::{self, Write},
    mem::size_of,
    path::Path,
};

type Placement = (u32, usize);

fn placement(mesh: &Mesh) -> Result<Placement, Box<dyn Error>> {
    // Permanent additions are named after their parent, with no source material.
    let mut fields = mesh.name.split(':');
    Ok((
        fields.next().ok_or("missing scene")?.parse()?,
        fields.next().ok_or("missing placement")?.parse()?,
    ))
}

fn geometry_bytes(vertices: usize, indices: usize) -> i64 {
    (vertices * size_of::<Vertex>() + indices * size_of::<u32>()) as i64
}

#[derive(Default)]
struct Counts {
    draws: usize,
    placements: BTreeSet<Placement>,
    vertices: usize,
    triangles: usize,
}

impl Counts {
    fn add(&mut self, key: Placement, vertices: usize, indices: usize) {
        self.draws += 1;
        self.placements.insert(key);
        self.vertices += vertices;
        self.triangles += indices / 3;
    }
    fn draw(&mut self, key: Placement, mesh: &Mesh) {
        self.add(key, mesh.vertices.len(), mesh.indices.len());
    }
    fn bytes(&self) -> i64 {
        geometry_bytes(self.vertices, self.triangles * 3)
    }
    fn columns(&self, out: &mut impl Write) -> io::Result<()> {
        write!(
            out,
            "\t{}\t{}\t{}\t{}",
            self.draws,
            self.placements.len(),
            self.vertices,
            self.triangles
        )
    }
}

fn row_atlas(atlas: &str) -> bool {
    // Use the original artwork identity. TREELINE solids can also contain
    // individual crowns, trunks or other non-row draws.
    matches!(
        atlas,
        "ORG_CT_TREELINE1"
            | "ORG_CT_TREELINE2"
            | "ORG_CT_TREELINE_FIR_256"
            | "ORG_CT_TREELINE_FIR_512"
            | "PAN_TREE_01_KT"
            | "PAN_COASTALTREELINE_WH"
            | "ORG_EVERGREEN_FRINGE_LO"
            | "ORG_EVERGREEN_FRINGE_ME"
            | "ORG_EVERGREEN_FRINGE_SH"
    )
}

#[derive(Default)]
struct Building {
    solid: String,
    draws: usize,
    triangles: usize,
    movable: bool,
    atlases: BTreeSet<std::sync::Arc<str>>,
    treatments: BTreeSet<&'static str>,
}

impl Building {
    fn category(&self) -> &'static str {
        if self.movable {
            return "movable";
        }
        for part in [
            "BRIDGE",
            "TUNNEL",
            "OVERPASS",
            "FENCE",
            "SCAFFOLD",
            "GATE",
            "TOWERCRANE",
            "PILLAR",
            "SIGN",
            "STADIUM",
            "WATERPARK",
            "TRELLIS",
            "TOWER",
            "TANK",
            "SILO",
            "SUPPORT",
            "CHIMNY",
            "CONSUNIT",
            "BEACHBUILD",
            "BUILDINGSTORAGE",
            "BUILDINGBLOCK",
            "CONDO",
            "FRAT",
        ] {
            if self.solid.contains(part) {
                return part;
            }
        }
        if self.treatments.contains("roof") {
            "roof"
        } else if self.treatments.iter().any(|k| {
            matches!(
                *k,
                "brick"
                    | "stone"
                    | "concrete"
                    | "plaster"
                    | "wood"
                    | "metal"
                    | "siding"
                    | "storefront"
            )
        }) {
            "facade"
        } else {
            "other"
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = std::env::var("NFS_MW_ROOT")?;
    let mut loader = SectorLoader::new(Path::new(&root))?;
    let mut registry = loader.streaming_inventory()?;
    registry.sort_by_key(|s| s.id);
    let mut out = io::BufWriter::new(io::stdout().lock());
    // Optional artist proofs of the installed leaf textures. Export only
    // custom crowns, never the source card they replaced.
    let mut proofs = false;
    let (mut remaining, mut stands, mut fittings) = (None, None, None);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--leaf-proofs" => proofs = true,
            "--remaining" | "--stands" | "--buildings" => {
                let file = args.next().ok_or("expected an output path")?;
                if file.starts_with("--") {
                    return Err("expected an output path".into());
                }
                let path = Path::new(&file);
                if path
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new("."))
                    .canonicalize()?
                    .starts_with(Path::new(&root).canonicalize()?)
                {
                    return Err("keep audit output outside the game installation".into());
                }
                let mut writer = io::BufWriter::new(File::create(path)?);
                if arg == "--buildings" {
                    writeln!(writer, "sector\tscene\tplacement\tdraw\tsolid\tatlas\tpose\toriginal_triangles\tfinal_triangles\tadded_vertices")?;
                    fittings = Some(writer);
                } else if arg == "--remaining" {
                    writeln!(writer,"sector\tscene\tplacement\tcategory\tsolid\tdraws\ttriangles\ttreatments\tatlases")?;
                    remaining = Some(writer);
                } else {
                    writeln!(writer,"sector\tscene\tplacement\tdraw\tgroup\tsolid\tatlas\tm63\tstatus\tsource_triangles\ttriangles\tdelta_bytes\ttrunk_triangles\ttrunk_bytes")?;
                    stands = Some(writer);
                }
            }
            _ => return Err(format!("unknown option {arg}").into()),
        }
    }
    let mut exported = BTreeSet::new();
    write!(out,"sector\ttrees\tbranch_triangles\tleaf_triangles\tfixture_draws\tfixture_triangles\tdetail_bytes\tmodel_draws\tpanel_draws\tcrown_draws\tcrown_placements\tcrown_vertices\tcrown_triangles\tbuilding_placements\twall_placements\twall_draws\tglass_draws")?;
    for name in [
        "stand",
        "stand_trunk",
        "stand_pan",
        "stand_xt",
        "stand_other",
        "stand_m63",
        "stand_row",
        "remaining_row",
        "terrain_fringe",
        "shell",
        "roofshell",
        "skylineshell",
        "eaveshell",
    ] {
        write!(
            out,
            "\t{name}_draws\t{name}_placements\t{name}_vertices\t{name}_triangles"
        )?;
    }
    writeln!(out,"\txb_shell_placements\txb_remaining_placements\tstand_delta_bytes\txb_shell_bytes\tskyline_bytes\tpass_delta_bytes\tgeometry_delta_bytes\tbotanical_draws\tbotanical_sites\trow_sites\tmoving_sites\tbare_sites\tmaple_sites\tpoplar_sites\tevergreen_sites")?;
    for (i, sector) in registry.iter().enumerate() {
        let (scene, _, _) = loader.load(sector.id)?;
        let original: Vec<_> = scene
            .meshes
            .iter()
            .map(|m| {
                (
                    (m.texture.width, m.texture.height),
                    m.texture.rgba.clone(),
                    m.vertices.len(),
                    m.indices.len(),
                    m.name.clone(),
                )
            })
            .collect();
        let mut scene =
            audit_environment_geometry(scene).map_err(|e| format!("sector {}: {e}", sector.id))?;
        let mut models = 0;
        let mut panels = 0;
        let mut crowns = BTreeSet::new();
        let mut buildings = BTreeMap::<Placement, Building>::new();
        let mut walls = BTreeSet::new();
        let mut stand = Counts::default();
        let mut trunks = Counts::default();
        let mut pan = Counts::default();
        let mut xt = Counts::default();
        let mut other = Counts::default();
        let mut m63 = Counts::default();
        let mut rows = Counts::default();
        let mut flat = Counts::default();
        let mut terrain = Counts::default();
        let mut shells = Counts::default();
        let mut roofs = Counts::default();
        let mut skyline = Counts::default();
        let mut eaves = Counts::default();
        let mut stand_delta = 0;
        let mut delta = 0;
        // Row trunk draws have no atlas and share the generic XT_GROVE name,
        // even for PAN. The renderer appends them in the source row order.
        let mut row_trunks = scene.meshes[original.len()..]
            .iter()
            .filter(|m| m.name.contains(":Trunk:STAND"));
        let (mut crown_draws, mut vertices, mut triangles, mut wall_draws, mut glass) =
            (0, 0, 0, 0, 0);
        for (mesh, (size, base, nv, ni, source)) in scene.meshes.iter().zip(&original) {
            let dv = mesh.vertices.len();
            let di = mesh.indices.len();
            let change = geometry_bytes(dv, di) - geometry_bytes(*nv, *ni);
            delta += change;
            if let Some(src) = mesh.environment.as_ref() {
                let key = (src.scene, src.placement);
                let solid = source.split(':').nth(2).unwrap_or("");
                let leaf = mesh.name.contains(":treecards:STAND");
                let row = row_atlas(&src.atlas);
                if leaf || row {
                    let (group, counts) = if solid.starts_with("PAN_") {
                        ("PAN", &mut pan)
                    } else if solid.starts_with("XT_") {
                        ("XT", &mut xt)
                    } else {
                        ("other", &mut other)
                    };
                    let movable = source.ends_with(":m63");
                    let mut trunk_triangles = 0;
                    let mut trunk_bytes = 0;
                    if row && solid.starts_with("TRN_") {
                        terrain.draw(key, mesh);
                    }
                    let status = if leaf {
                        assert_eq!(mesh.name.ends_with(":m63"), movable);
                        stand.draw(key, mesh);
                        counts.draw(key, mesh);
                        stand_delta += change;
                        if movable {
                            m63.draw(key, mesh);
                        }
                        if row {
                            rows.draw(key, mesh);
                            let trunk = row_trunks.next().ok_or("row missing trunk")?;
                            if placement(trunk)? != key {
                                return Err(
                                    format!("stand and trunk order mismatch at {source}").into()
                                );
                            }
                            trunk_triangles = trunk.indices.len() / 3;
                            trunk_bytes = geometry_bytes(trunk.vertices.len(), trunk.indices.len());
                            "row"
                        } else {
                            "cluster"
                        }
                    } else {
                        flat.draw(key, mesh);
                        "remaining_row"
                    };
                    if let Some(w) = stands.as_mut() {
                        writeln!(w,"{}\t{}\t{}\t{}\t{group}\t{solid}\t{}\t{movable}\t{status}\t{}\t{}\t{change}\t{trunk_triangles}\t{trunk_bytes}",
                            sector.id,src.scene,src.placement,src.draw,src.atlas,ni/3,di/3)?;
                    }
                }
                if !leaf
                    && mesh.name.contains(":treecards")
                    && mesh.texture.width == 512
                    && !std::sync::Arc::ptr_eq(base, &mesh.texture.rgba)
                {
                    crowns.insert(key);
                    crown_draws += 1;
                    if proofs {
                        let name = match src.atlas.as_ref() {
                            "ORG_CT_FALLTREETOP1" | "ORG_CT_FALLTREE2" => "Maple",
                            "ORG_CT_POPLARFLORA" | "ORG_CT_FARMTREES1" => "Poplar",
                            "ORG_CEDAR_JG" | "ORG_SPRUCE_JG" | "ORG_REDWOOD_LIMBS"
                            | "ORG_REDWOOD_TOPS" => "Evergreen",
                            _ => return Err("unexpected replacement tree".into()),
                        };
                        if exported.insert(name) {
                            let dir = Path::new("target/facade-materials");
                            std::fs::create_dir_all(dir)?;
                            image::save_buffer(
                                dir.join(format!("crown-{name}.png")),
                                &mesh.texture.rgba,
                                mesh.texture.width,
                                mesh.texture.height,
                                image::ColorType::Rgba8,
                            )?;
                        }
                    }
                    vertices += mesh.vertices.len();
                    triangles += mesh.indices.len() / 3;
                    assert!(mesh
                        .vertices
                        .iter()
                        .all(|v| glam::Vec3::from(v.normal).is_normalized()));
                }
                if solid.starts_with("XB_") {
                    let building = buildings.entry(key).or_default();
                    if remaining.is_some() {
                        if building.solid.is_empty() {
                            building.solid.push_str(solid);
                        }
                        building.draws += 1;
                        building.triangles += di / 3;
                        building.movable |=
                            source.ends_with(":m63") || source.ends_with(":breaker");
                        building.atlases.insert(src.atlas.clone());
                        building.treatments.insert(environment_treatment(mesh));
                    }
                    // Existing canvas tailoring grows these two draws too.
                    // Only count shell vertices added to the imported draw.
                    if dv > *nv
                        && src.model_lods.is_none()
                        && !matches!(&*src.atlas, "ARC_LB_STRIP" | "ARC_LB_STRIPB")
                    {
                        let added = di
                            .checked_sub(*ni)
                            .ok_or("shell removed source triangles")?;
                        shells.add(key, dv - nv, added);
                        if let Some(w) = &mut fittings {
                            let pose = match mesh.name.rsplit(':').next() {
                                Some(p @ ("m63" | "breaker")) => p,
                                _ => "static",
                            };
                            writeln!(
                                w,
                                "{}\t{}\t{}\t{}\t{}\t{}\t{pose}\t{}\t{}\t{}",
                                sector.id,
                                src.scene,
                                src.placement,
                                src.draw,
                                mesh.name.split(':').nth(2).unwrap_or_default(),
                                src.atlas,
                                ni / 3,
                                di / 3,
                                dv - nv
                            )?;
                        }
                    }
                    let role = material_role(&mesh.name);
                    let glazed = role.starts_with("Glazed(");
                    if glazed {
                        glass += 1;
                    }
                    if (role.starts_with("Wall(") || glazed)
                        && matches!(
                            environment_treatment(mesh),
                            "brick"
                                | "stone"
                                | "plaster"
                                | "roof"
                                | "wood"
                                | "siding"
                                | "awning"
                                | "concrete"
                        )
                    {
                        wall_draws += 1;
                        walls.insert(key);
                    }
                }
            }
            if mesh
                .environment
                .as_ref()
                .is_some_and(|s| s.model_lods.is_some())
            {
                models += 1;
            } else if *size == (256, 64) && (mesh.texture.width, mesh.texture.height) == (512, 128)
            {
                panels += 1;
            }
        }
        if row_trunks.next().is_some() {
            return Err(format!("sector {} has unmatched stand trunks", sector.id).into());
        }
        let (mut trees, mut stems, mut sprays, mut fixtures, mut trim, mut bytes) =
            (0, 0, 0, 0, 0, 0);
        for m in &scene.meshes[original.len()..] {
            let triangles = m.indices.len() / 3;
            if m.name.contains(":Trunk:STAND") {
                trunks.draw(placement(m)?, m);
                continue;
            }
            if m.name.ends_with(":ROOFSHELL") {
                roofs.draw(placement(m)?, m);
                continue;
            }
            if m.name.ends_with(":SKYLINESHELL") {
                skyline.draw(placement(m)?, m);
                continue;
            }
            if m.name.ends_with(":EAVESHELL") {
                eaves.draw(placement(m)?, m);
                continue;
            }
            bytes += m.vertices.len() * size_of::<Vertex>() + m.indices.len() * size_of::<u32>();
            if m.name.ends_with(":treecards:DETAIL") {
                trees += 1;
                sprays += triangles;
            } else if m.name.ends_with(":Trunk:DETAIL") {
                stems += triangles;
            } else {
                fixtures += 1;
                trim += triangles;
            }
        }
        let covered = |k: &Placement| {
            shells.placements.contains(k)
                || roofs.placements.contains(k)
                || eaves.placements.contains(k)
        };
        let xb = buildings.keys().filter(|k| covered(k)).count();
        if let Some(w) = remaining.as_mut() {
            for (&(scene, id), b) in &buildings {
                if covered(&(scene, id)) {
                    continue;
                }
                writeln!(
                    w,
                    "{}\t{scene}\t{id}\t{}\t{}\t{}\t{}\t{}\t{}",
                    sector.id,
                    b.category(),
                    b.solid,
                    b.draws,
                    b.triangles,
                    b.treatments.iter().copied().collect::<Vec<_>>().join(","),
                    b.atlases
                        .iter()
                        .map(|a| a.as_ref())
                        .collect::<Vec<_>>()
                        .join(",")
                )?;
            }
        }
        write!(
            out,
            "{}\t{trees}\t{stems}\t{sprays}\t{fixtures}\t{trim}\t{bytes}\t{models}\t{panels}\t{crown_draws}\t{}\t{vertices}\t{triangles}\t{}\t{}\t{wall_draws}\t{glass}",
            sector.id,crowns.len(),buildings.len(),walls.len()
        )?;
        for c in [
            &stand, &trunks, &pan, &xt, &other, &m63, &rows, &flat, &terrain, &shells, &roofs,
            &skyline, &eaves,
        ] {
            c.columns(&mut out)?;
        }
        stand_delta += trunks.bytes();
        let xb_bytes = shells.bytes() + roofs.bytes() + eaves.bytes();
        let sky_bytes = skyline.bytes();
        let pass = stand_delta + xb_bytes + sky_bytes;
        delta += bytes as i64 + trunks.bytes() + roofs.bytes() + eaves.bytes() + sky_bytes;
        let forest = nfsmw_render::audit_near_forest(&mut scene)?;
        write!(
            out,
            "\t{xb}\t{}\t{stand_delta}\t{xb_bytes}\t{sky_bytes}\t{pass}\t{delta}",
            buildings.len() - xb
        )?;
        writeln!(
            out,
            "\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            forest.draws,
            forest.crowns,
            forest.rows,
            forest.moving,
            forest.bare,
            forest.maple,
            forest.poplar,
            forest.evergreen
        )?;
        if (i + 1) % 100 == 0 || i + 1 == registry.len() {
            out.flush()?;
            eprintln!("{} of {} sectors audited", i + 1, registry.len());
        }
    }
    out.flush()?;
    for mut f in [remaining, stands, fittings].into_iter().flatten() {
        f.flush()?;
    }
    Ok(())
}
