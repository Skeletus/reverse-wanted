use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(r"D:\NFS MW\Need for Speed Most Wanted 2005");
    let mut f = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let d = nfsmw_formats::scenery::directory(
        &std::fs::read(root.join("TRACKS/L2RA.BUN"))?,
        f.metadata()?.len() as usize,
    )?;
    let mut o = File::create("analysis/m6.1.5/map-fidelity/asphalt-outlier-collision-detail.tsv")?;
    writeln!(o,"section\ttriangle\tx\ty\tz\tup_normal_abs\tflags\tstrip_flags\tinstance_flags\tinstance\tmodel\tviewer_vertices")?;
    let mut context =
        File::create("analysis/m6.1.5/map-fidelity/sector1670-collision-context.tsv")?;
    writeln!(context,"triangle\tmaterial\tx\ty\tz\tup_normal_abs\tflags\tstrip_flags\tinstance_flags\tinstance\tmodel\tviewer_vertices")?;
    for e in d.iter().filter(|e| [1670, 1748].contains(&e.id)) {
        f.seek(SeekFrom::Start(e.stream_offset as u64))?;
        let mut b = vec![0; e.stream_bytes];
        f.read_exact(&mut b)?;
        for (i, t) in nfsmw_formats::collision::parse_sector(&b, e.stream_offset)?
            .triangles
            .iter()
            .enumerate()
        {
            let p = t.vertices.map(|v| [v[2], v[1], v[0]]);
            let c: [f32; 3] = std::array::from_fn(|i| (p[0][i] + p[1][i] + p[2][i]) / 3.);
            let a: [f32; 3] = std::array::from_fn(|i| p[1][i] - p[0][i]);
            let b: [f32; 3] = std::array::from_fn(|i| p[2][i] - p[0][i]);
            let n = [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ];
            let len = n.iter().map(|v| v * v).sum::<f32>().sqrt();
            if e.id == 1670
                && (t.instance_index == 20
                    || ((c[0] - 3837.625).powi(2) + (c[2] - 304.08334).powi(2)) < 400.)
            {
                writeln!(
                    context,
                    "{i}\t{:08x}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{p:?}",
                    t.material_key,
                    c[0],
                    c[1],
                    c[2],
                    n[1].abs() / len,
                    t.flags,
                    t.strip_flags,
                    t.instance_flags,
                    t.instance_index,
                    t.model_id
                )?;
            }
            if t.material_key != 0x6ca26f9b {
                continue;
            }
            writeln!(
                o,
                "{}\t{i}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{p:?}",
                e.id,
                c[0],
                c[1],
                c[2],
                n[1].abs() / len,
                t.flags,
                t.strip_flags,
                t.instance_flags,
                t.instance_index,
                t.model_id
            )?;
        }
    }
    Ok(())
}
