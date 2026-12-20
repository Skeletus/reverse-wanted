//! Original static triangle geometry, bounded by the existing scenery sector.
use glam::Vec3;
use nfsmw_formats::collision::CollisionGeometry;
use nfsmw_vehicle::{CollisionWorld, Triangle};
use rockport_assets::sector::SectorInfo;

/// Retain CARP identity and the high-bit wall tag used by AI clearance rays.
pub fn wall_faces(
    wall: &nfsmw_formats::collision::Wall,
    sector: u32,
    wall_id: usize,
) -> [nfsmw_vehicle::static_collision::CollisionTriangle; 2] {
    let p = wall.vertices.map(|p| Vec3::new(p[2], p[1], p[0]));
    std::array::from_fn(|face| {
        let [a, b, c] = [[0, 1, 2], [0, 2, 3]][face];
        nfsmw_vehicle::static_collision::CollisionTriangle {
            triangle: Triangle::new(p[a], p[b], p[c]),
            sector,
            resource: wall.model_id.into(),
            triangle_id: 0x8000_0000 | ((wall_id as u32) << 1) | face as u32,
            material: wall.material_key,
            owner: None,
        }
    })
}

pub fn build(
    geometry: CollisionGeometry,
    bounds: &SectorInfo,
    attributes: &[u8],
    _legacy_support: Vec<Triangle>,
    obstacles: Vec<Triangle>,
) -> Result<CollisionWorld, String> {
    let materials = crate::ground_materials::GroundMaterials::new(attributes)
        .map_err(|error| error.to_string())?;
    build_with_materials(geometry, bounds, &materials, obstacles)
}

pub(crate) fn build_with_materials(
    geometry: CollisionGeometry,
    bounds: &SectorInfo,
    materials: &crate::ground_materials::GroundMaterials<'_>,
    obstacles: Vec<Triangle>,
) -> Result<CollisionWorld, String> {
    let mut physical = Vec::new();
    let mut world = {
        let profiles = materials
            .resolve(geometry.triangles.iter().map(|t| t.material_key))
            .map_err(|error| error.to_string())?;
        let mut support = Vec::new();
        for (triangle_id, triangle) in geometry.triangles.iter().enumerate() {
            // 778f80 supplies strip/triangle mask zero to 76c9b0; 763bb0
            // still excludes triangle flag8. Flags1/2 must not be discarded.
            // Native broadphase/overlap precedence is not reconstructed here.
            if triangle.flags & 8 != 0 {
                continue;
            }
            let points = triangle.vertices.map(|p| Vec3::new(p[2], p[1], p[0]));
            if triangle.activation_group == 0 {
                physical.push(nfsmw_vehicle::static_collision::CollisionTriangle {
                    triangle: Triangle::new(points[0], points[1], points[2]),
                    sector: bounds.id,
                    resource: triangle.model_id.into(),
                    triangle_id: triangle_id as u32,
                    material: triangle.material_key,
                    owner: None,
                });
            }
            support.push((
                Triangle::new(points[0], points[1], points[2]),
                profiles.get(&triangle.material_key).copied(),
            ));
        }
        // 7844f0 decodes wall endpoints; 772da0 builds a vertical world rectangle.
        // These are native obstacle resources, never visual-mesh substitutes.
        for (wall_id, wall) in geometry.walls.iter().enumerate() {
            if wall.activation_group != 0 {
                continue;
            }
            physical.extend(wall_faces(wall, bounds.id, wall_id));
        }
        eprintln!("M6.2 sector {}: {} original strips, {} wheel candidates, {} wall rectangles, {} body faces; {} activation-gated strip/wall resources", bounds.id, geometry.triangles.len(), support.len(), geometry.walls.len(), physical.len(), geometry.triangles.iter().filter(|t|t.activation_group!=0).count()+geometry.walls.iter().filter(|t|t.activation_group!=0).count());
        if support.is_empty() && obstacles.is_empty() {
            CollisionWorld::empty_resident_sector(
                Vec3::from_array(bounds.bounds_min),
                Vec3::from_array(bounds.bounds_max),
            )?
        } else {
            CollisionWorld::from_collision_surfaces(support, obstacles)?
        }
    };
    world.set_static_geometry(physical)?;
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
    #[ignore = "requires original installed NFS_MW_ROOT assets"]
    fn highway4_tunnel_preserves_multilevel_roads_and_shell_after_reload() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        for _ in 0..2 {
            let mut loader = rockport_assets::sector::SectorLoader::new(&root).unwrap();
            let bounds = loader.streaming_inventory().unwrap();
            let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
            let mut worlds = Vec::new();
            for (id, original_count, shell, road) in [
                (944, 1311, "944:4:", "904:92:"),
                (1053, 1095, "1053:3:", "1013:107:"),
            ] {
                let (scene, _, _) = loader.load(id).unwrap();
                assert!(!scene.meshes.iter().any(|m| m.name.contains(":RFL_")));
                assert!(!scene.meshes.iter().any(|m| {
                    m.name.contains(":SHADOW_TUNNELWALL") || m.name.contains(":SHADOW_TUNNELROOF")
                }));
                if id == 1053 {
                    let mut spots = 0;
                    for m in scene.meshes.iter().filter(|m| m.name.contains(":XO_TUNNELLIGHT")
                        && m.name.contains(":SFX_HeadlightGlow")) {
                        assert!(m.name.ends_with(":TUNNEL_SPOT"));
                        assert!(m.vertices[0].normal[1] < 0., "{}", m.name);
                        spots += 1;
                    }
                    assert!(spots > 0);
                }
                let tris = |prefix: &str| {
                    scene
                        .meshes
                        .iter()
                        .filter(|m| m.name.starts_with(prefix))
                        .map(|m| m.indices.len() / 3)
                        .sum::<usize>()
                };
                assert_eq!(tris(shell), if id == 944 { 360 } else { 224 });
                assert_eq!(tris(road), if id == 944 { 219 } else { 202 });
                if id == 1053 {
                    assert!(scene
                        .meshes
                        .iter()
                        .any(|m| m.name.contains(":TRN_CT_ROAD_HIGHWAY4_01_CHOP_J13_R0:")));
                }
                let geometry = loader.collision_geometry(id).unwrap();
                assert_eq!(geometry.triangles.len(), original_count);
                let surfaces = crate::streaming::surfaces(&scene);
                worlds.push(std::sync::Arc::new(
                    build(
                        geometry,
                        bounds.iter().find(|b| b.id == id).unwrap(),
                        &attributes,
                        surfaces.support,
                        surfaces.obstacles,
                    )
                    .unwrap(),
                ));
            }
            let world = CollisionWorld::from_sectors(worlds).unwrap();
            let p = Vec3::new(151.33, 219.214, -2030.25);
            assert!((world.ground_height(p + Vec3::Y, 0.1, 2.).unwrap() - 219.214).abs() < 0.02);
            let eye = p + Vec3::Y;
            let overhead = world.segment_hit(eye, eye + Vec3::Y * 12., 0.01).unwrap();
            assert!(
                (2.5..8.).contains(&overhead),
                "overhead distance={overhead}"
            );
            let side = Vec3::new(0.697, 0., -0.717) * 30.;
            assert!(world.segment_hit(eye, eye + side, 0.01).is_some());
            assert!(world.segment_hit(eye, eye - side, 0.01).is_some());
        }
    }
    #[test]
    #[ignore = "requires original installed NFS_MW_ROOT assets"]
    fn highlands_tunnel_keeps_ground_walls_and_ceiling_after_reload() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        // Independent loaders exercise reconstruction from disk, not a retained
        // post-filter scene. The primary shell and original CARP stay intact.
        for _ in 0..2 {
            let mut loader = rockport_assets::sector::SectorLoader::new(&root).unwrap();
            let (scene, report, _) = loader.load(749).unwrap();
            assert_eq!(
                report
                    .matches("auxiliary-view tunnel enclosure retained")
                    .count(),
                2
            );
            assert!(!scene
                .meshes
                .iter()
                .any(|m| m.name.starts_with("709:39:") || m.name.starts_with("709:42:")));
            assert_eq!(
                scene
                    .meshes
                    .iter()
                    .filter(|m| m.name.starts_with("709:43:"))
                    .map(|m| m.indices.len() / 3)
                    .sum::<usize>(),
                204
            );
            assert_eq!(
                scene
                    .meshes
                    .iter()
                    .filter(|m| m.name.starts_with("709:53:"))
                    .map(|m| m.indices.len() / 3)
                    .sum::<usize>(),
                81
            );
            let geometry = loader.collision_geometry(749).unwrap();
            assert_eq!(geometry.triangles.len(), 638);
            let bounds = loader
                .streaming_inventory()
                .unwrap()
                .into_iter()
                .find(|s| s.id == 749)
                .unwrap();
            let surfaces = crate::streaming::surfaces(&scene);
            let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
            let world = build(
                geometry,
                &bounds,
                &attributes,
                surfaces.support,
                surfaces.obstacles,
            )
            .unwrap();
            let p = Vec3::new(1713.98, 225.654, -4314.65);
            let ground = world.ground_height(p + Vec3::Y, 0.1, 2.).unwrap();
            assert!((ground - 225.654).abs() < 0.02);
            let head = p + Vec3::Y;
            let ceiling = world.segment_hit(head, head + Vec3::Y * 12., 0.01).unwrap();
            // The nearest overhead face is the retained beam underside at
            // Y=230.567; the tunnel shell itself is higher, at Y=233.024.
            assert!(
                (3.0..8.).contains(&ceiling),
                "overhead hit distance={ceiling}"
            );
            let side = Vec3::new(0.408, 0., -0.913) * 25.;
            assert!(world.segment_hit(head, head + side, 0.01).is_some());
            assert!(world.segment_hit(head, head - side, 0.01).is_some());
            let mouth = Vec3::new(1751.0197, 229.64505, -4297.1714);
            assert!(world
                .segment_hit(mouth, mouth + nfsmw_vehicle::forward(1.2404358) * 10., 0.01)
                .is_none());
        }
    }
    #[test]
    fn visual_only_sector_has_no_phantom_ground_or_obstructions() {
        let world =
            CollisionWorld::empty_resident_sector(Vec3::splat(-10.), Vec3::splat(10.)).unwrap();
        assert!(world.resident_at(Vec3::ZERO));
        assert_eq!(world.triangle_count(), 0);
        assert!(world.ground_contact(Vec3::Y, 750., 750.).is_none());
        assert!(world.segment_hit(Vec3::Y * 5., -Vec3::Y * 5., 0.).is_none());
        assert!(CollisionWorld::empty_resident_sector(Vec3::ZERO, Vec3::splat(-1.)).is_err());
    }
}
