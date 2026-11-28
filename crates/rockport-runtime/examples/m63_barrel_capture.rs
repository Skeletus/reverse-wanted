//! Authored original-barrel asset/effect previews, not impacts or native-game evidence.
use glam::{Mat4, Vec3};
use nfsmw_render::{Driver, DrivingFrame, Options, ParticleCaptureFrame, Scene};
use rockport_assets::{
    catalog::Catalog,
    destruction::{BarrelResources, CRASH_BARREL_COLLISION, CRASH_BARREL_SOLID},
};
use rockport_runtime::environment_particles;
#[path = "../src/particle_render.rs"]
mod particle_render;
use std::{error::Error, fs, path::PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn bounds(scene: &Scene) -> (Vec3, Vec3) {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for mesh in &scene.meshes {
        for &i in &mesh.indices {
            let p = Vec3::from(mesh.vertices[i as usize].position);
            min = min.min(p);
            max = max.max(p);
        }
    }
    (min, max)
}
fn place(scene: &mut Scene, position: Vec3) {
    for mesh in &mut scene.meshes {
        for v in &mut mesh.vertices {
            v.position = (Vec3::from(v.position) + position).to_array();
        }
    }
}
fn camera(mut frame: DrivingFrame, target: Vec3, distance: f32) -> DrivingFrame {
    frame.mesh_transforms.clear();
    frame.camera_eye = (target + Vec3::new(1., 0.55, 1.4).normalize() * distance).to_array();
    frame.camera_target = target.to_array();
    frame.camera_up = Vec3::Y.to_array();
    frame.camera_vertical_fov_degrees = 45.;
    frame.camera_native_fov_turns = None;
    frame.camera_recording_fov = false;
    frame
}
fn main() -> Result<()> {
    let root =
        PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?).canonicalize()?;
    let output = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .ok_or("new capture directory required")?,
    );
    if output.exists() {
        return Err("capture output must be new".into());
    }
    if output
        .parent()
        .ok_or("capture parent required")?
        .canonicalize()?
        .starts_with(&root)
    {
        return Err("original installation is read only".into());
    }
    fs::create_dir(&output)?;
    let catalog = Catalog::load(&root)?;
    let (_, driver, _) = rockport_runtime::drive::load(&root)?;
    let mut scene = Scene { meshes: vec![] };
    let mut frames = vec![];
    let mut evidence = vec![];
    for (index, name) in ["XO_WaterBarrelA_1b_00", "XO_CrashBarrelA_1b_00"]
        .into_iter()
        .enumerate()
    {
        let entry = catalog
            .entries
            .iter()
            .find(|e| e.catalog_visible() && e.name == name)
            .ok_or("barrel catalog row absent")?;
        let mut preview = catalog.instance(&entry.id, Mat4::IDENTITY, name)?;
        let (min, max) = bounds(&preview);
        let position = Vec3::new(index as f32 * 20., -min.y, 0.);
        place(&mut preview, position);
        scene.meshes.extend(preview.meshes);
        let frame = camera(
            driver.frame(),
            position + (min + max) * 0.5,
            (max - min).length().max(1.) * 2.1,
        );
        frames.push(ParticleCaptureFrame {
            label: name.into(),
            frame,
            hud: driver.hud_frame(),
            particles: vec![],
            hidden_meshes: vec![],
        });
        evidence.push(serde_json::json!({"name":name,"resource_id":entry.id,"authored_position":position.to_array(),"source_bounds":[min.to_array(),max.to_array()]}));
    }
    let track = fs::read(root.join("TRACKS/L2RA.BUN"))?;
    let attrs = fs::read(root.join("GLOBAL/attributes.bin"))?;
    let resources =
        BarrelResources::from_sources(&track, &attrs, CRASH_BARREL_SOLID, CRASH_BARREL_COLLISION)?;
    let fragments = rockport_assets::barrel_visuals::load(&root, &resources)?;
    if fragments.len() != 2 {
        return Err("expected two bound original crash fragments".into());
    }
    let mut fragments_scene = Scene { meshes: vec![] };
    for (i, mut part) in fragments.into_iter().enumerate() {
        let (min, _) = bounds(&part);
        // Deliberately separated display positions, not simulated trajectories.
        let position = Vec3::new(40. + i as f32 * 1.4, -min.y, 0.);
        place(&mut part, position);
        fragments_scene.meshes.extend(part.meshes);
        evidence.push(serde_json::json!({"fragment_solid":format!("{:08x}",resources.fragments[i].resource.solid_key),"authored_position":position.to_array(),"placement_kind":"separated asset inspection, not simulated fragment trajectory"}));
    }
    let (min, max) = bounds(&fragments_scene);
    let target = (min + max) * 0.5;
    scene.meshes.extend(fragments_scene.meshes);
    frames.push(ParticleCaptureFrame {
        label: "CrashBarrel-original-fragments".into(),
        frame: camera(driver.frame(), target, (max - min).length() * 2.),
        hud: driver.hud_frame(),
        particles: vec![],
        hidden_meshes: vec![],
    });
    let mut particles =
        environment_particles::EnvironmentParticles::new(rockport_assets::particles::load(&root)?)?;
    particles.add_water_profiles(rockport_assets::particles::load_water(&root)?)?;
    let mut textures = rockport_assets::destruction_particle_textures::load_water(&root)?;
    let mixed = std::env::args_os().any(|arg| arg == "--mixed-particles");
    if mixed {
        textures.extend(rockport_assets::destruction_particle_textures::load(&root)?);
        particles.spawn_glass_owned(
            2,
            Mat4::from_translation(Vec3::new(40.7, 1., 0.)),
            Vec3::Y,
            456,
        )?;
    }
    particles.spawn_water_owned(
        1,
        Mat4::from_translation(Vec3::new(40.7, 1., 0.)),
        Vec3::Y,
        123,
    )?;
    for tick in 1..=120 {
        particles.tick();
        if ![12, 36, 120].contains(&tick) {
            continue;
        }
        let frame = camera(driver.frame(), Vec3::new(40.7, 2., 0.), 11.);
        let forward = (Vec3::from(frame.camera_target) - Vec3::from(frame.camera_eye)).normalize();
        let right = forward.cross(Vec3::Y).normalize();
        let up = right.cross(forward).normalize();
        let sprites = particles.sprites();
        let batches = particle_render::batches(&sprites, &textures, right, up);
        if mixed && tick == 12 && batches.len() <= 3 {
            return Err("mixed reproduction did not exceed the legacy three-texture limit".into());
        }
        evidence.push(serde_json::json!({"water_tick":tick,"active_particles":particles.active_count(),"rendered_batches":batches.len(),"texture_keys":batches.iter().map(|b|format!("{:08x}",b.texture_key)).collect::<Vec<_>>(),"emitter_pose":"authored identity orientation at [40.7,1,0], not source impact dispatch"}));
        frames.push(ParticleCaptureFrame {
            label: format!("Water-effect-tick-{tick:03}"),
            frame,
            hud: driver.hud_frame(),
            particles: batches,
            hidden_meshes: vec![],
        });
    }
    fs::write(
        output.join("evidence.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"scope":"Authored original asset/effect preview; not an impact, original placement, runtime release or original-game parity measurement","items":evidence}),
        )?,
    )?;
    nfsmw_render::capture_driving_frames_with_particles(
        scene,
        Options {
            width: 1100,
            height: 750,
            capture_dir: Some(output),
            ..Default::default()
        },
        frames,
        None,
    )?;
    Ok(())
}
