//! Reproducible approach to an installed breaker. The diagnostic supplies
//! the initial pursuit and entry speed. All triggers and shots run in Drive.
use glam::Vec3;
use nfsmw_formats::chunk::Chunks;
use nfsmw_render::{Driver, DrivingInput, Options};
use nfsmw_vehicle::{forward, FIXED_DT};
use rockport_runtime::drive;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let id = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "13".into())
        .parse::<usize>()?;
    let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
    let mut markers = Vec::new();
    for chunk in Chunks::new(&track) {
        let chunk = chunk?;
        if chunk.id != 0x34146 {
            continue;
        }
        let skip = (16 - (chunk.offset + 8) % 16) % 16;
        for row in chunk.payload[skip..].chunks_exact(48) {
            if row[8..12] != 0xec90_a22au32.to_le_bytes() {
                continue;
            }
            let f = |i| f32::from_le_bytes(row[i..i + 4].try_into().unwrap());
            markers.push((
                Vec3::new(f(16), f(24), -f(20)),
                u16::from_le_bytes([row[32], row[33]]) as f32 * std::f32::consts::TAU / 65536.,
            ));
        }
    }
    let &(point, mut yaw) = markers.get(id).ok_or("invalid marker")?;
    if (9..=17).contains(&id) {
        yaw += std::f32::consts::FRAC_PI_2;
    }
    let reverse = std::env::args().skip(2).any(|arg| arg == "--reverse");
    if reverse {
        yaw += std::f32::consts::PI;
    }
    let start = point - forward(yaw) * 4.5;
    // Stream in every overlapping road sector before the first physics tick.
    let (mut scene, mut car, _) = drive::load(&root)?;
    car.enable_rockport(&root, &mut scene)?;
    car.configure_ambient_police(&root, &mut scene)?;
    car.vehicle
        .diagnostic_place_native(start + Vec3::Y * 0.55, yaw)?;
    car.diagnostic_breaker_approach()?;
    car.vehicle
        .diagnostic_initial_motion(forward(yaw) * 18., Vec3::ZERO)?;
    let sequence = std::env::args().skip(2).any(|arg| arg == "--sequence");
    let mut directory = std::path::PathBuf::from(format!("target/pursuit-breaker/{id}"));
    if reverse {
        directory.push("reverse");
    }
    let labels = if sequence {
        directory.push("sequence");
        (0..120).map(|i| format!("frame-{i:03}")).collect()
    } else {
        [
            "approach", "cut", "strike", "collapse", "late", "blend", "drive", "debris",
        ]
        .map(String::from)
        .to_vec()
    };
    let options = Options {
        width: if sequence { 960 } else { 1280 },
        height: if sequence { 540 } else { 720 },
        capture_dir: Some(directory),
        ..Default::default()
    };
    let mut saw_cut = false;
    let mut saw_blend = false;
    nfsmw_render::capture_streaming_driver(
        scene,
        options,
        car,
        labels,
        |drive, index| {
            let ticks = match (sequence, index) {
                (_, 0) => 0,
                (true, _) => 5, // 120 Hz to 24 fps
                (false, 1 | 5) => 240,
                (false, _) => [0, 0, 70, 122, 135, 0, 72, 260][index],
            };
            for _ in 0..ticks {
                drive.step(DrivingInput::default(), FIXED_DT);
                drive.update_visuals(FIXED_DT);
                if !sequence && matches!(index, 1 | 5) {
                    let w = drive.hud_frame().cinematic;
                    if (index == 1 && w > 0.99) || (index == 5 && w <= 0.5) {
                        break;
                    }
                }
            }
            let hud = drive.hud_frame();
            let weight = hud.cinematic;
            let frame = drive.frame();
            eprintln!("marker {id} frame {index} sim {:.3} weight {weight:.3} player {:?} eye {:?} draws {}",hud.time_seconds,drive.vehicle.state.position,frame.camera_eye,frame.mesh_transforms.len());
            saw_cut |= weight > 0.99;
            saw_blend |= saw_cut && (0.1..0.9).contains(&weight);
            let check_return = if sequence { index == 119 } else { index >= 6 };
            if check_return && (!saw_blend || weight > 0.) {
                return Err("expected a breaker shot, blend and return to chase camera".into());
            }
            Ok(())
        },
        |drive| drive.streaming_ready(),
    )
}
