//! Raised courses and pressed sheet profiles on verified solid bays.
//! Both triangles must describe the same painted rectangle. A window,
//! chamfer, UV cut or open end breaks the fit before anything is emitted.
use super::{
    key, Edge, EnvironmentAlpha, HashMap, Key, Mesh, Style, Sweep, Vec2, Vec3, Vertex, COPING,
    FLASHING, ROLL,
};
use glam::Vec4;

pub(super) fn build(
    m: &mut Mesh,
    style: Style,
    edges: &[Edge],
    joints: &HashMap<Key, Vec<usize>>,
    budget: usize,
) {
    let src = m.environment.as_ref().unwrap();
    let atlas = src.atlas.as_ref();
    if !matches!(
        style,
        Style::Masonry | Style::Metal | Style::Timber | Style::Plaster
    ) || ![
        "BRICK",
        "WALL",
        "SIDING",
        "CORRUG",
        "GALV",
        "WHOUSE_METAL",
        "WOOD_PLANK",
        "HERITAGE",
        "CONCRETE",
        "CONCRET_",
        "WAREHOUSEL",
    ]
    .iter()
    .any(|s| atlas.contains(s))
        || [
            "DOOR", "GLASS", "GRAF", "WINDOW", "MURAL", "DECAL", "WINA", "WINB", "RAIL", "SIGN",
        ]
        .iter()
        .any(|s| atlas.contains(s))
        || (src.alpha == EnvironmentAlpha::Cutout
            && m.texture.rgba.chunks_exact(4).any(|p| p[3] < 250))
    {
        return;
    }
    let limit = m.vertices.len() + budget;
    let ribs = style == Style::Metal;
    for &e in edges {
        if m.vertices.len() + 12 > limit {
            break;
        }
        if e.normal.y.abs() > 0.08 || e.length < 1.3 || e.altitude < 1.25 {
            continue;
        }
        if ribs {
            if e.inward.y.abs() > 0.006 || e.inward.dot(Vec3::Y.cross(e.normal)) < 0.99 {
                continue;
            }
        } else if e.inward.y < 0.9999 {
            continue;
        }
        let [a, b, c] = e.index.map(|i| m.vertices[i as usize]);
        let at = |v: Vertex| Vec3::from(v.position);
        let uv = |v: Vertex| Vec2::from(v.uv);
        let direction = (at(b) - at(a)) / e.length;
        let projection = (at(c) - at(a)).dot(direction);
        if projection.abs().min((projection - e.length).abs()) > 0.003 {
            continue;
        }
        let other = if projection < e.length * 0.5 { b } else { a };
        // C can be a fan centre, and therefore absent from the boundary.
        let Some(candidates) = joints.get(&key(at(c))) else {
            continue;
        };
        let Some([upper_left, upper_right]) = candidates.iter().find_map(|&k| {
            let opposite = edges[k];
            if opposite.inward.dot(e.inward) > -0.9999 || opposite.normal.dot(e.normal) < 0.9999 {
                return None;
            }
            let [v, w, shared] = opposite.index.map(|i| m.vertices[i as usize]);
            if at(other).distance(at(shared)) > 0.003 || uv(other).distance(uv(shared)) > 0.001 {
                return None;
            }
            let [l, r] = if direction.dot(at(w) - at(v)) > 0. {
                [v, w]
            } else {
                [w, v]
            };
            let rise = e.inward * e.altitude;
            if (at(a) + rise).distance(at(l)) > 0.003
                || (at(b) + rise).distance(at(r)) > 0.003
                || (uv(b) - uv(a)).distance(uv(r) - uv(l)) > 0.003
                || uv(c).distance(if projection < e.length * 0.5 {
                    uv(l)
                } else {
                    uv(r)
                }) > 0.001
            {
                return None;
            }
            Some([l, r])
        }) else {
            continue;
        };
        // Keep fold spacing physical. Omit the entire bay if the remaining
        // budget cannot pay for all its ribs or the paired plinth courses.
        let boarding = style == Style::Timber;
        let count = if ribs {
            (e.altitude / 0.88).round().max(2.) as usize
        } else if boarding {
            (e.altitude / 0.28).round().max(3.) as usize
        } else if e.altitude > 2.6 {
            2
        } else {
            1
        };
        let (width, depth, section) = if ribs {
            (0.096, 0.047, FLASHING)
        } else if boarding {
            (0.060, 0.021, ROLL)
        } else {
            (0.179, 0.062, COPING)
        };
        if count > (limit - m.vertices.len()) / (section.len() * 2) {
            continue;
        }
        let margin = if ribs || boarding { 0.12 } else { 0.17 };
        let uv_shift = [uv(upper_left) - uv(a), uv(upper_right) - uv(b)];
        for i in 0..count {
            let offset = if ribs || boarding {
                (i + 1) as f32 * e.altitude / (count + 1) as f32 - width * 0.5
            } else if i == 0 {
                0.42
            } else {
                e.altitude - 0.68
            };
            let t = offset / e.altitude;
            let station = |s: f32| {
                let color = |v: Vertex| Vec4::from(v.color);
                Vertex {
                    position: (at(a).lerp(at(b), s) + e.inward * offset).to_array(),
                    uv: (uv(a).lerp(uv(b), s) + uv_shift[0].lerp(uv_shift[1], s) * t).to_array(),
                    color: color(a)
                        .lerp(color(b), s)
                        .lerp(color(upper_left).lerp(color(upper_right), s), t)
                        .to_array(),
                    normal: e.normal.to_array(),
                }
            };
            let s = margin / e.length;
            Sweep {
                ends: [station(s), station(1. - s)],
                normal: e.normal,
                inward: e.inward,
                width,
                depth,
                section,
                travel: [e.inward * width; 2],
                texel: uv_shift.map(|d| d * (width / e.altitude)),
            }
            .write(m);
        }
    }
}
