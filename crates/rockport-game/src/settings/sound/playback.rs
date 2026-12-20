//! PathFinder sequencing runs at the bank's native 36 kHz. File opens,
//! decoding, graph traversal and crossfades stay on this worker.
use super::{
    bank::{Bank, Stream},
    catalog::{Usage, TRACKS},
    score::{Cue, Score},
    Controls,
};
use std::{path::Path, sync::atomic::Ordering::Relaxed, thread, time::Duration};

pub(super) const RATE: usize = 36_000;
pub(super) const FRAMES: usize = 256;
pub(super) const QUEUE: usize = 20;
pub(super) const NO_SONG: u8 = u8::MAX;
const FADE: usize = RATE * 3 / 5;
const CUT: usize = RATE / 6;

pub(super) struct Block {
    pub frames: [[f32; 2]; FRAMES],
    pub song: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scene {
    #[default]
    Menu,
    Garage,
    Roam,
    Race,
}

impl Scene {
    fn menu(self) -> bool {
        matches!(self, Self::Menu | Self::Garage)
    }
    fn accepts(self, usage: Usage) -> bool {
        usage == Usage::Both
            || usage
                == if self.menu() {
                    Usage::Menu
                } else {
                    Usage::Game
                }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Situation {
    pub scene: Scene,
    pub cue: Option<Cue>,
    pub trax: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Skip,
    Listen(usize),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Request {
    pub situation: Situation,
    pub playlist: [Usage; TRACKS.len()],
    pub action: Option<Action>,
}
impl Default for Request {
    fn default() -> Self {
        Self {
            situation: Situation::default(),
            playlist: TRACKS.map(|t| t.usage),
            action: None,
        }
    }
}

struct Segment {
    stream: Stream,
    id: usize,
    left: usize,
    song: Option<usize>,
}
impl Segment {
    fn open(bank: &Bank, id: usize, song: Option<usize>) -> Result<Self, String> {
        let stream = bank.stream(id)?;
        if stream.rate() != RATE as u32 {
            return Err("Unsupported music sample rate".into());
        }
        Ok(Self {
            left: stream.frames(),
            stream,
            song,
            id,
        })
    }
    fn frame(&mut self) -> Result<[f32; 2], String> {
        let pair = self.stream.next_frame()?.ok_or("Short music segment")?;
        self.left -= 1;
        Ok(pair)
    }
}

fn ending(cue: Cue) -> bool {
    matches!(cue, Cue::Escape | Cue::Busted)
}

struct Player {
    bank: Bank,
    current: Option<Segment>,
    outgoing: Option<Segment>,
    fade: usize,
    duration: usize,
    score: Score,
    cue: Option<Cue>,
    previous: Situation,
    preview: bool,
    last_song: Option<usize>,
    trace: bool,
}

impl Player {
    fn new(bank: Bank, trace: bool) -> Self {
        Self {
            bank,
            current: None,
            outgoing: None,
            fade: 0,
            duration: 0,
            score: Score::default(),
            cue: None,
            previous: Situation::default(),
            preview: false,
            last_song: None,
            trace,
        }
    }
    fn change(&mut self, segment: Option<Segment>, duration: usize) {
        self.outgoing = self.current.take();
        self.duration = self
            .outgoing
            .as_ref()
            .map_or(duration, |s| s.left.min(duration));
        self.fade = self.duration;
        self.current = segment;
    }
    fn song(&mut self, request: &Request, preview: Option<usize>) -> Result<(), String> {
        let scene = request.situation.scene;
        let choice = preview.or_else(|| {
            let first = self.last_song.map_or(0, |i| i + 1);
            (first..first + TRACKS.len())
                .map(|i| i % TRACKS.len())
                .find(|&i| scene.accepts(request.playlist[i]))
        });
        self.preview = preview.is_some();
        self.cue = None;
        let segment = if let Some(i) = choice {
            let t = TRACKS[i];
            if self.trace {
                eprintln!(
                    "EA Trax {scene:?} {} / {} ({}..={})",
                    t.artist, t.title, t.stream, t.last
                );
            }
            self.last_song = Some(i);
            Some(Segment::open(&self.bank, t.stream, Some(i))?)
        } else {
            None
        };
        self.change(segment, FADE);
        Ok(())
    }
    fn score_segment(&mut self, cue: Cue) -> Result<Option<Segment>, String> {
        let Some(id) = self.score.next(self.bank.mpf(), cue) else {
            return Ok(None);
        };
        if self.trace {
            eprintln!("Pursuit {cue:?} segment {id}");
        }
        Segment::open(&self.bank, id, None).map(Some)
    }
    fn update(&mut self, request: &Request) -> Result<(), String> {
        let now = request.situation;
        let old = std::mem::replace(&mut self.previous, now);
        if self.trace && old.scene != now.scene {
            eprintln!("Music scene {:?}", now.scene);
        }
        // A result may last many frames or disappear immediately on resuming
        // free roam. Trigger its ending once and let the authored tail finish.
        if let Some(cue) = now.cue {
            if !ending(cue) || old.cue != now.cue {
                let changed = self
                    .cue
                    .is_none_or(|c| std::mem::discriminant(&c) != std::mem::discriminant(&cue));
                self.cue = Some(cue);
                self.preview = false;
                if changed {
                    let segment = self.score_segment(cue)?;
                    if segment.is_none() {
                        if ending(cue) {
                            return self.song(request, None);
                        }
                        return Err(format!("Missing pursuit entry for {cue:?}"));
                    }
                    self.change(segment, CUT);
                }
                return Ok(());
            }
        }
        if let Some(cue) = self.cue {
            if ending(cue) && request.action.is_none() && old.scene == now.scene {
                return Ok(());
            }
            self.score.reset();
            self.cue = None;
            return self.song(request, None);
        }
        let preview = match request.action {
            Some(Action::Listen(i)) if i < TRACKS.len() && now.trax => Some(i),
            _ => None,
        };
        let current = self.current.as_ref().and_then(|s| s.song);
        if self.preview && now.trax && request.action.is_none() && old.trax {
            return Ok(());
        }
        self.preview = false;
        let valid = current.is_some_and(|i| now.scene.accepts(request.playlist[i]));
        let available = request.playlist.iter().any(|&u| now.scene.accepts(u));
        if request.action.is_some()
            || (!valid && (current.is_some() || available))
            || (current.is_some()
                && old.scene != now.scene
                && !(old.scene.menu() && now.scene.menu()))
        {
            self.song(request, preview)?;
        }
        Ok(())
    }
    fn advance(&mut self, request: &Request) -> Result<(), String> {
        if let Some(cue) = self.cue {
            self.current = self.score_segment(cue)?;
            if self.current.is_none() {
                if !ending(cue) {
                    return Err(format!("Incomplete pursuit graph for {cue:?}"));
                }
                self.song(request, None)?;
            }
        } else if let Some(segment) = self.current.as_ref() {
            let i = segment.song.expect("song playback");
            if segment.id < TRACKS[i].last {
                self.current = Some(Segment::open(&self.bank, segment.id + 1, Some(i))?);
            } else {
                self.song(request, None)?;
            }
        }
        Ok(())
    }
    fn block(&mut self, request: &Request) -> Result<Block, String> {
        // Finish a two-way ramp before admitting a new request. This keeps
        // rapid skips from cutting off an audible tail or opening a third cursor.
        if self.fade == 0 {
            self.update(request)?;
        }
        let mut block = Block {
            frames: [[0.; 2]; FRAMES],
            song: NO_SONG,
        };
        for frame in &mut block.frames {
            if let Some(segment) = self.current.as_ref() {
                if segment.left == 0 {
                    self.advance(request)?;
                } else if self.fade == 0
                    && segment.left <= FADE
                    && segment.song.is_some_and(|i| segment.id == TRACKS[i].last)
                {
                    self.song(request, None)?;
                }
            }
            if let Some(segment) = &mut self.current {
                *frame = segment.frame()?;
            }
            if self.fade != 0 {
                let t = self.fade as f32 / self.duration as f32;
                let gain = t * t * (3. - 2. * t);
                let old = if let Some(segment) = &mut self.outgoing {
                    segment.frame()?
                } else {
                    [0.; 2]
                };
                for ch in 0..2 {
                    frame[ch] += (old[ch] - frame[ch]) * gain;
                }
                self.fade -= 1;
                if self.fade == 0 {
                    self.outgoing = None;
                }
            }
        }
        block.song = self
            .current
            .as_ref()
            .and_then(|s| s.song)
            .map_or(NO_SONG, |i| i as u8);
        Ok(block)
    }
}

pub(super) fn run(root: &Path, controls: &Controls, trace: bool) -> Result<(), String> {
    let bank = Bank::open(root)?;
    let mut player = Player::new(bank, trace);
    while !controls.stop.load(Relaxed) {
        if controls.queue.is_full() || !controls.started.load(Relaxed) {
            thread::sleep(Duration::from_millis(3));
            continue;
        }
        let request = {
            let mut state = controls.request.lock().unwrap();
            let snapshot = *state;
            if player.fade == 0 {
                state.action = None;
            }
            snapshot
        };
        let block = player.block(&request)?;
        // Single producer, only the callback can pop.
        let _ = controls.queue.push(block);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn garage_shares_the_menu_list_and_races_share_the_driving_list() {
        for scene in [Scene::Menu, Scene::Garage, Scene::Roam, Scene::Race] {
            assert!(scene.accepts(Usage::Both));
            assert!(!scene.accepts(Usage::Off));
            assert_eq!(
                scene.accepts(Usage::Menu),
                matches!(scene, Scene::Menu | Scene::Garage)
            );
            assert_eq!(
                scene.accepts(Usage::Game),
                matches!(scene, Scene::Roam | Scene::Race)
            );
        }
    }

    // Render the complete playlist off-device, without a wall-clock delay.
    // Keep this 200+ million frame sweep out of unoptimized navigation runs.
    #[cfg(not(debug_assertions))]
    #[test]
    #[ignore = "requires the original PC music bank"]
    fn installed_full_playlist_wraps_after_all_26_recordings() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        if root.join("GLOBAL/player.tbl").is_file()
            && !root.join("SOUND/PFDATA/MW_Music.mpf").is_file()
        {
            return;
        }
        let mut p = Player::new(Bank::open(&root).unwrap(), false);
        let r = Request {
            playlist: [Usage::Both; TRACKS.len()],
            ..Default::default()
        };
        let mut index = 0;
        let mut peak = 0f32;
        for block in 0..RATE * 6000 / FRAMES {
            let output = p.block(&r).unwrap();
            if output.song as usize != index {
                assert!(peak > 0.1, "silent recording {index}");
                index += 1;
                assert_eq!(output.song as usize, index % TRACKS.len());
                if index == TRACKS.len() {
                    let frames = block * FRAMES;
                    assert!((RATE * 5950..RATE * 6000).contains(&frames));
                    eprintln!("Complete playlist in {frames} frames");
                    return;
                }
                peak = 0.;
            }
            for pair in output.frames {
                for sample in pair {
                    assert!(sample.is_finite() && sample.abs() <= 1.00001);
                    peak = peak.max(sample.abs());
                }
            }
        }
        panic!("playlist stalled at {index}");
    }

    #[test]
    #[ignore = "requires the original PC music bank"]
    fn installed_empty_list_preview_pursuit_and_single_release() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        if root.join("GLOBAL/player.tbl").is_file()
            && !root.join("SOUND/PFDATA/MW_Music.mpf").is_file()
        {
            return;
        }
        let mut p = Player::new(Bank::open(&root).unwrap(), false);
        let mut r = Request {
            playlist: [Usage::Off; TRACKS.len()],
            ..Default::default()
        };
        let silent = p.block(&r).unwrap();
        assert_eq!(silent.song, NO_SONG);
        assert!(silent.frames.iter().all(|f| *f == [0.; 2]));
        r.situation.trax = true;
        r.action = Some(Action::Listen(1));
        assert_eq!(p.block(&r).unwrap().song, 1);
        r.action = None;
        while p.fade > 0 {
            p.block(&r).unwrap();
        }
        r.situation.trax = false;
        assert_eq!(p.block(&r).unwrap().song, NO_SONG);
        while p.fade > 0 {
            p.block(&r).unwrap();
        }
        r.situation.scene = Scene::Roam;
        r.situation.cue = Some(Cue::Chase(12));
        p.block(&r).unwrap();
        let id = p.current.as_ref().unwrap().id;
        r.situation.cue = Some(Cue::Chase(120));
        for _ in 0..25 {
            p.block(&r).unwrap();
        }
        assert_eq!(
            p.current.as_ref().unwrap().id,
            id,
            "stay in time within a phrase"
        );
        r.situation.cue = Some(Cue::Cooldown(0));
        for _ in 0..25 {
            p.block(&r).unwrap();
        }
        assert_ne!(p.current.as_ref().unwrap().id, id);
        r.playlist[4] = Usage::Game;
        r.situation.cue = Some(Cue::Escape);
        assert_eq!(p.block(&r).unwrap().song, NO_SONG);
        let release = p.current.as_ref().unwrap().left;
        for _ in 0..=release / FRAMES + 1 {
            p.block(&r).unwrap();
        }
        assert_eq!(p.block(&r).unwrap().song, 4);
        assert!(p.cue.is_none());
    }
}
