//! Original CAR_TRANNY ABKC graph, isolated from the approved engine bank.
//! Source fce5bd8e...f8d6c; speed.exe80774c2e...53c.39 imported primitive calls.
//! Startup gain follows native byte quantization and changed-target Q15 updates.
//! No physical state, engine samples, Ginsu, reverse CAR_WHINE or SKID changes.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrannyBankVoice {
    /// BNKl sound index, matching audio_assets::BankSample::index (1..=2).
    pub sample_index: usize,
    pub gain: f32,
    pub pitch: f32,
    pub playing: bool,
    /// Changes only on the original player start transition.
    pub generation: u64,
    /// Original player parameter IDs 0..8; spatial/filter adapters remain separate.
    pub controls: [i32; 9],
}

impl Default for TrannyBankVoice {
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
    StoreA(u16),
    AddA(u16),
    Call(u8, u16),
}

include!("audio_tranny_bank_program.rs");

#[derive(Clone)]
pub struct TrannyBankController {
    bank: Vec<u8>,
    data: Vec<u8>,
    initial: Vec<u8>,
    players: [usize; 3],
    voices: [TrannyBankVoice; 3],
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

impl TrannyBankController {
    pub fn new(bank: &[u8]) -> Result<Self, String> {
        if bank.get(..4) != Some(b"ABKC") {
            return Err("CAR_TRANNY bank is not ABKC".into());
        }
        let module = word(bank, 0x1c).ok_or("Missing ABKC module")? as usize;
        let code = word(bank, module + 0x28).ok_or("Missing ABKC code")? as usize;
        let data = word(bank, module + 0x2c).ok_or("Missing ABKC graph")? as usize;
        let size = word(bank, module + 0x30).ok_or("Missing ABKC graph size")? as usize;
        if module != 0x5c
            || code != 0xa4
            || data != 0x360
            || size != 0x438
            || bank.get(code..data).map(fingerprint) != Some(CODE_FNV64)
        {
            return Err("CAR_TRANNY controller differs from the recovered original graph".into());
        }
        if word(bank, 0x20) != Some(0xc00)
            || bank.get(0x798..0xc00).map(fingerprint) != Some(RESOURCE_FNV64)
        {
            return Err("CAR_TRANNY original sample and curve tables differ".into());
        }
        let initial = bank
            .get(data..data + size)
            .ok_or("Truncated CAR_TRANNY graph")?
            .to_vec();
        if fingerprint(&initial) != DATA_FNV64 {
            return Err(
                "CAR_TRANNY graph state layout differs from the recovered original bank".into(),
            );
        }
        if word(&initial, 0x3c) != Some(9) {
            return Err("CAR_TRANNY parameter packet differs from the recovered 9 fields".into());
        }
        let mut players = [0; 3];
        for (i, entry) in players.iter_mut().enumerate() {
            *entry = word(bank, module + 0x3c + i * 4).ok_or("Missing CAR_TRANNY player")? as usize;
            if *entry != [0x154, 0x34c, 0x3c4][i]
                || *entry + 0x64 > initial.len()
                || initial[*entry + 0xe] != 6
            {
                return Err(
                    "CAR_TRANNY player layout differs from the recovered six controls".into(),
                );
            }
            let table =
                word(&initial, *entry + 4).ok_or("Missing CAR_TRANNY sample table")? as usize;
            if word(bank, table) != Some(2) || table + 28 > bank.len() {
                return Err("CAR_TRANNY sample table differs from the recovered two sounds".into());
            }
        }
        let controller = Self {
            bank: bank.to_vec(),
            data: initial.clone(),
            initial,
            players,
            voices: [TrannyBankVoice::default(); 3],
            rng: [0; 6],
            shutdown: false,
        };
        // Validate all immutable curve definitions before the real-time path.
        for op in PROGRAM {
            if let Op::Call(15, node) = *op {
                let pointer = controller.i(usize::from(node)) as usize;
                if pointer + 16 > bank.len() {
                    return Err("Truncated CAR_TRANNY curve header".into());
                }
                let count = controller.bank_u16(pointer + 2) as usize;
                let width = match controller.bank.get(pointer) {
                    Some(1) => 1,
                    Some(2) => 2,
                    Some(_) => 4,
                    None => return Err("Invalid CAR_TRANNY curve".into()),
                };
                let low = word(bank, pointer + 4).ok_or("Truncated CAR_TRANNY curve")? as i32;
                let high = word(bank, pointer + 8).ok_or("Truncated CAR_TRANNY curve")? as i32;
                let scale =
                    f32::from_bits(word(bank, pointer + 12).ok_or("Truncated CAR_TRANNY curve")?);
                if count == 0
                    || pointer + 16 + count * width > controller.bank.len()
                    || low > high
                    || !scale.is_finite()
                    || scale < 0.0
                    || (scale == 1.0 && i64::from(high) - i64::from(low) >= count as i64)
                {
                    return Err("Invalid CAR_TRANNY curve definition".into());
                }
            }
        }
        Ok(controller)
    }

    pub fn reset(&mut self) {
        self.data.copy_from_slice(&self.initial);
        self.voices = [TrannyBankVoice::default(); 3];
        self.rng = [0; 6];
        self.shutdown = false;
    }

    /// One original default AEMS graph interval (20ms,81ed47/81e668).
    /// Packet is the 9 i32 fields from native 4ee3e0 CAR_TRANNY params+4..+24.
    /// The host schedules this independently of physics; this function allocates
    /// nothing, performs no I/O and never mutates the vehicle simulation.
    pub fn step(&mut self, packet: &[i32; 9]) -> [TrannyBankVoice; 3] {
        self.step_with_interval_ms(packet, 20.0)
    }

    pub fn step_with_interval_ms(
        &mut self,
        packet: &[i32; 9],
        interval_ms: f32,
    ) -> [TrannyBankVoice; 3] {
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
        let mut a = 0i32;
        for op in PROGRAM {
            match *op {
                Op::LoadA(n) => a = self.i(usize::from(n)),
                Op::StoreA(n) => self.set_i(usize::from(n), a),
                Op::AddA(n) => a = a.wrapping_add(self.i(usize::from(n))),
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
            //819b49: one-shot timer, reset by a nonzero trigger. Expiration
            //is elapsed>=duration and is tested before adding this interval.
            11 => {
                if self.i(n + 2) != 0 {
                    self.set_f(n, 0.0);
                }
                if self.f(n) >= 0.0 {
                    if self.f(n) >= self.i(n + 3) as f32 {
                        self.set_f(n, -1.0);
                        self.data[n * 4 + 4] = 1;
                        return 1;
                    }
                    self.set_f(n, self.f(n) + dt);
                }
                self.data[n * 4 + 4] = 0;
                0
            }
            //819b90: first asserted trigger chooses its paired value;
            //no trigger preserves the previously selected output.
            12 => {
                let base = n * 4;
                let triggers = n + usize::from(self.u16(base)) / 4;
                for i in 0..usize::from(self.data[base + 2]) {
                    if self.i(triggers + i) != 0 {
                        self.set_i(n + 1, self.i(n + 2 + i));
                        break;
                    }
                }
                self.i(n + 1)
            }
            13 => i32::from((1..=usize::from(self.data[n * 4])).any(|i| self.i(n + i) != 0)),
            14 => self.segment_envelope(n, dt),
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

    //819be2 configures the selected segment, preserving the original f32
    //stores and the x87 intermediate across division/multiplication.
    fn envelope_segment(&mut self, n: usize, dt: f32) {
        let segment = usize::from(self.data[n * 4 + 3]);
        let duration = self.f(n + 6 + segment * 2);
        self.set_f(n + 1, duration);
        let slope = (f64::from(self.f(n + 7 + segment * 2)) - f64::from(self.f(n + 3)))
            / f64::from(duration);
        self.set_f(n + 2, (slope * f64::from(dt)) as f32);
    }

    //819c07: original gated multi-segment envelope. States1/3 advance,
    //2 holds; entering1 from0 restarts and entering3 can jump to release.
    fn segment_envelope(&mut self, n: usize, dt: f32) -> i32 {
        let base = n * 4;
        let input = n + usize::from(self.u16(base)) / 4;
        let state = self.i(input);
        let previous = self.data[base + 2];
        let segment = self.data[base + 3];
        let release = self.u16(base + 18) as i16;
        if state == 1 && previous == 0 {
            self.data[base + 3] = 0;
            self.set_f(n + 3, self.f(n + 5));
            self.envelope_segment(n, dt);
        } else if state == 3 && previous != 3 && (i16::from(segment)) < release {
            self.data[base + 3] = release as u8;
            self.envelope_segment(n, dt);
        } else if (state == 1 || state == 3) && segment < self.data[base + 16] {
            let remaining = self.f(n + 1) - dt;
            self.set_f(n + 1, remaining);
            if remaining <= 0.0 {
                self.set_f(n + 3, self.f(n + 7 + usize::from(segment) * 2));
                let next = segment.wrapping_add(1);
                self.data[base + 3] = next;
                if next < self.data[base + 16] {
                    self.envelope_segment(n, dt);
                } else {
                    self.set_f(n + 3, 0.0);
                }
            } else {
                self.set_f(n + 3, self.f(n + 2) + self.f(n + 3));
            }
        } else if state != 2 {
            self.set_f(n + 3, 0.0);
        }
        self.data[base + 2] = state as u8;
        Self::round(self.f(n + 3))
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
    fn empty() -> TrannyBankController {
        TrannyBankController {
            bank: vec![],
            data: vec![0; 256],
            initial: vec![0; 256],
            players: [0; 3],
            voices: [TrannyBankVoice::default(); 3],
            rng: [0; 6],
            shutdown: false,
        }
    }
    fn installed() -> Vec<u8> {
        let root = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
        std::fs::read(std::path::PathBuf::from(root).join("SOUND/ENGINE/CAR_TRANNY.abk")).unwrap()
    }
    #[test]
    fn malformed_bank_rejected_without_graph_execution() {
        for bytes in [vec![], b"ABKC".to_vec(), vec![0; 4096]] {
            assert!(TrannyBankController::new(&bytes).is_err());
        }
    }
    #[test]
    fn native_timer_expires_before_increment_and_latch_uses_first_trigger() {
        let mut g = empty();
        g.set_f(0, -1.);
        g.set_i(3, 50);
        assert_eq!(g.primitive(11, 0, 20.), 0);
        assert_eq!(g.f(0), -1.);
        g.set_i(2, 1);
        assert_eq!(g.primitive(11, 0, 20.), 0);
        assert_eq!(g.f(0), 20.);
        g.set_i(2, 0);
        assert_eq!(g.primitive(11, 0, 20.), 0);
        assert_eq!(g.primitive(11, 0, 20.), 0);
        assert_eq!(g.f(0), 60.);
        assert_eq!(g.primitive(11, 0, 20.), 1);
        assert_eq!(g.f(0), -1.);
        assert_eq!(g.primitive(11, 0, 20.), 0);
        g.data.fill(0);
        g.set_u16(0, 20);
        g.data[2] = 3;
        for (n, v) in [(2, 11), (3, 22), (4, 33), (6, 1), (7, 1)] {
            g.set_i(n, v);
        }
        assert_eq!(g.primitive(12, 0, 20.), 22);
        g.set_i(6, 0);
        g.set_i(7, 0);
        assert_eq!(g.primitive(12, 0, 20.), 22);
        g.set_i(5, 1);
        g.set_i(6, 1);
        assert_eq!(g.primitive(12, 0, 20.), 11);
    }
    #[test]
    fn native_envelope_segment_end_hold_and_release_order() {
        let mut g = empty();
        g.set_u16(0, 40);
        g.data[16] = 2;
        g.set_u16(18, 1);
        for (n, v) in [(5, 10.), (6, 20.), (7, 30.), (8, 40.), (9, 50.)] {
            g.set_f(n, v);
        }
        g.set_i(10, 1);
        assert_eq!(g.primitive(14, 0, 20.), 10); // Entry initializes, does not advance.
        g.set_i(10, 2);
        assert_eq!(g.primitive(14, 0, 20.), 10); // State2 holds.
        g.set_i(10, 1);
        assert_eq!(g.primitive(14, 0, 20.), 30); // Segment boundary sets exact target.
        assert_eq!(g.primitive(14, 0, 20.), 40);
        assert_eq!(g.primitive(14, 0, 20.), 0); // End of final segment clears value.
        g.set_i(10, 0);
        g.primitive(14, 0, 20.);
        g.set_i(10, 1);
        assert_eq!(g.primitive(14, 0, 20.), 10);
        g.set_i(10, 3);
        assert_eq!(g.primitive(14, 0, 20.), 10); // Jump to release segment.
        assert_eq!(g.data[3], 1);
        assert_eq!(g.primitive(14, 0, 20.), 30);
        assert_eq!(g.primitive(14, 0, 20.), 0);
    }
    #[test]
    #[ignore = "requires original NFS_MW_ROOT installation"]
    fn original_bank_rejects_mutated_code_state_curve_table_and_players() {
        let b = installed();
        assert!(TrannyBankController::new(&b).is_ok());
        for at in [0xa4, 0x360, 0x798, 0x86c, 0xae4, 0x5c + 0x3c] {
            let mut changed = b.clone();
            changed[at] ^= 1;
            assert!(
                TrannyBankController::new(&changed).is_err(),
                "accepted mutation{at:x}"
            );
        }
    }
    #[test]
    #[ignore = "requires original NFS_MW_ROOT installation"]
    fn bmw_speed_curve_commands_and_reset_replay_are_exact() {
        let mut g = TrannyBankController::new(&installed()).unwrap();
        let p = [60, 500, 32767, 0, 4096, 25000, 0, 0, 0];
        let first = g.step(&p);
        assert_eq!(first[1].sample_index, 2);
        assert_eq!(first[1].controls[0], 4648);
        assert_eq!(first[1].controls[2], 203);
        assert_eq!(first[1].gain, 0.); // Original startup byte203>>8 is zero.
        assert_eq!(first[2].sample_index, 1);
        assert_eq!(first[2].controls[0], 5148);
        assert_eq!(first[2].controls[2], 3376);
        assert_eq!(first[2].gain, 13. * f32::from_bits(0x3c01_0204));
        let mut last = first;
        for _ in 1..150 {
            last = g.step(&p);
        }
        assert!(!last[0].playing);
        assert_eq!(last[1].controls[2], 1016);
        assert_eq!(last[2].controls[2], 16884);
        assert_eq!(last[1].pitch, 4648. / 4096.);
        assert_eq!(last[2].pitch, 5148. / 4096.);
        g.reset();
        assert_eq!(g.step(&p), first);
        for _ in 1..150 {
            g.step(&p);
        }
        assert_eq!(g.step(&p), last);
    }
    #[test]
    #[ignore = "requires original NFS_MW_ROOT installation"]
    fn graph_speed_shift_domain_is_finite_without_invented_voice_restarts() {
        let b = installed();
        for speed in [0, 100, 250, 500, 750, 1000, 1458, 2000, 4000, 10000] {
            let mut g = TrannyBankController::new(&b).unwrap();
            let mut p = [60, speed, 32767, 0, 4096, 25000, 0, 0, 0];
            for tick in 0..150 {
                p[8] = i32::from((30..50).contains(&tick));
                for v in g.step(&p) {
                    assert!(v.gain.is_finite() && v.pitch.is_finite());
                    assert!((1..=2).contains(&v.sample_index));
                    assert!((0.0..=1.01).contains(&v.gain));
                }
            }
        }
    }
}
