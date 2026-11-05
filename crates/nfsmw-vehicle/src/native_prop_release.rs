//! Native 488f70 fixed-contact release test, separate from impulse solving.
//! 48918e..4891b0 selects mass; 489469 forms approaching normal momentum;
//! 48962d/489808 use a strict positive-threshold comparison. 697050 clears
//! the pin bit once before dispatching WORLD_DETACHED (c91b90d9).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PinState {
    pub pinned: bool,
    /// Zero means no positive release threshold, not automatic release.
    pub threshold: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Release {
    pub approaching_momentum: f32,
    pub released: [bool; 2],
}

/// Relative point velocity dotted with the contact normal, negative approaching.
/// This is a momentum gate, NOT the angular effective-mass impulse denominator.
/// Caller owns native point velocity construction and subsequent pair solving.
pub fn evaluate(
    masses: [f32; 2],
    relative_normal_velocity: f32,
    pins: &mut [PinState; 2],
) -> Option<Release> {
    if masses.iter().any(|m| !m.is_finite() || *m <= 0.)
        || !relative_normal_velocity.is_finite()
        || pins
            .iter()
            .any(|p| !p.threshold.is_finite() || p.threshold < 0.)
    {
        return None;
    }
    let mass = match (pins[0].pinned, pins[1].pinned) {
        (true, false) => masses[1],
        (false, true) => masses[0],
        _ => masses[0] * masses[1] / (masses[0] + masses[1]),
    };
    let approaching_momentum = -mass * relative_normal_velocity;
    if !mass.is_finite() || mass <= 0. || !approaching_momentum.is_finite() {
        return None;
    }
    let released = pins.map(|p| p.pinned && p.threshold > 0. && approaching_momentum > p.threshold);
    for (pin, released) in pins.iter_mut().zip(released) {
        if released {
            pin.pinned = false;
        }
    }
    Some(Release {
        approaching_momentum,
        released,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn glass() -> [PinState; 2] {
        [
            PinState {
                pinned: false,
                threshold: 0.,
            },
            PinState {
                pinned: true,
                threshold: 150.,
            },
        ]
    }
    #[test]
    fn release_is_strict_momentum_not_impact_speed_or_solver_impulse() {
        let mut pins = glass();
        let result = evaluate([1300., 100.], -0.1, &mut pins).unwrap();
        assert_eq!(result.approaching_momentum, 130.);
        assert_eq!(result.released, [false, false]);
        let result = evaluate([1300., 100.], -0.2, &mut pins).unwrap();
        assert_eq!(result.released, [false, true]);
        assert_eq!(
            evaluate([1300., 100.], -50., &mut pins).unwrap().released,
            [false; 2]
        );
        let mut exact = glass();
        assert_eq!(
            evaluate([1500., 100.], -0.1, &mut exact).unwrap().released,
            [false; 2]
        );
    }
    #[test]
    fn mirrored_ownership_separation_and_permanent_pins() {
        let mut a = glass();
        let mut b = [a[1], a[0]];
        let left = evaluate([1300., 100.], -0.2, &mut a).unwrap();
        let right = evaluate([100., 1300.], -0.2, &mut b).unwrap();
        assert_eq!(left.approaching_momentum, right.approaching_momentum);
        assert_eq!(left.released, [right.released[1], right.released[0]]);
        let mut pins = glass();
        assert_eq!(
            evaluate([1300., 100.], 10., &mut pins).unwrap().released,
            [false; 2]
        );
        pins[1].threshold = 0.;
        assert_eq!(
            evaluate([1300., 100.], -100., &mut pins).unwrap().released,
            [false; 2]
        );
    }
    #[test]
    fn invalid_inputs_never_mutate_pin_state() {
        let original = glass();
        for masses in [[f32::NAN, 100.], [0., 100.], [f32::MAX, f32::MAX]] {
            let mut pins = original;
            assert!(evaluate(masses, -2., &mut pins).is_none());
            assert_eq!(pins, original);
        }
    }
}
