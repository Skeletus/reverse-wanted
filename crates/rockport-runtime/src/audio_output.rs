//! Host audio-device adapter only. No original vehicle-audio policy lives here.
//! CPAL owns the device callback; it never reads files, logs, locks, or calls physics.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    atomic::{AtomicU32, AtomicU64, Ordering},
    Arc,
};

pub trait Render: Send + 'static {
    fn begin_buffer(&mut self);
    fn next_stereo(&mut self) -> [f32; 2];
}

/// Shared output gain; independent of simulation transport and original sound controls.
#[derive(Clone)]
pub struct MasterGain(Arc<AtomicU32>);
impl MasterGain {
    pub fn new(gain: f32) -> Self {
        let result = Self(Arc::new(AtomicU32::new(0)));
        result.set(gain);
        result
    }
    pub fn set(&self, gain: f32) {
        let gain = if gain.is_finite() {
            gain.clamp(0., 1.)
        } else {
            0.
        };
        self.0.store(gain.to_bits(), Ordering::Relaxed);
    }
    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
}

/// Final mixed stereo gain, before device conversion/clipping. Rendering keeps
/// advancing while muted. A five millisecond ramp avoids discontinuities.
struct MasterRender<R> {
    source: R,
    master: MasterGain,
    current: f32,
    target: f32,
    increment: f32,
    remaining: u32,
    ramp_frames: u32,
}
impl<R: Render> MasterRender<R> {
    fn new(source: R, master: MasterGain, rate: u32) -> Self {
        let current = master.get();
        Self {
            source,
            master,
            current,
            target: current,
            increment: 0.,
            remaining: 0,
            ramp_frames: (rate / 200).max(1),
        }
    }
}
impl<R: Render> Render for MasterRender<R> {
    fn begin_buffer(&mut self) {
        self.source.begin_buffer();
        let target = self.master.get();
        if target != self.target {
            self.target = target;
            self.remaining = self.ramp_frames;
            self.increment = (target - self.current) / self.remaining as f32;
        }
    }
    fn next_stereo(&mut self) -> [f32; 2] {
        let pair = self.source.next_stereo();
        if self.remaining > 0 {
            self.remaining -= 1;
            self.current += self.increment;
            if self.remaining == 0 {
                self.current = self.target;
            }
        }
        if self.current == 0. {
            [0.; 2]
        } else {
            pair.map(|v| v * self.current)
        }
    }
}

#[derive(Default)]
pub struct Statistics {
    pub buffers: AtomicU64,
    pub frames: AtomicU64,
    pub errors: AtomicU64,
    pub clipped_samples: AtomicU64,
    pub max_callback_ns: AtomicU64,
    pub deadline_overruns: AtomicU64,
}

pub struct Output {
    _stream: cpal::Stream,
    pub stats: Arc<Statistics>,
    pub description: String,
}

impl Output {
    #[cfg(test)]
    pub fn start<R: Render>(build: impl FnOnce(u32) -> Result<R, String>) -> Result<Self, String> {
        Self::start_with_master(build, MasterGain::new(1.))
    }
    pub fn start_with_master<R: Render>(
        build: impl FnOnce(u32) -> Result<R, String>,
        master: MasterGain,
    ) -> Result<Self, String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("no default audio output device")?;
        let supported = device.default_output_config().map_err(|e| e.to_string())?;
        let format = supported.sample_format();
        let config: cpal::StreamConfig = supported.into();
        if config.channels == 0 || config.sample_rate.0 == 0 {
            return Err("invalid audio output configuration".into());
        }
        let renderer =
            MasterRender::new(build(config.sample_rate.0)?, master, config.sample_rate.0);
        let stats = Arc::new(Statistics::default());
        let stream = match format {
            cpal::SampleFormat::F32 => stream::<f32, _>(&device, &config, renderer, stats.clone()),
            cpal::SampleFormat::I16 => stream::<i16, _>(&device, &config, renderer, stats.clone()),
            cpal::SampleFormat::U16 => stream::<u16, _>(&device, &config, renderer, stats.clone()),
            cpal::SampleFormat::I32 => stream::<i32, _>(&device, &config, renderer, stats.clone()),
            cpal::SampleFormat::F64 => stream::<f64, _>(&device, &config, renderer, stats.clone()),
            other => return Err(format!("unsupported output sample format {other:?}")),
        }
        .map_err(|e| e.to_string())?;
        let description = format!(
            "{}: {}Hz, {} channels, {:?}, device buffering; host CPAL/WASAPI adapter",
            device.name().unwrap_or_else(|_| "default device".into()),
            config.sample_rate.0,
            config.channels,
            format
        );
        stream.play().map_err(|e| e.to_string())?;
        Ok(Self {
            _stream: stream,
            stats,
            description,
        })
    }
}

fn stream<T, R>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut renderer: R,
    stats: Arc<Statistics>,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
    R: Render,
{
    let channels = config.channels as usize;
    let sample_rate = config.sample_rate.0;
    let error_stats = stats.clone();
    device.build_output_stream(
        config,
        move |data: &mut [T], _| {
            let start = std::time::Instant::now();
            renderer.begin_buffer();
            let mut clipped = 0;
            for frame in data.chunks_mut(channels) {
                let pair = renderer.next_stereo();
                for (channel, sample) in frame.iter_mut().enumerate() {
                    // Center-only mono fallback; surround extras remain silent.
                    let value = if channels == 1 {
                        (pair[0] + pair[1]) * 0.5
                    } else {
                        pair.get(channel).copied().unwrap_or(0.)
                    };
                    clipped += u64::from(value.abs() > 1.);
                    let value = if value.is_finite() {
                        value.clamp(-1., 1.)
                    } else {
                        0.
                    };
                    *sample = T::from_sample(value);
                }
            }
            let frames = data.len() / channels;
            let elapsed = start.elapsed().as_nanos().min(u64::MAX as u128) as u64;
            stats.buffers.fetch_add(1, Ordering::Relaxed);
            stats.frames.fetch_add(frames as u64, Ordering::Relaxed);
            stats.clipped_samples.fetch_add(clipped, Ordering::Relaxed);
            stats.max_callback_ns.fetch_max(elapsed, Ordering::Relaxed);
            if elapsed > frames as u64 * 1_000_000_000 / u64::from(sample_rate) {
                stats.deadline_overruns.fetch_add(1, Ordering::Relaxed);
            }
        },
        move |_| {
            error_stats.errors.fetch_add(1, Ordering::Relaxed);
        },
        None,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Signal {
        frames: usize,
    }
    impl Render for Signal {
        fn begin_buffer(&mut self) {}
        fn next_stereo(&mut self) -> [f32; 2] {
            self.frames += 1;
            [0.8, -0.4]
        }
    }
    #[test]
    fn master_scales_final_stereo_and_mute_keeps_rendering() {
        let gain = MasterGain::new(0.5);
        let mut render = MasterRender::new(Signal { frames: 0 }, gain.clone(), 48000);
        assert_eq!(render.next_stereo(), [0.4, -0.2]);
        for target in [0., 1., 0.23, 0.5] {
            gain.set(target);
            render.begin_buffer();
            let previous = render.current;
            let first = render.next_stereo();
            assert!((first[0] - previous * 0.8).abs() < 0.004);
            for _ in 1..240 {
                render.next_stereo();
            }
            assert_eq!(render.next_stereo(), [0.8 * target, -0.4 * target]);
        }
        assert_eq!(render.source.frames, 965);
        for (input, expected) in [(2., 1.), (-1., 0.), (f32::NAN, 0.)] {
            gain.set(input);
            assert_eq!(gain.get(), expected);
        }
    }

    #[test]
    #[ignore = "requires original installed audio assets"]
    fn installed_game_audio_live_gain_preserves_mix_and_pause() {
        use crate::{
            audio::{Diagnostics, Realtime},
            audio_state::{Mailbox, State},
        };
        let root = std::env::var_os("NFS_MW_ROOT")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let mut state = State {
            rpm: 3000.,
            sound_rpm: 3000.,
            throttle: 0.7,
            gear: 2,
            speed: 15.,
            ..Default::default()
        };
        let mailbox = Arc::new(Mailbox::new(state));
        let build = || {
            Realtime::load(
                &root,
                48000,
                mailbox.clone(),
                state,
                Arc::new(Diagnostics::default()),
            )
            .unwrap()
        };
        let mut reference = build();
        let gain = MasterGain::new(0.5);
        let mut controlled = MasterRender::new(build(), gain.clone(), 48000);
        let mut audible = 0;
        for (target, paused) in [
            (0.5, false),
            (0., false),
            (1., false),
            (0.23, true),
            (0., true),
            (0.5, false),
        ] {
            state.paused = paused;
            mailbox.publish(state);
            gain.set(target);
            reference.begin_buffer();
            controlled.begin_buffer();
            for frame in 0..4800 {
                let original = reference.next_stereo();
                let output = controlled.next_stereo();
                if frame >= 240 {
                    assert_eq!(output, original.map(|v| v * target));
                    audible += usize::from(output[0].abs() > 0.00001);
                }
                if paused && frame > 500 {
                    assert_eq!(output, [0.; 2]);
                }
            }
        }
        assert!(audible > 0);
    }

    struct Silence;
    impl Render for Silence {
        fn begin_buffer(&mut self) {}
        fn next_stereo(&mut self) -> [f32; 2] {
            [0.; 2]
        }
    }
    #[test]
    #[ignore = "requires an accessible system audio output device"]
    fn installed_default_device_runs_nonblocking_callbacks() {
        let output = Output::start(|_| Ok(Silence)).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while output.stats.frames.load(Ordering::Relaxed) == 0
            && output.stats.errors.load(Ordering::Relaxed) == 0
            && std::time::Instant::now() < deadline
        {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let frames = output.stats.frames.load(Ordering::Relaxed);
        println!(
            "{}, frames{}, callback_max_ns{}, overruns{}",
            output.description,
            frames,
            output.stats.max_callback_ns.load(Ordering::Relaxed),
            output.stats.deadline_overruns.load(Ordering::Relaxed)
        );
        assert!(frames > 0);
        assert_eq!(output.stats.errors.load(Ordering::Relaxed), 0);
    }
}
