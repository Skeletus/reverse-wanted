//! User-requested framing adjustment, isolated from recovered native kernels.
//! 0.25 m is a host preference, NOT a recovered original constant. Set to zero
//! to restore the unadjusted close view. Horizontal boom, FOV and up stay
//! intact; apply before the existing obstruction guard. Lowering the target
//! with the eye lift avoids pushing the nearby bumper down on uphill grades.
use crate::native_chase::ChaseOutput;
use glam::{Quat, Vec3};

pub(crate) const CLOSE_EYE_LIFT: f32 = 0.25;
pub(crate) const CLOSE_TARGET_DROP: f32 = 0.25;

pub(crate) fn apply(mut output: ChaseOutput, profile_index: usize) -> ChaseOutput {
    if profile_index == 2 {
        output.eye.y += CLOSE_EYE_LIFT;
        output.target.y -= CLOSE_TARGET_DROP;
    }
    output
}

/// Keep the lens on the player's side of the wall, including at grazing angles.
/// Work on the displayed pose so neither impact nor recovery feeds the chase springs.
pub(crate) fn avoid_obstacles(
    world: &nfsmw_vehicle::CollisionWorld,
    anchor: Vec3,
    eye: Vec3,
    target: Vec3,
    modern: Option<&mut crate::modern_chase::ModernChase>,
    dt: f32,
    reset: bool,
) -> (Vec3, Vec3) {
    const RADIUS: f32 = 0.30;
    let pivot = anchor + Vec3::Y * 1.1;
    let boom = eye - pivot;
    let length = boom.length();
    if length < 0.1 {
        return (eye, target);
    }
    let blocked = length * (1. - world.camera_fraction(pivot, eye, RADIUS));
    let reduction = modern.map_or(blocked, |camera| camera.shorten(blocked, dt, reset));
    if reduction < 0.001 {
        return (eye, target);
    }
    let compression = (reduction / length).min(1.);
    let mut close = pivot + boom * (1. - compression);
    // When the bumper meets a wall, look down over the roof. Limit the lift
    // under ceilings and check the new sightline against projecting ledges.
    let lift = Vec3::Y * (2.6 * compression * compression);
    let raised = close + lift * world.camera_fraction(close, close + lift, RADIUS);
    // Leave a centimetre of tolerance when rechecking a tangent end point.
    if world.camera_fraction(pivot, raised, RADIUS - 0.01) == 1. {
        close = raised;
    }
    let weight = (compression / 0.65).min(1.);
    let focus = anchor + Vec3::Y * 0.25 - boom.with_y(0.).normalize_or_zero() * 0.2;
    (
        close,
        target.lerp(focus, weight * weight * (3. - 2. * weight)),
    )
}

#[derive(Default)]
pub(crate) struct LookAround {
    lateral_yaw: f32,
}

impl LookAround {
    pub(crate) fn apply(
        &mut self,
        mut output: ChaseOutput,
        anchor: Vec3,
        input: nfsmw_render::DrivingInput,
        dt: f32,
    ) -> ChaseOutput {
        const SIDE_ANGLE: f32 = std::f32::consts::FRAC_PI_3;
        const RESPONSE_PER_SECOND: f32 = 12.;
        let target = f32::from(input.look_side.clamp(-1, 1)) * SIDE_ANGLE;
        self.lateral_yaw += (target - self.lateral_yaw) * -(-RESPONSE_PER_SECOND * dt).exp_m1();
        // Keep the held look on the same side of the car when K toggles.
        let yaw = if input.look_back {
            std::f32::consts::PI - self.lateral_yaw
        } else {
            self.lateral_yaw
        };
        if yaw != 0. {
            // Orbit the finished chase pose. The native response and boom
            // length stay intact, and the rotated boom is then collision-tested.
            let rotation = Quat::from_rotation_y(yaw);
            output.eye = anchor + rotation * (output.eye - anchor);
            output.target = anchor + rotation * (output.target - anchor);
            output.up = rotation * output.up;
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nfsmw_render::DrivingInput;
    use nfsmw_vehicle::{CollisionWorld, Triangle};

    #[test]
    fn reversing_retracts_on_contact_keeps_the_car_in_view_and_releases_smoothly() {
        let world = CollisionWorld::new(vec![Triangle::new(
            Vec3::new(-10., -5., 8.),
            Vec3::new(10., -5., 8.),
            Vec3::new(0., 10., 8.),
        )])
        .unwrap();
        let mut camera = crate::modern_chase::ModernChase::default();
        let eye = Vec3::new(0., 1.86, 6.25);
        let target = Vec3::new(0., 1.05, -2.);
        let dt = 1. / 60.;
        let mut sample = |z: f32| {
            let anchor = Vec3::Z * z;
            let (view, aim) = avoid_obstacles(
                &world,
                anchor,
                anchor + eye,
                anchor + target,
                Some(&mut camera),
                dt,
                false,
            );
            assert!(view.z <= 7.701);
            let car = anchor + Vec3::Y * 0.25;
            assert!((aim - view).normalize().dot((car - view).normalize()) > 0.97);
            view - anchor
        };
        assert_eq!(sample(0.), eye);
        // The desired lens is still in front of the wall, but its clearance is not.
        assert!((sample(1.6).z - 6.1).abs() < 0.001);
        let near = sample(6.);
        assert!(near.y > 2. && near.z > 1.6);
        let mut last = sample(0.);
        assert!(last.z > near.z && last.z < 3.);
        for _ in 0..30 {
            let next = sample(0.);
            assert!(next.z >= last.z);
            last = next;
        }
        assert!(last.distance(eye) < 0.02);
    }

    #[test]
    fn wall_framing_respects_a_low_ceiling() {
        let world = CollisionWorld::new(vec![
            Triangle::new(
                Vec3::new(-8., -5., 2.),
                Vec3::new(8., -5., 2.),
                Vec3::new(0., 10., 2.),
            ),
            Triangle::new(
                Vec3::new(-8., 2., -4.),
                Vec3::new(8., 2., -4.),
                Vec3::new(0., 2., 10.),
            ),
        ])
        .unwrap();
        let (eye, target) = avoid_obstacles(
            &world,
            Vec3::ZERO,
            Vec3::new(0., 1.9, 6.),
            -Vec3::Z,
            None,
            0.,
            true,
        );
        assert!((eye.z - 1.7).abs() < 0.001);
        assert!((eye.y - 1.7).abs() < 0.001, "{eye:?}");
        assert!(target.y < eye.y && target.z < eye.z);
    }

    #[test]
    fn rear_toggle_flips_the_boom_without_resetting_the_smoothed_side_angle() {
        let anchor = Vec3::new(10., 2., -5.);
        let chase = ChaseOutput {
            eye: anchor + Vec3::new(0., 2., 5.),
            target: anchor + Vec3::new(0., 1., -1.),
            up: Vec3::new(0.05, 0.99, 0.06).normalize(),
            fov_turn_units: 14196,
        };
        let mut look = LookAround::default();
        let left = DrivingInput {
            look_side: 1,
            ..DrivingInput::default()
        };
        let front = look.apply(chase, anchor, left, 1. / 60.);
        assert!(front.eye.x > anchor.x);

        let rear_left = DrivingInput {
            look_back: true,
            ..left
        };
        let flipped = look.apply(chase, anchor, rear_left, 0.);
        assert!(
            (flipped.eye - anchor - (front.eye - anchor) * Vec3::new(1., 1., -1.)).length() < 1e-5
        );
        let rear = look.apply(chase, anchor, rear_left, 0.5);
        assert!(rear.eye.x > anchor.x && rear.eye.z < anchor.z);
        assert!((rear.eye.distance(rear.target) - chase.eye.distance(chase.target)).abs() < 1e-5);
        assert!((rear.up.dot(Vec3::Y) - chase.up.dot(Vec3::Y)).abs() < 1e-6);
        assert_eq!(rear.fov_turn_units, chase.fov_turn_units);

        let centered = DrivingInput {
            look_back: true,
            ..DrivingInput::default()
        };
        let releasing = look.apply(chase, anchor, centered, 1. / 60.);
        assert!(releasing.eye.x > anchor.x && releasing.eye.x < rear.eye.x);
        let centered_rear = look.apply(chase, anchor, centered, 1.5);
        assert!((centered_rear.eye - (anchor + Vec3::new(0., 2., -5.))).length() < 1e-5);
        let rear_right = DrivingInput {
            look_side: -1,
            ..centered
        };
        let right = look.apply(chase, anchor, rear_right, 0.3);
        assert!(right.eye.x < anchor.x && right.eye.z < anchor.z);
        let front_right = look.apply(
            chase,
            anchor,
            DrivingInput {
                look_back: false,
                ..rear_right
            },
            0.,
        );
        assert!(
            (front_right.eye - anchor - (right.eye - anchor) * Vec3::new(1., 1., -1.)).length()
                < 1e-5
        );
    }

    #[test]
    fn lateral_camera_response_is_independent_of_update_partition() {
        let pose = ChaseOutput {
            eye: Vec3::new(0., 2., 5.),
            target: Vec3::NEG_Z,
            up: Vec3::Y,
            fov_turn_units: 14196,
        };
        let input = DrivingInput {
            look_side: -1,
            look_back: true,
            ..DrivingInput::default()
        };
        let sample = |rate| {
            let mut look = LookAround::default();
            for _ in 1..rate / 4 {
                look.apply(pose, Vec3::ZERO, input, 1. / rate as f32);
            }
            look.apply(pose, Vec3::ZERO, input, 1. / rate as f32)
        };
        assert!(sample(60).eye.distance(sample(144).eye) < 1e-5);
    }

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
