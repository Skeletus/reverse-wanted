use sha2::{Digest, Sha256};
use std::{env, fs, io, path::PathBuf};

#[derive(serde::Deserialize)]
struct Manifest {
    version: u32,
    files: std::collections::BTreeMap<String, String>,
}

// Resolve all immutable inputs beside this binary before spawning any threads.
pub fn prepare() -> nfsmw_render::Result<bool> {
    let exe = env::current_exe()?;
    let dir = exe.parent().ok_or("missing installation folder")?;
    env::set_current_dir(dir)?;
    let manifest: Manifest = serde_json::from_slice(&fs::read("manifest.json")?)?;
    if manifest.version != 1 || !manifest.files.contains_key("data/CARS/vehicles.rpk") {
        return Err("unsupported player manifest".into());
    }
    env::set_var("ROCKPORT_FFMPEG", dir.join("bin/ffmpeg.exe"));
    env::set_var("ROCKPORT_VGMSTREAM", dir.join("bin/vgmstream-cli.exe"));
    env::set_var("ROCKPORT_ENVIRONMENT", "remastered");
    if env::var_os("ROCKPORT_PROFILE_DIR").is_none() {
        let base = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("missing LocalAppData")?);
        env::set_var("ROCKPORT_PROFILE_DIR", base.join("Rockport/profiles"));
    }
    let verify = env::args_os().any(|a| a == "--verify-install");
    if verify {
        for (name, digest) in manifest.files {
            if !std::path::Path::new(&name)
                .components()
                .all(|p| matches!(p, std::path::Component::Normal(_)))
            {
                return Err("invalid file name".into());
            }
            let mut hash = Sha256::new();
            io::copy(&mut fs::File::open(&name)?, &mut hash)?;
            if format!("{:x}", hash.finalize()) != digest {
                return Err(format!("integrity check failed for {name}").into());
            }
        }
    }
    Ok(verify)
}
