use nfsmw_formats::event_barriers::{
    groups,
    races::{catalog, preset_models, RaceKind},
};
use std::{collections::HashSet, path::PathBuf};

#[test]
fn rejects_invalid_package_spans() {
    assert!(catalog(&[]).is_err());
    let mut vpak = *b"VPAK\x01\0\0\0\x10\0\0\0\0\0\0\0";
    assert!(catalog(&vpak).is_err());
    vpak[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(catalog(&vpak).is_err());
}

#[test]
#[ignore = "requires original NFS_MW_ROOT assets"]
fn installed_races_resolve_including_inheritance_and_mixed_case() {
    use RaceKind::*;
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT"));
    let bytes = std::fs::read(root.join("GLOBAL/gameplay.bin")).unwrap();
    let english = std::fs::read(root.join("LANGUAGES/English.bin")).unwrap();
    let models = preset_models(&std::fs::read(root.join("GLOBAL/GLOBALB.BUN")).unwrap()).unwrap();
    assert_eq!(models.len(), 82);
    let races = catalog(&bytes).unwrap();
    assert_eq!(races.len(), 217);
    assert_eq!(
        races.iter().map(|r| &r.code).collect::<HashSet<_>>().len(),
        217
    );
    let modes = [Sprint, Circuit, LapKnockout, Speedtrap, Drag, Tollbooth];
    assert_eq!(
        modes.map(|mode| races.iter().filter(|r| r.kind == mode).count()),
        [53, 33, 20, 32, 11, 68]
    );
    assert_eq!(races.iter().filter(|r| r.reverse.is_some()).count(), 23);
    assert_eq!(
        races
            .iter()
            .filter(|r| r.track_name(&english).is_some())
            .count(),
        175
    );
    assert_eq!(races.iter().filter(|r| r.cops_in_race).count(), 71);
    assert_eq!(
        races.iter().map(|r| r.checkpoints.len()).sum::<usize>(),
        1990
    );
    assert_eq!(
        races
            .iter()
            .flat_map(|r| &r.checkpoints)
            .filter(|g| g.bonus_s > 0.)
            .count(),
        264
    );
    assert_eq!(races.iter().map(|r| r.speedtraps.len()).sum::<usize>(), 197);
    assert_eq!(races.iter().map(|r| r.opponents.len()).sum::<usize>(), 348);
    assert_eq!(
        races.iter().map(|r| r.traffic_spawns.len()).sum::<usize>(),
        194
    );
    assert_eq!(
        races
            .iter()
            .flat_map(|r| &r.opponent_starts)
            .flatten()
            .count(),
        10
    );
    let mut barriers = 0;
    let mut presets = 0;
    for race in &races {
        assert_eq!(race.opponents.len(), race.skills.len());
        assert_eq!(race.opponents.len(), race.opponent_presets.len());
        assert_eq!(race.opponents.len(), race.opponent_starts.len());
        assert!(!race.catch_up_override);
        assert_eq!(race.kind == Drag, !race.traffic_spawns.is_empty());
        if race.kind == Drag {
            assert_eq!(race.effective_traffic_level, 0);
        }
        assert_eq!(
            race.speed_penalty_per_s,
            if race.kind == Speedtrap { 10. } else { 0. }
        );
        for preset in race.opponent_presets.iter().flatten() {
            assert!(models.contains_key(preset));
            presets += 1;
        }
        assert_eq!(race.kind == Speedtrap, !race.speedtraps.is_empty());
        assert_eq!(race.kind == Tollbooth, race.initial_time_s > 0.);
        let groups = groups(&bytes, &race.name).unwrap_or_else(|e| panic!("{}: {e}", race.name));
        barriers += groups.len();
    }
    assert_eq!(barriers, 7303);
    assert_eq!(presets, 47);
    let by_code = |code| races.iter().find(|r| r.code == code).unwrap();
    assert_eq!(by_code("16.2.1").kind, Sprint);
    assert_eq!(by_code("14.3.1").kind, LapKnockout);
    assert_eq!(by_code("14.3.1").laps, 3);
    assert!(by_code("15.2.1").cops_in_race);
    assert_eq!(by_code("15.2.1").max_heat, 1);
    assert_eq!(by_code("15.2.1").performance_floor, 0.);
    assert_eq!(by_code("10.2.1").performance_floor, 0.3);
    let spawn = &by_code("10.7.3").traffic_spawns[1];
    assert_eq!(spawn.model, "TRAFDMPTR");
    assert_eq!(spawn.radius, 200.);
    assert_eq!(spawn.initial_speed, 30.);
    assert_eq!(by_code("19.8.65").forced_heat, 5);
    assert_eq!(by_code("10.2.1").skills, [40]);
    assert_eq!(
        models[by_code("10.2.1").opponent_presets[0].as_ref().unwrap()],
        "CAYMANS"
    );
    assert_eq!(by_code("10.2.1").catch_up_skill, 0.2);
    let toll = by_code("10.4.1");
    assert_eq!(toll.initial_time_s, 55.);
    assert_eq!(toll.checkpoints[1].bonus_s, 65.);
    assert_eq!(toll.checkpoints[6].bonus_s, 75.);
    assert_eq!(toll.checkpoints[11].bonus_s, 30.);
    assert_eq!(by_code("11.2.1").name, "race_bin_11/11_2_1_sprint");
}
