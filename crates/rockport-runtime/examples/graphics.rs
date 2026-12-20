use nfsmw_render::{CameraLimits, Driver, DrivingInput, Options};
use rockport_runtime::{drive, environment::Environment};

fn resolution(value: &str) -> Result<(u32, u32), &'static str> {
    match value {
        "1280x720" | "720p" => Ok((1280, 720)),
        "1920x1080" | "1080p" => Ok((1920, 1080)),
        _ => Err("ROCKPORT_CAPTURE_RESOLUTION needs 1280x720 or 1920x1080"),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let mut args = std::env::args_os().skip(1);
    let mut output = None;
    let mut mode = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--environment") => {
                mode = Some(Environment::parse(args.next().as_deref().and_then(|s| s.to_str()))?);
            }
            Some(s) if s.starts_with("--") => return Err(format!("unknown option {s}").into()),
            _ if output.is_none() => output = Some(std::path::PathBuf::from(arg)),
            _ => return Err("provide a single output directory".into()),
        }
    }
    let dir = output.ok_or("provide output directory")?;
    rockport_document::storage::check_destination(&dir, &root)?;
    let requested = Environment::launch(mode)?;
    let (width, height) = resolution(
        &std::env::var("ROCKPORT_CAPTURE_RESOLUTION").unwrap_or_else(|_| "720p".into()),
    )?;
    let wetness: f32 = std::env::var("ROCKPORT_CAPTURE_WETNESS")
        .unwrap_or_else(|_| "0".into())
        .parse()?;
    if !(0.0..=1.0).contains(&wetness) {
        return Err("ROCKPORT_CAPTURE_WETNESS must be between 0 and 1".into());
    }
    // The capture renderer reads weather together with the fixed hour.
    if std::env::var_os("ROCKPORT_CAPTURE_WETNESS").is_some()
        && std::env::var_os("ROCKPORT_CAPTURE_HOUR").is_none()
    {
        std::env::set_var("ROCKPORT_CAPTURE_HOUR", "15.5");
    }
    let site = std::env::var("ROCKPORT_CAPTURE_SITE");
    // These roads overlap scenery sectors without physical ground. Start
    // with the streaming bootstrap and wait for the actual road to load.
    let placement = match site.as_deref() {
        Ok("park-lamp") => Some((glam::Vec3::new(796., 114., -87.8), 1.98)),
        Ok("north-junction") => Some((glam::Vec3::new(2869.78, 47.47, -2708.63), 0.089)),
        Ok("rosewood-sign") => Some((glam::Vec3::new(1772.8, 123.128, -950.1), 1.755)),
        Ok("bus-shelter") => Some((glam::Vec3::new(1429.9078, 156.298, -2492.4878), 3.10544)),
        Ok("rail-yard") => Some((glam::Vec3::new(2816.95, 43.15, -601.85), -2.294)),
        Ok("rail-crossing") => Some((glam::Vec3::new(2829.7, 43.35, -596.36), 1.277)),
        Ok("rail-approach") => Some((glam::Vec3::new(2786.5, 43.48, -611.45), -1.47)),
        _ => None,
    };
    let spawn = match site.as_deref() {
        Ok("highlands") => Some((glam::Vec3::new(1713.98, 226.65, -4314.65), -1.99)),
        Ok("highway4") => Some((glam::Vec3::new(80., 222.54, -2068.06), -2.06)),
        Ok("highway4-east") => Some((glam::Vec3::new(250., 214.86, -1954.53), -2.2)),
        Ok("verge") => Some((glam::Vec3::new(598., 166.5, -2679.), 1.2)),
        Ok("crossing") => Some((glam::Vec3::new(598., 166.5, -2679.), -2.74)),
        _ if placement.is_some() => None,
        Ok("street") | Err(_) => None,
        Ok(site) => {
            let coordinates = site.split_whitespace().map(str::parse::<f32>)
                .collect::<Result<Vec<_>, _>>()?;
            let [x, y, z, yaw] = coordinates[..] else {
                return Err("expected a named site or spawn X Y Z yaw".into());
            };
            Some((glam::Vec3::new(x, y, z), yaw))
        }
    };
    let (mut scene, mut car, assembly) = drive::load_at(&root, spawn)?;
    if std::env::var_os("ROCKPORT_RECORDING_FOV").is_some() {
        car.set_recording_projection(true);
    }
    std::fs::create_dir_all(&dir)?;
    std::fs::write(
        dir.join("environment.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "requested": requested.name(),
            "active": if nfsmw_render::environment_enabled() { "remastered" } else { "current" },
            "width": width, "height": height,
            "wetness": wetness,
            "rain": std::env::var("ROCKPORT_CAPTURE_RAIN").ok(),
            "clouds": std::env::var("ROCKPORT_CAPTURE_CLOUDS").ok(),
            "hour": std::env::var("ROCKPORT_CAPTURE_HOUR").ok(),
            "sun_offset": std::env::var("ROCKPORT_CAPTURE_SUN_OFFSET").ok(),
            "site": std::env::var("ROCKPORT_CAPTURE_SITE").ok(),
            "view": std::env::var("ROCKPORT_CAPTURE_VIEW").ok(),
            "recording_fov": std::env::var_os("ROCKPORT_RECORDING_FOV").is_some(),
            "quality": std::env::var("ROCKPORT_CAPTURE_QUALITY").ok(),
        }))?,
    )?;
    std::fs::write(
        dir.join("materials.txt"),
        scene
            .meshes
            .iter()
            .map(|m| format!("{} {:?} {}\n", m.name, m.tint, m.transparent))
            .collect::<String>(),
    )?;
    let inspect = std::env::var_os("ROCKPORT_INSPECT_CAR").is_some();
    let drive_cover = std::env::var_os("ROCKPORT_COVER_DRIVE").is_some();
    if inspect {
        let mut report = assembly
            .lines()
            .filter(|s| s.starts_with("Visual spring"))
            .collect::<Vec<_>>()
            .join("\n");
        report.push('\n');
        let mut faces = std::collections::HashMap::new();
        for m in scene.meshes.iter().filter(|m| m.name.contains("::")) {
            let mut min = glam::Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for v in &m.vertices {
                min = min.min(v.position.into());
                max = max.max(v.position.into());
            }
            report.push_str(&format!(
                "{} {}x{} {:?} {:?}\n",
                m.name,
                m.texture.width,
                m.texture.height,
                min.to_array(),
                max.to_array()
            ));
            if m.name.contains("RIGHT_HEADLIGHT_KIT00_BULB") {
                for v in &m.vertices {
                    report.push_str(&format!("reflector {:?} {:?}\n", v.position, v.uv));
                }
            }
            for t in m.indices.chunks_exact(3) {
                let mut key = [t[0], t[1], t[2]].map(|i| {
                    m.vertices[i as usize]
                        .position
                        .map(|x| (x * 10000.).round() as i32)
                });
                key.sort();
                if let Some(old) = faces.insert(key, &m.name) {
                    report.push_str(&format!("coincident {old} {} {key:?}\n", m.name));
                }
            }
        }
        std::fs::write(dir.join("assembly.txt"), report)?;
    }
    if std::env::var_os("ROCKPORT_ASSEMBLY_ONLY").is_some() && inspect {
        return Ok(());
    }
    car.enable_rockport(&root, &mut scene)?;
    if let Ok(speed) = std::env::var("ROCKPORT_START_KMH") {
        car.vehicle.scenario_initial_speed(speed.parse::<f32>()? / 3.6)?;
    }
    let options = Options {
        width,
        height,
        capture_dir: Some(dir),
        camera_limits: Some(CameraLimits {
            near: 0.05,
            far: 1500.,
            min_distance: 0.1,
            max_distance: 2000.,
        }),
        ..Default::default()
    };
    nfsmw_render::capture_streaming_driver(
        scene,
        options,
        car,
        if placement.is_some() {
            vec!["arrival".into(), "street".into()]
        } else if drive_cover {
            (0..=24).map(|i|format!("run-{i:02}")).collect()
        } else if inspect && std::env::var_os("ROCKPORT_STATIC_ONLY").is_none() {
            ["street", "left", "right", "speed", "brake"]
                .map(String::from)
                .to_vec()
        } else {
            vec!["street".into()]
        },
        |car, i| {
            if let Some((position, yaw)) = placement.filter(|_| i == 0) {
                car.vehicle.diagnostic_place_native(position, yaw)?;
                car.reset();
                return Ok(());
            }
            let (ticks, steering, throttle, brake) = match i {
                _ if placement.is_some() => (120, 0., 0., 0.),
                _ if drive_cover => (if i == 0 { 150 } else { 6 }, 0., 1., 0.),
                1 => (65, 1., 0., 0.),
                2 => (130, -1., 0., 0.),
                3 => (300, 0., 1., 0.),
                4 => (45, 0., 0., 1.),
                _ => (0, 0., 0., 0.),
            };
            for _ in 0..ticks {
                car.step(
                    DrivingInput {
                        steering,
                        throttle,
                        brake,
                        ..Default::default()
                    },
                    1. / 120.,
                );
            }
            if inspect {
                eprintln!(
                    "pose {i} speed={} steering={:?} travel={:?}",
                    car.vehicle.state.speed,
                    car.vehicle.state.front_steering,
                    car.vehicle.suspension_displacements()
                );
            }
            Ok(())
        },
        drive::Drive::streaming_ready,
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn captures_use_screen_dimensions() {
        assert_eq!(super::resolution("720p"), Ok((1280, 720)));
        assert_eq!(super::resolution("1920x1080"), Ok((1920, 1080)));
        assert!(super::resolution("0x0").is_err());
    }
}
