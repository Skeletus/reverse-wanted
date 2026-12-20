//! Short stone ledges for individual windows in the original low-rise atlases.
use super::{Mesh, Vertex};
use glam::Vec3;

// Pixel bounds (left, right, bottom) measured on the format-5 reflection masks.
// Keep paired panes together and omit doors, blinds, and full-height glazing.
fn openings(atlas: &str) -> &'static [(usize, usize, usize)] {
    match atlas {
        "ARC_LB_BBUILDING01" => &[(43, 86, 144), (158, 203, 144)],
        "ARC_LB_BBUILDING03" => &[(21, 97, 94), (158, 215, 94)],
        "ARC_LB_WALLP" => &[(45, 77, 107), (130, 162, 107)],
        "ARC_LB_WALLW01_JG" => &[(48, 78, 92)],
        "ARC_LB_WALLW01" => &[(27, 42, 89), (94, 109, 89)],
        "ARC_LB_WALLW_JG" => &[(48, 67, 99), (118, 138, 99), (191, 209, 99)],
        "ARC_LB_WALLG" | "ARC_LB_WALLG_02" => &[(30, 57, 65), (99, 125, 65), (31, 57, 133)],
        "ARC_LB_SLUMBLOCK_J_AL" => &[(10, 56, 125), (99, 146, 125), (11, 56, 227), (99, 147, 227)],
        "ARC_LB_WALL02" => &[
            (50, 80, 66),
            (132, 162, 66),
            (46, 82, 137),
            (129, 166, 137),
            (44, 82, 240),
            (129, 166, 240),
        ],
        "ARC_LI_STWN23" => &[(76, 104, 75), (121, 145, 75)],
        "ARC_CP_POLICEWALL" => &[(104, 147, 141)],
        _ => &[],
    }
}

pub(super) fn add(mesh: &mut Mesh) {
    let Some((_, atlas)) = mesh.name.rsplit_once('@') else {
        return;
    };
    let t = &mesh.texture;
    if (t.width, t.height) != (256, 256) || t.rgba.len() != 256 * 256 * 4 {
        return;
    }
    let original = mesh.indices.len();
    let mut sections = 0;
    for &(left, right, bottom) in openings(atlas) {
        // Validate the boundary cheaply. A solid alpha fallback is not a mask.
        let glass = |x: usize, y: usize| mesh.texture.rgba[(y * 256 + x) * 4 + 3] >= 48;
        if !(left..right)
            .step_by(3)
            .any(|x| glass(x, bottom - 6) && !glass(x, bottom + 4))
        {
            continue;
        }
        for i in (0..original).step_by(3) {
            let tri = [i, i + 1, i + 2].map(|j| mesh.vertices[mesh.indices[j] as usize]);
            let [a, b, c] = tri.map(|v| Vec3::from(v.position));
            let Some(mut n) = (b - a).cross(c - a).try_normalize() else {
                continue;
            };
            if n.y.abs() > 0.08 {
                continue;
            }
            if n.dot(tri.iter().map(|v| Vec3::from(v.normal)).sum()) < 0. {
                n = -n;
            }
            let v0 = tri.iter().map(|v| v.uv[1]).fold(f32::INFINITY, f32::min);
            let v1 = tri
                .iter()
                .map(|v| v.uv[1])
                .fold(f32::NEG_INFINITY, f32::max);
            if v1 - v0 > 16. {
                continue;
            }
            for row in v0.floor() as i32..v1.ceil() as i32 {
                let y = row as f32 + (bottom + 2) as f32 / 256.;
                // Half-open edge crossings split each repeated sill at wall
                // boundaries and triangle diagonals without overlapping faces.
                let Some([(u, start), (end_u, end)]) = slice(&tri, y) else {
                    continue;
                };
                let span = end_u - u;
                if !(0.0001..32.).contains(&span) {
                    continue;
                }
                let tangent = (end - start) / span;
                let width = tangent.length() * (right - left) as f32 / 256.;
                if !(0.4..4.).contains(&width) || tangent.y.abs() > 0.05 * tangent.length() {
                    continue;
                }
                for col in u.floor() as i32..end_u.ceil() as i32 {
                    let from = col as f32 + (left - 3) as f32 / 256.;
                    let to = col as f32 + (right + 3) as f32 / 256.;
                    let lo = u.max(from);
                    let hi = end_u.min(to);
                    if lo < hi {
                        ledge(
                            mesh,
                            start + tangent * (lo - u),
                            start + tangent * (hi - u),
                            n,
                            [lo == from, hi == to],
                        );
                        sections += 1;
                        if sections == 128 {
                            return;
                        }
                    }
                }
            }
        }
    }
}

fn slice(tri: &[Vertex; 3], y: f32) -> Option<[(f32, Vec3); 2]> {
    let mut cuts = [(0., Vec3::ZERO); 2];
    let mut count = 0;
    for (p, q) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
        if (p.uv[1] > y) == (q.uv[1] > y) {
            continue;
        }
        let f = (y - p.uv[1]) / (q.uv[1] - p.uv[1]);
        cuts[count] = (
            p.uv[0] + f * (q.uv[0] - p.uv[0]),
            Vec3::from(p.position).lerp(q.position.into(), f),
        );
        count += 1;
    }
    if cuts[0].0 > cuts[1].0 {
        cuts.swap(0, 1);
    }
    (count == 2).then_some(cuts)
}

fn ledge(mesh: &mut Mesh, mut a: Vec3, mut b: Vec3, n: Vec3, mut cap: [bool; 2]) {
    if (b - a).cross(Vec3::Y).dot(n) < 0. {
        std::mem::swap(&mut a, &mut b);
        cap.reverse();
    }
    let base = mesh.vertices.len() as u32;
    for (depth, drop, normal) in [
        (0., 0., Vec3::Y),
        (0.105, 0., Vec3::Y),
        (0.13, 0.025, n),
        (0.13, 0.095, n),
        (0., 0.11, -Vec3::Y),
    ] {
        for p in [a, b] {
            mesh.vertices.push(Vertex {
                position: (p + n * (depth - 0.012) - Vec3::Y * (drop + 0.012)).to_array(),
                normal: normal.to_array(),
                color: [0.136, 0.123, 0.105, -1.],
                // Untextured trim uses UV for the distance fade displacement.
                uv: [n.x * depth, n.z * depth],
            });
        }
    }
    for i in [base, base + 2, base + 4, base + 6] {
        mesh.indices.extend([i, i + 2, i + 1, i + 1, i + 2, i + 3]);
    }
    // Leave internal cuts open, so adjacent segments never overlap.
    for i in [base + 2, base + 4, base + 6] {
        if cap[0] {
            mesh.indices.extend([base, i + 2, i]);
        }
        if cap[1] {
            mesh.indices.extend([base + 1, i + 1, i + 3]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall(alpha: u8) -> Mesh {
        let mut rgba = vec![0; 256 * 256 * 4];
        for y in 47..92 {
            for x in 48..78 {
                rgba[(y * 256 + x) * 4 + 3] = alpha;
            }
        }
        Mesh {
            environment: None,
            name: "101:52:XB_MST_GENL_2B_00:glassreflect@ARC_LB_WALLW01_JG".into(),
            vertices: [[-1., 0.27], [1., 0.27], [1., 1.], [-1., 1.]]
                .map(|[u, v]| Vertex {
                    position: [u * 6., (1. - v) * 6., 0.],
                    normal: Vec3::Z.to_array(),
                    uv: [u, v],
                    color: [1.; 4],
                })
                .to_vec(),
            indices: vec![0, 1, 2, 2, 3, 0],
            texture: super::super::Texture {
                width: 256,
                height: 256,
                rgba: rgba.into(),
            },
            tint: [1.; 4],
            transparent: false,
        }
    }

    #[test]
    fn repeated_mask_clips_to_both_triangles_and_projects_outward() {
        let mut mesh = wall(95);
        add(&mut mesh);
        let ledges = &mesh.vertices[4..];
        assert!(ledges
            .iter()
            .all(|v| v.color[3] == -1. && v.position[2] >= -0.012));
        // The negative tile crosses the diagonal. Its two widths must sum to
        // one complete sill, with no duplicated or missing part.
        let width: f32 = ledges
            .chunks_exact(10)
            .map(|s| s[1].position[0] - s[0].position[0])
            .sum();
        assert!((width - 2. * 36. / 256. * 6.).abs() < 1e-5);
        assert_eq!(ledges.len(), 30);
        assert!(mesh
            .indices
            .iter()
            .all(|&i| (i as usize) < mesh.vertices.len()));
    }

    #[test]
    fn absent_mask_and_horizontal_faces_do_not_get_trim() {
        let mut empty = wall(0);
        add(&mut empty);
        assert_eq!(empty.vertices.len(), 4);
        let mut floor = wall(95);
        for v in &mut floor.vertices {
            v.position.swap(1, 2);
        }
        add(&mut floor);
        assert_eq!(floor.vertices.len(), 4);
    }
}
