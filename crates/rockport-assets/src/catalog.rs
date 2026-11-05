//! Small deterministic catalog of compatible original static placements.
use glam::{Mat4, Vec3};
use nfsmw_render::{Mesh, Scene};
use std::{collections::BTreeMap, path::Path};
pub struct CatalogEntry {
    pub id: String,
    pub name: String,
    pub meshes: Vec<Mesh>,
    pub bounds: [Vec3; 2],
    pub prop: Option<crate::props::OriginalProp>,
}
pub struct Catalog {
    pub entries: Vec<CatalogEntry>,
}
impl Catalog {
    pub fn load(root: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut loader = crate::sector::SectorLoader::new(root)?;
        let (scene, _, _) = loader.load(141)?;
        let mut groups = BTreeMap::<String, Vec<Mesh>>::new();
        for mesh in scene.meshes {
            let parts: Vec<_> = mesh.name.split(':').collect();
            if parts.len() < 4
                || ["TRN_", "PAN_", "PANORAMA_", "SHD_"]
                    .iter()
                    .any(|p| parts[2].starts_with(p))
            {
                continue;
            }
            let key = format!("nfsmw-pc-l2ra/141/{}/{}", parts[0], parts[1]);
            groups.entry(key).or_default().push(mesh);
        }
        let mut entries = Vec::new();
        for (id, mut meshes) in groups {
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = Vec3::splat(f32::NEG_INFINITY);
            for mesh in &meshes {
                for &i in &mesh.indices {
                    let p = Vec3::from(mesh.vertices[i as usize].position);
                    min = min.min(p);
                    max = max.max(p);
                }
            }
            let extent = max - min;
            if !extent.is_finite()
                || extent.max_element() > 20.
                || extent.max_element() < 0.1
                || meshes.iter().map(|m| m.indices.len()).sum::<usize>() > 6000
            {
                continue;
            }
            let pivot = (min + max) * 0.5;
            for mesh in &mut meshes {
                for v in &mut mesh.vertices {
                    v.position = (Vec3::from(v.position) - pivot).to_array();
                }
            }
            entries.push(CatalogEntry {
                prop: None,
                id,
                name: meshes[0]
                    .name
                    .split(':')
                    .nth(2)
                    .unwrap_or("Original asset")
                    .into(),
                meshes,
                bounds: [min - pivot, max - pivot],
            });
            if entries.len() == 8 {
                break;
            }
        }
        if entries.is_empty() {
            return Err("no compatible static catalog entries in sector141".into());
        }
        // Exact registered original meshes, rebased to their source pose origin.
        // These two sectors contain the verified unit-scale cone/pylon models.
        for sector in [171, 1848, 757] {
            let (scene, _, _) = loader.load(sector)?;
            for prop in loader.load_prop_registrations(sector)? {
                let id = format!(
                    "nfsmw-prop/{:08x}/{:08x}",
                    prop.attribute_key, prop.collision_key
                );
                if entries.iter().any(|entry| entry.id == id) {
                    continue;
                }
                let prefix = format!(
                    "{}:{}:",
                    prop.identity.scene_id, prop.identity.placement_index
                );
                let mut meshes: Vec<_> = scene
                    .meshes
                    .iter()
                    .filter(|m| m.name.starts_with(&prefix) && m.name.ends_with(":m63"))
                    .cloned()
                    .collect();
                if meshes.is_empty() {
                    continue;
                }
                let inverse = prop.original_pose.inverse();
                let mut min = Vec3::splat(f32::INFINITY);
                let mut max = Vec3::splat(f32::NEG_INFINITY);
                for mesh in &mut meshes {
                    for vertex in &mut mesh.vertices {
                        let position = inverse.transform_point3(vertex.position.into());
                        vertex.position = position.to_array();
                        vertex.normal = inverse
                            .transform_vector3(vertex.normal.into())
                            .normalize_or_zero()
                            .to_array();
                        min = min.min(position);
                        max = max.max(position);
                    }
                }
                entries.push(CatalogEntry {
                    id,
                    name: format!("{} {}", if prop.destruction.is_some() { "Breakable" } else { "Movable" }, prop.model_name),
                    meshes,
                    bounds: [min, max],
                    prop: Some(prop),
                });
            }
        }
        Ok(Self { entries })
    }
    pub fn instance(&self, id: &str, transform: Mat4, label: &str) -> Result<Scene, String> {
        if !transform.is_finite() {
            return Err("nonfinite instance transform".into());
        }
        let entry = self
            .entries
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| format!("asset reference unavailable: {id}"))?;
        let mut meshes = entry.meshes.clone();
        for mesh in &mut meshes {
            mesh.name = if entry.prop.is_some() {
                format!("0:0:entity/{label}/{}:m63", mesh.name)
            } else {
                format!("entity/{label}/{}", mesh.name)
            };
            for vertex in &mut mesh.vertices {
                vertex.position = transform
                    .transform_point3(vertex.position.into())
                    .to_array();
                vertex.normal = transform
                    .transform_vector3(vertex.normal.into())
                    .normalize_or_zero()
                    .to_array();
            }
        }
        Ok(Scene { meshes })
    }
}
