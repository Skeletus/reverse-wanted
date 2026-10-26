//! Ordinary EngineRacer 6af740 crank/coupling boundary. See powertrain.md.
//! Boost, damaged-engine overrides, oscillation and automatic gear choice remain
//! caller responsibilities. No body-speed-derived engine RPM or torque clamp.
use crate::native_powertrain::{clutch_torque, coupled_clutch_correction, ClutchTransition};

/// 691af0: original ordinal indexes transmission array header+40, values+48.
/// Missing native fallback memory is rejected rather than invented by the host.
pub fn gear_efficiency(samples: &[f32], gear: u32) -> Result<f32, &'static str> {
    if samples.is_empty() || !samples.iter().all(|v| v.is_finite()) {
        return Err("invalid native gear efficiency array");
    }
    samples
        .get(gear as usize)
        .copied()
        .ok_or("native gear efficiency ordinal out of range")
}

pub fn gear_efficiencies_from_layout(layout: &[u8]) -> Result<Vec<f32>, &'static str> {
    let word = |at: usize| -> Result<u32, &'static str> {
        Ok(u32::from_le_bytes(
            layout
                .get(at..at + 4)
                .ok_or("transmission efficiency layout truncated")?
                .try_into()
                .map_err(|_| "transmission efficiency word")?,
        ))
    };
    let count = (word(0x40)? >> 16) as usize;
    if count == 0 || word(0x44)? != 4 {
        return Err("unsupported transmission efficiency array");
    }
    let mut out = Vec::with_capacity(count.min(layout.len() / 4));
    for n in 0..count {
        let value = f32::from_bits(word(0x48 + n * 4)?);
        if !value.is_finite() {
            return Err("nonfinite transmission efficiency");
        }
        out.push(value);
    }
    Ok(out)
}

/// 66c180: peak sampled torque (including the explicitly supplied66bcc0
/// modifiers), not an interpolated maximum. Strict comparison keeps first tie.
pub fn peak_torque_rpm(
    samples: &[f32],
    boost: &[f32],
    idle: f32,
    domain: f32,
    limiter: f32,
) -> Result<f32, &'static str> {
    if samples.len() != boost.len()
        || samples.is_empty()
        || domain < idle
        || limiter < idle
        || !samples
            .iter()
            .chain(boost.iter())
            .chain([idle, domain, limiter].iter())
            .all(|x| x.is_finite())
    {
        return Err("invalid native peak-torque samples");
    }
    if samples.len() == 1 {
        return Ok(idle);
    }
    let mut best = 0f32;
    let mut peak = idle;
    let mut rpm = idle;
    for (&torque, &modifier) in samples.iter().zip(boost) {
        let value = (1. + modifier as f64) * torque as f64;
        if (best as f64) < value {
            best = value as f32;
            peak = rpm;
        }
        rpm = ((domain as f64 - idle as f64) / (samples.len() - 1) as f64 + rpm as f64) as f32;
    }
    Ok(peak.clamp(idle, limiter))
}

/// 66bc60/66bcc0 without a performance modifier packet, throttle one.
/// Layout offsets +0 low boost,+8 vacuum,+c threshold fraction,+18 high boost.
pub fn ordinary_induction_boost(
    rpm: f32,
    idle: f32,
    limiter: f32,
    low: f32,
    vacuum: f32,
    threshold_fraction: f32,
    high: f32,
) -> Result<f32, &'static str> {
    if ![rpm, idle, limiter, low, vacuum, threshold_fraction, high]
        .iter()
        .all(|x| x.is_finite())
        || limiter < idle
    {
        return Err("invalid ordinary induction inputs");
    }
    if low <= 0. && high <= 0. {
        return Ok(0.);
    }
    let threshold =
        ((limiter as f64 - idle as f64) * threshold_fraction as f64 + idle as f64) as f32;
    if rpm < threshold {
        Ok(if vacuum < 0. {
            (ramp(rpm, idle, threshold) as f64 * vacuum as f64) as f32
        } else {
            0.
        })
    } else {
        let t = ramp(rpm, threshold, limiter);
        Ok((t as f64 * high as f64 + (1. - t as f64) * low as f64) as f32)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct InductionConfig {
    pub low_boost: f32,
    pub high_boost: f32,
    pub vacuum: f32,
    pub threshold_fraction: f32,
    pub rise_seconds: f32,
    pub fall_seconds: f32,
}
impl InductionConfig {
    /// 66bb30: absent0, thresholded1, unthresholded2.
    pub fn kind(self) -> u32 {
        if self.high_boost <= 0. && self.low_boost <= 0. {
            0
        } else if self.threshold_fraction > 0. {
            1
        } else {
            2
        }
    }
    /// 692c50 ordinary torque-affecting state. Pressure display+94 omitted;
    /// it does not feed back into+98 torque multiplier.
    #[allow(clippy::too_many_arguments)] // Explicit original owner/input boundary.
    pub fn step(
        self,
        spool: &mut f32,
        rpm: f32,
        idle: f32,
        limiter: f32,
        throttle: f32,
        shifting: bool,
        dt: f32,
    ) -> Result<f32, &'static str> {
        if ![
            self.low_boost,
            self.high_boost,
            self.vacuum,
            self.threshold_fraction,
            self.rise_seconds,
            self.fall_seconds,
            *spool,
            rpm,
            idle,
            limiter,
            throttle,
            dt,
        ]
        .iter()
        .all(|v| v.is_finite())
            || dt < 0.
        {
            return Err("invalid induction state");
        }
        if self.kind() == 0 {
            *spool = 0.;
            return Ok(0.);
        }
        let threshold =
            ((limiter as f64 - idle as f64) * self.threshold_fraction as f64 + idle as f64) as f32;
        let target = if shifting || self.kind() == 1 && rpm < threshold {
            0.
        } else {
            ramp(throttle, 0., 0.5)
        };
        if *spool > target {
            *spool = if self.fall_seconds <= 0.000001_f32 {
                target
            } else {
                ((*spool as f64 - dt as f64 / self.fall_seconds as f64) as f32).max(target)
            };
        } else if *spool < target {
            *spool = if self.rise_seconds <= 0.000001_f32 {
                target
            } else {
                ((*spool as f64 + dt as f64 / self.rise_seconds as f64) as f32).min(target)
            };
        }
        *spool = spool.clamp(0., 1.);
        let boost = ordinary_induction_boost(
            rpm,
            idle,
            limiter,
            self.low_boost,
            self.vacuum,
            self.threshold_fraction,
            self.high_boost,
        )?;
        Ok((*spool as f64 * boost as f64) as f32)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CrankState {
    pub omega: f32,
    pub coupled_omega: f32,
    pub prior_delta_rpm: f32,
    pub clutch: ClutchTransition,
}

#[derive(Clone, Copy, Debug)]
pub struct CrankInput {
    pub dt: f32,
    /// Original ordinals reverse0, neutral1, first2.
    pub gear: u32,
    pub throttle: f32,
    pub idle_rpm: f32,
    pub limiter_rpm: f32,
    /// EngineRacer+190; must be recovered/provided, not guessed.
    pub rpm_ramp_upper: f32,
    pub positive_torque_nm: f32,
    pub drag_torque_nm: f32,
    /// Ratio magnitude from691ac0, before native direction and dynamic multiplier.
    pub gear_ratio: f32,
    pub final_drive: f32,
    pub rotational_divisor: f32,
    pub front_drive_fraction: f32,
    pub gear_efficiency: f32,
    /// Transmission layout+6c and+74.
    pub ratio_boost: f32,
    pub reaction_factor: f32,
    /// Engine interface+10 determines clutch scaling of ratio boost.
    pub scale_ratio_boost_by_clutch: bool,
    pub wheel_omega: [f32; 4],
    pub wheel_contact: [bool; 4],
    pub surface_lateral: [f32; 4],
    /// Original owner speed accessor, metres/second (not absolute value).
    pub owner_speed: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct CrankOutput {
    pub engine_rpm: f32,
    pub engine_accel: f32,
    pub net_engine_nm: f32,
    pub shaft_torque_nm: f32,
    pub effective_ratio: f32,
    pub wheel_omega: [f32; 4],
}

fn ramp(v: f32, lo: f32, hi: f32) -> f32 {
    if (hi as f64 - lo as f64) <= 0.000001_f32 as f64 {
        0.
    } else {
        (((v as f64 - lo as f64) / (hi as f64 - lo as f64)) as f32).clamp(0., 1.)
    }
}
fn driven(axle: usize, front: f32) -> bool {
    if axle == 0 {
        front > 0.
    } else {
        front < 1.
    }
}

/// 692140: choose greatest absolute driven-axle mean, or direction-extreme
/// mean constrained by zero. Assembly resolves decompiler stack alias errors.
pub fn selected_wheel_omega(w: [f32; 4], front: f32, reverse: bool, directional: bool) -> f32 {
    let mut selected = 0f32;
    for axle in 0..2 {
        if driven(axle, front) {
            let mean = ((w[axle * 2] as f64 + w[axle * 2 + 1] as f64) * 0.5) as f32;
            if directional {
                selected = if reverse {
                    selected.min(mean)
                } else {
                    selected.max(mean)
                };
            } else if mean.abs() > selected.abs() {
                selected = mean;
            }
        }
    }
    selected
}

/// 692380: target applies an equal delta; only low-speed/airborne axle pairs
/// are first averaged. Preserve high-speed differential wheel angular speeds.
pub fn align_driven_wheels(
    w: &mut [f32; 4],
    contact: [bool; 4],
    front: f32,
    speed: f32,
    target: f32,
) {
    let delta = (target as f64 - selected_wheel_omega(*w, front, false, false) as f64) as f32;
    for axle in 0..2 {
        if driven(axle, front) {
            let a = axle * 2;
            if speed as f64 * 2.236989974975586 < 40. || (!contact[a] && !contact[a + 1]) {
                let mean = ((w[a] as f64 + w[a + 1] as f64) * 0.5) as f32;
                w[a] = mean;
                w[a + 1] = mean;
            }
            w[a] = (w[a] as f64 + delta as f64) as f32;
            w[a + 1] = (w[a + 1] as f64 + delta as f64) as f32;
        }
    }
}

/// 692690 only clamps driven wheels WITHOUT ground contact.
pub fn limit_airborne_wheels(w: &mut [f32; 4], contact: [bool; 4], front: f32, limit: f32) {
    for n in 0..4 {
        if driven(n / 2, front) && !contact[n] {
            w[n] = if (w[n] as f64 * limit as f64) < 0. {
                0.
            } else if limit >= 0. {
                w[n].min(limit)
            } else {
                w[n].max(limit)
            };
        }
    }
}

fn reaction_curve(x: f32) -> f32 {
    const P: [[f32; 2]; 5] = [
        [-10., 1.],
        [-7.5, 0.96],
        [-3.5, 0.925],
        [-0.3, 0.875],
        [-0.05, 0.],
    ];
    if x <= P[0][0] {
        return P[0][1];
    }
    for p in P.windows(2) {
        if x <= p[1][0] {
            let t = ((x as f64 - p[0][0] as f64) / (p[1][0] as f64 - p[0][0] as f64)) as f32;
            return (t as f64 * p[1][1] as f64 + (1. - t as f64) * p[0][1] as f64) as f32;
        }
    }
    P[4][1]
}

pub fn step(state: &mut CrankState, i: CrankInput) -> Result<CrankOutput, &'static str> {
    if i.dt <= 0.
        || i.rotational_divisor <= 0.
        || i.limiter_rpm <= i.idle_rpm
        || !(0. ..=1.).contains(&i.front_drive_fraction)
        || ![
            i.dt,
            i.throttle,
            i.idle_rpm,
            i.limiter_rpm,
            i.rpm_ramp_upper,
            i.positive_torque_nm,
            i.drag_torque_nm,
            i.gear_ratio,
            i.final_drive,
            i.rotational_divisor,
            i.front_drive_fraction,
            i.gear_efficiency,
            i.ratio_boost,
            i.reaction_factor,
            i.owner_speed,
            state.omega,
            state.coupled_omega,
            state.prior_delta_rpm,
        ]
        .iter()
        .chain(i.wheel_omega.iter())
        .chain(i.surface_lateral.iter())
        .all(|v| v.is_finite())
    {
        return Err("invalid ordinary crank context");
    }
    let idle = (i.idle_rpm as f64 * f32::from_bits(0x3dd67750) as f64) as f32;
    let upper = (i.limiter_rpm as f64 * f32::from_bits(0x3dd67750) as f64) as f32;
    let rpm = (state.omega as f64 * f32::from_bits(0x4118c9eb) as f64) as f32;
    let count = i.wheel_contact.iter().filter(|c| **c).count() as u32;
    let factor = state.clutch.step(i.dt)?;
    let direction = if i.gear == 0 { -1. } else { 1. };
    let mut ratio = (i.gear_ratio as f64 * i.final_drive as f64 * direction) as f32;
    if i.ratio_boost > 0. {
        let boost = ((1. - ramp(rpm, i.idle_rpm, i.rpm_ramp_upper) as f64)
            * i.ratio_boost as f64
            * i.throttle as f64) as f32;
        ratio = ((1.
            + boost as f64
                * if i.scale_ratio_boost_by_clutch {
                    factor as f64
                } else {
                    1.
                })
            * ratio as f64) as f32;
    }
    if ratio == 0. && i.gear != 1 {
        return Err("native zero ratio early return requires caller policy");
    }
    state
        .clutch
        .request_for_gear(i.gear, state.omega, state.coupled_omega, idle, i.throttle)?;
    let unrestricted =
        selected_wheel_omega(i.wheel_omega, i.front_drive_fraction, i.gear == 0, false);
    let selected = selected_wheel_omega(i.wheel_omega, i.front_drive_fraction, i.gear == 0, true);
    let coupled = (((upper as f64 - idle as f64) / upper as f64) * ratio as f64 * selected as f64
        + idle as f64) as f32;
    let acceleration = ((coupled as f64 - state.coupled_omega as f64) / i.dt as f64) as f32;
    state.coupled_omega = coupled;
    let drag = if i.gear != 1
        && state.clutch.state == 0
        && direction * i.drag_torque_nm as f64 * unrestricted as f64 > 0.
    {
        -i.drag_torque_nm
    } else {
        i.drag_torque_nm
    };
    let net = (i.positive_torque_nm as f64 * i.throttle as f64
        + drag as f64 * (1. - i.throttle as f64)) as f32;
    let mut t = clutch_torque(
        if i.gear == 1 { 2 } else { state.clutch.state },
        state.omega,
        coupled,
        net,
        factor,
        count,
        state.prior_delta_rpm,
    )?;
    let mut wheels = i.wheel_omega;
    if i.gear != 1 && state.clutch.state == 0 {
        t = coupled_clutch_correction(
            t,
            net,
            i.rotational_divisor,
            acceleration,
            ratio,
            i.front_drive_fraction,
            count,
        )?;
        if count > 0 {
            let mut mean = 0.;
            let mut n = 0.;
            for axle in 0..2 {
                if driven(axle, i.front_drive_fraction) {
                    mean += (i.surface_lateral[axle * 2] as f64
                        + i.surface_lateral[axle * 2 + 1] as f64)
                        as f32;
                    n += 2.;
                }
            }
            mean = (mean as f64 / n) as f32;
            let delta = (coupled as f64 - state.omega as f64) as f32;
            if i.throttle > 0.2 && direction * mean as f64 > 0.1 && i.gear <= 2 && delta < 0. {
                state.coupled_omega = state.omega;
                align_driven_wheels(
                    &mut wheels,
                    i.wheel_contact,
                    i.front_drive_fraction,
                    i.owner_speed,
                    (state.omega as f64 / ratio as f64) as f32,
                );
            } else {
                t.reaction_nm = (t.reaction_nm as f64
                    + (delta as f64 * 20.).clamp(-(net.abs() as f64), net.abs() as f64))
                    as f32;
            }
        }
    }
    if i.gear == 0 || i.gear == 2 {
        let sum = (t.reaction_nm as f64 + net as f64) as f32;
        if t.reaction_nm < net && sum < 0. {
            t.reaction_nm = (t.reaction_nm as f64
                + reaction_curve((sum as f64 * 1000.) as f32) as f64
                    * i.reaction_factor as f64
                    * sum as f64) as f32;
        }
    }
    if i.gear != 1
        && i.gear <= 2
        && i.throttle > 0.
        && state.clutch.state == 0
        && (t.reaction_nm as f64 * net as f64) < 0.
    {
        let f = 1.
            - i.reaction_factor as f64
                * i.throttle as f64
                * (1. - ramp(rpm, i.idle_rpm, i.rpm_ramp_upper) as f64 * i.throttle as f64);
        t.reaction_nm = (f * f * t.reaction_nm as f64) as f32;
    }
    let accel = ((t.reaction_nm as f64 + net as f64) / i.rotational_divisor as f64) as f32;
    state.omega =
        (state.omega as f64 + accel as f64 * i.dt as f64).clamp(idle as f64, upper as f64) as f32;
    if ratio != 0. {
        let limit = (upper as f64 / ratio as f64) as f32;
        limit_airborne_wheels(&mut wheels, i.wheel_contact, i.front_drive_fraction, limit);
        if state.coupled_omega > upper {
            if t.output_nm as f64 * ratio as f64 > 0. {
                t.output_nm = 0.;
            }
            state.coupled_omega = upper;
            align_driven_wheels(
                &mut wheels,
                i.wheel_contact,
                i.front_drive_fraction,
                i.owner_speed,
                limit,
            );
        }
    }
    state.prior_delta_rpm = t.prior_delta_rpm;
    Ok(CrankOutput {
        engine_rpm: (state.omega as f64 * f32::from_bits(0x4118c9eb) as f64) as f32,
        engine_accel: accel,
        net_engine_nm: net,
        shaft_torque_nm: (i.gear_efficiency as f64 * t.output_nm as f64 * ratio as f64) as f32,
        effective_ratio: ratio,
        wheel_omega: wheels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn efficiency_layout_and_ordinal_use_native_array() {
        let mut layout = vec![0u8; 0x84];
        layout[0x40..0x44].copy_from_slice(&0x00090009u32.to_le_bytes());
        layout[0x44..0x48].copy_from_slice(&4u32.to_le_bytes());
        for n in 0..9 {
            layout[0x48 + n * 4..0x4c + n * 4].copy_from_slice(&1f32.to_le_bytes());
        }
        let samples = gear_efficiencies_from_layout(&layout).unwrap();
        assert_eq!(samples, vec![1.; 9]);
        assert_eq!(gear_efficiency(&samples, 2).unwrap(), 1.);
        assert!(gear_efficiency(&samples, 9).is_err());
        assert!(gear_efficiencies_from_layout(&layout[..0x60]).is_err());
        layout[0x48..0x4c].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(gear_efficiencies_from_layout(&layout).is_err());
        layout[0x44..0x48].copy_from_slice(&8u32.to_le_bytes());
        assert!(gear_efficiencies_from_layout(&layout).is_err());
    }
    #[test]
    fn bmw_peak_and_spool_are_original_sample_algorithms() {
        let c = InductionConfig {
            low_boost: 0.2,
            high_boost: 0.2,
            vacuum: -0.05,
            threshold_fraction: 0.2,
            rise_seconds: 2.,
            fall_seconds: 0.25,
        };
        assert_eq!(c.kind(), 1);
        let samples = [170., 251., 340., 428., 467., 452., 411., 375., 350.];
        let boosts: Vec<_> = (0..9)
            .map(|n| {
                ordinary_induction_boost(
                    800. + n as f32 * 1087.5,
                    800.,
                    8500.,
                    0.2,
                    -0.05,
                    0.2,
                    0.2,
                )
                .unwrap()
            })
            .collect();
        assert_eq!(
            peak_torque_rpm(&samples, &boosts, 800., 9500., 8500.).unwrap(),
            5150.
        );
        let mut spool = 0.;
        assert_eq!(
            c.step(&mut spool, 800., 800., 8500., 1., false, 1.)
                .unwrap(),
            0.
        );
        assert_eq!(spool, 0.); //Thresholded type does not spool at idle.
        let boost = c
            .step(&mut spool, 5150., 800., 8500., 1., false, 1.)
            .unwrap();
        assert_eq!(spool, 0.5);
        assert!((boost - 0.1).abs() < 0.00001);
        c.step(&mut spool, 5150., 800., 8500., 1., true, 0.125)
            .unwrap();
        assert_eq!(spool, 0.);
    }
    #[test]
    fn selection_preserves_native_direction() {
        assert_eq!(
            selected_wheel_omega([0., 0., -10., -20.], 0., false, true),
            0.
        );
        assert_eq!(
            selected_wheel_omega([0., 0., -10., -20.], 0., true, true),
            -15.
        );
        assert_eq!(
            selected_wheel_omega([0., 0., -10., -20.], 0., false, false),
            -15.
        );
    }
    #[test]
    fn alignment_preserves_high_speed_differential() {
        let mut w = [0., 0., 10., 20.];
        align_driven_wheels(&mut w, [true; 4], 0., 30., 25.);
        assert_eq!(w, [0., 0., 20., 30.]);
        align_driven_wheels(&mut w, [true; 4], 0., 0., 15.);
        assert_eq!(w, [0., 0., 15., 15.]);
    }
    #[test]
    fn airborne_limit_does_not_clamp_contacting_wheel() {
        let mut w = [0., 0., -5., 100.];
        limit_airborne_wheels(&mut w, [true, false, false, true], 0., 50.);
        assert_eq!(w, [0., 0., 0., 100.]);
    }
    #[test]
    fn partial_throttle_rest_cannot_directly_apply_negative_engine_blend() {
        let idle = (800f64 * f32::from_bits(0x3dd67750) as f64) as f32;
        let mut s = CrankState {
            omega: idle,
            coupled_omega: idle,
            prior_delta_rpm: 0.,
            clutch: ClutchTransition {
                state: 2,
                remaining: 0.,
                duration: 0.,
            },
        };
        let i = CrankInput {
            dt: 1. / 60.,
            gear: 2,
            throttle: 0.3,
            idle_rpm: 800.,
            limiter_rpm: 8500.,
            rpm_ramp_upper: 5000.,
            positive_torque_nm: 100.,
            drag_torque_nm: -70.,
            gear_ratio: 3.,
            final_drive: 3.,
            rotational_divisor: 0.5,
            front_drive_fraction: 0.,
            gear_efficiency: 1.,
            ratio_boost: 0.3,
            reaction_factor: 0.8,
            scale_ratio_boost_by_clutch: false,
            wheel_omega: [0.; 4],
            wheel_contact: [true; 4],
            surface_lateral: [1.; 4],
            owner_speed: 0.,
        };
        let o = step(&mut s, i).unwrap();
        assert!((o.net_engine_nm + 19.).abs() < 0.0001);
        assert_eq!(o.shaft_torque_nm, 0.);
        assert_eq!(o.wheel_omega, [0.; 4]);
        assert_eq!(s.clutch.state, 1);
        assert_eq!(s.clutch.duration, 0.05);
    }
}
