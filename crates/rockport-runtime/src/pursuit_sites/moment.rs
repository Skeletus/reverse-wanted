//! World Moment playback uses the presentation clock. Vehicle, props,
//! pursuit timers and damage all stay on the same 120 Hz simulation clock.
use crate::breaker_camera::{Pose, Track};
use glam::{Mat3, Quat, Vec3};
use nfsmw_render::DrivingFrame;

pub(super) struct Moment {
    track: Track,
    origin: Vec3,
    heading: f32,
    time: f32,
    budget: f32,
}

// Shot lengths are authored. The transition and physical time ramp are
// local presentation choices, independent of the lens and camera tangents.
const RETURN: f32 = 0.52;
const SLOW_RATE: f32 = 0.42;
fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn orientation(forward: Vec3, up: Vec3) -> Quat {
    let right = forward.cross(up).normalize_or_zero();
    if right.length_squared() < 0.99 {
        return Quat::IDENTITY;
    }
    Quat::from_mat3(&Mat3::from_cols(right, right.cross(forward), -forward)).normalize()
}

impl Moment {
    pub fn new(track: Track, origin: Vec3, heading: f32, at: f32) -> Self {
        Self {
            track,
            origin,
            heading,
            time: -at,
            budget: 0.,
        }
    }

    pub fn advance(&mut self, dt: f32) -> bool {
        let t = self.time + 0.5 * dt;
        self.time += dt;
        let slow = ease(t / 0.15) * ease((self.track.duration + 0.18 - t) / 0.58);
        self.budget += dt * (1. - (1. - SLOW_RATE) * slow);
        if self.budget < dt {
            return false;
        }
        self.budget -= dt;
        true
    }

    pub fn finished(&self) -> bool {
        self.time >= self.track.duration + RETURN
    }

    pub fn weight(&self) -> f32 {
        if self.time < 0. {
            0.
        } else {
            1. - ease((self.time - self.track.duration) / RETURN)
        }
    }

    pub fn blend(&self, chase: Pose) -> Option<Pose> {
        let weight = self.weight();
        if weight <= 0. {
            return None;
        }
        let Pose {
            eye,
            target,
            up,
            fov_turn_units,
        } = self.track.sample(self.time, self.origin, self.heading);
        if !eye.is_finite() || !target.is_finite() || eye.distance_squared(target) < 1e-6 {
            return None;
        }
        let chase_eye = chase.eye;
        let chase_dir = chase.target - chase_eye;
        let shot_dir = target - eye;
        // Blend orientation separately from position so a camera behind
        // the car never interpolates its view direction through zero.
        let rotation = orientation(chase_dir.normalize_or_zero(), chase.up)
            .slerp(orientation(shot_dir.normalize(), up), weight)
            .normalize();
        // Lift the boom above the debris. Reacquire the moving car before
        // the camera descends, especially on long overhead shots. Retain
        // the quaternion path if the eye is too close to the focus point.
        let lift = (eye.distance(chase_eye) * 0.105).min(2.5);
        let pos = chase_eye.lerp(eye, weight) + Vec3::Y * lift * 4. * weight * (1. - weight);
        let aim = chase.target.lerp(target, ease((weight - 0.36) / 0.64)) - pos;
        let alignment = rotation * Vec3::NEG_Z;
        let dir = aim.try_normalize().unwrap_or(alignment);
        let turn = Quat::from_rotation_arc(alignment, dir);
        let correction = ease((aim.length() - 0.5) / 2.) * ease((alignment.dot(dir) + 1.) / 0.4);
        let rotation = (Quat::IDENTITY.slerp(turn, correction) * rotation).normalize();
        let focus = chase_dir.length() * (1. - weight) + shot_dir.length() * weight;
        let turns = (chase.fov_turn_units as f32 * (1. - weight) + fov_turn_units as f32 * weight)
            .round() as u16;
        Some(Pose {
            eye: pos,
            target: pos + rotation * Vec3::NEG_Z * focus,
            up: rotation * Vec3::Y,
            fov_turn_units: turns,
        })
    }

    pub fn apply(&self, frame: &mut DrivingFrame) {
        let Some(view) = self.blend(Pose {
            eye: frame.camera_eye.into(),
            target: frame.camera_target.into(),
            up: frame.camera_up.into(),
            // A perspective chase has no native angle. Blend in vertical
            // degrees below instead of switching projections mid-shot.
            fov_turn_units: frame.camera_native_fov_turns.unwrap_or_default(),
        }) else {
            return;
        };
        frame.camera_motion = None;
        let turns = view.fov_turn_units;
        frame.camera_eye = view.eye.to_array();
        frame.camera_target = view.target.to_array();
        frame.camera_up = view.up.to_array();
        if frame.camera_native_fov_turns.is_none() {
            frame.camera_vertical_fov_degrees = frame.camera_vertical_fov_degrees * (1. - self.weight())
                + nfsmw_render::chase_projection::vertical_fov_degrees(turns, 1280. / 720.);
            return;
        }
        frame.camera_native_fov_turns = Some(turns);
        frame.camera_vertical_fov_degrees = if frame.camera_recording_fov {
            nfsmw_render::chase_projection::recording_vertical_fov_degrees(turns, 1280. / 720.)
        } else {
            nfsmw_render::chase_projection::vertical_fov_degrees(turns, 1280. / 720.)
        };
    }
}
