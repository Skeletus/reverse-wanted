use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::Path::new(r"D:\NFS MW\Need for Speed Most Wanted 2005");
    let mut f = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let directory = nfsmw_formats::scenery::directory(
        &std::fs::read(root.join("TRACKS/L2RA.BUN"))?,
        f.metadata()?.len() as usize,
    )?;
    for id in [141, 143, 164] {
        let section = directory
            .iter()
            .find(|s| s.id == id)
            .ok_or("missing section")?;
        f.seek(SeekFrom::Start(section.stream_offset as u64))?;
        let mut bytes = vec![0; section.stream_bytes];
        f.read_exact(&mut bytes)?;
        let g = nfsmw_formats::collision::parse_sector(&bytes, section.stream_offset)?;
        let mut o = File::create(format!("analysis/m6.1/completion/sector{id}-vertices.csv"))?;
        writeln!(o, "triangle,flags,material,ax,ay,az,bx,by,bz,cx,cy,cz")?;
        for (i, t) in g.triangles.iter().enumerate() {
            let a = t.vertices[0];
            let b = t.vertices[1];
            let c = t.vertices[2];
            writeln!(
                o,
                "{i},{},{:08x},{},{},{},{},{},{},{},{},{}",
                t.flags, t.material_key, a[2], a[1], a[0], b[2], b[1], b[0], c[2], c[1], c[0]
            )?;
        }
    }
    Ok(())
}
