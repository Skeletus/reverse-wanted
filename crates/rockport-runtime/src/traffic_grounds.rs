//! Local vehicle displays and parked collision fixtures for Rockport Editor.
use glam::{Quat, Vec3};
use nfsmw_render::Scene;
use nfsmw_vehicle::{
    native_rigidbody::{native_model_half_extents, native_racer_inertia},
    static_collision::{CollisionTriangle, Primitive},
    Triangle,
};
use rockport_assets::{
    attribute_layout::AttributeIndex,
    vehicles::{self, Definition, VehicleProfile, CIVILIAN},
};
use std::path::Path;

pub const START: Vec3 = Vec3::new(0., 0., 650.);
pub const TARGET_FIELD: &str = "traffic_collision_target";

pub struct Display {
    pub definition: Definition,
    pub position: Vec3,
    pub profile: VehicleProfile,
    pub dimensions: [f32; 3],
    pub packet_inertia: [f32; 3],
    pub collision_parts: usize,
    pub parked_collision: bool,
}

pub struct Grounds {
    pub scene: Scene,
    pub displays: Vec<Display>,
    pub unavailable: Vec<String>,
}

struct BodyResource {
    bounds: [i16; 3],
    first: usize,
    count: usize,
    end: usize,
}

impl BodyResource {
    fn read(global: &[u8], key: u32) -> Result<Self, Box<dyn std::error::Error>> {
        let (bounds, first, count, end) = crate::native_body_profile::collision_model(global, key)?;
        Ok(Self {
            bounds,
            first,
            count,
            end,
        })
    }

    fn height(&self) -> f32 {
        native_model_half_extents(self.bounds)[1]
    }

    fn geometry(
        &self,
        definition: Definition,
        global: &[u8],
    ) -> Result<ParkedGeometry, Box<dyn std::error::Error>> {
        parked_geometry(definition, global, self.first, self.count, self.end)
    }
}

struct Trailer {
    definition: Definition,
    profile: VehicleProfile,
    body: BodyResource,
    offset: Vec3,
}

fn trailer(
    attributes: &AttributeIndex<'_>,
    global: &[u8],
    tractor: &BodyResource,
    profile: &VehicleProfile,
) -> Result<Option<Trailer>, Box<dyn std::error::Error>> {
    let Some(key) = profile.towed_collection else {
        return Ok(None);
    };
    let definition = CIVILIAN
        .iter()
        .copied()
        .find(|entry| entry.collection == key)
        .ok_or("towed collection is outside the civilian catalog")?;
    let profile = vehicles::profile(attributes, definition)?;
    let body = BodyResource::read(global, profile.collision_key)?;
    let tractor_pin =
        crate::native_body_profile::fifth_wheel(global, tractor.first, tractor.count, 0x400)?;
    let trailer_pin =
        crate::native_body_profile::fifth_wheel(global, body.first, body.count, 0x800)?;
    let offset = Quat::from_rotation_y(std::f32::consts::PI) * (tractor_pin - trailer_pin)
        + Vec3::Y * (tractor.height() - body.height());
    Ok(Some(Trailer {
        definition,
        profile,
        body,
        offset,
    }))
}

pub fn display_position(index: usize) -> Vec3 {
    Vec3::new(
        13. + 9. * (index % 9) as f32,
        0.,
        650. - 24. * (index / 9) as f32,
    )
}

pub fn preview(root: &Path) -> Result<Grounds, String> {
    let source = vehicles::Source::open(root).map_err(|error| error.to_string())?;
    let attributes = source.attributes().map_err(|error| error.to_string())?;
    let global = source.global_carrier();
    let (scene, _) = crate::testing_grounds::terrain();
    let mut grounds = Grounds {
        scene,
        displays: Vec::new(),
        unavailable: Vec::new(),
    };
    for (i, &definition) in CIVILIAN.iter().enumerate() {
        let entry = (|| {
            let profile = vehicles::profile(&attributes, definition)?;
            let mut model = source.model(definition, &profile)?.scene;
            let body = BodyResource::read(global, profile.collision_key)?;
            let geometry = body.geometry(definition, global);
            if let Some(towed) = trailer(&attributes, global, &body, &profile)? {
                let mut towed_model = source.model(towed.definition, &towed.profile)?.scene;
                translate(&mut towed_model, towed.offset);
                model.meshes.extend(towed_model.meshes);
            }
            let collision_parts = geometry.as_ref().map_or(0, |source| source.parts());
            let parked_collision = geometry.is_ok();
            let position = display_position(i);
            let half_extents = native_model_half_extents(body.bounds);
            let dimensions = half_extents.map(|half| half * 2.);
            let packet_inertia = native_racer_inertia(profile.mass, half_extents, profile.inertia_scale);
            Ok::<_, Box<dyn std::error::Error>>((
                model,
                Display {
                    definition,
                    position,
                    profile,
                    dimensions,
                    packet_inertia,
                    collision_parts,
                    parked_collision,
                },
            ))
        })();
        match entry {
            Ok((mut model, display)) => {
                translate(&mut model, display.position);
                grounds.scene.meshes.extend(model.meshes);
                grounds.displays.push(display);
            }
            Err(error) => grounds
                .unavailable
                .push(format!("{}: {error}", definition.name)),
        }
    }
    Ok(grounds)
}

fn translate(scene: &mut Scene, position: Vec3) {
    for mesh in &mut scene.meshes {
        for vertex in &mut mesh.vertices {
            vertex.position = (Vec3::from(vertex.position) + position).to_array();
        }
    }
}

enum ParkedGeometry {
    Primitives(Vec<Primitive>),
    Convex(Vec<[Vec3; 3]>),
}

impl ParkedGeometry {
    fn parts(&self) -> usize {
        match self {
            Self::Primitives(shapes) => shapes.len(),
            Self::Convex(_) => 1,
        }
    }
}

fn parked_geometry(
    definition: Definition,
    global: &[u8],
    first: usize,
    count: usize,
    end: usize,
) -> Result<ParkedGeometry, Box<dyn std::error::Error>> {
    if definition.name == "TRAFCAMPER" {
        // The camper carries a 0x50 point-list child and no eligible 0x02
        // primitive. The parked fixture uses the convex hull of those points.
        let points = crate::native_body_profile::ground_probes(&global[first..end], count)?;
        return Ok(ParkedGeometry::Convex(convex_faces(&points)?));
    }
    crate::native_body_profile::world_primitives(global, first, count, Vec3::ZERO)
        .map(ParkedGeometry::Primitives)
}

fn convex_faces(points: &[Vec3]) -> Result<Vec<[Vec3; 3]>, &'static str> {
    const EPSILON: f32 = 1e-5;
    if points.len() < 4 || points.len() > 16 {
        return Err("invalid parked convex point count");
    }
    let seed = (2..points.len())
        .find_map(|c| {
            let cross = (points[1] - points[0]).cross(points[c] - points[0]);
            (2..points.len())
                .find(|&d| cross.dot(points[d] - points[0]).abs() > EPSILON)
                .map(|d| [0, 1, c, d])
        })
        .ok_or("parked convex point list has no tetrahedron")?;
    let inside = seed.into_iter().map(|index| points[index]).sum::<Vec3>() * 0.25;
    let normal = |[a, b, c]: [usize; 3]| {
        (points[b] - points[a])
            .cross(points[c] - points[a])
            .normalize_or_zero()
    };
    let orient = |mut face: [usize; 3]| {
        if normal(face).dot(inside - points[face[0]]) > 0. {
            face.swap(1, 2);
        }
        face
    };
    let [a, b, c, d] = seed;
    let mut faces = vec![
        orient([a, b, c]),
        orient([a, d, b]),
        orient([b, d, c]),
        orient([c, d, a]),
    ];
    for (index, &point) in points
        .iter()
        .enumerate()
        .filter(|(index, _)| !seed.contains(index))
    {
        let mut horizon = std::collections::BTreeMap::<[usize; 2], usize>::new();
        faces.retain(|&face @ [a, b, c]| {
            if normal(face).dot(point - points[a]) <= EPSILON {
                return true;
            }
            for mut edge in [[a, b], [b, c], [c, a]] {
                edge.sort_unstable();
                *horizon.entry(edge).or_default() += 1;
            }
            false
        });
        faces.extend(
            horizon
                .into_iter()
                .filter(|&(_, count)| count == 1)
                .map(|([a, b], _)| orient([a, b, index])),
        );
    }
    Ok(faces
        .into_iter()
        .map(|face| face.map(|index| points[index]))
        .collect())
}

/// Build one explicitly selected parked target for the host's swept triangle solver.
pub(crate) fn parked_target(
    root: &Path,
    name: &str,
) -> Result<(Scene, Vec<CollisionTriangle>), Box<dyn std::error::Error>> {
    let definition = CIVILIAN
        .iter()
        .copied()
        .find(|definition| definition.name == name)
        .ok_or("unknown civilian collision target")?;
    let source = vehicles::Source::open(root)?;
    let attributes = source.attributes()?;
    let profile = vehicles::profile(&attributes, definition)?;
    let global = source.global_carrier();
    let body = BodyResource::read(global, profile.collision_key)?;
    let geometry = body.geometry(definition, global)?;
    let position = START - Vec3::Z * 32.;
    let mut scene = source.model(definition, &profile)?.scene;
    translate(&mut scene, position);
    let mut faces = collision_faces(
        geometry,
        position + Vec3::Y * body.height(),
        profile.collision_key,
    );
    if let Some(towed) = trailer(&attributes, global, &body, &profile)? {
        let position = position + towed.offset;
        let mut towed_model = source.model(towed.definition, &towed.profile)?.scene;
        translate(&mut towed_model, position);
        scene.meshes.extend(towed_model.meshes);
        faces.extend(collision_faces(
            towed.body.geometry(towed.definition, global)?,
            position + Vec3::Y * towed.body.height(),
            towed.profile.collision_key,
        ));
    }
    Ok((scene, faces))
}

fn collision_faces(
    geometry: ParkedGeometry,
    origin: Vec3,
    resource: u32,
) -> Vec<CollisionTriangle> {
    let orientation = Quat::from_rotation_y(std::f32::consts::PI);
    let mut faces = Vec::new();
    let mut add = |[a, b, c]: [Vec3; 3]| {
        faces.push(CollisionTriangle {
            owner: None,
            triangle: Triangle::new(a, b, c),
            sector: 0,
            resource,
            // The existing obstacle route reserves bit 31 for compound chassis
            // contact. Anonymous untagged faces feed the terrain probes.
            triangle_id: 0x8000_0000 | faces.len() as u32,
            material: 0,
        });
    };
    let shapes = match geometry {
        ParkedGeometry::Convex(triangles) => {
            for triangle in triangles {
                add(triangle.map(|v| origin + orientation * v));
            }
            Vec::new()
        }
        ParkedGeometry::Primitives(shapes) => shapes,
    };
    for shape in shapes {
        match shape {
            Primitive::Box {
                center,
                rotation,
                half,
            } => {
                let vertices: [Vec3; 8] = std::array::from_fn(|i| {
                    let signs = Vec3::new(
                        if i & 1 == 0 { -1. } else { 1. },
                        if i & 2 == 0 { -1. } else { 1. },
                        if i & 4 == 0 { -1. } else { 1. },
                    );
                    origin + orientation * (center + rotation * (signs * half))
                });
                for [a, b, c, d] in [
                    [0, 2, 3, 1],
                    [4, 5, 7, 6],
                    [0, 4, 6, 2],
                    [1, 3, 7, 5],
                    [0, 1, 5, 4],
                    [2, 6, 7, 3],
                ] {
                    add([vertices[a], vertices[b], vertices[c]]);
                    add([vertices[a], vertices[c], vertices[d]]);
                }
            }
            Primitive::Sphere { center, radius } => {
                let center = origin + orientation * center;
                let rim = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z];
                for i in 0..4 {
                    let next = (i + 1) % 4;
                    for unit in [
                        [Vec3::Y, rim[next], rim[i]],
                        [Vec3::NEG_Y, rim[i], rim[next]],
                    ] {
                        sphere_face(unit, 2, &mut |triangle| {
                            add(triangle.map(|v| center + v * radius))
                        });
                    }
                }
            }
        }
    }
    faces
}

fn sphere_face([a, b, c]: [Vec3; 3], depth: u8, add: &mut impl FnMut([Vec3; 3])) {
    // The host static solver takes triangles. Preserve the original sphere
    // center and radius and subdivide an inscribed octahedron for the fixture.
    if depth == 0 {
        add([a, b, c]);
        return;
    }
    let [ab, bc, ca] = [
        (a + b).normalize(),
        (b + c).normalize(),
        (c + a).normalize(),
    ];
    for triangle in [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]] {
        sphere_face(triangle, depth - 1, add);
    }
}
