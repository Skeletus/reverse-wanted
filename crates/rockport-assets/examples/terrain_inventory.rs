//! Stream the installed map through the renderer's actual terrain worker.
//! Usage: cargo run --offline -p rockport-assets --example terrain_inventory > terrain.csv
use rockport_assets::sector::SectorLoader;
use std::{
    io::{BufWriter, Write},
    path::Path,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::var("NFS_MW_ROOT")?;
    let mut loader = SectorLoader::new(Path::new(&root))?;
    let sectors = loader.streaming_inventory()?;
    let clearance = loader.terrain_clearance()?;
    eprintln!("CPU clearance payload: {} bytes", clearance.payload_bytes());
    let mut out = BufWriter::new(std::io::stdout().lock());
    writeln!(out,"sector,terrain_batches,source_triangles,near_triangles,far_triangles,displaced_vertices,protected_vertices,instances,extra_buffer_bytes,max_displacement_m")?;
    for s in &sectors {
        let (scene, _, _) = loader.load(s.id)?;
        let t = nfsmw_render::terrain_stats(scene, &clearance)?;
        writeln!(
            out,
            "{},{},{},{},{},{},{},{},{},{:.4}",
            s.id,
            t.draws,
            t.input_triangles,
            t.near_triangles,
            t.far_triangles,
            t.displaced_vertices,
            t.protected_vertices,
            t.instances,
            t.extra_bytes,
            t.max_offset
        )?;
    }
    out.flush()?;
    eprintln!("Audited {} sectors", sectors.len());
    Ok(())
}
