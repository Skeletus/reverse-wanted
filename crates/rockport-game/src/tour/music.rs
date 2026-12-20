//! Standalone music run with a fresh profile and live audio output. The car
//! follows the westbound bend from the first rank's Evasion Time start.
use super::*;
use nfsmw_render::DrivingInput;
use rockport_runtime::pursuit_director::Phase;
use std::io::Write;

const PREVIEW: usize = 10; // Feed The Addiction is normally driving-only.

fn press(g: &mut Game, key: KeyCode) {
    g.key(key, None, true, false);
    g.key(key, None, false, false);
}

impl Tour {
    pub(super) fn music_input(&self, g: &Game) -> Option<DrivingInput> {
        let trial = g.trial()?;
        let mut input = DrivingInput {
            throttle: 1.,
            ..Default::default()
        };
        if !trial.force {
            return Some(input);
        }
        let car = g.session.as_ref()?.hud_frame().map?.player;
        let [x, z] = car.xz;
        let nose = Vec3::new(-car.yaw.sin(), 0., -car.yaw.cos());
        let aim = if x > 1565. {
            -Vec3::X
        } else if x > 1510. {
            Vec3::new(1493. - x, 0., -2550. - z)
        } else {
            Vec3::new(1334. - x, 0., -2756. - z)
        };
        input.steering = (nose.cross(aim).y.atan2(nose.dot(aim)) * 2.25).clamp(-1., 1.);
        // Brake behind the bend and wait out the search. Only normal control
        // inputs reach the simulation. The police can still regain sight.
        if x <= 1445. {
            input.throttle = 0.;
            input.handbrake = true;
            input.brake = if trial.speed > 4 { 1. } else { 0. };
        }
        Some(input)
    }

    fn music_action(&mut self, g: &mut Game) -> Result<()> {
        use KeyCode::*;
        self.previous_song = g.settings.now_playing();
        match self.step {
            1 => {
                g.execute(Cmd::Choose(4));
                g.execute(Cmd::Tab(settings::TRAX));
                assert_eq!(g.rows().len(), settings::TRACKS.len());
                g.execute(Cmd::Move(PREVIEW));
                assert_eq!(g.rows()[PREVIEW].value, "Driving");
                press(g, ArrowRight);
                assert_eq!(g.rows()[PREVIEW].value, "Both");
                press(g, Enter);
            }
            2 => {
                press(g, ArrowLeft);
                assert_eq!(g.rows()[PREVIEW].value, "Driving");
                press(g, F8);
            }
            3 if self.previewed < settings::TRACKS.len() => {
                assert_eq!(g.page, Page::Settings(settings::TRAX));
                g.execute(Cmd::Move(self.previewed));
                press(g, Enter);
            }
            3 => {
                g.execute(Cmd::Tab(4));
                g.execute(Cmd::Move(3));
                assert_eq!(g.rows()[3].title, "Music");
                press(g, ArrowLeft);
                assert_eq!(g.rows()[3].value, "45%");
            }
            4 => {
                press(g, ArrowRight);
                assert_eq!(g.rows()[3].value, "50%");
                press(g, Escape);
                g.execute(Cmd::Choose(3));
                assert_eq!(g.page, Page::Quick);
                let index = g.rows().iter().position(|r| {
                    matches!(&r.cmd, Cmd::Run(Activity::Quick(id)) if !g.book.races[id].police)
                }).ok_or("Missing police-free Quick Race")?;
                g.execute(Cmd::Choose(index));
            }
            5 => press(g, F8),
            6 => {
                g.stop();
                let p = Profile::fixture(&g.book, Stage::Open, 15)?;
                Slot::new(&g.dir, &p.name)?.save(&g.book, &p)?;
                g.load(&p.name)?;
                g.hub();
                g.execute(Cmd::Tab(1));
                g.execute(Cmd::Choose(0));
                assert_eq!(g.page, Page::Garage(garage::Page::Cars));
            }
            7 => {
                press(g, Escape);
                g.execute(Cmd::Tab(0));
                g.execute(Cmd::Choose(0));
            }
            8 => {
                g.stop();
                g.execute(Cmd::Tab(2));
                g.execute(Cmd::Choose(2));
                let objective = g
                    .book
                    .rank(15)
                    .unwrap()
                    .objectives
                    .iter()
                    .find(|o| o.kind == ObjectiveKind::EvasionTime)
                    .ok_or("Missing Evasion Time objective")?;
                let index = g.rows().iter().position(|r| {
                    r.enabled && matches!(&r.cmd, Cmd::Run(Activity::Objective(id)) if id == &objective.id)
                }).ok_or("Evasion Time is locked")?;
                g.execute(Cmd::Choose(index));
            }
            13 => g.exit = true,
            _ => {}
        }
        self.music = Some(Instant::now());
        Ok(())
    }

    pub(super) fn music_run(
        &mut self,
        g: &mut Game,
        shown: Option<&Preview>,
    ) -> Result<Option<PathBuf>> {
        if let Some(dialog) = &g.dialog {
            return Err(format!("Music step {}: {}", self.step, dialog.message).into());
        }
        if !g.settings.music_available() {
            return Err(g.settings.music_stats().into());
        }
        if std::mem::take(&mut self.action) {
            self.music_action(g)?;
            return Ok(None);
        }
        if g.page == Page::Loading {
            self.music = Some(Instant::now());
            return Ok(None);
        }
        let elapsed = self.music.unwrap().elapsed();
        let song = g.settings.now_playing();
        let ticks = g.session.as_ref().map_or(0, |s| s.inspect().ticks);
        let phase = g
            .session
            .as_ref()
            .and_then(RuntimeSession::pursuit_diagnostics)
            .map(|d| d.phase);
        let trial = g.trial();
        if elapsed.as_secs() > 120 || ticks > 120 * 60 || g.page == Page::Result && self.step < 11 {
            return Err(format!(
                "Music step {} stalled on {:?}, {ticks} ticks, {phase:?}, {}",
                self.step,
                g.page,
                g.settings.music_stats()
            )
            .into());
        }
        // The device runs in real time. Allow for a full 142 ms output queue
        // and the 600 ms crossfade even when rendering faster than real time.
        if elapsed < Duration::from_millis(950)
            || (matches!(self.step, 0 | 6) && shown != Some(&g.preview(g.rows().get(g.focus))))
        {
            return Ok(None);
        }
        if self.step == 3 && self.previewed < settings::TRACKS.len() {
            if song != Some(self.previewed) {
                if elapsed > Duration::from_secs(4) {
                    return Err(format!(
                        "Expected preview {}, playing {song:?}: {}",
                        self.previewed,
                        g.settings.music_stats()
                    )
                    .into());
                }
                return Ok(None);
            }
            let track = settings::TRACKS[self.previewed];
            let mut log = std::fs::OpenOptions::new()
                .append(true)
                .open(self.dir.join("tour.log"))?;
            writeln!(
                log,
                "{:.2}s    preview {:02}    {} / {}    {}",
                self.started.elapsed().as_secs_f32(),
                self.previewed + 1,
                track.artist,
                track.title,
                g.settings.music_stats()
            )?;
            self.previewed += 1;
            self.action = true;
            return Ok(None);
        }
        let name = match self.step {
            0 if song.is_some() => "menu",
            1 if song == Some(PREVIEW) => "ea-trax-preview",
            2 if song.is_some() && song != self.previous_song => "ea-trax-skip",
            3 if song.is_some() => "music-volume",
            4 if ticks >= 540
                && trial.is_some_and(|t| matches!(t.activity, Activity::Quick(_)))
                && song.is_some() =>
            {
                "quick-race"
            }
            5 if song.is_some() && song != self.previous_song => "race-skip",
            6 if song.is_some() => "garage",
            7 if ticks >= 300 && g.roam() && song.is_some() => "free-roam",
            8 if song.is_none()
                && trial.is_some_and(|t| t.status.active)
                && phase == Some(Phase::Chase) =>
            {
                "pursuit"
            }
            9 if phase == Some(Phase::Chase) && trial.is_some_and(|t| t.speed >= 105) => {
                "pursuit-speed"
            }
            10 if phase == Some(Phase::Cooldown) && song.is_none() => "cooldown",
            11 if g.page == Page::Result => {
                let t = trial.unwrap();
                assert_eq!(t.status.summary, Some(Phase::Escaped));
                assert!(t.report.as_ref().is_some_and(|r| r.won));
                "escape"
            }
            12 if song.is_some() => "soundtrack-resumed",
            _ => return Ok(self.video_frame()),
        };
        let shot = self.checkpoint(g, name)?;
        let mut log = std::fs::OpenOptions::new()
            .append(true)
            .open(self.dir.join("tour.log"))?;
        writeln!(
            log,
            "  {:?}  {:?}  {}",
            song.map(|i| settings::TRACKS[i].title),
            trial.and_then(|t| t.status.summary.or(phase.filter(|_| t.status.active))),
            g.settings.music_stats()
        )?;
        Ok(Some(shot))
    }
}
