//! Shared original-placement scenario preparation; no replacement geometry.
use glam::Vec3;
use nfsmw_render::{Driver, DrivingInput, Scene, SceneUpdate};
use nfsmw_vehicle::{static_collision::Primitive, FIXED_DT};
use rockport_assets::{props::OriginalProp, sector::SectorLoader};
use rockport_runtime::drive::{self, Drive};
use std::{
    collections::BTreeMap,
    path::Path,
    time::{Duration, Instant},
};
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub struct Fixture {
    pub scene: Scene,
    pub drive: Drive,
    pub source: OriginalProp,
    pub toward: Vec3,
}

pub fn load(root: &Path, sector: u32) -> Result<Fixture> {
    load_selected(root, sector, None)
}

#[allow(dead_code)] // Other examples include this fixture without selecting a registration.
pub fn load_registration(root: &Path, sector: u32, registration: usize) -> Result<Fixture> {
    load_selected(root, sector, Some(registration))
}

fn load_selected(root: &Path, sector: u32, registration: Option<usize>) -> Result<Fixture> {
    let selected = |source: &OriginalProp| {
        registration.map_or(
            source.attribute_key == rockport_assets::props::CONE_ATTRIBUTE_KEY,
            |id| source.identity.registration_offset == id,
        )
    };
    let mut loader = SectorLoader::new(root)?;
    let requested = loader
        .load_prop_registrations(sector)?
        .into_iter()
        .find(selected)
        .ok_or("requested sector has no supported original prop")?;
    let anchor = requested.original_pose.transform_point3(Vec3::ZERO);
    let (scene, mut drive) = match drive::load_at(root, Some((anchor, 0.))) {
        Ok((scene, drive, _)) => (scene, drive),
        Err(error) => {
            eprintln!("single-sector fixture admission failed ({error}); loading original neighbors through Rockport streaming");
            let (mut scene, mut drive, _) = drive::load(root)?;
            drive.enable_rockport(root, &mut scene)?;
            drive.vehicle.diagnostic_place_native(anchor, 0.)?;
            let mut resident = BTreeMap::new();
            let start = Instant::now();
            loop {
                let mut ready = Vec::new();
                for update in drive.take_scene_updates() {
                    match update {
                        SceneUpdate::Load { id, scene } => {
                            resident.insert(id, scene);
                            ready.push(id);
                        }
                        SceneUpdate::PreparedLoad { id, .. } => {
                            resident.insert(id, loader.load(id)?.0);
                            ready.push(id);
                        }
                        SceneUpdate::Unload { id } => {
                            resident.remove(&id);
                        }
                        _ => {}
                    }
                }
                // CPU fixture acknowledgement only. GPU capture follows using
                // the actual retained original scenes and transformed bodies.
                drive.sectors_ready(&ready);
                if drive.streaming_ready()
                    && drive
                        .props
                        .originals
                        .contains_key(&(requested.identity.registration_offset as u64))
                {
                    break;
                }
                if start.elapsed() > Duration::from_secs(90) {
                    return Err("original prop neighbor admission timed out".into());
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            for (_, world) in resident {
                scene.meshes.extend(world.meshes);
            }
            (scene, drive)
        }
    };
    let mut sources: Vec<_> = drive.props.originals.values().cloned().collect();
    sources.sort_by(|a, b| {
        a.original_pose
            .w_axis
            .truncate()
            .distance_squared(anchor)
            .total_cmp(&b.original_pose.w_axis.truncate().distance_squared(anchor))
    });
    for source in sources.into_iter().filter(selected) {
        let (_, mut rotation, _) = source.original_pose.to_scale_rotation_translation();
        let mut center = source
            .original_pose
            .transform_point3(source.placed_center());
        let mut half = source.half_extents;
        if let Some(part) = source
            .compound
            .as_ref()
            .and_then(|collision| collision.boxes.iter().find(|part| part.dynamic_enabled))
        {
            let c = part.local_center_native;
            let q = part.rotation_native;
            let h = part.half_extents_native;
            center += rotation * Vec3::new(c.z, c.y, c.x);
            rotation *= glam::Quat::from_xyzw(-q.z, -q.y, -q.x, q.w);
            half = Vec3::new(h.z, h.y, h.x);
        }
        for yaw in [
            0.,
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::PI,
            -std::f32::consts::FRAC_PI_2,
            std::f32::consts::FRAC_PI_4,
            -std::f32::consts::FRAC_PI_4,
        ] {
            let toward = nfsmw_vehicle::forward(yaw);
            let mut position = center - toward * 3.;
            let Some(y) = drive.world.ground_height(position + Vec3::Y * 3., 0.5, 8.) else {
                continue;
            };
            if (y - source.original_pose.w_axis.y).abs() > 1.5 {
                continue;
            }
            position.y = y;
            drive.vehicle.diagnostic_place_native(position, yaw)?;
            let vehicle_front = drive
                .vehicle
                .static_collision_primitives_world()
                .into_iter()
                .map(|p| match p {
                    Primitive::Box {
                        center,
                        rotation,
                        half,
                    } => center.dot(toward) + (rotation.conjugate() * toward).abs().dot(half),
                    Primitive::Sphere { center, radius } => center.dot(toward) + radius,
                })
                .fold(f32::NEG_INFINITY, f32::max);
            let prop_back = center.dot(toward) - (rotation.conjugate() * toward).abs().dot(half);
            position += toward * (prop_back - vehicle_front - 0.08);
            let Some(y) = drive.world.ground_height(position + Vec3::Y * 3., 0.5, 8.) else {
                continue;
            };
            position.y = y;
            drive.vehicle.diagnostic_place_native(position, yaw)?;
            drive.props.reset();
            for _ in 0..180 {
                drive.step(DrivingInput::default(), FIXED_DT);
            }
            if drive.vehicle.telemetry.boundary_blocked || !drive.vehicle.state.position.is_finite()
            {
                continue;
            }
            // Ordinary static contact during settling is acceptable, but a large
            // drift means this road pose is not a controlled approach fixture.
            if drive.vehicle.state.position.distance(position) > 1. {
                continue;
            }
            drive.props.reset();
            return Ok(Fixture {
                scene,
                drive,
                source,
                toward,
            });
        }
    }
    Err("no road-supported original prop approach in selected loaded sector".into())
}
