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
pub const DRIVE_FIELD: &str = "civilian_drive";
pub const SCENARIO_FIELD: &str = "traffic_scenario";

pub const SCENARIO_SPEED_FIELD: &str = "traffic_scenario_bmw_speed_kmh";

#[derive(Clone, Copy, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CollisionSetup {
    pub speed_kmh: f32,
    pub heading_degrees: f32,
    pub lateral_offset_m: f32,
    pub mass_kg: Option<f32>,
}

impl CollisionSetup {
    pub(crate) fn validate(self) -> Result<Self, String> {
        if !(0. ..=300.).contains(&self.speed_kmh)
            || !(-180. ..=180.).contains(&self.heading_degrees)
            || !(-10. ..=10.).contains(&self.lateral_offset_m)
            || self.mass_kg.is_some_and(|mass| !(100. ..=100_000.).contains(&mass))
        {
            return Err("collision scenario speed, heading or mass is out of range".into());
        }
        Ok(self)
    }
}
pub(crate) struct DriveSelection {
    pub start: u32,
    pub goal: u32,
    pub autonomous: bool,
}

impl DriveSelection {
    pub fn parse(value: &serde_json::Value) -> Result<Self, String> {
        let lane = |key| value.get(key).and_then(serde_json::Value::as_u64)
            .and_then(|id| u32::try_from(id).ok())
            .ok_or_else(|| format!("invalid civilian route lane {key}"));
        Ok(Self { start: lane("start")?, goal: lane("goal")?,
            autonomous: value.get("autonomous").and_then(serde_json::Value::as_bool)
                .ok_or("missing civilian driving mode")? })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct CrashWheel {
    pub center: Vec3,
    pub orientation: Quat,
    pub radius: f32,
    pub travel: f32,
    pub spring: f32,
    pub bump: f32,
    pub rebound: f32,
    pub preload: f32,
    pub lateral_coefficient: f32,
}

fn crash_wheels(profile: &VehicleProfile, model: &vehicles::VehicleModel, shift: Vec3) -> Vec<CrashWheel> {
    let Some(axles) = profile.axle_tuning() else { return Vec::new() };
    let mut wheels = Vec::new();
    for slot in 0..4 {
        let Some((_, _, center)) = model.wheels.iter().find(|(_, index, _)| *index == slot) else { continue };
        let axle = slot / 2;
        let spring = axles.springs[axle] * 175.1268;
        if spring <= 0. || axles.travel_m[axle] <= 0. { continue; }
        wheels.push(CrashWheel {
            orientation: Quat::IDENTITY,
            center: Vec3::from(*center) + shift, radius: profile.wheels[slot][3],
            travel: axles.travel_m[axle], spring, bump: axles.bump_damping[axle] * 175.1268,
            rebound: axles.rebound_damping[axle] * 175.1268,
            lateral_coefficient: axles.lateral_coefficient[axle],
            preload: profile.mass * 9.81 / (4. * spring),
        });
    }
    wheels
}

pub(crate) struct DrivingVehicle {
    pub definition: Definition,
    pub acceleration: vehicles::PursuitAcceleration,
    pub trailer: Option<Box<crate::traffic_trailer::TrailerRig>>,
    pub wheel_meshes: std::sync::Arc<[(usize, usize, [f32; 3])]>,
    pub crash_wheels: std::sync::Arc<[CrashWheel]>,
    pub model: vehicles::VehicleModel,
    pub drivetrain: vehicles::Drivetrain,
    pub mass: f32,
    pub radius: f32,
    pub wheelbase: f32,
    pub half_extents: [f32; 3],
    pub collision_shapes: std::sync::Arc<[Primitive]>,
    pub inertia_per_kg: Vec3,
    pub local_com: Vec3,
}

pub(crate) fn driving_vehicle(
    root: &Path,
    name: &str,
) -> Result<DrivingVehicle, Box<dyn std::error::Error>> {
    let source = vehicles::Source::open(root)?;
    let definition = CIVILIAN.iter().copied().find(|entry| entry.name == name)
        .ok_or("unknown civilian vehicle")?;
    driving_vehicle_from_source(&source, &source.attributes()?, definition)
}

pub(crate) fn driving_vehicle_from_source(
    source: &vehicles::Source,
    attributes: &AttributeIndex<'_>,
    definition: Definition,
) -> Result<DrivingVehicle, Box<dyn std::error::Error>> {
    let profile = vehicles::profile(attributes, definition)?;
    let drivetrain = profile.drivetrain()?.ok_or("this civilian has no powered drivetrain")?;
    if !drivetrain.ratios[2..].iter().all(|ratio| *ratio > 0.)
        || profile.wheels[0][3] <= 0. {
        return Err("incomplete civilian drivetrain".into());
    }
    let mut model = source.model(definition, &profile)?;
    let acceleration = profile.pursuit_acceleration(attributes, definition, &drivetrain)?;
    let body = BodyResource::read(source.global_carrier(), profile.collision_key)?;
    let mut wheels = crash_wheels(&profile, &model, -Vec3::Y * body.height());
    let mut mass = profile.mass;
    let half_extents = native_model_half_extents(body.bounds);
    let mut inertia = Vec3::from(native_racer_inertia(mass, half_extents, profile.inertia_scale));
    let model_rotation = Quat::from_rotation_y(std::f32::consts::PI);
    let mut local_com = model_rotation * Vec3::from(profile.local_com());
    let mut shapes = driving_shapes(&body, definition, source.global_carrier(), Vec3::ZERO)?;
    let mut rig = None;
    if let Some(towed) = trailer(attributes, source.global_carrier(), &body, &profile)? {
        let mut attachment = source.model(towed.definition, &towed.profile)?;
        let trailer_wheels = crash_wheels(&towed.profile, &attachment, towed.offset - Vec3::Y * body.height());
        translate(&mut attachment.scene, towed.offset);
        let mesh_offset = model.scene.meshes.len();
        model.wheels.extend(attachment.wheels.into_iter().map(|(mesh, slot, center)| {
            (mesh + mesh_offset, slot + 4, (Vec3::from(center) + towed.offset).to_array())
        }));
        model.scene.meshes.extend(attachment.scene.meshes);
        mass += towed.profile.mass;
        // The renderer uses the tire plane, the solver uses the cab center.
        let shift = towed.offset + Vec3::Y * (towed.body.height() - body.height());
        let trailer_shapes = driving_shapes(&towed.body, towed.definition, source.global_carrier(), shift)?;
        let trailer_inertia = Vec3::from(native_racer_inertia(
            towed.profile.mass, towed.extents.to_array(), towed.profile.inertia_scale,
        ));
        let trailer_com = shift + towed.center + model_rotation * Vec3::from(towed.profile.local_com());
        let bogie = -(towed.profile.wheels[0][0] + towed.profile.wheels[2][0]) * 0.5;
        let joint = crate::traffic_trailer::TrailerRig::new(
            towed.pin, towed.limits, towed.offset.z + bogie - towed.pin.z,
            mesh_offset, &model.scene.meshes, towed.definition.name, trailer_shapes, trailer_wheels,
            [profile.mass, towed.profile.mass], [local_com, trailer_com], [inertia, trailer_inertia],
        )?;
        shapes.extend_from_slice(&joint.shapes);
        wheels.extend_from_slice(&joint.wheels);
        (local_com, inertia) = joint.properties(body.height());
        rig = Some(Box::new(joint));
    }
    let wheelbase = profile.axle_tuning().map_or_else(
        || (profile.wheels[0][0] - profile.wheels[2][0]).abs().max(1.),
        |axles| axles.wheelbase_m.max(1.),
    );
    Ok(DrivingVehicle { definition, acceleration, trailer: rig, wheel_meshes: std::mem::take(&mut model.wheels).into(),
        crash_wheels: wheels.into(), model, drivetrain, mass, radius: profile.wheels[0][3],
        wheelbase, half_extents, collision_shapes: shapes.into(), inertia_per_kg: inertia / mass, local_com })
}

fn driving_shapes(
    body: &BodyResource,
    definition: Definition,
    global: &[u8],
    shift: Vec3,
) -> Result<Vec<Primitive>, Box<dyn std::error::Error>> {
    let flip = Quat::from_rotation_y(std::f32::consts::PI);
    let shapes = match body.geometry(definition, global)? {
        ParkedGeometry::Primitives(shapes) => shapes,
        // The dynamic solver accepts boxes and spheres. Retain the convex
        // resource's decoded chassis bounds as its dynamic proxy.
        ParkedGeometry::Convex(_) => vec![Primitive::Box {
            center: Vec3::ZERO, rotation: Quat::IDENTITY,
            half: native_model_half_extents(body.bounds).into(),
        }],
    };
    Ok(shapes.into_iter().map(|shape| match shape {
        Primitive::Box { center, rotation, half } => Primitive::Box {
            center: flip * center + shift, rotation: flip * rotation, half,
        },
        Primitive::Sphere { center, radius } => Primitive::Sphere {
            center: flip * center + shift, radius,
        },
    }).collect())
}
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
        let mut geometry = parked_geometry(definition, global, self.first, self.count, self.end)?;
        if definition.model_name == "SEMI" || definition.model_name.starts_with("TRAILER") {
            let socket = self.socket(global, definition.model_name == "SEMI")?;
            // These bodies are authored about an offset collision root.
            // Undo the socket basis and compensate the X reflection in
            // the common 180-degree conversion used by both solvers.
            let center = socket.origin - Vec3::Y * self.height();
            let convert = |p| (center + socket.basis * p) * Vec3::new(-1., 1., 1.);
            if let ParkedGeometry::Primitives(shapes) = &mut geometry {
                for shape in shapes {
                    match shape {
                        Primitive::Box { center, rotation, half } => {
                            *center = convert(*center);
                            let q = (socket.basis * *rotation).normalize();
                            *rotation = Quat::from_xyzw(q.x, -q.y, -q.z, q.w);
                            // The tractor rear contact box extends 499 mm
                            // below its own road plane. Do not make the road
                            // eject a resting rig on the first impact.
                            if (*rotation * Vec3::Y).y.abs() > 0.99999 {
                                let floor = -self.height();
                                let top = center.y + half.y;
                                if center.y - half.y < floor && top > floor {
                                    center.y = (floor + top) * 0.5;
                                    half.y = (top - floor) * 0.5;
                                }
                            }
                        }
                        Primitive::Sphere { center, .. } => *center = convert(*center),
                    }
                }
            }
        }
        Ok(geometry)
    }

    fn socket(&self, global: &[u8], tractor: bool) -> Result<crate::native_body_profile::FifthWheel, Box<dyn std::error::Error>> {
        crate::native_body_profile::fifth_wheel(global, self.first, self.count, if tractor { 0x400 } else { 0x800 })
    }
}

struct Trailer {
    definition: Definition,
    profile: VehicleProfile,
    body: BodyResource,
    offset: Vec3,
    pin: Vec3,
    center: Vec3,
    extents: Vec3,
    limits: [f32; 2],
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
    let cab = tractor.socket(global, true)?;
    let tow = body.socket(global, false)?;
    let render = |v: Vec3| Vec3::new(v.x, v.y, -v.z);
    // Both meshes already sit on their tire planes. Treat the difference
    // in socket heights as static suspension travel, not a lift of the load.
    let pin = render(cab.marker);
    let offset = (pin - render(tow.marker)).with_y(0.);
    let center = render(tow.origin) - Vec3::Y * body.height();
    let extents = (tow.basis * Vec3::from(native_model_half_extents(body.bounds))).abs();
    let limits = cab.limits(&tow)?;
    Ok(Some(Trailer {
        definition,
        profile,
        body,
        offset,
        pin,
        center,
        extents,
        limits,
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EffectPreview {
    #[default]
    Driving,
    Brake,
    Reverse,
    Skid,
    Impact,
    Horn,
    Rev,
    SignalLeft,
    SignalRight,
}
