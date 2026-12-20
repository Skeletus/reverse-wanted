//! Short, committed maneuvers for a head-on encounter. All distances are
//! metres. The native chassis still supplies the actual turn and braking.
use super::{bumper_clearance, TrafficBody};
use crate::pursuit_grounds::Unit;
use glam::Vec3;
use nfsmw_vehicle::{forward, CollisionWorld, State};

pub(super) enum Decision {
    Drive {
        steer: f32,
        pace: f32,
        handbrake: bool,
        mode: &'static str,
    },
    Reverse(Vec3),
    Complete,
}

pub(super) struct Turn {
    sign: f32,
    exit: Vec3,
    remaining: f32,
    blocking: bool,
    crossing_speed: f32,
    short_turn: bool,
}

impl Turn {
    pub(super) fn plan(
        state: State,
        target: State,
        unit: Unit,
        lock: f32,
        block: bool,
        world: &CollisionWorld,
        obstacles: &[TrafficBody],
    ) -> Option<Self> {
        let nose = forward(state.yaw);
        let velocity = target.velocity.with_y(0.);
        let speed = velocity.length();
        let exit = velocity.try_normalize()?;
        let delta = target.position - state.position;
        let ahead = -exit.dot(delta);
        let across = exit.cross(delta).y;
        if speed < 1.
            || nose.dot(exit) > -0.58
            || delta.y.abs() > crate::police_coordination::block_height(ahead)
            || across.abs() > 14.
            || !(-100. ..=100.).contains(&ahead)
            || state.speed < -0.8
        {
            return None;
        }
        // Only the designated unit may sweep into the oncoming car's lane.
        // Others turn behind it. Use the actual closing rate, not distance
        // alone, to decide whether a crossing is still possible.
        let eta = ahead / (speed - state.velocity.dot(exit)).max(speed);
        let blocking = block && crate::police_coordination::block_window(across.abs(), eta);
        if !blocking && (eta > 0.32 || (ahead > 0. && !block)) {
            return None;
        }
        if blocking && !super::pursuit_visible(world, state.position, target.position) {
            return None;
        }
        let preferred = if across.abs() < 0.2 {
            1.
        } else {
            -across.signum()
        };
        let radius = (unit.wheelbase / lock.tan()).max(3.2) + 0.5;
        // Prefer a complete arc. After the pass, a clear first 60 degrees
        // also lets us make a three-point turn on a narrow road.
        let mut best = (0, preferred);
        for sign in [preferred, -preferred] {
            let clear = arc_room(world, obstacles, state, unit, radius, sign);
            if clear > best.0 {
                best = (clear, sign);
            }
            if clear == 6 || blocking {
                break;
            }
        }
        let (room, sign) = best;
        if room < 2 || (blocking && room < 6) {
            return None;
        }
        Some(Self {
            sign,
            exit,
            remaining: 4.2,
            blocking,
            crossing_speed: (5.5 + across.abs() / eta.max(0.35)).clamp(6., 11.5),
            short_turn: room < 6,
        })
    }

    pub(super) fn drive(
        &mut self,
        state: State,
        target: State,
        unit: Unit,
        world: &CollisionWorld,
        dt: f32,
        think: bool,
        unsupported: bool,
    ) -> Decision {
        self.remaining -= dt;
        let nose = forward(state.yaw);
        let alignment = nose.dot(self.exit);
        let spin = state.angular_velocity.y * self.sign;
        if self.remaining <= 0. || (alignment > 0.87 && spin < 1.4) {
            return Decision::Complete;
        }
        if think {
            let body = state.position + Vec3::Y * 0.55;
            // On a narrow street the actual arc can run wider than the
            // static estimate. Finish with opposite lock in reverse before
            // touching the wall, using the normal rear clearance checks.
            if (self.short_turn && alignment > -0.55)
                || (unsupported && state.speed < 2.)
                || bumper_clearance(
                    world,
                    body,
                    nose,
                    unit.dimensions[0] * 0.5,
                    unit.dimensions[2] * 0.5,
                    1.5,
                ) < 1.5
            {
                return if alignment < 0.5 {
                    Decision::Reverse(self.exit)
                } else {
                    Decision::Complete
                };
            }
        }
        let relative = state.position - target.position;
        self.blocking &= relative.dot(self.exit) > 0. && alignment < 0.25;
        let mode = if self.blocking {
            "Blocking oncoming target"
        } else {
            "Turning around"
        };
        // A side impact can supply the remaining yaw by itself. Countersteer
        // while the car regains traction instead of feeding the spin.
        if (spin > 1.4 || nose.cross(self.exit).y * self.sign < 0.) && alignment > 0. {
            return Decision::Drive {
                steer: -self.sign,
                pace: 6.,
                handbrake: false,
                mode,
            };
        }
        // Bleed speed before applying full lock. Hold briefly across the
        // escape lane, then continue the same arc if the car slips past.
        let across_lane = self.blocking
            && alignment > -0.45
            && self.exit.cross(relative).y.abs() < unit.dimensions[2] * 0.5;
        let pace = if across_lane {
            0.
        } else if self.blocking && alignment < -0.6 {
            self.crossing_speed
        } else if alignment < -0.6 {
            8.
        } else if alignment < 0.5 {
            2.5
        } else {
            9.
        };
        let steer = self.sign * (13. / state.speed.max(13.)).powi(2);
        // The chassis must already be rotating before a rear-brake tap
        // will tighten the arc. Release at the midpoint to regain traction.
        let handbrake = (-0.6..0.).contains(&alignment) && state.speed > 3.;
        Decision::Drive {
            steer,
            pace,
            handbrake,
            mode,
        }
    }
}

// Sweep an approximate full-lock arc on both bumper corners. Reject a
// divided road, a missing deck, or a vehicle crossing the turning space.
fn arc_room(
    world: &CollisionWorld,
    obstacles: &[TrafficBody],
    state: State,
    unit: Unit,
    radius: f32,
    sign: f32,
) -> usize {
    let nose = forward(state.yaw);
    let inside = Vec3::Y.cross(nose) * sign;
    let width = unit.dimensions[0] * 0.5;
    let length = unit.dimensions[2] * 0.5;
    let mut previous = [-width, width].map(|x| state.position + nose * length + inside * x);
    let lift = Vec3::Y * 0.55;
    for step in 1..=6 {
        let angle = step as f32 * std::f32::consts::PI / 6.;
        let (sin, cos) = angle.sin_cos();
        let center = state.position + radius * (nose * sin + inside * (1. - cos));
        let tangent = nose * cos + inside * sin;
        let side = inside * cos - nose * sin;
        let eta = angle * radius / 7.5;
        if world.ground_height(center, 1.8, 2.5).is_none()
            || obstacles.iter().any(|&car| {
                let delta = car.state.position + car.state.velocity * eta - center;
                delta.y.abs() < 2.5
                    && delta.dot(tangent).abs() < length + car.extent(tangent)
                    && delta.dot(side).abs() < width + car.extent(side) + 0.35
            })
        {
            return step - 1;
        }
        for (last, x) in previous.iter_mut().zip([-width, width]) {
            let corner = center + tangent * length + side * x;
            if world
                .wall_segment_hit(*last + lift, corner + lift)
                .is_some()
                || world.ground_height(corner, 1.8, 2.5).is_none()
            {
                return step - 1;
            }
            *last = corner;
        }
    }
    6
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{police_prediction::tests::car, pursuit_grounds::FLEET};
    use nfsmw_vehicle::Triangle;

    fn street(walls: &[f32]) -> CollisionWorld {
        let mut triangles = vec![Triangle::new(
            Vec3::new(-60., 0., -50.),
            Vec3::new(60., 0., -50.),
            Vec3::new(0., 0., 70.),
        )];
        for &x in walls {
            let a = Vec3::new(x, -1., -30.);
            let b = Vec3::new(x, -1., 30.);
            let h = Vec3::Y * 6.;
            triangles.extend([Triangle::new(a, b, a + h), Triangle::new(a + h, b, b + h)]);
        }
        CollisionWorld::new(triangles).unwrap()
    }

    #[test]
    fn only_the_reserved_unit_crosses_a_clear_lane_before_the_pass() {
        let cop = car();
        let player = State {
            position: cop.position + Vec3::new(4., 0., -42.),
            velocity: Vec3::Z * 20.,
            yaw: std::f32::consts::PI,
            ..cop
        };
        let plan = |world: &CollisionWorld, target: State, block, traffic: &[TrafficBody]| {
            Turn::plan(cop, target, FLEET[0], 0.75, block, world, traffic)
        };
        let clear = street(&[]);
        assert!(plan(&clear, player, false, &[]).is_none());
        let right = plan(&clear, player, true, &[]).unwrap();
        assert!(right.blocking && right.sign < 0.);
        let left = plan(
            &clear,
            State {
                position: player.position.with_x(-4.),
                ..player
            },
            true,
            &[],
        )
        .unwrap();
        assert!(left.blocking && left.sign > 0.);
        let divided = street(&[2.]);
        assert!(plan(&divided, player, true, &[]).is_none());
        assert!(plan(&CollisionWorld::unloaded(), player, true, &[]).is_none());
        let stopped = TrafficBody {
            state: State {
                position: cop.position + Vec3::new(4., 0., -4.),
                velocity: Vec3::ZERO,
                speed: 0.,
                ..cop
            },
            half_width: 1.,
            half_length: 2.,
            blocked: true,
            lane: None,
        };
        assert!(plan(&clear, player, true, &[stopped]).is_none());
        let passed = State {
            position: player.position.with_z(20.),
            ..player
        };
        let turn = plan(&divided, passed, false, &[]).unwrap();
        assert!(!turn.blocking && turn.sign > 0.);
        let narrow = street(&[-5.5, 5.5]);
        assert!(plan(&narrow, player, true, &[]).is_none());
        assert!(plan(&narrow, passed, false, &[]).unwrap().short_turn);
        assert!(plan(&clear, cop, true, &[]).is_none());
    }
}
