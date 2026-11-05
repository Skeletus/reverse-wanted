//! Bounded host transport for original environmental AEMS packets.
//! Pool size, admission and stereo gains are explicit host adapters, not a
//! reconstruction of original channel priority or positional attenuation.
use crate::{
    audio_assets,
    audio_environment_bank::{EnvironmentBankController, EnvironmentBankVoice},
    audio_voice::BankVoice,
};
use std::{
    path::Path,
    sync::{
        atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering},
        Arc,
    },
};
#[path = "audio_environment_profile.rs"]
mod profile;
pub use profile::GlassAudioProfile;

pub const MAX_LAYERS: usize = 8;
const QUEUE_CAPACITY: usize = 32;
const VOICE_CAPACITY: usize = 64;
const WORDS: usize = 1 + MAX_LAYERS * 10 + 2 + 3;

/// Prepared off the audio callback. World position is retained for inspection;
/// caller supplies explicit stereo gains until native spatial policy is ported.
#[derive(Clone, Copy, Debug)]
pub struct EnvironmentRequest {
    pub packets: [[i32; 10]; MAX_LAYERS],
    pub count: usize,
    pub stereo_gain: [f32; 2],
    pub world_position: [f32; 3],
}
impl EnvironmentRequest {
    fn valid(&self) -> bool {
        (1..=MAX_LAYERS).contains(&self.count)
            && self
                .stereo_gain
                .iter()
                .all(|v| v.is_finite() && *v >= 0. && *v <= 1.)
            && self.world_position.iter().all(|v| v.is_finite())
            && self.packets[..self.count].iter().all(|p| {
                p[0] == 0
                    && (0..171).contains(&p[1])
                    && (0..=32767).contains(&p[2])
                    && (0..=8192).contains(&p[3])
                    && (0..=65536).contains(&p[4])
                    && (0..=4000).contains(&p[5])
                    && (0..=32767).contains(&p[6])
                    && (0..=32767).contains(&p[7])
                    && (0..=25000).contains(&p[8])
                    && (0..=25000).contains(&p[9])
            })
    }
    fn words(self) -> [u32; WORDS] {
        let mut w = [0; WORDS];
        w[0] = self.count as u32;
        for (i, value) in self.packets.iter().flatten().enumerate() {
            w[i + 1] = *value as u32;
        }
        for (i, value) in self
            .stereo_gain
            .iter()
            .chain(self.world_position.iter())
            .enumerate()
        {
            w[81 + i] = value.to_bits();
        }
        w
    }
    fn from_words(w: [u32; WORDS]) -> Self {
        Self {
            count: w[0] as usize,
            packets: std::array::from_fn(|i| std::array::from_fn(|j| w[1 + i * 10 + j] as i32)),
            stereo_gain: [f32::from_bits(w[81]), f32::from_bits(w[82])],
            world_position: [
                f32::from_bits(w[83]),
                f32::from_bits(w[84]),
                f32::from_bits(w[85]),
            ],
        }
    }
}
struct Queue {
    slots: [[AtomicU32; WORDS]; QUEUE_CAPACITY],
    read: AtomicUsize,
    write: AtomicUsize,
    producer: AtomicBool,
}
#[derive(Clone)]
pub struct EnvironmentSender {
    queue: Arc<Queue>,
}
impl EnvironmentSender {
    /// Rejects invalid, full or concurrently submitted requests without waiting.
    /// One accepted request is published atomically, including all its layers.
    pub fn publish(&self, request: EnvironmentRequest) -> bool {
        if !request.valid()
            || self
                .queue
                .producer
                .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
                .is_err()
        {
            return false;
        }
        let write = self.queue.write.load(Ordering::Relaxed);
        let read = self.queue.read.load(Ordering::Acquire);
        let accepted = write.wrapping_sub(read) < QUEUE_CAPACITY;
        if accepted {
            for (slot, word) in self.queue.slots[write % QUEUE_CAPACITY]
                .iter()
                .zip(request.words())
            {
                slot.store(word, Ordering::Relaxed);
            }
            self.queue
                .write
                .store(write.wrapping_add(1), Ordering::Release);
        }
        self.queue.producer.store(false, Ordering::Release);
        accepted
    }
}
struct Slot {
    graph: EnvironmentBankController,
    voice: BankVoice,
    packet: [i32; 10],
    command: EnvironmentBankVoice,
    stereo_gain: [f32; 2],
    source_position: f64,
    active: bool,
}
pub struct EnvironmentRenderer {
    queue: Arc<Queue>,
    samples: Vec<Arc<audio_assets::BankSample>>,
    slots: Vec<Slot>,
    sample_rate: u32,
    clock: u32,
    paused: bool,
    pub accepted_requests: u64,
    pub rejected_requests: u64,
}
impl EnvironmentRenderer {
    pub fn load(root: &Path, sample_rate: u32) -> Result<(Self, EnvironmentSender), String> {
        if sample_rate == 0 {
            return Err("Invalid environmental output rate".into());
        }
        let bytes = std::fs::read(root.join("SOUND/IG_GLOBAL/Stich_Collision_MB.abk"))
            .map_err(|e| e.to_string())?;
        let graph = EnvironmentBankController::new(&bytes)?;
        let samples: Vec<_> = audio_assets::decode_abk(&bytes)?
            .into_iter()
            .map(Arc::new)
            .collect();
        if samples.is_empty() {
            return Err("Missing environmental samples".into());
        }
        let slots = (0..VOICE_CAPACITY)
            .map(|_| Slot {
                graph: graph.clone(),
                voice: BankVoice::new(samples[0].clone()),
                packet: [0; 10],
                command: EnvironmentBankVoice::default(),
                stereo_gain: [0.; 2],
                source_position: 0.,
                active: false,
            })
            .collect();
        let queue = Arc::new(Queue {
            slots: std::array::from_fn(|_| std::array::from_fn(|_| AtomicU32::new(0))),
            read: AtomicUsize::new(0),
            write: AtomicUsize::new(0),
            producer: AtomicBool::new(false),
        });
        Ok((
            Self {
                queue: queue.clone(),
                samples,
                slots,
                sample_rate,
                clock: 0,
                paused: false,
                accepted_requests: 0,
                rejected_requests: 0,
            },
            EnvironmentSender { queue },
        ))
    }
    /// Call at device-buffer boundary. Work is bounded and allocates nothing.
    pub fn begin_buffer(&mut self) {
        for _ in 0..QUEUE_CAPACITY {
            let read = self.queue.read.load(Ordering::Relaxed);
            if read == self.queue.write.load(Ordering::Acquire) {
                break;
            }
            let request = EnvironmentRequest::from_words(std::array::from_fn(|i| {
                self.queue.slots[read % QUEUE_CAPACITY][i].load(Ordering::Relaxed)
            }));
            self.queue
                .read
                .store(read.wrapping_add(1), Ordering::Release);
            if !request.valid() || self.slots.iter().filter(|s| !s.active).count() < request.count {
                self.rejected_requests += 1;
                continue;
            }
            for (slot, packet) in self
                .slots
                .iter_mut()
                .filter(|s| !s.active)
                .zip(request.packets[..request.count].iter())
            {
                slot.graph.reset();
                slot.voice.stop();
                slot.packet = *packet;
                slot.command = EnvironmentBankVoice::default();
                slot.stereo_gain = request.stereo_gain;
                slot.source_position = 0.;
                slot.active = true;
            }
            self.accepted_requests += 1;
        }
    }
    /// Pausing freezes both bank delay clocks and PCM progress. Single-step
    /// audio policy is owned by the caller; this adapter does not advance it.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }
    pub fn reset(&mut self) {
        for slot in &mut self.slots {
            slot.voice.stop();
            slot.graph.reset();
            slot.active = false;
        }
        self.queue
            .read
            .store(self.queue.write.load(Ordering::Acquire), Ordering::Release);
        self.clock = 0;
    }
    pub fn active_voices(&self) -> usize {
        self.slots.iter().filter(|s| s.active).count()
    }
    pub fn next_stereo(&mut self) -> [f32; 2] {
        if self.paused {
            return [0.; 2];
        }
        let tick = self.clock == 0;
        self.clock = (self.clock + 1) % (self.sample_rate / 50).max(1);
        let mut out = [0.; 2];
        for slot in self.slots.iter_mut().filter(|s| s.active) {
            if tick {
                if slot.command.generation != 0 {
                    let rate = f64::from(slot.voice.sample.sample_rate);
                    let elapsed = (slot.source_position * 1000. / rate).round_ties_even() as i32;
                    let remaining = ((slot.voice.sample.pcm.len() as f64 - slot.source_position)
                        .max(0.)
                        * 1000.
                        / rate)
                        .round_ties_even() as i32;
                    slot.graph
                        .set_voice_progress(slot.command.generation, elapsed, remaining);
                    if !slot.voice.playing() {
                        slot.graph.complete_voice(slot.command.generation);
                    }
                }
                let command = slot.graph.step(&slot.packet);
                if command.playing && command.generation != slot.command.generation {
                    let Some(sample) = self
                        .samples
                        .iter()
                        .find(|s| s.index == command.sample_index)
                    else {
                        slot.active = false;
                        continue;
                    };
                    slot.voice.sample = sample.clone();
                    slot.voice.start();
                    slot.source_position = 0.;
                }
                if !command.playing {
                    slot.voice.stop();
                }
                slot.command = command;
                if slot.graph.is_finished() {
                    slot.active = false;
                    continue;
                }
            }
            let playing = slot.voice.playing();
            let value = slot.voice.next(self.sample_rate, slot.command.pitch) * slot.command.gain;
            if playing {
                slot.source_position += f64::from(slot.voice.sample.sample_rate)
                    / f64::from(self.sample_rate)
                    * f64::from(slot.command.pitch);
            }
            for (output, gain) in out.iter_mut().zip(slot.stereo_gain) {
                *output += value * gain;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request() -> EnvironmentRequest {
        let mut packets = [[0; 10]; MAX_LAYERS];
        // Explicit fixture controls, not asserted original spatial defaults.
        packets[0] = [0, 39, 23000, 4096, 0, 0, 32767, 0, 25000, 0];
        EnvironmentRequest {
            packets,
            count: 1,
            stereo_gain: [1.; 2],
            world_position: [0.; 3],
        }
    }
    #[test]
    fn bounded_queue_rejects_without_partial_publication() {
        let queue = Arc::new(Queue {
            slots: std::array::from_fn(|_| std::array::from_fn(|_| AtomicU32::new(0))),
            read: AtomicUsize::new(0),
            write: AtomicUsize::new(0),
            producer: AtomicBool::new(false),
        });
        let sender = EnvironmentSender {
            queue: queue.clone(),
        };
        let mut invalid = request();
        invalid.count = 9;
        assert!(!sender.publish(invalid));
        assert_eq!(queue.write.load(Ordering::Relaxed), 0);
        for _ in 0..QUEUE_CAPACITY {
            assert!(sender.publish(request()));
        }
        assert!(!sender.publish(request()));
        let recovered = EnvironmentRequest::from_words(std::array::from_fn(|i| {
            queue.slots[0][i].load(Ordering::Relaxed)
        }));
        assert_eq!(recovered.packets, request().packets);
        assert_eq!(queue.write.load(Ordering::Relaxed), QUEUE_CAPACITY);
    }
    #[test]
    #[ignore = "requires installed original collision bank"]
    fn original_packet_renders_pauses_completes_and_resets() {
        let root = std::env::var("NFS_MW_ROOT")
            .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let (mut render, sender) = EnvironmentRenderer::load(Path::new(&root), 48000).unwrap();
        assert!(sender.publish(request()));
        render.begin_buffer();
        render.set_paused(true);
        for _ in 0..4000 {
            assert_eq!(render.next_stereo(), [0.; 2]);
        }
        assert_eq!(render.clock, 0);
        assert_eq!(render.active_voices(), 1);
        render.set_paused(false);
        let mut energy = 0.;
        for _ in 0..48000 * 8 {
            let v = render.next_stereo();
            assert!(v.iter().all(|v| v.is_finite()));
            energy += v[0] * v[0];
        }
        assert!(energy > 0.);
        assert_eq!(render.active_voices(), 0);
        assert!(sender.publish(request()));
        render.begin_buffer();
        render.reset();
        assert_eq!(render.active_voices(), 0);
        for _ in 0..100 {
            assert_eq!(render.next_stereo(), [0.; 2]);
        }
    }
}
