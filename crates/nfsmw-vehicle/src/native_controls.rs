//! Native wheel input/grip modulation 6a9b40, 69ebf0 and 68ef10.
//! Input offsets/evidence: analysis/m5/wheel-controls.md. No hidden owner defaults.
use crate::native_tire::NativeTireState;

#[derive(Clone, Copy, Debug)]
pub struct ControlContext {
    pub dt: f32,               // c0
    pub throttle: f32,         // 4c
    pub brake: f32,            // 5c
    pub handbrake: f32,        // 7c
    pub steering: f32,         // 8c
    pub forward_velocity: f32, // 48
    pub speed_magnitude: f32,  // bc
    pub body_slip_turns: f32,  // 9c
    pub orientation_24: f32,
    pub mode_c8: u16,
    pub mode_cc: u16,
    pub flags: u32,                // c4
    pub forced_brake_mask: u16,    // ce
    pub damage_factor: f32,        // d0
    pub gameplay_grip_factor: f32, // d4
}

#[derive(Clone, Copy, Debug)]
pub struct OwnerControlModifiers {
    pub brake_bias: f32,                // owner modifier+8
    pub lateral_longitudinal_bias: f32, // owner modifier+4
}

#[derive(Clone, Copy, Debug)]
pub struct ControlState {
    pub handbrake_recovery: f32, // suspension+1b0
    pub grip_assist_amount: f32, // suspension+108, before6a9760
    pub transient_blend: f32,    // suspension+f8
}

impl Default for ControlState {
    /// 69d900 calls68df60 at suspension+11c: relative+94=1 maps to+1b0;
    /// constructor6b1bb0 clears+108 and+f8 before constructing the histories.
    fn default() -> Self {
        Self {
            handbrake_recovery: 1.,
            grip_assist_amount: 0.,
            transient_blend: 0.,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ControlGlobals {
    /// Runtime globals9377f4/f8 required explicitly; no zero inference.
    pub rear_speed_origin: f32,
    pub rear_factor_origin: f32,
    pub rear_speed_end: f32,            // 8f8d38, default30
    pub rear_factor_end: f32,           // 8f8d40, default1
    pub rear_factor_cap: f32,           // 8f8d3c, default.35
    pub handbrake_cutoff: f32,          // 8f8d44, default.5
    pub handbrake_angle_degrees: f32,   // 8f8d48, default20
    pub degrees_to_radians: f32,        // 89551c
    pub forward_to_mph: f32,            // 8967e0
    pub turns_to_radians: f32,          // 8aabd8
    pub recovery_rate: f32,             // 8f8d28, default1
    pub reduction_rate: f32,            // 8f8d2c, default20
    pub recovery_floor: f32,            // 8f8d24, default.5
    pub low_speed_brake_limit: f32,     // 8aac84, default10
    pub handbrake_slip_threshold: f32,  // 8f8d30, default.3
    pub handbrake_speed_threshold: f32, // 8f8d34, default80
    pub controller_mix_addition: f32,   // 8aacec, default2.5
    pub forced_brake_grip: f32,         // 894b58, default.3
}

pub fn globals_from_reader(
    mut read: impl FnMut(u32) -> Result<f32, &'static str>,
    initialized_rear_speed_origin: f32,
    initialized_rear_factor_origin: f32,
) -> Result<ControlGlobals, &'static str> {
    if ![
        initialized_rear_speed_origin,
        initialized_rear_factor_origin,
    ]
    .iter()
    .all(|v| v.is_finite())
    {
        return Err("invalid initialized rear grip globals");
    }
    let mut get = |address| {
        let value = read(address)?;
        if value.is_finite() {
            Ok(value)
        } else {
            Err("nonfinite control executable scalar")
        }
    };
    Ok(ControlGlobals {
        rear_speed_origin: initialized_rear_speed_origin,
        rear_factor_origin: initialized_rear_factor_origin,
        rear_speed_end: get(0x8f8d38)?,
        rear_factor_end: get(0x8f8d40)?,
        rear_factor_cap: get(0x8f8d3c)?,
        handbrake_cutoff: get(0x8f8d44)?,
        handbrake_angle_degrees: get(0x8f8d48)?,
        degrees_to_radians: get(0x89551c)?,
        forward_to_mph: get(0x8967e0)?,
        turns_to_radians: get(0x8aabd8)?,
        recovery_rate: get(0x8f8d28)?,
        reduction_rate: get(0x8f8d2c)?,
        recovery_floor: get(0x8f8d24)?,
        low_speed_brake_limit: get(0x8aac84)?,
        handbrake_slip_threshold: get(0x8f8d30)?,
        handbrake_speed_threshold: get(0x8f8d34)?,
        controller_mix_addition: get(0x8aacec)?,
        forced_brake_grip: get(0x894b58)?,
    })
}

/// Original tire array header count in high16bits; logical array data starts+8.
pub fn tire_mix_samples(layout: &[u8]) -> Result<Vec<f32>, &'static str> {
    let word = |offset| -> Result<u32, &'static str> {
        Ok(u32::from_le_bytes(
            layout
                .get(offset..offset + 4)
                .ok_or("short tire mix layout")?
                .try_into()
                .unwrap(),
        ))
    };
    let count = (word(0)? >> 16) as usize;
    if count == 0 || count > 4096 || word(4)? != 4 {
        return Err("unsupported tire mix array");
    }
    (0..count)
        .map(|index| {
            let value = f32::from_bits(word(8 + index * 4)?);
            if value.is_finite() {
                Ok(value)
            } else {
                Err("nonfinite tire mix sample")
            }
        })
        .collect()
}

/// Engine interface+1c getter692580 ->66c610, evaluated at limiter and highest
/// logical gear. Empty optional engine speed-cap array reads fallback9205e0;
/// caller supplies its initialized float instead of assuming an allocator value.
pub fn engine_tire_mix_divisor(
    engine: &[u8],
    transmission: &[u8],
    tires: &[u8],
    fallback_speed_cap_mph: f32,
) -> Result<f32, &'static str> {
    fn word(b: &[u8], o: usize) -> Result<u32, &'static str> {
        Ok(u32::from_le_bytes(
            b.get(o..o + 4)
                .ok_or("short engine tire divisor layout")?
                .try_into()
                .unwrap(),
        ))
    }
    fn scalar(b: &[u8], o: usize) -> Result<f32, &'static str> {
        let v = f32::from_bits(word(b, o)?);
        if v.is_finite() {
            Ok(v)
        } else {
            Err("nonfinite engine tire divisor scalar")
        }
    }
    if !fallback_speed_cap_mph.is_finite() {
        return Err("invalid native fallback speed cap");
    }
    let count = (word(transmission, 0)? >> 16) as usize;
    if count == 0 {
        return Ok(0.);
    }
    if count > 4096 || word(transmission, 4)? != 4 {
        return Err("invalid native transmission ratio array");
    }
    let ratio = (scalar(transmission, 8 + (count - 1) * 4)? as f64
        * scalar(transmission, 0x80)? as f64)
        .abs();
    let limiter = scalar(engine, 0x58)?;
    let idle = scalar(engine, 0x5c)?;
    let span = (limiter as f64 - idle as f64) as f32;
    let mut result = 0.;
    if ratio > 0. && span > 0. {
        let front_radius = (scalar(tires, 0x28)? as f64
            * 0.01_f32 as f64
            * scalar(tires, 0x40)? as f64
            * 0.002_f32 as f64
            + scalar(tires, 0x30)? as f64 * 0.0254_f32 as f64)
            * 0.5;
        let rear_radius = (scalar(tires, 0x2c)? as f64
            * 0.01_f32 as f64
            * scalar(tires, 0x44)? as f64
            * 0.002_f32 as f64
            + scalar(tires, 0x34)? as f64 * 0.0254_f32 as f64)
            * 0.5;
        result = (((limiter as f64 - idle as f64) / ratio / span as f64)
            * limiter as f64
            * (front_radius + rear_radius)
            * 0.5
            * 0.10471976_f32 as f64) as f32;
    }
    let cap_count = word(engine, 0x2c)? >> 16;
    let cap = if cap_count > 0 {
        scalar(engine, 0x34)?
    } else {
        fallback_speed_cap_mph
    };
    let cap = (cap as f64 * 0.44703_f32 as f64) as f32;
    if cap > 0. && cap <= result {
        result = cap;
    }
    Ok(result)
}

/// 69ebf0 ordinary interpolation. Engine interface+1c supplies the divisor;
/// absent interface returns first sample. Negative divisor returns zero.
pub fn rear_tire_mix(
    samples: &[f32],
    speed_magnitude: f32,
    engine_divisor: Option<f32>,
) -> Result<f32, &'static str> {
    if samples.is_empty()
        || !samples.iter().all(|v| v.is_finite())
        || !speed_magnitude.is_finite()
        || engine_divisor.is_some_and(|v| !v.is_finite())
    {
        return Err("invalid native tire mix inputs");
    }
    let Some(divisor) = engine_divisor else {
        return Ok(samples[0]);
    };
    if divisor < 0. {
        return Ok(0.);
    }
    if samples.len() == 1 {
        return Ok(samples[0]);
    }
    // Native division by zero reaches the clamped endpoint for positive speed.
    if divisor == 0. && speed_magnitude == 0. {
        return Err("unresolved native zero-over-zero tire mix");
    }
    let normalized = (speed_magnitude.abs() as f64 / divisor as f64).min(1.) as f32;
    let position = normalized as f64 * (samples.len() - 1) as f64;
    let index = position as usize;
    let fraction = (position - index as f64) as f32;
    Ok(
        ((samples[(index + 1).min(samples.len() - 1)] as f64 - samples[index] as f64)
            * fraction as f64
            + samples[index] as f64) as f32,
    )
}

/// 68ef10; speed ramp deliberately has no lower/upper interpolation clamp.
pub fn rear_grip_modifier(
    g: &ControlGlobals,
    slip_radians: f32,
    handbrake: f32,
    speed: f32,
    mix: f32,
    orientation_24: f32,
) -> Result<f32, &'static str> {
    if ![
        slip_radians,
        handbrake,
        speed,
        mix,
        orientation_24,
        g.rear_speed_origin,
        g.rear_factor_origin,
        g.rear_speed_end,
        g.rear_factor_end,
        g.rear_factor_cap,
        g.handbrake_cutoff,
        g.handbrake_angle_degrees,
        g.degrees_to_radians,
    ]
    .iter()
    .all(|v| v.is_finite())
        || g.rear_speed_end == g.rear_speed_origin
    {
        return Err("invalid native rear grip dependency");
    }
    let base = orientation_24.abs() as f64 + 1.;
    if handbrake > g.handbrake_cutoff
        && (slip_radians.abs() as f64)
            < g.handbrake_angle_degrees as f64 * g.degrees_to_radians as f64
    {
        return Ok(base as f32);
    }
    let ramp = (g.rear_factor_end as f64 - g.rear_factor_origin as f64)
        * ((speed as f64 - g.rear_speed_origin as f64)
            / (g.rear_speed_end as f64 - g.rear_speed_origin as f64))
        + g.rear_factor_origin as f64;
    Ok(
        (base + (ramp * slip_radians.abs() as f64 * mix as f64).min(g.rear_factor_cap as f64))
            as f32,
    )
}

#[derive(Clone, Copy, Debug)]
pub struct ModulationResult {
    /// 69eac0 launch/traction state update must be supplied when true.
    pub launch_state_update_required: bool,
    pub largest_positive_slip: f32,
    pub largest_slip_wheel: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RearAssistState {
    pub mode: u32,   // suspension+104
    pub amount: f32, // suspension+108
}

#[derive(Clone, Copy, Debug)]
pub struct RearAssistInput {
    pub control: ControlContext,
    pub angular_context_94: f32,
    pub input_history_mean: f32, // suspension+140
    pub transient_blend: f32,    // suspension+f8
    pub contacted_wheels: u32,   // suspension+fc from prior step
    pub owner_callback_available: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct RearAssistResult {
    /// Caller applies to both rear wheel+12c when Some; zero amount leaves reset1.
    pub rear_capacity: Option<f32>,
    /// Owner callbackvirtual4c request, emitted separately from arithmetic.
    pub owner_callback_scalar: Option<f32>,
    /// Native also evaluates938210 scalar curve and applies rigidbodyvirtual94.
    /// Exact vector requires curve938210, context+a4, angularcontext94 and world-axis context+10.
    pub body_impulse_required: bool,
    pub body_curve_argument: f32,
}

/// 6a9760 state machine and rear-capacity arithmetic; external side effects
/// are returned as requests, never silently discarded or invented.
pub fn update_rear_assist(
    state: &mut RearAssistState,
    input: RearAssistInput,
) -> Result<RearAssistResult, &'static str> {
    let c = input.control;
    if ![
        state.amount,
        c.dt,
        c.speed_magnitude,
        c.handbrake,
        c.steering,
        c.throttle,
        c.body_slip_turns,
        input.angular_context_94,
        input.input_history_mean,
        input.transient_blend,
    ]
    .iter()
    .all(|v| v.is_finite())
        || c.dt <= 0.
    {
        return Err("invalid native rear assist state");
    }
    let empty = RearAssistResult {
        rear_capacity: None,
        owner_callback_scalar: None,
        body_impulse_required: false,
        body_curve_argument: 0.,
    };
    if state.mode != 0 && (c.flags & 1 != 0 || c.mode_c8 == 1) {
        *state = RearAssistState::default();
        return Ok(empty);
    }
    let rate = match state.mode {
        0 | 3 => -2.,
        1 | 2 => 8.,
        _ => 0.,
    };
    let mut next = *state;
    next.amount = (next.amount as f64 + rate * c.dt as f64) as f32;
    if next.amount <= 0. {
        next.mode = 0;
        next.amount = 0.;
    } else if next.amount >= 1. {
        next.mode = 2;
        next.amount = 1.;
    }
    let threshold = 0.033333335_f32;
    let speed_gate = 13.4109_f32; // 8ab238
    if next.mode < 2 {
        if c.speed_magnitude > speed_gate
            && (c.handbrake > 0.5 || c.body_slip_turns.abs() > threshold)
        {
            next.mode = 1;
        }
    } else {
        let restoring = input.angular_context_94 * c.body_slip_turns < 0.
            && c.body_slip_turns.abs() < 0.25
            && c.speed_magnitude > speed_gate
            && input.input_history_mean * c.body_slip_turns <= 0.
            && c.body_slip_turns.abs() > threshold;
        if restoring
            || (c.steering * c.body_slip_turns * c.throttle > threshold
                && c.speed_magnitude > speed_gate)
        {
            next.mode = 2;
        } else if c.body_slip_turns.abs() * c.throttle <= threshold {
            next.mode = 3;
        } else {
            next.mode = 1;
        }
    }
    let mut result = empty;
    if next.amount > 0. {
        let slip = (c.body_slip_turns as f64 * std::f32::consts::TAU as f64) as f32;
        if input.transient_blend <= 0.
            && c.speed_magnitude > 15.64605
            && slip.abs() > 0.52358997
            && input.owner_callback_available
        {
            result.owner_callback_scalar = Some((next.amount as f64 * c.dt as f64 * 0.5) as f32);
        }
        result.body_impulse_required =
            input.angular_context_94 * slip < 0. && input.contacted_wheels >= 2;
        result.body_curve_argument = slip.abs();
        let aligned = if slip * c.steering > 0. {
            c.steering.abs()
        } else {
            0.
        };
        let curve_arg = ((aligned as f64 * 4.
            + (input.angular_context_94.abs() as f64 + slip.abs() as f64) * 0.5)
            * next.amount as f64) as f32;
        let capacity = crate::native_tire::TireCurve {
            samples: vec![1.1, 0.95, 0.87, 0.77, 0.67, 0.6, 0.51, 0.43, 0.37, 0.34],
            x_min: 0.,
            reciprocal_step: 9.,
        }
        .evaluate(curve_arg);
        result.rear_capacity = Some(capacity);
    }
    *state = next;
    Ok(result)
}

/// Full four-wheel arithmetic of6a9b40 before its final6a9760 state machine.
/// `mix` is69ebf0, `controller_addition` reflects owner+34 ->virtual20 ->virtual14
/// result+12==0 (absence/false must be determined by the caller).
#[allow(clippy::too_many_arguments)] // Explicit recovered caller dependency boundary.
pub fn modulate_wheel_inputs(
    wheels: &mut [NativeTireState; 4],
    state: &mut ControlState,
    c: ControlContext,
    g: &ControlGlobals,
    owner: Option<OwnerControlModifiers>,
    front_drive_share: f32,
    mix: f32,
    controller_addition: bool,
) -> Result<ModulationResult, &'static str> {
    let finite = [
        c.dt,
        c.throttle,
        c.brake,
        c.handbrake,
        c.steering,
        c.forward_velocity,
        c.speed_magnitude,
        c.body_slip_turns,
        c.orientation_24,
        c.damage_factor,
        c.gameplay_grip_factor,
        state.handbrake_recovery,
        state.grip_assist_amount,
        state.transient_blend,
        front_drive_share,
        mix,
        g.forward_to_mph,
        g.turns_to_radians,
        g.recovery_rate,
        g.reduction_rate,
        g.recovery_floor,
        g.low_speed_brake_limit,
        g.handbrake_slip_threshold,
        g.handbrake_speed_threshold,
        g.controller_mix_addition,
        g.forced_brake_grip,
    ];
    if !finite.iter().all(|v| v.is_finite())
        || c.dt <= 0.
        || !(0.0..=1.0).contains(&front_drive_share)
        || owner
            .is_some_and(|o| !o.brake_bias.is_finite() || !o.lateral_longitudinal_bias.is_finite())
    {
        return Err("invalid native wheel modulation input");
    }
    let recovery = if c.handbrake < 0.5 {
        (state.handbrake_recovery as f64 + g.recovery_rate as f64 * c.dt as f64).min(1.)
    } else {
        (state.handbrake_recovery as f64 - g.reduction_rate as f64 * c.dt as f64)
            .max(g.recovery_floor as f64)
    } as f32;
    let assist_factor = 1. - state.grip_assist_amount as f64;
    let axle_brakes = if let Some(o) = owner {
        [
            (c.brake as f64 * (1. + o.brake_bias as f64 * 0.5)) as f32,
            (c.brake as f64 - c.brake as f64 * o.brake_bias as f64 * 0.5) as f32,
        ]
    } else {
        [c.brake; 2]
    };
    let mix = if c.mode_c8 == 1 {
        0.1
    } else if controller_addition {
        mix + g.controller_mix_addition
    } else {
        mix
    };
    let mph = (c.forward_velocity as f64 * g.forward_to_mph as f64) as f32;
    let slip = (c.body_slip_turns as f64 * g.turns_to_radians as f64) as f32;
    let mut next = *wheels;
    let mut largest = 0.;
    let mut largest_wheel = 0;
    for (index, wheel) in next.iter_mut().enumerate() {
        let driven = if index < 2 {
            front_drive_share > 0.
        } else {
            front_drive_share < 1.
        };
        wheel.brake =
            if c.throttle > 0.8 && c.brake > 0.5 && mph.abs() < g.low_speed_brake_limit && driven {
                mph.abs() * 0.05
            } else {
                axle_brakes[index >> 1]
            };
        wheel.handbrake = if index < 2 {
            0.
        } else if c.handbrake > 0.2
            && slip > g.handbrake_slip_threshold
            && mph < g.handbrake_speed_threshold
        {
            c.handbrake + 0.5
        } else {
            c.handbrake
        };
        let mut lateral = 1.;
        let mut friction = if index >= 2 {
            let grip = rear_grip_modifier(
                g,
                slip,
                wheel.handbrake,
                c.speed_magnitude,
                mix,
                c.orientation_24,
            )?;
            ((grip as f64 - 1.) * assist_factor * recovery as f64 + 1.) as f32
        } else {
            1.
        };
        if state.transient_blend > 0. && index < 2 {
            lateral = (c.steering.abs() as f64 * state.transient_blend as f64 * 0.75 + 1.) as f32;
            friction = (friction as f64 * lateral as f64) as f32;
        }
        wheel.friction_multiplier = (friction as f64 * wheel.friction_multiplier as f64) as f32;
        wheel.lateral_multiplier = lateral;
        if let Some(o) = owner {
            let bias = o.lateral_longitudinal_bias as f64 * 0.2_f32 as f64;
            wheel.lateral_grip = (1. + bias) as f32;
            wheel.longitudinal_grip = (1. - bias) as f32;
        }
        wheel.friction_multiplier = (c.gameplay_grip_factor as f64
            * c.damage_factor as f64
            * wheel.friction_multiplier as f64) as f32;
        if c.forced_brake_mask & (1 << index) != 0 {
            wheel.handbrake = 0.;
            wheel.brake = 1.;
            wheel.friction_multiplier =
                (wheel.friction_multiplier as f64 * g.forced_brake_grip as f64) as f32;
        }
        if wheel.slip_velocity > largest {
            largest = wheel.slip_velocity;
            largest_wheel = index;
        }
        if c.flags & 1 != 0 {
            wheel.friction_multiplier = (wheel.friction_multiplier as f64 * 0.25) as f32;
        }
    }
    *wheels = next;
    state.handbrake_recovery = recovery;
    Ok(ModulationResult {
        launch_state_update_required: c.mode_c8 != 1 && c.mode_cc == 2 && c.throttle >= 1.,
        largest_positive_slip: largest,
        largest_slip_wheel: largest_wheel,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn globals() -> ControlGlobals {
        ControlGlobals {
            rear_speed_origin: 0.,
            rear_factor_origin: 0.,
            rear_speed_end: 30.,
            rear_factor_end: 1.,
            rear_factor_cap: 0.35,
            handbrake_cutoff: 0.5,
            handbrake_angle_degrees: 20.,
            degrees_to_radians: 0.017453292,
            forward_to_mph: 2.23699,
            turns_to_radians: std::f32::consts::TAU,
            recovery_rate: 1.,
            reduction_rate: 20.,
            recovery_floor: 0.5,
            low_speed_brake_limit: 10.,
            handbrake_slip_threshold: 0.3,
            handbrake_speed_threshold: 80.,
            controller_mix_addition: 2.5,
            forced_brake_grip: 0.3,
        }
    }
    fn context() -> ControlContext {
        ControlContext {
            dt: 0.01,
            throttle: 0.,
            brake: 0.5,
            handbrake: 0.,
            steering: 0.,
            forward_velocity: 0.,
            speed_magnitude: 0.,
            body_slip_turns: 0.,
            orientation_24: 0.,
            mode_c8: 0,
            mode_cc: 3,
            flags: 0,
            forced_brake_mask: 0,
            damage_factor: 1.,
            gameplay_grip_factor: 1.,
        }
    }
    fn state() -> ControlState {
        ControlState {
            handbrake_recovery: 1.,
            grip_assist_amount: 0.,
            transient_blend: 0.,
        }
    }
    fn wheels() -> [NativeTireState; 4] {
        std::array::from_fn(|index| NativeTireState {
            wheel_index: index,
            friction_multiplier: 1.,
            lateral_grip: 1.,
            longitudinal_grip: 1.,
            ..Default::default()
        })
    }
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 0.00001, "{a} != {b}");
    }
    #[test]
    fn original_tire_mix_division_and_endpoint() {
        near(
            rear_tire_mix(&[0.3, 0.65, 1., 1.2], 20., Some(100.)).unwrap(),
            0.51,
        );
        near(
            rear_tire_mix(&[0.3, 0.65, 1., 1.2], 200., Some(100.)).unwrap(),
            1.2,
        );
        near(
            rear_tire_mix(&[0.3, 0.65, 1., 1.2], 20., None).unwrap(),
            0.3,
        );
        near(
            rear_tire_mix(&[0.3, 0.65, 1., 1.2], 20., Some(-1.)).unwrap(),
            0.,
        );
    }
    #[test]
    fn rear_grip_handbrake_bypass_and_unclamped_speed_ramp() {
        let g = globals();
        near(rear_grip_modifier(&g, 0.2, 1., 30., 1., 0.).unwrap(), 1.);
        near(rear_grip_modifier(&g, 1., 0., 30., 1., 0.).unwrap(), 1.35);
        near(rear_grip_modifier(&g, 0.1, 0., -30., 1., 0.).unwrap(), 0.9);
    }
    #[test]
    fn native_axle_brake_bias_and_forced_lock_mask() {
        let mut wheels = wheels();
        let mut state = state();
        let mut c = context();
        c.forced_brake_mask = 4;
        modulate_wheel_inputs(
            &mut wheels,
            &mut state,
            c,
            &globals(),
            Some(OwnerControlModifiers {
                brake_bias: 1.,
                lateral_longitudinal_bias: 1.,
            }),
            0.,
            0.3,
            false,
        )
        .unwrap();
        near(wheels[0].brake, 0.75);
        near(wheels[3].brake, 0.25);
        near(wheels[2].brake, 1.);
        near(wheels[0].lateral_grip, 1.2);
        near(wheels[0].longitudinal_grip, 0.8);
        near(wheels[2].friction_multiplier, 0.3);
    }
    #[test]
    fn native_burnout_brake_branch_only_driven_axle() {
        let mut wheels = wheels();
        let mut state = state();
        let mut c = context();
        c.throttle = 1.;
        c.brake = 1.;
        c.forward_velocity = 1.;
        let result =
            modulate_wheel_inputs(&mut wheels, &mut state, c, &globals(), None, 0., 0.3, false)
                .unwrap();
        near(wheels[0].brake, 1.);
        near(wheels[2].brake, 2.23699 * 0.05);
        assert!(!result.launch_state_update_required);
    }
    #[test]
    fn rear_assist_state_ramp_and_capacity_follow_native_order() {
        let mut state = RearAssistState::default();
        let mut c = context();
        c.speed_magnitude = 20.;
        c.handbrake = 1.;
        let input = RearAssistInput {
            control: c,
            angular_context_94: 0.,
            input_history_mean: 0.,
            transient_blend: 0.,
            contacted_wheels: 4,
            owner_callback_available: false,
        };
        let first = update_rear_assist(&mut state, input).unwrap();
        assert_eq!(state.mode, 1);
        assert_eq!(state.amount, 0.);
        assert!(first.rear_capacity.is_none());
        let second = update_rear_assist(&mut state, input).unwrap();
        near(state.amount, 0.08);
        near(second.rear_capacity.unwrap(), 1.1);
        c.flags = 1;
        let reset = update_rear_assist(
            &mut state,
            RearAssistInput {
                control: c,
                ..input
            },
        )
        .unwrap();
        assert_eq!(state.mode, 0);
        assert_eq!(state.amount, 0.);
        assert!(reset.rear_capacity.is_none());
    }
    #[test]
    fn rear_assist_external_effects_are_reported_not_discarded() {
        let mut state = RearAssistState {
            mode: 2,
            amount: 1.,
        };
        let mut c = context();
        c.speed_magnitude = 20.;
        c.body_slip_turns = 0.1;
        let output = update_rear_assist(
            &mut state,
            RearAssistInput {
                control: c,
                angular_context_94: -0.1,
                input_history_mean: 0.,
                transient_blend: 0.,
                contacted_wheels: 2,
                owner_callback_available: true,
            },
        )
        .unwrap();
        assert_eq!(state.mode, 2);
        assert!(output.body_impulse_required);
        near(output.owner_callback_scalar.unwrap(), 0.005);
        assert!(output.rear_capacity.unwrap() < 1.1);
    }
    #[test]
    fn recovered_bmw_divisor_and_optional_speed_cap() {
        fn put(bytes: &mut [u8], offset: usize, value: f32) {
            bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        let mut engine = vec![0u8; 0x60];
        put(&mut engine, 0x58, 8500.);
        put(&mut engine, 0x5c, 800.);
        let mut tires = vec![0u8; 0x4c];
        for (o, v) in [
            (0x28, 40.),
            (0x2c, 40.),
            (0x30, 19.),
            (0x34, 19.),
            (0x40, 255.),
            (0x44, 255.),
        ] {
            put(&mut tires, o, v);
        }
        let mut transmission = vec![0u8; 0x84];
        transmission[..4].copy_from_slice(&0x00080009_u32.to_le_bytes());
        transmission[4..8].copy_from_slice(&4u32.to_le_bytes());
        put(&mut transmission, 0x24, 0.83);
        put(&mut transmission, 0x80, 3.4);
        let divisor = engine_tire_mix_divisor(&engine, &transmission, &tires, 0.).unwrap();
        assert!((divisor - 108.28402).abs() < 0.0001);
        near(
            engine_tire_mix_divisor(&engine, &transmission, &tires, 100.).unwrap(),
            44.703,
        );
        let mut mix = vec![0u8; 24];
        mix[..4].copy_from_slice(&0x00040004_u32.to_le_bytes());
        mix[4..8].copy_from_slice(&4u32.to_le_bytes());
        for (index, v) in [0.3, 0.65, 1., 1.2].iter().enumerate() {
            put(&mut mix, 8 + index * 4, *v);
        }
        assert_eq!(tire_mix_samples(&mix).unwrap(), vec![0.3, 0.65, 1., 1.2]);
        assert_eq!(ControlState::default().handbrake_recovery, 1.);
        let g = globals_from_reader(|_| Ok(1.), 2., 3.).unwrap();
        assert_eq!(g.rear_speed_origin, 2.);
        assert_eq!(g.rear_factor_origin, 3.);
    }
}
