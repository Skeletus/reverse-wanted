#![cfg_attr(windows, windows_subsystem = "windows")]
//! Standalone host. The editor, its document state and test commands are never constructed.
use garage::Preview;
use glam::Vec3;
use menu::{goal, Cmd, Page, Row};
use nfsmw_render::{menu::Action as Nav, Driver, Renderer, Showroom};
use rockport_desktop::{
    driving::{Button, Controller},
    InputState,
};
use rockport_runtime::{career::*, drive::Drive, project, session::RuntimeSession};
use settings::{Cue, Settings};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{mpsc, Arc},
    time::{Duration, Instant},
};
use winit::{keyboard::KeyCode, window::Window};
mod atlas;
mod garage;
mod host;
mod menu;
use rockport_media::portraits;
mod settings;
#[cfg(debug_assertions)]
mod tour;
mod ui;

struct Dialog {
    message: String,
    accept: Option<Cmd>,
    yes: bool,
}
struct Launch {
    trial: Trial,
    worker: Option<mpsc::Receiver<Result<project::PreparedPlayTransfer, String>>>,
    ready: Option<(Drive, rockport_document::Document)>,
    stage: usize,
    streaming_since: Option<Instant>,
}
struct Game {
    root: PathBuf,
    dir: PathBuf,
    book: Book,
    profile: Profile,
    slot: Option<Slot>,
    names: Vec<String>,
    media: rockport_media::Media,
    films: VecDeque<String>,
    settings: Settings,
    session: Option<RuntimeSession<Drive>>,
    loading: Option<Launch>,
    unsaved: bool,
    called: bool,
    bridge: bool,
    page: Page,
    stack: Vec<(Page, usize)>,
    focus: usize,
    showroom_angle: u8,
    text: String,
    dialog: Option<Dialog>,
    map: Option<atlas::Atlas>,
    waypoint: Option<(String, Vec3)>,
    notice: Option<(String, f32)>,
    song: Option<(usize, f32)>,
    summary: String,
    input: InputState,
    pad: Controller,
    gamepad: bool,
    focused: bool,
    exit: bool,
    time: f32,
    changed: f32,
    moved: f32,
    reset_clock: bool,
    apply: bool,
}
fn names(dir: &Path) -> Result<Vec<String>, String> {
    let mut v = Slot::names(dir)?;
    v.sort_by_cached_key(|n| {
        std::cmp::Reverse(
            dir.join(format!("profile-{n}.json"))
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok()),
        )
    });
    Ok(v)
}
impl Game {
    fn new(root: PathBuf) -> Result<Self, String> {
        let dir = std::env::var_os("ROCKPORT_PROFILE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| ".rockport/profiles".into());
        let settings = Settings::load(&root);
        Self::init(root, dir, settings)
    }
    #[cfg(test)]
    fn new_in(root: PathBuf, dir: PathBuf) -> Result<Self, String> {
        let settings = Settings::read(dir.join("settings.json"));
        Self::init(root, dir, settings)
    }
    fn init(root: PathBuf, dir: PathBuf, mut settings: Settings) -> Result<Self, String> {
        let book = Book::load(&root)?;
        let names = names(&dir)?;
        settings.locales(&root);
        let media = rockport_media::Media::load(&root, settings.dialogue());
        let profile = Profile::new(&book, "Guest".into(), 1);
        let mut g = Self {
            root,
            dir,
            book,
            profile,
            slot: None,
            names,
            media,
            films: VecDeque::new(),
            settings,
            session: None,
            loading: None,
            unsaved: false,
            called: false,
            bridge: false,
            page: Page::Main,
            stack: vec![],
            focus: 1,
            showroom_angle: 0,
            text: String::new(),
            dialog: None,
            map: None,
            waypoint: None,
            notice: None,
            song: None,
            summary: String::new(),
            input: InputState::default(),
            pad: Controller::default(),
            gamepad: false,
            focused: true,
            exit: false,
            time: 0.,
            changed: 0.,
            moved: 0.,
            reset_clock: true,
            apply: true,
        };
        for n in g.names.clone() {
            if g.load(&n).is_ok() {
                g.focus = 0;
                break;
            }
        }
        Ok(g)
    }
    fn trial(&self) -> Option<&Trial> {
        self.session.as_ref()?.career()
    }
    fn load(&mut self, name: &str) -> Result<(), String> {
        let mut slot = Slot::new(&self.dir, name)?;
        self.profile = slot.load(&self.book)?;
        self.slot = Some(slot);
        Ok(())
    }
    fn commit(&mut self, next: Profile, event: Option<&str>) -> Result<(), String> {
        self.slot
            .as_mut()
            .ok_or("Choose a profile first")?
            .save(&self.book, &next)?;
        self.media.notify(&self.book, &self.profile, &next);
        self.films.extend(rockport_media::after(
            &self.book,
            &self.profile,
            &next,
            event,
        ));
        self.profile = next;
        Ok(())
    }
    fn clear(&mut self) {
        self.input.clear();
        self.pad.clear();
        self.reset_clock = true;
    }
    fn change(&mut self, page: Page, focus: usize) {
        self.clear();
        self.changed = self.time;
        self.moved = self.time;
        self.page = page;
        self.focus = focus;
        self.dialog = None;
    }
    fn root_page(&mut self, page: Page) {
        self.stack.clear();
        let i = usize::from(page == Page::Main && self.slot.is_none());
        self.change(page, i);
    }
    fn open(&mut self, page: Page) {
        let i = match page {
            Page::Garage(garage::Page::Cars) => self.profile.active,
            Page::Name(_) | Page::Code => {
                self.text.clear();
                0
            }
            Page::Map => {
                if let Some(map) = &mut self.map {
                    map.refresh(&self.book, &self.profile);
                    map.filter = 0;
                    map.select(0);
                }
                0
            }
            Page::Rivals => 15 - self.profile.rank.clamp(1, 15) as usize,
            Page::Profiles(_) => self
                .names
                .iter()
                .position(|n| n.eq_ignore_ascii_case(&self.profile.name))
                .unwrap_or_default(),
            _ => 0,
        };
        self.stack.push((self.page.clone(), self.focus));
        self.change(page, i);
    }
    fn toast(&mut self, s: impl Into<String>) {
        self.notice = Some((s.into(), self.time + 4.));
    }
    fn message(&mut self, s: impl Into<String>) {
        self.dialog = Some(Dialog {
            message: s.into(),
            accept: None,
            yes: false,
        });
    }
    fn ask(&mut self, s: impl Into<String>, cmd: Cmd) {
        self.dialog = Some(Dialog {
            message: s.into(),
            accept: Some(cmd),
            yes: false,
        });
    }
    fn hub(&mut self) {
        self.root_page(Page::Hub(0));
        match self.profile.stage {
            Stage::Dealer => self.open(Page::Garage(garage::Page::Lot)),
            Stage::Markers(_) => self.open(Page::Rewards),
            _ => {}
        }
    }
    fn stop(&mut self) {
        let activity = self.trial().map(|t| t.activity.clone());
        self.session = None;
        self.media.skip();
        self.waypoint = None;
        self.unsaved = false;
        match activity {
            Some(Activity::Quick(_)) => {
                self.root_page(Page::Main);
                self.open(Page::Quick);
            }
            Some(Activity::Challenge(_)) => {
                self.root_page(Page::Main);
                self.open(Page::Challenges);
            }
            _ => self.hub(),
        }
    }
    fn pause(&mut self) {
        if self.page == Page::Drive {
            if let Some(s) = &mut self.session {
                s.pause();
            }
            self.media.skip();
            self.root_page(Page::Hub(0));
        }
    }
    fn resume(&mut self) {
        if let Some(s) = &mut self.session {
            s.resume();
            self.root_page(Page::Drive);
        }
    }
    fn back(&mut self) -> Result<(), String> {
        if self.dialog.take().is_some() {
            return Ok(());
        }
        if let Some((page, i)) = self.stack.pop() {
            self.change(page, i);
            return Ok(());
        }
        match self.page {
            Page::Main => self.ask("Leave Rockport?", Cmd::Quit),
            Page::Drive => self.pause(),
            Page::Hub(_) if self.session.is_some() => self.resume(),
            Page::Hub(_) => self.ask("Return to the title screen?", Cmd::Home),
            Page::Result if self.unsaved => self.ask("Discard this unsaved result?", Cmd::Stop),
            Page::Result => self.stop(),
            Page::Loading => (),
            _ => self.root_page(Page::Main),
        }
        Ok(())
    }
    fn start(&mut self, activity: Activity, retry: bool) -> Result<(), String> {
        let t = self.profile.launch(&self.book, activity)?;
        let mut doc = t.document(&self.book, self.settings.automatic())?;
        self.settings.document(&mut doc);
        let (tx, rx) = mpsc::sync_channel(1);
        let root = self.root.clone();
        std::thread::Builder::new()
            .name("rockport-drive".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(move || {
                let _ = tx.send(project::prepare_transfer(
                    &root,
                    &doc,
                    &rockport_assets::catalog::Catalog {
                        entries: Vec::new(),
                    },
                ));
            })
            .map_err(|e| e.to_string())?;
        if !retry
            && !matches!(t.activity, Activity::Quick(_) | Activity::Bonus(..))
            && (t.event.is_some() || t.finale.is_some())
        {
            self.films.extend(rockport_media::before(
                &self.book,
                &self.profile,
                t.event.as_deref(),
            ));
        }
        self.session = None;
        self.media.skip();
        self.unsaved = false;
        self.called = false;
        self.bridge = false;
        self.waypoint = None;
        self.loading = Some(Launch {
            trial: t,
            worker: Some(rx),
            ready: None,
            stage: 0,
            streaming_since: None,
        });
        self.settings.cue(Cue::Transition);
        self.root_page(Page::Loading);
        Ok(())
    }
    fn apply_settings(&mut self, window: &Window, renderer: &mut Renderer) {
        self.apply = false;
        self.settings.apply(window, renderer);
        self.settings.controller(&mut self.pad);
        self.media.subtitles = self.settings.subtitles();
        self.media
            .set_language(self.settings.language(), self.settings.voices());
        if let Some(s) = &mut self.session {
            self.settings.session(s);
        }
        if let Some(error) = self.settings.error.take() {
            self.toast(error);
        }
    }
    fn advance_loading(&mut self, r: &mut Renderer, world: bool) -> nfsmw_render::Result<()> {
        let Some(load) = &mut self.loading else {
            return Ok(());
        };
        if let Some(worker) = &load.worker {
            let prepared = match worker.try_recv() {
                Ok(result) => result?.activate(),
                Err(mpsc::TryRecvError::Empty) => return Ok(()),
                Err(_) => return Err("Loading worker stopped".into()),
            };
            if prepared.blocked() {
                return Err(prepared
                    .diagnostics
                    .iter()
                    .map(|d| d.message.as_str())
                    .collect::<Vec<_>>()
                    .join("  ")
                    .into());
            }
            r.start_scene_upload(prepared.scene)?;
            load.worker = None;
            load.ready = Some((prepared.driver, prepared.document));
            load.stage = 1;
        }
        if load.stage == 1 {
            if !world || !r.poll_scene_upload()? {
                return Ok(());
            }
            let (mut driver, doc) = load.ready.take().unwrap();
            r.set_studio_car(driver.player_meshes())?;
            r.set_studio_suspension(driver.player_suspension_rest());
            // Scene updates can already admit the first patrol. Install the
            // trial's pursuit policy before polling any traffic or sectors.
            if let Err(e) = driver.enable_audio_with_master(&self.root, self.settings.master()) {
                self.notice = Some((e.to_string(), self.time + 5.));
            }
            let mut s = RuntimeSession::new(driver, &doc)?;
            s.attach_career(load.trial.clone())?;
            self.settings.session(&mut s);
            s.pause();
            r.set_hud(s.hud_assets())?;
            self.session = Some(s);
            load.streaming_since = Some(Instant::now());
            load.stage = 2;
        }
        let session = self.session.as_mut().ok_or("Missing prepared session")?;
        // Empty GPU queues can also mean the CPU worker is still decoding
        // the spawn road. Keep polling both sides with physics paused.
        if load.stage == 2 {
            r.scene_updates(session.scene_updates())?;
        }
        let ids = r.pump_stream_uploads()?;
        if !ids.is_empty() {
            session.sectors_ready(&ids);
            r.scene_updates(session.residency_scene_updates())?;
        }
        if r.has_pending_uploads() || !session.streaming_ready() {
            if load
                .streaming_since
                .is_some_and(|t| t.elapsed() > Duration::from_secs(180))
            {
                return Err("The starting streets could not finish loading. Check the game files and retry.".into());
            }
            return Ok(());
        }
        load.stage = 3;
        if self.media.screening() || !self.films.is_empty() {
            return Ok(());
        }
        let finale = load.trial.finale.is_some();
        self.loading = None;
        session.resume();
        self.root_page(Page::Drive);
        if finale {
            self.call(95)
        }
        if !self.focused {
            self.pause()
        }
        Ok(())
    }
    fn call(&mut self, id: u32) {
        if let Err(e) = self.media.call(id) {
            self.toast(e)
        }
    }
    fn resolve(&mut self, t: &Trial) -> Result<bool, String> {
        let report = t.report.as_ref().ok_or("Event in progress")?;
        let next = self.profile.settle(&self.book, t)?;
        let delta = next.cash as i128 - self.profile.cash as i128;
        let bounty = next.stats.bounty.saturating_sub(self.profile.stats.bounty);
        let goals = next
            .milestones
            .len()
            .saturating_sub(self.profile.milestones.len());
        let exhibition = matches!(t.activity, Activity::Bonus(..) | Activity::Quick(_));
        if !exhibition {
            self.commit(next, t.event.as_deref())?;
        }
        self.unsaved = false;
        let mut stats = vec![format!("Top speed   {} km/h", report.top_kmh)];
        if delta != 0 {
            let sign = if delta > 0 { "+" } else { "-" };
            stats.push(format!(
                "{sign}{}",
                garage::money(delta.unsigned_abs() as u64)
            ));
        }
        if bounty > 0 {
            stats.push(format!("+{bounty} bounty"));
        }
        if goals > 0 {
            stats.push(format!(
                "{goals} milestone{}",
                if goals == 1 { "" } else { "s" }
            ));
        }
        self.summary = stats.join("     /     ");
        if report.won && matches!(t.activity, Activity::Roam(_)) {
            self.toast(if goals > 0 {
                format!("Milestone complete    /    +{bounty} bounty")
            } else if !report.cameras.is_empty() {
                "Speed target reached".to_owned()
            } else {
                format!("Escaped    /    +{bounty} bounty")
            });
            return Ok(true);
        }
        if report.won && t.finale.is_some() {
            self.media
                .start_ending(self.session.as_ref().unwrap().cinematic_meshes());
            if self.media.has_epilogue() {
                self.films.push_front("storyfmv_epi138".into());
            }
        }
        Ok(false)
    }
    fn settle(&mut self) {
        let Some(t) = self.trial().cloned() else {
            return;
        };
        self.session.as_mut().unwrap().pause();
        self.root_page(Page::Result);
        match self.resolve(&t) {
            Ok(true) => {
                if let Err(e) = self
                    .session
                    .as_mut()
                    .unwrap()
                    .continue_roam(&self.book, &self.profile)
                {
                    self.message(e);
                    return;
                }
                self.root_page(Page::Drive);
                if self.films.is_empty() {
                    self.resume();
                }
            }
            Ok(false) => self.settings.cue(Cue::Transition),
            Err(e) => {
                self.unsaved = true;
                self.summary = format!("Could not save   /   {e}");
            }
        }
    }
    fn drive(
        &mut self,
        r: &mut Renderer,
        dt: f64,
        input: nfsmw_render::DrivingInput,
    ) -> nfsmw_render::Result<()> {
        let Some(s) = &mut self.session else {
            return Ok(());
        };
        s.resume();
        let ticks = s.advance(dt, input);
        r.scene_updates(s.scene_updates())?;
        let ids = r.pump_stream_uploads()?;
        if !ids.is_empty() {
            s.sectors_ready(&ids);
            r.scene_updates(s.residency_scene_updates())?;
        }
        s.present(ticks);
        if let Some(mut f) = s.frame() {
            self.settings.frame(&mut f);
            r.driving_frame(&f)?;
        }
        let Some(t) = s.career() else { return Ok(()) };
        self.pad.rumble(t.speed as f32, input.handbrake);
        let call = if !self.called && t.called {
            self.called = true;
            Some(if t.kill.is_some() { 14 } else { 10 })
        } else if !self.bridge && t.bridge_open {
            self.bridge = true;
            Some(96)
        } else {
            None
        };
        let done = t.report.is_some();
        if self
            .waypoint
            .as_ref()
            .is_some_and(|(_, p)| p.distance(t.position) < 22.)
        {
            self.waypoint = None;
            s.set_waypoint(None)?;
            self.toast("Destination reached");
        }
        if let Some(id) = call {
            self.call(id);
        }
        if done {
            self.settle();
        }
        Ok(())
    }
    fn preview(&self, row: Option<&Row>) -> Preview {
        row.and_then(|r| r.preview.clone()).unwrap_or_else(|| {
            self.loading
                .as_ref()
                .map(|l| &l.trial)
                .or_else(|| self.trial())
                .map(|t| Preview::ride(&t.ride))
                .unwrap_or_else(|| Preview::player(self.slot.as_ref().map(|_| &self.profile)))
        })
    }
    fn shot(&self, row: Option<&Row>) -> Showroom {
        if self.page.browsing_cars() {
            return Showroom::Inspect(self.showroom_angle);
        }
        match self.page {
            Page::Main => Showroom::Main,
            Page::Loading => Showroom::Loading,
            Page::Hub(t) => [
                Showroom::Play,
                Showroom::Garage,
                Showroom::Blacklist,
                Showroom::Progression,
            ][t](self.focus),
            Page::Result => Showroom::Main,
            _ => row.and_then(|r| r.shot).unwrap_or(Showroom::Settings),
        }
    }
}
#[cfg(feature = "standalone")]
mod install;
fn main() -> nfsmw_render::Result<()> {
    #[cfg(feature = "standalone")]
    if install::prepare()? {
        return Ok(());
    }
    // Explorer starts the EXE in its build directory. Use the same project,
    // environment pack and profile folder as the launcher from the checkout.
    #[cfg(not(feature = "standalone"))]
    if let Ok(exe) = std::env::current_exe() {
        if let Some(base) = exe.parent().and_then(Path::parent).and_then(Path::parent) {
            if base.join("crates/rockport-game/Cargo.toml").is_file()
                && std::env::current_dir().ok().as_deref() == exe.parent()
            {
                std::env::set_current_dir(base)?;
            }
        }
    }
    let result = host::run();
    if let Err(e) = &result {
        let _ = std::fs::write("rockport-game.log", e.to_string());
    }
    result
}
mod controls;
#[cfg(test)]
mod tests;
