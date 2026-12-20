//! GPU checkpoints from an in-memory ambient career. Positioning the car for
//! contact is a diagnostic shortcut. The resulting pursuit uses normal physics.
use glam::Vec3;
use nfsmw_render::{Driver, DrivingInput, Options};
use nfsmw_vehicle::{forward, FIXED_DT};
use rockport_runtime::{drive, npc_motion::RouteFollower};
use rockport_world::navigation::{Network, Route};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let network = Network::load_installed(&root)?;
    let route = Route {
        lanes: vec![10068],
        cost: 0.,
    };
    let start = RouteFollower::new(&network, &route)
        .and_then(|r| r.spawn_at(110.))
        .ok_or("missing test lane")?;
    let (mut scene, mut car, _) = drive::load_at(&root, Some(start))?;
    car.enable_rockport(&root, &mut scene)?;
    car.configure_ambient_police(&root, &mut scene)?;
    let options = Options {
        width: 1280,
        height: 720,
        capture_dir: Some("target/pursuit-career".into()),
        ..Default::default()
    };
    nfsmw_render::capture_streaming_driver(
        scene,
        options,
        car,
        ["patrol", "contact", "pressure", "camera", "result"]
            .map(String::from)
            .to_vec(),
        |drive, index| {
            if index == 0 {
                for _ in 0..300 {
                    drive.step(DrivingInput::default(), FIXED_DT);
                }
                return Ok(());
            }
            if index == 1 {
                let (position, yaw) = drive
                    .police_debug()
                    .next()
                    .map(|unit| (unit.position, unit.yaw))
                    .ok_or("no patrol admitted")?;
                let dir = forward(yaw);
                drive
                    .vehicle
                    .diagnostic_place_native(position - dir * 8., yaw)?;
                drive
                    .vehicle
                    .diagnostic_initial_motion(dir * 26., Vec3::ZERO)?;
                for _ in 0..110 {
                    drive.step(
                        DrivingInput {
                            brake: 0.3,
                            ..Default::default()
                        },
                        FIXED_DT,
                    );
                }
                assert!(drive.pursuit_career().unwrap().active);
            } else if index == 2 {
                for _ in 0..1550 {
                    drive.step(
                        DrivingInput {
                            brake: 1.,
                            handbrake: true,
                            ..Default::default()
                        },
                        FIXED_DT,
                    );
                }
                assert!(drive.pursuit_career().unwrap().active);
            } else {
                let age = if index == 3 { 0.85 } else { 2.25 };
                for _ in 0..4800 {
                    drive.step(
                        DrivingInput {
                            brake: 1.,
                            handbrake: true,
                            ..Default::default()
                        },
                        FIXED_DT,
                    );
                    if drive.pursuit_career().unwrap().summary_age >= age {
                        break;
                    }
                }
                assert!(drive.pursuit_career().unwrap().summary.is_some());
            }
            assert!(drive.hud_frame().pursuit.is_some());
            eprintln!("{:?}", drive.pursuit_career());
            Ok(())
        },
        |drive| drive.streaming_ready(),
    )
}
