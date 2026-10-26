//! EngineRacer6927a0 /6b0088..6b008d ->Engine+180 ->HUD59eb30.
//! Display state only. Never feeds engine, clutch, wheels or chassis dynamics.

/// Original per-update blend and downward slew bound. `contact_fraction` is
/// max(grounded-wheel count*.25,.25), NOT the engine rotational divisor.
pub fn step(
    shifting_or_open: bool,
    ordinal: usize,
    dt: f32,
    previous_rpm: f32,
    crank_rpm: f32,
    contact_fraction: f32,
) -> Result<f32, &'static str> {
    if ![dt, previous_rpm, crank_rpm, contact_fraction]
        .iter()
        .all(|v| v.is_finite())
        || dt < 0.
        || contact_fraction <= 0.
    {
        return Err("invalid native display RPM context");
    }
    let coefficient = if (shifting_or_open && ordinal > 2) || ordinal == 1 {
        15.
    } else {
        2.5
    };
    let limit = (-coefficient / contact_fraction as f64 * 1000.) as f32;
    let mut target = crank_rpm;
    if dt > 0. && (crank_rpm as f64 - previous_rpm as f64) / (dt as f64) < limit as f64 {
        let candidate = (previous_rpm as f64 + limit as f64 * dt as f64) as f32;
        if candidate > target {
            target = candidate;
        }
    }
    Ok((f32::from_bits(0x3f0ccccd) as f64 * target as f64
        + f32::from_bits(0x3ee66666) as f64 * previous_rpm as f64) as f32)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn near(a: f32, b: f32) {
        assert!((a - b).abs() < 0.001, "{a} != {b}");
    }
    #[test]
    fn original_falling_limit_depends_on_gear_gate_and_contact_fraction() {
        near(step(false, 2, 0.1, 8500., 6000., 1.).unwrap(), 8362.5);
        near(step(true, 2, 0.1, 8500., 6000., 1.).unwrap(), 8362.5);
        near(step(true, 3, 0.1, 8500., 6000., 1.).unwrap(), 7675.);
        near(step(false, 1, 0.1, 8500., 6000., 1.).unwrap(), 7675.);
        near(step(true, 3, 0.1, 8500., 6000., 0.25).unwrap(), 7125.);
    }
    #[test]
    fn original_blend_has_no_upward_slew_limit_or_exponential_time_fit() {
        near(step(false, 2, 0.01, 800., 1800., 1.).unwrap(), 1350.);
        near(step(false, 2, 0., 8500., 6000., 1.).unwrap(), 7125.);
        near(step(false, 2, 0.01, 800., 800., 1.).unwrap(), 800.);
        assert!(step(false, 2, 0.01, 800., 1000., 0.).is_err());
        assert!(step(false, 2, f32::NAN, 800., 1000., 1.).is_err());
    }
}
