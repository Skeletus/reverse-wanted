//! Native player steering algorithms, active in the native playable profile. See analysis/m5/player-steering.md.
//! Dependency scalars are explicit; this does not assume their host adapters.

/// Native 0x653d10 timed circular history. Zero value/zero timestamp mark an
/// unused slot; retain the native count and sum rules rather than a time-weighted
/// mean. Only zero-filled reset (the steering constructor's use) is exposed.
#[derive(Clone, Debug)]
pub struct TimedHistory {
    values: Vec<f32>,
    times: Vec<f32>,
    window: f32,
    sum: f32,
    mean: f32,
    count: u8,
    write: usize,
    oldest: usize,
    last_time: Option<f32>,
}

impl TimedHistory {
    /// 0x65c5a0(window, samples_per_second), then 0x653ca0(0).
    pub fn new(window: f32, samples_per_second: f32) -> Result<Self, &'static str> {
        if !window.is_finite()
            || !samples_per_second.is_finite()
            || window <= 0.
            || samples_per_second <= 0.
        {
            return Err("invalid native history configuration");
        }
        let capacity = (window as f64 * samples_per_second as f64 + 0.5) as usize;
        if !(1..=255).contains(&capacity) {
            return Err("native history capacity out of byte range");
        }
        Ok(Self {
            values: vec![0.; capacity],
            times: vec![0.; capacity],
            window,
            sum: 0.,
            mean: 0.,
            count: 0,
            write: 0,
            oldest: 0,
            last_time: None,
        })
    }

    pub fn mean(&self) -> f32 {
        self.mean
    }
    pub fn capacity(&self) -> usize {
        self.values.len()
    }
    pub fn sample_count(&self) -> u8 {
        self.count
    }

    pub fn push(&mut self, value: f32, time: f32) -> Result<f32, &'static str> {
        if !value.is_finite()
            || !time.is_finite()
            || time < 0.
            || self.last_time.is_some_and(|previous| time < previous)
        {
            return Err("invalid native history sample or nonmonotonic time");
        }
        let mut next = self.clone();
        if next.values[next.write] == 0. && next.times[next.write] == 0. {
            next.count = next.count.wrapping_add(1);
        } else {
            next.sum = (next.sum as f64 - next.values[next.write] as f64) as f32;
        }
        next.sum = (next.sum as f64 + value as f64) as f32;
        next.values[next.write] = value;
        next.times[next.write] = time;
        // The newest sample has age zero, bounding this loop to one traversal
        // for a valid positive window; the guard is host validation only.
        let mut visited = 0;
        while time as f64 - next.times[next.oldest] as f64 > next.window as f64 {
            if visited >= next.values.len() {
                return Err("native history expiration did not converge");
            }
            if next.times[next.oldest] > 0. {
                next.sum = (next.sum as f64 - next.values[next.oldest] as f64) as f32;
                next.values[next.oldest] = 0.;
                next.times[next.oldest] = 0.;
                next.count = next.count.wrapping_sub(1);
            }
            next.oldest = (next.oldest + 1) % next.values.len();
            visited += 1;
        }
        next.write = (next.write + 1) % next.values.len();
        if next.count == 0 {
            return Err("native history sample count is zero");
        }
        next.mean = (next.sum as f64 / next.count as f64) as f32;
        next.last_time = Some(time);
        *self = next;
        Ok(self.mean)
    }
}

/// Original player histories and update order; target helper 0x68e9e0 remains
/// an explicit input until rear-wheel, owner and transient dependencies are wired.
#[derive(Clone, Debug)]
pub struct PlayerSteeringHistory {
    pub previous_degrees: f32,
    pub previous_mapped_input: f32,
    pub input_history: TimedHistory,
    pub rate_history: TimedHistory,
    /// Suspension+12c, reset68df60 initializes45 degrees.
    pub previous_maximum_degrees: f32,
}

impl PlayerSteeringHistory {
    pub fn new() -> Self {
        Self {
            previous_degrees: 0.,
            previous_mapped_input: 0.,
            input_history: TimedHistory::new(0.55, 60.).unwrap(),
            rate_history: TimedHistory::new(0.15, 60.).unwrap(),
            previous_maximum_degrees: 45.,
        }
    }

    /// `time` is the original clock's absolute seconds, not a tick count.
    /// Context supplies raw input +0x8c, local forward velocity +0x48 and dt +0xc0.
    pub fn step(
        &mut self,
        mut input: PlayerSteeringInput,
        forward_velocity: f32,
        time: f32,
    ) -> Result<PlayerSteeringOutput, &'static str> {
        if input.dt <= 0. || !forward_velocity.is_finite() {
            return Err("invalid steering history context");
        }
        let mut next = self.clone();
        input.previous_degrees = next.previous_degrees;
        let mut mapped = input.raw_input;
        if input.input_mode == 0 {
            let rate = ((input.raw_input as f64 - next.previous_mapped_input as f64)
                / input.dt as f64) as f32;
            let value = lookup(&[1., 1.05, 1.1, 1.5, 2.2, 3.1], 0., 0.5, rate.abs())?;
            let average = next.rate_history.push(value, time)?;
            let speed_factor = lookup(
                &[1., 1., 1., 0.56, 0.5, 0.35, 0.3, 0.3, 0.3, 0.3],
                0.,
                0.05625,
                forward_velocity,
            )?;
            let history_factor = lookup(
                &[1., 1.05, 1.1, 1.2, 1.3, 1.4],
                0.,
                5.,
                next.input_history.mean().abs(),
            )?;
            input.response_degrees_per_second =
                response_rate(speed_factor, average, history_factor)?;
            mapped = lookup(
                &[
                    -1., -0.712, -0.453, -0.303, -0.216, -0.148, -0.116, -0.08, -0.061, -0.034, 0.,
                    0.034, 0.061, 0.08, 0.116, 0.148, 0.216, 0.303, 0.453, 0.712, 1.,
                ],
                -1.,
                10.,
                input.raw_input,
            )?;
        }
        let output = player_steering(input)?;
        next.previous_degrees = output.stored_degrees;
        next.previous_mapped_input = mapped;
        next.input_history.push(mapped, time)?;
        *self = next;
        Ok(output)
    }

    /// Dependency-complete ordinary player central input:68e9e0 then69e820.
    pub fn step_context(
        &mut self,
        c: PlayerSteeringContext,
        config: PlayerSteeringConfig,
        time: f32,
    ) -> Result<PlayerSteeringOutput, &'static str> {
        let mut next = self.clone();
        let maximum = maximum_steering_degrees(
            &mut next.previous_maximum_degrees,
            c,
            next.input_history.mean(),
            config,
        )?;
        let output = next.step(
            PlayerSteeringInput {
                raw_input: c.raw_input,
                previous_degrees: next.previous_degrees,
                maximum_degrees: maximum,
                response_degrees_per_second: 0.,
                tire_scale: config.tire_scale,
                input_mode: config.input_mode,
                transient_blend: c.transient_blend,
                dt: c.dt,
            },
            c.forward_velocity,
            time,
        )?;
        *self = next;
        Ok(output)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PlayerSteeringConfig {
    pub tire_scale: f32,
    pub input_mode: u32,
    /// Original direct float8f8ab4.
    pub target_input_gain: f32,
    /// Original direct float8ab240.
    pub transient_speed_scale: f32,
}
impl PlayerSteeringConfig {
    pub fn validate(self) -> Result<(), &'static str> {
        if self.tire_scale <= 0.
            || ![
                self.tire_scale,
                self.target_input_gain,
                self.transient_speed_scale,
            ]
            .iter()
            .all(|v| v.is_finite())
        {
            Err("invalid native player steering profile")
        } else {
            Ok(())
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PlayerSteeringContext {
    pub raw_input: f32,
    pub forward_velocity: f32,
    pub throttle: f32,
    pub brake: f32,
    pub handbrake: f32,
    pub dt: f32,
    /// Wheelordinals2,3 +118: native slip-angle turns before this wheel update.
    pub rear_slip_turns: [f32; 2],
    /// Owner+cc packet firstfloat, absent in the ordinary host adapter.
    pub owner_modifier: Option<f32>,
    /// Suspension+1a4. Native reset0; ordinary update decays bydt.
    pub transient_remaining: f32,
    /// 653790(runtime937888,1-transient_remaining), required only whenactive.
    pub transient_curve_output: Option<f32>,
    /// Suspension+f8, reset each ordinary step0 unless controller virtual40 true.
    pub transient_blend: f32,
}

/// 68e9e0 full target-helper arithmetic, preserving the zero-slew history hold.
pub fn maximum_steering_degrees(
    previous: &mut f32,
    c: PlayerSteeringContext,
    history_mean: f32,
    g: PlayerSteeringConfig,
) -> Result<f32, &'static str> {
    if ![
        c.raw_input,
        c.forward_velocity,
        c.throttle,
        c.brake,
        c.handbrake,
        c.dt,
        c.rear_slip_turns[0],
        c.rear_slip_turns[1],
        c.transient_remaining,
        c.transient_blend,
        history_mean,
        *previous,
        g.tire_scale,
        g.target_input_gain,
        g.transient_speed_scale,
    ]
    .iter()
    .all(|x| x.is_finite())
        || c.dt <= 0.
        || g.tire_scale <= 0.
        || c.owner_modifier.is_some_and(|v| !v.is_finite())
    {
        return Err("invalid native steering target context");
    }
    if g.input_mode == 2 {
        return Ok(45.);
    }
    const DEFAULT: [f32; 10] = [40., 20., 10., 5.5, 4.5, 3.25, 2.9, 2.9, 2.9, 2.9];
    const ALTERNATE: [f32; 10] = [45., 15., 11., 8., 7., 7., 7., 7., 7., 7.];
    const SPEED: [f32; 10] = [1., 1., 1., 0.56, 0.5, 0.35, 0.3, 0.3, 0.3, 0.3];
    let base = lookup(
        if g.input_mode == 1 {
            &ALTERNATE
        } else {
            &DEFAULT
        },
        0.,
        f32::from_bits(0x3d666666),
        c.forward_velocity,
    )?;
    let input_factor = (1.
        - ((c.throttle as f64 + 1.) - (c.handbrake as f64 + c.brake as f64) * 0.5) * 0.5)
        as f32;
    let speed = lookup(&SPEED, 0., f32::from_bits(0x3d666666), c.forward_velocity)?;
    let input_factor =
        (speed as f64 * g.target_input_gain as f64 * input_factor as f64 + 1.) as f32;
    let history = lookup(&[1., 1., 1.1, 1.2, 1.25, 1.35], 0., 5., history_mean.abs())?;
    let first = (input_factor as f64 * base as f64) as f32;
    let mut maximum = (history as f64 * first as f64) as f32;
    if let Some(owner) = c.owner_modifier {
        maximum = ((owner as f64 * 0.2_f32 as f64 + 1.) * maximum as f64) as f32;
    }
    let remaining = (1. - c.transient_remaining as f64) as f32;
    if c.transient_remaining > 0. && remaining < 1. && remaining > 0. {
        let curve = c
            .transient_curve_output
            .filter(|v| v.is_finite())
            .ok_or("active steering transient requires original937888 curve output")?;
        let speed = (c.forward_velocity as f64 * g.transient_speed_scale as f64).min(1.) as f32;
        maximum =
            (((1. - curve as f64) * (1. - speed as f64) + curve as f64) * maximum as f64) as f32;
    }
    let rear = c.rear_slip_turns.map(|v| (v as f64 * 360.) as f32);
    if c.raw_input > 0. && rear[1] > 0. {
        maximum = maximum.max(rear[1]).min(45.);
    } else if c.raw_input < 0. && rear[0] < 0. {
        maximum = maximum.max(-rear[0]).min(45.);
    } else if history_mean.abs() >= 0.5 {
        // 68ec18 multipliesdt by ORIGINALZERO; preserve its effective hold.
        maximum = maximum.max(*previous);
    }
    maximum = maximum.min(45.);
    *previous = maximum;
    Ok(maximum)
}

impl Default for PlayerSteeringHistory {
    fn default() -> Self {
        Self::new()
    }
}

/// 0x6533b0: uniformly sampled curve with native stored scale, endpoint clamps.
pub fn lookup(samples: &[f32], lower: f32, scale: f32, value: f32) -> Result<f32, &'static str> {
    if samples.is_empty()
        || !samples.iter().all(|v| v.is_finite())
        || ![lower, scale, value].iter().all(|v| v.is_finite())
        || scale <= 0.
    {
        return Err("invalid native steering curve");
    }
    let scaled = (value as f64 - lower as f64) * scale as f64;
    let index = scaled as i32;
    // Native conversion and branch use the extended value for conversion,
    // then its f32 stored copy for interpolation and the negative comparison.
    let stored = scaled as f32;
    if index < 0 || stored < 0. {
        return Ok(samples[0]);
    }
    if index as usize >= samples.len() - 1 {
        return Ok(samples[samples.len() - 1]);
    }
    let mut integer = index as f64;
    if (stored as f64) < integer {
        integer -= 1.;
    }
    let fraction = stored as f64 - integer;
    Ok((fraction * samples[index as usize + 1] as f64
        + (1. - fraction) * samples[index as usize] as f64) as f32)
}

/// Explicit dependencies of 0x69e820. `maximum_degrees` is 0x68e9e0's output;
/// `response_degrees_per_second` is 0x68ec70's output, including its history.
#[derive(Clone, Copy, Debug)]
pub struct PlayerSteeringInput {
    pub raw_input: f32,
    pub previous_degrees: f32,
    pub maximum_degrees: f32,
    pub response_degrees_per_second: f32,
    /// Tires layout +0x48; race BMW 0.9.
    pub tire_scale: f32,
    /// Owner/input mode: zero enables the rate limiter.
    pub input_mode: u32,
    /// Suspension+0xf8 transient blending scalar.
    pub transient_blend: f32,
    pub dt: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct PlayerSteeringOutput {
    /// Written to suspension+0x11c before transient blending.
    pub stored_degrees: f32,
    /// Return value from 0x69e820, consumed by 0x68d6a0.
    pub turns: f32,
}

/// Port 0x69e820's target and rate limit. It stores the unblended degrees,
/// then optionally blends only its returned angle toward input*60 degrees.
pub fn player_steering(input: PlayerSteeringInput) -> Result<PlayerSteeringOutput, &'static str> {
    if ![
        input.raw_input,
        input.previous_degrees,
        input.maximum_degrees,
        input.response_degrees_per_second,
        input.tire_scale,
        input.transient_blend,
        input.dt,
    ]
    .iter()
    .all(|v| v.is_finite())
        || input.dt < 0.
        || input.tire_scale <= 0.
        || input.response_degrees_per_second < 0.
        || !(-1. ..=1.).contains(&input.raw_input)
    {
        return Err("invalid player steering input");
    }
    let mut previous = input.previous_degrees;
    if previous >= 180. {
        previous -= 360.;
    }
    let target =
        (input.maximum_degrees as f64 * input.tire_scale as f64 * input.raw_input as f64) as f32;
    let mut angle = target.clamp(-45., 45.);
    if input.input_mode == 0 {
        let step =
            input.response_degrees_per_second as f64 * input.tire_scale as f64 * input.dt as f64;
        let upper = (previous as f64 + step) as f32;
        let lower = previous as f64 - step;
        angle = (angle as f64).max(lower).min(upper as f64) as f32;
    }
    let stored_degrees = angle;
    if input.transient_blend > 0. {
        angle = ((input.raw_input as f64 * 60. - angle as f64) * input.transient_blend as f64
            + angle as f64) as f32;
    }
    Ok(PlayerSteeringOutput {
        stored_degrees,
        turns: (angle as f64 * (1.0_f32 / 360.0) as f64) as f32,
    })
}

/// Response part of 0x68ec70 after the original timed rate-history mean.
/// Caller supplies 6533b0 outputs for speed curve8f8f6c and history curve8f8f94.
pub fn response_rate(
    speed_curve: f32,
    averaged_input_rate_curve: f32,
    history_curve: f32,
) -> Result<f32, &'static str> {
    if ![speed_curve, averaged_input_rate_curve, history_curve]
        .iter()
        .all(|v| v.is_finite() && *v >= 0.)
    {
        return Err("invalid player steering response dependency");
    }
    let first = (speed_curve as f64 * 180.) as f32;
    let second = (first as f64 * averaged_input_rate_curve as f64) as f32;
    Ok((history_curve as f64 * second as f64) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn target_context() -> PlayerSteeringContext {
        PlayerSteeringContext {
            raw_input: 1.,
            forward_velocity: 0.,
            throttle: 1.,
            brake: 0.,
            handbrake: 0.,
            dt: 1. / 60.,
            rear_slip_turns: [0.; 2],
            owner_modifier: None,
            transient_remaining: 0.,
            transient_curve_output: None,
            transient_blend: 0.,
        }
    }
    fn target_config() -> PlayerSteeringConfig {
        PlayerSteeringConfig {
            tire_scale: 0.9,
            input_mode: 0,
            target_input_gain: 1.45,
            transient_speed_scale: 0.018798204,
        }
    }
    #[test]
    fn target_speed_input_and_rear_feedback_use_original_units() {
        let mut previous = 45.;
        let mut c = target_context();
        let g = target_config();
        near(
            maximum_steering_degrees(&mut previous, c, 0., g).unwrap(),
            40.,
        );
        c.forward_velocity = 80.;
        near(
            maximum_steering_degrees(&mut previous, c, 0., g).unwrap(),
            3.875,
        );
        c.rear_slip_turns = [0., 0.05];
        near(
            maximum_steering_degrees(&mut previous, c, 0., g).unwrap(),
            18.,
        );
        c.raw_input = -1.;
        c.rear_slip_turns = [-0.1, 0.];
        near(
            maximum_steering_degrees(&mut previous, c, 0., g).unwrap(),
            36.,
        );
        c.forward_velocity = -80.;
        c.rear_slip_turns = [0.; 2];
        near(
            maximum_steering_degrees(&mut previous, c, 0., g).unwrap(),
            40.,
        );
    }
    #[test]
    fn target_history_hold_mode_bypass_and_transient_dependencies() {
        let mut previous = 45.;
        let mut c = target_context();
        let mut g = target_config();
        c.forward_velocity = 80.;
        near(
            maximum_steering_degrees(&mut previous, c, 0.5, g).unwrap(),
            45.,
        );
        previous = 12.;
        g.input_mode = 2;
        near(
            maximum_steering_degrees(&mut previous, c, 0., g).unwrap(),
            45.,
        );
        near(previous, 12.);
        g.input_mode = 0;
        c.transient_remaining = 0.5;
        assert!(maximum_steering_degrees(&mut previous, c, 0., g).is_err());
        c.transient_curve_output = Some(0.75);
        assert!(maximum_steering_degrees(&mut previous, c, 0., g)
            .unwrap()
            .is_finite());
    }
    #[test]
    fn complete_player_context_rate_limit_and_shared_history() {
        let mut state = PlayerSteeringHistory::new();
        near(state.previous_maximum_degrees, 45.);
        let result = state
            .step_context(target_context(), target_config(), 1. / 60.)
            .unwrap();
        near(result.stored_degrees, 8.37); //180*3.1*.9/60, beforetarget40*.9.
        assert_eq!(state.input_history.sample_count(), 1);
        assert_eq!(state.rate_history.sample_count(), 1);
        near(state.input_history.mean(), 1.);
        assert!(state
            .step_context(target_context(), target_config(), 0.)
            .is_err());
        assert_eq!(state.input_history.sample_count(), 1);
    }
    fn input() -> PlayerSteeringInput {
        PlayerSteeringInput {
            raw_input: 1.,
            previous_degrees: 0.,
            maximum_degrees: 40.,
            response_degrees_per_second: 180.,
            tire_scale: 0.9,
            input_mode: 0,
            transient_blend: 0.,
            dt: 1. / 60.,
        }
    }
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 0.00001, "{a} != {b}");
    }
    #[test]
    fn original_rate_limit() {
        let out = player_steering(input()).unwrap();
        near(out.stored_degrees, 2.7);
        near(out.turns, 2.7 / 360.);
    }
    #[test]
    fn bypass_and_target_clamp() {
        let mut i = input();
        i.input_mode = 1;
        near(player_steering(i).unwrap().stored_degrees, 36.);
        i.maximum_degrees = 100.;
        near(player_steering(i).unwrap().stored_degrees, 45.);
        i.raw_input = -1.;
        near(player_steering(i).unwrap().stored_degrees, -45.);
    }
    #[test]
    fn transient_does_not_change_stored_angle() {
        let mut i = input();
        i.transient_blend = 0.5;
        let o = player_steering(i).unwrap();
        near(o.stored_degrees, 2.7);
        near(o.turns, 31.35 / 360.);
    }
    #[test]
    fn lookup_clamps_and_interpolates() {
        let c = [40., 20., 10.];
        near(lookup(&c, 0., 0.05625, -1.).unwrap(), 40.);
        near(lookup(&c, 0., 0.05625, 100.).unwrap(), 10.);
        near(lookup(&c, 0., 0.05625, 8.888889).unwrap(), 30.);
    }
    #[test]
    fn native_response_product() {
        near(response_rate(0.5, 1.5, 1.2).unwrap(), 162.);
        assert!(response_rate(f32::NAN, 1., 1.).is_err());
    }

    #[test]
    fn native_timed_history_expires_strictly_after_window() {
        let mut h = TimedHistory::new(0.5, 8.).unwrap();
        near(h.push(2., 1.).unwrap(), 2.);
        near(h.push(4., 1.25).unwrap(), 3.);
        near(h.push(6., 1.5).unwrap(), 4.); // First sample age exactly .5 retained.
        near(h.push(8., 1.625).unwrap(), 6.); // First sample expired.
        assert_eq!(h.sample_count(), 3);
        near(h.push(10., 2.25).unwrap(), 10.);
        assert_eq!(h.sample_count(), 1);
    }

    #[test]
    fn timed_ring_overwrite_and_zero_samples() {
        let mut h = TimedHistory::new(1., 2.).unwrap();
        near(h.push(0., 1.).unwrap(), 0.);
        near(h.push(4., 1.1).unwrap(), 2.);
        near(h.push(8., 1.2).unwrap(), 6.);
        assert_eq!(h.sample_count(), 2);
        assert!(h.push(0., 1.0).is_err());
        near(h.mean(), 6.); // Host rejection leaves state intact.
    }

    #[test]
    fn player_history_uses_native_capacity_and_rate_curve() {
        let mut history = PlayerSteeringHistory::new();
        assert_eq!(history.input_history.capacity(), 33);
        assert_eq!(history.rate_history.capacity(), 9);
        let out = history.step(input(), 0., 1.).unwrap();
        // Input rate60 -> curve cap3.1; response558 deg/s*.9/60=8.37 degrees.
        near(out.stored_degrees, 8.37);
        near(history.previous_mapped_input, 1.);
        near(history.input_history.mean(), 1.);
        near(history.rate_history.mean(), 3.1);
    }
}
