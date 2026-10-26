//! Native 0x68efa0 and 0x68f0d0 drivetrain torque allocation.
//! Evidence: analysis/m5/ghidra-differential; original executable SHA256
//! 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c.
//! Field-offset names deliberately preserve unresolved feedback semantics.
//! f64 intermediates approximate x87; exact bit parity is not claimed.

const TINY: f32 = 1e-6; // original 0x8aabe0

#[derive(Clone, Copy, Debug)]
pub struct DifferentialInput {
    pub angular_speed: [f32; 2],
    pub contact: [bool; 2],
    pub bias: f32,
    pub coefficient: f32,
    pub force_base_split: bool,
}

/// Packet helper 0x68efa0. The fallback preserves supplied bias without
/// clamping; active LSD outputs are individually clamped, not renormalized.
pub fn split(input: DifferentialInput) -> [f32; 2] {
    let other = (1. - input.bias as f64) as f32;
    if !input.contact[0] || !input.contact[1] || input.force_base_split || input.coefficient <= 0. {
        return [input.bias, other];
    }
    let weighted0 = (other as f64 * input.angular_speed[0] as f64) as f32;
    let weighted1 = (input.bias as f64 * input.angular_speed[1] as f64) as f32;
    let denominator = (input.bias as f64 * input.angular_speed[1] as f64 + weighted0 as f64).abs();
    if denominator <= TINY as f64 {
        return [input.bias.clamp(0., 1.), other.clamp(0., 1.)];
    }
    let reciprocal = (1. / denominator) as f32;
    let remainder = (1. - input.coefficient as f64) as f32;
    [
        (remainder as f64 * input.bias as f64
            + weighted1.abs() as f64 * reciprocal as f64 * input.coefficient as f64) as f32,
        (remainder as f64 * other as f64
            + weighted0.abs() as f64 * reciprocal as f64 * input.coefficient as f64) as f32,
    ]
    .map(|v| v.clamp(0., 1.))
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DifferentialWheel {
    /// wheel+0xd0.
    pub angular_speed: f32,
    /// wheel+0x78; positive is the original contact gate.
    pub contact_load: f32,
    /// wheel+0x134.
    pub locked: bool,
    /// wheel+0xe0; this routine adds to, rather than replaces, drive torque.
    pub drive_torque: f32,
    /// wheel+0xec; this routine multiplies the caller's initialized factor.
    pub tire_factor: f32,
    /// wheel+0xf0, consumed by the native countersteer correction.
    pub feedback_f0: f32,
    /// wheel+0x130, consumed by the native countersteer correction.
    pub feedback_130: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct TorqueAllocation {
    /// Engine output through suspension engine interface+0x20.
    pub engine_torque: f32,
    /// Transmission layout+0x70; BMW is 0 (all rear).
    pub front_bias: f32,
    /// Transmission differential array+0x34/+0x38/+0x3c: front,rear,center.
    pub differential: [f32; 3],
    /// Suspension+0x10c, bits1/2; preserved as native bit flags.
    pub transient_flags: u32,
    /// Suspension+0x114.
    pub transient_scale: f32,
    /// Context+0x40, +0x48, +0x8c respectively.
    pub context_40: f32,
    pub context_48: f32,
    pub steering: f32,
}

fn ramp(value: f32, low: f32, high: f32) -> f32 {
    (((value as f64 - low as f64) / (high as f64 - low as f64)) as f32).clamp(0., 1.)
}

/// Complete finite-input arithmetic path of 0x68f0d0. Wheels use original
/// ordinals [front0,front1,rear0,rear1], independently of rendered side labels.
/// The original angle table is required by 0x6678f0 -> 0x5cb5d0.
pub fn allocate(
    input: TorqueAllocation,
    wheels: &mut [DifferentialWheel; 4],
    angle_table: &[u16; 257],
) -> Result<(), &'static str> {
    if ![
        input.engine_torque,
        input.front_bias,
        input.transient_scale,
        input.context_40,
        input.context_48,
        input.steering,
    ]
    .into_iter()
    .chain(input.differential)
    .all(f32::is_finite)
        || wheels.iter().any(|w| {
            ![
                w.angular_speed,
                w.contact_load,
                w.drive_torque,
                w.tire_factor,
                w.feedback_f0,
                w.feedback_130,
            ]
            .into_iter()
            .all(f32::is_finite)
        })
    {
        return Err("nonfinite native differential input");
    }
    if input.engine_torque == 0. {
        return Ok(());
    }
    let axle_weights = if input.differential[2] > 0. {
        split(DifferentialInput {
            angular_speed: [
                (wheels[0].angular_speed as f64 + wheels[1].angular_speed as f64) as f32,
                (wheels[2].angular_speed as f64 + wheels[3].angular_speed as f64) as f32,
            ],
            contact: [
                wheels[0].contact_load > 0. || wheels[1].contact_load > 0.,
                wheels[2].contact_load > 0. || wheels[3].contact_load > 0.,
            ],
            bias: input.front_bias,
            coefficient: input.differential[2],
            force_base_split: false,
        })
    } else {
        [input.front_bias, (1. - input.front_bias as f64) as f32]
    };
    for axle in 0..2 {
        let weight = axle_weights[axle];
        let axle_torque = (input.engine_torque as f64 * weight as f64) as f32;
        if axle_torque.abs() <= TINY {
            continue;
        }
        let pair = &mut wheels[axle * 2..axle * 2 + 2];
        let mut drive_multiplier = [1.; 2];
        let mut tire_multiplier = [1.; 2];
        let mut bias = 0.5;
        let mut forced = false;
        if input.transient_flags & 1 != 0 {
            tire_multiplier[1] = input.transient_scale;
            bias = (input.transient_scale as f64 * 0.5) as f32;
            forced = true;
        } else if input.transient_flags & 2 != 0 {
            tire_multiplier[0] = input.transient_scale;
            bias = (1. - input.transient_scale as f64 * 0.5) as f32;
            forced = true;
        } else {
            let feedback_f0 = (pair[0].feedback_f0 as f64 * weight as f64 * 0.5
                + pair[1].feedback_f0 as f64 * weight as f64 * 0.5)
                as f32;
            let feedback_130 = (pair[0].feedback_130 as f64 * weight as f64 * 0.5
                + pair[1].feedback_130 as f64 * weight as f64 * 0.5)
                as f32;
            let lateral_difference = (feedback_130 as f64 - input.context_40 as f64) as f32;
            if lateral_difference as f64 * input.steering as f64 > 0.
                && feedback_f0 as f64 * axle_torque as f64 > 0.
            {
                let longitudinal_difference = (feedback_f0 as f64 - input.context_48 as f64) as f32;
                let speed_factor = ramp(longitudinal_difference, 1., 20.);
                if speed_factor > 0. {
                    let degrees = crate::native_tire::original_slip_angle_turns(
                        lateral_difference,
                        longitudinal_difference.abs(),
                        angle_table,
                    ) as f64
                        * 360.;
                    let steered_angle = (degrees * input.steering as f64) as f32;
                    let angle_factor = ramp(steered_angle.abs(), 1., 16.);
                    let correction = angle_factor as f64 * speed_factor as f64;
                    if correction > 0. {
                        if lateral_difference > 0. {
                            drive_multiplier =
                                [(1. - 0.5 * correction) as f32, (1. - correction) as f32];
                            tire_multiplier[0] = (1. + correction) as f32;
                        } else {
                            drive_multiplier =
                                [(1. - correction) as f32, (1. - 0.5 * correction) as f32];
                            tire_multiplier[1] = (1. + correction) as f32;
                        }
                    }
                }
            }
        }
        let weights = split(DifferentialInput {
            angular_speed: [pair[0].angular_speed, pair[1].angular_speed],
            contact: [pair[0].contact_load > 0., pair[1].contact_load > 0.],
            bias,
            coefficient: input.differential[axle],
            force_base_split: forced,
        });
        for i in 0..2 {
            if pair[i].contact_load > 0. {
                if !pair[i].locked {
                    pair[i].drive_torque = (pair[i].drive_torque as f64
                        + weights[i] as f64 * drive_multiplier[i] as f64 * axle_torque as f64)
                        as f32;
                }
                pair[i].tire_factor =
                    (pair[i].tire_factor as f64 * tire_multiplier[i] as f64) as f32;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn input() -> TorqueAllocation {
        TorqueAllocation {
            engine_torque: 100.,
            front_bias: 0.,
            differential: [0.8, 0.8, 0.],
            transient_flags: 0,
            transient_scale: 1.,
            context_40: 0.,
            context_48: 0.,
            steering: 0.,
        }
    }
    fn fixture_wheels() -> [DifferentialWheel; 4] {
        [DifferentialWheel {
            angular_speed: 10.,
            contact_load: 1.,
            tire_factor: 1.,
            ..Default::default()
        }; 4]
    }
    #[test]
    fn lsd_transfers_to_slower_wheel_with_observed_cross_weights() {
        let weights = split(DifferentialInput {
            angular_speed: [100., 0.],
            contact: [true, true],
            bias: 0.5,
            coefficient: 0.8,
            force_base_split: false,
        });
        assert!((weights[0] - 0.1).abs() < 1e-6 && (weights[1] - 0.9).abs() < 1e-6);
    }
    #[test]
    fn equal_reverse_and_opposite_speeds_follow_native_branches() {
        for speed in [[10., 10.], [-10., -10.], [10., -10.], [0., 0.]] {
            assert_eq!(
                split(DifferentialInput {
                    angular_speed: speed,
                    contact: [true, true],
                    bias: 0.5,
                    coefficient: 0.8,
                    force_base_split: false
                }),
                [0.5, 0.5]
            );
        }
    }
    #[test]
    fn missing_contact_and_forced_split_bypass_lsd() {
        for (contact, forced) in [([true, false], false), ([true, true], true)] {
            assert_eq!(
                split(DifferentialInput {
                    angular_speed: [100., 0.],
                    contact,
                    bias: 0.25,
                    coefficient: 0.8,
                    force_base_split: forced
                }),
                [0.25, 0.75]
            );
        }
    }
    #[test]
    fn bmw_rear_drive_respects_contact_lock_and_existing_torque() {
        let mut wheels = fixture_wheels();
        wheels[2].drive_torque = 7.;
        wheels[3].locked = true;
        allocate(input(), &mut wheels, &[0; 257]).unwrap();
        assert_eq!(wheels.map(|w| w.drive_torque), [0., 0., 57., 0.]);
        let mut wheels = fixture_wheels();
        wheels[2].contact_load = 0.;
        allocate(input(), &mut wheels, &[0; 257]).unwrap();
        assert_eq!(wheels.map(|w| w.drive_torque), [0., 0., 0., 50.]);
    }
    #[test]
    fn transient_flag_forces_split_and_multiplies_only_selected_tire() {
        let mut wheels = fixture_wheels();
        let mut input = input();
        input.transient_flags = 1;
        input.transient_scale = 0.4;
        allocate(input, &mut wheels, &[0; 257]).unwrap();
        assert!((wheels[2].drive_torque - 20.).abs() < 1e-5);
        assert!((wheels[3].drive_torque - 80.).abs() < 1e-5);
        assert_eq!(wheels[3].tire_factor, 0.4);
        assert_eq!(wheels[2].tire_factor, 1.);
    }

    #[test]
    fn ordinary_countersteer_feedback_modulates_drive_and_grip_asymmetrically() {
        for sign in [1., -1.] {
            let mut wheels = fixture_wheels();
            for wheel in &mut wheels[2..] {
                wheel.feedback_f0 = 20.;
                wheel.feedback_130 = 20. * sign;
            }
            let mut input = input();
            input.steering = sign;
            // Equal angle arguments use the original exact 45-degree branch,
            // independent of the lookup table's interpolated entries.
            allocate(input, &mut wheels, &[0; 257]).unwrap();
            let expected = if sign > 0. { [25., 0.] } else { [0., 25.] };
            assert_eq!([wheels[2].drive_torque, wheels[3].drive_torque], expected);
            let factors = if sign > 0. { [2., 1.] } else { [1., 2.] };
            assert_eq!([wheels[2].tire_factor, wheels[3].tire_factor], factors);
        }
    }

    #[test]
    fn center_diff_and_host_validation_are_explicit() {
        let mut wheels = fixture_wheels();
        wheels[2].angular_speed = 100.;
        wheels[3].angular_speed = 100.;
        let mut input = input();
        input.front_bias = 0.5;
        input.differential = [0., 0., 1.];
        allocate(input, &mut wheels, &[0; 257]).unwrap();
        assert!((wheels[0].drive_torque - 100. / 2. * (100. / 110.)).abs() < 1e-5);
        assert!((wheels.iter().map(|w| w.drive_torque).sum::<f32>() - 100.).abs() < 1e-5);
        input.engine_torque = f32::NAN;
        assert!(allocate(input, &mut wheels, &[0; 257]).is_err());
    }
}
