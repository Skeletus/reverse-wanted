//! Stable geometry fingerprints for before/after installed-asset comparisons.
use rockport_assets::sector::SectorLoader;
use std::{error::Error, io::Write, path::PathBuf};
fn feed(hash: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *hash ^= u64::from(*b);
        *hash = hash.wrapping_mul(0x100000001b3);
    }
}
fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(std::env::var("NFS_MW_ROOT")?);
    let output = PathBuf::from(std::env::args().nth(1).ok_or("output directory required")?);
    std::fs::create_dir_all(&output)?;
    let mut loader = SectorLoader::new(&root)?;
    let mut meshes = std::fs::File::create(output.join("meshes.csv"))?;
    let mut collision = std::fs::File::create(output.join("collision.csv"))?;
    writeln!(meshes, "sector,name,vertices,triangles,fnv1a64")?;
    writeln!(collision, "sector,triangles,convex,fnv1a64")?;
    for id in [141, 744, 749, 944, 1052, 1053] {
        let (scene, report, _) = loader.load(id)?;
        std::fs::write(output.join(format!("sector{id}.txt")), report)?;
        for m in &scene.meshes {
            let mut hash = 0xcbf29ce484222325;
            for v in &m.vertices {
                for value in v.position {
                    feed(&mut hash, &value.to_bits().to_le_bytes());
                }
            }
            for i in &m.indices {
                feed(&mut hash, &i.to_le_bytes());
            }
            writeln!(
                meshes,
                "{id},{},{},{},{hash:016x}",
                m.name.replace(',', ";"),
                m.vertices.len(),
                m.indices.len() / 3
            )?;
        }
        let g = loader.collision_geometry(id)?;
        let mut hash = 0xcbf29ce484222325;
        for t in &g.triangles {
            for v in t.vertices {
                for value in v {
                    feed(&mut hash, &value.to_bits().to_le_bytes());
                }
            }
            feed(&mut hash, &t.material_key.to_le_bytes());
            feed(&mut hash, &[t.flags]);
            feed(&mut hash, &t.model_id.to_le_bytes());
            feed(&mut hash, &t.instance_index.to_le_bytes());
        }
        writeln!(
            collision,
            "{id},{},{},{hash:016x}",
            g.triangles.len(),
            g.unsupported_convex_records
        )?;
    }
    Ok(())
}
