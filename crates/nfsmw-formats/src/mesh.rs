//! BMW PC format-4 vertex/index ingestion, not draw submission or scene assembly.
//! Native 0x6e3ee0 establishes alignment/record sizes; 0x6d5c10 builds the
//! declaration from 0x8f9da0 and mapping tables at 0x8fad28..0x8fad9c.
use crate::{
    chunk::{Chunk, Chunks},
    geometry::Solid,
    u32le, Error, Result,
};

#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// Original packed D3DCOLOR ARGB word. Shader interpretation remains separate.
    pub color_argb: u32,
    pub uv: [f32; 2],
}

#[derive(Debug)]
pub struct Mesh<'a> {
    pub vertices: Vec<Vertex>,
    /// Original u16 index stream. Primitive topology/draw partitioning not imposed.
    pub indices: Vec<u16>,
    /// 104-byte records, preserving unresolved fields and material/draw bindings.
    pub material_records: Vec<&'a [u8]>,
    pub index_trailing_bytes: &'a [u8],
    pub draws: Vec<Draw<'a>>,
}

#[derive(Debug)]
pub struct Draw<'a> {
    pub name: &'a str,
    pub index_start: usize,
    pub index_count: usize,
    pub texture_slot: usize,
}

fn aligned<'a>(chunk: Chunk<'a>, base: usize, alignment: usize) -> Result<&'a [u8]> {
    let start = base
        .checked_add(chunk.offset)
        .and_then(|n| n.checked_add(8))
        .ok_or(Error("mesh offset overflow"))?;
    let padding = (alignment - (start & (alignment - 1))) & (alignment - 1);
    chunk
        .payload
        .get(padding..)
        .ok_or(Error("mesh alignment outside chunk"))
}

fn float(bytes: &[u8], at: usize) -> Result<f32> {
    let value = f32::from_bits(u32le(bytes, at)?);
    if !value.is_finite() {
        return Err(Error("non-finite vertex component"));
    }
    Ok(value)
}

/// Decode only the observed single-stream, all-format-4 PC profile.
/// Unknown formats/multiple streams are rejected rather than guessed.
pub fn decode_format4<'a>(solid: &Solid<'a>) -> Result<Mesh<'a>> {
    if solid.mesh_chunks.len() > 64 * 1024 * 1024 {
        return Err(Error("mesh input cap exceeded"));
    }
    let (mut header, mut materials, mut indices, mut vertices) = (None, None, None, None);
    let mut names = Vec::new();
    for item in Chunks::new(solid.mesh_chunks) {
        let c = item?;
        if c.id == 0x00134c02 {
            let end = c
                .payload
                .iter()
                .position(|&b| b == 0)
                .ok_or(Error("unterminated material name"))?;
            names.push(
                std::str::from_utf8(&c.payload[..end])
                    .map_err(|_| Error("invalid material name"))?,
            );
        }
        let target = match c.id {
            0x00134900 => &mut header,
            0x00134b02 => &mut materials,
            0x00134b03 => &mut indices,
            0x00134b01 => &mut vertices,
            _ => continue,
        };
        if target
            .replace(aligned(
                c,
                solid.mesh_offset,
                if c.id == 0x00134b01 { 128 } else { 16 },
            )?)
            .is_some()
        {
            return Err(Error("multiple mesh chunks/vertex streams unsupported"));
        }
    }
    let header = header.ok_or(Error("missing mesh header"))?;
    let material_count = u32le(header, 0x10)? as usize;
    let index_count = u32le(header, 0x2c)? as usize;
    let material_bytes = materials.ok_or(Error("missing mesh materials"))?;
    let expected = material_count
        .checked_mul(104)
        .ok_or(Error("material size overflow"))?;
    if expected != material_bytes.len() {
        return Err(Error("material count/size mismatch"));
    }
    let material_records: Vec<_> = material_bytes.chunks_exact(104).collect();
    if material_records.is_empty() {
        return Err(Error("empty material table unsupported"));
    }
    for record in &material_records {
        if u32le(record, 0x30)? != 4 {
            return Err(Error("vertex format other than 4 unsupported"));
        }
    }
    let vertex_bytes = vertices.ok_or(Error("missing vertex stream"))?;
    if vertex_bytes.len() % 36 != 0 {
        return Err(Error("format-4 vertex stride mismatch"));
    }
    let mut vertices = Vec::new();
    vertices
        .try_reserve_exact(vertex_bytes.len() / 36)
        .map_err(|_| Error("vertex allocation failed"))?;
    for v in vertex_bytes.chunks_exact(36) {
        vertices.push(Vertex {
            position: [float(v, 0)?, float(v, 4)?, float(v, 8)?],
            normal: [float(v, 12)?, float(v, 16)?, float(v, 20)?],
            color_argb: u32le(v, 24)?,
            uv: [float(v, 28)?, float(v, 32)?],
        });
    }
    let index_bytes = indices.ok_or(Error("missing index stream"))?;
    let count_bytes = index_count
        .checked_mul(2)
        .ok_or(Error("index count overflow"))?;
    let used = index_bytes
        .get(..count_bytes)
        .ok_or(Error("index count outside stream"))?;
    // Native code copies the declared count; do not treat alignment tail as indices.
    let trailing = &index_bytes[count_bytes..];
    if trailing.len() > 3 {
        return Err(Error("index tail outside observed padding profile"));
    }
    let mut indices = Vec::new();
    indices
        .try_reserve_exact(index_count)
        .map_err(|_| Error("index allocation failed"))?;
    for raw in used.chunks_exact(2) {
        let index = u16::from_le_bytes([raw[0], raw[1]]);
        if usize::from(index) >= vertices.len() {
            return Err(Error("index exceeds vertex stream"));
        }
        indices.push(index);
    }
    if names.len() != material_records.len() {
        return Err(Error("material name/count mismatch"));
    }
    let mut draws = Vec::new();
    let mut expected_start = 0;
    for (record, name) in material_records.iter().zip(names) {
        let index_start = u32le(record, 0x44)? as usize;
        let index_count = u32le(record, 0x5c)? as usize;
        let triangles = u32le(record, 0x40)? as usize;
        if triangles.checked_mul(3) != Some(index_count) || index_start != expected_start {
            return Err(Error("unsupported material draw partition"));
        }
        expected_start = index_start
            .checked_add(index_count)
            .ok_or(Error("draw range overflow"))?;
        if expected_start > indices.len() {
            return Err(Error("draw range outside indices"));
        }
        draws.push(Draw {
            name,
            index_start,
            index_count,
            texture_slot: usize::from(record[0x18]),
        });
    }
    if expected_start != indices.len() {
        return Err(Error("unassigned index range"));
    }
    Ok(Mesh {
        vertices,
        indices,
        material_records,
        index_trailing_bytes: trailing,
        draws,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alignment_and_vertex_numbers_are_checked() {
        let c = Chunk {
            id: 0,
            offset: 0,
            payload: &[0; 16],
        };
        assert_eq!(aligned(c, 0, 16).unwrap().len(), 8);
        assert!(aligned(c, 0, 128).is_err());
        assert!(float(&f32::NAN.to_le_bytes(), 0).is_err());
        assert!(float(&f32::INFINITY.to_le_bytes(), 0).is_err());
        assert_eq!(float(&1.25f32.to_le_bytes(), 0).unwrap(), 1.25);
    }
}
