//! Verified, isolated powertrain kernels; not a complete EngineRacer update.
//! Sources and unresolved integration dependencies: analysis/m5/powertrain.md.
//! Uses f64 for x87 intermediates and f32 at observed stores; no bit parity claim.

/// Original-derived inputs for the isolated drag/divisor kernels. Populate from
/// the selected engine layout, never from a different BMW variant's transmission.
#[derive(Clone, Debug)]
pub struct PowertrainDynamicsConfig {
    /// Engine layout +0x44 array, header +0x3c, stride +0x40.
    pub drag_factors: Vec<f32>,
    /// Engine layout +0x50.
    pub rotational_scale: f32,
    /// Engine layout +0x5c.
    pub idle_rpm: f32,
    /// Engine layout +0x54: curve domain upper bound (9500 for race BMW).
    pub domain_upper_rpm: f32,
    /// Engine layout +0x58: curve input cap (8500 for race BMW).
    pub limiter_rpm: f32,
}

impl PowertrainDynamicsConfig {
    pub fn validate(&self) -> Result<(), &'static str> {
        engine_rotational_divisor(self.rotational_scale, false)?;
        engine_drag_torque(
            0.,
            self.idle_rpm,
            self.idle_rpm,
            self.domain_upper_rpm,
            self.limiter_rpm,
            &self.drag_factors,
        )?;
        Ok(())
    }

    pub fn engine_drag_nm(&self, base_torque_nm: f32, rpm: f32) -> Result<f32, &'static str> {
        engine_drag_torque(
            base_torque_nm,
            rpm,
            self.idle_rpm,
            self.domain_upper_rpm,
            self.limiter_rpm,
            &self.drag_factors,
        )
    }
}

/// Original clutch state at EngineRacer+0x198, +0x19c, +0x1a0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClutchTransition {
    pub state: u32,
    pub remaining: f32,
    pub duration: f32,
}

impl ClutchTransition {
    /// 0x6af97c..0x6af9fe. Called AFTER `step`, preserving that frame's factor.
    /// Gear ordinals are reverse=0, neutral=1, first=2.
    pub fn request_for_gear(
        &mut self,
        gear: u32,
        engine_omega: f32,
        prior_coupled_omega: f32,
        idle_omega: f32,
        throttle: f32,
    ) -> Result<(), &'static str> {
        if ![engine_omega, prior_coupled_omega, idle_omega, throttle]
            .iter()
            .all(|v| v.is_finite())
        {
            return Err("invalid clutch request inputs");
        }
        let open = if gear == 1 {
            true
        } else if gear <= 2 {
            let rpm_margin = if gear == 0 { 2400. } else { 800. };
            let threshold = idle_omega as f64 + rpm_margin * f32::from_bits(0x3dd67750) as f64;
            engine_omega as f64 <= threshold
                && prior_coupled_omega as f64 <= threshold
                && throttle < 0.1
        } else {
            false
        };
        if open {
            // Native deliberately does not interrupt an existing timed engagement.
            if self.state == 0 {
                self.state = 2;
            }
        } else {
            self.engage(if gear <= 2 { 0.05 } else { 0.25 })?;
        }
        Ok(())
    }
    /// 0x6919c0: only the open state accepts a timed engagement request.
    pub fn engage(&mut self, duration: f32) -> Result<(), &'static str> {
        if !duration.is_finite() || duration < 0. {
            return Err("invalid clutch duration");
        }
        if self.state == 2 {
            self.state = if duration > 0. { 1 } else { 0 };
            self.remaining = duration;
            self.duration = duration;
        }
        Ok(())
    }

    /// 0x691a10: timer expiry is strictly negative, not zero.
    pub fn step(&mut self, dt: f32) -> Result<f32, &'static str> {
        if !dt.is_finite()
            || dt < 0.
            || !self.remaining.is_finite()
            || !self.duration.is_finite()
            || self.duration < 0.
            || self.state > 2
        {
            return Err("invalid clutch state or timestep");
        }
        if self.remaining > 0. {
            self.remaining = (self.remaining as f64 - dt as f64) as f32;
            if self.remaining < 0. && self.state == 1 {
                self.state = 0;
            }
        }
        Ok(match self.state {
            1 => (1. - normalized_ramp(self.remaining, 0., self.duration) as f64 * 0.75) as f32,
            2 => 0.25,
            _ => 1.,
        })
    }
}

/// 0x6afb36..0x6afc30: clutch torque before coupled-state corrections.
/// This is not engine torque multiplied by gear ratio: an engaging clutch uses
/// engine/wheel angular-speed error, even when blended engine torque is negative.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClutchTorque {
    pub output_nm: f32,
    pub reaction_nm: f32,
    pub prior_delta_rpm: f32,
}

pub fn clutch_torque(
    state: u32,
    engine_omega: f32,
    coupled_omega: f32,
    net_engine_nm: f32,
    clutch_factor: f32,
    contact_count: u32,
    prior_delta_rpm: f32,
) -> Result<ClutchTorque, &'static str> {
    if state > 2
        || ![
            engine_omega,
            coupled_omega,
            net_engine_nm,
            clutch_factor,
            prior_delta_rpm,
        ]
        .iter()
        .all(|v| v.is_finite())
    {
        return Err("invalid clutch torque inputs");
    }
    let fraction = (contact_count as f64 * 0.25).max(0.25) as f32;
    let (output_nm, delta) = match state {
        0 => (net_engine_nm, 0.),
        1 => {
            let error = (engine_omega as f64 - coupled_omega as f64).clamp(-300., 300.);
            let delta = ((coupled_omega as f64 - engine_omega as f64)
                * f32::from_bits(0x4118c9eb) as f64) as f32;
            let gain = if prior_delta_rpm != 0.
                && delta as f64 * (prior_delta_rpm as f64) < 0.
                && delta.abs() > 2000.
                && prior_delta_rpm.abs() > 2000.
            {
                10.
            } else {
                20.
            };
            ((error * gain * clutch_factor as f64) as f32, delta)
        }
        _ => (0., 0.),
    };
    Ok(ClutchTorque {
        output_nm,
        reaction_nm: (-(output_nm as f64) * fraction as f64) as f32,
        prior_delta_rpm: delta,
    })
}

/// 0x6afc47..0x6afd0b: state-zero angular-acceleration feedback.
/// Caller must still execute the subsequent wheel alignment / reaction branches.
pub fn coupled_clutch_correction(
    torque: ClutchTorque,
    net_engine_nm: f32,
    rotational_divisor: f32,
    coupled_accel: f32,
    effective_ratio: f32,
    front_drive_fraction: f32,
    contact_count: u32,
) -> Result<ClutchTorque, &'static str> {
    if rotational_divisor <= 0.
        || !(0. ..=1.).contains(&front_drive_fraction)
        || ![
            net_engine_nm,
            rotational_divisor,
            coupled_accel,
            effective_ratio,
            front_drive_fraction,
        ]
        .iter()
        .all(|v| v.is_finite())
    {
        return Err("invalid coupled clutch inputs");
    }
    let inverse = (1. / rotational_divisor as f64) as f32;
    let residual = (((torque.reaction_nm as f64 + net_engine_nm as f64)
        / rotational_divisor as f64)
        - coupled_accel as f64) as f32;
    let rear = (1. - front_drive_fraction as f64) as f32;
    let ratio = (effective_ratio as f64).abs();
    let mut denominator = inverse as f64;
    if front_drive_fraction > 0. {
        denominator = (denominator + front_drive_fraction as f64 * ratio * ratio * 0.05_f32 as f64)
            as f32 as f64;
    }
    if front_drive_fraction < 1. {
        denominator += rear as f64 * ratio * ratio * 0.05_f32 as f64;
    }
    let correction = (residual as f64 / denominator) as f32;
    let fraction = (contact_count as f64 * 0.25).max(0.25) as f32;
    Ok(ClutchTorque {
        output_nm: (torque.output_nm as f64 + correction.min(0.) as f64) as f32,
        reaction_nm: (torque.reaction_nm as f64 - correction as f64 * fraction as f64) as f32,
        prior_delta_rpm: torque.prior_delta_rpm,
    })
}

/// 0x401ae0: guarded, clamped normalized range; native epsilon 0x890518.
fn normalized_ramp(value: f32, lower: f32, upper: f32) -> f32 {
    let span = upper as f64 - lower as f64;
    if span <= 0.000001_f32 as f64 {
        return 0.;
    }
    let ratio = ((value as f64 - lower as f64) / span) as f32;
    ratio.clamp(0., 1.)
}

/// 0x66bb00. Its use as the angular-acceleration divisor is verified in
/// 0x6afc53 and 0x6aff4c; its physical name/inertia units remain inferred.
pub fn engine_rotational_divisor(layout_50: f32, neutral: bool) -> Result<f32, &'static str> {
    if !layout_50.is_finite() || layout_50 < 0. {
        return Err("invalid engine layout +0x50");
    }
    Ok(
        ((layout_50 as f64 * 0.025_f32 as f64 + 0.25) * if neutral { 0.35_f32 as f64 } else { 1. })
            as f32,
    )
}

/// 0x6a0910: original off-throttle torque curve, independent of the engine's
/// positive torque samples. Empty arrays require the unresolved native fallback
/// allocator, so the host rejects them instead of inventing a default.
pub fn engine_drag_torque(
    base_torque: f32,
    rpm: f32,
    idle_rpm: f32,
    domain_upper_rpm: f32,
    limiter_rpm: f32,
    factors: &[f32],
) -> Result<f32, &'static str> {
    if ![base_torque, rpm, idle_rpm, domain_upper_rpm, limiter_rpm]
        .iter()
        .all(|v| v.is_finite())
        || factors.is_empty()
        || !factors.iter().all(|v| v.is_finite())
        || domain_upper_rpm <= idle_rpm
        || limiter_rpm < idle_rpm
        || limiter_rpm > domain_upper_rpm
    {
        return Err("invalid engine drag curve");
    }
    if factors.len() == 1 {
        // Native single-sample branch deliberately omits the 0..1 clamp.
        return Ok(-(base_torque as f64 * factors[0] as f64) as f32);
    }
    let sample = (rpm.clamp(idle_rpm, limiter_rpm) as f64 - idle_rpm as f64)
        / (domain_upper_rpm as f64 - idle_rpm as f64)
        * (factors.len() - 1) as f64;
    let index = sample as usize;
    let fraction = (sample - index as f64) as f32;
    let current = factors[index];
    let next = factors[(index + 1).min(factors.len() - 1)];
    let factor = ((next as f64 - current as f64) * fraction as f64 + current as f64) as f32;
    Ok(-(factor.clamp(0., 1.) as f64 * base_torque as f64) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 0.0001, "{a} != {b}");
    }
    #[test]
    fn native_clutch_open_timed_and_coupled_states() {
        let mut c = ClutchTransition {
            state: 2,
            remaining: 0.,
            duration: 0.,
        };
        near(c.step(0.01).unwrap(), 0.25);
        c.engage(0.25).unwrap();
        near(c.step(0.).unwrap(), 0.25);
        near(c.step(0.125).unwrap(), 0.625);
        c.engage(0.1).unwrap(); // Already transitioning: ignored.
        near(c.duration, 0.25);
        near(c.step(0.125).unwrap(), 1.);
        assert_eq!(c.state, 1); // Exact zero does not enter state zero.
        near(c.step(0.01).unwrap(), 1.);
        assert_eq!(c.state, 1); // Timer only decrements while positive.
    }
    #[test]
    fn clutch_overshoot_and_zero_duration() {
        let mut c = ClutchTransition {
            state: 2,
            remaining: 0.,
            duration: 0.,
        };
        c.engage(0.1).unwrap();
        near(c.step(0.11).unwrap(), 1.);
        assert_eq!(c.state, 0);
        c.state = 2;
        c.engage(0.).unwrap();
        assert_eq!(c.state, 0);
    }
    #[test]
    fn recovered_bmw_rotational_divisor() {
        near(engine_rotational_divisor(10., false).unwrap(), 0.5);
        near(engine_rotational_divisor(10., true).unwrap(), 0.175);
    }
    #[test]
    fn recovered_bmw_drag_domain_and_clamping() {
        let drag =
            |rpm| engine_drag_torque(100., rpm, 800., 9500., 8500., &[0.7, 0.8, 0.9]).unwrap();
        near(drag(0.), -70.);
        near(drag(5150.), -80.);
        near(drag(8500.), -87.70115);
        near(drag(20000.), drag(8500.));
        near(
            engine_drag_torque(100., 800., 800., 9500., 8500., &[1.5]).unwrap(),
            -150.,
        );
        near(
            engine_drag_torque(100., 800., 800., 9500., 8500., &[1.5, 1.5]).unwrap(),
            -100.,
        );
    }
    #[test]
    fn host_rejects_unresolved_or_nonfinite_inputs() {
        assert!(engine_rotational_divisor(f32::NAN, false).is_err());
        assert!(engine_drag_torque(100., 800., 800., 9500., 8500., &[]).is_err());
        let mut c = ClutchTransition {
            state: 2,
            remaining: 0.,
            duration: 0.,
        };
        assert!(c.step(f32::NAN).is_err());
    }

    #[test]
    fn low_gear_open_predicate_and_native_fifty_millisecond_request() {
        let mut c = ClutchTransition {
            state: 0,
            remaining: 0.,
            duration: 0.,
        };
        c.request_for_gear(2, 84., 84., 84., 0.09).unwrap();
        assert_eq!(c.state, 2);
        c.request_for_gear(2, 84., 84., 84., 0.3).unwrap();
        assert_eq!(c.state, 1);
        near(c.duration, 0.05);
        // Open requires BOTH angular speeds below the threshold.
        c.state = 2;
        c.request_for_gear(2, 84., 200., 84., 0.).unwrap();
        assert_eq!(c.state, 1);
        c.state = 2;
        c.request_for_gear(2, 200., 84., 84., 0.).unwrap();
        assert_eq!(c.state, 1);
    }

    #[test]
    fn internal_negative_net_torque_is_not_engaging_clutch_output() {
        let t = clutch_torque(1, 100., 84., -19., 0.25, 4, 0.).unwrap();
        near(t.output_nm, 80.);
        near(t.reaction_nm, -80.);
        near(
            clutch_torque(2, 100., 84., -19., 0.25, 4, 0.)
                .unwrap()
                .output_nm,
            0.,
        );
        near(
            clutch_torque(0, 100., 84., -19., 1., 4, 0.)
                .unwrap()
                .output_nm,
            -19.,
        );
    }

    #[test]
    fn coupled_feedback_uses_min_correction_and_contact_fraction() {
        let t = clutch_torque(0, 100., 84., 100., 1., 4, 0.).unwrap();
        let corrected = coupled_clutch_correction(t, 100., 0.5, 10., 4., 0., 4).unwrap();
        near(corrected.output_nm, 100. - 10. / 2.8);
        near(corrected.reaction_nm, -100. + 10. / 2.8);
        let positive = coupled_clutch_correction(t, 100., 0.5, -10., 4., 0., 4).unwrap();
        near(positive.output_nm, 100.);
        near(positive.reaction_nm, -100. - 10. / 2.8);
    }
}
