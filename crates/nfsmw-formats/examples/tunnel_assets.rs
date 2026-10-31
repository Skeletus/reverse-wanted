use nfsmw_formats::{scenery, world_mesh};
use std::io::Write;
use std::io::{Read, Seek, SeekFrom};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var("NFS_MW_ROOT")?);
    let args: Vec<_> = std::env::args().skip(1).collect();
    let destination = args
        .first()
        .map(String::as_str)
        .unwrap_or("analysis/rockport-engine/tunnel-obstruction-fix");
    std::fs::create_dir_all(destination)?;
    let ids: Vec<u32> = if args.len() > 1 {
        args[1..]
            .iter()
            .map(|a| a.parse())
            .collect::<Result<_, _>>()?
    } else {
        vec![743, 744, 746, 747, 749, 750, 751, 2400]
    };
    let mut file = std::fs::File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let directory = scenery::directory(
        &std::fs::read(root.join("TRACKS/L2RA.BUN"))?,
        file.metadata()?.len() as usize,
    )?;
    for id in ids {
        let s = directory
            .iter()
            .find(|s| s.id == id)
            .ok_or("sector missing")?;
        file.seek(SeekFrom::Start(s.stream_offset as u64))?;
        let mut data = vec![0; s.stream_bytes];
        file.read_exact(&mut data)?;
        println!(
            "DISK {id} offset={:#x} bytes={}",
            s.stream_offset, s.stream_bytes
        );
        if id != 2400 {
            let mut csv = std::fs::File::create(format!("{destination}/triangles{id}.csv"))?;
            writeln!(
                csv,
                "kind,instance,model,triangle,ax,ay,az,bx,by,bz,cx,cy,cz"
            )?;
            for (i, t) in nfsmw_formats::collision::parse_sector(&data, s.stream_offset)?
                .triangles
                .iter()
                .enumerate()
            {
                let [a, b, c] = t.vertices.map(|p| [p[2], p[1], p[0]]);
                writeln!(
                    csv,
                    "collision,{},{},{i},{},{},{},{},{},{},{},{},{}",
                    t.instance_index,
                    t.model_id,
                    a[0],
                    a[1],
                    a[2],
                    b[0],
                    b[1],
                    b[2],
                    c[0],
                    c[1],
                    c[2]
                )?;
            }
            let solids = world_mesh::parse(&data, s.stream_offset)?;
            for scene in scenery::parse(&data, s.stream_offset)? {
                for (i, p) in scene.placements.iter().enumerate() {
                    let m = &scene.models[p.model_index];
                    if let Some(solid) = solids.iter().find(|s| s.key == m.keys[0]) {
                        if (solid.name.starts_with("TRN_") && solid.name.contains("ROAD_"))
                            || m.name.contains("SHADOW")
                            || (!args.is_empty() && solid.name.starts_with("RFL_"))
                        {
                            let mesh = world_mesh::decode(solid)?;
                            for draw in &mesh.draws {
                                for (ti, indices) in draw.indices.chunks_exact(3).enumerate() {
                                    let [a, b, c] = [indices[0], indices[1], indices[2]].map(|j| {
                                        let q = p.transform_point(
                                            mesh.streams[draw.stream].vertices[j as usize].position,
                                        );
                                        [q[0], q[2], -q[1]]
                                    });
                                    writeln!(
                                        csv,
                                        "{},{i},{},{ti},{},{},{},{},{},{},{},{},{}",
                                        solid.name,
                                        m.keys[0],
                                        a[0],
                                        a[1],
                                        a[2],
                                        b[0],
                                        b[1],
                                        b[2],
                                        c[0],
                                        c[1],
                                        c[2]
                                    )?;
                                }
                            }
                        }
                    }
                    if !args.is_empty()
                        || m.name.contains("SHADOW")
                        || (scene.section_id == 709 && [39, 42, 43, 53, 95, 484].contains(&i))
                    {
                        println!(
                            "SCENE {} instance={i} model={} name={} keys={:x?} placement={p:?}",
                            scene.section_id, p.model_index, m.name, m.keys
                        );
                    }
                }
            }
        }
        for solid in world_mesh::parse(&data, s.stream_offset)? {
            if !args.is_empty()
                || solid.name.contains("SHADOW_HIGHLAND")
                || solid.name.contains("REFWALL_1")
            {
                println!(
                    "SOLID {} key={:08x} offset={:#x} bytes={} textures={:x?}",
                    solid.name, solid.key, solid.offset, solid.size, solid.texture_keys
                );
                let mesh = world_mesh::decode(&solid)?;
                for draw in &mesh.draws {
                    if !args.is_empty() && !solid.name.starts_with("RFL_") {
                        continue;
                    }
                    println!(
                        "DRAW {} flags={:08x} format={} triangles={} slots={:?} record={:02x?}",
                        draw.name,
                        draw.flags,
                        mesh.streams[draw.stream].format,
                        draw.indices.len() / 3,
                        draw.texture_slots,
                        draw.record
                    );
                }
            }
        }
    }
    Ok(())
}
