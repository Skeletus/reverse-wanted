//! Civilian and air support PCM voices share the device mix and stereo controls.
use crate::audio_assets::BankSample;
use crate::audio_voice::BankVoice;
use crossbeam_queue::ArrayQueue;
use std::sync::Arc;

pub(crate) const VOICES: usize = 8;

#[derive(Clone, Copy, Default)]
pub(crate) struct Source {
    pub id: usize,
    pub truck: bool,
    pub gain: [f32; 2],
    pub pitch: f32,
    pub gear: i32,
    pub horn: f32,
    pub skid: f32,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Rotor {
    pub pitch: f32,
    pub gain: [f32; 2],
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Frame {
    pub cars: [Source; VOICES],
    pub air: Option<Rotor>,
}
pub(crate) type Mailbox = Arc<ArrayQueue<Frame>>;

#[derive(Default)]
struct Voice {
    source: Source,
    phase: f64,
    pitch: f32,
    shift_cut: f32,
    horn_phase: f64,
    skid_phase: f64,
    skid_gain: f32,
    horn_active: bool,
    horn_gate: bool,
}

pub(crate) struct Renderer {
    bank: Vec<BankSample>,
    horns: Option<[BankSample; 2]>,
    skid: Option<BankSample>,
    voices: [Voice; VOICES],
    rotor: Option<BankVoice>,
    rotor_target: Option<Rotor>,
    rotor_mix: Rotor,
    rate: f64,
    active: bool,
    pub mailbox: Mailbox,
}

impl Renderer {
    pub fn load(root: &std::path::Path, rate: u32) -> Option<Self> {
        let bank = crate::audio_assets::load_abk(&root.join("SOUND/IG_GLOBAL/TRAFFIC_MB.abk"))
            .map_err(|error| eprintln!("Civilian traffic bank unavailable: {error}"))
            .ok()?;
        if bank.len() != 8 || bank[..2].iter().any(|sample| sample.loop_region.is_none()) {
            eprintln!("Unsupported civilian traffic bank layout");
            return None;
        }
        Some(Self {
            // Installed PC FX_Helicopter_MB has a single looping BNKl entry
            // at index 25. Its short one-shot layers require event controls.
            rotor: crate::audio_assets::load_abk(
                &root.join("SOUND/IG_GLOBAL/FX_Helicopter_MB.abk"),
            )
            .ok()
            .and_then(|bank| {
                bank.into_iter()
                    .find(|s| s.index == 25 && s.loop_region.is_some())
            })
            .map(|sample| BankVoice::new(Arc::new(sample))),
            rotor_target: None,
            rotor_mix: Rotor::default(),
            horns: crate::audio_assets::load_abk(&root.join("SOUND/IG_GLOBAL/ENV_COMMON_MB.abk"))
                .ok()
                .and_then(|bank| {
                    // ENV_STATIC is the native horn carrier. These two timbres are
                    // provisional until the per-vehicle event selector is decoded.
                    let mut samples = bank.into_iter();
                    let truck = samples.find(|sample| sample.index == 2)?;
                    let car = samples.find(|sample| sample.index == 4)?;
                    Some([car, truck])
                }),
            skid: crate::audio_assets::load_abk(&root.join("SOUND/SKIDS/SKID_BIG_MB.abk"))
                .ok()
                .and_then(|bank| bank.into_iter().find(|sample| sample.loop_region.is_some())),
            bank,
            voices: Default::default(),
            rate: f64::from(rate),
            active: false,
            mailbox: Arc::new(ArrayQueue::new(2)),
        })
    }

    pub fn begin_buffer(&mut self, reset: bool) {
        let mut frame = None;
        while let Some(next) = self.mailbox.pop() {
            frame = Some(next);
        }
        if reset {
            self.voices = Default::default();
            if let Some(rotor) = &mut self.rotor {
                rotor.stop();
            }
            self.rotor_target = None;
            self.active = false;
            return;
        }
        let Some(Frame { cars: frame, air }) = frame else {
            return;
        };
        self.rotor_target = air;
        if let (Some(voice), Some(target)) = (&mut self.rotor, air) {
            if !voice.playing() {
                voice.start();
                self.rotor_mix = Rotor {
                    pitch: target.pitch,
                    gain: [0.; 2],
                };
            }
        }
        self.active = frame.iter().any(|source| source.id != 0);
        for voice in &mut self.voices {
            if voice.source.id != 0 && !frame.iter().any(|source| source.id == voice.source.id) {
                *voice = Voice::default();
            }
        }
        for source in frame.into_iter().filter(|source| source.id != 0) {
            let slot = self
                .voices
                .iter()
                .position(|voice| voice.source.id == source.id)
                .or_else(|| self.voices.iter().position(|voice| voice.source.id == 0));
            let Some(slot) = slot else { continue };
            let voice = &mut self.voices[slot];
            let gate = source.horn > 0.;
            if gate && !voice.horn_gate {
                voice.horn_phase = 0.;
                voice.horn_active = true;
            }
            if voice.source.id == 0 {
                voice.pitch = source.pitch;
            } else if voice.source.gear != source.gear {
                voice.shift_cut = 1.;
            }
            voice.horn_gate = gate;
            voice.source = source;
        }
    }

    pub fn next_stereo(&mut self) -> [f32; 2] {
        let mut mix = [0.; 2];
        if let Some(voice) = self.rotor.as_mut().filter(|v| v.playing()) {
            let target = self.rotor_target.unwrap_or(Rotor {
                pitch: 1.,
                gain: [0.; 2],
            });
            let blend = 60. / self.rate as f32;
            let current = &mut self.rotor_mix;
            current.pitch += (target.pitch - current.pitch) * blend;
            let signal = voice.next(self.rate as u32, current.pitch) * 0.4;
            for (channel, gain) in current.gain.iter_mut().enumerate() {
                *gain += (target.gain[channel] - *gain) * blend;
                mix[channel] = signal * *gain;
            }
            if self.rotor_target.is_none() && current.gain.iter().all(|g| *g < 0.0001) {
                voice.stop();
            }
        }
        if !self.active {
            return mix;
        }
        for voice in self.voices.iter_mut().filter(|voice| voice.source.id != 0) {
            let source = voice.source;
            let engine = &self.bank[usize::from(source.truck)];
            let (start, end) = engine.loop_region.unwrap();
            voice.pitch += (source.pitch - voice.pitch) * (140. / self.rate as f32);
            voice.shift_cut = (voice.shift_cut - 10. / self.rate as f32).max(0.);
            let engine_sample = next_loop(
                engine,
                &mut voice.phase,
                start,
                end,
                f64::from(voice.pitch),
                self.rate,
            );
            let mut signal = engine_sample * (0.17 - 0.075 * voice.shift_cut);
            voice.skid_gain += (source.skid - voice.skid_gain) * 0.002;
            if let Some(skid) = self.skid.as_ref().filter(|_| voice.skid_gain > 0.001) {
                let (start, end) = skid.loop_region.unwrap();
                signal += next_loop(skid, &mut voice.skid_phase, start, end, 1., self.rate)
                    * voice.skid_gain
                    * 0.15;
            }
            if let Some(horns) = self.horns.as_ref().filter(|_| voice.horn_active) {
                let horn = &horns[usize::from(source.truck)];
                signal += sample(horn, voice.horn_phase, horn.pcm.len(), horn.pcm.len() - 1) * 0.26;
                voice.horn_phase += f64::from(horn.sample_rate) / self.rate;
                voice.horn_active = voice.horn_phase < horn.pcm.len() as f64;
            }
            for (output, gain) in mix.iter_mut().zip(source.gain) {
                *output += signal * gain;
            }
        }
        mix
    }
}

fn next_loop(
    bank: &BankSample,
    phase: &mut f64,
    start: usize,
    end: usize,
    pitch: f64,
    rate: f64,
) -> f32 {
    let value = sample(bank, *phase, end, start);
    *phase += f64::from(bank.sample_rate) * pitch / rate;
    if *phase >= end as f64 {
        *phase = start as f64 + (*phase - end as f64) % (end - start) as f64;
    }
    value
}

fn sample(bank: &BankSample, phase: f64, end: usize, wrap: usize) -> f32 {
    let index = phase as usize;
    let next = if index + 1 < end { index + 1 } else { wrap };
    let first = bank.pcm[index];
    first + (bank.pcm[next] - first) * (phase.fract() as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires the installed PC traffic and helicopter banks"]
    fn installed_aircraft_loop_plays_without_traffic_and_stops() {
        let root = std::env::var_os("NFS_MW_ROOT").unwrap();
        let mut mixer = Renderer::load(std::path::Path::new(&root), 48_000).unwrap();
        let sample = &mixer.rotor.as_ref().unwrap().sample;
        assert_eq!(sample.loop_region, Some((0, 56_616)));
        assert_eq!(sample.sample_rate, 32_000);
        let frame = Frame {
            air: Some(Rotor {
                gain: [0.6, 0.],
                pitch: 1.,
            }),
            ..Default::default()
        };
        mixer.mailbox.force_push(frame);
        mixer.begin_buffer(false);
        for _ in 0..3 {
            let mut peak = 0.0f32;
            for _ in 0..48_000 {
                let [left, right] = mixer.next_stereo();
                assert!(left.is_finite());
                assert_eq!(right, 0.);
                peak = peak.max(left.abs());
            }
            assert!(peak > 0.005, "{peak}");
        }
        mixer.mailbox.force_push(Frame::default());
        mixer.begin_buffer(false);
        for _ in 0..12_000 {
            mixer.next_stereo();
        }
        assert_eq!(mixer.next_stereo(), [0.; 2]);
        mixer.mailbox.force_push(frame);
        mixer.begin_buffer(false);
        mixer.begin_buffer(true);
        assert_eq!(mixer.next_stereo(), [0.; 2]);
    }

    #[test]
    #[ignore = "requires the installed civilian traffic and skid banks"]
    fn installed_voices_render_and_retire_by_vehicle_identity() {
        let root = std::env::var_os("NFS_MW_ROOT").unwrap();
        let mut mixer = Renderer::load(std::path::Path::new(&root), 48_000).unwrap();
        assert_eq!(
            mixer
                .bank
                .iter()
                .map(|sample| sample.index)
                .collect::<Vec<_>>(),
            (1..=8).collect::<Vec<_>>()
        );
        assert!(mixer.skid.is_some());
        assert!(mixer.horns.is_some());
        let mut contacts =
            crate::audio_environment::PropContactAudio::load(std::path::Path::new(&root), 1)
                .unwrap();
        assert!(contacts
            .prepare_traffic_impact(glam::Vec3::ZERO, 8.)
            .unwrap()
            .is_some());
        let mut frame = Frame::default();
        frame.cars[0] = Source {
            id: 1,
            gain: [0.5, 0.],
            pitch: 0.8,
            horn: 1.,
            ..Default::default()
        };
        frame.cars[1] = Source {
            id: 2,
            gain: [0., 0.5],
            pitch: 1.5,
            truck: true,
            skid: 1.,
            ..Default::default()
        };
        mixer.mailbox.force_push(frame);
        mixer.begin_buffer(false);
        let mut peak = [0.0f32; 2];
        for _ in 0..48_000 {
            for (peak, value) in peak.iter_mut().zip(mixer.next_stereo()) {
                assert!(value.is_finite());
                *peak = peak.max(value.abs());
            }
        }
        assert!(peak.iter().all(|peak| *peak > 0.005), "{peak:?}");

        frame.cars.swap(0, 1);
        mixer.mailbox.force_push(frame);
        let phase = mixer.voices[0].phase;
        mixer.begin_buffer(false);
        assert_eq!(
            mixer.voices[0].phase, phase,
            "ranking changes must preserve an active loop"
        );

        frame.cars[1] = Source::default();
        mixer.mailbox.force_push(frame);
        mixer.begin_buffer(false);
        assert_eq!(mixer.next_stereo()[0], 0.);
        assert_eq!(
            mixer
                .voices
                .iter()
                .filter(|voice| voice.source.id != 0)
                .count(),
            1
        );
        mixer.begin_buffer(true);
        assert_eq!(mixer.next_stereo(), [0.; 2]);

        // Exercise the device mixer's civilian path at full voice capacity.
        let cars = std::array::from_fn(|index| Source {
            id: index + 1,
            gain: [0.4, 0.4],
            pitch: 0.8 + index as f32 * 0.1,
            truck: index % 2 != 0,
            skid: 1.,
            horn: 1.,
            ..Default::default()
        });
        mixer.mailbox.force_push(Frame { cars, air: None });
        let mut buffers = [0.; 1_000];
        for elapsed in &mut buffers {
            let start = std::time::Instant::now();
            mixer.begin_buffer(false);
            for _ in 0..256 {
                std::hint::black_box(mixer.next_stereo());
            }
            *elapsed = start.elapsed().as_secs_f64() * 1000.;
        }
        let mean = buffers.iter().sum::<f64>() / buffers.len() as f64;
        buffers.sort_by(f64::total_cmp);
        eprintln!(
            "{VOICES} civilian voices at 48 kHz, 256-frame buffers: mean {mean:.3} ms, p99 {:.3} ms",
            buffers[989],
        );
    }
}
