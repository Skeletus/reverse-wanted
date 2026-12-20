//! Original BMW SFXCTL_Shifting asset loader.
//! Evidence: vehicle-audio-mp3-mix-selected-shift.json; native 4e4fd0/453890.
//! Used only by the audio renderer; physical transmission data is unchanged.
use crate::audio_shift::ShiftProfile;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub(crate) struct LoadedShiftProfile {
    pub profile: ShiftProfile,
    pub class: u32,
    pub node: u32,
    pub description: String,
    pub envelope_lut: [i32; 513],
}
pub(crate) struct DecodedShiftProfile {
    pub profile: ShiftProfile,
    pub class: u32,
    pub node: u32,
    pub description: String,
}

type Result<T> = std::result::Result<T, String>;
type Link = (u32, usize);

fn region(bytes: &[u8], offset: usize, count: usize) -> Result<&[u8]> {
    bytes
        .get(
            offset
                ..offset
                    .checked_add(count)
                    .ok_or("shift asset offset overflow")?,
        )
        .ok_or_else(|| "shift asset outside original container".into())
}
fn word(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        region(bytes, offset, 4)?.try_into().unwrap(),
    ))
}

struct Vpak<'a> {
    sections: [&'a [u8]; 2],
    relocations: BTreeMap<Link, Link>,
}
#[derive(Clone, Copy)]
struct Field {
    immediate: u32,
    link: Option<Link>,
}
impl<'a> Vpak<'a> {
    fn new(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() > 64 * 1024 * 1024 || bytes.get(..4) != Some(b"VPAK") || word(bytes, 4)? != 1
        {
            return Err("unsupported original shift attribute carrier".into());
        }
        let a = region(bytes, word(bytes, 28)? as usize, word(bytes, 20)? as usize)?;
        let v = region(bytes, word(bytes, 32)? as usize, word(bytes, 24)? as usize)?;
        let mut relocations = BTreeMap::new();
        let mut cursor = 0;
        while cursor < v.len() {
            let total = word(v, cursor + 4)? as usize;
            if total < 8 {
                return Err("invalid shift attribute chunk".into());
            }
            let chunk = region(v, cursor, total)?;
            if chunk.get(..4) == Some(b"NrtP") {
                let mut source = None;
                let mut entries = chunk[8..].chunks_exact(12);
                for entry in &mut entries {
                    let flags = word(entry, 4)?;
                    if flags & 0xffff == 2 {
                        source = Some(flags >> 16);
                    } else if flags & 0xffff == 3 {
                        let src = source.ok_or("shift relocation lacks source section")?;
                        let target = flags >> 16;
                        if src > 1
                            || target > 1
                            || relocations
                                .insert(
                                    (src, word(entry, 0)? as usize),
                                    (target, word(entry, 8)? as usize),
                                )
                                .is_some()
                        {
                            return Err("unsupported or duplicate shift relocation".into());
                        }
                    }
                }
                if entries.remainder().iter().any(|&byte| byte != 0) {
                    return Err("nonzero shift relocation padding".into());
                }
            }
            cursor = cursor.checked_add(total).ok_or("shift chunk overflow")?;
        }
        Ok(Self {
            sections: [v, a],
            relocations,
        })
    }
    fn read(&self, link: Link, size: usize) -> Result<&'a [u8]> {
        let section = self
            .sections
            .get(link.0 as usize)
            .ok_or("unknown shift asset section")?;
        region(section, link.1, size)
    }
    fn record(&self, node: u32, class: u32) -> Result<usize> {
        let needle = [node.to_le_bytes(), class.to_le_bytes()].concat();
        let mut matches = self.sections[0]
            .windows(8)
            .enumerate()
            .filter(|(_, bytes)| *bytes == needle);
        let offset = matches.next().ok_or("original shift collection missing")?.0;
        if matches.next().is_some() {
            return Err("ambiguous original shift collection".into());
        }
        Ok(offset)
    }
    fn layout(&self, node: u32, class: u32, size: usize) -> Result<&'a [u8]> {
        let record = self.record(node, class)?;
        let link = *self
            .relocations
            .get(&(0, record + 28))
            .ok_or("original shift layout relocation missing")?;
        self.read(link, size)
    }
    fn field(&self, mut node: u32, class: u32, key: u32) -> Result<Field> {
        let v = self.sections[0];
        let mut seen = BTreeSet::new();
        while node != 0 {
            if !seen.insert(node) || seen.len() > 128 {
                return Err("shift attribute parent cycle".into());
            }
            let record = self.record(node, class)?;
            let count = word(v, record + 12)? as usize;
            let prefix = word(v, record + 24)? as usize;
            if count > 1024 || prefix > 1024 {
                return Err("shift field count exceeds bound".into());
            }
            let start = record + 32 + prefix * 4;
            let mut found = None;
            for (index, entry) in region(v, start, count * 12)?.chunks_exact(12).enumerate() {
                if word(entry, 0)? == key {
                    let field = Field {
                        immediate: word(entry, 4)?,
                        link: self.relocations.get(&(0, start + index * 12 + 4)).copied(),
                    };
                    if found.replace(field).is_some() {
                        return Err("duplicate original shift field".into());
                    }
                }
            }
            if let Some(field) = found {
                return Ok(field);
            }
            node = word(v, record + 8)?;
        }
        Err(format!(
            "original shift field {key:08x} missing from parent chain"
        ))
    }
    fn bytes(&self, field: Field, size: usize) -> Result<Vec<u8>> {
        if let Some(link) = field.link {
            return Ok(self.read(link, size)?.to_vec());
        }
        if size > 4 {
            return Err("unrelocated original shift object".into());
        }
        Ok(field.immediate.to_le_bytes()[..size].to_vec())
    }
    fn array(&self, field: Field, expected_stride: usize) -> Result<&'a [u8]> {
        let link = field
            .link
            .ok_or("original shift array relocation missing")?;
        let header = self.read(link, 8)?;
        let capacity = u16::from_le_bytes(header[..2].try_into().unwrap()) as usize;
        let count = u16::from_le_bytes(header[2..4].try_into().unwrap()) as usize;
        let stride = u16::from_le_bytes(header[4..6].try_into().unwrap()) as usize;
        let flags = u16::from_le_bytes(header[6..8].try_into().unwrap());
        if capacity > 1024 || count > capacity || stride != expected_stride || flags & 0x7fff != 0 {
            return Err("unsupported original shift array shape".into());
        }
        //453890: +8 plus an additional8 when header+6 bit8000 is set.
        let offset = 8 + usize::from((flags & 0x8000) >> 12);
        self.read(
            (
                link.0,
                link.1.checked_add(offset).ok_or("shift array overflow")?,
            ),
            count
                .checked_mul(stride)
                .ok_or("shift array size overflow")?,
        )
    }
}

fn curve(bytes: &[u8]) -> Result<[[f32; 4]; 4]> {
    if bytes.len() != 64 {
        return Err("original shift curve must contain four Vec4 records".into());
    }
    let mut value = [[0.; 4]; 4];
    for (index, word) in bytes.chunks_exact(4).enumerate() {
        let number = f32::from_le_bytes(word.try_into().unwrap());
        if !number.is_finite() {
            return Err("nonfinite original shift curve".into());
        }
        value[index / 4][index % 4] = number;
    }
    Ok(value)
}
fn pair(bytes: &[u8]) -> Result<[i16; 2]> {
    if bytes.len() != 4 {
        return Err("invalid original shift short-pair".into());
    }
    Ok([
        i16::from_le_bytes(bytes[..2].try_into().unwrap()),
        i16::from_le_bytes(bytes[2..].try_into().unwrap()),
    ])
}

pub(crate) fn decode(bytes: &[u8]) -> Result<DecodedShiftProfile> {
    let vpak = Vpak::new(bytes)?;
    let selector = vpak.field(0x4e08_5fb3, 0x4a97_ec8f, 0x8ae8_bee0)?;
    let refs = vpak.array(selector, 16)?;
    if refs.len() != 16 || word(refs, 12)? != 0 {
        return Err("BMW shift selection requires unresolved tuning-stage choice".into());
    }
    let class = word(refs, 0)?;
    let node = word(refs, 4)?;
    if class != 0xdb01_b754 || word(refs, 8)? != 0 {
        return Err("unsupported BMW audio shift reference".into());
    }
    let layout = vpak.layout(node, class, 0x58)?;
    let layout_words = std::array::from_fn(|index| {
        u32::from_le_bytes(layout[index * 4..index * 4 + 4].try_into().unwrap())
    });
    let upshift_curves = vpak
        .array(vpak.field(node, class, 0xf040_e6b0)?, 64)?
        .chunks_exact(64)
        .map(curve)
        .collect::<Result<Vec<_>>>()?;
    let upshift_pairs = vpak
        .array(vpak.field(node, class, 0xf2d9_0101)?, 4)?
        .chunks_exact(4)
        .map(pair)
        .collect::<Result<Vec<_>>>()?;
    if upshift_curves.is_empty() || upshift_curves.len() != upshift_pairs.len() {
        return Err("mismatched original upshift curve/pair arrays".into());
    }
    let final_upshift_curve = curve(&vpak.bytes(vpak.field(node, class, 0x68da_6275)?, 64)?)?;
    let final_upshift_pair = pair(&vpak.bytes(vpak.field(node, class, 0xcb89_b8c8)?, 4)?)?;
    let downshift_dip_rpm = word(&vpak.bytes(vpak.field(node, class, 0x3e1a_0db6)?, 4)?, 0)?;
    let description=format!("Original audio shifting class{class:08x}/node{node:08x}, pvehicle8ae8bee0 sole entry; {} original upshift curves, native0x58 layout. Audio-only parameters; physical transmission unchanged.",upshift_curves.len());
    Ok(DecodedShiftProfile {
        class,
        node,
        description,
        profile: ShiftProfile {
            layout_words,
            upshift_curves,
            upshift_pairs,
            final_upshift_curve,
            final_upshift_pair,
            downshift_dip_rpm,
        },
    })
}

pub(crate) fn load(root: &Path) -> Result<LoadedShiftProfile> {
    let path = root.join("GLOBAL/attributes.bin");
    let decoded =
        decode(&std::fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?)?;
    let bytes = crate::player_tables::read(root).map_err(|e| e.to_string())?;
    let envelope_lut = decode_envelope_lut(&bytes)?;
    Ok(LoadedShiftProfile {
        profile: decoded.profile,
        class: decoded.class,
        node: decoded.node,
        description: decoded.description,
        envelope_lut,
    })
}

fn decode_envelope_lut(bytes: &[u8]) -> Result<[i32; 513]> {
    if bytes.starts_with(b"RPT1") {
        return envelope_words(crate::player_tables::get(bytes, 0x8f1550, 513 * 4)?);
    }
    if bytes.len() > 64 * 1024 * 1024 || bytes.get(..2) != Some(b"MZ") {
        return Err("original shift SDK table requires PE32 image".into());
    }
    let pe = word(bytes, 0x3c)? as usize;
    if region(bytes, pe, 4)? != b"PE\0\0" {
        return Err("original shift SDK PE signature missing".into());
    }
    let coff = pe.checked_add(4).ok_or("shift SDK PE overflow")?;
    let machine = region(bytes, coff, 20)?;
    if machine[..2] != [0x4c, 0x01] {
        return Err("shift SDK image is not x86".into());
    }
    let count = u16::from_le_bytes(machine[2..4].try_into().unwrap()) as usize;
    let optional_size = u16::from_le_bytes(machine[16..18].try_into().unwrap()) as usize;
    if count > 128 {
        return Err("shift SDK section count exceeds bound".into());
    }
    let optional = region(bytes, coff + 20, optional_size)?;
    if optional.get(..2) != Some(&[0x0b, 0x01]) {
        return Err("shift SDK image is not PE32".into());
    }
    let base = word(optional, 28)?;
    let rva = 0x008f_1550u32
        .checked_sub(base)
        .ok_or("shift SDK table below image base")?;
    let mut raw = None;
    for section in region(bytes, coff + 20 + optional_size, count * 40)?.chunks_exact(40) {
        let begin = word(section, 12)?;
        let length = word(section, 16)?;
        if let Some(delta) = rva.checked_sub(begin) {
            if delta.checked_add(513 * 4).is_some_and(|end| end <= length) {
                let offset = (word(section, 20)? as usize)
                    .checked_add(delta as usize)
                    .ok_or("shift SDK raw offset overflow")?;
                if raw.replace(region(bytes, offset, 513 * 4)?).is_some() {
                    return Err("ambiguous shift SDK table section".into());
                }
            }
        }
    }
    let raw = raw.ok_or("original shift SDK table is unmapped")?;
    envelope_words(raw)
}

fn envelope_words(raw: &[u8]) -> Result<[i32; 513]> {
    let fingerprint = raw.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3)
    });
    if fingerprint != 0xbb5a_7289_9f90_e20b {
        return Err("original shift SDK table differs from verified513words".into());
    }
    Ok(std::array::from_fn(|index| {
        i32::from_le_bytes(raw[index * 4..index * 4 + 4].try_into().unwrap())
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_shift_carriers_fail() {
        for bytes in [vec![], vec![0; 64], b"VPAK".to_vec()] {
            assert!(decode(&bytes).is_err());
        }
    }
    #[test]
    fn shift_curve_and_pair_preserve_bits_and_sign() {
        let words = [
            0u32,
            0,
            0,
            0,
            0x3ef8_55d7,
            0xbe9e_e583,
            0,
            0,
            0x3eb4_e2df,
            0xbf69_ee58,
            0,
            0,
            0x3f80_0000,
            0xbf80_0000,
            0,
            0,
        ];
        let bytes: Vec<_> = words.into_iter().flat_map(u32::to_le_bytes).collect();
        let value = curve(&bytes).unwrap();
        assert_eq!(value[1][0].to_bits(), 0x3ef8_55d7);
        assert_eq!(value[1][1].to_bits(), 0xbe9e_e583);
        assert_eq!(pair(&[0xff, 0xff, 0x00, 0x80]).unwrap(), [-1, i16::MIN]);
        let mut invalid = bytes;
        invalid[..4].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(curve(&invalid).is_err());
    }
    #[test]
    #[ignore = "requires original NFS_MW_ROOT installation"]
    fn original_bmw_audio_shifting_uses_aligned_arrays() {
        let root =
            std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT"));
        let loaded = load(&root).unwrap();
        assert_eq!((loaded.class, loaded.node), (0xdb01_b754, 0x4013_b45d));
        assert!(loaded.description.contains("sole entry"));
        let profile = loaded.profile;
        assert_eq!(profile.layout_words[0x18 / 4], 1600);
        assert_eq!(profile.upshift_pairs, vec![[500, 220]]);
        assert_eq!(profile.final_upshift_pair, [200, 600]);
        assert_eq!(profile.upshift_curves[0][1][0].to_bits(), 0x3ef8_55d7);
        assert_eq!(profile.final_upshift_curve[1][1].to_bits(), 0x4001_1a7a);
        assert_eq!(profile.downshift_dip_rpm, 300);
        assert_eq!(loaded.envelope_lut[0], 32767);
        assert_eq!(loaded.envelope_lut[512], 0);
        assert!(crate::audio_shift::ShiftController::new(profile, loaded.envelope_lut).is_ok());
    }

    #[test]
    #[ignore = "requires original NFS_MW_ROOT installation"]
    fn original_bmw_audio_shift_progression_and_reset() {
        use crate::audio_shift::{ShiftController, ShiftInput};

        let root =
            std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT"));
        let loaded = load(&root).unwrap();
        let mut controller = ShiftController::new(loaded.profile, loaded.envelope_lut).unwrap();
        let input = ShiftInput {
            dt: 0.02,
            time_seconds: 0.,
            gear: 3,
            previous_gear: 2,
            control_rpm: 7000.,
            throttle_percent: 100.,
            engine_rpm: 7000.,
            previous_engine_rpm: 7000.,
            engine_throttle_percent: 100.,
            component_level: 0,
        };

        let mut current = input;
        let mut states = 0u32;
        let mut minimum_rpm = 10000f32;
        let mut final_curve_tick = None;
        for tick in 0..100 {
            current.time_seconds = tick as f32 * current.dt;
            let output = controller.step(current).unwrap();
            states |= 1 << output.state;
            minimum_rpm = minimum_rpm.min(if output.active {
                output.rpm
            } else {
                current.control_rpm
            });
            if output.transition == 2 {
                final_curve_tick = Some(tick);
            }
            current.previous_gear = current.gear;
            current.previous_engine_rpm = current.engine_rpm;
            current.engine_rpm = if output.active {
                output.rpm + 2. * output.rpm_oscillator
            } else {
                current.control_rpm
            };
        }
        assert_eq!(states & 0b111, 0b111); // Native ordinary upshift1 ->2 ->0.
        assert!((10..=12).contains(&final_curve_tick.unwrap()));
        assert!((6400.0..6600.0).contains(&minimum_rpm));
        // Native4bc0c0 completes when the460ms RPM modulation ends, even
        // though the selected final RPM curve lasts600ms.
        assert_eq!(controller.step(current).unwrap().state, 0);

        controller.reset();
        current = ShiftInput {
            previous_gear: 4,
            ..input
        };
        states = 0;
        for tick in 0..100 {
            current.time_seconds = tick as f32 * current.dt;
            let output = controller.step(current).unwrap();
            states |= 1 << output.state;
            current.previous_gear = current.gear;
            current.previous_engine_rpm = current.engine_rpm;
            current.engine_rpm = if output.active {
                output.rpm
            } else {
                current.control_rpm
            };
            current.engine_throttle_percent = if output.active {
                output.throttle_percent
            } else {
                current.throttle_percent
            };
            assert!((1000.0..10000.0).contains(&current.engine_rpm));
        }
        assert_eq!(states & 0xf1, 0xf1); // Original downshift4/5/6/7 ->0.
        assert_eq!(controller.step(current).unwrap().state, 0);

        // Reset during an active transition must clear its pending event,
        // oscillator state and gain, rather than resuming the old shift.
        controller.reset();
        assert_eq!(controller.step(input).unwrap().state, 1);
        controller.reset();
        let resting = controller
            .step(ShiftInput {
                previous_gear: input.gear,
                ..input
            })
            .unwrap();
        assert_eq!(resting.state, 0);
        assert!(!resting.active);
        assert!(!resting.scheduled_shift_event);
        assert_eq!(resting.oscillator_amplitudes, [0; 3]);
        assert_eq!(resting.rpm_oscillator, 0.);
        assert_eq!(resting.throttle_oscillator, 0.);
        assert_eq!(resting.gain_oscillator, 0.);
        assert_eq!(resting.engine_gain_q15, 32767);
        assert_eq!(controller.step(input).unwrap().state, 1);
    }
}
