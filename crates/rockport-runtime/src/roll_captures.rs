//! Actual simulated roll states rendered with original car assets on a test floor.
use nfsmw_render::{Driver, DrivingInput, Options};
use std::{error::Error, path::Path};

pub(crate) fn run(
    root: &Path,
    destination: &Path,
    mut options: Options,
) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(destination)?;
    let (mut scene, mut drive, report) = crate::drive::load(root)?;
    drive.diagnostic_flat_scene(&mut scene)?;
    options.capture_dir = Some(destination.into());
    let mut frames = Vec::new();
    std::fs::write(destination.join("fixture.txt"),format!("{report}\nDiagnostic flat checker replaces scenery only in this capture fixture. Original car meshes/textures, normal chassis and wheel transforms, native physics, automatic transmission, idle brake, collision guards and chase camera are used. No poses/velocities/roll angles are injected. Playable Rockport geography is unchanged. Original comparison measurements absent.\n"))?;
    for (speed, label) in [(10., "low"), (60., "medium"), (160., "high")] {
        for (steering, direction) in [(1., "left"), (-1., "right")] {
            for (powered, mode) in [(false, "coast"), (true, "powered")] {
                drive.reset();
                for _ in 0..240 {
                    drive.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
                }
                for _ in 0..7200 {
                    if drive.vehicle.state.speed * 3.6 >= speed {
                        break;
                    }
                    drive.step(
                        DrivingInput {
                            throttle: 1.,
                            ..Default::default()
                        },
                        nfsmw_vehicle::FIXED_DT,
                    );
                    if drive.vehicle.telemetry.boundary_blocked || drive.vehicle.telemetry.collided
                    {
                        return Err("roll GPU warmup hit fixture guard".into());
                    }
                }
                if drive.vehicle.state.speed * 3.6 < speed {
                    return Err("roll GPU warmup speed unreachable".into());
                }
                for tick in 0..480 {
                    drive.step(
                        DrivingInput {
                            throttle: if powered && tick < 60 { 1. } else { 0. },
                            steering: if tick < 60 { steering } else { 0. },
                            ..Default::default()
                        },
                        nfsmw_vehicle::FIXED_DT,
                    );
                    if drive.vehicle.telemetry.boundary_blocked || drive.vehicle.telemetry.collided
                    {
                        return Err("roll GPU turn hit fixture guard".into());
                    }
                    let suffix = match tick {
                        0 => "start",
                        29 => "turn",
                        59 => "release",
                        479 => "recovered",
                        _ => continue,
                    };
                    let name = format!("{label}-{direction}-{mode}-{suffix}");
                    std::fs::write(
                        destination.join(format!("{name}-vehicle.txt")),
                        drive.telemetry(),
                    )?;
                    frames.push((name, drive.frame(), drive.hud_frame()));
                }
            }
        }
    }
    nfsmw_render::capture_driving_frames(scene, options, frames, drive.hud_assets())
}
