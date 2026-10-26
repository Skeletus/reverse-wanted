use nfsmw_formats::{chunk::Chunks, scenery, world_mesh};
use std::{
    collections::HashMap,
    fs::File,
    io::{BufWriter, Read, Seek, SeekFrom, Write},
    path::Path,
};
type V = [f32; 3];
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(r"D:\NFS MW\Need for Speed Most Wanted 2005");
    let out = Path::new("analysis/m6.1.5/map-fidelity");
    let ids = [
        221, 417, 460, 219, 1751, 1753, 1754, 1876, 256, 261, 467, 548, 2041, 2050, 418, 465, 1858,
        1746, 1663,
    ];
    let mut f = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let entries = scenery::directory(
        &std::fs::read(root.join("TRACKS/L2RA.BUN"))?,
        f.metadata()?.len() as usize,
    )?;
    let mut local = HashMap::new();
    let mut global = HashMap::new();
    let mut meshes: Vec<(String, usize, Vec<V>)> = Vec::new();
    let mut scenes = Vec::new();
    let mut col = BufWriter::new(File::create(out.join("feature-collision-triangles.tsv"))?);
    writeln!(col, "section\ttriangle\tmaterial\tflags\tvertices")?;
    for e in &entries {
        f.seek(SeekFrom::Start(e.stream_offset as u64))?;
        let mut b = vec![0; e.stream_bytes];
        f.read_exact(&mut b)?;
        for (i, t) in nfsmw_formats::collision::parse_sector(&b, e.stream_offset)?
            .triangles
            .iter()
            .enumerate()
        {
            if t.flags & 8 != 0 {
                continue;
            }
            writeln!(
                col,
                "{}\t{i}\t{:08x}\t{}\t{:?}",
                e.id,
                t.material_key,
                t.flags,
                t.vertices.map(|p| [p[2], p[1], p[0]])
            )?;
        }
        if ids.contains(&e.id) {
            for s in scenery::parse(&b, e.stream_offset)? {
                scenes.push((e.id, s));
            }
        }
        for chunk in Chunks::new(&b) {
            let c = chunk?;
            if c.id != 0x80134000 {
                continue;
            }
            for s in world_mesh::parse(
                &b[c.offset..c.offset + 8 + c.payload.len()],
                e.stream_offset + c.offset,
            )? {
                if !s.name.starts_with("TRN_")
                    && !s.name.contains("BRIDGE")
                    && !s.name.contains("TUNNEL")
                {
                    continue;
                }
                if let Ok(m) = world_mesh::decode(&s) {
                    let mut p = Vec::new();
                    for d in &m.draws {
                        for &i in &d.indices {
                            p.push(m.streams[d.stream].vertices[i as usize].position);
                        }
                    }
                    let i = meshes.len();
                    meshes.push((s.name.to_owned(), s.offset, p));
                    local.insert((e.id, s.key), i);
                    global.entry(s.key).or_insert(i);
                }
            }
        }
    }
    let mut visual = BufWriter::new(File::create(out.join("feature-visual-triangles.tsv"))?);
    writeln!(
        visual,
        "section\tscene\tinstance\tname\tsolid_offset\ttriangle\tvertices"
    )?;
    for (section, s) in scenes {
        for (instance, p) in s.placements.iter().enumerate() {
            let model = &s.models[p.model_index];
            let selected = local
                .get(&(section, model.keys[0]))
                .or_else(|| local.get(&(2400, model.keys[0])))
                .copied()
                .or_else(|| model.keys.iter().find_map(|k| global.get(k).copied()));
            let Some(i) = selected else { continue };
            let m = &meshes[i];
            for (ti, t) in m.2.chunks_exact(3).enumerate() {
                let v: [V; 3] = std::array::from_fn(|j| {
                    let q = p.transform_point(t[j]);
                    [q[0], q[2], -q[1]]
                });
                writeln!(
                    visual,
                    "{section}\t{}\t{instance}\t{}\t{}\t{ti}\t{v:?}",
                    s.section_id, m.0, m.1
                )?;
            }
        }
    }
    Ok(())
}
