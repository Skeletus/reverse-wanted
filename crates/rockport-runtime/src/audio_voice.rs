//! Transport adapters around original PCM/GIN scheduling. Linear device-rate
//! conversion is explicit host behavior; it does not change RPM or tire policy.
use crate::{
    audio_assets::{BankSample, Gin},
    audio_ginsu::Ginsu,
};
use std::sync::Arc;

pub struct EngineVoice {
    pub synth: Ginsu,
    index: usize,
    startup_blocks: u8,
    phase: f64,
    pair: [f32; 2],
}
impl EngineVoice {
    pub fn new(gin: Arc<Gin>, rpm: f32) -> Result<Self, String> {
        let mut s = Self {
            synth: Ginsu::new(gin, rpm)?,
            index: 0,
            startup_blocks: 1,
            phase: 0.,
            pair: [0.; 2],
        };
        s.pair = [s.source_sample(), s.source_sample()];
        Ok(s)
    }
    pub fn reset(&mut self, rpm: f32) {
        self.synth.reset(rpm);
        self.index = 0;
        self.startup_blocks = 1;
        self.phase = 0.;
        self.pair = [self.source_sample(), self.source_sample()];
    }
    fn source_sample(&mut self) -> f32 {
        if self.index >= self.synth.valid {
            if self.startup_blocks > 0 {
                //4e8ca0 submits two zero-filled source buffers before callbacks.
                self.startup_blocks -= 1;
            } else {
                self.synth.render_block();
            }
            self.index = 0;
        }
        let v = f32::from(self.synth.samples()[self.index]) / 32768.;
        self.index += 1;
        v
    }
    pub fn next(&mut self, output_rate: u32, pitch: f32) -> f32 {
        let value = self.pair[0] + (self.pair[1] - self.pair[0]) * self.phase as f32;
        self.phase +=
            f64::from(self.synth.gin.sample_rate) / f64::from(output_rate) * f64::from(pitch);
        while self.phase >= 1. {
            self.phase -= 1.;
            self.pair[0] = self.pair[1];
            self.pair[1] = self.source_sample();
        }
        value
    }
}

/// The bank supplies its loop region. A region is never inferred from a sample
/// name, duration, zero crossing, steering command or guessed slip threshold.
pub struct BankVoice {
    pub sample: Arc<BankSample>,
    position: f64,
    playing: bool,
}
impl BankVoice {
    pub fn new(sample: Arc<BankSample>) -> Self {
        Self {
            sample,
            position: 0.,
            playing: false,
        }
    }
    pub fn playing(&self) -> bool {
        self.playing
    }
    pub fn start(&mut self) {
        self.position = 0.;
        self.playing = true;
    }
    pub fn stop(&mut self) {
        self.playing = false;
    }
    pub fn next(&mut self, output_rate: u32, pitch: f32) -> f32 {
        self.advance::<true>(output_rate, pitch)
    }
    pub fn advance_silent(&mut self, output_rate: u32, pitch: f32) {
        self.advance::<false>(output_rate, pitch);
    }
    fn advance<const AUDIBLE: bool>(&mut self, output_rate: u32, pitch: f32) -> f32 {
        if !self.playing {
            return 0.;
        }
        let (start, end) = self
            .sample
            .loop_region
            .unwrap_or((0, self.sample.pcm.len()));
        if self.position >= end as f64 {
            if self.sample.loop_region.is_some() {
                self.position =
                    start as f64 + (self.position - start as f64) % (end - start) as f64;
            } else {
                self.playing = false;
                return 0.;
            }
        }
        let value = if AUDIBLE {
            let i = self.position as usize;
            let j = if i + 1 < end {
                i + 1
            } else if self.sample.loop_region.is_some() {
                start
            } else {
                i
            };
            self.sample.pcm[i]
                + (self.sample.pcm[j] - self.sample.pcm[i]) * (self.position - i as f64) as f32
        } else {
            0.
        };
        self.position +=
            f64::from(self.sample.sample_rate) / f64::from(output_rate) * f64::from(pitch);
        value
    }
}
