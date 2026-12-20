//! Input provenance adapters for native_tire; see analysis/m5/tire-inputs.md.
use crate::native_tire::{NativeTireState, TireGlobals, TireParams, TireSurface};

/// Context offsets consumed by 6b1dd0/68d5f0/68d640. Names for mode/gear remain
/// offset-based until their owner interfaces are mapped; callers must not infer
/// the player mode solely from vehicle identity.
#[derive(Clone, Copy, Debug)]
pub struct WheelStepContext {
    pub speed_magnitude: f32, // context+bc
    pub mode_c8: u16,
    pub mode_cc: u16,
    pub transient_blend: f32, // suspension+f8
    pub context_flags: u32,   // context+c4
    pub owner_effect: f32,    // owner virtual+28
}

#[derive(Clone, Copy, Debug)]
pub struct WheelStepModifiers {
    pub slip_threshold: f32,
    pub curve_multiplier: f32,
    pub friction_multiplier: f32,
    pub lateral_coupling: f32,
}

/// 6b1f42..6b2002 and both scalar helpers, with original embedded curve data.
pub fn wheel_step_modifiers(context: WheelStepContext) -> Result<WheelStepModifiers, &'static str> {
    use crate::native_tire::TireCurve;
    if ![
        context.speed_magnitude,
        context.transient_blend,
        context.owner_effect,
    ]
    .iter()
    .all(|v| v.is_finite())
    {
        return Err("invalid native wheel step context");
    }
    let normalized = ((context.speed_magnitude as f64 / 37.99755_f32 as f64) as f32).clamp(0., 1.);
    let curve = TireCurve {
        samples: vec![
            0.833, 0.958, 1.008, 1.0167, 1.033, 1.033, 1.033, 1.0167, 1., 1.,
        ],
        x_min: 0.,
        reciprocal_step: 9.,
    };
    let friction = TireCurve {
        samples: vec![0.909, 1.045, 1.09, 1.09, 1.09, 1.09, 1.09, 1.045, 1., 1.],
        x_min: 0.,
        reciprocal_step: 9.,
    };
    let curve_multiplier = if context.mode_c8 == 1 {
        3.
    } else {
        (curve.evaluate(normalized) as f64 * 1.2_f32 as f64) as f32
    };
    let mut friction_multiplier = if context.mode_c8 == 1 {
        1.1
    } else {
        (friction.evaluate(normalized) as f64 * 1.1_f32 as f64) as f32
    };
    if context.mode_cc == 0 {
        friction_multiplier = 2.;
    }
    if context.context_flags & 1 == 0 && context.owner_effect > 0. {
        friction_multiplier =
            (context.owner_effect as f64 * 0.25 + friction_multiplier as f64) as f32;
    }
    let slip_threshold = if context.mode_cc == 0 {
        71.
    } else {
        let n = (((context.speed_magnitude as f64 - 10.) / 61.) as f32).clamp(0., 1.);
        (n as f64 + 0.5) as f32
    };
    let lateral_coupling =
        (context.transient_blend as f64 * 0.85_f32 as f64 + 0.15_f32 as f64) as f32;
    Ok(WheelStepModifiers {
        slip_threshold,
        curve_multiplier,
        friction_multiplier,
        lateral_coupling,
    })
}

fn scalar(bytes: &[u8], offset: usize) -> Result<f32, &'static str> {
    let value = f32::from_le_bytes(
        bytes
            .get(offset..offset + 4)
            .ok_or("short native attribute layout")?
            .try_into()
            .unwrap(),
    );
    if !value.is_finite() {
        return Err("nonfinite native attribute scalar");
    }
    Ok(value)
}

/// Native consumers69da90/68e090/68e220; caller resolves selected asset layouts.
pub fn tire_params(
    tires: &[u8],
    brakes: &[u8],
    wheel_index: usize,
) -> Result<TireParams, &'static str> {
    if wheel_index >= 4 {
        return Err("invalid native wheel ordinal");
    }
    let axle = wheel_index >> 1;
    Ok(TireParams {
        brake_torque: scalar(brakes, 8 + axle * 4)?,
        brake_lock_factor: scalar(brakes, axle * 4)?,
        handbrake_torque: scalar(brakes, 0x10)?,
        lateral_coefficient: scalar(tires, 0x18 + axle * 4)?,
        sliding_coefficient: scalar(tires, 0x20 + axle * 4)?,
        grip_coefficient: scalar(tires, 0x38 + axle * 4)?,
    })
}

/// Native wheel+a4 points to the contact-selected surface layout, not tires.
pub fn surface_profile(layout: &[u8]) -> Result<(TireSurface, f32), &'static str> {
    Ok((
        TireSurface {
            spin_damping: scalar(layout, 0xe4)?,
            longitudinal: scalar(layout, 0xec)?,
            lateral: scalar(layout, 0xf0)?,
        },
        scalar(layout, 0xf4)?,
    ))
}

/// 69d970 constructor values; minimum_radius is native global890cd4.
pub fn radius_from_dimensions(aspect_percent: f32, width_mm: f32, rim_inches: f32, inch_m: f32) -> f32 {
    ((aspect_percent as f64 * 0.01_f32 as f64 * width_mm as f64 * 0.002_f32 as f64
        + rim_inches as f64 * inch_m as f64) as f32) * 0.5
}

pub fn initialize_wheel(
    radius: f32,
    wheel_index: usize,
    minimum_radius: f32,
) -> Result<NativeTireState, &'static str> {
    if !radius.is_finite()
        || !minimum_radius.is_finite()
        || minimum_radius <= 0.
        || wheel_index >= 4
    {
        return Err("invalid native wheel construction input");
    }
    Ok(NativeTireState {
        radius: radius.max(minimum_radius),
        wheel_index,
        lateral_multiplier: 1.,
        friction_multiplier: 1.,
        grip_ratio: 1.,
        lateral_grip: 1.,
        longitudinal_grip: 1.,
        slip_threshold: 0.5,
        curve_multiplier: 1.,
        capacity_multiplier: 1.,
        spin_direction: 1,
        ..Default::default()
    })
}

/// 68dfe0 reset, before drivetrain allocation/input modulation/contact forces.
pub fn begin_wheel_step(
    s: &mut NativeTireState,
    slip_threshold: f32,
    curve_multiplier: f32,
    friction_multiplier: f32,
    lateral_coupling: f32,
) -> Result<(), &'static str> {
    if ![
        slip_threshold,
        curve_multiplier,
        friction_multiplier,
        lateral_coupling,
    ]
    .iter()
    .all(|v| v.is_finite())
    {
        return Err("invalid native per-step wheel modifiers");
    }
    s.slip_threshold = slip_threshold;
    s.drive_torque = 0.;
    s.other_torque = 0.;
    s.lateral_force = 0.;
    s.longitudinal_force = 0.;
    s.lateral_grip = 1.;
    s.longitudinal_grip = 1.;
    s.friction_multiplier = friction_multiplier;
    s.curve_multiplier = curve_multiplier;
    s.capacity_multiplier = 1.;
    s.lateral_coupling = lateral_coupling;
    Ok(())
}

/// Read every static global by original VA from an executable-mapped reader.
/// Two initialized-memory inputs are mandatory:938298 and[8f8aa8]+8.
pub fn globals_from_reader(
    mut read: impl FnMut(u32) -> Result<f32, &'static str>,
    initialized_speed_threshold: f32,
    initialized_lateral_scale: i32,
) -> Result<TireGlobals, &'static str> {
    if !initialized_speed_threshold.is_finite() {
        return Err("invalid initialized tire speed threshold");
    }
    let mut get = |address| {
        let v = read(address)?;
        if !v.is_finite() {
            Err("nonfinite native executable scalar")
        } else {
            Ok(v)
        }
    };
    Ok(TireGlobals {
        brake_units: get(0x8a938c)?,
        brake_scale: get(0x8f8a90)?,
        handbrake_scale: get(0x8f8a94)?,
        slip_epsilon: get(0x8aabe0)?,
        speed_threshold: initialized_speed_threshold,
        friction_threshold: get(0x890cd4)?,
        wheel_inertia: get(0x8f8ab0)?,
        traction_boost: get(0x8aac78)?,
        traction_boost_inverse: get(0x896d64)?,
        force_epsilon: get(0x890d60)?,
        turns_to_radians: get(0x8aabd8)?,
        torque_filter: get(0x8933d4)?,
        spin_damping: get(0x8f8aac)?,
        rear_speed_start: get(0x8ab238)?,
        rear_speed_scale: get(0x8ab234)?,
        rear_grip_slope: get(0x8ab230)?,
        rear_grip_base: get(0x8ab22c)?,
        reverse_epsilon: get(0x8ab23c)?,
        angle_curve_scale: get(0x890960)? * get(0x8933d4)?,
        load_curve_scale: get(0x890d60)? * get(0x89119c)?,
        lateral_scale: initialized_lateral_scale,
        lateral_force_scale: get(0x8ab228)?,
        lock_brake_scale: get(0x8f8fe4)?,
        lock_spin_scale: get(0x8f8fe0)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constructor_and_step_preserve_recovered_state() {
        let mut s = initialize_wheel(0.34, 3, 0.1).unwrap();
        assert_eq!(s.spin_direction, 1);
        assert_eq!(s.slip_threshold, 0.5);
        s.omega = 20.;
        s.normal_load = 500.;
        s.drive_torque = 100.;
        s.other_torque = -5.;
        s.lateral_multiplier = 0.8;
        begin_wheel_step(&mut s, 0.75, 1.2, 0.9, 1.).unwrap();
        assert_eq!(s.drive_torque, 0.);
        assert_eq!(s.other_torque, 0.);
        assert_eq!(s.omega, 20.);
        assert_eq!(s.normal_load, 500.);
        assert_eq!(s.lateral_multiplier, 0.8);
    }
    #[test]
    fn checked_axle_layout_read() {
        let mut t = vec![0u8; 0x40];
        let mut b = vec![0u8; 0x14];
        for (o, v) in [
            (0x18, 1.175f32),
            (0x1c, 1.225),
            (0x20, 2.),
            (0x24, 2.),
            (0x38, 2.2),
            (0x3c, 2.3),
        ] {
            t[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        for (o, v) in [(0, 1.0_f32), (4, 3.), (8, 475.), (12, 600.), (16, 925.)] {
            b[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        let front = tire_params(&t, &b, 0).unwrap();
        let rear = tire_params(&t, &b, 3).unwrap();
        assert_eq!(front.brake_torque, 475.);
        assert_eq!(rear.brake_torque, 600.);
        assert_eq!(rear.brake_lock_factor, 3.);
        assert_eq!(rear.lateral_coefficient, 1.225);
        assert!(tire_params(&t, &b, 4).is_err());
        assert!(tire_params(&[], &b, 0).is_err());
    }
    #[test]
    fn fallback_surface_fields_and_initialized_global_inputs() {
        let mut layout = vec![0u8; 0xfc];
        for offset in [0xe4, 0xec, 0xf0] {
            layout[offset..offset + 4].copy_from_slice(&1.0_f32.to_le_bytes());
        }
        let (surface, timer) = surface_profile(&layout).unwrap();
        assert_eq!(surface.spin_damping, 1.);
        assert_eq!(surface.longitudinal, 1.);
        assert_eq!(surface.lateral, 1.);
        assert_eq!(timer, 0.);
        let mut addresses = Vec::new();
        let g = globals_from_reader(
            |address| {
                addresses.push(address);
                Ok(1.)
            },
            0.44703,
            1,
        )
        .unwrap();
        assert_eq!(g.speed_threshold, 0.44703);
        assert_eq!(g.lateral_scale, 1);
        assert!(addresses.contains(&0x8f8fe4));
        assert!(!addresses.contains(&0x938298));
        assert!(globals_from_reader(|_| Err("missing original scalar"), 0.44703, 1).is_err());
    }
    #[test]
    fn original_step_curve_modes_and_owner_branch() {
        let c = WheelStepContext {
            speed_magnitude: 0.,
            mode_c8: 0,
            mode_cc: 2,
            transient_blend: 0.,
            context_flags: 0,
            owner_effect: 0.,
        };
        let p = wheel_step_modifiers(c).unwrap();
        assert!((p.curve_multiplier - 0.9996).abs() < 0.00001);
        assert!((p.friction_multiplier - 0.9999).abs() < 0.00001);
        assert_eq!(p.slip_threshold, 0.5);
        assert_eq!(p.lateral_coupling, 0.15);
        let special = wheel_step_modifiers(WheelStepContext {
            mode_c8: 1,
            mode_cc: 0,
            owner_effect: 2.,
            transient_blend: 1.,
            ..c
        })
        .unwrap();
        assert_eq!(special.curve_multiplier, 3.);
        assert_eq!(special.friction_multiplier, 2.5);
        assert_eq!(special.slip_threshold, 71.);
        assert_eq!(special.lateral_coupling, 1.);
        let suppressed = wheel_step_modifiers(WheelStepContext {
            owner_effect: 2.,
            context_flags: 1,
            ..c
        })
        .unwrap();
        assert_eq!(suppressed.friction_multiplier, p.friction_multiplier);
    }
}
