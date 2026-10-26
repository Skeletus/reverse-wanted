//! Observed collision shared edges; proximity is never treated as native adjacency.
use std::{
    collections::{BTreeMap, HashSet, VecDeque},
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    path::Path,
};
type P = [f32; 3];
type K = [i32; 3];
fn key(p: P) -> K {
    p.map(|v| (v / 0.02).round() as i32)
}
fn distance(a: P, b: P) -> f32 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum()
}
fn center(p: [P; 3]) -> P {
    std::array::from_fn(|i| (p[0][i] + p[1][i] + p[2][i]) / 3.)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(r"D:\NFS MW\Need for Speed Most Wanted 2005");
    let out = Path::new("analysis/m6.1.5");
    let mut f = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let entries = nfsmw_formats::scenery::directory(
        &std::fs::read(root.join("TRACKS/L2RA.BUN"))?,
        f.metadata()?.len() as usize,
    )?;
    let mut triangles = Vec::<(u32, [P; 3])>::new();
    let mut unique = HashSet::new();
    for e in entries {
        f.seek(SeekFrom::Start(e.stream_offset as u64))?;
        let mut b = vec![0; e.stream_bytes];
        f.read_exact(&mut b)?;
        for t in nfsmw_formats::collision::parse_sector(&b, e.stream_offset)?.triangles {
            if t.flags & 8 != 0 {
                continue;
            }
            let p = t.vertices.map(|v| [v[2], v[1], v[0]]);
            let a = std::array::from_fn::<_, 3, _>(|i| p[1][i] - p[0][i]);
            let b = std::array::from_fn::<_, 3, _>(|i| p[2][i] - p[0][i]);
            let n = [
                a[1] * b[2] - a[2] * b[1],
                a[2] * b[0] - a[0] * b[2],
                a[0] * b[1] - a[1] * b[0],
            ];
            let len = n.iter().map(|x| x * x).sum::<f32>().sqrt();
            if len < 0.0001 || n[1].abs() < len * 0.8 {
                continue;
            }
            let mut k = p.map(key);
            k.sort();
            if unique.insert(k) {
                triangles.push((e.id, p));
            }
        }
    }
    let mut edges = BTreeMap::<[K; 2], Vec<usize>>::new();
    for (i, (_, p)) in triangles.iter().enumerate() {
        for j in 0..3 {
            let mut e = [key(p[j]), key(p[(j + 1) % 3])];
            e.sort();
            edges.entry(e).or_default().push(i);
        }
    }
    let mut graph = vec![Vec::<(usize, P)>::new(); triangles.len()];
    let mut seams = File::create(out.join("collision-shared-seams.tsv"))?;
    writeln!(
        seams,
        "sector_a\tsector_b\tviewer_x\tviewer_y\tviewer_z\ttriangle_a\ttriangle_b"
    )?;
    let mut cross_count = 0;
    let mut candidates = File::create(out.join("seam-candidates.tsv"))?;
    writeln!(
        candidates,
        "sector_a\tsector_b\tax\tay\taz\tbx\tby\tbz\tex\tey\tez"
    )?;
    for (edge, ids) in edges {
        let mid = std::array::from_fn(|i| (edge[0][i] + edge[1][i]) as f32 * 0.01);
        for (ix, &a) in ids.iter().enumerate() {
            for &b in &ids[ix + 1..] {
                graph[a].push((b, mid));
                graph[b].push((a, mid));
                if triangles[a].0 != triangles[b].0 {
                    cross_count += 1;
                    let ca = center(triangles[a].1);
                    let cb = center(triangles[b].1);
                    writeln!(
                        candidates,
                        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        triangles[a].0,
                        triangles[b].0,
                        ca[0],
                        ca[1],
                        ca[2],
                        cb[0],
                        cb[1],
                        cb[2],
                        mid[0],
                        mid[1],
                        mid[2]
                    )?;
                    writeln!(
                        seams,
                        "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                        triangles[a].0, triangles[b].0, mid[0], mid[1], mid[2], a, b
                    )?;
                }
            }
        }
    }
    let spawn = [373., 168., -2468.];
    let start = (0..triangles.len())
        .filter(|i| triangles[*i].0 == 141)
        .min_by(|a, b| {
            distance(center(triangles[*a].1), spawn)
                .total_cmp(&distance(center(triangles[*b].1), spawn))
        })
        .ok_or("no spawn triangles")?;
    let mut parent = vec![None; triangles.len()];
    let mut seen = HashSet::from([start]);
    let mut q = VecDeque::from([start]);
    while let Some(a) = q.pop_front() {
        graph[a].sort_by_key(|x| x.0);
        for &(b, m) in &graph[a] {
            if seen.insert(b) {
                parent[b] = Some((a, m));
                q.push_back(b);
            }
        }
    }
    let far = *seen
        .iter()
        .max_by(|a, b| {
            distance(center(triangles[**a].1), spawn)
                .total_cmp(&distance(center(triangles[**b].1), spawn))
        })
        .unwrap();
    let mut path = vec![];
    let mut n = far;
    while let Some((a, m)) = parent[n] {
        path.push((n, m));
        n = a;
    }
    path.reverse();
    let mut route = File::create(out.join("collision-route.tsv"))?;
    writeln!(route,"# viewer_x\tviewer_y\tviewer_z\tsector; observed collision-edge path, not driving validation")?;
    writeln!(route, "373\t168\t-2468\t141")?;
    for (i, m) in &path {
        writeln!(
            route,
            "{}\t{}\t{}\t{}",
            m[0],
            m[1] + 0.72,
            m[2],
            triangles[*i].0
        )?;
        let c = center(triangles[*i].1);
        writeln!(
            route,
            "{}\t{}\t{}\t{}",
            c[0],
            c[1] + 0.72,
            c[2],
            triangles[*i].0
        )?;
    }
    let reachable = seen
        .iter()
        .map(|i| triangles[*i].0)
        .collect::<std::collections::BTreeSet<_>>();
    let mut summary = File::create(out.join("collision-connectivity.txt"))?;
    writeln!(summary,"Near-horizontal finite strip triangles (flag8 excluded), duplicate quantized triangles removed: {}\nCross-sector shared 3D edges (0.02 unit quantization): {cross_count}\nSpawn component triangles: {}\nSpawn component sectors: {:?}\nFarthest center: {:?} sector {}\nRoute triangle transitions: {}\nThese are geometric links, not native streaming adjacency, road classification, or verified vehicle traversability.",triangles.len(),seen.len(),reachable,center(triangles[far].1),triangles[far].0,path.len())?;
    Ok(())
}
