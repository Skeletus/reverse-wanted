//! Recover thickness on the remaining irregular building skins. A pitched
//! roof, a masonry stack and a waterfront balcony often have no rectangular
//! bays at all. Follow actual boundary edges, including stepped outlines.
use super::{Mesh, Scene, Texture, Vertex};
use glam::Vec3;
use std::collections::BTreeMap;

type Id = (u32, usize);
type Point = [i32; 3];

#[derive(Default)]
struct Part {
    draws: Vec<(usize, usize)>,
    stack: bool,
    skylight: bool,
    repaired: bool,
}

#[derive(Default)]
pub(super) struct Pending(BTreeMap<Id, Part>);

impl Pending {
    pub fn collect(scene: &Scene) -> Self {
        let mut work = Self::default();
        for (i, m) in scene.meshes.iter().enumerate() {
            let Some(src) = m.environment.as_ref() else {
                continue;
            };
            let name = m.name.split(':').nth(2).unwrap_or("");
            if !name.starts_with("XB_")
                || m.name.ends_with(":m63")
                || m.name.ends_with(":breaker")
                || src.model_lods.is_some()
                || (name.contains("BRIDGE") && !name.starts_with("XB_DRAWBRIDGESHACK"))
                || [
                    "TUNNEL", "OVERPASS", "GATE", "TRELLIS", "SIGN", "SCAFFOLD", "FENCE", "CRANE",
                    "WALKWAY", "INTERIOR", "SUPPORT", "RAMP", "AWNING",
                ]
                .iter()
                .any(|s| name.contains(s))
            {
                continue;
            }
            let part = work.0.entry((src.scene, src.placement)).or_default();
            part.draws.push((i, m.vertices.len()));
            part.skylight = name.contains("ATRIUMGLASS") || name.contains("SKYLIGHT");
            part.stack = name.contains("CHIM")
                || name.contains("SILO")
                || name.contains("TANK")
                || name.contains("CYL");
        }
        work
    }
    pub fn rebuild(mut self, scene: &mut Scene) {
        for m in &scene.meshes {
            if let Some(key) = m
                .name
                .strip_suffix(":ROOFSHELL")
                .and_then(|s| s.split_once(':'))
                .and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))
            {
                if let Some(part) = self.0.get_mut(&key) {
                    part.repaired = true;
                }
            }
        }
        let mut left = 8192;
        // Reserve a share for every open shell on dense waterfront blocks.
        // Unused vertices flow through to the following buildings.
        self.0.retain(|_, part| {
            !part.repaired
                && part
                    .draws
                    .iter()
                    .all(|&(i, n)| scene.meshes[i].vertices.len() <= n)
        });
        let mut count = self.0.len();
        for ((owner, id), part) in self.0 {
            if left < 24 {
                break;
            }
            let budget = (left / count).clamp(24, 768);
            count -= 1;
            let mut edges = Edges::default();
            for (i, _) in part.draws {
                let m = &scene.meshes[i];
                let src = m.environment.as_ref().unwrap();
                if m.transparent || src.atlas.contains("AWNING") || src.atlas.contains("SIGN") {
                    continue;
                }
                let roof =
                    part.skylight || src.atlas.contains("ROOF") || src.atlas.contains("SHINGLE");
                for tri in m.indices.chunks_exact(3) {
                    edges.triangle(
                        [0, 1, 2].map(|j| Vec3::from(m.vertices[tri[j] as usize].position)),
                        roof,
                    );
                }
            }
            let mut out = Mesh {
                name: format!("{owner}:{id}:EAVESHELL"),
                environment: None,
                texture: Texture {
                    width: 1,
                    height: 1,
                    rgba: [255; 4].into(),
                },
                tint: [1.; 4],
                transparent: false,
                vertices: vec![],
                indices: vec![],
            };
            edges.fit(&mut out, part.stack, budget);
            if !out.indices.is_empty() {
                left -= out.vertices.len();
                scene.meshes.push(out);
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Edge {
    a: Vec3,
    b: Vec3,
    out: Vec3,
    roof: bool,
}

struct Edges {
    // Opposite triangles cancel at UV splits. Keep roof and wall edges
    // separate so an intact soffit seam still gets one folded flashing.
    spans: BTreeMap<(Point, Point, bool), Option<Edge>>,
    lo: f32,
    hi: f32,
}
impl Default for Edges {
    fn default() -> Self {
        Self {
            spans: BTreeMap::new(),
            lo: f32::INFINITY,
            hi: f32::NEG_INFINITY,
        }
    }
}
fn point(v: Vec3) -> Point {
    (v * 100.).round().as_ivec3().to_array()
}

impl Edges {
    fn triangle(&mut self, t: [Vec3; 3], roof: bool) {
        let Some(n) = (t[1] - t[0]).cross(t[2] - t[0]).try_normalize() else {
            return;
        };
        let roof = roof && n.y.abs() > 0.24;
        if !roof && n.y.abs() > 0.21 {
            return;
        }
        for i in 0..3 {
            let (a, b, c) = (t[i], t[(i + 1) % 3], t[(i + 2) % 3]);
            self.lo = self.lo.min(a.y);
            self.hi = self.hi.max(a.y);
            let dxz = (b - a) * Vec3::new(1., 0., 1.);
            let w = dxz.length();
            if !(0.08..=96.).contains(&w) || (a.y - b.y).abs() > w * 1.75 {
                continue;
            }
            let mut out = Vec3::Y.cross(dxz / w);
            if roof && out.dot(c - a) > 0. {
                out = -out;
            }
            let p = point(a);
            let q = point(b);
            let candidate = roof || c.y < a.y.min(b.y) - 0.08;
            self.spans
                .entry((p.min(q), p.max(q), roof))
                .and_modify(|v| *v = None)
                .or_insert_with(|| candidate.then_some(Edge { a, b, out, roof }));
        }
    }

    fn fit(&self, m: &mut Mesh, stack: bool, limit: usize) {
        let threshold = self.lo + (self.hi - self.lo) * if stack { 0.84 } else { 0.44 };
        let mut rims: Vec<_> = self
            .spans
            .iter()
            .filter_map(|(&(p, q, _), edge)| {
                let e = (*edge)?;
                if !e.roof
                    && (e.a.y.max(e.b.y) < threshold
                        || self.spans.get(&(p, q, true)).is_some_and(Option::is_some))
                {
                    return None;
                }
                Some(e)
            })
            .collect();
        rims.sort_by(|a, b| {
            b.roof
                .cmp(&a.roof)
                .then_with(|| (b.a.y + b.b.y).total_cmp(&(a.a.y + a.b.y)))
        });
        for e in rims {
            if m.vertices.len() + 24 > limit {
                break;
            }
            // Six-sided return, shadow joint under a projected rolled lip.
            let profile = if stack {
                [
                    (-0.11, -0.34),
                    (0.07, -0.34),
                    (0.07, -0.18),
                    (0.16, -0.14),
                    (0.16, 0.10),
                    (-0.11, 0.10),
                ]
            } else if e.roof {
                [
                    (-0.23, -0.16),
                    (0.07, -0.16),
                    (0.07, -0.075),
                    (0.12, -0.064),
                    (0.12, 0.018),
                    (-0.02, 0.018),
                ]
            } else {
                [
                    (-0.08, -0.23),
                    (0.07, -0.23),
                    (0.07, -0.11),
                    (0.14, -0.09),
                    (0.14, 0.043),
                    (-0.08, 0.043),
                ]
            };
            let top = if stack {
                Vec3::new(0.14, 0.107, 0.08)
            } else {
                Vec3::new(0.166, 0.17, 0.175)
            };
            // Scale down to ferrules on short railing posts and narrow piers.
            let scale = (e.a.distance(e.b) * 1.25).min(1.);
            let offset = |i: usize| (e.out * profile[i].0 + Vec3::Y * profile[i].1) * scale;
            for (i, tint) in [0.39, 0.62, 0.26, 0.88, 1.15, 0.55].into_iter().enumerate() {
                let p = offset(i);
                let q = offset((i + 1) % 6);
                let normal = (e.b - e.a).cross(q - p).normalize();
                let base = m.vertices.len() as u32;
                for v in [e.a + p, e.b + p, e.b + q, e.a + q] {
                    let wear = 0.93 + 0.07 * (v.x * 1.61 + v.z * 2.12).sin();
                    m.vertices.push(Vertex {
                        position: v.into(),
                        normal: normal.into(),
                        uv: [0.5; 2],
                        color: (top * tint * wear).extend(1.).into(),
                    });
                }
                m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| i + base));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pitched_gable_ignores_the_diagonal_even_across_a_uv_seam() {
        let [a, b, c, d] = [
            Vec3::ZERO,
            Vec3::X * 8.,
            Vec3::new(8., 2., 4.),
            Vec3::new(0., 2., 4.),
        ];
        let mut edges = Edges::default();
        edges.triangle([a, b, c], true);
        edges.triangle([a + Vec3::X * 0.0001, c, d], true);
        assert_eq!(edges.spans.values().flatten().count(), 4);
    }
}
