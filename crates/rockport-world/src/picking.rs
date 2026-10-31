//! Geometric selection metadata, independent of batched GPU mesh indices.
use glam::Vec3;
use nfsmw_render::Scene;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct PickHit {
    pub package: u32,
    pub scene: u32,
    pub placement: u32,
    pub name: Arc<str>,
    pub position: Vec3,
    pub distance: f32,
}
struct Draw {
    scene: u32,
    placement: u32,
    name: Arc<str>,
    triangles: Vec<[Vec3; 3]>,
}
pub struct PickSector {
    draws: Vec<Draw>,
    pub bytes: usize,
}
impl PickSector {
    pub fn new(scene: &Scene) -> Self {
        let draws = scene
            .meshes
            .iter()
            .filter_map(|mesh| {
                let mut fields = mesh.name.split(':');
                let scene = fields.next()?.parse().ok()?;
                let placement = fields.next()?.parse().ok()?;
                Some(Draw {
                    scene,
                    placement,
                    name: Arc::from(mesh.name.as_str()),
                    triangles: mesh
                        .indices
                        .chunks_exact(3)
                        .map(|i| i.map_indices(&mesh.vertices))
                        .collect(),
                })
            })
            .collect::<Vec<_>>();
        let bytes = draws
            .iter()
            .map(|d| d.triangles.len() * std::mem::size_of::<[Vec3; 3]>() + d.name.len())
            .sum();
        Self { draws, bytes }
    }
    pub fn hit(
        &self,
        package: u32,
        origin: Vec3,
        direction: Vec3,
        visible: Option<&[u32]>,
    ) -> Option<PickHit> {
        let mut nearest: Option<PickHit> = None;
        for draw in &self.draws {
            if visible.is_some_and(|ids| !ids.contains(&draw.scene)) {
                continue;
            }
            for triangle in &draw.triangles {
                if let Some(distance) = ray_triangle(origin, direction, *triangle) {
                    if nearest.as_ref().is_none_or(|hit| distance < hit.distance) {
                        nearest = Some(PickHit {
                            package,
                            scene: draw.scene,
                            placement: draw.placement,
                            name: draw.name.clone(),
                            position: origin + direction * distance,
                            distance,
                        });
                    }
                }
            }
        }
        nearest
    }
}
trait TriangleIndices {
    fn map_indices(&self, vertices: &[nfsmw_render::Vertex]) -> [Vec3; 3];
}
impl TriangleIndices for [u32] {
    fn map_indices(&self, v: &[nfsmw_render::Vertex]) -> [Vec3; 3] {
        [
            Vec3::from(v[self[0] as usize].position),
            Vec3::from(v[self[1] as usize].position),
            Vec3::from(v[self[2] as usize].position),
        ]
    }
}
pub fn ray_triangle(origin: Vec3, direction: Vec3, [a, b, c]: [Vec3; 3]) -> Option<f32> {
    let edge = b - a;
    let other = c - a;
    let p = direction.cross(other);
    let determinant = edge.dot(p);
    if determinant.abs() < 1e-7 {
        return None;
    }
    let inv = 1. / determinant;
    let offset = origin - a;
    let u = offset.dot(p) * inv;
    if !(0. ..=1.).contains(&u) {
        return None;
    }
    let q = offset.cross(edge);
    let v = direction.dot(q) * inv;
    if v < 0. || u + v > 1. {
        return None;
    }
    let distance = other.dot(q) * inv;
    (distance >= 0. && distance.is_finite()).then_some(distance)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picks_front_and_back_but_not_behind_ray() {
        let tri = [Vec3::ZERO, Vec3::X, Vec3::Z];
        assert_eq!(
            ray_triangle(Vec3::new(0.2, 1., 0.2), -Vec3::Y, tri),
            Some(1.)
        );
        assert!(ray_triangle(Vec3::new(0.2, 1., 0.2), Vec3::Y, tri).is_none());
    }
}
