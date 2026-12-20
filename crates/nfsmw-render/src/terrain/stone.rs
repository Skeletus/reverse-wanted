//! Closed, nested meshes for jointed rock. X runs along the wall, Y uphill,
//! Z out of the wall. The origin is inside the rock at every level of detail.
use bytemuck::{Pod, Zeroable};
use glam::{Quat, Vec3};
use std::collections::HashMap;

pub(super) const VARIANTS: usize = 16;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Point {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub parent: [f32; 3],
    pub color: [f32; 3],
}

struct Stone {
    planes: Vec<Vec3>,
    tilt: Quat,
    shift: Vec3,
    phase: f32,
    split: f32,
    cross: f32,
    taper: f32,
    step: f32,
    bedded: bool,
}

impl Stone {
    fn new(variant: usize) -> Self {
        let mut seed = variant as u32 + 81;
        let mut random = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as f32 / 16777216.
        };
        // Intersect the radial samples with a handful of broad fracture faces
        // and shallower, oblique spall planes. Store normal / plane distance.
        let mut planes = Vec::with_capacity(18);
        for (axis, side) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] {
            for sign in [-1., 1.] {
                for slope in [0., 0.7, -0.7] {
                    let n = sign * axis
                        + (slope + (random() - 0.5) * 0.65) * side
                        + ((random() - 0.5) * 0.81) * axis.cross(side);
                    let distance = 0.68 + 0.22 * random() + 0.14 * slope.abs();
                    planes.push(n.normalize() / distance);
                }
            }
        }
        Self {
            planes,
            tilt: Quat::from_rotation_z((random() - 0.5) * 1.36),
            shift: Vec3::new(random() - 0.5, random() - 0.5, 0.) * 0.85,
            phase: random() * std::f32::consts::TAU,
            split: 0.17 + random() * 0.26,
            cross: (random() - 0.5) * 0.68,
            taper: (random() - 0.5) * 4.,
            step: (random() - 0.5) * 0.37,
            bedded: variant % 2 == 0,
        }
    }

    fn sample(&self, mut q: Vec3) -> Point {
        // Two edges of the octahedral parameterization follow the joints
        // exactly, so the bottom of a narrow fissure survives simplification.
        // Bend the joint traces before projecting onto the clipping planes.
        if self.bedded {
            q = Vec3::new(q.y, -q.x, q.z);
        }
        let t = self.phase;
        let mut dir = q + self.shift;
        dir.x += 0.046 * (6. * q.y + t).sin() + 0.13 * q.z + 0.017 * (21. * q.y - t).sin();
        dir.y += 0.037 * (8. * q.x - t).sin() - 0.17 * q.x + 0.022 * (18. * q.x + t).cos();
        let ray = self.tilt * dir.normalize();
        let inv_radius = self.planes.iter().map(|n| n.dot(ray)).fold(0., f32::max);
        let rock = ray / inv_radius;
        let (across, along) = if self.bedded { (q.y, -q.x) } else { (q.x, q.y) };

        // Unequal displacement across the fault forms a projecting ledge.
        // The shorter, transverse joint dies out on the opposite block.
        let slip = self.step * (across * 8.).clamp(-1., 1.);
        let joint = (1. - across.abs() * (6. + 3. * (t + along * 6.).sin())).max(0.);
        let length = (0.78 + along * self.taper).clamp(0., 1.);
        let branch =
            (1. - along.abs() * 8.).max(0.) * (across * 3. * self.cross.signum()).clamp(0., 1.);
        let recess = self.split * joint * length * (0.79 + 0.21 * (8. * along - t).cos())
            + branch * self.cross.abs();
        let bedding = 11. * across + 1.8 * along + t;
        let flake = (bedding + 0.52 * (4. * along).sin()).sin().abs();
        let chip = (19. * rock.x + 11. * rock.z + t).sin() * (22. * rock.y - t).cos();
        let relief = 1. + slip - recess + 0.091 * (flake - 0.5) + 0.037 * chip;
        let p = rock * relief;
        // Keep the conservative placement and culling bounds true for all LODs.
        let position = p / p.abs().max_element().max(1.);
        let ao = (1. - 1.53 * recess) * (0.77 + 0.23 * position.z.clamp(0., 1.));
        let tint = ao * (0.96 + 0.11 * flake + 0.06 * chip);
        let iron = 0.066 * (bedding * 0.37).sin();
        Point {
            position: position.into(),
            normal: [0.; 3],
            parent: [0.; 3],
            color: [tint * (1. + iron), tint, tint * (1. - iron)],
        }
    }
}

/// Each coarser mesh selects every second sample along every edge. Weld the
/// eight patches by integer lattice coordinate, including the poles.
pub(super) fn build(variant: usize, lod: usize) -> (Vec<Point>, Vec<u32>) {
    let stone = Stone::new(variant);
    let n = [12, 6, 3][lod];
    let mut samples = Vec::new();
    let mut lattice = HashMap::<[i32; 3], usize>::new();
    let mut faces = Vec::new();
    for sx in [-1, 1] {
        for sy in [-1, 1] {
            for sz in [-1, 1] {
                let mut at = |i, j| {
                    let key = [sx * i, sy * j, sz * (n - i - j)];
                    *lattice.entry(key).or_insert_with(|| {
                        let ray = Vec3::from_array(key.map(|v| v as f32)).normalize();
                        samples.push(stone.sample(ray));
                        samples.len() - 1
                    })
                };
                let mut face = |a, b, c| {
                    faces.push(if sx * sy * sz > 0 {
                        [a, b, c]
                    } else {
                        [a, c, b]
                    });
                };
                for i in 0..n {
                    for j in 0..n - i {
                        let b = at(i + 1, j);
                        let c = at(i, j + 1);
                        face(at(i, j), b, c);
                        if i + j + 1 < n {
                            face(b, at(i + 1, j + 1), c);
                        }
                    }
                }
            }
        }
    }

    // At full morph every fine triangle lies on its parent triangle. Even
    // coordinates are retained. Two odd coordinates identify a new midpoint,
    // so move it onto the chord of its original coarse edge. The last LOD
    // shrinks inside the cliff when subpixel.
    if lod < 2 {
        for (&key, &i) in &lattice {
            let mut step = 1;
            let delta = key.map(|v| {
                if v & 1 == 0 {
                    return 0;
                }
                step = -step;
                step * v.signum()
            });
            let ends = [-1, 1].map(|s| {
                let k = std::array::from_fn(|axis| key[axis] + s * delta[axis]);
                Vec3::from(samples[lattice[&k]].position)
            });
            samples[i].parent = ((ends[0] + ends[1]) * 0.5).into();
        }
    }
    // Keep light discontinuities across broken edges. Corners whose adjacent
    // faces belong to the same shallow slope reuse both the normal and index.
    let mut neighbors = vec![Vec::new(); samples.len()];
    let mut horizon = vec![Vec3::ZERO; samples.len()];
    let mut normals = Vec::with_capacity(faces.len());
    for tri in &faces {
        let [a, b, c] = tri.map(|i| Vec3::from(samples[i].position));
        let normal = (b - a).cross(c - a).normalize();
        for (&i, edge) in tri.iter().zip([b - a, c - b, a - c]) {
            neighbors[i].push(normal);
            horizon[i] += edge.normalize();
        }
        normals.push(normal);
    }
    let mut vertices = Vec::with_capacity(samples.len());
    let mut indices = Vec::with_capacity(faces.len() * 3);
    let mut corners = HashMap::new();
    for (tri, normal) in faces.into_iter().zip(normals) {
        for i in tri {
            let mut group = 0;
            let mut sum = Vec3::ZERO;
            for (j, other) in neighbors[i].iter().enumerate() {
                if normal.dot(*other) > 0.72 {
                    group |= 1 << j;
                    sum += *other;
                }
            }
            indices.push(*corners.entry((i, group)).or_insert_with(|| {
                let mut vertex = samples[i];
                let n = sum.normalize();
                vertex.normal = n.into();
                // A shallow horizon on the adjacent faces darkens the cracks.
                let occlusion = (n.dot(horizon[i]) / neighbors[i].len() as f32).clamp(0., 0.48);
                vertex.color = vertex.color.map(|c| c * (1. - occlusion));
                vertices.push(vertex);
                vertices.len() as u32 - 1
            }));
        }
    }
    (vertices, indices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn rocks_are_closed_outward_bounded_and_nested() {
        for variant in 0..VARIANTS {
            let mut finer: Option<HashSet<_>> = None;
            for lod in 0..3 {
                let (vertices, indices) = build(variant, lod);
                assert_eq!(indices.len() / 3, [1152, 288, 72][lod]);
                let mut edges = HashSet::new();
                let mut positions = HashSet::new();
                for v in &vertices {
                    let p = Vec3::from(v.position);
                    assert!(p.is_finite() && p.abs().max_element() <= 1.);
                    assert!(Vec3::from(v.normal).is_normalized());
                    assert!(v.color.iter().all(|x| x.is_finite() && *x > 0.));
                    let key = v.position.map(f32::to_bits);
                    if let Some(ref previous) = finer {
                        assert!(previous.contains(&key));
                    }
                    positions.insert(key);
                }
                for tri in indices.chunks_exact(3) {
                    let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| vertices[i as usize].position);
                    let [u, v, w] = [a, b, c].map(Vec3::from);
                    assert!((v - u).cross(w - u).dot(u) > 0., "winding {variant}/{lod}");
                    for (x, y) in [(a, b), (b, c), (c, a)] {
                        let edge = (x.map(f32::to_bits), y.map(f32::to_bits));
                        assert!(edges.insert(edge));
                    }
                }
                assert!(edges.iter().all(|&(a, b)| edges.contains(&(b, a))));
                finer = Some(positions);
            }
        }
    }

    #[test]
    fn morph_lands_on_coarse_vertices_and_edge_midpoints() {
        for variant in 0..VARIANTS {
            let mut expected = HashSet::from([[0u32; 3]]);
            for lod in (0..3).rev() {
                let (vertices, indices) = build(variant, lod);
                let endpoints: HashSet<_> = vertices
                    .iter()
                    .map(|p| p.parent.map(f32::to_bits))
                    .collect();
                assert_eq!(endpoints, expected, "handoff {variant}/{lod}");
                expected.clear();
                for tri in indices.chunks_exact(3) {
                    let points = [tri[0], tri[1], tri[2]].map(|i| vertices[i as usize]);
                    for t in [0.25, 0.5, 0.75] {
                        let [a, b, c] =
                            points.map(|p| Vec3::from(p.position).lerp(p.parent.into(), t));
                        assert!(
                            (b - a).cross(c - a).dot(a) > 0.,
                            "flipped face {variant}/{lod} at {t}"
                        );
                    }
                    let [a, b, c] = points.map(|p| Vec3::from(p.position));
                    for (u, v) in [(a, b), (b, c), (c, a)] {
                        expected.insert(u.to_array().map(f32::to_bits));
                        expected.insert(((u + v) * 0.5).to_array().map(f32::to_bits));
                    }
                }
            }
        }
    }
}
