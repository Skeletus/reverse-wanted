//! Data-only sampling of PC FEng Scrp tracks. Does not dispatch events or messages.
use super::{f32le, tagged, u32le, Error, Object, Result};

#[derive(Debug, Clone)]
pub struct Script {
    pub hash: u32,
    pub duration_ms: u32,
    pub looping: bool,
    /// Optional Sc link. Callers decide whether to continue into this script.
    pub next_hash: Option<u32>,
    tracks: Vec<Track>,
}

#[derive(Debug, Clone)]
struct Track {
    target: u32,
    keys: Vec<Key>,
}

#[derive(Debug, Clone)]
struct Key {
    time_ms: u32,
    value: [f32; 4],
}

fn section<'a>(data: &mut &'a [u8]) -> Result<(&'a [u8], &'a [u8])> {
    let size = u32le(data, 4)? as usize;
    let (body, rest) = data[8..]
        .split_at_checked(size)
        .ok_or(Error("FEng script section outside parent"))?;
    let tag = &data[..4];
    *data = rest;
    Ok((tag, body))
}

/// Read only this object's scripts from the same uncompressed package passed to parse.
/// Scrp sections follow ObjD, inside the enclosing FObj section.
pub fn scripts(package_bytes: &[u8], object: &Object) -> Result<Vec<Script>> {
    if package_bytes.len() > 4 * 1024 * 1024 || !package_bytes.starts_with(b"FEn\xe7") {
        return Err(Error("unsupported FEng package"));
    }
    let start = object
        .offset
        .checked_sub(16)
        .ok_or(Error("invalid FEng object offset"))?;
    let mut data = package_bytes
        .get(start..)
        .ok_or(Error("FEng object outside package"))?;
    let (tag, mut body) = section(&mut data)?;
    if tag != b"FOb\xea" {
        return Err(Error("missing FEng object container"));
    }
    let (tag, properties) = section(&mut body)?;
    let op = tagged(properties, b"OP\x10\0")?.ok_or(Error("missing FEng object id"))?;
    if tag != b"ObjD" || u32le(op, 0)? != object.id {
        return Err(Error("mismatched FEng script owner"));
    }
    let mut result = Vec::new();
    while !body.is_empty() {
        let (tag, data) = section(&mut body)?;
        if tag == b"Scrp" {
            if result.len() >= 256 {
                return Err(Error("too many FEng scripts"));
            }
            result.push(parse_script(data)?);
        }
    }
    Ok(result)
}

fn property<'a>(data: &mut &'a [u8], tag: &[u8; 2], size: Option<usize>) -> Result<&'a [u8]> {
    let header = data
        .get(..4)
        .ok_or(Error("truncated FEng script property"))?;
    let n = u16::from_le_bytes([header[2], header[3]]) as usize;
    if &header[..2] != tag || size.is_some_and(|expected| n != expected) {
        return Err(Error("invalid FEng script property"));
    }
    let (body, rest) = data[4..]
        .split_at_checked(n)
        .ok_or(Error("truncated FEng script data"))?;
    *data = rest;
    Ok(body)
}

fn parse_script(mut data: &[u8]) -> Result<Script> {
    let header = property(&mut data, b"Sh", Some(16))?;
    let count = u32le(header, 12)?;
    if count > 32 {
        return Err(Error("too many FEng tracks"));
    }
    let next_hash = if data.starts_with(b"Sc") {
        Some(u32le(property(&mut data, b"Sc", Some(4))?, 0)?)
    } else {
        None
    };
    let mut tracks = Vec::new();
    for _ in 0..count {
        let format = property(&mut data, b"FI", Some(8))?;
        let target = u32le(property(&mut data, b"To", Some(4))?, 0)?;
        let keys = property(&mut data, b"Kd", None)?;
        tracks.push(track(
            target,
            u16::from_le_bytes([format[0], format[1]]),
            keys,
        )?);
    }
    // EV contains message records, never executable code.
    if data.starts_with(b"EV") && property(&mut data, b"EV", None)?.len() % 12 != 0 {
        return Err(Error("invalid FEng event array"));
    }
    if !data.is_empty() {
        return Err(Error("unexpected FEng script data"));
    }
    Ok(Script {
        hash: u32le(header, 0)?,
        duration_ms: u32le(header, 4)?,
        looping: u32le(header, 8)? != 0,
        next_hash,
        tracks,
    })
}

fn track(target: u32, format: u16, bytes: &[u8]) -> Result<Track> {
    // To is a word offset in the SA attribute block. The second FI byte gives the width.
    let components = match (target, format) {
        (0, 0x1006) | (10, 0x1005) => 4,
        (4 | 7 | 14, 0x0c04) => 3,
        (17 | 19, 0x0803) => 2,
        _ => return Err(Error("unsupported FEng track format")),
    };
    let stride = (components + 1) * 4;
    if bytes.len() % stride != 0 || u32le(bytes, 0)? != u32::MAX {
        return Err(Error("invalid FEng key array"));
    }
    // The -1 record is a constant if no timed keys follow. Timed vectors/colors
    // are deltas from this reference (not cumulative), rotations are quaternions.
    let mut reference = [0.; 4];
    let mut keys = Vec::new();
    for (index, row) in bytes.chunks_exact(stride).enumerate() {
        let mut value = [0.; 4];
        for i in 0..components {
            let offset = 4 + 4 * i;
            let v = if target == 0 {
                u32le(row, offset)? as i32 as f32
            } else {
                f32le(row, offset)?
            };
            value[i] = if target == 10 { v } else { reference[i] + v };
            if !value[i].is_finite() {
                return Err(Error("nonfinite FEng key"));
            }
        }
        if index == 0 && bytes.len() > stride {
            reference = value;
            continue;
        }
        let time_ms = if index == 0 { 0 } else { u32le(row, 0)? };
        if time_ms > i32::MAX as u32 || keys.last().is_some_and(|k: &Key| k.time_ms >= time_ms) {
            return Err(Error("invalid FEng key times"));
        }
        keys.push(Key { time_ms, value });
    }
    Ok(Track { target, keys })
}

impl Track {
    fn sample(&self, time: f64) -> [f32; 4] {
        let i = self.keys.partition_point(|k| f64::from(k.time_ms) <= time);
        if i == 0 {
            return self.keys[0].value;
        }
        let a = &self.keys[i - 1];
        let Some(b) = self.keys.get(i) else {
            return a.value;
        };
        let t = (time - f64::from(a.time_ms)) / f64::from(b.time_ms - a.time_ms);
        std::array::from_fn(|j| {
            let start = f64::from(a.value[j]);
            (start + (f64::from(b.value[j]) - start) * t) as f32
        })
    }
}

impl Script {
    /// Sample one script in local seconds, wrapping loops and holding completed
    /// poses. For images the scale fields describe UV tiling. The signed
    /// image_size fields control quad dimensions, including mirroring.
    /// Rotation, clip data, message dispatch and script chaining are left alone.
    pub fn sample(&self, elapsed_seconds: f32, base: &Object) -> Object {
        let duration = f64::from(self.duration_ms);
        let ms = if elapsed_seconds.is_finite() {
            f64::from(elapsed_seconds.max(0.)) * 1000.
        } else {
            0.
        };
        let time = if self.looping && duration > 0. {
            ms % duration
        } else {
            ms.min(duration)
        };
        let mut out = base.clone();
        for track in &self.tracks {
            let v = track.sample(time);
            match track.target {
                0 => out.color = v.map(|x| x.round().clamp(0., 255.) as u8),
                7 => out.position.copy_from_slice(&v[..3]),
                14 => {
                    if let Some(size) = &mut out.image_size {
                        size.copy_from_slice(&v[..2]);
                        if let Some(extra) = &mut out.image_extra {
                            extra[0] = v[2];
                        }
                    } else {
                        out.scale.copy_from_slice(&v[..3]);
                    }
                }
                17 => {
                    if let Some(extra) = &mut out.image_extra {
                        extra[1..].copy_from_slice(&v[..2]);
                    }
                }
                19 => out.scale[..2].copy_from_slice(&v[..2]),
                _ => {}
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feng::parse;

    fn words(values: &[i32]) -> Vec<u8> {
        values.iter().copied().flat_map(i32::to_le_bytes).collect()
    }

    #[test]
    fn signed_keys_are_relative_to_the_reference_and_hold_their_endpoints() {
        let data = words(&[-1, 5, 6, 7, 200, 10, -2, 3, 2, -180, 30, 2, 1, -2, -20]);
        let t = track(0, 0x1006, &data).unwrap();
        assert_eq!(t.sample(0.), [3., 9., 9., 20.]);
        assert_eq!(t.sample(20.), [5., 8., 7., 100.]);
        assert_eq!(t.sample(40.), [7., 7., 5., 180.]);
        let c = track(7, 0x0c04, &words(&[-1, 0, 1f32.to_bits() as i32, 0])).unwrap();
        assert_eq!(c.sample(999.), [0., 1., 0., 0.]);
    }

    #[test]
    fn rejects_truncation_bad_times_and_nonfinite_tracks() {
        let mut data = b"Sh\x10\0".to_vec();
        data.extend(words(&[1234, 500, 1, 1]));
        data.extend(b"FI\x08\0");
        data.extend(words(&[0x1011006, 500]));
        data.extend(b"To\x04\0\0\0\0\0Kd\x14\0");
        data.extend(words(&[-1, 7, 8, 9, 10]));
        assert!(parse_script(&data).unwrap().looping);
        for n in 0..data.len() {
            assert!(parse_script(&data[..n]).is_err());
        }
        assert!(track(0, 0x1006, &[]).is_err());
        assert!(track(0, 0x1006, &words(&[0; 5])).is_err());
        assert!(track(
            0,
            0x1006,
            &words(&[-1, 1, 2, 3, 4, 5, 0, 0, 0, 0, 4, 0, 0, 0, 0])
        )
        .is_err());
        assert!(track(7, 0x0c04, &words(&[-1, 0, i32::MAX, 0])).is_err());
    }

    #[test]
    #[ignore = "requires installed original assets via NFS_MW_ROOT"]
    fn original_pursuit_scripts_and_text() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let d = std::fs::read(root.join("GLOBAL/InGameB.bun")).unwrap();
        let mut found = false;
        crate::chunk::walk(&d, 16, 100000, |c, _| {
            if c.id != 0x30203 || !c.payload.windows(19).any(|x| x == b"HUD_SingleRace.fng\0") {
                return Ok(());
            }
            found = true;
            let p = parse(c.payload)?;
            let mut total = 0;
            for obj in &p.objects {
                total += scripts(c.payload, obj)?.len();
            }
            assert_eq!(total, 686);
            let get = |id| p.objects.iter().find(|o| o.id == id).unwrap();
            let script = |id, hash| {
                scripts(c.payload, get(id))
                    .unwrap()
                    .into_iter()
                    .find(|s| s.hash == hash)
                    .unwrap()
            };
            let appear = script(1010305, 0x5079c8f8);
            let leave = script(1010305, 0x033113ac);
            assert_eq!(appear.duration_ms, 300);
            let group = get(1010305);
            assert_eq!(appear.sample(0., group).color[3], 0);
            assert_eq!(appear.sample(0.15, group).color[3], 128);
            assert_eq!(appear.sample(1., group).color[3], 255);
            assert_eq!(leave.sample(1., group).color[3], 0);
            let label = get(1010309);
            assert_eq!(label.string_key, Some(0x85f3fdc4));
            let alert = script(label.id, 0x026ded57);
            assert!(alert.looping);
            assert_eq!(alert.duration_ms, 200);
            assert_eq!(alert.sample(0.3, label).color, [66, 242, 195, 255]);
            let pulse = script(1011613, 0x026ded57).sample(0.2, get(1011613));
            assert_eq!(pulse.position[..2], [73., 12.]);
            assert_eq!(pulse.scale[..2], [1.1, 1.1]);
            let entry = script(959690, 0x5079c8f8);
            let icon = script(956698, 0x5079c8f8);
            assert_eq!(icon.sample(0., get(956698)).image_size, Some([20., 20.]));
            assert_eq!(icon.sample(1., get(956698)).image_size, Some([46., 46.]));
            let backing = script(1011461, 0x5079c8f8).sample(0., get(1011461));
            assert_eq!(backing.image_size, Some([256., 32.]));
            assert_eq!(backing.scale[..2], [1., 2.]);
            assert_eq!(backing.image_extra.unwrap()[2], 0.59375);
            assert_eq!(entry.next_hash, Some(leave.hash));
            assert_eq!(entry.sample(0., get(959690)).position[1], -150.);
            assert_eq!(entry.sample(2., get(959690)).position[1], -138.);
            Ok(())
        })
        .unwrap();
        assert!(found);
    }
}
