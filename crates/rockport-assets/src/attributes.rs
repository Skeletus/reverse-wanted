//! Narrow, checked reader for the two investigated BMW attribute layouts.
//! Native consumer: 0x75f5d0. Name hashes: 0x4549b0 -> 0x4517c0.
//! VPAK/NrtP relocation roles are cross-validated asset observations, not a
//! general VLT implementation. See analysis/m1-viewer/assembly-attributes.json.
use std::error::Error;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug)]
pub struct Wheels {
    pub vectors: [[f32; 4]; 4],
    pub layout_offset: usize,
    pub ride_heights: [f32; 2],
}
fn word(b: &[u8], p: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        b.get(p..p.checked_add(4).ok_or("offset overflow")?)
            .ok_or("attribute word out of bounds")?
            .try_into()?,
    ))
}
fn region(b: &[u8], p: usize, n: usize) -> Result<&[u8]> {
    b.get(p..p.checked_add(n).ok_or("attribute range overflow")?)
        .ok_or_else(|| "attribute range out of bounds".into())
}
pub fn wheels(b: &[u8], car: &str) -> Result<Wheels> {
    let key: u32 = match car {
        "BMWM3GTR" => 0xcd88083f,
        "BMWM3GTRE46" => 0x4e085fb3,
        _ => return Err("unsupported attribute car".into()),
    };
    if b.len() > 64 * 1024 * 1024 || b.get(..4) != Some(b"VPAK") || word(b, 4)? != 1 {
        return Err("unsupported attribute container".into());
    }
    let a_start = word(b, 28)? as usize;
    let a = region(b, a_start, word(b, 20)? as usize)?;
    let second = region(b, word(b, 32)? as usize, word(b, 24)? as usize)?;
    let mut needle = key.to_le_bytes().to_vec();
    needle.extend_from_slice(&0xa5b543b7u32.to_le_bytes());
    let mut matches = second.windows(8).enumerate().filter(|(_, w)| *w == needle);
    let record = matches.next().ok_or("BMW attribute record missing")?.0;
    if matches.next().is_some() {
        return Err("ambiguous BMW attribute record".into());
    }
    let slot = record + 0x1c;
    if word(second, slot)? != 0xeffecadd {
        return Err("unexpected attribute pointer placeholder".into());
    }
    let resolve = |slot: usize| -> Result<usize> {
        let mut cursor = 0;
        let mut layout = None;
        while cursor < second.len() {
            let total = word(second, cursor + 4)? as usize;
            if total < 8 {
                return Err("invalid attribute chunk size".into());
            }
            let chunk = region(second, cursor, total)?;
            if &chunk[..4] == b"NrtP" {
                if !(total - 8).is_multiple_of(12) {
                    return Err("invalid relocation stride".into());
                }
                // Type-2 tuples select source section: 1=BIN/A, 0=VLT/B.
                // Identical source offsets in different sections are distinct.
                let mut source_section = None;
                for r in chunk[8..].chunks_exact(12) {
                    let flags = word(r, 4)?;
                    if flags & 0xffff == 2 {
                        source_section = Some(flags >> 16);
                    }
                    if source_section == Some(0)
                        && flags & 0xffff == 3
                        && word(r, 0)? as usize == slot
                        && (word(r, 4)? != 0x10003
                            || layout.replace(word(r, 8)? as usize).is_some())
                    {
                        return Err("unsupported/duplicate BMW relocation".into());
                    }
                }
            }
            cursor += total;
        }
        layout.ok_or_else(|| "BMW attribute relocation missing".into())
    };
    let offset = resolve(slot)?;
    let data = region(a, offset, 0x50)?;
    let mut vectors = [[0.0; 4]; 4];
    for (i, v) in vectors.iter_mut().enumerate() {
        for (j, f) in v.iter_mut().enumerate() {
            *f = f32::from_bits(word(data, 0x10 + i * 16 + j * 4)?);
        }
        if !v.iter().all(|f| f.is_finite())
            || v[..3].iter().any(|f| f.abs() > 10.0)
            || !(0.1..1.0).contains(&v[3])
        {
            return Err("invalid wheel vector/radius".into());
        }
    }
    // Native 0x737ad0 adds field 0x8d5beb72[index >> 1] to wheel Z.
    // The two sampled records contain a local two-float array override.
    let field_count = word(second, record + 0xc)? as usize;
    let prefix_count = word(second, record + 0x18)? as usize;
    if field_count > 1024 || prefix_count > 1024 {
        return Err("attribute field cap exceeded".into());
    }
    let field_start = record + 0x20 + prefix_count * 4;
    let fields = region(second, field_start, field_count * 12)?;
    let mut height_slot = None;
    for (i, field) in fields.chunks_exact(12).enumerate() {
        if word(field, 0)? == 0x8d5beb72 && height_slot.replace(field_start + i * 12 + 4).is_some()
        {
            return Err("duplicate wheel height field".into());
        }
    }
    let height_data = region(
        a,
        resolve(height_slot.ok_or("wheel height field absent")?)?,
        16,
    )?;
    if word(height_data, 0)? != 0x00020002 || word(height_data, 4)? != 4 {
        return Err("unsupported wheel height array".into());
    }
    let ride_heights = [
        f32::from_bits(word(height_data, 8)?),
        f32::from_bits(word(height_data, 12)?),
    ];
    if !ride_heights.iter().all(|h| h.is_finite() && h.abs() < 1.0) {
        return Err("invalid wheel heights".into());
    }
    for (i, v) in vectors.iter_mut().enumerate() {
        v[2] += ride_heights[i >> 1];
    }
    Ok(Wheels {
        vectors,
        layout_offset: a_start + offset,
        ride_heights,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn truncated_and_unknown_profiles_fail() {
        assert!(wheels(&[], "BMWM3GTR").is_err());
        assert!(wheels(&[0; 64], "BMWM3GTR").is_err());
        assert!(wheels(b"VPAK", "OTHER").is_err());
    }
    #[test]
    #[ignore = "requires original installation via NFS_MW_ROOT"]
    fn original_bmw_layouts_resolve_across_pointer_sections() {
        let root =
            std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT"));
        let b = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
        let race = wheels(&b, "BMWM3GTRE46").unwrap();
        let road = wheels(&b, "BMWM3GTR").unwrap();
        assert_eq!(race.layout_offset, 0x3ce70);
        assert_eq!(road.layout_offset, 0x3dc10);
        assert!((race.vectors[0][0] - 1.6).abs() < 1e-6);
        assert!((road.vectors[0][0] - 1.615).abs() < 1e-6);
        assert_eq!(race.ride_heights, [0.27; 2]);
        assert_eq!(road.ride_heights, [0.21; 2]);
        assert_eq!(race.vectors[0][2], 0.27);
        for w in [race, road] {
            assert_eq!(w.vectors[0][1], -w.vectors[1][1]);
            assert_eq!(w.vectors[2][1], -w.vectors[3][1]);
        }
    }
}
