//! Read-only original-world collision neighborhood evidence. Never removes faces.
use glam::Vec3;
use serde_json::json;
use std::{fs, io::Write, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT")?);
    let output = PathBuf::from(std::env::args().nth(1).ok_or("OUTPUT_NEW_JSON")?);
    let parent = output.parent().ok_or("output parent")?.canonicalize()?;
    if parent.starts_with(root.canonicalize()?) {
        return Err("original installation is read-only".into());
    }
    let resources = rockport_assets::destruction::StorefrontResources::from_sources(
        &fs::read(root.join("TRACKS/L2RA.BUN"))?,
        &fs::read(root.join("GLOBAL/attributes.bin"))?,
    )?;
    let mut stream = fs::File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let directory = nfsmw_formats::scenery::directory(
        &fs::read(root.join("TRACKS/L2RA.BUN"))?,
        stream.metadata()?.len() as usize,
    )?;
    let mut rows = Vec::new();
    for sector in [757, 771] {
        use std::io::{Read, Seek, SeekFrom};
        let span = directory
            .iter()
            .find(|s| s.id == sector)
            .ok_or("sector absent")?;
        stream.seek(SeekFrom::Start(span.stream_offset as u64))?;
        let mut bytes = vec![0; span.stream_bytes];
        stream.read_exact(&mut bytes)?;
        for placement in resources.sector_records(sector, &bytes, span.stream_offset)? {
            let anchor = placement.original_pose.transform_point3(Vec3::ZERO);
            let (_, drive, _) = rockport_runtime::drive::load_at(&root, Some((anchor, 0.)))?;
            let faces = drive
                .world
                .static_triangles_near(anchor - Vec3::splat(10.), anchor + Vec3::splat(10.));
            let inverse = placement.original_pose.inverse();
            rows.push(json!({
                "sector": sector, "registration_offset":placement.identity.registration_offset,
                "position":anchor.to_array(), "original_pose":placement.original_pose.to_cols_array(),
                "faces":faces.iter().map(|f| json!({
                    "sector":f.sector,"resource":f.resource,"triangle_id":f.triangle_id,"material":f.material,
                    "world":[f.triangle.a.to_array(),f.triangle.b.to_array(),f.triangle.c.to_array()],
                    "source_local":[inverse.transform_point3(f.triangle.a).to_array(),inverse.transform_point3(f.triangle.b).to_array(),inverse.transform_point3(f.triangle.c).to_array()]
                })).collect::<Vec<_>>()
            }));
        }
    }
    let report = json!({"scope":"Spatial neighborhood only; proximity does not establish destructible collider ownership. No geometry removed.","placements":rows});
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    file.write_all(serde_json::to_string_pretty(&report)?.as_bytes())?;
    Ok(())
}
