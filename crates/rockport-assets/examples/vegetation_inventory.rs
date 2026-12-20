//! Inspect original plant groups and terrain material names before replacement.
//! Optional sector numbers limit the survey. DUMP_PLANT selects a mesh substring
//! for a sample of the first 32 triangles in each matching draw.
//! Pass --shrubs for a map-wide reconstruction and boundary check.
use glam::Vec3;
use rockport_assets::sector::SectorLoader;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::var("NFS_MW_ROOT")?;
    let mut loader = SectorLoader::new(std::path::Path::new(&root))?;
    let sectors = loader.streaming_inventory()?;
    if std::env::args().nth(1).as_deref() == Some("--shrubs") {
        let scenes = sectors
            .iter()
            .map(|s| -> nfsmw_render::Result<_> { Ok((s.id, loader.load(s.id)?.0)) });
        let rows = nfsmw_render::shrub_inventory(scenes)?;
        println!(
            "sector,bush_draws,hedge_draws,crowns,max_width_m,max_height_m,max_bush_source_span_m"
        );
        for r in rows {
            println!(
                "{},{},{},{},{:.3},{:.3},{:.3}",
                r.sector,
                r.bush_draws,
                r.hedge_draws,
                r.crowns,
                r.max_width,
                r.max_height,
                r.max_bush_span
            );
        }
        return Ok(());
    }
    let dump = std::env::var("DUMP_PLANT")
        .ok()
        .map(|s| s.to_ascii_uppercase());
    let args = std::env::args()
        .skip(1)
        .map(|s| s.parse::<u32>())
        .collect::<Result<Vec<_>, _>>()?;
    for s in sectors {
        if !args.is_empty() && !args.contains(&s.id) {
            continue;
        }
        let (scene, _, _) = loader.load(s.id)?;
        for m in scene.meshes {
            let n = m.name.to_ascii_uppercase();
            if !["GRASS", "HEDGE", "BUSH", "SHRUB", "LAWN", "SOUTHFIELD"]
                .iter()
                .any(|s| n.contains(s))
            {
                continue;
            }
            let mut min = Vec3::splat(f32::INFINITY);
            let mut max = -min;
            for &i in &m.indices {
                let v = Vec3::from(m.vertices[i as usize].position);
                min = min.min(v);
                max = max.max(v);
            }
            println!(
                "{} {} {} {} {} {:?} {:?}",
                s.id,
                m.name,
                m.transparent,
                m.vertices.len(),
                m.indices.len() / 3,
                min,
                max
            );
            if dump.as_ref().is_some_and(|pattern| n.contains(pattern)) {
                for tri in m.indices.chunks_exact(3).take(32) {
                    println!(
                        "{:?} {:?}",
                        tri,
                        [tri[0], tri[1], tri[2]].map(|i| m.vertices[i as usize].position)
                    );
                }
            }
        }
    }
    Ok(())
}
