//! Joins the track's road closure keys to actual 3D placements. Never
//! extrude a 3414D navigation edge or infer its elevation from another road.
use crate::{props, road_network, scenery};
use std::{
    collections::{HashMap, HashSet},
    io::{BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::SystemTime,
};

pub const PLAYER: u32 = 0x54a4fc3f;
pub const TRAFFIC: u32 = 0x2483f271;
pub const LOCKED: u32 = 0x94854824;

#[derive(Debug)]
pub struct Part {
    pub key: u32,
    pub group: u16,
    pub disk: u32,
    pub scene: u32,
    pub index: usize,
    pub solid: u32,
    pub placement: scenery::Placement,
}
#[derive(Debug)]
pub struct Panel {
    pub disk: u32,
    pub index: usize,
    pub wall: crate::collision::Wall,
}
#[derive(Default)]
pub struct Catalog {
    pub parts: Vec<Part>,
    pub walls: HashMap<u16, Vec<Panel>>,
    /// Absolute heights in metres from the authored scenery bounds.
    pub spans: HashMap<u32, [f32; 2]>,
}

#[derive(PartialEq)]
struct Identity {
    root: PathBuf,
    track: (u64, SystemTime),
    stream: (u64, SystemTime),
}
fn stamp(p: &Path) -> std::io::Result<(u64, SystemTime)> {
    let m = p.metadata()?;
    Ok((m.len(), m.modified()?))
}

/// Collect scenery and CARP once per installed data revision. Collision and
/// rendering for the same group may live in different disk sections.
pub fn catalog(root: &Path) -> Result<Arc<Catalog>, String> {
    static CACHE: Mutex<Option<(Identity, Arc<Catalog>)>> = Mutex::new(None);
    let track = root.join("TRACKS/L2RA.BUN");
    let stream = root.join("TRACKS/STREAML2RA.BUN");
    let key = Identity {
        root: root.to_owned(),
        track: stamp(&track).map_err(|e| e.to_string())?,
        stream: stamp(&stream).map_err(|e| e.to_string())?,
    };
    let mut cache = CACHE.lock().map_err(|_| "barrier catalog lock")?;
    if let Some((prev, c)) = &*cache {
        if *prev == key {
            return Ok(Arc::clone(c));
        }
    }
    let result = Arc::new(read(&track, &stream).map_err(|e| format!("Race scenery: {e}"))?);
    *cache = Some((key, Arc::clone(&result)));
    Ok(result)
}

fn read(track: &Path, stream: &Path) -> Result<Catalog, Box<dyn std::error::Error>> {
    let bytes = std::fs::read(track)?;
    let keys: HashSet<_> = road_network::parse(&bytes)?
        .event_barriers
        .iter()
        .map(|b| b.group)
        .collect();
    let handles = props::parse_scenery_handles(&bytes)?;
    let membership = props::scenery_groups(&bytes, &handles)?;
    let mut file = BufReader::new(crate::pack::Reader::open(stream)?);
    let directory = scenery::directory(&bytes, file.get_ref().logical_len() as usize)?;
    let mut out = Catalog::default();
    let mut buffer = Vec::new();
    for sector in directory {
        let end = sector.stream_offset + sector.stream_bytes;
        let mut at = sector.stream_offset;
        while end - at >= 8 {
            file.seek(SeekFrom::Start(at as u64))?;
            let mut header = [0; 8];
            file.read_exact(&mut header)?;
            let size = 8 + crate::u32le(&header, 4)? as usize;
            if size > end - at {
                return Err("chunk outside track sector".into());
            }
            let base = at;
            at += size;
            let kind = crate::u32le(&header, 0)?;
            if !matches!(kind, 0x80034100 | 0x3b801) {
                continue;
            }
            if size > 64 * 1024 * 1024 {
                return Err("oversized scenery container".into());
            }
            buffer.resize(size, 0);
            buffer[..8].copy_from_slice(&header);
            file.read_exact(&mut buffer[8..])?;
            if kind == 0x3b801 {
                let geometry = crate::collision::parse_sector(&buffer, base)?;
                for (index, wall) in geometry.walls.into_iter().enumerate() {
                    if wall.activation_group != 0 {
                        out.walls
                            .entry(wall.activation_group)
                            .or_default()
                            .push(Panel {
                                disk: sector.id,
                                index,
                                wall,
                            });
                    }
                }
                continue;
            }
            for scene in scenery::parse(&buffer, base)? {
                for (index, p) in scene.placements.into_iter().enumerate() {
                    let Some(groups) = membership.get(&(scene.section_id, index)) else {
                        continue;
                    };
                    for g in groups.iter().filter(|g| keys.contains(&g.key)) {
                        let span = out
                            .spans
                            .entry(g.key)
                            .or_insert([f32::INFINITY, f32::NEG_INFINITY]);
                        span[0] = span[0].min(p.bounds_min[2]);
                        span[1] = span[1].max(p.bounds_max[2]);
                        out.parts.push(Part {
                            key: g.key,
                            group: g.id,
                            disk: sector.id,
                            scene: scene.section_id,
                            index,
                            solid: scene.models[p.model_index].keys[0],
                            placement: p.clone(),
                        });
                    }
                }
            }
        }
    }
    if out.spans.len() != keys.len() {
        return Err("unresolved race closure group in streamed scenery".into());
    }
    Ok(out)
}
