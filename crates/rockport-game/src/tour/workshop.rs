//! Standalone player acceptance run. Only the initial chapter, prize challenge
//! and budget are fixtures. All shop decisions use the live menu and save slot.
use super::*;
use garage::Page as Bay;
use std::io::Write;

fn open(g: &mut Game, page: Page) {
    let i = g
        .rows()
        .iter()
        .position(|r| r.enabled && matches!(&r.cmd, Cmd::Open(p) if p == &page))
        .unwrap_or_else(|| panic!("Missing {page:?} on {:?}", g.page));
    g.execute(Cmd::Choose(i));
    assert_eq!(g.page, page);
}

fn confirm(g: &mut Game, i: usize) {
    let before = g.profile.clone();
    g.execute(Cmd::Choose(i));
    assert!(!g.dialog.as_ref().unwrap().yes);
    g.nav(Nav::Select);
    assert_eq!(g.profile, before);
    g.nav(Nav::Select);
    g.nav(Nav::Right);
    g.nav(Nav::Select);
    assert!(
        g.dialog.is_none(),
        "{:?}",
        g.dialog.as_ref().map(|d| &d.message)
    );
}

fn reload(g: &mut Game) -> Result<()> {
    let saved = g.profile.clone();
    g.slot = None;
    g.load(&saved.name)?;
    assert_eq!(g.profile, saved);
    Ok(())
}

fn start_roam(g: &mut Game) {
    g.hub();
    g.execute(Cmd::Choose(0));
    assert_eq!(g.page, Page::Loading);
}

impl Tour {
    pub(super) fn workshop_run(
        &mut self,
        g: &mut Game,
        shown: Option<&Preview>,
    ) -> Result<Option<PathBuf>> {
        if let Some(d) = &g.dialog {
            return Err(format!("Workshop step {} failed: {}", self.step, d.message).into());
        }
        if g.page == Page::Loading {
            return Ok(None);
        }
        if std::mem::take(&mut self.action) || self.step == 0 && g.slot.is_none() {
            match self.step {
                0 => {
                    let p = Profile::fixture(&g.book, Stage::Dealer, 15)?;
                    Slot::new(&g.dir, &p.name)?.save(&g.book, &p)?;
                    g.load(&p.name)?;
                    g.hub();
                    assert_eq!(g.rows().iter().filter(|r| r.enabled).count(), 3);
                    let locked = g
                        .rows()
                        .iter()
                        .position(|r| r.help.contains("Blacklist"))
                        .unwrap();
                    g.execute(Cmd::Choose(locked));
                    assert_eq!(g.profile, p);
                }
                1 => {
                    confirm(g, 0);
                    assert_eq!(g.profile.stage, Stage::Open);
                    reload(g)?;
                    g.execute(Cmd::Tab(1));
                    open(g, Page::Garage(Bay::Cars));
                    open(g, Page::Garage(Bay::Manage(0)));
                    assert!(!g.rows()[1].enabled);
                }
                2 => {
                    let mut p = Profile::fixture(&g.book, Stage::Open, 1)?;
                    let c = g
                        .book
                        .data
                        .challenges
                        .iter()
                        .find(|c| c.unique_parts)
                        .unwrap();
                    let ChallengeAccess::Code(code) = &c.access else {
                        unreachable!()
                    };
                    p = p.act(&g.book, Action::Unlock(code.clone()))?;
                    p = p.simulate(&g.book, Activity::Challenge(c.number), true, None)?;
                    p.cash = 1_000_000;
                    g.commit(p, None)?;
                    g.hub();
                    g.execute(Cmd::Tab(1));
                    open(g, Page::Garage(Bay::Lot));
                    let index = g.book.cars.iter().position(|c| c.model == "GTI").unwrap();
                    g.execute(Cmd::Move(index));
                    g.nav(Nav::Right);
                }
                3 => {
                    let cash = g.profile.cash;
                    confirm(g, g.focus);
                    assert_eq!(g.profile.cash, cash - 35_000);
                    assert_eq!(g.profile.current().unwrap().model, "GTI");
                    g.nav(Nav::Back);
                    open(g, Page::Garage(Bay::Cars));
                    g.nav(Nav::Left);
                    reload(g)?;
                }
                4 => {
                    open(g, Page::Garage(Bay::Manage(0)));
                    confirm(g, 0);
                    assert_eq!(g.profile.active, 0);
                    assert_eq!(g.profile.current().unwrap().model, "COBALTSS");
                    reload(g)?;
                    start_roam(g);
                }
                5 => {
                    g.stop();
                    g.execute(Cmd::Tab(1));
                    open(g, Page::Garage(Bay::Performance));
                    for i in 1..=7 {
                        g.execute(Cmd::Choose(i));
                        let Bay::Packages(part) = (match &g.page {
                            Page::Garage(bay) => bay,
                            _ => unreachable!(),
                        }) else {
                            unreachable!()
                        };
                        let part = *part;
                        let (j, level) = g
                            .rows()
                            .iter()
                            .enumerate()
                            .filter_map(|(j, r)| match r.cmd {
                                Cmd::Action(Action::Install(_, level)) if r.enabled => {
                                    Some((j, level))
                                }
                                _ => None,
                            })
                            .max_by_key(|(_, n)| *n)
                            .unwrap();
                        let price = g
                            .book
                            .cars
                            .iter()
                            .find(|c| c.model == "COBALTSS")
                            .unwrap()
                            .upgrades
                            .iter()
                            .find(|u| u.part == part && u.level == level)
                            .unwrap()
                            .price;
                        let cash = g.profile.cash;
                        confirm(g, j);
                        assert_eq!(g.profile.cash + u64::from(price), cash);
                        assert_eq!(g.profile.current().unwrap().upgrades[part], level);
                        assert!(!g.rows()[j].enabled);
                        g.nav(Nav::Back);
                    }
                    reload(g)?;
                    assert_eq!(g.profile.current().unwrap().upgrades.len(), 7);
                }
                6 => start_roam(g),
                7 => {
                    g.stop();
                    g.execute(Cmd::Tab(1));
                    open(g, Page::Garage(Bay::Performance));
                    open(g, Page::Garage(Bay::Packages("nitrous")));
                    let i = g.rows().len() - 1;
                    g.execute(Cmd::Move(i));
                }
                8 => {
                    g.nav(Nav::Back);
                    let before = g.profile.clone();
                    for i in 1..=7 {
                        g.execute(Cmd::Choose(i));
                        let marker = g
                            .rows()
                            .iter()
                            .position(|r| matches!(r.cmd, Cmd::Action(Action::UsePart(_))))
                            .unwrap();
                        confirm(g, marker);
                        g.nav(Nav::Back);
                    }
                    assert_eq!(g.profile.parts.len() + 7, before.parts.len());
                    assert_eq!(g.profile.cash, before.cash);
                    assert_eq!(g.profile.current().unwrap().junkman.len(), 7);
                    open(g, Page::Garage(Bay::Tuning));
                    for (i, n) in [2, 3, 1, -3, 2, 5, 3].into_iter().enumerate() {
                        g.execute(Cmd::Move(i));
                        assert!(g.rows()[i].enabled);
                        g.nav(Nav::Left);
                        g.nav(Nav::Select);
                        assert_eq!(g.rows()[i].slider, Some(0.5));
                        for _ in 0..i32::abs(n) {
                            g.nav(if n < 0 { Nav::Left } else { Nav::Right });
                        }
                        assert_eq!(g.rows()[i].slider, Some((n + 5) as f32 / 10.));
                    }
                    g.execute(Cmd::Move(5));
                    reload(g)?;
                }
                9 => start_roam(g),
                10 => {
                    g.stop();
                    open(g, Page::Events);
                    let sprint = g.rows().iter().position(|r| matches!(&r.cmd,
                        Cmd::Run(Activity::Race(id)) if g.book.races[id].mode == rockport_runtime::racing::Mode::Sprint
                    )).ok_or("No career sprint")?;
                    eprintln!("Workshop sprint: {}", g.rows()[sprint].title);
                    g.execute(Cmd::Choose(sprint));
                }
                11 => {
                    g.stop();
                    g.execute(Cmd::Tab(1));
                    open(g, Page::Garage(Bay::Cars));
                    let i = g.profile.cars.len() - 1;
                    assert_eq!(g.profile.cars[i].model, "GTI");
                    open(g, Page::Garage(Bay::Manage(i)));
                    g.nav(Nav::Down);
                }
                12 => {
                    let cash = g.profile.cash;
                    let count = g.profile.cars.len();
                    confirm(g, 1);
                    assert_eq!(g.profile.cars.len(), count - 1);
                    assert_eq!(g.profile.cash, cash + 17_500);
                    assert_eq!(g.profile.current().unwrap().junkman.len(), 7);
                    reload(g)?;
                }
                _ => g.exit = true,
            }
            self.since = g.time;
            return Ok(None);
        }
        let name = [
            "locked", "last-car", "dealer", "owned", "stock", "packages", "upgraded", "junkman",
            "tuning", "boost", "race", "sell", "reloaded",
        ][self.step];
        if g.page == Page::Drive {
            assert_eq!(&g.trial().unwrap().ride, g.profile.current().unwrap());
            let ticks = g.session.as_ref().unwrap().inspect().ticks;
            let hud = g.session.as_ref().unwrap().hud_frame();
            g.key(KeyCode::KeyW, None, true, false);
            if self.step >= 9 && ticks >= 120 {
                g.key(KeyCode::ShiftLeft, None, true, false);
            }
            if self.step == 10 {
                // The countdown belongs to the event. Capture after a moving
                // launch with verified boost consumption, not at a wall-clock offset.
                let race = hud.race.ok_or("Career race has no HUD")?;
                if ticks % 60 == 0 {
                    eprintln!(
                        "Sprint {ticks}: {} km/h, {:?} NOS, {} progress",
                        hud.speed_mps * 3.6,
                        hud.nitrous,
                        race.progress
                    );
                }
                if ticks > 1200 {
                    return Err("No moving, boosted sprint launch within ten seconds".into());
                }
                if race.countdown > 0.
                    || hud.speed_mps < 22.
                    || !hud.nitrous.is_some_and(|v| v < 0.8)
                {
                    return Ok(None);
                }
            } else if ticks < 360 {
                return Ok(None);
            }
            let mut log = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(self.dir.join("telemetry.log"))?;
            writeln!(
                log,
                "{name} ticks={ticks} km/h={:.3} rpm={:.0} gear={} tank={:?}",
                hud.speed_mps * 3.6,
                hud.rpm,
                hud.gear,
                hud.nitrous
            )?;
            assert!(hud.speed_mps > 1.);
            match self.step {
                4 => assert_eq!(hud.nitrous, None),
                6 => assert_eq!(hud.nitrous, Some(1.)),
                9 | 10 => assert!(hud.nitrous.is_some_and(|v| v < 1.)),
                _ => unreachable!(),
            }
        } else if g.time - self.since < 1. || shown != Some(&g.preview(g.rows().get(g.focus))) {
            return Ok(None);
        }
        self.checkpoint(g, name).map(Some)
    }
}
