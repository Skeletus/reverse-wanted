//! Free-roam L2RA map. Each compressed chunk contains an independent plain TPK.
use crate::{chunk::Chunks, jdlz, plain_tpk, texture::Limits, Error, Result};

pub const SIDE: usize = 1024;
const TILE: usize = 128;
const GRID: usize = SIDE / TILE;

/// 0x722840 selects TrackInfo by its short ID. 0x59db50 reads these three floats.
pub fn track_info(global: &[u8]) -> Result<([f32; 2], f32)> {
    for chunk in Chunks::new(global) {
        let chunk = chunk?;
        if chunk.id != 0x34201 {
            continue;
        }
        for track in chunk.payload.chunks_exact(0x120) {
            if track[0x8a..0x8c] != 2000u16.to_le_bytes() || &track[0x40..0x44] != b"L2RA" {
                continue;
            }
            let value = |at| crate::u32le(track, at).map(f32::from_bits);
            let origin = [value(0xac)?, value(0xb0)?];
            let span = value(0xb4)?;
            if origin.iter().all(|v| v.is_finite()) && span.is_finite() && span > 0. {
                return Ok((origin, span));
            }
        }
    }
    Err(Error("missing or invalid L2RA TrackInfo"))
}

pub fn decode(bytes: &[u8]) -> Result<Vec<u8>> {
    let mut seen = [false; GRID * GRID];
    let mut atlas = vec![0; SIDE * SIDE * 4];
    for chunk in Chunks::new(bytes) {
        let chunk = chunk?;
        if chunk.id != 0x3a100 {
            return Err(Error("unexpected minimap chunk"));
        }
        let pack = jdlz::decode(chunk.payload, 128 * 1024)?;
        let textures = plain_tpk::parse(
            &pack.bytes,
            Limits {
                max_entries: 1,
                max_decoded_total: TILE * TILE * 4,
                ..Limits::default()
            },
        )?;
        let [tile] = textures.as_slice() else {
            return Err(Error("expected one map tile"));
        };
        let index = tile
            .name
            .strip_prefix("MINI_MAP_CHOP")
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|&i| i < seen.len())
            .ok_or(Error("invalid minimap tile name"))?;
        if seen[index] || usize::from(tile.width) != TILE || usize::from(tile.height) != TILE {
            return Err(Error("duplicate or missized map tile"));
        }
        seen[index] = true;
        for (row, pixels) in tile.rgba.chunks_exact(TILE * 4).enumerate() {
            let start = ((index / GRID * TILE + row) * SIDE + index % GRID * TILE) * 4;
            atlas[start..start + pixels.len()].copy_from_slice(pixels);
        }
    }
    if seen.contains(&false) {
        return Err(Error("incomplete minimap"));
    }
    Ok(atlas)
}
