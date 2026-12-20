//! Checked camerainfo references inherited by the original race BMW's ECAR.
//! Native selection:4713c0; original asset evidence:chase-camera-attributes.json.
use std::error::Error;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn word(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        bytes
            .get(offset..offset.checked_add(4).ok_or("camera attribute overflow")?)
            .ok_or("camera attribute bounds")?
            .try_into()?,
    ))
}
fn region(bytes: &[u8], offset: usize, size: usize) -> Result<&[u8]> {
    bytes
        .get(
            offset
                ..offset
                    .checked_add(size)
                    .ok_or("camera attribute range overflow")?,
        )
        .ok_or_else(|| "camera attribute range bounds".into())
}

struct Attributes<'a> {
    a: &'a [u8],
    v: &'a [u8],
}
impl<'a> Attributes<'a> {
    fn new(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() > 64 * 1024 * 1024 || bytes.get(..4) != Some(b"VPAK") || word(bytes, 4)? != 1
        {
            return Err("unsupported camera attribute container".into());
        }
        Ok(Self {
            a: region(bytes, word(bytes, 28)? as usize, word(bytes, 20)? as usize)?,
            v: region(bytes, word(bytes, 32)? as usize, word(bytes, 24)? as usize)?,
        })
    }
    fn resolve(&self, slot: usize, size: usize) -> Result<&'a [u8]> {
        if word(self.v, slot)? != 0xeffecadd {
            return Err("camera reference placeholder".into());
        }
        let mut cursor = 0;
        let mut target = None;
        while cursor < self.v.len() {
            let total = word(self.v, cursor + 4)? as usize;
            if total < 8 {
                return Err("invalid camera relocation chunk".into());
            }
            let chunk = region(self.v, cursor, total)?;
            if chunk.get(..4) == Some(b"NrtP") {
                if !(total - 8).is_multiple_of(12) {
                    return Err("camera relocation stride".into());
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
                        return Err("unsupported/duplicate camera reference relocation".into());
                    }
                }
            }
            cursor += total;
        }
        region(
            self.a,
            target.ok_or("camera reference relocation missing")?,
            size,
        )
    }
    fn record(&self, node: u32, class: u32) -> Result<usize> {
        let mut key = node.to_le_bytes().to_vec();
        key.extend(class.to_le_bytes());
        let mut matches = self
            .v
            .windows(8)
            .enumerate()
            .filter(|(_, window)| *window == key);
        let record = matches.next().ok_or("camera attribute record missing")?.0;
        if matches.next().is_some() {
            return Err("ambiguous camera attribute record".into());
        }
        if word(self.v, record + 28)? != 0xeffecadd {
            return Err("camera record layout placeholder".into());
        }
        Ok(record)
    }
    fn bmw_camera_reference(&self, field: u32) -> Result<(u32, Vec<u32>)> {
        let mut node = 0x4e085fb3;
        let mut chain = Vec::new();
        for _ in 0..32 {
            if node == 0 || chain.contains(&node) {
                return Err("missing/cyclic BMW camera inheritance".into());
            }
            chain.push(node);
            let record = self.record(node, 0xa5b543b7)?;
            let count = word(self.v, record + 12)? as usize;
            let prefix = word(self.v, record + 24)? as usize;
            if count > 1024 || prefix > 1024 {
                return Err("camera attribute field cap".into());
            }
            let start = record + 32 + prefix * 4;
            let fields = region(self.v, start, count * 12)?;
            let mut selected = None;
            for (index, row) in fields.chunks_exact(12).enumerate() {
                if word(row, 0)? == field && selected.replace(start + index * 12 + 4).is_some() {
                    return Err("duplicate ECAR camera field".into());
                }
            }
            if let Some(slot) = selected {
                let reference = self.resolve(slot, 12)?;
                if word(reference, 0)? != 0x93c171e4 || word(reference, 8)? != 0 {
                    return Err("unsupported BMW camerainfo reference".into());
                }
                return Ok((word(reference, 4)?, chain));
            }
            node = word(self.v, record + 8)?;
        }
        Err("BMW camera inheritance cap".into())
    }
}

fn float(bytes: &[u8], offset: usize) -> Result<f32> {
    let value = f32::from_bits(word(bytes, offset)?);
    if !value.is_finite() {
        return Err("nonfinite original camera parameter".into());
    }
    Ok(value)
}

pub(crate) struct CameraProfiles {
    pub close: crate::native_chase::ChaseProfile,
    pub far: crate::native_chase::ChaseProfile,
}

/// Ordinary single-player close/far plus mirrorView3 selects playstate1 and
/// arrayrow0:484c20 ->6cfa10 ->46afa0 ->4713c0. Row1 requires View2 as well.
pub(crate) fn read(bytes: &[u8]) -> Result<(CameraProfiles, String)> {
    let attributes = Attributes::new(bytes)?;
    let mut reports = Vec::new();
    let mut load = |index, field| -> Result<crate::native_chase::ChaseProfile> {
        let (node, chain) = attributes.bmw_camera_reference(field)?;
        let (layout, file_offset) =
            crate::powertrain::record_layout(bytes, node, 0x93c171e4, 0x78)?;
        for offset in [0, 0x10, 0x20, 0x30, 0x40, 0x50] {
            if word(layout, offset)? != 0x00020002 || word(layout, offset + 4)? != 4 {
                return Err("unsupported original camerainfo float array".into());
            }
        }
        if word(layout, 0x64)? != 0x00020002 || word(layout, 0x68)? != 1 || layout[0x6c] > 1 {
            return Err("unsupported original camerainfo flag array".into());
        }
        let profile = crate::native_chase::ChaseProfile {
            index,
            distance: float(layout, 0x28)?,
            lateral_offset: float(layout, 0x18)?,
            height: float(layout, 0x48)?,
            pitch_degrees: float(layout, 0x58)?,
            fov_degrees: float(layout, 0x38)?,
            acceleration_up: layout[0x6c] != 0,
        };
        if profile.distance >= 0.
            || profile.height <= 0.
            || !(1.0..179.).contains(&profile.fov_degrees)
        {
            return Err("unexpected original close/far camera profile".into());
        }
        reports.push(format!("Camera index{index}: ECAR field{field:#010x}, inherited through{chain:x?}; camerainfo node{node:#010x}, layout file{file_offset:#x}; {profile:?}; other state+dc parameter{}.\n",float(layout,8)?));
        Ok(profile)
    };
    let close = load(2, 0x0c2da793)?;
    let far = load(3, 0xccf03cb3)?;
    reports.push("Native4713c0 array row0: ordinary single-player close/far View1 plus mirrorView3 selects playstate1 through6cfa10/46afa0; row1 requires View2 as well. Original profile values are loaded from installed ATTRIBUTES.BIN, not inferred from video. Camera distance uses the ordinary state+c4 divisor1; event modifiers remain isolated.\n".into());
    Ok((CameraProfiles { close, far }, reports.concat()))
}

fn mapped_executable(bytes: &[u8], address: u32, size: usize) -> Result<&[u8]> {
    if bytes.starts_with(b"RPT1") {
        return Ok(crate::player_tables::get(bytes, address, size)?);
    }
    if bytes.len() > 128 * 1024 * 1024 || bytes.get(..2) != Some(b"MZ") {
        return Err("unsupported camera executable image".into());
    }
    let pe = word(bytes, 0x3c)? as usize;
    if region(bytes, pe, 4)? != b"PE\0\0" || word(bytes, pe + 52)? != 0x400000 {
        return Err("unsupported camera PE header/image base".into());
    }
    let short = |offset| -> Result<usize> {
        Ok(u16::from_le_bytes(region(bytes, offset, 2)?.try_into()?) as usize)
    };
    let count = short(pe + 6)?;
    if count > 96 {
        return Err("camera PE section cap".into());
    }
    let sections = pe + 24 + short(pe + 20)?;
    let rva = address
        .checked_sub(0x400000)
        .ok_or("camera address below image")?;
    for index in 0..count {
        let section = sections + index * 40;
        let base = word(bytes, section + 12)?;
        let length = word(bytes, section + 16)?;
        if rva >= base && u64::from(rva) + size as u64 <= u64::from(base) + u64::from(length) {
            let offset = u64::from(word(bytes, section + 20)?) + u64::from(rva - base);
            return region(bytes, usize::try_from(offset)?, size);
        }
    }
    Err("camera executable address is not file backed".into())
}

/// Original static speed-response keyframes used by47d3c0->46f2b0.
/// This reads the installed executable's initial data. Runtime modifications to
/// this writable data have not been ruled out through matched original traces.
pub(crate) fn read_response_keys(bytes: &[u8], index: usize) -> Result<[[f32; 44]; 2]> {
    if !matches!(index, 2 | 3) {
        return Err("only recovered close/far camera keys supported".into());
    }
    let descriptor = mapped_executable(bytes, 0x8ee040 + u32::try_from(index)? * 20, 20)?;
    if word(descriptor, 0)? != 2
        || float(descriptor, 4)? != 0.
        || float(descriptor, 8)? != 1.
        || float(descriptor, 12)? != 1.
    {
        return Err("unsupported original camera response descriptor".into());
    }
    let data = mapped_executable(bytes, word(descriptor, 16)?, 2 * 44 * 4)?;
    let mut keys = [[0.; 44]; 2];
    for (row_index, row) in keys.iter_mut().enumerate() {
        for (index, value) in row.iter_mut().enumerate() {
            *value = float(data, (row_index * 44 + index) * 4)?;
        }
    }
    Ok(keys)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_camera_profile_is_rejected() {
        assert!(read(&[]).is_err());
        assert!(read(&[0; 128]).is_err());
        assert!(read_response_keys(&[], 3).is_err());
        assert!(read_response_keys(&[], 0).is_err());
    }
    #[test]
    #[ignore = "requires original installed assets"]
    fn original_race_camera_refs_and_source_mutation() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("NFS_MW_ROOT");
        let mut bytes =
            std::fs::read(std::path::Path::new(&root).join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let (profiles, report) = read(&bytes).unwrap();
        assert_eq!(profiles.close.index, 2);
        assert_eq!(profiles.far.index, 3);
        assert!((profiles.close.distance + 4.7).abs() < 1e-5);
        assert!((profiles.far.distance + 5.436).abs() < 1e-5);
        assert_eq!(profiles.close.fov_degrees, 78.);
        assert_eq!(profiles.far.fov_degrees, 90.);
        assert!(report.contains("0x18ec50c6"));
        let (_, offset) =
            crate::powertrain::record_layout(&bytes, 0x18ec50c6, 0x93c171e4, 0x78).unwrap();
        bytes[offset + 0x28..offset + 0x2c].copy_from_slice(&(-6.25f32).to_le_bytes());
        assert_eq!(read(&bytes).unwrap().0.far.distance, -6.25);
        bytes[offset + 0x38..offset + 0x3c].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(read(&bytes).is_err());
    }
    #[test]
    #[ignore = "requires original installed executable"]
    fn original_camera_response_keys_are_read_from_file_backed_sections() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("NFS_MW_ROOT");
        let bytes = std::fs::read(std::path::Path::new(&root).join("speed.exe")).unwrap();
        for index in [2, 3] {
            let keys = read_response_keys(&bytes, index).unwrap();
            assert!(keys.into_iter().flatten().all(f32::is_finite));
            assert_ne!(keys[0], keys[1]);
        }
    }
}
