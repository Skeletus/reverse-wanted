//! Read-only original GIN engine recordings and their two native seek tables.
//!
//! Container framing is corroborated by vgmstream's `src/meta/gin.c`. GIN
//! floating predictor history is recovered from speed.exe 4e1070, coefficients
//! 8efe10/20 and residual table 8efe30 (19 bytes / 32 samples). PCM quantization
//! belongs to native grain read 4e1740, not this decoder. f64 intermediates
//! approximate x87 extended precision; original f32 sample stores are preserved.
use std::{fs, path::Path};

#[derive(Debug)]
pub struct Gin {
    pub min_rpm: f32,
    pub max_rpm: f32,
    pub sample_rate: u32,
    pub pcm: Vec<f32>,
    /// Original A + 1 entries: RPM-to-sample-position map (4e1350).
    pub rpm_sample_positions: Vec<u32>,
    /// Original B + 1 entries: engine-cycle/sample positions (4e14c0).
    pub cycle_sample_positions: Vec<u32>,
}

fn word(data: &[u8], offset: usize) -> Result<u32, String> {
    let bytes = data
        .get(offset..offset + 4)
        .ok_or_else(|| "Truncated original audio header/table".to_string())?;
    Ok(u32::from_le_bytes(bytes.try_into().unwrap()))
}

pub fn load_gin(path: &Path) -> Result<Gin, String> {
    let size = fs::metadata(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .len();
    if size > 16 * 1024 * 1024 {
        return Err("Original GIN exceeds bounded decoder size".into());
    }
    decode_gin(&fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?)
}

pub fn decode_gin(data: &[u8]) -> Result<Gin, String> {
    if data.get(..8) != Some(b"Gnsu20\0\0") {
        return Err("Unsupported original GIN header (expected Gnsu20)".into());
    }
    let min_rpm = f32::from_bits(word(data, 8)?);
    let max_rpm = f32::from_bits(word(data, 12)?);
    let count_a = word(data, 16)? as usize;
    let count_b = word(data, 20)? as usize;
    let sample_count = word(data, 24)? as usize;
    let sample_rate = word(data, 28)?;
    if !min_rpm.is_finite()
        || !max_rpm.is_finite()
        || min_rpm <= 0.0
        || max_rpm <= min_rpm
        || count_a == 0
        || count_b == 0
        || count_a > 65536
        || count_b > 65536
        || sample_count == 0
        || sample_count > 8 * 1024 * 1024
        || !(8000..=192000).contains(&sample_rate)
    {
        return Err("Invalid/bounded GIN metadata".into());
    }
    let start = 32 + (count_a + count_b + 2) * 4;
    let compressed_bytes = sample_count.div_ceil(32) * 19;
    let frames = data
        .get(start..start + compressed_bytes)
        .ok_or_else(|| "Truncated original EA-XAS v0 sample frames".to_string())?;
    let table = |offset: usize, count: usize, allow_reverse: bool| -> Result<Vec<u32>, String> {
        let values: Vec<u32> = (0..=count)
            .map(|i| word(data, offset + i * 4))
            .collect::<Result<_, _>>()?;
        let increasing = values.windows(2).all(|pair| pair[0] <= pair[1]);
        let decreasing = allow_reverse && values.windows(2).all(|pair| pair[0] >= pair[1]);
        if (!increasing && !decreasing) || values.iter().any(|&p| p as usize > sample_count) {
            return Err("Nonmonotone/out-of-range original GIN seek table".into());
        }
        Ok(values)
    };
    let rpm_sample_positions = table(32, count_a, true)?;
    let cycle_sample_positions = table(32 + (count_a + 1) * 4, count_b, false)?;
    let mut pcm = Vec::with_capacity(sample_count);
    for frame in frames.chunks_exact(19) {
        let header = u32::from_le_bytes(frame[..4].try_into().unwrap());
        let predictor = (header & 15) as usize;
        if predictor >= 4 {
            return Err("Unsupported EA-XAS v0 predictor".into());
        }
        let coefficients: [f32; 2] = [
            [0.0, 0.0],
            [0.9375, 0.0],
            [1.796875, -0.8125],
            [1.53125, -0.859375],
        ][predictor];
        let mut hist2 = f32::from((header as u16 & 0xfff0) as i16);
        let mut hist1 = f32::from(((header >> 16) as u16 & 0xfff0) as i16);
        let shift = (header >> 16) & 15;
        for sample in [hist2, hist1] {
            if pcm.len() < sample_count {
                pcm.push(sample / 32768.0);
            }
        }
        let residual = |nibble: u8| -> f64 {
            // Exact native table: shift rows 13..15 contain zeros.
            if shift > 12 {
                0.0
            } else {
                f64::from(((u16::from(nibble) << 12) as i16) >> shift)
            }
        };
        for byte in &frame[4..] {
            // 4e1114 uses FST (keeps the wide first result on x87) and
            // 4e1124 multiplies that result for the second sample before
            // storing both as f32. The next pair reads stored f32 history.
            let first = (f64::from(hist2) * f64::from(coefficients[1]) + residual(byte >> 4))
                + f64::from(hist1) * f64::from(coefficients[0]);
            let second = (f64::from(hist1) * f64::from(coefficients[1]) + residual(byte & 15))
                + first * f64::from(coefficients[0]);
            for sample in [first as f32, second as f32] {
                if pcm.len() < sample_count {
                    pcm.push(sample / 32768.0);
                }
            }
            hist2 = first as f32;
            hist1 = second as f32;
        }
    }
    Ok(Gin {
        min_rpm,
        max_rpm,
        sample_rate,
        pcm,
        rpm_sample_positions,
        cycle_sample_positions,
    })
}

#[derive(Debug)]
pub struct BankSample {
    /// Embedded BNKl index, including the original empty index zero.
    pub index: usize,
    pub sample_rate: u32,
    pub pcm: Vec<f32>,
    /// Half-open original sample region. No invented loop boundary.
    pub loop_region: Option<(usize, usize)>,
}

#[derive(Debug)]
pub struct EngineAudioProfile {
    pub node: u32,
    pub name: String,
    pub acceleration: Gin,
    pub deceleration: Gin,
    pub bank: Vec<BankSample>,
    /// Original 0xa4-byte engineaudio layout; offsets retain original meaning.
    pub layout_words: [u32; 41],
    pub acceleration_file: String,
    pub deceleration_file: String,
    pub bank_file: String,
    pub idle_accel_level: f32,
    pub sparse_e3836473: u32,
    /// Sparse07e3c833: four vec4 control points. Native73dab0 consumes only Y.
    /// Player EAXTunerCar type2 applies this before the1000..10000 RPM domain.
    pub player_rpm_curve: [f32; 4],
}

/// Resolve the playable BMW's installed base pvehicle audio reference. Original
/// bytes point at `tvr_cerb`; native 4d5a90/4d5a10 clamps this one-element array
/// to zero. The career-start child inherits that reference. Native4b9cd0 can
/// substitute the first resident profile from914618/914620; those globals are
/// a resource list, not a proven debug override. This single-car host does not
/// emulate the original multi-resource residency policy.
pub fn load_bmw_profile(root: &Path) -> Result<EngineAudioProfile, String> {
    let data = read_attributes(root)?;
    let v = AudioVlt::parse(&data)?;
    let record = v.record(0x4e08_5fb3, 0x4a97_ec8f)?;
    let count = word(v.v, record + 12)? as usize;
    let prefix = word(v.v, record + 24)? as usize;
    if count > 1024 || prefix > 1024 {
        return Err("Invalid BMW pvehicle record bounds".into());
    }
    let mut selected = None;
    for field in (record + 32 + prefix * 4..record + 32 + prefix * 4 + count * 12).step_by(12) {
        if word(v.v, field)? == 0x50ea_b0e6 {
            let array = v.resolve(0, field + 4, 20)?;
            if v.a.get(array..array + 8) != Some(&[1, 0, 1, 0, 12, 0, 0, 0])
                || word(v.a, array + 8)? != 0x50ea_b0e6
            {
                return Err("Unexpected original BMW engineaudio ref array".into());
            }
            selected = Some(word(v.a, array + 12)?);
        }
    }
    let node = selected.ok_or("Missing original BMW pvehicle engineaudio reference")?;
    load_engine_profile_from_vlt(root, &v, node)
}

/// Explicit original node selection for recovered runtime overrides or analysis.
#[allow(dead_code)] // Retained analysis API; ordinary playable selection uses the BMW reference.
pub fn load_engine_profile(root: &Path, node: u32) -> Result<EngineAudioProfile, String> {
    let data = read_attributes(root)?;
    let v = AudioVlt::parse(&data)?;
    load_engine_profile_from_vlt(root, &v, node)
}

/// Existing reconstruction collision-material fallback. The original collection
/// is retained, and its actual audio class is inherited from original assets.
/// This does not resolve road-triangle material identity in the host world.
pub fn fallback_surface_class(root: &Path) -> Result<i32, String> {
    let data = read_attributes(root)?;
    let v = AudioVlt::parse(&data)?;
    Ok(v.inherited_word(0x90a4_d09a, 0xfb11_1fef, 0xd377_b339)? as i32)
}

fn read_attributes(root: &Path) -> Result<Vec<u8>, String> {
    let path = root.join("GLOBAL/ATTRIBUTES.BIN");
    if fs::metadata(&path).map_err(|e| e.to_string())?.len() > 64 * 1024 * 1024 {
        return Err("Audio attributes exceed bounded VPAK size".into());
    }
    fs::read(path).map_err(|e| e.to_string())
}

pub(crate) struct AudioVlt<'a> {
    pub(crate) a: &'a [u8],
    pub(crate) v: &'a [u8],
    relocations: std::collections::BTreeMap<(u32, usize), (u32, usize)>,
}

impl<'a> AudioVlt<'a> {
    pub(crate) fn parse(data: &'a [u8]) -> Result<Self, String> {
        if data.get(..8) != Some(b"VPAK\x01\0\0\0") {
            return Err("Unsupported original audio attributes VPAK".into());
        }
        let section = |size: usize, offset: usize| -> Result<&[u8], String> {
            let start = word(data, offset)? as usize;
            let length = word(data, size)? as usize;
            data.get(start..start.checked_add(length).ok_or("VPAK section overflow")?)
                .ok_or_else(|| "VPAK audio section outside input".into())
        };
        let a = section(20, 28)?;
        let v = section(24, 32)?;
        let mut relocations = std::collections::BTreeMap::new();
        let mut cursor = 0;
        while cursor < v.len() {
            let length = word(v, cursor + 4)? as usize;
            if length < 8 || cursor + length > v.len() {
                return Err("Invalid original audio VLT chunk bounds".into());
            }
            if &v[cursor..cursor + 4] == b"NrtP" {
                if !(length - 8).is_multiple_of(12) {
                    return Err("Invalid original audio relocation stride".into());
                }
                let mut section = None;
                for at in (cursor + 8..cursor + length).step_by(12) {
                    let slot = word(v, at)? as usize;
                    let flags = word(v, at + 4)?;
                    let target = word(v, at + 8)? as usize;
                    if flags & 65535 == 2 {
                        section = Some(flags >> 16);
                    } else if flags & 65535 == 3 {
                        let source = section.ok_or("Audio relocation missing section marker")?;
                        if relocations
                            .insert((source, slot), (flags >> 16, target))
                            .is_some()
                        {
                            return Err("Duplicate original audio relocation".into());
                        }
                    }
                }
            }
            cursor += length;
        }
        Ok(Self { a, v, relocations })
    }

    pub(crate) fn record(&self, node: u32, class: u32) -> Result<usize, String> {
        let mut needle = node.to_le_bytes().to_vec();
        needle.extend(class.to_le_bytes());
        let mut matches = self
            .v
            .windows(8)
            .enumerate()
            .filter_map(|(i, bytes)| (bytes == needle).then_some(i));
        let record = matches
            .next()
            .ok_or("Missing original vehicle audio attribute record")?;
        if matches.next().is_some() || word(self.v, record + 28)? != 0xeffe_cadd {
            return Err("Ambiguous original vehicle audio record".into());
        }
        Ok(record)
    }

    pub(crate) fn resolve(&self, section: u32, slot: usize, size: usize) -> Result<usize, String> {
        let &(target_section, target) = self
            .relocations
            .get(&(section, slot))
            .ok_or("Missing original audio relocation")?;
        if target_section != 1
            || target
                .checked_add(size)
                .is_none_or(|end| end > self.a.len())
        {
            return Err("Original audio relocation outside attribute section".into());
        }
        Ok(target)
    }

    fn string(&self, slot: usize) -> Result<String, String> {
        let target = self.resolve(1, slot, 1)?;
        let tail = &self.a[target..];
        let end = tail
            .iter()
            .position(|&b| b == 0)
            .ok_or("Unterminated original audio filename")?;
        if end == 0 || end > 255 || tail[..end].iter().any(|&b| !(32..127).contains(&b)) {
            return Err("Invalid original audio filename".into());
        }
        String::from_utf8(tail[..end].to_vec()).map_err(|e| e.to_string())
    }

    fn inherited_word(&self, mut node: u32, class: u32, key: u32) -> Result<u32, String> {
        let mut seen = std::collections::BTreeSet::new();
        while node != 0 && seen.len() < 64 && seen.insert(node) {
            let record = self.record(node, class)?;
            let count = word(self.v, record + 12)? as usize;
            let prefix = word(self.v, record + 24)? as usize;
            if count > 1024 || prefix > 1024 {
                return Err("Invalid original engineaudio field bounds".into());
            }
            for at in (record + 32 + prefix * 4..record + 32 + prefix * 4 + count * 12).step_by(12)
            {
                if word(self.v, at)? == key {
                    let value = word(self.v, at + 4)?;
                    return if value == 0xeffe_cadd {
                        word(self.a, self.resolve(0, at + 4, 4)?)
                    } else {
                        Ok(value)
                    };
                }
            }
            node = word(self.v, record + 8)?;
        }
        Err(format!(
            "Missing/cyclic original engineaudio field {key:08x}"
        ))
    }

    fn inherited_rpm_curve(&self, mut node: u32) -> Result<[f32; 4], String> {
        let mut seen = std::collections::BTreeSet::new();
        while node != 0 && seen.len() < 64 && seen.insert(node) {
            let record = self.record(node, 0x50ea_b0e6)?;
            let count = word(self.v, record + 12)? as usize;
            let prefix = word(self.v, record + 24)? as usize;
            if count > 1024 || prefix > 1024 {
                return Err("Invalid original RPM curve field bounds".into());
            }
            for at in (record + 32 + prefix * 4..record + 32 + prefix * 4 + count * 12).step_by(12)
            {
                if word(self.v, at)? == 0x07e3_c833 {
                    let data = self.resolve(0, at + 4, 64)?;
                    let mut values = [0.; 4];
                    for (i, value) in values.iter_mut().enumerate() {
                        *value = f32::from_bits(word(self.a, data + 4 + i * 16)?);
                    }
                    if !values.iter().all(|v| v.is_finite()) {
                        return Err("Nonfinite original player RPM curve".into());
                    }
                    return Ok(values);
                }
            }
            node = word(self.v, record + 8)?;
        }
        Err("Missing/cyclic original player RPM curve07e3c833".into())
    }
}

fn load_engine_profile_from_vlt(
    root: &Path,
    v: &AudioVlt<'_>,
    node: u32,
) -> Result<EngineAudioProfile, String> {
    let record = v.record(node, 0x50ea_b0e6)?;
    let layout = v.resolve(0, record + 28, 0xa4)?;
    let deceleration_file = v.string(layout + 0xc)?;
    let bank_file = v.string(layout + 0x1c)?;
    let acceleration_file = v.string(layout + 0x2c)?;
    let name = v.string(layout + 0x3c)?;
    let idle_accel_level = f32::from_bits(v.inherited_word(node, 0x50ea_b0e6, 0x38af_e02e)?);
    let sparse_e3836473 = v.inherited_word(node, 0x50ea_b0e6, 0xe383_6473)?;
    let player_rpm_curve = v.inherited_rpm_curve(node)?;
    if !idle_accel_level.is_finite() {
        return Err("Invalid original engineaudio idle acceleration level".into());
    }
    let engine_root = root.join("SOUND/ENGINE");
    for file in [&deceleration_file, &bank_file, &acceleration_file] {
        if file.contains(['/', '\\', ':']) || file == "." || file == ".." {
            return Err("Original audio filename is not a single relative component".into());
        }
    }
    let mut layout_words = [0; 41];
    for (index, value) in layout_words.iter_mut().enumerate() {
        *value = word(v.a, layout + index * 4)?;
    }
    Ok(EngineAudioProfile {
        node,
        name,
        acceleration: load_gin(&engine_root.join(&acceleration_file))?,
        deceleration: load_gin(&engine_root.join(&deceleration_file))?,
        bank: load_engine_abk(&engine_root.join(&bank_file))?,
        layout_words,
        acceleration_file,
        deceleration_file,
        bank_file,
        idle_accel_level,
        sparse_e3836473,
        player_rpm_curve,
    })
}

pub fn load_abk(path: &Path) -> Result<Vec<BankSample>, String> {
    load_bank_with_decoder(path, false)
}

/// Original SDK828ce9 floating EA-XA path for the configured engine bank.
/// Keep the existing tire decoder unchanged during this engine-audio correction.
pub(crate) fn load_engine_abk(path: &Path) -> Result<Vec<BankSample>, String> {
    load_bank_with_decoder(path, true)
}

pub(crate) fn read_abk(path: &Path) -> Result<Vec<u8>, String> {
    let size = fs::metadata(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .len();
    if size > 16 * 1024 * 1024 {
        return Err("Original ABK exceeds bounded decoder size".into());
    }
    fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub(crate) struct AbkPlayer {
    pub index: usize,
    pub pitch_q12: Option<u16>,
}

/// Resolve a registered PC event's initial player selection. This reads
/// the ABKC graph's data tables without executing any controller code.
pub(crate) fn abk_player(
    bank: &[u8],
    name: &[u8],
    event: u32,
    player: usize,
) -> Option<AbkPlayer> {
    if bank.get(..4)? != b"ABKC" {
        return None;
    }
    let u32_at = |at: usize| -> Option<usize> {
        Some(u32::from_le_bytes(bank.get(at..at.checked_add(4)?)?.try_into().ok()?) as usize)
    };
    let registrations = u32_at(0x38)?;
    let count = u32_at(registrations)?;
    if count > 256 {
        return None;
    }
    for i in 0..count {
        let row = registrations.checked_add(4 + i * 12)?;
        let record = u32_at(row.checked_add(4)?)?;
        let ids = u32_at(record)?;
        let strings = record.checked_add(4)?;
        if ids != event as usize
            || bank.get(strings..strings.checked_add(name.len())?)? != name
        {
            continue;
        }
        // Event registration points four bytes into its ABK module descriptor.
        let module = u32_at(row)?.checked_sub(4)?;
        let controls = u32_at(module.checked_add(0x24)?)?;
        if player >= controls & 0xff {
            return None;
        }
        let data = u32_at(module.checked_add(0x2c)?)?;
        let graph_size = u32_at(module.checked_add(0x30)?)?;
        let relative = u32_at(module.checked_add(0x3c + player * 4)?)?;
        if relative.checked_add(0x18)? > graph_size {
            return None;
        }
        let node = data.checked_add(relative)?;
        let table = u32_at(node.checked_add(4)?)?;
        let selector = u32_at(node.checked_add(0x14)?)?;
        if selector >= u32_at(table)? {
            return None;
        }
        let index = u32_at(table.checked_add(8)?.checked_add(selector.checked_mul(12)?)?)?;
        // AEMS controls are (id, previous, current) triples after the
        // seven-word player header. Pitch is control 0, unity is 4096.
        let params = (u32_at(node.checked_add(12)?)? >> 16) & 0xff;
        let mut pitch_q12 = None;
        if relative.checked_add(28 + params * 12)? <= graph_size {
            for i in 0..params {
                let at = node.checked_add(28 + i * 12)?;
                if u32_at(at)? == 0 {
                    pitch_q12 = u16::try_from(u32_at(at.checked_add(8)?)?).ok();
                    break;
                }
            }
        }
        return Some(AbkPlayer { index, pitch_q12 });
    }
    None
}

fn load_bank_with_decoder(path: &Path, native_float: bool) -> Result<Vec<BankSample>, String> {
    let data = read_abk(path)?;
    if native_float {
        decode_abk_with_decoder(&data, true)
    } else {
        decode_abk(&data)
    }
}

/// Focused original PC ABKC/BNKl v5, PT-PC version2 mono EA-XA decoder.
/// Other codecs/platforms fail explicitly; ABK event/controller bytecode is not
/// interpreted here. Variable header semantics corroborated by vgmstream.
pub fn decode_abk(data: &[u8]) -> Result<Vec<BankSample>, String> {
    decode_abk_with_decoder(data, false)
}

fn decode_abk_with_decoder(data: &[u8], native_float: bool) -> Result<Vec<BankSample>, String> {
    if data.len() > 16 * 1024 * 1024 || data.get(..4) != Some(b"ABKC") {
        return Err("Unsupported original ABKC bank".into());
    }
    let bank = word(data, 32)? as usize;
    if data.get(bank..bank + 6) != Some(b"BNKl\x05\0") {
        return Err("Unsupported embedded BNKl version".into());
    }
    let count_bytes = data.get(bank + 6..bank + 8).ok_or("Truncated BNKl count")?;
    let count = u16::from_le_bytes(count_bytes.try_into().unwrap()) as usize;
    if count > 4096 {
        return Err("BNKl sample count exceeds bounded decoder".into());
    }
    let mut samples = Vec::new();
    let mut decoded_total = 0usize;
    for index in 0..count {
        let entry = bank + 20 + index * 4;
        let relative = word(data, entry)? as usize;
        if relative == 0 {
            continue;
        }
        let header = entry.checked_add(relative).ok_or("BNKl header overflow")?;
        if data.get(header..header + 4) != Some(b"PT\0\0") {
            return Err("Unsupported BNKl platform".into());
        }
        let mut cursor = header + 4;
        let mut patches = [None; 256];
        let mut ended = false;
        // Focused bounded variable-header grammar: tags FC/FD have no payload;
        // FF ends. Other supported patches carry a big-endian integer length.
        for _ in 0..128 {
            let tag = *data.get(cursor).ok_or("Truncated BNKl patch tag")?;
            cursor += 1;
            if tag == 0xff {
                ended = true;
                break;
            }
            if tag == 0xfc || tag == 0xfd {
                continue;
            }
            let size = *data.get(cursor).ok_or("Truncated BNKl patch length")? as usize;
            cursor += 1;
            if size > 4 {
                return Err("Unsupported extended BNKl patch".into());
            }
            let bytes = data
                .get(cursor..cursor + size)
                .ok_or("Truncated BNKl patch")?;
            let value = bytes
                .iter()
                .fold(0u32, |value, &byte| (value << 8) | u32::from(byte));
            patches[tag as usize] = Some(value);
            cursor += size;
        }
        if !ended
            || patches[0x80] != Some(2)
            || patches[0x82].unwrap_or(1) != 1
            || patches[0xa0].unwrap_or(10) != 10
        {
            return Err("Unsupported BNKl codec/channel/version".into());
        }
        let rate = patches[0x84].unwrap_or(22050);
        let count = patches[0x85].ok_or("Missing BNKl sample count")? as usize;
        let offset = patches[0x88].ok_or("Missing BNKl channel offset")? as usize;
        if count == 0 || count > 8 * 1024 * 1024 || !(8000..=192000).contains(&rate) {
            return Err("Invalid/bounded BNKl sample metadata".into());
        }
        decoded_total = decoded_total
            .checked_add(count)
            .ok_or("BNKl total sample overflow")?;
        if decoded_total > 8 * 1024 * 1024 {
            return Err("BNKl total decoded samples exceed bounded allocation".into());
        }
        let mut position = bank
            .checked_add(offset)
            .ok_or("BNKl sample offset overflow")?;
        let mut pcm = Vec::with_capacity(count);
        let mut history1 = 0i32;
        let mut history2 = 0i32;
        let mut float_history = [0.0f32; 2];
        while pcm.len() < count {
            let info = *data.get(position).ok_or("Truncated EA-XA frame")?;
            if info == 0xee {
                let frame = data
                    .get(position..position + 61)
                    .ok_or("Truncated EA-XA PCM frame")?;
                history1 = i32::from(i16::from_be_bytes([frame[1], frame[2]]));
                history2 = i32::from(i16::from_be_bytes([frame[3], frame[4]]));
                float_history = [history1 as f32, history2 as f32];
                for bytes in frame[5..].chunks_exact(2) {
                    if pcm.len() < count {
                        pcm.push(f32::from(i16::from_be_bytes([bytes[0], bytes[1]])) / 32768.0);
                    }
                }
                position += 61;
            } else {
                let predictor = (info >> 4) as usize;
                if predictor >= 4 {
                    return Err("Unsupported EA-XA predictor".into());
                }
                let coefficients = [[0, 0], [240, 0], [460, -208], [392, -220]][predictor];
                let frame = data
                    .get(position..position + 15)
                    .ok_or("Truncated EA-XA ADPCM frame")?;
                for byte in &frame[1..] {
                    for nibble in [byte >> 4, byte & 15] {
                        if native_float {
                            //828d60..828db8: MULSS/ADDSS rounds each operation.
                            //90cdd8 has zero residual rows13..15, not a signed
                            //integer shift producing negative ones. Histories
                            //and output are floats without per-sample clipping.
                            let shift = info & 15;
                            let residual = if shift > 12 {
                                0.0
                            } else {
                                f32::from(((u16::from(nibble) << 12) as i16) >> shift)
                            };
                            let c0 = coefficients[0] as f32 / 256.0;
                            let c1 = coefficients[1] as f32 / 256.0;
                            let value = (float_history[0] * c0 + residual) + float_history[1] * c1;
                            float_history = [value, float_history[0]];
                            if pcm.len() < count {
                                pcm.push(value / 32768.0);
                            }
                            continue;
                        }
                        let residual = ((i32::from(nibble) << 28) >> ((info & 15) + 8)) as i64;
                        let predicted = (residual
                            + i64::from(coefficients[0]) * i64::from(history1)
                            + i64::from(coefficients[1]) * i64::from(history2))
                            >> 8;
                        let sample = predicted.clamp(-32768, 32767) as i32;
                        if pcm.len() < count {
                            pcm.push(sample as f32 / 32768.0);
                        }
                        history2 = history1;
                        history1 = sample;
                    }
                }
                position += 15;
            }
        }
        let loop_region = if let Some(last) = patches[0x87] {
            let start = patches[0x86].unwrap_or(0) as usize;
            let end = last as usize + 1;
            if start >= end || end > count {
                return Err("Invalid original BNKl loop region".into());
            }
            Some((start, end))
        } else {
            None
        };
        samples.push(BankSample {
            index,
            sample_rate: rate,
            pcm,
            loop_region,
        });
    }
    Ok(samples)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_gin(header: u32, samples: [u8; 15]) -> Vec<u8> {
        let mut data = b"Gnsu20\0\0".to_vec();
        for word in [
            1000.0f32.to_bits(),
            8000.0f32.to_bits(),
            1,
            1,
            32,
            32000,
            0,
            32,
            0,
            32,
        ] {
            data.extend(word.to_le_bytes());
        }
        data.extend(header.to_le_bytes());
        data.extend(samples);
        data
    }

    #[test]
    fn xas_signed_nibbles_and_header_samples() {
        // predictor 0, shift 12, two independently stored history samples.
        let data = test_gin(0x020c_0100, [0x7f; 15]);
        let gin = decode_gin(&data).unwrap();
        assert_eq!(gin.pcm.len(), 32);
        assert_eq!(gin.pcm[0], 256.0 / 32768.0);
        assert_eq!(gin.pcm[1], 512.0 / 32768.0);
        assert_eq!(gin.pcm[2], 7.0 / 32768.0);
        assert_eq!(gin.pcm[3], -1.0 / 32768.0);
    }

    #[test]
    fn native_xas_preserves_fractional_predictor_history() {
        let gin = decode_gin(&test_gin(0x001c_0001, [0; 15])).unwrap();
        assert_eq!(gin.pcm[2] * 32768.0, 15.0);
        assert_eq!(gin.pcm[3] * 32768.0, 14.0625);
        assert_eq!(gin.pcm[4] * 32768.0, 13.183594);
        // Native table rows13..15 are zero, including negative nibble f.
        let gin = decode_gin(&test_gin(0x000d_0000, [0xff; 15])).unwrap();
        assert!(gin.pcm.iter().all(|&sample| sample == 0.0));
    }

    fn test_bank(frame: &[u8]) -> Vec<u8> {
        let mut data = vec![0; 224];
        data[..4].copy_from_slice(b"ABKC");
        data[32..36].copy_from_slice(&64u32.to_le_bytes());
        data[64..72].copy_from_slice(b"BNKl\x05\0\x02\0");
        // index0empty, index1header atfile96; offset relative tofile88.
        data[88..92].copy_from_slice(&8u32.to_le_bytes());
        let header = [
            0x50, 0x54, 0, 0, 0x80, 1, 2, 0x85, 1, 28, 0x86, 0, 0x87, 1, 27, 0x88, 1, 96, 0xff,
        ];
        data[96..96 + header.len()].copy_from_slice(&header);
        data[160..160 + frame.len()].copy_from_slice(frame);
        data
    }

    #[test]
    fn bank_preserves_original_index_loop_and_pcm_escape_order() {
        let mut frame = vec![0xee, 0, 16, 0, 32];
        for sample in -14i16..14 {
            frame.extend(sample.to_be_bytes());
        }
        let samples = decode_abk(&test_bank(&frame)).unwrap();
        assert_eq!(samples.len(), 1);
        assert_eq!(samples[0].index, 1);
        assert_eq!(samples[0].loop_region, Some((0, 28)));
        assert_eq!(samples[0].sample_rate, 22050);
        assert_eq!(samples[0].pcm[0] * 32768.0, -14.0);
        assert_eq!(samples[0].pcm[27] * 32768.0, 13.0);
        let mut frame = [0x7f; 15];
        frame[0] = 0;
        let samples = decode_abk(&test_bank(&frame)).unwrap();
        assert_eq!(samples[0].pcm[0] * 32768.0, 28672.0);
        assert_eq!(samples[0].pcm[1] * 32768.0, -4096.0);
    }

    fn test_float_bank(histories: [i16; 2], adpcm_header: u8) -> Vec<u8> {
        let mut frame = vec![0xee];
        for h in histories {
            frame.extend(h.to_be_bytes());
        }
        frame.extend([0; 56]);
        frame.push(adpcm_header);
        frame.extend([0; 14]);
        let mut data = test_bank(&frame[..61]);
        data.resize(160 + frame.len(), 0);
        data[160..].copy_from_slice(&frame);
        // Sample count and inclusive loop end in the existing PT test header.
        data[105] = 56;
        data[110] = 55;
        data
    }

    #[test]
    fn native_engine_bank_preserves_fractional_history_across_frames() {
        let data = test_float_bank([16, 0], 0x1c);
        let native = decode_abk_with_decoder(&data, true).unwrap();
        assert_eq!(native[0].pcm[28] * 32768.0, 15.0);
        assert_eq!(native[0].pcm[29] * 32768.0, 14.0625);
        assert_eq!(native[0].pcm[30] * 32768.0, 13.183594);
        let legacy = decode_abk(&data).unwrap();
        assert_eq!(legacy[0].pcm[29] * 32768.0, 14.0);
    }

    #[test]
    fn native_engine_bank_does_not_clip_predictor_history() {
        let native =
            decode_abk_with_decoder(&test_float_bank([32767, -32768], 0x20), true).unwrap();
        assert_eq!(native[0].pcm[28] * 32768.0, 85502.2);
        assert!(native[0].pcm[29] > 1.0);
    }

    #[test]
    #[ignore = "requires original installed audio assets"]
    fn installed_bmw_audio_reference_and_seek_tables() {
        let root = std::env::var_os("NFSMW_GAME_ROOT")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let profile = load_bmw_profile(&root).unwrap();
        assert_eq!(profile.node, 0x799f_b9ea);
        assert_eq!(profile.name, "tvr_cerb");
        assert_eq!(profile.idle_accel_level.to_bits(), 0x3da3_d70a);
        assert_eq!(profile.sparse_e3836473, 24000);
        assert_eq!(
            profile.player_rpm_curve.map(f32::to_bits),
            [0, 0x3ed3_dcb0, 0x3f30_8d3e, 0x3f80_0000]
        );
        assert_eq!(fallback_surface_class(&root).unwrap(), 0);
        assert_eq!(profile.acceleration.sample_rate, 24000);
        assert_eq!(profile.acceleration.pcm.len(), 162173);
        assert_eq!(profile.deceleration.pcm.len(), 66376);
        // Independent offline scalar SSE model from828ce9, SHA-bound tables
        // and original CAR66 bytes (tools/probe_m5_bank_decoder.py).
        let expected = [
            0x3933_980e_7367_8b2au64,
            0x86e7_7f84_4918_1ca6,
            0x4d25_8449_1727_f11c,
            0x848e_a932_bc30_9aee,
            0xe504_2c34_d232_541a,
            0x8359_4b1f_3e73_30b1,
            0xf611_edaf_52ed_9cb4,
            0xdcd7_f030_56e9_6836,
        ];
        assert_eq!(profile.bank.len(), expected.len());
        for (sample, expected) in profile.bank.iter().zip(expected) {
            let actual = sample
                .pcm
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .fold(0xcbf2_9ce4_8422_2325u64, |h, byte| {
                    (h ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
                });
            assert_eq!(actual, expected, "native CAR66 sample{}", sample.index);
        }
        let named = load_engine_profile(&root, 0x45f8_a988).unwrap();
        assert_eq!(named.name, "bmw_m3_e");
        assert_eq!(named.acceleration.pcm.len(), 152278);
        assert!(named
            .deceleration
            .rpm_sample_positions
            .windows(2)
            .all(|p| p[0] >= p[1]));
        let skid = load_abk(&root.join("SOUND/SKIDS/SKID_BIG_MB.abk")).unwrap();
        assert_eq!(skid.len(), 5);
        assert_eq!(skid[0].sample_rate, 36000);
        assert_eq!(skid[0].loop_region, Some((0, 49407)));
    }

    #[test]
    fn rejects_malformed_assets_without_allocation_explosion() {
        assert!(decode_gin(b"Gnsu20\0\0").is_err());
        let mut data = vec![0xff; 40];
        data[..8].copy_from_slice(b"Gnsu20\0\0");
        assert!(decode_gin(&data).is_err());
    }
}
