use rockport_runtime::audio_environment::EnvironmentRenderer;
use std::{hint::black_box, path::Path, time::Instant};
fn main() {
    let root = std::env::var("NFS_MW_ROOT")
        .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
    let (mut render, _) = EnvironmentRenderer::load(Path::new(&root), 48000).unwrap();
    let mut samples = Vec::new();
    for _ in 0..60 {
        let t = Instant::now();
        for _ in 0..100 {
            render.begin_buffer();
            for _ in 0..480 {
                black_box(render.next_stereo());
            }
        }
        samples.push(t.elapsed().as_nanos());
    }
    samples.sort_unstable();
    println!(
        "idle environmental mix, 48,000 frames per sample, n=60: median {} ns, p95 {} ns",
        samples[30], samples[56]
    );
    println!(
        "working set: {:?}",
        std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                &format!("(Get-Process -Id {}).WorkingSet64", std::process::id())
            ])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
    );
}
