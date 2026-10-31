//! Installed-asset diagnostic. Only the initial pose is placed; every route
//! movement thereafter uses ordinary BMW inputs and the existing fixed tick.
use glam::Vec3;
use nfsmw_render::{Driver, DrivingInput};
use std::{
    error::Error,
    io::Write,
    path::Path,
    time::{Duration, Instant},
};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().collect();
    let base = args
        .windows(2)
        .find(|a| a[0] == "--base")
        .map(|a| Path::new(&a[1]))
        .unwrap_or_else(|| Path::new("analysis/rockport-engine/tunnel-obstruction-fix"));
    let output = base.join(args.get(1).ok_or("output directory required")?);
    std::fs::create_dir_all(&output)?;
    let root = std::env::var("NFS_MW_ROOT")?;
    let route = args
        .windows(2)
        .find(|a| a[0] == "--route")
        .map(|a| Path::new(&a[1]).to_path_buf())
        .unwrap_or_else(|| base.join("route.tsv"));
    let text = std::fs::read_to_string(route)?;
    std::fs::write(output.join("route.tsv"), &text)?;
    let mut points: Vec<Vec3> = text
        .lines()
        .map(|l| {
            let c: Vec<f32> = l.split('\t').take(3).map(|v| v.parse().unwrap()).collect();
            Vec3::new(c[0], c[1], c[2])
        })
        .collect();
    if args.iter().any(|a| a == "--reverse") {
        points.reverse();
    }
    let heading = points[1] - points[0];
    let yaw = (-heading.x).atan2(-heading.z);
    // Bootstrap at the existing known-valid spawn, then request the test pose
    // through normal streaming. A nearest-AABB initial package may contain no
    // support for an elevated road owned by a different overlapping package.
    let (mut scene, mut drive, _) = rockport_runtime::drive::load(Path::new(&root))?;
    drive.enable_rockport(Path::new(&root), &mut scene)?;
    drive.vehicle.diagnostic_place_native(points[0], yaw)?;
    drive.reset();
    drive.headless_stream_poll();
    let start = Instant::now();
    while !drive.streaming_ready() && start.elapsed() < Duration::from_secs(120) {
        drive.headless_stream_poll();
        std::thread::sleep(Duration::from_millis(2));
    }
    let mut csv = std::io::BufWriter::new(std::fs::File::create(output.join("physical.csv"))?);
    writeln!(
        csv,
        "tick,target,x,y,z,yaw,speed,grounded,invalid,obstacle,boundary,ready"
    )?;
    let mut target = 1;
    let mut stuck = 0;
    let mut previous = points[0];
    let mut path = 0.;
    let mut guards = 0;
    let mut invalid = 0;
    let mut min_grounded = 4;
    let mut success = false;
    for tick in 0..120 * 480 {
        drive.headless_stream_poll();
        let p = drive.vehicle.state.position;
        while target + 1 < points.len() && (p - points[target]).with_y(0.).length() < 3. {
            target += 1;
        }
        if target == points.len() - 1 && (p - points[target]).with_y(0.).length() < 2. {
            success = true;
            break;
        }
        let d = points[target] - p;
        let wanted = (-d.x).atan2(-d.z);
        let error = (wanted - drive.vehicle.state.yaw + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        let input = if tick < 120 {
            DrivingInput::default()
        } else {
            DrivingInput {
                throttle: if drive.vehicle.state.speed < 3. {
                    1.
                } else {
                    0.
                },
                brake: if drive.vehicle.state.speed > 3.5 {
                    0.3
                } else {
                    0.
                },
                steering: (error * 1.5).clamp(-0.6, 0.6),
                ..Default::default()
            }
        };
        drive.step(input, nfsmw_vehicle::FIXED_DT);
        let s = &drive.vehicle.state;
        let wheels = drive
            .vehicle
            .native_wheel_diagnostics()
            .ok_or("missing wheels")?;
        let grounded = wheels.iter().filter(|w| w.grounded).count();
        let bad = wheels
            .iter()
            .filter(|w| w.query_valid == Some(false))
            .count();
        if tick >= 120 {
            min_grounded = min_grounded.min(grounded);
            invalid += bad;
        }
        let obstacle = drive.vehicle.telemetry.collided;
        let boundary = drive.vehicle.telemetry.boundary_blocked;
        guards += usize::from(obstacle || boundary);
        let moved = s.position.distance(previous);
        path += moved;
        previous = s.position;
        if tick > 120 && moved < 1e-5 {
            stuck += 1;
        } else {
            stuck = 0;
        }
        writeln!(
            csv,
            "{tick},{target},{},{},{},{},{},{grounded},{bad},{obstacle},{boundary},{}",
            s.position.x,
            s.position.y,
            s.position.z,
            s.yaw,
            s.speed,
            drive.streaming_ready()
        )?;
        if stuck > 600 {
            break;
        }
    }
    csv.flush()?;
    let summary=format!("success={success} target={target}/{} path_m={path} guards={guards} invalid={invalid} min_grounded_after_settle={min_grounded}\n{}\n",points.len()-1,drive.telemetry());
    std::fs::write(output.join("result.txt"), &summary)?;
    println!("{}", summary.lines().next().unwrap());
    if !success {
        return Err("traversal incomplete; see telemetry".into());
    }
    Ok(())
}
