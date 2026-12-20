//! The production cooker exports only the numeric tables used by the player.
use std::{io, path::Path};

pub fn read(root: &Path) -> io::Result<Vec<u8>> {
    let path = root.join("GLOBAL/player.tbl");
    if path.try_exists()? {
        if path.metadata()?.len() > 65536 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        std::fs::read(path)
    } else {
        std::fs::read(root.join("speed.exe"))
    }
}

pub fn get(bytes: &[u8], address: u32, size: usize) -> Result<&[u8], &'static str> {
    let mut rest = bytes.strip_prefix(b"RPT1").ok_or("missing table header")?;
    while let Some(header) = rest.get(..8) {
        let base = u32::from_le_bytes(header[..4].try_into().unwrap());
        let n = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
        let data = rest[8..].get(..n).ok_or("truncated player table")?;
        if address == base && n == size {
            return Ok(data);
        }
        rest = &rest[8 + n..];
    }
    Err("missing player table")
}
