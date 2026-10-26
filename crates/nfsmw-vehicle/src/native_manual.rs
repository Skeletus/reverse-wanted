//! InputPlayer69ce20 -> ITransmission(404010).v0c /6af440 ->6a0aa0 ->6920d0.
//! Fully manual action selection; automatic override6af600 is a separate path.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransmissionMode {
    #[default]
    Automatic,
    Manual,
}

/// Original ordinals: reverse0, neutral1, first2. The native delta action
/// cannot leave reverse, clamps at neutral/top gear, and rejects unchanged
/// selections. IVehicle.v20 can restrict targets above first; the healthy
/// ordinary playable owner supplies false (owner lifecycle remains an adapter).
pub fn action_target(
    current: usize,
    maximum: usize,
    delta: i32,
    owner_restricts_forward_gears: bool,
) -> Option<usize> {
    if delta == 0 || current == 0 || current > maximum || !(2..=9).contains(&maximum) {
        return None;
    }
    let target = (current as i64 + delta as i64).clamp(1, maximum as i64) as usize;
    if target == current || (owner_restricts_forward_gears && target >= 3) {
        None
    } else {
        Some(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_ordinal_limits_reverse_and_owner_gate() {
        assert_eq!(action_target(2, 7, -1, false), Some(1));
        assert_eq!(action_target(1, 7, -1, false), None);
        assert_eq!(action_target(1, 7, 1, false), Some(2));
        assert_eq!(action_target(0, 7, 1, false), None);
        assert_eq!(action_target(7, 7, 1, false), None);
        assert_eq!(action_target(2, 7, 0, false), None);
        assert_eq!(action_target(2, 7, 1, true), None);
        assert_eq!(action_target(3, 7, -1, true), Some(2));
        assert_eq!(action_target(2, 7, i32::MAX, false), Some(7));
        assert_eq!(action_target(2, 7, i32::MIN, false), Some(1));
    }
}
