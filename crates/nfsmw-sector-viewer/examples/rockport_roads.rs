//! Full original world geometric continuity probe; no district allowlist. Names select candidates; shared
//! three-dimensional triangle edges establish graph links (not driveability).
use glam::Vec3;
use nfsmw_sector_viewer::scene::SectorLoader;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    error::Error,
    fmt::Write,
    path::PathBuf,
};

type Key = [i32; 3];
#[derive(Clone)]
struct Tri {
    sector: u32,
    p: [Vec3; 3],
    center: Vec3,
}
fn key(p: Vec3) -> Key {
    p.to_array().map(|v| (v / 0.02).round() as i32)
}
fn projected_contains(p: Vec3, t: &Tri) -> bool {
    let [a, b, c] = t.p;
    let cross = |u: Vec3, v: Vec3| u.x * v.z - u.z * v.x;
    let den = cross(b - a, c - a);
    if den.abs() < 0.0001 {
        return false;
    }
    let u = cross(p - a, c - a) / den;
    let v = cross(b - a, p - a) / den;
    u >= -0.001 && v >= -0.001 && u + v <= 1.001
}
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().collect();
    let root = PathBuf::from(args.get(1).ok_or("game-root argument required")?);
    let out = PathBuf::from(args.get(2).ok_or("output directory required")?);
    std::fs::create_dir_all(&out)?;
    let mut loader = SectorLoader::new(&root)?;
    let mut ids: Vec<u32> = loader.inventory()?.iter().map(|s| s.id).collect();
    if let Some(selected) = args.get(3) {
        ids = selected
            .split(',')
            .map(str::parse)
            .collect::<Result<_, _>>()?;
    }
    let mut tris = Vec::new();
    let mut unique = HashSet::new();
    let mut names = HashSet::new();
    let mut failures = Vec::new();
    for id in &ids {
        let (scene, _, _) = match loader.load(*id) {
            Ok(v) => v,
            Err(e) => {
                failures.push(format!("{id}\t{e}"));
                continue;
            }
        };
        let before = tris.len();
        for mesh in scene.meshes {
            let n = mesh.name.to_uppercase();
            // This is an authored mesh-name candidate selection. Native road
            // surface/material semantics have not been recovered.
            if !n.contains(":TRN_")
                || !n.contains("ROAD")
                || n.contains("SIDEWALK")
                || n.contains("SHADOW")
            {
                continue;
            }
            names.insert(mesh.name.clone());
            for idx in mesh.indices.chunks_exact(3) {
                let p = [idx[0], idx[1], idx[2]]
                    .map(|i| Vec3::from_array(mesh.vertices[i as usize].position));
                let normal = (p[1] - p[0]).cross(p[2] - p[0]);
                if normal.length_squared() < 0.00001 || normal.normalize().y.abs() < 0.8 {
                    continue;
                }
                let mut k = p.map(key);
                k.sort();
                if unique.insert(k) {
                    tris.push(Tri {
                        sector: *id,
                        p,
                        center: (p[0] + p[1] + p[2]) / 3.0,
                    });
                }
            }
        }
        println!("section {id}: {} new road triangles", tris.len() - before);
    }
    if tris.is_empty() {
        return Err("no road triangles decoded".into());
    }
    let mut edge_map: HashMap<[Key; 2], Vec<usize>> = HashMap::new();
    for (i, t) in tris.iter().enumerate() {
        for j in 0..3 {
            let mut e = [key(t.p[j]), key(t.p[(j + 1) % 3])];
            e.sort();
            edge_map.entry(e).or_default().push(i);
        }
    }
    let mut graph = vec![Vec::new(); tris.len()];
    let mut cross_seams = HashSet::new();
    for entries in edge_map.values() {
        for (k, &a) in entries.iter().enumerate() {
            for &b in &entries[k + 1..] {
                graph[a].push(b);
                graph[b].push(a);
                if tris[a].sector != tris[b].sector {
                    let mut pair = [tris[a].sector, tris[b].sector];
                    pair.sort();
                    cross_seams.insert(pair);
                }
            }
        }
    }
    for edges in &mut graph {
        edges.sort();
        edges.dedup();
    }
    let spawn = Vec3::new(373.0, 165.76, -2468.0);
    let start = tris
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            let score = |t: &Tri| {
                if projected_contains(spawn, t) {
                    (t.center.y - spawn.y).abs()
                } else {
                    10000.0 + t.center.distance_squared(spawn)
                }
            };
            score(a).total_cmp(&score(b))
        })
        .unwrap()
        .0;
    let mut component = vec![usize::MAX; tris.len()];
    let mut components = Vec::new();
    for seed in 0..tris.len() {
        if component[seed] != usize::MAX {
            continue;
        }
        let cid = components.len();
        let mut queue = VecDeque::from([seed]);
        component[seed] = cid;
        let mut members = Vec::new();
        while let Some(a) = queue.pop_front() {
            members.push(a);
            for &b in &graph[a] {
                if component[b] == usize::MAX {
                    component[b] = cid;
                    queue.push_back(b);
                }
            }
        }
        components.push(members);
    }
    let mut parent = vec![usize::MAX; tris.len()];
    let mut queue = VecDeque::from([start]);
    parent[start] = start;
    while let Some(a) = queue.pop_front() {
        for &b in &graph[a] {
            if parent[b] == usize::MAX {
                parent[b] = a;
                queue.push_back(b);
            }
        }
    }
    let far = *components[component[start]]
        .iter()
        .max_by(|&&a, &&b| {
            tris[a]
                .center
                .distance_squared(spawn)
                .total_cmp(&tris[b].center.distance_squared(spawn))
        })
        .unwrap();
    let mut route = vec![far];
    while *route.last().unwrap() != start {
        route.push(parent[*route.last().unwrap()]);
    }
    route.reverse();
    let mut points=String::from("# x\ty\tz\tsection\ttriangle; triangle-centroid graph path, not a proven car-clearance route\n");
    writeln!(
        points,
        "{}\t{}\t{}\t{}\t{}",
        spawn.x, spawn.y, spawn.z, tris[start].sector, start
    )?;
    for &i in &route {
        let t = &tris[i];
        writeln!(
            points,
            "{:.6}\t{:.6}\t{:.6}\t{}\t{}",
            t.center.x, t.center.y, t.center.z, t.sector, i
        )?;
    }
    std::fs::write(out.join("road-route.tsv"), points)?;
    // Additional observed authoring-family targets: keep the original sector IDs
    // explicit and avoid claiming that authoring families are native districts.
    for target in [244, 464] {
        let Some(destination) = components[component[start]]
            .iter()
            .copied()
            .find(|&i| tris[i].sector == target)
        else {
            continue;
        };
        let mut path = vec![destination];
        while *path.last().unwrap() != start {
            path.push(parent[*path.last().unwrap()]);
        }
        path.reverse();
        let mut points = format!("# Original visual shared-edge route to section {target}; not proven car clearance\n{}\t{}\t{}\t{}\n", spawn.x, spawn.y, spawn.z, tris[start].sector);
        for i in path {
            let t = &tris[i];
            writeln!(
                points,
                "{}\t{}\t{}\t{}",
                t.center.x, t.center.y, t.center.z, t.sector
            )?;
        }
        std::fs::write(out.join(format!("road-route-to-{target}.tsv")), points)?;
    }
    let mut report=format!("selection=TRN_ meshes containing ROAD, excluding explicit SIDEWALK/SHADOW; |normal.y| >= 0.8\nweld_grid=0.02 units per XYZ axis; exact shared endpoint-pair after rounding\nrequested_sections={}\nfailed_sections={}\nunique_triangles={}\ncomponents={}\nshared_edge_section_pairs={}\nspawn_component_triangles={}\nroute_points={}\n",ids.len(),failures.len(),tris.len(),components.len(),cross_seams.len(),components[component[start]].len(),route.len()+1);
    let route_sectors: HashSet<_> = route.iter().map(|&i| tris[i].sector).collect();
    writeln!(report, "route_distinct_sections={}", route_sectors.len())?;
    let mut comp_rows = String::from("# component\ttriangles\tsections\n");
    for (i, c) in components.iter().enumerate() {
        let mut s: Vec<_> = c.iter().map(|&j| tris[j].sector).collect();
        s.sort();
        s.dedup();
        writeln!(comp_rows, "{}\t{}\t{:?}", i, c.len(), s)?;
    }
    writeln!(report,"limitations=shared-edge geometry connectivity only; T-junctions, quantization boundaries, materials, tire clearance, collision blockers and native road graph remain unvalidated")?;
    println!("{report}");
    std::fs::write(out.join("road-connectivity.txt"), report)?;
    std::fs::write(out.join("road-components.tsv"), comp_rows)?;
    std::fs::write(out.join("road-load-failures.tsv"), failures.join("\n"))?;
    let mut names: Vec<_> = names.into_iter().collect();
    names.sort();
    std::fs::write(out.join("road-mesh-names.txt"), names.join("\n"))?;
    let mut seams: Vec<_> = cross_seams.into_iter().collect();
    seams.sort();
    std::fs::write(
        out.join("road-shared-seams.tsv"),
        seams
            .iter()
            .map(|p| format!("{}\t{}", p[0], p[1]))
            .collect::<Vec<_>>()
            .join("\n"),
    )?;
    Ok(())
}
