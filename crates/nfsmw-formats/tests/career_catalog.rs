use nfsmw_formats::event_barriers::{
    career::{catalog, BonusCondition, ChallengeAccess, ObjectiveKind, Reward, SiteKind},
    races,
};
use std::{collections::HashSet, path::PathBuf};

#[test]
fn rejects_absent_career_files() {
    assert!(catalog(&[], &[]).is_err());
}

#[test]
#[ignore = "requires original NFS_MW_ROOT assets"]
fn installed_career_graph() {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT"));
    let gameplay = std::fs::read(root.join("GLOBAL/gameplay.bin")).unwrap();
    let global_b = std::fs::read(root.join("GLOBAL/GLOBALB.BUN")).unwrap();
    let english = std::fs::read(root.join("LANGUAGES/English.bin")).unwrap();
    let mut data = catalog(&gameplay, &global_b).unwrap();
    data.localize(&english).unwrap();
    assert_eq!(data.ranks.len(), 15);
    assert_eq!(data.ranks[0].name, "Sonny");
    assert_eq!(data.ranks[14].name, "Razor");
    assert!(data.ranks[5].bio.contains('“'));
    assert_eq!(data.intro.len(), 5);
    assert_eq!(
        data.triggers["gpcore/16_2_1_d_day_intro/kill_engine"].width,
        160.
    );
    assert_eq!(data.finale.cash, 200_000);
    assert_eq!(data.finale.heat, 6);
    assert_eq!(data.ranks[0].objectives[0].target, 2);
    assert_eq!(data.ranks[0].objectives.last().unwrap().target, 130);
    let races = races::catalog(&gameplay).unwrap();
    let lookup = |id: &String| races.iter().find(|event| &event.name == id).unwrap();
    let mut ids = HashSet::new();
    for rank in &data.ranks {
        for race in &rank.races {
            assert!(ids.insert(race));
            assert!(!lookup(race).boss);
        }
        for race in &rank.showdown {
            assert!(ids.insert(race));
            let event = lookup(race);
            assert!(event.boss);
            assert_eq!(event.opponent_presets[0].as_ref(), Some(&rank.preset));
        }
        if rank.rank != 1 {
            assert_eq!(rank.rewards.len(), 6);
            assert_eq!(
                rank.rewards
                    .iter()
                    .filter(|r| matches!(r, Reward::Part(_)))
                    .count(),
                3
            );
        }
    }
    assert_eq!(ids.len(), 168);
    assert_eq!(data.challenges.len(), 70);
    let mut reachable: HashSet<_> = data
        .challenges
        .iter()
        .filter(|c| c.access == ChallengeAccess::InitiallyOpen)
        .map(|c| c.number)
        .collect();
    assert_eq!(reachable, HashSet::from([1, 2]));
    assert!(matches!(
        data.challenges[68].access,
        ChallengeAccess::Code(_)
    ));
    assert_eq!(data.challenges[69].access, ChallengeAccess::BlackEdition);
    assert!(data.challenges[68].unique_parts);
    let mut grid_slots = 0;
    for c in &data.challenges {
        assert!(!c.title.is_empty() && !c.description.contains("%s"));
        assert!(c.heat <= c.heat_cap);
        assert_eq!(reachable.contains(&c.number), c.number <= 68);
        if let Some(race) = &c.event {
            assert_eq!(lookup(race).start, c.start);
            assert!(c.police.is_none() && c.objective.is_none());
        } else {
            assert!(c.objective.is_some());
            grid_slots += c.police.as_ref().unwrap().starts.len();
        }
        reachable.extend(c.unlocks.iter().copied());
    }
    assert_eq!(grid_slots, 205);
    assert_eq!(data.finale.police.starts.len(), 6);
    assert_eq!(data.bonus_cars.len(), 4);
    assert_eq!(data.bonus_cars[0].condition, BonusCondition::Challenge(68));
    assert_eq!(data.bonus_cars[0].model, "SL65");
    assert_eq!(data.bonus_cars[1].model, "911GT2");
    assert!(data.bonus_cars.iter().all(|c| !c.hint.is_empty()));
    assert_eq!(
        data.challenges[43].objective.as_ref().unwrap().kind,
        ObjectiveKind::Spikes
    );
    assert_eq!(
        data.sites
            .iter()
            .filter(|s| s.kind == SiteKind::Safehouse)
            .count(),
        4
    );
    assert_eq!(data.sites.len(), 15);
    assert_eq!(
        data.ranks.iter().map(|r| r.unlocks.len()).sum::<usize>(),
        73
    );
    let objectives: Vec<_> = data.ranks.iter().flat_map(|r| &r.objectives).collect();
    assert_eq!(objectives.iter().filter(|o| o.camera.is_some()).count(), 39);
    assert_eq!(objectives.iter().filter(|o| o.camera.is_none()).count(), 55);

    // Redirect the first Next pointer back to its owner in memory. An
    // invalid chain must fail admission before it can damage a profile.
    let mut damaged = gameplay.clone();
    let next = 0x6427_3c71_u32.to_le_bytes();
    let sprint = 0xd348_f2cd_u32.to_le_bytes();
    let slot = damaged
        .windows(8)
        .position(|w| w[..4] == next && w[4..] == sprint)
        .unwrap();
    damaged[slot + 4..slot + 8].copy_from_slice(&0x4293_8ce2_u32.to_le_bytes());
    assert!(catalog(&damaged, &global_b).is_err());
}
