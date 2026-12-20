use super::*;
use garage::Page as Bay;
use nfsmw_render::Showroom;
pub const TABS: &[&str] = &["Play", "Garage", "Blacklist", "Progression"];
pub const KEYS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_";

#[derive(Clone, Debug, PartialEq)]
pub enum Page {
    Main,
    Profiles(bool),
    Name(bool),
    Code,
    Hub(usize),
    Settings(usize),
    Garage(Bay),
    Rivals,
    Rival(u8),
    Rewards,
    Events,
    Goals,
    Challenges,
    Quick,
    Map,
    Inbox,
    Letter(u32),
    Stats(bool),
    Cars,
    Won,
    Loading,
    Drive,
    Result,
}
#[derive(Clone, Debug)]
pub enum Cmd {
    Open(Page),
    Back,
    Accept,
    Quit,
    Home,
    Stop,
    Resume,
    Pick(String, bool),
    Create(bool),
    Letter(char),
    Erase,
    Unlock,
    Run(Activity),
    Action(Action),
    Marker(usize),
    Edit,
    SkipSong,
    Next,
    Again,
    Save,
    Read(u32),
    Call(u32),
    Credits,
    Inspect(String),
    Waypoint,
    Filter(usize),
    Move(usize),
    Tab(usize),
    Choose(usize),
    Adjust(i32),
}
#[derive(Clone)]
pub struct Row {
    pub title: String,
    pub value: String,
    pub help: String,
    pub cmd: Cmd,
    pub enabled: bool,
    pub confirm: Option<String>,
    pub preview: Option<garage::Preview>,
    pub shot: Option<Showroom>,
    pub slider: Option<f32>,
}
impl Row {
    fn new(title: impl Into<String>, value: impl Into<String>, cmd: Cmd) -> Self {
        Self {
            title: title.into(),
            value: value.into(),
            help: String::new(),
            cmd,
            enabled: true,
            confirm: None,
            preview: None,
            shot: None,
            slider: None,
        }
    }
    fn help(mut self, s: impl Into<String>) -> Self {
        self.help = s.into();
        self
    }
    fn ask(mut self, s: impl Into<String>) -> Self {
        self.confirm = Some(s.into());
        self
    }
    fn allow(mut self, ok: bool) -> Self {
        self.enabled = ok;
        self
    }
    fn car(mut self, preview: garage::Preview) -> Self {
        self.preview = Some(preview);
        self
    }
    fn info(title: &str, n: impl ToString, help: &str) -> Self {
        Self::new(
            title,
            n.to_string(),
            Cmd::Inspect(format!("{title}    {}\n{help}", n.to_string())),
        )
        .help(help)
    }
}
pub fn goal(o: &Objective) -> String {
    use ObjectiveKind::*;
    let n = o.target;
    match o.kind {
        Speed => format!("Camera   {n} km/h"),
        EvasionTime => format!("Escape in under {n}s"),
        Duration => format!("Survive {n}s"),
        CostToState => format!("Cost to state   ${n}"),
        Bounty => format!("{n} bounty"),
        CopsDamaged => format!("Damage {n} police cars"),
        Infractions => format!("{n} infractions"),
        Roadblocks => format!("Pass {n} roadblocks"),
        Spikes => format!("Dodge {n} spike strips"),
    }
}
pub fn prize(r: &Reward) -> String {
    match r {
        Reward::PinkSlip => "Pink slip".into(),
        Reward::Cash(n) => format!("${n}"),
        Reward::Release => "Impound release".into(),
        Reward::AddStrike => "Extra strike".into(),
        Reward::JailFree => "Get out of jail free".into(),
        Reward::Part(s) => s.replace('_', " "),
    }
}
pub fn chapter(p: &Profile) -> String {
    match &p.stage {
        Stage::Intro(i) => format!("Prologue   /   {:02}", i + 1),
        Stage::Dealer => "Choose your first car".into(),
        Stage::Open => format!("Blacklist  #{}", p.rank),
        Stage::Showdown(n) => format!("Showdown   /   {:02}", n + 1),
        Stage::Markers(k) => format!("Choose {} more", 2 - k.len()),
        Stage::Escape => "Final pursuit".into(),
        Stage::Complete => "Career complete".into(),
        Stage::Failed => "Impounded".into(),
    }
}
impl Page {
    pub fn browsing_cars(&self) -> bool {
        matches!(self, Self::Garage(Bay::Cars | Bay::Manage(_) | Bay::Lot))
    }
    pub fn title(&self) -> String {
        use Page::*;
        match self {
            Profiles(_) => "Select profile",
            Name(_) => "New profile",
            Code => "Event code",
            Garage(g) => return g.title(),
            Rivals => "Blacklist",
            Rival(_) => "Rival profile",
            Rewards => "Reward markers",
            Events => "Available races",
            Goals => "Milestones",
            Quick => "Quick race",
            Challenges => "Challenge series",
            Map => "World map",
            Inbox => "Inbox",
            Letter(_) => "Message",
            Stats(false) => "Career records",
            Stats(true) => "Pursuit records",
            Cars => "Unlocked cars",
            Won => "Completed events",
            Result => "Event result",
            _ => "",
        }
        .into()
    }
    pub fn cols(&self) -> usize {
        match self {
            Self::Hub(_) => 2,
            Self::Main => 4,
            Self::Name(_) | Self::Code => 10,
            _ => 1,
        }
    }
}
impl Game {
    pub fn free(&self) -> bool {
        matches!(self.profile.stage, Stage::Open | Stage::Complete)
    }
    pub fn roam(&self) -> bool {
        self.trial()
            .is_some_and(|t| matches!(t.activity, Activity::Roam(_)))
    }
    fn at_rest(&self) -> bool {
        self.trial().is_none_or(|t| self.roam() && !t.status.active)
    }
    pub fn rows(&self) -> Vec<Row> {
        use Cmd::{Open, Run};
        use Page::*;
        let b = &self.book;
        let p = &self.profile;
        let rank = b.rank(p.rank);
        let free = self.free() && self.at_rest();
        let story = || match p.stage {
            Stage::Dealer => Row::new("Car lot", "Buy your first car", Open(Garage(Bay::Lot))),
            Stage::Failed => Row::new("Impound", "Review your cars", Open(Garage(Bay::Cars))),
            Stage::Markers(_) => Row::new("Claim rewards", chapter(p), Open(Rewards)),
            Stage::Open | Stage::Complete => {
                Row::new("Free roam", "Drive in Rockport", Run(Activity::Roam(None)))
            }
            _ => Row::new("Continue story", chapter(p), Run(Activity::Story)),
        };
        let challenge = |r: &Rank| {
            let ok = p.rank == r.rank
                && self.at_rest()
                && ((self.free() && p.ready(r)) || matches!(p.stage, Stage::Showdown(_)));
            Row::new(
                "Challenge rival",
                format!("{}   /   {} races", r.name, r.showdown.len()),
                Run(Activity::Story),
            )
            .allow(ok)
            .help(if ok {
                "Enter the next showdown race."
            } else {
                "Complete the active rival’s requirements and finish your current drive."
            })
        };
        let requirements = |r: &Rank| {
            let (w, m) = p.counts(r);
            format!(
                "{w}/{} wins    {m}/{} milestones    {}/{} bounty",
                r.wins, r.milestones, p.stats.bounty, r.bounty
            )
        };
        let stats = &p.stats;
        match &self.page {
            Main => vec![
                Row::new(
                    "Continue career",
                    if self.slot.is_some() {
                        format!("{}   /   {}", p.name, chapter(p))
                    } else {
                        "Select profile".into()
                    },
                    Open(Profiles(false)),
                )
                .allow(!self.names.is_empty()),
                Row::new("New career", "Start a new profile", Open(Name(false))),
                Row::new(
                    "Challenge series",
                    format!("{} / {} cleared", p.challenges.len(), b.data.challenges.len()),
                    Open(if self.slot.is_some() {
                        Challenges
                    } else if self.names.is_empty() {
                        Name(true)
                    } else {
                        Profiles(true)
                    }),
                ),
                Row::new("Quick race", "Single event", Open(Quick)),
                Row::new("Settings", "", Open(Settings(0))),
                Row::new("Credits", "", Cmd::Credits),
                Row::new("Exit game", "", Cmd::Quit).ask("Leave Rockport?"),
            ],
            Profiles(series) => self
                .names
                .iter()
                .map(|n| {
                    Row::new(
                        n,
                        if p.name.eq_ignore_ascii_case(n) { "Active" } else { "" },
                        Cmd::Pick(n.clone(), *series),
                    )
                })
                .chain(std::iter::once(Row::new("New profile", "+", Open(Name(*series)))))
                .collect(),
            Name(_) | Code => {
                let mut rows = KEYS
                    .chars()
                    .map(|c| Row::new(c.to_string(), "", Cmd::Letter(c)))
                    .collect::<Vec<_>>();
                rows.push(Row::new("DEL", "", Cmd::Erase));
                rows.push(
                    Row::new(
                        "OK",
                        "",
                        if let Name(series) = self.page {
                            Cmd::Create(series)
                        } else {
                            Cmd::Unlock
                        },
                    )
                    .allow(!self.text.is_empty()),
                );
                rows
            }
            Hub(0) => {
                let active = self.trial();
                let mut rows = vec![
                    if active.is_some() {
                        Row::new("Resume", "Return to the road", Cmd::Resume)
                    } else {
                        story()
                    },
                    Row::new("World map", "Find events, shops and safe houses", Open(Map))
                        .allow(self.map.is_some()),
                    Row::new(
                        "Available races",
                        if free {
                            "Select an event".to_string()
                        } else {
                            chapter(p)
                        },
                        Open(Events),
                    )
                    .allow(free),
                    if let Some(t) = active {
                        if self.roam() {
                            Row::new("Return to safe house", "End free roam", Cmd::Stop)
                                .ask("End this drive and return to the safe house?")
                                .allow(!t.status.active)
                        } else {
                            Row::new("Restart event", "Return to the start", Cmd::Again)
                                .ask("Restart this attempt?")
                        }
                    } else {
                        Row::new("Inbox", format!("{} messages", self.messages().len()), Open(Inbox))
                    },
                ];
                rows.push(Row::new("Settings", "", Open(Settings(0))));
                rows.push(if active.is_some() && !self.roam() {
                    Row::new("Leave event", "", Cmd::Stop).ask("Abandon the current attempt?")
                } else {
                    Row::new("Main menu", "", Cmd::Home)
                        .ask("Return to the title screen? Completed events and purchases are saved.")
                });
                rows
            }
            Hub(1) => vec![
                Row::new("My cars", format!("{} owned", p.cars.len()), Open(Garage(Bay::Cars)))
                    .allow(!p.cars.is_empty() && self.at_rest()),
                Row::new("Customization", "Paint, wheels and body", Open(Garage(Bay::Custom))).allow(free),
                Row::new("Performance", "Upgrades and tuning", Open(Garage(Bay::Performance))).allow(free),
                Row::new("Car lot", "Browse the showroom", Open(Garage(Bay::Lot)))
                    .allow(free || (p.stage == Stage::Dealer && self.at_rest())),
            ],
            Hub(2) => {
                let mut v = vec![
                    Row::new(
                        rank.map_or("Hall of fame", |r| r.name.as_str()),
                        rank.map_or("All rivals defeated".into(), requirements),
                        Open(rank.map_or(Rivals, |r| Rival(r.rank))),
                    ),
                    Row::new("Blacklist", "All 15 rivals", Open(Rivals)),
                    Row::new("Milestones", format!("{} bounty", stats.bounty), Open(Goals)).allow(free),
                ];
                v.push(if matches!(p.stage, Stage::Markers(_)) {
                    story().allow(self.at_rest())
                } else if let Some(r) = rank {
                    challenge(r)
                } else {
                    Row::new("Career records", "", Open(Stats(false)))
                });
                v
            }
            Hub(_) => vec![
                Row::new(
                    "Career statistics",
                    format!("{} wins   /   {} losses", stats.wins, stats.losses),
                    Open(Stats(false)),
                ),
                Row::new("Completed events", format!("{} victories", p.won.len()), Open(Won)),
                Row::new("Unlocked vehicles", "Garage and bonus cars", Open(Cars)),
                Row::new(
                    "Pursuit records",
                    format!("{} escapes", stats.escapes),
                    Open(Stats(true)),
                ),
                Row::new(
                    "Challenge series",
                    format!("{} / {}", p.challenges.len(), b.data.challenges.len()),
                    Open(Challenges),
                )
                .allow(self.at_rest()),
                Row::new("Inbox", "", Open(Inbox)),
            ],
            Settings(tab) => self
                .settings
                .rows(*tab)
                .into_iter()
                .map(|r| {
                    let mut row = Row::new(r.label, r.value, Cmd::Edit).help(r.help);
                    row.slider = r.slider;
                    row
                })
                .collect(),
            Garage(page) => garage::rows(page, b, p)
                .into_iter()
                .map(|mut r| {
                    if matches!(r.target, Some(Bay::Packages("nitrous"))) {
                        let button = if self.gamepad { "B".into() } else { self.settings.nitrous_key() };
                        r.help = format!("Hold {button} on the throttle to boost. Drive above 80 km/h to refill.");
                    }
                    let cmd = if *page == Bay::Tuning && r.enabled {
                        Cmd::Edit
                    } else if let Some(to) = r.target {
                        Open(Garage(to))
                    } else if let Some(a) = r.action {
                        Cmd::Action(a)
                    } else {
                        Cmd::Inspect(r.help.clone())
                    };
                    let mut row = Row::new(r.label, r.value, cmd)
                        .help(r.help)
                        .allow(r.enabled)
                        .car(r.preview);
                    row.slider = r.slider;
                    row.shot = Some(match r.focus {
                        garage::Focus::Car if matches!(page,Bay::Parts(part) if part=="paint") => Showroom::Paint,
                        garage::Focus::Rear if matches!(page,Bay::Parts(part) if part=="spoiler") => {
                            Showroom::Spoiler
                        }
                        garage::Focus::Car => Showroom::Settings,
                        garage::Focus::Front => Showroom::Front,
                        garage::Focus::Rear => Showroom::Rear,
                        garage::Focus::Roof => Showroom::Hood,
                        garage::Focus::Wheel => Showroom::Wheel,
                        garage::Focus::Side => Showroom::Side,
                    });
                    if !r.confirm.is_empty() {
                        row = row.ask(r.confirm)
                    }
                    row
                })
                .collect(),
            Rivals => b
                .data
                .ranks
                .iter()
                .map(|r| {
                    Row::new(
                        format!("#{:02}    {}", r.rank, r.name),
                        if r.rank > p.rank {
                            "Defeated"
                        } else if r.rank == p.rank {
                            "Current"
                        } else {
                            "Locked"
                        },
                        Open(Rival(r.rank)),
                    )
                    .help(format!(
                        "{}   /   {}\n{}",
                        r.full_name,
                        garage::display_name(&r.model),
                        r.strength
                    ))
                    .car(garage::Preview::preset(&r.model, &r.preset))
                })
                .collect(),
            Rival(n) => {
                let Some(r) = b.rank(*n) else { return vec![] };
                let mut v = vec![
                    challenge(r),
                    Row::new("Race wins", format!("{}/{}", p.counts(r).0, r.wins), Open(Events))
                        .allow(free && p.rank == *n),
                    Row::new("Milestones", format!("{}/{}", p.counts(r).1, r.milestones), Open(Goals))
                        .allow(free && p.rank == *n),
                    Row::new("Bounty", format!("{} / {}", stats.bounty, r.bounty), Open(Stats(true))),
                ];
                for row in &mut v {
                    row.preview = Some(garage::Preview::preset(&r.model, &r.preset));
                }
                v
            }
            Rewards => {
                let (Some(r), Stage::Markers(picked)) = (rank, &p.stage) else {
                    return vec![];
                };
                p.markers(r)
                    .into_iter()
                    .enumerate()
                    .map(|(i, k)| {
                        let visible = picked.contains(&k) || matches!(r.rewards[k], Reward::Part(_));
                        Row::new(
                            if visible {
                                prize(&r.rewards[k])
                            } else {
                                format!("Mystery marker {}", i + 1)
                            },
                            if picked.contains(&k) {
                                "Claimed".into()
                            } else {
                                chapter(p)
                            },
                            Cmd::Action(Action::Choose(k)),
                        )
                        .allow(!picked.contains(&k))
                        .ask("Choose this marker? This pick is final.")
                    })
                    .collect()
            }
            Quick | Events | Won => {
                let quick = self.page == Quick;
                let race = |id: &String, rank: Option<u8>| {
                    let e = &b.races[id];
                    let won = p.won.contains(id);
                    let act = if quick {
                        Activity::Quick(id.clone())
                    } else {
                        Activity::Race(id.clone())
                    };
                    let label = match rank {
                        Some(n) => format!("{}   /   #{n}",e.mode.label()),
                        None => e.mode.label().to_string(),
                    };
                    Row::new(&e.name, label, Run(act)).help(format!(
                        "{} laps   /   {} opponents{}\n{}",
                        e.laps,
                        e.opponents,
                        if e.police { "   /   Police" } else { "" },
                        if quick {
                            "Exhibition race. No career rewards.".to_owned()
                        } else if won {
                            "Completed".to_owned()
                        } else {
                            format!("First win   ${}", e.cash)
                        }
                    ))
                };
                if self.page == Won {
                    return p
                        .won
                        .iter()
                        .map(|id| {
                            let mut row = race(id, None);
                            if !free || !b.data.ranks.iter().any(|r| r.rank >= p.rank && r.races.contains(id)) {
                                row.cmd = Cmd::Inspect(format!("{}   /   {}", row.title, row.value));
                            }
                            row
                        })
                        .collect();
                }
                let mut rows: Vec<_> = b
                    .data
                    .ranks
                    .iter()
                    .rev()
                    .filter(|r| quick || r.rank >= p.rank)
                    .flat_map(|r| r.races.iter().map(move |id| race(id, Some(r.rank))))
                    .collect();
                if !quick {
                    rows.sort_by_key(|r| r.help.ends_with("Completed"));
                }
                rows
            }
            Goals => b
                .data
                .ranks
                .iter()
                .rev()
                .filter(|r| r.rank >= p.rank)
                .flat_map(|r| {
                    r.objectives.iter().map(|o| {
                        Row::new(
                            goal(o),
                            if p.milestones.contains(&o.id) {
                                format!("Complete   /   #{}", r.rank)
                            } else {
                                format!("+{} bounty   /   #{}", o.bounty, r.rank)
                            },
                            Run(Activity::Objective(o.id.clone())),
                        )
                        .help(if o.camera.is_some() {
                            "Follow the route and pass the camera at the target speed."
                        } else {
                            "Meet the target in one pursuit and get away."
                        })
                    })
                })
                .collect(),
            Challenges => b
                .data
                .challenges
                .iter()
                .map(|c| {
                    let unlocked = p.unlocked(b, c.number);
                    Row::new(
                        format!("{:02}   {}", c.number, c.title),
                        if p.challenges.contains(&c.number) {
                            "Complete"
                        } else if unlocked {
                            garage::display_name(&c.model)
                        } else {
                            "Locked"
                        },
                        Run(Activity::Challenge(c.number)),
                    )
                    .allow(unlocked)
                    .help(c.description.replace('^', " "))
                    .car(garage::Preview::preset(&c.model, &c.preset))
                })
                .chain(std::iter::once(Row::new("Enter code", "", Open(Code))))
                .collect(),
            Inbox => self
                .messages()
                .into_iter()
                .filter_map(|id| {
                    self.media.message(id).map(|(from, title, _)| {
                        Row::new(title, from, Cmd::Read(id)).help(if p.read_messages.contains(&id) {
                            "Read"
                        } else {
                            "New message"
                        })
                    })
                })
                .collect(),
            Letter(id) => {
                let mut v = vec![];
                if self.media.recorded(*id) {
                    v.push(Row::new("Play recording", "", Cmd::Call(*id)));
                }
                v.push(Row::new("Inbox", "", Cmd::Back));
                v
            }
            Stats(true) => vec![
                Row::info("Bounty", stats.bounty, "Total bounty banked."),
                Row::info("Escapes", stats.escapes, "Pursuits evaded."),
                Row::info("Highest Heat", stats.peak_heat, "Highest police response."),
                Row::info(
                    "Pursuit time",
                    format!("{} s", stats.pursuit_seconds),
                    "Total pursuit time.",
                ),
                Row::info("Roadblocks", stats.roadblocks, "Roadblocks passed."),
                Row::info("Spike strips", stats.spikes, "Spike strips avoided."),
                Row::info("Police disabled", stats.disabled, "Patrol cars disabled."),
                Row::info("Cost to state", stats.cost, "Damage recorded."),
                Row::info("Infractions", stats.infractions, "Recorded violations."),
                Row::info("Arrests", stats.arrests, "Times busted."),
                Row::info("Fines", stats.fines, "Fines paid."),
            ],
            Stats(false) => vec![
                Row::info("Career", chapter(p), "Current chapter."),
                Row::info("Race wins", stats.wins, "All race wins."),
                Row::info("Losses", stats.losses, "Unsuccessful races."),
                Row::info("Top speed", format!("{} km/h", stats.top_kmh), "Personal record."),
                Row::info("Milestones", p.milestones.len(), "Completed objectives."),
                Row::info("Earnings", format!("${}", stats.earnings), "Career earnings."),
                Row::info("Spending", format!("${}", stats.spending), "Career purchases."),
                Row::info("Cars recovered", stats.recovered, "Impound recoveries."),
            ],
            Cars => b
                .cars
                .iter()
                .filter(|c| c.unlock > p.rank)
                .map(|c| {
                    Row::new(
                        garage::display_name(&c.model),
                        format!("${}", c.price),
                        Open(Garage(Bay::Lot)),
                    )
                    .allow(free)
                    .car(garage::Preview::stock(&c.model))
                })
                .chain(
                    b.data
                        .bonus_cars
                        .iter()
                        .filter(|c| p.bonus_unlocked(b, c.condition))
                        .map(|c| {
                            Row::new(
                                garage::display_name(&c.model),
                                "Bonus",
                                Run(Activity::Bonus(c.preset.clone(), b.data.ranks[0].races[0].clone())),
                            )
                            .help("Drive this bonus preset in an exhibition race.")
                            .car(garage::Preview::preset(&c.model, &c.preset))
                            .allow(self.at_rest())
                        }),
                )
                .collect(),
            Map => self
                .map
                .iter()
                .flat_map(|m| {
                    m.marks
                        .iter()
                        .enumerate()
                        .filter(|(_, mark)| mark.matches(m.filter))
                        .map(|(i, mark)| {
                            Row::new(&mark.name, &mark.info, Cmd::Marker(i)).allow(!mark.locked && free)
                        })
                })
                .collect(),
            Result => {
                if self.unsaved {
                    return vec![
                        Row::new("Retry save", "", Cmd::Save),
                        Row::new("Discard result", "", Cmd::Stop).ask("Discard this unsaved result?"),
                    ];
                }
                let mut rows = vec![];
                if let Some(t) = self.trial() {
                    if t.report.as_ref().is_some_and(|r| !r.won)
                        || matches!(t.activity, Activity::Quick(_) | Activity::Bonus(..))
                    {
                        if p.launch(b, t.activity.clone()).is_ok() {
                            rows.push(Row::new("Retry event", "", Cmd::Again));
                        }
                    } else if t.activity == Activity::Story
                        && matches!(p.stage, Stage::Intro(_) | Stage::Showdown(_) | Stage::Escape)
                    {
                        rows.push(Row::new("Continue story", "", Cmd::Next));
                    }
                    rows.push(Row::new(
                        match t.activity {
                            Activity::Quick(_) => "Quick race",
                            Activity::Challenge(_) => "Challenges",
                            _ => "Continue",
                        },
                        "",
                        Cmd::Stop,
                    ));
                }
                rows
            }
            Loading | Drive => vec![],
        }
    }
    pub fn messages(&self) -> Vec<u32> {
        let mut ids: Vec<_> = rockport_media::delivered(&self.book, &self.profile, false)
            .into_iter()
            .filter(|&id| self.media.message(id).is_some())
            .collect();
        ids.sort_by_key(|id| {
            (
                self.profile.read_messages.contains(id),
                std::cmp::Reverse(*id),
            )
        });
        ids
    }
}
