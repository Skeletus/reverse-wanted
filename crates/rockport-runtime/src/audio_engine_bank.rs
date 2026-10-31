//! Original CAR66 engine ABKC graph and AEMS primitives, executed as safe graph dataflow.
//!
//! Source: CAR_66_ENG_MB_EE.abk eb9d9b5f...6f9d, code b8..1200; speed.exe
//! 80774c2e...53c, primitive table90bc40, relocation81ab36, graph copy81a86b,
//! parameter dispatch81a81b, curve819cc6, player81a52c, slew81a707.
//! This bank-specific instance reuses the independently verified SKID-pass
//! primitive implementations; the active SKID controller is left untouched.
//! The native sample/device callbacks are represented by successful decoded host
//! voices. Device allocation, spatial/filter controls and global shared RNG
//! scheduling are adapters; original curves and graph thresholds stay in bank.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineBankVoice {
    /// BNKl sound index, matching audio_assets::BankSample::index (1..=8).
    pub sample_index: usize,
    pub gain: f32,
    pub pitch: f32,
    pub playing: bool,
    /// Changes only on the original player start transition.
    pub generation: u64,
    /// Original player parameter IDs 0..8; spatial/filter adapters remain separate.
    pub controls: [i32; 9],
}

impl Default for EngineBankVoice {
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

include!("audio_engine_bank_program.rs");

#[derive(Clone)]
pub struct EngineBankController {
    bank: Vec<u8>,
    data: Vec<u8>,
    initial: Vec<u8>,
    players: [usize; 8],
    voices: [EngineBankVoice; 8],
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

impl EngineBankController {
    pub fn new(bank: &[u8]) -> Result<Self, String> {
        if bank.get(..4) != Some(b"ABKC") {
            return Err("CAR66 bank is not ABKC".into());
        }
        let module = word(bank, 0x1c).ok_or("Missing ABKC module")? as usize;
        let code = word(bank, module + 0x28).ok_or("Missing ABKC code")? as usize;
        let data = word(bank, module + 0x2c).ok_or("Missing ABKC graph")? as usize;
        let size = word(bank, module + 0x30).ok_or("Missing ABKC graph size")? as usize;
        if code != 0xb8
            || data != 0x1200
            || size != 0x1144
            || bank.get(code..data).map(fingerprint) != Some(CODE_FNV64)
        {
            return Err("CAR66 controller differs from the recovered original graph".into());
        }
        let initial = bank
            .get(data..data + size)
            .ok_or("Truncated CAR66 graph")?
            .to_vec();
        if fingerprint(&initial) != DATA_FNV64 {
            return Err("CAR66 graph state layout differs from the recovered original bank".into());
        }
        if word(&initial, 0x3c) != Some(26) {
            return Err("CAR66 parameter packet differs from the recovered 26 fields".into());
        }
        let mut players = [0; 8];
        for (i, entry) in players.iter_mut().enumerate() {
            *entry = word(bank, module + 0x3c + i * 4).ok_or("Missing CAR66 player")? as usize;
            if *entry + 0x64 > initial.len() || initial[*entry + 0xe] != 6 {
                return Err("CAR66 player layout differs from the recovered six controls".into());
            }
            let table = word(&initial, *entry + 4).ok_or("Missing CAR66 sample table")? as usize;
            if word(bank, table) != Some(8) || table + 100 > bank.len() {
                return Err("CAR66 sample table differs from the recovered eight sounds".into());
            }
        }
        let controller = Self {
            bank: bank.to_vec(),
            data: initial.clone(),
            initial,
            players,
            voices: [EngineBankVoice::default(); 8],
            rng: [0; 6],
            shutdown: false,
        };
        // Validate all immutable curve definitions before the real-time path.
        for op in PROGRAM {
            if let Op::Call(15, node) = *op {
                let pointer = controller.i(usize::from(node)) as usize;
                if pointer + 16 > bank.len() {
                    return Err("Truncated CAR66 curve header".into());
                }
                let count = controller.bank_u16(pointer + 2) as usize;
                let width = match controller.bank.get(pointer) {
                    Some(1) => 1,
                    Some(2) => 2,
                    Some(_) => 4,
                    None => return Err("Invalid CAR66 curve".into()),
                };
                let low = word(bank, pointer + 4).ok_or("Truncated CAR66 curve")? as i32;
                let high = word(bank, pointer + 8).ok_or("Truncated CAR66 curve")? as i32;
                let scale =
                    f32::from_bits(word(bank, pointer + 12).ok_or("Truncated CAR66 curve")?);
                if count == 0
                    || pointer + 16 + count * width > controller.bank.len()
                    || low > high
                    || !scale.is_finite()
                    || scale < 0.0
                    || (scale == 1.0 && i64::from(high) - i64::from(low) >= count as i64)
                {
                    return Err("Invalid CAR66 curve definition".into());
                }
            }
        }
        Ok(controller)
    }

    pub fn reset(&mut self) {
        self.data.copy_from_slice(&self.initial);
        self.voices = [EngineBankVoice::default(); 8];
        self.rng = [0; 6];
        self.shutdown = false;
    }

    /// One original default AEMS graph interval (20ms,81ed47/81e668).
    /// Packet is the 26 i32 fields from native 4ee3e0 params+4..+68.
    /// The host schedules this independently of physics; this function allocates
    /// nothing, performs no I/O and never mutates the vehicle simulation.
    pub fn step(&mut self, packet: &[i32; 26]) -> [EngineBankVoice; 8] {
        self.step_with_interval_ms(packet, 20.0)
    }

    pub fn step_with_interval_ms(
        &mut self,
        packet: &[i32; 26],
        interval_ms: f32,
    ) -> [EngineBankVoice; 8] {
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
            _ => unreachable!("Only recovered original AEMS primitives are admitted"),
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
        let mut started = false;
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
                started = true;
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
                let changed = value != self.i(parameter + 1);
                if kind < 9 {
                    self.voices[id].controls[kind] = value;
                    if kind == 2 && (started || changed) {
                        let bounded = value.clamp(0, 32767);
                        self.voices[id].gain = if started {
                            //81a330 ->81a259: creation packet stores Q15>>8;
                            //823804 initializes the voice with byte/127.
                            (bounded >> 8) as f32 * f32::from_bits(0x3c01_0204)
                        } else {
                            //81a451 ->81a02f: only changed targets use full Q15.
                            bounded as f32 * f32::from_bits(0x3800_0100)
                        };
                    }
                }
                self.set_i(parameter + 1, value);
            }
            self.voices[id].pitch = self.voices[id].controls[0].clamp(0, 65535) as f32 / 4096.0;
        }
        i32::from(self.voices[id].playing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one_player(gain: i32) -> EngineBankController {
        //Only the immutable player/sample-table contract is needed to exercise
        //81a52c's start/update lifecycle; no driving signal is synthesized.
        let mut bank = vec![0; 16];
        bank[..4].copy_from_slice(&1u32.to_le_bytes());
        bank[8..12].copy_from_slice(&1u32.to_le_bytes());
        let mut controller = EngineBankController {
            bank,
            data: vec![0; 64],
            initial: vec![],
            players: [0; 8],
            voices: [EngineBankVoice::default(); 8],
            rng: [0; 6],
            shutdown: false,
        };
        controller.data[14] = 2;
        controller.data[16] = 0xff;
        controller.set_i(6, 1);
        controller.set_i(7, 0);
        controller.set_i(9, 4096);
        controller.set_i(10, 2);
        controller.set_i(12, gain);
        controller
    }

    #[test]
    fn original_startup_gain_uses_byte_before_changed_target_q15() {
        let mut below_byte = one_player(255);
        assert_eq!(below_byte.player(0), 1);
        assert_eq!(below_byte.voices[0].gain, 0.0);
        assert_eq!(below_byte.i(11), 255);
        below_byte.player(0);
        assert_eq!(below_byte.voices[0].gain, 0.0);

        let mut one_byte = one_player(256);
        one_byte.player(0);
        let initial_gain = f32::from_bits(0x3c01_0204);
        assert_eq!(one_byte.voices[0].gain.to_bits(), initial_gain.to_bits());
        let generation = one_byte.voices[0].generation;
        one_byte.player(0);
        assert_eq!(one_byte.voices[0].gain.to_bits(), initial_gain.to_bits());
        assert_eq!(one_byte.voices[0].generation, generation);

        one_byte.set_i(12, 257);
        one_byte.player(0);
        assert_eq!(
            one_byte.voices[0].gain.to_bits(),
            (257.0 * f32::from_bits(0x3800_0100)).to_bits()
        );
        assert_eq!(one_byte.i(11), 257);
        assert_eq!(one_byte.voices[0].generation, generation);
    }

    fn installed() -> Vec<u8> {
        let root = std::env::var("NFS_MW_ROOT")
            .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        std::fs::read(std::path::Path::new(&root).join("SOUND/ENGINE/CAR_66_ENG_MB_EE.abk"))
            .expect("Requires original CAR66 bank; set NFS_MW_ROOT")
    }

    // Direct native packet-domain fixture, not a claim that unresolved source
    // context producers have these values. In particular mode p12 is explicit.
    fn packet() -> [i32; 26] {
        let mut p = [0; 26];
        p[0] = 66;
        p[1] = 5000;
        p[3] = 1024;
        p[5] = -8000;
        p[12] = 1;
        p[14] = 32767;
        p[15] = 32768;
        p[21] = 25000;
        p
    }

    fn settle(bank: &[u8], p: &[i32; 26]) -> [EngineBankVoice; 8] {
        let mut controller = EngineBankController::new(bank).unwrap();
        let mut voices = controller.step(p);
        for _ in 0..199 {
            voices = controller.step(p);
        }
        voices
    }

    #[test]
    fn unknown_bank_rejected_before_realtime() {
        assert!(EngineBankController::new(&[]).is_err());
        assert!(EngineBankController::new(b"ABKC").is_err());
    }

    #[test]
    #[ignore = "requires original CAR66 bank (NFS_MW_ROOT)"]
    fn original_aux_attenuation_mutes_bank_and_rpm_throttle_select_layers() {
        let bytes = installed();
        let p = packet();
        let full = settle(&bytes, &p);
        assert!(full.iter().any(|v| v.playing && v.gain > 0.0));
        let mut q = p;
        q[5] = -32767;
        assert!(settle(&bytes, &q)
            .iter()
            .all(|v| !v.playing || v.gain == 0.0));
        q = p;
        q[3] = 0;
        let coast = settle(&bytes, &q);
        let active = |v: &[EngineBankVoice; 8]| {
            v.iter()
                .filter(|v| v.playing)
                .map(|v| v.sample_index)
                .collect::<Vec<_>>()
        };
        assert_ne!(active(&full), active(&coast));
        q = p;
        q[1] = 1000;
        let idle = settle(&bytes, &q);
        assert_ne!(active(&full), active(&idle));
        assert!(full.iter().zip(idle).any(|(a, b)| a.pitch != b.pitch));
    }

    #[test]
    #[ignore = "requires original CAR66 bank (NFS_MW_ROOT)"]
    fn mode_is_an_audible_dependency_and_cannot_be_defaulted() {
        let bytes = installed();
        let mut p = packet();
        assert!(settle(&bytes, &p).iter().any(|v| v.playing));
        for mode in [0, 2] {
            p[12] = mode;
            assert!(settle(&bytes, &p).iter().all(|v| !v.playing));
        }
    }

    #[test]
    #[ignore = "requires original CAR66 bank (NFS_MW_ROOT)"]
    fn graph_ignores_unread_packet_fields() {
        let mut bytes = installed();
        let p = packet();
        let expected = settle(&bytes, &p);
        for field in [2, 4, 17, 23, 24] {
            let mut q = p;
            q[field] = 1024;
            assert_eq!(settle(&bytes, &q), expected, "field {field}");
        }
        bytes[0x1200 + 500] ^= 1;
        assert!(EngineBankController::new(&bytes).is_err());
    }

    #[test]
    #[ignore = "requires original CAR66 bank (NFS_MW_ROOT)"]
    fn tunnel_and_filter_context_retained_without_altering_sample_gain_pitch() {
        let bytes = installed();
        let p = packet();
        let expected = settle(&bytes, &p);
        for (field, value, control) in [(13, -32767, 8), (14, 0, 5), (21, 0, 6)] {
            let mut q = p;
            q[field] = value;
            let actual = settle(&bytes, &q);
            let mut changed = false;
            for (a, b) in actual.iter().zip(expected) {
                assert_eq!(
                    (a.sample_index, a.gain, a.pitch, a.playing, a.generation),
                    (b.sample_index, b.gain, b.pitch, b.playing, b.generation)
                );
                for c in 0..9 {
                    if c != control {
                        assert_eq!(a.controls[c], b.controls[c]);
                    }
                }
                changed |= a.controls[control] != b.controls[control];
            }
            assert!(
                changed,
                "field {field} must still reach its retained original control"
            );
        }
    }

    #[test]
    #[ignore = "requires original CAR66 bank (NFS_MW_ROOT)"]
    fn native_packet_domain_stays_finite_and_reset_replays_identically() {
        let bytes = installed();
        let mut c = EngineBankController::new(&bytes).unwrap();
        let mut p = packet();
        let mut first = Vec::new();
        for rpm in (0..=10000).step_by(250) {
            p[1] = rpm;
            p[3] = if rpm % 500 == 0 { 0 } else { 1024 };
            let voices = c.step(&p);
            assert!(voices.iter().all(|v| v.gain.is_finite()
                && (0.0..=1.0).contains(&v.gain)
                && v.pitch.is_finite()
                && (0.0..16.0).contains(&v.pitch)
                && (1..=8).contains(&v.sample_index)));
            first.push(voices);
        }
        c.reset();
        for (rpm, expected) in (0..=10000).step_by(250).zip(first) {
            p[1] = rpm;
            p[3] = if rpm % 500 == 0 { 0 } else { 1024 };
            assert_eq!(c.step(&p), expected);
        }
    }
}
