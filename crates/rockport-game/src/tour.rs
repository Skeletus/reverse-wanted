//! Development builds only. Capture the real player render pass with fresh,
//! isolated save slots. No inputs, unlocks or alternate clocks in release.
use super::*;
use nfsmw_render::Result;
mod music;
mod workshop;
pub struct Tour {
    dir: PathBuf,
    step: usize,
    since: f32,
    frame: usize,
    record: bool,
    camera: bool,
    workshop: bool,
    music: Option<Instant>,
    previous_song: Option<usize>,
    previewed: usize,
    pub present: bool,
    cycles: usize,
    cycle_frame: usize,
    started: Instant,
    paused: u64,
    action: bool,
}
impl Tour {
    pub fn load() -> Result<Option<Self>> {
        let Some(path) = std::env::var_os("ROCKPORT_QA_TOUR") else {
            return Ok(None);
        };
        let dir = PathBuf::from(path);
        std::fs::create_dir(&dir)?;
        std::env::set_var("ROCKPORT_PROFILE_DIR", dir.join("profiles"));
        let record = std::env::var_os("ROCKPORT_QA_VIDEO").is_some();
        if record {
            std::fs::create_dir(dir.join("frames"))?;
        }
        Ok(Some(Self {
            dir,
            step: 0,
            since: 0.,
            frame: 0,
            record,
            present: std::env::var_os("ROCKPORT_QA_PRESENT").is_some()
                && std::env::var_os("ROCKPORT_QA_CAMERA").is_some(),
            camera: std::env::var_os("ROCKPORT_QA_CAMERA").is_some(),
            workshop: std::env::var_os("ROCKPORT_QA_GARAGE").is_some(),
            music: (std::env::var("ROCKPORT_QA_MUSIC").as_deref() == Ok("1")).then(Instant::now),
            previous_song: None,
            previewed: 0,
            cycles: std::env::var("ROCKPORT_QA_CYCLES")
                .ok()
                .map(|n| n.parse())
                .transpose()?
                .unwrap_or(0),
            cycle_frame: 0,
            started: Instant::now(),
            paused: 0,
            action: false,
        }))
    }
    pub fn interval(&self, g: &Game) -> f64 {
        if self.music.is_some()
            && g.page == Page::Drive
            && !g.session.as_ref().is_some_and(|s| s.streaming_ready())
        {
            return 0.;
        }
        if (self.camera || self.workshop) && g.page == Page::Drive {
            // Same sample rate and road readiness as the installed camera test.
            if g.session.as_ref().is_some_and(|s| s.streaming_ready()) {
                1. / 60.
            } else {
                0.
            }
        } else {
            0.05
        }
    }
    pub fn camera_input(&self, g: &Game) -> Option<nfsmw_render::DrivingInput> {
        if self.music.is_some() {
            return self.music_input(g);
        }
        if !self.camera {
            return None;
        }
        // Follow the live guidance dots as in rockport-runtime/tests/career_camera.rs.
        let target = point(g.trial()?.goal.as_ref()?.camera?);
        let map = g.session.as_ref()?.hud_frame().map?;
        let [x, z] = map.player.xz;
        let origin = Vec3::new(x, 0., z);
        let relative = target.with_y(0.) - origin;
        let yaw = map.player.yaw;
        let nose = Vec3::new(-yaw.sin(), 0., -yaw.cos());
        let aim = map
            .course
            .iter()
            .flatten()
            .map(|&[x, z]| Vec3::new(x, 0., z) - origin)
            .find(|v| v.length() > 30. && v.dot(nose) > 0. && v.length() < relative.length())
            .unwrap_or(relative)
            + nose.cross(Vec3::Y) * 2.;
        let steering = if relative.length() < 25. {
            0.
        } else {
            (nose.cross(aim).y.atan2(nose.dot(aim)) * 2.25).clamp(-1., 1.)
        };
        Some(nfsmw_render::DrivingInput {
            throttle: 1.,
            steering,
            ..Default::default()
        })
    }
    fn camera_run(&mut self, g: &mut Game) -> Result<Option<PathBuf>> {
        if self.step == 0 {
            let p = Profile::fixture(&g.book, Stage::Open, 15)?;
            let mut slot = Slot::new(&g.dir, &p.name)?;
            slot.save(&g.book, &p)?;
            g.load(&p.name)?;
            g.hub();
            g.execute(Cmd::Tab(2));
            g.execute(Cmd::Choose(2));
            let index = g
                .rows()
                .iter()
                .position(|r| {
                    let Cmd::Run(a) = &r.cmd else { return false };
                    g.profile
                        .launch(&g.book, a.clone())
                        .is_ok_and(|t| t.goal.is_some_and(|o| o.camera.is_some()))
                })
                .ok_or("Missing camera objective")?;
            g.execute(Cmd::Move(index));
            self.step = 1;
            self.since = g.time;
        }
        let age = g.time - self.since;
        match g.page {
            Page::Goals if self.step == 1 && age >= 2. => {
                g.nav(Nav::Select);
                self.step = 2;
                return Ok(None);
            }
            Page::Loading => return Ok(None),
            Page::Drive => {
                let s = g.session.as_ref().unwrap();
                let ticks = s.inspect().ticks;
                if ticks > 7200 {
                    return Err("Camera drive timed out".into());
                }
                if !s.streaming_ready() || ticks % 6 != 0 || g.reset_clock {
                    return Ok(None);
                }
                if ticks >= 3000 && self.step == 2 {
                    return self.checkpoint(g, "approach").map(Some);
                }
            }
            Page::Result if self.step < 4 => {
                if !g
                    .trial()
                    .and_then(|t| t.report.as_ref())
                    .is_some_and(|r| r.won)
                    || g.unsaved
                {
                    return Err(format!("Camera attempt failed  {}", g.summary).into());
                }
                let goal = g.trial().unwrap().goal.as_ref().unwrap();
                let saved = Slot::new(&g.dir, &g.profile.name)?.load(&g.book)?;
                if saved != g.profile
                    || !saved.milestones.contains(&goal.id)
                    || saved.stats.bounty < goal.bounty as u64
                {
                    return Err("Camera award did not survive reload".into());
                }
                self.step = 4;
                self.since = g.time;
            }
            Page::Result if self.step == 4 && age > 1. => {
                return self.checkpoint(g, "result").map(Some)
            }
            Page::Result if self.step == 5 && age > 1. => {
                g.nav(Nav::Select);
                g.execute(Cmd::Tab(2));
                self.since = g.time;
            }
            Page::Hub(2) if self.step == 5 && age > 1. => {
                return self.checkpoint(g, "banked").map(Some)
            }
            Page::Hub(2) if self.step == 6 && age > 1. => g.exit = true,
            _ => {}
        }
        Ok(self.video_frame())
    }
    fn checkpoint(&mut self, g: &Game, name: &str) -> Result<PathBuf> {
        use std::io::Write;
        let mut log = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(self.dir.join("tour.log"))?;
        writeln!(
            log,
            "{:.2}s    {}   {:?}   {} ticks    {} km/h    frame {}",
            self.started.elapsed().as_secs_f32(),
            name,
            g.page,
            g.session.as_ref().map_or(0, |s| s.inspect().ticks),
            g.trial().map_or(0, |t| t.speed),
            self.frame
        )?;
        self.step += 1;
        self.since = g.time;
        self.action = true;
        Ok(self.dir.join(format!("{name}.png")))
    }
    pub fn tick(
        &mut self,
        g: &mut Game,
        shown: Option<&Preview>,
        window: &Window,
    ) -> Result<Option<PathBuf>> {
        if self.started.elapsed()
            > Duration::from_secs(
                if self.record || self.workshop || self.music.is_some() || self.cycles > 0 {
                    1200
                } else {
                    180
                },
            )
        {
            return Err(format!("Tour stalled at {}", self.step).into());
        }
        if g.media.screening() {
            g.media.skip();
            self.since = g.time;
            return Ok(None);
        }
        if self.workshop {
            return self.workshop_run(g, shown);
        }
        if self.music.is_some() {
            return self.music_run(g, shown);
        }
        if let Some(d) = &g.dialog {
            if !matches!(self.step, 23 | 24) {
                return Err(format!("Unexpected prompt at {}  {}", self.step, d.message).into());
            }
        }
        if self.camera {
            if g.page == Page::Goals && shown != Some(&g.preview(g.rows().get(g.focus))) {
                self.since = g.time;
                return Ok(None);
            }
            return self.camera_run(g);
        }
        if self.cycles > 0 && self.step == 13 {
            // Repeat a full round trip from the final pause tab. Advance
            // one unpaused 50 ms frame per cycle and verify the fixed clock.
            let ticks = g
                .session
                .as_ref()
                .ok_or("Session lost during pause test")?
                .inspect()
                .ticks;
            let cycle = self.cycle_frame / 10;
            let frame = self.cycle_frame % 10;
            let expected = self.paused + (cycle as u64 + u64::from(frame >= 2)) * 6;
            if ticks != expected {
                return Err(format!(
                    "Clock drift on cycle {cycle}, frame {frame}: {ticks} vs {expected}"
                )
                .into());
            }
            if cycle == self.cycles {
                g.exit = true;
                return self.checkpoint(g, "cycled").map(Some);
            }
            match frame {
                0 => {
                    if cycle % 50 == 0 {
                        eprintln!(
                            "Pause check {cycle}, {ticks} ticks, {:.2}s",
                            self.started.elapsed().as_secs_f32()
                        );
                    }
                    g.nav(Nav::Back);
                }
                1 => assert_eq!(g.page, Page::Drive),
                2 => g.key(KeyCode::Escape, None, true, false),
                3 => g.execute(Cmd::Choose(4)),
                4 => g.execute(Cmd::Tab(cycle % settings::CATEGORIES.len())),
                5 => g.nav(Nav::Back),
                6..=8 => g.nav(Nav::NextTab),
                _ => assert_eq!(g.page, Page::Hub(3)),
            }
            self.cycle_frame += 1;
            return Ok(None);
        }
        let age = g.time - self.since;
        let loading = g.page == Page::Loading;
        let driving = g.page == Page::Drive;
        let ready = shown == Some(&g.preview(g.rows().get(g.focus))) || driving;
        let hold = if self.record { 1.5 } else { 0.85 };
        let mut shot = None;
        if age >= hold && (ready || age > 3.) && (!loading || self.step == 5) {
            let name = match self.step {
                0 => "main",
                1 => "game",
                2 => "audio",
                3 => "graphics",
                4 => "profile",
                5 => "loading",
                6 => "start",
                7 => "race",
                8 => "pause",
                9 => "opposite",
                10 => "garage",
                11 => "blacklist",
                12 => "progression",
                13 => "resume",
                14 => "safehouse",
                15 => "map",
                16 => "rival",
                17 => "car-lot",
                18 => "custom",
                19 => "roam",
                20 => "waypoint",
                21 => "pursuit",
                22 => "rewards",
                23 => "confirm",
                24 => "marker",
                25 => "challenges",
                26 => "quick-race",
                27 => "exhibition",
                28 => "narrow",
                29 => "wide",
                _ => {
                    g.exit = true;
                    return Ok(None);
                }
            };
            if matches!(self.step, 6 | 7 | 13 | 19 | 20 | 21 | 27) {
                if !driving {
                    return Err(format!("Expected a drive, found {:?}", g.page).into());
                }
                let target = match self.step {
                    6 => 90,
                    7 => 840,
                    13 => 1030,
                    19 => 360,
                    21 => 720,
                    27 => 620,
                    _ => 720,
                };
                if self.step == 21 {
                    g.input.key(KeyCode::KeyW, true, false);
                    let s = g.session.as_ref().unwrap();
                    let t = g.trial().unwrap();
                    if s.inspect().ticks % 120 == 0 {
                        eprintln!(
                            "Objective {:?}, {} km/h, streaming {}, patrols {:?}, active {}",
                            t.activity,
                            t.speed,
                            s.streaming_ready(),
                            s.ambient_police_status().map(|p| p.spawned),
                            t.status.active
                        );
                    }
                    if g.session.as_ref().unwrap().inspect().ticks > 3600 {
                        return Err("No pursuit within 30 seconds".into());
                    }
                    if !g.trial().is_some_and(|t| t.status.active) {
                        return Ok(self.video_frame());
                    }
                }
                if self.step == 27 {
                    g.input.key(KeyCode::KeyW, true, false);
                }
                if g.session.as_ref().unwrap().inspect().ticks < target {
                    return Ok(self.video_frame());
                }
            }
            if (8..=12).contains(&self.step) {
                assert_eq!(g.session.as_ref().unwrap().inspect().ticks, self.paused);
            }
            shot = Some(self.checkpoint(g, name)?);
        }
        if shot.is_some() {
            return Ok(shot);
        }
        // One action on the frame following each still.
        if std::mem::take(&mut self.action) {
            match self.step {
                1 => g.execute(Cmd::Choose(4)),
                2 => g.execute(Cmd::Tab(4)),
                3 => g.execute(Cmd::Tab(3)),
                4 => {
                    g.nav(Nav::Back);
                    g.execute(Cmd::Choose(1));
                    for c in "Rookie".chars() {
                        g.execute(Cmd::Letter(c));
                    }
                }
                5 => {
                    g.execute(Cmd::Create(false));
                }
                6 => g.input.key(KeyCode::KeyW, true, false),
                7 => g.input.key(KeyCode::KeyW, true, false),
                8 => {
                    g.key(KeyCode::Escape, None, true, false);
                    self.paused = g.session.as_ref().unwrap().inspect().ticks;
                }
                9 => g.nav(Nav::Right),
                10..=12 => g.nav(Nav::NextTab),
                13 => {
                    g.nav(Nav::Back);
                    g.input.key(KeyCode::KeyW, true, false);
                }
                14 => {
                    g.stop();
                    // The career fixture derives its wallet and vehicle by running
                    // the runtime's checked transaction sequence to the first rank.
                    let p = Profile::fixture(&g.book, Stage::Open, 15)?;
                    let mut s = Slot::new(&g.dir, &p.name)?;
                    s.save(&g.book, &p)?;
                    g.load(&p.name)?;
                    g.hub();
                }
                15 => g.execute(Cmd::Choose(1)),
                16 => {
                    g.nav(Nav::Back);
                    g.execute(Cmd::Tab(2));
                    g.execute(Cmd::Choose(0));
                }
                17 => {
                    g.nav(Nav::Back);
                    g.execute(Cmd::Tab(1));
                    g.execute(Cmd::Choose(3));
                }
                18 => {
                    g.nav(Nav::Back);
                    g.execute(Cmd::Choose(1));
                    g.execute(Cmd::Choose(0));
                    g.execute(Cmd::Move(5));
                }
                19 => {
                    g.hub();
                    g.execute(Cmd::Choose(0));
                }
                20 => {
                    g.key(KeyCode::KeyM, None, true, false);
                    g.execute(Cmd::Waypoint);
                    g.input.key(KeyCode::KeyW, true, false);
                }
                21 => {
                    g.stop();
                    g.execute(Cmd::Tab(2));
                    g.execute(Cmd::Choose(2));
                    let index = g.rows().iter().position(|r| {
                        r.enabled && matches!(&r.cmd, Cmd::Run(a) if g.profile.launch(&g.book,a.clone()).is_ok_and(|t|t.force))
                    }).ok_or("No eligible pursuit objective")?;
                    eprintln!("Pursuit objective row {index}");
                    g.execute(Cmd::Choose(index));
                }
                22 => {
                    g.stop();
                    let p = Profile::fixture(&g.book, Stage::Markers(vec![]), 15)?;
                    g.commit(p, None)?;
                    g.hub();
                }
                23 => {
                    g.execute(Cmd::Choose(0));
                    g.nav(Nav::Right);
                }
                24 => g.nav(Nav::Select),
                25 => {
                    g.execute(Cmd::Home);
                    g.execute(Cmd::Choose(2));
                }
                26 => {
                    g.nav(Nav::Back);
                    g.execute(Cmd::Choose(3));
                }
                27 => g.execute(Cmd::Choose(0)),
                28 => {
                    g.stop();
                    g.execute(Cmd::Home);
                    let _ = window.request_inner_size(winit::dpi::PhysicalSize::new(1024, 768));
                }
                29 => {
                    g.execute(Cmd::Choose(4));
                    let _ = window.request_inner_size(winit::dpi::PhysicalSize::new(1680, 720));
                }
                _ => (),
            }
        }
        if (!loading || self.step == 5) && self.step <= 27 && shown.is_some() {
            Ok(self.video_frame())
        } else {
            Ok(None)
        }
    }
    fn video_frame(&mut self) -> Option<PathBuf> {
        if !self.record {
            return None;
        }
        let out = self.dir.join("frames/video.rgba");
        self.frame += 1;
        Some(out)
    }
}
