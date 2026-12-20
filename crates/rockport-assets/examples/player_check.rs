//! Run from an unpacked player folder with its own data root.
use rockport_assets::{sector::SectorLoader, vehicles::*};
use sha2::{Digest, Sha256};
use std::{error::Error, path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(std::env::args_os().nth(1).ok_or("specify data directory")?);
    if std::env::args_os().nth(2).as_deref() == Some(std::ffi::OsStr::new("--index")) {
        let mut loader = SectorLoader::new(&root)?;
        serde_json::to_writer(std::io::stdout(), loader.resource_directory()?)?;
        return Ok(());
    }
    let mut archive = nfsmw_formats::pack::Reader::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let mut hash = Sha256::new();
    std::io::copy(&mut archive, &mut hash)?;
    println!("stream {:x}", hash.finalize());
    let start = Instant::now();
    let mut loader = SectorLoader::new(&root)?;
    let sectors = loader.streaming_inventory()?;
    println!(
        "inventory {} {:.3} ms",
        sectors.len(),
        start.elapsed().as_secs_f64() * 1000.
    );
    let mut failures = vec![];
    for s in &sectors {
        let t = Instant::now();
        match loader.load_with_collision(s.id) {
            Ok(((scene, _, center), collision))
                if !scene.meshes.is_empty() && center.iter().all(|v| v.is_finite()) =>
            {
                println!(
                    "sector {} {} {} {:.3}",
                    s.id,
                    scene.meshes.len(),
                    collision.triangles.len(),
                    t.elapsed().as_secs_f64() * 1000.
                )
            }
            Ok(_) => failures.push(format!("empty sector {}", s.id)),
            Err(e) => failures.push(format!("sector {} {e}", s.id)),
        }
    }
    drop(loader);
    let cars = rockport_assets::garage::catalog(&root)?;
    assert_eq!(cars.len(), 32);
    for car in &cars {
        let options = format!("{car:?}");
        println!(
            "parts {} {} {} {} {:x}",
            car.model,
            car.store.len(),
            car.visuals.len(),
            car.upgrades.len(),
            Sha256::digest(options)
        );
    }
    let source = Source::open(&root)?;
    let index = source.attributes()?;
    for &def in RACERS.iter().chain(CIVILIAN).chain(&POLICE) {
        let model = profile(&index, def).and_then(|p| source.model(def, &p));
        match model {
            Ok(m) if !m.scene.meshes.is_empty() => {
                println!("car {} {}", def.name, m.scene.meshes.len())
            }
            Ok(_) => failures.push(format!("empty {}", def.name)),
            Err(e) => failures.push(format!("{} {e}", def.name)),
        }
    }
    assert!(!source.helicopter()?.meshes.is_empty());
    assert!(failures.is_empty(), "{failures:?}");
    assert_eq!(sectors.len(), 605);
    Ok(())
}
