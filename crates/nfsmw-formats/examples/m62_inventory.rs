//! Read-only inventory of original CARP collision participation metadata.
use std::{
    collections::BTreeMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::args()
        .nth(1)
        .unwrap_or_else(|| r"D:\NFS MW\Need for Speed Most Wanted 2005".into());
    let root = Path::new(&root);
    let mut f = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let entries = nfsmw_formats::scenery::directory(
        &std::fs::read(root.join("TRACKS/L2RA.BUN"))?,
        f.metadata()?.len() as usize,
    )?;
    println!("sector,instances,triangles,walls,kind,activation_group,count,instance_flags,flags");
    for e in entries {
        f.seek(SeekFrom::Start(e.stream_offset as u64))?;
        let mut bytes = vec![0; e.stream_bytes];
        f.read_exact(&mut bytes)?;
        let g = nfsmw_formats::collision::parse_sector(&bytes, e.stream_offset)?;
        let mut counts = BTreeMap::new();
        for t in &g.triangles {
            *counts
                .entry(("strip", t.activation_group, t.instance_flags >> 16, t.flags))
                .or_insert(0usize) += 1;
        }
        for w in &g.walls {
            *counts
                .entry(("wall", w.activation_group, w.instance_flags >> 16, w.flags))
                .or_insert(0usize) += 1;
        }
        if counts.is_empty() {
            counts.insert(("empty", 0, 0, 0), 0);
        }
        for ((kind, group, flags, tri_flags), n) in counts {
            println!(
                "{},{},{},{},{},{},{},{:#x},{:#x}",
                e.id,
                g.instances,
                g.triangles.len(),
                g.walls.len(),
                kind,
                group,
                n,
                flags,
                tri_flags
            );
        }
    }
    Ok(())
}
