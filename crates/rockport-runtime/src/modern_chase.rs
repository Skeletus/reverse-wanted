//! Presentation-only chase rig. The moving origin is always the current car,
//! so spring lag cannot turn into unbounded world-space separation.
use crate::native_chase::ChaseOutput;
use glam::{Quat, Vec3};
use nfsmw_vehicle::{forward, right, State};

#[derive(Default)]
struct Spring {
    value: f32,
    rate: f32,
}

impl Spring {
    // Exact critically damped step for a constant target over this sample.
    fn follow(&mut self, target: f32, omega: f32, dt: f32) -> f32 {
        if dt == 0. {
            self.value = target;
            self.rate = 0.;
        } else {
            let error = self.value - target;
            let c = self.rate + omega * error;
            let decay = (-omega * dt).exp();
            self.value = target + (error + c * dt) * decay;
            self.rate = (self.rate - omega * c * dt) * decay;
        }
        self.value
    }
}

fn ease(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn wrapped(angle: f32) -> f32 {
    angle.sin().atan2(angle.cos())
}

struct Framing {
    fov: f32,
    distance: f32,
    height: f32,
    down: f32,
}

impl Framing {
    fn chase(speed: f32, load: f32, boost: f32) -> Self {
        // The launch stretches quickly. The second, longer sweep keeps opening
        // the lens from about 90 to 275 km/h, even as acceleration falls away.
        let travel = 1. - (-speed / 22.).exp();
        let fast = ease((speed - 24.) / 52.);
        let pull = load.max(0.);
        let brake = (-load).max(0.);
        let fov = 38.5 + 7.6 * travel + 7.4 * fast + (5.4 - 2.2 * fast) * pull
            - (4.4 * travel - 1.8 * fast) * brake
            + 5.5 * boost;

        // Compose around a point near the tail lamps in the road frame. Span
        // is the vertical field in metres at that point, screen_y a fraction
        // from the top. Opening the lens alone would shrink the car twice,
        // first on the launch and again as the scenery speeds up.
        let span = 2.72 + 1.22 * travel - 0.40 * fast + (1.23 - 0.78 * fast) * pull
            - (0.66 * travel - 0.38 * fast) * brake
            + 0.65 * boost;
        let screen_y = 0.704 - 0.020 * travel - 0.012 * pull - 0.078 * brake - 0.014 * boost;
        let down = (6.4 - 0.9 * pull + 5.4 * brake - 0.8 * boost).to_radians();
        // Invert the perspective projection, then rotate the offset from
        // view space back into the road frame. The horizon can move under
        // braking without pitching the rear bumper off the bottom edge.
        let depth = span / (2. * (0.5 * fov.to_radians()).tan());
        let drop = (screen_y - 0.5) * span;
        let (sin, cos) = down.sin_cos();
        Self {
            fov,
            distance: 2.05 + depth * cos - drop * sin,
            height: 0.70 + depth * sin + drop * cos,
            down,
        }
    }
}

// One small pair of fixed-tick samples. Keep wheel spin, body translation and
// chase orientation on the same timeline, including frames without a new tick.
#[derive(Clone, Copy)]
pub(crate) struct Sample {
    pub car: State,
    pub translation: Vec3,
    pub suspension: [f32; 4],
    pub pose: ChaseOutput,
    pub fov: f32,
}

impl Sample {
    fn between(self, next: Self, t: f32) -> Self {
        if t >= 1. {
            return next;
        }
        if t <= 0. {
            return self;
        }
        let mut result = next;
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let angle = |a: f32, b: f32| a + wrapped(b - a) * t;
        let a = self.car;
        let b = next.car;
        result.car.position = a.position.lerp(b.position, t);
        result.car.velocity = a.velocity.lerp(b.velocity, t);
        result.car.yaw = angle(a.yaw, b.yaw);
        result.car.pitch = angle(a.pitch, b.pitch);
        result.car.roll = angle(a.roll, b.roll);
        result.car.wheel_rotations =
            std::array::from_fn(|i| angle(a.wheel_rotations[i], b.wheel_rotations[i]));
        result.car.front_steering =
            std::array::from_fn(|i| mix(a.front_steering[i], b.front_steering[i]));
        result.translation = self.translation.lerp(next.translation, t);
        result.suspension = std::array::from_fn(|i| mix(self.suspension[i], next.suspension[i]));
        result.pose.eye = self.pose.eye.lerp(next.pose.eye, t);
        result.pose.target = self.pose.target.lerp(next.pose.target, t);
        result.pose.up = self.pose.up.lerp(next.pose.up, t).normalize_or_zero();
        result.fov = mix(self.fov, next.fov);
        result
    }
}

#[derive(Default)]
pub(crate) struct ModernChase {
    pub stabilize: bool,
    last_speed: f32,
    last_course: f32,
    speed: Spring,
    load: Spring,
    last_nitrous: Option<f32>,
    boost: Spring,
    heading: Spring,
    grade: Spring,
    turn_load: Spring,
    lateral: Spring,
    bank: Spring,
    lift: Spring,
    obstruction: f32,
    vertical_fov: f32,
    previous: Option<Sample>,
    current: Option<Sample>,
    pub displayed: Option<Sample>,
}

impl ModernChase {
    pub fn record(
        &mut self,
        car: State,
        translation: Vec3,
        suspension: [f32; 4],
        nitrous: Option<f32>,
        dt: f32,
    ) {
        // Do not spring through a respawn or interpolate from a previous car.
        let reset = self
            .current
            .is_none_or(|s| s.car.position.distance(car.position) > 300. * dt);
        let dt = if reset { 0. } else { dt };
        if dt == 0. {
            self.obstruction = 0.;
        }
        // Only react to fuel actually spent. Holding the button with an
        // empty bottle or below the engine cutoff should leave the lens alone.
        let burning = dt > 0. && self.last_nitrous.zip(nitrous).is_some_and(|(a, b)| b < a);
        self.last_nitrous = nitrous;
        if burning {
            self.boost.follow(1., 15., dt);
        } else {
            self.boost.follow(0., 7., dt);
        }
        let pose = self.update(&car, dt);
        let sample = Sample {
            car,
            translation,
            suspension,
            pose,
            fov: self.vertical_fov,
        };
        self.previous = if dt == 0. { Some(sample) } else { self.current };
        self.current = Some(sample);
    }

    pub fn sample(&mut self, fraction: f32) -> Sample {
        let last = self.previous.expect("camera initialized at selection");
        let sample = last.between(self.current.unwrap(), fraction);
        self.displayed = Some(sample);
        sample
    }

    // Retract immediately for safety, then ease back out when the view clears.
    pub fn shorten(&mut self, blocked: f32, dt: f32, reset: bool) -> f32 {
        self.obstruction = if reset {
            blocked
        } else {
            blocked.max(self.obstruction * (-12. * dt).exp())
        };
        self.obstruction
    }

    fn update(&mut self, car: &State, dt: f32) -> ChaseOutput {
        let horizontal = car.velocity.with_y(0.);
        let speed = horizontal.length();
        let along = horizontal.dot(forward(car.yaw));
        let side = horizontal.dot(right(car.yaw));
        let path_weight = ease(along / 9.);
        let slip = (-side).atan2(along.max(0.1)).clamp(-0.85, 0.85) * path_weight;
        let course = car.yaw + slip;
        // Differentiate speed and travel direction at the physics cadence.
        // A crest or a small yaw correction shouldn't act like pedal input.
        let (accel, turn_rate) = if dt > 0. {
            (
                (speed - self.last_speed) / dt,
                wrapped(course - self.last_course) / dt,
            )
        } else {
            (0., 0.)
        };
        self.last_speed = speed;
        self.last_course = course;

        let pace = self.speed.follow(speed, 4.5, dt);
        let demand = if along < 0. {
            0.
        } else if accel >= 0. {
            accel / 8.
        } else {
            accel / 15.
        };
        let load = self.load.follow(
            demand.clamp(-1., 1.),
            if demand < -0.3 { 4.6 } else { 3.6 },
            dt,
        );
        let Framing {
            fov,
            distance,
            height,
            down,
        } = if self.stabilize {
            Framing::chase(pace, 0., 0.)
        } else {
            Framing::chase(pace, load, self.boost.value)
        };
        self.vertical_fov = fov;

        // Follow the path through small corrections. Bias toward the nose as
        // slip grows to leave the outside of the turn in view during a drift.
        let desired = car.yaw + slip * (0.97 - 0.33 * ease(slip.abs() / 0.55));
        self.heading.value = desired + wrapped(self.heading.value - desired);
        let yaw = self.heading.follow(desired, 12. + 4. * path_weight, dt);
        // Look a fraction of a second down the bend. Use the filtered rate
        // and cap the lead so the view can still trail a fast rotation.
        let yaw = yaw + 0.12 * self.heading.rate.clamp(-0.18, 0.18) * path_weight;
        // Filter the course derivative before applying the dead zone. Single
        // contact impulses and small corrections should not rock the horizon.
        let turn =
            self.turn_load
                .follow((turn_rate * speed.min(30.) / 12.).clamp(-1., 1.), 26., dt);
        let corner = turn * ease((turn.abs() - 0.18) / 0.48);
        let lateral = self.lateral.follow(-0.38 * corner + 0.52 * slip, 7., dt);
        let bank = self
            .bank
            .follow(if self.stabilize { 0. } else { -0.038 * corner }, 6., dt);

        // Use the slope of the path at speed. Suppress suspension pitch,
        // but keep a small, bounded amount of independent vertical travel.
        let slope = car.velocity.y.atan2(speed.max(1.));
        let grade = self.grade.follow(
            (car.pitch + (slope - car.pitch) * path_weight).clamp(-0.4, 0.4),
            9.,
            dt,
        );
        let heave = self.lift.follow(car.position.y, 23., dt) - car.position.y;
        let response = if self.stabilize { 0. } else { 0.45 };
        let lift = height + response * (heave + self.lift.rate * (2. / 23.)).clamp(-0.24, 0.24);
        let basis = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(grade);
        let eye = car.position + basis * Vec3::new(lateral, lift, distance);
        let view = basis * Quat::from_rotation_x(-down) * Quat::from_rotation_z(bank);
        ChaseOutput {
            eye,
            target: eye + view * Vec3::NEG_Z * (distance + 2.),
            up: view * Vec3::Y,
            // Only used as a lens hint for native cinematic shots.
            fov_turn_units: (self.vertical_fov / (1.15 * 9. / 16.) * (65536. / 360.)).round()
                as u16,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nfsmw_render::Driver;
    use nfsmw_vehicle::{CollisionWorld, Triangle, Vehicle};

    fn car() -> State {
        let road = CollisionWorld::new(vec![Triangle::new(
            Vec3::new(-50., 0., 50.),
            Vec3::new(50., 0., 50.),
            Vec3::new(0., 0., -50.),
        )])
        .unwrap();
        Vehicle::spawn(&road, Vec3::ZERO, 0.).unwrap().state
    }

    // Project a point on the test car at the same 640 x 360 resolution as
    // the replay tracker. Increasing the FOV changes apparent size even if
    // the camera moves closer to the bumper.
    fn project(view: ChaseOutput, fov: f32, point: Vec3) -> (f32, f32) {
        let forward = (view.target - view.eye).normalize();
        let delta = point - view.eye;
        let pixels = 180. / ((0.5 * fov.to_radians()).tan() * forward.dot(delta));
        (
            320. + delta.dot(forward.cross(view.up)) * pixels,
            180. - delta.dot(view.up) * pixels,
        )
    }

    fn lamp_span(view: ChaseOutput, fov: f32) -> f32 {
        let lamp = Vec3::new(0.6, 0.7, 2.05);
        project(view, fov, lamp).0 - project(view, fov, lamp.with_x(-lamp.x)).0
    }

    #[test]
    fn launch_brake_and_return_are_consistent_across_frame_rates() {
        let run = |fps: i32| {
            let mut rig = ModernChase::default();
            let mut s = car();
            let dt = 1. / fps as f32;
            let rest = rig.update(&s, 0.);
            let mut view = rest;
            let mut samples = Vec::new();
            for (seconds, acceleration) in [(10, 7.), (3, 0.), (2, -35.), (3, 0.)] {
                for _ in 0..seconds * fps {
                    s.velocity.z = (s.velocity.z - acceleration * dt).min(0.);
                    let last = rig.vertical_fov;
                    view = rig.update(&s, dt);
                    assert!((last - rig.vertical_fov).abs() < 30. * dt);
                    if acceleration == 0. && s.velocity.z < -65. {
                        assert!(view.eye.x.abs() < 0.01);
                    }
                }
                samples.push((
                    rig.vertical_fov,
                    view.eye.z,
                    lamp_span(view, rig.vertical_fov),
                ));
            }
            let [launch, cruise, brake, idle] = samples[..] else {
                unreachable!()
            };
            assert!(launch.0 > cruise.0 && cruise.0 > brake.0);
            assert!(launch.1 > cruise.1);
            assert!(launch.2 < cruise.2 && cruise.2 < brake.2);
            assert!((rest.eye.z - idle.1).abs() < 0.01);
            assert!((idle.0 - 38.5).abs() < 0.01);
            samples
        };
        for (a, b) in run(30).iter().zip(run(120)) {
            assert!((a.0 - b.0).abs() < 0.15 && (a.1 - b.1).abs() < 0.03);
            assert!((a.2 - b.2).abs() < 1.);
        }
    }

    #[test]
    fn high_speed_opens_the_view_without_losing_the_car() {
        let mut rig = ModernChase::default();
        let mut s = car();
        let mut at_100 = None;
        for kmh in [0., 100., 180., 270., 380.] {
            s.velocity = -Vec3::Z * (kmh / 3.6);
            let view = rig.update(&s, 0.);
            let fov = rig.vertical_fov;
            let span = lamp_span(view, fov);
            let (_, bumper) = project(view, fov, Vec3::new(0., 0.08, 2.35));
            assert!(bumper < 350., "{kmh} km/h: bumper at {bumper}");
            if kmh == 100. {
                at_100 = Some((fov, span));
            } else if kmh >= 270. {
                let (base_fov, base_span) = at_100.unwrap();
                assert!(fov >= base_fov + 8. && fov < 55.);
                assert!(span >= base_span && (114. ..126.).contains(&span));
                let (_, y) = project(view, fov, Vec3::new(0., 0.7, 2.05));
                assert!((240. ..252.).contains(&y));
            }
        }
    }

    #[test]
    fn nitrous_requires_consumption_and_recovers_on_release_reset_and_stabilization() {
        let mut rig = ModernChase::default();
        let mut s = car();
        s.velocity = -Vec3::Z * 72.;
        let mut tick = |fuel, dt, stabilized| {
            rig.stabilize = stabilized;
            rig.record(s, s.position, [0.; 4], fuel, dt);
            let sample = rig.sample(1.);
            (sample.fov, lamp_span(sample.pose, sample.fov))
        };
        let dt = nfsmw_vehicle::FIXED_DT;
        let base = tick(None, 0., false);
        assert_eq!(tick(Some(1.), dt, false), base);
        let mut boosted = base;
        for i in 1..=48 {
            boosted = tick(Some(1. - i as f32 / 48.), dt, false);
        }
        assert!(boosted.0 > base.0 + 5. && boosted.1 < base.1 - 12.);
        assert_eq!(tick(Some(0.), dt, true), base);
        let release = tick(Some(0.), dt, false);
        assert!(release.0 < boosted.0 && release.0 > base.0 + 4.);
        let mut refilled = release;
        for i in 1..=180 {
            refilled = tick(Some(i as f32 / 180.), dt, false);
        }
        assert!((refilled.0 - base.0).abs() < 0.01);
        assert!(tick(Some(0.9), dt, false).0 > base.0);
        assert_eq!(tick(Some(0.2), 0., false), base);
    }

    #[test]
    fn smooth_at_144_hz_even_when_no_physics_step_is_due() {
        let mut rig = ModernChase::default();
        let mut s = car();
        s.velocity = -Vec3::Z * 75.;
        let tick = nfsmw_vehicle::FIXED_DT;
        rig.record(s, s.position, [0.; 4], None, 0.);
        let mut last = None;
        let mut ticks = 0;
        for frame in 2..=144 {
            let time = frame as f32 * 120. / 144.;
            while ticks < time.floor() as u32 {
                ticks += 1;
                s.position += s.velocity * tick;
                rig.record(s, s.position, [0.; 4], None, tick);
            }
            let sample = rig.sample(time.fract());
            assert_eq!(sample.car.position, sample.translation);
            let boom = sample.pose.eye - sample.car.position;
            assert!(boom.x.abs() < 0.0001);
            if let Some(previous) = last {
                let travel: Vec3 = sample.pose.eye - previous;
                assert!((travel - s.velocity / 144.).length() < 0.0001);
            }
            last = Some(sample.pose.eye);
        }
    }

    #[test]
    fn minor_chassis_corrections_and_suspension_do_not_steer_the_view() {
        let mut rig = ModernChase::default();
        let mut s = car();
        s.velocity = -Vec3::Z * 75.;
        let rest = rig.update(&s, 0.);
        for i in 1..=360 {
            let phase = i as f32 * std::f32::consts::TAU / 60.;
            s.yaw = 1_f32.to_radians() * phase.sin();
            s.pitch = 0.03 * (phase * 3.).cos();
            s.roll = 0.08 * phase.sin();
            let pose = rig.update(&s, nfsmw_vehicle::FIXED_DT);
            let dir = (pose.target - pose.eye).normalize();
            assert!(dir.x.abs() < 0.1_f32.to_radians());
            assert!((pose.eye.y - rest.eye.y).abs() < 0.001);
            assert!(pose.eye.x.abs() < 0.02);
            assert!(pose.up.x.abs() < 0.001);
        }
    }

    #[test]
    fn interpolated_wheels_cross_zero_and_respawn_drops_history() {
        let mut rig = ModernChase::default();
        let mut s = car();
        s.wheel_rotations = [std::f32::consts::TAU - 0.1; 4];
        rig.record(s, s.position, [0.; 4], None, 0.);
        s.wheel_rotations = [0.1; 4];
        rig.record(s, s.position, [0.04; 4], None, nfsmw_vehicle::FIXED_DT);
        let mid = rig.sample(0.5);
        assert!(wrapped(mid.car.wheel_rotations[0]).abs() < 0.001);
        assert_eq!(mid.suspension, [0.02; 4]);
        rig.shorten(2., 0., true);
        s.position += Vec3::X * 200.;
        rig.record(s, s.position, [0.; 4], None, nfsmw_vehicle::FIXED_DT);
        assert_eq!(rig.sample(0.2).car.position, s.position);
        assert_eq!(rig.shorten(0., 0.01, false), 0.);
    }

    #[test]
    fn obstacle_release_is_gradual_but_reset_clears_it() {
        let mut rig = ModernChase::default();
        assert_eq!(rig.shorten(3., 1. / 60., false), 3.);
        let release = rig.shorten(0., 1. / 60., false);
        assert!(release > 2. && release < 3.);
        assert_eq!(rig.shorten(0., 0., true), 0.);
    }

    #[test]
    fn drift_follows_velocity_and_wraps_heading_without_a_spin() {
        let mut s = car();
        let mut rig = ModernChase::default();
        s.velocity = Vec3::new(12., 0., -25.);
        let slide = rig.update(&s, 0.);
        assert!(slide.eye.x < -1.);
        s.velocity = Vec3::Z * 25.;
        s.yaw = std::f32::consts::PI - 0.002;
        let before = rig.update(&s, 0.);
        s.yaw = -std::f32::consts::PI + 0.002;
        let after = rig.update(&s, 1. / 30.);
        assert!(after.eye.distance(before.eye) < 0.05);
        s.yaw = 0.;
        let reverse = rig.update(&s, 0.);
        assert!(reverse.eye.z > 6. && reverse.eye.x.abs() < 0.001);
    }

    #[test]
    #[ignore = "requires original installed assets"]
    fn modern_chase_preserves_the_vehicle_and_selected_classic_profile() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let (_, mut drive, _) = crate::drive::load(&root).unwrap();
        drive.select_chase_camera(&root, false).unwrap();
        drive.set_recording_projection(true);
        let far = drive.frame();
        drive.toggle_chase_camera();
        let mut drive = drive.into_prepared().unwrap().activate();
        assert!(drive.modern_chase());
        assert!(drive.frame().camera_native_fov_turns.is_none());
        assert!(!drive.frame().camera_recording_fov);
        let replay = |d: &mut crate::drive::Drive| {
            for _ in 0..240 {
                d.step(
                    nfsmw_render::DrivingInput {
                        throttle: 1.,
                        ..Default::default()
                    },
                    nfsmw_vehicle::FIXED_DT,
                );
            }
            format!("{:?}", d.vehicle.state)
        };
        let modern = replay(&mut drive);
        drive.reset();
        assert!(drive.modern_chase());
        drive.toggle_chase_camera();
        assert_eq!(drive.frame().camera_eye, far.camera_eye);
        assert_eq!(
            drive.frame().camera_native_fov_turns,
            far.camera_native_fov_turns
        );
        assert!(drive.frame().camera_recording_fov);
        assert_eq!(modern, replay(&mut drive));
    }
}
