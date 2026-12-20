//! Per-draw coverage of original render meshes. Run the live enhancement
//! pipeline on an inspection copy, retaining counts before each new pass.
use crate::{environment, surfaces, trunks, Mesh, Scene};
use glam::Vec3;
use std::collections::HashMap;

pub struct SurfaceDraw {
    pub group: &'static str,
    pub scene: u32,
    pub placement: usize,
    pub draw: u32,
    pub solid: String,
    pub atlas: String,
    pub pose: &'static str,
    pub layer: u8,
    pub source_vertices: usize,
    pub source_triangles: usize,
    pub previous_vertices: usize,
    pub previous_triangles: usize,
    pub vertices: usize,
    pub triangles: usize,
}

fn pose(m: &Mesh) -> &'static str {
    if m.name.ends_with(":breaker") {
        "breaker"
    } else if m.name.ends_with(":m63") {
        "m63"
    } else {
        "static"
    }
}

pub fn audit_surfaces(mut scene: Scene) -> crate::Result<Vec<SurfaceDraw>> {
    if !crate::environment_enabled() {
        return Err("surface audit requires remastered scenery".into());
    }
    if scene.meshes.is_empty() {
        return Ok(vec![]);
    }
    crate::validate(&scene)?;
    let mut index = HashMap::new();
    let mut draws = Vec::new();
    for m in &scene.meshes {
        let Some(src) = &m.environment else { continue };
        let solid = m.name.split(':').nth(2).unwrap_or_default();
        let group = if trunks::eligible(m) {
            "trunk"
        } else if surfaces::eligible(m) {
            match solid.split('_').next() {
                Some("XB") => "XB",
                Some("TRN") => "TRN",
                Some("XW") => "XW",
                _ => return Err(format!("unknown surface {}", m.name).into()),
            }
        } else {
            continue;
        };
        let key = (src.scene, src.placement, src.solid, src.draw);
        if index.insert(key, draws.len()).is_some() {
            return Err(format!("duplicate surface {key:?}").into());
        }
        draws.push(SurfaceDraw {
            group,
            scene: src.scene,
            placement: src.placement,
            draw: src.draw,
            solid: solid.to_owned(),
            atlas: src.atlas.to_string(),
            pose: pose(m),
            layer: 0,
            source_vertices: m.vertices.len(),
            source_triangles: m.indices.len() / 3,
            previous_vertices: 0,
            previous_triangles: 0,
            vertices: 0,
            triangles: 0,
        });
    }
    crate::build_environment(&mut scene, |before| {
        for m in &before.meshes {
            let Some(src) = &m.environment else { continue };
            if let Some(&i) = index.get(&(src.scene, src.placement, src.solid, src.draw)) {
                draws[i].previous_vertices = m.vertices.len();
                draws[i].previous_triangles = m.indices.len() / 3;
            }
        }
    });
    crate::prepare_trees(&mut scene);
    crate::validate(&scene)?;
    for m in &scene.meshes {
        let Some(src) = &m.environment else { continue };
        let Some(i) = index.remove(&(src.scene, src.placement, src.solid, src.draw)) else {
            continue;
        };
        let d = &mut draws[i];
        if d.previous_vertices == 0
            || pose(m) != d.pose
            || src.atlas.as_ref() != d.atlas
            || m.name.split(':').nth(2) != Some(&d.solid)
        {
            return Err(format!("changed material or pose {}", m.name).into());
        }
        d.vertices = m.vertices.len();
        d.triangles = m.indices.len() / 3;
        d.layer = environment::surface_layer(m);
        let wood = d.group == "trunk";
        let start = if wood { 0 } else { d.previous_vertices };
        if m.vertices.iter().skip(start).any(|v| {
            !Vec3::from(v.normal).is_normalized()
                || !v.uv.iter().all(|x| x.is_finite())
                || !v.color.iter().all(|x| x.is_finite())
        }) {
            return Err(format!("invalid added vertex {}", m.name).into());
        }
    }
    if !index.is_empty() {
        return Err(format!("missing {} surface draws", index.len()).into());
    }
    Ok(draws)
}
