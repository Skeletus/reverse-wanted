//! Headless host coverage. Commands and persistence run on the same paths as the
//! window. Drive preparation is real. Race outcomes below are explicit fixtures.
use super::*;
use garage::Page as Bay;
use rockport_runtime::session::SessionState;
use std::fs;

struct TemporaryProfiles(PathBuf);

impl Drop for TemporaryProfiles {
    fn drop(&mut self) {
        for file in [
            "profile-rookie.json",
            "profile-rookie.lock",
            "settings.json",
        ] {
            let _ = fs::remove_file(self.0.join(file));
        }
        let _ = fs::remove_dir(&self.0);
    }
}

fn choose(g: &mut Game, row: usize, page: Page) {
    let rows = g.rows();
    assert!(rows[row].enabled, "{:?} / {}", g.page, rows[row].title);
    g.execute(Cmd::Choose(row));
    assert_eq!(g.page, page, "{:?}", g.dialog.as_ref().map(|d| &d.message));
    assert!(g.dialog.is_none());
}

fn locked(g: &mut Game, row: usize) {
    let before = (g.page.clone(), g.profile.clone());
    assert!(!g.rows()[row].enabled);
    g.execute(Cmd::Choose(row));
    assert_eq!((g.page.clone(), g.profile.clone()), before);
    assert!(g.loading.is_none() && g.dialog.is_none());
}

fn confirm(g: &mut Game, row: usize) {
    let before = g.profile.clone();
    g.execute(Cmd::Choose(row));
    assert!(!g.dialog.as_ref().unwrap().yes);
    g.nav(Nav::Select); // A second press must cancel, even on an irreversible pick.
    assert!(g.dialog.is_none());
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

fn check_targets(g: &Game, ctx: &egui::Context, skin: &mut ui::Skin) {
    let rows = g.rows();
    let preview = g.preview(rows.get(g.focus));
    // Same logical safe areas as the host at 16:9, 4:3 and ultrawide.
    for size in [[1280., 720.], [1280., 960.], [1680., 720.]] {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size.into());
        skin.targets.clear();
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ctx| skin.draw(ctx, g, &rows, &preview, true),
        );
        assert!(!output.shapes.is_empty());
        for i in 0..rows.len() {
            let r = skin
                .targets
                .iter()
                .find_map(|(r, cmd)| matches!(cmd, Cmd::Choose(n) if *n == i).then_some(*r))
                .expect("card has no pointer target");
            assert!(
                r.is_positive() && screen.contains_rect(r),
                "{:?} {i} {r:?}",
                g.page
            );
        }
    }
}

fn first_drive(g: &mut Game) -> Result<(), String> {
    choose(g, 1, Page::Name(false));
    g.key(KeyCode::KeyR, Some("R"), true, false);
    g.key(KeyCode::KeyQ, Some("/"), true, false);
    assert_eq!(g.text, "R");
    for c in "ookie".chars() {
        g.execute(Cmd::Letter(c));
    }
    g.key(KeyCode::Enter, None, true, false);
    assert_eq!(
        g.page,
        Page::Loading,
        "{:?}",
        g.dialog.as_ref().map(|d| &d.message)
    );
    g.nav(Nav::Back);
    assert_eq!(g.page, Page::Loading);
    let load = g.loading.take().unwrap();
    assert_eq!(load.trial.activity, Activity::Story);
    assert_eq!(load.trial.event.as_ref(), g.book.data.intro.first());
    // Consume the actual background job. Omit only the graphics/audio admission.
    let transfer = load.worker.unwrap().recv().map_err(|e| e.to_string())??;
    let play = transfer.activate();
    assert!(!play.blocked());
    let mut session = RuntimeSession::new(play.driver, &play.document)?;
    session.attach_career(load.trial)?;
    g.session = Some(session);
    g.films.clear();
    g.root_page(Page::Drive);
    for _ in 0..12 {
        g.key(KeyCode::Escape, None, true, false);
        assert_eq!(g.page, Page::Hub(0));
        assert_eq!(
            g.session.as_mut().unwrap().advance(0.1, Default::default()),
            0
        );
        g.nav(Nav::NextTab);
        assert!(g.rows().iter().all(|r| !r.enabled));
        g.nav(Nav::Back);
        assert_eq!(g.page, Page::Drive);
        assert_eq!(
            g.session.as_ref().unwrap().inspect().state,
            SessionState::Running
        );
    }
    g.pause();
    g.execute(Cmd::Choose(3));
    assert!(matches!(
        g.dialog.as_ref().unwrap().accept,
        Some(Cmd::Again)
    ));
    g.nav(Nav::Back);
    let mut trial = g.trial().unwrap().clone();
    trial.report = Some(Report {
        won: true,
        reason: "Navigation fixture",
        top_kmh: 132,
        pursuit: None,
        cameras: Default::default(),
    });
    g.root_page(Page::Result);
    assert!(!g.resolve(&trial)?);
    assert_eq!(g.profile.stage, Stage::Intro(1));
    assert!(matches!(g.rows()[0].cmd, Cmd::Next));
    assert!(g.summary.contains("132"));
    g.unsaved = true;
    assert!(matches!(g.rows()[0].cmd, Cmd::Save));
    g.nav(Nav::Back);
    assert!(matches!(g.dialog.as_ref().unwrap().accept, Some(Cmd::Stop)));
    g.nav(Nav::Back);
    g.unsaved = false;
    g.nav(Nav::Back);
    assert!(g.session.is_none());
    assert_eq!(g.page, Page::Hub(0));
    Ok(())
}

fn map_and_garage(g: &mut Game, ctx: &egui::Context) -> Result<(), String> {
    while matches!(g.profile.stage, Stage::Intro(_)) {
        g.commit(g.profile.simulate_next(&g.book)?, None)?;
    }
    g.hub();
    assert_eq!(g.page, Page::Garage(Bay::Lot));
    let lot = g.rows();
    locked(g, lot.iter().position(|r| !r.enabled).unwrap());
    let buy = lot.iter().position(|r| r.enabled).unwrap();
    confirm(g, buy);
    assert_eq!(g.profile.stage, Stage::Open);
    assert_eq!(g.preview(None), lot[buy].preview.clone().unwrap());
    assert_eq!(g.page, Page::Hub(0));
    g.map = Some(atlas::Atlas::load(&g.root, ctx)?);
    choose(g, 1, Page::Map);
    g.key(KeyCode::Equal, None, true, false);
    assert!(g.map.as_ref().unwrap().zoom > 1.);
    for i in 0..atlas::FILTERS.len() {
        let map = g.map.as_ref().unwrap();
        assert_eq!(map.filter, i);
        let rows = g.rows();
        assert_eq!(
            rows.len(),
            map.marks.iter().filter(|m| m.matches(i)).count()
        );
        for row in &rows {
            let Cmd::Marker(j) = row.cmd else {
                panic!("Expected a map marker")
            };
            let m = &map.marks[j];
            assert_eq!(
                row.enabled,
                g.profile.launch(&g.book, m.activity.clone()).is_ok()
            );
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280., 720.));
            let pos = map.screen(map.bounds(screen), m.position);
            let hit = map.hit(screen, pos).unwrap();
            assert_eq!(map.screen(map.bounds(screen), map.marks[hit].position), pos);
        }
        if i == 7 {
            locked(g, 0);
            g.execute(Cmd::Waypoint);
            assert!(g.dialog.is_some() && g.waypoint.is_none());
            g.nav(Nav::Back);
        }
        g.nav(Nav::NextTab);
    }
    g.nav(Nav::Back);
    choose(g, 2, Page::Events);
    assert!(g
        .rows()
        .iter()
        .all(|r| matches!(&r.cmd, Cmd::Run(a) if g.profile.launch(&g.book, a.clone()).is_ok())));
    g.nav(Nav::Back);
    g.nav(Nav::NextTab);
    for (i, bay) in [Bay::Cars, Bay::Custom, Bay::Performance, Bay::Lot]
        .into_iter()
        .enumerate()
    {
        choose(g, i, Page::Garage(bay.clone()));
        assert!(!g.rows().is_empty());
        if bay == Bay::Custom {
            for (index, category) in g.rows().into_iter().enumerate() {
                let Cmd::Open(parts) = category.cmd else {
                    panic!("Missing part page")
                };
                choose(g, index, parts);
                assert!(g
                    .rows()
                    .iter()
                    .all(|r| r.preview.is_some() && r.shot.is_some()));
                g.nav(Nav::Back);
                assert_eq!(g.focus, index);
            }
        }
        g.nav(Nav::Back);
    }
    Ok(())
}

fn progression(g: &mut Game) -> Result<(), String> {
    g.execute(Cmd::Tab(2));
    choose(g, 1, Page::Rivals);
    assert_eq!(g.rows().len(), 15);
    for (i, row) in g.rows().into_iter().enumerate() {
        let Cmd::Open(Page::Rival(rank)) = row.cmd else {
            panic!("Missing rival")
        };
        choose(g, i, Page::Rival(rank));
        locked(g, 0);
        assert_eq!(g.preview(g.rows().first()), row.preview.unwrap());
        g.nav(Nav::Back);
        assert_eq!(g.focus, i);
    }
    g.nav(Nav::Back);
    choose(g, 2, Page::Goals);
    assert!(!g.rows().is_empty());
    g.nav(Nav::Back);
    g.nav(Nav::NextTab);
    for (i, page) in [
        Page::Stats(false),
        Page::Won,
        Page::Cars,
        Page::Stats(true),
        Page::Challenges,
        Page::Inbox,
    ]
    .into_iter()
    .enumerate()
    {
        choose(g, i, page.clone());
        if page == Page::Inbox {
            let Cmd::Read(id) = g.rows()[0].cmd else {
                panic!("No message")
            };
            choose(g, 0, Page::Letter(id));
            assert!(g.profile.read_messages.contains(&id));
            g.nav(Nav::Back);
        }
        if page == Page::Challenges {
            let rows = g.rows();
            locked(g, rows.iter().position(|r| !r.enabled).unwrap());
            choose(g, rows.len() - 1, Page::Code);
            let (n, code) = g
                .book
                .data
                .challenges
                .iter()
                .find_map(|c| match &c.access {
                    ChallengeAccess::Code(k) => Some((c.number, k.clone())),
                    _ => None,
                })
                .unwrap();
            for c in code.chars() {
                g.execute(Cmd::Letter(c));
            }
            g.key(KeyCode::Enter, None, true, false);
            assert!(g.profile.unlocked(&g.book, n));
            assert_eq!(g.page, Page::Challenges);
        }
        g.nav(Nav::Back);
    }
    // Simulate prerequisites and race outcomes through the installed M11
    // fixtures. Every reward still goes through the real modal and slot.
    for rank in (1..=15).rev() {
        assert_eq!(g.profile.rank, rank);
        let mut p = g.profile.clone();
        for _ in 0..64 {
            if p.ready(g.book.rank(rank).unwrap()) {
                break;
            }
            p = p.simulate_next(&g.book)?;
        }
        g.commit(p, None)?;
        g.hub();
        g.execute(Cmd::Tab(2));
        choose(g, 0, Page::Rival(rank));
        assert!(g.rows()[0].enabled);
        let mut p = g.profile.clone();
        for id in &g.book.rank(rank).unwrap().showdown {
            assert_eq!(p.launch(&g.book, Activity::Story)?.event.as_ref(), Some(id));
            p = p.simulate_next(&g.book)?;
        }
        g.commit(p, None)?;
        g.hub();
        if rank == 1 {
            break;
        }
        assert_eq!(g.page, Page::Rewards);
        let rows = g.rows();
        let pink = rows.iter().position(|r| {
            matches!(r.cmd, Cmd::Action(Action::Choose(k))
            if g.book.rank(rank).unwrap().rewards[k] == Reward::PinkSlip)
        });
        let first = pink.unwrap_or(0);
        let cars = g.profile.cars.len();
        confirm(g, first);
        assert_eq!(g.profile.cars.len(), cars + usize::from(pink.is_some()));
        locked(g, first);
        confirm(g, (first + 1) % rows.len());
        assert_eq!(g.profile.rewards[&rank].len(), 2);
    }
    assert_eq!(g.profile.stage, Stage::Escape);
    g.commit(g.profile.simulate_next(&g.book)?, None)?;
    assert_eq!(g.profile.stage, Stage::Complete);
    Ok(())
}

#[test]
#[ignore = "requires the installed career, vehicle and world data"]
fn installed_standalone_navigation() -> Result<(), String> {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(|| {
            let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("Set NFS_MW_ROOT")?);
            let dir =
                std::env::temp_dir().join(format!("rockport-navigation-{}", uuid::Uuid::new_v4()));
            fs::create_dir(&dir).map_err(|e| e.to_string())?;
            let temp = TemporaryProfiles(dir);
            let mut g = Game::new_in(root.clone(), temp.0.clone())?;
            let ctx = egui::Context::default();
            let mut skin = ui::Skin::new(&ctx, &root);
            assert_eq!(g.page, Page::Main);
            assert_eq!(g.focus, 1);
            g.time = 1.;
            check_targets(&g, &ctx, &mut skin);
            locked(&mut g, 0);
            choose(&mut g, 2, Page::Name(true));
            g.nav(Nav::Back);
            choose(&mut g, 3, Page::Quick);
            assert!(!g.rows().is_empty());
            for row in g.rows() {
                let Cmd::Run(a) = row.cmd else {
                    panic!("Missing exhibition")
                };
                assert_eq!(g.profile.simulate(&g.book, a, true, None)?, g.profile);
            }
            g.nav(Nav::Back);
            choose(&mut g, 4, Page::Settings(0));
            let before = g.rows()[0].value.clone();
            g.nav(Nav::Right);
            let difficulty = g.rows()[0].value.clone();
            assert_ne!(before, difficulty);
            for i in 0..settings::CATEGORIES.len() {
                assert_eq!(g.page, Page::Settings(i));
                let n = g.rows().len();
                assert!(n > 0);
                for j in 0..n {
                    assert_eq!(g.focus, j);
                    g.nav(Nav::Down);
                }
                g.nav(Nav::NextTab);
            }
            g.nav(Nav::Back);
            assert_eq!(g.focus, 4);
            assert!(matches!(g.rows()[5].cmd, Cmd::Credits));
            g.nav(Nav::Back);
            g.nav(Nav::Select);
            assert!(!g.exit);
            first_drive(&mut g)?;
            map_and_garage(&mut g, &ctx)?;
            for i in 0..menu::TABS.len() {
                g.execute(Cmd::Tab(i));
                g.time += 1.;
                check_targets(&g, &ctx, &mut skin);
            }
            progression(&mut g)?;
            let saved = g.profile.clone();
            g.execute(Cmd::Home);
            confirm(&mut g, 6);
            assert!(g.exit);
            drop(g);
            let mut reopened = Game::new_in(root, temp.0.clone())?;
            assert_eq!(reopened.focus, 0);
            assert_eq!(reopened.profile, saved);
            assert_eq!(reopened.settings.rows(0)[0].value, difficulty);
            choose(&mut reopened, 0, Page::Profiles(false));
            choose(&mut reopened, 0, Page::Hub(0));
            assert_eq!(reopened.profile, saved);
            Ok(())
        })
        .map_err(|e| e.to_string())?
        .join()
        .unwrap()
}
