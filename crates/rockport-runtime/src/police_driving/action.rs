#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    PursuitOffRoad,
    Race,
    Traffic,
    TooDamaged,
    GetUnstuck,
    Airborne,
}

impl Action {
    fn priority(self) -> u8 {
        // Native priorities use only these four ranks (0, 0.01, 0.1, 1).
        match self {
            Self::Race | Self::Airborne => 0,
            Self::PursuitOffRoad => 1,
            Self::Traffic => 2,
            Self::TooDamaged | Self::GetUnstuck => 3,
        }
    }
}

// 0x43b800 registration order and 0x42b070 selection. An eligibility call
// may change vehicle or action state even when the candidate loses.
pub(super) fn select(
    incumbent: Option<Action>,
    mut may_exit: bool,
    mut eligible: impl FnMut(Action) -> bool,
) -> Option<Action> {
    let mut selected = incumbent;
    for candidate in [
        Action::PursuitOffRoad,
        Action::Race,
        Action::Traffic,
        Action::TooDamaged,
        Action::GetUnstuck,
        Action::Airborne,
    ] {
        if incumbent != Some(candidate)
            && eligible(candidate)
            && (may_exit || candidate.priority() >= selected.map_or(0, Action::priority))
        {
            selected = Some(candidate);
            may_exit = false;
        }
    }
    selected
}

#[test]
fn eligibility_side_effects_run_in_order_and_later_ties_win() {
    use Action::*;
    let mut called = Vec::new();
    let winner = select(Some(PursuitOffRoad), false, |action| {
        called.push(action);
        matches!(action, Race | TooDamaged | GetUnstuck | Airborne)
    });
    assert_eq!(called, [Race, Traffic, TooDamaged, GetUnstuck, Airborne]);
    assert_eq!(winner, Some(GetUnstuck));
    assert_eq!(select(Some(PursuitOffRoad), true, |a| a == Race), Some(Race));
    assert_eq!(select(Some(Race), true, |_| false), Some(Race));
}

#[test]
#[ignore = "requires the locally retained Ghidra/REA M8 pursuit evidence bundle"]
fn selector_replays_original_live_pursuit() {
    use serde_json::Value;
    use Action::*;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/police-followup/m8-architecture-evidence.json");
    let evidence: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let action = |value: &Value| match value["table"].as_str() {
        Some("0x49130c") => Some(PursuitOffRoad),
        Some("0x491090") => Some(Race),
        Some("0x49100c") => Some(Traffic),
        Some("0x491290") => Some(TooDamaged),
        Some("0x4912c0") => Some(GetUnstuck),
        Some("0x4914a0") => Some(Airborne),
        None if value.is_null() => None,
        _ => panic!("unknown pursuit action {value}"),
    };
    let record = evidence["records"].as_array().unwrap().iter().find(|record| {
        record["evidence_id"] == "ev_119254e8fcc08c2520e70cbc78d5702440ce2214cd2408a42ed909a56a387e8d"
    }).expect("45-second native pursuit");
    let mut checked = 0;
    for message in record["normalized_result"]["messages"].as_array().unwrap() {
        for event in message["payload"]["events"].as_array().into_iter().flatten() {
            if event["kind"] != "selection" {
                continue;
            }
            let mut candidates = event["candidates"].as_array().unwrap().iter().peekable();
            let selected = select(action(&event["incumbent"]), event["exit"] == true, |next| {
                if candidates.peek().map(|candidate| action(candidate)) != Some(Some(next)) {
                    assert_eq!(next, Traffic);
                    return false;
                }
                candidates.next().unwrap()["eligible"] == true
            });
            assert_eq!(selected, action(&event["selected"]), "{}", event["ms"]);
            assert_eq!(candidates.count(), 0);
            checked += 1;
        }
    }
    assert_eq!(checked, 1104);
}
