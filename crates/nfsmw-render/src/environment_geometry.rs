//! Near-field architectural and street details. Use the original placement's
//! indexed faces, before they are merged into rendering tiles. These additions
//! have no collision, picking, light-source or movable-prop identity.
use super::{EnvironmentAlpha, Mesh, Scene, Texture, Vertex};
use glam::{Vec2, Vec3};
use std::{collections::HashMap, sync::Arc};

#[path = "environment_geometry/buildings.rs"]
mod buildings;
#[path = "environment_geometry/crowns.rs"]
mod crowns;

// At most 768 KiB of vertices and 384 KiB of indices per source sector.
// A large office wall must not consume the entire street's budget.
const SECTOR: usize = 16_384;
const DRAW: usize = 2_560;

#[derive(Clone, Copy)]
struct Pane {
    lo: Vec2,
    hi: Vec2,
}

/// Recover actual pane boundaries, including individual sashes on mixed
/// brick/glass sheets. Avoid guessing windows from dark paint or signage.
fn panes(t: &Texture, atlas: &str) -> Vec<Pane> {
    let (w, h) = (t.width as usize, t.height as usize);
    if !(8..=512).contains(&w) || !(8..=512).contains(&h) || t.rgba.len() != w * h * 4 {
        return vec![];
    }
    // On these two mixed sheets the upper lights are only five pixels wide
    // and the shop door's reflection is weaker than the adjacent windows.
    // Measure full sashes instead of outlining isolated fragments of glass.
    let measured: &[(f32, f32, f32, f32)] = match (atlas, w, h) {
        ("ARC_LB_BBUILDING01", 256, 256) => &[
            (43., 78., 62., 144.),
            (68., 78., 86., 144.),
            (158., 80., 177., 144.),
            (184., 80., 203., 144.),
        ],
        ("ARC_SHOPFRONT_BA_LZ", 256, 128) => &[
            (6., 38., 74., 108.),
            (84., 34., 172., 122.),
            (183., 38., 249., 108.),
        ],
        _ => &[],
    };
    if !measured.is_empty() {
        let size = Vec2::new(w as f32, h as f32);
        let mut out = vec![];
        for &(l, t0, r, b) in measured {
            let x = ((l + r) * 0.5) as usize;
            let y = ((t0 + 3. * b) * 0.25) as usize;
            if (16..=230).contains(&t.rgba[(y * w + x) * 4 + 3]) {
                out.push(Pane {
                    lo: Vec2::new(l, t0) / size,
                    hi: Vec2::new(r, b) / size,
                });
            }
        }
        if !out.is_empty() {
            return out;
        }
    }
    // At most 128×128 samples even on a packed high-rise atlas. The threshold
    // is inside the transition used for glass in the facade shader.
    let step = w.max(h).div_ceil(128);
    let (cols, rows) = (w / step, h / step);
    let stride = cols + 2;
    let mut open = vec![false; stride * (rows + 2)];
    for y in 0..rows {
        for x in 0..cols {
            let pixel = (y * step + step / 2) * w + x * step + step / 2;
            open[(y + 1) * stride + x + 1] = t.rgba[pixel * 4 + 3] >= 38;
        }
    }
    let mut result = Vec::new();
    let mut stack = Vec::new();
    let scale = Vec2::new(step as f32 / w as f32, step as f32 / h as f32);
    for seed in stride..open.len() - stride {
        if !std::mem::take(&mut open[seed]) {
            continue;
        }
        stack.push(seed);
        let (mut left, mut right, mut top, mut bottom) = (cols, 0, rows, 0);
        let mut area = 0;
        while let Some(i) = stack.pop() {
            let (x, y) = (i % stride - 1, i / stride - 1);
            left = left.min(x);
            right = right.max(x + 1);
            top = top.min(y);
            bottom = bottom.max(y + 1);
            area += 1;
            for j in [i - 1, i + 1, i - stride, i + stride] {
                if std::mem::take(&mut open[j]) {
                    stack.push(j);
                }
            }
        }
        // Exclude cut-off bands, fully reflective sheets and irregular decals.
        let (dx, dy) = (right - left, bottom - top);
        if dx < 4 || dy < 5 || area * 100 < dx * dy * 69 || dx == cols || dy == rows {
            continue;
        }
        result.push(Pane {
            lo: Vec2::new(left as f32, top as f32) * scale,
            hi: Vec2::new(right as f32, bottom as f32) * scale,
        });
    }
    result.sort_by_key(|p| {
        let d = p.hi - p.lo;
        std::cmp::Reverse((d.x * d.y * 65536.) as u32)
    });
    result.truncate(24);
    result
}

struct Detail {
    mesh: Mesh,
    limit: usize,
}

impl Detail {
    fn room(&self, n: usize) -> bool {
        self.mesh.vertices.len() + n <= self.limit
    }

    fn vertex(&mut self, p: Vec3, n: Vec3, c: Vec3) {
        self.mesh.vertices.push(Vertex {
            position: p.to_array(),
            normal: n.to_array(),
            uv: [0.; 2],
            color: c.extend(1.).to_array(),
        });
    }

    /// Extrude a chamfered moulding with a dark contact line. A shared pair of
    /// vertices per profile point keeps the cost down on repeated windows.
    fn rail(&mut self, a: Vec3, b: Vec3, outward: Vec3, width: f32, depth: f32, color: Vec3) {
        let len = (b - a).length();
        if !self.room(12) || !(0.025..=65.).contains(&len) {
            return;
        }
        let tangent = (b - a) / len;
        let Some(side) = tangent.cross(outward).try_normalize() else {
            return;
        };
        let n = side.cross(tangent);
        let base = self.mesh.vertices.len() as u32;
        for (x, z, slope, shade) in [
            (-0.50, -0.18, -1., 0.34),
            (-0.50, 0.74, -0.95, 0.75),
            (-0.32, 1., -0.22, 1.05),
            (0.32, 1., 0.22, 1.05),
            (0.50, 0.74, 0.95, 0.75),
            (0.50, -0.18, 1., 0.34),
        ] {
            let delta = side * (width * x) + n * (depth * z);
            let normal = (side * slope + n * (1. - f32::abs(slope))).normalize();
            for p in [a, b] {
                self.vertex(p + delta, normal, color * shade);
            }
        }
        for i in (base..base + 10).step_by(2) {
            self.mesh
                .indices
                .extend([i, i + 2, i + 1, i + 1, i + 2, i + 3]);
        }
    }
}

/// Clip one horizontal or vertical run to this triangle, including mirrored
/// UVs. The two sides of a diagonal meet at the same 3D point. Half-open
/// intervals keep a rail on a shared axis-aligned edge from appearing twice.
struct Wall {
    uv: [Vec2; 3],
    points: [Vec3; 3],
    n: Vec3,
    scale: Vec2,
}

impl Wall {
    fn from_triangle(v: [Vertex; 3]) -> Option<Self> {
        let points = v.map(|v| Vec3::from(v.position));
        let uv = v.map(|v| Vec2::from(v.uv));
        let (p, q) = (points[1] - points[0], points[2] - points[0]);
        let mut n = p.cross(q).try_normalize()?;
        if n.y.abs() > 0.10 {
            return None;
        }
        if n.dot(v.iter().map(|a| Vec3::from(a.normal)).sum()) < 0. {
            n = -n;
        }
        let (a, b) = (uv[1] - uv[0], uv[2] - uv[0]);
        let det = a.perp_dot(b);
        if det.abs() < 1e-7 {
            return None;
        }
        let du = (p * b.y - q * a.y) / det;
        let dv = (q * a.x - p * b.x) / det;
        let scale = Vec2::new(du.length(), dv.length());
        if !scale.is_finite()
            || scale.min_element() < 0.28
            || scale.max_element() > 90.
            || du.y.abs() > scale.x * 0.13
            || dv.y.abs() < scale.y * 0.96
        {
            return None;
        }
        Some(Self {
            uv,
            points,
            n,
            scale,
        })
    }

    fn slice(&self, axis: usize, at: f32, min: f32, max: f32) -> Option<[Vec3; 2]> {
        let mut ends = [(0., Vec3::ZERO); 2];
        let mut count = 0;
        for i in 0..3 {
            let j = (i + 1) % 3;
            let (a, b) = (self.uv[i], self.uv[j]);
            if (a[axis] > at) == (b[axis] > at) {
                continue;
            }
            let t = (at - a[axis]) / (b[axis] - a[axis]);
            ends[count] = (
                a.lerp(b, t)[1 - axis],
                self.points[i].lerp(self.points[j], t),
            );
            count += 1;
        }
        if ends[0].0 > ends[1].0 {
            ends.swap(0, 1);
        }
        let [(u, a), (v, b)] = ends;
        let (lo, hi) = (u.max(min), v.min(max));
        if hi <= lo + 1e-5 {
            return None;
        }
        Some([lo, hi].map(|s| a.lerp(b, (s - u) / (v - u))))
    }

    fn frames(&self, detail: &mut Detail, masks: &[Pane], atlas: &str, color: Vec3) {
        let lo = self.uv[0].min(self.uv[1]).min(self.uv[2]);
        let hi = self.uv[0].max(self.uv[1]).max(self.uv[2]);
        if !lo.is_finite() || !hi.is_finite() || (hi - lo).max_element() > 12. {
            return;
        }
        for y in lo.y.floor() as i32..hi.y.ceil() as i32 {
            // Only the projecting fascia uses a complete, uninterrupted band
            // at the foot of this atlas. The recessed panel below wraps across
            // row zero in unrelated UV islands, where a rail would fragment.
            if atlas == "ARC_LB_WALLPK" && lo.y - y as f32 >= 239. / 256. && hi.y - y as f32 <= 1. {
                let stone = Vec3::new(0.148, 0.138, 0.123);
                let iron = Vec3::new(0.063, 0.073, 0.081);
                for (row, height, depth, paint) in [
                    (241., 0.142, 0.14, stone),
                    (245.5, 0.082, 0.085, iron),
                    (253., 0.125, 0.112, stone),
                    (254.5, 0.065, 0.074, iron),
                ] {
                    if let Some([a, b]) = self.slice(1, y as f32 + row / 256., lo.x, hi.x) {
                        detail.rail(a, b, self.n, height, depth, paint);
                    }
                }
            }
            for x in lo.x.floor() as i32..hi.x.ceil() as i32 {
                let origin = Vec2::new(x as f32, y as f32);
                for pane in masks {
                    if !detail.room(12) {
                        return;
                    }
                    let (a, b) = (pane.lo + origin, pane.hi + origin);
                    let d = (b - a) * self.scale;
                    if a.cmpge(hi).any()
                        || b.cmple(lo).any()
                        || !(0.25..=7.5).contains(&d.x)
                        || !(0.48..=5.4).contains(&d.y)
                    {
                        continue;
                    }
                    let w = (d.min_element() * 0.053).clamp(0.032, 0.083);
                    let depth = w * 0.88;
                    for u in [a.x, b.x] {
                        if let Some([p, q]) = self.slice(0, u, a.y, b.y) {
                            detail.rail(p, q, self.n, w, depth, color);
                        }
                    }
                    for v in [a.y, b.y] {
                        let overlap = 0.52 * w / self.scale.x;
                        if let Some([p, q]) = self.slice(1, v, a.x - overlap, b.x + overlap) {
                            detail.rail(p, q, self.n, 1.18 * w, depth * 1.2, color);
                        }
                    }
                    if atlas == "ARC_LB_BBUILDING01" {
                        for fraction in [0.238, 0.49] {
                            let v = a.y + (b.y - a.y) * fraction;
                            if let Some([p, q]) = self.slice(1, v, a.x, b.x) {
                                let heavy = fraction > 0.4;
                                detail.rail(
                                    p,
                                    q,
                                    self.n,
                                    if heavy { 0.052 } else { 0.029 },
                                    if heavy { 0.051 } else { 0.032 },
                                    color * 0.9,
                                );
                            }
                        }
                    }
                    if atlas == "ARC_SHOPFRONT_BA_LZ" && pane.lo.x > 0.26 && pane.hi.x < 0.74 {
                        // Center stile and two raised bronze pulls on the glazed doors.
                        for (u, y0, y1, width, z, c) in [
                            (127.6, 34., 116., 0.063, 0.071, color),
                            (123.4, 72., 86., 0.033, 0.087, Vec3::new(0.41, 0.228, 0.074)),
                            (131.8, 72., 86., 0.033, 0.087, Vec3::new(0.41, 0.228, 0.074)),
                        ] {
                            if let Some([p, q]) = self.slice(
                                0,
                                origin.x + u / 256.,
                                origin.y + y0 / 128.,
                                origin.y + y1 / 128.,
                            ) {
                                detail.rail(p, q, self.n, width, z, c);
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Shop,
    Awning,
    Cornice,
    Lamp,
    Roof,
    Sign,
    Window,
    Cladding,
    Piers,
}

/// Keep physical objects completely in the existing prop draw path, including
/// breakable signs. Never add a fixed duplicate at their original position.
fn kind(mesh: &Mesh) -> Option<Kind> {
    let src = mesh.environment.as_ref()?;
    if src.model_lods.is_some()
        || mesh.transparent
        || mesh.name.ends_with(":m63")
        || mesh.name.ends_with(":breaker")
    {
        return None;
    }
    let mut fields = mesh.name.split(':').skip(2);
    let solid = fields.next()?;
    let draw = fields.next()?;
    if solid.starts_with("XO_STREETLIGHT") && draw.starts_with("ARC_A_Crossbeam") {
        return Some(Kind::Lamp);
    }
    if solid.starts_with("XS_FWY_") && draw.starts_with("FWY_Border") {
        return Some(Kind::Sign);
    }
    if !solid.starts_with("XB_") {
        return None;
    }
    let atlas = src.atlas.as_ref();
    if atlas.contains("AWNING") || matches!(atlas, "ARC_LB_STRIP" | "ARC_LB_STRIPB") {
        Some(Kind::Awning)
    } else if atlas.contains("ROOF") || atlas.contains("SHINGLE") {
        Some(Kind::Roof)
    } else if src.alpha == EnvironmentAlpha::Opaque
        && matches!(atlas, "ARC_WHOUSE_METAL_01" | "ARC_METAL_GALV_A_WH")
    {
        Some(Kind::Cladding)
    } else if src.alpha == EnvironmentAlpha::Opaque
        && matches!(
            atlas,
            "ARC_OLDBRICKA_WALLA_LL" | "ARC_FACTORYBRICK_01" | "ARC_OLDCONSA_WALLA_LL"
        )
    {
        Some(Kind::Piers)
    } else if src.alpha == EnvironmentAlpha::Glazing {
        if atlas.contains("SHOP") || atlas.contains("STORE") || atlas.contains("STRIPMALL") {
            Some(Kind::Shop)
        } else if matches!(atlas, "ARC_LB_BBUILDING01" | "ARC_LB_WALLPK") {
            Some(Kind::Cornice)
        } else {
            Some(Kind::Window)
        }
    } else {
        None
    }
}

/// The lower seam of the pole is more reliable than the center of its AABB:
/// large curved arms project several metres away from the stem. A turned
/// cast base follows the measured shaft radius and is independent of yaw.
fn lamp_base(mesh: &Mesh, out: &mut Detail) {
    let points = || {
        mesh.indices
            .iter()
            .map(|&i| Vec3::from(mesh.vertices[i as usize].position))
    };
    let bottom = points().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for p in points().filter(|p| p.y - bottom < 0.065) {
        lo = lo.min(p);
        hi = hi.max(p);
    }
    let root = Vec3::new((hi.x + lo.x) * 0.5, bottom, (hi.z + lo.z) * 0.5);
    let r = (hi.x - lo.x).max(hi.z - lo.z) * 0.5;
    if !(0.055..0.31).contains(&r) || !out.room(88) {
        return;
    }
    let dark = Vec3::new(0.078, 0.091, 0.094);
    let zinc = Vec3::new(0.203, 0.214, 0.208);
    let mut index = out.mesh.vertices.len() as u32;
    for (ring, (height, radius, slope, color)) in [
        (0., 1.45, 0., dark * 0.52),
        (0.096, 1.45, 0.22, dark),
        (0.132, 1.22, 0.68, zinc),
        (0.156, 1.17, 0., dark),
        (0.628, 1.11, 0., dark),
        (0.655, 1.14, 0., zinc),
        (0.678, 1.14, 0.22, zinc),
        (0.711, 0.96, 0.78, dark),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..11 {
            let (s, c) = (i as f32 * std::f32::consts::TAU / 11.).sin_cos();
            let radial = Vec3::new(c, 0., s);
            out.vertex(
                root + radial * (r * radius) + Vec3::Y * height,
                (radial + Vec3::Y * slope).normalize(),
                color,
            );
            if ring > 0 {
                let a = index + i;
                let b = index + (i + 1) % 11;
                out.mesh.indices.extend([a - 11, a, b, b, b - 11, a - 11]);
            }
        }
        index += 11;
    }
}

/// Horizontal outer eaves only. Reject shared edges, including diagonals
/// whose two incident triangles were split at a UV or normal seam.
fn outline(mesh: &Mesh, kind: Kind, out: &mut Detail) {
    let mut edges = HashMap::new();
    let mut runs = Vec::new();
    let mut ymax = f32::NEG_INFINITY;
    let mut ymin = f32::INFINITY;
    let snap = |p: Vec3| (p * 100.).round().as_ivec3().to_array();
    for t in mesh.indices.chunks_exact(3) {
        let tri = [t[0], t[1], t[2]].map(|i| mesh.vertices[i as usize]);
        let p = tri.map(|v| Vec3::from(v.position));
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let up = n.y.abs();
        for v in p {
            ymax = ymax.max(v.y);
            ymin = ymin.min(v.y);
        }
        if (kind == Kind::Sign && up > 0.09)
            || (kind == Kind::Awning && !(0.18..0.985).contains(&up))
            || (kind == Kind::Roof && up < 0.45)
        {
            continue;
        }
        for i in 0..3 {
            let [a, b, c] = [p[i], p[(i + 1) % 3], p[(i + 2) % 3]];
            if (a.y - b.y).abs() > 0.038 || !(0.94..=64.).contains(&a.distance(b)) {
                continue;
            }
            let mut key = [snap(a), snap(b)];
            key.sort_unstable();
            *edges.entry(key).or_insert(0usize) += 1;
            runs.push((key, a, b, c, n));
        }
    }
    let mut ridge = HashMap::new();
    for (key, a, b, c, n) in runs {
        // The two pitches must fall away on opposite sides. A UV seam on
        // one pitch, a valley, or a level parapet is not a roof ridge.
        if kind == Kind::Roof && edges[&key] == 2 && c.y < a.y - 0.22 {
            let upward = n * n.y.signum();
            if let Some(other) = ridge.insert(key, upward) {
                if upward.x * other.x + upward.z * other.z < -0.035 {
                    out.rail(a, b, Vec3::Y, 0.31, 0.101, Vec3::new(0.097, 0.089, 0.08));
                }
            }
        }
        if edges[&key] != 1 || !out.room(24) {
            continue;
        }
        let tangent = (b - a).normalize();
        let mut outer = tangent.cross(Vec3::Y).normalize();
        if outer.dot(c - a) > 0. {
            outer = -outer;
        }
        match kind {
            Kind::Awning if c.y > a.y + 0.17 => {
                let charcoal = Vec3::new(0.058, 0.06, 0.064);
                // A dark tubular support underneath the canvas and a lighter
                // welt on its outer fold. Both follow the actual front edge.
                let anchor = Vec3::Y * 0.028 + outer * 0.036;
                out.rail(a - anchor, b - anchor, outer, 0.064, 0.057, charcoal);
                out.rail(a, b, Vec3::Y, 0.04, 0.025, Vec3::new(0.31, 0.259, 0.202));
            }
            Kind::Roof if c.y > a.y - 0.015 => {
                let drop = Vec3::Y * 0.076;
                out.rail(
                    a - drop,
                    b - drop,
                    outer,
                    0.174,
                    0.071,
                    Vec3::new(0.112, 0.102, 0.091),
                );
                out.rail(a, b, outer, 0.073, 0.124, Vec3::new(0.168, 0.171, 0.177));
            }
            Kind::Sign if (a.y - ymax).abs() < 0.035 || (a.y - ymin).abs() < 0.035 => {
                // Only the perimeter receives a rolled edge. The direction
                // arrows and lettering are separate, untouched submissions.
                let up = if c.y < a.y { Vec3::Y } else { -Vec3::Y };
                let edge = n * 0.005;
                out.rail(
                    a + edge,
                    b + edge,
                    up,
                    0.075,
                    0.04,
                    Vec3::new(0.265, 0.279, 0.284),
                );
            }
            _ => {}
        }
    }
}

pub(super) fn enhance(scene: &mut Scene) {
    crowns::enhance(scene);
    let original = scene.meshes.len();
    let mut work: Vec<_> = scene
        .meshes
        .iter()
        .enumerate()
        .filter_map(|(i, m)| kind(m).map(|k| (k, i)))
        .collect();
    work.sort_by_key(|&(kind, _)| kind);
    let white = Texture {
        width: 1,
        height: 1,
        rgba: Arc::from([255; 4]),
    };
    let mut masks = HashMap::new();
    let mut additions = Vec::new();
    let mut remaining = SECTOR;
    for (kind, i) in work {
        if remaining < 12 {
            break;
        }
        let mesh = &mut scene.meshes[i];
        let src = mesh.environment.as_ref().unwrap();
        let mut detail = Detail {
            mesh: Mesh {
                environment: None,
                name: format!("{}:{}:ENV:DETAIL", src.scene, src.placement),
                vertices: Vec::new(),
                indices: Vec::new(),
                texture: white.clone(),
                tint: [1.; 4],
                transparent: false,
            },
            limit: remaining.min(DRAW),
        };
        match kind {
            Kind::Lamp => lamp_base(mesh, &mut detail),
            Kind::Awning => {
                outline(mesh, kind, &mut detail);
                if matches!(src.atlas.as_ref(), "ARC_LB_STRIP" | "ARC_LB_STRIPB") {
                    remaining -=
                        buildings::tailor_canvas(mesh, detail.limit - detail.mesh.vertices.len());
                }
            }
            Kind::Roof | Kind::Sign => outline(mesh, kind, &mut detail),
            Kind::Cladding | Kind::Piers => {
                buildings::cladding(mesh, &mut detail, kind == Kind::Cladding)
            }
            Kind::Shop | Kind::Window | Kind::Cornice => {
                let t = &mesh.texture;
                let mask = masks
                    .entry((t.rgba.as_ptr(), t.width, t.height, src.atlas.clone()))
                    .or_insert_with(|| panes(t, &src.atlas));
                if mask.is_empty() {
                    continue;
                }
                let paint = if kind == Kind::Shop {
                    Vec3::new(0.047, 0.053, 0.061)
                } else if kind == Kind::Cornice
                    || src.atlas.contains("HOUSE")
                    || src.atlas.contains("COLONIAL")
                {
                    Vec3::new(0.258, 0.246, 0.22)
                } else {
                    Vec3::new(0.126, 0.132, 0.135)
                };
                if kind != Kind::Shop {
                    buildings::surrounds(mesh, &mut detail, mask, &src.atlas);
                }
                for tri in mesh.indices.chunks_exact(3) {
                    if !detail.room(12) {
                        break;
                    }
                    let tri = [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[i as usize]);
                    if let Some(wall) = Wall::from_triangle(tri) {
                        wall.frames(&mut detail, mask, &src.atlas, paint);
                    }
                }
            }
        }
        if !detail.mesh.indices.is_empty() {
            remaining -= detail.mesh.vertices.len();
            additions.push(detail.mesh);
        }
    }
    // Fit the shallow trims against the reference planes before cutting
    // recesses into the render copy. Solid walls also qualify independently
    // of whether there was a window, sign or eave in this sector.
    buildings::shells::rebuild(&mut scene.meshes[..original], &mut masks, &mut additions);
    scene.meshes.extend(additions);
}

/// Inspect a freshly loaded sector before tile batching. Use the same
/// replacement, geometry and panel passes as the streaming renderer. The
/// caller owns this inspection copy and must not submit it for rendering.
pub fn audit_environment_geometry(mut scene: Scene) -> super::Result<Scene> {
    if !super::environment_enabled() {
        return Err("geometry audit requires ROCKPORT_ENVIRONMENT=remastered".into());
    }
    if scene.meshes.is_empty() {
        return Ok(scene);
    }
    super::validate(&scene)?;
    let start = scene.meshes.len();
    super::enhance_environment(&mut scene);
    super::validate(&scene)?;
    for mesh in &scene.meshes[start..] {
        if mesh
            .vertices
            .iter()
            .any(|v| !Vec3::from(v.normal).is_normalized())
        {
            return Err(format!("{} has invalid generated normals", mesh.name).into());
        }
    }
    Ok(scene)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall() -> Mesh {
        let mut rgba = vec![0; 32 * 32 * 4];
        for y in 8..24 {
            for x in 8..24 {
                rgba[(y * 32 + x) * 4 + 3] = 80;
            }
        }
        Mesh {
            environment: None,
            name: "101:55:XB_SHOP:glassreflect@TEST".into(),
            vertices: [[-1., 0.], [1., 0.], [1., 1.], [-1., 1.]]
                .map(|[u, v]| Vertex {
                    position: [-4. * u, 4. * (1. - v), 0.],
                    uv: [u, v],
                    normal: Vec3::Z.to_array(),
                    color: [1.; 4],
                })
                .to_vec(),
            indices: vec![0, 1, 2, 2, 3, 0],
            texture: Texture {
                width: 32,
                height: 32,
                rgba: rgba.into(),
            },
            tint: [1.; 4],
            transparent: false,
        }
    }

    fn empty() -> Detail {
        let mut mesh = wall();
        mesh.vertices.clear();
        mesh.indices.clear();
        Detail { mesh, limit: DRAW }
    }

    #[test]
    fn mirrored_and_repeated_pane_projections_agree_on_the_diagonal() {
        let m = wall();
        let mask = panes(&m.texture, "TEST");
        assert_eq!(mask.len(), 1);
        let mut out = empty();
        for t in m.indices.chunks_exact(3) {
            let tri = [t[0], t[1], t[2]].map(|i| m.vertices[i as usize]);
            Wall::from_triangle(tri)
                .unwrap()
                .frames(&mut out, &mask, "TEST", Vec3::ONE);
        }
        let len = out
            .mesh
            .vertices
            .chunks_exact(12)
            .map(|beam| Vec3::from(beam[0].position).distance(Vec3::from(beam[1].position)))
            .sum::<f32>();
        // Two 2 m square windows, including eight small overlaps at corners.
        assert!((len - (16. + 8. * 0.52 * 0.083)).abs() < 0.001);
        assert!(out.mesh.vertices.iter().all(|v| v.position[2] > -0.02
            && v.position[2] < 0.09
            && Vec3::from(v.normal).is_normalized()));
        assert!(out
            .mesh
            .indices
            .iter()
            .all(|&i| (i as usize) < out.mesh.vertices.len()));
    }

    #[test]
    fn bay_returns_fit_repeated_walls_without_covering_the_glazing() {
        let mut m = wall();
        let mask = panes(&m.texture, "TEST");
        let mut out = empty();
        buildings::surrounds(&m, &mut out, &mask, "ARC_LB_TEST");
        assert_eq!(out.mesh.vertices.len(), 2 * 56);
        for v in &out.mesh.vertices {
            let [x, y, z] = v.position;
            assert!(x.abs() < 4. && (0. ..4.).contains(&y));
            assert!((x.abs() - 2.).abs() > 0.97 || y >= 2.97);
            assert!((-0.01..0.26).contains(&z));
            assert!(Vec3::from(v.normal).is_normalized());
        }
        // Don't build across a missing half, a fold, an overlapping triangle
        // or two rectangles merged at one edge.
        let mut skipped = empty();
        m.vertices[3].position[2] = 0.2;
        buildings::surrounds(&m, &mut skipped, &mask, "TEST");
        m.vertices[3].position[2] = 0.;
        m.indices = vec![0, 1, 2, 1, 2, 3];
        buildings::surrounds(&m, &mut skipped, &mask, "TEST");
        m.indices.truncate(3);
        buildings::surrounds(&m, &mut skipped, &mask, "TEST");
        assert!(skipped.mesh.vertices.is_empty());
    }

    #[test]
    fn folded_canvas_preserves_edges_uv_and_winding_with_a_hard_budget() {
        let mut m = wall();
        for v in &mut m.vertices {
            let t = v.uv[1];
            v.uv[0] = 0.5 + v.uv[0] * 0.5;
            v.position[1] = 1.3 * (1. - t);
            v.position[2] = 0.8 * t;
        }
        // One unchanged skirt triangle follows the canvas in this draw.
        m.indices.extend([2, 3, 1]);
        assert_eq!(buildings::tailor_canvas(&mut m, 124), 0);
        assert_eq!(buildings::tailor_canvas(&mut m, 125), 125);
        assert_eq!(&m.indices[6..9], &[2, 3, 1]);
        assert_eq!(m.indices.len(), 192 * 3 + 3);
        let mut deepest = 0f32;
        for v in &m.vertices[4..] {
            let [s, t] = v.uv;
            let anchor = Vec3::new(4. - 8. * s, 1.3 * (1. - t), 0.8 * t);
            let depth = anchor.distance(Vec3::from(v.position));
            if s == 0. || s == 1. || t == 0. || t == 1. {
                assert!(depth < 0.0001);
            }
            assert!(Vec3::from(v.normal).is_normalized());
            deepest = deepest.max(depth);
        }
        assert!((0.035..0.060).contains(&deepest));
        for t in m.indices.chunks_exact(3).filter(|t| t[0] >= 4) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(m.vertices[i as usize].position));
            assert!((b - a).cross(c - a).y > 0.);
        }
    }

    #[test]
    fn pitched_roof_ridge_is_unique_and_does_not_span_a_valley() {
        let mut m = wall();
        let mut pair = m.vertices[..2].to_vec();
        for v in &mut pair {
            v.position[1] = 0.;
            v.position[2] = -4.;
        }
        m.vertices.extend(pair);
        for v in &mut m.vertices[2..4] {
            v.position[2] = 4.;
        }
        m.indices.extend([0, 4, 5, 5, 1, 0]);
        let capped = |m: &Mesh| {
            let mut out = empty();
            outline(m, Kind::Roof, &mut out);
            out.mesh
                .vertices
                .iter()
                .filter(|v| v.position[2].abs() < 0.2)
                .count()
        };
        assert_eq!(capped(&m), 12);
        for v in &mut m.vertices {
            v.position[1] *= -1.;
        }
        assert_eq!(capped(&m), 0);
    }

    #[test]
    fn warehouse_profile_uses_intact_panels_and_reserves_the_whole_set() {
        let m = wall();
        let mut out = empty();
        out.limit = 31;
        buildings::cladding(&m, &mut out, false);
        assert!(out.mesh.vertices.is_empty());
        out.limit = 32;
        buildings::cladding(&m, &mut out, false);
        assert_eq!(out.mesh.vertices.len(), 32);
        let mut ribs = empty();
        buildings::cladding(&m, &mut ribs, true);
        assert_eq!(ribs.mesh.vertices.len(), 5 * 12);
        for v in ribs.mesh.vertices.iter().chain(&out.mesh.vertices) {
            assert!(v.position[0].abs() <= 4.);
            assert!((-0.001..4.001).contains(&v.position[1]));
            assert!(Vec3::from(v.normal).is_normalized());
        }
    }

    #[test]
    fn no_fake_windows_on_flat_or_opaque_surfaces() {
        let mut m = wall();
        for p in Arc::make_mut(&mut m.texture.rgba).chunks_exact_mut(4) {
            p[3] = 255;
        }
        assert!(panes(&m.texture, "TEST").is_empty());
        for v in &mut m.vertices {
            v.position.swap(1, 2);
        }
        assert!(Wall::from_triangle([m.vertices[0], m.vertices[1], m.vertices[2]]).is_none());
        // Even a matching mesh name needs a validated environment source.
        let mut scene = Scene { meshes: vec![m] };
        enhance(&mut scene);
        assert_eq!(scene.meshes.len(), 1);
    }

    #[test]
    fn mixed_brick_atlas_groups_all_four_sashes_even_when_upper_glass_is_fragmented() {
        let mut rgba = vec![0; 256 * 256 * 4];
        for (l, r) in [(43, 62), (68, 86), (158, 177), (184, 203)] {
            for y in 78..144 {
                for x in l..r {
                    if y > 112 || x % 6 != 0 {
                        rgba[(y * 256 + x) * 4 + 3] = 85;
                    }
                }
            }
        }
        let windows = panes(
            &Texture {
                width: 256,
                height: 256,
                rgba: rgba.into(),
            },
            "ARC_LB_BBUILDING01",
        );
        assert_eq!(windows.len(), 4);
        for p in windows {
            assert!(p.lo.y <= 80. / 256. && p.hi.y == 144. / 256.);
        }
    }

    #[test]
    fn continuous_fascia_covers_both_triangles_and_skips_wrapped_panels() {
        let project = |bottom: f32| {
            let mut facade = wall();
            for v in &mut facade.vertices {
                v.uv[1] = if v.uv[1] == 0. {
                    -16. / 256.
                } else {
                    bottom / 256.
                };
            }
            let mut out = empty();
            for t in facade.indices.chunks_exact(3) {
                let tri = [t[0], t[1], t[2]].map(|i| facade.vertices[i as usize]);
                Wall::from_triangle(tri)
                    .unwrap()
                    .frames(&mut out, &[], "ARC_LB_WALLPK", Vec3::ONE);
            }
            out.mesh
                .vertices
                .chunks_exact(12)
                .map(|beam| Vec3::from(beam[0].position).distance(Vec3::from(beam[1].position)))
                .sum::<f32>()
        };
        assert!((project(-1.) - 4. * 8.).abs() < 0.001);
        assert_eq!(project(13.), 0.);
    }

    #[test]
    fn roof_skips_diagonal_and_awning_only_caps_the_low_front_edge() {
        let mut m = wall();
        for v in &mut m.vertices {
            v.position.swap(1, 2);
        }
        let mut out = empty();
        outline(&m, Kind::Roof, &mut out);
        assert_eq!(out.mesh.vertices.len(), 4 * 2 * 12);
        for v in &mut m.vertices {
            v.position[1] = v.position[2] * 0.5;
        }
        let mut out = empty();
        outline(&m, Kind::Awning, &mut out);
        assert_eq!(out.mesh.vertices.len(), 2 * 12);
        assert!(out.mesh.vertices.iter().all(|v| v.position[2].abs() < 0.08));
    }

    #[test]
    fn shaft_position_ignores_overhanging_arm_and_keeps_geometry_in_budget() {
        let mut m = wall();
        for v in &mut m.vertices {
            v.position[0] = if v.position[1] > 0. {
                7.
            } else {
                v.position[0] * 0.03
            };
        }
        let mut out = empty();
        out.limit = 88;
        lamp_base(&m, &mut out);
        lamp_base(&m, &mut out);
        assert_eq!(out.mesh.vertices.len(), 88);
        assert!(out.mesh.vertices.iter().all(|v| v.position[0].abs() < 0.18));
        assert!(out.mesh.indices.iter().all(|&i| i < 88));
    }
}
