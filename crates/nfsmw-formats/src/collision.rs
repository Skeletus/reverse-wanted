//! Original CARP collision triangle strips (M6.1).
//! Native evidence: 7639b0/763960 (resources), 762530/762640 (vertices),
//! 7632b0/763b40 (inverse instance transform). M6.2: 7844f0/772da0 prove
//! the formerly unsupported second model region contains finite wall rectangles.
use crate::{chunk::Chunks, u32le, Error, Result};

#[derive(Debug, Clone)]
pub struct Triangle {
    /// Native physical world coordinates: viewer conversion is [z,y,x].
    pub vertices: [[f32; 3]; 3],
    pub material_key: u32,
    pub flags: u8,
    pub strip_flags: u16,
    pub instance_flags: u32,
    /// Native instance +0x18 activation group; zero is unconditional. Nonzero
    /// groups require the original runtime enable table (783b80), not a mesh-name guess.
    pub activation_group: u16,
    pub instance_index: usize,
    pub model_id: u16,
}
#[derive(Debug, Clone, Default)]
pub struct CollisionGeometry {
    pub triangles: Vec<Triangle>,
    pub walls: Vec<Wall>,
    pub instances: usize,
    pub unsupported_convex_records: usize,
}
#[derive(Debug, Clone)]
pub struct Wall {
    /// Native physical world coordinates, ordered around the finite rectangle.
    /// 7844f0 transforms only the two stored endpoints; 772da0 builds a vertical
    /// world rectangle from those endpoints, including for tilted instances.
    pub vertices: [[f32; 3]; 4],
    pub material_key: u32,
    pub flags: u8,
    pub instance_flags: u32,
    pub activation_group: u16,
    pub instance_index: usize,
    pub model_id: u16,
    pub wall_index: usize,
    /// Authored reciprocal XZ segment length at wall+0x1c.
    pub reciprocal_length: f32,
}
fn u16le(d: &[u8], o: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(
        d.get(o..o + 2)
            .ok_or(Error("truncated collision u16"))?
            .try_into()
            .unwrap(),
    ))
}
fn vec3(d: &[u8], o: usize) -> Result<[f32; 3]> {
    let v = [
        f32::from_bits(u32le(d, o)?),
        f32::from_bits(u32le(d, o + 4)?),
        f32::from_bits(u32le(d, o + 8)?),
    ];
    if !v.iter().all(|x| x.is_finite()) {
        return Err(Error("nonfinite collision vector"));
    }
    Ok(v)
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn payload(d: &[u8], e: usize) -> Result<&[u8]> {
    let flags = u32le(d, e + 4)?;
    if flags & 2 == 0 {
        return Err(Error("absolute runtime collision pointer in disk asset"));
    }
    let start = e
        .checked_add(u32le(d, e + 12)? as usize)
        .ok_or(Error("collision offset overflow"))?;
    let size = (flags >> 8) as usize;
    d.get(
        start
            ..start
                .checked_add(size)
                .ok_or(Error("collision length overflow"))?,
    )
    .ok_or(Error("collision payload outside CARP"))
}
/// Decode original sector 0x3b801 CARP records from a bounded stream section.
/// `file_offset` preserves absolute chunk alignment. Missing collision chunks
/// return empty geometry; malformed or unsupported pointer encodings error.
pub fn parse_sector(bytes: &[u8], file_offset: usize) -> Result<CollisionGeometry> {
    let mut out = CollisionGeometry::default();
    for chunk in Chunks::new(bytes) {
        let chunk = chunk?;
        if chunk.id != 0x3b801 {
            continue;
        }
        let abs = file_offset
            .checked_add(chunk.offset + 8)
            .ok_or(Error("collision alignment overflow"))?;
        let pad = (16 - abs % 16) % 16;
        // Streamed wrapper contains length and section before the aligned CARP.
        let mut start = pad;
        if u32le(chunk.payload, start)? != 0x43415250 {
            start += 16;
        }
        let d = chunk
            .payload
            .get(start..)
            .ok_or(Error("missing collision CARP"))?;
        if u32le(d, 0)? != 0x43415250 {
            return Err(Error("missing collision CARP magic"));
        }
        let root_flags = u32le(d, 4)?;
        if root_flags & 2 == 0 {
            return Err(Error("unsupported CARP root pointer"));
        }
        let nodes = (u32le(d, 12)? as usize)
            .checked_mul(16)
            .ok_or(Error("CARP node overflow"))?;
        let node_count = (root_flags >> 5) as usize;
        for n in 0..node_count {
            let group = nodes + n * 16;
            if u32le(d, group)? != 0x41727469 {
                continue;
            }
            if u32le(d, group + 4)? & 2 == 0 {
                return Err(Error("unsupported collision group pointer"));
            }
            let first = group
                .checked_add(
                    (u32le(d, group + 12)? as usize)
                        .checked_mul(16)
                        .ok_or(Error("CARP entry overflow"))?,
                )
                .ok_or(Error("CARP entry overflow"))?;
            let count = u32le(d, group + 8)? as usize;
            if count > d.len() / 16 {
                return Err(Error("CARP entry count outside asset"));
            }
            let mut models = std::collections::BTreeMap::new();
            let mut instances = None;
            for i in 0..count {
                let e = first + i * 16;
                let key = u32le(d, e)?;
                if key & 0xffff0000 == 0x63610000 {
                    models.insert(key as u16, payload(d, e)?);
                }
                if key == 0x63690000 {
                    instances = Some((payload(d, e)?, u32le(d, e + 8)? as usize));
                }
            }
            if let Some((instances, count)) = instances {
                if count > instances.len() / 64 {
                    return Err(Error("collision instances truncated"));
                }
                for i in 0..count {
                    let inst = &instances[i * 64..i * 64 + 64];
                    let id = u16le(inst, 26)?;
                    let model = models
                        .get(&id)
                        .ok_or(Error("collision instance model absent"))?;
                    let flags = u32le(inst, 16)?;
                    let r0 = vec3(inst, 0)?;
                    let r2 = vec3(inst, 32)?;
                    let r1 = if flags & 0x30000 == 0 {
                        [0., 1., 0.]
                    } else {
                        cross(r2, r0)
                    };
                    let translation = vec3(inst, 48)?;
                    let c0 = cross(r1, r2);
                    let c1 = cross(r2, r0);
                    let c2 = cross(r0, r1);
                    let det = dot(r0, c0);
                    if !det.is_finite() || det.abs() < 1e-8 {
                        return Err(Error("singular collision instance"));
                    }
                    let transform = |p: [f32; 3]| {
                        let q = [
                            p[0] - translation[0],
                            p[1] - translation[1],
                            p[2] - translation[2],
                        ];
                        [dot(q, c0) / det, dot(q, c1) / det, dot(q, c2) / det]
                    };
                    let strips = u16le(model, 0)? as usize;
                    let strip_bytes = u16le(model, 2)? as usize;
                    let convex = u16le(model, 4)? as usize;
                    let convex_bytes = u16le(model, 6)? as usize;
                    let material_count =
                        *model.get(9).ok_or(Error("collision header truncated"))? as usize;
                    let material_start = 16 + strip_bytes + convex_bytes;
                    if strips > strip_bytes / 16
                        || material_start + material_count * 4 > model.len()
                    {
                        return Err(Error("collision model table outside payload"));
                    }
                    if convex.checked_mul(32).is_none_or(|n| n > convex_bytes) {
                        return Err(Error("collision wall records outside region"));
                    }
                    for w in 0..convex {
                        let record = 16 + strip_bytes + w * 32;
                        let a = transform(vec3(model, record)?);
                        let b = transform(vec3(model, record + 16)?);
                        let material = model[record + 12] as usize;
                        if material >= material_count {
                            return Err(Error("collision wall material outside table"));
                        }
                        let reciprocal_length = f32::from_bits(u32le(model, record + 28)?);
                        if !reciprocal_length.is_finite() || reciprocal_length < 0. {
                            return Err(Error("invalid collision wall reciprocal length"));
                        }
                        out.walls.push(Wall {
                            vertices: [a, [b[0], a[1], b[2]], b, [a[0], b[1], a[2]]],
                            material_key: u32le(model, material_start + material * 4)?,
                            flags: model[record + 13],
                            instance_flags: flags,
                            activation_group: u16le(inst, 24)?,
                            instance_index: out.instances,
                            model_id: id,
                            wall_index: w,
                            reciprocal_length,
                        });
                    }
                    for s in 0..strips {
                        let desc = 16 + s * 16;
                        let center = vec3(model, desc)?;
                        let vstart = 16 + u16le(model, desc + 14)? as usize;
                        let n = u16le(model, vstart + 6)? as usize;
                        let strip_flags = u16le(model, vstart + 14)?;
                        if n < 3 || vstart < 16 + strips * 16 || vstart + n * 8 > 16 + strip_bytes {
                            return Err(Error("collision strip vertices outside payload"));
                        }
                        let vertex = |j: usize| -> Result<[f32; 3]> {
                            let mut v = center;
                            for (k, component) in v.iter_mut().enumerate() {
                                *component +=
                                    (u16le(model, vstart + j * 8 + k * 2)? as i16) as f32 / 128.;
                            }
                            Ok(transform(v))
                        };
                        for j in 2..n {
                            let mat = model[vstart + j * 8 + 6] as usize;
                            let triangle_flags = model[vstart + j * 8 + 7];
                            if mat >= material_count {
                                return Err(Error("collision material index outside table"));
                            }
                            let mut v = [vertex(j - 2)?, vertex(j - 1)?, vertex(j)?];
                            if ((j - 2) & 1 != 0) ^ (strip_flags & 1 != 0) {
                                v.swap(0, 1);
                            }
                            out.triangles.push(Triangle {
                                vertices: v,
                                material_key: u32le(model, material_start + mat * 4)?,
                                flags: triangle_flags,
                                strip_flags,
                                instance_flags: flags,
                                activation_group: u16le(inst, 24)?,
                                instance_index: out.instances,
                                model_id: id,
                            });
                        }
                    }
                    out.instances += 1;
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn installed_tracks() -> std::path::PathBuf {
        std::env::var_os("NFS_MW_ROOT")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| r"D:\NFS MW\Need for Speed Most Wanted 2005".into())
            .join("TRACKS")
    }

    #[test]
    fn rejects_truncated_chunk() {
        assert!(parse_sector(&[1, 184, 3, 0, 40, 0, 0, 0], 0).is_err());
    }
    #[test]
    fn empty_section_has_no_fabricated_ground() {
        assert!(parse_sector(&[], 0).unwrap().triangles.is_empty());
    }
    #[test]
    #[ignore = "requires installed original game"]
    fn original_sector_141() {
        use std::io::{Read, Seek, SeekFrom};
        let mut f = std::fs::File::open(installed_tracks().join("STREAML2RA.BUN")).unwrap();
        f.seek(SeekFrom::Start(0x95d0800)).unwrap();
        let mut d = vec![0; 207200];
        f.read_exact(&mut d).unwrap();
        let g = parse_sector(&d, 0x95d0800).unwrap();
        assert_eq!(g.instances, 10);
        assert_eq!(g.unsupported_convex_records, 0);
        assert_eq!(g.walls.len(), 45);
        assert!(g
            .walls
            .iter()
            .flat_map(|w| w.vertices)
            .flatten()
            .all(f32::is_finite));
        assert!(!g.triangles.is_empty());
        assert!(g
            .triangles
            .iter()
            .flat_map(|t| t.vertices)
            .flatten()
            .all(f32::is_finite));
        eprintln!(
            "original collision: {} triangles, {} instances, {} wall rectangles",
            g.triangles.len(),
            g.instances,
            g.walls.len()
        );
    }
    #[test]
    #[ignore = "requires installed original game"]
    fn original_rosewood_collision_inventory() {
        use std::io::{Read, Seek, SeekFrom};
        let root = installed_tracks();
        let track = std::fs::read(root.join("L2RA.BUN")).unwrap();
        let mut f = std::fs::File::open(root.join("STREAML2RA.BUN")).unwrap();
        let directory =
            crate::scenery::directory(&track, f.metadata().unwrap().len() as usize).unwrap();
        let allow = include_str!("../../../analysis/m4/rosewood-sectors.tsv");
        let ids: Vec<u32> = allow
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
            .map(|l| l.split('\t').next().unwrap().parse().unwrap())
            .collect();
        let mut triangles = 0;
        let mut convex = 0;
        let mut populated = 0;
        let mut failures = Vec::new();
        for id in ids {
            let e = directory.iter().find(|e| e.id == id).unwrap();
            f.seek(SeekFrom::Start(e.stream_offset as u64)).unwrap();
            let mut d = vec![0; e.stream_bytes];
            f.read_exact(&mut d).unwrap();
            match parse_sector(&d, e.stream_offset) {
                Ok(g) => {
                    triangles += g.triangles.len();
                    convex += g.walls.len();
                    if g.instances > 0 {
                        populated += 1;
                    }
                }
                Err(err) => failures.push((id, err)),
            }
        }
        eprintln!("Rosewood collision: {triangles} triangles, {convex} wall rectangles, {populated} populated sectors; failures={failures:?}");
        assert!(failures.is_empty());
    }
}
