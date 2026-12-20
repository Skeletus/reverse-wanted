//! A career runs in transient Play documents. Editor projects, recovery
//! snapshots, the laboratory and player slots never share progression.
use super::{
    career_media::{self, portraits::Portraits, Media},
    App, Drive, RuntimeSession,
};
use egui::{Color32, RichText, Ui};
use rockport_document::Document;
use rockport_runtime::{career::*, pursuit_career::Status, pursuit_director::Phase};
use std::{collections::VecDeque, path::PathBuf};

const GOLD: Color32 = Color32::from_rgb(255, 198, 78);
const GREEN: Color32 = Color32::from_rgb(114, 222, 173);
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Career,
    Map,
    Garage,
    Dealer,
    Inbox,
    Challenges,
    Testing,
    Profiles,
}

pub(super) struct CareerUi {
    portraits: Portraits,
    pub(super) return_to_menu: bool,
    save_failed: bool,
    code: String,
    book: Book,
    media: Media,
    page: Page,
    dir: PathBuf,
    slots: Vec<String>,
    name: String,
    profile: Option<Profile>,
    slot: Option<Slot>,
    automatic: bool,
    error: String,
    note: String,
    films: VecDeque<String>,
    pending: Option<Trial>,
    requested: bool,
    completed: bool,
    resume_roam: bool,
    called: bool,
    bridge: bool,
}
enum Request {
    Create,
    Load(String),
    Lab(Stage, u8),
    Apply(Action),
    Drive(Activity),
    Next,
    Result(bool),
    Arrest,
    Check,
    SimulateAll,
    UnlockChallenge(u8),
    TestStory(Stage, u8),
}
impl App {
    pub(super) fn open_career(&mut self, lab: bool) -> Result<(), String> {
        let book = Book::load(&self.root)?;
        let dir = std::env::var_os("ROCKPORT_PROFILE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(".rockport/profiles"));
        let slots = Slot::names(&dir)?;
        let profile = lab.then(|| Profile::new(&book, "Testing".into(), 1));
        self.career = Some(CareerUi {
            book,
            media: Media::load(&self.root, self.audio_settings.master.clone()),
            portraits: Portraits::new(&self.root),
            code: String::new(),
            return_to_menu: false,
            save_failed: false,
            dir,
            slots,
            profile,
            slot: None,
            automatic: true,
            page: if lab { Page::Testing } else { Page::Profiles },
            name: String::new(),
            error: String::new(),
            note: String::new(),
            films: VecDeque::new(),
            pending: None,
            requested: false,
            completed: false,
            resume_roam: false,
            called: false,
            bridge: false,
        });
        Ok(())
    }
}

impl CareerUi {
    pub fn ending(&self) -> bool {
        self.media.ending.is_some()
    }
    pub fn present_ending(&self, frame: &mut nfsmw_render::DrivingFrame) {
        if let Some(ending) = &self.media.ending {
            ending.present(frame);
        }
    }
    pub fn smoke_trial(&mut self) -> Result<(), String> {
        self.dispatch(Request::Lab(Stage::Open, 15))?;
        self.page = Page::Career;
        let id = self.book.data.ranks[0].races[0].clone();
        self.pending = Some(
            self.profile
                .as_ref()
                .unwrap()
                .launch(&self.book, Activity::Race(id))?,
        );
        Ok(())
    }
    pub fn cancel(&mut self) {
        self.pending = None;
        self.requested = false;
    }
    pub fn fail(&mut self, error: String) {
        self.cancel();
        self.error = error;
    }
    pub fn document(&self) -> Result<Document, String> {
        self.pending
            .as_ref()
            .ok_or("Choose a career activity")?
            .document(&self.book, self.automatic)
    }
    pub fn start(&mut self, session: &mut RuntimeSession<Drive>) -> Result<(), String> {
        let t = self.pending.take().ok_or("No career activity selected")?;
        self.called = false;
        self.bridge = false;
        self.completed = false;
        self.resume_roam = false;
        self.save_failed = false;
        self.error.clear();
        self.note.clear();
        let finale = t.finale.is_some();
        session.attach_career(t)?;
        if finale {
            self.call(95);
        }
        Ok(())
    }
    fn call(&mut self, id: u32) {
        if let Err(e) = self.media.call(id) {
            self.error = e;
        }
    }
    pub fn screen(&mut self, ctx: &egui::Context) -> bool {
        if self.media.overlay(ctx) {
            return true;
        }
        if let Some(id) = self.films.pop_front() {
            if let Err(e) = self.media.play(&id) {
                self.error = e;
            }
            ctx.request_repaint();
            return true;
        }
        false
    }
    fn commit(&mut self, next: Profile, event: Option<&str>) -> Result<(), String> {
        if let Some(slot) = &mut self.slot {
            slot.save(&self.book, &next)?;
        }
        if let Some(old) = &self.profile {
            let delta = i128::from(next.cash) - i128::from(old.cash);
            let bounty = next.stats.bounty.saturating_sub(old.stats.bounty);
            if self.slot.is_some() {
                self.media.notify(&self.book, old, &next);
                self.films
                    .extend(career_media::after(&self.book, old, &next, event));
            }
            if delta != 0 || bounty > 0 {
                self.note = format!("Cash {delta:+}     Bounty +{bounty}");
            }
            if old.stage == Stage::Dealer || old.rank != next.rank {
                self.page = Page::Career;
            }
        }
        self.profile = Some(next);
        Ok(())
    }
    fn dispatch(&mut self, req: Request) -> Result<(), String> {
        self.error.clear();
        self.note.clear();
        match req {
            Request::Create => {
                let name = self.name.trim().to_owned();
                let mut slot = Slot::new(&self.dir, &name)?;
                let p = Profile::new(&self.book, name, uuid::Uuid::new_v4().as_u128() as u64);
                slot.save(&self.book, &p)?;
                self.profile = Some(p);
                self.slot = Some(slot);
                self.slots = Slot::names(&self.dir)?;
                self.page = Page::Career;
                self.dispatch(Request::Drive(Activity::Story))?;
            }
            Request::Load(name) => {
                let mut slot = Slot::new(&self.dir, &name)?;
                self.profile = Some(slot.load(&self.book)?);
                self.slot = Some(slot);
                self.page = Page::Career;
                self.note = "Profile loaded".into();
            }
            Request::Lab(stage, rank) => {
                self.profile = Some(Profile::fixture(&self.book, stage, rank)?);
                self.slot = None;
                self.page = Page::Testing;
            }
            Request::Apply(a) => {
                let p = self.profile.as_ref().ok_or("Select a profile")?;
                let next = p.act(&self.book, a)?;
                if let Stage::Markers(picks) = &next.stage {
                    if let Some(&i) = picks.last() {
                        self.note =
                            format!("Claimed {:?}", self.book.rank(p.rank).unwrap().rewards[i]);
                    }
                }
                self.commit(next, None)?;
            }
            Request::Drive(a) => {
                let p = self.profile.as_ref().ok_or("Select a profile")?;
                let t = p.launch(&self.book, a)?;
                if t.event.is_some() || t.finale.is_some() {
                    self.films
                        .extend(career_media::before(&self.book, p, t.event.as_deref()));
                }
                self.pending = Some(t);
                self.requested = true;
            }
            _ if self.slot.is_some() => {
                return Err("Switch to an isolated test profile first".into())
            }
            op => {
                let p = self.profile.as_ref().ok_or("Choose a chapter")?;
                match op {
                    Request::TestStory(stage, rank) => {
                        let mut test = Profile::fixture(&self.book, stage, rank)?;
                        if test.stage == Stage::Open {
                            let r = self.book.rank(rank).ok_or("Unknown rival")?;
                            while !test.ready(r) {
                                test = test.simulate_next(&self.book)?;
                            }
                        }
                        self.profile = Some(test);
                        self.page = Page::Career;
                        self.dispatch(Request::Drive(Activity::Story))?;
                    }
                    Request::Next => self.profile = Some(p.simulate_next(&self.book)?),
                    Request::SimulateAll => {
                        let mut current = Profile::new(&self.book, "Testing".into(), 1);
                        let mut count = 0;
                        while current.stage != Stage::Complete && count < 512 {
                            current = current.simulate_next(&self.book)?;
                            count += 1;
                        }
                        if current.stage != Stage::Complete {
                            return Err("Simulation stalled".into());
                        }
                        self.note = format!(
                            "{count} transitions to credits · {} events",
                            current.won.len()
                        );
                        self.profile = Some(current);
                    }
                    Request::Arrest => {
                        let stats = Status {
                            summary: Some(Phase::Busted),
                            fine: 500,
                            peak_heat: 2,
                            ..Default::default()
                        };
                        self.profile = Some(p.simulate(
                            &self.book,
                            Activity::Roam(None),
                            false,
                            Some(stats),
                        )?);
                    }
                    Request::Result(won) => {
                        self.profile = Some(p.simulate(&self.book, Activity::Story, won, None)?);
                    }
                    Request::Check => {
                        let tmp = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
                        let mut slot = Slot::new(&tmp, "Testing")?;
                        slot.save(&self.book, p)?;
                        let ok = slot.load(&self.book)? == *p;
                        std::fs::remove_dir_all(tmp).map_err(|e| e.to_string())?;
                        if !ok {
                            return Err("Save/load mismatch".into());
                        }
                        self.note = "Profile round trip passed".into();
                    }
                    Request::UnlockChallenge(n) => {
                        let mut test = p.clone();
                        if let Some(ChallengeAccess::Code(key)) =
                            self.book.challenge(n).map(|c| &c.access)
                        {
                            test = test.act(&self.book, Action::Unlock(key.clone()))?;
                        } else {
                            for c in &self.book.data.challenges {
                                if test.unlocked(&self.book, n) {
                                    break;
                                }
                                if test.unlocked(&self.book, c.number) {
                                    test = test.simulate(
                                        &self.book,
                                        Activity::Challenge(c.number),
                                        true,
                                        None,
                                    )?;
                                }
                            }
                        }
                        self.profile = Some(test);
                        self.dispatch(Request::Drive(Activity::Challenge(n)))?;
                    }
                    _ => unreachable!(),
                }
            }
        }
        Ok(())
    }
    fn live(&mut self, ctx: &egui::Context, s: &mut RuntimeSession<Drive>) {
        if std::mem::take(&mut self.resume_roam) {
            // The media overlay owns the input and screen until it closes.
            s.resume();
        }
        let Some(t) = s.career() else { return };
        if t.called && !self.called {
            self.called = true;
            self.call(if t.kill.is_some() { 14 } else { 10 });
        }
        if t.bridge_open && !self.bridge {
            self.bridge = true;
            self.call(96);
        }
        if let Some(result) = &t.report {
            if !self.completed {
                let r = self
                    .profile
                    .as_ref()
                    .ok_or_else(|| "No profile".to_string())
                    .and_then(|p| p.settle(&self.book, t))
                    .and_then(|next| self.commit(next, t.event.as_deref()));
                self.completed = true;
                self.save_failed = r.is_err();
                if r.is_ok() && result.won && matches!(t.activity, Activity::Roam(_)) {
                    match s.continue_roam(&self.book, self.profile.as_ref().unwrap()) {
                        Ok(()) => {
                            self.completed = false;
                            if self.films.is_empty() {
                                s.resume();
                            } else {
                                s.pause();
                                self.resume_roam = true;
                            }
                        }
                        Err(e) => self.error = e,
                    }
                    return;
                }
                if r.is_ok() && result.won && t.finale.is_some() {
                    self.media.start_ending(s.cinematic_meshes());
                    if self.slot.is_none() {
                        self.films.push_back("credits".into());
                    }
                    if self.media.has_epilogue() {
                        self.films.push_front("storyfmv_epi138".into());
                    }
                }
                if let Err(e) = r {
                    self.error = format!("Result not saved. {e}");
                }
            }
            // Pause before presenting the result. A queued scene owns the next frame.
            if self.ending() || !self.films.is_empty() {
                s.pause();
                return;
            }
            egui::Window::new("Event result")
                .anchor(egui::Align2::CENTER_CENTER, [0., 0.])
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.heading(result.reason);
                    ui.label(format!("Top speed  {} km/h", result.top_kmh));
                    if let Some(p) = &self.profile {
                        ui.label(format!("Cash  ${}     Bounty  {}", p.cash, p.stats.bounty));
                    }
                    ui.colored_label(GREEN, &self.note);
                    ui.colored_label(Color32::LIGHT_RED, &self.error);
                    ui.horizontal(|ui| {
                        if self.save_failed {
                            if ui.button("Retry save").clicked() {
                                self.completed = false;
                                self.error.clear();
                            }
                        } else if let Some(p) = &self.profile {
                            let next_story = result.won
                                && t.activity == Activity::Story
                                && matches!(
                                    p.stage,
                                    Stage::Intro(_) | Stage::Showdown(_) | Stage::Escape
                                );
                            if (next_story || !result.won)
                                && p.launch(&self.book, t.activity.clone()).is_ok()
                                && ui
                                    .button(if next_story {
                                        "Continue story"
                                    } else {
                                        "Retry event"
                                    })
                                    .clicked()
                            {
                                match self.dispatch(Request::Drive(t.activity.clone())) {
                                    Ok(()) => self.return_to_menu = true,
                                    Err(e) => self.fail(e),
                                }
                            }
                        }
                        if ui
                            .button(if self.save_failed {
                                "Discard unsaved result"
                            } else {
                                "Return to career"
                            })
                            .clicked()
                        {
                            self.return_to_menu = true;
                        }
                    });
                });
            s.pause();
        } else if t.event.is_none() {
            egui::TopBottomPanel::top("career_target").show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if let Some(o) = &t.goal {
                        ui.strong(goal(o));
                        if let Some(g) = o.camera {
                            direction(ui, t, g);
                        }
                    } else if let Some(f) = &t.finale {
                        if t.bridge_open {
                            ui.colored_label(GOLD, "Bridge open");
                            direction(ui, t, f.win);
                        } else {
                            ui.strong(format!(
                                "Survive the pursuit   {} s",
                                300u32.saturating_sub(t.status.seconds)
                            ));
                        }
                    } else {
                        ui.strong("Free roam");
                        if let Some(site) = t.at_site() {
                            let (label, page) = match site.kind {
                                SiteKind::Safehouse => ("Enter safe house", Page::Map),
                                SiteKind::Dealer => ("Visit dealership", Page::Dealer),
                                SiteKind::Shop => ("Enter shop", Page::Garage),
                            };
                            if ui.button(label).clicked() {
                                self.page = page;
                                self.return_to_menu = true;
                            }
                        }
                    }
                    if t.force && !t.status.active {
                        ui.label("Waiting for patrol");
                    }
                    if t.status.active {
                        ui.label(format!(
                            "{} s  ·  {} police vehicles damaged  ·  {} bounty",
                            t.status.seconds, t.status.damaged, t.status.bounty
                        ));
                    }
                    if matches!(t.activity, Activity::Roam(_)) && !t.status.active {
                        ui.colored_label(GREEN, &self.note);
                    }
                    ui.colored_label(Color32::LIGHT_RED, &self.error);
                });
            });
        }
    }
    pub fn panel(
        &mut self,
        ctx: &egui::Context,
        playing: bool,
        session: Option<&mut RuntimeSession<Drive>>,
    ) -> bool {
        if let Some(s) = session {
            self.live(ctx, s);
            return false;
        }
        if playing {
            return false;
        }
        if std::mem::take(&mut self.requested) {
            return true;
        }
        let mut request = None;
        egui::SidePanel::left("career")
            .default_width(440.)
            .min_width(320.)
            .resizable(true)
            .show(ctx, |ui| {
                ui.add_space(10.);
                let lab = self.slot.is_none() && self.profile.is_some();
                ui.colored_label(
                    GOLD,
                    RichText::new(if lab {
                        "CAREER TESTING GROUNDS"
                    } else {
                        "CAREER"
                    })
                    .strong()
                    .size(17.),
                );
                if let Some(p) = &self.profile {
                    ui.heading(format!("{}   /   ${}", p.name, p.cash));
                    ui.label(format!(
                        "Bounty  {}    •    {}    •    {} wins",
                        p.stats.bounty,
                        p.current().map_or("Choose a car", |c| c.model.as_str()),
                        p.stats.wins
                    ));
                    if lab {
                        ui.colored_label(GREEN, "Isolated session   ·   No player saves");
                    }
                    ui.horizontal_wrapped(|ui| {
                        for (tab, label) in [
                            (Page::Career, "Story"),
                            (Page::Map, "Safe house"),
                            (Page::Garage, "Garage"),
                            (Page::Inbox, "Inbox"),
                            (Page::Challenges, "Challenges"),
                            (Page::Testing, "Testing"),
                            (Page::Profiles, "Profiles"),
                        ] {
                            ui.selectable_value(&mut self.page, tab, label);
                        }
                    });
                    ui.checkbox(&mut self.automatic, "Automatic transmission except drag");
                }
                if !self.error.is_empty() {
                    ui.colored_label(Color32::LIGHT_RED, &self.error);
                }
                if !self.note.is_empty() {
                    ui.colored_label(GREEN, &self.note);
                }
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_source(self.page as u8)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let Some(p) = self
                            .profile
                            .as_ref()
                            .filter(|_| self.page != Page::Profiles)
                        else {
                            ui.heading("Driver profiles");
                            for name in &self.slots {
                                if ui.button(format!("Continue   /   {name}")).clicked() {
                                    request = Some(Request::Load(name.clone()));
                                }
                            }
                            ui.add_space(14.);
                            ui.label("New profile");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.name)
                                    .hint_text("Driver name")
                                    .char_limit(24),
                            );
                            if ui.button("Start career").clicked() {
                                request = Some(Request::Create);
                            }
                            ui.small("Progress saves after each result, purchase and selection.");
                            ui.separator();
                            if ui.button("Career Testing Grounds").clicked() {
                                request = Some(Request::Lab(Stage::Intro(0), 15));
                            }
                            return;
                        };
                        let b = &self.book;
                        match self.page {
                            Page::Career => story(ui, b, p, &mut self.portraits, &mut request),
                            Page::Map => map(ui, b, p, &mut request),
                            Page::Garage => garage(ui, b, p, &mut request),
                            Page::Dealer => {
                                ui.heading("Dealership");
                                dealer(ui, b, p, &mut request);
                            }
                            Page::Challenges => {
                                challenges(ui, b, p, lab, &mut self.code, &mut request)
                            }
                            Page::Testing => testing(ui, b, p, lab, &mut self.media, &mut request),
                            Page::Inbox => {
                                if let Some(id) = self.media.inbox(
                                    ui,
                                    &career_media::delivered(b, p, false),
                                    &p.read_messages,
                                ) {
                                    request = Some(Request::Apply(Action::Read(id)));
                                }
                            }
                            Page::Profiles => {}
                        }
                    });
            });
        if let Some(req) = request {
            if let Err(e) = self.dispatch(req) {
                self.fail(e);
            }
        }
        false
    }
}

fn direction(ui: &mut Ui, t: &Trial, g: nfsmw_formats::event_barriers::races::Gate) {
    let v = point(g) - t.position;
    let heading = v.x.atan2(-v.z).to_degrees().rem_euclid(360.);
    ui.label(format!("{:.0} m    bearing {:.0}°", v.length(), heading));
}
fn goal(o: &Objective) -> String {
    let kind = match o.kind {
        ObjectiveKind::Speed => return format!("Speed camera   {} km/h", o.target),
        ObjectiveKind::CopsDamaged => "Damage police vehicles",
        ObjectiveKind::Bounty => "Pursuit bounty",
        ObjectiveKind::CostToState => "Cost to state",
        ObjectiveKind::Infractions => "Infractions",
        ObjectiveKind::Spikes => "Evade spikes",
        ObjectiveKind::Roadblocks => "Evade roadblocks",
        ObjectiveKind::Duration => return format!("Stay in pursuit for {} s", o.target),
        ObjectiveKind::EvasionTime => return format!("Escape in under {} s", o.target),
    };
    format!("{kind}   {}", o.target)
}
mod panels;
use panels::*;
