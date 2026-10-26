//! Device transport for recovered AEMS commands. Original graph owns targets;
//! interpolation and device-rate conversion are the existing host adapters.
use crate::{audio_assets::BankSample, audio_voice::BankVoice};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Command {
    pub sample_index: usize,
    pub playing: bool,
    pub gain: f32,
    pub pitch: f32,
}

pub struct BankMix<const N: usize> {
    bank: Vec<Arc<BankSample>>,
    voices: [BankVoice; N],
    gains: [f32; N],
    targets: [f32; N],
    steps: [f32; N],
    pitches: [f32; N],
    should_play: [bool; N],
    remaining: u32,
}

impl<const N: usize> BankMix<N> {
    pub fn new(samples: Vec<BankSample>) -> Result<Self, String> {
        if samples.is_empty() {
            return Err("missing original AEMS samples".into());
        }
        let bank: Vec<_> = samples.into_iter().map(Arc::new).collect();
        let voices = std::array::from_fn(|_| BankVoice::new(bank[0].clone()));
        Ok(Self {
            bank,
            voices,
            gains: [0.; N],
            targets: [0.; N],
            steps: [0.; N],
            pitches: [1.; N],
            should_play: [false; N],
            remaining: 0,
        })
    }

    pub fn target(
        &mut self,
        index: usize,
        command: Command,
        frames: u32,
        restart: bool,
    ) -> Result<(), &'static str> {
        if index >= N
            || !command.gain.is_finite()
            || !command.pitch.is_finite()
            || command.gain < 0.
            || command.pitch < 0.
        {
            return Err("invalid original AEMS player command");
        }
        let voice = &mut self.voices[index];
        if command.playing {
            let sample = self
                .bank
                .iter()
                .find(|s| s.index == command.sample_index)
                .ok_or("original AEMS sample index missing")?;
            if !voice.playing() || voice.sample.index != command.sample_index || restart {
                voice.sample = sample.clone();
                voice.start();
            }
        }
        self.should_play[index] = command.playing;
        self.targets[index] = if command.playing { command.gain } else { 0. };
        self.remaining = frames.max(1);
        self.steps[index] = (self.targets[index] - self.gains[index]) / self.remaining as f32;
        self.pitches[index] = command.pitch;
        Ok(())
    }

    pub fn reset(&mut self) {
        for voice in &mut self.voices {
            voice.stop();
        }
        self.gains = [0.; N];
        self.targets = [0.; N];
        self.steps = [0.; N];
        self.should_play = [false; N];
        self.remaining = 0;
    }

    pub fn next(&mut self, sample_rate: u32) -> f32 {
        if self.remaining > 0 {
            for i in 0..N {
                self.gains[i] += self.steps[i];
            }
            self.remaining -= 1;
            if self.remaining == 0 {
                self.gains = self.targets;
            }
        }
        let mut value = 0.;
        for i in 0..N {
            if !self.should_play[i] && self.gains[i] == 0. {
                self.voices[i].stop();
            }
            value += self.voices[i].next(sample_rate, self.pitches[i]) * self.gains[i];
        }
        value
    }
}
