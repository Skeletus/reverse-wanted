//! Small deterministic catalog of compatible original static placements.
use glam::{Mat4, Vec3};
use nfsmw_render::{Mesh, Scene};
use std::{collections::BTreeMap, path::Path};
pub struct CatalogEntry {
    pub id: String,
    pub name: String,
    pub meshes: Vec<Mesh>,
    pub bounds: [Vec3; 2],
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
            mesh.name = format!("entity/{label}/{}", mesh.name);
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
