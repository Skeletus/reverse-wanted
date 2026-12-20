//! Refit woody draws after the forest pass has captured its graft points.
//! Use edge connectivity, not proximity. Separate trees can share a draw,
//! while separate forks of one tree often share just one position.
use super::{Mesh, Scene, Vertex};
use glam::{Vec2, Vec3};
use std::{collections::HashMap, f32::consts::TAU};

const TILE: f32 = 1.25;
const BUDGET: usize = 49_152;

pub(super) fn eligible(mesh: &Mesh) -> bool {
    mesh.environment.as_ref().is_some_and(|src| {
        src.model_lods.is_none()
            && matches!(
                src.atlas.as_ref(),
                "ORG_TREE_DEC1TRUNK"
                    | "ORG_CT_FALLTREE2_TRUNK"
                    | "ORG_CT_POPLARBARK"
                    | "ORG_CEDAR_TRUNK_JG"
                    | "ORG_MAPLEBARK_A_LL"
                    | "ORG_MAPLEBASS_A_LL"
                    | "ORG_TREE_CYPRESSTRUNK"
                    | "ORG_REDWOOD_TRUNK"
                    | "ORG_CYPRESSBARK_C_MM"
                    | "ORG_CT_FALLENTRUNK_JG"
                    | "ORG_SPRUCE_TRUNK_JG"
                    | "ORG_CT_PALMTREEBARK"
                    | "ORG_BIRCHBARK_B_LL"
                    | "ORG_BIRCHBASE_B_LL"
                    | "ORG_WILLOWBARK_A_MM"
            )
    })
}

struct Sets(Vec<usize>);
impl Sets {
    fn new(len: usize) -> Self {
        Self((0..len).collect())
    }
    fn root(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }
    fn join(&mut self, a: usize, b: usize) {
        let a = self.root(a);
        let b = self.root(b);
        self.0[a.max(b)] = a.min(b);
    }
}

#[derive(Clone, Copy)]
struct Face {
    xyz: [usize; 3],
    uv: [Vec2; 3],
}

#[derive(Clone, Copy)]
struct Knot {
    p: Vec3,
    r: f32,
}

struct Shaft {
    knots: Vec<Knot>,
    flare: bool,
    foot_axis: Option<Vec3>,
    lo: Vec3,
    hi: Vec3,
}

struct Fit {
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
    shafts: Vec<Shaft>,
    skin: Vec<Face>,
    basal: bool,
    ground: Option<f32>,
    roots: Vec<Roots>,
}

/// A continuous crest with its inner flanks sunk into the stem and the
/// opposite end disappearing below the soil. The irregular spacing, lean
/// and height are attached to the fitted root plane, independent of LOD.
struct Roots {
    base: Knot,
    next: Knot,
    up: Vec3,
    lo: Vec3,
    hi: Vec3,
    forest: bool,
}

impl Roots {
    fn count(&self, q: usize) -> usize {
        if q < 2 {
            return 0;
        }
        if self.base.r < 0.4 {
            3
        } else if self.base.r < 0.7 {
            4
        } else if self.base.r < 1.3 {
            5
        } else {
            6
        }
    }
    fn cost(&self, q: usize) -> usize {
        self.count(q) * 6 * 7
    }
    fn grow(&self, wood: &mut Wood, q: usize) {
        let base = self.base;
        let axis = self.next.p - base.p;
        let yaw = (base.p.x * 1.71 + base.p.z * 2.43).sin() * 3.;
        let count = self.count(q);
        for i in 0..count {
            let phase = yaw + i as f32 * 2.399963;
            let angle = yaw + TAU * i as f32 / count as f32 + 0.21 * phase.sin();
            let raw = Vec3::new(angle.cos(), 0., angle.sin());
            let dir = (raw - self.up * self.up.dot(raw)).normalize();
            let side = self.up.cross(dir);
            let reach = if self.forest {
                (base.r * 0.79).min(0.68)
            } else {
                (base.r * 0.6).min(0.20)
            };
            let height = (base.r * if self.forest { 4.2 } else { 2.3 }).min(axis.length() * 0.96)
                * (0.89 + 0.11 * phase.cos());
            let width = base.r.min(1.4) * (0.31 + 0.07 * phase.cos());
            let distance = reach * (0.84 + 0.16 * (phase * 1.91).sin());
            let first = wood.vertices.len() as u32;
            for (j, t) in [0., 0.22, 0.44, 0.64, 0.81, 0.94, 1.]
                .into_iter()
                .enumerate()
            {
                let f: f32 = t;
                let h = height * (1. - f).powf(1.35) - 0.155 * f;
                let along = (h / axis.length()).max(0.);
                let p = base.p + axis * along + self.up * h.min(0.);
                let r = base.r + (self.next.r - base.r) * along;
                let lateral = width * 0.32 * (phase + f * 4.).sin();
                let crest = distance * (0.24 + 0.8 * f * f) - base.r * 0.29 * (1. - f).powi(5);
                let start = wood.vertices.len() as u32;
                for k in 0..6 {
                    let v = k as f32 * 0.4 - 1.;
                    let breadth = width * (0.78 + 0.34 * (f * 3.9).sin());
                    let inward = (crest + 0.24 * r) * v.abs().powf(1.42);
                    let point = p + dir * (r + crest - inward) + side * (v * breadth + lateral);
                    // Some stems are half shells. Keep their hidden side
                    // tucked in and limit projection into adjacent pavement.
                    let clipped = point.clamp(self.lo, self.hi);
                    let over = point - clipped;
                    let limit = if self.forest { 0.65 } else { 0.20 };
                    let point = clipped + over * limit / (Vec3::splat(limit) + over.abs());
                    let n = (dir + side * (v * 1.56) + self.up * (0.13 + f * f * 0.79)).normalize();
                    let uv = Vec2::new((v * breadth + 0.31 * i as f32) / TILE, h / TILE);
                    wood.push(point, n, uv, 0.92 - 0.19 * v.abs() - 0.08 * f);
                    if j > 0 && k > 0 {
                        let a = start + k - 7;
                        wood.indices.extend([a, a + 6, a + 1, a + 1, a + 6, a + 7]);
                    }
                }
            }
            wood.tag(first as usize, Some((base.p, self.up)));
        }
    }
}

/// V stays constant around the original rings, including U seams and
/// reversed texture repetitions. Recover the centreline in graph order so
/// leaning stems, tipped trees and open rear faces all work in world space.
fn axis(points: &[Vec3], group: &[Face], low: f32) -> Option<Shaft> {
    let mut local = HashMap::new();
    let mut keys = vec![];
    let mut lines = Vec::with_capacity(group.len());
    for f in group {
        let ids = f.xyz.map(|v| {
            *local.entry(v).or_insert_with(|| {
                keys.push(v);
                keys.len() - 1
            })
        });
        lines.push(ids);
    }
    let mut sets = Sets::new(keys.len());
    for (ids, f) in lines.iter().zip(group) {
        let dv = [0, 1, 2].map(|i| (f.uv[i].y - f.uv[(i + 1) % 3].y).abs());
        if dv.iter().all(|d| *d < 0.014) {
            continue;
        }
        for i in 0..3 {
            if dv[i] < 0.009 {
                sets.join(ids[i], ids[(i + 1) % 3]);
            }
        }
    }
    let mut rings = Vec::<Vec<usize>>::new();
    let mut map = vec![usize::MAX; keys.len()];
    for (i, &v) in keys.iter().enumerate() {
        let root = sets.root(i);
        if map[root] == usize::MAX {
            map[root] = rings.len();
            rings.push(vec![]);
        }
        map[i] = map[root];
        rings[map[i]].push(v);
    }
    if rings.len() < 2 || rings.iter().any(|r| r.len() > 12) {
        return None;
    }
    let mut edges = vec![vec![]; rings.len()];
    for ids in lines {
        for i in 0..3 {
            let (a, b) = (map[ids[i]], map[ids[(i + 1) % 3]]);
            if a != b && !edges[a].contains(&b) {
                edges[a].push(b);
                edges[b].push(a);
            }
        }
    }
    if edges.iter().any(|e| e.len() > 2) {
        return None;
    }
    let mut index = edges.iter().position(|e| e.len() == 1)?;
    let mut from = usize::MAX;
    let mut base_ring = index;
    let mut knots = Vec::with_capacity(rings.len());
    loop {
        let ring = &rings[index];
        let p = ring.iter().map(|&v| points[v]).sum::<Vec3>() / ring.len() as f32;
        let r = ring.iter().map(|&v| p.distance(points[v])).sum::<f32>() / ring.len() as f32;
        if !r.is_finite() || r > 4. || (r < 0.002 && edges[index].len() > 1) {
            return None;
        }
        knots.push(Knot { p, r: r.max(0.004) });
        let Some(&next) = edges[index].iter().find(|&&j| j != from) else {
            break;
        };
        from = index;
        index = next;
    }
    if knots.len() != rings.len()
        || knots
            .windows(2)
            .any(|w| w[0].p.distance_squared(w[1].p) < 0.0001)
    {
        return None;
    }
    if knots[0].p.y > knots.last()?.p.y {
        knots.reverse();
        base_ring = index;
    }
    let root = knots[0];
    let tip = *knots.last()?;
    if tip.p.distance(root.p) < 0.7 * root.r.max(tip.r) {
        return None;
    }
    let flare = (root.p.y - low < root.r.max(0.22) || group.len() <= 20)
        && root.r > 0.045
        && (tip.p - root.p).normalize().y > 0.67;
    // Preserve the local ground plane at sloped roots. A perpendicular
    // section of a leaning trunk can otherwise leave daylight under it.
    let ring = &rings[base_ring];
    let first = points[ring[0]] - root.p;
    let foot_axis = ring
        .iter()
        .map(|&v| first.cross(points[v] - root.p))
        .max_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        .and_then(|n| n.try_normalize())
        .filter(|n| flare && n.y.abs() > 0.6)
        .map(|n| n * n.y.signum());
    let (lo, hi) = keys.iter().fold((root.p, root.p), |(a, b), &i| {
        (a.min(points[i]), b.max(points[i]))
    });
    Some(Shaft {
        knots,
        flare,
        foot_axis,
        lo,
        hi,
    })
}

impl Fit {
    fn new(mesh: &Mesh) -> Self {
        let mut points = vec![];
        let mut weld = HashMap::new();
        let mut faces = vec![];
        let mut low = f32::INFINITY;
        for tri in mesh.indices.chunks_exact(3) {
            let v = [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[i as usize]);
            let [a, b, c] = v.map(|v| Vec3::from(v.position));
            if (b - a).cross(c - a).length_squared() < 1e-15 {
                continue;
            }
            let xyz = v.map(|v| {
                let p = Vec3::from(v.position);
                low = low.min(p.y);
                *weld.entry(v.position.map(f32::to_bits)).or_insert_with(|| {
                    points.push(p);
                    points.len() - 1
                })
            });
            faces.push(Face {
                xyz,
                uv: v.map(|v| Vec2::from(v.uv)),
            });
        }
        let mut normals = vec![Vec3::ZERO; points.len()];
        let mut sets = Sets::new(faces.len());
        let mut owner = HashMap::new();
        for (i, f) in faces.iter().enumerate() {
            let [a, b, c] = f.xyz.map(|v| points[v]);
            let n = (b - a).cross(c - a).normalize_or_zero();
            for k in 0..3 {
                let (a, b) = (f.xyz[k], f.xyz[(k + 1) % 3]);
                normals[a] += n;
                if let Some(j) = owner.insert((a.min(b), a.max(b)), i) {
                    sets.join(i, j);
                }
            }
        }
        for n in &mut normals {
            *n = n.try_normalize().unwrap_or(Vec3::Y);
        }
        let mut components = Vec::<Vec<Face>>::new();
        let mut groups = vec![usize::MAX; faces.len()];
        for (i, f) in faces.into_iter().enumerate() {
            let root = sets.root(i);
            if groups[root] == usize::MAX {
                groups[root] = components.len();
                components.push(vec![]);
            }
            components[groups[root]].push(f);
        }
        let mut shafts = vec![];
        let mut skin = vec![];
        let atlas = mesh.environment.as_ref().unwrap().atlas.as_ref();
        let basal = matches!(atlas, "ORG_MAPLEBASS_A_LL" | "ORG_BIRCHBASE_B_LL");
        let irregular = basal
            || matches!(
                atlas,
                "ORG_MAPLEBARK_A_LL" | "ORG_BIRCHBARK_B_LL" | "ORG_CT_FALLENTRUNK_JG"
            );
        for group in components {
            if irregular {
                skin.extend(group);
            } else if let Some(shaft) = axis(&points, &group, low) {
                shafts.push(shaft);
            } else {
                // Non-tubular junctions on the giant maple and birch, and
                // the cut ends of fallen timber, retain the exact topology.
                skin.extend(group);
            }
        }
        let forest = matches!(
            atlas,
            "ORG_CEDAR_TRUNK_JG" | "ORG_REDWOOD_TRUNK" | "ORG_SPRUCE_TRUNK_JG"
        );
        let mut roots = vec![];
        if !mesh.name.ends_with(":m63") {
            for s in &shafts {
                if s.flare && s.knots[0].r > 0.22 {
                    roots.push(Roots {
                        base: s.knots[0],
                        next: s.knots[1],
                        up: s.foot_axis.unwrap_or(Vec3::Y),
                        lo: s.lo,
                        hi: s.hi,
                        forest,
                    });
                }
            }
        }
        if basal {
            if let Some(shaft) = axis(&points, &skin, low) {
                roots.push(Roots {
                    base: shaft.knots[0],
                    next: shaft.knots[1],
                    up: Vec3::Y,
                    lo: shaft.lo,
                    hi: shaft.hi,
                    forest: true,
                });
            }
        }
        Self {
            basal,
            roots,
            ground: basal.then_some(low),
            points,
            normals,
            shafts,
            skin,
        }
    }
}

#[derive(Default)]
struct Wood {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}
impl Wood {
    fn tag(&mut self, first: usize, plane: Option<(Vec3, Vec3)>) {
        for vertex in &mut self.vertices[first..] {
            vertex.color[3] = plane.map_or(13., |(base, up)| {
                1. + (Vec3::from(vertex.position) - base).dot(up).clamp(0., 12.)
            });
        }
    }
    fn push(&mut self, p: Vec3, n: Vec3, uv: Vec2, brightness: f32) {
        self.vertices.push(Vertex {
            position: p.to_array(),
            normal: n.to_array(),
            uv: uv.to_array(),
            color: [brightness, brightness * 0.984, brightness * 0.959, 1.],
        });
    }
}

impl Shaft {
    fn sides(&self, q: usize) -> usize {
        let r = self.knots[0].r;
        let max = if r < 0.12 {
            9
        } else if r < 0.3 {
            12
        } else if r < 0.65 {
            18
        } else {
            24
        };
        5 + (max - 5) * q / 8
    }
    fn steps(&self, i: usize, q: usize) -> usize {
        let d = self.knots[i].p.distance(self.knots[i + 1].p);
        let target = if i == 0 && self.flare {
            if self.knots[0].r > 0.36 {
                5
            } else {
                3
            }
        } else {
            (d * 0.57).ceil().clamp(1., 5.) as usize
        };
        1 + (target - 1) * q / 8
    }
    fn cost(&self, q: usize) -> usize {
        let count = 1
            + (0..self.knots.len() - 1)
                .map(|i| self.steps(i, q))
                .sum::<usize>();
        count * (self.sides(q) + 1) + 2
    }
    fn direction(&self, i: usize) -> Vec3 {
        if i == 0 {
            if let Some(n) = self.foot_axis {
                return n;
            }
        }
        let p = self.knots[i].p;
        let prev = self.knots[i.saturating_sub(1)].p;
        let next = self.knots[(i + 1).min(self.knots.len() - 1)].p;
        ((p - prev).normalize_or_zero() + (next - p).normalize_or_zero())
            .try_normalize()
            .unwrap_or(Vec3::Y)
    }

    fn grow(&self, wood: &mut Wood, q: usize) {
        let base = self.knots[0];
        let n = self.sides(q) as u32;
        let phase = (base.p.x * 1.785 + base.p.z * 2.61).sin() * 3.;
        let mut x = Vec3::new(phase.cos(), 0., phase.sin());
        let first = wood.vertices.len() as u32;
        let mut arc = 0.;
        let mut previous = base.p;
        // Integral repeats around a branch prevent a discontinuity at U=0.
        let wraps = (self.knots[1].r * TAU / TILE).round().max(1.);
        let flutes = (n / 2).clamp(2, 5) as f32;
        let detail = (n / 2 - 1).clamp(2, 9) as f32;
        for (i, w) in self.knots.windows(2).enumerate() {
            let (a, b) = (w[0], w[1]);
            let (start, end) = (self.direction(i), self.direction(i + 1));
            let length = a.p.distance(b.p);
            let slope = ((a.r - b.r) / length).clamp(-0.6, 0.6);
            let steps = self.steps(i, q);
            for j in usize::from(i != 0)..=steps {
                let t = j as f32 / steps as f32;
                let s = 1. - t;
                let bend = start * s - end * t;
                let p = a.p.lerp(b.p, t * t * (3. - 2. * t)) + bend * (s * t * length);
                let dir = start.lerp(end, t).try_normalize().unwrap_or(start);
                arc += previous.distance(p);
                previous = p;
                x = (x - dir * dir.dot(x))
                    .try_normalize()
                    .unwrap_or_else(|| dir.any_orthonormal_vector());
                let y = dir.cross(x);
                let r = a.r * s + b.r * t;
                let foot = if self.flare {
                    (1. - arc / (3.2 * base.r).clamp(0.35, 2.65))
                        .max(0.)
                        .powi(2)
                } else {
                    0.
                };
                let row = wood.vertices.len() as u32;
                for k in 0..=n {
                    let u = k as f32 / n as f32;
                    let theta = if k == n { 0. } else { u * TAU };
                    let (sin, cos) = theta.sin_cos();
                    let radial = x * cos + y * sin;
                    let turn = theta + 0.034 * (arc * 0.96 + phase).sin();
                    let (fold, df) = (turn * flutes + phase).sin_cos();
                    let (oval, d_oval) = (turn * 2. - phase * 1.12).sin_cos();
                    let (ridge, dr) =
                        (turn * detail + phase * 1.6 + (arc * 1.4).sin() * 0.18).sin_cos();
                    let flute = (0.5 + 0.5 * fold).powi(2);
                    let toe = (r * 0.30).min(0.14) * foot;
                    let offset =
                        r * (1. + 0.037 * oval + 0.035 * fold + 0.019 * ridge) + toe * flute;
                    let gradient = 0.074 * d_oval
                        + 0.035 * flutes * df
                        + 0.019 * detail * dr
                        + toe / r * (0.5 + 0.5 * fold) * flutes * df;
                    let normal = (radial + dir * slope - dir.cross(radial) * gradient).normalize();
                    let light = (0.94 + 0.077 * fold + 0.061 * ridge + 0.046 * normal.y)
                        * (1. - foot * 0.19);
                    // Half trunks are open toward the original skyline.
                    // Keep the new back surface within a small guard band.
                    let pos = p + radial * offset;
                    let clipped = pos.clamp(self.lo, self.hi);
                    let over = pos - clipped;
                    let shaped = clipped + over * 0.125 / (Vec3::splat(0.125) + over.abs());
                    wood.push(shaped, normal, Vec2::new(u * wraps, arc / TILE), light);
                    if row != first && k > 0 {
                        let d = row + k;
                        let a = d - n - 2;
                        wood.indices.extend([a, a + 1, d, a, d, d - 1]);
                    }
                }
            }
        }
        let last = wood.vertices.len() as u32 - n - 1;
        for (row, i, sign) in [(first, 0, -1.), (last, self.knots.len() - 1, 1.)] {
            let center = wood.vertices.len() as u32;
            wood.push(
                self.knots[i].p,
                self.direction(i) * sign,
                Vec2::new(0.5, if row == first { 0. } else { arc / TILE }),
                0.79,
            );
            for k in row..row + n {
                if row == first {
                    wood.indices.extend([center, k + 1, k]);
                } else {
                    wood.indices.extend([center, k, k + 1]);
                }
            }
        }
        wood.tag(
            first as usize,
            self.flare
                .then_some((base.p, self.foot_axis.unwrap_or(Vec3::Y))),
        );
    }
}

impl Fit {
    fn steps(q: usize) -> usize {
        1 + q / 2
    }
    fn cost(&self, q: usize) -> usize {
        let n = Self::steps(q);
        self.shafts.iter().map(|s| s.cost(q)).sum::<usize>()
            + self.roots.iter().map(|r| r.cost(q)).sum::<usize>()
            + self.skin.len() * (n + 1) * (n + 2) / 2
    }
    /// Sample the tangent planes of the welded surface. The displacement
    /// on each edge depends only on its two endpoints, even across UV seams.
    fn curve(&self, wood: &mut Wood, n: usize) {
        let mut length = 0.;
        let mut texels = 0.;
        for face in &self.skin {
            for i in 0..3 {
                let j = (i + 1) % 3;
                length += self.points[face.xyz[i]].distance(self.points[face.xyz[j]]);
                texels += face.uv[i].distance(face.uv[j]);
            }
        }
        let scale = (length / texels.max(0.001) / TILE).clamp(0.25, 6.);
        for face in &self.skin {
            let p = face.xyz.map(|v| self.points[v]);
            let normals = face.xyz.map(|v| self.normals[v]);
            let fallback = (p[1] - p[0])
                .cross(p[2] - p[0])
                .try_normalize()
                .unwrap_or(Vec3::Y);
            for row in 0..=n {
                let start = wood.vertices.len() as u32;
                for column in 0..=n - row {
                    let weight = [n - row - column, column, row].map(|x| x as f32 / n as f32);
                    let origin = p[0] * weight[0] + p[1] * weight[1] + p[2] * weight[2];
                    let mut offset = Vec3::ZERO;
                    let mut normal = Vec3::ZERO;
                    let mut uv = Vec2::ZERO;
                    for i in 0..3 {
                        let delta = p[i] - origin;
                        offset += normals[i] * (delta.dot(normals[i]) * weight[i]);
                        normal += normals[i] * weight[i];
                        uv += face.uv[i] * weight[i];
                    }
                    let direction = normal.try_normalize().unwrap_or(fallback);
                    let groove = (origin.x * 6.7 + origin.z * 4.3 + 0.56 * origin.y.sin()).sin();
                    let toe = if self.basal {
                        0.064 * uv.y.clamp(0., 1.).powi(2) * (1. + groove)
                    } else {
                        0.
                    };
                    let relief = offset * 0.70 + direction * (0.008 * groove + toe);
                    let point = origin + relief.clamp_length_max(0.125);
                    wood.push(
                        point,
                        direction,
                        Vec2::new(uv.x, -uv.y) * scale,
                        0.96 + 0.08 * groove + 0.058 * direction.y,
                    );
                    if row > 0 {
                        let a = start + column as u32;
                        let b = a - (n - row + 2) as u32;
                        wood.indices.extend([b, b + 1, a]);
                        if column > 0 {
                            wood.indices.extend([b, a, a - 1]);
                        }
                    }
                }
            }
        }
    }
    fn mesh(&self, q: usize) -> Wood {
        let mut wood = Wood::default();
        wood.vertices.reserve(self.cost(q));
        wood.indices.reserve(self.cost(q) * 5);
        for shaft in &self.shafts {
            shaft.grow(&mut wood, q);
        }
        let first = wood.vertices.len();
        self.curve(&mut wood, Self::steps(q));
        wood.tag(first, self.ground.map(|y| (Vec3::Y * y, Vec3::Y)));
        for root in &self.roots {
            root.grow(&mut wood, q);
        }
        wood
    }
}

pub(super) fn rebuild(scene: &mut Scene) {
    let mut plans: Vec<_> = scene
        .meshes
        .iter()
        .enumerate()
        .filter(|(_, m)| eligible(m) && !m.name.contains(":RESCULPT:") && !m.indices.is_empty())
        .map(|(i, m)| (i, Fit::new(m)))
        .collect();
    if plans.is_empty() {
        return;
    }
    // The large maple and birch have separate root and trunk materials.
    // Both sides of the joint must use the same tangent planes.
    if plans.iter().any(|(_, p)| p.basal) {
        let mut collars = HashMap::new();
        let mut heights = HashMap::new();
        for (i, plan) in &plans {
            if !plan.basal {
                continue;
            }
            let src = scene.meshes[*i].environment.as_ref().unwrap();
            heights.insert((src.scene, src.placement), plan.ground);
            for (p, n) in plan.points.iter().zip(&plan.normals) {
                collars.insert(
                    (src.scene, src.placement, p.to_array().map(f32::to_bits)),
                    *n,
                );
            }
        }
        for (i, plan) in &mut plans {
            if plan.skin.is_empty() || plan.basal {
                continue;
            }
            let src = scene.meshes[*i].environment.as_ref().unwrap();
            plan.ground = heights.get(&(src.scene, src.placement)).copied().flatten();
            for (p, n) in plan.points.iter().zip(&mut plan.normals) {
                let key = (src.scene, src.placement, p.to_array().map(f32::to_bits));
                if let Some(base) = collars.get_mut(&key) {
                    *base = (*base + *n).try_normalize().unwrap_or(*n);
                    *n = *base;
                }
            }
        }
        for (i, plan) in &mut plans {
            if !plan.basal {
                continue;
            }
            let src = scene.meshes[*i].environment.as_ref().unwrap();
            for (p, n) in plan.points.iter().zip(&mut plan.normals) {
                *n = collars[&(src.scene, src.placement, p.to_array().map(f32::to_bits))];
            }
        }
    }
    // All stems in the sector receive the same quality, regardless of draw
    // order. Fitting never touches collision, mesh indices or prop ownership.
    let quality = (0..=8)
        .rev()
        .find(|&q| plans.iter().map(|(_, p)| p.cost(q)).sum::<usize>() <= BUDGET);
    let Some(q) = quality else {
        return;
    };
    for (i, plan) in plans {
        let mesh = &mut scene.meshes[i];
        let Some((split, _)) = mesh.name.match_indices(':').nth(2) else {
            continue;
        };
        let wood = plan.mesh(q);
        if wood.indices.is_empty() {
            continue;
        }
        mesh.vertices = wood.vertices;
        mesh.indices = wood.indices;
        mesh.name.insert_str(split, ":RESCULPT");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EnvironmentAlpha, EnvironmentSource, Texture};
    use std::sync::Arc;

    // Position seams and triangle-local duplicate vertices are both present
    // in the installed meshes. Give the synthetic stem the same topology.
    fn source() -> Mesh {
        let mut vertices = vec![];
        for h in 0..2 {
            for i in 0..5 {
                for (row, col) in [
                    (h, i),
                    (h, i + 1),
                    (h + 1, i + 1),
                    (h, i),
                    (h + 1, i + 1),
                    (h + 1, i),
                ] {
                    let t = row as f32 * 0.5;
                    let (s, c) = (TAU * ((col % 5) as f32 / 5.)).sin_cos();
                    let r = 0.53 - 0.39 * t;
                    vertices.push(Vertex {
                        position: [0.6 * t + r * c, 10. * t, -r * s],
                        normal: [c, 0., -s],
                        uv: [col as f32 / 5., 1. - t],
                        color: [1.; 4],
                    });
                }
            }
        }
        Mesh {
            name: "101:6:XO_CT_CAMPUSSMACKTREE:Trunk:m63".into(),
            environment: Some(EnvironmentSource {
                catalog_id: "trunk".into(),
                disk: 141,
                scene: 101,
                placement: 6,
                solid: 16,
                draw: 0,
                atlas: "ORG_CT_FALLTREE2_TRUNK".into(),
                texture_key: 19,
                fingerprint: [4; 32],
                alpha: EnvironmentAlpha::Opaque,
                local_to_world: glam::Mat4::IDENTITY,
                model_lods: None,
                model_bounds: None,
            }),
            texture: Texture {
                width: 1,
                height: 1,
                rgba: Arc::from([255; 4]),
            },
            indices: (0..vertices.len() as u32).collect(),
            vertices,
            tint: [1.; 4],
            transparent: false,
        }
    }
    #[test]
    fn rounded_stem_keeps_tips_seams_pose_and_original_draw_slot() {
        let original = source();
        let mut scene = Scene {
            meshes: vec![original.clone()],
        };
        let fit = Fit::new(&original);
        assert_eq!(fit.shafts.len(), 1);
        let s = &fit.shafts[0];
        assert_eq!(s.knots.len(), 3);
        assert!(s.flare);
        rebuild(&mut scene);
        let m = &scene.meshes[0];
        assert_eq!(m.name, "101:6:XO_CT_CAMPUSSMACKTREE:RESCULPT:Trunk:m63");
        assert_eq!(m.environment.as_ref().unwrap().fingerprint, [4; 32]);
        assert!(Arc::ptr_eq(&original.texture.rgba, &m.texture.rgba));
        assert_eq!(m.vertices.len(), fit.cost(8));
        let sides = s.sides(8);
        assert!(sides >= 16);
        for ring in m.vertices[..m.vertices.len() - 2].chunks_exact(sides + 1) {
            assert_eq!(ring[0].position, ring[sides].position);
            assert_eq!(ring[0].normal, ring[sides].normal);
            assert_eq!(ring[sides].uv[0].fract(), 0.);
            assert_eq!(ring[0].uv[1], ring[sides].uv[1]);
        }
        assert!(m
            .vertices
            .iter()
            .all(|v| Vec3::from(v.normal).is_normalized()));
        assert!(
            Vec3::from(m.vertices.last().unwrap().position).distance(Vec3::new(0.6, 10., 0.))
                < 0.0001
        );
        let size = m.indices.len();
        rebuild(&mut scene);
        assert_eq!(scene.meshes[0].indices.len(), size);
    }
    #[test]
    fn packed_separate_stems_never_connect_across_the_road() {
        let mut mesh = source();
        let mut other = mesh.vertices.clone();
        for v in &mut other {
            v.position[0] += 20.;
        }
        mesh.vertices.extend(other);
        mesh.indices = (0..mesh.vertices.len() as u32).collect();
        let fit = Fit::new(&mesh);
        assert_eq!(fit.shafts.len(), 2);
        let mut scene = Scene {
            meshes: vec![mesh; 200],
        };
        rebuild(&mut scene);
        assert!(scene.meshes.iter().map(|m| m.vertices.len()).sum::<usize>() <= BUDGET);
        for m in &scene.meshes {
            assert!(m.name.contains(":RESCULPT:"));
            for t in m.indices.chunks_exact(3) {
                let x = t.iter().map(|&i| m.vertices[i as usize].position[0]);
                assert!(x.clone().all(|a| a < 1.) || x.clone().all(|a| a > 19.));
            }
        }
    }
    #[test]
    fn rooted_stems_have_submerged_toes_and_height_in_alpha() {
        let mut m = source();
        m.name = "101:6:XT_CT_FALLTREES_1B_JG_00:Trunk".into();
        let fit = Fit::new(&m);
        let wood = fit.mesh(8);
        assert_eq!(wood.vertices.len(), fit.cost(8));
        let shaft = &fit.shafts[0];
        let toes = &wood.vertices[shaft.cost(8)..];
        assert!(toes.iter().any(|v| v.position[1] < -0.05));
        for v in toes {
            let p = Vec3::from(v.position);
            assert!((p - p.clamp(shaft.lo, shaft.hi)).abs().max_element() <= 0.2);
        }
        for v in &wood.vertices {
            assert!((v.color[3] - (1. + v.position[1].clamp(0., 12.))).abs() < 0.0001);
        }
    }
    #[test]
    fn split_maple_uses_one_ground_height() {
        let mut upper = source();
        let mut lower = source();
        upper.environment.as_mut().unwrap().atlas = "ORG_MAPLEBARK_A_LL".into();
        lower.environment.as_mut().unwrap().atlas = "ORG_MAPLEBASS_A_LL".into();
        for v in &mut upper.vertices {
            v.position[1] += 10.;
        }
        let mut scene = Scene {
            meshes: vec![upper, lower],
        };
        rebuild(&mut scene);
        for m in scene.meshes {
            for v in m.vertices {
                assert!((v.color[3] - (1. + v.position[1].clamp(0., 12.))).abs() < 0.0001);
            }
        }
    }
    #[test]
    fn fork_skin_stays_finite_and_nonwood_is_untouched() {
        let mut m = source();
        m.environment.as_mut().unwrap().atlas = "ORG_BIRCHBARK_B_LL".into();
        let fit = Fit::new(&m);
        assert!(fit.shafts.is_empty());
        let mut other = source();
        other.environment.as_mut().unwrap().atlas = "ORG_CT_POPLARFLORA".into();
        let mut scene = Scene {
            meshes: vec![other, m],
        };
        rebuild(&mut scene);
        assert!(!scene.meshes[0].name.contains(":RESCULPT:"));
        let fork = &scene.meshes[1];
        assert!(fork.vertices.iter().all(|v| v.color[3] == 13.));
        assert!(fork
            .vertices
            .iter()
            .all(|v| Vec3::from(v.normal).is_normalized()));
        assert!(fork
            .indices
            .iter()
            .all(|&i| (i as usize) < fork.vertices.len()));
        assert_eq!(fork.indices.len(), 20 * 25 * 3);
    }
}
