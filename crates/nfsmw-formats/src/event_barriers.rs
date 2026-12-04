//! The installed gameplay VPAK's per-race barrier-group field.
use crate::{u32le, Error, Result};
use std::collections::HashMap;

const RACE_CLASS: u32 = 0x5cea_9d46;
const BARRIER_GROUPS: u32 = 0xe244_f26b;

pub fn groups(gameplay: &[u8], event: &str) -> Result<Vec<String>> {
    let (package, _) = event
        .split_once('/')
        .ok_or(Error("event needs its package prefix"))?;
    if !event.is_ascii() || gameplay.get(..4) != Some(b"VPAK") {
        return Err(Error("unsupported event name or gameplay VPAK"));
    }
    let count = u32le(gameplay, 4)? as usize;
    let names_at = u32le(gameplay, 8)? as usize;
    let names = region(gameplay, names_at, u32le(gameplay, 12)? as usize)?;
    let directory = region(
        gameplay,
        16,
        count
            .checked_mul(20)
            .ok_or(Error("VPAK directory overflow"))?,
    )?;
    if directory.len() + 16 > names_at {
        return Err(Error("VPAK directory overlaps names"));
    }
    let mut payloads = None;
    for row in directory.chunks_exact(20) {
        if cstr(names, u32le(row, 0)? as usize)?.eq_ignore_ascii_case(package) {
            let a = region(gameplay, u32le(row, 12)? as usize, u32le(row, 4)? as usize)?;
            let b = region(gameplay, u32le(row, 16)? as usize, u32le(row, 8)? as usize)?;
            if payloads.replace((a, b)).is_some() {
                return Err(Error("duplicate gameplay package"));
            }
        }
    }
    let (a, b) = payloads.ok_or(Error("gameplay package missing"))?;
    let key = name_hash(event);
    let mut collection = None;
    let mut relocations = HashMap::new();
    let mut at = 0;
    while at < b.len() {
        let size = u32le(b, at + 4)? as usize;
        if size < 8 {
            return Err(Error("invalid gameplay VLT chunk size"));
        }
        let chunk = region(b, at, size)?;
        match &chunk[..4] {
            b"NtaD" => {
                for offset in (8..chunk.len().saturating_sub(31)).step_by(4) {
                    if u32le(chunk, offset)? != key || u32le(chunk, offset + 4)? != RACE_CLASS {
                        continue;
                    }
                    let fields = u32le(chunk, offset + 12)? as usize;
                    let prefix = u32le(chunk, offset + 24)? as usize;
                    if fields > 1024 || prefix > 1024 {
                        return Err(Error("invalid gameplay race field counts"));
                    }
                    let start = offset + 32 + prefix * 4;
                    let fields = region(chunk, start, fields * 12)?;
                    let mut slot = None;
                    for (index, field) in fields.chunks_exact(12).enumerate() {
                        if u32le(field, 0)? == BARRIER_GROUPS {
                            if u32le(field, 4)? != 0xeffe_cadd
                                || slot.replace(at + start + index * 12 + 4).is_some()
                            {
                                return Err(Error("invalid gameplay barrier field"));
                            }
                        }
                    }
                    if collection.replace(slot).is_some() {
                        return Err(Error("ambiguous gameplay race collection"));
                    }
                }
            }
            b"NrtP" => {
                let mut source = None;
                for row in chunk[8..].chunks_exact(12) {
                    let flags = u32le(row, 4)?;
                    if flags & 0xffff == 2 {
                        source = Some(flags >> 16);
                    } else if flags == 0x10003 {
                        if let Some(source) = source {
                            let slot = (source, u32le(row, 0)? as usize);
                            let offset = u32le(row, 8)? as usize;
                            relocations
                                .entry(slot)
                                .and_modify(|value| *value = None)
                                .or_insert(Some(offset));
                        }
                    }
                }
            }
            _ => {}
        }
        at += size;
    }
    let slot = collection
        .ok_or(Error("gameplay race collection missing"))?
        .ok_or(Error("race has no local barrier-group list"))?;
    let relocate = |source, slot| {
        relocations
            .get(&(source, slot))
            .copied()
            .flatten()
            .ok_or(Error("invalid gameplay barrier relocation"))
    };
    let array = relocate(0, slot)?;
    let count = (u32le(a, array)? & 0xffff) as usize;
    if u32le(a, array + 4)? != 4 {
        return Err(Error("unexpected barrier name-array stride"));
    }
    region(a, array + 8, count * 4)?;
    (0..count)
        .map(|i| {
            let name = cstr(a, relocate(1, array + 8 + i * 4)?)?;
            Ok(name.strip_prefix('*').unwrap_or(name).to_owned())
        })
        .collect()
}

fn region(bytes: &[u8], at: usize, size: usize) -> Result<&[u8]> {
    bytes
        .get(
            at..at
                .checked_add(size)
                .ok_or(Error("gameplay span overflow"))?,
        )
        .ok_or(Error("gameplay span outside file"))
}

fn cstr(bytes: &[u8], at: usize) -> Result<&str> {
    let tail = bytes
        .get(at..)
        .ok_or(Error("gameplay name outside buffer"))?;
    let end = tail
        .iter()
        .position(|&byte| byte == 0)
        .ok_or(Error("unterminated gameplay name"))?;
    std::str::from_utf8(&tail[..end]).map_err(|_| Error("invalid gameplay name"))
}

fn name_hash(name: &str) -> u32 {
    // The Attrib loader uses its lowercase variant of the Jenkins mixer.
    let bytes = name.to_ascii_lowercase();
    let mut blocks = bytes.as_bytes().chunks_exact(12);
    let (mut x, mut y, mut z) = (0x9e37_79b9_u32, 0x9e37_79b9_u32, 0xabcd_ef00_u32);
    for block in &mut blocks {
        x = x.wrapping_add(u32::from_le_bytes(block[..4].try_into().unwrap()));
        y = y.wrapping_add(u32::from_le_bytes(block[4..8].try_into().unwrap()));
        z = z.wrapping_add(u32::from_le_bytes(block[8..].try_into().unwrap()));
        (x, y, z) = mix(x, y, z);
    }
    z = z.wrapping_add(bytes.len() as u32);
    for (i, &byte) in blocks.remainder().iter().enumerate() {
        let value = u32::from(byte);
        match i {
            0..=3 => x = x.wrapping_add(value << (i * 8)),
            4..=7 => y = y.wrapping_add(value << ((i - 4) * 8)),
            _ => z = z.wrapping_add(value << ((i - 7) * 8)),
        }
    }
    mix(x, y, z).2
}

fn mix(mut x: u32, mut y: u32, mut z: u32) -> (u32, u32, u32) {
    x = x.wrapping_sub(y).wrapping_sub(z) ^ (z >> 13);
    y = y.wrapping_sub(z).wrapping_sub(x) ^ (x << 8);
    z = z.wrapping_sub(x).wrapping_sub(y) ^ (y >> 13);
    x = x.wrapping_sub(y).wrapping_sub(z) ^ (z >> 12);
    y = y.wrapping_sub(z).wrapping_sub(x) ^ (x << 16);
    z = z.wrapping_sub(x).wrapping_sub(y) ^ (y >> 5);
    x = x.wrapping_sub(y).wrapping_sub(z) ^ (z >> 3);
    y = y.wrapping_sub(z).wrapping_sub(x) ^ (x << 10);
    z = z.wrapping_sub(x).wrapping_sub(y) ^ (y >> 15);
    (x, y, z)
}
