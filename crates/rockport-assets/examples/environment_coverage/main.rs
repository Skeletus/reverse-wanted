//! Inspect actual free-roam submissions. Only the summary and self-contained
//! dashboard belong in review. Draw and exclusion ledgers stay under target.
//! cargo run --offline -p rockport-assets --example environment_coverage
use glam::Vec3;
use nfsmw_render::{environment_treatment, graphics::material_role, EnvironmentSource, Mesh};
use rockport_assets::sector::SectorLoader;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    env,
    error::Error,
    fs::{self, File},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Default, Serialize)]
struct Totals {
    draws: usize,
    assigned: usize,
    missing_images: usize,
    triangles: usize,
}

impl Totals {
    fn record(&mut self, treatment: &str, missing: bool, triangles: usize) {
        self.draws += 1;
        self.assigned += usize::from(treatment != "source");
        self.missing_images += usize::from(missing);
        self.triangles += triangles;
    }
}

#[derive(Default, Serialize)]
struct Report {
    totals: Totals,
    catalog_models: usize,
    placements: usize,
    solids: usize,
    atlas_keys: usize,
    atlas_variants: usize,
    unique_images: usize,
    repeated_keys_with_different_images: usize,
    missing_keys: usize,
    placements_without_draws: BTreeMap<&'static str, usize>,
    excluded_global_sectors: Vec<u32>,
    sectors: BTreeMap<u32, Totals>,
    alpha: BTreeMap<String, Totals>,
    roles: BTreeMap<String, Totals>,
    treatments: BTreeMap<&'static str, Totals>,
    source_atlases: BTreeMap<String, Totals>,
    replacement_models: BTreeMap<String, Totals>,
}

#[derive(Default)]
struct Census {
    report: Report,
    ids: HashSet<Arc<str>>,
    placements: HashSet<(u32, u32, usize)>,
    solids: HashSet<u32>,
    images: HashSet<([u32; 2], [u8; 32])>,
    atlases: BTreeMap<u32, BTreeSet<([u32; 2], [u8; 32])>>,
    missing: HashSet<u32>,
}

fn hex(bytes: &[u8; 32]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(64);
    for byte in bytes {
        write!(&mut s, "{byte:02x}").unwrap()
    }
    s
}

fn local_bounds(mesh: &Mesh, source: &EnvironmentSource) -> Result<[f32; 6]> {
    let inverse = source.local_to_world.inverse();
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for &index in &mesh.indices {
        let v = mesh
            .vertices
            .get(index as usize)
            .ok_or("bad source index")?;
        let point = inverse.transform_point3(v.position.into());
        lo = lo.min(point);
        hi = hi.max(point);
    }
    if !lo.is_finite() || !hi.is_finite() {
        return Err(format!("invalid bounds for {}", mesh.name).into());
    }
    Ok([lo.x, lo.y, lo.z, hi.x, hi.y, hi.z])
}

impl Census {
    fn record(
        &mut self,
        disk: u32,
        mesh: &Mesh,
        source: &EnvironmentSource,
        size: [u32; 2],
        out: &mut impl Write,
    ) -> Result<()> {
        let role = material_role(&mesh.name);
        let treatment = environment_treatment(mesh);
        let alpha = format!("{:?}", source.alpha);
        let missing = source.fingerprint == [0; 32];
        let triangles = mesh.indices.len() / 3;
        let s = &mut self.report;
        if treatment == "source" {
            let name = if missing {
                "unresolved"
            } else {
                source.atlas.as_ref()
            };
            s.source_atlases
                .entry(format!("{} · {:08x}", name, source.texture_key))
                .or_default()
                .record(treatment, missing, triangles);
        }
        if treatment == "replacement-model" {
            let model = mesh.name.split(':').nth(2).unwrap_or(&mesh.name);
            s.replacement_models
                .entry(model.into())
                .or_default()
                .record(treatment, missing, triangles);
        }
        for counter in [
            &mut s.totals,
            s.sectors.entry(disk).or_default(),
            s.alpha.entry(alpha.clone()).or_default(),
            s.roles.entry(role.clone()).or_default(),
            s.treatments.entry(treatment).or_default(),
        ] {
            counter.record(treatment, missing, triangles);
        }
        self.ids.insert(Arc::clone(&source.catalog_id));
        self.placements
            .insert((disk, source.scene, source.placement));
        self.solids.insert(source.solid);
        if missing {
            self.missing.insert(source.texture_key);
        } else {
            let key = (size, source.fingerprint);
            self.images.insert(key);
            self.atlases
                .entry(source.texture_key)
                .or_default()
                .insert(key);
        }
        let bounds = local_bounds(mesh, source)?;
        let [x, y, z] = source.local_to_world.w_axis.truncate().to_array();
        let name = mesh.name.replace(['\t', '\r', '\n'], " ");
        let atlas = source.atlas.replace(['\t', '\r', '\n'], " ");
        writeln!(out, "{disk}\t{}\t{}\t{}\t{:08x}\t{}\t{name}\t{:08x}\t{atlas}\t{}\t{}\t{}\t{alpha}\t{role}\t{treatment}\t{triangles}\t{x:.4}\t{y:.4}\t{z:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}\t{:.4}",
            source.scene, source.placement, source.catalog_id, source.solid, source.draw, source.texture_key,
            if missing { "missing".to_owned() } else { hex(&source.fingerprint) }, size[0], size[1],
            bounds[0], bounds[1], bounds[2], bounds[3], bounds[4], bounds[5])?;
        Ok(())
    }

    fn finish(mut self) -> Report {
        let s = &mut self.report;
        s.catalog_models = self.ids.len();
        s.placements = self.placements.len();
        s.solids = self.solids.len();
        s.unique_images = self.images.len();
        s.atlas_keys = self.atlases.len();
        s.atlas_variants = self.atlases.values().map(BTreeSet::len).sum();
        s.repeated_keys_with_different_images =
            self.atlases.values().filter(|set| set.len() > 1).count();
        s.missing_keys = self.missing.len();
        self.report
    }
}

fn report(directory: &Path, summary: &Report) -> Result<()> {
    fs::create_dir_all(directory)?;
    let json = serde_json::to_string(summary)?;
    let embedded = json.replace('<', "\\u003c");
    let page = include_str!("dashboard.html").replace("__CENSUS__", &embedded);
    fs::write(directory.join("coverage.json"), json)?;
    fs::write(directory.join("index.html"), page)?;
    Ok(())
}

fn main() -> Result<()> {
    let root = env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT to the installed game")?;
    let mut args = env::args_os().skip(1);
    let output = PathBuf::from(
        args.next()
            .unwrap_or_else(|| "target/rockport-environment".into()),
    );
    let publish = args.next().map(PathBuf::from);
    if args.next().is_some() {
        return Err("usage: environment_coverage [local-output [summary-output]]".into());
    }
    let mut loader = SectorLoader::new(Path::new(&root))?;
    let mut sectors = loader.streaming_inventory()?;
    sectors.sort_by_key(|s| s.id);
    let mut census = Census::default();
    for sector in loader.inventory()? {
        if !sectors.iter().any(|s| s.id == sector.id) {
            census.report.excluded_global_sectors.push(sector.id);
        }
    }
    fs::create_dir_all(&output)?;
    let mut draws = BufWriter::new(File::create(output.join("draws.tsv"))?);
    let mut omissions = BufWriter::new(File::create(output.join("exclusions.tsv"))?);
    writeln!(draws,"disk\tscene\tplacement\tcatalog_id\tsolid_key\tdraw\tmesh\tatlas_key\tatlas\traw_rgba_sha256\twidth\theight\talpha\trole\ttreatment\ttriangles\tpivot_x\tpivot_y\tpivot_z\tmin_x\tmin_y\tmin_z\tmax_x\tmax_y\tmax_z")?;
    writeln!(omissions, "disk\tscene\tplacement\tcatalog_id\treason")?;
    for (i, sector) in sectors.iter().enumerate() {
        let disk = sector.id;
        let (scene, audit) = loader
            .load_audited(disk)
            .map_err(|e| format!("sector {disk}: {e}"))?;
        let mut unique = HashSet::new();
        for mesh in &scene.meshes {
            let source = mesh
                .environment
                .as_ref()
                .ok_or("missing environment metadata")?;
            if source.disk != disk || !unique.insert((source.scene, source.placement, source.draw))
            {
                return Err(
                    format!("sector {disk}: duplicate or mismatched draw {}", mesh.name).into(),
                );
            }
            let size = *audit
                .atlas_dimensions
                .get(&source.texture_key)
                .ok_or("unknown atlas key")?;
            census.record(disk, mesh, source, size, &mut draws)?;
        }
        for e in audit.exclusions {
            *census
                .report
                .placements_without_draws
                .entry(e.reason)
                .or_default() += 1;
            writeln!(
                omissions,
                "{disk}\t{}\t{}\t{}\t{}",
                e.scene, e.placement, e.catalog_id, e.reason
            )?;
        }
        if (i + 1) % 50 == 0 || i + 1 == sectors.len() {
            eprintln!(
                "{}/{} sectors, {} draws",
                i + 1,
                sectors.len(),
                census.report.totals.draws
            );
        }
    }
    draws.flush()?;
    omissions.flush()?;
    let summary = census.finish();
    if sectors.is_empty() || summary.sectors.len() != sectors.len() {
        return Err("incomplete free-roam coverage".into());
    }
    report(&output, &summary)?;
    if let Some(directory) = publish {
        report(&directory, &summary)?;
    }
    println!(
        "{} draws, {} placements, {} models, {} assigned, {} unresolved images",
        summary.totals.draws,
        summary.placements,
        summary.catalog_models,
        summary.totals.assigned,
        summary.totals.missing_images
    );
    Ok(())
}
