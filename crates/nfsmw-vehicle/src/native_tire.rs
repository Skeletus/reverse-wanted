//! Loaded/unloaded wheel kernels from speed.exe 0069da90/0068e370.
//! Semantic names are inferred; offset comments identify the recovered storage.
//! Inputs deliberately require the original curves, globals and surface factors.

#[derive(Clone, Debug)]
pub struct TireCurve {
    pub samples: Vec<f32>,
    pub x_min: f32,
    pub reciprocal_step: f32,
}
impl TireCurve {
    /// 006533b0, including endpoint clamping (007c4b80 truncates toward zero).
    pub fn evaluate(&self, x: f32) -> f32 {
        assert!(!self.samples.is_empty());
        let u = (x - self.x_min) * self.reciprocal_step;
        if u < 0.0 {
            return self.samples[0];
        }
        let i = u as usize;
        if i >= self.samples.len() - 1 {
            return *self.samples.last().unwrap();
        }
        let t = u - i as f32;
        t * self.samples[i + 1] + (1.0 - t) * self.samples[i]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TireGlobals {
    pub brake_units: f32,            // 008a938c
    pub brake_scale: f32,            // 008f8a90
    pub handbrake_scale: f32,        // 008f8a94
    pub slip_epsilon: f32,           // 008aabe0
    pub speed_threshold: f32,        // 00938298
    pub friction_threshold: f32,     // 00890cd4
    pub wheel_inertia: f32,          // 008f8ab0
    pub traction_boost: f32,         // 008aac78
    pub traction_boost_inverse: f32, // 00896d64
    pub force_epsilon: f32,          // 00890d60
    pub turns_to_radians: f32,       // 008aabd8
    pub torque_filter: f32,          // 008933d4
    pub spin_damping: f32,           // 008f8aac
    pub rear_speed_start: f32,       // 008ab238
    pub rear_speed_scale: f32,       // 008ab234
    pub rear_grip_slope: f32,        // 008ab230
    pub rear_grip_base: f32,         // 008ab22c
    pub reverse_epsilon: f32,        // 008ab23c
    pub angle_curve_scale: f32,      // 00890960 * 008933d4
    pub load_curve_scale: f32,       // 00890d60 * 0089119c
    pub lateral_scale: i32,          // [008f8aa8]+8, FIMUL (integer!)
    pub lateral_force_scale: f32,    // 008ab228
    pub lock_brake_scale: f32,       // 008f8fe4
    pub lock_spin_scale: f32,        // 008f8fe0
}
#[derive(Clone, Copy, Debug)]
pub struct TireParams {
    pub brake_torque: f32,        // brake data +08 + axle*4
    pub brake_lock_factor: f32,   // brake data +00 + axle*4
    pub handbrake_torque: f32,    // brake data +10
    pub lateral_coefficient: f32, // tire data +18 + axle*4
    pub sliding_coefficient: f32, // tire data +20 + axle*4
    pub grip_coefficient: f32,    // tire data +38 + axle*4
}
#[derive(Clone, Copy, Debug)]
pub struct TireSurface {
    pub spin_damping: f32, // wheel+a4 -> +e4
    pub longitudinal: f32, // wheel+a4 -> +ec
    pub lateral: f32,      // wheel+a4 -> +f0
}
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeTireState {
    pub radius: f32,              // c4
    pub brake: f32,               // c8
    pub handbrake: f32,           // cc
    pub omega: f32,               // d0
    pub normal_load: f32,         // d4
    pub lateral_force: f32,       // d8
    pub longitudinal_force: f32,  // dc
    pub drive_torque: f32,        // e0
    pub other_torque: f32,        // e4
    pub lateral_multiplier: f32,  // e8
    pub friction_multiplier: f32, // ec
    pub slip_velocity: f32,       // f0
    pub filtered_torque: f32,     // f4
    pub wheel_index: usize,       // f8
    pub last_long_speed: f32,     // fc
    pub accel: f32,               // 108
    pub grip_ratio: f32,          // 110
    pub slip_angle: f32,          // 118
    pub lateral_grip: f32,        // 11c
    pub longitudinal_grip: f32,   // 120
    pub slip_threshold: f32,      // 124
    pub curve_multiplier: f32,    // 128
    pub capacity_multiplier: f32, // 12c
    pub lateral_velocity: f32,    // 130
    pub locked: bool,             // 134
    pub spin_direction: u32,      // 138: 0 positive, 1 near zero, 2 negative
    pub lateral_coupling: f32,    // 13c
}
#[derive(Clone, Copy, Debug)]
pub struct TireInput {
    pub lateral_velocity: f32,
    pub longitudinal_velocity: f32,
    pub vehicle_speed: f32,
    pub normal_load: f32,
    pub dt: f32,
    /// Output of 005cb5d0, whose integer-angle dependency must be supplied.
    pub slip_angle_turns: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct TireForces {
    pub lateral: f32,
    pub longitudinal: f32,
}

/// 005cb5d0 -> 0045ded0: original 16-bit angle table, returned in turns.
/// `table` is the 257 unsigned shorts at VA 008ecb70, never an atan2 substitute.
pub fn original_slip_angle_turns(lateral: f32, longitudinal_abs: f32, table: &[u16; 257]) -> f32 {
    let mut x = if longitudinal_abs.abs() <= 1.0e-6 {
        0.0
    } else {
        longitudinal_abs
    };
    let mut y = if lateral.abs() <= 1.0e-6 {
        0.0
    } else {
        lateral
    };
    let mut quadrant = 0;
    if x < 0.0 {
        quadrant = 1;
        x = -x;
    }
    if y < 0.0 {
        quadrant ^= 3;
        y = -y;
    }
    let interpolate = |ratio: f32| {
        // 00893348=65536; 007c4b80 truncates positive quotient toward zero.
        let fixed = (ratio * 65536.0) as usize;
        let i = fixed >> 8;
        let t = (fixed & 255) as i32;
        table[i] as i32 + (((table[i + 1] as i32 - table[i] as i32) * t) >> 8)
    };
    let a = if x > y {
        interpolate(y / x)
    } else if y > x {
        0x4000 - interpolate(x / y)
    } else if y == 0.0 {
        0
    } else {
        0x2000
    };
    let result = match quadrant {
        0 => a,
        3 => -a,
        1 => 0x8000 - a,
        _ => a + 0x8000,
    };
    // 005cb649 MOVSX AX; 00890980=1/65536.
    result as i16 as f32 * (1.0 / 65536.0)
}

fn brake_torques(s: &NativeTireState, p: &TireParams, g: &TireGlobals) -> (f32, f32) {
    (
        p.brake_torque * g.brake_units * g.brake_scale * s.brake,
        p.handbrake_torque * g.brake_units * g.handbrake_scale * s.handbrake,
    )
}
/// 0068e220. Lock test uses a separate brake lock factor, absent from braking torque.
pub fn update_lock(s: &mut NativeTireState, p: &TireParams, g: &TireGlobals, force: f32) {
    let (b, h) = brake_torques(s, p, g);
    let threshold = (h + b * p.brake_lock_factor) * g.lock_brake_scale;
    if s.radius * force + g.lock_spin_scale * s.omega.abs() < threshold {
        s.locked = threshold > 1.0;
        s.omega = 0.0;
    } else {
        s.locked = false;
    }
}
/// 0068e2e0. Prevent a single step from crossing the prior wheel spin direction.
pub fn update_spin_direction(s: &mut NativeTireState, g: &TireGlobals) {
    if (s.spin_direction == 0 && s.omega < 0.0) || (s.spin_direction == 2 && s.omega > 0.0) {
        s.omega = 0.0;
    }
    s.spin_direction = if s.omega > g.slip_epsilon {
        0
    } else if s.omega >= g.reverse_epsilon {
        1
    } else {
        2
    };
}
fn rear_modifier(s: &NativeTireState, g: &TireGlobals, speed: f32) -> f32 {
    if !s.locked && s.omega >= 0.0 && s.wheel_index >= 2 {
        ((speed - g.rear_speed_start) * g.rear_speed_scale).clamp(0.0, 1.0) * g.rear_grip_slope
            + g.rear_grip_base
    } else {
        1.0
    }
}
fn lateral_curve(
    s: &NativeTireState,
    p: &TireParams,
    g: &TireGlobals,
    curves: &[TireCurve; 7],
) -> f32 {
    let u = s.slip_angle.abs() * g.angle_curve_scale;
    let i = u as usize;
    let load = s.normal_load * g.load_curve_scale;
    let value = if i > 5 {
        curves[6].evaluate(load)
    } else {
        let a = curves[i].evaluate(load);
        a + (curves[i + 1].evaluate(load) - a) * (u - i as f32)
    };
    value
        * p.lateral_coefficient
        * g.lateral_scale as f32
        * s.curve_multiplier
        * g.lateral_force_scale
}

/// 0069da90. Caller owns torque reset/assignment and original contact/load computation.
pub fn update_loaded_wheel(
    s: &mut NativeTireState,
    p: &TireParams,
    g: &TireGlobals,
    surface: &TireSurface,
    curves: &[TireCurve; 7],
    input: TireInput,
) -> TireForces {
    let TireInput {
        lateral_velocity: lat,
        longitudinal_velocity: long,
        vehicle_speed: speed,
        normal_load: load,
        dt,
        slip_angle_turns,
    } = input;
    assert!(dt > 0.0 && s.radius > 0.0 && g.wheel_inertia > 0.0);
    if s.normal_load <= 0.0 && !s.locked {
        s.omega = long / s.radius;
    }
    let acceleration = (long - s.last_long_speed) / dt;
    s.last_long_speed = long;
    s.normal_load = load.max(0.0);
    s.lateral_velocity = lat;
    let (b, h) = brake_torques(s, p, g);
    if !s.locked {
        if long.abs() >= 1.0 {
            let sign = if s.omega > 0.0 { -1.0 } else { 1.0 };
            s.other_torque += b * sign;
            s.other_torque += h * sign;
        } else {
            s.drive_torque -= s.handbrake * s.drive_torque;
            s.other_torque -= s.brake * long * load / s.radius;
            s.other_torque -= s.handbrake * long * load / s.radius;
        }
    }
    s.slip_angle = slip_angle_turns;
    let slip = s.omega * s.radius - long;
    s.slip_velocity = slip;
    let magnitude = (slip * slip + lat * lat).sqrt();
    let rear = rear_modifier(s, g, speed);
    let mut friction = 1.0;
    let mut sliding = 0.0;
    if magnitude > g.slip_epsilon && (lat != 0.0 || long != 0.0) {
        friction = p.sliding_coefficient * s.friction_multiplier * rear;
        sliding = friction / magnitude * s.normal_load;
        update_lock(
            s,
            p,
            g,
            s.normal_load / (long * long + lat * lat).sqrt() * friction * long.abs(),
        );
    }
    if s.grip_ratio < 1.0 || s.locked {
        s.longitudinal_force = slip * sliding;
        s.lateral_force = -sliding * lat;
        if speed < g.speed_threshold && friction > g.friction_threshold {
            s.lateral_force /= friction;
            s.longitudinal_force /= friction;
        }
        let torque_force = (s.other_torque + s.drive_torque) / s.radius;
        if torque_force * s.longitudinal_force > 0.0 {
            if s.longitudinal_force > 0.0 {
                s.longitudinal_force = s.longitudinal_force.min(torque_force);
            } else {
                s.longitudinal_force = s.longitudinal_force.max(torque_force);
            }
        }
    } else {
        s.locked = false;
        s.longitudinal_force = (s.other_torque + s.drive_torque) / s.radius;
        s.lateral_force = lateral_curve(s, p, g, curves);
        if lat > 0.0 {
            s.lateral_force = -s.lateral_force;
        }
    }
    s.lateral_force *= s.lateral_multiplier;
    if s.grip_ratio >= 1.0 && !s.locked {
        s.longitudinal_force += (s.accel * s.radius - acceleration) / s.radius * g.wheel_inertia;
    }
    let boosting = (s.other_torque + s.drive_torque) * long > 0.0 && !s.locked;
    if boosting {
        s.longitudinal_force *= g.traction_boost;
    }
    s.lateral_force *= s.lateral_grip;
    s.longitudinal_force *= s.longitudinal_grip;
    let force =
        (s.lateral_force * s.lateral_force + s.longitudinal_force * s.longitudinal_force).sqrt();
    s.grip_ratio = 1.0;
    let capacity =
        s.capacity_multiplier * s.friction_multiplier * p.grip_coefficient * s.normal_load * rear;
    let mut slip_threshold = s.slip_threshold;
    if force > capacity && force > g.force_epsilon {
        s.grip_ratio = capacity / force;
        s.lateral_force *= s.grip_ratio;
        s.longitudinal_force *= s.grip_ratio;
        slip_threshold *= s.grip_ratio * s.grip_ratio;
    } else if boosting {
        s.longitudinal_force *= g.traction_boost_inverse;
    }
    if slip_threshold < slip.abs() {
        s.grip_ratio = s.grip_ratio / slip.abs() * slip_threshold;
    }
    s.lateral_force *= surface.lateral;
    s.longitudinal_force *= surface.longitudinal;
    if long <= 1.0 {
        s.lateral_force *= lat.abs().min(1.0);
    } else {
        s.longitudinal_force -= s.lateral_coupling / p.lateral_coefficient
            * (s.slip_angle * g.turns_to_radians).sin()
            * s.lateral_force;
    }
    if s.locked {
        s.accel = 0.0;
    } else {
        if s.grip_ratio < 1.0 {
            s.filtered_torque = ((s.other_torque + s.drive_torque
                - s.longitudinal_force * s.radius)
                + s.filtered_torque)
                * g.torque_filter;
            s.accel = (s.filtered_torque - g.spin_damping * surface.spin_damping * s.omega)
                / g.wheel_inertia
                - s.grip_ratio * s.slip_velocity / (dt * s.radius);
        }
        s.accel += (acceleration / s.radius - s.accel) * s.grip_ratio;
    }
    s.omega += dt * s.accel;
    update_spin_direction(s, g);
    TireForces {
        lateral: s.lateral_force,
        longitudinal: s.longitudinal_force,
    }
}

pub fn update_unloaded_wheel(s: &mut NativeTireState, p: &TireParams, g: &TireGlobals, dt: f32) {
    s.normal_load = 0.0;
    s.slip_velocity = 0.0;
    s.grip_ratio = 0.0;
    s.slip_angle = 0.0;
    update_lock(s, p, g, 0.0);
    if s.locked {
        s.accel = 0.0;
        s.omega = 0.0;
    } else {
        let (b, h) = brake_torques(s, p, g);
        let sign = if s.omega > 0.0 { -1.0 } else { 1.0 };
        s.other_torque += b * sign;
        s.other_torque += h * sign;
        s.accel = (s.other_torque + s.drive_torque) / g.wheel_inertia;
        s.omega += s.accel * dt;
    }
    update_spin_direction(s, g);
    s.lateral_force = 0.0;
    s.longitudinal_force = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_angle_quadrants_quantization_and_deadzone() {
        let mut table = [0u16; 257];
        table[128] = 4836;
        table[129] = 4868;
        assert_eq!(original_slip_angle_turns(0.0, 10.0, &table), 0.0);
        assert_eq!(original_slip_angle_turns(10.0, 0.0, &table), 0.25);
        assert_eq!(original_slip_angle_turns(-10.0, 0.0, &table), -0.25);
        assert_eq!(original_slip_angle_turns(10.0, 10.0, &table), 0.125);
        assert_eq!(original_slip_angle_turns(0.0000005, 0.0000005, &table), 0.0);
        assert_eq!(
            original_slip_angle_turns(5.0, 10.0, &table),
            4836.0 / 65536.0
        );
        assert_eq!(
            original_slip_angle_turns(-5.0, 10.0, &table),
            -4836.0 / 65536.0
        );
    }
    fn globals() -> TireGlobals {
        // Synthetic fixture: branch tests, not an original vehicle calibration.
        TireGlobals {
            brake_units: 1.0,
            brake_scale: 1.0,
            handbrake_scale: 1.0,
            slip_epsilon: 0.0001,
            speed_threshold: 2.0,
            friction_threshold: 1.0,
            wheel_inertia: 2.0,
            traction_boost: 1.5,
            traction_boost_inverse: 2.0 / 3.0,
            force_epsilon: 0.001,
            turns_to_radians: std::f32::consts::TAU,
            torque_filter: 0.5,
            spin_damping: 2.0,
            rear_speed_start: 0.0,
            rear_speed_scale: 1.0,
            rear_grip_slope: 0.0,
            rear_grip_base: 1.0,
            reverse_epsilon: -0.0001,
            angle_curve_scale: 180.0,
            load_curve_scale: 0.0008,
            lateral_scale: 1,
            lateral_force_scale: 2500.0,
            lock_brake_scale: 1.0,
            lock_spin_scale: 1.0,
        }
    }
    fn params() -> TireParams {
        TireParams {
            brake_torque: 20.0,
            brake_lock_factor: 1.0,
            handbrake_torque: 20.0,
            lateral_coefficient: 1.0,
            sliding_coefficient: 1.0,
            grip_coefficient: 1.0,
        }
    }
    fn state() -> NativeTireState {
        NativeTireState {
            radius: 0.5,
            omega: 20.0,
            normal_load: 100.0,
            grip_ratio: 1.0,
            last_long_speed: 10.0,
            lateral_multiplier: 1.0,
            friction_multiplier: 1.0,
            lateral_grip: 1.0,
            longitudinal_grip: 1.0,
            slip_threshold: 100.0,
            curve_multiplier: 1.0,
            capacity_multiplier: 1.0,
            spin_direction: 0,
            ..Default::default()
        }
    }
    #[test]
    fn original_curve_interpolates_and_clamps() {
        let c = TireCurve {
            samples: vec![0.0, 1.2, 2.3, 3.0, 3.0, 2.8],
            x_min: 0.0,
            reciprocal_step: 0.5,
        };
        assert_eq!(c.evaluate(-2.0), 0.0);
        assert_eq!(c.evaluate(1.0), 0.6);
        assert_eq!(c.evaluate(6.0), 3.0);
        assert_eq!(c.evaluate(20.0), 2.8);
    }
    #[test]
    fn locking_and_direction_hysteresis_do_not_reverse_braked_wheel() {
        let mut s = state();
        s.brake = 1.0;
        s.omega = 0.1;
        update_lock(&mut s, &params(), &globals(), 0.0);
        assert!(s.locked);
        assert_eq!(s.omega, 0.0);
        s.omega = -0.2;
        s.spin_direction = 0;
        update_spin_direction(&mut s, &globals());
        assert_eq!(s.omega, 0.0);
        assert_eq!(s.spin_direction, 1);
        s.omega = -0.2;
        update_spin_direction(&mut s, &globals());
        assert_eq!(s.spin_direction, 2);
    }
    #[test]
    fn unloaded_wheel_integrates_torque_without_ground_force() {
        let mut s = state();
        s.drive_torque = 10.0;
        update_unloaded_wheel(&mut s, &params(), &globals(), 0.1);
        assert_eq!(s.accel, 5.0);
        assert_eq!(s.omega, 20.5);
        assert_eq!(s.normal_load, 0.0);
        assert_eq!(s.longitudinal_force, 0.0);
    }
    #[test]
    fn saturated_sliding_force_opposes_lateral_motion_and_respects_capacity() {
        let mut s = state();
        s.grip_ratio = 0.5;
        s.omega = 30.0;
        let curves = std::array::from_fn(|_| TireCurve {
            samples: vec![0.0, 1.0],
            x_min: 0.0,
            reciprocal_step: 1.0,
        });
        let f = update_loaded_wheel(
            &mut s,
            &params(),
            &globals(),
            &TireSurface {
                spin_damping: 1.0,
                longitudinal: 1.0,
                lateral: 1.0,
            },
            &curves,
            TireInput {
                lateral_velocity: 4.0,
                longitudinal_velocity: 10.0,
                vehicle_speed: 10.0,
                normal_load: 100.0,
                dt: 0.01,
                slip_angle_turns: 0.06,
            },
        );
        assert!(f.lateral < 0.0);
        assert!((f.lateral * f.lateral + f.longitudinal * f.longitudinal).sqrt() <= 100.001);
        assert!(s.omega.is_finite() && s.accel.is_finite());
    }

    fn low_speed_step(s: &mut NativeTireState, long: f32) -> TireForces {
        let curves = std::array::from_fn(|_| TireCurve {
            samples: vec![0.0],
            x_min: 0.0,
            reciprocal_step: 1.0,
        });
        update_loaded_wheel(
            s,
            &params(),
            &globals(),
            &TireSurface {
                spin_damping: 1.0,
                longitudinal: 1.0,
                lateral: 1.0,
            },
            &curves,
            TireInput {
                lateral_velocity: 0.0,
                longitudinal_velocity: long,
                vehicle_speed: long.abs(),
                normal_load: 100.0,
                dt: 0.01,
                slip_angle_turns: 0.0,
            },
        )
    }

    #[test]
    fn exact_rest_regular_brake_does_not_invent_drivetrain_disconnect() {
        // 69da90 low-speed branch: regular brake damps road velocity; only
        // handbrake attenuates drive torque. With no contact velocity the
        // lock helper is skipped. Chassis holding belongs to 69d120.
        let mut s = state();
        s.omega = 0.0;
        s.last_long_speed = 0.0;
        s.drive_torque = 6.0;
        s.brake = 1.0;
        let f = low_speed_step(&mut s, 0.0);
        assert_eq!(f.longitudinal, 12.0);
        assert_eq!(s.drive_torque, 6.0);
        assert!(!s.locked);
        assert_eq!(s.omega, 0.0);
        s.handbrake = 1.0;
        let f = low_speed_step(&mut s, 0.0);
        assert_eq!(f.longitudinal, 0.0);
        assert_eq!(s.drive_torque, 0.0);
    }

    #[test]
    fn low_speed_brake_damping_tracks_signed_contact_velocity() {
        for long in [-0.25, 0.25] {
            let mut s = state();
            s.omega = long / s.radius;
            s.last_long_speed = long;
            s.spin_direction = 1;
            s.brake = 0.5;
            let f = low_speed_step(&mut s, long);
            assert_eq!(s.other_torque, -0.5 * long * 100.0 / s.radius);
            assert_eq!(f.longitudinal, -0.5 * long * 100.0 / (s.radius * s.radius));
            assert!(!s.locked);
            assert!(f.longitudinal * long < 0.0);
        }
    }

    #[test]
    fn prior_wheel_acceleration_can_supply_force_without_current_shaft_torque() {
        // 69ded8 correction is stateful: a zero-speed diagnostic must include
        // prior +108 acceleration, not just current drive/other torque.
        let mut s = state();
        s.omega = 0.0;
        s.last_long_speed = 0.0;
        s.accel = 2.0;
        let f = low_speed_step(&mut s, 0.0);
        assert_eq!(f.longitudinal, 4.0);
        assert_eq!(s.accel, 0.0);
        assert_eq!(low_speed_step(&mut s, 0.0).longitudinal, 0.0);
    }
}
