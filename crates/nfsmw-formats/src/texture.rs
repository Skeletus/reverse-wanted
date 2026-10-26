//! Empirical PC compressed TPK subset. Source: inspect_textures.py and
//! texture-layout-validation.json (44 decoded records across five cars).
//! Unlisted fields, HUFF, other TPK variants and shader bindings remain unknown.
use crate::{chunk, huff, jdlz, u32le, Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DxtFormat {
    Dxt1,
    Dxt3,
    Dxt5,
}
#[derive(Debug)]
pub struct Texture {
    pub name: String,
    pub width: u16,
    pub height: u16,
    pub format: DxtFormat,
    /// One observed block-compressed pixel level; no invented mipmaps.
    pub pixels: Vec<u8>,
    pub metadata: [u8; 156],
    pub compressed_consumed: usize,
}
#[derive(Debug)]
pub enum Content {
    Decoded(Box<Texture>),
    UnsupportedCompression([u8; 4]),
}
#[derive(Debug)]
pub struct Entry {
    pub key: u32,
    pub data_offset: usize,
    pub packed_len: usize,
    pub decoded_len: usize,
    /// Meaning unresolved; sampled value 0x100.
    pub flags: u32,
    pub unknown: u32,
    pub content: Content,
}
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_input: usize,
    pub max_decoded_total: usize,
    pub max_entries: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            max_input: 64 * 1024 * 1024,
            max_decoded_total: 64 * 1024 * 1024,
            max_entries: 4096,
        }
    }
}

/// Parse one indexed compressed texture pack. Returns unsupported encodings
/// explicitly instead of substituting textures or treating them as decoded.
pub fn parse(bytes: &[u8], limits: Limits) -> Result<Vec<Entry>> {
    if bytes.len() > limits.max_input {
        return Err(Error("texture input cap exceeded"));
    }
    let (mut index, mut directory) = (None, None);
    let mut ranges = Vec::new();
    chunk::walk(bytes, 8, 100_000, |c, _| {
        match c.id {
            0x3331_0002 if index.replace(c.payload).is_some() => {
                return Err(Error("multiple texture indexes"))
            }
            0x3331_0003 if directory.replace(c.payload).is_some() => {
                return Err(Error("multiple texture directories"))
            }
            0x3332_0002 => ranges.push((c.offset + 8, c.offset + 8 + c.payload.len())),
            _ => {}
        }
        Ok(())
    })?;
    let index = index.ok_or(Error("missing texture index"))?;
    let directory = directory.ok_or(Error("missing texture directory"))?;
    if index.len() % 8 != 0 || directory.len() % 24 != 0 || index.len() / 8 != directory.len() / 24
    {
        return Err(Error("unexpected texture directory stride/count"));
    }
    if index.len() / 8 > limits.max_entries {
        return Err(Error("texture entry cap exceeded"));
    }
    let mut entries = Vec::new();
    let mut budget = limits.max_decoded_total;
    for (idx, row) in directory.chunks_exact(24).enumerate() {
        let key = u32le(row, 0)?;
        if u32le(index, idx * 8)? != key || u32le(index, idx * 8 + 4)? != 0 {
            return Err(Error("texture index mismatch"));
        }
        let start = u32le(row, 4)? as usize;
        let packed_len = u32le(row, 8)? as usize;
        let decoded_len = u32le(row, 12)? as usize;
        let end = start
            .checked_add(packed_len)
            .ok_or(Error("texture range overflow"))?;
        if !ranges.iter().any(|&(a, b)| a <= start && end <= b) {
            return Err(Error("texture stream outside data chunk"));
        }
        let blob = bytes
            .get(start..end)
            .ok_or(Error("texture stream outside input"))?;
        let magic: [u8; 4] = blob
            .get(..4)
            .ok_or(Error("truncated compression magic"))?
            .try_into()
            .map_err(|_| Error("truncated magic"))?;
        let content = if &magic == b"JDLZ" || &magic == b"HUFF" {
            if decoded_len > budget {
                return Err(Error("texture total decoded cap exceeded"));
            }
            let (decoded, consumed) = if &magic == b"JDLZ" {
                let d = jdlz::decode(blob, budget)?;
                (d.bytes, d.consumed)
            } else {
                let d = huff::decode(blob, budget)?;
                (d.bytes, d.consumed)
            };
            if decoded.len() != decoded_len {
                return Err(Error("texture decoded size mismatch"));
            }
            budget -= decoded_len;
            Content::Decoded(Box::new(parse_record(key, decoded, consumed)?))
        } else {
            Content::UnsupportedCompression(magic)
        };
        entries.push(Entry {
            key,
            data_offset: start,
            packed_len,
            decoded_len,
            flags: u32le(row, 16)?,
            unknown: u32le(row, 20)?,
            content,
        });
    }
    Ok(entries)
}

fn parse_record(key: u32, mut decoded: Vec<u8>, consumed: usize) -> Result<Texture> {
    let pixel_len = decoded
        .len()
        .checked_sub(156)
        .ok_or(Error("short texture metadata"))?;
    let metadata: [u8; 156] = decoded[pixel_len..]
        .try_into()
        .map_err(|_| Error("short metadata"))?;
    if u32le(&metadata, 36)? != key
        || u32le(&metadata, 56)? as usize != pixel_len
        || u32le(&metadata, 64)? as usize != pixel_len
    {
        return Err(Error("texture metadata key/size mismatch"));
    }
    let width = u16::from_le_bytes([metadata[68], metadata[69]]);
    let height = u16::from_le_bytes([metadata[70], metadata[71]]);
    let (format, block) = match &metadata[144..148] {
        b"DXT1" => (DxtFormat::Dxt1, 8usize),
        b"DXT3" => (DxtFormat::Dxt3, 16),
        b"DXT5" => (DxtFormat::Dxt5, 16),
        _ => return Err(Error("unsupported texture format")),
    };
    let expected = usize::from(width)
        .div_ceil(4)
        .checked_mul(usize::from(height).div_ceil(4))
        .and_then(|blocks| blocks.checked_mul(block))
        .ok_or(Error("texture block size overflow"))?;
    if width == 0 || height == 0 || expected != pixel_len {
        return Err(Error("texture dimensions/block size mismatch"));
    }
    let name_bytes = &metadata[12..36];
    let end = name_bytes
        .iter()
        .position(|&b| b == 0)
        .unwrap_or(name_bytes.len());
    if !name_bytes[..end].is_ascii() {
        return Err(Error("non-ASCII texture name"));
    }
    let name = std::str::from_utf8(&name_bytes[..end])
        .map_err(|_| Error("invalid texture name"))?
        .to_owned();
    decoded.truncate(pixel_len);
    Ok(Texture {
        name,
        width,
        height,
        format,
        pixels: decoded,
        metadata,
        compressed_consumed: consumed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chunk(id: u32, payload: &[u8]) -> Vec<u8> {
        let mut v = id.to_le_bytes().to_vec();
        v.extend((payload.len() as u32).to_le_bytes());
        v.extend(payload);
        v
    }
    fn unsupported_pack() -> Vec<u8> {
        let mut v = chunk(0x33310002, &[7, 0, 0, 0, 0, 0, 0, 0]);
        let row: Vec<u8> = [7u32, 56, 4, 999, 256, 0]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();
        v.extend(chunk(0x33310003, &row));
        v.extend(chunk(0x33320002, b"COMP"));
        v
    }
    #[test]
    fn unsupported_is_explicit_and_bounds_checked() {
        let mut bytes = unsupported_pack();
        let rows = parse(&bytes, Limits::default()).unwrap();
        assert!(matches!(rows[0].content,Content::UnsupportedCompression(m) if &m==b"COMP"));
        bytes[28..32].copy_from_slice(&55u32.to_le_bytes());
        assert!(parse(&bytes, Limits::default()).is_err());
    }
    #[test]
    fn metadata_requires_consistent_key_sizes_dimensions() {
        let mut data = vec![0; 164];
        let m = &mut data[8..];
        m[36..40].copy_from_slice(&7u32.to_le_bytes());
        m[56..60].copy_from_slice(&8u32.to_le_bytes());
        m[64..68].copy_from_slice(&8u32.to_le_bytes());
        m[68] = 4;
        m[70] = 4;
        m[144..148].copy_from_slice(b"DXT1");
        assert_eq!(parse_record(7, data.clone(), 0).unwrap().pixels.len(), 8);
        assert!(parse_record(8, data.clone(), 0).is_err());
        let mut huge = data.clone();
        huge[8 + 68..8 + 72].fill(255);
        huge[8 + 144..8 + 148].copy_from_slice(b"DXT3");
        assert!(parse_record(7, huge, 0).is_err());
        let mut unobserved = data.clone();
        unobserved[8 + 144..8 + 148].copy_from_slice(b"DXT5");
        assert!(parse_record(7, unobserved, 0).is_err());
        data[8 + 68] = 8;
        assert!(parse_record(7, data, 0).is_err());
    }
}
