//! Dynamic pacing for an observed high-speed getaway. Speeds are in m/s.
use crate::npc_motion::{BrakingProfile, RouteFollower, RouteTarget};
use crate::police_coordination::Role;
use glam::Vec3;
use nfsmw_vehicle::{forward, State};

const MAX_SPEED: f32 = 370. / 3.6;

pub(super) struct Pace {
    pub ceiling: f32,
    ahead_limit: f32,
    acceleration: f32,
}

impl Pace {
    pub const NORMAL: Self = Self {
        ceiling: 0.,
        ahead_limit: f32::INFINITY,
        acceleration: 0.,
    };

    pub fn chase(car: State, target: State, role: Role, heat: u8) -> Self {
        if !matches!(role, Role::Trail | Role::Left | Role::Right)
            || target.speed <= 110. / 3.6
            || target.angular_velocity.y.abs() > 0.45
            || car.angular_velocity.y.abs() > 0.5
        {
            return Self::NORMAL;
        }
        let motion = target.velocity.with_y(0.);
        let speed = motion.length();
        let axis = motion.normalize_or_zero();
        let delta = target.position - car.position;
        let gap = delta.dot(axis);
        // A parallel road, crossing or oncoming unit isn't a trailing car.
        if axis.dot(forward(car.yaw)) < 0.9
            || axis.dot(forward(target.yaw)) < 0.9
            || delta.dot(axis.cross(Vec3::Y)).abs() > (gap * 0.17).clamp(12., 32.)
            || delta.y.abs() > 3. + 0.12 * gap.abs()
        {
            return Self::NORMAL;
        }
        if gap < -6. && role == Role::Trail {
            return Self {
                ahead_limit: speed - ((-gap - 6.) * 0.3).min(12.),
                ..Self::NORMAL
            };
        }
        if gap <= 8. {
            return Self::NORMAL;
        }

        // Look 0.75 seconds ahead so that a fast pass triggers a burst
        // before the next radio sample. Keep the fade tied to actual distance.
        let deficit = (speed - car.velocity.dot(axis)).max(0.);
        let pressure = ((gap - 8. + deficit * 0.75) / 48.).clamp(0., 1.);
        let proximity = ((gap - 8.) / 20.).min(1.);
        let proximity = proximity * proximity * (3. - 2. * proximity);
        let fast = ((speed - 110. / 3.6) / (55. / 3.6)).clamp(0., 1.);
        let level = f32::from(heat.clamp(1, 5) - 1);
        // Regaining sight in the distance must not immediately leave the
        // patrol cruising at the same speed as the escaping player.
        let far = ((gap - 85.) / 65.).clamp(0., 1.);
        let margin = (24. + level * 2. + 12. * far) * pressure;
        let intensity = pressure * proximity * fast;
        Self {
            ceiling: (speed + margin).min(MAX_SPEED),
            acceleration: (22. + level * 1.25 + 2. * far) * intensity,
            ..Self::NORMAL
        }
    }

    // Only the cruiser selected for contact can keep closing all the way
    // to the bumper. Heat and gap never fade out a committed run.
    pub const RAM: Self = Self {
        ceiling: 405. / 3.6,
        acceleration: 30.,
        ..Self::NORMAL
    };

    /// Search the remembered road, even if the next stretch is around a
    /// bend. The order supplies the speed of the moving estimate plus the
    /// distance allowance. Road geometry and obstacles still limit thrust.
    pub fn search(car: State, estimate: State, pace: f32, heat: u8) -> Self {
        let delta = (estimate.position - car.position).with_y(0.);
        let gap = delta.length();
        if gap <= 8.
            || estimate.speed < 15.
            || delta.dot(forward(car.yaw)) <= 0.
            || car.angular_velocity.y.abs() > 0.5
        {
            return Self::NORMAL;
        }
        let deficit = (estimate.speed - car.speed).max(0.);
        let urgency = ((gap - 8. + 0.75 * deficit) / 40.).clamp(0., 1.);
        let proximity = ((gap - 8.) / 18.).min(1.);
        let level = f32::from(heat.clamp(1, 5) - 1);
        Self {
            ceiling: pace,
            acceleration: (24. + 1.5 * level) * urgency * proximity,
            ..Self::NORMAL
        }
    }

    // A boosted car can cover the ordinary steering preview in less than
    // a second. Read the upcoming bends and changes of grade on its route.
    pub fn approach_limit(&self, road: Option<(&RouteFollower, RouteTarget)>, speed: f32) -> f32 {
        if self.ceiling == 0. {
            return self.ahead_limit;
        }
        let Some((route, aim)) = road else {
            return f32::INFINITY;
        };
        let lookahead = (speed * 2.6).clamp(80., 240.);
        route.braking_preview(
            aim.remaining,
            lookahead,
            BrakingProfile {
                spacing: 26.,
                grip: 1.15,
                vertical_g: 3.5,
                ceiling: MAX_SPEED.max(self.ceiling),
                deceleration: 11.,
            },
        )
    }

    // The final command includes cornering, traffic, formation and brake
    // limits. Withdraw thrust before reaching it or steering hard.
    pub fn thrust(&self, headroom: f32, steering_error: f32) -> f32 {
        self.acceleration
            * (headroom / 5.).clamp(0., 1.)
            * ((0.28 - steering_error.abs()) / 0.16).clamp(0., 1.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(kmh: f32, ahead: f32) -> State {
        State {
            position: Vec3::NEG_Z * ahead,
            speed: kmh / 3.6,
            velocity: Vec3::NEG_Z * (kmh / 3.6),
            ..crate::police_prediction::tests::car()
        }
    }

    #[test]
    fn scales_with_escape_speed_gap_and_heat_then_fades() {
        let plan = |kmh, gap, heat| Pace::chase(at(kmh, 0.), at(212., gap), Role::Trail, heat);
        let escaping = plan(135., 30., 4);
        let far = plan(135., 80., 4);
        assert!(far.ceiling * 3.6 > 285.);
        assert!(far.acceleration > escaping.acceleration);
        assert!(escaping.acceleration > plan(212., 30., 4).acceleration);
        assert!(escaping.acceleration > plan(135., 30., 1).acceleration);
        assert!(plan(135., 12., 4).acceleration < 2.);
        assert_eq!(plan(135., 8., 4).acceleration, 0.);
        assert_eq!(far.thrust(0., 0.), 0.);
        assert_eq!(far.thrust(20., 0.4), 0.);
        assert!(far.thrust(2., 0.) < far.thrust(15., 0.));
        assert!(Pace::chase(at(290., 0.), at(355., 80.), Role::Trail, 5).ceiling <= 370. / 3.6);
    }

    #[test]
    fn search_closes_harder_and_releases_near_the_estimate() {
        let cop = at(180., 0.);
        let estimate = at(250., 140.);
        let request = 370. / 3.6;
        let chase = Pace::chase(cop, estimate, Role::Trail, 4);
        let sprint = Pace::search(cop, estimate, request, 4);
        assert!(sprint.thrust(30., 0.) > chase.thrust(30., 0.));
        assert_eq!(sprint.thrust(-1., 0.), 0.);
        assert_eq!(sprint.thrust(20., 0.4), 0.);
        for estimate in [at(250., 6.), at(250., -60.), at(0., 100.)] {
            assert_eq!(Pace::search(cop, estimate, request, 4).thrust(30., 0.), 0.);
        }
    }

    #[test]
    fn anticipates_a_bend_beyond_the_current_steering_point() {
        let graph = crate::police_prediction::tests::junction();
        let pace = Pace::chase(at(288., 0.), at(300., 75.), Role::Trail, 4);
        let limit = |exit| {
            let path = rockport_world::navigation::Route {
                lanes: vec![0, exit],
                cost: 0.,
            };
            let mut route = RouteFollower::new(&graph, &path).unwrap();
            let aim = route.target(Vec3::Z * 120., 80., 2.5);
            assert_eq!(aim.curvature, 0.);
            pace.approach_limit(Some((&route, aim)), 80.)
        };
        assert!(limit(2) > 100.);
        assert!(limit(3) < 60.);
        assert_eq!(pace.thrust(limit(3) - 80., 0.), 0.);
    }

    #[test]
    fn leading_pursuer_slows_without_disturbing_an_intercept() {
        let plan = |role, lead| Pace::chase(at(255., lead), at(212., 0.), role, 4);
        let ahead = plan(Role::Trail, 30.);
        assert!(ahead.ahead_limit < 212. / 3.6);
        assert_eq!(ahead.approach_limit(None, 68.), ahead.ahead_limit);
        assert_eq!(ahead.acceleration, 0.);
        assert!(plan(Role::Trail, 5.).ahead_limit.is_infinite());
        for role in [
            Role::Lead,
            Role::Cutoff,
            Role::Block,
            Role::Search,
            Role::Recover,
            Role::Contact,
        ] {
            assert!(plan(role, 30.).ahead_limit.is_infinite());
            assert_eq!(plan(role, -60.).acceleration, 0.);
        }
    }

    #[test]
    fn only_fast_aligned_traffic_on_the_same_road() {
        let target = at(212., 70.);
        let car = at(140., 0.);
        for other in [
            at(110., 70.),
            State {
                position: target.position + Vec3::X * 19.,
                ..target
            },
            State {
                position: target.position + Vec3::Y * 20.,
                ..target
            },
            State {
                angular_velocity: Vec3::Y,
                ..target
            },
            State {
                velocity: -target.velocity,
                ..target
            },
        ] {
            assert_eq!(Pace::chase(car, other, Role::Trail, 4).acceleration, 0.);
        }
    }
}
