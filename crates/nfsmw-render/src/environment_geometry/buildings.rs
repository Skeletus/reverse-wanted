//! Fitted elements for complete, planar bays. Accept only two triangles
//! sharing their diagonal, with the four corners of one affine UV rectangle.
//! Keep clipped, irregular and split panels on the triangle trim path.
use super::{Detail, Mesh, Pane, Vec2, Vec3, Vertex};
use glam::Vec4;

#[path = "shells.rs"]
pub(super) mod shells;

struct Panel {
    corners: [Vertex; 4],
    lo: Vec2,
    hi: Vec2,
    origin: Vec3,
    across: Vec3,
    down: Vec3,
    normal: Vec3,
    reverse: bool,
}

impl Panel {
    fn read(mesh: &Mesh, indices: &[u32]) -> Option<Self> {
        Self::fit(mesh, indices, false)
    }
    fn fit(mesh: &Mesh, indices: &[u32], flexible: bool) -> Option<Self> {
        let v = [0, 1, 2, 3, 4, 5].map(|i| mesh.vertices[indices[i] as usize]);
        let uv = v.map(|v| Vec2::from(v.uv));
        let lo = uv[0].min(uv[1]).min(uv[2]);
        let hi = uv[0].max(uv[1]).max(uv[2]);
        if !lo.is_finite()
            || !hi.is_finite()
            || (hi - lo).min_element() < 0.001
            || (hi - lo).max_element() > 16.
        {
            return None;
        }
        let mut corners = [v[0]; 4];
        let mut masks = [0u8; 2];
        for (i, point) in uv.iter().enumerate() {
            let st = (*point - lo) / (hi - lo);
            let corner = st.round();
            // Several warehouse exports have a one-texel taper on a 256px
            // sheet. The geometric and shared-diagonal tests remain strict.
            if !(st - corner).abs().cmple(Vec2::splat(0.008)).all()
                || corner.min_element() < 0.
                || corner.max_element() > 1.
            {
                return None;
            }
            let id = corner.x as usize + 2 * corner.y as usize;
            let bit = 1 << id;
            if masks[i / 3] & bit != 0
                || (masks[0] & bit != 0
                    && (v[i].position != corners[id].position || v[i].uv != corners[id].uv))
            {
                return None;
            }
            masks[i / 3] |= bit;
            corners[id] = v[i];
        }
        if !matches!(masks[0] & masks[1], 0b1001 | 0b0110) {
            return None;
        }
        let [origin, right, bottom, end] = corners.map(|v| Vec3::from(v.position));
        let across = right - origin;
        let down = bottom - origin;
        let mut normal = across.cross(down).try_normalize()?;
        let (warp, tilt, skew) = if flexible {
            (0.29, 0.19, 0.16)
        } else {
            (0.012, 0.018, 0.008)
        };
        if (right + down).distance(end) > warp
            || across.length() < 0.35
            || across.y.abs() > tilt
            || across.normalize().dot(down.normalize()).abs() > skew
            || (!flexible && down.y > -0.20)
            || down.y.abs() < 0.20
        {
            return None;
        }
        if normal.dot(corners.iter().map(|v| Vec3::from(v.normal)).sum()) < 0. {
            normal = -normal;
        }
        let reverse = (uv[1] - uv[0]).perp_dot(uv[2] - uv[0]) < 0.;
        Some(Self {
            corners,
            lo,
            hi,
            origin,
            across,
            down,
            normal,
            reverse,
        })
    }
}

/// Replace only the taut upper canvas of the two striped fabric models.
/// The skirt and side flaps retain all of their original geometry. One bow
/// per sewn panel, with tapered tension at the seams and pinned perimeter.
pub(super) fn tailor_canvas(mesh: &mut Mesh, budget: usize) -> usize {
    const COLS: usize = 24;
    const ROWS: usize = 4;
    const COST: usize = (COLS + 1) * (ROWS + 1);
    let original = mesh.indices.len();
    let mut cost = 0;
    let mut start = 0;
    while start + 6 <= original && cost + COST <= budget {
        let at = start;
        start += 3;
        let Some(panel) = Panel::read(mesh, &mesh.indices[at..at + 6]) else {
            continue;
        };
        if !(0.25..0.95).contains(&panel.normal.y.abs())
            || !(1.1..=9.).contains(&panel.across.length())
            || !(0.5..=3.8).contains(&panel.down.length())
            || ((panel.hi - panel.lo).x - 1.).abs() > 0.04
        {
            continue;
        }
        start += 3;
        cost += COST;
        let base = mesh.vertices.len() as u32;
        let up = panel.normal * panel.normal.y.signum();
        let width = panel.across.length();
        let length = panel.down.length();
        let depth = (width * 0.010).min(length * 0.036);
        for row in 0..=ROWS {
            let t = row as f32 / ROWS as f32;
            for col in 0..=COLS {
                let s = col as f32 / COLS as f32;
                let [a, b, c, d] = panel.corners;
                let point = |v: Vertex| Vec3::from(v.position);
                let uv = |v: Vertex| Vec2::from(v.uv);
                let paint = |v: Vertex| Vec4::from(v.color);
                let p = point(a)
                    .lerp(point(b), s)
                    .lerp(point(c).lerp(point(d), s), t);
                let tex = uv(a).lerp(uv(b), s).lerp(uv(c).lerp(uv(d), s), t);
                let color = paint(a)
                    .lerp(paint(b), s)
                    .lerp(paint(c).lerp(paint(d), s), t);
                let wave = 6. * std::f32::consts::TAU;
                let (sin, cos) = (wave * s).sin_cos();
                let bow = 0.5 * (1. - cos);
                let taper = 4. * t * (1. - t);
                let sag = depth * bow * taper;
                let normal = (up
                    + panel.across.normalize() * (0.5 * depth * wave * sin * taper / width)
                    + panel.down.normalize() * (4. * depth * bow * (1. - 2. * t) / length))
                    .normalize();
                mesh.vertices.push(Vertex {
                    position: (p - up * sag).to_array(),
                    normal: normal.to_array(),
                    uv: tex.to_array(),
                    color: color.to_array(),
                });
                if row == ROWS || col == COLS {
                    continue;
                }
                let a = base + (row * (COLS + 1) + col) as u32;
                let b = a + (COLS + 1) as u32;
                let mut cell = [a, a + 1, b, b, a + 1, b + 1];
                if panel.reverse {
                    cell.reverse();
                }
                if row == 0 && col == 0 {
                    mesh.indices[at..at + 6].copy_from_slice(&cell);
                } else {
                    mesh.indices.extend(cell);
                }
            }
        }
    }
    cost
}

struct Masonry {
    center: Vec3,
    right: Vec3,
    normal: Vec3,
}

impl Masonry {
    /// Tapered solid with closed ends. The dark rear ring penetrates the
    /// substrate by 8 mm so an oblique view can't see through the joint.
    fn stone(
        &self,
        out: &mut Detail,
        offset: Vec2,
        widths: [f32; 2],
        height: f32,
        depth: f32,
        paint: Vec3,
    ) {
        let start = out.mesh.vertices.len() as u32;
        let up = self.normal.cross(self.right);
        let center = self.center + self.right * offset.x + up * offset.y;
        for front in [false, true] {
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                let width = widths[usize::from(y > 0.)];
                let edge = self.right * x + up * y;
                let p = center + self.right * (x * width * 0.5) + up * (y * height * 0.5);
                if front {
                    out.vertex(
                        p + self.normal * depth,
                        (self.normal + edge * 0.23).normalize(),
                        paint,
                    );
                } else {
                    out.vertex(p - self.normal * 0.008, edge.normalize(), paint * 0.32);
                }
            }
        }
        for i in 0..4 {
            let a = start + i;
            let b = start + (i + 1) % 4;
            out.mesh.indices.extend([a, b, b + 4, b + 4, a + 4, a]);
        }
        out.mesh
            .indices
            .extend([4, 5, 6, 6, 7, 4].map(|i| start + i));
    }

    fn bay(&self, out: &mut Detail, half: Vec2, masonry: bool) {
        let stone = if masonry {
            Vec3::new(0.286, 0.246, 0.186)
        } else {
            Vec3::new(0.156, 0.167, 0.166)
        };
        let (x, y) = (half.x, half.y);
        // Deep returns and corbels, then the stepped head and drip edge.
        for sign in [-1., 1.] {
            let u = sign * (x + 0.084);
            self.stone(
                out,
                Vec2::new(u, 0.),
                [0.13; 2],
                2. * y + 0.07,
                0.125,
                stone * 0.76,
            );
            self.stone(
                out,
                Vec2::new(u, y - 0.062),
                [0.164, 0.21],
                0.157,
                0.183,
                stone,
            );
        }
        self.stone(
            out,
            Vec2::new(0., y + 0.086),
            [2. * x + 0.39; 2],
            0.147,
            0.192,
            stone * 0.87,
        );
        self.stone(
            out,
            Vec2::new(0., y + 0.20),
            [2. * x + 0.42, 2. * x + 0.50],
            0.081,
            0.238,
            stone,
        );
        if masonry {
            self.stone(
                out,
                Vec2::new(0., y + 0.121),
                [0.183, 0.278],
                0.292,
                0.257,
                stone * 1.12,
            );
        }
    }
}

pub(super) fn surrounds(mesh: &Mesh, out: &mut Detail, mask: &[Pane], atlas: &str) {
    let paired = atlas == "ARC_LB_BBUILDING01";
    let mut bays = Vec::new();
    let masonry = atlas.starts_with("ARC_LB_") || atlas.contains("BRICK");
    if paired {
        // Each pair of lights sits in one opening with a shared stone head.
        if mask.len() != 4 || mesh.texture.width != 256 || mesh.texture.height != 256 {
            return;
        }
        for panes in mask.chunks_exact(2) {
            bays.push(Pane {
                lo: panes[0].lo,
                hi: panes[1].hi,
            });
        }
    } else {
        bays.extend_from_slice(mask);
    }
    let max = (out.limit / 4).min(448);
    for idx in mesh.indices.windows(6).step_by(3) {
        if out.mesh.vertices.len() + 56 > max {
            break;
        }
        let Some(p) = Panel::read(mesh, idx) else {
            continue;
        };
        // The deep surrounds must meet the independently projected glazing
        // trim within 15 mm. Reject even a small UV taper on wide walls.
        let span = p.hi - p.lo;
        let extent = Vec2::new(p.across.length(), p.down.length());
        if p.normal.y.abs() > 0.004
            || p.across.y.abs() > 0.01
            || p.corners.iter().any(|v| {
                let st = (Vec2::from(v.uv) - p.lo) / span;
                ((st - st.round()) * extent).length() > 0.015
            })
        {
            continue;
        }
        let scale = Vec2::new(p.across.length(), p.down.length()) / (p.hi - p.lo);
        let margin = Vec2::new(0.26, 0.28) / scale;
        for (i, bay) in bays.iter().enumerate() {
            let size = (bay.hi - bay.lo) * scale;
            let outer_lo = bay.lo - margin;
            let outer_hi = bay.hi + margin;
            if !(0.81..3.4).contains(&size.x)
                || !(1.04..3.9).contains(&size.y)
                || outer_lo.min_element() < 0.
                || outer_hi.max_element() > 1.
                || bays.iter().enumerate().any(|(j, other)| {
                    i != j
                        && (other.lo - margin).cmplt(outer_hi).all()
                        && (other.hi + margin).cmpgt(outer_lo).all()
                })
            {
                continue;
            }
            for y in p.lo.y.floor() as i32..p.hi.y.ceil() as i32 {
                for x in p.lo.x.floor() as i32..p.hi.x.ceil() as i32 {
                    let tile = Vec2::new(x as f32, y as f32);
                    if (tile + outer_lo).cmplt(p.lo).any() || (tile + outer_hi).cmpgt(p.hi).any() {
                        continue;
                    }
                    if out.mesh.vertices.len() + 56 > max {
                        return;
                    }
                    let st = (tile + (bay.lo + bay.hi) * 0.5 - p.lo) / (p.hi - p.lo);
                    Masonry {
                        center: p.origin + p.across * st.x + p.down * st.y,
                        right: Vec3::Y.cross(p.normal).normalize(),
                        normal: p.normal,
                    }
                    .bay(out, size * 0.5, masonry);
                }
            }
        }
    }
}

/// Raised folded joints on uninterrupted sheets of galvanized siding.
pub(super) fn cladding(mesh: &Mesh, out: &mut Detail, metal: bool) {
    for idx in mesh.indices.windows(6).step_by(3) {
        let Some(p) = Panel::read(mesh, idx) else {
            continue;
        };
        if p.normal.y.abs() > 0.015
            || !(3.2..=26.).contains(&p.down.length())
            || !(4.5..=48.).contains(&p.across.length())
        {
            continue;
        }
        let count = (p.across.length() / 2.35).round() as usize;
        if !metal {
            // The masonry fields on old factory shells are interrupted by
            // separate window/door draws. Keep piers at the two ends only.
            if !out.room(32) || p.across.normalize().dot(p.down).abs() > 0.014 {
                continue;
            }
            let shell = Masonry {
                center: p.origin + (p.down + p.across) * 0.5,
                normal: p.normal,
                right: Vec3::Y.cross(p.normal).normalize(),
            };
            let h = p.down.length();
            for sign in [-1., 1.] {
                let x = sign * (p.across.length() * 0.5 - 0.155);
                shell.stone(
                    out,
                    Vec2::new(x, 0.),
                    [0.21; 2],
                    h - 0.045,
                    0.107,
                    Vec3::new(0.113, 0.093, 0.082),
                );
                shell.stone(
                    out,
                    Vec2::new(x, h * 0.5 - 0.14),
                    [0.235, 0.292],
                    0.234,
                    0.159,
                    Vec3::new(0.188, 0.167, 0.132),
                );
            }
            continue;
        }
        if !out.room(12 * (count + 2)) {
            continue;
        }
        let head = p.origin + p.down.normalize() * 0.079;
        out.rail(
            head,
            head + p.across,
            p.normal,
            0.151,
            0.132,
            Vec3::new(0.162, 0.178, 0.18),
        );
        for i in 0..=count {
            let u = (i as f32 + 0.04) / (count as f32 + 0.08);
            let a = p.origin + p.across * u;
            out.rail(
                a,
                a + p.down,
                p.normal,
                0.138,
                0.10,
                Vec3::new(0.106, 0.129, 0.141),
            );
        }
    }
}
