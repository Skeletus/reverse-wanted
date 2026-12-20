//! Player performance packet consumed by the native steering, suspension,
//! tires, aero and engine paths. All slider values are normalized to -1..1.
use crate::{native_crank::InductionConfig, Input};

#[derive(Clone, Copy, Debug, Default)]
pub struct Performance {
    pub steering: f32,
    pub handling: f32,
    pub brakes: f32,
    pub ride_height: f32,
    pub aerodynamics: f32,
    pub nitrous: Option<Nitrous>,
}

impl Performance {
    pub(crate) fn valid(self) -> bool {
        [
            self.steering,
            self.handling,
            self.brakes,
            self.ride_height,
            self.aerodynamics,
        ]
        .into_iter()
        .all(|x| (-1.0..=1.0).contains(&x))
            && self.nitrous.is_none_or(Nitrous::valid)
    }
}

impl InductionConfig {
    /// 0x66bc60 and 0x66bcc0. Change the threshold and both ends of the
    /// boost curve before constructing the automatic transmission table.
    pub fn tuned(mut self, setting: f32) -> Self {
        let adjustment = setting * 0.25;
        let threshold = self.threshold_fraction;
        if threshold > 0. {
            self.threshold_fraction += adjustment
                * if setting < 0. {
                    threshold
                } else {
                    1. - threshold
                };
        }
        self.low_boost *= 1. - adjustment;
        self.high_boost *= 1. + adjustment;
        self
    }
}

/// VLT nitrous layout. Refill times correspond to the two speed endpoints.
#[derive(Clone, Copy, Debug)]
pub struct Nitrous {
    pub cooldown_s: f32,
    pub boost: f32,
    pub duration_s: f32,
    pub min_mph: f32,
    pub max_mph: f32,
    pub refill_min_s: f32,
    pub refill_max_s: f32,
}

impl Nitrous {
    /// EngineRacer helpers 0x66bc10 and 0x66bc40 use opposite signs.
    pub fn tuned(mut self, setting: f32) -> Self {
        self.boost *= 1. + setting * 0.25;
        self.duration_s *= 1. - setting * 0.25;
        self
    }

    pub fn valid(self) -> bool {
        [
            self.boost,
            self.duration_s,
            self.refill_min_s,
            self.refill_max_s,
        ]
        .into_iter()
        .all(|x| x.is_finite() && x > 0.)
            && self.cooldown_s.is_finite()
            && self.cooldown_s >= 0.
            && self.max_mph.is_finite()
            && (0.0..self.max_mph).contains(&self.min_mph)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Reservoir {
    pub remaining: f32,
    cooldown: f32,
}

impl Reservoir {
    pub fn full() -> Self {
        Self {
            remaining: 1.,
            cooldown: 0.,
        }
    }

    /// 0x692930, normal player mode. The cooling meter at Engine+0x100
    /// resets to 1 on every active tick. 0x6a0410 uses that exact threshold
    /// for the lower cutoff, so a released button loses the 5 mph allowance.
    pub fn step(&mut self, kit: Nitrous, input: Input, gear: i32, speed_mps: f32, dt: f32) -> f32 {
        let mph = speed_mps * 2.23699;
        let cutoff = if self.cooldown >= 1. { 5. } else { 10. };
        if input.nitrous && input.throttle > 0. && gear > 0 && mph >= cutoff && self.remaining > 0.
        {
            self.remaining = (self.remaining - dt / kit.duration_s).max(0.);
            self.cooldown = 1.;
            return 1. + kit.boost;
        }
        if self.cooldown > 0. && kit.cooldown_s > 0. {
            self.cooldown = (self.cooldown - dt / kit.cooldown_s).max(0.);
        } else {
            self.cooldown = 0.;
            if gear > 0 && mph >= kit.min_mph && self.remaining < 1. {
                let ramp = ((mph - kit.min_mph) / (kit.max_mph - kit.min_mph)).min(1.);
                let refill = kit.refill_min_s + ramp * (kit.refill_max_s - kit.refill_min_s);
                self.remaining = (self.remaining + dt / refill).min(1.);
            }
        }
        1.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const KIT: Nitrous = Nitrous {
        cooldown_s: 2.,
        boost: 1.,
        duration_s: 5.,
        min_mph: 50.,
        max_mph: 100.,
        refill_min_s: 50.,
        refill_max_s: 30.,
    };

    #[test]
    fn burn_cutoff_cooldown_and_speed_dependent_recharge() {
        let mut tank = Reservoir::full();
        let gas = Input {
            throttle: 1.,
            nitrous: true,
            ..Default::default()
        };
        let coast = Input::default();
        assert_eq!(tank.step(KIT, gas, 0, 20., 1.), 1.);
        assert_eq!(tank.step(KIT, gas, -1, 20., 1.), 1.);
        assert_eq!(tank.step(KIT, gas, 1, 4., 1.), 1.);
        assert_eq!(tank.remaining, 1.);
        assert_eq!(tank.step(KIT, gas, 1, 5., 1.), 2.);
        assert_eq!(tank.step(KIT, gas, 1, 3., 1.), 2.);
        assert_eq!(tank.step(KIT, gas, 1, 2., 1.), 1.);
        assert_eq!(tank.step(KIT, gas, 1, 3., 1.), 1.);
        assert_eq!(tank.remaining, 0.6);
        tank.step(KIT, gas, 1, 10., 4.);
        assert_eq!(tank.remaining, 0.);
        assert_eq!(tank.step(KIT, gas, 1, 50., 2.), 1.);
        tank.step(KIT, coast, 2, 20., 1.);
        assert_eq!(tank.remaining, 0.);
        tank.step(KIT, coast, 3, 50., 1.);
        assert_eq!(tank.remaining, 1. / 30.);
        let mid = 75. / 2.23699;
        tank.step(KIT, coast, 3, mid, 1.);
        assert!((tank.remaining - 1. / 30. - 1. / 40.).abs() < 1e-6);
        tank.step(KIT, coast, 3, mid, 50.);
        assert_eq!(tank.remaining, 1.);
    }

    #[test]
    fn nitrous_duration_tradeoff_and_invalid_layouts() {
        let long = KIT.tuned(-1.);
        let short = KIT.tuned(1.);
        assert_eq!((short.boost, short.duration_s), (1.25, 3.75));
        assert_eq!((long.boost, long.duration_s), (0.75, 6.25));
        assert!(!Nitrous {
            duration_s: 0.,
            ..KIT
        }
        .valid());
        assert!(!Nitrous {
            min_mph: 100.,
            ..KIT
        }
        .valid());
        assert!(!Nitrous {
            boost: f32::NAN,
            ..KIT
        }
        .valid());
    }
}
