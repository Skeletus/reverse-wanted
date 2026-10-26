use nfsmw_viewer::scene;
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
    let mut options = nfsmw_render::Options::default();
    let mut validate = false;
    let mut car = String::from("BMWM3GTRE46");
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--game-root") => {
                root = Some(args.next().ok_or("--game-root needs a path")?.into())
            }
            Some("--capture-dir") => {
                options.capture_dir = Some(args.next().ok_or("--capture-dir needs a path")?.into())
            }
            Some("--self-test") => options.self_test = true,
            Some("--validate") => validate = true,
            Some("--car") => {
                car = args
                    .next()
                    .ok_or("--car needs BMWM3GTRE46 or BMWM3GTR")?
                    .into_string()
                    .map_err(|_| "invalid car name")?;
                if !matches!(car.as_str(), "BMWM3GTRE46" | "BMWM3GTR") {
                    return Err("--car supports BMWM3GTRE46 or BMWM3GTR".into());
                }
            }
            Some("--help") => {
                println!("nfsmw-viewer --game-root PATH [--car BMWM3GTRE46|BMWM3GTR] [--capture-dir PATH] [--self-test | --validate]\nDefault: iconic race BMWM3GTRE46. Use NFS_MW_ROOT instead of --game-root if preferred.\nMouse drag / arrows: orbit. Right drag: pan. Wheel / +/-: zoom. R: reset. P/F12: capture. Esc: quit.");
                return Ok(());
            }
            _ => return Err(format!("unknown argument: {}", arg.to_string_lossy()).into()),
        }
    }
    let root =
        root.ok_or("set NFS_MW_ROOT or pass --game-root with the original game directory")?;
    if options.self_test && options.capture_dir.is_none() {
        return Err("--self-test requires --capture-dir".into());
    }
    if let Some(dir) = &options.capture_dir {
        check_capture_path(&root, dir)?;
    }
    let (scene, report) = scene::load_with_car(&root, &car)?;
    println!("{report}");
    if let Some(dir) = &options.capture_dir {
        std::fs::create_dir_all(dir)?;
        std::fs::write(dir.join("asset-report.txt"), report)?;
    }
    if !validate {
        nfsmw_render::run(scene, options)?;
    }
    Ok(())
}
