//! Host transport of native engine controls and original bank player commands.
//! Gain interpolation, device-rate conversion and reset/pause fades are explicit
//! host adapters. Original gain targets and grain splices are not retuned here.
use crate::{
    audio_assets::{BankSample, EngineAudioProfile},
    audio_native::EngineOutput,
    audio_voice::{BankVoice, EngineVoice},
};
use std::sync::Arc;

pub struct Mixer {
    pub engines: [EngineVoice; 2],
    pub auxiliary: crate::audio_bank_mix::BankMix<8>,
    pub tranny: Option<crate::audio_bank_mix::BankMix<3>>,
    pub sample_rate: u32,
    engine_minimum: f32,
    pitch: f32,
    gains: [f32; 2],
    gain_targets: [f32; 2],
    gain_steps: [f32; 2],
    gain_frames: u32,
    bank: Vec<Arc<BankSample>>,
    pub tires: Vec<BankVoice>,
    tire_gains: [f32; 7],
    tire_targets: [f32; 7],
    tire_steps: [f32; 7],
    tire_pitches: [f32; 7],
    tire_should_play: [bool; 7],
    tire_frames: u32,
    gate: f32,
    gate_target: f32,
    /// Offline attribution only; never changes gain, phase or sample selection.
    pub capture_stems: bool,
    pub last_stems: [f32; 5],
}

impl Mixer {
    pub fn new(
        profile: EngineAudioProfile,
        skids: Vec<BankSample>,
        sample_rate: u32,
    ) -> Result<Self, String> {
        if sample_rate == 0 || skids.is_empty() {
            return Err("missing audio device/sample bank".into());
        }
        let engine_minimum = profile.acceleration.min_rpm;
        let auxiliary = crate::audio_bank_mix::BankMix::new(profile.bank)?;
        let engines = [
            EngineVoice::new(Arc::new(profile.acceleration), engine_minimum)?,
            EngineVoice::new(Arc::new(profile.deceleration), engine_minimum)?,
        ];
        let bank: Vec<_> = skids.into_iter().map(Arc::new).collect();
        let tires = (0..7).map(|_| BankVoice::new(bank[0].clone())).collect();
        Ok(Self {
            engines,
            auxiliary,
            tranny: None,
            sample_rate,
            engine_minimum,
            pitch: 1.,
            gains: [0.; 2],
            gain_targets: [0.; 2],
            gain_steps: [0.; 2],
            gain_frames: 0,
            bank,
            tires,
            tire_gains: [0.; 7],
            tire_targets: [0.; 7],
            tire_steps: [0.; 7],
            tire_pitches: [1.; 7],
            tire_should_play: [false; 7],
            tire_frames: 0,
            gate: 0.,
            gate_target: 1.,
            capture_stems: false,
            last_stems: [0.; 5],
        })
    }

    pub fn engine_targets(&mut self, controls: EngineOutput, transport_frames: u32) {
        let requested = controls.mapped_rpm.max(self.engine_minimum);
        let ratio = if controls.mapped_rpm < self.engine_minimum {
            controls.mapped_rpm / self.engine_minimum
        } else {
            1.
        };
        //4eea00 /81e4be: Q12 voice pitch, ordinary self Doppler factor1.
        self.pitch = ((ratio * 4096.) as u32).min(u16::MAX as u32) as f32 / 4096.;
        for engine in &mut self.engines {
            engine.synth.set_rpm(requested);
        }
        //81d7ef stores the integer 0..127 gain times original890bf0.
        self.gain_targets = [
            controls.acceleration_voice_gain,
            controls.deceleration_voice_gain,
        ]
        .map(|g| f32::from(g) * f32::from_bits(0x3c01_0204));
        self.gain_frames = transport_frames.max(1);
        self.gain_steps = std::array::from_fn(|i| {
            (self.gain_targets[i] - self.gains[i]) / self.gain_frames as f32
        });
    }

    pub fn tire_target(
        &mut self,
        voice: usize,
        controls: crate::audio_skid::SkidVoice,
        transport_frames: u32,
        restart: bool,
    ) -> Result<(), &'static str> {
        let crate::audio_skid::SkidVoice {
            sample_index,
            playing,
            gain,
            pitch,
            ..
        } = controls;
        if voice >= self.tires.len() || !gain.is_finite() || !pitch.is_finite() || pitch < 0. {
            return Err("invalid original tire player command");
        }
        let player = &mut self.tires[voice];
        if playing {
            let sample = self
                .bank
                .iter()
                .find(|s| s.index == sample_index)
                .ok_or("original skid sample index missing")?;
            if !player.playing() || player.sample.index != sample_index || restart {
                player.sample = sample.clone();
                player.start();
            }
        }
        self.tire_should_play[voice] = playing;
        self.tire_targets[voice] = if playing { gain } else { 0. };
        self.tire_frames = transport_frames.max(1);
        self.tire_steps[voice] =
            (self.tire_targets[voice] - self.tire_gains[voice]) / self.tire_frames as f32;
        self.tire_pitches[voice] = pitch;
        Ok(())
    }
    pub fn paused(&mut self, paused: bool) {
        self.gate_target = if paused { 0. } else { 1. };
    }
    pub fn reported_rpm(&self) -> f32 {
        self.engines[1].synth.reported_rpm(self.pitch)
    }
    pub fn silent(&self) -> bool {
        self.gate == 0.
    }
    pub fn reset(&mut self, rpm: f32) {
        for voice in &mut self.engines {
            voice.reset(rpm.max(self.engine_minimum));
        }
        for voice in &mut self.tires {
            voice.stop();
        }
        self.auxiliary.reset();
        if let Some(tranny) = &mut self.tranny {
            tranny.reset();
        }
        self.gains = [0.; 2];
        self.gain_targets = [0.; 2];
        self.gain_steps = [0.; 2];
        self.tire_gains = [0.; 7];
        self.tire_targets = [0.; 7];
        self.tire_steps = [0.; 7];
        self.tire_should_play = [false; 7];
        self.gain_frames = 0;
        self.tire_frames = 0;
    }
    pub fn next_stereo(&mut self, engine_gain: f32, effects_gain: f32) -> [f32; 2] {
        //10ms mechanical fade for focus/pause/reset; never an engine/tire curve.
        let gate_step = 1. / (self.sample_rate as f32 * 0.01);
        self.gate = self
            .gate_target
            .clamp(self.gate - gate_step, self.gate + gate_step);
        if self.gate == 0. {
            if self.capture_stems {
                self.last_stems = [0.; 5];
            }
            return [0.; 2];
        }
        if self.gain_frames > 0 {
            for i in 0..2 {
                self.gains[i] += self.gain_steps[i];
            }
            self.gain_frames -= 1;
            if self.gain_frames == 0 {
                self.gains = self.gain_targets;
            }
        }
        if self.tire_frames > 0 {
            for i in 0..7 {
                self.tire_gains[i] += self.tire_steps[i];
            }
            self.tire_frames -= 1;
            if self.tire_frames == 0 {
                self.tire_gains = self.tire_targets;
            }
        }
        let mut value = 0.;
        for i in 0..2 {
            let sample = self.engines[i].next(self.sample_rate, self.pitch) * self.gains[i];
            value += sample;
            if self.capture_stems {
                self.last_stems[i] = sample * self.gate;
            }
        }
        let auxiliary = self.auxiliary.next(self.sample_rate);
        value += auxiliary;
        if self.capture_stems {
            self.last_stems[2] = auxiliary * self.gate;
            self.last_stems[3] = 0.;
        }
        value *= engine_gain;
        for i in 0..7 {
            if !self.tire_should_play[i] && self.tire_gains[i] == 0. {
                self.tires[i].stop();
            }
            let sample =
                self.tires[i].next(self.sample_rate, self.tire_pitches[i]) * self.tire_gains[i];
            value += sample * effects_gain;
            if self.capture_stems {
                self.last_stems[3] += sample * self.gate;
            }
        }
        // Original separate CAR_TRANNY instance. Existing engine/tire summation
        // and commands are preserved; attribution is measured before addition.
        let tranny = self
            .tranny
            .as_mut()
            .map_or(0., |bank| bank.next(self.sample_rate));
        value += tranny * engine_gain;
        if self.capture_stems {
            self.last_stems[4] = tranny * self.gate;
        }
        [value * self.gate; 2]
    }
}
