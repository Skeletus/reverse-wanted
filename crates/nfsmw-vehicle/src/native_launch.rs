//! Original 0069eac0 launch/countersteer transient and 0046f7c0 scalar curve.
//! Caller gating is 006a9b40: mode_cc==2, full throttle, context_c8!=1.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaunchState {
    pub flags: u32,     // suspension+10c, integer decremented on timer expiration
    pub timer: f32,     // +110
    pub scale: f32,     // +114, consumed by native differential
    pub idle_time: f32, // +118
}
impl Default for LaunchState {
    fn default() -> Self {
        Self {
            flags: 0,
            timer: 0.0,
            scale: 1.0,
            idle_time: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LaunchInput {
    pub dt: f32,
    pub forward_mph: f32,
    pub largest_positive_slip: f32,
    pub largest_slip_wheel: usize,
    pub body_slip_turns: f32,
}

/// 0046f7c0 scalar piecewise curve, samples stored as consecutive (x,y) pairs.
/// Original empty/nonmonotone curves leave output untouched; reject them here.
pub fn piecewise_curve(points: &[[f32; 2]], x: f32) -> Result<f32, &'static str> {
    if points.is_empty()
        || !x.is_finite()
        || points.iter().flatten().any(|v| !v.is_finite())
        || points.windows(2).any(|w| w[0][0] >= w[1][0])
    {
        return Err("invalid native piecewise curve");
    }
    if points.len() == 1 || x <= points[0][0] {
        return Ok(points[0][1]);
    }
    if x >= points[points.len() - 1][0] {
        return Ok(points[points.len() - 1][1]);
    }
    for pair in points.windows(2) {
        if x >= pair[0][0] && x < pair[1][0] {
            let fraction =
                ((x as f64 - pair[0][0] as f64) / (pair[1][0] as f64 - pair[0][0] as f64)) as f32;
            // 00653740: t*next + (1-t)*current, preserving native evaluation form.
            return Ok((fraction as f64 * pair[1][1] as f64
                + (1.0 - fraction as f64) * pair[0][1] as f64) as f32);
        }
    }
    Err("native curve interval unavailable")
}

/// Original static 8f8fa8 -> 8f8cdc: six scalar launch-curve points.
pub const LAUNCH_CURVE: [[f32; 2]; 6] = [
    [0.0, 1.0],
    [5.0, 0.8],
    [9.0, 0.9],
    [12.6, 0.833],
    [17.1, 0.72],
    [25.0, 0.65],
];

pub fn update_launch(state: &mut LaunchState, input: LaunchInput) -> Result<(), &'static str> {
    if ![
        input.dt,
        input.forward_mph,
        input.largest_positive_slip,
        input.body_slip_turns,
        state.timer,
        state.scale,
        state.idle_time,
    ]
    .into_iter()
    .all(f32::is_finite)
        || input.dt <= 0.0
        || input.largest_slip_wheel > 3
    {
        return Err("invalid native launch state");
    }
    if state.flags == 0 {
        if input.forward_mph < 20.0 && input.largest_positive_slip > 0.5 {
            let curve = piecewise_curve(&LAUNCH_CURVE, input.largest_positive_slip)?;
            state.scale = (curve as f64 * 0.714_285_73_f32 as f64) as f32;
            state.flags = ((1.5f64 - curve as f64) * 6.0 + (input.largest_slip_wheel & 1) as f64)
                .trunc() as u32;
            state.timer = 2.0;
            state.idle_time = 0.0;
        }
    } else if input.forward_mph > 5.0 && (input.body_slip_turns * std::f32::consts::TAU).abs() > 0.5
    {
        *state = LaunchState::default();
    } else if input.largest_positive_slip >= 0.5 {
        state.idle_time = 0.0;
        state.timer -= input.dt;
        if state.timer < 0.0 {
            state.flags -= 1;
            state.timer = 2.0;
        }
    } else {
        state.idle_time += input.dt;
        if state.idle_time > 1.0 {
            *state = LaunchState::default();
        }
    }
    Ok(())
}

/// 006a9a37..006a9a73: body interface+94 adds this world torque vector.
/// `context_inertia_a4` and runtime curve938210 are explicit caller dependencies.
/// The second multiplier is angular context+94, NOT a second curve component.
pub fn rear_assist_torque(
    body_up: [f32; 3],
    context_inertia_a4: f32,
    amount: f32,
    angular_context_94: f32,
    curve938210: &[[f32; 2]],
    slip_radians: f32,
) -> Result<[f32; 3], &'static str> {
    if !body_up
        .into_iter()
        .chain([context_inertia_a4, amount, angular_context_94, slip_radians])
        .all(f32::is_finite)
    {
        return Err("invalid native assist torque input");
    }
    let curve = piecewise_curve(curve938210, slip_radians.abs())?;
    let scalar = (context_inertia_a4 as f64
        * amount as f64
        * curve as f64
        * angular_context_94 as f64
        * -4.0) as f32;
    Ok(body_up.map(|v| (v as f64 * scalar as f64) as f32))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> LaunchInput {
        LaunchInput {
            dt: 0.1,
            forward_mph: 0.0,
            largest_positive_slip: 5.0,
            largest_slip_wheel: 2,
            body_slip_turns: 0.0,
        }
    }
    #[test]
    fn launch_initializes_native_count_bias_and_timer() {
        let mut even = LaunchState::default();
        let mut odd = even;
        update_launch(&mut even, input()).unwrap();
        update_launch(
            &mut odd,
            LaunchInput {
                largest_slip_wheel: 3,
                ..input()
            },
        )
        .unwrap();
        assert_eq!(even.flags, 4);
        assert_eq!(odd.flags, 5);
        assert!((even.scale - 0.8 / 1.4).abs() < 1e-6);
        assert_eq!(even.timer, 2.0);
    }
    #[test]
    fn countdown_is_strict_and_recovery_and_slip_reset_restore_scale() {
        let mut state = LaunchState {
            flags: 4,
            timer: 0.1,
            scale: 0.6,
            idle_time: 0.5,
        };
        update_launch(&mut state, input()).unwrap();
        assert_eq!(state.flags, 4);
        assert_eq!(state.timer, 0.0);
        update_launch(&mut state, input()).unwrap();
        assert_eq!(state.flags, 3);
        assert_eq!(state.timer, 2.0);
        update_launch(
            &mut state,
            LaunchInput {
                dt: 1.01,
                largest_positive_slip: 0.0,
                ..input()
            },
        )
        .unwrap();
        assert_eq!(state, LaunchState::default());
        state = LaunchState {
            flags: 3,
            timer: 1.0,
            scale: 0.6,
            idle_time: 0.0,
        };
        update_launch(
            &mut state,
            LaunchInput {
                forward_mph: 6.0,
                body_slip_turns: 0.1,
                ..input()
            },
        )
        .unwrap();
        assert_eq!(state, LaunchState::default());
    }
    #[test]
    fn scalar_curve_and_assist_torque_oppose_angular_velocity() {
        let curve = [[0.0, 0.0], [1.0, 2.0]];
        assert_eq!(piecewise_curve(&curve, 0.5).unwrap(), 1.0);
        assert_eq!(piecewise_curve(&curve, 2.0).unwrap(), 2.0);
        assert_eq!(
            rear_assist_torque([0.0, 1.0, 0.0], 1000.0, 0.5, 0.2, &curve, 0.5).unwrap(),
            [0.0, -400.0, 0.0]
        );
    }
}
