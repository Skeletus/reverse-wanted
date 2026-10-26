//! Isolated native arithmetic recovered during M5. Not yet the active chassis model.
//!
//! Source: speed.exe SHA256 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c,
//! 0x68e370, especially 0x68e3ab..0x68e447. Full assembly is retained in
//! analysis/m5/ghidra-dynamics/0x68e370.txt. Parameter selection, contact force
//! and the surrounding 0x68e220/0x68e2e0 calls are separate dependencies.
//! f64 intermediates approximate x87 extended precision; bit equality is not claimed.

/// Original layout values and writable executable defaults, supplied explicitly.
#[derive(Clone, Copy, Debug)]
pub struct WheelBrakeParams {
    /// brakes layout +8 (axle 0) or +0xc (axle 1).
    pub service_lb_ft: f32,
    /// brakes layout +0x10.
    pub handbrake_lb_ft: f32,
    /// Executable 0x8f8a90 (observed default 4).
    pub service_scale: f32,
    /// Executable 0x8f8a94 (observed default 10).
    pub handbrake_scale: f32,
    /// Executable 0x8f8ab0 (observed default 10); inferred rotational inertia.
    pub rotational_divisor: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct FreeWheelInput {
    /// wheel+0xd0 before this arithmetic segment.
    pub angular_speed: f32,
    /// wheel+0xe0, supplied by the drivetrain/contact path.
    pub drive_torque: f32,
    /// wheel+0xe4 before service and handbrake accumulation.
    pub accumulated_brake_torque: f32,
    /// wheel+0xc8, after upstream brake modulation.
    pub service_input: f32,
    /// wheel+0xcc, after upstream handbrake modulation.
    pub handbrake_input: f32,
    /// wheel+0x134.
    pub locked: bool,
    pub dt: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct FreeWheelOutput {
    pub angular_speed: f32,
    pub angular_acceleration: f32,
    pub accumulated_brake_torque: f32,
}

/// Native 0x68d6a0 angular split before its two basis-vector transforms.
/// Outputs correspond to the fourth and fifth pointer arguments, respectively;
/// assignment to physical left/right wheels remains a separate call-site fact.
/// Input is in turns, using native 2*pi and pi f32 constants. This is the
/// observed rational rule, not an assumed geometric Ackermann formula.
pub fn steering_angles(
    turns: f32,
    wheelbase: f32,
    front_track: f32,
) -> Result<[f32; 2], &'static str> {
    if !turns.is_finite()
        || !wheelbase.is_finite()
        || !front_track.is_finite()
        || wheelbase <= 0.
        || front_track <= 0.
        || !(-0.5..=1.).contains(&turns)
    {
        return Err("invalid native steering input");
    }
    let mut angle = turns as f64 * std::f32::consts::TAU as f64;
    if angle > std::f32::consts::PI as f64 {
        angle -= std::f32::consts::TAU as f64;
    }
    let magnitude = angle.abs();
    let other = wheelbase as f64 * magnitude / (front_track as f64 * magnitude + wheelbase as f64);
    if angle < 0. {
        Ok([angle as f32, -other as f32])
    } else {
        Ok([other as f32, angle as f32])
    }
}

/// Port only the finite-domain arithmetic segment, with host-side validation.
/// Native braking at zero omega uses the positive branch, and may cross zero;
/// imposing a conventional stop clamp here would change the recovered algorithm.
pub fn integrate_free_wheel(
    params: WheelBrakeParams,
    input: FreeWheelInput,
) -> Result<FreeWheelOutput, &'static str> {
    let values = [
        params.service_lb_ft,
        params.handbrake_lb_ft,
        params.service_scale,
        params.handbrake_scale,
        params.rotational_divisor,
        input.angular_speed,
        input.drive_torque,
        input.accumulated_brake_torque,
        input.service_input,
        input.handbrake_input,
        input.dt,
    ];
    if values.iter().any(|v| !v.is_finite()) || params.rotational_divisor <= 0. || input.dt < 0. {
        return Err("invalid free-wheel kernel input");
    }
    if input.locked {
        return Ok(FreeWheelOutput {
            angular_speed: 0.,
            angular_acceleration: 0.,
            accumulated_brake_torque: input.accumulated_brake_torque,
        });
    }
    let direction = if input.angular_speed > 0. { -1. } else { 1. };
    // 0x8a938c contains this f32, extended by FLD during x87 arithmetic.
    let conversion = 1.3558_f32 as f64;
    let service = params.service_lb_ft as f64
        * conversion
        * params.service_scale as f64
        * input.service_input as f64
        * direction;
    // FST at 0x68e404 stores f32, but leaves the unrounded value on the x87 stack.
    let service_sum = service + input.accumulated_brake_torque as f64;
    let hand = params.handbrake_lb_ft as f64
        * conversion
        * params.handbrake_scale as f64
        * input.handbrake_input as f64;
    // Handbrake magnitude is explicitly rounded by FSTP at 0x68e3e5.
    let total_brake = service_sum + (hand as f32) as f64 * direction;
    let acceleration = (total_brake + input.drive_torque as f64) / params.rotational_divisor as f64;
    let output = FreeWheelOutput {
        angular_speed: (acceleration * input.dt as f64 + input.angular_speed as f64) as f32,
        angular_acceleration: acceleration as f32,
        accumulated_brake_torque: total_brake as f32,
    };
    if !output.angular_speed.is_finite()
        || !output.angular_acceleration.is_finite()
        || !output.accumulated_brake_torque.is_finite()
    {
        return Err("free-wheel kernel overflow");
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn params() -> WheelBrakeParams {
        WheelBrakeParams {
            service_lb_ft: 475.,
            handbrake_lb_ft: 925.,
            service_scale: 4.,
            handbrake_scale: 10.,
            rotational_divisor: 10.,
        }
    }
    fn input() -> FreeWheelInput {
        FreeWheelInput {
            angular_speed: 100.,
            drive_torque: 0.,
            accumulated_brake_torque: 0.,
            service_input: 1.,
            handbrake_input: 0.,
            locked: false,
            dt: 1. / 120.,
        }
    }
    #[test]
    fn original_front_brake_segment_and_reverse_direction() {
        let a = integrate_free_wheel(params(), input()).unwrap();
        // Independent arithmetic for original 475 lb-ft front value and multiplier 4.
        assert!((a.angular_acceleration + 257.602).abs() < 0.001);
        assert!((a.angular_speed - 97.85332).abs() < 0.001);
        let b = integrate_free_wheel(
            params(),
            FreeWheelInput {
                angular_speed: -100.,
                ..input()
            },
        )
        .unwrap();
        assert_eq!(a.angular_acceleration, -b.angular_acceleration);
        assert_eq!(a.angular_speed, -b.angular_speed);
    }
    #[test]
    fn zero_and_crossing_preserve_native_branch_instead_of_clamping() {
        let zero = integrate_free_wheel(
            params(),
            FreeWheelInput {
                angular_speed: 0.,
                ..input()
            },
        )
        .unwrap();
        assert!(zero.angular_speed > 0.);
        let crossing = integrate_free_wheel(
            params(),
            FreeWheelInput {
                angular_speed: 0.1,
                ..input()
            },
        )
        .unwrap();
        assert!(crossing.angular_speed < 0.);
    }
    #[test]
    fn handbrake_accumulates_and_locked_branch_skips_braking() {
        let a = integrate_free_wheel(
            params(),
            FreeWheelInput {
                handbrake_input: 1.,
                ..input()
            },
        )
        .unwrap();
        assert!((a.angular_acceleration + 1511.717).abs() < 0.01);
        let locked = integrate_free_wheel(
            params(),
            FreeWheelInput {
                locked: true,
                ..input()
            },
        )
        .unwrap();
        assert_eq!(locked.angular_speed, 0.);
        assert_eq!(locked.angular_acceleration, 0.);
        assert_eq!(locked.accumulated_brake_torque, 0.);
    }
    #[test]
    fn rejects_invalid_host_inputs() {
        assert!(integrate_free_wheel(
            params(),
            FreeWheelInput {
                dt: f32::NAN,
                ..input()
            }
        )
        .is_err());
        assert!(integrate_free_wheel(
            WheelBrakeParams {
                rotational_divisor: 0.,
                ..params()
            },
            input()
        )
        .is_err());
    }

    #[test]
    fn steering_uses_native_rational_split_and_swaps_for_opposite_sign() {
        let positive = steering_angles(0.125, 2.73, 1.61).unwrap();
        assert!((positive[0] - 0.536772).abs() < 0.00001);
        assert!((positive[1] - std::f32::consts::FRAC_PI_4).abs() < 0.00001);
        let negative = steering_angles(-0.125, 2.73, 1.61).unwrap();
        assert_eq!(positive[0], -negative[1]);
        assert_eq!(positive[1], -negative[0]);
        assert_eq!(steering_angles(0., 2.73, 1.61).unwrap(), [0., 0.]);
        assert_eq!(steering_angles(0.875, 2.73, 1.61).unwrap(), negative);
        assert!(steering_angles(f32::NAN, 2.73, 1.61).is_err());
    }
}
