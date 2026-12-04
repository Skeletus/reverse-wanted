//! Read-only access to the PC track bundle's global road-network tables.
use crate::{chunk::Chunks, u32le, Error, Result};

const RESOURCE_CHUNK: u32 = 0x0003_b800;
const EVENT_BARRIERS: u32 = 0x0003_414d;
const DESCRIPTOR_SIZE: usize = 16;

#[derive(Debug)]
pub struct Node {
    /// Native physics coordinates, in the same order as collision geometry.
    pub position: [f32; 3],
    pub incident_segments: Vec<u16>,
    pub lane_profile: Option<u16>,
}

#[derive(Debug)]
pub struct Segment {
    pub endpoints: [u16; 2],
    pub stored_length: u16,
    pub road: Option<u16>,
    pub flags: [u8; 2],
    /// The packed shape fields at the end of the native segment record.
    pub shape: [u8; 10],
}

#[derive(Debug)]
pub struct LaneProfile {
    pub split: usize,
    pub entries: Vec<u32>,
}

#[derive(Debug)]
pub struct Road {
    pub bytes: [u8; 8],
}

#[derive(Debug)]
pub struct AuthoredBarrier {
    pub group: u32,
    pub endpoints: [[f32; 2]; 2],
}

#[derive(Debug)]
pub struct RoadNetwork {
    pub nodes: Vec<Node>,
    pub segments: Vec<Segment>,
    pub lane_profiles: Vec<LaneProfile>,
    pub roads: Vec<Road>,
    pub event_barriers: Vec<AuthoredBarrier>,
}

pub fn parse(track: &[u8]) -> Result<RoadNetwork> {
    let mut resource = None;
    let mut event_barriers = Vec::new();
    for chunk in Chunks::new(track) {
        let chunk = chunk?;
        if chunk.id == RESOURCE_CHUNK && resource.replace(chunk).is_some() {
            return Err(Error("duplicate track resource directory"));
        }
        if chunk.id == EVENT_BARRIERS {
            let entries = chunk.payload.chunks_exact(24);
            if !entries.remainder().is_empty() {
                return Err(Error("truncated authored road barrier"));
            }
            for row in entries {
                let point = |offset| -> Result<[f32; 2]> {
                    Ok([
                        f32::from_bits(u32le(row, offset)?),
                        f32::from_bits(u32le(row, offset + 4)?),
                    ])
                };
                let endpoints = [point(0)?, point(8)?];
                if !endpoints.iter().flatten().all(|v| v.is_finite()) {
                    return Err(Error("invalid authored road barrier"));
                }
                event_barriers.push(AuthoredBarrier {
                    group: u32le(row, 20)?,
                    endpoints,
                });
            }
        }
    }
    let resource = resource.ok_or(Error("missing track resource directory"))?;
    let bytes = resource.payload;
    let directory_start =
        (DESCRIPTOR_SIZE - (resource.offset + 8) % DESCRIPTOR_SIZE) % DESCRIPTOR_SIZE;
    let mut directory_end = bytes.len();
    let mut group = false;
    let mut header = None;
    let mut nodes = None;
    let mut segments = None;
    let mut profiles = None;
    let mut roads = None;
    let mut at = directory_start;
    while at + DESCRIPTOR_SIZE <= directory_end {
        let key = u32le(bytes, at)?;
        let flags_size = u32le(bytes, at + 4)?;
        if key == u32::from_be_bytes(*b"RNgp") {
            group = true;
        }
        if flags_size & 0xff == 2 {
            let size = (flags_size >> 8) as usize;
            let count = u32le(bytes, at + 8)? as usize;
            let start = at
                .checked_add(u32le(bytes, at + 12)? as usize)
                .ok_or(Error("track resource offset overflow"))?;
            let end = start
                .checked_add(size)
                .ok_or(Error("track resource end overflow"))?;
            if start < at + DESCRIPTOR_SIZE {
                return Err(Error("track resource overlaps its descriptor"));
            }
            let table = bytes
                .get(start..end)
                .ok_or(Error("track resource outside chunk"))?;
            directory_end = directory_end.min(start);
            let slot = match key.to_be_bytes() {
                [b'R', b'N', b'h', b'd'] => Some(&mut header),
                [b'R', b'N', b'n', b'd'] => Some(&mut nodes),
                [b'R', b'N', b's', b'g'] => Some(&mut segments),
                [b'R', b'N', b'p', b'f'] => Some(&mut profiles),
                [b'R', b'N', b'r', b'd'] => Some(&mut roads),
                _ => None,
            };
            if slot.is_some_and(|slot| slot.replace((table, count)).is_some()) {
                return Err(Error("duplicate road-network table"));
            }
        }
        at += DESCRIPTOR_SIZE;
    }
    if !group {
        return Err(Error("missing road-network resource group"));
    }
    let (header, header_count) = header.ok_or(Error("missing RNhd table"))?;
    let (nodes, node_count) = nodes.ok_or(Error("missing RNnd table"))?;
    let (segments, segment_count) = segments.ok_or(Error("missing RNsg table"))?;
    let (profiles, profile_count) = profiles.ok_or(Error("missing RNpf table"))?;
    let (roads, road_count) = roads.ok_or(Error("missing RNrd table"))?;
    if header.len() < 10
        || header_count != 1
        || usize::from(word(header, 0)) != profile_count
        || usize::from(word(header, 2)) != node_count
        || usize::from(word(header, 4)) != segment_count
        || usize::from(word(header, 8)) != road_count
        || nodes.len() != node_count * 32
        || segments.len() != segment_count * 22
        || profiles.len() != profile_count * 64
        || roads.len() != road_count * 8
    {
        return Err(Error("inconsistent road-network table counts"));
    }
    let nodes = nodes
        .chunks_exact(32)
        .map(|row| {
            let position = [
                f32::from_bits(u32le(row, 0)?),
                f32::from_bits(u32le(row, 4)?),
                f32::from_bits(u32le(row, 8)?),
            ];
            let degree = usize::from(row[16]);
            if !position.iter().all(|v| v.is_finite()) || degree > 7 {
                return Err(Error("invalid road-network node"));
            }
            let lane_profile = table_index(word(row, 14), profile_count)?;
            Ok(Node {
                position,
                incident_segments: (0..degree).map(|i| word(row, 18 + 2 * i)).collect(),
                lane_profile,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let segments = segments
        .chunks_exact(22)
        .map(|row| {
            Ok(Segment {
                endpoints: [word(row, 0), word(row, 2)],
                stored_length: word(row, 4),
                road: table_index(word(row, 6), road_count)?,
                flags: [row[10], row[11]],
                shape: row[12..22].try_into().unwrap(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let lane_profiles = profiles
        .chunks_exact(64)
        .map(|row| {
            let count = usize::from(row[0]);
            let split = usize::from(row[1]);
            if count > 15 || split > count {
                return Err(Error("invalid road-network lane profile"));
            }
            let entries = (0..count)
                .map(|i| u32le(row, 4 + 4 * i))
                .collect::<Result<Vec<_>>>()?;
            Ok(LaneProfile { split, entries })
        })
        .collect::<Result<Vec<_>>>()?;
    let roads = roads
        .chunks_exact(8)
        .map(|row| Road {
            bytes: row.try_into().unwrap(),
        })
        .collect();
    for (index, node) in nodes.iter().enumerate() {
        for &id in &node.incident_segments {
            if !segments
                .get(usize::from(id))
                .is_some_and(|segment| segment.endpoints.contains(&(index as u16)))
            {
                return Err(Error("nonincident segment in road-network node"));
            }
        }
    }
    for (id, segment) in segments.iter().enumerate() {
        for &index in &segment.endpoints {
            if !nodes
                .get(usize::from(index))
                .is_some_and(|node| node.incident_segments.contains(&(id as u16)))
            {
                return Err(Error("missing road-network endpoint incidence"));
            }
        }
    }
    Ok(RoadNetwork {
        nodes,
        segments,
        lane_profiles,
        roads,
        event_barriers,
    })
}

fn table_index(id: u16, count: usize) -> Result<Option<u16>> {
    match id {
        u16::MAX => Ok(None),
        id if usize::from(id) < count => Ok(Some(id)),
        _ => Err(Error("road-network table reference outside table")),
    }
}
fn word(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires original installed NFS_MW_ROOT assets"]
    fn installed_track_road_directory() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let bytes = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let graph = parse(&bytes).unwrap();
        assert_eq!((graph.nodes.len(), graph.segments.len()), (4385, 6538));
        assert!(parse(&bytes[..bytes.len() - 1]).is_err());
    }
}
