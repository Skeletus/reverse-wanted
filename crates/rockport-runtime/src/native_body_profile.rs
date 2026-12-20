//! Checked race BMW native rigid-body inputs. See analysis/m5/rigidbody-findings.md.
use glam::{Quat, Vec3};
use nfsmw_vehicle::static_collision::Primitive;
use std::error::Error;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Debug)]
pub(crate) struct NativeBodyProfile {
    pub mass: f32,
    pub half_extents: [f32; 3],
    pub local_inertia: [f32; 3],
    pub prop_collision_response: nfsmw_vehicle::dynamic_props::CollisionResponse,
    pub local_com: [f32; 3],
    /// Original world-contact child volumes (672050 -> 66a890 -> 6a6da0).
    pub collision_primitives: Vec<Primitive>,
    pub ground_probes: Vec<Vec3>,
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

pub(crate) fn collision_model(b: &[u8], key: u32) -> Result<([i16; 3], usize, usize, usize)> {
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
                        found = Some((values, first, count, stop));
                    }
                }
                child = stop;
            }
        }
        p = end;
    }
    found.ok_or_else(|| "BMW native collision model missing".into())
}

fn signed_word(b: &[u8], offset: usize) -> Result<i16> {
    Ok(i16::from_le_bytes(region(b, offset, 2)?.try_into()?))
}

pub(crate) struct FifthWheel {
    /// Root center and socket marker in model space, before the Z reflection.
    pub origin: Vec3,
    pub marker: Vec3,
    pub basis: Quat,
    /// Matching 0x100 / 0x200 limit records in pitch, yaw order.
    stops: [(u32, f32); 2],
}

impl FifthWheel {
    pub fn limits(&self, trailer: &Self) -> Result<[f32; 2]> {
        let mut limits = [0.; 2];
        for (i, &(key, angle)) in self.stops.iter().enumerate() {
            if key == 0 || angle <= 0. || !trailer.stops.iter().any(|stop| stop.0 == key) {
                return Err("unmatched fifth-wheel stop".into());
            }
            limits[i] = angle;
        }
        Ok(limits)
    }
}

pub(crate) fn fifth_wheel(
    global: &[u8],
    first: usize,
    count: usize,
    flag: u16,
) -> Result<FifthWheel> {
    // 0x6718f0 filters direct children by 5THWHEEL and tractor/trailer role.
    let parent = region(global, first, 0x30)?;
    let start = usize::try_from(signed_word(parent, 0x1e)?)?;
    let end = start + usize::from(parent[0x16]);
    if end > count {
        return Err("fifth-wheel child list outside model".into());
    }
    let mut point = None;
    for child in start..end {
        let record = region(global, first + child * 0x30, 0x30)?;
        let flags = u16::from_le_bytes(record[14..16].try_into()?);
        if flags & flag != 0 && word(record, 0x28)? == 0x3c74d344 {
            let xyz = |r: &[u8], p| -> Result<Vec3> {
                Ok(Vec3::new(signed_word(r, p)? as f32, signed_word(r, p + 2)? as f32,
                    signed_word(r, p + 4)? as f32) * 0.001)
            };
            let q = Quat::from_xyzw(signed_word(record, 0)? as f32, signed_word(record, 2)? as f32,
                signed_word(record, 4)? as f32, signed_word(record, 6)? as f32);
            if q.length_squared() < 1. {
                return Err("invalid fifth-wheel orientation".into());
            }
            let basis = q.normalize().conjugate();
            let origin = xyz(parent, 0x18)?;
            let marker = xyz(record, 0x18)?;
            // The joint takes body-local +8 XYZ. The marker at +0x18 is
            // already in model axes, including the rotated CMT socket.
            if (origin + basis * xyz(record, 8)?).distance(marker) > 0.003 {
                return Err("inconsistent fifth-wheel coordinate frames".into());
            }
            let first_stop = usize::try_from(signed_word(record, 0x1e)?)?;
            let end_stop = first_stop + usize::from(record[0x16]);
            if end_stop > count {
                return Err("fifth-wheel stops outside model".into());
            }
            let mut stops = [(0, 0.); 2];
            for i in first_stop..end_stop {
                let stop = region(global, first + i * 0x30, 0x30)?;
                let key = word(stop, 0x28)?;
                let flags = signed_word(stop, 14)? as u16;
                if flag == 0x800 && flags & 0x1000 != 0 {
                    let slot = stops.iter_mut().find(|s| s.0 == 0).ok_or("too many trailer stops")?;
                    *slot = (key, 0.);
                } else if flag == 0x400 && flags & 0x300 != 0 {
                    // 0x671f54 / 0x671fe9 -> 0x5cb5d0 -> 0x45ded0.
                    let size = xyz(stop, 16)?;
                    let ticks = crate::native_chase::native_atan(2. * size.y, size.x);
                    let axis = usize::from(flags & 0x200 != 0);
                    stops[axis] = (key, ticks as f32 * (std::f32::consts::TAU / 65536.));
                }
            }
            let candidate = FifthWheel { origin, marker, basis, stops };
            if point.replace(candidate).is_some() {
                return Err("ambiguous fifth-wheel child".into());
            }
        }
    }
    point.ok_or_else(|| "original fifth-wheel child absent".into())
}

/// 66a730 selects the extra point list by the signed byte at child +0x17.
/// The BMW's child list is already in body space (66a890 child branch).
pub(crate) fn ground_probes(model: &[u8], count: usize) -> Result<Vec<Vec3>> {
    let parent = region(model, 0, 0x30)?;
    let start = usize::try_from(signed_word(parent, 0x1e)?)?;
    let end = start + usize::from(parent[0x16]);
    if end > count {
        return Err("collision child index outside model".into());
    }
    let mut lists = count * 0x30;
    let list_count = word(model, lists)? as usize;
    lists += 0x10;
    let mut probes = Vec::new();
    for index in 0..list_count {
        let len = word(model, lists)? as usize;
        let points = lists + 0x10;
        let bytes = len
            .checked_mul(0x10)
            .ok_or("ground probe list size overflow")?;
        region(model, points, bytes)?;
        for child in start..end {
            let record = region(model, child * 0x30, 0x30)?;
            if record[0xe] & 0x30 != 0x10 || usize::from(record[0x17]) != index {
                continue;
            }
            if len == 0 || len > 16 || !probes.is_empty() {
                return Err("unsupported BMW ground probe layout".into());
            }
            for offset in (points..points + bytes).step_by(0x10) {
                probes.push(Vec3::new(
                    scalar(model, offset)?,
                    scalar(model, offset + 4)?,
                    scalar(model, offset + 8)?,
                ));
            }
        }
        lists = points + bytes;
    }
    if probes.is_empty() {
        return Err("BMW ground probe list missing".into());
    }
    Ok(probes)
}

/// Decode world-contact children only. Raw flag2 maps to runtime flag1;
/// raw flag1 disables participation and raw flag20 excludes child construction.
/// The separately registered extra mesh (flag10) is not relabeled a body volume.
pub(crate) fn world_primitives(b: &[u8], first: usize, count: usize, padding: Vec3) -> Result<Vec<Primitive>> {
    let parent = region(b, first, 0x30)?;
    let child_count = parent[0x16] as usize;
    let child_start = signed_word(parent, 0x1e)?;
    if child_count == 0 || child_start < 0 {
        return Err("BMW world collision child list absent".into());
    }
    let start = child_start as usize;
    let end = start
        .checked_add(child_count)
        .ok_or("collision child index overflow")?;
    if end > count {
        return Err("collision child index outside model".into());
    }
    let mut result = Vec::new();
    for index in start..end {
        let record = region(b, first + index * 0x30, 0x30)?;
        let flags = u16::from_le_bytes(record[14..16].try_into()?);
        if flags & 2 == 0 || flags & (1 | 0x20) != 0 {
            continue;
        }
        let center = Vec3::new(
            signed_word(record, 8)? as f32 * 0.001,
            signed_word(record, 10)? as f32 * 0.001,
            signed_word(record, 12)? as f32 * 0.001,
        );
        if flags & 0x40 != 0 {
            let half = Vec3::new(
                signed_word(record, 16)? as f32 * 0.001,
                signed_word(record, 18)? as f32 * 0.001,
                signed_word(record, 20)? as f32 * 0.001,
            ) + padding;
            // Original float896ab8 = 1/32767, x/y/z/w packed quaternion.
            let q = Quat::from_xyzw(
                signed_word(record, 0)? as f32 / 32767.,
                signed_word(record, 2)? as f32 / 32767.,
                signed_word(record, 4)? as f32 / 32767.,
                signed_word(record, 6)? as f32 / 32767.,
            );
            if !half.is_finite() || half.min_element() <= 0. || q.length_squared() < 1e-8 {
                return Err("invalid BMW child box".into());
            }
            result.push(Primitive::Box {
                center,
                rotation: q.normalize(),
                half,
            });
        } else if flags & 0x80 != 0 {
            // 66a890 passes the float at+20, not the quantized extent, to
            // 6a6da0 ->699e50. Retain the full original sphere radius precision.
            let radius = scalar(record, 0x20)?;
            if radius <= 0. {
                return Err("invalid BMW child sphere".into());
            }
            result.push(Primitive::Sphere { center, radius });
        } else {
            return Err("unsupported BMW world-contact child primitive".into());
        }
    }
    if result.is_empty() {
        return Err("BMW has no supported world-contact child primitives".into());
    }
    Ok(result)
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
    let (encoded, model_offset, model_count, model_end) = collision_model(global_b, key)?;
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
    let (specs, _) = crate::powertrain::record_layout(attributes, 0xa6abc921, 0x7c90bb38, 0x40)?;
    // 698650 calls the dynamic-pair +38 hook (6982a0), which copies these
    // contact inertia coefficients. The static-wall +34 hook is distinct.
    let prop_collision_response = nfsmw_vehicle::dynamic_props::CollisionResponse {
        inertia_scale: Vec3::new(
            scalar(specs, 0x30)?,
            scalar(specs, 0x34)?,
            scalar(specs, 0x38)?,
        ),
    };
    if !prop_collision_response.valid_for_inertia(local_inertia) || scalar(specs, 0x3c)? != 0. {
        return Err("unsupported racer dynamic-contact response".into());
    }
    let padding = Vec3::new(scalar(specs, 0)?, scalar(specs, 4)?, scalar(specs, 8)?);
    let collision_primitives = world_primitives(global_b, model_offset, model_count, padding)?;
    let primitive_count = collision_primitives.len();
    let profile = NativeBodyProfile {
        mass,
        half_extents,
        local_inertia,
        prop_collision_response,
        local_com,
        collision_primitives,
        ground_probes: ground_probes(&global_b[model_offset..model_end], model_count)?,
    };
    let report = format!("Native BMW body: pvehicle layout {offset:#x}, collision key {key:#x}, GLOBALB model record {model_offset:#x}; signed bounds {encoded:?}, half-extents {half_extents:?}. Mass {mass}, inertia scales {scales:?}, local inertia {local_inertia:?}; inherited racers rigidbodyspecs layout {com_offset:#x}, initial local COM {local_com:?}. {primitive_count} original world-contact child primitives; box padding {padding:?}. Consumers 0x689820/0x685240/0x6e8f50/0x6b59f0/0x672050/0x66a890/0x6a6da0; x87 bit parity and matched driving parity unmeasured.\n");
    let report = format!("{report}Dynamic-pair collision inertia coefficients {:?} from inherited rigidbodyspecs +0x30/+0x34/+0x38 (6982a0 -> 488f70); driving inertia and static-wall response unchanged.\n", prop_collision_response.inertia_scale.to_array());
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
        assert_eq!(
            profile.prop_collision_response.inertia_scale,
            Vec3::new(4., 15., 3.)
        );
        let (_, response_offset) =
            crate::powertrain::record_layout(&attributes, 0xa6abc921, 0x7c90bb38, 0x40).unwrap();
        for (field, value) in [
            (0x30, 0_f32),
            (0x34, f32::NAN),
            (0x38, -1.),
            (0x3c, 0.5),
            (0x34, f32::MAX),
        ] {
            let mut invalid = attributes.clone();
            invalid[response_offset + field..response_offset + field + 4]
                .copy_from_slice(&value.to_le_bytes());
            assert!(read(&invalid, &global_b).is_err());
        }
        assert_eq!(profile.local_com, [0.; 3]);
        assert_eq!(
            profile.half_extents,
            nfsmw_vehicle::native_rigidbody::native_model_half_extents([938, 621, 2284])
        );
        assert!((profile.local_inertia[1] - 5283.6343).abs() < 0.001);
        assert!(report.contains("0x2340b0"));
        assert_eq!(profile.collision_primitives.len(), 8);
        assert_eq!(
            profile
                .collision_primitives
                .iter()
                .filter(|p| matches!(p, Primitive::Box { .. }))
                .count(),
            2
        );
        assert_eq!(
            profile
                .collision_primitives
                .iter()
                .filter(|p| matches!(p, Primitive::Sphere { .. }))
                .count(),
            6
        );
        let (_, record, count, _) = collision_model(&global_b, 0xcae3e635).unwrap();
        assert_eq!(profile.ground_probes.len(), 16);
        assert_eq!(
            profile.ground_probes[0],
            Vec3::new(-0.7959075, 0.064247966, -2.2809117)
        );
        match profile.collision_primitives[2] {
            Primitive::Sphere { center, radius } => {
                assert_eq!(
                    radius.to_bits(),
                    word(&global_b, record + 3 * 0x30 + 0x20).unwrap()
                );
                assert_eq!(
                    center,
                    Vec3::new(747. * 0.001, -440. * 0.001, 2105. * 0.001)
                );
            }
            _ => panic!("expected first original sphere"),
        }
        let mut unknown = global_b.clone();
        unknown[record + 0x30 + 14..record + 0x30 + 16].copy_from_slice(&2u16.to_le_bytes());
        assert!(world_primitives(&unknown, record, count, Vec3::ZERO).is_err());
        let mut invalid_child = global_b.clone();
        invalid_child[record + 0x1e..record + 0x20].copy_from_slice(&9i16.to_le_bytes());
        assert!(world_primitives(&invalid_child, record, count, Vec3::ZERO).is_err());
        let mut broken = global_b.clone();
        broken[record - 12..record - 8].copy_from_slice(&0u32.to_le_bytes());
        assert!(read(&attributes, &broken).is_err());
        let mut broken = global_b;
        broken[record + 16..record + 18].copy_from_slice(&(-1i16).to_le_bytes());
        assert!(read(&attributes, &broken).is_err());
    }
}
