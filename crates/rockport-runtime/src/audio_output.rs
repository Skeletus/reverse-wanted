//! Host audio-device adapter only. No original vehicle-audio policy lives here.
//! CPAL owns the device callback; it never reads files, logs, locks, or calls physics.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};

pub trait Render: Send + 'static {
    fn begin_buffer(&mut self);
    fn next_stereo(&mut self) -> [f32; 2];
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
    pub fn start<R: Render>(build: impl FnOnce(u32) -> Result<R, String>) -> Result<Self, String> {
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
        let renderer = build(config.sample_rate.0)?;
        let stats = Arc::new(Statistics::default());
        let stream = match format {
            cpal::SampleFormat::F32 => stream::<f32, R>(&device, &config, renderer, stats.clone()),
            cpal::SampleFormat::I16 => stream::<i16, R>(&device, &config, renderer, stats.clone()),
            cpal::SampleFormat::U16 => stream::<u16, R>(&device, &config, renderer, stats.clone()),
            cpal::SampleFormat::I32 => stream::<i32, R>(&device, &config, renderer, stats.clone()),
            cpal::SampleFormat::F64 => stream::<f64, R>(&device, &config, renderer, stats.clone()),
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
        std::thread::sleep(std::time::Duration::from_millis(250));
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
