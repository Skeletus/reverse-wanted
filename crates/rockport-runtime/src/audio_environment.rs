//! Bounded host transport for original environmental AEMS packets.
//! Original bank timing runs on the device clock. Live emitter controls are
//! sampled at buffer boundaries; the callback only walks occupied graph slots.
use crate::{
    audio_assets,
    audio_environment_bank::{EnvironmentBankController, EnvironmentBankVoice},
    audio_voice::BankVoice,
};
use std::{path::Path, sync::Arc};
#[path = "audio_environment_profile.rs"]
mod profile;
pub use profile::GlassAudioProfile;
#[path = "audio_barrels.rs"]
mod barrels;
pub use barrels::BarrelAudioProfile;
pub(crate) use barrels::PropContactAudio;

#[path = "audio_environment_priority.rs"]
mod priority;
#[path = "audio_environment_spatial.rs"]
mod spatial;
use priority::Event;
pub(crate) use priority::Pair;
use spatial::SpatialGain;
pub(crate) use spatial::{BodyPose, CollisionRoute, Listener, SpatialScene};

/// Largest category-zero descriptor in the original InGameB registry.
pub const MAX_LAYERS: usize = 13;
const QUEUE_CAPACITY: usize = 32;
const VOICE_CAPACITY: usize = 25; // category-zero wrappers, 4cf520

/// Prepared on the simulation thread. Explicit stereo gains also support isolated bank probes.
#[derive(Clone, Copy, Debug)]
pub struct EnvironmentRequest {
    pub packets: [[i32; 10]; MAX_LAYERS],
    pub count: usize,
    pub description_flags: u32,
    pub intensity: u8,
    pub layer_priority: [u8; MAX_LAYERS],
    pub stereo_gain: [f32; 2],
    pub world_position: [f32; 3],
}
impl EnvironmentRequest {
    fn valid(&self) -> bool {
        (1..=MAX_LAYERS).contains(&self.count)
            && self.intensity <= 127
            && self.layer_priority[..self.count].iter().all(|&v| v <= 10)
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
}

/// Native SoundCollision combines inherited DESCRIPTION entries with 4afed0.
fn description_flags(v: &audio_assets::AudioVlt<'_>, slot: Option<usize>) -> Result<u32, String> {
    let Some(slot) = slot else { return Ok(0) };
    let at = v.resolve(0, slot, 8)?;
    let u16_at = |offset: usize| {
        usize::from(u16::from_le_bytes(
            v.a[offset..offset + 2].try_into().unwrap(),
        ))
    };
    let capacity = u16_at(at);
    let count = u16_at(at + 2);
    let stride = u32::from_le_bytes(v.a[at + 4..at + 8].try_into().unwrap());
    if count > capacity || capacity > 128 || stride != 16 {
        return Err("invalid audioimpact DESCRIPTION array".into());
    }
    v.resolve(0, slot, 8 + capacity * 16)?;
    let mut flags = 0;
    for entry in v.a[at + 8..at + 8 + 16 * count].chunks_exact(16) {
        flags |= match u32::from_le_bytes(entry[8..12].try_into().unwrap()) {
            0x57f6e227 => 2,     // smackable
            0x336fcacf => 0x10,  // car
            0x047645fb => 0x400, // event
            0x3e275e32 => 4,     // wall
            0x15562639 => 0x100, // side
            0xd5add1aa => 0x80,  // front
            0x8fe44dfe => 0x40,  // bottom
            0x32cce9f5 => 0x20,  // roll
            _ => 0,
        };
    }
    Ok(flags)
}

struct Queued {
    pair: Option<Pair>,
    request: EnvironmentRequest,
    spatial: Option<Arc<SpatialGain>>,
}
type Queue = crossbeam_queue::ArrayQueue<Queued>;

#[derive(Clone)]
pub struct EnvironmentSender {
    queue: Arc<Queue>,
}
impl EnvironmentSender {
    pub fn publish(&self, request: EnvironmentRequest) -> bool {
        self.enqueue(request, None, None)
    }
    pub(crate) fn publish_world(
        &self,
        mut request: EnvironmentRequest,
        scene: &mut SpatialScene,
        owner: Option<BodyPose>,
        pair: Option<Pair>,
    ) -> bool {
        if request.description_flags & 6 == 6 && request.intensity < 10 {
            return false;
        }
        if matches!(pair, Some(Pair::Bmw(_))) {
            request.description_flags |= 1;
        }
        let Some(channel) = scene.start(
            request.world_position.into(),
            owner,
            CollisionRoute::from_flags(request.description_flags),
        ) else {
            return false;
        };
        self.enqueue(request, Some(channel), pair)
    }
    fn enqueue(
        &self,
        request: EnvironmentRequest,
        spatial: Option<Arc<SpatialGain>>,
        pair: Option<Pair>,
    ) -> bool {
        request.valid()
            && self
                .queue
                .push(Queued {
                    request,
                    spatial,
                    pair,
                })
                .is_ok()
    }
}
struct Slot {
    event: usize,
    priority: u8,
    queued: bool,
    graph: EnvironmentBankController,
    voice: BankVoice,
    packet: [i32; 10],
    command: EnvironmentBankVoice,
    stereo_gain: [f32; 2],
    source_position: f64,
    active: bool,
    spatial: Option<Arc<SpatialGain>>,
}
impl Slot {
    fn retire(&mut self) {
        self.voice.stop();
        self.spatial = None;
        self.active = false;
    }
}
pub struct EnvironmentRenderer {
    events: [Event; 10],
    rendered_frames: u64,
    queue: Arc<Queue>,
    samples: Vec<Arc<audio_assets::BankSample>>,
    slots: Vec<Slot>,
    occupied: Vec<usize>,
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
        let (graph, decoded) = EnvironmentBankController::load(&bytes)?;
        let samples: Vec<_> = decoded.into_iter().map(Arc::new).collect();
        if samples.is_empty() {
            return Err("Missing environmental samples".into());
        }
        let slots = (0..VOICE_CAPACITY)
            .map(|_| Slot {
                event: 0,
                priority: 0,
                queued: false,
                graph: graph.clone(),
                voice: BankVoice::new(samples[0].clone()),
                packet: [0; 10],
                command: EnvironmentBankVoice::default(),
                stereo_gain: [0.; 2],
                source_position: 0.,
                active: false,
                spatial: None,
            })
            .collect();
        let queue = Arc::new(Queue::new(QUEUE_CAPACITY));
        Ok((
            Self {
                events: [Event::default(); 10],
                rendered_frames: 0,
                queue: queue.clone(),
                samples,
                slots,
                occupied: Vec::with_capacity(VOICE_CAPACITY),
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
        for &index in &self.occupied {
            let slot = &mut self.slots[index];
            if let Some(spatial) = &slot.spatial {
                slot.stereo_gain = spatial.stereo(slot.packet[4] as u16);
            }
        }
        for _ in 0..QUEUE_CAPACITY {
            let Some(Queued {
                request,
                spatial,
                pair,
            }) = self.queue.pop()
            else {
                break;
            };
            let used = self
                .occupied
                .iter()
                .fold(0u16, |mask, &i| mask | (1 << self.slots[i].event));
            let event = Event {
                flags: request.description_flags,
                intensity: request.intensity,
                pair,
                started: self.rendered_frames,
            };
            let Some(event_index) = event.choose_slot(&self.events, used, self.sample_rate) else {
                self.rejected_requests += 1;
                continue;
            };
            if used & (1 << event_index) != 0 {
                self.occupied.retain(|&i| {
                    let slot = &mut self.slots[i];
                    if slot.event == event_index {
                        slot.retire();
                    }
                    slot.active
                });
            }
            self.events[event_index] = event;
            let keep = self.trim_layers(&request);
            for ((index, slot), layer) in self
                .slots
                .iter_mut()
                .enumerate()
                .filter(|(_, slot)| !slot.active)
                .zip((0..request.count).filter(|&layer| keep & (1 << layer) != 0))
            {
                let packet = &request.packets[layer];
                slot.event = event_index;
                slot.priority = request.layer_priority[layer];
                slot.queued = true;
                slot.graph.reset();
                slot.voice.stop();
                slot.packet = *packet;
                slot.command = EnvironmentBankVoice::default();
                slot.stereo_gain = spatial
                    .as_ref()
                    .map_or(request.stereo_gain, |gain| gain.stereo(packet[4] as u16));
                slot.spatial.clone_from(&spatial);
                self.occupied.push(index);
                slot.source_position = 0.;
                slot.active = true;
            }
            self.accepted_requests += 1;
        }
    }
    fn trim_layers(&mut self, request: &EnvironmentRequest) -> u16 {
        let mut keep = (1u16 << request.count) - 1;
        let mut excess = (self.occupied.len() + request.count).saturating_sub(VOICE_CAPACITY);
        if excess == 0 {
            return keep;
        }
        // 4ceb80 / 4cece0 prune queued layers before playing layers at
        // each priority. Include the arriving batch at the end of the queue.
        for threshold in 0..=10 {
            if excess == 0 {
                break;
            }
            for queued in [true, false] {
                for &i in &self.occupied {
                    let slot = &mut self.slots[i];
                    if excess > 0
                        && slot.active
                        && slot.queued == queued
                        && slot.priority <= threshold
                    {
                        slot.retire();
                        excess -= 1;
                    }
                }
                if queued {
                    for (layer, &priority) in
                        request.layer_priority[..request.count].iter().enumerate()
                    {
                        let bit = 1 << layer;
                        if excess > 0 && keep & bit != 0 && priority <= threshold {
                            keep &= !bit;
                            excess -= 1;
                        }
                    }
                }
            }
        }
        self.occupied.retain(|&i| self.slots[i].active);
        keep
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
            slot.spatial = None;
        }
        self.occupied.clear();
        for _ in 0..QUEUE_CAPACITY {
            if self.queue.pop().is_none() {
                break;
            }
        }
        self.clock = 0;
        self.rendered_frames = 0;
    }
    pub fn active_voices(&self) -> usize {
        self.occupied.len()
    }
    pub fn next_stereo(&mut self) -> [f32; 2] {
        if self.paused {
            return [0.; 2];
        }
        self.rendered_frames += 1;
        let tick = self.clock == 0;
        self.clock = (self.clock + 1) % (self.sample_rate / 50).max(1);
        let mut out = [0.; 2];
        for &index in &self.occupied {
            let slot = &mut self.slots[index];
            if tick {
                slot.queued = false;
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
                        slot.spatial = None;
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
                    slot.spatial = None;
                    continue;
                }
            }
            let playing = slot.voice.playing();
            let value = if slot.stereo_gain == [0.; 2] {
                slot.voice
                    .advance_silent(self.sample_rate, slot.command.pitch);
                0.
            } else {
                slot.voice.next(self.sample_rate, slot.command.pitch) * slot.command.gain
            };
            if playing {
                slot.source_position += f64::from(slot.voice.sample.sample_rate)
                    / f64::from(self.sample_rate)
                    * f64::from(slot.command.pitch);
            }
            for (output, gain) in out.iter_mut().zip(slot.stereo_gain) {
                *output += value * gain;
            }
        }
        if tick {
            self.occupied.retain(|&i| self.slots[i].active);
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
            description_flags: 2,
            intensity: 127,
            layer_priority: [1; MAX_LAYERS],
            stereo_gain: [1.; 2],
            world_position: [0.; 3],
        }
    }
    #[test]
    fn complete_registry_layer_count_preserves_position_and_stereo() {
        let mut event = request();
        event.count = MAX_LAYERS;
        let first = event.packets[0];
        event.packets.fill(first);
        event.packets[MAX_LAYERS - 1][1] = 170;
        event.world_position = [2., 3., 4.];
        event.stereo_gain = [0.4, 0.7];
        assert!(event.valid());
        let queue = Arc::new(Queue::new(QUEUE_CAPACITY));
        let sender = EnvironmentSender {
            queue: queue.clone(),
        };
        assert!(sender.publish(event));
        let restored = queue.pop().unwrap().request;
        assert_eq!(restored.packets, event.packets);
        assert_eq!(restored.world_position, event.world_position);
        assert_eq!(restored.stereo_gain, event.stereo_gain);
    }
    #[test]
    fn bounded_queue_rejects_without_partial_publication() {
        let queue = Arc::new(Queue::new(QUEUE_CAPACITY));
        let sender = EnvironmentSender {
            queue: queue.clone(),
        };
        let mut invalid = request();
        invalid.count = MAX_LAYERS + 1;
        assert!(!sender.publish(invalid));
        assert!(queue.is_empty());
        for _ in 0..QUEUE_CAPACITY {
            assert!(sender.publish(request()));
        }
        assert!(!sender.publish(request()));
        assert_eq!(queue.len(), QUEUE_CAPACITY);
        assert_eq!(queue.pop().unwrap().request.packets, request().packets);
    }
    #[test]
    #[ignore = "requires original collision bank and PC spatial tables"]
    fn saturated_graph_prunes_in_native_order_and_reset_clears_stereo() {
        use glam::Vec3;
        let root = std::env::var("NFS_MW_ROOT")
            .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let root = Path::new(&root);
        let (mut render, sender) = EnvironmentRenderer::load(root, 48000).unwrap();
        let mut burst = request();
        burst.count = MAX_LAYERS;
        let packet = burst.packets[0];
        burst.packets.fill(packet);
        assert!(sender.publish(burst));
        assert!(sender.publish(burst));
        render.begin_buffer();
        assert_eq!(render.active_voices(), 25);
        let layers = |r: &EnvironmentRenderer, event: usize| {
            r.occupied
                .iter()
                .filter(|&&i| r.slots[i].event == event)
                .count()
        };
        assert_eq!(layers(&render, 0), 12);
        assert_eq!(layers(&render, 1), 13);
        render.next_stereo(); // the first controller tick promotes the queue
        let mut arriving = request();
        assert!(sender.publish(arriving));
        render.begin_buffer();
        assert_eq!(layers(&render, 2), 0); // prune queued before playing at equal priority
        arriving.layer_priority[0] = 10;
        assert!(sender.publish(arriving));
        render.begin_buffer();
        assert_eq!(layers(&render, 0), 11);
        assert_eq!(layers(&render, 2), 1);
        render.reset();
        // Ten distinct states can co-exist with spare graph slots.
        for _ in 0..10 {
            assert!(sender.publish(request()));
        }
        render.begin_buffer();
        assert_eq!(render.active_voices(), 10);
        let rejected = render.rejected_requests;
        assert!(sender.publish(request()));
        render.begin_buffer();
        assert_eq!(render.rejected_requests, rejected + 1);
        arriving.description_flags = 0x402;
        assert!(sender.publish(arriving));
        render.begin_buffer();
        assert_eq!(render.active_voices(), 10);
        assert_eq!(render.events[0].flags, 0x402);
        render.reset();
        let mut scene = SpatialScene::load(root);
        let listener = Listener {
            forward: Vec3::NEG_Z,
            ..Listener::default()
        };
        scene.update(listener, |_| None);
        for side in [1., -1.] {
            let mut sound = request();
            sound.world_position = [side * 5., 0., 0.];
            assert!(sender.publish_world(sound, &mut scene, None, None));
            render.begin_buffer();
            let gains = render.slots[render.occupied[0]].stereo_gain;
            let near = gains[usize::from(side > 0.)];
            let far = gains[usize::from(side < 0.)];
            assert!(near > 0.);
            // The left 90-degree reference is one's-complement 0xbfff,
            // one table entry short of the exact left speaker axis.
            let expected_ratio = if side < 0. { 3. / 255. } else { 0. };
            assert!((far / near - expected_ratio).abs() < 1e-7);
            assert!(sender.publish_world(sound, &mut scene, None, None));
            render.reset();
            render.begin_buffer();
            assert_eq!(render.active_voices(), 0);
            assert_eq!(render.next_stereo(), [0.; 2]);
        }
    }

    #[test]
    #[ignore = "requires original PC executable, mixmap and collision bank"]
    fn moving_listener_virtualizes_real_pcm_without_restarting_its_tail() {
        use glam::Vec3;
        let root = std::env::var("NFS_MW_ROOT")
            .unwrap_or_else(|_| "D:/NFS MW/Need for Speed Most Wanted 2005".into());
        let root = Path::new(&root);
        let (mut spatial, sender) = EnvironmentRenderer::load(root, 48000).unwrap();
        let (mut reference, reference_sender) = EnvironmentRenderer::load(root, 48000).unwrap();
        let mut scene = SpatialScene::load(root);
        let mut listener = Listener {
            forward: Vec3::NEG_Z,
            ..Listener::default()
        };
        scene.update(listener, |_| None);
        let mut packet = request();
        let longest = spatial
            .samples
            .iter()
            .filter(|s| s.loop_region.is_none())
            .max_by_key(|s| s.pcm.len() * 48000 / s.sample_rate as usize)
            .unwrap();
        packet.packets[0][1] = (longest.index - 1) as i32;
        packet.world_position = [5., 0., 0.];
        let mut reference_scene = SpatialScene::load(root);
        reference_scene.update(listener, |_| None);
        assert!(sender.publish_world(packet, &mut scene, None, None));
        assert!(reference_sender.publish_world(packet, &mut reference_scene, None, None));
        let mut audible = [0.; 3];
        for (stage, distance) in [0., 120., 0.].into_iter().enumerate() {
            listener.position = Vec3::Z * distance;
            scene.update(listener, |_| None);
            spatial.begin_buffer();
            reference.begin_buffer();
            for _ in 0..4800 {
                let frame = spatial.next_stereo();
                let wanted = reference.next_stereo();
                audible[stage] += wanted[1].abs();
                if stage == 1 {
                    assert_eq!(frame, [0.; 2]);
                } else {
                    assert_eq!(frame, wanted);
                    assert_eq!(frame[0], 0.);
                }
            }
        }
        assert!(audible.into_iter().all(|energy| energy > 0.));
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
