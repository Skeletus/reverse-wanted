use glam::Vec3;
use nfsmw_render::{Mesh, Scene, Texture, Vertex};
use nfsmw_vehicle::Triangle;
use rockport_assets::catalog::{Catalog, CatalogEntry};
use rockport_document::{Component, Document, Entity, SceneKind, PROP, SPAWN, TRANSFORM, VISUAL};
use serde_json::json;

pub const SPAWN_POSITION: Vec3 = Vec3::new(0., 0., 650.);
pub const TARGET_NAME: &str = "Impact lane target";
pub const HALF_SIZE: f32 = 800.;

pub fn terrain() -> (Scene, Vec<Triangle>) {
    let corners = [
        Vec3::new(-HALF_SIZE, 0., HALF_SIZE),
        Vec3::new(HALF_SIZE, 0., HALF_SIZE),
        Vec3::new(HALF_SIZE, 0., -HALF_SIZE),
        Vec3::new(-HALF_SIZE, 0., -HALF_SIZE),
    ];
    let triangles = vec![
        Triangle::new(corners[0], corners[1], corners[2]),
        Triangle::new(corners[0], corners[2], corners[3]),
    ];
    let mesh = |name: &str, corners: [Vec3; 4], rgba: Vec<u8>, tiled: bool| Mesh {
        environment: None,
        name: name.into(),
        vertices: corners
            .into_iter()
            .map(|p| Vertex {
                position: p.to_array(),
                normal: Vec3::Y.to_array(),
                uv: if tiled {
                    [p.x / 24., p.z / 24.]
                } else {
                    [0.; 2]
                },
                color: [1.; 4],
            })
            .collect(),
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: Texture {
            width: if tiled { 2 } else { 1 },
            height: if tiled { 2 } else { 1 },
            rgba: rgba.into(),
        },
        tint: [1.; 4],
        transparent: false,
    };
    let mut meshes = vec![mesh(
        "Engine-authored testing surface",
        corners,
        vec![
            93, 93, 96, 255, 105, 105, 108, 255, 105, 105, 108, 255, 93, 93, 96, 255,
        ],
        true,
    )];
    for x in [-5., 5.] {
        meshes.push(mesh(
            "Impact lane marking",
            [
                Vec3::new(x, 0.012, 675.),
                Vec3::new(x + 0.2, 0.012, 675.),
                Vec3::new(x + 0.2, 0.012, -750.),
                Vec3::new(x, 0.012, -750.),
            ],
            vec![230, 202, 110, 255],
            false,
        ));
    }
    (Scene { meshes }, triangles)
}

pub fn preview(root: &std::path::Path) -> Result<Scene, String> {
    use nfsmw_render::Driver;
    let crate::drive::LoadedWorld {
        mut scene, driver, ..
    } = crate::drive::load_world(
        root,
        Some((SPAWN_POSITION, 0.)),
        SceneKind::PropTestingGrounds,
        &[],
    )
    .map_err(|e| e.to_string())?;
    for part in driver.frame().mesh_transforms {
        let matrix = glam::Mat4::from_cols_array_2d(&part.matrix);
        for vertex in &mut scene.meshes[part.mesh_index].vertices {
            vertex.position = matrix.transform_point3(vertex.position.into()).to_array();
            vertex.normal = matrix
                .transform_vector3(vertex.normal.into())
                .normalize_or_zero()
                .to_array();
        }
    }
    Ok(scene)
}

pub fn classification(entry: &CatalogEntry) -> &'static str {
    match &entry.prop {
        Some(prop)
            if prop.barrel.as_ref().is_some_and(|r| {
                r.source.sequence_key == rockport_assets::thin_props::LIGHT_SEQUENCE
            }) =>
        {
            "Breakable light or pole · original release sequence"
        }
        Some(prop)
            if prop.barrel.as_ref().is_some_and(|r| {
                r.source.sequence_key == rockport_assets::thin_props::HEAD_SEQUENCE
            }) =>
        {
            "Suspended signal head / original impact wake"
        }
        Some(prop)
            if prop.barrel.as_ref().is_some_and(|r| {
                r.source.sequence_key == rockport_assets::thin_props::CABLE_SEQUENCE
            }) =>
        {
            "Suspended traffic cable"
        }
        Some(prop)
            if prop.barrel.as_ref().is_some_and(|r| {
                matches!(
                    r.source.sequence_key,
                    rockport_assets::thin_props::TREE_SEQUENCE
                        | rockport_assets::thin_props::SHRUB_SEQUENCE
                )
            }) =>
        {
            "Breakable vegetation · original fragments"
        }
        Some(prop) if prop.kind == rockport_assets::props::PropKind::FixedPropaneBase => {
            "Fixed propane base"
        }
        Some(prop) if prop.kind == rockport_assets::props::PropKind::ChevronSign => {
            "Breakable chevron · original detach sequence"
        }
        Some(prop) if prop.kind == rockport_assets::props::PropKind::PinnedMetalPost => {
            "Pinned metal post · original detach sequence"
        }
        Some(prop) if prop.guarded_release.is_some_and(|r| r > 0.) => {
            "Pinned movable · original release threshold"
        }
        Some(prop)
            if prop
                .barrel
                .as_ref()
                .is_some_and(|r| rockport_assets::impact_fragments::is_detach_program(r)) =>
        {
            "Breakable · original detach fragments"
        }
        Some(prop) if prop.kind == rockport_assets::props::PropKind::BreakableGlass => {
            "Breakable glass · original shards"
        }
        Some(prop)
            if prop.barrel.as_ref().is_some_and(|r| {
                r.source.sequence_key == rockport_assets::impact_fragments::SEQUENCE
            }) =>
        {
            "Breakable · original impact fragments"
        }
        Some(prop) if prop.kind == rockport_assets::props::PropKind::CoinRelease => {
            "Pinned movable · original coin release"
        }
        Some(prop)
            if prop.barrel.as_ref().is_some_and(|r| {
                rockport_assets::wood_impact::action_count(r.source.sequence_key).is_some()
            }) =>
        {
            if rockport_assets::wood_impact::bound_fragments(prop.collision_key) > 0 {
                "Breakable wood · original impact fragments and sound"
            } else {
                "Movable · original wood impact sound"
            }
        }
        Some(prop)
            if prop.barrel.as_ref().is_some_and(|r| {
                r.source.sequence_key == rockport_assets::impact_fragments::SHELTER
            }) =>
        {
            "Bus shelter · six impact fragments"
        }
        Some(prop)
            if prop.barrel.as_ref().is_some_and(|r| {
                r.source.sequence_key == rockport_assets::impact_fragments::BOOTH
            }) =>
        {
            "Telephone booth · six detach fragments"
        }
        Some(prop) if prop.barrel.is_some() => "Pinned barrel · original detach sequence",
        Some(prop) if prop.destruction.is_some() => "Breakable · provisional",
        Some(_) => "Movable · provisional",
        None if entry
            .original
            .as_ref()
            .is_some_and(|source| !source.registrations.is_empty()) =>
        {
            "Original registration · physics unsupported"
        }
        None if entry.grouped_model() => "Group-controlled scenery · visual preview",
        None => "Visual only · original physics unknown",
    }
}

pub fn asset_entity(entry: &CatalogEntry, name: String, x: f32, z: f32) -> Entity {
    let mut entity = Entity::new(name);
    let y = if let Some(prop) = &entry.prop {
        prop.half_extents.y - prop.placed_center().y
    } else {
        -entry.bounds[0].y
    };
    let transform = json!({"position": [x, y, z], "rotation": [0., 0., 0., 1.]});
    entity
        .extra
        .insert("testing_initial_transform".into(), transform.clone());
    entity
        .components
        .insert(TRANSFORM.into(), Component::new(transform));
    let component = if entry.prop.is_some() { PROP } else { VISUAL };
    entity
        .components
        .insert(component.into(), Component::new(json!({"asset": entry.id})));
    entity
}

/// Place the first driveable collision volume on the lane centerline.
/// Original models can have pivots several meters away from their collision.
pub fn impact_target(entry: &CatalogEntry, x: f32, z: f32) -> Entity {
    let mut center = Vec3::ZERO;
    if let Some(prop) = &entry.prop {
        center = prop.placed_center();
        if let Some(part) = prop
            .compound
            .as_ref()
            .and_then(|shape| shape.boxes.iter().find(|part| part.dynamic_enabled))
        {
            let native = part.local_center_native;
            center += Vec3::new(native.z, native.y, native.x);
        }
    }
    let mut entity = asset_entity(
        entry,
        format!("{TARGET_NAME} · {}", entry.name),
        x - center.x,
        z - center.z,
    );
    entity.extra.insert("impact_target".into(), json!(true));
    entity
}

pub fn document(catalog: &Catalog) -> Document {
    let mut document = Document::default();
    document.project.world_profile = SceneKind::PropTestingGrounds.profile().into();
    let lane = document.add_layer("Impact lane");
    let mut spawn = Entity::new("BMW M3 GTR · impact lane start");
    spawn.components.insert(
        TRANSFORM.into(),
        Component::new(json!({
            "position": SPAWN_POSITION.to_array(), "rotation": [0., 0., 0., 1.]
        })),
    );
    spawn.components.insert(
        SPAWN.into(),
        Component::new(json!({
            "position": SPAWN_POSITION.to_array(), "yaw": 0.
        })),
    );
    document.layers.get_mut(&lane).unwrap().entities.push(spawn);
    let mut galleries = std::collections::BTreeMap::<(u8, &str), Vec<&CatalogEntry>>::new();
    // Only the small, already-decoded compatibility gallery is initially instantiated.
    // The complete metadata catalog is browsed and spawned lazily in the panel.
    for entry in catalog
        .entries
        .iter()
        .filter(|entry| entry.original.is_none())
        .take(40)
    {
        let group = match &entry.prop {
            None => (0, rockport_assets::catalog::visual_category(&entry.name)),
            Some(prop) if prop.destruction.is_some() || prop.barrel.is_some() => {
                (2, "Breakable gallery")
            }
            Some(_) => (1, "Movable gallery"),
        };
        galleries.entry(group).or_default().push(entry);
    }
    let mut row_z = 600.;
    for ((_, name), entries) in galleries {
        let id = document.add_layer(name);
        for row in entries.chunks(8) {
            for (column, entry) in row.iter().enumerate() {
                let x = 32. + column as f32 * 28.;
                document
                    .layers
                    .get_mut(&id)
                    .unwrap()
                    .entities
                    .push(asset_entity(
                        entry,
                        format!("{} [{}]", entry.name, entry.id),
                        x,
                        row_z,
                    ));
            }
            row_z -= 32.;
        }
        row_z -= 24.;
    }
    document
}

#[derive(Default)]
pub(crate) struct ImpactTest {
    pub asset: String,
    pub body_id: u64,
    pub speed: Option<f32>,
    pub vehicle_impulse: [f32; 3],
    pub vehicle_angular_delta: [f32; 3],
    pub destroyed: bool,
    pub fragments: usize,
    pub audio_requests: usize,
    pub particles_emitted: bool,
    pub errors: Vec<String>,
}

impl ImpactTest {
    pub fn new(asset: String, body_id: u64) -> Self {
        Self {
            asset,
            body_id,
            ..Self::default()
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new(std::mem::take(&mut self.asset), self.body_id);
    }
}
