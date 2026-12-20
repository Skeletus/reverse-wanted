//! Fitted secondary cladding on building materials left flat by the main
//! shell pass. Reuse the original draw, light colours, alpha, UVs and pose.
//! Never cross a coplanar exporter diagonal with a decorative edge.
use super::{EnvironmentAlpha, Mesh, Scene, Vertex};
use glam::{Vec2, Vec3};
use std::collections::HashMap;
mod courses;
#[cfg(test)]
mod tests;

// 48 bytes/vertex plus at most 18 bytes of indices, including end faces.
const SECTOR: usize = 14_336;
const DRAW: usize = 768;

pub(super) fn eligible(m: &Mesh) -> bool {
    let Some(src) = &m.environment else {
        return false;
    };
    if src.model_lods.is_some() || m.transparent || m.indices.len() < 3 {
        return false;
    }
    let solid = m.name.split(':').nth(2).unwrap_or_default();
    let atlas = src.atlas.as_ref();
    if solid.starts_with("XB_") {
        return !matches!(
            crate::environment_treatment(m),
            "sign" | "grass" | "replacement-model"
        );
    }
    if !atlas.starts_with("ARC_") || (!solid.starts_with("TRN_") && !solid.starts_with("XW_")) {
        return false;
    }
    let contains = |s: &str, words: &[&str]| words.iter().any(|k| s.contains(k));
    if contains(
        solid,
        &[
            "BRIDGE",
            "TUNNEL",
            "RAMP",
            "OVERPASS",
            "BARRIER",
            "GUARDRAIL",
            "FENCE",
        ],
    ) || contains(atlas, &["CHAIN", "FENCE", "TUNNEL", "OVERPASS", "BARRIER"])
    {
        return false;
    }
    if solid.starts_with("XW_") {
        return contains(solid, &["WALL", "BRICK"])
            && contains(atlas, &["BRICK", "HERITAGE", "WALL"]);
    }
    contains(
        atlas,
        &[
            "WALL", "BRICK", "MB_GLASS", "HERITAGE", "BLDING", "BLDTOP", "BLDBTOP",
        ],
    ) && m.indices.chunks_exact(3).any(|t| {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(m.vertices[i as usize].position));
        let n = (b - a).cross(c - a);
        n.length_squared() > 1e-8 && n.y.abs() <= n.length() * 0.12
    })
}

pub(super) struct Original(Vec<(usize, usize, usize)>);

impl Original {
    pub(super) fn collect(scene: &Scene) -> Self {
        Self(
            scene
                .meshes
                .iter()
                .enumerate()
                .filter(|(_, m)| eligible(m))
                .map(|(i, m)| (i, m.vertices.len(), m.indices.len()))
                .collect(),
        )
    }

    pub(super) fn rebuild(mut self, scene: &mut Scene) {
        // The shell, awning and fitting passes append to their owner draws
        // or append separate meshes. Leave all re-profiled skins intact.
        self.0.retain(|&(i, v, t)| {
            let m = &scene.meshes[i];
            (m.vertices.len(), m.indices.len()) == (v, t)
        });
        let mut remaining = SECTOR;
        let mut waiting = self.0.len();
        for (i, before, _) in self.0 {
            let m = &mut scene.meshes[i];
            let budget = (remaining / waiting).min(DRAW);
            waiting -= 1;
            fit(m, budget);
            remaining -= m.vertices.len() - before;
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Glass,
    Hem,
    Roof,
    Masonry,
    Timber,
    Metal,
    Step,
    Plaster,
}

fn finish(m: &Mesh) -> Style {
    let src = m.environment.as_ref().unwrap();
    let a = src.atlas.as_ref();
    if a.contains("STAIRS") {
        return Style::Step;
    }
    if src.alpha == EnvironmentAlpha::Glazing {
        return Style::Glass;
    }
    if a.contains("ROOF") || a.contains("SHINGLE") {
        return Style::Roof;
    }
    match crate::environment_treatment(m) {
        "brick" | "stone" | "concrete" => Style::Masonry,
        "metal" | "siding" => Style::Metal,
        "wood" => Style::Timber,
        "awning" => Style::Hem,
        "roof" => Style::Roof,
        _ => Style::Plaster,
    }
}

type Key = [i32; 3];
fn key(p: Vec3) -> Key {
    (p * 256.).round().as_ivec3().to_array()
}

#[derive(Clone, Copy)]
struct Edge {
    index: [u32; 3],
    normal: Vec3,
    inward: Vec3,
    length: f32,
    altitude: f32,
    exposed: bool,
}

fn outline(m: &Mesh, street: bool) -> Vec<Edge> {
    let mut spans: HashMap<[Key; 2], usize> = HashMap::new();
    let mut edges: Vec<Edge> = vec![];
    for tri in m.indices.chunks_exact(3) {
        let ids = [tri[0], tri[1], tri[2]];
        let p = ids.map(|i| Vec3::from(m.vertices[i as usize].position));
        let Some(face) = (p[1] - p[0]).cross(p[2] - p[0]).try_normalize() else {
            continue;
        };
        // A district material can also cover the deck or sidewalk. Only
        // vertical wall faces qualify on these shared terrain submissions.
        if street && face.y.abs() > 0.12 {
            continue;
        }
        let n: Vec3 = ids
            .iter()
            .map(|&i| Vec3::from(m.vertices[i as usize].normal))
            .sum();
        let normal = if face.dot(n) < 0. { -face } else { face };
        for j in 0..3 {
            let [a, b, c] = [j, (j + 1) % 3, (j + 2) % 3];
            let len = p[a].distance(p[b]);
            if !(0.08..=195.).contains(&len) {
                continue;
            }
            let inward = face.cross((p[b] - p[a]) / len);
            let altitude = inward.dot(p[c] - p[a]);
            let mut pair = [key(p[a]), key(p[b])];
            pair.sort_unstable();
            if let Some(&i) = spans.get(&pair) {
                // Cancel internal splits even across duplicate vertices or
                // discontinuous UVs. Keep hard folds on the two real faces.
                if edges[i].normal.dot(normal).abs() > 0.953 {
                    // A back-to-back sheet has a repeated edge, but both
                    // triangles run into the same side of that edge. Its
                    // perimeter should survive; only opposite interiors
                    // form a joint within a face.
                    if edges[i].inward.dot(inward) < 0. {
                        edges[i].exposed = false;
                    }
                    continue;
                }
            } else {
                spans.insert(pair, edges.len());
            }
            edges.push(Edge {
                index: [ids[a], ids[b], ids[c]],
                normal,
                inward,
                length: len,
                altitude,
                exposed: true,
            });
        }
    }
    edges.retain(|e| e.exposed && e.altitude > 0.020);
    edges
}

// Cross section from the painted outline towards the centre of the face.
// (distance across, projection, local occlusion). Sink both shoulders into
// the substrate, leaving no second layer sitting on the source plane.
type Section = &'static [(f32, f32, f32)];
const ROLL: Section = &[
    (0., 0., 0.74),
    (0.18, 0.86, 0.97),
    (0.53, 1., 1.08),
    (1., 0., 0.77),
];
const FLASHING: Section = &[
    (0., 0., 0.73),
    (0.09, 0.92, 1.02),
    (0.31, 1., 1.09),
    (0.5, 0.31, 0.70),
    (0.85, 0.24, 0.89),
    (1., 0., 0.87),
];
const COPING: Section = &[
    (0., 0., 0.80),
    (0.14, 1., 1.06),
    (0.52, 1., 0.97),
    (0.59, 0.46, 0.68),
    (0.84, 0.45, 0.85),
    (1., 0., 0.79),
];
const REBATE: Section = &[
    (0., 0., 0.76),
    (0.12, 0.51, 0.91),
    (0.52, 0.60, 0.95),
    (0.64, 1., 1.09),
    (0.82, 1., 0.99),
    (1., 0., 0.68),
];

impl Style {
    fn profile(self, edge: &Edge) -> (Section, f32, f32) {
        let side = edge.inward.y.abs() < 0.34;
        if edge.altitude < 0.08 {
            // The thin front returns of the beach-gate posts are only
            // 22–32 mm across. A full-width coping would obscure the paint.
            return (ROLL, edge.altitude * 0.33, edge.altitude * 0.25);
        }
        let (section, width, depth) = match self {
            Self::Glass => (REBATE, 0.078, 0.048),
            Self::Hem => (ROLL, 0.046, 0.016),
            Self::Timber => (REBATE, 0.112, 0.046),
            Self::Roof => (FLASHING, 0.18, 0.061),
            Self::Metal => (FLASHING, 0.081, 0.044),
            Self::Step => (ROLL, 0.056, 0.027),
            Self::Masonry if !side => (COPING, 0.235, 0.104),
            Self::Masonry => (ROLL, 0.154, 0.045),
            Self::Plaster if !side => (COPING, 0.156, 0.073),
            Self::Plaster => (REBATE, 0.095, 0.047),
        };
        let scale = (edge.altitude.min(edge.length) * 0.32 / width).min(1.);
        (section, width * scale, depth * scale)
    }
}

fn fit(m: &mut Mesh, budget: usize) {
    let style = finish(m);
    let street = !m
        .name
        .split(':')
        .nth(2)
        .is_some_and(|s| s.starts_with("XB_"));
    let edges = outline(m, street);
    if edges.is_empty() {
        jambs(m, budget);
        return;
    }
    let mut joints: HashMap<Key, Vec<usize>> = HashMap::new();
    for (i, e) in edges.iter().enumerate() {
        for &v in &e.index[..2] {
            joints
                .entry(key(m.vertices[v as usize].position.into()))
                .or_default()
                .push(i);
        }
    }
    let mut order: Vec<_> = (0..edges.len()).collect();
    let score = |i: usize| {
        let e = edges[i];
        // Prefer continuous runs and top ledges over isolated short returns.
        e.length * (1. - 0.32 * e.inward.y) * e.altitude.min(0.35)
    };
    order.sort_by(|&a, &b| score(b).total_cmp(&score(a)));
    let limit = m.vertices.len() + budget;
    if budget >= 64 {
        courses::build(m, style, &edges, &joints, budget / 2);
    }
    for i in order {
        let e = edges[i];
        let (mut section, width, depth) = style.profile(&e);
        if m.vertices.len() + section.len() * 2 > limit {
            section = ROLL;
        }
        if m.vertices.len() + section.len() * 2 > limit {
            break;
        }
        if depth < 0.004 {
            continue;
        }
        let [a, b, c] = e.index.map(|i| m.vertices[i as usize]);
        let p = Vec3::from(a.position);
        let t = (Vec3::from(b.position) - p) / e.length;
        // Along each exposed contour mitre the profile to the neighbouring
        // return. Collinear segments meet on the same perpendicular plane.
        let offsets = [a, b].map(|v| {
            let pos = Vec3::from(v.position);
            let mut shift = 0.;
            for &other in &joints[&key(pos)] {
                let r = edges[other];
                if i == other || r.normal.dot(e.normal) < 0.997 {
                    continue;
                }
                let dot = t.dot(r.inward);
                if dot.abs() < 0.35 {
                    continue;
                }
                let (_, other_width, _) = style.profile(&r);
                shift = (other_width - width * e.inward.dot(r.inward)) / dot;
                break;
            }
            shift.clamp(-width.min(e.length * 0.4), width.min(e.length * 0.4))
        });
        let du = (Vec2::from(b.uv) - Vec2::from(a.uv)) / e.length;
        let dv = (Vec2::from(c.uv) - Vec2::from(a.uv) - du * t.dot(Vec3::from(c.position) - p))
            / e.altitude;
        Sweep {
            ends: [a, b],
            normal: e.normal,
            inward: e.inward,
            width,
            depth,
            section,
            travel: offsets.map(|shift| t * shift + e.inward * width),
            texel: offsets.map(|shift| du * shift + dv * width),
        }
        .write(m);
    }
}

struct Sweep {
    ends: [Vertex; 2],
    normal: Vec3,
    inward: Vec3,
    width: f32,
    depth: f32,
    section: Section,
    travel: [Vec3; 2],
    texel: [Vec2; 2],
}
impl Sweep {
    fn write(self, m: &mut Mesh) {
        let Self {
            ends,
            normal: outward,
            inward,
            width,
            depth,
            section,
            travel,
            texel,
        } = self;
        let start = m.vertices.len() as u32;
        for (j, &(s, d, shade)) in section.iter().enumerate() {
            let (u0, h0, _) = section[j.saturating_sub(1)];
            let (u1, h1, _) = section[(j + 1).min(section.len() - 1)];
            let normal = (outward * ((u1 - u0) * width) - inward * ((h1 - h0) * depth)).normalize();
            for (k, v) in ends.iter().enumerate() {
                let uv = Vec2::from(v.uv) + texel[k] * s;
                let pos = Vec3::from(v.position) + travel[k] * s + outward * (d * depth - 0.002);
                let mut color = v.color;
                for component in &mut color[..3] {
                    *component *= shade;
                }
                m.vertices.push(Vertex {
                    position: pos.to_array(),
                    normal: normal.to_array(),
                    uv: uv.to_array(),
                    color,
                });
            }
            if j == 0 {
                continue;
            }
            let l = start + 2 * (j - 1) as u32;
            m.indices.extend([l, l + 1, l + 2, l + 2, l + 1, l + 3]);
            if j > 1 {
                m.indices.extend([start, l, l + 2, start + 1, l + 3, l + 1]);
            }
        }
    }
}

/// The two high-rise entrance draws are exported as collinear vertical
/// triangles. Recover each collapsed jamb independently, using its actual
/// endpoints and outward normal. Never bridge the separate entrances.
fn jambs(m: &mut Mesh, budget: usize) {
    if !m.name.contains(":XB_CONDOHGHA04_")
        || m.environment.as_ref().unwrap().atlas.as_ref() != "ARC_HOSPITAL_DOORS"
    {
        return;
    }
    let mut axes = std::collections::BTreeMap::<_, [Vertex; 2]>::new();
    for &id in &m.indices {
        let v = m.vertices[id as usize];
        let [x, _, z] = key(v.position.into());
        let pair = axes.entry((x, z)).or_insert([v; 2]);
        if v.position[1] < pair[0].position[1] {
            pair[0] = v;
        }
        if v.position[1] > pair[1].position[1] {
            pair[1] = v;
        }
    }
    if axes.len() * 8 > budget {
        return;
    }
    for mut ends in axes.into_values() {
        if !(1.8..=8.).contains(&(ends[1].position[1] - ends[0].position[1])) {
            continue;
        }
        let Some(normal) = Vec3::from(ends[0].normal).try_normalize() else {
            continue;
        };
        let Some(inward) = normal.cross(Vec3::Y).try_normalize() else {
            continue;
        };
        for v in &mut ends {
            v.position = (Vec3::from(v.position) - inward * 0.027).to_array();
        }
        Sweep {
            ends,
            normal,
            inward,
            width: 0.054,
            depth: 0.029,
            section: ROLL,
            travel: [inward * 0.054; 2],
            texel: [Vec2::ZERO; 2],
        }
        .write(m);
    }
}
