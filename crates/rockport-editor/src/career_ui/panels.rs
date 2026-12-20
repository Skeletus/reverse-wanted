use super::*;
type Choice = Option<Request>;

fn button(ui: &mut Ui, label: impl Into<String>, enabled: bool, req: &mut Choice, action: Request) {
    if ui
        .add_enabled(enabled, egui::Button::new(label.into()))
        .clicked()
    {
        *req = Some(action);
    }
}

fn requirements(ui: &mut Ui, p: &Profile, r: &Rank) {
    let (wins, m) = p.counts(r);
    for (title, count, total) in [
        ("Wins", wins as u64, u64::from(r.wins)),
        ("Milestones", m as u64, u64::from(r.milestones)),
        ("Bounty", p.stats.bounty, u64::from(r.bounty)),
    ] {
        let color = if count >= total { GREEN } else { GOLD };
        ui.add(
            egui::ProgressBar::new(count as f32 / total.max(1) as f32)
                .fill(color.gamma_multiply(0.6))
                .text(format!("{title}    {count} / {total}")),
        );
    }
}
fn label(b: &Book, id: &str) -> String {
    let e = &b.races[id];
    format!(
        "{}    {}    ${}",
        e.mode.label(),
        if e.name.is_empty() { id } else { &e.name },
        e.cash
    )
}
fn marker(reward: &Reward) -> String {
    match reward {
        Reward::PinkSlip => "Pink slip".into(),
        Reward::Cash(c) => format!("${c}"),
        Reward::AddStrike => "Extra strike".into(),
        Reward::Release => "Impound release".into(),
        Reward::JailFree => "Get out of jail".into(),
        Reward::Part(k) => format!("Unique {k}"),
    }
}
pub(super) fn story(
    ui: &mut Ui,
    b: &Book,
    p: &Profile,
    portraits: &mut Portraits,
    req: &mut Choice,
) {
    let race = |ui: &mut Ui, req: &mut Choice, id: &str| {
        ui.label(label(b, id));
        button(ui, "Drive", true, req, Request::Drive(Activity::Story));
    };
    match &p.stage {
        Stage::Intro(i) => {
            ui.heading(format!(
                "Prologue   /   {} of {}",
                i + 1,
                b.data.intro.len()
            ));
            race(ui, req, &b.data.intro[*i]);
        }
        Stage::Dealer => {
            ui.heading("Choose your first car");
            dealer(ui, b, p, req);
        }
        Stage::Escape => {
            ui.heading("Escape from Rockport");
            ui.label(format!(
                "Heat {}   /   {}",
                b.data.finale.heat,
                p.current().unwrap().model
            ));
            button(
                ui,
                "Start pursuit",
                true,
                req,
                Request::Drive(Activity::Story),
            );
        }
        Stage::Failed => {
            ui.heading("Career over");
            ui.label("All cars are impounded. Create a new profile to start again.");
        }
        Stage::Complete => {
            ui.heading("Career complete");
            map(ui, b, p, req);
        }
        stage => {
            let r = b.rank(p.rank).unwrap();
            ui.horizontal(|ui| {
                portraits.show(ui, r.rank);
                ui.vertical(|ui| {
                    ui.heading(format!("#{:02}    {}", r.rank, r.name));
                    ui.label(&r.full_name);
                    ui.colored_label(GOLD, &r.model);
                    ui.label(&r.strength);
                });
            });
            ui.collapsing("Rival profile", |ui| {
                ui.label(&r.bio);
                ui.monospace(&r.preset);
            });
            ui.add_space(6.);
            match stage {
                Stage::Open => {
                    requirements(ui, p, r);
                    ui.add_space(6.);
                    button(
                        ui,
                        format!("Challenge {}   ·   {} races", r.name, r.showdown.len()),
                        p.ready(r),
                        req,
                        Request::Drive(Activity::Story),
                    );
                    events(ui, b, p, r, req);
                }
                Stage::Showdown(i) => {
                    ui.label(format!("Showdown   /   {} of {}", i + 1, r.showdown.len()));
                    race(ui, req, &r.showdown[*i]);
                }
                Stage::Markers(picks) => {
                    ui.heading(format!("Choose {} more", 2 - picks.len()));
                    for (i, k) in p.markers(r).into_iter().enumerate() {
                        let picked = picks.contains(&k);
                        let title = if !picked && !matches!(r.rewards[k], Reward::Part(_)) {
                            format!("Mystery marker {}", i + 1)
                        } else {
                            marker(&r.rewards[k])
                        };
                        button(ui, title, !picked, req, Request::Apply(Action::Choose(k)));
                    }
                }
                _ => {}
            }
        }
    }
}
fn events(ui: &mut Ui, b: &Book, p: &Profile, r: &Rank, req: &mut Choice) {
    ui.separator();
    ui.strong("Race events");
    for id in &r.races {
        let done = p.won.contains(id);
        let text = if done {
            format!("✓   Replay    {}", b.races[id].name)
        } else {
            label(b, id)
        };
        button(
            ui,
            text,
            true,
            req,
            Request::Drive(Activity::Race(id.clone())),
        );
    }
    ui.separator();
    ui.strong("Milestones");
    ui.small("Escape to keep pursuit bounty. Cameras measure speed at the trigger.");
    for o in &r.objectives {
        let text = format!("{}    +{} bounty", goal(o), o.bounty);
        if p.milestones.contains(&o.id) {
            ui.colored_label(GREEN, format!("✓   {text}"));
        } else {
            button(
                ui,
                text,
                true,
                req,
                Request::Drive(Activity::Objective(o.id.clone())),
            );
        }
    }
}
pub(super) fn map(ui: &mut Ui, b: &Book, p: &Profile, req: &mut Choice) {
    ui.heading("Safe house");
    let open = matches!(p.stage, Stage::Complete | Stage::Open);
    if open {
        button(
            ui,
            "Free roam",
            true,
            req,
            Request::Drive(Activity::Roam(None)),
        );
        ui.separator();
        ui.strong("Drive from a location");
        for s in &b.data.sites {
            let name = format!(
                "{:?}   /   {}",
                s.kind,
                s.id.rsplit('/').next().unwrap_or(&s.id)
            );
            button(
                ui,
                name,
                s.rank >= p.rank,
                req,
                Request::Drive(Activity::Roam(Some(s.id.clone()))),
            );
        }
        ui.separator();
        ui.strong("Unlocked events");
        for r in b.data.ranks.iter().filter(|r| r.rank >= p.rank) {
            ui.collapsing(format!("#{}    {}", r.rank, r.name), |ui| {
                events(ui, b, p, r, req)
            });
        }
    } else {
        ui.label("Finish the current story sequence to resume free roam.");
    }
    let s = &p.stats;
    ui.separator();
    ui.strong("Rap sheet");
    for (key, value) in [
        ("Wins", s.wins as u64),
        ("Losses", s.losses.into()),
        ("Arrests", s.arrests.into()),
        ("Escapes", s.escapes.into()),
        ("Impound releases", s.recovered.into()),
        ("Top speed (km/h)", s.top_kmh.into()),
        ("Highest heat", s.peak_heat.into()),
        ("Pursuit seconds", s.pursuit_seconds),
        ("Police disabled", s.disabled),
        ("Roadblocks", s.roadblocks),
        ("Spike strips", s.spikes),
        ("Infractions", s.infractions),
        ("Cost to state", s.cost),
        ("Fines", s.fines),
        ("Earnings", s.earnings),
        ("Purchases", s.spending),
    ] {
        ui.label(format!("{key}   {value}"));
    }
}
pub(super) fn dealer(ui: &mut Ui, b: &Book, p: &Profile, req: &mut Choice) {
    for c in &b.cars {
        if c.unlock > p.rank {
            button(
                ui,
                format!("Buy  {}    ${}", c.model, c.price),
                p.cash >= u64::from(c.price),
                req,
                Request::Apply(Action::Purchase(c.model.clone())),
            );
        } else {
            ui.weak(format!("{}   ·   Defeat #{}", c.model, c.unlock));
        }
    }
}
pub(super) fn garage(ui: &mut Ui, b: &Book, p: &Profile, req: &mut Choice) {
    let open = matches!(p.stage, Stage::Open | Stage::Complete);
    ui.heading("My cars");
    ui.label(format!(
        "{} impound releases    •    {} jail markers",
        p.releases, p.jail_free
    ));
    for (i, c) in p.cars.iter().enumerate() {
        ui.push_id(i, |ui| {
            ui.group(|ui| {
                ui.strong(format!(
                    "{}    {}",
                    c.model,
                    c.preset.as_deref().unwrap_or("")
                ));
                ui.label(format!(
                    "Heat {:.1}    Strikes  {} / {}",
                    c.heat, c.strikes, c.limit
                ));
                if c.held() {
                    button(
                        ui,
                        if p.releases > 0 {
                            "Use release marker".into()
                        } else {
                            format!(
                                "Release   ${}",
                                rockport_runtime::pursuit_career::RELEASE_FEE
                            )
                        },
                        open,
                        req,
                        Request::Apply(Action::Release(i)),
                    );
                } else {
                    button(
                        ui,
                        if p.active == i {
                            "Selected"
                        } else {
                            "Select car"
                        },
                        open && p.active != i,
                        req,
                        Request::Apply(Action::Select(i)),
                    );
                }
            });
        });
    }
    if open || p.stage == Stage::Dealer {
        ui.separator();
        ui.collapsing("Dealership", |ui| dealer(ui, b, p, req));
    }
    if !open {
        return;
    }
    let Some(ride) = p.current() else { return };
    ui.heading("Performance shop");
    if let Some(car) = b.cars.iter().find(|c| c.model == ride.model) {
        for u in &car.upgrades {
            let level = ride.upgrades.get(&u.part).copied().unwrap_or(0);
            let available = p.can_install(b, &u.part, u.level);
            let state = if u.level == level {
                "Fitted".to_owned()
            } else if !available {
                "Locked".to_owned()
            } else {
                format!("${}", u.price)
            };
            button(
                ui,
                format!("{}  /  {}    {state}", u.part, u.level),
                available && level < u.level && p.cash >= u.price.into(),
                req,
                Request::Apply(Action::Install(u.part.clone(), u.level)),
            );
        }
        ui.heading("Visual customization");
        let categories: std::collections::BTreeSet<_> = car.store.iter().map(|v| &v.part).collect();
        for part in categories {
            ui.collapsing(part, |ui| {
                for v in car.store.iter().filter(|v| &v.part == part) {
                    let fitted = ride.visuals.get(part) == Some(&v.key);
                    let unlocked = p.can_install(b, part, v.level);
                    let state = if fitted {
                        "Fitted".into()
                    } else if !unlocked {
                        "Locked".into()
                    } else {
                        format!("${}", v.price)
                    };
                    button(
                        ui,
                        format!("{}    {state}", v.name),
                        unlocked && !fitted && p.cash >= v.price.into(),
                        req,
                        Request::Apply(Action::BuyVisual(v.part.clone(), v.key)),
                    );
                }
            });
        }
    } else {
        ui.label("Fixed performance package");
    }
    if !p.parts.is_empty() {
        ui.strong("Back room");
        for (i, item) in p.parts.iter().enumerate() {
            let car = b.cars.iter().find(|c| c.model == ride.model);
            let choices: Vec<_> = car
                .into_iter()
                .flat_map(|c| &c.visuals)
                .filter(|v| &v.part == item)
                .collect();
            if !choices.is_empty() {
                ui.push_id(i, |ui| {
                    ui.collapsing(format!("Choose unique {item}"), |ui| {
                        for v in choices {
                            button(
                                ui,
                                &v.name,
                                ride.visuals.get(item) != Some(&v.key),
                                req,
                                Request::Apply(Action::UseVisual(i, v.key)),
                            );
                        }
                    });
                });
            } else {
                let compatible = car.is_some_and(|c| c.upgrades.iter().any(|u| &u.part == item));
                button(
                    ui,
                    format!("Fit unique {item}"),
                    compatible,
                    req,
                    Request::Apply(Action::UsePart(i)),
                );
            }
        }
    }
}
pub(super) fn challenges(
    ui: &mut Ui,
    b: &Book,
    p: &Profile,
    lab: bool,
    code: &mut String,
    req: &mut Choice,
) {
    ui.heading(format!(
        "Challenge Series    {} / {}",
        p.challenges.len(),
        b.data.challenges.len()
    ));
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(code)
                .hint_text("Event code")
                .desired_width(160.)
                .char_limit(32),
        );
        button(
            ui,
            "Unlock",
            !code.trim().is_empty(),
            req,
            Request::Apply(Action::Unlock(code.clone())),
        );
    });
    ui.collapsing("Bonus cars", |ui| {
        for car in &b.data.bonus_cars {
            if p.bonus_unlocked(b, car.condition) {
                ui.collapsing(format!("Quick race   /   {}", car.model), |ui| {
                    for id in b.data.ranks.iter().flat_map(|r| &r.races) {
                        button(
                            ui,
                            &b.races[id].name,
                            true,
                            req,
                            Request::Drive(Activity::Bonus(car.preset.clone(), id.clone())),
                        );
                    }
                });
            } else {
                ui.label(format!("{}   ·   {}", car.model, car.hint));
            }
        }
    });
    for c in &b.data.challenges {
        let available = p.unlocked(b, c.number);
        ui.group(|ui| {
            ui.strong(format!(
                "{:02}    {}    {}    {}",
                c.number,
                c.model,
                c.title,
                if p.challenges.contains(&c.number) {
                    "✓"
                } else {
                    ""
                }
            ));
            ui.label(&c.description);
            ui.horizontal_wrapped(|ui| {
                button(
                    ui,
                    if available { "Start" } else { "Locked" },
                    available,
                    req,
                    Request::Drive(Activity::Challenge(c.number)),
                );
                if lab && !available {
                    button(
                        ui,
                        "Test locked event",
                        true,
                        req,
                        Request::UnlockChallenge(c.number),
                    );
                }
                if !c.unlocks.is_empty() {
                    ui.small(format!("Unlocks {:?}", c.unlocks));
                }
            });
        });
    }
}
pub(super) fn testing(
    ui: &mut Ui,
    b: &Book,
    p: &Profile,
    lab: bool,
    media: &mut Media,
    req: &mut Choice,
) {
    if !lab {
        ui.label("Developer controls use a separate, in-memory profile. Your last save stays available under Profiles.");
        button(
            ui,
            "Open Career Testing Grounds",
            true,
            req,
            Request::Lab(Stage::Intro(0), 15),
        );
        return;
    }
    ui.heading("Chapter");
    ui.horizontal_wrapped(|ui| {
        for i in 0..b.data.intro.len() {
            button(
                ui,
                format!("Intro {}", i + 1),
                true,
                req,
                Request::Lab(Stage::Intro(i), 15),
            );
        }
        button(ui, "First car", true, req, Request::Lab(Stage::Dealer, 15));
        button(ui, "Escape", true, req, Request::Lab(Stage::Escape, 0));
        button(ui, "Credits", true, req, Request::Lab(Stage::Complete, 0));
    });
    ui.horizontal_wrapped(|ui| {
        for r in &b.data.ranks {
            button(
                ui,
                format!("#{} {}", r.rank, r.name),
                true,
                req,
                Request::Lab(Stage::Open, r.rank),
            );
        }
    });
    ui.separator();
    ui.strong(format!("Current   /   #{}    {:?}", p.rank, p.stage));
    if let Some(r) = b.rank(p.rank) {
        requirements(ui, p, r);
        ui.collapsing("Dependencies and rewards", |ui| {
            for (i, id) in r.showdown.iter().enumerate() {
                ui.label(format!("{}. {}    {:?}", i + 1, id, b.races[id].cars()));
            }
            for o in &r.objectives {
                ui.label(format!("{}    {}", o.id, goal(o)));
            }
            ui.label(format!("Markers  {:?}", r.rewards));
            ui.label(format!("Upgrades  {:?}", r.unlocks));
            ui.label(format!(
                "Heat cap  {}    Barrier groups  {}",
                r.heat,
                r.barriers.len()
            ));
        });
        if !matches!(p.stage, Stage::Intro(_) | Stage::Dealer) {
            ui.horizontal_wrapped(|ui| {
                button(
                    ui,
                    "Test first race",
                    true,
                    req,
                    Request::TestStory(Stage::Open, r.rank),
                );
                for i in 1..r.showdown.len() {
                    button(
                        ui,
                        format!("Race {}", i + 1),
                        true,
                        req,
                        Request::TestStory(Stage::Showdown(i), r.rank),
                    );
                }
            });
        }
        if r.rank > 1 {
            button(
                ui,
                "Open reward selection",
                true,
                req,
                Request::Lab(Stage::Markers(Vec::new()), r.rank),
            );
        }
    }
    ui.horizontal_wrapped(|ui| {
        button(
            ui,
            "Advance one step",
            !matches!(p.stage, Stage::Complete | Stage::Failed),
            req,
            Request::Next,
        );
        button(
            ui,
            "Simulate through credits",
            true,
            req,
            Request::SimulateAll,
        );
        button(ui, "Test save / reload", true, req, Request::Check);
        button(
            ui,
            "Arrest · $500 fine",
            matches!(p.stage, Stage::Open | Stage::Complete),
            req,
            Request::Arrest,
        );
        if p.launch(b, Activity::Story).is_ok() {
            button(ui, "Story success", true, req, Request::Result(true));
            button(ui, "Story failure", true, req, Request::Result(false));
        }
    });
    ui.label("Use Story to drive, choose rewards or inspect milestones. Garage uses the same purchase and impound rules.");
    ui.collapsing("Script triggers", |ui| {
        for (name, g) in &b.data.triggers {
            ui.label(format!("{name}   {:?}", g.position));
            if let Some(i) = b.data.intro.iter().position(|id| name.starts_with(id)) {
                button(
                    ui,
                    "Drive this sequence",
                    true,
                    req,
                    Request::TestStory(Stage::Intro(i), 15),
                );
            }
        }
        button(
            ui,
            "Drive the escape",
            true,
            req,
            Request::TestStory(Stage::Escape, 0),
        );
    });
    media.library(ui);
}
