//! The baked panoramas concatenate unrelated blocks into one draw and
//! frequently omit the rear of a tower. Work in the wall's own frame,
//! never the bounds of an entire neighbourhood.
use super::{Mesh, Scene, Texture, Vertex};
use glam::Vec3;

pub(super) fn tower(atlas: &str) -> bool {
    atlas.starts_with("PAN_TC_BUILD") || matches!(atlas, "PAN_CP_CONDO2" | "PAN_CP_CONDO3")
}

#[derive(Clone, Copy)]
struct Wall {
    start: Vec3,
    right: Vec3,
    out: Vec3,
    width: f32,
    height: f32,
}

fn panel([a, b, c]: [Vec3; 3]) -> Option<Wall> {
    let edge = b - a;
    let width = edge.length();
    let height = a.y - c.y;
    if edge.y.abs() > 0.06 || !(7.0..=105.).contains(&width) || !(6.0..=300.).contains(&height) {
        return None;
    }
    let projected = c + Vec3::Y * height;
    if projected.distance(a).min(projected.distance(b)) > 0.15 {
        return None;
    }
    let right = Vec3::new(edge.x, 0., edge.z).normalize();
    Some(Wall {
        start: a,
        right,
        out: Vec3::Y.cross(right),
        width,
        height,
    })
}

// A panorama is seen through atmospheric scattering and usually covers
// only a few dozen pixels. Keep crisp broad piers and setback silhouettes.
fn block(m: &mut Mesh, axes: [Vec3; 3], center: Vec3, size: Vec3, tone: f32) {
    for (i, sign) in [(0, 1.), (0, -1.), (1, 1.), (2, 1.), (2, -1.)] {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        let n = axes[i] * sign;
        let mid = center + n * size[i] * 0.5;
        let u = axes[j] * size[j] * 0.5;
        let v = axes[k] * size[k] * 0.5 * sign;
        let base = m.vertices.len() as u32;
        for p in [mid - u - v, mid - u + v, mid + u + v, mid + u - v] {
            m.vertices.push(Vertex {
                position: p.into(),
                normal: n.into(),
                uv: [0.5; 2],
                color: [tone * 0.98, tone, tone * 1.04, 1.],
            });
        }
        m.indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
    }
}

fn fit(out: &mut Mesh, walls: &[Wall], limit: usize) {
    for &Wall {
        start,
        right,
        out: n,
        width,
        height,
    } in walls
    {
        if out.vertices.len() + 120 > limit {
            break;
        }
        let y = Vec3::Y;
        let axes = [right, y, n];
        let end = start + right * width;
        let mid = (start + end) * 0.5;
        let lip = (width * 0.021).clamp(0.26, 0.9);
        block(
            out,
            axes,
            mid + n * lip * 0.13,
            Vec3::new(width + lip, lip * 1.65, lip * 1.45),
            0.18,
        );
        if height < 18. || width < 12. {
            continue;
        }
        for x in [lip, width - lip] {
            block(
                out,
                axes,
                start + right * x - y * height * 0.5,
                Vec3::new(lip * 1.85, height, lip * 1.1),
                0.144,
            );
        }
        // Only infer a roof or lift enclosure when *both* side walls
        // return to the same depth. Never span an open street.
        let Some(l) = walls.iter().find(|w| {
            (w.start + w.right * w.width).distance(start) < 0.12 && w.right.dot(n) > 0.998
        }) else {
            continue;
        };
        let Some(r) = walls.iter().find(|w| {
            w.start.distance(end) < 0.12
                && w.right.dot(n) < -0.998
                && (l.width - w.width).abs() < 0.18
        }) else {
            continue;
        };
        let center = mid - n * r.width * 0.5;
        // Choose one wall per footprint, including three-sided rings.
        if walls
            .iter()
            .any(|w| w.start.distance(end - n * r.width) < 0.12 && w.right.dot(right) < -0.998)
            && !(n.x > 0. && n.z >= 0.)
        {
            continue;
        }
        if r.width < 12. {
            continue;
        }
        block(
            out,
            axes,
            center - y * 0.39,
            Vec3::new(width, 0.48, r.width),
            0.076,
        );
        let rise = (height * 0.038).clamp(1.2, 5.);
        block(
            out,
            axes,
            center + y * (rise * 0.5 - 0.23),
            Vec3::new(width * 0.44, rise, r.width * 0.37),
            0.118,
        );
        block(
            out,
            axes,
            center + y * (rise - 0.17),
            Vec3::new(width * 0.47, 0.32, r.width * 0.4),
            0.206,
        );
    }
}

pub(super) fn rebuild(scene: &mut Scene) {
    let mut remaining = 16_384;
    let mut additions = Vec::new();
    for mesh in &scene.meshes {
        let Some(src) = &mesh.environment else {
            continue;
        };
        if !tower(&src.atlas)
            || mesh.transparent
            || src.model_lods.is_some()
            || !mesh
                .name
                .split(':')
                .nth(2)
                .is_some_and(|s| s.starts_with("PAN"))
        {
            continue;
        }
        let mut walls = Vec::new();
        for t in mesh.indices.chunks_exact(3) {
            let p = [0, 1, 2].map(|i| Vec3::from(mesh.vertices[t[i] as usize].position));
            for i in 0..3 {
                if let Some(w) = panel([p[i], p[(i + 1) % 3], p[(i + 2) % 3]]) {
                    walls.push(w);
                    break;
                }
            }
        }
        let mut out = Mesh {
            name: format!("{}:{}:SKYLINESHELL", src.scene, src.placement),
            environment: None,
            transparent: false,
            tint: [1.; 4],
            texture: Texture {
                width: 1,
                height: 1,
                rgba: [255; 4].into(),
            },
            vertices: Vec::new(),
            indices: Vec::new(),
        };
        fit(&mut out, &walls, remaining);
        remaining -= out.vertices.len();
        if !out.indices.is_empty() {
            additions.push(out);
        }
    }
    scene.meshes.extend(additions);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_lift_room_per_closed_tower_and_no_deck_over_a_gap() {
        let corners = [
            Vec3::ZERO,
            Vec3::X * 40.,
            Vec3::new(40., 0., 30.),
            Vec3::Z * 30.,
        ];
        let walls = [0, 1, 2, 3].map(|i| {
            let a = corners[i];
            panel([a, corners[(i + 1) % 4], a - Vec3::Y * 78.]).unwrap()
        });
        for (sides, blocks) in [(2, 6), (3, 12), (4, 15)] {
            let mut mesh = Mesh {
                name: String::new(),
                vertices: vec![],
                indices: vec![],
                texture: Texture {
                    width: 1,
                    height: 1,
                    rgba: [255; 4].into(),
                },
                environment: None,
                tint: [1.; 4],
                transparent: false,
            };
            fit(&mut mesh, &walls[..sides], 1024);
            assert_eq!(mesh.vertices.len(), blocks * 20);
            assert_eq!(mesh.indices.len(), blocks * 30);
        }
    }
    #[test]
    fn only_the_flat_top_of_a_plumb_wall_can_support_a_parapet() {
        let a = Vec3::Y * 31.;
        let b = a + Vec3::X * 20.;
        let p = panel([a, b, Vec3::ZERO]).unwrap();
        assert_eq!(p.out, Vec3::NEG_Z);
        assert_eq!(p.height, 31.);
        assert!(panel([a, b, Vec3::Z * 10.]).is_none());
        assert!(panel([a, b + Vec3::Y, Vec3::ZERO]).is_none());
        assert!(panel([a, b, b + Vec3::Y * 10.]).is_none());
        assert!(!tower("PAN_CP_ROADA") && !tower("PAN_CP_CONDO4"));
    }
}
