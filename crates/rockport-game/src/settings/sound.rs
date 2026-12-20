//! The existing menu output mixes button feedback with streamed bank audio.
//! Only the worker touches files or the request mutex.
mod bank;
mod catalog;
mod playback;
mod score;
pub use catalog::{Usage, TRACKS};
use crossbeam_queue::ArrayQueue;
pub use playback::Scene;
use playback::{Action, Block, Request, Situation, FRAMES, NO_SONG, QUEUE, RATE};
use rockport_runtime::{
    drive::Drive, pursuit_director::Phase, session::RuntimeSession, AudioOutput, AudioRender,
    MasterGain,
};
use std::{
    f32::consts::TAU,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering::Relaxed},
        Arc, Mutex,
    },
    thread,
};

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Cue {
    Move = 1,
    Select,
    Back,
    Transition,
}

struct Controls {
    music: MasterGain,
    effects: MasterGain,
    active: AtomicBool,
    started: AtomicBool,
    stop: AtomicBool,
    failed: AtomicBool,
    duck: AtomicBool,
    cue: AtomicU8,
    song: AtomicU8,
    underruns: AtomicU64,
    queue: ArrayQueue<Block>,
    request: Mutex<Request>,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            music: MasterGain::new(0.),
            effects: MasterGain::new(1.),
            active: AtomicBool::new(false),
            started: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            failed: AtomicBool::new(false),
            duck: AtomicBool::new(false),
            cue: AtomicU8::new(0),
            song: AtomicU8::new(NO_SONG),
            underruns: AtomicU64::new(0),
            queue: ArrayQueue::new(QUEUE),
            request: Mutex::default(),
        }
    }
}

// Standalone installations keep licensed recordings in the user's PC game.
// Only look up a separate music root if the selected data root lacks the map.
fn music_root(root: &Path) -> PathBuf {
    if root.join("SOUND/PFDATA/MW_Music.mpf").is_file() {
        return root.to_owned();
    }
    std::env::var_os("NFS_MW_ROOT")
        .or_else(|| std::env::var_os("NFSMW_GAME_ROOT"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\NFS MW 2005"))
}

pub struct Sound {
    output: AudioOutput,
    controls: Arc<Controls>,
    worker: Option<thread::JoinHandle<()>>,
    pressure: Pressure,
}

impl Drop for Sound {
    fn drop(&mut self) {
        self.controls.stop.store(true, Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        if std::env::var_os("ROCKPORT_MUSIC_TRACE").is_some() {
            eprintln!("{}", self.stats());
        }
    }
}

#[derive(Default)]
struct Pressure {
    seconds: f32,
    level: f32,
}

impl Pressure {
    fn cue(&mut self, session: &RuntimeSession<Drive>) -> Option<score::Cue> {
        use score::Cue::*;
        let trial = session.career()?;
        if !trial.status.active {
            *self = Self::default();
            return match trial.status.summary {
                Some(Phase::Escaped) => Some(Escape),
                Some(Phase::Busted | Phase::Wrecked) => Some(Busted),
                _ => None,
            };
        }
        // MusicFlow waits half a second before requesting its opening event.
        let seconds = trial.status.elapsed;
        if seconds < 0.5 {
            *self = Self::default();
            return None;
        }
        let delta = (seconds - self.seconds).clamp(0., 0.5);
        self.seconds = seconds;
        let speed = (trial.speed as f32 / 257.5).min(1.);
        let Some(d) = session.pursuit_diagnostics() else {
            return Some(Chase((speed * 127.) as u8));
        };
        Some(match d.phase {
            Phase::Cooldown => Cooldown((speed * 127.) as u8),
            Phase::Escaped => Escape,
            Phase::Busted | Phase::Wrecked => Busted,
            Phase::Chase => {
                // 0x71b1a0 tests a 32 m gap and 1/8 of the reference top
                // speed. Adapt the 0x700db0 low-pass to elapsed simulation time.
                let close = session
                    .police_debug()
                    .any(|car| car.position.distance_squared(trial.position) < 32. * 32.);
                let units = d.active.min(6) as f32 / 6.;
                let target = (0.5 * speed + 0.25 * units + if close { 0.5 } else { 0. }).min(1.);
                self.level += (target - self.level) * (1. - 0.99f32.powf(60. * delta));
                let control = (self.level * 127.).round() as u8;
                if d.bust_progress > 0. || (speed < 0.125 && close && d.support.unseen < 1.) {
                    Cornered(control.max(109))
                } else if seconds > 30. && speed > 0.5 {
                    Cooldown((speed * 127.) as u8)
                } else {
                    Chase(control)
                }
            }
        })
    }
}

impl Sound {
    pub fn start(master: MasterGain, root: &Path) -> Result<Self, String> {
        let controls = Arc::new(Controls::default());
        let output =
            AudioOutput::start_with_master(|rate| Ok(Mix::new(controls.clone(), rate)), master)?;
        let root = music_root(root);
        let shared = controls.clone();
        let trace = std::env::var_os("ROCKPORT_MUSIC_TRACE").is_some();
        let worker = thread::Builder::new()
            .name("EA Trax".into())
            .spawn(move || {
                if let Err(e) = playback::run(&root, &shared, trace) {
                    shared.failed.store(true, Relaxed);
                    eprintln!("Music unavailable in {}: {e}", root.display());
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            output,
            controls,
            worker: Some(worker),
            pressure: Pressure::default(),
        })
    }
    pub fn cue(&self, cue: Cue) {
        self.controls.cue.fetch_max(cue as u8, Relaxed);
    }
    pub fn music(&self, active: bool) {
        self.controls.active.store(active, Relaxed);
    }
    pub fn update(
        &mut self,
        scene: Scene,
        session: Option<&RuntimeSession<Drive>>,
        trax: bool,
        duck: bool,
    ) {
        let cue = session.and_then(|s| self.pressure.cue(s));
        self.controls.request.lock().unwrap().situation = Situation { scene, cue, trax };
        self.controls.duck.store(duck, Relaxed);
        self.controls.started.store(true, Relaxed);
    }
    pub fn skip(&self) {
        self.controls.request.lock().unwrap().action = Some(Action::Skip);
    }
    pub fn listen(&self, i: usize) {
        self.controls.request.lock().unwrap().action = Some(Action::Listen(i));
    }
    pub fn current(&self) -> Option<usize> {
        let index = self.controls.song.load(Relaxed);
        (index != NO_SONG && self.controls.music.get() > 0.).then_some(index as usize)
    }
    pub fn failed(&self) -> bool {
        self.controls.failed.load(Relaxed)
    }
    pub fn levels(&self, music: f32, effects: f32, playlist: [Usage; TRACKS.len()]) {
        self.controls.music.set(music);
        self.controls.effects.set(effects);
        self.controls.request.lock().unwrap().playlist = playlist;
    }
    pub fn stats(&self) -> String {
        let s = &self.output.stats;
        format!(
            "Music frames={} underruns={} overruns={} errors={} clipped={} max_callback_us={}",
            s.frames.load(Relaxed),
            self.controls.underruns.load(Relaxed),
            s.deadline_overruns.load(Relaxed),
            s.errors.load(Relaxed),
            s.clipped_samples.load(Relaxed),
            s.max_callback_ns.load(Relaxed) / 1000
        )
    }
}

struct Mix {
    controls: Arc<Controls>,
    dt: f32,
    noise: u32,
    level: f32,
    target: f32,
    effects: f32,
    cue: u8,
    elapsed: f32,
    tail: f32,
    block: Option<Block>,
    index: usize,
    prev: [f32; 2],
    next: [f32; 2],
    phase: f64,
    step: f64,
    ready: bool,
    active: bool,
}
impl Mix {
    fn new(controls: Arc<Controls>, rate: u32) -> Self {
        Self {
            controls,
            dt: 1. / rate as f32,
            noise: 0x52b4d8d,
            level: 0.,
            target: 0.,
            effects: 1.,
            cue: 0,
            elapsed: 0.,
            tail: 0.,
            block: None,
            index: FRAMES,
            prev: [0.; 2],
            next: [0.; 2],
            phase: 1.,
            step: RATE as f64 / rate as f64,
            ready: false,
            active: false,
        }
    }
    fn sample(&mut self) -> [f32; 2] {
        if !self.ready {
            return [0.; 2];
        }
        while self.phase >= 1. {
            if self.index == FRAMES {
                self.block = self.controls.queue.pop();
                let Some(block) = &self.block else {
                    self.controls.underruns.fetch_add(1, Relaxed);
                    self.controls.song.store(NO_SONG, Relaxed);
                    self.ready = false;
                    self.level = 0.;
                    self.next = [0.; 2];
                    return [0.; 2];
                };
                self.controls.song.store(block.song, Relaxed);
                self.index = 0;
            }
            self.prev = self.next;
            self.next = self.block.as_ref().unwrap().frames[self.index];
            self.index += 1;
            self.phase -= 1.;
        }
        let t = self.phase as f32;
        self.phase += self.step;
        std::array::from_fn(|i| self.prev[i] + t * (self.next[i] - self.prev[i]))
    }
    fn feedback(&mut self, noise: f32) -> f32 {
        let t = self.elapsed;
        self.elapsed += self.dt;
        let (frequency, sweep, duration) = match self.cue {
            1 => (740., -5400., 0.042),
            2 => (395., 1950., 0.15),
            3 => (510., -1700., 0.125),
            4 => (112., -116., 0.36),
            _ => return 0.,
        };
        if t >= duration {
            self.cue = 0;
            return 0.;
        }
        let u = t / duration;
        let phase = TAU * (frequency + sweep * t) * t;
        let envelope = (t * 900.).min(1.) * (1. - u).powi(2);
        let impact = if self.cue == 4 {
            noise * 0.085 * u.sqrt()
        } else {
            noise * 0.058 * (-180. * t).exp()
        };
        (impact + 0.145 * phase.sin() + 0.052 * (phase * 1.5).sin()) * envelope
    }
}

impl AudioRender for Mix {
    fn begin_buffer(&mut self) {
        self.active = self.controls.active.load(Relaxed);
        self.ready |= self.controls.queue.len() >= QUEUE / 2;
        self.target = if self.active && self.ready && !self.controls.failed.load(Relaxed) {
            self.controls.music.get()
                * if self.controls.duck.load(Relaxed) {
                    0.25
                } else {
                    1.
                }
        } else {
            0.
        };
        self.effects = self.controls.effects.get();
        let cue = self.controls.cue.swap(0, Relaxed);
        if cue != 0 {
            self.cue = cue;
            self.elapsed = 0.;
        }
    }
    fn next_stereo(&mut self) -> [f32; 2] {
        self.level = self
            .target
            .clamp(self.level - self.dt * 6., self.level + self.dt * 3.);
        let music = if self.active || self.level > 0. {
            self.sample()
        } else {
            [0.; 2]
        };
        if self.cue != 0 || self.tail.abs() >= 1e-6 {
            self.noise = self.noise.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = self.noise as i32 as f32 / (i32::MAX as f32);
            let effect = self.feedback(noise) * self.effects;
            self.tail += (effect - self.tail) * (self.dt * 9000.).min(1.);
        } else {
            self.tail = 0.;
        }
        music.map(|m| m * self.level * 0.55 + self.tail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_clock_resamples_and_pauses_without_muting_feedback() {
        let controls = Arc::new(Controls::default());
        let mut mix = Mix::new(controls.clone(), 48_000);
        controls.active.store(true, Relaxed);
        controls.music.set(1.);
        for _ in 0..QUEUE {
            assert!(controls
                .queue
                .push(Block {
                    song: 2,
                    frames: [[0.5, -0.5]; FRAMES]
                })
                .is_ok());
        }
        mix.begin_buffer();
        for _ in 0..4096 {
            let [l, r] = mix.next_stereo();
            assert_eq!(l, -r);
        }
        assert_eq!(controls.queue.len(), QUEUE - 12);
        assert_eq!(controls.song.load(Relaxed), 2);
        controls.active.store(false, Relaxed);
        mix.begin_buffer();
        for _ in 0..4096 {
            mix.next_stereo();
        }
        assert_eq!(mix.next_stereo(), [0.; 2]);
        let queued = controls.queue.len();
        for cue in [Cue::Move, Cue::Select, Cue::Back, Cue::Transition] {
            controls.cue.store(cue as u8, Relaxed);
            mix.begin_buffer();
            assert!((0..1000).any(|_| mix.next_stereo()[0].abs() > 0.01));
            for _ in 0..24000 {
                mix.next_stereo();
            }
            assert_eq!(mix.next_stereo(), [0.; 2]);
        }
        assert_eq!(controls.queue.len(), queued);
        assert_eq!(controls.underruns.load(Relaxed), 0);
    }
}
