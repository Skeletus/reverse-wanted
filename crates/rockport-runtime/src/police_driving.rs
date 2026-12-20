//! Route planning and driving inputs for ambient and authored pursuits.

mod action;
mod avoidance;
mod catchup;
mod speed_history;
mod turn;

use action::Action;
use crate::npc_motion::{curvature_speed, BrakingProfile, RouteFollower, TrafficBody};
use crate::police_coordination::{Assignment, Order, Tactic};
use crate::police_prediction::{Forecast, Sample};
use crate::police_steering::{SignalHistory, Steering};
use glam::{Quat, Vec3};
use nfsmw_vehicle::{forward, Input, State, Vehicle};
use rockport_world::navigation::Network;

pub const FIELD: &str = "police_driving_scenario";

// AI Think advances by 1/8 per scheduler pass. The Career manager trace
// sampled 30 half-rate callbacks per second on this build.
const SCHEDULER_PASS: f32 = 1. / 60.;
const NEAR_PLAN_PERIOD: f32 = 8. * SCHEDULER_PASS;
// Host threshold for discontinuous high-speed junction predictions (80 km/h).
const FAST_INTERCEPT: f32 = 80. / 3.6;

/// The whole team navigates toward the same short stretch of road.
/// Longer-range guesses belong to the officers assigned to intercept.
#[derive(Clone, Copy)]
pub(crate) struct ChasePath {
    near: Sample,
    pub(crate) goal: Sample,
}

impl ChasePath {
    pub(crate) fn observed(forecast: &Forecast, age: f32) -> Option<Self> {
        if forecast.confidence < 0.3 || forecast.reversing || age > 0.5 {
            return None;
        }
        let progress = forecast.speed * age;
        let reach = (forecast.speed * 1.6).clamp(22., 100.);
        let near = forecast.ahead(progress + reach * 0.4)?;
        let goal = forecast.ahead(progress + reach)
            .filter(|s| s.confidence >= 0.25)
            .unwrap_or(near);
        Some(Self { near, goal })
    }
}

pub struct DebugView<'a> {
    pub unit: &'static str,
    pub position: Vec3,
    pub yaw: f32,
    pub speed_kmh: f32,
    pub requested_kmh: f32,
    pub assist_mps2: f32,
    pub collided: bool,
    pub mode: &'static str,
    pub route: &'a [Vec3],
    pub prediction: [Vec3; 3],
    pub aim: Option<crate::npc_motion::RouteTarget>,
    pub goal_lane: Option<u32>,
    pub assignment: Assignment,
}

#[derive(serde::Deserialize)]
pub(crate) struct Scenario {
    pub lane: u32,
    pub speed_kmh: f32,
    pub units: Vec<String>,
    #[serde(default)]
    pub traffic: bool,
    pub civilian_target: Option<CivilianTarget>,
    pub initial_heat: Option<u8>,
    pub heat_factor_index: Option<u8>,
    #[serde(default)]
    pub tactic: Tactic,
}

#[derive(serde::Deserialize)]
pub(crate) struct CivilianTarget {
    pub vehicle: String,
    pub goal: u32,
}

impl Scenario {
    pub fn target_offset(&self) -> f32 {
        let starting_units = if self.initial_heat.is_some() {
            1
        } else {
            self.units.len()
        };
        10. * starting_units as f32 + 16.
    }
}

#[derive(Default)]
pub(crate) struct Controller {
    pub(crate) sight: crate::police_spawn::Sight,
    pub(crate) speed_lag: f32,
    target_speeds: speed_history::History,
    supported: [Option<(Vec3, f32)>; 6],
    pub(crate) lost_support: bool,
    active_action: Option<Action>,
    command_aim: Option<Vec3>,
    closing_contact: bool,
    fast_ram: bool,
    pub(crate) too_damaged: bool,
    route: Option<RouteFollower>,
    pub goal: Option<u32>,
    target_lane: Option<u32>,
    projected_lane: Option<u32>,
    projection_age: f32,
    forward_projection: Option<Vec3>,
    target_road_direction: Option<Vec3>,
    target_navigators: Option<rockport_world::navigation::PursuitNavigators>,
    // 0x427040 submits this absolute aim and speed once per Think.
    close_command: Option<(Vec3, f32)>,
    intercept: Intercept,
    turn: Option<turn::Turn>,
    unsupported_ahead: bool,
    close_yielding: bool,
    close_road_visible: bool,
    close_road_reset: bool,
    plan_in: f32,
    stuck: f32,
    wall_stall: f32,
    stuck_start: Vec3,
    stuck_direction: Vec3,
    forward_pedal: f32,
    offroad_speed: Option<f32>,
    action_elapsed: f32,
    action_in: f32,
    reverse: f32,
    reverse_aim: Vec3,
    reverse_heading: Option<Vec3>,
    reverse_start: Vec3,
    recovering_from_wall: bool,
    reverse_braking: bool,
    preview_in: f32,
    preview_speed: f32,
    pedals: PedalController,
    steering: Steering,
    road_speed: Option<RoadSpeed>,
    pub prediction: [Vec3; 3],
    pub mode: &'static str,
    pub speed: f32,
    pub(crate) assist_mps2: f32,
    pub aim: Option<crate::npc_motion::RouteTarget>,
    pub(crate) cruise_speed: Option<f32>,
    target_road_offset: Vec3,
    pub(crate) assignment: Assignment,
    // Retained for brake-lamp presentation between physics ticks.
    pub(crate) last_input: Input,
    #[cfg(test)]
    pub(crate) last_command_aim: Vec3,
    #[cfg(test)]
    pub(crate) replay_command: Option<(Vec3, f32)>,
    #[cfg(test)]
    pub(crate) recovery_eligible: bool,
}

impl Controller {
    pub fn staggered(index: usize) -> Self {
        Self {
            plan_in: (index % 8) as f32 * SCHEDULER_PASS,
            action_in: (index % 8) as f32 * SCHEDULER_PASS,
            mode: "Finding route",
            ..Self::default()
        }
    }

    pub fn begin_ambient_pursuit(&mut self) {
        self.switch_action(None);
        self.route = None;
        self.goal = None;
        self.target_navigators = None;
        self.pedals = PedalController::default();
        self.steering = Steering::default();
        self.forward_pedal = 0.;
        self.stuck = 0.;
        self.command_aim = None;
        self.cruise_speed = None;
        self.road_speed = None;
        self.plan_in = 0.;
        self.action_in = 0.;
        self.action_elapsed = 0.;
        self.offroad_speed = None;
        self.target_lane = None;
        self.preview_in = 0.;
    }

    pub fn points(&self) -> &[Vec3] {
        self.route.as_ref().map_or(&[], RouteFollower::points)
    }

    // Keep recent supported poses in case a gap in the resident collision
    // strips lets a cruiser fall below the world. Preserve the reset spawn.
    pub(crate) fn check_support(
        &mut self,
        vehicle: &mut Vehicle,
        world: &nfsmw_vehicle::CollisionWorld,
        target: Vec3,
        obstacles: &[TrafficBody],
    ) -> bool {
        let state = vehicle.state;
        self.lost_support = false;
        if vehicle.telemetry.grounded {
            if !vehicle.telemetry.collided && state.roll.abs() < 0.4 && state.pitch.abs() < 0.4
                && self.supported[0].is_none_or(|(p, _)| p.distance_squared(state.position) >= 64.)
            {
                self.supported.rotate_right(1);
                self.supported[0] = Some((state.position, state.yaw));
            }
            return false;
        }
        let drop = self.supported[0].map_or(target.y - 30., |(last, _)| last.y - 8.);
        if state.velocity.y >= 0. || state.position.y > drop
            || world.ground_height(state.position, 2., 30.).is_some()
        {
            return false;
        }
        for (point, yaw) in self.supported.into_iter().flatten() {
            if point.distance_squared(target) < 36.
                || obstacles.iter().any(|other| {
                    point.distance_squared(other.state.position) < (other.half_length + 4.).powi(2)
                })
            {
                continue;
            }
            let Ok(probe) = Vehicle::spawn_with_config(world, point, yaw, vehicle.config) else {
                continue;
            };
            if (probe.state.position.y - point.y).abs() > 1. {
                continue;
            }
            vehicle.reset();
            vehicle.state.position = probe.state.position;
            vehicle.set_heading(yaw).expect("validated spawn heading");
            *self = Self {
                cruise_speed: self.cruise_speed,
                too_damaged: self.too_damaged,
                assignment: self.assignment,
                ..Default::default()
            };
            return true;
        }
        // Streaming may have evicted every saved pose. Let the director
        // return this reinforcement to its ordinary placement queue.
        self.lost_support = true;
        false
    }

    pub(crate) fn assign(&mut self, order: Order) {
        let previous = self.assignment.role;
        let search_changed = previous == crate::police_coordination::Role::Search
            && self.assignment.tactic != order.tactic;
        self.assignment.update(order);
        // Do not keep the previous fork or close-pursuit steering command
        // until the distant routing timer next fires.
        if search_changed || previous != self.assignment.role && (previous.route_task() || order.route_task()) {
            self.action_in = 0.;
            self.plan_in = 0.;
            self.projection_age = 1.;
        }
    }

    pub(crate) fn unavailable_for_tactics(&self) -> bool {
        matches!(self.active_action, Some(Action::TooDamaged | Action::GetUnstuck | Action::Airborne))
            || self.reverse > 0.
    }

    fn prepare_reverse(&mut self, body: Vec3, aim: Vec3, wall: bool) {
        self.reverse = 2.;
        self.reverse_braking = false;
        self.reverse_start = body;
        self.reverse_aim = aim;
        self.recovering_from_wall = wall;
        self.reverse_heading = wall.then(|| (aim - body).normalize_or_zero());
        self.route = None;
        self.aim = None;
        self.goal = None;
        self.road_speed = None;
        self.offroad_speed = None;
        self.pedals = PedalController::default();
        self.stuck = 0.;
        self.wall_stall = 0.;
    }

    fn switch_action(&mut self, next: Option<Action>) {
        if self.active_action == next {
            return;
        }
        match self.active_action {
            Some(Action::PursuitOffRoad) => {
                self.intercept = Intercept::default();
                self.close_command = None;
                self.close_road_reset = false;
                self.close_yielding = false;
                self.offroad_speed = None;
            }
            Some(Action::Race | Action::Traffic) => {
                self.road_speed = None;
                self.forward_projection = None;
            }
            _ => {}
        }
        self.active_action = next;
        self.command_aim = None;
        self.closing_contact = false;
        if next == Some(Action::PursuitOffRoad) {
            self.offroad_speed = None;
        }
    }

    #[cfg(test)]
    pub(crate) fn replay_road(
        &self,
        network: &Network,
        position: Vec3,
    ) -> Option<(f32, f32, f32)> {
        let route = self.route.as_ref()?;
        let (_, left, right) = route.pursuit_edges(network, position, false)?;
        Some((left, right, (position - route.projected_position(position)).y))
    }

    #[cfg(test)]
    pub(crate) fn recovery_selected(&self) -> bool {
        self.active_action == Some(Action::GetUnstuck)
    }

    #[cfg(test)]
    pub(crate) fn seed_recovery(&mut self, start: Vec3, aim: Vec3) {
        self.route = None;
        self.reverse = 2.;
        self.reverse_start = start;
        self.reverse_aim = aim;
        self.active_action = Some(Action::GetUnstuck);
    }

    #[cfg(test)]
    pub(crate) fn replay_projection(&self) -> (bool, bool, Option<Vec3>, Vec3) {
        (
            self.close_command.is_some(),
            self.close_road_visible,
            self.target_road_direction,
            self.target_road_offset,
        )
    }

    pub fn step(
        &mut self,
        vehicle: &mut Vehicle,
        unit: crate::pursuit_grounds::Unit,
        target: State,
        target_body: Vec3,
        target_acceleration: rockport_assets::vehicles::PursuitAcceleration,
        network: &Network,
        world: &nfsmw_vehicle::CollisionWorld,
        obstacles: &[TrafficBody],
        dt: f32,
        sim_time: f32,
        order: Order,
        heat: u8,
        path: Option<ChasePath>,
        player_chase: bool,
    ) -> Input {
        self.assist_mps2 = 0.;
        let state = vehicle.state;
        #[cfg(test)]
        { self.recovery_eligible = false; }
        let nose = forward(state.yaw);
        let distance = state.position.distance(target.position);
        let sprint = player_chase && order.fast_search();
        let dt_plan = if distance > 180. && !sprint && !(player_chase && target.speed >= 30.) {
            0.75
        } else {
            NEAR_PLAN_PERIOD
        };
        let speed = state.speed.abs();
        let velocity = target.velocity.with_y(0.);
        let path = path.filter(|_| self.cruise_speed.is_none() && !order.route_task());
        self.projection_age += dt;

        let brake = Input {
            brake: 1.,
            ..Default::default()
        };
        let pose = Quat::from_euler(glam::EulerRot::YXZ, state.yaw, state.pitch, state.roll);
        let body_up = pose * Vec3::Y;
        let settling = body_up.y < 0.55;
        let airborne = settling || (!vehicle.telemetry.grounded && state.velocity.y.abs() > 2.5);
        let intercept = (order.fast_ram() && player_chase && !airborne
            && self.cruise_speed.is_none() && !self.too_damaged && self.reverse <= 0.)
            .then(|| fast_ram_aim(state, target, world)).flatten();
        // Another officer may have sight across a divider. Follow the road
        // normally until the assigned car itself has an open approach.
        let fallback = order.fast_ram() && intercept.is_none();
        let order = if fallback { Order::TRAIL } else { order };
        if self.fast_ram != intercept.is_some() {
            // A cached close-pursuit pedal or steering command can last
            // another eight metres at highway speed. Change modes now.
            self.fast_ram = intercept.is_some();
            self.action_in = 0.;
            self.plan_in = 0.;
            self.command_aim = None;
            self.pedals = PedalController::default();
            self.road_speed = None;
        }
        self.plan_in = self.plan_in.min(dt_plan) - dt;
        self.action_elapsed += dt;
        self.action_in -= dt;
        // Contact manifolds can disappear before the next route-planning pass.
        // A real, stopped frontal impact gets an immediate recovery decision.
        let stalled = state.velocity.with_y(0.).length_squared() < 9.;
        let impact = if stalled && self.reverse <= 0. && self.cruise_speed.is_none()
            && !airborne && !self.too_damaged && vehicle.telemetry.grounded
            && !vehicle.telemetry.boundary_blocked
        {
            vehicle.static_contacts().iter().find_map(|c| {
                blocking_wall(nose, c.point - c.center_of_mass, c.normal, c.separation)
                    .then_some(c.normal)
            })
        } else {
            None
        };
        if impact.is_some() {
            self.action_in = 0.;
        }
        let think = self.action_in <= 0.;
        let action_dt = self.action_elapsed;
        if think {
            self.action_elapsed = 0.;
            self.action_in = NEAR_PLAN_PERIOD + self.action_in % NEAR_PLAN_PERIOD;
        }
        let extent = unit.dimensions[2] * 0.5;
        let mut aim = self
            .route
            .as_mut()
            .map(|route| route.target(state.position, speed, extent));
        let route_offset =
            |aim: Option<crate::npc_motion::RouteTarget>, route: Option<&RouteFollower>| {
                aim.zip(route).map_or(f32::INFINITY, |(road, route)| {
                    route.pursuit_route_offset(network, state.position, road.offset, heat >= 3)
                })
            };
        if self.reverse <= 0. && self.plan_in <= 0. {
            self.plan_in = dt_plan + self.plan_in % dt_plan;
            if self.target_lane.is_none() || self.projection_age > 0.33
                || path.is_some_and(|p| self.projected_lane != Some(p.goal.lane))
            {
                let direction = if velocity.length_squared() >= 1. {
                    velocity.normalize()
                } else {
                    forward(target.yaw)
                };
                let current = network.recover_pursuit_lane(target.position, direction);
                self.target_lane = current.as_ref().map(|p| p.lane);
                if let Some(hit) = current {
                    self.projected_lane = Some(hit.lane);
                    self.prediction = [target.position; 3];
                    if let Some(path) = path {
                        self.projected_lane = Some(path.goal.lane);
                        self.prediction = [target.position, path.near.position, path.goal.position];
                    } else if self.cruise_speed.is_none() && !order.route_task() {
                        // Native navigator fallback when the car has no reliable
                        // road forecast, including the original trace replay.
                        let reach = (8. + 7.8 * target.velocity.length()).min(500.);
                        if let Some((lane, point)) = network.project_pursuit_target(&hit, reach) {
                            self.projected_lane = Some(lane);
                            self.prediction[2] = point;
                            self.prediction[1] = network
                                .project_pursuit_target(&hit, reach * 0.5)
                                .map_or(hit.position, |(_, midpoint)| midpoint);
                        }
                    }
                    self.target_navigators = network.pursuit_navigators(
                        hit,
                        target_body,
                        target.velocity,
                        direction,
                        self.target_navigators.as_ref(),
                    );
                } else {
                    self.projected_lane = None;
                    self.target_navigators = None;
                }
                if self.target_navigators.is_none() {
                    self.target_road_direction = None;
                    self.target_road_offset = Vec3::ZERO;
                }
                self.projection_age = 0.;
            }
            let current = self.target_lane;
            let goal = order.lane.or(self.projected_lane);
            let needs_recovery = aim.is_none_or(|p| {
                route_offset(Some(p), self.route.as_ref()) > 7.
                    || p.remaining < 3.
                    || (p.point - state.position).dot(nose) < 0.
            });
            let keep_lane = goal.and_then(|lane| {
                let route = self.route.as_ref()?;
                [lane, lane ^ 1]
                    .into_iter()
                    .take(if order.lane.is_some() { 1 } else { 2 })
                    .find(|&id| route.has_remaining_lane(id))
            });
            if keep_lane.is_some() && !needs_recovery {
                self.goal = keep_lane;
            } else {
                let start = aim.filter(|_| !needs_recovery).map(|p| p.lane).or_else(|| {
                    let hit = network
                        .recover_pursuit_lane(state.position, nose)
                        .or_else(|| network.recover(state.position, 60., |_, _| true))?;
                    let behind = (self.prediction[2] - hit.position).dot(hit.direction) < 0.;
                    // 0x788040 -> 0x77bac0 flips the navigator when a new
                    // same-segment request is behind its projected tangent.
                    Some(
                        if order.lane.is_none()
                            && goal.is_some_and(|id| id / 2 == hit.lane / 2)
                            && behind
                            && network.lane(hit.lane ^ 1).is_some()
                        {
                            hit.lane ^ 1
                        } else {
                            hit.lane
                        },
                    )
                });
                self.goal = goal;
                if let Some(start) = start {
                    let route_to = |goal| {
                        if order.lane.is_some() {
                            network
                                .route_with_native_rules(start, goal, &Default::default())
                                .ok()
                                .flatten()
                        } else {
                            let point = if Some(goal) == self.projected_lane {
                                self.prediction[2]
                            } else {
                                target.position
                            };
                            network.pursuit_route_to_segment(start, goal, point)
                        }
                    };
                    let selected = self
                        .goal
                        .and_then(route_to)
                        .or_else(|| current.and_then(route_to))
                        .or_else(|| route_to(start));
                    self.goal = selected.as_ref().and_then(|r| r.lanes.last().copied());
                    self.route = selected.and_then(|r| RouteFollower::new(network, &r));
                } else {
                    self.route = None;
                }
                self.preview_in = 0.;
                aim = self
                    .route
                    .as_mut()
                    .map(|route| route.target(state.position, speed, extent));
            }
        }

        self.aim = aim;
        if think
            && (self.projection_age == 0.
                || (self.cruise_speed.is_none() && dt_plan == NEAR_PLAN_PERIOD))
        {
            if let Some(navigators) = &mut self.target_navigators {
                if self.projection_age > 0. {
                    navigators.advance(network, target_body, target.velocity);
                }
                let (anchor, direction) = navigators.frame();
                self.target_road_offset = anchor - target.position;
                self.target_road_direction = direction;
            }
        }
        if think && self.cruise_speed.is_none() {
            self.target_speeds.record(target.speed, action_dt);
        }
        let pursuit_delayed_speed = if self.speed_lag > 0. {
            self.target_speeds.delayed(self.speed_lag).unwrap_or(target.speed)
        } else {
            target.speed
        };
        let pursuit_velocity_mix = unit.pursuit_velocity_mix;
        let catchup = if self.fast_ram {
            catchup::Pace::RAM
        } else if player_chase && self.cruise_speed.is_none() && !airborne
            && !order.contact && !self.too_damaged && self.reverse <= 0.
        {
            if sprint {
                catchup::Pace::search(state, target, order.pace.unwrap_or(0.), heat)
            } else {
                let role = if fallback { crate::police_coordination::Role::Trail } else { self.assignment.role };
                catchup::Pace::chase(state, target, role, heat)
            }
        } else {
            catchup::Pace::NORMAL
        };
        let ceiling = unit.pursuit_ceiling.max(catchup.ceiling);
        let chase_speed = if self.fast_ram {
            curvature_speed(aim.map_or(0., |r| r.curvature), catchup.ceiling, 1.2)
        } else if sprint && catchup.ceiling > 0. {
            // This is a moving search, not a stop at the last visible point.
            curvature_speed(aim.map_or(0., |r| r.curvature), catchup.ceiling, 1.05)
        } else if self.cruise_speed.is_none() && !order.route_task() && !order.contact {
            closing_request(state, target, ceiling, aim.map_or(0., |r| r.curvature))
        } else if let Some(point) = order.point.filter(|_| order.route_task()) {
            let gap = (point - state.position).dot(nose);
            ((gap - 8.).max(0.) * 12.).sqrt().min(unit.pursuit_ceiling)
        } else {
            0.
        };
        let offroad_cap = |request: &mut Option<f32>| {
            let request = request.get_or_insert(state.speed);
            if think {
                let [speed_gain, acceleration_gain] = unit.speed_gains;
                let cap = unit
                    .pursuit_ceiling
                    .min(target_acceleration.max_speed * speed_gain);
                let acceleration = target_acceleration.at(state.speed) * acceleration_gain
                    - 9.81 * (pose * Vec3::NEG_Z).y;
                *request =
                    native_speed_request(*request, state.speed, cap, acceleration, action_dt);
            }
            request.max(chase_speed).max(0.)
        };
        let body = vehicle.rigid_body_position();
        let offset = self.target_lane.map_or(Vec3::ZERO, |_| self.target_road_offset);
        let traffic_limit =
            crate::npc_motion::obstacle_speed(state, unit.dimensions[0] * 0.5, extent, obstacles);
        if think {
            // Host collision streaming can lag the road navigator. Check
            // both the approach and the landing before crossing a boundary.
            // Recheck on each Think so a newly admitted deck releases us.
            let reach = extent + 1. + (state.speed.max(0.).powi(2) / 14.).min(22.);
            let travel = state.velocity.with_y(0.).try_normalize()
                .filter(|_| state.speed > 3.).unwrap_or(nose);
            let missing = |d: f32| {
                world.ground_height(state.position + travel * d, 2. + d * 0.25, 4. + d * 0.25).is_none()
            };
            // On distant approaches require both probes to recover. The stopping
            // distance contracts rapidly and can move back onto the last
            // strip while the far side is still missing.
            self.unsupported_ahead = vehicle.telemetry.grounded && state.speed >= -0.5
                && if self.unsupported_ahead && distance > 30. && self.turn.is_none() {
                    missing(reach) || missing(reach + 4.)
                } else {
                    missing(reach) && missing(reach + 4.)
                };
            let forward_pedal = std::mem::take(&mut self.forward_pedal);
            // Visibility and the target envelope are shared by entry and exit.
            let mut close_eligible = false;
            if self.cruise_speed.is_none() && !order.contact && !order.route_task() && !airborne {
                let road_anchor = if self.close_road_reset || self.route.is_none() {
                    network.recover_pursuit_lane(body, Vec3::ZERO).map(|hit| {
                        network.pursuit_road_anchor(hit.lane, hit.position, hit.direction, body, false)
                    })
                } else {
                    self.route.as_ref().map(|route| route.pursuit_road_position(network, body, false))
                };
                self.close_road_visible = road_anchor.is_some_and(|anchor| {
                    pursuit_visible(world, body + state.velocity * 0.65, anchor)
                });
                close_eligible = self.close_road_visible
                    && close_pursuit_eligible(
                        body.distance(target_body),
                        (target.position + offset).distance(target_body),
                        state.velocity - target.velocity,
                    )
                    && pursuit_visible(world, body, target_body);
            }
            let incumbent = self.active_action;
            let may_exit = match incumbent {
                Some(Action::PursuitOffRoad) => !close_eligible,
                Some(Action::Race | Action::TooDamaged) => false,
                Some(Action::Traffic) => self.cruise_speed.is_none(),
                Some(Action::GetUnstuck) => self.reverse <= 0.,
                Some(Action::Airborne) => !airborne,
                None => true,
            };
            let next = action::select(incumbent, may_exit, |candidate| match candidate {
                Action::PursuitOffRoad => close_eligible,
                Action::Race => !airborne && self.cruise_speed.is_none() && aim.is_some(),
                Action::Traffic => !airborne && self.cruise_speed.is_some() && aim.is_some(),
                Action::TooDamaged => self.too_damaged,
                Action::GetUnstuck => {
                    if airborne || self.too_damaged || vehicle.telemetry.boundary_blocked
                        || self.cruise_speed == Some(0.)
                    {
                        self.stuck = 0.;
                        self.wall_stall = 0.;
                        return false;
                    }
                    let width = unit.dimensions[0] * 0.5;
                    let side = nose.cross(Vec3::Y) * width;
                    let wall = stalled.then(|| {
                        [Vec3::ZERO, side, -side].into_iter().find_map(|offset| {
                            let origin = body + offset;
                            world.wall_segment_hit(origin, origin + nose * (extent + 0.5))
                                .map(|(_, normal)| normal)
                        })
                    }).flatten();
                    let contact = impact.or_else(|| vehicle.static_contacts().iter()
                        .find(|contact| contact.normal.dot(nose) < -0.25 && contact.separation <= 0.)
                        .map(|contact| contact.normal));
                    // The solver can also leave a small resting gap. Require
                    // sustained forward obstruction before reacting to rays alone.
                    self.wall_stall = if self.cruise_speed.is_none() && vehicle.telemetry.grounded
                        && speed < 1. && wall.is_some_and(|normal| normal.dot(nose) < -0.45)
                    {
                        self.wall_stall + action_dt
                    } else {
                        0.
                    };
                    // Two stopped cars can yield to each other without a
                    // physical impact. Allow the usual progress timer to
                    // release a distant trail car, preserving close containment.
                    let queued = self.cruise_speed.is_none() && distance > 30.
                        && traffic_limit < 1. && speed < 1.;
                    let blocked = stalled && (queued || self.unsupported_ahead || wall.is_some() || contact.is_some()
                        || vehicle.telemetry.collided && traffic_limit <= 3.);
                    // Use the native low-demand cutoff for the host throttle
                    // sample. A measured obstruction also covers throttled yield.
                    if forward_pedal < 0.5 && !blocked {
                        self.stuck = 0.;
                        return false;
                    }
                    if self.stuck == 0. {
                        self.stuck_start = body;
                        self.stuck_direction = self.command_aim.or(aim.map(|road| road.point))
                            .and_then(|point| (point - state.position).with_y(0.).try_normalize())
                            .unwrap_or(nose);
                    }
                    self.stuck += action_dt;
                    let pinned = impact.is_some() || self.wall_stall >= 0.4;
                    if !pinned && self.stuck < 3. {
                        return false;
                    }
                    self.stuck = 0.;
                    self.wall_stall = 0.;
                    let travel = body - self.stuck_start;
                    let progress = if blocked {
                        travel.dot(self.stuck_direction)
                    } else {
                        travel.length()
                    };
                    if !pinned && progress >= 3. {
                        return false;
                    }
                    // 0x4115c0 publishes recovery while the candidate is being evaluated.
                    let pursuit_aim = self.command_aim.or(aim.map(|road| road.point)).unwrap_or(target.position);
                    let heading = recovery_heading(world, body, nose, width, extent,
                        pursuit_aim, contact.or(wall));
                    self.prepare_reverse(body, heading, wall.is_some() || contact.is_some());
                    #[cfg(test)]
                    { self.recovery_eligible = true; }
                    true
                }
                Action::Airborne => airborne,
            });
            self.switch_action(next);
        }

        if self.reverse > 0. || self.too_damaged || settling {
            self.turn = None;
        }
        if self.active_action == Some(Action::TooDamaged) {
            self.mode = "Too damaged";
            self.speed = 0.;
            return Input {
                brake: if state.speed > 2.5 { 0.25 } else { 0. },
                ..Input::default()
            };
        }
        if self.active_action == Some(Action::Airborne) || (self.turn.is_some() && airborne) {
            self.mode = if settling { "Settling" } else { "Airborne" };
            self.speed = 0.;
            return Input::default();
        }
        if self.reverse > 0. {
            // Run the maneuver independently of the forward navigator.
            self.mode = "Preparing recovery";
            self.speed = 0.;
            let half_width = unit.dimensions[0] * 0.5;
            let turn_clearance = half_width + unit.wheelbase * 0.5;
            let brake_distance = state.speed.min(0.).powi(2) / (2. * 9.81);
            let rear_wall = bumper_clearance(world, body, -nose, half_width, extent, brake_distance + half_width);
            let mut rear = state;
            rear.yaw += std::f32::consts::PI;
            rear.speed = -state.speed;
            let mut rear_gap = rear_vehicle_gap(rear, half_width, extent, obstacles).min(rear_wall);
            if self.cruise_speed.is_none() {
                // The chase target is intentionally excluded from forward traffic avoidance.
                let suspect = TrafficBody {
                    state: target, half_length: 2.4, half_width: 1., lane: None, blocked: false,
                };
                rear_gap = rear_gap.min(rear_vehicle_gap(rear, half_width, extent, &[suspect]));
            }
            let rear_reach = extent + half_width + brake_distance;
            if vehicle.telemetry.grounded && [rear_reach, rear_reach + 4.].into_iter()
                .all(|d| world.ground_height(state.position - nose * d, 2. + d * 0.25, 4. + d * 0.25).is_none())
            {
                // Use the normal recovery exit and gear transition at a drop.
                self.reverse = 0.;
                self.recovering_from_wall = false;
            }
            self.reverse = (self.reverse - dt).max(0.);
            if self.reverse == 0. && !self.reverse_braking && self.recovering_from_wall && state.gear < 0
                && body.distance(self.reverse_start) >= half_width
                && rear_gap > half_width + brake_distance
                && bumper_clearance(world, body, nose, half_width, extent, turn_clearance) < turn_clearance
            {
                // The last interval moved the body, but its nose still cannot
                // swing past the obstruction. Keep backing while room remains.
                self.reverse = 2.;
                self.reverse_start = body;
            }
            if self.reverse == 0. || (self.reverse_braking && state.speed >= -0.8) {
                self.reverse = 0.;
                self.recovering_from_wall = false;
                self.reverse_braking = false;
                self.reverse_heading = None;
                self.route = None;
                self.aim = None;
                self.plan_in = 0.;
                self.action_in = 0.;
                self.close_command = None;
                self.switch_action(None);
                if state.gear < 0 && state.speed >= -0.8 {
                    vehicle.request_native_gear(2);
                }
                return brake;
            }

            // 0x42a1d5 compares the signed IVehicle forward-speed value.
            // Rearward motion remains below the positive brake threshold.
            if state.speed > 1.
                || rear_gap <= brake_distance + 0.12
                || (state.gear >= 0 && !vehicle.request_native_gear(0))
            {
                return brake;
            }

            self.mode = "Reversing";
            self.speed = 7.;
            let heading = self.reverse_heading.unwrap_or_else(|| {
                (self.reverse_aim - state.position).with_y(0.).normalize_or_zero()
            });
            let bearing = nose.cross(heading).y.clamp(-1., 1.);
            let lock = vehicle
                .ai_steering_lock_radians()
                .expect("police AI suspension");
            // 0x415290 in reverse negates the normalized signed bearing.
            let steer = (bearing.asin() / lock).clamp(-1., 1.);
            // The chassis continues to rotate while braking. Start the handoff
            // early enough to leave a usable forward heading, even on a short wall.
            let radius = unit.wheelbase / lock.tan();
            let coast_angle = (brake_distance / radius).min(0.30);
            let travel = body.distance(self.reverse_start);
            self.reverse_braking |= if self.recovering_from_wall {
                travel >= half_width
                    && nose.dot(heading) >= (lock + coast_angle).cos()
                    && bumper_clearance(world, body, nose, half_width, extent, turn_clearance) >= turn_clearance
            } else {
                // Queued or off the route: make space to steer, then retry.
                travel + brake_distance >= turn_clearance + half_width
            };
            if self.reverse_braking {
                return Input { steer: -steer, ..brake };
            }
            return Input {
                throttle: -(self.speed + state.speed).clamp(0., 1.),
                steer: -steer,
                ..Default::default()
            };
        }

        // Opposing traffic can pass completely through the close-pursuit
        // envelope between observations. Start independently of that action
        // and finish the committed turn even if the radio switches to search.
        if think && self.turn.is_none() && self.cruise_speed.is_none()
            && !order.contact && !order.route_task() && !airborne && state.gear >= 1
            && !self.unsupported_ahead && !vehicle.telemetry.boundary_blocked
        {
            let lock = vehicle.ai_steering_lock_radians().expect("police AI suspension");
            self.turn = turn::Turn::plan(state, target, unit, lock, order.oncoming_block(), world, obstacles);
        }
        if let Some(turn) = &mut self.turn {
            let decision = turn.drive(state, target, unit, world, dt, think, self.unsupported_ahead);
            if let turn::Decision::Drive { steer, pace, handbrake, mode } = decision {
                self.mode = mode;
                self.speed = pace.min(traffic_limit);
                if self.unsupported_ahead || vehicle.telemetry.boundary_blocked {
                    self.mode = "Waiting for ground";
                    return Input { steer, ..brake };
                }
                if handbrake && traffic_limit >= state.speed {
                    return Input { steer, handbrake, ..Default::default() };
                }
                let pedal = ((self.speed - state.speed) * 0.65).clamp(-1., 1.);
                self.forward_pedal = self.forward_pedal.max(pedal);
                return Input { steer, throttle: pedal.max(0.), brake: (-pedal).max(0.), ..Input::default() };
            }
            self.turn = None;
            if let turn::Decision::Reverse(exit) = decision {
                self.prepare_reverse(body, body + exit, true);
                self.switch_action(Some(Action::GetUnstuck));
                return brake;
            }
            self.route = None;
            self.plan_in = 0.;
            self.action_in = 0.;
            self.projection_age = 1.;
            self.road_speed = None;
            self.offroad_speed = None;
            self.pedals = PedalController::default();
            self.steering = Steering::default();
            self.switch_action(None);
            return Input::default();
        }

        if think && self.active_action == Some(Action::PursuitOffRoad) {
            let target_direction = if target.velocity.length_squared() >= 1. {
                target.velocity.normalize()
            } else {
                forward(target.yaw)
            };
            let mut tangent = self
                .target_lane
                .and(self.target_road_direction)
                .unwrap_or(target_direction);
            let mut anchor = if self.target_navigators.is_some() {
                target.position + offset
            } else {
                target_body
            };
            // A native navigator can pick a ramp before the split. When its
            // tangent disagrees with the observed through road, preserve the
            // player's actual lateral position through the decision point.
            if let Some(path) = path.filter(|p| p.near.direction.dot(target_direction) > 0.95
                && tangent.dot(p.near.direction) < 0.97)
            {
                tangent = path.near.direction;
                anchor = target_body;
            }
            let assigned = order.point.unwrap_or(target.position) - target.position;
            let side = tangent.cross(Vec3::Y).normalize_or_zero();
            let anchor = anchor + side * assigned.dot(side) + tangent * assigned.dot(tangent);
            let command = close_pursuit_vector(
                anchor - body,
                tangent,
                target.velocity,
                pursuit_delayed_speed,
                pursuit_velocity_mix,
            );
            let projected = self.route.as_ref().zip(aim).and_then(|(route, road)| {
                route.pursuit_road_command(
                    network,
                    state.position,
                    road.remaining,
                    command,
                    heat >= 3,
                )
            });
            // 0x420400 → command slot +0x50(2) → 0x422610 resets the
            // vehicle navigator to the nearest segment after a failed clamp.
            self.close_road_reset = projected.is_none();
            // When the cruiser is already leading through a bend, the
            // target's navigator may still be on the approach. A failed
            // projection then feeds a stale tangent into the rear correction.
            let command = projected.unwrap_or_else(|| {
                if (anchor - body).dot(nose) < -extent && target.speed > 10.
                    && target_direction.dot(nose) > 0.8 && order.point.is_none()
                {
                    close_pursuit_vector(anchor - body, target_direction, target.velocity,
                        pursuit_delayed_speed, pursuit_velocity_mix)
                } else {
                    command
                }
            });
            let heading = command.normalize_or_zero();
            let cap = offroad_cap(&mut self.offroad_speed);
            // The target can switch branches in a single search. Track its
            // intercept separately from the absolute, held steering point.
            // Apply this host approximation before obstacle responses.
            let clipped = self.intercept.track(
                heading * command.length().min(cap), state.velocity,
                unit.driving_grip() * 9.81, action_dt,
            );
            let heading = clipped.normalize_or_zero();
            let origin = vehicle.rigid_body_position();
            let edges = self
                .route
                .as_ref()
                .and_then(|r| r.pursuit_edges(network, origin, heat >= 3));
            let traffic_avoidance =
                avoidance::vehicles(state, unit.dimensions[0] * 0.5, extent, obstacles);
            // Above this opposing component, 0x427040 begins removing
            // forward motion from the command to give nearby vehicles room.
            self.close_yielding = -traffic_avoidance.dot(heading) > 9.722222 - 1. / 0.144;
            let avoidance = pursuit_wall_avoidance(world, origin, state.velocity)
                + edges.filter(|(side, _, _)| {
                    // At junctions the planned exit's edge may run across
                    // both cars. It isn't a barrier on the through road.
                    let own = side.dot(state.velocity);
                    let other = side.dot(target.velocity);
                    projected.is_some() || speed < FAST_INTERCEPT
                        || own.abs() <= speed * 0.5 || other.abs() <= target.speed.abs() * 0.5
                        || own * other <= 0.
                }).map_or(Vec3::ZERO, |(side, left, right)| {
                    pursuit_edge_avoidance(side, left, right, state.velocity)
                })
                + traffic_avoidance;
            let corrected = apply_pursuit_avoidance(clipped, avoidance);
            let heading = corrected.normalize_or_zero();
            let speed = offroad_turn_speed(state.velocity, heading, corrected.length());
            self.close_command = Some((state.position + heading * speed, speed));
        }
        let close_pursuit = self.close_command;
        let Some(mut point) = aim
            .map(|road| road.point)
            .or_else(|| close_pursuit.map(|(point, _)| point))
        else {
            self.road_speed = None;
            self.mode = "Finding route";
            self.speed = 0.;
            return brake;
        };
        let publish_road = think || self.command_aim.is_none() || self.fast_ram;
        let mut closing_contact = !publish_road && self.closing_contact;
        if let Some(road) = aim.filter(|_| close_pursuit.is_none() && publish_road) {
            let future = order.point.filter(|_| order.route_task()).unwrap_or(self.prediction[2]);
            if Some(road.lane) == self.goal
                && distance < 16.
                && (future - state.position).dot(nose) > 0.
            {
                // Follow the target only within the terminal lane corridor.
                if future.distance(road.point) < 5. {
                    point = road.point.lerp(future, 0.6);
                }
            }
            let flank = matches!(order.tactic, Tactic::Flank | Tactic::Contain | Tactic::Pit);
            if let Some(goal) = order
                .point
                .filter(|_| !order.contact && (flank || order.lane != Some(road.lane)))
            {
                let goal = if flank && order.lane == Some(road.lane) {
                    road.adjacent
                        .filter(|adjacent| (goal - road.point).dot(*adjacent - road.point) > 0.)
                        .unwrap_or(goal)
                } else {
                    goal
                };
                let delta = goal - state.position;
                if delta.length_squared() < 32. * 32.
                    && delta.dot(nose) > 4.
                    && delta.y.abs() < 1.5
                    && road.offset < 4.
                    && world
                        .ground_height(state.position.lerp(goal, 0.5), 0.7, 0.7)
                        .is_some()
                    && world
                        .segment_hit(state.position + Vec3::Y * 0.55, goal + Vec3::Y * 0.55, 0.2)
                        .is_none()
                {
                    point = goal;
                    self.assignment.point = Some(goal);
                }
            }
            let contact_offset = if order.tactic == Tactic::Pit && road.adjacent.is_some() {
                4.
            } else {
                2.5
            };
            if order.contact && !order.fast_ram() && distance < 20. && road.offset < contact_offset
            {
                let target_nose = forward(target.yaw);
                let lateral = target_nose.cross(Vec3::Y);
                let relative = state.position - target.position;
                let side = relative.dot(lateral);
                let pit = order.tactic == Tactic::Pit;
                let width = unit.dimensions[0] * 0.5;
                let corner = target.position - target_nose * 1.65
                    + lateral
                        * if pit {
                            side.signum() * (width + 0.55)
                        } else {
                            0.
                        };
                let approach = if order.tactic == Tactic::Ram {
                    ram_aim(state.position, corner, target.velocity)
                } else {
                    corner + velocity * (distance / (speed + 8.)).clamp(0.1, 0.35)
                };
                let start = state.position + Vec3::Y * 0.55;
                let end = approach + Vec3::Y * 0.55;
                if relative.dot(target_nose) < -1.
                    && (!pit || side.abs() > 1.1)
                    && (approach - state.position).dot(nose) > 1.
                    && world
                        .ground_height(state.position.lerp(approach, 0.5), 0.8, 0.8)
                        .is_some()
                    && world.segment_hit(start, end, 0.2).is_none()
                {
                    point = approach;
                    closing_contact = true;
                    self.assignment.point = Some(approach);
                }
            }
        }
        let road_offset = route_offset(aim, self.route.as_ref());
        if let Some(approach) = intercept.or_else(|| order.point.filter(|p|
            order.head_on() && (*p - state.position).dot(nose) > 1.))
        {
            point = approach;
            self.assignment.point = Some(approach);
            closing_contact = true;
        } else if let Some((aim, _)) = close_pursuit {
            point = aim;
        } else if !publish_road {
            point = self.command_aim.expect("held road command");
        } else if self.cruise_speed.is_none()
            && !order.route_task()
            && road_offset <= 5.
            && use_forward_projection(state.velocity, point - state.position)
        {
            // 0x428fb5 selects the car's second road navigator. Its short
            // sample at 0x442931 is max(2, |velocity|) metres ahead.
            if think || self.forward_projection.is_none() {
                self.forward_projection = network
                    .recover_pursuit_lane(state.position, state.velocity)
                    .and_then(|hit| {
                        network.project_pursuit_target(&hit, state.velocity.length().max(2.))
                    })
                    .map(|(_, point)| point);
            }
            if let Some(forward) = self.forward_projection {
                point = forward;
            }
        } else {
            self.forward_projection = None;
        }
        // Distant trail cars can queue behind a lower-ceiling unit. Use
        // the authored adjacent lane while it is clear, retaining the
        // normal bumper constraint until the two bodies separate.
        if publish_road && close_pursuit.is_none() && self.cruise_speed.is_none()
            && (self.assignment.role == crate::police_coordination::Role::Trail || sprint)
            && distance > 45. && target.speed > 5. && ceiling > target.speed
            && road_offset < 5. && !obstacles.is_empty()
        {
            if let Some((road, adjacent)) = aim.and_then(|r| r.adjacent.map(|a| (r, a))) {
                let delta = adjacent - state.position;
                if delta.dot(nose) > 5. && road.curvature < 0.025
                    && passing_lane_clear(state, road.point, adjacent, target.speed,
                        unit.dimensions[0] * 0.5, obstacles)
                    && world.ground_height(adjacent, 1., 2.).is_some()
                    && world.segment_hit(body, adjacent + Vec3::Y * 0.6, 0.2).is_none()
                {
                    point = adjacent;
                }
            }
        }
        #[cfg(test)]
        {
            if let Some((aim, _)) = self.replay_command {
                point = aim;
            }
            self.last_command_aim = point;
        }
        let heading = (point - state.position).with_y(0.).normalize_or_zero();
        let error = nose.cross(heading).y.atan2(nose.dot(heading));
        let bearing = nose.cross(heading).y.clamp(-1., 1.);
        let lock = vehicle
            .ai_steering_lock_radians()
            .expect("police AI suspension");
        let steer = self
            .steering
            .step(bearing.asin(), state.speed, dt, lock, sim_time);
        let road_curvature = aim.map_or(0., |road| road.curvature);
        // A waypoint can switch lanes or jump across a junction while the
        // bumpers are already aligned. For a clear, straight approach use
        // the observed heading and turn rates of the two physical cars.
        let final_run = self.fast_ram && distance <= 45. && error.abs() < 0.14
            && target.angular_velocity.y.abs() < 0.22 && state.angular_velocity.y.abs() < 0.3;
        let rejoining = road_offset > 5. && !final_run;
        let chase_speed = if final_run { catchup.ceiling } else { chase_speed };
        let mut limit = if final_run {
            chase_speed
        } else if let Some((_, speed)) = close_pursuit {
            speed
        } else if let Some((coefficients, curve)) = unit.cornering.zip(unit.acceleration) {
            // 0x778910 combines the navigator's averaged curvature with a
            // separate direction-correction term; the route samples approximate its buffer.
            let angle = error.abs();
            let correction = angle * angle.min(std::f32::consts::FRAC_PI_2).sin()
                / point.distance(state.position).max(1.);
            let corner = road_corner_speed(
                road_curvature.min(0.01).max(correction),
                coefficients,
                curve.max_speed,
            ) * unit.speed_gains[0];
            // Only extend the straight-line capability. Keep both the road
            // and direction-correction limits on the extra speed.
            if catchup.ceiling > corner && corner >= curve.max_speed * unit.speed_gains[0] {
                corner.max(curvature_speed(road_curvature.max(correction), catchup.ceiling, 1.05))
            } else {
                corner
            }
        } else {
            let grip = unit.driving_grip();
            self.preview_in -= dt;
            if self.preview_in <= 0. {
                self.preview_in = 0.08;
                self.preview_speed = self
                    .route
                    .as_ref()
                    .zip(aim)
                    .map_or(300. / 3.6, |(route, road)| {
                        let lookahead = (speed * speed / 8. + 16.).min(900.);
                        route.braking_preview(road.remaining, lookahead, BrakingProfile {
                            spacing: 8., grip, ceiling: 300. / 3.6, deceleration: 3.5,
                            vertical_g: f32::INFINITY,
                        })
                    });
            }
            let bearing_curve = 2. * error.sin().abs() / point.distance(state.position).max(3.);
            let corner = curvature_speed(road_curvature.max(bearing_curve), 300. / 3.6, grip);
            corner
                .min(self.preview_speed)
                .min(if error.abs() > 1. { 6. } else { f32::INFINITY })
        };
        if let Some(cruise) = self.cruise_speed {
            limit = limit.min(cruise);
        }
        let approach_limit = if final_run {
            chase_speed
        } else {
            catchup.approach_limit(self.route.as_ref().zip(aim), speed)
        };
        let tactical_limit = order.pace.map_or(f32::INFINITY, |pace| {
            let gap = (state.position - target.position).dot(forward(target.yaw));
            let pace = match order.tactic {
                Tactic::Contain if gap > -10. => pace - 2.,
                Tactic::Intercept if !order.route_task() && gap > 12. && aim.is_some_and(|road| road.offset < 2.) => pace - 9.,
                _ => pace,
            };
            pace.max(0.)
        }).min(approach_limit);
        limit = limit.min(tactical_limit);
        if close_pursuit.is_none()
            && self.cruise_speed.is_none()
            && !order.route_task()
            && road_offset <= 5.
            && !closing_contact
            && self.target_lane.is_some()
        {
            if let Some(route) = &self.route {
                let car_offset = route.projected_position(state.position) - state.position;
                let alignment = car_offset
                    .normalize_or_zero()
                    .dot(self.target_road_offset.normalize_or_zero())
                    .abs();
                // Formation slots behind the suspect have a negative longitudinal
                // offset. They are positions, not the suspect's direction of travel.
                let axis = velocity.try_normalize().unwrap_or_else(|| {
                    (self.prediction[2] - target.position).normalize_or_zero()
                });
                let pace = pursuit_speed(
                    state.position - target.position,
                    axis,
                    nose,
                    target.speed,
                    alignment,
                    ceiling,
                );
                // The encounter's strategy/mode bits select how the original
                // composes this pace with the gain. Keep this directional
                // ceiling separate until the active modifier is established.
                limit = limit.min(pace);
            }
        }

        self.mode = if rejoining {
            self.road_speed = None;
            "Rejoining road"
        } else if sprint {
            "Reacquiring on last route"
        } else if self.fast_ram {
            "High-speed ram"
        } else if closing_contact && order.head_on() {
            "SUV head-on approach"
        } else if closing_contact {
            "Closing for contact"
        } else {
            "Pursuing"
        };
        if close_pursuit.is_some() || rejoining {
            self.road_speed = None;
            if let Some((_, speed)) = close_pursuit {
                limit = speed.min(tactical_limit);
            } else {
                let cap = offroad_cap(&mut self.offroad_speed);
                limit = offroad_turn_speed(state.velocity, heading, limit.min(cap));
            }
        } else {
            self.offroad_speed = None;
            let road_speed = self.road_speed.get_or_insert(RoadSpeed {
                request: state.speed.max(0.),
                previous: state.speed,
                elapsed: 0.,
            });
            road_speed.elapsed += dt;
            if think {
                let capability = unit.acceleration.map_or_else(
                    || unit.launch_acceleration(state.gear),
                    |curve| curve.at(road_speed.request.max(state.speed)),
                );
                // 0x422080 applies the cop's driving gain before the grade
                // correction. The cop's +0xcc = 1 picks the unit scale table endpoint.
                let capability = capability * unit.speed_gains[1] - 9.81 * (pose * Vec3::NEG_Z).y;
                road_speed.update(state.speed, limit, capability.max(0.));
            }
            // Open the throttle immediately on an unobstructed getaway.
            road_speed.request = road_speed.request.max(chase_speed).min(limit);
            limit = road_speed.request;
        }
        if close_pursuit.is_some() && self.close_yielding {
            self.mode = "Yielding";
        }
        let yielding_to_traffic = traffic_limit < limit;
        if yielding_to_traffic {
            self.mode = "Yielding";
            limit = traffic_limit;
        }
        if state.gear < 1 {
            if state.speed < -0.8 {
                return brake;
            }
            if !vehicle.request_native_gear(2) {
                return brake;
            }
        }
        #[cfg(test)]
        if let Some((_, speed)) = self.replay_command {
            limit = speed;
        }
        self.command_aim = Some(point);
        self.closing_contact = closing_contact;
        self.speed = limit;
        // Keep the navigator request observable independently of the
        // physical brake interlock. The mode reports the overridden pedal.
        if self.unsupported_ahead {
            self.mode = "Waiting for ground";
            return Input { steer, ..brake };
        }
        let pedal = self.pedals.step(limit, state.speed, dt);
        // A stale derivative from patrol braking must not cancel a clear launch.
        // At the straight-line ceiling cut only the added force. A little
        // overspeed from a downhill grade must not trigger pedal cycling.
        let hold_throttle = final_run && !yielding_to_traffic && !self.close_yielding
            && (limit >= state.speed - 0.5 || limit >= catchup::Pace::RAM.ceiling - 0.1);
        let pedal = if hold_throttle || chase_speed > state.speed + 3. && limit > state.speed + 3.
            && error.abs() < 0.32 && !self.close_yielding
        {
            1.
        } else {
            pedal
        };
        self.forward_pedal = self.forward_pedal.max(pedal);
        if pedal > 0. && !rejoining && !self.close_yielding
            && !yielding_to_traffic && vehicle.telemetry.grounded
            && !vehicle.telemetry.collided && !vehicle.telemetry.boundary_blocked
        {
            self.assist_mps2 = catchup.thrust(chase_speed.min(limit) - state.speed, error);
        }
        Input {
            steer,
            throttle: pedal.max(0.),
            brake: (-pedal).max(0.),
            ..Default::default()
        }
    }
}

// Validate the actual gap each physics tick, even if another officer is
// supplying the radio fix. Aim just beyond the rear bumper to keep the
// steering stable as the gap shrinks. A full second of lead would put
// the aim several car lengths beyond the impact at highway speed.
fn fast_ram_aim(state: State, target: State, world: &nfsmw_vehicle::CollisionWorld) -> Option<Vec3> {
    let delta = target.position - state.position;
    let axis = target.velocity.with_y(0.).try_normalize()?;
    let gap = delta.dot(axis);
    let nose = forward(state.yaw);
    if gap < 1. || gap > 108. || nose.dot(axis) < 0.82 || delta.dot(nose) < 1.
        || delta.dot(axis.cross(Vec3::Y)).abs() > (2.2 + 0.09 * gap).min(5.7)
        || !pursuit_visible(world, state.position, target.position)
        || world.ground_height(state.position.lerp(target.position, 0.5), 1.5, 1.5).is_none()
    {
        return None;
    }
    let closing = (state.velocity - target.velocity).dot(axis);
    let lead = ((gap - 4.5) / closing.max(1.)).clamp(0.08, 0.2);
    Some(target.position - axis * 1.65 + target.velocity * lead)
}

#[test]
fn fast_ram_aim_requires_clear_ground_and_a_target_still_ahead() {
    use nfsmw_vehicle::{CollisionWorld, Triangle};
    let cop = State { position: Vec3::ZERO, velocity: Vec3::NEG_Z * 90., speed: 90.,
        ..crate::police_prediction::tests::car() };
    let mut target = State { position: Vec3::NEG_Z * 10., velocity: Vec3::NEG_Z * 60., speed: 60., ..cop };
    let road = Triangle::new(Vec3::new(-15., 0., -30.), Vec3::Z * 12., Vec3::new(15., 0., -30.));
    let wall = Triangle::new(Vec3::new(-8., -2., -5.), Vec3::new(8., -2., -5.), Vec3::new(0., 5., -5.));
    let open = CollisionWorld::new(vec![road]).unwrap();
    let aim = fast_ram_aim(cop, target, &open).unwrap();
    assert!((-22.0..-10.0).contains(&aim.z));
    assert!(fast_ram_aim(cop, target, &CollisionWorld::new(vec![road, wall]).unwrap()).is_none());
    target.position.z = -80.;
    assert!(fast_ram_aim(cop, target, &open).is_none());
    target.position.z = 5.;
    assert!(fast_ram_aim(cop, target, &open).is_none());
}

fn closing_request(state: State, target: State, ceiling: f32, curvature: f32) -> f32 {
    let nose = forward(state.yaw);
    let delta = (target.position - state.position).with_y(0.);
    let gap = nose.dot(delta);
    let escape = target.velocity.with_y(0.);
    let pace = nose.dot(escape);
    if gap < 10. || gap < 0.9 * delta.length() || pace < 5.
        || pace < 0.8 * escape.length() || target.angular_velocity.y.abs() > 0.55
    {
        return 0.;
    }
    // Leave a car length to match speed. Reduce the extra speed as the
    // gap closes, and respect the next bend even in direct pursuit.
    let surplus = (10. * (gap - 5.5)).sqrt();
    (pace + surplus).min(ceiling).min(curvature_speed(curvature, ceiling, 1.05))
}

#[test]
fn closing_speed_follows_the_gap_and_backs_off_before_turns() {
    let cop = crate::police_prediction::tests::car();
    let target = State { position: cop.position - Vec3::Z * 35., ..cop };
    let request = |target, curve| closing_request(cop, target, 55., curve);
    assert!(request(target, 0.) > target.speed + 15.);
    assert!(request(target, 0.06) < cop.speed);
    assert_eq!(closing_request(cop, target, 25., 0.), 25.);
    assert_eq!(request(State { position: cop.position + Vec3::Z * 20., ..target }, 0.), 0.);
    assert_eq!(request(State { velocity: -target.velocity, ..target }, 0.), 0.);
    assert_eq!(request(State { angular_velocity: Vec3::Y, ..target }, 0.), 0.);
}

fn passing_lane_clear(state: State, lane: Vec3, adjacent: Vec3, target_speed: f32,
    width: f32, obstacles: &[TrafficBody]) -> bool {
    let side = (adjacent - lane).with_y(0.).normalize_or_zero();
    let axis = side.cross(Vec3::Y);
    let axis = axis * axis.dot(forward(state.yaw)).signum();
    let mut slower = false;
    for car in obstacles {
        let delta = car.state.position - state.position;
        if delta.y.abs() > 3. { continue; }
        let along = delta.dot(axis);
        let relative = car.state.velocity.dot(axis) - state.velocity.dot(axis);
        let future = along + relative * 1.5;
        if along.max(future) < -10. || along.min(future) > 35. { continue; }
        let clearance = width + car.extent(side) + 0.5;
        let lateral = (car.state.position - adjacent).dot(side);
        let predicted = lateral + car.state.velocity.dot(side) * 1.5;
        if lateral.min(predicted) < clearance && lateral.max(predicted) > -clearance {
            return false;
        }
        let pace = car.state.velocity.dot(axis);
        let pass_distance = (state.speed * 1.6).clamp(30., 120.);
        slower |= along > -7. && along < pass_distance && pace > 0. && pace < target_speed
            && (car.state.position - lane).dot(side).abs() < clearance;
    }
    slower
}

struct RoadSpeed {
    request: f32,
    previous: f32,
    elapsed: f32,
}

impl RoadSpeed {
    // 0x428daf uses 1.5 + 0.5 * cop +0xcc. AIVehicleCopCar's
    // 0x4334e0 returns one, so the measured-acceleration weight is squared.
    fn update(&mut self, speed: f32, ceiling: f32, capability: f32) {
        let measured = (speed - self.previous) / self.elapsed;
        if self.request < ceiling {
            if measured < 0. && speed < self.request {
                self.request += (measured + capability).min(0.) * self.elapsed;
            }
            let fraction = if ceiling > 1e-6 {
                (self.request / ceiling).clamp(0., 1.)
            } else {
                0.
            };
            let rate = (capability - fraction * fraction * measured).clamp(0., capability);
            self.request += rate * self.elapsed;
        }
        self.request = self.request.clamp(0., ceiling);
        self.previous = speed;
        self.elapsed = 0.;
    }
}

// AIActionRam 0x413ab0 returns a relative command. Slot +0x3c takes a world point.
fn ram_aim(pursuer: Vec3, requested: Vec3, target_velocity: Vec3) -> Vec3 {
    let speed = target_velocity.length();
    let mut aim = requested + target_velocity;
    if speed > 0.01 {
        let direction = target_velocity / speed;
        aim += direction * (0.7 * (requested - pursuer).dot(direction));
    }
    aim
}

#[cfg(test)]
#[test]
fn ram_projects_only_the_velocity_axis() {
    let origin = Vec3::new(160., 12., -85.);
    let point = origin + Vec3::new(4., 1., -10.);
    assert_eq!(
        ram_aim(origin, point, Vec3::NEG_Z * 12.),
        point - Vec3::Z * 19.
    );
    assert_eq!(ram_aim(origin, point, Vec3::ZERO), point);
    assert_eq!(
        ram_aim(origin, point, Vec3::X * 0.01),
        point + Vec3::X * 0.01
    );
}

// 0x43ada0 constructs the cop's +0x744 filter with four slots and a 30.0 divisor.
#[derive(Default)]
struct PedalController {
    history: SignalHistory<4>,
    pedal: f32,
}

impl PedalController {
    fn step(&mut self, request: f32, speed: f32, dt: f32) -> f32 {
        let error = speed - request;
        let [_, integral, derivative] = self.history.sample(error, dt);
        self.pedal = if request < 0.5 || speed < -1. {
            -1.
        } else {
            (self.pedal - 0.4 * error - 0.1 * derivative - 0.01 * integral.clamp(-5., 5.))
                .clamp(-1., 1.)
        };
        self.pedal
    }
}

#[cfg(test)]
#[test]
fn pedal_filter_matches_original_ring_updates() {
    // tools/police-pedal-filter-oracle.js, including four-slot wrap and nonuniform dt.
    let mut filter = PedalController::default();
    for (index, (error, dt, elapsed, integral, derivative)) in [
        (-5., 0.125, 0.125, -0.3125, -40.),
        (-1., 0.125, 0.25, -0.6875, -4.),
        (-0.25, 0.125, 0.375, -0.765625, -0.6666667),
        (0., 0.125, 0.5, -0.78125, 0.),
        (0.5, 0.0625, 0.4375, -0.453125, 12.),
        (0.75, 0.1875, 0.5, 0.0390625, 4.3333335),
        (0.25, 0.125, 0.5, 0.1796875, 1.8333335),
        (0., 0.125, 0.5, 0.2109375, 0.8333335),
        (-0.25, 0.125, 0.5625, 0.1796875, -1.6666665),
    ]
    .into_iter()
    .enumerate()
    {
        filter.step(10., 10. + error, dt);
        assert_eq!(filter.history.count, (index + 1).min(4));
        assert_eq!(filter.history.sums[..2], [elapsed, integral]);
        assert!((filter.history.sums[2] / filter.history.count as f32 - derivative).abs() < 2e-6);
    }
    assert_eq!(filter.step(0.49, 0., 0.125), -1.);
}

// 0x407940 solves curvature * v² = 9.8 * (base + slope * v).
pub(crate) fn road_corner_speed(curvature: f32, [base, at_speed]: [f32; 2], max_speed: f32) -> f32 {
    let slope = 9.8 * (at_speed - base) / max_speed;
    let curvature = curvature.abs();
    if curvature * max_speed * max_speed <= 9.8 * at_speed {
        return max_speed;
    }
    // Rationalized positive root avoids cancellation for negative slope.
    19.6 * base / ((slope * slope + 39.2 * curvature * base).sqrt() - slope)
}

#[cfg(test)]
#[test]
fn road_corner_limit_uses_the_speed_dependent_tire_coefficient() {
    assert_eq!(road_corner_speed(0., [1., 1.4], 50.), 50.);
    assert!((road_corner_speed(-0.1, [1., 1.], 50.) - 98_f32.sqrt()).abs() < 1e-5);
    for high in [0.7, 1.4] {
        let speed = road_corner_speed(0.04, [1., high], 50.);
        let coefficient = 1. + (high - 1.) * speed / 50.;
        assert!((0.04 * speed * speed - 9.8 * coefficient).abs() < 1e-5);
    }
}

// Target-relative speed branch at 0x414376..0x4145bc. The native clamp
// applies its lower bound first, including when the ceiling is lower.
fn pursuit_speed(
    delta: Vec3,
    axis: Vec3,
    nose: Vec3,
    target_speed: f32,
    road_alignment: f32,
    ceiling: f32,
) -> f32 {
    let along = delta.dot(axis);
    let gain = if along > 0. { 0.2777778 } else { 0.5555556 };
    let following = (target_speed - along * gain).max(10. / 3.6).min(ceiling);
    let opposed = if along > 0. {
        (along * 0.1388889 - target_speed)
            .max(40. / 3.6)
            .min(ceiling)
    } else {
        ceiling
    };
    let facing = (nose.dot(axis) + 0.5).clamp(0., 1.);
    let near_speed = opposed + (following - opposed) * facing;
    let across = (delta - axis * along).length() * 2.5;
    let longitudinal = if along > 0. { along * 0.5 } else { along };
    let distance = longitudinal.hypot(across);
    let weight =
        (1. - (distance - 150.) / 150.).clamp(0., 1.) * (road_alignment + 0.2).clamp(0., 1.);
    (ceiling + (near_speed - ceiling) * weight).clamp(0., ceiling)
}

#[cfg(test)]
#[test]
fn road_pace_uses_separation_heading_and_projection_agreement() {
    let pace = |along, lateral, nose, alignment| {
        pursuit_speed(
            Vec3::Z * along + Vec3::X * lateral,
            Vec3::Z,
            nose,
            20.,
            alignment,
            60.,
        )
    };
    assert!((pace(-18., 0., Vec3::Z, 1.) - 30.).abs() < 1e-5);
    assert!((pace(18., 0., Vec3::Z, 1.) - 15.).abs() < 1e-5);
    assert!((pace(18., 0., Vec3::NEG_Z, 1.) - 40. / 3.6).abs() < 1e-5);
    assert!((pace(-18., 0., Vec3::Z, 0.) - 54.).abs() < 1e-5);
    assert_eq!(pace(0., 120., Vec3::Z, 1.), 60.);
}

#[derive(Default)]
struct Intercept {
    direction: Vec3,
    elapsed: f32,
}

impl Intercept {
    fn track(&mut self, command: Vec3, velocity: Vec3, lateral: f32, dt: f32) -> Vec3 {
        let speed = velocity.with_y(0.).length();
        let desired = command.with_y(0.).normalize_or_zero();
        let last = self.direction;
        // Only bridge a discontinuity while closing at highway speed.
        // Release on deceleration, alignment, or after one prediction horizon.
        if speed < FAST_INTERCEPT || command.length() < speed
            || velocity.dot(desired) > speed * 30_f32.to_radians().cos()
            || last.dot(velocity) < 0.5 * speed
        {
            self.direction = desired;
            self.elapsed = 0.;
            return command;
        }
        self.elapsed += dt;
        if self.elapsed > 1. {
            self.direction = desired;
            return command;
        }
        let angle = last.cross(desired).y.atan2(last.dot(desired));
        let step = lateral * dt / speed;
        self.direction = Quat::from_rotation_y(angle.clamp(-step, step)) * last;
        self.direction * speed
    }
}

// 0x427040 limits course changes relative to velocity, using command
// magnitude as the divisor. Chassis and traffic limits are already applied.
fn offroad_turn_speed(velocity: Vec3, command: Vec3, requested: f32) -> f32 {
    let speed = velocity.length();
    if speed <= 0.1 || requested <= 0.1 {
        return requested;
    }
    let turn = 1. - (velocity.dot(command) / speed).clamp(-1., 1.);
    requested.min((125.00001 - turn * speed * 263.88892 / requested).max(11.111112))
}

fn use_forward_projection(velocity: Vec3, aim_delta: Vec3) -> bool {
    let speed = velocity.length();
    speed > 11.111112 && velocity.dot(aim_delta) < -0.3 * speed * aim_delta.length()
}

fn close_pursuit_eligible(distance: f32, target_road_offset: f32, relative_velocity: Vec3) -> bool {
    distance <= 60. + target_road_offset && relative_velocity.length() <= 38.88889
}

fn blocking_wall(nose: Vec3, offset: Vec3, normal: Vec3, separation: f32) -> bool {
    separation <= 0. && normal.y.abs() < 0.55 && normal.dot(nose) < -0.45 && offset.dot(nose) > 0.
}

#[test]
fn immediate_recovery_requires_frontal_contact() {
    let nose = Vec3::Z;
    let front = nose * 2. + Vec3::X;
    assert!(blocking_wall(nose, front, -nose, 0.));
    assert!(!blocking_wall(nose, front, -nose, 0.05)); // speculative hit
    assert!(!blocking_wall(nose, -front, -nose, 0.)); // rear corner
    assert!(!blocking_wall(nose, front, Vec3::new(0.96, 0., -0.28), 0.)); // scrape
    assert!(!blocking_wall(nose, front, Vec3::new(0., 0.8, -0.6), 0.)); // slope
}

pub(crate) fn bumper_clearance(
    world: &nfsmw_vehicle::CollisionWorld,
    body: Vec3,
    direction: Vec3,
    width: f32,
    extent: f32,
    reach: f32,
) -> f32 {
    let side = direction.cross(Vec3::Y) * width;
    [Vec3::ZERO, side, -side].into_iter().filter_map(|offset| {
        let origin = body + offset;
        world.wall_segment_hit(origin, origin + direction * (extent + reach))
            .map(|(distance, _)| distance - extent)
    }).fold(f32::INFINITY, f32::min)
}

pub(crate) fn rear_vehicle_gap(
    state: State,
    width: f32,
    length: f32,
    obstacles: &[TrafficBody],
) -> f32 {
    let forward = forward(state.yaw);
    let side = forward.cross(Vec3::Y);
    obstacles.iter().filter_map(|&other| {
        let delta = other.state.position - state.position;
        let along = delta.dot(forward);
        (delta.y.abs() < 2.5 && along > 0.
            && delta.dot(side).abs() < width + other.extent(side))
            .then(|| along - length - other.extent(forward))
    }).fold(f32::INFINITY, f32::min)
}

#[cfg(test)]
#[test]
fn pass_requires_a_slower_car_and_clear_lane_through_merge() {
    use nfsmw_vehicle::{CollisionWorld, Triangle};
    let world = CollisionWorld::new(vec![Triangle::new(
        Vec3::new(-10., 0., -10.), Vec3::new(0., 0., 10.), Vec3::new(10., 0., -10.),
    )]).unwrap();
    let mut own = Vehicle::spawn(&world, Vec3::ZERO, std::f32::consts::PI).unwrap().state;
    own.velocity = Vec3::Z * 14.;
    let lane = Vec3::Z * 15.;
    let adjacent = lane + Vec3::X * 4.;
    let mut slow = TrafficBody {
        state: own, half_length: 2.4, half_width: 1., lane: None, blocked: false,
    };
    slow.state.position = lane;
    let clear = |cars: &[TrafficBody]| passing_lane_clear(own, lane, adjacent, 16., 1., cars);
    assert!(!clear(&[]));
    assert!(clear(&[slow]));
    let mut closing = slow;
    closing.state.position = adjacent - Vec3::Z * 35.;
    closing.state.velocity = Vec3::Z * 28.;
    assert!(!clear(&[slow, closing]));
    slow.state.velocity = Vec3::Z * 18.;
    assert!(!clear(&[slow]));
    own.speed = 68.;
    own.velocity = Vec3::Z * own.speed;
    slow.state.position = Vec3::Z * 85.;
    assert!(passing_lane_clear(own, lane, adjacent, 60., 1., &[slow]));
    closing.state.position = Vec3::Z * 80. + Vec3::X * 4.;
    assert!(!passing_lane_clear(own, lane, adjacent, 60., 1., &[slow, closing]));
}

#[cfg(test)]
#[test]
fn recovery_uses_bumper_gap_instead_of_forward_traffic_buffer() {
    use nfsmw_vehicle::{CollisionWorld, Triangle};
    let world = CollisionWorld::new(vec![Triangle::new(
        Vec3::new(-10., 0., -10.),
        Vec3::new(0., 0., 10.),
        Vec3::new(10., 0., -10.),
    )]).unwrap();
    let rear = Vehicle::spawn(&world, Vec3::ZERO, std::f32::consts::PI).unwrap().state;
    let blocker = TrafficBody {
        state: State {
            position: forward(rear.yaw) * 5.5,
            ..rear
        },
        half_length: 2.4,
        half_width: 1.,
        lane: None,
        blocked: true,
    };
    assert!(crate::npc_motion::obstacle_speed(rear, 1., 2.4, &[blocker]) < 3.);
    assert!((rear_vehicle_gap(rear, 1., 2.4, &[blocker]) - 0.7).abs() < 1e-4);
}

fn recovery_heading(
    world: &nfsmw_vehicle::CollisionWorld,
    body: Vec3,
    nose: Vec3,
    width: f32,
    length: f32,
    aim: Vec3,
    normal: Option<Vec3>,
) -> Vec3 {
    let Some(normal) = normal else { return aim };
    let tangent = normal.cross(Vec3::Y).normalize_or_zero();
    let direction = [tangent, -tangent].into_iter().max_by(|a, b| {
        let score = |direction: Vec3| {
            let rear = (-nose - direction).normalize_or_zero();
            bumper_clearance(world, body, rear, width, length, length).min(length)
                + direction.dot((aim - body).normalize_or_zero()) * width
        };
        score(*a).total_cmp(&score(*b))
    }).unwrap();
    body + direction * length
}

// 0x408810 rejects occluders before the squared 0.5 m² endpoint tolerance.
fn pursuit_visible(world: &nfsmw_vehicle::CollisionWorld, start: Vec3, end: Vec3) -> bool {
    let distance = start.distance(end);
    let lift = Vec3::Y * 0.5;
    distance <= 200.
        && world
            .wall_segment_hit(start + lift, end + lift)
            .is_none_or(|(hit, _)| (distance - hit).powi(2) <= 0.5)
}

// 0x412310 casts along the current velocity. A wall contributes a request
// along its normal in proportion to squared approach speed / hit distance.
fn pursuit_wall_avoidance(
    world: &nfsmw_vehicle::CollisionWorld,
    origin: Vec3,
    velocity: Vec3,
) -> Vec3 {
    let speed = velocity.length();
    if speed < 2. {
        return Vec3::ZERO;
    }
    let end = origin + velocity / speed * (speed + 10.).min(80.);
    let Some((distance, normal)) = world.wall_segment_hit(origin, end) else {
        return Vec3::ZERO;
    };
    let approach = -velocity.dot(normal);
    if approach <= 0. {
        return Vec3::ZERO;
    }
    normal * (2.777778 * (approach / distance).powi(2))
}

// 0x427040 combines the avoidance sources after applying the capability cap.
fn apply_pursuit_avoidance(command: Vec3, avoidance: Vec3) -> Vec3 {
    let opposed = -avoidance.dot(command.normalize_or_zero());
    if opposed <= 0.0001 {
        return command + avoidance;
    }
    let retained = ((9.722222 - opposed) * 0.144).clamp(0., 1.);
    let projection = avoidance * (command.dot(avoidance) / avoidance.length_squared());
    command - projection * (1. - retained) + avoidance
}

// 0x406b70 evaluates approach speeds against opposing road-edge normals.
fn pursuit_edge_avoidance(side: Vec3, left: f32, right: f32, velocity: Vec3) -> Vec3 {
    let lateral = velocity.dot(side);
    let pressure = |clearance: f32, approach: f32| {
        let distance = (clearance + 1.).max(0.1);
        ((2. * approach.max(0.).powi(2) + 0.5) / distance.powi(2)).min(27.777779)
    };
    side * (pressure(left, -lateral) - pressure(right, lateral))
}

#[test]
fn pursuit_wall_sensor_changes_command_before_contact() {
    use nfsmw_vehicle::{CollisionWorld, Triangle};
    let world = CollisionWorld::new(vec![Triangle::new(
        Vec3::new(-5., 0., 10.),
        Vec3::new(0., 6., 10.),
        Vec3::new(5., 0., 10.),
    )])
    .unwrap();
    let origin = Vec3::Y;
    let toward = Vec3::Z * 20.;
    let avoidance = pursuit_wall_avoidance(&world, origin, toward);
    assert!((avoidance.z + 11.111112).abs() < 1e-4);
    let corrected = apply_pursuit_avoidance(Vec3::new(5., 0., 20.), avoidance);
    assert_eq!(corrected.x, 5.);
    assert!(corrected.z < 0.);
    assert_eq!(pursuit_wall_avoidance(&world, origin, -toward), Vec3::ZERO);
}

// 0x420400 produces a velocity command. Distance error perpendicular to
// the road is preserved; only the along-road component takes the gap gain.
fn close_pursuit_vector(
    gap: Vec3,
    tangent: Vec3,
    target_velocity: Vec3,
    delayed_speed: f32,
    velocity_mix: f32,
) -> Vec3 {
    let road_velocity = tangent * delayed_speed;
    let observed_velocity = target_velocity.try_normalize().unwrap_or(Vec3::ZERO) * delayed_speed;
    let mut correction = gap;
    let distance = gap.length();
    if distance > 1e-5 && road_velocity.length() >= 1e-5 {
        let weight = ((gap.dot(tangent) / distance * 10.).clamp(-1., 1.) + 1.) * 0.5;
        let rear_gain = ((delayed_speed * 0.2).max(5.555556) / distance).min(1.);
        let gain = rear_gain + (1.8 - rear_gain) * weight;
        correction += tangent * (gap.dot(tangent) * (gain - 1.));
    }
    correction + road_velocity.lerp(observed_velocity, velocity_mix)
}

#[cfg(test)]
#[test]
fn close_pursuit_uses_relative_velocity_and_along_road_correction() {
    assert!(close_pursuit_eligible(62., 2., Vec3::X * 38.88889));
    assert!(!close_pursuit_eligible(62.1, 2., Vec3::ZERO));
    assert!(!close_pursuit_eligible(10., 2., Vec3::Z * 39.));
    let gap = Vec3::new(10., 0., 2.);
    let pursuit = close_pursuit_vector(gap, Vec3::X, Vec3::Z * 30., 20., 0.25);
    assert!(pursuit.abs_diff_eq(Vec3::new(33., 0., 7.), 1e-5));
    let rear = close_pursuit_vector(-50. * Vec3::X, Vec3::X, Vec3::X * 20., 20., 0.);
    assert!((rear.x - (20. - 5.555556)).abs() < 1e-5);
    assert_eq!(close_pursuit_vector(gap, Vec3::X, Vec3::ZERO, 0., 0.), gap);
}

#[cfg(test)]
#[test]
fn close_pursuit_visibility_allows_a_hit_at_the_destination() {
    use nfsmw_vehicle::{CollisionWorld, Triangle};
    let wall = Triangle::new(
        Vec3::new(-5., -3., -5.),
        Vec3::new(5., -3., -5.),
        Vec3::new(0., 5., -5.),
    );
    let world = CollisionWorld::new(vec![wall]).unwrap();
    assert!(pursuit_visible(&world, Vec3::ZERO, Vec3::NEG_Z * 5.5));
    assert!(!pursuit_visible(&world, Vec3::ZERO, Vec3::NEG_Z * 6.));
    assert!(pursuit_visible(&world, Vec3::ZERO, Vec3::X * 200.));
    assert!(!pursuit_visible(&world, Vec3::ZERO, Vec3::X * 201.));
}

#[cfg(test)]
#[test]
fn rearward_road_aim_switches_only_when_traveling_fast() {
    assert!(use_forward_projection(Vec3::X * 12., Vec3::NEG_X));
    assert!(!use_forward_projection(Vec3::X * 11.111112, Vec3::NEG_X));
    assert!(!use_forward_projection(Vec3::X * 12., Vec3::Z));
    assert!(!use_forward_projection(Vec3::X * 12., Vec3::X));
    assert!(!use_forward_projection(Vec3::X * 12., Vec3::ZERO));
}

fn native_speed_request(request: f32, speed: f32, cap: f32, acceleration: f32, dt: f32) -> f32 {
    let mut request = request;
    let difference = request - speed;
    let curve = difference * f32::from_bits(0x3f3851eb);
    if speed <= 0. {
        if difference < 0. {
            request += difference * (curve * curve * dt).max(-1.);
        }
        (acceleration * dt - request.min(speed)).min(cap)
    } else {
        if difference > 0. {
            request -= difference * (curve * curve * dt).min(1.);
        }
        (request.max(speed) + acceleration * dt).min(cap)
    }
}

#[cfg(test)]
#[test]
fn speed_request_matches_original_runtime_samples() {
    for (args, expected) in [
        ([0., 10., 50., 4., 0.125], 10.5),
        ([25., 10., 70., 4., 0.125], 10.5),
        ([41., 16., 70., 4., 0.125], 16.5),
        ([40., 22., 21., 4., 0.125], 21.),
        ([12., 12., 12., 4., 0.125], 12.),
        ([8., -4., 40., 3., 0.125], 4.375),
        ([-7., -4., 40., 3., 0.125], 9.124599),
        ([0., 0., 30., 4., 0.125], 0.5),
        ([45., 15., 80., 1., 0.25], 15.25),
    ] {
        let [request, speed, cap, acceleration, dt] = args;
        let actual = native_speed_request(request, speed, cap, acceleration, dt);
        assert!(
            (actual - expected).abs() < 2e-6,
            "{args:?}: {actual} vs {expected}"
        );
    }
}

#[cfg(test)]
#[test]
#[ignore = "requires locally retained REA pursuit capture"]
fn synchronized_close_commands() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/police-followup/m8-architecture-evidence.json");
    let bundle: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let record = bundle["records"].as_array().unwrap().iter().find(|r| {
        r["evidence_id"] == "ev_119254e8fcc08c2520e70cbc78d5702440ce2214cd2408a42ed909a56a387e8d"
    }).unwrap();
    let mut count = 0;
    let mut floors = 0;
    for message in record["normalized_result"]["messages"].as_array().unwrap() {
        for row in message["payload"]["events"].as_array().into_iter().flatten() {
            if row["kind"] != "closeCommand" {
                continue;
            }
            let vector = |name: &str| {
                let [x, y, z]: [f32; 3] = serde_json::from_value(row[name].clone()).unwrap();
                Vec3::new(z, y, x)
            };
            let corrected = apply_pursuit_avoidance(
                vector("clippedCommand"),
                vector("wallAvoidance") + vector("edgeAvoidance") + vector("neighbourAvoidance"),
            );
            let direction = corrected.normalize_or_zero();
            let speed = offroad_turn_speed(vector("velocity"), direction, corrected.length());
            let expected = row["currentRequest"].as_f64().unwrap() as f32;
            let aim = vector("pos") + direction * speed;
            assert!((speed - expected).abs() < 0.001, "{row}");
            assert!(aim.distance(vector("currentAim")) < 0.002, "{row}");
            count += 1;
            floors += usize::from(speed == 11.111112);
        }
    }
    assert_eq!((count, floors), (860, 21));
}

#[cfg(test)]
#[test]
fn replay_live_original_pursuit_controls() {
    let requests =
        include_str!("../../../analysis/rockport-engine/police-pursuit/original-speed-request.csv");
    let mut max_request_error = 0.0_f32;
    for row in requests.lines().skip(1) {
        let columns: Vec<_> = row.split(',').collect();
        assert_eq!(columns[1], "0x27304"); // return site in AIActionPursuitOffRoad
        let values: Vec<f32> = columns[2..].iter().map(|v| v.parse().unwrap()).collect();
        let [initial, speed, cap, acceleration, dt, observed] = values[..] else {
            panic!("incomplete native request row {row}")
        };
        let actual = native_speed_request(initial, speed, cap, acceleration, dt);
        max_request_error = max_request_error.max((actual - observed).abs());
        assert!((actual - observed).abs() < 1e-5, "{row} returned {actual}");
    }
    assert_eq!(requests.lines().skip(1).count(), 32);

    let pedals =
        include_str!("../../../analysis/rockport-engine/police-pursuit/original-pedals.csv");
    let mut filter = PedalController::default();
    let mut verified = 0;
    let mut max_pedal_error = 0.0_f32;
    for row in pedals.lines().skip(1) {
        let columns: Vec<_> = row.split(',').collect();
        if columns[1] != "0x492480" {
            continue;
        }
        let frame: usize = columns[2].parse().unwrap();
        let values: Vec<f32> = columns[3..].iter().map(|v| v.parse().unwrap()).collect();
        let [speed, request, dt, alternate, before, observed] = values[..] else {
            panic!("incomplete native pedal row {row}")
        };
        assert_eq!(alternate, 0.);
        // Capture began in motion. Four prior frames fill the native history.
        if frame <= 4 {
            filter.pedal = before;
        }
        let actual = filter.step(request, speed, dt);
        if frame >= 4 {
            verified += 1;
            max_pedal_error = max_pedal_error.max((actual - observed).abs());
            assert!((actual - observed).abs() < 1e-4, "{row} returned {actual}");
        }
    }
    assert_eq!(verified, 20);
    eprintln!("Maximum speed-request error {max_request_error} m/s, pedal error {max_pedal_error}");
}
