//! Race BMW base powertrain profile. Native consumers 0x672fe0, 0x691d40,
//! 0x691ac0 and 0x6af740; see analysis/m3/native-findings.md.
//! Container relocation rules reuse the M1 checked VPAK profile.
use std::error::Error;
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
pub fn record_layout(
    b: &[u8],
    name_hash: u32,
    class: u32,
    size: usize,
) -> Result<(&[u8], usize)> {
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
