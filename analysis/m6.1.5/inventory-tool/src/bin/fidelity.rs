//! Compare the current world transform/decoder against authored bounds in situ.
use nfsmw_formats::{chunk::Chunks, scenery, world_mesh};
use std::{
    collections::{BTreeMap, HashMap},
    fs::File,
    io::{BufWriter, Read, Seek, SeekFrom, Write},
    path::Path,
};
type V = [f32; 3];
struct Face {
    section: u32,
    name: std::sync::Arc<str>,
    offset: usize,
    p: [V; 3],
}
struct Probe {
    section: u32,
    p: V,
    hits: Vec<(f32, u32, String, usize, u32, f32)>,
}
fn height(p: [V; 3], q: V) -> Option<f32> {
    let a = p[0];
    let b = p[1];
    let c = p[2];
    let den = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if den.abs() < 1e-5 {
        return None;
    }
    let u = ((q[0] - a[0]) * (c[1] - a[1]) - (q[1] - a[1]) * (c[0] - a[0])) / den;
    let v = ((b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0])) / den;
    if u >= -1e-5 && v >= -1e-5 && u + v <= 1.00001 {
        Some(a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]))
    } else {
        None
    }
}
fn grid(faces: &[Face]) -> HashMap<(i32, i32), Vec<usize>> {
    let mut g = HashMap::new();
    for (i, f) in faces.iter().enumerate() {
        let (a, b) = bounds(f.p.into_iter());
        for x in (a[0] / 100.).floor() as i32..=(b[0] / 100.).floor() as i32 {
            for y in (a[1] / 100.).floor() as i32..=(b[1] / 100.).floor() as i32 {
                g.entry((x, y)).or_insert_with(Vec::new).push(i);
            }
        }
    }
    g
}
fn spatial_audit(
    out: &Path,
    roads: &[Face],
    pan: &[Face],
    collision: &[(u32, u32, V)],
) -> Result<(), Box<dyn std::error::Error>> {
    let pg = grid(pan);
    let rg = grid(roads);
    let mut overlaps = BufWriter::new(File::create(out.join("pan-road-intersections.tsv"))?);
    writeln!(overlaps,"road_section\troad_name\troad_offset\tx\ty\troad_z\tpan_section\tpan_name\tpan_offset\tpan_z\tdelta_z")?;
    let mut all_overlaps =
        BufWriter::new(File::create(out.join("pan-road-all-intersections.tsv"))?);
    writeln!(all_overlaps,"road_section\troad_name\troad_offset\tx\ty\troad_z\tpan_section\tpan_name\tpan_offset\tpan_z\tdelta_z")?;
    for r in roads {
        let q = std::array::from_fn(|i| (r.p[0][i] + r.p[1][i] + r.p[2][i]) / 3.);
        let mut best = None;
        let mut delta = 0.25;
        for &i in pg
            .get(&((q[0] / 100.).floor() as i32, (q[1] / 100.).floor() as i32))
            .into_iter()
            .flatten()
        {
            if let Some(h) = height(pan[i].p, q) {
                let d = h - q[2];
                if d > 0.25 {
                    let f = &pan[i];
                    writeln!(
                        all_overlaps,
                        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        r.section,
                        r.name,
                        r.offset,
                        q[0],
                        q[1],
                        q[2],
                        f.section,
                        f.name,
                        f.offset,
                        h,
                        d
                    )?;
                }
                if d > delta {
                    delta = d;
                    best = Some((i, h));
                }
            }
        }
        if let Some((i, h)) = best {
            let f = &pan[i];
            writeln!(
                overlaps,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                r.section,
                r.name,
                r.offset,
                q[0],
                q[1],
                q[2],
                f.section,
                f.name,
                f.offset,
                h,
                delta
            )?;
        }
    }
    let mut residuals = BufWriter::new(File::create(out.join("collision-visual-residuals.tsv"))?);
    writeln!(residuals,"collision_section\tmaterial\tx\ty\tcollision_z\tvisual_section\tvisual_name\tvisual_offset\tvisual_z\tabs_residual\troad_layers")?;
    for &(section, material, q) in collision {
        let mut best = None;
        let mut delta = f32::INFINITY;
        let mut layers = 0;
        for &i in rg
            .get(&((q[0] / 100.).floor() as i32, (q[1] / 100.).floor() as i32))
            .into_iter()
            .flatten()
        {
            if let Some(h) = height(roads[i].p, q) {
                layers += 1;
                let d = (h - q[2]).abs();
                if d < delta {
                    delta = d;
                    best = Some((i, h));
                }
            }
        }
        if let Some((i, h)) = best {
            let r = &roads[i];
            writeln!(
                residuals,
                "{section}\t{material:08x}\t{}\t{}\t{}\t{}\t{}\t{}\t{h}\t{delta}\t{layers}",
                q[0], q[1], q[2], r.section, r.name, r.offset
            )?;
        } else {
            writeln!(
                residuals,
                "{section}\t{material:08x}\t{}\t{}\t{}\t\t\t\t\t\t0",
                q[0], q[1], q[2]
            )?;
        }
    }
    Ok(())
}
struct Mesh {
    name: String,
    section: u32,
    offset: usize,
    positions: Vec<V>,
    triangles: usize,
    formats: Vec<u32>,
    key: u32,
}
fn bounds(points: impl Iterator<Item = V>) -> (V, V) {
    let (mut min, mut max) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
    for p in points {
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    }
    (min, max)
}
fn outside(min: V, max: V, p: &scenery::Placement) -> f32 {
    (0..3)
        .map(|i| {
            (p.bounds_min[i] - min[i])
                .max(max[i] - p.bounds_max[i])
                .max(0.)
        })
        .fold(0., f32::max)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(r"D:\NFS MW\Need for Speed Most Wanted 2005");
    let out = Path::new("analysis/m6.1.5/map-fidelity");
    std::fs::create_dir_all(out)?;
    let mut f = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let entries = scenery::directory(
        &std::fs::read(root.join("TRACKS/L2RA.BUN"))?,
        f.metadata()?.len() as usize,
    )?;
    let mut meshes = Vec::new();
    let mut local = HashMap::new();
    let mut global = HashMap::new();
    let mut scenes = Vec::new();
    let mut collision = Vec::new();
    let mut errors = BufWriter::new(File::create(out.join("decoder-errors.tsv"))?);
    writeln!(errors, "section\tkey\tname\toffset\terror")?;
    let mut duplicate_keys = BufWriter::new(File::create(out.join("duplicate-solid-keys.tsv"))?);
    writeln!(
        duplicate_keys,
        "key\tfirst_section\tsection\tfirst_offset\toffset\tfirst_name\tname"
    )?;
    for e in &entries {
        f.seek(SeekFrom::Start(e.stream_offset as u64))?;
        let mut b = vec![0; e.stream_bytes];
        f.read_exact(&mut b)?;
        for t in nfsmw_formats::collision::parse_sector(&b, e.stream_offset)?.triangles {
            if t.flags & 8 == 0 {
                let c: V = std::array::from_fn(|i| {
                    (t.vertices[0][i] + t.vertices[1][i] + t.vertices[2][i]) / 3.
                });
                collision.push((e.id, t.material_key, [c[2], -c[0], c[1]]));
            }
        }
        for s in scenery::parse(&b, e.stream_offset)? {
            scenes.push((e.id, s));
        }
        for chunk in Chunks::new(&b) {
            let c = chunk?;
            if c.id != 0x80134000 {
                continue;
            }
            let at = e.stream_offset + c.offset;
            for s in world_mesh::parse(&b[c.offset..c.offset + 8 + c.payload.len()], at)? {
                match world_mesh::decode(&s) {
                    Ok(m) => {
                        let mut positions = Vec::new();
                        let mut tris = 0;
                        for d in &m.draws {
                            tris += d.indices.len() / 3;
                            for &i in &d.indices {
                                positions.push(m.streams[d.stream].vertices[i as usize].position);
                            }
                        }
                        let index = meshes.len();
                        if let Some(&prior) = global.get(&s.key) {
                            let previous: &Mesh = &meshes[prior];
                            writeln!(
                                duplicate_keys,
                                "{:08x}\t{}\t{}\t{}\t{}\t{}\t{}",
                                s.key,
                                previous.section,
                                e.id,
                                previous.offset,
                                s.offset,
                                previous.name,
                                s.name
                            )?;
                        }
                        meshes.push(Mesh {
                            name: s.name.into(),
                            section: e.id,
                            offset: s.offset,
                            positions,
                            triangles: tris,
                            formats: m.streams.iter().map(|v| v.format).collect(),
                            key: s.key,
                        });
                        local.insert((e.id, s.key), index);
                        global.entry(s.key).or_insert(index);
                    }
                    Err(err) => writeln!(
                        errors,
                        "{}\t{:08x}\t{}\t{}\t{}",
                        e.id, s.key, s.name, s.offset, err
                    )?,
                }
            }
        }
    }
    let mut placements = BufWriter::new(File::create(out.join("placement-bounds.tsv"))?);
    writeln!(placements,"section\tscene\tinstance\tscene_offset\tmodel\tflags\tkeys\tselected_key\tsolid\tsolid_section\tsolid_offset\tformats\ttriangles\toutside_authored_bounds\tauth_min_x\tauth_min_y\tauth_min_z\tauth_max_x\tauth_max_y\tauth_max_z\tactual_min_x\tactual_min_y\tactual_min_z\tactual_max_x\tactual_max_y\tactual_max_z\tbest_alternative_error\tbest_alternative_key\tmatrix\ttranslation")?;
    let mut dup = BufWriter::new(File::create(out.join("duplicate-placements.tsv"))?);
    writeln!(
        dup,
        "section_a\tscene_a\tinstance_a\tsection_b\tscene_b\tinstance_b\tname\tflags_a\tflags_b"
    )?;
    let mut seen = BTreeMap::<(u32, [i16; 9], [u32; 3]), (u32, u32, usize, u32)>::new();
    let mut stats = BTreeMap::<u32, [usize; 5]>::new();
    let mut roads = Vec::new();
    let mut pan = Vec::new();
    let residual_text =
        std::fs::read_to_string(out.join("collision-visual-residuals.tsv")).unwrap_or_default();
    let mut probes = Vec::new();
    let mut lod_probe = BufWriter::new(File::create(
        out.join("sector1670-authored-lod-matches.tsv"),
    )?);
    writeln!(lod_probe,"placement_section\tscene\tinstance\tplacement_flags\tmodel\tlod_slot\tkey\tsolid\tsolid_offset\tvisual_z\tabs_residual\tup_normal_abs")?;
    for row in residual_text.lines().skip(1) {
        let r: Vec<_> = row.split('\t').collect();
        if r.len() == 11
            && r[1] == "6ca26f9b"
            && ["1748", "1670"].contains(&r[0])
            && r[9].parse::<f32>().unwrap_or(0.) > 1.
        {
            probes.push(Probe {
                section: r[0].parse()?,
                p: [r[2].parse()?, r[3].parse()?, r[4].parse()?],
                hits: Vec::new(),
            });
        }
    }
    for (section, scene) in scenes {
        for (instance, p) in scene.placements.iter().enumerate() {
            let stat = stats.entry(section).or_default();
            stat[0] += 1;
            let model = &scene.models[p.model_index];
            let selected = local
                .get(&(section, model.keys[0]))
                .or_else(|| local.get(&(2400, model.keys[0])))
                .copied()
                .or_else(|| model.keys.iter().find_map(|k| global.get(k).copied()));
            let Some(index) = selected else {
                stat[4] += 1;
                writeln!(
                    errors,
                    "{section}\t{:08x}\t{}\t{}\tunresolved placement model",
                    model.keys[0], model.name, scene.source_offset
                )?;
                continue;
            };
            let m = &meshes[index];
            let q = [3837.625, -304.08334, 14.9609375];
            for (slot, key) in model.keys.iter().enumerate() {
                let Some(&i) = local.get(&(section, *key)).or_else(|| global.get(key)) else {
                    continue;
                };
                let alt = &meshes[i];
                let (a, b) = bounds(alt.positions.iter().map(|&v| p.transform_point(v)));
                if q[0] < a[0] || q[0] > b[0] || q[1] < a[1] || q[1] > b[1] {
                    continue;
                }
                let mut best = (f32::INFINITY, 0., 0.);
                for t in alt.positions.chunks_exact(3) {
                    let v = [
                        p.transform_point(t[0]),
                        p.transform_point(t[1]),
                        p.transform_point(t[2]),
                    ];
                    if let Some(h) = height(v, q) {
                        let a: V = std::array::from_fn(|i| v[1][i] - v[0][i]);
                        let b: V = std::array::from_fn(|i| v[2][i] - v[0][i]);
                        let n = [
                            a[1] * b[2] - a[2] * b[1],
                            a[2] * b[0] - a[0] * b[2],
                            a[0] * b[1] - a[1] * b[0],
                        ];
                        let len = n.iter().map(|x| x * x).sum::<f32>().sqrt();
                        let up = n[2].abs() / len;
                        let delta = (h - q[2]).abs();
                        if delta < best.0 {
                            best = (delta, h, up);
                        }
                    }
                }
                if best.0.is_finite() {
                    writeln!(lod_probe,"{section}\t{}\t{instance}\t{:08x}\t{}\t{slot}\t{key:08x}\t{}\t{}\t{}\t{}\t{}",scene.section_id,p.flags,model.name,alt.name,alt.offset,best.1,best.0,best.2)?;
                }
            }
            let name = m.name.to_uppercase();
            let is_road = name.starts_with("TRN_")
                && name.contains("ROAD")
                && !name.contains("SIDEWALK")
                && !name.contains("SHADOW");
            let is_pan = name.starts_with("PAN_");
            if is_road || is_pan {
                let n: std::sync::Arc<str> = m.name.as_str().into();
                for tri in m.positions.chunks_exact(3) {
                    let p = [
                        p.transform_point(tri[0]),
                        p.transform_point(tri[1]),
                        p.transform_point(tri[2]),
                    ];
                    let face = Face {
                        section,
                        name: n.clone(),
                        offset: m.offset,
                        p,
                    };
                    if is_road {
                        roads.push(face);
                    } else {
                        pan.push(face);
                    }
                }
            }
            let (min, max) = bounds(m.positions.iter().map(|&v| p.transform_point(v)));
            if !m.name.starts_with("SHD_") && !m.name.starts_with("XO_TRACKBARRIERPLAYER_") {
                for probe in &mut probes {
                    let q = probe.p;
                    if q[0] < min[0] || q[0] > max[0] || q[1] < min[1] || q[1] > max[1] {
                        continue;
                    }
                    let mut closest = (f32::INFINITY, 0.);
                    for t in m.positions.chunks_exact(3) {
                        let v = [
                            p.transform_point(t[0]),
                            p.transform_point(t[1]),
                            p.transform_point(t[2]),
                        ];
                        if let Some(h) = height(v, q) {
                            let a: V = std::array::from_fn(|i| v[1][i] - v[0][i]);
                            let b: V = std::array::from_fn(|i| v[2][i] - v[0][i]);
                            let n = [
                                a[1] * b[2] - a[2] * b[1],
                                a[2] * b[0] - a[0] * b[2],
                                a[0] * b[1] - a[1] * b[0],
                            ];
                            let len = n.iter().map(|x| x * x).sum::<f32>().sqrt();
                            if n[2].abs() < len * 0.6 {
                                continue;
                            }
                            let delta = (h - q[2]).abs();
                            if delta < closest.0 {
                                closest = (delta, h);
                            }
                        }
                    }
                    if closest.0.is_finite() {
                        probe.hits.push((
                            closest.0,
                            section,
                            m.name.clone(),
                            m.offset,
                            p.flags,
                            closest.1,
                        ));
                    }
                }
            }
            let error = outside(min, max, p);
            if error > 0.25 {
                stat[1] += 1;
            }
            if error > 2. {
                stat[2] += 1;
            }
            if model.name.starts_with("TRN_") && error > 2. {
                stat[3] += 1;
            }
            let mut best = (error, m.key);
            for key in model.keys {
                if let Some(&i) = global.get(&key) {
                    let (a, b) = bounds(meshes[i].positions.iter().map(|&v| p.transform_point(v)));
                    let candidate = outside(a, b, p);
                    if candidate < best.0 {
                        best = (candidate, key);
                    }
                }
            }
            writeln!(placements,"{section}\t{}\t{instance}\t{}\t{}\t{:08x}\t{:08x?}\t{:08x}\t{}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:08x}\t{:?}\t{:?}",scene.section_id,scene.source_offset,model.name,p.flags,model.keys,m.key,m.name,m.section,m.offset,m.formats,m.triangles,error,p.bounds_min[0],p.bounds_min[1],p.bounds_min[2],p.bounds_max[0],p.bounds_max[1],p.bounds_max[2],min[0],min[1],min[2],max[0],max[1],max[2],best.0,best.1,p.matrix,p.translation)?;
            let signature = (model.keys[0], p.matrix, p.translation.map(f32::to_bits));
            if let Some(&(a, s, i, flags)) = seen.get(&signature) {
                writeln!(
                    dup,
                    "{a}\t{s}\t{i}\t{section}\t{}\t{instance}\t{}\t{flags:08x}\t{:08x}",
                    scene.section_id, model.name, p.flags
                )?;
            } else {
                seen.insert(signature, (section, scene.section_id, instance, p.flags));
            }
        }
    }
    let mut summary = BufWriter::new(File::create(out.join("sector-bounds-summary.tsv"))?);
    writeln!(
        summary,
        "section\tplacements\toutside_025\toutside_2\tterrain_outside_2\tunresolved"
    )?;
    for (s, a) in stats {
        writeln!(
            summary,
            "{s}\t{}\t{}\t{}\t{}\t{}",
            a[0], a[1], a[2], a[3], a[4]
        )?;
    }
    let mut expanded = BufWriter::new(File::create(
        out.join("asphalt-expanded-visual-matches.tsv"),
    )?);
    writeln!(expanded,"collision_section\tx\ty\tcollision_z\trank\tvisual_section\tvisual_name\tsolid_offset\tplacement_flags\tvisual_z\tabs_residual")?;
    for mut probe in probes {
        probe.hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (rank, h) in probe.hits.iter().take(8).enumerate() {
            writeln!(
                expanded,
                "{}\t{}\t{}\t{}\t{rank}\t{}\t{}\t{}\t{:08x}\t{}\t{}",
                probe.section, probe.p[0], probe.p[1], probe.p[2], h.1, h.2, h.3, h.4, h.5, h.0
            )?;
        }
    }
    spatial_audit(out, &roads, &pan, &collision)?;
    Ok(())
}
