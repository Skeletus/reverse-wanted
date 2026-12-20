//! Labels from the observed PC language-table chunk.
use crate::{chunk, u32le, Error, Result};
pub fn ascii_label(bytes: &[u8], key: u32) -> Result<String> {
    let (_, text) = label(bytes, key)?;
    if !text.is_ascii() {
        return Err(Error("selected language label is not ASCII"));
    }
    Ok(std::str::from_utf8(text)
        .map_err(|_| Error("invalid language label"))?
        .to_owned())
}

/// English.bin uses a single-byte alphabet with a Unicode translation table
/// for extended glyphs. In particular, 0x81..=0x85 are not Latin-1.
pub fn english_label(bytes: &[u8], key: u32) -> Result<String> {
    let (table, text) = label(bytes, key)?;
    let map = u32le(table, 0)? as usize;
    let entries = u32le(table, 8)? as usize;
    if map > entries || entries - map < 4 + 256 * 2 || u32le(table, map)? != 256 {
        return Err(Error("unsupported English alphabet"));
    }
    text.iter()
        .map(|&byte| {
            if byte.is_ascii() {
                return Ok(char::from(byte));
            }
            let pos = map + 4 + usize::from(byte) * 2;
            let code = u16::from_le_bytes([table[pos], table[pos + 1]]);
            char::from_u32(u32::from(code))
                .filter(|c| !c.is_control())
                .ok_or(Error("unsupported English glyph"))
        })
        .collect()
}

fn label(bytes: &[u8], key: u32) -> Result<(&[u8], &[u8])> {
    if bytes.len() > 4 * 1024 * 1024 {
        return Err(Error("language input cap exceeded"));
    }
    let mut table = None;
    chunk::walk(bytes, 8, 10000, |c, _| {
        if c.id == 0x39000 && table.replace(c.payload).is_some() {
            return Err(Error("duplicate language table"));
        }
        Ok(())
    })?;
    let d = table.ok_or(Error("language table missing"))?;
    let n = u32le(d, 4)? as usize;
    let start = u32le(d, 8)? as usize;
    let strings = u32le(d, 12)? as usize;
    if n > 100000 {
        return Err(Error("language label count cap exceeded"));
    }
    let end = start
        .checked_add(n.checked_mul(8).ok_or(Error("language table overflow"))?)
        .ok_or(Error("language table overflow"))?;
    if end > strings || strings > d.len() {
        return Err(Error("language table outside chunk"));
    }
    let records = d
        .get(start..end)
        .ok_or(Error("language records outside chunk"))?;
    for r in records.chunks_exact(8) {
        if u32le(r, 0)? == key {
            let offset = strings
                .checked_add(u32le(r, 4)? as usize)
                .ok_or(Error("language string overflow"))?;
            let text = d
                .get(offset..)
                .ok_or(Error("language string outside chunk"))?;
            let end = text
                .iter()
                .position(|&b| b == 0)
                .ok_or(Error("unterminated language string"))?;
            return Ok((d, &text[..end]));
        }
    }
    Err(Error("requested language label missing"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_truncated_language() {
        assert!(ascii_label(&[], 0).is_err());
        let mut d = 0x39000u32.to_le_bytes().to_vec();
        d.extend_from_slice(&16u32.to_le_bytes());
        d.extend_from_slice(&[0; 16]);
        d[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(ascii_label(&d, 0).is_err());
    }
    #[test]
    #[ignore = "requires installed original assets through NFS_MW_ROOT"]
    fn original_english_driving_units() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let d = std::fs::read(root.join("LANGUAGES/English.bin")).unwrap();
        assert_eq!(ascii_label(&d, 0x8569a25f).unwrap(), "KM/H");
        assert_eq!(ascii_label(&d, 0x8569ab44).unwrap(), "MPH");
    }
}
