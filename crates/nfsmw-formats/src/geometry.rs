//! Observed PC uncompressed solid-directory profile, not a universal mesh decoder.
//! Evidence and native-loader follow-up: analysis/m1/geometry-findings.md.
//! Names/keys and byte regions are exposed; vertex semantics are deliberately absent.
use crate::{chunk::Chunks, u32le, Error, Result};
use std::collections::BTreeSet;

#[derive(Debug)]
pub struct Solid<'a> {
    pub key: u32,
    pub name: &'a str,
    pub offset: usize,
    pub size: usize,
    /// Both directory lengths match in this supported uncompressed profile.
    pub directory_lengths: [u32; 2],
    pub unknown_directory_words: [u32; 2],
    /// Preserve fields not yet interpreted, including candidate transforms.
    pub header: &'a [u8],
    /// Original framed 0x80134100 contents, without GPU interpretation.
    pub mesh_chunks: &'a [u8],
    pub mesh_offset: usize,
    pub texture_keys: Vec<u32>,
}

/// Validate a single PC package and enumerate its uncompressed named solids.
/// Does not select LODs, assemble parts, interpret matrices, or decode vertices.
pub fn parse(bytes: &[u8]) -> Result<Vec<Solid<'_>>> {
    parse_excluding(bytes, None)
}

/// Validate every child and omit an explicitly unselected solid from the result.
/// Only duplicate keys belonging to that exact solid name can be excluded.
pub fn parse_excluding<'a>(bytes: &'a [u8], excluded: Option<&str>) -> Result<Vec<Solid<'a>>> {
    if bytes.len() > 64 * 1024 * 1024 {
        return Err(Error("geometry input cap exceeded"));
    }
    let mut package = None;
    for item in Chunks::new(bytes) {
        let c = item?;
        if c.id == 0x8013_4000 && package.replace(c).is_some() {
            return Err(Error("multiple solid packages unsupported"));
        }
    }
    let package = package.ok_or(Error("missing solid package"))?;
    let mut directory_container = None;
    let mut solid_ranges = BTreeSet::new();
    for item in Chunks::new(package.payload) {
        let c = item?;
        match c.id {
            0x8013_4001 if directory_container.replace(c).is_some() => {
                return Err(Error("multiple solid directories"));
            }
            0x8013_4010 => {
                if solid_ranges.len() == 4096 {
                    return Err(Error("solid count cap exceeded"));
                }
                solid_ranges.insert((package.offset + 8 + c.offset, c.payload.len() + 8));
            }
            _ => {}
        }
    }
    let container = directory_container.ok_or(Error("missing solid directory container"))?;
    let (mut index, mut directory) = (None, None);
    for item in Chunks::new(container.payload) {
        let c = item?;
        match c.id {
            0x0013_4003 if index.replace(c.payload).is_some() => {
                return Err(Error("multiple solid key indexes"));
            }
            0x0013_4004 if directory.replace(c.payload).is_some() => {
                return Err(Error("multiple solid offset directories"));
            }
            _ => {}
        }
    }
    let index = index.ok_or(Error("missing solid key index"))?;
    let directory = directory.ok_or(Error("missing solid offset directory"))?;
    if directory.len() % 24 != 0 || index.len() % 8 != 0 || directory.len() / 24 != index.len() / 8
    {
        return Err(Error("solid directory stride/count mismatch"));
    }
    if directory.len() / 24 > 4096 {
        return Err(Error("solid directory count cap exceeded"));
    }
    let mut solids = Vec::new();
    let mut keys = BTreeSet::new();
    for (i, row) in directory.chunks_exact(24).enumerate() {
        let key = u32le(row, 0)?;
        if key != u32le(index, i * 8)? || u32le(index, i * 8 + 4)? != 0 {
            return Err(Error(
                "solid index key mismatch/duplicate or unsupported index variant",
            ));
        }
        let offset = u32le(row, 4)? as usize;
        let lengths = [u32le(row, 8)?, u32le(row, 12)?];
        if lengths[0] != lengths[1] {
            return Err(Error(
                "compressed or unequal-length solid profile unsupported",
            ));
        }
        let size = lengths[0] as usize;
        if !solid_ranges.remove(&(offset, size)) {
            return Err(Error(
                "solid directory must target an exact unique package child",
            ));
        }
        let end = offset
            .checked_add(size)
            .ok_or(Error("solid range overflow"))?;
        let body = bytes.get(offset..end).ok_or(Error("solid outside input"))?;
        let (mut header, mut mesh) = (None, None);
        let mut mesh_offset = 0;
        let mut texture_keys = Vec::new();
        for item in Chunks::new(&body[8..]) {
            let c = item?;
            match c.id {
                0x0013_4012 => {
                    if c.payload.len() % 8 != 0 || !texture_keys.is_empty() {
                        return Err(Error("invalid/duplicate solid texture-key table"));
                    }
                    for row in c.payload.chunks_exact(8) {
                        texture_keys.push(u32le(row, 0)?);
                    }
                }
                0x0013_4011 => {
                    // 0x5070e0 aligns chunk payload to 16 bytes before reading fields.
                    let absolute_payload = offset + 16 + c.offset;
                    let padding = (16 - (absolute_payload & 15)) & 15;
                    let aligned = c
                        .payload
                        .get(padding..)
                        .ok_or(Error("solid header alignment outside chunk"))?;
                    if header.replace(aligned).is_some() {
                        return Err(Error("duplicate solid header"));
                    }
                }
                0x8013_4100 => {
                    mesh_offset = offset + 16 + c.offset;
                    if mesh.replace(c.payload).is_some() {
                        return Err(Error("duplicate solid mesh container"));
                    }
                    // Validate inner framing, without guessing leaf field meanings.
                    for child in Chunks::new(c.payload) {
                        child?;
                    }
                }
                _ => {}
            }
        }
        let header = header.ok_or(Error("missing solid header"))?;
        if u32le(header, 0x10)? != key {
            return Err(Error("solid header key differs from directory"));
        }
        let name = header.get(0xa0..).ok_or(Error("short solid name header"))?;
        let end = name
            .iter()
            .position(|&b| b == 0)
            .ok_or(Error("unterminated solid name"))?;
        if end == 0 || !name[..end].is_ascii() {
            return Err(Error("invalid solid ASCII name"));
        }
        let name = std::str::from_utf8(&name[..end]).map_err(|_| Error("invalid solid name"))?;
        let mesh_chunks = mesh.ok_or(Error("missing solid mesh container"))?;
        if excluded == Some(name) {
            continue;
        }
        if !keys.insert(key) {
            return Err(Error("duplicate selected solid key"));
        }
        solids.push(Solid {
            key,
            name,
            offset,
            size,
            directory_lengths: lengths,
            unknown_directory_words: [u32le(row, 16)?, u32le(row, 20)?],
            header,
            mesh_chunks,
            mesh_offset,
            texture_keys,
        });
    }
    if !solid_ranges.is_empty() {
        return Err(Error("unindexed solids in package"));
    }
    Ok(solids)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn framed(id: u32, payload: &[u8]) -> Vec<u8> {
        let mut v = id.to_le_bytes().to_vec();
        v.extend((payload.len() as u32).to_le_bytes());
        v.extend(payload);
        v
    }
    fn fixture() -> Vec<u8> {
        let mut h = vec![0; 0xa2];
        h[16..20].copy_from_slice(&7u32.to_le_bytes());
        h[0xa0] = b'X';
        let mut solid = framed(0x00134011, &h);
        solid.extend(framed(0x80134100, &framed(0x00134b03, &[0, 0, 1, 0, 2, 0])));
        let solid = framed(0x80134010, &solid);
        let mut directory = framed(0x00134003, &[7, 0, 0, 0, 0, 0, 0, 0]);
        let offset = 8 + 8 + directory.len() + 8 + 24;
        let row: Vec<u8> = [
            7,
            offset as u32,
            solid.len() as u32,
            solid.len() as u32,
            0,
            0,
        ]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();
        directory.extend(framed(0x00134004, &row));
        let mut package = framed(0x80134001, &directory);
        package.extend(solid);
        framed(0x80134000, &package)
    }
    #[test]
    fn named_solid_and_exact_target_bounds() {
        let b = fixture();
        let solids = parse(&b).unwrap();
        assert_eq!((solids[0].key, solids[0].name), (7, "X"));
        for cut in [0, 7, 40, b.len() - 1] {
            assert!(parse(&b[..cut]).is_err());
        }
        let mut bad = b.clone();
        bad[44..48].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(parse(&bad).is_err());
        let mut bad = b.clone();
        bad[52..56].copy_from_slice(&1u32.to_le_bytes());
        assert!(parse(&bad).is_err());
        let key = solids[0].offset + 16 + 16;
        let mut bad = b;
        bad[key..key + 4].copy_from_slice(&8u32.to_le_bytes());
        assert!(parse(&bad).is_err());
    }
}
