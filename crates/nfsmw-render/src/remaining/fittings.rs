//! Profiled structural members on measured edge runs. A shared diagonal is
//! never a rail. Use the existing sheet even for the steel sections, sampling
//! a solid neutral area rather than stretching a logo across the extrusion.
use super::{point, BTreeMap, Mesh, Vec3, Vertex};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Bearing,
    Girder,
    Truss,
    Handrail,
    Gate,
    Sash,
    Fascia,
    Footing,
    Cornice,
    Greenhouse,
}

#[derive(Clone, Copy)]
struct Edge {
    a: Vec3,
    b: Vec3,
    n: Vec3,
    boundary: bool,
    corner: bool,
    side: bool,
}

impl Edge {
    fn length(self) -> f32 {
        self.a.distance(self.b)
    }
    fn rise(self) -> f32 {
        (self.b.y - self.a.y).abs() / self.length()
    }

    fn suitable(self, kind: Kind, top: f32, height: f32) -> bool {
        use Kind::*;
        let exposed = self.boundary || self.corner;
        let length = self.length();
        let rise = self.rise();
        let level = rise < 0.06;
        let axis = level || rise > 0.97;
        let upper = self.a.y.min(self.b.y) > top - height * 0.44 - 0.025;
        match kind {
            Bearing => rise > 0.97 && length > 0.86 && exposed,
            Girder => exposed && length > 0.77,
            Truss => length > 0.55 && (exposed || self.side),
            Handrail => axis && length > 0.24 && (exposed || self.side),
            Gate => exposed && length > 0.42,
            Sash => axis && length > 0.34,
            Fascia => level && length > 0.57 && upper && exposed,
            Footing => self.boundary && level && length > 0.24,
            Cornice => level && upper && length > 1.58 && exposed,
            Greenhouse => upper && exposed && length > 0.8 && rise < 0.92,
        }
    }
}

fn edges(m: &Mesh, kind: Kind) -> Vec<Edge> {
    let mut runs = BTreeMap::new();
    let (mut hi, mut lo) = (f32::NEG_INFINITY, f32::INFINITY);
    for t in m.indices.chunks_exact(3) {
        let v = [t[0], t[1], t[2]].map(|i| m.vertices[i as usize]);
        let p = v.map(|v| Vec3::from(v.position));
        let Some(mut n) = (p[1] - p[0]).cross(p[2] - p[0]).try_normalize() else {
            continue;
        };
        if n.dot(v.iter().map(|v| Vec3::from(v.normal)).sum()) < 0. {
            n = -n;
        }
        for j in 0..3 {
            let [a, b, c] = [p[j], p[(j + 1) % 3], p[(j + 2) % 3]];
            hi = hi.max(a.y);
            lo = lo.min(a.y);
            if a.distance(b) < 0.2 {
                continue;
            }
            let mut key = [point(a), point(b)];
            key.sort_unstable();
            let ab = (b - a).normalize();
            let side = ab.dot((c - a).normalize()).abs() < 0.045
                || ab.dot((c - b).normalize()).abs() < 0.045;
            runs.entry(key)
                .and_modify(|edge: &mut Edge| {
                    edge.boundary = false;
                    if edge.n.dot(n).abs() < 0.84 {
                        edge.corner = true;
                    }
                    edge.side |= side;
                })
                .or_insert(Edge {
                    a,
                    b,
                    n,
                    boundary: true,
                    corner: false,
                    side,
                });
        }
    }
    let mut out: Vec<_> = runs
        .into_values()
        .filter(|e| e.suitable(kind, hi, hi - lo))
        .collect();
    out.sort_by(|a, b| b.length().total_cmp(&a.length()));
    out
}

fn metal_uv(m: &Mesh) -> [f32; 2] {
    let t = &m.texture;
    let (w, h) = (t.width as usize, t.height as usize);
    if w == 0 || h == 0 || t.rgba.len() != w * h * 4 {
        return [0.5; 2];
    }
    let mut result = [0.5; 2];
    let mut best = i32::MIN;
    for y in (0..h).step_by((h / 64).max(1)) {
        for x in (0..w).step_by((w / 64).max(1)) {
            let i = 4 * (y * w + x);
            let [r, g, b, a] = [0, 1, 2, 3].map(|j| t.rgba[i + j] as i32);
            let score = a * 6 - (r - g).abs() - (b - g).abs() - (r + g + b - 432).abs();
            if score > best {
                best = score;
                result = [(x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32];
            }
        }
    }
    result
}

/// An octagonal section with flat bearing faces, clipped bevels, closed
/// ends, and optional swaged collars. Local axes follow the source normal,
/// including leaning supports and fully rotated, overturned trusses.
struct Section<'a> {
    mesh: &'a mut Mesh,
    uv: [f32; 2],
}
impl Section<'_> {
    fn run(&mut self, edge: Edge, half_width: f32, half_depth: f32, paint: Vec3, collars: bool) {
        let Edge { a, b, n, .. } = edge;
        let t = (b - a).normalize();
        let Some(u) = n.cross(t).try_normalize() else {
            return;
        };
        let v = t.cross(u);
        let cv = 0.59;
        let profile = [
            (1., cv),
            (cv, 1.),
            (-cv, 1.),
            (-1., cv),
            (-1., -cv),
            (-cv, -1.),
            (cv, -1.),
            (1., -cv),
        ];
        let len = edge.length();
        let joint = (len * 0.14).min(half_width.max(half_depth) * 2.7);
        let plain = [(0., 1., 0.78), (len, 1., 0.78)];
        let stepped = [
            (0., 1., 0.51),
            (joint * 0.25, 1.31, 1.06),
            (joint * 0.83, 1.31, 1.10),
            (joint, 1., 0.73),
            (len - joint, 1., 0.73),
            (len - joint * 0.83, 1.31, 1.10),
            (len - joint * 0.25, 1.31, 1.06),
            (len, 1., 0.51),
        ];
        let stations: &[(f32, f32, f32)] = if collars { &stepped } else { &plain };
        let base = self.mesh.vertices.len() as u32;
        for (row, &(distance, scale, shade)) in stations.iter().enumerate() {
            for (j, (x, y)) in profile.into_iter().enumerate() {
                let delta = u * (x * half_width) + v * (y * half_depth);
                let normal = (u * x * x.abs() + v * y * y.abs()).normalize();
                let light = shade * (0.84 + 0.16 * y);
                self.mesh.vertices.push(Vertex {
                    position: (a + t * distance + delta * scale).to_array(),
                    normal: normal.to_array(),
                    uv: self.uv,
                    color: (paint * light).extend(1.).to_array(),
                });
                if row == 0 {
                    continue;
                }
                let start = base + 8 * row as u32;
                let l = start + j as u32;
                let r = start + (j as u32 + 1) % 8;
                self.mesh.indices.extend([l - 8, r - 8, l, l, r - 8, r]);
            }
        }
        let end = base + 8 * (stations.len() as u32 - 1);
        for j in 1..7 {
            self.mesh
                .indices
                .extend([base, base + j + 1, base + j, end, end + j, end + j + 1]);
        }
    }
}

pub(super) fn fit(mesh: &mut Mesh, kind: Kind) {
    use Kind::*;
    let runs = edges(mesh, kind);
    if runs.is_empty() {
        return;
    }
    let zinc = Vec3::new(0.42, 0.46, 0.47);
    let iron = Vec3::new(0.164, 0.181, 0.197);
    let stone = Vec3::new(0.48, 0.438, 0.372);
    let brass = Vec3::new(0.516, 0.342, 0.129);
    let mut section = Section {
        uv: metal_uv(mesh),
        mesh,
    };
    let limit = section.mesh.vertices.len() + if kind == Girder { 2048 } else { 1536 };
    for e in runs {
        let collar = matches!(kind, Bearing | Truss | Gate | Girder) && e.length() > 0.96;
        let mut space = limit - section.mesh.vertices.len();
        let collars = collar && space >= 64;
        space = space.saturating_sub(if collars { 64 } else { 16 });
        if limit - section.mesh.vertices.len() < 16 {
            break;
        }
        let (w, d, paint) = match kind {
            Bearing => (0.039, 0.041, zinc),
            Girder => (0.048, 0.069, zinc),
            Truss => (0.059, 0.057, iron * 1.52),
            Handrail => (0.033, 0.042, iron),
            Gate => (0.028, 0.033, brass),
            Sash => (0.035, 0.063, iron),
            Fascia => (0.091, 0.098, stone),
            Footing => (0.067, 0.065, zinc),
            Cornice => (0.128, 0.154, stone),
            Greenhouse => (0.025, 0.047, iron),
        };
        section.run(e, w, d, paint, collars);
        let vertical = e.rise() > 0.97;
        if kind == Bearing && space >= 32 {
            // Side rails receive a heavy shoe and a narrower cap ferrule.
            let (a, b) = if e.a.y < e.b.y {
                (e.a, e.b)
            } else {
                (e.b, e.a)
            };
            for (p, q, r) in [(a, a.lerp(b, 0.14), 0.067), (b, b.lerp(a, 0.078), 0.056)] {
                section.run(Edge { a: p, b: q, ..e }, r, r, iron, false);
            }
        } else if (kind == Fascia || kind == Cornice) && space >= 16 {
            let drop = Vec3::Y * w * 1.26;
            section.run(
                Edge {
                    a: e.a - drop,
                    b: e.b - drop,
                    ..e
                },
                w * 0.54,
                d * 0.67,
                iron,
                false,
            );
        } else if (kind == Sash || kind == Handrail) && vertical && space >= 16 {
            let delta = e.n * d;
            section.run(
                Edge {
                    a: e.a + delta,
                    b: e.b + delta,
                    ..e
                },
                w * 0.48,
                d * 0.33,
                zinc,
                false,
            );
        }
    }
}
