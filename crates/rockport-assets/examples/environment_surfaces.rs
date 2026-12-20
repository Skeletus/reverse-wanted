//! Audit installed scenery with `environment_surfaces target/surface-audit`.
//! Geometry totals cover the renderer's audited draws before batching. The
//! signed byte delta compares final and previous vertex/index buffers only.
use nfsmw_render::{audit_surfaces, SurfaceDraw, Vertex};
use rockport_assets::sector::SectorLoader;
use std::{
    collections::BTreeSet,
    error::Error,
    fs::{self, File},
    io::{self, BufWriter, Write},
    mem::size_of,
    path::{Path, PathBuf},
};

const GROUPS: [&str; 4] = ["XB", "XW", "TRN", "trunk"];
const DRAW_HEADER: &str = "sector\tscene\tplacement\tdraw\tgroup\tsolid\tatlas\tpose\tlayer\tsource_vertices\tsource_triangles\tprevious_vertices\tprevious_triangles\tvertices\ttriangles\tdelta_bytes";

fn delta_bytes(previous: (usize, usize), current: (usize, usize)) -> i64 {
    let bytes =
        |(v, t): (usize, usize)| (v * size_of::<Vertex>() + 3 * t * size_of::<u32>()) as i64;
    bytes(current) - bytes(previous)
}

fn replaced_trunk(d: &SurfaceDraw) -> bool {
    d.group == "trunk" && (24..=27).contains(&d.layer)
}

fn exception(d: &SurfaceDraw) -> Option<&'static str> {
    let original =
        d.vertices == d.source_vertices && d.triangles == d.source_triangles && !replaced_trunk(d);
    match (d.layer == 0, original) {
        (true, true) => Some("zero_layer,original_geometry"),
        (true, false) => Some("zero_layer"),
        (false, true) => Some("original_geometry"),
        (false, false) => None,
    }
}

#[derive(Default)]
struct Counts {
    draws: usize,
    placements: BTreeSet<(u32, usize)>,
    m63: usize,
    breaker: usize,
    layered: usize,
    trunks: usize,
    remaining: usize,
    source: (usize, usize),
    previous: (usize, usize),
    current: (usize, usize),
}

impl Counts {
    fn add(&mut self, d: &SurfaceDraw, remaining: bool) {
        self.draws += 1;
        self.placements.insert((d.scene, d.placement));
        self.m63 += usize::from(d.pose == "m63");
        self.breaker += usize::from(d.pose == "breaker");
        self.layered += usize::from(d.layer != 0);
        self.trunks += usize::from(replaced_trunk(d));
        self.remaining += usize::from(remaining);
        self.source.0 += d.source_vertices;
        self.source.1 += d.source_triangles;
        self.previous.0 += d.previous_vertices;
        self.previous.1 += d.previous_triangles;
        self.current.0 += d.vertices;
        self.current.1 += d.triangles;
    }

    fn columns(&self, out: &mut impl Write) -> io::Result<()> {
        for n in [
            self.draws,
            self.placements.len(),
            self.draws - self.m63 - self.breaker,
            self.m63,
            self.breaker,
            self.layered,
            self.trunks,
            self.remaining,
            self.source.0,
            self.source.1,
            self.previous.0,
            self.previous.1,
            self.current.0,
            self.current.1,
        ] {
            write!(out, "\t{n}")?;
        }
        write!(out, "\t{}", delta_bytes(self.previous, self.current))
    }
}

fn write_draw(out: &mut impl Write, sector: u32, d: &SurfaceDraw) -> io::Result<()> {
    write!(
        out,
        "{sector}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        d.scene,
        d.placement,
        d.draw,
        d.group,
        d.solid,
        d.atlas,
        d.pose,
        d.layer,
        d.source_vertices,
        d.source_triangles,
        d.previous_vertices,
        d.previous_triangles,
        d.vertices,
        d.triangles,
        delta_bytes(
            (d.previous_vertices, d.previous_triangles),
            (d.vertices, d.triangles)
        )
    )
}

fn report(dir: &Path, name: &str) -> io::Result<BufWriter<File>> {
    let path = dir.join(name);
    if path.is_symlink() {
        return Err(io::Error::other(format!(
            "refusing symlink {}",
            path.display()
        )));
    }
    Ok(BufWriter::new(File::create(path)?))
}

fn main() -> Result<(), Box<dyn Error>> {
    // Select the audited pass before the loader initializes any renderer state.
    std::env::set_var("ROCKPORT_ENVIRONMENT", "remastered");
    let mut args = std::env::args_os().skip(1);
    let (Some(dir), None) = (args.next(), args.next()) else {
        return Err("usage: environment_surfaces OUTPUT_DIRECTORY".into());
    };
    let root =
        PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?).canonicalize()?;
    let dir = std::env::current_dir()?.join(dir);
    let parent = dir
        .ancestors()
        .find(|p| p.exists())
        .ok_or("invalid output directory")?;
    if parent.canonicalize()?.starts_with(&root) {
        return Err("keep audit output outside the game installation".into());
    }
    let mut loader = SectorLoader::new(&root)?;
    let mut sectors = loader.streaming_inventory()?;
    sectors.sort_by_key(|s| s.id);
    if sectors.is_empty() || sectors.windows(2).any(|w| w[0].id == w[1].id) {
        return Err("empty inventory or duplicate sector ID".into());
    }
    if sectors.len() != 605 {
        eprintln!(
            "Expected 605 sectors, auditing all {} installed sectors",
            sectors.len()
        );
    }
    fs::create_dir_all(&dir)?;
    let mut geometry = report(&dir, "geometry.tsv")?;
    let mut draws = report(&dir, "draws.tsv")?;
    let mut remaining = report(&dir, "remaining.tsv")?;
    writeln!(draws, "{DRAW_HEADER}")?;
    writeln!(remaining, "{DRAW_HEADER}\treason")?;
    write!(geometry, "sector")?;
    for prefix in ["", "xb_", "xw_", "trn_", "trunk_"] {
        for column in [
            "draws",
            "placements",
            "static_draws",
            "m63_draws",
            "breaker_draws",
            "layered_draws",
            "replacement_draws",
            "remaining_draws",
            "source_vertices",
            "source_triangles",
            "previous_vertices",
            "previous_triangles",
            "vertices",
            "triangles",
            "delta_bytes",
        ] {
            write!(geometry, "\t{prefix}{column}")?;
        }
    }
    writeln!(geometry)?;
    let (mut audited, mut exceptions) = (0, 0);
    for (i, sector) in sectors.iter().enumerate() {
        let id = sector.id;
        let (scene, _, _) = loader.load(id)?;
        let mut rows = audit_surfaces(scene).map_err(|e| format!("sector {id}: {e}"))?;
        rows.sort_by_key(|d| (d.scene, d.placement, d.draw));
        let mut all = Counts::default();
        let mut groups: [Counts; 4] = Default::default();
        for d in &rows {
            let group = GROUPS
                .iter()
                .position(|&g| g == d.group)
                .ok_or_else(|| format!("sector {id}: unknown group {}", d.group))?;
            if !matches!(d.pose, "static" | "m63" | "breaker")
                || d.solid.contains(['\t', '\r', '\n'])
                || d.atlas.contains(['\t', '\r', '\n'])
            {
                return Err(format!(
                    "sector {id}: invalid metadata at {}:{}:{}",
                    d.scene, d.placement, d.draw
                )
                .into());
            }
            let reason = exception(d);
            all.add(d, reason.is_some());
            groups[group].add(d, reason.is_some());
            write_draw(&mut draws, id, d)?;
            writeln!(draws)?;
            if let Some(reason) = reason {
                write_draw(&mut remaining, id, d)?;
                writeln!(remaining, "\t{reason}")?;
            }
        }
        write!(geometry, "{id}")?;
        all.columns(&mut geometry)?;
        for group in &groups {
            group.columns(&mut geometry)?;
        }
        writeln!(geometry)?;
        audited += all.draws;
        exceptions += all.remaining;
        if (i + 1) % 100 == 0 || i + 1 == sectors.len() {
            for writer in [&mut geometry, &mut draws, &mut remaining] {
                writer.flush()?;
            }
            eprintln!(
                "{} of {} sectors, {audited} draws, {exceptions} remaining",
                i + 1,
                sectors.len()
            );
        }
    }
    Ok(())
}
