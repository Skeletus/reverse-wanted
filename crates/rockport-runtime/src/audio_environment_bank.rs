//! Original Stich_Collision_MB ABKC graph, isolated from vehicle audio controllers.
//! Native event AEMS_StichCollision (1f9a344f), 4ad8a0 ten-i32 packet.
//! Exact bounded graph dataflow; host voice allocation/positional mixing are adapters.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnvironmentBankVoice {
    pub sample_index: usize,
    pub gain: f32,
    pub pitch: f32,
    pub playing: bool,
    pub generation: u64,
    pub controls: [i32; 9],
}
impl Default for EnvironmentBankVoice {
    fn default() -> Self {
        Self {
            sample_index: 1,
            gain: 0.,
            pitch: 1.,
            playing: false,
            generation: 0,
            controls: [0; 9],
        }
    }
}
#[derive(Clone, Copy)]
enum Op {
    Load(u16),
    Store(u16),
    Add(u16),
    Call(u8, u16),
}
include!("audio_environment_bank_program.rs");
#[derive(Clone)]
pub struct EnvironmentBankController {
    bank: std::sync::Arc<[u8]>,
    data: Vec<u8>,
    initial: std::sync::Arc<[u8]>,
    players: [usize; 1],
    voices: [EnvironmentBankVoice; 1],
    shutdown: bool,
    durations_ms: std::sync::Arc<[i32]>,
    remaining_ms: i32,
    elapsed_ms: i32,
}
fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}
fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |v, b| {
        (v ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3)
    })
}
impl EnvironmentBankController {
    pub fn new(bank: &[u8]) -> Result<Self, String> {
        Self::load(bank).map(|(graph, _)| graph)
    }
    pub(crate) fn load(
        bank: &[u8],
    ) -> Result<(Self, Vec<crate::audio_assets::BankSample>), String> {
        if bank.get(..4) != Some(b"ABKC") || word(bank, 0x1c) != Some(0x5c) {
            return Err("Unsupported environmental ABKC".into());
        }
        if word(bank, 0x84) != Some(0x9c)
            || word(bank, 0x88) != Some(0x2a0)
            || word(bank, 0x8c) != Some(0x2b4)
            || bank.get(0x80) != Some(&1)
            || word(bank, 0x98) != Some(0x194)
        {
            return Err("Collision bank module layout differs".into());
        }
        if bank.get(0x9c..0x2a0).map(fingerprint) != Some(CODE_FNV64)
            || bank.get(0x2a0..0x554).map(fingerprint) != Some(DATA_FNV64)
        {
            return Err("Collision bank graph differs from verified source".into());
        }
        if word(bank, 0x554) != Some(171)
            || bank.get(0xbda90..0xbda94) != Some(&0x1f9a344fu32.to_le_bytes())
        {
            return Err("Collision sound table/event mapping differs".into());
        }
        for i in 0..171 {
            let e = 0x558 + i * 12;
            if bank.get(e) != Some(&0)
                || word(bank, e + 4) != Some(i as u32 + 1)
                || word(bank, e + 8) != Some(0)
            {
                return Err("Collision sample map differs".into());
            }
        }
        let initial = bank[0x2a0..0x554].to_vec();
        let samples = crate::audio_assets::decode_abk(bank)?;
        let mut durations_ms = vec![0; 172];
        for sample in &samples {
            if sample.index < durations_ms.len() && sample.sample_rate != 0 {
                durations_ms[sample.index] =
                    Self::round(sample.pcm.len() as f32 * 1000. / sample.sample_rate as f32);
            }
        }
        Ok((
            Self {
                bank: bank.into(),
                data: initial.clone(),
                initial: initial.into(),
                players: [0x194],
                voices: [EnvironmentBankVoice::default()],
                shutdown: false,
                durations_ms: durations_ms.into(),
                remaining_ms: 0,
                elapsed_ms: 0,
            },
            samples,
        ))
    }
    pub fn reset(&mut self) {
        self.data.copy_from_slice(&self.initial);
        self.voices = [EnvironmentBankVoice::default()];
        self.shutdown = false;
        self.remaining_ms = 0;
        self.elapsed_ms = 0;
    }
    /// Native4ad8a0 packet: category, selector, gainQ15, pitchQ12, pan,
    /// delay_ms, gain cap, spatial control, range control, trailing control.
    /// Last four names remain host-facing raw controls until their consumer is resolved.
    pub fn step(&mut self, packet: &[i32; 10]) -> EnvironmentBankVoice {
        self.step_with_interval_ms(packet, 20.)
    }
    pub fn step_with_interval_ms(
        &mut self,
        packet: &[i32; 10],
        interval_ms: f32,
    ) -> EnvironmentBankVoice {
        if self.shutdown || !interval_ms.is_finite() {
            return self.voices[0];
        }
        let dt = if interval_ms == -1. {
            20.
        } else {
            interval_ms.clamp(10., 100.)
        };
        for (i, v) in packet.iter().enumerate() {
            self.set_i(0x40 / 4 + i, *v);
        }
        let mut a = 0;
        for op in PROGRAM {
            match *op {
                Op::Load(n) => a = self.i(n as usize),
                Op::Store(n) => self.set_i(n as usize, a),
                Op::Add(n) => a = a.wrapping_add(self.i(n as usize)),
                Op::Call(k, n) => a = self.primitive(k, n as usize, dt),
            }
        }
        self.voices[0]
    }
    /// Host decoder completion supplies the native player's inactive callback.
    /// Stale completions cannot end a newer voice.
    pub fn complete_voice(&mut self, generation: u64) {
        if self.voices[0].generation == generation {
            self.voices[0].playing = false;
            self.data[0x194 + 16] = 0xff;
            self.remaining_ms = 0;
        }
    }
    pub fn is_finished(&self) -> bool {
        self.shutdown
    }
    /// Native81a451 exposes decoded voice progress in milliseconds. The mixer
    /// supplies source-frame progress; graph time is not audio playback time.
    pub fn set_voice_progress(&mut self, generation: u64, elapsed_ms: i32, remaining_ms: i32) {
        if self.voices[0].generation == generation {
            self.elapsed_ms = elapsed_ms.max(0);
            self.remaining_ms = remaining_ms.max(0);
        }
    }
    fn i(&self, n: usize) -> i32 {
        i32::from_le_bytes(self.data[n * 4..n * 4 + 4].try_into().unwrap())
    }
    fn set_i(&mut self, n: usize, v: i32) {
        self.data[n * 4..n * 4 + 4].copy_from_slice(&v.to_le_bytes());
    }
    fn f(&self, n: usize) -> f32 {
        f32::from_bits(self.i(n) as u32)
    }
    fn set_f(&mut self, n: usize, v: f32) {
        self.set_i(n, v.to_bits() as i32);
    }
    fn u16(&self, n: usize) -> u16 {
        u16::from_le_bytes(self.data[n..n + 2].try_into().unwrap())
    }
    fn round(v: f32) -> i32 {
        v.round_ties_even() as i32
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
            17 => {
                let selected = self.i(n + 1);
                if selected > 0 && selected <= i32::from(self.data[n * 4]) {
                    self.i(n + selected as usize + 1)
                } else {
                    0
                }
            }
            21 => {
                let count = usize::from(self.data[n * 4]).max(1);
                let mut value = f64::from(self.i(n + 2));
                for i in 1..count {
                    value *= f64::from(self.i(n + 2 + i));
                }
                Self::round((value * f64::from(self.f(n + 1))) as f32)
            }
            27 => self.player(n),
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
                self.remaining_ms = self.durations_ms[self.voices[id].sample_index];
                self.elapsed_ms = 0;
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
        //81a451 writes remaining/elapsed outputs after the seven control triples.
        self.set_i(n + 28, self.remaining_ms);
        self.set_i(n + 29, self.elapsed_ms);
        i32::from(self.voices[id].playing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unverified_bank() {
        assert!(EnvironmentBankController::new(&[]).is_err());
    }
    #[test]
    #[ignore = "requires original installed collision bank"]
    fn original_collision_graph_selection_completion_and_reset() {
        let root = std::env::var("NFS_MW_ROOT")
            .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let bank = std::fs::read(
            std::path::Path::new(&root).join("SOUND/IG_GLOBAL/Stich_Collision_MB.abk"),
        )
        .unwrap();
        let mut graph = EnvironmentBankController::new(&bank).unwrap();
        for selector in [61, 64, 67, 133, 137] {
            graph.reset();
            let packet = [0, selector, 23000, 4096, 0, 0, 32767, 0, 25000, 0];
            let mut voices = Vec::new();
            for _ in 0..20 {
                voices.push(graph.step(&packet));
            }
            let voice = *voices
                .iter()
                .find(|v| v.playing)
                .expect("original sample starts");
            assert_eq!(voice.sample_index, selector as usize + 1);
            assert!(voice.gain > 0. && voice.pitch > 0.);
            assert_eq!(voices.iter().map(|v| v.generation).max(), Some(1));
            graph.complete_voice(voice.generation);
            for _ in 0..40 {
                graph.step(&packet);
            }
            assert!(
                graph.is_finished(),
                "original graph shuts down after sample completion"
            );
            graph.reset();
            let repeated = (0..20).map(|_| graph.step(&packet)).collect::<Vec<_>>();
            assert_eq!(voices, repeated);
        }
        for at in [0x9c, 0x2c0, 0x558 + 4, 0xbda90] {
            let mut changed = bank.clone();
            changed[at] ^= 1;
            assert!(EnvironmentBankController::new(&changed).is_err());
        }
    }
}
