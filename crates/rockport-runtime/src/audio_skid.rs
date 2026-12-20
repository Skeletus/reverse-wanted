//! Original SKID ABKC graph and AEMS primitives, executed as safe graph dataflow.
//!
//! Source: SKID_BIG_MB.abk cf1f35f3...7402, code b4..c30; speed.exe
//! 80774c2e...53c, primitive table90bc40, relocation81ab36, graph copy81a86b,
//! parameter dispatch81a81b, curve819cc6, player81a52c, slew81a707.
//! The native sample/device callbacks are represented by successful decoded host
//! voices. Device allocation, spatial/filter controls and global shared RNG
//! scheduling are adapters; original curves and graph thresholds stay in bank.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkidVoice {
    /// BNKl sound index, matching audio_assets::BankSample::index (1..=5).
    pub sample_index: usize,
    pub gain: f32,
    pub pitch: f32,
    pub playing: bool,
    /// Changes only on the original player start transition.
    pub generation: u64,
    /// Original player parameter IDs 0..8; spatial/filter adapters remain separate.
    pub controls: [i32; 9],
}

impl Default for SkidVoice {
    fn default() -> Self {
        Self {
            sample_index: 1,
            gain: 0.0,
            pitch: 1.0,
            playing: false,
            generation: 0,
            controls: [0; 9],
        }
    }
}

#[derive(Clone, Copy)]
enum Op {
    LoadA(u16),
    LoadB(u16),
    StoreA(u16),
    MinA,
    MaxA,
    AddA(u16),
    SubA(u16),
    MulA(u16),
    Call(u8, u16),
}

include!("audio_skid_program.rs");

#[derive(Clone)]
pub struct SkidController {
    bank: Vec<u8>,
    data: Vec<u8>,
    initial: Vec<u8>,
    players: [usize; 7],
    voices: [SkidVoice; 7],
    rng: [u32; 6],
    shutdown: bool,
}

fn word(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |value, byte| {
        (value ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3)
    })
}

impl SkidController {
    pub fn new(bank: &[u8]) -> Result<Self, String> {
        if bank.get(..4) != Some(b"ABKC") {
            return Err("SKID bank is not ABKC".into());
        }
        let module = word(bank, 0x1c).ok_or("Missing ABKC module")? as usize;
        let code = word(bank, module + 0x28).ok_or("Missing ABKC code")? as usize;
        let data = word(bank, module + 0x2c).ok_or("Missing ABKC graph")? as usize;
        let size = word(bank, module + 0x30).ok_or("Missing ABKC graph size")? as usize;
        if code != 0xb4
            || data != 0xc30
            || size != 0xea0
            || bank.get(code..data).map(fingerprint) != Some(CODE_FNV64)
        {
            return Err("SKID controller differs from the recovered original graph".into());
        }
        let initial = bank
            .get(data..data + size)
            .ok_or("Truncated SKID graph")?
            .to_vec();
        if fingerprint(&initial) != DATA_FNV64 {
            return Err("SKID graph state layout differs from the recovered original bank".into());
        }
        if word(&initial, 0x3c) != Some(22) {
            return Err("SKID parameter packet differs from the recovered 22 fields".into());
        }
        let mut players = [0; 7];
        for (i, entry) in players.iter_mut().enumerate() {
            *entry = word(bank, module + 0x3c + i * 4).ok_or("Missing SKID player")? as usize;
            if *entry + 0x70 > initial.len() || initial[*entry + 0xe] != 7 {
                return Err("SKID player layout differs from the recovered seven controls".into());
            }
            let table = word(&initial, *entry + 4).ok_or("Missing SKID sample table")? as usize;
            if word(bank, table) != Some(5) || table + 64 > bank.len() {
                return Err("SKID sample table differs from the recovered five sounds".into());
            }
        }
        let controller = Self {
            bank: bank.to_vec(),
            data: initial.clone(),
            initial,
            players,
            voices: [SkidVoice::default(); 7],
            rng: [0; 6],
            shutdown: false,
        };
        // Validate all immutable curve definitions before the real-time path.
        for op in PROGRAM {
            if let Op::Call(15, node) = *op {
                let pointer = controller.i(usize::from(node)) as usize;
                if pointer + 16 > bank.len() {
                    return Err("Truncated SKID curve header".into());
                }
                let count = controller.bank_u16(pointer + 2) as usize;
                let width = match controller.bank.get(pointer) {
                    Some(1) => 1,
                    Some(2) => 2,
                    Some(_) => 4,
                    None => return Err("Invalid SKID curve".into()),
                };
                let low = word(bank, pointer + 4).ok_or("Truncated SKID curve")? as i32;
                let high = word(bank, pointer + 8).ok_or("Truncated SKID curve")? as i32;
                let scale = f32::from_bits(word(bank, pointer + 12).ok_or("Truncated SKID curve")?);
                if count == 0
                    || pointer + 16 + count * width > controller.bank.len()
                    || low > high
                    || !scale.is_finite()
                    || scale < 0.0
                    || (scale == 1.0 && i64::from(high) - i64::from(low) >= count as i64)
                {
                    return Err("Invalid SKID curve definition".into());
                }
            }
        }
        Ok(controller)
    }

    pub fn reset(&mut self) {
        self.data.copy_from_slice(&self.initial);
        self.voices = [SkidVoice::default(); 7];
        self.rng = [0; 6];
        self.shutdown = false;
    }

    /// One original default AEMS graph interval (20ms,81ed47/81e668).
    /// Packet is the22 i32 fields from native4ed9b0 params+4..+58.
    /// The host schedules this independently of physics; this function allocates
    /// nothing, performs no I/O and never mutates the vehicle simulation.
    pub fn step(&mut self, packet: &[i32; 22]) -> [SkidVoice; 7] {
        self.step_with_interval_ms(packet, 20.0)
    }

    pub fn step_with_interval_ms(
        &mut self,
        packet: &[i32; 22],
        interval_ms: f32,
    ) -> [SkidVoice; 7] {
        if self.shutdown || !interval_ms.is_finite() {
            return self.voices;
        }
        let dt = if interval_ms == -1.0 {
            20.0
        } else {
            interval_ms.clamp(10.0, 100.0)
        };
        //81a81b callback writes the packet after a20-byte parameter node header.
        for (n, value) in packet.iter().enumerate() {
            self.set_i(0x40 / 4 + n, *value);
        }
        let (mut a, mut b) = (0i32, 0i32);
        for op in PROGRAM {
            match *op {
                Op::LoadA(n) => a = self.i(usize::from(n)),
                Op::LoadB(n) => b = self.i(usize::from(n)),
                Op::StoreA(n) => self.set_i(usize::from(n), a),
                Op::MinA => a = a.min(b),
                Op::MaxA => a = a.max(b),
                Op::AddA(n) => a = a.wrapping_add(self.i(usize::from(n))),
                Op::SubA(n) => a = a.wrapping_sub(self.i(usize::from(n))),
                Op::MulA(n) => a = a.wrapping_mul(self.i(usize::from(n))),
                Op::Call(index, node) => a = self.primitive(index, usize::from(node), dt),
            }
        }
        self.voices
    }

    fn i(&self, node: usize) -> i32 {
        i32::from_le_bytes(self.data[node * 4..node * 4 + 4].try_into().unwrap())
    }
    fn set_i(&mut self, node: usize, value: i32) {
        self.data[node * 4..node * 4 + 4].copy_from_slice(&value.to_le_bytes());
    }
    fn f(&self, node: usize) -> f32 {
        f32::from_bits(self.i(node) as u32)
    }
    fn set_f(&mut self, node: usize, value: f32) {
        self.set_i(node, value.to_bits() as i32);
    }
    fn u16(&self, offset: usize) -> u16 {
        u16::from_le_bytes(self.data[offset..offset + 2].try_into().unwrap())
    }
    fn set_u16(&mut self, offset: usize, value: u16) {
        self.data[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }
    fn bank_u16(&self, offset: usize) -> u16 {
        u16::from_le_bytes(self.bank[offset..offset + 2].try_into().unwrap())
    }
    fn round(value: f32) -> i32 {
        value.round_ties_even() as i32
    }

    fn curve(&mut self, n: usize) -> i32 {
        let input = self.i(n + 3);
        if input == self.i(n + 1) {
            return self.i(n + 2);
        }
        self.set_i(n + 1, input);
        let p = self.i(n) as usize;
        let lo = word(&self.bank, p + 4).unwrap() as i32;
        let hi = word(&self.bank, p + 8).unwrap() as i32;
        let relative = input.clamp(lo, hi).wrapping_sub(lo);
        let scale = f32::from_bits(word(&self.bank, p + 12).unwrap());
        let point = |i: usize| match self.bank[p] {
            1 => self.bank[p + 16 + i] as i8 as i32,
            2 => i16::from_le_bytes(
                self.bank[p + 16 + i * 2..p + 18 + i * 2]
                    .try_into()
                    .unwrap(),
            ) as i32,
            _ => word(&self.bank, p + 16 + i * 4).unwrap() as i32,
        };
        let result = if scale == 1.0 {
            point(relative as usize)
        } else {
            let cursor = relative as f32 * scale;
            let index = Self::round(cursor - 0.5).max(0) as usize;
            let last = usize::from(self.bank_u16(p + 2)) - 1;
            let index = index.min(last);
            let a = point(index) as f64;
            let b = point((index + 1).min(last)) as f64;
            Self::round(((b - a) * (f64::from(cursor) - index as f64) + a) as f32)
        };
        self.set_i(n + 2, result);
        result
    }

    ///81eb58's original six-word add/carry generator. Original BSS starts zero.
    ///Host has a local instance; the original shares one across all sound users.
    fn random(&mut self) -> u32 {
        let mut sum = self.rng[4].wrapping_add(self.rng[5]);
        let mut carry = u32::from(sum < self.rng[5] || sum < self.rng[4]);
        self.rng[4] = sum;
        for index in (1..=3).rev() {
            let old = self.rng[index];
            sum = sum.wrapping_add(carry.wrapping_add(old));
            carry = u32::from(sum < old);
            self.rng[index] = sum;
        }
        self.rng[0] = self.rng[0].wrapping_add(sum.wrapping_add(carry));
        let result = self.rng[0];
        for index in (0..=5).rev() {
            self.rng[index] = self.rng[index].wrapping_add(1);
            if self.rng[index] != 0 {
                break;
            }
        }
        result
    }

    fn primitive(&mut self, kind: u8, n: usize, dt: f32) -> i32 {
        match kind {
            0 => {
                let result = self.i(n + 4);
                self.set_i(n + 4, 0);
                result
            }
            1 => self.i(n + 5),
            4 => {
                if self.i(n + 3) != 0 {
                    self.shutdown = true;
                    for v in &mut self.voices {
                        v.playing = false;
                    }
                }
                0
            }
            7 => {
                if self.i(n + 3) == 0 {
                    return self.i(n + 2);
                }
                let range = self.i(n + 1) as u32;
                let r = if range > 0 { self.random() % range } else { 0 };
                let r = self.i(n).wrapping_add(r as i32);
                self.set_i(n + 2, r);
                r
            }
            8 => self.random_list(n),
            10 => {
                let value = self.i(n + 5);
                let inside = (self.i(n)..=self.i(n + 1)).contains(&value);
                if inside && self.data[n * 4 + 16] == 0 {
                    self.data[n * 4 + 16] = 1;
                    self.data[n * 4 + 17] = 1;
                    return 1;
                }
                if !inside && (self.i(n + 2)..=self.i(n + 3)).contains(&value) {
                    self.data[n * 4 + 16] = 0;
                }
                self.data[n * 4 + 17] = 0;
                0
            }
            13 => i32::from((1..=usize::from(self.data[n * 4])).any(|i| self.i(n + i) != 0)),
            15 => self.curve(n),
            16 => self.delay(n, dt),
            17 => {
                let selected = self.i(n + 1);
                if selected > 0 && selected <= i32::from(self.data[n * 4]) {
                    self.i(n + selected as usize + 1)
                } else {
                    0
                }
            }
            20 => (1..=usize::from(self.data[n * 4]))
                .map(|i| self.i(n + i))
                .max()
                .unwrap_or(self.i(n + 1)),
            21 => {
                let count = usize::from(self.data[n * 4]).max(1);
                let mut value = f64::from(self.i(n + 2));
                for i in 1..count {
                    value *= f64::from(self.i(n + 2 + i));
                }
                Self::round((value * f64::from(self.f(n + 1))) as f32)
            }
            22 => (1..=usize::from(self.data[n * 4]).max(1))
                .fold(0i32, |a, i| a.wrapping_add(self.i(n + i))),
            25 => {
                let divisor = self.i(n + 1);
                if divisor != 0 {
                    self.i(n).wrapping_div(divisor)
                } else {
                    0
                }
            }
            27 => self.player(n),
            28 => self.wave(n, dt),
            29 => self.slew(n, dt),
            30 => {
                let sum = (0..usize::from(self.data[n * 4]).max(1))
                    .fold(0i32, |a, i| a.wrapping_add(self.i(n + 2 + i)));
                sum.min(self.i(n + 1))
            }
            31 => self.i(n).max(self.i(n + 1).wrapping_sub(self.i(n + 2))),
            35 => Self::round(
                (f64::from(self.i(n + 2)) * f64::from(self.i(n + 1)) * f64::from(self.f(n))) as f32,
            ),
            _ => unreachable!("Only recovered SKID primitives are admitted"),
        }
    }

    fn random_list(&mut self, n: usize) -> i32 {
        let base = n * 4;
        let trigger = base + usize::from(self.u16(base));
        if self.i(trigger / 4) == 0 {
            return self.i(n + 3);
        }
        let index = usize::from(self.u16(base + 8));
        let count = usize::from(self.u16(base + 10));
        let range = count
            .saturating_sub(self.data[base + 3] as i8 as usize)
            .saturating_sub(index);
        let selected = index
            + if range > 0 {
                self.random() as usize % range
            } else {
                0
            };
        let result = if self.data[base + 2] == 1 {
            let result = self.data[base + 16 + selected];
            self.data.swap(base + 16 + selected, base + 16 + index);
            i32::from(result)
        } else {
            let a = base + 16 + selected * 2;
            let b = base + 16 + index * 2;
            let result = self.u16(a);
            let first = self.u16(b);
            self.set_u16(a, first);
            self.set_u16(b, result);
            i32::from(result)
        }
        .wrapping_add(self.i(n + 1));
        self.set_i(n + 3, result);
        let next = index + 1;
        self.set_u16(base + 8, if next >= count { 0 } else { next as u16 });
        self.data[base + 3] = u8::from(next >= count);
        result
    }

    fn delay(&mut self, n: usize, dt: f32) -> i32 {
        let base = n * 4;
        let input = base + usize::from(self.u16(base));
        let count = self.u16(base + 2);
        let delay = self.i(input / 4 + 1);
        if delay != self.i(n + 2) {
            self.set_i(n + 2, delay);
            let delay = delay.max(0);
            self.set_i(input / 4 + 1, delay);
            let samples = Self::round(delay as f32 / dt).min(i32::from(count) - 1);
            self.set_u16(base + 4, self.u16(base + 6).wrapping_add(samples as u16));
        }
        let mut write = self.u16(base + 4);
        let mut read = self.u16(base + 6);
        if write >= count {
            write = write.wrapping_sub(count);
        }
        if read >= count {
            read = 0;
        }
        self.set_i(n + 3 + usize::from(write), self.i(input / 4));
        let result = self.i(n + 3 + usize::from(read));
        self.set_u16(base + 4, write.wrapping_add(1));
        self.set_u16(base + 6, read.wrapping_add(1));
        result
    }

    fn slew(&mut self, n: usize, dt: f32) -> i32 {
        let target = self.i(n + 6);
        if target as f32 == self.f(n) {
            return target;
        }
        if target != self.i(n + 2) || self.i(n + 4) != self.i(n + 3) {
            self.set_i(n + 2, target);
            let duration = self.i(n + 4);
            self.set_i(n + 3, duration);
            if duration < 1 {
                self.set_f(n, target as f32);
                return target;
            }
            let slope = ((f64::from(target) - f64::from(self.f(n))) / f64::from(duration))
                * f64::from(dt)
                * (1.0 / 4096.0);
            self.set_f(n + 1, slope as f32);
        }
        let slope = self.f(n + 1);
        let value = (f64::from(self.i(n + 5)) * f64::from(slope) + f64::from(self.f(n))) as f32;
        let value = if slope < 0.0 {
            value.max(target as f32)
        } else {
            value.min(target as f32)
        };
        self.set_f(n, value);
        Self::round(value)
    }

    fn wave(&mut self, n: usize, dt: f32) -> i32 {
        let period = self.i(n + 2);
        if period < 1 {
            return 0;
        }
        let mut phase = self.f(n + 1);
        if phase > 1.0 {
            phase %= 1.0;
        }
        let amplitude = self.i(n + 3) as f32;
        let value = match self.data[n * 4] {
            0 => {
                let angle = Self::round(phase * 1024.0);
                let quadrant = (angle >> 8) & 3;
                let index = (angle & 255) as usize;
                let value = i32::from(
                    SINE_QUARTER[if quadrant & 1 != 0 {
                        256 - index
                    } else {
                        index
                    }],
                );
                let value = if quadrant >= 2 { -value } else { value };
                ((f64::from(value) * f64::from(amplitude)) / 65536.0) as f32
            }
            1 => {
                if phase < 0.5 {
                    0.0
                } else {
                    amplitude
                }
            }
            2 => amplitude * phase,
            _ => {
                if phase < 0.5 {
                    amplitude * phase * 2.0
                } else {
                    (1.0 - phase) * amplitude * 2.0
                }
            }
        };
        self.set_f(n + 1, phase + dt / period as f32);
        Self::round(value)
    }

    fn player(&mut self, n: usize) -> i32 {
        let base = n * 4;
        let id = self
            .players
            .iter()
            .position(|&offset| offset == base)
            .expect("Recovered player offset");
        let state = self.i(n + 6).clamp(0, 2);
        let old = i32::from(self.data[base + 12] as i8);
        let active = self.data[base + 16] as i8 >= 0;
        if state != old {
            if state == 0 && active {
                self.voices[id].playing = false;
                self.data[base + 16] = 0xff;
            }
            if state == 1 && !active && (old != 2 || self.data[base + 13] != 1) {
                let table = self.i(n + 1) as usize;
                let count = word(&self.bank, table).unwrap() as i32;
                let selected = self.i(n + 5).clamp(0, count - 1) as usize;
                let entry = table + 4 + selected * 12;
                self.data[base + 16] = self.bank[entry];
                self.voices[id].sample_index = word(&self.bank, entry + 4).unwrap() as usize;
                self.voices[id].generation = self.voices[id].generation.wrapping_add(1);
            }
            self.data[base + 13] = self.data[base + 12];
            self.data[base + 12] = state as u8;
        }
        let active = self.data[base + 16] as i8 >= 0;
        self.voices[id].playing = state == 1 && active;
        if self.voices[id].playing {
            for i in 0..usize::from(self.data[base + 14]) {
                let parameter = n + 7 + i * 3;
                let kind = self.i(parameter) as usize;
                let value = self.i(parameter + 2);
                if kind < 9 {
                    self.voices[id].controls[kind] = value;
                }
                self.set_i(parameter + 1, value);
            }
            self.voices[id].pitch = self.voices[id].controls[0].clamp(0, 65535) as f32 / 4096.0;
            self.voices[id].gain =
                self.voices[id].controls[2].clamp(0, 32767) as f32 * f32::from_bits(0x3800_0100);
        }
        i32::from(self.voices[id].playing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unknown_controller() {
        assert!(SkidController::new(&[0; 128]).is_err());
    }
    #[test]
    fn recovered_sine_quadrants() {
        assert_eq!(SINE_QUARTER[0], 0);
        assert_eq!(SINE_QUARTER[256], 65535);
    }
    #[test]
    #[ignore = "Requires installed original SKID bank"]
    fn installed_graph_silence_slip_and_reset() {
        let root = std::env::var_os("NFS_MW_ROOT")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let bytes = std::fs::read(root.join("SOUND/SKIDS/SKID_BIG_MB.abk")).unwrap();
        let mut controller = SkidController::new(&bytes).unwrap();
        let mut packet = [0; 22];
        packet[0] = 32767;
        packet[1] = 32767;
        packet[2] = 32767;
        packet[5] = 4096; // Original graph's additive unity pitch input.
        packet[18] = 25000; // Original4dbdb0 allocation defaults.
        packet[20] = 32767;
        packet[21] = 32767;
        for _ in 0..100 {
            for voice in controller.step(&packet) {
                assert!(voice.gain.is_finite());
                assert!(voice.pitch.is_finite());
                assert!((0.0..=1.00001).contains(&voice.gain));
            }
        }
        let before = controller.step(&packet);
        assert!(before.iter().all(|v| v.gain == 0.0));
        for n in [12, 13, 15, 16] {
            packet[n] = 500;
        }
        for n in [14, 17] {
            packet[n] = 1023;
        }
        let mut saw_sound = false;
        for _ in 0..100 {
            for voice in controller.step(&packet) {
                assert!(voice.gain.is_finite() && voice.pitch.is_finite());
                if voice.playing && voice.gain > 0.0 {
                    assert!((1..=5).contains(&voice.sample_index));
                    assert!(voice.pitch > 0.0);
                    saw_sound = true;
                }
            }
        }
        assert!(
            saw_sound,
            "Original graph should activate a sound from wheel slip"
        );
        // The physical marshaler zeros these six fields without ground contact.
        packet[12..18].fill(0);
        for _ in 0..200 {
            controller.step(&packet);
        }
        assert!(controller
            .step(&packet)
            .iter()
            .all(|v| !v.playing || v.gain == 0.0));
        let mut other = controller.clone();
        assert_eq!(controller.step(&packet), other.step(&packet));
        controller.reset();
        other.reset();
        assert_eq!(controller.step(&packet), other.step(&packet));
    }
}
