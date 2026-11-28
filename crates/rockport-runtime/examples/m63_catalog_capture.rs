//! Original asset previews in an explicitly authored gallery, not original-game evidence.
use glam::{Mat4, Vec3};
use nfsmw_render::{Driver, Options};
use rockport_assets::catalog::Catalog;
use std::{error::Error, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let root =
        PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?).canonicalize()?;
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("new output directory required")?,
    );
    if output.exists() {
        return Err("capture output must be new".into());
    }
    let parent = output
        .parent()
        .ok_or("output parent required")?
        .canonicalize()?;
    if parent.starts_with(&root) {
        return Err("original installation is read only".into());
    }
    fs::create_dir(&output)?;
    let catalog = Catalog::load(&root)?;
    let (_, driver, _) = rockport_runtime::drive::load(&root)?;
    // Keep capture bounds local: the full test floor raises the renderer's near
    // plane beyond small props and clips otherwise valid preview geometry.
    let mut scene = nfsmw_render::Scene { meshes: Vec::new() };
    let mut frames = Vec::new();
    let mut sources = Vec::new();
    let mut terms: Vec<_> = std::env::args().skip(2).collect();
    if terms.is_empty() {
        terms = [
            "XO_WaterBarrelA_1b_00",
            "XO_CrashBarrelA_1b_00",
            "YellowBarrier",
        ]
        .map(String::from)
        .to_vec();
    }
    for (i, term) in terms.iter().map(String::as_str).enumerate() {
        let entry = catalog
            .entries
            .iter()
            .find(|e| e.catalog_visible() && e.name.contains(term))
            .ok_or("capture catalog entry absent")?;
        let (meshes, report) = entry.load_preview()?;
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for mesh in &meshes {
            for &index in &mesh.indices {
                let p = Vec3::from(mesh.vertices[index as usize].position);
                min = min.min(p);
                max = max.max(p);
            }
        }
        let position = Vec3::new(i as f32 * 30., -min.y, 0.);
        let target = position + (min + max) * 0.5;
        let radius = (max - min).length().max(1.);
        let mut frame = driver.frame();
        frame.mesh_transforms.clear();
        frame.camera_eye = (target + Vec3::new(1., 0.65, 1.4) * radius).to_array();
        frame.camera_target = target.to_array();
        frame.camera_up = Vec3::Y.to_array();
        frame.camera_vertical_fov_degrees = 45.;
        frame.camera_native_fov_turns = None;
        frame.camera_recording_fov = false;
        scene.meshes.extend(
            catalog
                .instance(&entry.id, Mat4::from_translation(position), term)?
                .meshes,
        );
        frames.push((term.to_string(), frame, driver.hud_frame()));
        sources.push(serde_json::json!({"name":entry.name,"id":entry.id,"physics_supported":entry.prop.is_some(),"bounds":[min.to_array(),max.to_array()],"resource_diagnostics":report}));
    }
    fs::write(
        output.join("sources.json"),
        serde_json::to_vec_pretty(&sources)?,
    )?;
    nfsmw_render::capture_driving_frames(
        scene,
        Options {
            width: 1000,
            height: 700,
            capture_dir: Some(output),
            ..Default::default()
        },
        frames,
        None,
    )?;
    Ok(())
}
