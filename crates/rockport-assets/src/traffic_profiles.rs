use crate::attribute_layout::AttributeIndex;
use nfsmw_formats::{chunk::Chunks, world_visibility::Region};
use std::error::Error;

const CLASS: u32 = 0x20d08342;
const MODELS: u32 = 0x94e3c795;

#[derive(Clone, Copy)]
pub struct Entry {
    pub model: u32,
    pub interval: f32,
    pub limit: usize,
    pub percent: usize,
}

pub struct Profile {
    pub name: String,
    pub key: u32,
    pub entries: Vec<Entry>,
}

pub fn profiles(attributes: &[u8]) -> Result<Vec<Profile>, Box<dyn Error>> {
    let index = AttributeIndex::with_binary_relocations(attributes, &[CLASS])?;
    let mut profiles = Vec::new();
    for key in index.collection_keys(CLASS) {
        let (_, offset) = index.layout(key, CLASS, 4)?;
        let name = index.layout_string(offset, 0)?.to_owned();
        let key_hash = name.bytes().fold(u32::MAX, |hash, byte| {
            hash.wrapping_mul(33).wrapping_add(u32::from(byte))
        });
        let header = index
            .inherited_field(key, CLASS, MODELS, 8)?
            .ok_or("traffic profile has no model array")?;
        let count = u16::from_le_bytes(header[..2].try_into()?) as usize;
        let capacity = u16::from_le_bytes(header[2..4].try_into()?) as usize;
        if count > capacity || count > 10 || word(header, 4) != 24 {
            return Err("unsupported traffic model array".into());
        }
        let array = index
            .inherited_field(key, CLASS, MODELS, 8 + count * 24)?
            .ok_or("traffic model array disappeared")?;
        let mut entries = Vec::with_capacity(count);
        for row in array[8..].chunks_exact(24) {
            let interval = f32::from_bits(word(row, 12));
            let percent = word(row, 20) as usize;
            if !interval.is_finite() || interval < 0. || percent > 100 {
                return Err("invalid traffic model policy".into());
            }
            entries.push(Entry {
                model: word(row, 4),
                interval,
                limit: word(row, 16) as usize,
                percent,
            });
        }
        profiles.push(Profile {
            name,
            key: key_hash,
            entries,
        });
    }
    Ok(profiles)
}

pub fn regions(track: &[u8]) -> Result<Vec<(u32, Region)>, Box<dyn Error>> {
    let container = Chunks::new(track)
        .find_map(|c| match c {
            Ok(chunk) if chunk.id == 0x80034147 => Some(Ok(chunk)),
            Err(error) => Some(Err(error)),
            _ => None,
        })
        .ok_or("traffic region container missing")??;
    let table = Chunks::new(container.payload)
        .find_map(|c| match c {
            Ok(chunk) if chunk.id == 0x3414a => Some(Ok(chunk)),
            Err(error) => Some(Err(error)),
            _ => None,
        })
        .ok_or("traffic region table missing")??;
    let mut bytes = table.payload;
    let mut result = Vec::new();
    while !bytes.is_empty() {
        let header = bytes.get(..0x44).ok_or("truncated traffic region")?;
        let size = u16::from_le_bytes(header[0x42..0x44].try_into()?) as usize;
        let count = u16::from_le_bytes(header[0x40..0x42].try_into()?) as usize;
        let row = bytes
            .get(..size)
            .filter(|_| size >= 0x44 + count * 8)
            .ok_or("invalid traffic region stride")?;
        bytes = &bytes[size..];
        if word(header, 0) != 9 {
            continue;
        }
        let point = |b: &[u8], i| [f32::from_bits(word(b, i)), f32::from_bits(word(b, i + 4))];
        let bounds_min = point(header, 0x20);
        let bounds_max = point(header, 0x28);
        let points: Vec<_> = row[0x44..0x44 + count * 8]
            .chunks_exact(8)
            .map(|p| point(p, 0))
            .collect();
        if count < 3
            || points
                .iter()
                .chain([&bounds_min, &bounds_max])
                .flatten()
                .any(|value| !value.is_finite())
        {
            return Err("invalid traffic polygon".into());
        }
        result.push((
            word(header, 0x30),
            Region {
                id: 0,
                bounds_min,
                bounds_max,
                points,
                scene_ids: Vec::new(),
            },
        ));
    }
    Ok(result)
}

fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}
