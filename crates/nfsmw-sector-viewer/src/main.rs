use nfsmw_sector_viewer::scene;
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

fn main() -> Result<(), Box<dyn Error>> {
    let mut root = std::env::var_os("NFS_MW_ROOT").map(PathBuf::from);
    let mut options = nfsmw_render::Options {
        title: "Rockport sector 141 — independent Rust viewer".into(),
        ..Default::default()
    };
    let mut validate = false;
    let mut sector = 141;
    let mut view = String::from("overview");
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--game-root") => root = Some(args.next().ok_or("--game-root needs path")?.into()),
            Some("--capture-dir") => {
                options.capture_dir = Some(args.next().ok_or("--capture-dir needs path")?.into())
            }
            Some("--validate") => validate = true,
            Some("--self-test") => options.self_test = true,
            Some("--view") => {
                view = args
                    .next()
                    .ok_or("--view needs overview, street, or map")?
                    .into_string()
                    .map_err(|_| "invalid view")?
            }
            Some("--sector") => {
                sector = args
                    .next()
                    .ok_or("--sector needs number")?
                    .to_str()
                    .ok_or("invalid sector")?
                    .parse()?
            }
            Some("--help") => {
                println!("nfsmw-sector-viewer --game-root PATH [--sector 141] [--view overview|street|map] [--validate | --self-test] [--capture-dir PATH]\nOrbit: mouse/arrows. Pan: right drag/WASD. Zoom: wheel/+/-; R reset; F12 capture; Esc quit.");
                return Ok(());
            }
            _ => return Err(format!("unknown argument {}", arg.to_string_lossy()).into()),
        }
    }
    let root = root.ok_or("set NFS_MW_ROOT or pass --game-root")?;
    if sector != 141 {
        return Err("only sector 141 has validated resource coverage in M2".into());
    }
    if !matches!(view.as_str(), "overview" | "street" | "map") {
        return Err("--view must be overview, street, or map".into());
    }
    if options.self_test && options.capture_dir.is_none() {
        return Err("--self-test needs --capture-dir".into());
    }
    if let Some(dir) = &options.capture_dir {
        check_capture_path(&root, dir)?;
    }
    let (scene, report, center) = scene::load(&root, sector)?;
    println!("{report}");
    if let Some(dir) = &options.capture_dir {
        std::fs::create_dir_all(dir)?;
        std::fs::write(dir.join("asset-report.txt"), report)?;
    }
    options.title = format!("Rockport sector {sector} — independent Rust viewer");
    options.camera_limits = Some(nfsmw_render::CameraLimits {
        near: 0.05,
        far: 3000.,
        min_distance: 0.1,
        max_distance: 2000.,
    });
    options.initial_camera = Some(match view.as_str() {
        "street" => nfsmw_render::CameraPose {
            target: [358., 168., -2495.],
            yaw: 0.54,
            pitch: 0.06,
            distance: 29.,
        },
        "map" => nfsmw_render::CameraPose {
            target: center,
            yaw: 0.,
            pitch: 1.48,
            distance: 320.,
        },
        _ => nfsmw_render::CameraPose {
            target: center,
            yaw: 0.85,
            pitch: 0.65,
            distance: 250.,
        },
    });
    if !validate {
        nfsmw_render::run(scene, options)?;
    }
    Ok(())
}
