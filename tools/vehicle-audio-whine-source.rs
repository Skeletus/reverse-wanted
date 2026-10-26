//! Offline export of ONLY the configured BMW engine sources for spectral audit.
#[allow(dead_code)]
#[path = "../crates/nfsmw-drive/src/audio_assets.rs"]
mod assets;
use std::{fs, io::Write, path::Path};
fn export(dest: &Path, name: &str, rate: u32, pcm: &[f32]) {
    let mut f = fs::File::create(dest.join(format!("{name}-{rate}.f32"))).unwrap();
    for sample in pcm { f.write_all(&sample.to_le_bytes()).unwrap(); }
}
fn main() {
    let root = Path::new("D:/NFS MW/Need for Speed Most Wanted 2005");
    let dest = Path::new("analysis/m5/vehicle-audio-whine-sources");
    fs::create_dir_all(dest).unwrap();
    let p = assets::load_bmw_profile(root).unwrap();
    export(dest, "gin-accel", p.acceleration.sample_rate, &p.acceleration.pcm);
    export(dest, "gin-decel", p.deceleration.sample_rate, &p.deceleration.pcm);
    for sample in &p.bank {
        export(dest, &format!("car66-{}", sample.index), sample.sample_rate, &sample.pcm);
    }
    println!("{}: {}",p.name,dest.display());
}
