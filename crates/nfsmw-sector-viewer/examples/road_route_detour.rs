//! Diagnostic local detour through original shared-edge road triangles.
//! Does not move vertices or modify any world geometry or obstacle response.
use glam::Vec3;
use nfsmw_sector_viewer::scene::SectorLoader;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    error::Error,
    fmt::Write,
    path::PathBuf,
};
type Key = [i32; 3];
fn key(p: Vec3) -> Key {
    p.to_array().map(|v| (v / 0.02).round() as i32)
}
#[derive(Clone)]
struct Tri {
    p: [Vec3; 3],
    center: Vec3,
    sector: u32,
    name: String,
    index: usize,
}
fn main() -> Result<(), Box<dyn Error>> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() != 7 {
        return Err("usage: road_route_detour game-root route.tsv out from-index to-index sectors-comma-separated".into());
    }
    let root = PathBuf::from(&a[1]);
    let input = PathBuf::from(&a[2]);
    let out = PathBuf::from(&a[3]);
    let from: usize = a[4].parse()?;
    let to: usize = a[5].parse()?;
    let ids: Vec<u32> = a[6].split(',').map(str::parse).collect::<Result<_, _>>()?;
    std::fs::create_dir_all(&out)?;
    let text = std::fs::read_to_string(input)?;
    let lines: Vec<_> = text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .collect();
    if from >= to || to >= lines.len() {
        return Err("detour endpoint indices must be increasing and within the route".into());
    }
    let parse = |l: &str| -> Vec3 {
        let v: Vec<_> = l.split('\t').collect();
        Vec3::new(
            v[0].parse().unwrap(),
            v[1].parse().unwrap(),
            v[2].parse().unwrap(),
        )
    };
    let start = parse(lines[from]);
    let finish = parse(lines[to]);
    let (path_min, path_max) = lines[from..=to]
        .iter()
        .map(|l| parse(l))
        .fold((start, start), |(lo, hi), p| (lo.min(p), hi.max(p)));
    let lo = path_min - Vec3::splat(25.);
    let hi = path_max + Vec3::splat(25.);
    let mut loader = SectorLoader::new(&root)?;
    let mut roads = Vec::new();
    let mut obstacles = Vec::new();
    let mut seen = HashSet::new();
    for id in ids {
        let (scene, _, _) = loader.load(id)?;
        for m in scene.meshes {
            let name = m.name.to_uppercase();
            if name.contains(":XT_") || name.contains(":XS_") {
                continue;
            }
            let is_road = name.contains(":TRN_")
                && name.contains("ROAD")
                && !name.contains("SIDEWALK")
                && !name.contains("SHADOW");
            for (index, indices) in m.indices.chunks_exact(3).enumerate() {
                let p = [indices[0], indices[1], indices[2]]
                    .map(|i| Vec3::from_array(m.vertices[i as usize].position));
                let min = p[0].min(p[1]).min(p[2]);
                let max = p[0].max(p[1]).max(p[2]);
                if min.x > hi.x || max.x < lo.x || min.z > hi.z || max.z < lo.z {
                    continue;
                }
                let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
                let center = (p[0] + p[1] + p[2]) / 3.;
                let tri = Tri {
                    p,
                    center,
                    sector: id,
                    name: m.name.clone(),
                    index,
                };
                if is_road && n.y.abs() >= 0.8 {
                    let mut k = p.map(key);
                    k.sort();
                    if seen.insert(k) {
                        roads.push(tri.clone());
                    }
                }
                if n.y.abs() < 0.6 {
                    obstacles.push(tri);
                }
            }
        }
    }
    // Refine only the navigation graph: each point stays barycentrically on
    // an existing decoded road triangle. Original render/collision data stay intact.
    for _ in 0..2 {
        roads = roads
            .into_iter()
            .flat_map(|t| {
                let [a, b, c] = t.p;
                let ab = (a + b) * 0.5;
                let bc = (b + c) * 0.5;
                let ca = (c + a) * 0.5;
                [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]].map(|p| Tri {
                    p,
                    center: (p[0] + p[1] + p[2]) / 3.,
                    ..t.clone()
                })
            })
            .collect();
    }
    let mut obstacle_grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (i, t) in obstacles.iter().enumerate() {
        let min = t.p[0].min(t.p[1]).min(t.p[2]) - Vec3::splat(4.);
        let max = t.p[0].max(t.p[1]).max(t.p[2]) + Vec3::splat(4.);
        for x in (min.x / 10.).floor() as i32..=(max.x / 10.).floor() as i32 {
            for z in (min.z / 10.).floor() as i32..=(max.z / 10.).floor() as i32 {
                obstacle_grid.entry((x, z)).or_default().push(i);
            }
        }
    }
    let mut edge_map: HashMap<[Key; 2], Vec<usize>> = HashMap::new();
    for (i, t) in roads.iter().enumerate() {
        for j in 0..3 {
            let mut e = [key(t.p[j]), key(t.p[(j + 1) % 3])];
            e.sort();
            edge_map.entry(e).or_default().push(i);
        }
    }
    if roads.is_empty() {
        return Err("no original road triangles in the selected sectors and bounds".into());
    }
    let nearest = |p: Vec3| {
        roads
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                a.center
                    .distance_squared(p)
                    .total_cmp(&b.center.distance_squared(p))
            })
            .unwrap()
            .0
    };
    let source = nearest(start);
    let original_dest = nearest(finish);
    let mut dest = original_dest;
    let mut graph = vec![Vec::new(); roads.len()];
    let mut unfiltered = graph.clone();
    let mut blocked = 0;
    let mut tested = 0;
    // Conservative static route screening: sample centerline every0.5m with
    // the existing three chassis spheres; add0.25m drivertrackingmargin.
    for entries in edge_map.values() {
        for (k, &i) in entries.iter().enumerate() {
            for &j in &entries[k + 1..] {
                tested += 1;
                unfiltered[i].push(j);
                unfiltered[j].push(i);
                let p = roads[i].center;
                let q = roads[j].center;
                let direction = Vec3::new(q.x - p.x, 0., q.z - p.z).normalize_or_zero();
                let count = (p.distance(q) / 0.5).ceil().max(1.) as usize;
                let nearby: HashSet<_> = [p, q]
                    .into_iter()
                    .flat_map(|p| {
                        obstacle_grid
                            .get(&((p.x / 10.).floor() as i32, (p.z / 10.).floor() as i32))
                            .into_iter()
                            .flatten()
                            .copied()
                    })
                    .collect();
                let candidates: Vec<_> = nearby
                    .iter()
                    .map(|&i| &obstacles[i])
                    .filter(|t| {
                        let min = t.p[0].min(t.p[1]).min(t.p[2]);
                        let max = t.p[0].max(t.p[1]).max(t.p[2]);
                        min.x <= p.x.max(q.x) + 3.
                            && max.x >= p.x.min(q.x) - 3.
                            && min.z <= p.z.max(q.z) + 3.
                            && max.z >= p.z.min(q.z) - 3.
                            && min.y < p.y.max(q.y) + 3.
                            && max.y > p.y.min(q.y) + 0.35
                    })
                    .collect();
                let clear = (0..=count).all(|step| {
                    let pose = p.lerp(q, step as f32 / count as f32);
                    [-1.25, 0., 1.25].into_iter().all(|along| {
                        let center = pose + direction * along + Vec3::Y * 0.85;
                        candidates.iter().all(|t| {
                            let hit = triangle_closest(t.p, center);
                            hit.y <= pose.y + 0.35 || hit.distance(center) >= 1.07
                        })
                    })
                });
                if clear {
                    graph[i].push(j);
                    graph[j].push(i);
                } else {
                    blocked += 1;
                }
            }
        }
    }
    let mut parent = vec![usize::MAX; roads.len()];
    let mut queue = VecDeque::from([source]);
    parent[source] = source;
    while let Some(i) = queue.pop_front() {
        for &j in &graph[i] {
            if parent[j] == usize::MAX {
                parent[j] = i;
                queue.push_back(j);
            }
        }
    }
    let reachable = |graph: &Vec<Vec<usize>>| {
        let mut seen = HashSet::from([source]);
        let mut q = VecDeque::from([source]);
        while let Some(i) = q.pop_front() {
            for &j in &graph[i] {
                if seen.insert(j) {
                    q.push_back(j);
                }
            }
        }
        seen
    };
    let raw_reachable = reachable(&unfiltered);
    let filtered_reachable = reachable(&graph);
    std::fs::write(out.join("graph-connectivity.txt"),format!("raw_connected={} raw_component={} filtered_component={} source_degree={} destination_degree={}\n",raw_reachable.contains(&dest),raw_reachable.len(),filtered_reachable.len(),graph[source].len(),graph[dest].len()))?;
    if parent[dest] == usize::MAX {
        let candidate = roads
            .iter()
            .enumerate()
            .filter(|(i, _)| parent[*i] != usize::MAX)
            .min_by(|(_, a), (_, b)| {
                a.center
                    .distance_squared(finish)
                    .total_cmp(&b.center.distance_squared(finish))
            })
            .map(|(i, _)| i)
            .unwrap();
        if roads[candidate].center.distance(finish) <= 3. {
            dest = candidate;
        }
    }
    std::fs::write(out.join("endpoint-selection.txt"),format!("original_node={} selected_node={} shift_m={} max_allowed_shift_m=3; selectedpoint remains on its source original road triangle\n",original_dest,dest,roads[dest].center.distance(finish)))?;
    let report=format!("roads={} obstacles={} tested_edges={} clearance_rejected_edges={} source={} source_error={} destination={} destination_error={} reachable={}\n",roads.len(),obstacles.len(),tested,blocked,source,roads[source].center.distance(start),dest,roads[dest].center.distance(finish),parent[dest]!=usize::MAX);
    std::fs::write(out.join("detour-summary.txt"), &report)?;
    println!("{report}");
    if parent[dest] == usize::MAX {
        return Err("no original shared-edge route meets sampled clearance".into());
    }
    let mut path = vec![dest];
    while *path.last().unwrap() != source {
        path.push(parent[*path.last().unwrap()]);
    }
    path.reverse();
    let mut output=String::from("# Existing route with original-road-triangle shared-edge clearance detour; native geometry unchanged. Static screening is not driving proof.\n");
    for l in &lines[..from] {
        writeln!(output, "{l}")?;
    }
    let mut provenance = String::from("ordinal\tsector\tresource\ttriangle\tx\ty\tz\n");
    for (i, &index) in path.iter().enumerate() {
        let t = &roads[index];
        writeln!(
            output,
            "{}\t{}\t{}\t{}",
            t.center.x, t.center.y, t.center.z, t.sector
        )?;
        writeln!(
            provenance,
            "{i}\t{}\t{}\t{}\t{}\t{}\t{}",
            t.sector, t.name, t.index, t.center.x, t.center.y, t.center.z
        )?;
    }
    for l in &lines[to + 1..] {
        writeln!(output, "{l}")?;
    }
    std::fs::write(out.join("road-route.tsv"), output)?;
    std::fs::write(out.join("detour-provenance.tsv"), provenance)?;
    Ok(())
}
fn triangle_closest([a, b, c]: [Vec3; 3], p: Vec3) -> Vec3 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0. && d2 <= 0. {
        return a;
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0. && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0. && d1 >= 0. && d3 <= 0. {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0. && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0. && d2 >= 0. && d6 <= 0. {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0. && d4 - d3 >= 0. && d5 - d6 >= 0. {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let den = 1. / (va + vb + vc);
    a + ab * (vb * den) + ac * (vc * den)
}
