//! Original automatic transmission:673400,691f90,6af490,6920d0,6af670.
//! Caller retains device direction/owner adapters; no RPM overwrite on shifts.
#[derive(Clone, Debug)]
pub struct AutomaticConfig {
    pub ratios: Vec<f32>,
    pub up_rpm: Vec<f32>,
    pub down_rpm: Vec<f32>,
    pub shift_scale: f32,
    pub idle_rpm: f32,
}
impl AutomaticConfig {
    pub fn build(
        ratios: Vec<f32>,
        idle: f32,
        limiter: f32,
        shift_scale: f32,
        mut boosted_torque: impl FnMut(f32) -> f64,
    ) -> Result<Self, &'static str> {
        if ratios.len() < 4
            || ratios.len() > 10
            || ratios
                .iter()
                .enumerate()
                .any(|(i, v)| !v.is_finite() || (i != 1 && *v <= 0.))
            || !idle.is_finite()
            || !limiter.is_finite()
            || limiter <= idle
            || !shift_scale.is_finite()
            || shift_scale < 0.
        {
            return Err("invalid automatic dependencies");
        }
        let mut up = vec![0.; ratios.len()];
        let mut down = up.clone();
        let last = ratios.len() - 1;
        for g in 2..last {
            let mut rpm = ((limiter as f64 + idle as f64) * 0.5) as f32;
            let ratio = ratios[g];
            let next = ratios[g + 1];
            let mut selected = limiter - 100.;
            let mut samples = 0;
            while rpm < limiter {
                samples += 1;
                if samples > 10000 {
                    return Err("unbounded automatic threshold domain");
                }
                let current = boosted_torque(rpm) as f32;
                let next_torque = if ratio.abs() > f32::from_bits(0x3727c5ac) {
                    let inv = 1. / ratio as f64;
                    let next_rpm = (inv * next as f64 * rpm as f64) as f32;
                    boosted_torque(next_rpm) * (inv as f32) as f64 * next as f64
                } else {
                    0.
                };
                if !current.is_finite() || !next_torque.is_finite() {
                    return Err("nonfinite original torque curve");
                }
                if (current as f64) < next_torque {
                    selected = rpm;
                    break;
                }
                let next_rpm = (rpm as f64 + 50.) as f32;
                if next_rpm <= rpm {
                    return Err("nonprogressing automatic threshold scan");
                }
                rpm = next_rpm;
            }
            up[g] = selected;
            down[g + 1] = if ratio.abs() > f32::from_bits(0x3727c5ac) {
                (next as f64 / ratio as f64 * selected as f64) as f32
            } else {
                0.
            };
        }
        up[last] = limiter;
        Ok(Self {
            ratios,
            up_rpm: up,
            down_rpm: down,
            shift_scale,
            idle_rpm: idle,
        })
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        let n = self.ratios.len();
        if !(4..=10).contains(&n)
            || self.up_rpm.len() != n
            || self.down_rpm.len() != n
            || !self.idle_rpm.is_finite()
            || self.idle_rpm < 0.
            || !self.shift_scale.is_finite()
            || self.shift_scale < 0.
            || self
                .ratios
                .iter()
                .enumerate()
                .any(|(i, v)| !v.is_finite() || (i != 1 && *v <= 0.))
            || self
                .up_rpm
                .iter()
                .chain(&self.down_rpm)
                .any(|v| !v.is_finite() || *v < 0.)
        {
            Err("invalid native automatic configuration")
        } else {
            Ok(())
        }
    }
    pub fn candidate(&self, gear: usize, coupled_rpm: f32, throttle: f32) -> u32 {
        if gear <= 1 || gear >= self.ratios.len() {
            return 0;
        }
        let mut down = self.down_rpm[gear];
        let previous = self.ratios[gear - 1];
        if gear != 2 && previous > 0. {
            let limit =
                self.up_rpm[gear - 1] as f64 / previous as f64 * self.ratios[gear] as f64 - 200.;
            let low = (down as f64 - self.idle_rpm as f64) * f32::from_bits(0x3f266666) as f64
                + self.idle_rpm as f64;
            let shaped = ((down as f64 - low) * throttle as f64 + low) as f32;
            down = limit.min(shaped as f64) as f32;
        }
        if self.up_rpm[gear] <= coupled_rpm && gear + 1 < self.ratios.len() {
            2
        } else if coupled_rpm <= down && gear > 2 {
            1
        } else {
            0
        }
    }
    pub fn target(
        &self,
        state: &AutomaticState,
        gear: usize,
        prior_coupled_rpm: f32,
        throttle: f32,
        contacts: [bool; 4],
        surface_lateral: [f32; 4],
    ) -> Option<usize> {
        if gear >= self.ratios.len()
            || gear == 0
            || state.shift_remaining > 0.
            || state.manual_lockout > 0.
        {
            return None;
        }
        if gear == 1 {
            return Some(2);
        }
        match state.candidate {
            1 => {
                let mut target = gear - 1;
                while target > 2 {
                    let rpm = (self.ratios[target] as f64 / self.ratios[gear] as f64
                        * prior_coupled_rpm as f64) as f32;
                    if self.candidate(target, rpm, throttle) != 1 {
                        break;
                    }
                    target -= 1;
                }
                Some(target)
            }
            2 | 4 | 5
                if gear + 1 < self.ratios.len()
                    && contacts.iter().all(|v| *v)
                    && surface_lateral.iter().all(|v| *v < 4.) =>
            {
                Some(gear + 1)
            }
            _ => None,
        }
    }
    pub fn change(
        &self,
        state: &mut AutomaticState,
        current: usize,
        target: usize,
        clutch: &mut crate::native_powertrain::ClutchTransition,
    ) -> bool {
        if target >= self.ratios.len() || target == current {
            return false;
        }
        state.shift_remaining = (self.shift_scale as f64
            * self.ratios[target] as f64
            * if target < current { 0.25 } else { 1. }) as f32;
        state.candidate = 0;
        if clutch.state == 0 {
            clutch.state = 2;
        }
        true
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct AutomaticState {
    pub shift_remaining: f32,
    pub manual_lockout: f32,
    pub candidate: u32,
}
impl AutomaticState {
    pub fn step_timers(&mut self, dt: f32, throttle: f32) {
        if self.shift_remaining > 0. {
            self.shift_remaining = ((self.shift_remaining as f64 - dt as f64) as f32).max(0.);
        }
        if self.manual_lockout > 0. && self.candidate != 0 {
            self.manual_lockout =
                ((self.manual_lockout as f64 - (2. - throttle as f64) * dt as f64) as f32).max(0.);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn config() -> AutomaticConfig {
        AutomaticConfig::build(
            vec![3.2, 0., 4.1, 2.53, 1.67, 1.23, 1., 0.83],
            800.,
            8500.,
            0.25,
            |_| 400.,
        )
        .unwrap()
    }
    #[test]
    fn native_timer_edges_and_previous_candidate_order() {
        let c = config();
        let mut s = AutomaticState {
            candidate: 2,
            shift_remaining: 0.125,
            manual_lockout: 0.25,
        };
        assert_eq!(c.target(&s, 2, 8500., 1., [true; 4], [1.; 4]), None);
        s.step_timers(0.125, 1.);
        assert_eq!(s.shift_remaining, 0.);
        assert_eq!(s.manual_lockout, 0.125);
        s.step_timers(0.125, 1.);
        assert_eq!(s.manual_lockout, 0.);
        assert_eq!(c.target(&s, 2, 8500., 1., [true; 4], [4.; 4]), None);
        assert_eq!(c.target(&s, 2, 8500., 1., [true; 4], [1.; 4]), Some(3));
        s.candidate = 5;
        assert_eq!(c.target(&s, 7, 9000., 1., [true; 4], [1.; 4]), None);
    }
    #[test]
    fn malformed_curve_and_config_rejected() {
        assert!(
            AutomaticConfig::build(vec![3.2, 0., 4., 2.], 800., 8500., 0.25, |_| f64::NAN).is_err()
        );
        let mut c = config();
        c.ratios[2] = 0.;
        assert!(c.validate().is_err());
        let mut c = config();
        c.down_rpm.pop();
        assert!(c.validate().is_err());
    }
    #[test]
    fn threshold_scan_fallback_and_hysteresis() {
        let c = config();
        assert_eq!(c.up_rpm[2], 8400.);
        assert_eq!(c.up_rpm[7], 8500.);
        assert_eq!(c.candidate(2, 8400., 1.), 2);
        assert_eq!(c.candidate(3, c.down_rpm[3], 1.), 0);
        assert_eq!(c.candidate(3, 1000., 0.), 1);
    }
    #[test]
    fn crossover_is_first_strict_fifty_rpm_sample() {
        let c = AutomaticConfig::build(vec![3.2, 0., 4., 2.], 800., 8500., 0.25, |rpm| {
            if rpm > 5000. {
                100.
            } else {
                500.
            }
        })
        .unwrap();
        assert_eq!(c.up_rpm[2], 5050.);
        assert_eq!(c.down_rpm[3], 2525.);
    }
    #[test]
    fn upshift_waits_for_contact_and_timer() {
        let c = config();
        let mut s = AutomaticState {
            candidate: 2,
            ..Default::default()
        };
        assert_eq!(c.target(&s, 2, 8500., 1., [true; 4], [1.; 4]), Some(3));
        assert_eq!(c.target(&s, 2, 8500., 1., [false; 4], [1.; 4]), None);
        s.shift_remaining = 0.1;
        assert_eq!(c.target(&s, 2, 8500., 1., [true; 4], [1.; 4]), None);
    }
    #[test]
    fn shift_opens_only_coupled_clutch_and_uses_target_ratio() {
        let c = config();
        let mut s = AutomaticState::default();
        let mut clutch = crate::native_powertrain::ClutchTransition {
            state: 0,
            remaining: 0.,
            duration: 0.,
        };
        assert!(c.change(&mut s, 2, 3, &mut clutch));
        assert_eq!(clutch.state, 2);
        assert_eq!(s.shift_remaining, 0.25 * 2.53);
        assert!(c.change(&mut s, 3, 2, &mut clutch));
        assert_eq!(s.shift_remaining, (0.25_f64 * 4.1_f32 as f64 * 0.25) as f32);
    }
}
