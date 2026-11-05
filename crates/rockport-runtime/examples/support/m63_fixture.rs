//! Shared original-placement scenario preparation; no replacement geometry.
use glam::Vec3;
use nfsmw_render::{Driver, DrivingInput, Scene};
use nfsmw_vehicle::{static_collision::Primitive, FIXED_DT};
use rockport_assets::{props::OriginalProp, sector::SectorLoader};
use rockport_runtime::drive::{self, Drive};
use std::path::Path;
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub struct Fixture {
    pub scene: Scene,
    pub drive: Drive,
    pub source: OriginalProp,
    pub toward: Vec3,
}

pub fn load(root: &Path, sector: u32) -> Result<Fixture> {
    let mut loader = SectorLoader::new(root)?;
    let requested = loader
        .load_prop_registrations(sector)?
        .into_iter()
        .next()
        .ok_or("requested sector has no supported original prop")?;
    let anchor = requested.original_pose.transform_point3(Vec3::ZERO);
    let (scene, mut drive, _) = drive::load_at(root, Some((anchor, 0.)))?;
    let mut sources: Vec<_> = drive.props.originals.values().cloned().collect();
    sources.sort_by(|a, b| {
        a.original_pose
            .w_axis
            .truncate()
            .distance_squared(anchor)
            .total_cmp(&b.original_pose.w_axis.truncate().distance_squared(anchor))
    });
    for source in sources {
        let center = source.original_pose.transform_point3(source.local_center);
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
            let (_, rotation, _) = source.original_pose.to_scale_rotation_translation();
            let prop_back = center.dot(toward)
                - (rotation.conjugate() * toward)
                    .abs()
                    .dot(source.half_extents);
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
