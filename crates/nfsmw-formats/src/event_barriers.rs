//! Race collections, event barriers and free-roam safehouse triggers from the gameplay VPAK.
use crate::{u32le, Error, Result};
use std::collections::HashMap;

pub mod career;
pub mod races;

const RACE_CLASS: u32 = 0x5cea_9d46;
const BARRIER_GROUPS: u32 = 0xe244_f26b;

struct Record<'a> {
    id: u32,
    parent: u32,
    start: usize,
    fields: &'a [u8],
}

impl Record<'_> {
    fn optional(&self, key: u32) -> Result<Option<(usize, u32)>> {
        let mut value = None;
        for (index, row) in self.fields.as_chunks::<12>().0.iter().enumerate() {
            if u32le(row, 0)? == key
                && value
                    .replace((self.start + index * 12 + 4, u32le(row, 4)?))
                    .is_some()
            {
                return Err(Error("duplicate gameplay field"));
            }
        }
        Ok(value)
    }

    fn field(&self, key: u32) -> Result<(usize, u32)> {
        self.optional(key)?.ok_or(Error("missing gameplay field"))
    }

    fn pointer(&self, key: u32) -> Result<usize> {
        let (slot, word) = self.field(key)?;
        if word != 0xeffe_cadd {
            return Err(Error("invalid gameplay pointer"));
        }
        Ok(slot)
    }
}

struct Package<'a> {
    data: &'a [u8],
    selected: Vec<Record<'a>>,
    relocations: HashMap<(u32, usize), Option<usize>>,
}

impl Package<'_> {
    fn relocate(&self, source: u32, slot: usize) -> Result<usize> {
        self.relocations
            .get(&(source, slot))
            .copied()
            .flatten()
            .ok_or(Error("invalid gameplay relocation"))
    }
}

fn directory(gameplay: &[u8]) -> Result<(&[u8], &[u8])> {
    if gameplay.get(..4) != Some(b"VPAK") {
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
    Ok((directory, names))
}

fn select<'a>(
    gameplay: &'a [u8],
    package: &str,
    matches: impl Fn(u32, u32) -> bool,
) -> Result<Package<'a>> {
    let (directory, names) = directory(gameplay)?;
    let mut payloads = None;
    for row in directory.as_chunks::<20>().0 {
        if cstr(names, u32le(row, 0)? as usize)?.eq_ignore_ascii_case(package)
            && payloads.replace(row).is_some()
        {
            return Err(Error("duplicate gameplay package"));
        }
    }
    unpack(
        gameplay,
        payloads.ok_or(Error("gameplay package missing"))?,
        matches,
    )
}

fn unpack<'a>(
    gameplay: &'a [u8],
    row: &[u8],
    matches: impl Fn(u32, u32) -> bool,
) -> Result<Package<'a>> {
    let a = region(gameplay, u32le(row, 12)? as usize, u32le(row, 4)? as usize)?;
    let b = region(gameplay, u32le(row, 16)? as usize, u32le(row, 8)? as usize)?;
    let mut selected = Vec::new();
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
                    if u32le(chunk, offset + 4)? != RACE_CLASS
                        || !matches(u32le(chunk, offset)?, u32le(chunk, offset + 8)?)
                    {
                        continue;
                    }
                    let fields = u32le(chunk, offset + 12)? as usize;
                    let prefix = u32le(chunk, offset + 24)? as usize;
                    if fields > 1024 || prefix > 1024 {
                        return Err(Error("invalid gameplay race field counts"));
                    }
                    let start = offset + 32 + prefix * 4;
                    let fields = region(chunk, start, fields * 12)?;
                    selected.push(Record {
                        id: u32le(chunk, offset)?,
                        parent: u32le(chunk, offset + 8)?,
                        start: at + start,
                        fields,
                    });
                }
            }
            b"NrtP" => {
                let mut source = None;
                for row in chunk[8..].as_chunks::<12>().0 {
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
    Ok(Package {
        data: a,
        selected,
        relocations,
    })
}

pub fn groups(gameplay: &[u8], event: &str) -> Result<Vec<String>> {
    Ok(switches(gameplay, event)?
        .into_iter()
        .map(|(name, _)| name)
        .collect())
}

/// 5fb420/5fb4e0 split the group name and its local-X reflection flag.
pub fn switches(gameplay: &[u8], event: &str) -> Result<Vec<(String, bool)>> {
    let (package, short) = event
        .split_once('/')
        .ok_or(Error("event needs its package prefix"))?;
    if !event.is_ascii() {
        return Err(Error("unsupported event name"));
    }
    // The introductory events in gpcore have unqualified collection IDs.
    let name = if package.eq_ignore_ascii_case("gpcore") {
        short
    } else {
        event
    };
    let key = name_hash(name);
    let lower = name_hash(&name.to_ascii_lowercase());
    let pack = select(gameplay, package, |id, _| id == key || id == lower)?;
    let [record] = pack.selected.as_slice() else {
        return Err(Error("missing or ambiguous gameplay race collection"));
    };
    if record.optional(BARRIER_GROUPS)?.is_none() && record.optional(races::START)?.is_some() {
        // Two test events have no authored barrier array.
        return Ok(Vec::new());
    }
    let a = pack.data;
    let array = pack.relocate(0, record.pointer(BARRIER_GROUPS)?)?;
    let count = (u32le(a, array)? & 0xffff) as usize;
    if u32le(a, array + 4)? != 4 {
        return Err(Error("unexpected barrier name-array stride"));
    }
    region(a, array + 8, count * 4)?;
    (0..count)
        .map(|i| {
            let name = cstr(a, pack.relocate(1, array + 8 + i * 4)?)?;
            Ok((
                name.strip_prefix('*').unwrap_or(name).to_owned(),
                name.starts_with('*'),
            ))
        })
        .collect()
}

/// Gate centers in track coordinates (horizontal X,Y, height Z) and radii.
/// Read zone_safehouse children, not their separate respawn markers.
pub fn safehouses(gameplay: &[u8]) -> Result<Vec<([f32; 3], f32)>> {
    let parent = name_hash("zone_safehouse");
    let pack = select(gameplay, "gpcore", |_, base| base == parent)?;
    pack.selected
        .iter()
        .map(|record| {
            let position = pack.relocate(0, record.pointer(0x9f74_3a0e)?)?;
            let xyz = region(pack.data, position, 12)?;
            let point = [0, 4, 8].map(|i| f32::from_le_bytes(xyz[i..i + 4].try_into().unwrap()));
            let radius = f32::from_bits(record.field(0x39bf_8002)?.1);
            if !point.iter().all(|v| v.is_finite()) || !(0.1..=100.).contains(&radius) {
                return Err(Error("invalid safehouse gate"));
            }
            Ok((point, radius))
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
    // The gameplay stream includes mixed-case collection IDs and field names.
    let (blocks, tail) = name.as_bytes().as_chunks::<12>();
    let (mut x, mut y, mut z) = (0x9e37_79b9_u32, 0x9e37_79b9_u32, 0xabcd_ef00_u32);
    for block in blocks {
        x = x.wrapping_add(u32::from_le_bytes(block[..4].try_into().unwrap()));
        y = y.wrapping_add(u32::from_le_bytes(block[4..8].try_into().unwrap()));
        z = z.wrapping_add(u32::from_le_bytes(block[8..].try_into().unwrap()));
        (x, y, z) = mix(x, y, z);
    }
    z = z.wrapping_add(name.len() as u32);
    for (i, &byte) in tail.iter().enumerate() {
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
