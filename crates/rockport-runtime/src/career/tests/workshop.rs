use super::*;

#[test]
fn shop_names_follow_the_top_of_each_class() {
    assert_eq!(
        [0, 1, 2, 3, 4, 7].map(|n| package_name("engine", n)),
        ["Stock", "Race", "Pro", "Super Pro", "Ultimate", "Junkman"]
    );
    assert_eq!(
        [1, 2, 3].map(|n| package_name("nitrous", n)),
        ["Pro", "Super Pro", "Ultimate"]
    );
    assert_eq!(package_name("tires", 4), "Unavailable");
}

#[test]
fn neutral_settings_preserve_existing_slot_bytes() {
    let previous = r#"{"model":"GTI","preset":null,"upgrades":{"engine":1},"visuals":{},"strikes":0,"limit":3,"heat":1.0,"final_drive":"Tall"}"#;
    let ride: Ride = serde_json::from_str(previous).unwrap();
    assert!(ride.junkman.is_empty());
    assert_eq!(ride.tuning, Tuning::default());
    assert_eq!(serde_json::to_string(&ride).unwrap(), previous);
}

#[test]
fn sliders_follow_the_fitted_parts() {
    let mut ride = Ride::new("PUNTO", None);
    let mut car = Car {
        model: ride.model.clone(),
        price: 27_000,
        unlock: 16,
        stock_induction: false,
        upgrades: vec![],
        visuals: vec![],
        store: vec![],
    };
    for (field, part) in [
        ("steering", "chassis"),
        ("handling", "chassis"),
        ("ride_height", "chassis"),
        ("aerodynamics", "chassis"),
        ("brakes", "brakes"),
        ("turbo", "induction"),
        ("nitrous", "nitrous"),
    ] {
        assert!(!ride.can_tune(&car, field));
        ride.upgrades.insert(part.into(), 1);
        assert!(ride.can_tune(&car, field));
        ride.upgrades.clear();
    }
    ride.junkman.insert("chassis".into());
    assert!(!ride.can_tune(&car, "steering"));
    assert!(!ride.can_tune(&car, "turbo"));
    assert!(!ride.can_tune(&car, "unknown"));
    car.stock_induction = true;
    assert!(!ride.can_tune(&car, "turbo"));
    for n in [i8::MIN, -6, 6, i8::MAX] {
        assert!(!Tuning {
            brakes: n,
            ..Default::default()
        }
        .valid());
    }
}

#[test]
#[ignore = "requires local game data"]
fn installed_car_lot_and_sale() -> Result<(), String> {
    let b = Book::load(&root())?;
    let dealer = Profile::fixture(&b, Stage::Dealer, 15)?;
    let buy = |id: &str| Action::Purchase(id.into());
    assert!(dealer.act(&b, buy("GTI")).is_err()); // offered but unaffordable
    let mut p = dealer.act(&b, buy("COBALTSS"))?;
    assert_eq!(p.cash, 4000);
    assert!(p.act(&b, Action::Sell(0)).is_err());
    assert!(p.act(&b, Action::Sell(usize::MAX)).is_err());
    p.cash = 1_000_000;
    // Follow the actual progression, using a high test balance to isolate
    // the unlock rule. Purchasing on a candidate leaves the sweep unchanged.
    let mut rank = p.clone();
    let mut purchased = BTreeSet::new();
    for _ in 0..512 {
        if matches!(rank.stage, Stage::Open | Stage::Complete) {
            for car in &b.cars {
                let candidate = rank.act(&b, buy(&car.model));
                if rank.rank >= car.unlock {
                    assert!(candidate.is_err(), "{} at #{}", car.model, rank.rank);
                } else if purchased.insert(&car.model) {
                    let next = candidate?;
                    assert_eq!(next.cash + u64::from(car.price), rank.cash);
                    assert_eq!(next.current().unwrap().model, car.model);
                    assert_eq!(next.sale_price(&b, next.active)?, car.price / 2);
                }
            }
        }
        if rank.stage == Stage::Complete {
            break;
        }
        rank = rank.simulate_next(&b)?;
    }
    assert_eq!(rank.stage, Stage::Complete);
    assert_eq!(purchased.len(), 32);
    p = p.act(&b, buy("GTI"))?;
    p.cars[0].strikes = p.cars[0].limit;
    assert!(p.act(&b, Action::Sell(0)).is_err());
    assert!(p.act(&b, Action::Sell(1)).is_err());
    p = p.act(&b, Action::Release(0))?.act(&b, buy("PUNTO"))?;
    let active = p.current().cloned();
    let sold = p.act(&b, Action::Sell(0))?;
    assert_eq!(sold.current(), active.as_ref());
    assert_eq!(sold.active, 1);
    assert_eq!(sold.cash, p.cash + 13_000);
    assert_eq!(sold.stats.earnings, p.stats.earnings + 13_000);
    let mut one = sold.act(&b, Action::Sell(sold.active))?;
    assert_eq!(one.cash, sold.cash + 13_500);
    assert_eq!(one.current().unwrap().model, "GTI");
    let rival = b.rank(15).unwrap();
    one.cars.push(Ride::new(&rival.model, Some(&rival.preset)));
    for _ in 1..DEALER_CAPACITY {
        one = one.act(&b, buy("IS300"))?;
    }
    assert!(one.lot_full());
    assert!(one.act(&b, buy("GTI")).is_err());
    assert!(one.act(&b, Action::Sell(1))?.lot_full());
    assert!(!one.act(&b, Action::Sell(0))?.lot_full());
    Ok(())
}

#[test]
#[ignore = "requires local game data"]
fn installed_junkman_tuning_and_reload() -> Result<(), String> {
    let b = Book::load(&root())?;
    assert_eq!(
        [1, 2, 3].map(|n| b.part_unlock("nitrous", n)),
        [Some(14), Some(10), Some(5)]
    );
    let mut p = Profile::fixture(&b, Stage::Markers(vec![]), 15)?;
    let rival = b.rank(15).unwrap();
    let pick = |reward| Action::Choose(rival.rewards.iter().position(|r| r == &reward).unwrap());
    p = p
        .act(&b, pick(Reward::Part("brakes".into())))?
        .act(&b, pick(Reward::PinkSlip))?;
    assert_eq!(p.rank, 14);
    assert!(p.act(&b, Action::Install("nitrous".into(), 1)).is_err());
    assert!(p
        .act(
            &b,
            Action::Adjust(Tuning {
                brakes: 1,
                ..Default::default()
            })
        )
        .is_err());
    let early = p.act(&b, Action::UsePart(0))?;
    assert_eq!(early.cash, p.cash);
    assert!(early.parts.is_empty());
    assert!(early.current().unwrap().upgrades.is_empty());
    assert!(early.current().unwrap().junkman.contains("brakes"));
    p = early.act(&b, Action::Install("brakes".into(), 1))?;
    assert!(p.current().unwrap().junkman.contains("brakes"));
    while p.rank > 1 {
        p = p.simulate_next(&b)?;
    }
    let challenge = b.data.challenges.iter().find(|c| c.unique_parts).unwrap();
    let ChallengeAccess::Code(key) = &challenge.access else {
        unreachable!()
    };
    let activity = Activity::Challenge(challenge.number);
    p = p.act(&b, Action::Unlock(key.clone()))?;
    let before = p.parts.len();
    p = p.simulate(&b, activity.clone(), true, None)?;
    assert_eq!(p.parts.len(), before + 7);
    assert_eq!(p.simulate(&b, activity, true, None)?.parts, p.parts);
    let marker =
        |p: &Profile, part: &str| Action::UsePart(p.parts.iter().position(|x| x == part).unwrap());
    for part in ["nitrous", "brakes"] {
        assert!(p.act(&b, marker(&p, part)).is_err());
    }
    assert!(p.act(&b, marker(&p, "induction")).is_ok()); // Cobalt SS supercharger
    let punto = p.act(&b, Action::Purchase("PUNTO".into()))?;
    assert!(punto.act(&b, marker(&punto, "induction")).is_err());
    let stock = b
        .cars
        .iter()
        .find(|c| c.model == p.current().unwrap().model)
        .unwrap();
    for part in [
        "engine",
        "transmission",
        "chassis",
        "brakes",
        "tires",
        "nitrous",
        "induction",
    ] {
        let top = stock
            .upgrades
            .iter()
            .filter(|u| u.part == part)
            .max_by_key(|u| u.level)
            .unwrap();
        let next = p.act(&b, Action::Install(part.into(), top.level))?;
        assert_eq!(next.cash + u64::from(top.price), p.cash);
        assert!(next
            .act(&b, Action::Install(part.into(), top.level))
            .is_err());
        p = next;
        if part != "brakes" {
            let unique = p.act(&b, marker(&p, part))?;
            assert_eq!(unique.cash, p.cash);
            assert_eq!(
                unique.current().unwrap().upgrades,
                p.current().unwrap().upgrades
            );
            p = unique;
        }
    }
    assert_eq!(p.current().unwrap().junkman.len(), 7);
    assert_eq!(p.sale_price(&b, p.active)?, stock.price / 2);
    let tuning = Tuning {
        steering: -5,
        handling: 5,
        brakes: 2,
        ride_height: -2,
        aerodynamics: 3,
        nitrous: -4,
        turbo: 1,
    };
    assert!(p
        .act(&b, Action::Adjust(Tuning { turbo: 6, ..tuning }))
        .is_err());
    let tuned = p.act(&b, Action::Adjust(tuning))?;
    assert_eq!(tuned.cash, p.cash);
    assert_eq!(tuned.act(&b, Action::Adjust(Tuning::default()))?, p);
    let dir = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let mut slot = Slot::new(&dir, &p.name)?;
    slot.save(&b, &tuned)?;
    let mut bad = tuned.clone();
    bad.cars[bad.active].junkman.insert("invalid".into());
    assert!(slot.save(&b, &bad).is_err());
    let restored = Slot::new(&dir, &p.name)?.load(&b)?;
    assert_eq!(restored, tuned);
    assert_eq!(
        restored
            .act(&b, Action::Select(1))?
            .current()
            .unwrap()
            .tuning,
        Tuning::default()
    );
    let race = Activity::Race(b.rank(1).unwrap().races[0].clone());
    for activity in [Activity::Roam(None), race] {
        let doc = restored.launch(&b, activity)?.document(&b, true)?;
        let vehicle = &doc.project.extra[crate::garage::FIELD];
        assert_eq!(vehicle["tuning"], serde_json::json!(tuning));
        assert_eq!(
            vehicle["junkman"],
            serde_json::json!(restored.current().unwrap().junkman)
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}
