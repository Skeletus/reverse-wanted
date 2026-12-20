//! Original barrel fragment solids; missing native marker bindings make no scene.
use crate::destruction::BarrelResources;
use nfsmw_formats::{scenery, world_mesh};
use nfsmw_render::Scene;
use nfsmw_formats::pack::Reader as File;
use std::{
    error::Error,
    io::{Read, Seek, SeekFrom},
    path::Path,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub fn load(root: &Path, resources: &BarrelResources) -> Result<Vec<Scene>> {
    let keys: Vec<_> = resources
        .fragments
        .iter()
        .map(|f| f.resource.solid_key)
        .collect();
    load_solids(root, &keys)
}

/// Search the stream directory once for a session's requested debris and decode
/// each owning sector's textures together, preserving original action order.
pub fn load_solids(root: &Path, keys: &[u32]) -> Result<Vec<Scene>> {
    use std::collections::{BTreeMap, BTreeSet};
    let wanted: BTreeSet<_> = keys.iter().copied().collect();
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
    let mut file = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
    let directory = scenery::directory(&track, file.logical_len() as usize)?;
    let mut owners = std::collections::BTreeMap::new();
    // Inspect framed mesh chunks only, never whole texture carriers or a byte
    // signature search. At most one bounded chunk is resident during lookup.
    for section in &directory {
        let mut at = section.stream_offset;
        let end = at
            .checked_add(section.stream_bytes)
            .ok_or("barrel section overflow")?;
        while at < end {
            file.seek(SeekFrom::Start(at as u64))?;
            let mut h = [0; 8];
            file.read_exact(&mut h)?;
            let id = u32::from_le_bytes(h[..4].try_into()?);
            let size = (u32::from_le_bytes(h[4..].try_into()?) as usize)
                .checked_add(8)
                .ok_or("barrel chunk overflow")?;
            if at.checked_add(size).ok_or("barrel chunk overflow")? > end {
                return Err("barrel chunk outside section".into());
            }
            if id == 0x8013_4000 {
                if size > 64 * 1024 * 1024 {
                    return Err("barrel mesh region exceeds cap".into());
                }
                let mut bytes = vec![0; size];
                bytes[..8].copy_from_slice(&h);
                file.read_exact(&mut bytes[8..])?;
                let solids = world_mesh::parse(&bytes, at)?;
                for solid in solids.iter().filter(|solid| wanted.contains(&solid.key)) {
                    owners.entry(solid.key).or_insert(section);
                }
                if owners.len() == wanted.len() {
                    let mut groups = BTreeMap::<u32, Vec<u32>>::new();
                    for (&key, owner) in &owners {
                        groups.entry(owner.id).or_default().push(key);
                    }
                    let mut decoded = BTreeMap::new();
                    let mut textures = crate::destruction_visuals::FragmentTextureIndex::default();
                    for group in groups.into_values() {
                        let scenes = crate::destruction_visuals::load_keys_with_index(
                            root,
                            owners[&group[0]],
                            &group,
                            &mut textures,
                        )?;
                        decoded.extend(group.into_iter().zip(scenes));
                    }
                    let mut remaining = BTreeMap::<u32, usize>::new();
                    for key in keys {
                        *remaining.entry(*key).or_default() += 1;
                    }
                    let mut scenes = Vec::with_capacity(keys.len());
                    for key in keys {
                        let count = remaining.get_mut(key).unwrap();
                        *count -= 1;
                        scenes.push(if *count == 0 {
                            decoded.remove(key).ok_or("missing decoded debris")?
                        } else {
                            decoded[key].clone()
                        });
                    }
                    return Ok(scenes);
                }
            }
            at += size;
        }
    }
    Err("original barrel fragment mesh owner unresolved".into())
}
