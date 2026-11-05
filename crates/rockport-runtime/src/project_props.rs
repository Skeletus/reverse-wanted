//! Evidence-gated authored props; document UUIDs survive temporary runtime IDs.
use glam::{Mat4, Quat, Vec3};
use rockport_assets::{catalog::Catalog, props::OriginalProp};
use rockport_document::{
    Diagnostic, Document, Entity, Severity, COLLIDER, PROP, TRANSFORM, VISUAL,
};
use uuid::Uuid;

pub const MAX_AUTHORED_PROPS: usize = 128;

/// Stable within an immutable project session, independent of residency order.
pub fn draw_ids(document: &Document) -> std::collections::BTreeMap<Uuid, u32> {
    let mut ids: Vec<_> = document
        .layers
        .values()
        .flat_map(|l| &l.entities)
        .filter(|e| e.components.contains_key(PROP))
        .map(|e| e.id)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter()
        .enumerate()
        .map(|(i, id)| (id, 0xc000_0000 + i as u32))
        .collect()
}

pub fn source(entity: &Entity, catalog: &Catalog, draw_id: u32) -> Result<OriginalProp, String> {
    if draw_id < 0xc000_0000 {
        return Err("authored prop draw ID outside reserved range".into());
    }
    let component = entity.components.get(PROP).ok_or("prop component absent")?;
    if component.version != 1 {
        return Err("unsupported prop component version".into());
    }
    let value = component.value()?;
    let object = value.as_object().ok_or("prop must be an object")?;
    if object.len() != 1 {
        return Err(
            "nfsmw.prop accepts only asset; custom physics/destruction parameters are unsupported"
                .into(),
        );
    }
    let asset = value["asset"].as_str().ok_or("prop asset absent")?;
    if entity.components.contains_key(COLLIDER) || entity.components.contains_key(VISUAL) {
        return Err("prop owns its original visual and collision; separate collider/visual components are unsupported".into());
    }
    let mut source = catalog
        .entries
        .iter()
        .find(|e| e.id == asset)
        .and_then(|e| e.prop.clone())
        .ok_or_else(|| format!("unsupported original prop archetype: {asset}"))?;
    let transform = entity
        .components
        .get(TRANSFORM)
        .ok_or("prop transform absent")?
        .value()?;
    if transform.get("scale").is_some() {
        return Err("authored prop scaling is unsupported".into());
    }
    let position: [f32; 3] =
        serde_json::from_value(transform["position"].clone()).map_err(|e| e.to_string())?;
    let rotation: [f32; 4] =
        serde_json::from_value(transform["rotation"].clone()).map_err(|e| e.to_string())?;
    let q = Quat::from_array(rotation);
    if !Vec3::from(position).is_finite()
        || !q.is_finite()
        || (q.length_squared() - 1.).abs() > 0.001
    {
        return Err("prop transform must be finite with a unit quaternion".into());
    }
    source.original_pose = Mat4::from_rotation_translation(q, position.into());
    source.identity.disk_section = draw_id;
    source.identity.scene_id = 0;
    source.identity.placement_index = 0;
    source.identity.registration_offset = (1usize << 63) | draw_id as usize;
    source.identity.registration_index = (draw_id - 0xc000_0000) as usize;
    source.identity.scenery_handle = 0;
    Ok(source)
}

pub fn prepare(
    document: &Document,
    catalog: &Catalog,
) -> (Vec<(Uuid, OriginalProp)>, Vec<Diagnostic>) {
    let ids = draw_ids(document);
    let mut props = Vec::new();
    let mut diagnostics = Vec::new();
    for entity in document
        .layers
        .values()
        .filter(|l| l.include_in_play)
        .flat_map(|l| &l.entities)
        .filter(|e| e.components.contains_key(PROP))
    {
        let result = if props.len() >= MAX_AUTHORED_PROPS {
            Err("authored prop limit is 128 per Play session".into())
        } else {
            source(entity, catalog, ids[&entity.id])
        };
        match result {
            Ok(source) => props.push((entity.id, source)),
            Err(message) => diagnostics.push(Diagnostic {
                code: "prop.unsupported".into(),
                severity: Severity::Error,
                entity: Some(entity.id),
                message,
            }),
        }
    }
    (props, diagnostics)
}
