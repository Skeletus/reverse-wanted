//! Recover a roof footprint from the actual uppermost wall course. Never
//! substitute a bounding box (it would bridge alleys, gaps and courtyards).
use super::{Mesh, Vec3, Vertex};
use crate::Texture;
use std::{
    collections::{BTreeMap, HashMap},
    sync::OnceLock,
};

fn membrane() -> Texture {
    static MAP: OnceLock<Texture> = OnceLock::new();
    MAP.get_or_init(|| {
        let mut pixels = Vec::with_capacity(256 * 256 * 4);
        // Seamless rolled roofing, with broad damp patches under the grit
        // and staggered lap seams. This texture is shared across the city.
        let mut seed = 53687u32;
        let mut noise = [0.; 64];
        for item in &mut noise {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *item = (seed >> 24) as f32 / 255.;
        }
        let stain = |x: usize, y: usize| {
            let tap = |i: usize, j: usize| noise[((i / 32) % 8) + 8 * ((j / 32) % 8)];
            let mix = |a: f32, b: f32, f: usize| {
                let t = (f % 32) as f32 / 32.;
                a + (b - a) * t * t * (3. - 2. * t)
            };
            let row = |j| mix(tap(x, j), tap(x + 32, j), x);
            mix(row(y), row(y + 32), y)
        };
        for y in 0..256 {
            for x in 0..256 {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let mottled =
                    stain(x, y) * 0.71 + stain((x * 4 + 53) % 256, (y * 4 + 27) % 256) * 0.29;
                let mut v = 147 + (mottled * 57.) as u8 + (seed >> 27) as u8;
                let roll = x / 64;
                if x % 64 == 0 || y == (roll * 73) % 256 {
                    v -= 49;
                }
                if x % 64 == 1 {
                    v += 12;
                }
                pixels.extend([v, v - 2, v - 5, 255]);
            }
        }
        Texture {
            width: 256,
            height: 256,
            rgba: pixels.into(),
        }
    })
    .clone()
}

fn eligible(m: &Mesh) -> bool {
    let solid = m.name.split(':').nth(2).unwrap_or_default();
    solid.starts_with("XB_")
        && m.environment
            .as_ref()
            .is_some_and(|s| s.model_lods.is_none())
        && !m.name.ends_with(":m63")
        && !m.name.ends_with(":breaker")
        && ![
            "FENCE",
            "SCAFFOLD",
            "BRIDGE",
            "TUNNEL",
            "OVERPASS",
            "GATE",
            "TOWERCRANE",
            "PILLAR",
            "SIGN",
            "STADIUM",
            "WATERPARK",
        ]
        .iter()
        .any(|part| solid.contains(part))
}

/// An existing flat deck can take a curb but should never be doubled.
/// At least four tall load-bearing sides and a single, unambiguous loop
/// are required for closure. Only fan-triangulate a star-shaped outline.
pub(super) fn perimeter(parts: &[&Mesh]) -> Option<(Vec<Vec3>, bool)> {
    let verts = || {
        parts.iter().flat_map(|m| {
            m.indices
                .iter()
                .map(move |&i| Vec3::from(m.vertices[i as usize].position))
        })
    };
    let high = verts().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    let low = verts().map(|p| p.y).fold(f32::INFINITY, f32::min);
    if high - low < 3.2 {
        return None;
    }
    let mut edges = Vec::new();
    let mut flat = Vec::new();
    let mut area = 0.;
    for m in parts {
        for t in m.indices.chunks_exact(3) {
            let p = [t[0], t[1], t[2]].map(|i| Vec3::from(m.vertices[i as usize].position));
            let cross = (p[1] - p[0]).cross(p[2] - p[0]);
            if p.iter().all(|p| high - p.y < 0.045) {
                area += cross.y.abs() * 0.5;
                for i in 0..3 {
                    flat.push([p[i], p[(i + 1) % 3]]);
                }
                continue;
            }
            if cross.normalize_or_zero().y.abs() > 0.42 {
                continue;
            }
            for i in 0..3 {
                let (a, b) = (p[i], p[(i + 1) % 3]);
                if high - a.y < 0.045
                    && high - b.y < 0.045
                    && high - p[(i + 2) % 3].y > 0.17
                    && a.distance(b) > 0.35
                {
                    edges.push([a, b]);
                }
            }
        }
    }
    let closed = area > 4.;
    if closed {
        let mut count = HashMap::new();
        let key = |e: [Vec3; 2]| {
            let mut k = e.map(|v| (v * 100.).round().as_ivec3().to_array());
            k.sort_unstable();
            k
        };
        for &e in &flat {
            *count.entry(key(e)).or_insert(0usize) += 1;
        }
        edges = flat.into_iter().filter(|&e| count[&key(e)] == 1).collect();
    }
    if !(4..=40).contains(&edges.len()) {
        return None;
    }
    let [start, mut p] = edges.pop()?;
    let mut ring = vec![start];
    while !edges.is_empty() {
        ring.push(p);
        let mut options = edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.iter().any(|v| v.distance(p) < 0.055));
        let (i, _) = options.next()?;
        if options.next().is_some() {
            return None;
        }
        let [a, b] = edges.swap_remove(i);
        p = if a.distance(p) < 0.055 { b } else { a };
    }
    if p.distance(start) > 0.055 {
        return None;
    }
    for v in &mut ring {
        v.y = high;
    }
    let center = ring.iter().sum::<Vec3>() / ring.len() as f32;
    if (ring[0] - center).cross(ring[1] - center).y < 0. {
        ring.reverse();
    }
    let mut total = 0.;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        let twice = (a - center).cross(b - center).y;
        if a.distance(b) < 0.45 || twice < 2.25 * a.distance(b) {
            return None;
        }
        total += twice * 0.5;
    }
    if !(26. ..=2800.).contains(&total) || (closed && (area - total).abs() > total * 0.03) {
        return None;
    }
    Some((ring, closed))
}

fn face(mesh: &mut Mesh, p: [Vec3; 4], n: Vec3, c: Vec3) {
    let base = mesh.vertices.len() as u32;
    let u = if n.y.abs() > 0.95 {
        Vec3::X
    } else {
        n.cross(Vec3::Y).normalize()
    };
    let v = n.cross(u);
    for point in p {
        mesh.vertices.push(Vertex {
            position: point.to_array(),
            normal: n.to_array(),
            color: c.extend(1.).to_array(),
            uv: [point.dot(u) * 0.24, point.dot(v) * 0.24],
        });
    }
    let mut ix = [0, 1, 2, 2, 3, 0];
    if (p[1] - p[0]).cross(p[2] - p[0]).dot(n) < 0. {
        ix.reverse();
    }
    mesh.indices.extend(ix.map(|i| base + i));
}

fn box_section(m: &mut Mesh, anchor: Vec3, u: Vec3, size: Vec3, c: Vec3) {
    let v = Vec3::Y.cross(u);
    let up = Vec3::Y * size.y;
    let bottom = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .map(|(a, b)| anchor + u * (a * size.x * 0.5) + v * (b * size.z * 0.5));
    face(m, bottom.map(|p| p + up), Vec3::Y, c);
    for (i, n) in [-v, u, v, -u].into_iter().enumerate() {
        let (a, b) = (bottom[i], bottom[(i + 1) % 4]);
        face(m, [a, b, b + up, a + up], n, c * 0.72);
    }
}

pub(super) fn build_roof(mesh: &mut Mesh, ring: &[Vec3], closed: bool, seed: u32) {
    let n = ring.len();
    let center = ring.iter().sum::<Vec3>() / n as f32;
    let y = Vec3::Y;
    let floor = if closed { 0. } else { -0.255 };
    let lip = if closed { 0.32 } else { 0.085 };
    let edge = |i: usize| (ring[(i + 1) % n] - ring[i]).normalize();
    let inward = |i: usize| {
        let a = y.cross(edge((i + n - 1) % n));
        let b = y.cross(edge(i));
        (a + b) / (1. + a.dot(b)).max(0.75)
    };
    let gravel = [
        Vec3::new(0.103, 0.111, 0.123),
        Vec3::new(0.121, 0.113, 0.102),
        Vec3::new(0.083, 0.091, 0.092),
        Vec3::new(0.132, 0.138, 0.141),
    ][(seed >> 4 & 3) as usize];
    let dark = Vec3::new(0.071, 0.079, 0.088);
    let light = Vec3::new(0.211, 0.219, 0.218);
    let u = edge(0);
    let v = y.cross(u);
    let base = center + y * floor;
    let clear = (0..n)
        .map(|i| (center - ring[i]).dot(y.cross(edge(i))))
        .fold(f32::INFINITY, f32::min);
    let weather = |p: Vec3| {
        let r = ((p - center).length() * 0.22).max(1.);
        p.lerp(center, (1.04 / r * 0.22).min(0.39))
    };
    for i in 0..n {
        let j = (i + 1) % n;
        let inside = y.cross(edge(i));
        let (a, b) = (ring[i], ring[j]);
        let (c, d) = (a + inward(i) * 0.26, b + inward(j) * 0.26);
        if !closed {
            // A dirt band under the flashing fades onto the main surface.
            // Align rolls with the building, including rotated instances.
            let base = mesh.vertices.len() as u32;
            for (p, tone) in [
                (center, 0.94),
                (weather(a), 1.),
                (weather(b), 1.),
                (a, 0.29),
                (b, 0.29),
            ] {
                mesh.vertices.push(Vertex {
                    position: (p + y * floor).to_array(),
                    normal: y.to_array(),
                    color: (gravel * tone).extend(1.).to_array(),
                    uv: [p.dot(u) * 0.24, p.dot(v) * 0.24],
                });
            }
            mesh.indices
                .extend([0, 1, 2, 1, 3, 4, 1, 4, 2].map(|i| base + i));
        }
        face(mesh, [a, b, b + y * lip, a + y * lip], -inside, dark);
        face(
            mesh,
            [a + y * lip, b + y * lip, d + y * lip, c + y * lip],
            y,
            light,
        );
        face(
            mesh,
            [c + y * floor, d + y * floor, d + y * lip, c + y * lip],
            inside,
            gravel,
        );
    }
    // Use the clear distance to the nearest wall to keep every installation
    // on the deck, including non-rectangular and narrow roof plans.
    let service = |x: f32, z: f32| base + (u * x + v * z) * (clear - 2.22).max(0.);
    let flip = if seed & 64 == 0 { 1. } else { -1. };
    let base = service(0.46 * flip, -0.58);
    match seed % 5 {
        0 => {
            // Low glazed roof lights with metal ribs.
            let span = if clear > 4.9 {
                vec![-0.67, 0.67]
            } else {
                vec![0.]
            };
            for z in span {
                let p = service(-0.18, z);
                box_section(mesh, p, u, Vec3::new(3.12, 0.24, 1.44), dark);
                box_section(
                    mesh,
                    p + y * 0.24,
                    u,
                    Vec3::new(2.98, 0.10, 1.29),
                    Vec3::new(0.073, 0.127, 0.175),
                );
                for j in -2..=2 {
                    box_section(
                        mesh,
                        p + u * (j as f32 * 0.712) + y * 0.34,
                        u,
                        Vec3::new(0.064, 0.057, 1.33),
                        light,
                    );
                }
            }
            return;
        }
        1 => {
            // Two offset masonry flues with a dark throat under a zinc cap.
            for s in [-1., 1.] {
                let p = base + u * s * 0.78;
                let h = 1.03 + 0.21 * s;
                box_section(mesh, p, u, Vec3::new(1.18, 0.15, 1.04), dark);
                box_section(
                    mesh,
                    p + y * 0.15,
                    u,
                    Vec3::new(0.89, h, 0.76),
                    Vec3::new(0.207, 0.132, 0.094),
                );
                box_section(
                    mesh,
                    p + y * (0.15 + h),
                    u,
                    Vec3::new(0.72, 0.16, 0.65),
                    dark * 0.23,
                );
                box_section(
                    mesh,
                    p + y * (0.31 + h),
                    u,
                    Vec3::new(1.09, 0.095, 0.94),
                    light,
                );
            }
            return;
        }
        2 => {
            // A low stair enclosure with flashing and segmented door.
            box_section(mesh, base, u, Vec3::new(2.73, 0.18, 1.88), dark);
            box_section(
                mesh,
                base + y * 0.18,
                u,
                Vec3::new(2.56, 1.95, 1.66),
                gravel * 1.35,
            );
            box_section(mesh, base + y * 2.13, u, Vec3::new(2.82, 0.18, 1.9), dark);
            box_section(
                mesh,
                base + y * 0.18 + u * 0.41 + v * 0.84,
                u,
                Vec3::new(0.92, 1.83, 0.042),
                dark * 0.57,
            );
            for j in 0..4 {
                box_section(
                    mesh,
                    base + y * (0.44 + j as f32 * 0.087) + u * 0.41 + v * 0.868,
                    u,
                    Vec3::new(0.64, 0.028, 0.025),
                    light,
                );
            }
            return;
        }
        _ => {}
    }
    // Mechanical housing, isolated intake bank and a raised weather cap.
    box_section(mesh, base, u, Vec3::new(3.08, 0.18, 1.78), dark);
    box_section(mesh, base + y * 0.18, u, Vec3::new(2.85, 0.84, 1.54), light);
    box_section(
        mesh,
        base + y * 1.02,
        u,
        Vec3::new(2.99, 0.12, 1.66),
        gravel,
    );
    for sign in [-1., 1.] {
        let origin = base + y * 1.14 + u * (sign * 0.69);
        box_section(mesh, origin, u, Vec3::new(1.08, 0.052, 1.13), dark * 0.56);
        for j in -2..=2 {
            let offset = origin + u * (j as f32 * 0.195) + y * 0.052;
            box_section(mesh, offset, u, Vec3::new(0.065, 0.045, 1.13), gravel);
        }
    }
}

pub(super) fn build(meshes: &[Mesh], out: &mut Vec<Mesh>, budget: usize) -> usize {
    let mut groups = BTreeMap::new();
    for m in meshes.iter().filter(|m| eligible(m)) {
        let src = m.environment.as_ref().unwrap();
        groups
            .entry((src.scene, src.placement))
            .or_insert_with(Vec::new)
            .push(m);
    }
    let mut used = 0;
    for ((scene, placement), parts) in groups {
        let Some((ring, closed)) = perimeter(&parts) else {
            continue;
        };
        if used + 300 + 17 * ring.len() > budget {
            continue;
        }
        let mut mesh = Mesh {
            name: format!("{scene}:{placement}:ROOFSHELL"),
            environment: None,
            vertices: Vec::new(),
            indices: Vec::new(),
            texture: membrane(),
            transparent: false,
            tint: [1.; 4],
        };
        let seed = scene.wrapping_mul(374761393) ^ (placement as u32).wrapping_mul(668265263);
        build_roof(&mut mesh, &ring, closed, seed ^ (seed >> 13));
        used += mesh.vertices.len();
        out.push(mesh);
    }
    used
}

/// Close the exposed gable edges and underside of sloping roofs. Match
/// snapped positions across UV seams before deciding an edge is exposed.
pub(super) fn soffits(mesh: &mut Mesh, budget: usize) {
    let mut count = HashMap::new();
    let mut runs = Vec::new();
    for t in mesh.indices.chunks_exact(3) {
        let p = [t[0], t[1], t[2]].map(|i| Vec3::from(mesh.vertices[i as usize].position));
        let up = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero().y.abs();
        if !(0.32..0.998).contains(&up) {
            continue;
        }
        for i in 0..3 {
            let (a, b, c) = (p[i], p[(i + 1) % 3], p[(i + 2) % 3]);
            let mut key = [a, b].map(|v| (v * 100.).round().as_ivec3().to_array());
            key.sort_unstable();
            *count.entry(key).or_insert(0usize) += 1;
            runs.push((
                key,
                a,
                b,
                c,
                mesh.vertices[t[i] as usize],
                mesh.vertices[t[(i + 1) % 3] as usize],
            ));
        }
    }
    let limit = mesh.vertices.len() + budget;
    for (key, a, b, c, v, w) in runs {
        if count[&key] != 1 || a.distance(b) < 1.5 || mesh.vertices.len() + 8 > limit {
            continue;
        }
        let Some(mut inward) = (b - a).cross(Vec3::Y).try_normalize() else {
            continue;
        };
        if inward.dot(c - a) < 0. {
            inward = -inward;
        }
        let base = mesh.vertices.len() as u32;
        let drop = Vec3::Y * 0.23;
        for (point, shift, normal, shade) in [
            (Vec3::ZERO, 0., -inward, 0.76),
            (-drop, 0.056, -inward, 0.57),
            (-drop, 0.056, -Vec3::Y, 0.49),
            (-drop + inward * 0.32, 0.13, -Vec3::Y, 0.32),
        ] {
            for mut vert in [v, w] {
                vert.position = (Vec3::from(vert.position) + point).to_array();
                vert.normal = normal.to_array();
                vert.uv[1] += shift;
                for channel in &mut vert.color[..3] {
                    *channel *= shade;
                }
                mesh.vertices.push(vert);
            }
        }
        let mut ix = [0, 1, 2, 2, 1, 3, 4, 5, 6, 6, 5, 7];
        if (b - a).cross(-drop).dot(-inward) < 0. {
            ix.reverse();
        }
        mesh.indices.extend(ix.map(|i| base + i));
    }
}
