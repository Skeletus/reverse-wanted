//! BMW-only static assembly. Policies here are explicit viewer choices, separate
//! from the bounded original-format readers and any native behavioral claims.
use nfsmw_formats::{dxt, geometry, mesh, plain_tpk, texture};
use nfsmw_render::{Mesh, Scene, Texture, Vertex};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt::Write,
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
struct AssetTexture {
    name: String,
    source: String,
    pixels: Texture,
}
struct Binding {
    texture: Texture,
    tint: [f32; 4],
    transparent: bool,
    description: String,
}

pub(crate) fn hash(name: &str) -> u32 {
    name.bytes().fold(u32::MAX, |h, b| {
        h.wrapping_mul(33).wrapping_add(u32::from(b))
    })
}
fn white() -> Texture {
    Texture {
        width: 1,
        height: 1,
        rgba: vec![255; 4].into(),
    }
}

/// Viewer-only diffuse compositor: the original design's RGB is blended over a
/// neutral silver base using the separate original grayscale mask. The design
/// alpha is not opacity (its original shader role remains unresolved).
fn hero_skin(car: &Path) -> Result<AssetTexture> {
    let design_key = hash("BMWM3GTRE46_PSRTEST");
    let mask_key = hash("BMWM3GTRE46_PSRTEST_MASK");
    let pixels = vinyl(car, design_key, mask_key, [220, 223, 228])?;
    Ok(AssetTexture {
        name: "BMWM3GTRE46_SKIN1 viewer composite".into(),
        source: format!("viewer RGB/mask compositor using original BMWM3GTRE46/VINYLS.BIN PSRTEST [{design_key:08X}] + PSRTEST_MASK [{mask_key:08X}]; silver base RGB(220,223,228); original shader equivalence unclaimed"),
        pixels,
    })
}

pub(crate) fn vinyl(car: &Path, design_key: u32, mask_key: u32, paint: [u8; 3]) -> Result<Texture> {
    let bytes = read_capped(&car.join("VINYLS.BIN"))?;
    let originals = plain_tpk::parse_compressed_selected(
        &bytes,
        &[design_key, mask_key],
        texture::Limits::default(),
    )?;
    let design = originals
        .iter()
        .find(|t| t.key == design_key)
        .ok_or("vinyl design missing")?;
    let mask = originals
        .iter()
        .find(|t| t.key == mask_key)
        .ok_or("vinyl mask missing")?;
    if design.width != mask.width
        || design.height != mask.height
        || design.rgba.len() != mask.rgba.len()
    {
        return Err("vinyl design/mask dimensions differ".into());
    }
    let mut rgba = Vec::with_capacity(design.rgba.len());
    for (d, m) in design.rgba.chunks_exact(4).zip(mask.rgba.chunks_exact(4)) {
        // The SUPRA rival mask has distinct channels. Blend the corresponding
        // color planes, identical to the BMW path for monochrome masks.
        for c in 0..3 {
            let coverage = u16::from(m[c]);
            rgba.push(
                ((u16::from(d[c]) * coverage + u16::from(paint[c]) * (255 - coverage) + 127) / 255) as u8,
            );
        }
        rgba.push(255);
    }
    Ok(Texture {width:u32::from(design.width),height:u32::from(design.height),rgba: rgba.into()})
}
fn to_viewer(v: [f32; 3]) -> [f32; 3] {
    [v[0], v[2], -v[1]]
}
fn read_capped(path: &Path) -> Result<Vec<u8>> {
    Ok(nfsmw_formats::pack::vehicle(path)?)
}

fn register(
    registry: &mut BTreeMap<u32, AssetTexture>,
    key: u32,
    asset: AssetTexture,
) -> Result<()> {
    if let Some(old) = registry.get(&key) {
        if old.pixels.width != asset.pixels.width
            || old.pixels.height != asset.pixels.height
            || old.pixels.rgba != asset.pixels.rgba
        {
            return Err(format!(
                "conflicting texture key {key:08X}: {} / {}",
                old.name, asset.name
            )
            .into());
        }
    } else {
        registry.insert(key, asset);
    }
    Ok(())
}

fn bind(
    car_name: &str,
    key: u32,
    material: &str,
    registry: &BTreeMap<u32, AssetTexture>,
) -> Result<Binding> {
    let alpha_material = material.contains("GLASS")
        || material.contains("MASK")
        || material == "DOORLINE"
        || material == "BADGING";
    if let Some(t) = registry.get(&key) {
        return Ok(Binding {
            texture: t.pixels.clone(),
            tint: [1.0; 4],
            transparent: alpha_material,
            description: format!("texture {}:{} [{key:08X}]", t.source, t.name),
        });
    }
    // Native 0x751860 constructs these aliases and stock KIT00 light keys;
    // 0x8b4ee4 is '_OFF', 0x8b4ee0 is '_ON'. Viewer uses available ON headlights
    // and OFF brake lights; the headlight OFF target is absent from these packs.
    let aliases = [
        ("HEADLIGHT_LEFT", "BMWM3GTR_KIT00_HEADLIGHT_ON"),
        ("HEADLIGHT_RIGHT", "BMWM3GTR_KIT00_HEADLIGHT_ON"),
        ("BRAKELIGHT_LEFT", "BMWM3GTR_KIT00_BRAKELIGHT_OFF"),
        ("BRAKELIGHT_RIGHT", "BMWM3GTR_KIT00_BRAKELIGHT_OFF"),
        ("BRAKELIGHT_CENTRE", "BMWM3GTR_KIT00_BRAKELIGHT_OFF"),
        ("HEADLIGHT_GLASS_LEFT", "BMWM3GTR_KIT00_HEADLIGHT_GLASS_OFF"),
        (
            "HEADLIGHT_GLASS_RIGHT",
            "BMWM3GTR_KIT00_HEADLIGHT_GLASS_OFF",
        ),
        (
            "BRAKELIGHT_GLASS_LEFT",
            "BMWM3GTR_KIT00_BRAKELIGHT_GLASS_OFF",
        ),
        (
            "BRAKELIGHT_GLASS_RIGHT",
            "BMWM3GTR_KIT00_BRAKELIGHT_GLASS_OFF",
        ),
        (
            "BRAKELIGHT_GLASS_CENTRE",
            "BMWM3GTR_KIT00_BRAKELIGHT_GLASS_OFF",
        ),
    ];
    for (alias, target) in aliases {
        let target = target.replace("BMWM3GTR", car_name);
        if hash(alias) == key {
            if let Some(t) = registry.get(&hash(&target)) {
                return Ok(Binding {
                    texture: t.pixels.clone(),
                    tint: [1.0; 4],
                    transparent: alias.contains("GLASS"),
                    description: format!(
                        "native stock light alias {alias} -> {target} [{:08X}], original {}",
                        hash(&target),
                        t.source
                    ),
                });
            }
            // Some glass runtime aliases have no stored matching texture in the
            // two loaded packs. This is an explicit lens material policy.
            if alias.contains("GLASS") {
                return Ok(Binding { texture:white(), tint:[0.7,0.8,0.85,0.10], transparent:true, description:format!("viewer-policy clear lens for {alias}; missing stored target {target} [{:08X}]; original glass shader not reproduced",hash(&target)) });
            }
            return Err(format!(
                "native alias {alias} has missing texture target {target} [{:08X}]",
                hash(&target)
            )
            .into());
        }
    }
    if key == hash(&format!("{car_name}_SKIN1")) || key == hash(&format!("{car_name}_SKIN1B")) {
        return Ok(Binding { texture:white(), tint:[0.66,0.69,0.73,1.0], transparent:false, description:"viewer-policy silver paint for runtime-generated BMWM3GTR_SKIN1; vinyl/paint compositor not reconstructed".into() });
    }
    for name in [
        "WINDOW_FRONT",
        "WINDOW_LEFT_FRONT",
        "WINDOW_RIGHT_FRONT",
        "WINDOW_LEFT_REAR",
        "WINDOW_RIGHT_REAR",
        "REAR_DEFROSTER",
    ] {
        if key == hash(name) {
            return Ok(Binding { texture:white(), tint:[0.075,0.105,0.13,0.29], transparent:true, description:format!("viewer-policy tinted glass for dynamic {name}; original glass shader not reproduced") });
        }
    }
    Err(format!("unresolved texture key {key:08X} for material {material}").into())
}

type Placement = ([f32; 3], bool, [f32; 3]);
fn placements(
    name: &str,
    wheels: &[[f32; 4]; 4],
    front: [f32; 3],
    rear: [f32; 3],
) -> Vec<Placement> {
    let wheel_ids: &[usize] = if name.ends_with("_FRONT_TIRE_A") {
        &[0, 1, 2, 3]
    } else if name.ends_with("_FRONT_BRAKE_A") {
        &[0, 1]
    } else if name.ends_with("_REAR_BRAKE_A") {
        &[2, 3]
    } else {
        return vec![([0.0; 3], false, [0.0; 3])];
    };
    wheel_ids
        .iter()
        .map(|&i| {
            let w = wheels[i];
            let marker = if name.contains("BRAKE") {
                if i < 2 {
                    front
                } else {
                    rear
                }
            } else {
                [0.0; 3]
            };
            ([w[0], w[1], w[2]], w[1] > 0.0, marker)
        })
        .collect()
}
fn brake_marker(bytes: &[u8], tire: &geometry::Solid<'_>, key: u32) -> Result<Option<[f32; 3]>> {
    let Some(matrix) = mount(bytes, tire, key)? else { return Ok(None) };
    let translation = matrix.w_axis.truncate().to_array();
    if !translation.iter().all(|n| n.abs() < 1.) {
        return Err("invalid brake marker translation".into());
    }
    Ok(Some(translation))
}

pub(crate) fn mount(bytes: &[u8], tire: &geometry::Solid<'_>, key: u32) -> Result<Option<glam::Mat4>> {
    let body = &bytes[tire.offset + 8..tire.offset + tire.size];
    for item in nfsmw_formats::chunk::Chunks::new(body) {
        let c = item?;
        if c.id != 0x0013401a {
            continue;
        }
        let absolute = tire.offset + 16 + c.offset;
        let padding = (16 - (absolute & 15)) & 15;
        let records = c
            .payload
            .get(padding..)
            .ok_or("marker alignment outside data")?;
        if records.len() % 80 != 0 {
            return Err("unexpected marker stride".into());
        }
        for r in records.chunks_exact(80) {
            if u32::from_le_bytes(r[..4].try_into()?) != key {
                continue;
            }
            let mut v = [0.0; 16];
            for (axis, n) in v.iter_mut().enumerate() {
                *n = f32::from_le_bytes(r[16 + axis * 4..20 + axis * 4].try_into()?);
            }
            if !v.iter().all(|n| n.is_finite() && n.abs() < 10.) {
                return Err("invalid vehicle mount matrix".into());
            }
            return Ok(Some(glam::Mat4::from_cols_array(&v)));
        }
    }
    Ok(None)
}

pub fn load_with_car(root: &Path, car_name: &str) -> Result<(Scene, String)> {
    if !["BMWM3GTR", "BMWM3GTRE46"].contains(&car_name) {
        return Err("unsupported viewer car".into());
    }
    let car = root.join("CARS").join(car_name);
    let geometry_bytes = read_capped(&car.join("GEOMETRY.BIN"))?;
    let texture_bytes = read_capped(&car.join("TEXTURES.BIN"))?;
    let global_bytes = read_capped(&root.join("GLOBAL/GLOBALB.BUN"))?;
    let solids = geometry::parse(&geometry_bytes)?;
    let wheel_data =
        crate::attributes::wheels(&read_capped(&root.join("GLOBAL/ATTRIBUTES.BIN"))?, car_name)?;
    let tire = solids
        .iter()
        .find(|s| s.name.ends_with("_FRONT_TIRE_A"))
        .ok_or("front tire mesh missing")?;
    let front_brake_marker = brake_marker(&geometry_bytes, tire, hash("FRONT_BRAKE"))?
        .ok_or("missing FRONT_BRAKE marker")?;
    // Native 0x75f5d0 reuses FRONT_BRAKE when REAR_BRAKE is absent.
    // Malformed marker data still fails, rather than entering this fallback.
    let rear_brake_marker =
        brake_marker(&geometry_bytes, tire, hash("REAR_BRAKE"))?.unwrap_or(front_brake_marker);
    let mut registry = BTreeMap::new();
    let mut report = String::from("BMW M3 GTR standalone Rust asset assembly\nSource coordinates X-forward/Y-left/Z-up -> viewer [X,Z,-Y]. Original body vertices are already in vehicle space; uninterpreted header matrices are not applied.\nLOD selection: named _A; no native LOD behavior claimed. BASE duplicates six separately selected window solids. DAMAGE0, DECAL, DRIVER explicitly excluded.\nRendering policy: race PSRTEST original design/mask through an explicit viewer diffuse compositor, road silver paint; simplified glass and lighting, no original shader equivalence.\n\n");
    writeln!(report, "Game root: {}\nCar variant: {car_name}\nNative wheel vectors (source coordinates) {:?}; attribute layout offset 0x{:x}. Pose includes native 0x737ad0 FRONT_TIRE_OFFSET/REAR_TIRE_OFFSET z correction {:?}; left wheel rotated 180 degrees around source Z. This static pose is not suspension reconstruction. Brake marker offsets front={front_brake_marker:?}, rear={rear_brake_marker:?}.", root.display(), wheel_data.vectors,wheel_data.layout_offset,wheel_data.ride_heights)?;
    for entry in texture::parse(&texture_bytes, texture::Limits::default())? {
        let texture::Content::Decoded(t) = entry.content else {
            return Err(format!(
                "unsupported BMW texture compression at key {:08X}",
                entry.key
            )
            .into());
        };
        let rgba = dxt::decode(t.format, t.width, t.height, &t.pixels)?;
        register(
            &mut registry,
            entry.key,
            AssetTexture {
                name: t.name,
                source: format!("{car_name}/TEXTURES.BIN"),
                pixels: Texture {
                    width: u32::from(t.width),
                    height: u32::from(t.height),
                    rgba: rgba.into(),
                },
            },
        )?;
    }
    let car_texture_count = registry.len();
    for t in plain_tpk::parse(&global_bytes, texture::Limits::default())? {
        register(
            &mut registry,
            t.key,
            AssetTexture {
                name: t.name,
                source: "GLOBAL/GLOBALB.BUN".into(),
                pixels: Texture {
                    width: u32::from(t.width),
                    height: u32::from(t.height),
                    rgba: t.rgba.into(),
                },
            },
        )?;
    }
    if car_name == "BMWM3GTRE46" {
        let skin = hero_skin(&car)?;
        writeln!(report, "Hero livery: {}", skin.source)?;
        register(&mut registry, hash("BMWM3GTRE46_SKIN1"), skin)?;
    }
    writeln!(report,"Texture registry: {car_texture_count} original BMW textures; {} total unique keys including global pack.",registry.len())?;
    let mut meshes = Vec::new();
    let mut selected = 0usize;
    let mut used_keys = BTreeSet::new();
    let mut missing = BTreeSet::new();
    let mut source_vertices = 0usize;
    for solid in &solids {
        if !solid.name.ends_with("_A")
            || ["BASE", "DAMAGE0", "DECAL", "DRIVER"]
                .iter()
                .any(|s| solid.name.contains(s))
        {
            continue;
        }
        let decoded = mesh::decode_format4(solid)?;
        selected += 1;
        source_vertices += decoded.vertices.len();
        for (draw_number, draw) in decoded.draws.iter().enumerate() {
            let key = *solid
                .texture_keys
                .get(draw.texture_slot)
                .ok_or("draw texture slot outside solid key table")?;
            let binding = match bind(car_name, key, draw.name, &registry) {
                Ok(b) => b,
                Err(e) => {
                    missing.insert(e.to_string());
                    continue;
                }
            };
            used_keys.insert(key);
            let source_indices =
                &decoded.indices[draw.index_start..draw.index_start + draw.index_count];
            // Compact each actual draw's referenced vertices. This avoids basing
            // transparent sorting/camera framing on unrelated vertices in its solid.
            let mut remap = BTreeMap::new();
            let mut vertices = Vec::new();
            let mut indices = Vec::with_capacity(source_indices.len());
            for &source_index in source_indices {
                let next_index = vertices.len() as u32;
                let target = *remap.entry(source_index).or_insert_with(|| {
                    let v = decoded.vertices[usize::from(source_index)];
                    vertices.push(Vertex {
                        position: to_viewer(v.position),
                        normal: to_viewer(v.normal),
                        uv: v.uv,
                        color: [1.0; 4],
                    });
                    next_index
                });
                indices.push(target);
            }
            writeln!(
                report,
                "{} draw {draw_number} {}: triangles={} slot={} sourcekey={key:08X}; {}",
                solid.name,
                draw.name,
                draw.index_count / 3,
                draw.texture_slot,
                binding.description
            )?;
            let placements = placements(
                solid.name,
                &wheel_data.vectors,
                front_brake_marker,
                rear_brake_marker,
            );
            for (instance, (anchor, left, brake)) in placements.into_iter().enumerate() {
                let placed_vertices = vertices
                    .iter()
                    .map(|v| {
                        // Undo viewer conversion, apply source-space wheel attachment,
                        // then return to Y-up viewer coordinates.
                        let mut p = [v.position[0], -v.position[2], v.position[1]];
                        let mut n = [v.normal[0], -v.normal[2], v.normal[1]];
                        for axis in 0..3 {
                            p[axis] += brake[axis];
                        }
                        if left {
                            p[0] = -p[0];
                            p[1] = -p[1];
                            n[0] = -n[0];
                            n[1] = -n[1];
                        }
                        for axis in 0..3 {
                            p[axis] += anchor[axis];
                        }
                        Vertex {
                            position: to_viewer(p),
                            normal: to_viewer(n),
                            uv: v.uv,
                            color: v.color,
                        }
                    })
                    .collect();
                meshes.push(Mesh {
                    environment: None,
                    name: format!("{}::{}::{draw_number}::{instance}", solid.name, draw.name),
                    vertices: placed_vertices,
                    indices: indices.clone(),
                    texture: binding.texture.clone(),
                    tint: binding.tint,
                    transparent: binding.transparent,
                });
            }
        }
    }
    if !missing.is_empty() {
        return Err(format!(
            "Unresolved material bindings (no silent fallback):\n{}",
            missing.into_iter().collect::<Vec<_>>().join("\n")
        )
        .into());
    }
    if meshes.is_empty() {
        return Err("BMW scene has no selected draws".into());
    }
    writeln!(report,"\nSelected {selected}/{} solids, {source_vertices} source vertices, {} draw meshes, {} triangles, {} material keys. All selected index ranges and texture slots bounds-checked.\nWheel anchors and brake markers are original assets; the static pose and renderer policies require visual validation.",solids.len(),meshes.len(),meshes.iter().map(|m|m.indices.len()/3).sum::<usize>(),used_keys.len())?;
    Ok((Scene { meshes }, report))
}
