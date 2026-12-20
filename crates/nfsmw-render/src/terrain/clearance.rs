//! Read-only proximity to physical roads and barriers, independent of which
//! visual sectors are resident. Distances are 3D so a bridge and the road
//! beneath it leave room for relief between them.
use glam::Vec3;

const RANGE: f32 = 9.;
const LEAF: usize = 8;
type Triangle = [Vec3; 3];

#[derive(Clone, Copy, Default)]
struct Bounds {
    lo: Vec3,
    hi: Vec3,
}

impl Bounds {
    fn distance_squared(self, p: Vec3) -> f32 {
        p.distance_squared(p.clamp(self.lo, self.hi))
    }
}

/// Median-split BVH. Equal-count splits let us recover both the child indices
/// and the leaf ranges without storing any pointers or duplicating triangles.
#[derive(Default)]
pub struct TerrainClearance {
    faces: Box<[Triangle]>,
    bounds: Box<[Bounds]>,
}

impl TerrainClearance {
    /// Takes world-space triangles. Empty or degenerate geometry has no effect.
    pub fn new(mut faces: Vec<[Vec3; 3]>) -> Self {
        faces.retain(|&[a, b, c]| {
            let area2 = (b - a).cross(c - a).length_squared();
            area2.is_finite() && area2 > 1e-12
        });
        if faces.is_empty() {
            return Self::default();
        }
        let leaves = faces.len().div_ceil(LEAF).next_power_of_two();
        let mut bounds = vec![Bounds::default(); 2 * leaves - 1];
        Self::build(&mut faces, &mut bounds, 0);
        Self {
            faces: faces.into_boxed_slice(),
            bounds: bounds.into_boxed_slice(),
        }
    }

    fn build(faces: &mut [Triangle], bounds: &mut [Bounds], i: usize) {
        let mut lo = faces[0][0];
        let mut hi = lo;
        for &v in faces.iter().flatten() {
            lo = lo.min(v);
            hi = hi.max(v);
        }
        bounds[i] = Bounds { lo, hi };
        if faces.len() <= LEAF {
            return;
        }
        let size = hi - lo;
        let axis = if size.x >= size.y.max(size.z) {
            0
        } else if size.y > size.z {
            1
        } else {
            2
        };
        let mid = faces.len() / 2;
        let centroid = |t: &Triangle| t[0][axis] + t[1][axis] + t[2][axis];
        faces.select_nth_unstable_by(mid, |a, b| centroid(a).total_cmp(&centroid(b)));
        let (left, right) = faces.split_at_mut(mid);
        Self::build(left, bounds, 2 * i + 1);
        Self::build(right, bounds, 2 * i + 2);
    }

    /// Nearest surface in metres, capped at the terrain falloff radius (9 m).
    pub fn distance(&self, p: Vec3) -> f32 {
        self.within(p, RANGE)
    }

    pub(super) fn within(&self, p: Vec3, range: f32) -> f32 {
        if self.faces.is_empty() || self.bounds[0].distance_squared(p) >= range * range {
            return range;
        }
        self.nearest(0, &self.faces, p, range * range).sqrt()
    }

    /// Resident CPU payload, excluding temporary storage during construction.
    pub fn payload_bytes(&self) -> usize {
        std::mem::size_of_val(&*self.faces) + std::mem::size_of_val(&*self.bounds)
    }

    fn nearest(&self, i: usize, faces: &[Triangle], p: Vec3, mut best: f32) -> f32 {
        if faces.len() <= LEAF {
            for &face in faces {
                best = best.min(distance_squared(p, face));
            }
            return best;
        }
        let (left, right) = faces.split_at(faces.len() / 2);
        let child = |j: usize, triangles| (self.bounds[j].distance_squared(p), j, triangles);
        let mut pair = [child(2 * i + 1, left), child(2 * i + 2, right)];
        if pair[1].0 < pair[0].0 {
            pair.swap(0, 1);
        }
        for (lower_bound, j, triangles) in pair {
            if lower_bound < best {
                best = self.nearest(j, triangles, p, best);
            }
        }
        best
    }
}

// Outside the projected triangle, the closest point lies on a finite edge.
// Inside it, use the perpendicular distance to the face.
fn distance_squared(p: Vec3, [a, b, c]: Triangle) -> f32 {
    let n = (b - a).cross(c - a);
    let mut best = f32::INFINITY;
    for (v, edge) in [(a, b - a), (b, c - b), (c, a - c)] {
        let d = p - v;
        if edge.cross(d).dot(n) < 0. {
            let t = (d.dot(edge) / edge.length_squared()).clamp(0., 1.);
            best = best.min((d - edge * t).length_squared());
        }
    }
    if best.is_finite() {
        best
    } else {
        (p - a).dot(n).powi(2) / n.length_squared()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_respects_face_edges_vertices_and_stacked_decks() {
        let floor = [Vec3::ZERO, Vec3::X * 8., Vec3::Z * 8.];
        let bridge = floor.map(|p| p + Vec3::Y * 12.);
        let index = TerrainClearance::new(vec![floor, bridge, [Vec3::Y; 3]]);
        assert_eq!(index.distance(Vec3::new(2., 4., 1.)), 4.);
        assert_eq!(index.distance(Vec3::new(2., 9., 1.)), 3.);
        assert_eq!(index.distance(Vec3::new(-3., 0., -4.)), 5.);
        assert!((index.distance(Vec3::new(5., 0., 5.)) - 2f32.sqrt()).abs() < 1e-5);
        assert_eq!(index.distance(Vec3::splat(100.)), RANGE);
        assert_eq!(TerrainClearance::default().distance(Vec3::ZERO), RANGE);
    }

    #[test]
    fn hierarchy_matches_full_search_over_unequal_leaf_sizes() {
        let faces: Vec<_> = (0..257)
            .map(|i| {
                let p = Vec3::new((i % 19) as f32, (i % 9) as f32, (i / 19) as f32);
                [p, p + Vec3::new(1., 0.2, 0.), p + Vec3::Z * 3.]
            })
            .collect();
        let index = TerrainClearance::new(faces.clone());
        for i in 0..250 {
            let p = Vec3::new((i % 23) as f32, i as f32 * 0.07, (i % 17) as f32);
            let expected = faces
                .iter()
                .map(|&t| distance_squared(p, t))
                .fold(RANGE * RANGE, f32::min);
            assert!((index.distance(p) - expected.sqrt()).abs() < 1e-5);
        }
    }
}
