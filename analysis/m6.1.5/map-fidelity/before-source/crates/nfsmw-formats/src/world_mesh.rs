//! Streamed PC world solids. Native layout evidence: 0x5070e0, 0x6e3ee0,
//! 0x6d5c10 and declaration table 0x8f9b60 + format * 0x90.
use crate::{chunk::Chunks, geometry::Solid, mesh::Vertex, u32le, Error, Result};

fn align(bytes: &[u8], absolute: usize, alignment: usize) -> Result<&[u8]> {
    let skip = (alignment - (absolute & (alignment - 1))) & (alignment - 1);
    bytes
        .get(skip..)
        .ok_or(Error("world alignment outside chunk"))
}
/// Parse complete top-level chunks from a bounded stream region. `base` is its
/// original file offset: alignment is never recomputed relative to a slice.
pub fn parse(bytes: &[u8], base: usize) -> Result<Vec<Solid<'_>>> {
    if bytes.len() > 64 * 1024 * 1024 {
        return Err(Error("world input cap exceeded"));
    }
    let mut out = Vec::new();
    for item in Chunks::new(bytes) {
        let package = item?;
        if package.id != 0x80134000 {
            continue;
        }
        for item in Chunks::new(package.payload) {
            let solid = item?;
            if solid.id != 0x80134010 {
                continue;
            }
            if out.len() >= 8192 {
                return Err(Error("world solid cap exceeded"));
            }
            let offset = base
                .checked_add(package.offset)
                .and_then(|x| x.checked_add(8 + solid.offset))
                .ok_or(Error("world offset overflow"))?;
            let (mut header, mut mesh) = (None, None);
            let mut mesh_offset = 0;
            let mut texture_keys = Vec::new();
            for item in Chunks::new(solid.payload) {
                let c = item?;
                let absolute = offset + 16 + c.offset;
                match c.id {
                    0x00134011 if header.replace(align(c.payload, absolute, 16)?).is_some() => {
                        return Err(Error("duplicate world header"));
                    }
                    0x00134012 => {
                        if !texture_keys.is_empty() || c.payload.len() % 8 != 0 {
                            return Err(Error("invalid world texture keys"));
                        }
                        for row in c.payload.chunks_exact(8) {
                            texture_keys.push(u32le(row, 0)?);
                        }
                    }
                    0x80134100 => {
                        if mesh.replace(c.payload).is_some() {
                            return Err(Error("duplicate world mesh"));
                        }
                        mesh_offset = absolute;
                    }
                    _ => {}
                }
            }
            let header = header.ok_or(Error("missing world header"))?;
            let name = header.get(160..).ok_or(Error("short world header"))?;
            let end = name
                .iter()
                .position(|&x| x == 0)
                .ok_or(Error("unterminated world name"))?;
            let name =
                std::str::from_utf8(&name[..end]).map_err(|_| Error("invalid world name"))?;
            out.push(Solid {
                key: u32le(header, 16)?,
                name,
                offset,
                size: solid.payload.len() + 8,
                directory_lengths: [0; 2],
                unknown_directory_words: [0; 2],
                header,
                mesh_chunks: mesh.ok_or(Error("missing world mesh"))?,
                mesh_offset,
                texture_keys,
            });
        }
    }
    Ok(out)
}
#[derive(Debug)]
pub struct Stream {
    pub format: u32,
    pub vertices: Vec<Vertex>,
    /// UV1 and raw native TANGENT0 float4 bits. Some originals contain NaNs
    /// in unused tangent components; retain bits without feeding the base shader.
    pub extra: Vec<([f32; 2], [u32; 4])>,
}
#[derive(Debug)]
pub struct Draw<'a> {
    pub name: &'a str,
    pub stream: usize,
    pub indices: Vec<u16>,
    pub texture_slots: [u8; 5],
    pub flags: u32,
    pub record: &'a [u8],
}
#[derive(Debug)]
pub struct Mesh<'a> {
    pub streams: Vec<Stream>,
    pub draws: Vec<Draw<'a>>,
}
fn f(bytes: &[u8], at: usize) -> Result<f32> {
    let value = f32::from_bits(u32le(bytes, at)?);
    if !value.is_finite() {
        return Err(Error("non-finite world vertex"));
    }
    Ok(value)
}
pub fn decode<'a>(solid: &Solid<'a>) -> Result<Mesh<'a>> {
    let (mut header, mut material, mut index) = (None, None, None);
    let mut vertex = Vec::new();
    let mut names = Vec::new();
    for item in Chunks::new(solid.mesh_chunks) {
        let c = item?;
        let absolute = solid.mesh_offset + c.offset + 8;
        match c.id {
            0x134900 if header.replace(align(c.payload, absolute, 16)?).is_some() => {
                return Err(Error("duplicate world mesh header"));
            }
            0x134b02 if material.replace(align(c.payload, absolute, 16)?).is_some() => {
                return Err(Error("duplicate world materials"));
            }
            0x134b03 if index.replace(align(c.payload, absolute, 16)?).is_some() => {
                return Err(Error("duplicate world indices"));
            }
            0x134b01 => vertex.push(align(c.payload, absolute, 128)?),
            0x134c02 => {
                let end = c
                    .payload
                    .iter()
                    .position(|&x| x == 0)
                    .ok_or(Error("unterminated world material name"))?;
                names.push(
                    std::str::from_utf8(&c.payload[..end])
                        .map_err(|_| Error("invalid world material name"))?,
                );
            }
            _ => {}
        }
    }
    let h = header.ok_or(Error("missing world mesh header"))?;
    let materials = material.ok_or(Error("missing world materials"))?;
    let count = u32le(h, 16)? as usize;
    if materials.len()
        != count
            .checked_mul(104)
            .ok_or(Error("world material overflow"))?
        || names.len() != count
    {
        return Err(Error("world material count mismatch"));
    }
    let indices = index.ok_or(Error("missing world indices"))?;
    let count_indices = u32le(h, 44)? as usize;
    let bytes_indices = count_indices
        .checked_mul(2)
        .ok_or(Error("world index overflow"))?;
    if indices.len() < bytes_indices || indices.len() - bytes_indices > 3 {
        return Err(Error("world index size mismatch"));
    }
    let mut streams = Vec::new();
    let mut draws = Vec::new();
    let mut last = None;
    let mut expected_start = 0;
    for (record, name) in materials.chunks_exact(104).zip(names) {
        let format = u32le(record, 48)?;
        if last != Some(format) {
            let stride = match format {
                0 | 4 | 5 | 6 => 36,
                1 | 3 => 60,
                _ => return Err(Error("unsupported world vertex format")),
            };
            let raw = vertex
                .get(streams.len())
                .ok_or(Error("missing world vertex stream"))?;
            if raw.len() % stride != 0 {
                return Err(Error("world vertex stride mismatch"));
            }
            let mut vertices = Vec::new();
            let mut extra = Vec::new();
            for v in raw.chunks_exact(stride) {
                vertices.push(Vertex {
                    position: [f(v, 0)?, f(v, 4)?, f(v, 8)?],
                    normal: [f(v, 12)?, f(v, 16)?, f(v, 20)?],
                    color_argb: u32le(v, 24)?,
                    uv: [f(v, 28)?, f(v, 32)?],
                });
                if stride == 60 {
                    extra.push((
                        [f(v, 36)?, f(v, 40)?],
                        [u32le(v, 44)?, u32le(v, 48)?, u32le(v, 52)?, u32le(v, 56)?],
                    ));
                }
            }
            streams.push(Stream {
                format,
                vertices,
                extra,
            });
            last = Some(format);
        }
        let stream = streams.len() - 1;
        let start = u32le(record, 68)? as usize;
        let count = u32le(record, 92)? as usize;
        if start != expected_start || (u32le(record, 64)? as usize).checked_mul(3) != Some(count) {
            return Err(Error("invalid world draw partition"));
        }
        let end = start
            .checked_add(count)
            .ok_or(Error("world draw overflow"))?;
        if end > count_indices {
            return Err(Error("world draw outside index stream"));
        }
        let mut draw_indices = Vec::new();
        for pair in indices[start * 2..end * 2].chunks_exact(2) {
            let i = u16::from_le_bytes([pair[0], pair[1]]);
            if i as usize >= streams[stream].vertices.len() {
                return Err(Error("world index outside selected vertex stream"));
            }
            draw_indices.push(i);
        }
        let slots = [record[24], record[25], record[26], record[27], record[28]];
        if slots
            .iter()
            .any(|&x| x as usize >= solid.texture_keys.len())
        {
            return Err(Error("world texture slot outside table"));
        }
        draws.push(Draw {
            name,
            stream,
            indices: draw_indices,
            texture_slots: slots,
            flags: u32le(record, 56)?,
            record,
        });
        expected_start = end;
    }
    if streams.len() != vertex.len() || expected_start != count_indices {
        return Err(Error("unassigned world vertex/index data"));
    }
    Ok(Mesh { streams, draws })
}
