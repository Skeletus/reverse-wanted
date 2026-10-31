//! Checked race BMW native rigid-body inputs. See analysis/m5/rigidbody-findings.md.
use std::error::Error;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Debug)]
pub(crate) struct NativeBodyProfile {
    pub mass: f32,
    pub half_extents: [f32; 3],
    pub local_inertia: [f32; 3],
    pub local_com: [f32; 3],
}

fn region(b: &[u8], p: usize, n: usize) -> Result<&[u8]> {
    b.get(p..p.checked_add(n).ok_or("native body region overflow")?)
        .ok_or_else(|| "native body region bounds".into())
}
fn word(b: &[u8], p: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(region(b, p, 4)?.try_into()?))
}
fn scalar(b: &[u8], p: usize) -> Result<f32> {
    let f = f32::from_bits(word(b, p)?);
    if !f.is_finite() {
        return Err("nonfinite native body value".into());
    }
    Ok(f)
}

struct Attributes<'a> {
    original: &'a [u8],
    a: &'a [u8],
    v: &'a [u8],
}
impl<'a> Attributes<'a> {
    fn new(b: &'a [u8]) -> Result<Self> {
        if b.len() > 64 * 1024 * 1024 || b.get(..4) != Some(b"VPAK") || word(b, 4)? != 1 {
            return Err("unsupported native body attributes".into());
        }
        let a_start = word(b, 28)? as usize;
        Ok(Self {
            original: b,
            a: region(b, a_start, word(b, 20)? as usize)?,
            v: region(b, word(b, 32)? as usize, word(b, 24)? as usize)?,
        })
    }
    fn record(&self, name: u32, class: u32) -> Result<usize> {
        let mut needle = name.to_le_bytes().to_vec();
        needle.extend_from_slice(&class.to_le_bytes());
        let mut matches = self.v.windows(8).enumerate().filter(|(_, x)| *x == needle);
        let result = matches
            .next()
            .ok_or("native body attribute record missing")?
            .0;
        if matches.next().is_some() {
            return Err("ambiguous native body attribute record".into());
        }
        region(self.v, result, 32)?;
        Ok(result)
    }
    fn relocation(&self, slot: usize) -> Result<usize> {
        if word(self.v, slot)? != 0xeffecadd {
            return Err("native body relocation placeholder".into());
        }
        let mut p = 0;
        let mut target = None;
        while p < self.v.len() {
            let size = word(self.v, p + 4)? as usize;
            if size < 8 {
                return Err("native body attribute chunk length".into());
            }
            let chunk = region(self.v, p, size)?;
            if &chunk[..4] == b"NrtP" {
                if !(size - 8).is_multiple_of(12) {
                    return Err("native body relocation stride".into());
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
                        return Err("unsupported native body relocation".into());
                    }
                }
            }
            p += size;
        }
        target.ok_or_else(|| "native body relocation missing".into())
    }
    fn fields(&self, record: usize) -> Result<Vec<(u32, usize, u32)>> {
        let count = word(self.v, record + 12)? as usize;
        let prefix = word(self.v, record + 24)? as usize;
        let start = record
            .checked_add(32)
            .and_then(|p| p.checked_add(prefix.checked_mul(4)?))
            .ok_or("native body fields overflow")?;
        region(
            self.v,
            start,
            count.checked_mul(12).ok_or("native body fields overflow")?,
        )?;
        (0..count)
            .map(|i| {
                let p = start + i * 12;
                Ok((word(self.v, p)?, p + 4, word(self.v, p + 8)?))
            })
            .collect()
    }
    fn bmw_com(&self) -> Result<([f32; 3], usize)> {
        const RACERS: u32 = 0xa6abc921;
        const PVEHICLE: u32 = 0x4a97ec8f;
        const SPECS: u32 = 0x7c90bb38;
        let bmw = self.record(0x4e085fb3, PVEHICLE)?;
        if word(self.v, bmw + 8)? != RACERS || self.fields(bmw)?.iter().any(|r| r.0 == SPECS) {
            return Err("unsupported BMW rigidbodyspecs inheritance".into());
        }
        let racers = self.record(RACERS, PVEHICLE)?;
        let fields = self.fields(racers)?;
        let matching: Vec<_> = fields.iter().filter(|r| r.0 == SPECS).collect();
        if matching.len() != 1 || matching[0].2 != 7 {
            return Err("unsupported racer rigidbodyspecs reference".into());
        }
        let reference = self.relocation(matching[0].1)?;
        if word(self.a, reference)? != SPECS || word(self.a, reference + 4)? != RACERS {
            return Err("unexpected racer rigidbodyspecs identity".into());
        }
        let (layout, offset) =
            crate::powertrain::record_layout(self.original, RACERS, SPECS, 0x9c)?;
        let com = [
            scalar(layout, 0x90)?,
            scalar(layout, 0x94)?,
            scalar(layout, 0x98)?,
        ];
        Ok((com, offset))
    }
}

fn collision_model(b: &[u8], key: u32) -> Result<([i16; 3], usize)> {
    if b.len() > 64 * 1024 * 1024 {
        return Err("native collision container too large".into());
    }
    let mut p = 0;
    let mut found = None;
    while p < b.len() {
        let size = word(b, p + 4)? as usize;
        region(b, p + 8, size)?;
        let end = p + 8 + size;
        if word(b, p)? == 0x8003b900 {
            let mut child = p + 8;
            while child < end {
                let length = word(b, child + 4)? as usize;
                let stop = child
                    .checked_add(8)
                    .and_then(|v| v.checked_add(length))
                    .ok_or("collision chunk overflow")?;
                if stop > end {
                    return Err("collision child crosses parent".into());
                }
                if word(b, child)? == 0x3b901 {
                    let base = child
                        .checked_add(0x17)
                        .ok_or("collision alignment overflow")?
                        & !15;
                    if base + 16 > stop {
                        return Err("collision model header bounds".into());
                    }
                    if word(b, base)? == key {
                        let count = word(b, base + 4)? as usize;
                        let records_end = base
                            .checked_add(16)
                            .and_then(|v| v.checked_add(count.checked_mul(0x30)?))
                            .ok_or("collision record overflow")?;
                        if count == 0 || records_end > stop || found.is_some() {
                            return Err("invalid or ambiguous collision model records".into());
                        }
                        let first = base + 16;
                        let raw = region(b, first + 16, 6)?;
                        let values = std::array::from_fn(|i| {
                            i16::from_le_bytes([raw[i * 2], raw[i * 2 + 1]])
                        });
                        found = Some((values, first));
                    }
                }
                child = stop;
            }
        }
        p = end;
    }
    found.ok_or_else(|| "BMW native collision model missing".into())
}

pub(crate) fn read(attributes: &[u8], global_b: &[u8]) -> Result<(NativeBodyProfile, String)> {
    let (pvehicle, offset) = crate::powertrain::layout(attributes, 0x4a97ec8f, 0x3c)?;
    let key = word(pvehicle, 0x18)?;
    let mass = scalar(pvehicle, 0x38)?;
    let scales = [
        scalar(pvehicle, 0)?,
        scalar(pvehicle, 4)?,
        scalar(pvehicle, 8)?,
    ];
    let (encoded, model_offset) = collision_model(global_b, key)?;
    let half_extents = nfsmw_vehicle::native_rigidbody::native_model_half_extents(encoded);
    if mass <= 0. || half_extents.iter().chain(scales.iter()).any(|v| *v <= 0.) {
        return Err("invalid native body mass/extents/inertia scale".into());
    }
    let local_inertia =
        nfsmw_vehicle::native_rigidbody::native_racer_inertia(mass, half_extents, scales);
    if local_inertia.iter().any(|v| !v.is_finite() || *v <= 0.) {
        return Err("invalid native body inertia".into());
    }
    let (local_com, com_offset) = Attributes::new(attributes)?.bmw_com()?;
    let profile = NativeBodyProfile {
        mass,
        half_extents,
        local_inertia,
        local_com,
    };
    let report = format!("Native BMW body: pvehicle layout {offset:#x}, collision key {key:#x}, GLOBALB model record {model_offset:#x}; signed bounds {encoded:?}, half-extents {half_extents:?}. Mass {mass}, inertia scales {scales:?}, local inertia {local_inertia:?}; inherited racers rigidbodyspecs layout {com_offset:#x}, initial local COM {local_com:?}. Consumers 0x689820/0x685240/0x6e8f50/0x6b59f0; x87 bit parity and matched driving parity unmeasured.\n");
    Ok((profile, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_collision_is_rejected() {
        assert!(collision_model(&[], 1).is_err());
        assert!(collision_model(&[0; 7], 1).is_err());
        let mut b = vec![0; 16];
        b[..4].copy_from_slice(&0x8003b900u32.to_le_bytes());
        b[4..8].copy_from_slice(&8u32.to_le_bytes());
        b[12..16].copy_from_slice(&100u32.to_le_bytes());
        assert!(collision_model(&b, 1).is_err());
    }
    #[test]
    #[ignore = "requires original NFS_MW_ROOT assets"]
    fn original_bmw_native_body_and_invalid_models() {
        let root =
            std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT"));
        let attributes = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
        let global_b = std::fs::read(root.join("GLOBAL/GLOBALB.BUN")).unwrap();
        let (profile, report) = read(&attributes, &global_b).unwrap();
        assert_eq!(profile.mass, 1300.);
        assert_eq!(profile.local_com, [0.; 3]);
        assert_eq!(
            profile.half_extents,
            nfsmw_vehicle::native_rigidbody::native_model_half_extents([938, 621, 2284])
        );
        assert!((profile.local_inertia[1] - 5283.6343).abs() < 0.001);
        assert!(report.contains("0x2340b0"));
        let (_, record) = collision_model(&global_b, 0xcae3e635).unwrap();
        let mut broken = global_b.clone();
        broken[record - 12..record - 8].copy_from_slice(&0u32.to_le_bytes());
        assert!(read(&attributes, &broken).is_err());
        let mut broken = global_b;
        broken[record + 16..record + 18].copy_from_slice(&(-1i16).to_le_bytes());
        assert!(read(&attributes, &broken).is_err());
    }
}
