use super::*;
use std::{fs, path::Path};

#[test]
fn hud_clock_freezes_on_finish_but_ticket_and_summary_age_continue() {
    let mut c = Career::default();
    c.begin(Reason::WitnessedCollision);
    assert!(c.status().ticket_age.is_infinite());
    c.traffic_hit();
    c.observe(1.25, 1., 100, 10., true);
    c.traffic_hit();
    assert_eq!(c.status().ticket_age, 1.25, "a repeat never restarts a ticket alert");
    c.sidewalk();
    assert_eq!(c.status().ticket_age, 0.);
    assert_eq!(c.status().infraction_bits, 0x90);
    c.observe(0.25, 1., 100, 10., true);
    c.finish(Phase::Busted);
    c.tick(0.5);
    let status = c.status();
    assert_eq!(status.elapsed, 1.5);
    assert_eq!(status.ticket_age, 0.75);
    assert_eq!(status.summary_age, 0.5);
    c.tick(SUMMARY_SECONDS);
    assert_eq!(c.status().infraction_bits, 0);
    assert_eq!(c.status().summary_age, 0.);
}

#[test]
fn witnessed_driving_and_contacts_are_debounced() {
    let mut c = Career::default();
    c.traffic_hit();
    c.police_hit();
    c.disabled();
    assert_eq!(c.status().cost_to_state, 0);
    c.begin(Reason::WitnessedCollision);
    c.traffic_hit();
    c.observe(60., 2., 500, 60., false);
    assert_eq!(c.status().infractions, 1);
    assert_eq!(c.status().bounty, 0);
    c.prop_values.insert(12, 25);
    for _ in 0..20 {
        c.observe(0.5, 2., 500, 90., true);
        c.sidewalk();
        c.prop_contact(42, 12);
        c.police_hit();
    }
    c.prop_contact(43, 12);
    c.lost_contact();
    c.lost_contact();
    let s = c.status();
    assert_eq!(s.infractions, 8);
    assert_eq!(s.cost_to_state, 2_000 + 500 + 2 * 25);
    assert_eq!(s.seconds, 70);
    assert_eq!(s.bounty, 500);
    c.observe(1., 2., 500, 0., true);
    c.police_hit();
    assert_eq!(c.status().cost_to_state, 3_050);
    assert_eq!(c.status().infractions, 8);
}

#[test]
fn observed_speed_thresholds_are_strict_and_independent() {
    let mut c = Career::default();
    c.begin(Reason::WitnessedCollision);
    for (speed, count) in [(67., 0), (80.5, 1), (89.4, 2), (90., 3), (91., 3)] {
        c.observe(0.1, 1., 100, speed, true);
        assert_eq!(c.status().infractions, count);
    }
}

#[test]
fn escape_banks_once_and_objectives_are_not_repeatable() {
    let mut c = Career::default();
    let escape = |c: &mut Career| {
        c.begin(Reason::WitnessedSpeeding);
        c.observe(60., 5.3, 25_000, 90., true);
        c.traffic_hit();
        c.dodged(true);
        c.dodged(false);
        c.disabled();
        c.disabled();
        assert_eq!(c.status().bounty, 50_000 + 750 + 150_000);
        assert_eq!(c.finish(Phase::Escaped), 5.3);
        assert_eq!(c.status().summary, Some(Phase::Escaped));
        c.status()
    };
    let s = escape(&mut c);
    assert_eq!(s.milestones, 7);
    assert_eq!((s.roadblocks, s.spikes, s.disabled), (2, 1, 2));
    assert_eq!(s.total_bounty, u64::from(s.bounty));
    assert!(s.cash > 5_000);
    assert_eq!(s.cash - 5_000, i64::from(s.reward));
    c.finish(Phase::Busted);
    assert_eq!(c.status().cash, s.cash);
    assert_eq!(c.status().strikes, 0);
    c.tick(12.);
    assert_eq!(c.status().summary, None);
    let repeated = escape(&mut c);
    assert_eq!(repeated.milestones, 0);
    assert_eq!(repeated.total_bounty, 2 * s.total_bounty);
}

#[test]
fn impound_blocks_reentry_until_paid_or_time_served() {
    let mut c = Career::default();
    for strike in 1..=3 {
        c.begin(Reason::PoliceContact);
        c.observe(10., 1.2, 100, 0., false);
        assert_eq!(c.finish(Phase::Busted), 1.);
        assert_eq!(c.status().strikes, strike);
        assert_eq!(c.status().fine, 255);
    }
    assert!(c.impounded());
    c.reset();
    c.begin(Reason::WitnessedSpeeding);
    assert!(!c.status().active);
    let balance = c.status().cash;
    assert!(c.release());
    assert_eq!(c.status().cash, balance - RELEASE_FEE);
    assert!(!c.release());
    assert_eq!(c.status().strikes, 0);
    for _ in 0..3 {
        c.begin(Reason::WitnessedSpeeding);
        c.observe(60., 7., 30_000, 60., true);
        c.disabled();
        c.finish(Phase::Wrecked);
        assert_eq!((c.status().peak_heat, c.heat()), (7, 1.));
    }
    assert!(c.impounded());
    assert_eq!(c.status().total_bounty, 0);
    assert_eq!(c.status().milestones, 0);
    assert!(!c.release());
    c.tick(29.);
    assert_eq!(c.status().release_in, 1);
    c.tick(1.);
    assert!(!c.impounded());
    assert_eq!(c.status().strikes, 0);
}

fn load(path: &Path, name: &str) -> Career {
    let mut career = Career::default();
    career.garage = Garage::load(path.to_owned(), name);
    career
}

#[test]
fn cars_keep_separate_heat_and_strikes_but_share_income() {
    let path = std::env::temp_dir().join(format!("{}.json", uuid::Uuid::new_v4()));
    let mut first = load(&path, "Red");
    first.begin(Reason::WitnessedSpeeding);
    first.observe(15., 6.75, 30_000, 40., true);
    assert_eq!(first.reset(), 6.75);
    assert_eq!(first.status().total_bounty, 0);
    let mut second = load(&path, "Blue");
    assert_eq!(second.heat(), 1.);
    for _ in 0..3 {
        second.begin(Reason::PoliceContact);
        second.finish(Phase::Busted);
    }
    let balance = second.status().cash;
    second.tick(15.);
    drop(second);
    let mut first = load(&path, "red");
    assert_eq!(first.heat(), 6.75);
    assert_eq!(first.status().strikes, 0);
    assert_eq!(first.status().cash, balance);
    first.begin(Reason::WitnessedSpeeding);
    first.observe(60., 7., 30_000, 60., true);
    first.finish(Phase::Escaped);
    assert!(!first.status().save_error);
    let mut second = load(&path, "Blue");
    assert_eq!(second.status().total_bounty, first.status().total_bounty);
    assert_ne!(second.status().objective, "Escape after 60s");
    assert_eq!(second.status().release_in, 15);
    second.tick(15.);
    assert_eq!(load(&path, "Blue").status().strikes, 0);
    fs::remove_file(path).unwrap();
}

#[test]
fn invalid_save_is_preserved() {
    let path = std::env::temp_dir().join(format!("{}.json", uuid::Uuid::new_v4()));
    fs::write(&path, b"invalid").unwrap();
    let mut c = load(&path, "Red");
    assert!(c.status().save_error);
    c.begin(Reason::PoliceContact);
    c.finish(Phase::Busted);
    assert_eq!(fs::read(&path).unwrap(), b"invalid");
    fs::remove_file(path).unwrap();
}

#[test]
fn closing_during_a_pursuit_keeps_heat_without_banking_unearned_rewards() {
    let path = std::env::temp_dir().join(format!("{}.json", uuid::Uuid::new_v4()));
    let mut career = load(&path, "Blue");
    career.begin(Reason::PoliceContact);
    career.observe(60., 4.75, 5_000, 60., true);
    career.disabled();
    drop(career);
    let reopened = load(&path, "Blue");
    assert_eq!(reopened.heat(), 4.75);
    assert_eq!(reopened.status().total_bounty, 0);
    assert_eq!(reopened.status().cash, 5_000);
    assert_eq!(reopened.status().objective, "Escape after 60s");
    fs::remove_file(path).unwrap();
}

#[test]
fn installed_prop_values() {
    let Some(root) = std::env::var_os("NFS_MW_ROOT") else {
        return;
    };
    let mut c = Career::default();
    c.load_prop_values(&fs::read(Path::new(&root).join("GLOBAL/attributes.bin")).unwrap());
    assert_eq!(
        c.prop_values[&rockport_assets::props::CONE_ATTRIBUTE_KEY],
        25
    );
    assert_eq!(c.prop_values[&0xeec2_271a], 100);
    assert_eq!(c.prop_values[&LARGE_METAL_SUPPORT], 2_000);
    c.begin(Reason::WitnessedCollision);
    c.breaker();
    c.breaker();
    assert_eq!(c.status().cost_to_state, 4_000);
    assert_eq!(c.status().infractions, 1);
}
