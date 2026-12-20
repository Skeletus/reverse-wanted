//! Replay actual player controls in streamed Rockport. No state or camera overrides.
use glam::Vec3;
use nfsmw_render::{CameraLimits, Driver, DrivingInput, Options, Renderer};
use nfsmw_vehicle::{forward, right, FIXED_DT};
use rockport_runtime::{drive, npc_motion::RouteFollower};
use rockport_world::navigation::Network;
use std::{fs, io::Write, path::PathBuf, sync::Arc, time::Instant};
use winit::{dpi::PhysicalSize, event_loop::EventLoop, window::WindowBuilder};

fn main() -> nfsmw_render::Result<()> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().ok_or("supply a new directory")?);
    let mode = args.next().unwrap_or_else(|| "road".into());
    let (spawn, frames) = match mode.as_str() {
        "road" | "classic" => (112., 570),
        "turn" => (530., 210),
        _ => return Err("expected road, classic or turn".into()),
    };
    let option = args.next();
    let (capture, video, bench) = match option.as_deref() {
        None => (false, false, false),
        Some("--capture") => (true, false, false),
        Some("--video") => (false, true, false),
        Some("--bench") if mode == "road" => (false, false, true),
        _ => return Err("expected --capture, --video or --bench (road only)".into()),
    };
    if out.exists()
        || out
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or(std::path::Path::new("."))
            .canonicalize()?
            .starts_with(root.canonicalize()?)
    {
        return Err("use a new output directory outside the game".into());
    }
    fs::create_dir(&out)?;
    let net = Network::load_installed(&root)?;
    let route = net
        .route_with_native_rules(1430, 10066, &Default::default())?
        .ok_or("missing route")?;
    let mut path = RouteFollower::new(&net, &route).ok_or("empty route")?;
    let start = path.spawn_at(spawn).ok_or("invalid route start")?;
    let (mut scene, mut car, _) = drive::load_at(&root, Some(start))?;
    car.enable_rockport(&root, &mut scene)?;
    car.set_recording_projection(true);
    car.set_modern_chase(mode != "classic");
    car.presentation_started();
    let event_loop;
    let mut rgba = video
        .then(|| fs::File::create(out.join("video.rgba")))
        .transpose()?;
    let mut gpu = if capture || video || bench {
        let options = Options {
            width: if capture { 640 } else { 1280 },
            height: if capture { 360 } else { 720 },
            camera_limits: Some(CameraLimits {
                near: 0.05,
                far: 1500.,
                min_distance: 0.1,
                max_distance: 2000.,
            }),
            ..Default::default()
        };
        event_loop = EventLoop::new()?;
        let window = Arc::new(
            WindowBuilder::new()
                .with_visible(false)
                .with_inner_size(PhysicalSize::new(options.width, options.height))
                .build(&event_loop)?,
        );
        let mut renderer = pollster::block_on(Renderer::new(window, scene, &options))?;
        renderer.set_hud(car.hud_assets())?;
        Some(renderer)
    } else {
        None
    };
    let mut log = std::io::BufWriter::new(fs::File::create(out.join("drive.csv"))?);
    writeln!(log,"frame,seconds,kmh,gear,throttle,brake,steer,handbrake,slip_deg,yaw_deg,boom_m,eye_height_m,fov_y_deg,offset_m,collision,boundary,x,y,z")?;
    let mut stopped = false;
    let turn = 3.7;
    // Start countersteer just before releasing the handbrake.
    let right_time = 0.45;
    let left_time = 1.19;
    let brake_time = 0.50;
    let brake = 12.;
    let ticks = if video { 2 } else { 4 };
    let fps = 120 / ticks;
    for frame in 0..frames * (fps / 30) {
        let t = frame as f32 / fps as f32;
        let mut input = DrivingInput::default();
        let mut offset = 0.;
        for _ in 0..ticks {
            let s = car.vehicle.state;
            let target = path.target(s.position, s.speed, 2.);
            offset = target.offset;
            let dir = target.point - s.position;
            let err = (-dir.dot(right(s.yaw))).atan2(dir.dot(forward(s.yaw)));
            input.steering = ((err - 0.16 * s.angular_velocity.y) * 1.65).clamp(-1., 1.);
            if t >= 1. && t < brake {
                input.throttle = 1.;
            }
            if t >= brake {
                stopped |= s.speed < 0.5;
                if !stopped {
                    input.brake = 1.;
                } else {
                    input.steering = 0.;
                }
            }
            if mode == "turn" && t >= turn && t < turn + left_time {
                input.steering = if t < turn + right_time { -1. } else { 0.85 };
                input.handbrake = t < turn + brake_time;
                input.throttle = if t < turn + brake_time { 0. } else { 0.65 };
            }
            car.step(input, FIXED_DT);
        }
        let begin = Instant::now();
        loop {
            if let Some(r) = &mut gpu {
                r.scene_updates(car.take_scene_updates())?;
                let ids = r.pump_stream_uploads()?;
                if !ids.is_empty() {
                    car.sectors_ready(&ids);
                    r.scene_updates(car.residency_scene_updates())?;
                }
            } else {
                car.headless_stream_poll();
            }
            if car.streaming_ready() {
                break;
            }
            if begin.elapsed().as_secs() > 60 {
                return Err(car.telemetry().into());
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        // Exercise the same sub-tick sampling used by the interactive driver.
        let fraction = if video { 0.5 } else { 1. };
        car.present_interpolated(FIXED_DT * ticks as f32, fraction);
        let f = car.frame();
        let s = car.vehicle.state;
        let rel = Vec3::from(f.camera_eye) - f.camera_motion.map_or(s.position, |m| m.anchor);
        let slip = if s.velocity.length() > 1. {
            s.velocity
                .dot(right(s.yaw))
                .atan2(s.velocity.dot(forward(s.yaw)))
                .to_degrees()
        } else {
            0.
        };
        let v = car.vehicle.telemetry;
        writeln!(log,"{frame},{t:.4},{:.3},{},{},{},{:.4},{},{slip:.3},{:.3},{:.3},{:.3},{:.3},{offset:.3},{},{},{:.4},{:.4},{:.4}",f.speed_kmh,s.gear,input.throttle,input.brake,input.steering,input.handbrake,s.yaw.to_degrees(),rel.with_y(0.).length(),rel.y,f.camera_vertical_fov_degrees,v.collided,v.boundary_blocked,s.position.x,s.position.y,s.position.z)?;
        if frame % fps == 0 {
            eprintln!(
                "{t:.1}s {:.1}km/h offset {offset:.2}m slip {slip:.2} steer {:.3} gear {} {}",
                f.speed_kmh,
                input.steering,
                s.gear,
                car.status()
            );
            log.flush()?;
        }
        if let Some(r) = &mut gpu {
            r.driving_frame(&f)?;
            r.hud_frame(car.hud_frame());
            if let Some(file) = &mut rgba {
                file.write_all(&r.capture_rgba()?)?;
            } else if bench && frame == 11 * fps {
                let mut off = f.clone();
                off.camera_motion = None;
                for (name, sample) in [("off1", &off), ("on1", &f), ("on2", &f), ("off2", &off)] {
                    r.driving_frame(sample)?;
                    r.capture(&out, name)?;
                    r.benchmark_view(&out, name)?;
                }
                break;
            } else if capture {
                r.capture(&out, &format!("f{frame:04}"))?;
            }
        }
    }
    Ok(())
}
