//! Full streaming-world CPU draw census. Not GPU or original-game parity evidence.
use rockport_assets::sector::SectorLoader;
use std::{collections::BTreeMap, error::Error, fs, io::Write, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let root =
        PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?).canonicalize()?;
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("output directory required")?,
    )
    .canonicalize()?;
    if output.starts_with(&root) {
        return Err("original installation is read only".into());
    }
    let create = |name| {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output.join(name))
    };
    let mut draws = std::io::BufWriter::new(create("render-ready.csv")?);
    let mut sectors = std::io::BufWriter::new(create("render-sectors.csv")?);
    let mut diagnostics = std::io::BufWriter::new(create("render-diagnostics.txt")?);
    writeln!(
        draws,
        "disk_section,scene_id,placement_index,draws,vertices,indices"
    )?;
    writeln!(sectors, "disk_section,status,draws,payload_bytes")?;
    let mut loader = SectorLoader::new(&root)?;
    let inventory = loader.streaming_inventory()?;
    for (ordinal, sector) in inventory.iter().enumerate() {
        match loader.load(sector.id) {
            Ok((scene, report, _)) => {
                let mut owners = std::collections::BTreeSet::new();
                let mut placements = BTreeMap::<(u32, usize), [usize; 3]>::new();
                for mesh in &scene.meshes {
                    let mut parts = mesh.name.split(':');
                    if let (Some(id), Some(index)) = (parts.next(), parts.next()) {
                        if let (Ok(id), Ok(index)) = (id.parse(), index.parse()) {
                            if mesh.name.ends_with(":m63") {
                                owners.insert((id, index));
                            }
                            let totals = placements.entry((id, index)).or_default();
                            totals[0] += 1;
                            totals[1] += mesh.vertices.len();
                            totals[2] += mesh.indices.len();
                        }
                    }
                }
                for prop in loader.load_prop_registrations(sector.id)? {
                    let key = (prop.identity.scene_id, prop.identity.placement_index);
                    if !owners.contains(&key) {
                        writeln!(
                            diagnostics,
                            "MISSING PROP DRAW {} {key:?} {}",
                            sector.id, prop.model_name
                        )?;
                    }
                }
                for ((id, index), [count, vertices, indices]) in placements {
                    writeln!(
                        draws,
                        "{},{id},{index},{count},{vertices},{indices}",
                        sector.id
                    )?;
                }
                writeln!(
                    sectors,
                    "{},ready,{},{}",
                    sector.id,
                    scene.meshes.len(),
                    nfsmw_render::scene_payload_bytes(&scene)
                )?;
                writeln!(diagnostics, "SECTOR {}\n{report}", sector.id)?;
            }
            Err(error) => {
                writeln!(sectors, "{},error,0,0", sector.id)?;
                writeln!(diagnostics, "SECTOR {} ERROR {error}", sector.id)?;
            }
        }
        draws.flush()?;
        sectors.flush()?;
        if ordinal % 25 == 0 {
            eprintln!("render audit {}/{}", ordinal + 1, inventory.len());
        }
    }
    Ok(())
}
