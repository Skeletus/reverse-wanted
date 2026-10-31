//! Read-only inventory of native player-view rejection bits in original assets.
use nfsmw_formats::scenery;
use std::{
    collections::BTreeMap,
    error::Error,
    io::{Read, Seek, SeekFrom, Write},
    path::PathBuf,
};
fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(std::env::var("NFS_MW_ROOT")?);
    let destination = PathBuf::from(std::env::args().nth(1).ok_or("output directory required")?);
    std::fs::create_dir_all(&destination)?;
    let mut file = std::fs::File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let directory = scenery::directory(
        &std::fs::read(root.join("TRACKS/L2RA.BUN"))?,
        file.metadata()?.len() as usize,
    )?;
    let mut csv = std::io::BufWriter::new(std::fs::File::create(
        destination.join("player-view-audit.csv"),
    )?);
    writeln!(
        csv,
        "disk,scene,instance,model,key,name,flags,bit2,bit16,tx,ty,tz"
    )?;
    let mut counts = BTreeMap::<String, (usize, usize)>::new();
    let mut total = 0;
    let mut rejected = 0;
    for sector in directory.into_iter().filter(|s| s.id < 2400) {
        file.seek(SeekFrom::Start(sector.stream_offset as u64))?;
        let mut data = vec![0; sector.stream_bytes];
        file.read_exact(&mut data)?;
        for scene in scenery::parse(&data, sector.stream_offset)? {
            for (i, p) in scene.placements.iter().enumerate() {
                let m = &scene.models[p.model_index];
                let prefix = m.name.split('_').next().unwrap_or("").to_owned();
                let c = counts.entry(prefix).or_default();
                c.0 += 1;
                total += 1;
                // Independent transcription of native 729120 with the
                // unconditional player-view mask bits built by 4fae40.
                let mut flags = p.flags;
                if flags & 0x08000040 != 0 {
                    flags |= 0x08000040;
                }
                let reject = ((flags ^ 0xffffff60) & 0x12 & 0x080000ff) != 0;
                if reject {
                    c.1 += 1;
                    rejected += 1;
                    writeln!(
                        csv,
                        "{},{},{i},{},{:08x},{},{:08x},{},{},{},{},{}",
                        sector.id,
                        scene.section_id,
                        p.model_index,
                        m.keys[0],
                        m.name,
                        p.flags,
                        p.flags & 2 != 0,
                        p.flags & 16 != 0,
                        p.translation[0],
                        p.translation[2],
                        -p.translation[1]
                    )?;
                }
            }
        }
    }
    println!("total={total} rejected={rejected}");
    for (prefix, (n, r)) in counts {
        println!("{prefix}: total={n} rejected={r}");
    }
    Ok(())
}
