//! Reconstruct the envelope inside each original material draw. These are
//! permanent surfaces, so losing an optional detail batch can't expose a hole.
//! Boundary positions, UVs, source identities and gameplay meshes stay put.
use super::super::{panes, EnvironmentAlpha};
use super::{Mesh, Pane, Panel, Vec2, Vec3, Vec4, Vertex};
use std::{collections::HashMap, sync::Arc};
#[path = "roofs.rs"]
mod roofs;

// At most 1 MiB more base geometry even in an entire block of high-rises.
const SECTOR: usize = 14_336;
const DRAW: usize = 1_792;
type Masks = HashMap<(*const u8, u32, u32, Arc<str>), Vec<Pane>>;

#[derive(Clone, Copy, PartialEq)]
enum Finish {
    Glass,
    Sheet,
    Block,
    Roof,
    Scaffold,
    Support,
    Construction,
}

fn finish(mesh: &Mesh) -> Option<Finish> {
    let src = mesh.environment.as_ref()?;
    let solid = mesh.name.split(':').nth(2)?;
    if !solid.starts_with("XB_")
        || mesh.transparent
        || src.model_lods.is_some()
        || mesh.name.ends_with(":m63")
        || mesh.name.ends_with(":breaker")
        || solid.contains("BRIDGE")
        || solid.contains("TUNNEL")
        || solid.contains("OVERPASS")
        || solid.contains("FENCE")
        || mesh.indices.len() < 6
    {
        return None;
    }
    let atlas = src.atlas.as_ref();
    if solid.starts_with("XB_SCAFFOLD") && atlas.starts_with("ARC_CROSSBEAM_") {
        return Some(Finish::Scaffold);
    }
    if solid.starts_with("XB_BEACHBUILD03CSUPPORT_")
        || solid.starts_with("XB_CONDOPILLAR")
        || solid.starts_with("XB_SEAFOODPLACESUPPORT_")
    {
        return Some(Finish::Support);
    }
    if (solid.starts_with("XB_CONSUNIT")
        && matches!(atlas, "ARC_OLDCONSA_WALLA_LL" | "ARC_OLDCONSA_PILLARA_LL"))
        || (solid.starts_with("XB_SCAFFOLDWALL") && atlas == "ARC_WHOUSE_METAL_01")
    {
        return Some(Finish::Construction);
    }
    if src.alpha == EnvironmentAlpha::Cutout
        && mesh.texture.rgba.chunks_exact(4).any(|p| p[3] < 250)
    {
        return None;
    }
    if atlas.contains("AWNING") || atlas.contains("STRIPB") || atlas == "ARC_LB_STRIP" {
        return None;
    }
    if src.alpha == EnvironmentAlpha::Glazing {
        // Colonial clapboard sheets split closed shutters across adjacent
        // UV islands. A recess on either island bends the shutter and tears
        // the siding behind it. Keep the fitted sash trim on the outer wall.
        if atlas.starts_with("ARC_COLONIALHSE") && atlas.contains("WINDOW") {
            return None;
        }
        return Some(Finish::Glass);
    }
    let role = crate::environment_treatment(mesh);
    if role == "roof" || atlas.contains("ROOF") || atlas.contains("SHINGLE") {
        Some(Finish::Roof)
    } else if matches!(role, "siding" | "metal") {
        Some(Finish::Sheet)
    } else if matches!(
        role,
        "brick" | "concrete" | "stone" | "wood" | "plaster" | "storefront"
    ) || atlas.contains("WALL")
        || atlas.contains("BASE")
    {
        Some(Finish::Block)
    } else {
        None
    }
}

pub(in crate::environment_geometry) fn rebuild(
    meshes: &mut [Mesh],
    masks: &mut Masks,
    additions: &mut Vec<Mesh>,
) {
    let mut counts = HashMap::new();
    let mut work = Vec::new();
    for (i, m) in meshes.iter().enumerate() {
        let Some(style) = finish(m) else { continue };
        let src = m.environment.as_ref().unwrap();
        let count = counts.entry((src.scene, src.placement)).or_insert(0usize);
        // Give each placement a chance before returning for secondary draws.
        work.push((*count, i, style));
        *count += 1;
    }
    work.sort_by_key(|v| v.0);
    let mut remaining = SECTOR - roofs::build(meshes, additions, SECTOR / 3);
    let mut funded = std::collections::HashSet::new();
    for (_, i, style) in work {
        if remaining < 16 {
            break;
        }
        let mesh = &mut meshes[i];
        let start = mesh.vertices.len();
        let src = mesh.environment.as_ref().unwrap();
        let key = (src.scene, src.placement);
        let waiting = counts.len() - funded.len();
        // A support is atomic: all eight source triangles need their
        // full 17-vertex taper, including in the dense waterfront sectors.
        let minimum = if style == Finish::Support { 8 * 17 } else { 96 };
        let share = (remaining / waiting.max(1)).clamp(minimum, DRAW);
        let budget = remaining.min(share);
        if style == Finish::Scaffold {
            scaffold(mesh, budget);
        } else if style == Finish::Support {
            support(mesh, budget);
        } else if style == Finish::Roof {
            roofs::soffits(mesh, budget);
        } else {
            let mask: &[Pane] = if style == Finish::Glass {
                let src = mesh.environment.as_ref().unwrap();
                let t = &mesh.texture;
                masks
                    .entry((t.rgba.as_ptr(), t.width, t.height, src.atlas.clone()))
                    .or_insert_with(|| panes(t, &src.atlas))
            } else {
                &[]
            };
            walls(mesh, style, mask, budget);
        }
        remaining -= mesh.vertices.len() - start;
        if mesh.vertices.len() > start {
            funded.insert(key);
        }
    }
}

// Repair UV rotations and mirrored Y on solid walls. All four positions
// are tested in metres. Never span a physical or material seam.
fn rectangle(mesh: &Mesh, ix: &[u32]) -> Option<Panel> {
    let mut v = [0, 1, 2, 3, 4, 5].map(|j| mesh.vertices[ix[j] as usize]);
    let mut corner = [v[0]; 4];
    let p = v.map(|v| Vec3::from(v.position));
    let [a, b, c] = [p[0], p[1], p[2]];
    let mut n = (b - a).cross(c - a).try_normalize()?;
    if n.y.abs() > 0.008 {
        return None;
    }
    let right = Vec3::Y.cross(n).normalize();
    let projected = p.map(|p| Vec2::new((p - a).dot(right), a.y - p.y));
    let lo = projected[0].min(projected[1]).min(projected[2]);
    let hi = projected[0].max(projected[1]).max(projected[2]);
    if (hi - lo).min_element() < 1.2 {
        return None;
    }
    let mut seen = [0u8; 2];
    for (i, v) in v.iter_mut().enumerate() {
        let f = (projected[i] - lo) / (hi - lo);
        let rounded = f.round();
        if rounded.min_element() < 0.
            || rounded.max_element() > 1.
            || ((f - rounded) * (hi - lo)).length() > 0.025
            || (p[i] - a).dot(n).abs() > 0.014
        {
            return None;
        }
        let k = rounded.x as usize + 2 * rounded.y as usize;
        let bit = 1 << k;
        if seen[i / 3] & bit != 0
            || (seen[0] & bit != 0 && (v.position != corner[k].position || v.uv != corner[k].uv))
        {
            return None;
        }
        corner[k] = *v;
        seen[i / 3] |= bit;
    }
    if !matches!(seen[0] & seen[1], 0b0110 | 0b1001) {
        return None;
    }
    let [u, v, w, x] = corner.map(|v| Vec2::from(v.uv));
    if (v - u + w - x).length() > 0.025 {
        return None;
    }
    let [origin, r, d, _] = corner.map(|v| Vec3::from(v.position));
    if n.dot(corner.iter().map(|v| Vec3::from(v.normal)).sum()) < 0. {
        n = -n;
    }
    Some(Panel {
        corners: corner,
        lo,
        hi,
        origin,
        across: r - origin,
        down: d - origin,
        normal: n,
        reverse: true,
    })
}

struct Grid {
    x: Vec<f32>,
    y: Vec<f32>,
    // Physical coordinates from the top left, in metres.
    holes: Vec<Pane>,
    depth: f32,
}

impl Grid {
    fn new(p: &Panel, size: Vec2, style: Finish, mask: &[Pane]) -> Option<Self> {
        let mut g = Self {
            x: vec![0., size.x],
            y: vec![0., size.y],
            holes: Vec::new(),
            depth: 0.,
        };
        if style == Finish::Glass && !mask.is_empty() {
            // Cut the original glass into the wall. A four-centimetre angled
            // reveal carries the original UV to the back of the opening.
            let scale = size / (p.hi - p.lo);
            for row in p.lo.y.floor() as i32..p.hi.y.ceil() as i32 {
                for col in p.lo.x.floor() as i32..p.hi.x.ceil() as i32 {
                    let tile = Vec2::new(col as f32, row as f32);
                    for pane in mask {
                        let lo = (pane.lo + tile - p.lo) * scale;
                        let hi = (pane.hi + tile - p.lo) * scale;
                        let span = hi - lo;
                        if lo.min_element() < 0.008
                            || (size - hi).min_element() < 0.008
                            || !(0.34..=8.5).contains(&span.x)
                            || !(0.58..=6.0).contains(&span.y)
                        {
                            continue;
                        }
                        g.x.extend([lo.x, lo.x + 0.043, hi.x - 0.043, hi.x]);
                        g.y.extend([lo.y, lo.y + 0.043, hi.y - 0.043, hi.y]);
                        g.holes.push(Pane { lo, hi });
                        if g.holes.len() > 72 {
                            return None;
                        }
                    }
                }
            }
            if g.holes.is_empty() {
                return None;
            }
            g.depth = 0.18;
        } else {
            // Full panels keep a load-bearing outer ring. An inset skin
            // joins the foundation to the head beam with raked returns.
            let sheet = style == Finish::Sheet;
            let bays = if style == Finish::Glass {
                1.
            } else if sheet {
                (size.x / 0.92).round().clamp(2., 18.)
            } else {
                (size.x / 5.4).round().clamp(1., 8.)
            } as usize;
            let dx = size.x / bays as f32;
            let (post, bevel) = if sheet { (0.046, 0.070) } else { (0.14, 0.105) };
            for i in 0..bays {
                let x = i as f32 * dx;
                let y = if sheet { 0.105 } else { 0.21 };
                let base = if sheet { 0.31 } else { 0.49 };
                let lo = Vec2::new(x + post, y);
                let hi = Vec2::new(x + dx - post, size.y - base);
                g.x.extend([lo.x, lo.x + bevel, hi.x - bevel, hi.x]);
                g.holes.push(Pane { lo, hi });
                if i == 0 {
                    g.y.extend([lo.y, lo.y + 0.089, hi.y - 0.11, hi.y]);
                }
            }
            g.depth = if sheet {
                0.106
            } else if style == Finish::Glass {
                0.128
            } else {
                0.196
            };
        }
        for axis in [&mut g.x, &mut g.y] {
            axis.sort_unstable_by(f32::total_cmp);
            axis.dedup_by(|a, b| (*a - *b).abs() < 0.002);
        }
        Some(g)
    }
}

// Packed alpha scaffolding keeps the authored diagonals. Fit physical posts
// on shared corners and tie beams along the measured horizontal joints.
fn scaffold(mesh: &mut Mesh, budget: usize) {
    let t = &mesh.texture;
    let (w, h) = (t.width as usize, t.height as usize);
    if w < 3 || h < 3 || t.rgba.len() != w * h * 4 {
        return;
    }
    let Some(i) = (w + 1..(h - 1) * w).find(|&i| {
        i % w > 0
            && i % w < w - 1
            && [i - w, i, i + w]
                .into_iter()
                .all(|j| (j - 1..=j + 1).all(|k| t.rgba[k * 4 + 3] >= 224))
    }) else {
        return;
    };
    let uv = [
        (i % w) as f32 / w as f32 + 0.5 / w as f32,
        (i / w) as f32 / h as f32 + 0.5 / h as f32,
    ];
    // Only use the two legs of a right triangle. The longest edge is
    // the exporter diagonal. Work in 3D to handle tipped cranes and
    // horizontal trusses without joining disconnected stacked modules.
    let mut edges = std::collections::BTreeMap::new();
    for tri in mesh.indices.chunks_exact(3) {
        let p = [tri[0], tri[1], tri[2]].map(|k| Vec3::from(mesh.vertices[k as usize].position));
        let Some(j) = (0..3).find(|&i| {
            let a = p[(i + 1) % 3] - p[i];
            let b = p[(i + 2) % 3] - p[i];
            a.length() > 0.33 && b.length() > 0.33 && a.normalize().dot(b.normalize()).abs() < 0.065
        }) else {
            continue;
        };
        let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
        for k in [1, 2] {
            let (a, b) = (p[j], p[(j + k) % 3]);
            if a.distance(b) > 12. {
                continue;
            }
            let mut key = [a, b].map(|v| (v * 100.).round().as_ivec3().to_array());
            key.sort_unstable();
            let entry = edges.entry(key).or_insert((a, b, normal, 0));
            if normal.dot(entry.2).abs() < 0.55 {
                entry.3 = -1;
            } else if entry.3 >= 0 {
                entry.3 += 1;
            }
        }
    }
    if edges.len() < 4 || budget < 32 {
        return;
    }
    let mut members: Vec<_> = edges.into_values().collect();
    // Corners and boundary members before intermediate ties.
    members.sort_by_key(|e| e.3);
    for (a, b, _, rank) in members.into_iter().take(budget / 8) {
        let axis = (b - a).normalize();
        let u = axis
            .cross(if axis.y.abs() > 0.91 {
                Vec3::X
            } else {
                Vec3::Y
            })
            .normalize();
        let v = axis.cross(u).normalize();
        let r = if rank <= 0 { 0.052 } else { 0.037 };
        let start = mesh.vertices.len() as u32;
        for (j, n) in [u + v, v - u, -u - v, u - v].into_iter().enumerate() {
            for p in [a, b] {
                mesh.vertices.push(Vertex {
                    position: (p + n * r).to_array(),
                    normal: n.normalize().to_array(),
                    uv,
                    color: [0.64, 0.66, 0.67, 1.],
                });
            }
            let l = start + j as u32 * 2;
            let r = start + ((j as u32 + 1) % 4) * 2;
            mesh.indices.extend([l, r, l + 1, l + 1, r, r + 1]);
        }
    }
}

/// Turn an isolated square pile into a tapered post with a bearing plate,
/// foot and collar. Work on each original side triangle to preserve UV seams.
fn support(mesh: &mut Mesh, budget: usize) {
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for &i in &mesh.indices {
        let p = Vec3::from(mesh.vertices[i as usize].position);
        lo = lo.min(p);
        hi = hi.max(p);
    }
    let size = hi - lo;
    if !(0.06..2.8).contains(&size.x)
        || !(0.06..2.8).contains(&size.z)
        || size.y < 1.6
        || size.y < size.x.max(size.z) * 1.5
    {
        return;
    }
    let center = (lo + hi) * 0.5;
    let mut sides = Vec::new();
    for (i, t) in mesh.indices.chunks_exact(3).enumerate() {
        let v = [t[0], t[1], t[2]].map(|n| mesh.vertices[n as usize]);
        let heights = v.map(|v| v.position[1]);
        if heights.iter().any(|&h| (h - lo.y).min(hi.y - h) > 0.01) {
            return;
        }
        let Some(j) = (0..3).find(|&j| (heights[j] - heights[(j + 1) % 3]).abs() < 0.01) else {
            return;
        };
        if (heights[j] - heights[(j + 2) % 3]).abs() < 0.01 {
            continue;
        }
        sides.push((i * 3, [v[j], v[(j + 1) % 3], v[(j + 2) % 3]]));
    }
    if sides.len() != 8 || sides.len() * 17 > budget {
        return;
    }
    let mut levels: [(f32, f32, f32); 9] = [
        (0., 1., 0.77),
        (0.012, 1.16, 0.67),
        (0.078, 1.16, 0.86),
        (0.092, 1.02, 0.78),
        (0.13, 0.94, 0.93),
        (0.88, 0.94, 1.),
        (0.919, 1.09, 0.81),
        (0.986, 1.09, 0.94),
        (1., 1., 1.),
    ];
    for (at, [a, b, c]) in sides {
        if (a.position[1] < c.position[1]) != (levels[0].0 == 0.) {
            levels.reverse();
        }
        let base = mesh.vertices.len() as u32;
        for (j, &(t, r, shade)) in levels.iter().enumerate() {
            let f = if a.position[1] < c.position[1] {
                t
            } else {
                1. - t
            };
            for v in [a, b] {
                let mut p = Vec3::from(v.position).lerp(Vec3::from(c.position), f);
                let radial = (p - center) * Vec3::new(1., 0., 1.);
                p += radial * (r - 1.);
                let uv = Vec2::from(v.uv).lerp(Vec2::from(c.uv), f);
                let color = Vec4::from(v.color).lerp(Vec4::from(c.color), f)
                    * Vec4::new(shade, shade, shade, 1.);
                let normal = Vec3::from(v.normal)
                    .lerp(Vec3::from(c.normal), f)
                    .try_normalize()
                    .unwrap_or(Vec3::Y);
                mesh.vertices.push(Vertex {
                    position: p.to_array(),
                    normal: normal.to_array(),
                    uv: uv.to_array(),
                    color: color.to_array(),
                });
                if j + 1 == levels.len() {
                    break;
                }
            }
            if j == 0 {
                continue;
            }
            let i = base + (j as u32 - 1) * 2;
            if j == 1 {
                mesh.indices[at..at + 3].copy_from_slice(&[i, i + 1, i + 2]);
            } else {
                mesh.indices.extend([i, i + 1, i + 2]);
            }
            if j + 1 < levels.len() {
                mesh.indices.extend([i + 2, i + 1, i + 3]);
            }
        }
    }
}

fn walls(mesh: &mut Mesh, style: Finish, mask: &[Pane], budget: usize) {
    let original = mesh.indices.len();
    let limit = mesh.vertices.len() + budget;
    let mut i = 0;
    while i + 6 <= original && mesh.vertices.len() + 16 <= limit {
        let start = i;
        let pair = &mesh.indices[i..i + 6];
        i += 3;
        let construction = style == Finish::Construction;
        let projected = Panel::fit(mesh, pair, construction);
        let may_cut = projected.is_some() && !mask.is_empty();
        let Some(panel) = projected.or_else(|| rectangle(mesh, pair)) else {
            continue;
        };
        let size = Vec2::new(panel.across.length(), panel.down.length());
        let (tilt, min_width, min_area) = if construction {
            (0.12, 0.87, 1.9)
        } else {
            (0.018, 1.24, 3.5)
        };
        if panel.normal.y.abs() > tilt
            || !(min_width..=70.).contains(&size.x)
            || !(1.45..=47.).contains(&size.y)
            || size.x * size.y < min_area
        {
            continue;
        }
        // On continuous ribbon windows and rotated UV islands, set the
        // entire bay into its own structural frame. Don't infer openings
        // beyond the edge of the reference panel.
        let fitted = if may_cut {
            Grid::new(&panel, size, style, mask)
        } else {
            None
        };
        let Some(grid) = fitted
            .filter(|g| mesh.vertices.len() + g.x.len() * g.y.len() <= limit)
            .or_else(|| Grid::new(&panel, size, style, &[]))
        else {
            continue;
        };
        let nx = grid.x.len();
        let ny = grid.y.len();
        if mesh.vertices.len() + nx * ny > limit {
            continue;
        }
        i += 3;
        let base = mesh.vertices.len();
        let [a, b, c, d] = panel.corners;
        let pos = |v: Vertex| Vec3::from(v.position);
        let tex = |v: Vertex| Vec2::from(v.uv);
        let paint = |v: Vertex| Vec4::from(v.color);
        for &y in &grid.y {
            for &x in &grid.x {
                let st = Vec2::new(x, y);
                let (s, t) = (x / size.x, y / size.y);
                let depth = if grid.holes.iter().any(|hole| {
                    (st - hole.lo).min_element() > 0.003 && (hole.hi - st).min_element() > 0.003
                }) {
                    grid.depth
                } else {
                    0.
                };
                let p = pos(a).lerp(pos(b), s).lerp(pos(c).lerp(pos(d), s), t);
                let uv = tex(a).lerp(tex(b), s).lerp(tex(c).lerp(tex(d), s), t);
                let color = paint(a)
                    .lerp(paint(b), s)
                    .lerp(paint(c).lerp(paint(d), s), t);
                let shade = if depth > 0. { 0.84 } else { 1. };
                mesh.vertices.push(Vertex {
                    position: (p - panel.normal * depth).to_array(),
                    normal: panel.normal.to_array(),
                    uv: uv.to_array(),
                    color: (color * Vec4::new(shade, shade, shade, 1.)).to_array(),
                });
            }
        }
        let winding = panel.across.cross(panel.down).dot(panel.normal).signum();
        for row in 0..ny {
            for col in 0..nx {
                let j = base + row * nx + col;
                let point = |k: usize| Vec3::from(mesh.vertices[k].position);
                let p = point(j);
                let diff = |prev: usize, next: usize| {
                    (point(next) - p).normalize_or_zero() + (p - point(prev)).normalize_or_zero()
                };
                let du = diff(j - usize::from(col > 0), j + usize::from(col + 1 < nx));
                let dv = diff(
                    j - usize::from(row > 0) * nx,
                    j + usize::from(row + 1 < ny) * nx,
                );
                mesh.vertices[j].normal = (du.cross(dv) * winding)
                    .try_normalize()
                    .unwrap_or(panel.normal)
                    .to_array();
                if col + 1 == nx || row + 1 == ny {
                    continue;
                }
                let a = j as u32;
                let b = (j + nx) as u32;
                let mut cell = [a, a + 1, b, b, a + 1, b + 1];
                if panel.reverse {
                    cell.reverse();
                }
                if j == base {
                    mesh.indices[start..start + 6].copy_from_slice(&cell);
                } else {
                    mesh.indices.extend(cell);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shell(half: f32) -> Mesh {
        let mut mesh = Mesh {
            environment: None,
            name: String::new(),
            vertices: vec![],
            indices: vec![],
            texture: crate::Texture {
                width: 8,
                height: 8,
                rgba: Arc::from([255; 256]),
            },
            tint: [1.; 4],
            transparent: false,
        };
        let ring = [(-1., -1.), (-1., 1.), (1., 1.), (1., -1.)]
            .map(|(x, z)| Vec3::new(x * half, 0., z * half));
        for i in 0..4 {
            let a = ring[i];
            let b = ring[(i + 1) % 4];
            let normal = (b - a).cross(Vec3::Y).normalize();
            let base = mesh.vertices.len() as u32;
            for (p, uv) in [
                (a, [0., 1.]),
                (b, [1., 1.]),
                (b + Vec3::Y * 4., [1., 0.]),
                (a + Vec3::Y * 4., [0., 0.]),
            ] {
                mesh.vertices.push(Vertex {
                    position: p.to_array(),
                    uv,
                    color: [1.; 4],
                    normal: normal.to_array(),
                });
            }
            mesh.indices.extend([0, 1, 2, 2, 3, 0].map(|i| i + base));
        }
        mesh
    }

    fn check(mesh: &Mesh) {
        for v in &mesh.vertices {
            assert!(Vec3::from(v.position).is_finite());
            assert!(Vec3::from(v.normal).is_normalized());
        }
        for t in mesh.indices.chunks_exact(3) {
            let [a, b, c] =
                [t[0], t[1], t[2]].map(|i| Vec3::from(mesh.vertices[i as usize].position));
            assert!((b - a).cross(c - a).length_squared() > 1e-15);
        }
    }

    #[test]
    fn only_a_single_closed_upper_wall_ring_receives_a_deck() {
        let mut m = shell(4.);
        let (ring, existing) = roofs::perimeter(&[&m]).unwrap();
        assert!(!existing);
        for seed in 0..5 {
            let mut roof = shell(1.);
            roof.indices.clear();
            roof.vertices.clear();
            roofs::build_roof(&mut roof, &ring, false, seed);
            check(&roof);
            assert!(roof.vertices.len() <= 300 + 17 * ring.len());
            assert!(roof
                .vertices
                .iter()
                .all(|v| v.position[0].abs() <= 4. && v.position[2].abs() <= 4.));
        }
        m.indices.extend([3, 2, 6, 6, 10, 3]);
        assert!(roofs::perimeter(&[&m]).unwrap().1);
        m.indices.truncate(18);
        assert!(roofs::perimeter(&[&m]).is_none());
        assert!(roofs::perimeter(&[&shell(4.), &shell(3.)]).is_none());
    }

    #[test]
    fn glazing_is_recessed_only_inside_the_original_opening() {
        let mut m = shell(3.);
        let opening = [Pane {
            lo: Vec2::splat(0.25),
            hi: Vec2::splat(0.75),
        }];
        let original = m.indices.clone();
        walls(&mut m, Finish::Glass, &opening, 35);
        assert_eq!(m.indices, original);
        walls(&mut m, Finish::Glass, &opening, 36);
        assert_eq!(m.vertices.len(), 16 + 36);
        assert_eq!(&m.indices[6..24], &original[6..]);
        let mut inner = 0;
        for v in &m.vertices[16..] {
            let [s, t] = v.uv;
            if s > 0.25 && s < 0.75 && t > 0.25 && t < 0.75 {
                assert!((v.position[0] + 2.82).abs() < 0.0001);
                inner += 1;
            } else {
                assert!((v.position[0] + 3.).abs() < 0.0001);
            }
        }
        assert_eq!(inner, 4);
        check(&m);
    }

    #[test]
    fn posts_keep_foot_and_bearing_height_and_one_complete_profile() {
        let mut m = shell(0.05);
        support(&mut m, 135);
        assert_eq!(m.vertices.len(), 16);
        support(&mut m, 136);
        assert_eq!(m.vertices.len(), 152);
        assert!(m
            .vertices
            .iter()
            .all(|v| (0.0..=4.).contains(&v.position[1])));
        check(&m);
    }

    #[test]
    fn scaffold_keeps_source_cutouts_and_only_places_connected_steel() {
        let mut m = shell(1.);
        let old = m.indices.clone();
        scaffold(&mut m, 96);
        assert_eq!(&m.indices[..old.len()], &old);
        assert_eq!(m.vertices.len(), 16 + 96);
        check(&m);
        m.texture.rgba = Arc::from([0; 256]);
        scaffold(&mut m, 96);
        assert_eq!(m.vertices.len(), 16 + 96);
    }
}
