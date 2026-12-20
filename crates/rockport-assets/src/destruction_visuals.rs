//! Original storefront fragment meshes and textures, preloaded independently of
//! the source object's streamed draw. Vertices stay in parent model coordinates
//! converted to renderer [x,z,-y]; no child translation is applied here.
//!
//! Rendering uses the existing world primary-texture/vertex-RGB and exposure
//! policy. This is not a reconstruction of the native glass multipass shader.
use crate::destruction::StorefrontResources;
use nfsmw_formats::{chunk, plain_tpk, scenery, texture::Limits, world_mesh};
use nfsmw_render::{Mesh, Scene, Texture, Vertex};
use nfsmw_formats::pack::Reader as File;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    io::{Read, Seek, SeekFrom},
    path::Path,
    sync::Arc,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn read_region(file: &mut File, offset: usize, length: usize) -> Result<Vec<u8>> {
    if length > 64 * 1024 * 1024 {
        return Err("fragment resource region exceeds cap".into());
    }
    file.seek(SeekFrom::Start(offset as u64))?;
    let mut bytes = vec![0; length];
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}
fn add_textures(
    bytes: &[u8],
    base: usize,
    needed: &BTreeSet<u32>,
    out: &mut BTreeMap<u32, Texture>,
) -> Result<()> {
    let missing: Vec<_> = needed
        .iter()
        .filter(|k| !out.contains_key(k))
        .copied()
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    for t in plain_tpk::parse_selected_at(bytes, base, Some(&missing), Limits::default())? {
        if needed.contains(&t.key) {
            out.entry(t.key).or_insert(Texture {
                width: t.width as u32,
                height: t.height as u32,
                rgba: t.rgba.into(),
            });
        }
    }
    Ok(())
}
/// Shared roadside material from the leading plain TPK in GLOBAL/InGameA.bun.
pub(crate) const GRAY_MID_A: u32 = 0x8c58_916b;

pub(crate) fn gray_mid_a(root: &Path) -> Result<Texture> {
    let mut file = File::open(root.join("GLOBAL/InGameA.bun"))?;
    let header = read_region(&mut file, 0, 8)?;
    if header[..4] != 0xb3300000u32.to_le_bytes() {
        return Err("missing InGameA material pack".into());
    }
    let pack_size = u32::from_le_bytes(header[4..].try_into()?) as usize;
    let pack = read_region(
        &mut file,
        0,
        pack_size.checked_add(8).ok_or("material pack overflow")?,
    )?;
    let materials = plain_tpk::parse_selected_at(&pack, 0, Some(&[GRAY_MID_A]), Limits::default())?;
    let [material] =
        <[_; 1]>::try_from(materials).map_err(|_| "missing or ambiguous GRAY_MID_A")?;
    if material.name != "GRAY_MID_A" || (material.width, material.height) != (128, 128) {
        return Err("unexpected GRAY_MID_A descriptor".into());
    }
    Ok(Texture {
        width: 128,
        height: 128,
        rgba: material.rgba.into(),
    })
}

// Only pack metadata lives for the duration of one multi-owner preload.
#[derive(Default)]
pub(crate) struct FragmentTextureIndex {
    sections: BTreeMap<usize, Vec<FragmentPack>>,
}
struct FragmentPack {
    offset: usize,
    bytes: usize,
    keys: BTreeSet<u32>,
}
fn index_section(file: &mut File, section: &scenery::Section) -> Result<Vec<FragmentPack>> {
    let mut packs = Vec::new();
    let mut at = section.stream_offset;
    let end = at
        .checked_add(section.stream_bytes)
        .ok_or("fragment texture region overflow")?;
    while at < end {
        let header = read_region(file, at, 8)?;
        let tag = u32::from_le_bytes(header[..4].try_into()?);
        let length = (u32::from_le_bytes(header[4..].try_into()?) as usize)
            .checked_add(8)
            .ok_or("fragment texture chunk overflow")?;
        if at
            .checked_add(length)
            .ok_or("fragment texture offset overflow")?
            > end
        {
            return Err("fragment texture chunk outside section".into());
        }
        if tag == 0xb3300000 {
            let bytes = read_region(file, at, length)?;
            // Same original key-index framing used by SectorLoader's resource
            // index. Unrelated pixel data is never decoded to locate a key.
            let mut keys = BTreeSet::new();
            chunk::walk(&bytes, 16, 100_000, |c, _| {
                if c.id == 0x33310002 {
                    if !c.payload.len().is_multiple_of(8) {
                        return Err(nfsmw_formats::Error("invalid fragment texture key index"));
                    }
                    for row in c.payload.chunks_exact(8) {
                        let key = u32::from_le_bytes(
                            row[..4]
                                .try_into()
                                .map_err(|_| nfsmw_formats::Error("texture key width"))?,
                        );
                        keys.insert(key);
                    }
                }
                Ok(())
            })?;
            packs.push(FragmentPack {
                offset: at,
                bytes: length,
                keys,
            });
        }
        at += length;
    }
    Ok(packs)
}

impl FragmentTextureIndex {
    fn add_section(
        &mut self,
        file: &mut File,
        section: &scenery::Section,
        needed: &BTreeSet<u32>,
        out: &mut BTreeMap<u32, Texture>,
    ) -> Result<()> {
        if out.len() == needed.len() {
            return Ok(());
        }
        let packs = match self.sections.entry(section.stream_offset) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(index_section(file, section)?)
            }
        };
        for pack in packs {
            if needed
                .iter()
                .any(|key| !out.contains_key(key) && pack.keys.contains(key))
            {
                let bytes = read_region(file, pack.offset, pack.bytes)?;
                add_textures(&bytes, pack.offset, needed, out)?;
            }
        }
        Ok(())
    }
}

/// Six scenes in `resources.fragments` execution order. Loading fails when an
/// original primary texture is unavailable; there is no white fallback.
pub fn load(root: &Path, resources: &StorefrontResources) -> Result<Vec<Scene>> {
    if resources.fragments.len() != 6 {
        return Err("unsupported fragment visual count".into());
    }
    let mut file = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let geometry = read_region(
        &mut file,
        resources.geometry_section.stream_offset,
        resources.geometry_section.stream_bytes,
    )?;
    resources.validate_geometry(&geometry)?;
    load_keys(
        root,
        &resources.geometry_section,
        &resources
            .fragments
            .iter()
            .map(|f| f.solid_key)
            .collect::<Vec<_>>(),
    )
}

/// Shared exact-solid texture/mesh decoder; source-owner selection stays with
/// each resource-specific adapter and no replacement geometry is generated.
pub fn breaker_fragments(
    root: &Path,
    sections: &[scenery::Section],
    wanted: &BTreeSet<u32>,
) -> Result<BTreeMap<u32, Scene>> {
    let mut file = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let mut missing = wanted.clone();
    let mut scenes = BTreeMap::new();
    let mut index = FragmentTextureIndex::default();
    for section in sections {
        if missing.is_empty() {
            break;
        }
        let data = read_region(&mut file, section.stream_offset, section.stream_bytes)?;
        let keys: Vec<_> = world_mesh::parse(&data, section.stream_offset)?
            .into_iter()
            .filter_map(|s| missing.remove(&s.key).then_some(s.key))
            .collect();
        if keys.is_empty() {
            continue;
        }
        match load_keys_with_index(root, section, &keys, &mut index) {
            Ok(loaded) => scenes.extend(keys.into_iter().zip(loaded)),
            Err(_) => {
                // A variant with a missing material must not suppress other
                // structures sharing its pack. Keep its complete parent draw.
                for key in keys {
                    match load_keys_with_index(root, section, &[key], &mut index) {
                        Ok(mut part) => {
                            scenes.insert(key, part.remove(0));
                        }
                        Err(e) => eprintln!("Breaker fragment {key:08x} unavailable: {e}"),
                    }
                }
            }
        }
    }
    if !missing.is_empty() {
        eprintln!("Unresolved breaker fragment solids: {missing:x?}");
    }
    Ok(scenes)
}

pub(crate) fn load_keys(root: &Path, owner: &scenery::Section, keys: &[u32]) -> Result<Vec<Scene>> {
    load_keys_with_index(root, owner, keys, &mut FragmentTextureIndex::default())
}
pub(crate) fn load_keys_with_index(
    root: &Path,
    owner: &scenery::Section,
    keys: &[u32],
    index: &mut FragmentTextureIndex,
) -> Result<Vec<Scene>> {
    let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
    let mut file = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let directory = scenery::directory(&track, file.logical_len() as usize)?;
    let section = directory
        .iter()
        .find(|s| s.id == owner.id)
        .ok_or("fragment geometry owner missing")?;
    if section.stream_offset != owner.stream_offset || section.stream_bytes != owner.stream_bytes {
        return Err("fragment geometry ownership changed".into());
    }
    let geometry = read_region(&mut file, section.stream_offset, section.stream_bytes)?;
    let solids = world_mesh::parse(&geometry, section.stream_offset)?;
    let mut selected = Vec::new();
    let mut needed = BTreeSet::new();
    for key in keys {
        let mut matches = solids.iter().filter(|s| s.key == *key);
        let solid = matches.next().ok_or("original fragment solid missing")?;
        if matches.next().is_some() {
            return Err("ambiguous fragment solid".into());
        }
        let decoded = world_mesh::decode(solid)?;
        for draw in &decoded.draws {
            needed.insert(solid.texture_keys[draw.texture_slots[0] as usize]);
        }
        selected.push((solid, decoded));
    }
    let mut textures = BTreeMap::new();
    // Match existing world resource priorities: shared streaming textures, the
    // owner region, GLOBALB, then cross-sector key-index dependencies.
    if let Some(shared) = directory.iter().find(|s| s.id == 2500) {
        index.add_section(&mut file, shared, &needed, &mut textures)?;
    }
    index.add_section(&mut file, section, &needed, &mut textures)?;
    if textures.len() < needed.len() {
        add_textures(
            &std::fs::read(root.join("GLOBAL/GLOBALB.BUN"))?,
            0,
            &needed,
            &mut textures,
        )?;
    }
    if needed.contains(&GRAY_MID_A) && !textures.contains_key(&GRAY_MID_A) {
        textures.insert(GRAY_MID_A, gray_mid_a(root)?);
    }
    for section in &directory {
        if textures.len() == needed.len() {
            break;
        }
        index.add_section(&mut file, section, &needed, &mut textures)?;
    }
    let missing: Vec<_> = needed
        .iter()
        .filter(|key| !textures.contains_key(key))
        .collect();
    if !missing.is_empty() {
        return Err(format!("original fragment primary textures unresolved: {missing:x?}").into());
    }
    let mut scenes = Vec::new();
    for (solid, decoded) in selected {
        let mut meshes = Vec::new();
        for draw in &decoded.draws {
            let stream = &decoded.streams[draw.stream];
            let key = solid.texture_keys[draw.texture_slots[0] as usize];
            let mut texture = textures[&key].clone();
            if matches!(stream.format, 1 | 3 | 5) {
                for pixel in Arc::make_mut(&mut texture.rgba).chunks_exact_mut(4) {
                    pixel[3] = 255;
                }
            }
            let vertices = stream
                .vertices
                .iter()
                .map(|v| {
                    let [x, y, z] = v.position;
                    let [nx, ny, nz] = v.normal;
                    let c = v.color_argb;
                    Vertex {
                        position: [x, z, -y],
                        normal: glam::Vec3::new(nx, nz, -ny).normalize_or_zero().to_array(),
                        uv: v.uv,
                        color: [
                            ((c >> 16) & 255) as f32 / 255.,
                            ((c >> 8) & 255) as f32 / 255.,
                            (c & 255) as f32 / 255.,
                            1.,
                        ],
                    }
                })
                .collect();
            meshes.push(Mesh {
                environment: None,
                name: format!(
                    "m63-fragment:{:08x}:{}:{}",
                    solid.key, solid.name, draw.name
                ),
                vertices,
                indices: draw.indices.iter().map(|i| *i as u32).collect(),
                texture,
                tint: [2., 2., 2., 1.],
                transparent: false,
            });
        }
        if meshes.is_empty() {
            return Err("original fragment has no render draws".into());
        }
        scenes.push(Scene { meshes });
    }
    Ok(scenes)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires installed original game and NFS_MW_ROOT"]
    fn original_six_fragment_scenes_use_real_textures_and_parent_model_coordinates() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let resources = StorefrontResources::from_sources(
            &std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap(),
            &std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap(),
        )
        .unwrap();
        let scenes = load(&root, &resources).unwrap();
        assert_eq!(scenes.len(), 6);
        for (scene, fragment) in scenes.iter().zip(&resources.fragments) {
            assert_eq!(scene.meshes.len(), 1);
            for mesh in &scene.meshes {
                assert!(mesh.name.contains(&format!("{:08x}", fragment.solid_key)));
                assert!(!mesh.vertices.is_empty() && !mesh.indices.is_empty());
                assert!(mesh.texture.width > 1 && mesh.texture.height > 1);
                assert_eq!(
                    mesh.texture.rgba.len(),
                    mesh.texture.width as usize * mesh.texture.height as usize * 4
                );
                assert!(mesh.texture.rgba.windows(2).any(|p| p[0] != p[1]));
                for v in &mesh.vertices {
                    assert!(v
                        .position
                        .iter()
                        .chain(&v.normal)
                        .chain(&v.uv)
                        .all(|v| v.is_finite()));
                    assert!(v.position.iter().all(|v| v.abs() < 10.));
                    // Original sheet plane -modelY becomes +rendererZ. Child
                    // translation has deliberately not been added a second time.
                    assert!((v.position[2] - 0.03149414).abs() < 0.00001);
                }
            }
        }
        let first = &scenes[0].meshes[0].texture;
        assert!(scenes
            .iter()
            .all(|s| s.meshes[0].texture.rgba.as_ref() == first.rgba.as_ref()));
    }
}
