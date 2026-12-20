use super::*;
use nfsmw_render::Driver;
use std::path::PathBuf;
mod workshop;
fn root() -> PathBuf {
    std::env::var_os("NFS_MW_ROOT")
        .expect("set NFS_MW_ROOT")
        .into()
}

#[test]
fn rejects_path_components() {
    for name in [
        "",
        "../other",
        "a:b",
        "C:\\temp",
        "name.json",
        "α",
        "a/b",
        "..",
    ] {
        assert!(Slot::new(Path::new("."), name).is_err());
    }
}

#[test]
#[ignore = "requires local game data"]
fn installed_multi_chase_settlement() -> Result<(), String> {
    let b = Book::load(&root())?;
    let p = Profile::fixture(&b, Stage::Open, 15)?;
    let race = Activity::Race(b.rank(15).unwrap().races[0].clone());
    let mut trial = p.launch(&b, race.clone())?;
    let pursuit = Status {
        active: true,
        ..Default::default()
    };
    let escape = Status {
        summary: Some(Phase::Escaped),
        seconds: 65,
        elapsed: 65.,
        peak_heat: 2,
        vehicle_heat: 1.8,
        bounty: 1220,
        roadblocks: 1,
        ..Default::default()
    };
    let bust = Status {
        summary: Some(Phase::Busted),
        fine: 100,
        ..Default::default()
    };
    // Even two escapes with identical stats are separate incidents. The
    // retained HUD summary on subsequent ticks belongs to the same incident.
    let mut expected = p.clone();
    for _ in 0..2 {
        trial.observe_pursuit(pursuit);
        trial.observe_pursuit(escape);
        trial.observe_pursuit(Status { summary_age: 1., ..escape });
        assert!(trial.report.is_none());
        expected = expected.simulate(&b, Activity::Roam(None), true, Some(escape))?;
    }
    trial.observe_pursuit(pursuit);
    trial.observe_pursuit(bust);
    let next = p.settle(&b, &trial)?;
    assert_eq!(next, expected.simulate(&b, race, false, Some(bust))?);
    assert_eq!(next.stats.escapes, 2);
    assert_eq!(next.stats.arrests, 1);
    assert_eq!(next.stats.pursuit_seconds, 130);

    // Continuing the same drive must not bank its previous checkpoint again.
    let mut roam = expected.launch(&b, Activity::Roam(None))?;
    roam.after_escape();
    roam.observe_pursuit(escape);
    roam.observe_pursuit(pursuit);
    roam.observe_pursuit(bust);
    assert_eq!(expected.settle(&b, &roam)?.stats.escapes, 2);
    Ok(())
}

#[test]
#[ignore = "requires local game data"]
fn installed_full_progression() -> Result<(), String> {
    let b = Book::load(&root())?;
    let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let mut slot = Slot::new(&dir, "Player")?;
    let mut p = Profile::new(&b, "Player".into(), 7);
    slot.save(&b, &p)?;
    let mut conflict = Slot::new(&dir, "Player")?;
    assert!(conflict.save(&b, &p).is_err());
    let stale = conflict.load(&b)?;
    let mut steps = 0;
    let mut showdowns = 0;
    let mut stages = Vec::new();
    let mut entered = Vec::new();
    for id in &b.data.intro {
        eprintln!("Intro {id}: ${} {:?}", b.races[id].cash, b.races[id].cars());
    }
    for r in &b.data.ranks {
        eprintln!(
            "#{} {} {}/{}/{} heat={} {:?} {:?}",
            r.rank, r.name, r.wins, r.milestones, r.bounty, r.heat, r.rewards, r.unlocks
        );
    }
    for s in &b.data.sites {
        eprintln!("Site {} {:?} {}", s.id, s.kind, s.rank);
    }
    while p.stage != Stage::Complete && steps < 512 {
        match &p.stage {
            Stage::Intro(_) | Stage::Showdown(_) | Stage::Escape => {
                p.launch(&b, Activity::Story)?.document(&b, true)?;
                if matches!(p.stage, Stage::Showdown(_)) {
                    showdowns += 1;
                }
            }
            Stage::Dealer => {
                assert_eq!(p.cash, 30000);
                assert!(p.cars.is_empty());
            }
            Stage::Open => {
                let r = b.rank(p.rank).unwrap();
                if !entered.contains(&p.rank) {
                    assert!(p.launch(&b, Activity::Story).is_err());
                    entered.push(p.rank);
                    for key in &r.races {
                        p.launch(&b, Activity::Race(key.clone()))?
                            .document(&b, true)?;
                    }
                    for o in &r.objectives {
                        p.launch(&b, Activity::Objective(o.id.clone()))?
                            .document(&b, true)?;
                    }
                }
                if p.ready(r) {
                    p.launch(&b, Activity::Story)?.document(&b, true)?;
                    let loss = p.simulate(&b, Activity::Story, false, None)?;
                    assert_eq!(loss.stage, Stage::Open);
                    assert_eq!(loss.cash, p.cash);
                    showdowns += 1;
                }
            }
            Stage::Markers(v) => {
                if let Some(&i) = v.first() {
                    assert!(p.act(&b, Action::Choose(i)).is_err())
                } else {
                    stages.push(p.rank);
                }
            }
            _ => return Err("Unexpected stage".into()),
        }
        let next = p.simulate_next(&b)?;
        slot.save(&b, &next)?;
        p = slot.load(&b)?;
        assert_eq!(next, p);
        steps += 1;
    }
    assert_eq!(entered, (1..=15).rev().collect::<Vec<_>>());
    assert_eq!(stages.len(), 14);
    assert_eq!(showdowns, 37);
    assert_eq!(p.stage, Stage::Complete);
    assert_eq!(
        p.current().unwrap().model,
        rockport_assets::vehicles::RACE_BMW.name
    );
    assert!(!conflict.save(&b, &stale).is_ok());
    eprintln!(
        "Career {steps} saved transitions, {showdowns} showdowns, {} won events",
        p.won.len()
    );
    for c in &b.data.challenges {
        if let ChallengeAccess::Code(key) = &c.access {
            assert!(!p.unlocked(&b, c.number));
            p = p.act(&b, Action::Unlock(key.clone()))?;
        }
        {
            let a = Activity::Challenge(c.number);
            let t = p.launch(&b, a.clone())?;
            t.document(&b, true)?;
            let next = p.simulate(&b, a, true, None)?;
            assert_eq!(next.cash, p.cash);
            assert_eq!(next.cars, p.cars);
            p = next;
        }
    }
    assert_eq!(p.challenges.len(), 70);
    assert!(p.bonus_unlocked(&b, BonusCondition::Series));
    assert!(p.bonus_unlocked(&b, BonusCondition::Challenge(68)));
    assert!(!p.bonus_unlocked(&b, BonusCondition::Completion));
    let file = dir.join("profile-player.json");
    let bytes = std::fs::read(&file).unwrap();
    for field in ["version", "checksum"] {
        let mut json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        json[field] = if field == "version" {
            serde_json::json!(99)
        } else {
            serde_json::json!("damaged")
        };
        let corrupt = serde_json::to_vec(&json).unwrap();
        std::fs::write(&file, &corrupt).unwrap();
        assert!(slot.load(&b).is_err());
        assert!(slot.save(&b, &p).is_err());
        assert_eq!(std::fs::read(&file).unwrap(), corrupt);
    }
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}

#[test]
#[ignore = "requires local game data"]
fn installed_incidents_and_rewards() -> Result<(), String> {
    let b = Book::load(&root())?;
    let mut p = Profile::fixture(&b, Stage::Open, 15)?;
    let id = &b.data.ranks[0].races[0];
    let a = Activity::Race(id.clone());
    let win = p.simulate(&b, a.clone(), true, None)?;
    let replay = win.simulate(&b, a, true, None)?;
    assert_eq!(win.cash, replay.cash);
    assert_eq!(win.won, replay.won);
    let arrest = |p: &Profile, fine| {
        p.simulate(
            &b,
            Activity::Roam(None),
            false,
            Some(Status {
                summary: Some(Phase::Busted),
                fine,
                bounty: 100000,
                ..Default::default()
            }),
        )
    };
    assert_eq!(arrest(&p, 100000)?.stage, Stage::Failed);
    p.cash = 100000;
    let model = p.current().unwrap().model.clone();
    p = p.act(&b, Action::Purchase(model))?;
    for _ in 0..3 {
        p = arrest(&p, 500)?;
    }
    assert_eq!(p.stats.bounty, 0);
    assert_eq!(p.stats.fines, 1500);
    assert_eq!(p.active, 0);
    assert!(p.act(&b, Action::Select(1)).is_err());
    assert!(!p.act(&b, Action::Release(1))?.cars[1].held());
    let markers = Profile::fixture(&b, Stage::Markers(Vec::new()), 15)?;
    let r = b.rank(15).unwrap();
    let index = r
        .rewards
        .iter()
        .position(|m| m == &Reward::PinkSlip)
        .unwrap();
    let pink = markers.act(&b, Action::Choose(index))?;
    assert_eq!(pink.cars.last().unwrap().preset.as_ref(), Some(&r.preset));
    assert!(pink.act(&b, Action::Choose(index)).is_err());
    Ok(())
}

#[test]
#[ignore = "requires streaming original assets"]
fn installed_drive_intro() -> Result<(), Box<dyn std::error::Error>> {
    let root = root();
    let b = Book::load(&root)?;
    let i = std::env::var("ROCKPORT_TEST_INTRO")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(0);
    let mut p = Profile::fixture(&b, Stage::Intro(i), 15)?;
    if let Ok(rank) = std::env::var("ROCKPORT_TEST_RIVAL") {
        p = Profile::fixture(&b, Stage::Open, rank.parse()?)?;
        let r = b.rank(p.rank).unwrap();
        while !p.ready(r) {
            p = p.simulate_next(&b)?;
        }
        if let Ok(model) = std::env::var("ROCKPORT_TEST_CAR") {
            p = p.act(&b, Action::Purchase(model))?;
        }
        let round = std::env::var("ROCKPORT_TEST_ROUND")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(1);
        assert!((1..=r.showdown.len()).contains(&round));
        for _ in 1..round {
            p = p.simulate_next(&b)?;
        }
    }
    let mut trial = p.launch(&b, Activity::Story)?;
    eprintln!("Driving {:?} in {}", trial.event, trial.ride.model);
    let doc = trial.document(&b, true)?;
    let mut drive = crate::project::prepare(
        &root,
        &doc,
        &rockport_assets::catalog::Catalog { entries: vec![] },
    )?
    .driver;
    drive.attach_career(&trial)?;
    let mut pilot = racing::tests::Pilot::new(&root)?;
    let start = std::time::Instant::now();
    let mut slow = 0;
    let mut stopped = 0;
    let mut backing = 0;
    let mut departure = 0;
    let mut follow_map = 0;
    for tick in 0..120 * 720 {
        if tick % 12 == 0 {
            drive.headless_stream_poll();
            while !drive.streaming_ready() {
                if start.elapsed().as_secs() > 420 {
                    return Err("Streaming deadline".into());
                }
                std::thread::sleep(std::time::Duration::from_millis(2));
                drive.headless_stream_poll();
            }
        }
        let mut input = pilot.field_controls(&drive);
        // The line planner can leave a player car coasting on a steep grade.
        // Use only ordinary player pedals and steering to attempt recovery.
        if tick > 720 && !trial.status.active {
            let speed = drive.vehicle.state.speed.abs();
            slow = if speed < 4.5 { slow + 1 } else { 0 };
            stopped = if speed < 1.2 { stopped + 1 } else { 0 };
            if slow > 180 && stopped == 0 {
                follow_map = 720;
            }
            if follow_map > 0 {
                follow_map -= 1;
                if let Some([x, z]) = drive.hud_frame().map.and_then(|m| m.course[1]) {
                    let v = drive.vehicle.state;
                    let nose = nfsmw_vehicle::forward(v.yaw);
                    let aim = glam::Vec3::new(x, v.position.y, z) - v.position;
                    input.steering = (nose.cross(aim).y.atan2(nose.dot(aim)) * 2.25).clamp(-1., 1.);
                    if speed < 12. {
                        input.throttle = 1.;
                        input.brake = 0.;
                    }
                }
            }
            if stopped > 360 && departure == 0 && backing == 0 {
                backing = 265;
                stopped = 0;
                eprintln!(
                    "Backing out at {:?}, steering {}, gear {}",
                    trial.position, input.steering, drive.vehicle.state.gear
                );
            }
            if backing > 0 {
                backing -= 1;
                input.throttle = 0.;
                input.brake = 1.;
                input.steering = if backing > 150 {
                    0.
                } else {
                    -input.steering.signum() * 0.6
                };
                departure = 175;
            } else if departure > 0 || slow > 180 {
                if departure > 0 {
                    departure -= 1;
                }
                input.throttle = 1.;
                input.brake = 0.;
                input.handbrake = false;
            }
        }
        drive.step(input, nfsmw_vehicle::FIXED_DT);
        trial.tick(&mut drive);
        if tick % 1200 == 0 || trial.report.is_some() {
            let s = drive.race_status().unwrap();
            eprintln!(
                "{:.2}s {} {:.1} m {} km/h  {:?}  chase={}  call={}",
                s.elapsed,
                s.phase,
                s.participants[0].distance,
                trial.speed,
                trial.position,
                trial.status.active,
                trial.called
            );
        }
        if trial.report.is_some() {
            break;
        }
    }
    assert!(drive.race_status().unwrap().participants[0].distance > 100.);
    eprintln!("Outcome {:?}", trial.report);
    let next = p.settle(&b, &trial)?;
    eprintln!("Next stage {:?}", next.stage);
    if trial.report.as_ref().unwrap().won {
        assert_ne!(next.stage, p.stage);
    } else {
        assert_eq!(next.rank, p.rank);
        assert!(!matches!(next.stage, Stage::Markers(_) | Stage::Escape));
    }
    Ok(())
}

#[test]
#[ignore = "requires local game data"]
fn installed_thresholds_and_shop() -> Result<(), String> {
    let b = Book::load(&root())?;
    for o in b.data.ranks.iter().flat_map(|r| &r.objectives).chain(
        b.data
            .challenges
            .iter()
            .filter_map(|c| c.objective.as_ref()),
    ) {
        let mut low = Status::default();
        let mut equal = Status::default();
        for (s, n) in [(&mut low, o.target - 1), (&mut equal, o.target)] {
            s.seconds = n;
            s.elapsed = n as f32;
            s.cost_to_state = n;
            s.bounty = n;
            s.damaged = n;
            s.roadblocks = n;
            s.spikes = n;
            s.infractions = n;
        }
        assert_eq!(
            trial::met(o, low),
            o.kind == ObjectiveKind::EvasionTime,
            "{}",
            o.id
        );
        assert_eq!(
            trial::met(o, equal),
            !matches!(o.kind, ObjectiveKind::EvasionTime | ObjectiveKind::Speed),
            "{}",
            o.id
        );
    }
    let mut p = Profile::fixture(&b, Stage::Open, 15)?;
    let car = b
        .cars
        .iter()
        .find(|c| c.model == p.current().unwrap().model)
        .unwrap();
    let v = &car.store[0];
    let purchase = Action::BuyVisual(v.part.clone(), v.key);
    assert!(p.act(&b, purchase.clone()).is_err());
    assert!(p
        .launch(&b, Activity::Race(b.rank(1).unwrap().races[0].clone()))
        .is_err());
    while p.rank > 1 {
        p = p.simulate_next(&b)?;
    }
    let q = p.act(&b, purchase.clone())?;
    assert_eq!(q.cash + u64::from(v.price), p.cash);
    assert!(q.act(&b, purchase).is_err());
    let u = car
        .upgrades
        .iter()
        .find(|u| p.can_install(&b, &u.part, u.level))
        .unwrap();
    let r = q.act(&b, Action::Install(u.part.clone(), u.level))?;
    assert_eq!(r.cash + u64::from(u.price), q.cash);
    let mut bad = r.clone();
    bad.cars[0].visuals.insert("paint".into(), u32::MAX);
    assert!(bad.validate(&b).is_err());
    let d = r.launch(&b, Activity::Roam(None))?.document(&b, true)?;
    let settings: crate::garage::Selection =
        serde_json::from_value(d.project.extra[crate::garage::FIELD].clone())
            .map_err(|e| e.to_string())?;
    settings.load(&root()).map_err(|e| e.to_string())?;
    Ok(())
}

#[test]
#[ignore = "requires streaming original assets"]
fn installed_pursuit_launches() -> Result<(), Box<dyn std::error::Error>> {
    let root = root();
    let b = Book::load(&root)?;
    let p = Profile::fixture(&b, Stage::Open, 15)?;
    let f = Profile::fixture(&b, Stage::Escape, 0)?;
    let a = Activity::Objective(b.data.ranks[0].objectives[0].id.clone());
    for (profile, task) in [
        (&p, a),
        (&p, Activity::Challenge(2)),
        (&p, Activity::Challenge(70)),
        (&f, Activity::Story),
    ] {
        let mut trial = profile.launch(&b, task)?;
        let doc = trial.document(&b, true)?;
        eprintln!(
            "Preparing {:?} {} Heat {}/{}",
            trial.activity, trial.ride.model, trial.heat, trial.cap
        );
        let mut drive = crate::project::prepare(
            &root,
            &doc,
            &rockport_assets::catalog::Catalog { entries: vec![] },
        )?
        .driver;
        drive.attach_career(&trial)?;
        let start = std::time::Instant::now();
        for tick in 0..120 * 30 {
            if tick % 12 == 0 {
                drive.headless_stream_poll();
                while !drive.streaming_ready() {
                    if start.elapsed().as_secs() > 240 {
                        return Err("Streaming deadline".into());
                    }
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    drive.headless_stream_poll();
                }
            }
            drive.step(
                nfsmw_render::DrivingInput {
                    throttle: 1.,
                    ..Default::default()
                },
                nfsmw_vehicle::FIXED_DT,
            );
            trial.tick(&mut drive);
            if tick % 120 == 0 {
                eprintln!(
                    "{}s  {} km/h  patrols {}  chase {}",
                    tick / 120,
                    trial.speed,
                    drive.ambient_police_status().unwrap().spawned,
                    trial.status.active
                );
            }
            if trial.status.active && trial.status.seconds >= 2 || trial.report.is_some() {
                break;
            }
        }
        assert!(trial.status.active || trial.status.summary.is_some());
        assert!(trial.status.peak_heat >= trial.heat);
        assert!(trial.position.is_finite());
    }
    Ok(())
}
