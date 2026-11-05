//! Explicit authored references to original collision resources. Visuals never
//! imply collision; the source origin is authored, not inferred from mesh bounds.
use glam::{Quat, Vec3};
use nfsmw_formats::collision::CollisionGeometry;
use nfsmw_vehicle::{static_collision::CollisionTriangle, Triangle};
use rockport_assets::sector::SectorLoader;
use rockport_document::{Diagnostic, Document, Entity, Severity, COLLIDER, TRANSFORM};
use std::{collections::BTreeMap, path::Path};
use uuid::Uuid;

const MAX_INSTANCES: usize = 64;
const MAX_TRIANGLES: usize = 100_000;

#[derive(Default)]
pub struct PreparedColliders {
    pub colliders: Vec<(Uuid, Vec<CollisionTriangle>)>,
    pub diagnostics: Vec<Diagnostic>,
    pub supported_entities: Vec<Uuid>,
}

struct Reference {
    sector: u32,
    instance: usize,
    origin: Vec3,
    position: Vec3,
    rotation: Quat,
}

fn reference(entity: &Entity) -> Result<Reference, String> {
    let component = entity.components.get(COLLIDER).ok_or("collider absent")?;
    if component.version != 1 {
        return Err("unsupported collider version".into());
    }
    let value = component.value()?;
    if value.get("geometry").and_then(|v| v.as_str()) != Some("original-carp-instance") {
        return Err("No supported collision resource: set geometry=original-carp-instance with an explicit sector, instance and source origin; visual assets do not imply a collider".into());
    }
    let integer = |name: &str| {
        value
            .get(name)
            .and_then(|v| v.as_u64())
            .ok_or_else(|| format!("collider {name} must be an unsigned integer"))
    };
    let sector = u32::try_from(integer("sector")?).map_err(|_| "collider sector out of range")?;
    let instance =
        usize::try_from(integer("instance")?).map_err(|_| "collider instance out of range")?;
    let origin: [f32; 3] = serde_json::from_value(
        value
            .get("origin")
            .ok_or("explicit collider source origin absent")?
            .clone(),
    )
    .map_err(|e| e.to_string())?;
    let transform = entity
        .components
        .get(TRANSFORM)
        .ok_or("collider transform absent")?;
    if transform.version != 1 {
        return Err("unsupported collider transform version".into());
    }
    let transform = transform.value()?;
    if transform.get("scale").is_some() {
        return Err("scaled collider transforms are unsupported".into());
    }
    let position: [f32; 3] = serde_json::from_value(
        transform
            .get("position")
            .ok_or("collider position absent")?
            .clone(),
    )
    .map_err(|e| e.to_string())?;
    let rotation: [f32; 4] = serde_json::from_value(
        transform
            .get("rotation")
            .ok_or("collider rotation absent")?
            .clone(),
    )
    .map_err(|e| e.to_string())?;
    let result = Reference {
        sector,
        instance,
        origin: origin.into(),
        position: position.into(),
        rotation: Quat::from_array(rotation),
    };
    if !result.origin.is_finite()
        || !result.position.is_finite()
        || !result.rotation.is_finite()
        || (result.rotation.length_squared() - 1.).abs() > 0.001
    {
        return Err("collider requires finite coordinates and unit quaternion".into());
    }
    Ok(result)
}

fn instantiate(
    entity: &Entity,
    r: &Reference,
    geometry: &CollisionGeometry,
) -> Result<Vec<CollisionTriangle>, String> {
    if r.instance >= geometry.instances {
        return Err("collision instance absent in source sector".into());
    }
    if geometry.unsupported_convex_records != 0 {
        return Err("source sector contains unsupported convex resources; complete selected-instance geometry cannot yet be certified".into());
    }
    let source: Vec<_> = geometry
        .triangles
        .iter()
        .enumerate()
        .filter(|(_, t)| t.instance_index == r.instance)
        .collect();
    if source.iter().any(|(_, t)| t.activation_group != 0) {
        return Err("collision instance requires an unsupported native activation group".into());
    }
    let walls: Vec<_> = geometry
        .walls
        .iter()
        .enumerate()
        .filter(|(_, w)| w.instance_index == r.instance)
        .collect();
    if walls.iter().any(|(_, w)| w.activation_group != 0) {
        return Err(
            "collision wall instance requires an unsupported native activation group".into(),
        );
    }
    let mut triangles = Vec::new();
    for (index, t) in source {
        if t.flags & 8 != 0 {
            continue;
        }
        let p = t
            .vertices
            .map(|p| r.position + r.rotation * (Vec3::new(p[2], p[1], p[0]) - r.origin));
        if p.iter().any(|v| !v.is_finite()) {
            return Err("nonfinite transformed collider".into());
        }
        triangles.push(CollisionTriangle {
            triangle: Triangle::new(p[0], p[1], p[2]),
            sector: r.sector,
            resource: t.model_id.into(),
            triangle_id: index as u32,
            material: t.material_key,
            owner: Some(*entity.id.as_bytes()),
        });
    }
    // Original finite wall rectangles; the same provisional two-sided policy
    // as streamed world walls. No support planes are created from these faces.
    for (index, w) in walls {
        let p = w
            .vertices
            .map(|p| r.position + r.rotation * (Vec3::new(p[2], p[1], p[0]) - r.origin));
        if p.iter().any(|v| !v.is_finite()) {
            return Err("nonfinite transformed wall collider".into());
        }
        for (face, ids) in [[0, 1, 2], [0, 2, 3]].into_iter().enumerate() {
            triangles.push(CollisionTriangle {
                triangle: Triangle::new(p[ids[0]], p[ids[1]], p[ids[2]]),
                sector: r.sector,
                resource: w.model_id.into(),
                triangle_id: 0x8000_0000 | (index as u32 * 2 + face as u32),
                material: w.material_key,
                owner: Some(*entity.id.as_bytes()),
            });
        }
    }
    if triangles.is_empty() {
        return Err("selected instance has no supported active collision surfaces".into());
    }
    Ok(triangles)
}

pub fn prepare(root: &Path, document: &Document) -> PreparedColliders {
    let mut out = PreparedColliders::default();
    let entities: Vec<_> = document
        .layers
        .values()
        .filter(|l| l.include_in_play)
        .flat_map(|l| l.entities.iter())
        .filter(|e| e.components.contains_key(COLLIDER))
        .collect();
    if entities.is_empty() {
        return out;
    }
    let mut loader = SectorLoader::new(root).map_err(|e| e.to_string());
    let mut cache = BTreeMap::new();
    let mut total = 0usize;
    for (ordinal, entity) in entities.into_iter().enumerate() {
        let result = (|| {
            if ordinal >= MAX_INSTANCES {
                return Err("authored collider budget exceeded (64 instances)".into());
            }
            let r = reference(entity)?;
            if let std::collections::btree_map::Entry::Vacant(entry) = cache.entry(r.sector) {
                let geometry = loader
                    .as_mut()
                    .map_err(|e| e.clone())?
                    .collision_geometry(r.sector)
                    .map_err(|e| e.to_string())?;
                entry.insert(geometry);
            }
            let triangles = instantiate(entity, &r, &cache[&r.sector])?;
            if total + triangles.len() > MAX_TRIANGLES {
                return Err("authored collider budget exceeded (100000 triangles)".into());
            }
            total += triangles.len();
            Ok(triangles)
        })();
        match result {
            Ok(triangles) => {
                out.supported_entities.push(entity.id);
                out.colliders.push((entity.id, triangles));
            }
            Err(message) => out.diagnostics.push(Diagnostic {
                code: "collider.unsupported".into(),
                severity: Severity::Acknowledgement,
                entity: Some(entity.id),
                message,
            }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rockport_document::Component;
    use serde_json::json;

    fn entity() -> Entity {
        let mut e = Entity::new("explicit collision fixture");
        e.components.insert(COLLIDER.into(),Component::new(json!({"geometry":"original-carp-instance","sector":141,"instance":0,"origin":[10.,20.,30.]})));
        e.components.insert(
            TRANSFORM.into(),
            Component::new(json!({"position":[1.,2.,3.],"rotation":[0.,0.,0.,1.]})),
        );
        e
    }
    #[test]
    fn rejects_implicit_visual_geometry_and_nonunit_rotation() {
        let mut e = entity();
        e.components
            .get_mut(COLLIDER)
            .unwrap()
            .set_field("geometry", json!("visual-mesh"))
            .unwrap();
        assert!(reference(&e).is_err());
        e = entity();
        e.components
            .get_mut(TRANSFORM)
            .unwrap()
            .set_field("rotation", json!([0., 0., 0., 2.]))
            .unwrap();
        assert!(reference(&e).is_err());
        e = entity();
        e.components
            .get_mut(COLLIDER)
            .unwrap()
            .set_field("instance", json!(-1))
            .unwrap();
        assert!(reference(&e).is_err());
    }
    #[test]
    fn explicit_origin_transforms_without_mutating_source_and_keeps_identity() {
        let e = entity();
        let r = reference(&e).unwrap();
        let geometry = CollisionGeometry {
            instances: 1,
            triangles: vec![nfsmw_formats::collision::Triangle {
                vertices: [[30., 20., 10.], [31., 20., 10.], [30., 21., 10.]],
                material_key: 42,
                flags: 0,
                strip_flags: 0,
                instance_flags: 0,
                activation_group: 0,
                instance_index: 0,
                model_id: 7,
            }],
            ..Default::default()
        };
        let triangles = instantiate(&e, &r, &geometry).unwrap();
        assert_eq!(triangles[0].triangle.a, Vec3::new(1., 2., 3.));
        assert_eq!(triangles[0].owner, Some(*e.id.as_bytes()));
        assert_eq!(geometry.triangles[0].vertices[0], [30., 20., 10.]);
        let mut disabled = geometry.clone();
        disabled.triangles[0].activation_group = 1;
        assert!(instantiate(&e, &r, &disabled).is_err());
    }
    #[test]
    #[ignore = "requires original installed NFS_MW_ROOT assets"]
    fn original_explicit_wall_instance_transforms_and_preserves_owner() {
        let root =
            std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT"));
        let mut loader = SectorLoader::new(&root).unwrap();
        let geometry = loader.collision_geometry(141).unwrap();
        let wall = geometry
            .walls
            .iter()
            .find(|w| w.activation_group == 0)
            .expect("sector 141 unconditional wall");
        let mut e = entity();
        e.components
            .get_mut(COLLIDER)
            .unwrap()
            .set_field("instance", json!(wall.instance_index))
            .unwrap();
        let out = instantiate(&e, &reference(&e).unwrap(), &geometry).unwrap();
        assert!(out.iter().any(|t| t.triangle_id & 0x8000_0000 != 0));
        assert!(out
            .iter()
            .all(|t| t.owner == Some(*e.id.as_bytes()) && t.sector == 141));
    }
}
