//! Continuous scripted gameplay. See analysis/weather for settings, captures and timing scope.
use glam::{Mat4, Vec3};
use nfsmw_render::{
    graphics::Quality, CameraLimits, Driver, DrivingInput, Options, Renderer, Result, Scene,
};
use nfsmw_vehicle::{forward, right, FIXED_DT};
use rockport_assets::catalog::Catalog;
use rockport_document::{Document, SceneKind};
use rockport_runtime::{
    drive::{self, Drive},
    environment::Environment,
    npc_motion::RouteFollower,
    police_driving, project, racing,
};
use rockport_world::navigation::Network;
use std::{
    env, fs,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::Instant,
};
use winit::{dpi::PhysicalSize, event_loop::EventLoop, window::WindowBuilder};

fn setup(root: &Path, mode: &str) -> Result<(Scene, Drive, Option<RouteFollower>)> {
    let mut doc = Document::default();
    match mode {
        "sprint" => {
            let event = racing::catalog(root)?
                .into_iter()
                .find(|e| e.id == "race_bin_15/15_2_1_sprint")
                .ok_or("missing event")?;
            doc.project.world_profile = SceneKind::RaceTestingGrounds.profile().into();
            doc.project.extra.insert(
                racing::FIELD.into(),
                serde_json::to_value(racing::Settings {
                    rivals: event.cars(),
                    event: event.id,
                    traffic: event.traffic,
                    police: event.police,
                    ..Default::default()
                })?,
            );
        }
        "pursuit" => {
            doc.project.world_profile = SceneKind::PursuitTestingGrounds.profile().into();
            doc.project.extra.insert(police_driving::FIELD.into(),serde_json::json!({
                "lane":6561,"speed_kmh":28.,"units":["COPGTOGHOST","COPSUV","COPMIDSIZE","COPSPORT"]
            }));
        }
        "detail" | "transition" | "auto" => {
            let (mut scene, mut car, _) = drive::load(root)?;
            car.enable_rockport(root, &mut scene)?;
            return Ok((scene, car, None));
        }
        "road" | "tunnel" => {
            let network = Network::load_installed(root)?;
            let (from, to, offset, kmh) = if mode == "road" {
                (1430, 10066, 112., 110.)
            } else {
                (10060, 6361, 5., 112.)
            };
            let route = network
                .route_with_native_rules(from, to, &Default::default())?
                .ok_or("no route")?;
            let path = RouteFollower::new(&network, &route).ok_or("empty path")?;
            let (mut scene, mut car, _) =
                drive::load_at(root, Some(path.spawn_at(offset).ok_or("no spawn")?))?;
            car.enable_rockport(root, &mut scene)?;
            if mode == "road" {
                car.configure_traffic(root, &mut scene, Default::default())?;
            }
            car.vehicle.scenario_initial_speed(kmh / 3.6)?;
            return Ok((scene, car, Some(path)));
        }
        _ => {
            return Err("expected road, tunnel, sprint, pursuit, detail, transition or auto".into())
        }
    }
    let play = project::prepare(root, &doc, &Catalog { entries: vec![] })?;
    if play.blocked()
        || play
            .diagnostics
            .iter()
            .any(|d| d.code != "spawn.height_adjustment")
    {
        return Err(format!("{:?}", play.diagnostics).into());
    }
    Ok((play.scene, play.driver, None))
}

fn main() -> Result<()> {
    let root = PathBuf::from(env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let mut args = env::args().skip(1);
    let dir = PathBuf::from(args.next().ok_or("provide an output directory")?);
    let mode = args.next().ok_or("provide a scenario")?;
    let bench = match args.next().as_deref() {
        Some("bench") => true,
        Some("video") => false,
        _ => return Err("expected bench or video".into()),
    };
    let (hour, seconds, keyframe) = match mode.as_str() {
        "road" => (13., 10, 225),
        "tunnel" => (17.5, 13, 216),
        "pursuit" => (22., 7, 152),
        "sprint" => (18.25, 11, 203),
        "detail" => (15.5, 1, 20),
        "transition" => (16.5, 19, 420),
        "auto" if bench => (14., 1006, 0),
        "auto" => return Err("two automatic weather cycles require bench mode".into()),
        _ => return Err("unknown scenario".into()),
    };
    rockport_document::storage::check_destination(&dir, &root)?;
    if dir.exists() {
        return Err("choose an unused capture directory".into());
    }
    fs::create_dir_all(&dir)?;
    let automatic = mode == "auto";
    // Run the complete 120 Hz simulation. Render only every 30th tick for
    // the long-duration check. No repeated capture or benchmark draws here.
    let ticks = if automatic {
        30
    } else if bench {
        2
    } else {
        4
    };
    let fps = 120 / ticks;
    let dt = FIXED_DT * ticks as f32;
    env::set_var("ROCKPORT_WEATHER_STEP", dt.to_string());
    if mode == "transition" || automatic {
        env::remove_var("ROCKPORT_CAPTURE_RAIN");
        env::remove_var("ROCKPORT_CAPTURE_WETNESS");
    }
    Environment::launch(None)?;
    let (scene, mut car, mut path) = setup(&root, &mode)?;
    car.set_recording_projection(true);
    car.set_modern_chase(true);
    car.presentation_started();
    let options = Options {
        width: 1280,
        height: 720,
        camera_limits: Some(CameraLimits {
            near: 0.05,
            far: 1500.,
            min_distance: 0.1,
            max_distance: 2000.,
        }),
        ..Default::default()
    };
    let event_loop = EventLoop::new()?;
    let window = Arc::new(
        WindowBuilder::new()
            .with_visible(false)
            .with_inner_size(PhysicalSize::new(options.width, options.height))
            .build(&event_loop)?,
    );
    let mut gpu = pollster::block_on(Renderer::new(window, scene, &options))?;
    gpu.set_vsync(false);
    gpu.set_hud(car.hud_assets())?;
    gpu.set_hud_visible(mode != "detail");
    let mut cfg = gpu.graphics();
    cfg.hour = hour;
    cfg.cycle_minutes = 0.;
    cfg.headlights = hour >= 17.;
    cfg.quality = if mode == "detail" {
        Quality::High
    } else {
        Quality::Balanced
    };
    cfg.wetness = env::var("ROCKPORT_CAPTURE_WETNESS")
        .unwrap_or_else(|_| "0".into())
        .parse()?;
    cfg.weather.rain_quality = cfg.quality;
    cfg.weather.particle_quality = cfg.quality;
    cfg.weather.reflection_quality = cfg.quality;
    gpu.set_graphics(cfg);
    eprintln!(
        "{} {:?} remastered {}",
        gpu.adapter_name(),
        cfg,
        nfsmw_render::environment_enabled()
    );
    let mut video = (!bench && mode != "detail")
        .then(|| fs::File::create(dir.join("video.rgba")))
        .transpose()?;
    let mut audio = if video.is_some() {
        Some((
            car.enable_audio_capture(&root, 48000)?,
            BufWriter::new(fs::File::create(dir.join("audio.pcm"))?),
        ))
    } else {
        None
    };
    let mut log = BufWriter::new(fs::File::create(dir.join("drive.csv"))?);
    writeln!(log,"frame,seconds,kmh,x,y,z,steering,throttle,collision,boundary,roof,traffic,police,rivals,phase,uploads,frame_ms,rain,exposure,vehicle_exposure,wetness,puddle")?;
    let pump = |gpu: &mut Renderer, car: &mut Drive| -> Result<usize> {
        gpu.scene_updates(car.take_scene_updates())?;
        let completed = gpu.pump_stream_uploads()?;
        if !completed.is_empty() {
            car.sectors_ready(&completed);
            gpu.scene_updates(car.residency_scene_updates())?;
        }
        Ok(completed.len())
    };
    let boot = Instant::now();
    loop {
        pump(&mut gpu, &mut car)?;
        if car.streaming_ready() && !gpu.has_pending_uploads() {
            break;
        }
        if boot.elapsed().as_secs() > 90 {
            return Err(car.telemetry().into());
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    if automatic {
        fs::write(dir.join("measuring"), [])?;
    }
    let mut peak = [0f32; 2];
    let mut wet = [0f32; 2];
    for frame in 0..seconds * fps {
        let t = frame as f32 / fps as f32;
        if mode == "transition" && frame % fps == 0 {
            // Exercise the same forecast override as the editor. Let the film accumulate.
            cfg.weather.rain = Some(match frame / fps {
                0 => 0.,
                1..=3 => 0.19,
                4..=6 => 0.51,
                7..=14 => 1.,
                _ => 0.,
            });
            cfg.weather.transition_seconds = 2.;
            gpu.set_graphics(cfg);
        }
        let start = Instant::now();
        let mut input = DrivingInput::default();
        for _ in 0..ticks {
            input.throttle = match mode.as_str() {
                "pursuit" if t < 5. => 0.06,
                "detail" | "auto" => 0.,
                "transition" if t < 14. => 0.,
                "transition" => 0.44,
                "tunnel" => 0.72,
                _ => 1.,
            };
            input.look_back = mode == "pursuit" && (1.5..5.8).contains(&t);
            if let Some(path) = &mut path {
                let s = car.vehicle.state;
                let dir = path.target(s.position, s.speed, 2.).point - s.position;
                let err = (-dir.dot(right(s.yaw))).atan2(dir.dot(forward(s.yaw)));
                input.steering = ((err - 0.16 * s.angular_velocity.y) * 1.65).clamp(-1., 1.);
            }
            car.step(input, FIXED_DT);
        }
        let uploads = pump(&mut gpu, &mut car)?;
        car.present_interpolated(dt, 0.5);
        let f = car.frame();
        gpu.driving_frame(&f)?;
        gpu.hud_frame(car.hud_frame());
        if mode == "detail" {
            let pose = Mat4::from_cols_array_2d(&f.mesh_transforms[0].matrix);
            let (eye, target) = if frame < fps / 2 {
                ([-0.65, 1.8, -2.75], [0., 0.77, -1.12])
            } else {
                ([2.75, 1.2, -3.8], [0., 0.65, -0.45])
            };
            gpu.set_free_camera(
                pose.transform_point3(eye.into()).into(),
                pose.transform_point3(target.into()).into(),
            );
        }
        if let Some(file) = &mut video {
            file.write_all(&gpu.capture_rgba()?)?;
        } else {
            gpu.render()?
        }
        let weather = gpu.weather_sample();
        car.weather_audio(weather);
        if let Some((mix, file)) = &mut audio {
            mix.begin_buffer();
            for _ in 0..48000 / fps {
                for ch in mix.next_stereo() {
                    file.write_all(&((ch.clamp(-1., 1.) * 32767.) as i16).to_le_bytes())?;
                }
            }
        }
        car.rendered_props(&gpu.rendered_props());
        let ms = start.elapsed().as_secs_f64() * 1e3;
        let p = car.vehicle.state.position;
        let roof = car.world.segment_hit(p, p + Vec3::Y * 11., 1.6).is_some();
        let race = car.race_status();
        let rivals = race
            .as_ref()
            .map_or(0, |r| r.participants.len().saturating_sub(1));
        let phase = race.as_ref().map_or("", |r| r.phase.as_str());
        let v = car.vehicle.telemetry;
        writeln!(log,"{frame},{t:.4},{:.3},{:.4},{:.4},{:.4},{:.4},{},{},{},{roof},{},{},{rivals},{phase},{uploads},{ms:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",f.speed_kmh,p.x,p.y,p.z,input.steering,input.throttle,v.collided,v.boundary_blocked,car.traffic_population().active,car.police_debug().count(),weather.intensity,weather.exposure,weather.vehicle_exposure,weather.wetness,weather.puddle)?;
        if frame % fps == 0 {
            log.flush()?;
            eprintln!(
                "{mode} {t:.1}s {:.1} km/h roof {roof} phase {phase} {}",
                f.speed_kmh,
                car.status()
            );
        }
        if car.status().to_ascii_lowercase().contains("asset error") {
            return Err(car.telemetry().into());
        }
        if mode == "detail" && frame == fps / 2 - 1 {
            gpu.capture(&dir, "hood")?
        }
        if automatic {
            let cycle = (frame / (503 * fps)) as usize;
            peak[cycle] = peak[cycle].max(weather.intensity);
            wet[cycle] = wet[cycle].max(weather.wetness);
            if frame % (503 * fps) == 503 * fps - 1
                && (weather.intensity > 0. || weather.wetness > 0.01)
            {
                return Err("street did not dry between showers".into());
            }
        } else if frame == keyframe * fps / 30 {
            gpu.capture(&dir, "sample")?;
            if bench {
                gpu.benchmark_view(&dir, "sample")?;
            }
        }
    }
    if automatic {
        fs::remove_file(dir.join("measuring"))?;
        if peak.iter().any(|&x| x < 0.4) || wet.iter().any(|&x| x < 0.5) {
            return Err("regional forecast did not produce two showers".into());
        }
        fs::write(
            dir.join("cycles.txt"),
            format!("peak rain {peak:?}, peak wetness {wet:?}\n"),
        )?;
    }
    if let Some((_, file)) = &mut audio {
        file.flush()?;
    }
    log.flush()?;
    Ok(())
}
