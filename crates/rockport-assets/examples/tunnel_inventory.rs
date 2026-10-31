use glam::Vec3;
use rockport_assets::sector::SectorLoader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::var("NFS_MW_ROOT")?;
    let mut loader = SectorLoader::new(std::path::Path::new(&root))?;
    let args: Vec<_> = std::env::args().skip(1).collect();
    let p = if args.len() >= 3 {
        Vec3::new(args[0].parse()?, args[1].parse()?, args[2].parse()?)
    } else {
        Vec3::new(1713.98, 229.13, -4314.65)
    };
    for s in loader.streaming_inventory()? {
        let lo = Vec3::from_array(s.bounds_min);
        let hi = Vec3::from_array(s.bounds_max);
        if p.x < lo.x - 30. || p.x > hi.x + 30. || p.z < lo.z - 30. || p.z > hi.z + 30. {
            continue;
        }
        println!("SECTOR {} {:?} {:?}", s.id, lo, hi);
        let (scene, report, _) = loader.load(s.id)?;
        if let Some(output) = args.get(3) {
            std::fs::create_dir_all(output)?;
            std::fs::write(
                std::path::Path::new(output).join(format!("sector{}-current.txt", s.id)),
                report,
            )?;
        }
        for mesh in &scene.meshes {
            let lo = mesh
                .vertices
                .iter()
                .fold(Vec3::splat(f32::INFINITY), |a, v| {
                    a.min(Vec3::from_array(v.position))
                });
            let hi = mesh
                .vertices
                .iter()
                .fold(Vec3::splat(f32::NEG_INFINITY), |a, v| {
                    a.max(Vec3::from_array(v.position))
                });
            if p.x >= lo.x - 5. && p.x <= hi.x + 5. && p.z >= lo.z - 5. && p.z <= hi.z + 5. {
                println!(
                    "MESH {} {:?} {:?} triangles={}",
                    mesh.name,
                    lo,
                    hi,
                    mesh.indices.len() / 3
                );
            }
        }
    }
    Ok(())
}
