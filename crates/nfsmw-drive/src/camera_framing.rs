//! User-requested framing adjustment, isolated from recovered native kernels.
//! 0.25 m is a host preference, NOT a recovered original constant. Set to zero
//! to restore the unadjusted close view. Horizontal boom, FOV and up stay
//! intact; apply before the existing obstruction guard. Lowering the target
//! with the eye lift avoids pushing the nearby bumper down on uphill grades.
use crate::native_chase::ChaseOutput;

pub(crate) const CLOSE_EYE_LIFT: f32 = 0.25;
pub(crate) const CLOSE_TARGET_DROP: f32 = 0.25;

pub(crate) fn apply(mut output: ChaseOutput, profile_index: usize) -> ChaseOutput {
    if profile_index == 2 {
        output.eye.y += CLOSE_EYE_LIFT;
        output.target.y -= CLOSE_TARGET_DROP;
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn close_framing_preserves_horizontal_boom_projection_and_world_tilt() {
        for grade in [-0.2_f32, 0., 0.2] {
            let input = ChaseOutput {
                eye: Vec3::new(12., 8. + grade, 4.7),
                target: Vec3::new(12., 8. + grade, 0.),
                up: Vec3::new(0.02, 1., -0.03),
                fov_turn_units: 14196,
            };
            let output = apply(input, 2);
            assert_eq!(output.eye.x, input.eye.x);
            assert_eq!(output.eye.z, input.eye.z);
            assert_eq!(output.target.x, input.target.x);
            assert_eq!(output.target.z, input.target.z);
            assert!((output.target.y - input.target.y + 0.25).abs() < 1e-6);
            assert_eq!(output.up, input.up);
            assert_eq!(output.fov_turn_units, input.fov_turn_units);
            assert!((output.eye.y - input.eye.y - 0.25).abs() < 1e-6);
            let down = (output.eye.y - output.target.y).atan2(4.7).to_degrees();
            assert!((6.0..6.1).contains(&down));
            assert_eq!(apply(input, 3).eye, input.eye);
        }
    }
}
