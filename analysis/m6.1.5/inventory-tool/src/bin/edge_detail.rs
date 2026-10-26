use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(r"D:\NFS MW\Need for Speed Most Wanted 2005");
    let mut f = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let directory = nfsmw_formats::scenery::directory(
        &std::fs::read(root.join("TRACKS/L2RA.BUN"))?,
        f.metadata()?.len() as usize,
    )?;
    let e = directory.iter().find(|e| e.id == 1670).unwrap();
    f.seek(SeekFrom::Start(e.stream_offset as u64))?;
    let mut b = vec![0; e.stream_bytes];
    f.read_exact(&mut b)?;
    let solids = nfsmw_formats::world_mesh::parse(&b, e.stream_offset)?;
    let scenes = nfsmw_formats::scenery::parse(&b, e.stream_offset)?;
    let q = [3837.625f32, -304.08334, 14.9609375];
    let mut o = File::create("analysis/m6.1.5/map-fidelity/sector1670-road-edge-distance.tsv")?;
    writeln!(o,"scene\tinstance\tsolid\tsolid_offset\txy_distance\tclosest_original_xyz\tedge_original_xyz\tplacement_flags")?;
    for scene in scenes {
        for (instance, p) in scene.placements.iter().enumerate() {
            let model = &scene.models[p.model_index];
            if !model.name.starts_with("TRN_") {
                continue;
            }
            let Some(s) = solids.iter().find(|s| s.key == model.keys[0]) else {
                continue;
            };
            let m = nfsmw_formats::world_mesh::decode(s)?;
            let mut best = (f32::INFINITY, [0.; 3], [[0.; 3]; 2]);
            for d in &m.draws {
                for triangle in d.indices.chunks_exact(3) {
                    let v = triangle
                        .iter()
                        .map(|&i| {
                            p.transform_point(m.streams[d.stream].vertices[i as usize].position)
                        })
                        .collect::<Vec<_>>();
                    for i in 0..3 {
                        let a = v[i];
                        let b = v[(i + 1) % 3];
                        let den = (b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2);
                        if den < 1e-8 {
                            continue;
                        }
                        let t = (((q[0] - a[0]) * (b[0] - a[0]) + (q[1] - a[1]) * (b[1] - a[1]))
                            / den)
                            .clamp(0., 1.);
                        let c: [f32; 3] = std::array::from_fn(|j| a[j] + t * (b[j] - a[j]));
                        if (c[2] - q[2]).abs() > 0.25 {
                            continue;
                        }
                        let dist = ((c[0] - q[0]).powi(2) + (c[1] - q[1]).powi(2)).sqrt();
                        if dist < best.0 {
                            best = (dist, c, [a, b]);
                        }
                    }
                }
            }
            if best.0 < 2. {
                writeln!(
                    o,
                    "{}\t{instance}\t{}\t{}\t{}\t{:?}\t{:?}\t{:08x}",
                    scene.section_id, s.name, s.offset, best.0, best.1, best.2, p.flags
                )?;
            }
        }
    }
    Ok(())
}
