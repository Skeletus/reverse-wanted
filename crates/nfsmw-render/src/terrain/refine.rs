use super::*;
use support::Support;

type Edge = [u32; 2];
fn edge(i: u32, j: u32) -> Edge {
    [i.min(j), i.max(j)]
}
fn edges(t: &[u32]) -> [Edge; 3] {
    [edge(t[0], t[1]), edge(t[1], t[2]), edge(t[2], t[0])]
}

fn midpoint(a: Vertex, b: Vertex) -> Vertex {
    Vertex {
        position: ((pos(&a) + pos(&b)) * 0.5).into(),
        normal: (Vec3::from(a.normal) + Vec3::from(b.normal))
            .normalize_or_zero()
            .into(),
        uv: std::array::from_fn(|i| (a.uv[i] + b.uv[i]) * 0.5),
        color: std::array::from_fn(|i| (a.color[i] + b.color[i]) * 0.5),
    }
}

// Mark long edges, then split *every* incident triangle in the same pass.
// Partial 1/2-edge splits stitch changes in density without T junctions.
fn split(m: &mut Mesh, spacing: f32, capacity: usize, parents: &mut Vec<Edge>) -> Option<Vec<u32>> {
    if capacity == 0 {
        return None;
    }
    let mut required = HashMap::<Edge, f32>::new();
    for t in m.indices.chunks_exact(3) {
        let [a, b, c] = face(m, t);
        let s = strength(normal([a, b, c]));
        if s <= 0. {
            continue;
        }
        for (e, l) in edges(t).into_iter().zip([
            a.distance_squared(b),
            b.distance_squared(c),
            c.distance_squared(a),
        ]) {
            let weight = l * (0.23 + 0.77 * s);
            if weight > spacing * spacing {
                let d = required.entry(e).or_default();
                *d = d.max(weight);
            }
        }
    }
    if required.is_empty() {
        return None;
    }
    let mut selected: Vec<_> = required.into_iter().collect();
    if selected.len() > capacity {
        selected.select_nth_unstable_by(capacity, |a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        selected.truncate(capacity);
    }
    // Stable numbering across worker threads and eviction/re-entry.
    selected.sort_unstable_by_key(|p| p.0);
    let mut mid = HashMap::with_capacity(selected.len());
    for ([a, b], _) in selected {
        mid.insert([a, b], m.vertices.len() as u32);
        parents.push([a, b]);
        m.vertices
            .push(midpoint(m.vertices[a as usize], m.vertices[b as usize]));
    }
    let old = std::mem::take(&mut m.indices);
    let mut out = Vec::with_capacity(old.len() + mid.len() * 6);
    for t in old.chunks_exact(3) {
        let mut tri = [t[0], t[1], t[2]];
        let mut ids = edges(t).map(|e| mid.get(&e).copied());
        if ids.iter().all(Option::is_none) {
            out.extend(t);
            continue;
        }
        while ids[0].is_none() || (ids[2].is_some() && ids[1].is_none()) {
            ids.rotate_left(1);
            tri.rotate_left(1);
        }
        let [a, b, c] = tri;
        let x = ids[0].unwrap();
        match (ids[1], ids[2]) {
            (None, None) => out.extend([a, x, c, x, b, c]),
            (Some(y), None) => {
                out.extend([x, b, y]);
                // Choose the shorter diagonal across the remaining quad.
                let d = |i: u32, j: u32| {
                    pos(&m.vertices[i as usize]).distance_squared(pos(&m.vertices[j as usize]))
                };
                if d(x, c) < d(a, y) {
                    out.extend([a, x, c, x, y, c]);
                } else {
                    out.extend([a, x, y, a, y, c]);
                }
            }
            (Some(y), Some(z)) => out.extend([a, x, z, x, b, y, z, y, c, x, y, z]),
            _ => unreachable!(),
        }
    }
    m.indices = out;
    Some(old)
}

#[derive(Default, Clone)]
struct Point {
    axis: Vec3,
    // A shallow incident face or open sector/UV border locks the position.
    fixed: bool,
    area: f32,
}

fn outward(m: &Mesh, t: &[u32]) -> Vec3 {
    let n = normal(face(m, t));
    let hint = t
        .iter()
        .map(|&i| Vec3::from(m.vertices[i as usize].normal))
        .sum::<Vec3>();
    let reference = if hint.length_squared() > 0.01 {
        hint
    } else {
        Vec3::Y
    };
    if n.dot(reference) < 0. {
        -n
    } else {
        n
    }
}

fn points(m: &Mesh, coarse: &[u32]) -> Vec<Point> {
    let mut points = vec![Point::default(); m.vertices.len()];
    let mut counts = HashMap::<Edge, u32>::new();
    for t in m.indices.chunks_exact(3) {
        let n = outward(m, t);
        for e in edges(t) {
            *counts.entry(e).or_default() += 1;
        }
        for &i in t {
            let p = &mut points[i as usize];
            p.axis += n;
            p.fixed |= strength(n) == 0.;
        }
    }
    for (e, n) in counts {
        if n != 2 {
            for i in e {
                points[i as usize].fixed = true;
            }
        }
    }
    for t in coarse.chunks_exact(3) {
        let [a, b, c] = face(m, t);
        let area = (b - a).cross(c - a).length() / 6.;
        for &i in t {
            points[i as usize].area += area;
        }
    }
    points
}

fn outcrop(
    owner: Option<u32>,
    center: Vec3,
    n: Vec3,
    area: f32,
    clearance: f32,
    k: Kind,
) -> Option<Site> {
    if area <= 0.
        || clearance < 2.35
        || n.y.abs() > 0.715
        || matches!(k, Kind::Panorama | Kind::Boulder)
    {
        return None;
    }
    let [a, b, c] = (center * 80.)
        .round()
        .as_ivec3()
        .to_array()
        .map(|v| hash(v as u32));
    let seed = a ^ b.rotate_left(9) ^ c.rotate_left(19);
    let rand = |i: u32| random(seed ^ i.wrapping_mul(0x9e3779b9));
    let mass = noise(center * Vec3::new(0.083, 0.14, 0.081));
    let slope = strength(n);
    let weight = match k {
        Kind::Bank => 0.029,
        Kind::Transition => 0.066,
        Kind::Mountain => 0.012,
        _ => 0.122,
    };
    // Expose continuous ribs in resistant beds. Keep the weaker strata
    // recessed instead of distributing isolated round boulders uniformly.
    let exposure = smooth((mass - 0.24) / 0.48);
    if rand(0) > area * weight * (0.16 + 1.31 * exposure) * slope {
        return None;
    }
    let span =
        (1.03 + rand(1).powi(2) * 2.74 + mass * 0.96) * if k == Kind::Mountain { 1.85 } else { 1. };
    // Bedding dip is coherent across a wall, with small angular departures.
    let dip = (noise(center * 0.037) - 0.5) * 1.45 + 0.44 * (rand(2) - 0.5);
    let side = Vec3::Y.cross(n).normalize_or_zero();
    let x = side * dip.cos() + n.cross(side) * dip.sin();
    let y = n.cross(x);
    let upright = smooth((noise(center * 0.049) - 0.39) / 0.22);
    let breadth = Vec3::new(1.32, 0.48, 0.).lerp(Vec3::new(0.52, 1.55, 0.), upright);
    let sizes = span
        * (breadth
            + Vec3::new(
                rand(3) * 0.52,
                rand(4) * 0.5,
                (0.38 + rand(5) * 0.36) * slope,
            ));
    // The complete oriented box must clear the driveable envelope. Sites
    // lie on shared coarse vertices and cannot detach when the cliff simplifies.
    let s = sizes * ((clearance - 2.05) / (sizes.length() + 0.14 * sizes.z)).min(1.);
    if s.z < 0.16 {
        return None;
    }
    let iron = rand(6) * 0.096;
    Some(Site {
        owner,
        center: center - 0.14 * s.z * n,
        axes: [x * s.x, y * s.y, n * s.z],
        variant: hash(seed ^ 0xa91d) as usize % stone::VARIANTS,
        tint: Vec3::new(1. + iron, 1., 1. - iron) * (0.79 + rand(8) * 0.32),
    })
}

// Encode the offset to the parent surface in the unused alpha of opaque
// terrain. Seven signed bits per axis and three shared exponent bits fit
// in an exact f32 integer. This keeps the original 48-byte vertex layout.
fn morph_delta(offset: Vec3) -> f32 {
    let mut unit = 1. / 128.;
    let mut exponent = 0u32;
    while offset.abs().max_element() > 63. * unit && exponent < 7 {
        exponent += 1;
        unit *= 2.;
    }
    let [x, y, z] = (offset / unit)
        .round()
        .to_array()
        .map(|c| (c.clamp(-63., 63.) + 63.) as u32);
    -((x | (y << 7) | (z << 14) | (exponent << 21)) as f32 + 1.)
}

pub(super) fn refine(
    m: &mut Mesh,
    k: Kind,
    spacing: f32,
    limit: usize,
    support: &Support,
    sites: &mut Vec<Site>,
    stats: &mut crate::TerrainStats,
) -> u32 {
    let max = m.vertices.len() + limit;
    let mut coarse = Vec::new();
    let mut parents = Vec::new();
    let mut retained = 0;
    for _ in 0..6 {
        let start = parents.len();
        let Some(previous) = split(m, spacing, max - m.vertices.len(), &mut parents) else {
            break;
        };
        if coarse.is_empty() || previous.len() * 2 <= m.indices.len() {
            coarse = previous;
            retained = start;
        }
    }
    let owner = world_scene_id(&m.name);
    let points = points(
        m,
        if coarse.is_empty() {
            &m.indices
        } else {
            &coarse
        },
    );
    for (v, pt) in m.vertices.iter_mut().zip(&points) {
        let n = pt.axis.normalize_or_zero();
        let s = strength(n);
        if s == 0. {
            continue;
        }
        let p = pos(v);
        let distance = support.distance(p, k);
        if distance <= 1.95 {
            stats.protected_vertices += 1;
        }
        let free = smooth((distance - 1.95) / 3.1);
        if !pt.fixed && free > 0. {
            let (d, ao) = relief(p / k.scale());
            let max_offset = match k {
                Kind::Boulder => 0.105,
                Kind::Bank => 0.52,
                Kind::Transition => 0.87,
                Kind::Cliff => 1.36,
                Kind::Mountain => (distance - 2.).min(4.5),
                Kind::Panorama => (distance - 2.).clamp(0., 24.),
            };
            let shift = d * max_offset.min(distance - 1.95).max(0.) * free * s;
            v.position = (p + n * shift).into();
            for c in &mut v.color[..3] {
                *c *= 1. - (1. - ao) * s * free;
            }
            if shift.abs() > 0.0001 {
                stats.displaced_vertices += 1;
            }
            stats.max_offset = stats.max_offset.max(shift.abs());
        }
        if let Some(site) = outcrop(owner, pos(v), n, pt.area, distance - p.distance(pos(v)), k) {
            sites.push(site);
        }
    }
    // Angle changes from the actual displaced mesh drive the PBR highlights.
    let mut normals = vec![Vec3::ZERO; m.vertices.len()];
    for t in m.indices.chunks_exact(3) {
        let n = outward(m, t);
        for &i in t {
            normals[i as usize] += n;
        }
    }
    for ((v, n), pt) in m.vertices.iter_mut().zip(normals).zip(points) {
        if n.length_squared() > 0.001 && strength(pt.axis.normalize_or_zero()) > 0. {
            v.normal = n.normalize().into();
        }
    }
    let count = coarse.len() as u32;
    // Resolve midpoint ancestry in creation order. Even if the last pass
    // split only a few long edges, every child lands on the chosen coarse
    // triangles. Outcrops attach only to retained points.
    let mut parent_positions: Vec<_> = m.vertices.iter().map(pos).collect();
    let base = m.vertices.len() - parents.len();
    for (i, &[a, b]) in parents.iter().enumerate().skip(retained) {
        let p = (parent_positions[a as usize] + parent_positions[b as usize]) * 0.5;
        let delta = p - parent_positions[base + i];
        if delta.length_squared() > 1e-6 {
            m.vertices[base + i].color[3] = morph_delta(delta);
        }
        parent_positions[base + i] = p;
    }
    m.indices.extend(coarse);
    count
}
