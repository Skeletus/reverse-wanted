//! Audit every installed movable placement against the renderer's affine contract.
use glam::{Affine3A, Mat4, Quat, Vec3};
use rockport_assets::sector::SectorLoader;
use serde_json::json;
use std::{fs, io::Write, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?);
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("new output directory required")?,
    );
    if output.exists()
        || output
            .parent()
            .ok_or("output parent")?
            .canonicalize()?
            .starts_with(root.canonicalize()?)
    {
        return Err("output must be new and outside the installation".into());
    }
    fs::create_dir(&output)?;
    let mut trace = fs::File::create(output.join("invalid-transforms.jsonl"))?;
    let mut loader = SectorLoader::new(&root)?;
    let mut checked = 0;
    let mut invalid = 0;
    let mut corrected_invalid = 0;
    for sector in loader.streaming_inventory()? {
        for source in loader.load_prop_registrations(sector.id)? {
            let (_, rotation, _) = source.original_pose.to_scale_rotation_translation();
            let center = source
                .original_pose
                .transform_point3(source.placed_center());
            // Same body-to-source composition used after a real impact, with a
            // deterministic finite rotation and one metre of translation.
            let moved = Mat4::from_rotation_translation(
                Quat::from_rotation_y(0.31) * rotation,
                center + Vec3::X,
            ) * Mat4::from_translation(-source.placed_center())
                * source.original_pose.inverse();
            let affine = Mat4::from_rotation_translation(
                Quat::from_rotation_y(0.31) * rotation,
                center + Vec3::X,
            ) * Mat4::from_translation(-source.placed_center())
                * Mat4::from(Affine3A::from_mat4(source.original_pose).inverse());
            if !affine.is_finite()
                || affine.determinant().abs() < 1e-8
                || !affine.inverse().is_finite()
                || affine.x_axis.w != 0.
                || affine.y_axis.w != 0.
                || affine.z_axis.w != 0.
                || affine.w_axis.w != 1.
            {
                corrected_invalid += 1;
            }
            checked += 1;
            if !moved.is_finite()
                || moved.determinant().abs() < 1e-8
                || !moved.inverse().is_finite()
                || moved.x_axis.w != 0.
                || moved.y_axis.w != 0.
                || moved.z_axis.w != 0.
                || moved.w_axis.w != 1.
            {
                invalid += 1;
                writeln!(
                    trace,
                    "{}",
                    json!({
                        "sector": sector.id, "id": source.identity.registration_offset,
                        "model": source.model_name, "source_pose": source.original_pose.to_cols_array(),
                        "local_center": source.local_center.to_array(), "body_center": center.to_array(),
                        "body_rotation": rotation.to_array(), "result": moved.to_cols_array(),
                    })
                )?;
                trace.flush()?;
            }
        }
    }
    let summary = json!({"checked": checked, "invalid": invalid, "affine_invalid": corrected_invalid,
        "scope": "Installed source poses and the runtime post-impact composition. Diagnostic motion, no physics advancement."});
    fs::write(
        output.join("summary.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;
    println!("{summary}");
    if corrected_invalid != 0 {
        return Err("affine transform audit failed".into());
    }
    Ok(())
}
