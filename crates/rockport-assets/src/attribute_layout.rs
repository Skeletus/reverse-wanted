//! Race BMW base powertrain profile. Native consumers 0x672fe0, 0x691d40,
//! 0x691ac0 and 0x6af740; see analysis/m3/native-findings.md.
//! Container relocation rules reuse the M1 checked VPAK profile.
use std::{collections::HashMap, error::Error};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn word(b: &[u8], p: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        b.get(p..p.checked_add(4).ok_or("attribute overflow")?)
            .ok_or("attribute bounds")?
            .try_into()?,
    ))
}
fn region(b: &[u8], p: usize, n: usize) -> Result<&[u8]> {
    b.get(p..p.checked_add(n).ok_or("attribute region overflow")?)
        .ok_or_else(|| "attribute region bounds".into())
}
pub struct AttributeIndex<'a> {
    a: &'a [u8],
    a_start: usize,
    pub(crate) v: &'a [u8],
    records: HashMap<(u32, u32), Option<usize>>,
    relocations: HashMap<usize, Option<usize>>,
    binary_relocations: HashMap<usize, Option<usize>>,
}

fn unique<K: std::hash::Hash + Eq>(
    map: &mut HashMap<K, Option<usize>>,
    key: K,
    value: Option<usize>,
) {
    map.entry(key)
        .and_modify(|entry| *entry = None)
        .or_insert(value);
}

impl<'a> AttributeIndex<'a> {
    pub fn new(b: &'a [u8], classes: &[u32]) -> Result<Self> {
        Self::new_with_sections(b, classes, false)
    }

    pub(crate) fn with_binary_relocations(b: &'a [u8], classes: &[u32]) -> Result<Self> {
        Self::new_with_sections(b, classes, true)
    }

    fn new_with_sections(b: &'a [u8], classes: &[u32], index_binary: bool) -> Result<Self> {
        if b.len() > 64 * 1024 * 1024 || b.get(..4) != Some(b"VPAK") || word(b, 4)? != 1 {
            return Err("unsupported attribute profile".into());
        }
        let a_start = word(b, 28)? as usize;
        let a = region(b, a_start, word(b, 20)? as usize)?;
        let v = region(b, word(b, 32)? as usize, word(b, 24)? as usize)?;
        let mut records = HashMap::new();
        // Retain byte-granular matching, including duplicate or unaligned matches.
        for (offset, pair) in v.windows(8).enumerate() {
            let class = u32::from_le_bytes(pair[4..].try_into().unwrap());
            if classes.contains(&class) {
                let key = u32::from_le_bytes(pair[..4].try_into().unwrap());
                unique(&mut records, (key, class), Some(offset));
            }
        }
        let mut relocations = HashMap::new();
        let mut binary_relocations = HashMap::new();
        let mut cursor = 0;
        while cursor < v.len() {
            let total = word(v, cursor + 4)? as usize;
            if total < 8 {
                return Err("invalid attribute chunk".into());
            }
            let chunk = region(v, cursor, total)?;
            if &chunk[..4] == b"NrtP" {
                // FE_ATTRIB pads NrtP by four zero bytes to a 16-byte boundary.
                let rows = chunk[8..].chunks_exact(12);
                if !rows.remainder().is_empty() && rows.remainder() != [0; 4] {
                    return Err("invalid attribute relocation stride".into());
                }
                let mut source = None;
                for row in rows {
                    let flags = word(row, 4)?;
                    if flags & 0xffff == 2 {
                        source = Some(flags >> 16);
                    }
                    if source == Some(0) && flags & 0xffff == 3 {
                        let slot = word(row, 0)? as usize;
                        let target = (flags == 0x10003)
                            .then(|| u32::from_le_bytes(row[8..].try_into().unwrap()) as usize);
                        unique(&mut relocations, slot, target);
                    }
                    if index_binary && source == Some(1) && flags & 0xffff == 3 {
                        let slot = word(row, 0)? as usize;
                        let target = (flags == 0x10003).then(|| {
                            u32::from_le_bytes(row[8..].try_into().unwrap()) as usize
                        });
                        unique(&mut binary_relocations, slot, target);
                    }
                }
            }
            cursor += total;
        }
        Ok(Self {
            a,
            a_start,
            v,
            records,
            relocations,
            binary_relocations,
        })
    }

    pub fn contains_record(&self, name: u32, class: u32) -> bool {
        self.records.contains_key(&(name, class))
    }

    pub(crate) fn collection_keys(&self, class: u32) -> Vec<u32> {
        let mut keys: Vec<_> = self.records.iter().filter_map(|(&(name, kind), &offset)| {
            (kind == class && offset.is_some_and(|offset| self.relocation(offset + 28).is_ok()))
                .then_some(name)
        }).collect();
        keys.sort_unstable();
        keys
    }

    pub(crate) fn record(&self, name: u32, class: u32) -> Result<usize> {
        match self.records.get(&(name, class)) {
            Some(Some(offset)) => Ok(*offset),
            Some(None) => Err("ambiguous attribute collection".into()),
            None => Err("attribute collection missing".into()),
        }
    }

    fn relocation(&self, slot: usize) -> Result<usize> {
        if word(self.v, slot)? != 0xeffe_cadd {
            return Err("unexpected class pointer placeholder".into());
        }
        match self.relocations.get(&slot) {
            Some(Some(offset)) => Ok(*offset),
            Some(None) => Err("unsupported or duplicate attribute relocation".into()),
            None => Err("attribute relocation missing".into()),
        }
    }

    pub(crate) fn relocated(&self, slot: usize, size: usize) -> Result<&'a [u8]> {
        region(self.a, self.relocation(slot)?, size)
    }

    /// Find a relocated field in the collection or its nearest ancestor.
    pub fn inherited_field(
        &self,
        name: u32,
        class: u32,
        field: u32,
        size: usize,
    ) -> Result<Option<&'a [u8]>> {
        self.inherited_slot(name, class, field)?
            .map(|slot| self.relocated(slot, size)).transpose()
    }

    /// Four-byte scalar stored directly in an attribute record.
    pub(crate) fn inherited_scalar(&self, name: u32, class: u32, field: u32) -> Result<Option<f32>> {
        Ok(self.inherited_word(name, class, field)?.map(f32::from_bits))
    }

    pub(crate) fn inherited_word(&self, name: u32, class: u32, field: u32) -> Result<Option<u32>> {
        self.inherited_slot(name, class, field)?
            .map(|slot| word(self.v, slot)).transpose()
    }

    fn inherited_slot(&self, mut name: u32, class: u32, field: u32) -> Result<Option<usize>> {
        for _ in 0..32 {
            let record = self.record(name, class)?;
            let count = word(self.v, record + 12)? as usize;
            let prefix = word(self.v, record + 24)? as usize;
            if count > 1024 || prefix > 1024 {
                return Err("attribute field cap exceeded".into());
            }
            let start = record + 32 + prefix * 4;
            let fields = region(self.v, start, count * 12)?;
            let mut matching = fields.chunks_exact(12).enumerate().filter_map(|(i, row)| {
                (u32::from_le_bytes(row[..4].try_into().unwrap()) == field)
                    .then_some(start + i * 12 + 4)
            });
            if let Some(slot) = matching.next() {
                if matching.next().is_some() {
                    return Err("duplicate inherited attribute field".into());
                }
                return Ok(Some(slot));
            }
            name = word(self.v, record + 8)?;
            if name == 0 {
                return Ok(None);
            }
        }
        Err("attribute ancestry is cyclic or exceeds the depth cap".into())
    }

    pub fn layout(&self, name: u32, class: u32, size: usize) -> Result<(&'a [u8], usize)> {
        let target = self.relocation(self.record(name, class)? + 28)?;
        Ok((region(self.a, target, size)?, self.a_start + target))
    }

    pub(crate) fn layout_string(&self, layout_file_offset: usize, field: usize) -> Result<&'a str> {
        let slot = layout_file_offset.checked_sub(self.a_start)
            .and_then(|layout| layout.checked_add(field)).ok_or("invalid binary layout offset")?;
        let offset = self.binary_relocations.get(&slot).and_then(|entry| *entry)
            .ok_or("missing or ambiguous binary string relocation")?;
        let string = self.a.get(offset..).ok_or("binary string outside carrier")?;
        let end = string.iter().position(|&byte| byte == 0).ok_or("unterminated binary string")?;
        Ok(std::str::from_utf8(&string[..end])?)
    }
}

pub fn record_layout(b: &[u8], name_hash: u32, class: u32, size: usize) -> Result<(&[u8], usize)> {
    if b.len() > 64 * 1024 * 1024 || b.get(..4) != Some(b"VPAK") || word(b, 4)? != 1 {
        return Err("unsupported attribute profile".into());
    }
    let a_start = word(b, 28)? as usize;
    let a = region(b, a_start, word(b, 20)? as usize)?;
    let v = region(b, word(b, 32)? as usize, word(b, 24)? as usize)?;
    let mut needle = name_hash.to_le_bytes().to_vec();
    needle.extend_from_slice(&class.to_le_bytes());
    let mut matches = v.windows(8).enumerate().filter(|(_, x)| *x == needle);
    let record = matches.next().ok_or("BMW class missing")?.0;
    if matches.next().is_some() {
        return Err("ambiguous BMW class".into());
    }
    let slot = record + 28;
    if word(v, slot)? != 0xeffecadd {
        return Err("unexpected class pointer placeholder".into());
    }
    let mut cursor = 0;
    let mut target = None;
    while cursor < v.len() {
        let total = word(v, cursor + 4)? as usize;
        if total < 8 {
            return Err("invalid attribute chunk".into());
        }
        let chunk = region(v, cursor, total)?;
        if &chunk[..4] == b"NrtP" {
            if !(total - 8).is_multiple_of(12) {
                return Err("invalid attribute relocation stride".into());
            }
            let mut source = None;
            for row in chunk[8..].chunks_exact(12) {
                let flags = word(row, 4)?;
                if flags & 0xffff == 2 {
                    source = Some(flags >> 16);
                }
                if source == Some(0)
                    && flags & 0xffff == 3
                    && word(row, 0)? as usize == slot
                    && (flags != 0x10003 || target.replace(word(row, 8)? as usize).is_some())
                {
                    return Err("unsupported or duplicate class relocation".into());
                }
            }
        }
        cursor += total;
    }
    let target = target.ok_or("BMW class relocation missing")?;
    Ok((region(a, target, size)?, a_start + target))
}
