use std::{
    collections::BTreeSet,
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::args()
        .nth(1)
        .unwrap_or(r"D:\NFS MW\Need for Speed Most Wanted 2005".into());
    let out = Path::new("analysis/m6.1.5");
    let mut stream = File::open(Path::new(&root).join("TRACKS/STREAML2RA.BUN"))?;
    let track = std::fs::read(Path::new(&root).join("TRACKS/L2RA.BUN"))?;
    let entries = nfsmw_formats::scenery::directory(&track, stream.metadata()?.len() as usize)?;
    let mut inventory = File::create(out.join("sector-inventory.tsv"))?;
    let mut placements = File::create(out.join("placement-inventory.tsv"))?;
    let mut failures = File::create(out.join("decode-failures.tsv"))?;
    let mut candidates = File::create(out.join("ground-candidates.tsv"))?;
    writeln!(inventory,"section\toffset\tbytes\tscenes\tplacements\tsolids\tvertices\tvisual_triangles\tcollision_triangles\tconvex_records\tmaterial_keys\tauthoring_groups")?;
    writeln!(
        placements,
        "section\tscene\tname\tmin_x\tmin_y\tmin_z\tmax_x\tmax_y\tmax_z"
    )?;
    writeln!(failures, "section\tstage\tname\terror")?;
    writeln!(
        candidates,
        "section\tviewer_x\tviewer_y\tviewer_z\tmaterial_key\ttriangle_area_twice"
    )?;
    for e in entries {
        stream.seek(SeekFrom::Start(e.stream_offset as u64))?;
        let mut bytes = vec![0; e.stream_bytes];
        stream.read_exact(&mut bytes)?;
        let (mut ns, mut np, mut solid_count, mut nv, mut nt, mut nc, mut convex) =
            (0, 0, 0, 0, 0, 0, 0);
        let mut groups = BTreeSet::new();
        let mut materials = BTreeSet::new();
        match nfsmw_formats::scenery::parse(&bytes, e.stream_offset) {
            Ok(scenes) => {
                ns = scenes.len();
                for s in scenes {
                    np += s.placements.len();
                    for p in s.placements {
                        let name = &s.models[p.model_index].name;
                        if name.starts_with("TRN_") {
                            groups.insert(name.split('_').nth(1).unwrap_or("").to_string());
                        }
                        writeln!(
                            placements,
                            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                            e.id,
                            s.section_id,
                            name,
                            p.bounds_min[0],
                            p.bounds_min[1],
                            p.bounds_min[2],
                            p.bounds_max[0],
                            p.bounds_max[1],
                            p.bounds_max[2]
                        )?;
                    }
                }
            }
            Err(x) => writeln!(failures, "{}\tscenery\t\t{}", e.id, x)?,
        }
        match nfsmw_formats::world_mesh::parse(&bytes, e.stream_offset) {
            Ok(solids) => {
                solid_count = solids.len();
                for s in solids {
                    match nfsmw_formats::world_mesh::decode(&s) {
                        Ok(m) => {
                            nv += m.streams.iter().map(|s| s.vertices.len()).sum::<usize>();
                            nt += m.draws.iter().map(|d| d.indices.len() / 3).sum::<usize>();
                        }
                        Err(x) => writeln!(failures, "{}\tmesh\t{}\t{}", e.id, s.name, x)?,
                    }
                }
            }
            Err(x) => writeln!(failures, "{}\tsolid\t\t{}", e.id, x)?,
        }
        match nfsmw_formats::collision::parse_sector(&bytes, e.stream_offset) {
            Ok(g) => {
                nc = g.triangles.len();
                convex = g.unsupported_convex_records;
                let mut best = None;
                let mut best_area = 0.;
                for t in g.triangles {
                    materials.insert(format!("{:08x}", t.material_key));
                    let v = t.vertices;
                    let a = [v[1][0] - v[0][0], v[1][1] - v[0][1], v[1][2] - v[0][2]];
                    let b = [v[2][0] - v[0][0], v[2][1] - v[0][1], v[2][2] - v[0][2]];
                    let n = [
                        a[1] * b[2] - a[2] * b[1],
                        a[2] * b[0] - a[0] * b[2],
                        a[0] * b[1] - a[1] * b[0],
                    ];
                    let area = (n.iter().map(|x| x * x).sum::<f32>()).sqrt();
                    if n[1].abs() > area * 0.95 && area > best_area {
                        best_area = area;
                        best = Some(t);
                    }
                }
                if let Some(t) = best {
                    let v = t.vertices;
                    writeln!(
                        candidates,
                        "{}\t{}\t{}\t{}\t{:08x}\t{}",
                        e.id,
                        (v[0][2] + v[1][2] + v[2][2]) / 3.,
                        (v[0][1] + v[1][1] + v[2][1]) / 3.,
                        (v[0][0] + v[1][0] + v[2][0]) / 3.,
                        t.material_key,
                        best_area
                    )?;
                }
            }
            Err(x) => writeln!(failures, "{}\tcollision\t\t{}", e.id, x)?,
        }
        writeln!(
            inventory,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            e.id,
            e.stream_offset,
            e.stream_bytes,
            ns,
            np,
            solid_count,
            nv,
            nt,
            nc,
            convex,
            materials.into_iter().collect::<Vec<_>>().join(","),
            groups.into_iter().collect::<Vec<_>>().join(",")
        )?;
    }
    Ok(())
}
