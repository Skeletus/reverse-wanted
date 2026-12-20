use crate::*;
use nfsmw_render::{Driver, DrivingInput};
use std::{error::Error, path::PathBuf};
fn check_capture_path(root: &std::path::Path, dir: &std::path::Path) -> Result<(), Box<dyn Error>> {
    if dir
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("capture paths must not contain '..'".into());
    }
    let absolute = if dir.is_absolute() {
        dir.to_path_buf()
    } else {
        std::env::current_dir()?.join(dir)
    };
    let existing = absolute
        .ancestors()
        .find_map(|p| p.canonicalize().ok())
        .ok_or("capture path has no existing parent")?;
    let game = root.canonicalize()?.to_string_lossy().to_lowercase();
    let destination = existing.to_string_lossy().to_lowercase();
    if destination == game || destination.starts_with(&(game + std::path::MAIN_SEPARATOR_STR)) {
        return Err("capture output must be outside the original game installation".into());
    }
    Ok(())
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let mut root = std::env::var_os("NFS_MW_ROOT").map(PathBuf::from);
    let mut environment = None;
    let mut options = nfsmw_render::Options {
        title: "BMW M3 GTR — Rockport 141 driving prototype".into(),
        width: 1280,
        height: 720,
        camera_limits: Some(nfsmw_render::CameraLimits {
            near: 0.05,
            far: 1500.,
            min_distance: 0.1,
            max_distance: 2000.,
        }),
        ..Default::default()
    };
    let mut rockport = false;
    let mut rockport_validation: Option<PathBuf> = None;
    let mut rockport_capture: Option<(u32, PathBuf)> = None;
    let mut rockport_seams: Option<PathBuf> = None;
    let mut rockport_boundary_seams: Option<PathBuf> = None;
    let mut rockport_stream_captures: Option<PathBuf> = None;
    let mut map_fidelity_checkpoints: Option<(PathBuf, PathBuf)> = None;
    let mut scripted = false;
    let mut validate = false;
    let mut route: Option<PathBuf> = None;
    let mut ground_scenarios: Option<PathBuf> = None;
    let mut ground_contract: Option<PathBuf> = None;
    let mut ground_neighbors: Option<PathBuf> = None;
    let mut low_speed_scenarios: Option<PathBuf> = None;
    let mut handling_scenarios: Option<PathBuf> = None;
    let mut roll_scenarios: Option<PathBuf> = None;
    let mut roll_gpu: Option<PathBuf> = None;
    let mut manual_shifts: Option<PathBuf> = None;
    let mut high_speed: Option<PathBuf> = None;
    let mut camera_scenarios: Option<PathBuf> = None;
    let mut camera_gpu: Option<PathBuf> = None;
    let mut framing_gpu: Option<PathBuf> = None;
    let mut transmission = None;
    let mut chase_camera = "close";
    // User confirmed close chase with installed WidescreenFix Scaling1 and
    // requested that recording's projection as the playable default.
    let mut recording_fov = true;
    let mut audio_enabled = true;
    let mut audio_scenarios: Option<PathBuf> = None;
    let mut audio_stems: Option<PathBuf> = None;
    let mut audio_device_check: Option<PathBuf> = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--game-root") => root = Some(args.next().ok_or("--game-root needs path")?.into()),
            Some("--environment") => {
                environment = Some(environment::Environment::parse(
                    args.next().as_deref().and_then(|s| s.to_str()),
                )?);
            }
            Some("--capture-dir") => {
                options.capture_dir = Some(args.next().ok_or("--capture-dir needs path")?.into())
            }
            Some("--self-test") => scripted = true,
            Some("--ground-neighbor-scenario") => {
                ground_neighbors = Some(
                    args.next()
                        .ok_or("--ground-neighbor-scenario needs directory")?
                        .into(),
                );
            }
            Some("--ground-contract-scenarios") => {
                ground_contract = Some(
                    args.next()
                        .ok_or("--ground-contract-scenarios needs directory")?
                        .into(),
                );
            }
            Some("--ground-scenarios") => {
                ground_scenarios = Some(
                    args.next()
                        .ok_or("--ground-scenarios needs directory")?
                        .into(),
                );
            }
            Some("--no-audio") => audio_enabled = false,
            Some("--audio-scenarios") => {
                audio_scenarios = Some(
                    args.next()
                        .ok_or("--audio-scenarios needs directory")?
                        .into(),
                );
            }
            Some("--audio-stems") => {
                audio_stems = Some(args.next().ok_or("--audio-stems needs directory")?.into());
            }
            Some("--audio-device-check") => {
                audio_device_check = Some(
                    args.next()
                        .ok_or("--audio-device-check needs directory")?
                        .into(),
                );
            }
            Some("--camera-projection") => {
                recording_fov = match args.next().as_deref().and_then(|s| s.to_str()) {
                    Some("original") => false,
                    Some("recording") => true,
                    _ => return Err("--camera-projection needs original or recording".into()),
                };
            }
            Some("--chase-camera") => {
                chase_camera = match args.next().as_deref().and_then(|s| s.to_str()) {
                    Some("close") => "close",
                    Some("far") => "far",
                    Some("modern") => "modern",
                    _ => return Err("--chase-camera needs close, far or modern".into()),
                };
            }
            Some("--camera-scenarios") => {
                camera_scenarios = Some(
                    args.next()
                        .ok_or("--camera-scenarios needs directory")?
                        .into(),
                );
            }
            Some("--camera-gpu-captures") => {
                camera_gpu = Some(
                    args.next()
                        .ok_or("--camera-gpu-captures needs directory")?
                        .into(),
                );
            }
            Some("--camera-framing-captures") => {
                framing_gpu = Some(
                    args.next()
                        .ok_or("--camera-framing-captures needs directory")?
                        .into(),
                );
            }
            Some("--high-speed-scenarios") => {
                high_speed = Some(
                    args.next()
                        .ok_or("--high-speed-scenarios needs directory")?
                        .into(),
                );
            }
            Some("--transmission") => {
                use nfsmw_vehicle::native_manual::TransmissionMode;
                transmission = Some(match args.next().as_deref().and_then(|s| s.to_str()) {
                    Some("manual") => TransmissionMode::Manual,
                    Some("automatic") => TransmissionMode::Automatic,
                    _ => return Err("--transmission needs manual or automatic".into()),
                });
            }
            Some("--manual-shift-scenarios") => {
                manual_shifts = Some(
                    args.next()
                        .ok_or("--manual-shift-scenarios needs directory")?
                        .into(),
                );
            }
            Some("--roll-gpu-captures") => {
                roll_gpu = Some(
                    args.next()
                        .ok_or("--roll-gpu-captures needs directory")?
                        .into(),
                )
            }
            Some("--rosewood" | "--rockport") => rockport = true,
            Some("--rockport-stream-captures") => {
                rockport_stream_captures = Some(
                    args.next()
                        .ok_or("--rockport-stream-captures needs directory")?
                        .into(),
                );
            }
            Some("--map-fidelity-checkpoints") => {
                let checkpoints = args
                    .next()
                    .ok_or("--map-fidelity-checkpoints needs TSV")?
                    .into();
                let directory = args
                    .next()
                    .ok_or("--map-fidelity-checkpoints needs directory")?
                    .into();
                map_fidelity_checkpoints = Some((checkpoints, directory));
            }
            Some("--rockport-boundary-seams") => {
                rockport_boundary_seams = Some(
                    args.next()
                        .ok_or("--rockport-boundary-seams needs directory")?
                        .into(),
                );
            }
            Some("--rockport-seams") => {
                rockport_seams = Some(
                    args.next()
                        .ok_or("--rockport-seams needs directory")?
                        .into(),
                );
            }
            Some("--rockport-sector-capture") => {
                let id = args
                    .next()
                    .ok_or("--rockport-sector-capture needs ID")?
                    .to_string_lossy()
                    .parse()?;
                let dir = args
                    .next()
                    .ok_or("--rockport-sector-capture needs directory")?
                    .into();
                rockport_capture = Some((id, dir));
            }
            Some("--rockport-validation") => {
                rockport_validation = Some(
                    args.next()
                        .ok_or("--rockport-validation needs directory")?
                        .into(),
                );
            }
            Some("--validate-route") => {
                route = Some(args.next().ok_or("--validate-route needs TSV path")?.into());
                rockport = true;
            }
            Some("--validate-sim") => validate = true,
            Some("--roll-scenarios") => {
                roll_scenarios = Some(
                    args.next()
                        .ok_or("--roll-scenarios needs directory")?
                        .into(),
                )
            }
            Some("--low-speed-scenarios") => {
                low_speed_scenarios = Some(
                    args.next()
                        .ok_or("--low-speed-scenarios needs directory")?
                        .into(),
                )
            }
            Some("--handling-scenarios") => {
                handling_scenarios = Some(
                    args.next()
                        .ok_or("--handling-scenarios needs directory")?
                        .into(),
                );
            }
            Some("--help") => {
                println!("--environment auto|current|remastered selects the world material pack. Auto uses a validated local pack when available.");
                println!("nfsmw-drive --game-root PATH [--rockport] [--transmission manual|automatic] [--chase-camera close|far|modern] [--camera-projection original|recording] [--no-audio] [--capture-dir PATH] [--ground-neighbor-scenario DIR | --ground-contract-scenarios DIR | --ground-scenarios DIR | --audio-stems DIR | --audio-scenarios DIR | --audio-device-check DIR | --self-test | --validate-sim | --validate-route TSV | --handling-scenarios DIR | --low-speed-scenarios DIR | --roll-scenarios DIR | --roll-gpu-captures DIR | --manual-shift-scenarios DIR | --high-speed-scenarios DIR | --camera-scenarios DIR | --camera-gpu-captures DIR | --camera-framing-captures DIR]\nW/Up accelerate; S/Down brake then reverse; A/D or Left/Right steer; Q downshift/E upshift in manual mode; Space handbrake; C toggle Modern Chase Camera / Most Wanted 2005; J/L look left/right; K look backward; R reset; F12 capture; Esc pause/resume.\nInteractive driving defaults to vehicle audio, manual, close chase and recording-compatible FOV; existing scripted/validation fixtures default to automatic. Provisional handling for manual comparison. Interactive driving streams Rockport. --rockport enables full-map streaming for scripted runs; --rosewood is a compatibility alias. --rockport-validation DIR runs world coverage diagnostics.");
                return Ok(());
            }
            _ => return Err(format!("unknown argument {}", arg.to_string_lossy()).into()),
        }
    }
    let root = root.ok_or("set NFS_MW_ROOT or pass --game-root")?;
    options.weather_root = Some(root.clone());
    environment::Environment::launch(environment)?;
    if let Some((checkpoints, destination)) = map_fidelity_checkpoints {
        check_capture_path(&root, &destination)?;
        return rockport_validation::fidelity_checkpoints(
            &root,
            &destination,
            &checkpoints,
            options,
        );
    }
    if let Some(destination) = rockport_stream_captures {
        check_capture_path(&root, &destination)?;
        return rockport_validation::capture_streaming(&root, &destination, options);
    }
    if let Some(destination) = rockport_boundary_seams {
        check_capture_path(&root, &destination)?;
        return rockport_validation::boundary_seams(&root, &destination);
    }
    if let Some(destination) = rockport_seams {
        check_capture_path(&root, &destination)?;
        return rockport_validation::continuous_seams(&root, &destination);
    }
    if let Some((id, destination)) = rockport_capture {
        check_capture_path(&root, &destination)?;
        return rockport_validation::capture_sector(&root, &destination, options, id);
    }
    if let Some(destination) = rockport_validation {
        check_capture_path(&root, &destination)?;
        return rockport_validation::run(&root, &destination, options);
    }
    if let Some(destination) = audio_stems {
        check_capture_path(&root, &destination)?;
        return audio_scenarios::run_with_stems(&root, &destination, true);
    }
    if let Some(destination) = audio_scenarios {
        check_capture_path(&root, &destination)?;
        return audio_scenarios::run(&root, &destination);
    }
    if let Some(destination) = audio_device_check {
        check_capture_path(&root, &destination)?;
        return audio_scenarios::device_check(&root, &destination);
    }
    if let Some(destination) = framing_gpu {
        check_capture_path(&root, &destination)?;
        return camera_scenarios::run_framing(&root, &destination, Some(options), recording_fov);
    }
    if let Some(destination) = camera_gpu {
        check_capture_path(&root, &destination)?;
        return camera_scenarios::run(&root, &destination, Some(options), recording_fov);
    }
    if let Some(destination) = camera_scenarios {
        check_capture_path(&root, &destination)?;
        return camera_scenarios::run(&root, &destination, None, recording_fov);
    }
    if let Some(destination) = high_speed {
        check_capture_path(&root, &destination)?;
        return high_speed::run(&root, &destination);
    }
    if let Some(destination) = manual_shifts {
        check_capture_path(&root, &destination)?;
        return manual_shifts::run(&root, &destination, Some(options));
    }
    if let Some(destination) = ground_neighbors {
        check_capture_path(&root, &destination)?;
        return ground_scenarios::run_neighbors(&root, &destination, options);
    }
    if let Some(destination) = ground_contract {
        check_capture_path(&root, &destination)?;
        return ground_contract_scenarios::run(&root, &destination, options);
    }
    if let Some(destination) = ground_scenarios {
        check_capture_path(&root, &destination)?;
        return ground_scenarios::run(&root, &destination, options);
    }
    if let Some(destination) = roll_gpu {
        check_capture_path(&root, &destination)?;
        return roll_captures::run(&root, &destination, options);
    }
    if let Some(destination) = roll_scenarios {
        check_capture_path(&root, &destination)?;
        return roll_scenarios::run(&root, &destination);
    }
    if let Some(destination) = low_speed_scenarios {
        check_capture_path(&root, &destination)?;
        return low_speed::run(&root, &destination);
    }
    if let Some(destination) = handling_scenarios {
        check_capture_path(&root, &destination)?;
        return native_handling::run_scenarios(&root, &destination);
    }
    if let Some(dir) = &options.capture_dir {
        check_capture_path(&root, dir)?;
    }
    if scripted && options.capture_dir.is_none() {
        return Err("--self-test needs --capture-dir".into());
    }
    use nfsmw_vehicle::native_manual::TransmissionMode;
    use rockport_desktop::driving::{run_loading, Loading};
    let interactive = !scripted && !validate && route.is_none();
    let streaming = interactive || rockport;
    let mode = transmission.unwrap_or(if interactive {
        TransmissionMode::Manual
    } else {
        TransmissionMode::Automatic
    });
    if streaming {
        options.title = "BMW M3 GTR - Rockport free roam".into();
    }
    options.title.push_str(match mode {
        TransmissionMode::Manual => " - Manual Q/E",
        TransmissionMode::Automatic => " - Automatic",
    });

    // Interactive and diagnostic launches use the same preparation path.
    // Count completed jobs, never elapsed time or estimated percentages.
    let capture_dir = options.capture_dir.clone();
    let asset_root = root.clone();
    let worker_jobs = 9 + u32::from(cfg!(windows) && audio_enabled);
    let prepare = move |loading: Option<&Loading>| -> nfsmw_render::Result<_> {
        let root = asset_root.as_path();
        let progress = |done, next| -> nfsmw_render::Result<()> {
            if let Some(loading) = loading {
                loading.progress(done, worker_jobs, next)?;
            }
            Ok(())
        };
        progress(0, "BMW M3 GTR")?;
        let drive::LoadedWorld {
            mut scene,
            mut driver,
            mut report,
            rockport_loader,
        } = drive::load_world_with_unit(
            root,
            None,
            rockport_document::SceneKind::Rockport,
            &[],
            None,
            None,
            false,
            &mut |job| {
                use drive::Loaded;
                match job {
                    Loaded::Player(car) => {
                        if let Some(loading) = loading {
                            // Only vertex/index arrays need a transient copy.
                            // Texture pixels are shared with the playable car.
                            loading.preview(car.clone())?;
                        }
                        progress(1, "Rockport sectors")
                    }
                    Loaded::SectorIndex => progress(2, "Streets and collision"),
                    Loaded::Streets => progress(3, "Vehicle dynamics"),
                    Loaded::Handling => progress(4, "Scenery and effects"),
                    Loaded::Props => progress(5, "Instruments and map"),
                }
            },
        )?;
        driver.set_recording_projection(recording_fov);
        if chase_camera == "modern" {
            driver.set_modern_chase(true);
            report.push_str("\nModern Chase Camera with dynamic vertical FOV.\n");
        } else {
            if chase_camera == "far" {
                driver.select_chase_camera(root, false)?;
            }
            let projection = if recording_fov { "recording WidescreenFix Scaling1" } else { "unmodified speed.exe" };
            report.push_str(&format!("\nMost Wanted 2005 {chase_camera} chase, projection {projection}.\n"));
        }
        driver.vehicle.set_native_transmission_mode(mode);
        report.push_str(&format!("\nTransmission mode: {mode:?}. Manual Q/E uses the recovered direct request; automatic overrides remain isolated.\n"));
        if streaming {
            progress(6, "Streaming world")?;
            driver.enable_rockport_with_loader(
                root,
                &mut scene,
                rockport_loader.ok_or("missing Rockport sector loader")?,
            )?;
            progress(7, "Traffic")?;
            let mut traffic = crate::traffic_population::Settings::default();
            if let Some(value) = std::env::var_os("NFS_MW_TRAFFIC_DENSITY") {
                traffic.density = value.to_string_lossy().parse()?;
            }
            driver.configure_traffic(root, &mut scene, traffic)?;
            if interactive {
                progress(8, "Patrols and career")?;
                driver.configure_ambient_police(root, &mut scene)?;
                driver.open_pursuit_career();
            }
            report.push_str("\nRockport streaming enabled; authored scenery inventory, bounded resident sector resources.\n");
        }
        println!("{report}");
        if let Some(dir) = &capture_dir {
            std::fs::create_dir_all(dir)?;
            std::fs::write(dir.join("asset-report.txt"), &report)?;
        }
        Ok((scene, driver))
    };

    // Keep replay, validation and benchmark clocks independent of the studio.
    if interactive
        && std::env::var_os("NFS_MW_PROFILE_FRAMES").is_none()
        && std::env::var_os("NFS_MW_PROFILE_INPUT").is_none()
    {
        let start_audio = move |driver: &mut drive::Drive| {
            // The first audio callback can run before the first driving frame.
            driver.presentation_paused(true);
            if audio_enabled {
                if let Err(error) = driver.enable_audio(&root) {
                    eprintln!("Vehicle audio could not start: {error}");
                }
            }
        };
        // CPAL's WASAPI stream can move with the driver. Keep sample-bank
        // decoding and device initialization off the window thread.
        #[cfg(windows)]
        return run_loading(
            options,
            move |loading| {
                let (scene, mut driver) = prepare(Some(&loading))?;
                if audio_enabled {
                    loading.progress(9, worker_jobs, "Vehicle audio")?;
                }
                start_audio(&mut driver);
                loading.progress(worker_jobs, worker_jobs, "World ready")?;
                Ok((scene, driver))
            },
            Ok,
        );
        // Other audio backends may require thread-local stream ownership.
        #[cfg(not(windows))]
        return run_loading(
            options,
            move |loading| {
                let (scene, driver) = prepare(Some(&loading))?;
                loading.progress(worker_jobs, worker_jobs, "World ready")?;
                Ok((scene, driver.into_prepared()?))
            },
            move |prepared| {
                let mut driver = prepared.activate();
                start_audio(&mut driver);
                Ok(driver)
            },
        );
    }
    let (scene, mut driver) = prepare(None)?;
    if let Some(path) = route {
        let dir = options
            .capture_dir
            .as_ref()
            .ok_or("--validate-route needs --capture-dir")?;
        route_check::run(&mut driver, &path, &dir.join("route-check.txt"))?;
    } else if validate {
        let start = driver.vehicle.state.position;
        let mut log=String::from("Actual sector141 simulation check; native force path with declared adapters, no original behavioral comparison.\n");
        for (name, input, steps) in [
            (
                "accelerate",
                DrivingInput {
                    throttle: 1.,
                    ..Default::default()
                },
                240,
            ),
            (
                "brake",
                DrivingInput {
                    brake: 1.,
                    ..Default::default()
                },
                120,
            ),
            (
                "steer",
                DrivingInput {
                    throttle: 0.5,
                    steering: 0.5,
                    ..Default::default()
                },
                120,
            ),
            (
                "boundary_or_obstacle",
                DrivingInput {
                    throttle: 1.,
                    ..Default::default()
                },
                2400,
            ),
        ] {
            for _ in 0..steps {
                driver.headless_stream_poll();
                driver.step(input, 1. / 120.);
                if !driver.vehicle.state.position.is_finite() {
                    return Err("nonfinite vehicle position".into());
                }
            }
            log.push_str(&format!("{name}: {}\n", driver.telemetry()));
            if name == "accelerate" && driver.vehicle.state.position.distance(start) < 5. {
                return Err(format!(
                    "vehicle failed to drive five world units: {}",
                    driver.telemetry()
                )
                .into());
            }
        }
        if driver.collision_steps + driver.boundary_steps == 0 {
            return Err("extended sector drive did not register an obstacle or edge".into());
        }
        driver.reset();
        if driver.vehicle.state.position.distance(start) > 0.001 || driver.vehicle.state.speed != 0.
        {
            return Err("reset failed".into());
        }
        log.push_str("Reset returned to initial position and stopped.\n");
        println!("{log}");
        if let Some(dir) = &options.capture_dir {
            std::fs::write(dir.join("simulation-check.txt"), log)?;
        }
    } else {
        if audio_enabled && !scripted {
            if let Err(error) = driver.enable_audio(&root) {
                eprintln!("Vehicle audio could not start: {error}");
            }
        }
        rockport_desktop::driving::run_driving(scene, options, driver, scripted)?;
    }
    Ok(())
}
