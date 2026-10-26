//! Original static triangle geometry, bounded by the existing scenery sector.
use glam::Vec3;
use nfsmw_formats::collision::CollisionGeometry;
use nfsmw_sector_viewer::scene::SectorInfo;
use nfsmw_vehicle::{CollisionWorld, Triangle};

pub fn build(
    geometry: CollisionGeometry,
    bounds: &SectorInfo,
    attributes: &[u8],
    _legacy_support: Vec<Triangle>,
    obstacles: Vec<Triangle>,
) -> Result<CollisionWorld, String> {
    let mut world = {
        let profiles = crate::ground_materials::load(
            attributes,
            geometry.triangles.iter().map(|t| t.material_key),
        )
        .map_err(|e| e.to_string())?;
        let mut support = Vec::new();
        for triangle in &geometry.triangles {
            // 778f80 supplies strip/triangle mask zero to 76c9b0; 763bb0
            // still excludes triangle flag8. Flags1/2 must not be discarded.
            // Native broadphase/overlap precedence is not reconstructed here.
            if triangle.flags & 8 != 0 {
                continue;
            }
            let points = triangle.vertices.map(|p| Vec3::new(p[2], p[1], p[0]));
            support.push((
                Triangle::new(points[0], points[1], points[2]),
                profiles.get(&triangle.material_key).copied(),
            ));
        }
        eprintln!("M6.1 sector {}: {} original triangles, {} query candidates, {} unsupported convex records", bounds.id, geometry.triangles.len(), support.len(), geometry.unsupported_convex_records);
        if support.is_empty() && obstacles.is_empty() {
            CollisionWorld::empty_resident_sector(
                Vec3::from_array(bounds.bounds_min), Vec3::from_array(bounds.bounds_max),
            )?
        } else {
            CollisionWorld::from_collision_surfaces(support, obstacles)?
        }
    };
    world.set_residency_bounds(
        Vec3::from_array(bounds.bounds_min),
        Vec3::from_array(bounds.bounds_max),
    )?;
    Ok(world)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn visual_only_sector_has_no_phantom_ground_or_obstructions() {
        let world = CollisionWorld::empty_resident_sector(Vec3::splat(-10.), Vec3::splat(10.)).unwrap();
        assert!(world.resident_at(Vec3::ZERO));
        assert_eq!(world.triangle_count(), 0);
        assert!(world.ground_contact(Vec3::Y, 750., 750.).is_none());
        assert!(world.segment_hit(Vec3::Y * 5., -Vec3::Y * 5., 0.).is_none());
        assert!(CollisionWorld::empty_resident_sector(Vec3::ZERO, Vec3::splat(-1.)).is_err());
    }
}
