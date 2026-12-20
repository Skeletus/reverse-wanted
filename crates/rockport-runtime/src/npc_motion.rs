//! Reduced vehicle motion for NPC simulation.

pub(crate) fn detection_range(speed: f32) -> f32 {
    12. + speed.max(0.) * 2.
}

use glam::Vec3;
use nfsmw_render::DrivingInput;
use nfsmw_vehicle::{CollisionWorld, State};
use rockport_assets::vehicles::{Drivetrain, PursuitAcceleration};
use rockport_world::navigation::{Network, Route};

#[derive(Clone, Copy)]
pub(crate) struct TrafficBody {
    pub state: State,
    pub half_length: f32,
    pub half_width: f32,
    pub lane: Option<u32>,
    pub blocked: bool,
}

impl TrafficBody {
    // Predict a crossing of the two forward rays. Heading separates passing
    // traffic from crossing traffic even while one participant waits.
    fn crossing(delta: Vec3, forward: Vec3, other: Vec3) -> Option<(f32, f32)> {
        let determinant = forward.cross(other).y;
        if determinant.abs() < 0.5 || delta.y.abs() > 2.5 {
            return None;
        }
        let ours = delta.cross(other).y / determinant;
        let theirs = delta.cross(forward).y / determinant;
        (ours > 0.).then_some((ours, theirs))
    }

    pub(crate) fn extent(self, direction: Vec3) -> f32 {
        let forward = nfsmw_vehicle::forward(self.state.yaw);
        forward.dot(direction).abs() * self.half_length
            + forward.cross(Vec3::Y).dot(direction).abs() * self.half_width
    }
}

pub(crate) fn obstacle_speed(state: State, width: f32, length: f32, bodies: &[TrafficBody]) -> f32 {
    let forward = nfsmw_vehicle::forward(state.yaw);
    let side = forward.cross(Vec3::Y);
    let range = detection_range(state.speed);
    bodies.iter().filter_map(|&other| {
        let delta = other.state.position - state.position;
        let along = delta.dot(forward);
        if delta.y.abs() > 2.5 || along <= 0. || along > range {
            return None;
        }
        if delta.dot(side).abs() < width + other.extent(side) + 0.35 {
            let gap = (along - length - other.extent(forward) - 1.5).max(0.);
            let speed = other.state.velocity.dot(forward).max(0.);
            return Some((speed * speed + 7. * gap).sqrt().min(speed + gap * 0.7));
        }
        let heading = nfsmw_vehicle::forward(other.state.yaw);
        let (ours, theirs) = TrafficBody::crossing(delta, forward, heading)?;
        let eta = ours / state.speed.max(5.);
        let crossing = theirs / other.state.speed.max(0.1);
        (ours < range && theirs >= -other.half_length
            && (theirs < other.half_length || (eta - crossing).abs() < 1.))
            .then(|| (7. * (ours - length - other.half_width - 2.).max(0.)).sqrt())
    }).fold(f32::INFINITY, f32::min)
}

pub(crate) struct CivilianDriver {
    pub definition: rockport_assets::vehicles::Definition,
    pub trailer: Option<Box<crate::traffic_trailer::TrailerRig>>,
    pub wheel_meshes: std::sync::Arc<[(usize, usize, [f32; 3])]>,
    pub autonomous: bool,
    pub target: Option<RouteTarget>,
    pub controls: DrivingInput,
    pub applied: DrivingInput,
    pub route: RouteFollower,
    pub drivetrain: Drivetrain,
    pub acceleration: PursuitAcceleration,
    pub mass: f32,
    pub radius: f32,
    pub wheelbase: f32,
    pub half_width: f32,
    pub half_length: f32,
    pub height: f32,
    pub inertia_per_kg: Vec3,
    pub local_com: Vec3,
    pub crash_wheels: std::sync::Arc<[crate::traffic_grounds::CrashWheel]>,
    pub collision_shapes: std::sync::Arc<[nfsmw_vehicle::static_collision::Primitive]>,
    pub timer: f32,
    pub reverse_time: f32,
    pub target_speed: f32,
    pub obstacle: Option<(u32, u32, u32)>,
    pub initial: State,
    pub lead: Option<Vec3>,
    pub yielding: bool,
    pub adjacent: bool,
    pub incident: f32,
    pub reroutes: u32,
    pub reroute_delay: f32,
    pub navigation: Option<(std::sync::Arc<Network>, u32, RouteFollower)>,
}

/// Reduced traffic motion at 0x422b23 accepts ground normals with Y >=
/// 0.707 (0x891058). Keep our steering yaw and solve the other two YXZ
/// angles so that the car's up axis follows the road, including its bank.
pub(crate) fn road_angles(yaw: f32, normal: Vec3) -> (f32, f32) {
    if normal.y < 0.707 {
        return (0., 0.);
    }
    let local = glam::Quat::from_rotation_y(-yaw) * normal;
    (local.z.atan2(local.y), -local.x.clamp(-1., 1.).asin())
}

fn road_support(world: &CollisionWorld, point: Vec3, forward: Vec3) -> Option<(f32, Vec3)> {
    if !world.resident_at(point) {
        return None;
    }
    if let Some(hit) = world.ground_height_and_normal(point, 1.1, 1.8) {
        return Some(hit);
    }
    // Lane 3842 has a centimetre-scale strip gap between flat surfaces
    // differing by 6 mm. Require support on BOTH sides of the missing
    // sample, with the two planes agreeing at the car's center.
    let offset = forward * 0.10;
    let sample = |delta: Vec3| {
        let probe = point + delta;
        if !world.resident_at(probe) {
            return None;
        }
        let (height, normal) = world.ground_height_and_normal(probe, 0.2, 0.2)?;
        (normal.y >= 0.707).then(|| (height + delta.dot(normal) / normal.y, normal))
    };
    let (back, a) = sample(-offset)?;
    let (front, b) = sample(offset)?;
    (a.dot(b) >= 0.995 && (front - back).abs() <= 0.02)
        .then(|| ((front + back) * 0.5, (a + b).normalize()))
}

fn publish_ground_motion(
    state: &mut State,
    position: Vec3,
    yaw: f32,
    speed: f32,
    normal: Vec3,
    dt: f32,
) {
    // 0x422ce9..0x422d31 publishes position separately from direction ×
    // speed. A height correction at a seam must never become crash momentum.
    state.position = position;
    state.angular_velocity = Vec3::Y * ((yaw - state.yaw) / dt);
    state.yaw = yaw;
    (state.pitch, state.roll) = road_angles(yaw, normal);
    let (rise, run) = state.pitch.sin_cos();
    state.velocity = (nfsmw_vehicle::forward(yaw) * run + Vec3::Y * rise) * speed;
    state.speed = speed;
}

fn roll_wheels(state: &mut State, radius: f32, dt: f32) {
    let angle = state.speed * dt / radius;
    for rotation in &mut state.wheel_rotations {
        *rotation = (*rotation + angle).rem_euclid(std::f32::consts::TAU);
    }
}

impl CivilianDriver {
    pub fn step(
        &mut self,
        state: &mut State,
        world: &CollisionWorld,
        input: DrivingInput,
        vehicles: &[TrafficBody],
        dt: f32,
    ) -> bool {
        let forward = nfsmw_vehicle::forward(state.yaw);
        self.incident = (self.incident - dt).max(0.);
        self.reroute_delay = (self.reroute_delay - dt).max(0.);
        if !self.autonomous {
            self.controls = input;
            self.reverse_time = 0.;
        } else {
            self.timer -= dt;
            if self.incident == 0. {
                self.reverse_time = (self.reverse_time - dt).max(0.);
            }
        }
        if self.autonomous && self.timer <= 0.00001 {
            self.timer += 0.1;
            let mut target = self.route.target(
                state.position - Vec3::Y * self.height,
                state.speed,
                self.half_length,
            );
            let side = forward.cross(Vec3::Y);
            let range = detection_range(state.speed);
            let slow_ahead = vehicles.iter().any(|other| {
                let delta = other.state.position - state.position;
                let ahead = delta.dot(forward);
                ahead > 3. && ahead < range && delta.y.abs() < 2.5
                    && delta.dot(side).abs() < self.half_width + other.extent(side)
                    && (other.blocked || other.state.velocity.dot(forward) + 3. < state.speed)
            });
            if self.reroute_delay == 0. && !self.adjacent && !(target.adjacent.is_some() && slow_ahead) {
                if let Some((network, goal, _)) = &self.navigation {
                    if let Some(blocked) = vehicles.iter().filter(|other| {
                        let delta = other.state.position - state.position;
                        other.blocked && delta.y.abs() < 2.5 && delta.dot(forward) > 0.
                            && delta.length_squared() < 80. * 80.
                    }).filter_map(|other| other.lane).find(|lane| {
                        *lane / 2 != target.lane / 2 && self.route.has_remaining_lane(*lane)
                    }).and_then(|lane| u16::try_from(lane / 2).ok()) {
                        use rockport_world::navigation::{EventRouteState, NativeRouteOptions};
                        self.reroute_delay = 3.;
                        let options = NativeRouteOptions {
                            event: Some(EventRouteState {
                                closed_segments: [blocked].into(),
                                ..Default::default()
                            }),
                            ..Default::default()
                        };
                        if let Ok(Some(new_route)) = network.route_with_native_rules(target.lane, *goal, &options) {
                            let continuous = new_route.lanes.windows(2).all(|pair| {
                                crate::traffic_population::alignment(network, pair[0], pair[1])
                                    .is_some_and(|dot| dot >= -0.5)
                            });
                            if let Some(route) = RouteFollower::new(network, &new_route).filter(|_| continuous) {
                                self.route = route;
                                self.reroutes += 1;
                                target = self.route.target(state.position - Vec3::Y * self.height,
                                    state.speed, self.half_length);
                            }
                        }
                    }
                }
            }
            if let Some(adjacent) = target.adjacent {
                if !self.adjacent && slow_ahead && target.curvature < 0.035 {
                    let shift = (adjacent - state.position).dot(side);
                    self.adjacent = vehicles.iter().all(|other| {
                        let delta = other.state.position - state.position;
                        let ahead = delta.dot(forward);
                        delta.y.abs() > 2.5 || ahead < -10. || ahead > range
                            || (delta.dot(side) - shift).abs() > self.half_width + other.extent(side) + 0.4
                    }) && world.ground_height(adjacent, 1.5, 2.).is_some();
                }
                if self.adjacent {
                    target.point = adjacent;
                }
            } else {
                self.adjacent = false;
            }
            let bearing = target.point - state.position;
            let yaw_error = (forward.z * bearing.x - forward.x * bearing.z)
                .atan2(forward.z * bearing.z + forward.x * bearing.x);
            let predicted_turn = state.speed * state.steering_angle.tan() * 0.1 / self.wheelbase;
            // AIActionTraffic 0x411820 selects its speed class by the
            // maximum type-one lane count at either end of the segment.
            let road_limit = if target.road_lanes >= 4 {
                f32::from_bits(0x41c4b176)
            } else {
                f32::from_bits(0x417a5639)
            };
            let limit = curvature_speed(target.curvature, road_limit, 1.6)
                .min(((target.remaining - 0.75).max(0.) * 8.).sqrt());
            let limit = if yaw_error.abs() > 0.7 || target.offset > 3. {
                limit.min(5.)
            } else {
                limit
            };
            let lead = vehicles.iter().filter_map(|&other| {
                let delta = other.state.position - state.position;
                let ahead = delta.dot(forward);
                if ahead <= 0. || ahead > range || delta.y.abs() > 2.5
                    || delta.dot(side).abs() > self.half_width + other.extent(side) {
                    return None;
                }
                let gap = (ahead - self.half_length - other.extent(forward) - 2.).max(0.);
                Some((gap, other.state.velocity.dot(forward).max(0.), other.state.position))
            }).min_by(|a, b| a.0.total_cmp(&b.0));
            self.lead = lead.map(|(_, _, position)| position);
            let limit = lead.map_or(limit, |(gap, speed, _)| {
                limit.min(speed + gap / 1.5).min((speed * speed + 8. * gap).sqrt())
            });
            self.yielding = false;
            let limit = if let Some((stop_distance, position)) = vehicles.iter().filter_map(|other| {
                let (ours, theirs) = TrafficBody::crossing(
                    other.state.position - state.position,
                    forward,
                    nfsmw_vehicle::forward(other.state.yaw),
                )?;
                if ours > range || theirs < -other.half_length || theirs > detection_range(other.state.speed) {
                    return None;
                }
                let our_eta = ours / state.speed.max(4.);
                let their_eta = theirs / other.state.speed.max(4.);
                let from_right = (other.state.position - state.position).dot(side) > 0.;
                let occupied = theirs < other.half_length + 1.;
                let approaching = other.state.speed > 0.5 && their_eta + 0.5 < our_eta;
                let priority = from_right && their_eta < our_eta + 0.5;
                if !(occupied || approaching || priority) || their_eta > 2.5 {
                    return None;
                }
                let stop = (ours - self.half_length - other.half_width - 1.).max(0.);
                Some((stop, other.state.position))
            }).min_by(|a, b| a.0.total_cmp(&b.0)) {
                let crossing_limit = (8. * stop_distance).sqrt();
                if crossing_limit < limit {
                    self.lead = Some(position);
                    self.yielding = true;
                }
                limit.min(crossing_limit)
            } else {
                limit
            };
            self.controls = DrivingInput {
                steering: ((yaw_error - predicted_turn) * 1.5)
                    .clamp(self.controls.steering - 0.4, self.controls.steering + 0.4)
                    .clamp(-1., 1.),
                throttle: ((limit - state.speed) * 0.5).clamp(0., 1.),
                brake: ((state.speed - limit) * 0.35).clamp(0., 1.),
                ..DrivingInput::default()
            };
            if target.remaining < 1. && target.offset < 2. {
                self.controls = DrivingInput {
                    brake: 1.,
                    ..DrivingInput::default()
                };
            }
            self.target_speed = if self.controls.brake == 1. && target.remaining < 1. {
                0.
            } else {
                limit
            };
            self.target = Some(target);
        }
        let recovery = self.reverse_time > 0.;
        let mut controls = self.controls;
        if self.incident > 0. {
            controls.throttle = 0.;
            controls.brake = 1.;
        } else if recovery {
            let side = forward.cross(Vec3::Y);
            let rear_blocked = vehicles.iter().any(|&other| {
                let delta = other.state.position - state.position;
                let behind = -delta.dot(forward);
                behind > 0. && behind < self.half_length + other.extent(forward) + 3.
                    && delta.y.abs() < 2.5
                    && delta.dot(side).abs() < self.half_width + other.extent(side)
            });
            controls.throttle = if rear_blocked { 0. } else { 0.8 };
            controls.brake = if rear_blocked { 1. } else { 0. };
        }
        self.applied = controls;
        let train = &self.drivetrain;
        let forward_gears = train.ratios.len() - 2;
        let manual_reverse = !self.autonomous
            && ((state.gear < 0 && input.shift_delta <= 0)
                || (state.gear == 1 && state.speed.abs() < 0.25 && input.shift_delta < 0));
        let reversing = (recovery && self.incident == 0.) || manual_reverse;
        let gear = (state.gear.max(1) as usize).min(forward_gears);
        let ratio = |gear: usize| train.ratios[gear + 1] * train.final_drive;
        let rpm =
            |gear| state.speed.abs() * ratio(gear) * 60. / (std::f32::consts::TAU * self.radius);
        let gear = if !self.autonomous {
            (gear as i32 + i32::from(input.shift_delta) * i32::from(state.gear > 0))
                .clamp(1, forward_gears as i32) as usize
        } else if rpm(gear) > train.limiter_rpm * 0.85 && gear < forward_gears {
            gear + 1
        } else if gear > 1 && rpm(gear - 1) < train.limiter_rpm * 0.63 {
            gear - 1
        } else {
            gear
        };
        state.gear = if reversing { -1 } else { gear as i32 };
        state.engine_rpm = rpm(gear).clamp(train.idle_rpm, train.limiter_rpm);
        let speed = if self.autonomous && !recovery && self.incident == 0. {
            // Hold the launch speed until the first staggered decision.
            let request = self.target.map_or(state.speed, |_| self.target_speed);
            route_speed(state.speed, request, self.acceleration, dt)
        } else {
            // Manual driving, incident braking and wall recovery use pedals.
            let torque_index = state.engine_rpm / train.torque_domain_max_rpm
                * (train.torque_lb_ft.len() - 1) as f32;
            let lower = (torque_index as usize).min(train.torque_lb_ft.len() - 1);
            let upper = (lower + 1).min(train.torque_lb_ft.len() - 1);
            let torque = train.torque_lb_ft[lower]
                + (train.torque_lb_ft[upper] - train.torque_lb_ft[lower]) * torque_index.fract();
            let maximum = train.limiter_rpm * std::f32::consts::TAU * self.radius
                / (60. * ratio(forward_gears));
            let acceleration = torque * 1.35582 * ratio(gear) * train.efficiencies[gear + 1]
                / (self.radius * self.mass);
            let brake = if controls.handbrake { 1. } else { controls.brake };
            let current = state.speed.abs() * if reversing { 2. } else { 1. };
            let request = if recovery && self.incident == 0. {
                (current + (controls.throttle * acceleration - controls.brake * 8.) * dt)
                    .clamp(0., 6.)
            } else if manual_reverse {
                (current + (controls.throttle * acceleration - brake * 8. - 0.4) * dt)
                    .clamp(0., 8.)
            } else if brake > 0. {
                (current - brake * 8. * dt).max(0.)
            } else {
                (current + (controls.throttle * acceleration - 0.4) * dt).max(0.)
            };
            reduced_speed(current, request, acceleration, maximum, 1., dt, reversing)
        };
        let steering = controls.steering * if recovery { -0.48 } else { 0.48 };
        // Reverse entry and exit change the sign after the decision filter.
        let steering = if self.autonomous {
            let step = 3.84 * dt;
            steering.clamp(state.steering_angle - step, state.steering_angle + step)
        } else {
            steering
        };
        let yaw = state.yaw + speed * steering.tan() * dt / self.wheelbase;
        let direction = nfsmw_vehicle::forward(yaw);
        // Speed is measured along the road. Project the last supported
        // direction into XZ before querying the next surface.
        let next = state.position + direction * (state.pitch.cos() * speed * dt);
        let side = direction.cross(Vec3::Y);
        let nose = self.half_length * if speed < 0. { -1. } else { 1. };
        let old_nose = state.position + forward * nose;
        let new_nose = next + direction * nose;
        let extent = side.abs() * self.half_width + Vec3::splat(0.01);
        let walls = if old_nose.distance_squared(new_nose) > 1e-8 {
            world.static_triangles_near(
                old_nose.min(new_nose) - extent,
                old_nose.max(new_nose) + extent,
            )
        } else {
            Vec::new()
        };
        let obstruction = [-self.half_width, 0., self.half_width]
            .iter()
            .find_map(|&x| {
                let start = old_nose + side * x;
                let end = new_nose + side * x;
                walls.iter().find(|face| {
                    let t = face.triangle;
                    let ab = t.b - t.a;
                    let ac = t.c - t.a;
                    let normal = ab.cross(ac).normalize_or_zero();
                    if normal.y.abs() > 0.6 {
                        return false;
                    }
                    let delta = end - start;
                    let p = delta.cross(ac);
                    let det = ab.dot(p);
                    if det.abs() < 1e-7 {
                        return false;
                    }
                    let relative = start - t.a;
                    let q = relative.cross(ab);
                    let u = relative.dot(p) / det;
                    let v = delta.dot(q) / det;
                    let distance = ac.dot(q) / det;
                    u >= 0. && v >= 0. && u + v <= 1. && (0. ..=1.).contains(&distance)
                })
            });
        let obstructed = obstruction.is_some();
        if let Some(face) = obstruction {
            self.obstacle = Some((face.sector, face.resource, face.triangle_id));
        }
        let support = road_support(world, next - Vec3::Y * self.height, direction);
        if let Some((ground, normal)) = support.filter(|_| !obstructed) {
            let position = next.with_y(ground + self.height);
            publish_ground_motion(state, position, yaw, speed, normal, dt);
            state.steering_angle = steering;
            state.front_steering = [steering; 2];
            roll_wheels(state, self.radius, dt);
        } else {
            state.speed = 0.;
            state.velocity = Vec3::ZERO;
            state.angular_velocity = Vec3::ZERO;
            // Missing ground during streaming gives no evidence of a wall.
            if obstructed && world.resident_at(next) && self.autonomous && speed > 0. && self.incident == 0. {
                self.reverse_time = 1.1;
            }
        }
        obstructed
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TrafficDecision {
    pub vehicle_id: usize,
    pub mass_kg: f32,
    pub inertia: Vec3,
    pub local_com: Vec3,
    pub state: State,
    pub obstacle: Option<(u32, u32, u32)>,
    pub position: Vec3,
    pub forward: Vec3,
    pub lead: Option<Vec3>,
    pub yielding: bool,
    pub range: f32,
    pub target: Option<RouteTarget>,
    pub target_speed: f32,
    pub recovering: bool,
    pub incident: bool,
    pub adjacent: bool,
    pub reroutes: u32,
}

/// Geometry and targets shared by civilian and future AI drivers.
#[derive(Clone)]
pub struct RouteFollower {
    points: Vec<Vec3>,
    adjacent_points: Vec<Option<Vec3>>,
    distances: Vec<f32>,
    lane_counts: Vec<u8>,
    lanes: Vec<u32>,
    segment: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct RouteTarget {
    pub point: Vec3,
    pub adjacent: Option<Vec3>,
    pub remaining: f32,
    pub curvature: f32,
    pub offset: f32,
    pub road_lanes: u8,
    pub lane: u32,
}

pub(crate) struct BrakingProfile {
    pub spacing: f32,
    pub grip: f32,
    pub vertical_g: f32,
    pub ceiling: f32,
    pub deceleration: f32,
}

impl RouteFollower {
    pub(crate) fn points(&self) -> &[Vec3] {
        &self.points[self.segment..]
    }

    /// Maximum entry speed that leaves enough distance to slow for each bend.
    pub(crate) fn braking_preview(&self, remaining: f32, lookahead: f32, limits: BrakingProfile) -> f32 {
        let BrakingProfile { spacing, grip, vertical_g, ceiling, deceleration } = limits;
        debug_assert!(spacing > 0.);
        let progress = self.length() - remaining;
        let preview = lookahead.min(remaining);
        let mut limit = ceiling;
        let mut ahead = spacing;
        let mut before = self.sample(progress);
        let mut center = self.sample(progress + spacing);
        while ahead + spacing < preview {
            let after = self.sample(progress + ahead + spacing);
            let a = (center - before).with_y(0.).normalize_or_zero();
            let b = (after - center).with_y(0.).normalize_or_zero();
            let curvature = a.cross(b).length().atan2(a.dot(b)) / spacing;
            let mut corner = curvature_speed(curvature, ceiling, grip);
            if vertical_g.is_finite() {
                // The change of grade per metre also imposes a v²/r load.
                // A constant uphill or downhill slope needs no speed penalty.
                let vertical = ((after.y - center.y) - (center.y - before.y)) / (spacing * spacing);
                corner = corner.min(curvature_speed(vertical, ceiling, vertical_g));
            }
            limit = f32::min(limit, (corner * corner + 2. * deceleration * (ahead - spacing)).sqrt());
            before = center;
            center = after;
            ahead += spacing;
        }
        limit
    }

    pub fn new(network: &Network, route: &Route) -> Option<Self> {
        let mut points = Vec::new();
        let mut adjacent_points = Vec::new();
        let mut lane_counts = Vec::new();
        let mut lanes = Vec::new();
        for &id in &route.lanes {
            let count = network.native_edge_rules(id).map_or(0, |rule| {
                rule.departure_lanes
                    .unwrap_or(0)
                    .max(rule.arrival_lanes.unwrap_or(0))
            });
            let lane = network.lane(id)?;
            let [start, end] = network.native_lane_center_offsets(id).unwrap_or([None; 2]);
            let adjacent = network.native_adjacent_lane_offsets(id);
            let start = start.unwrap_or(0.);
            let end = end.unwrap_or(0.);
            for index in 0..lane.points.len() {
                let point = rockport_world::navigation::lane_center_point(lane, index, [start, end]);
                if points
                    .last()
                    .is_none_or(|last: &Vec3| last.distance_squared(point) > 1e-6)
                {
                    points.push(point);
                    adjacent_points.push(adjacent.map(|offsets| rockport_world::navigation::lane_center_point(lane, index, offsets)));
                    lane_counts.push(count);
                    lanes.push(id);
                }
            }
        }
        if points.len() < 2 {
            return None;
        }
        let mut distances = vec![0.];
        for pair in points.windows(2) {
            distances.push(distances.last()? + pair[0].distance(pair[1]));
        }
        Some(Self {
            points,
            adjacent_points,
            distances,
            lane_counts,
            lanes,
            segment: 0,
        })
    }

    pub fn start(&self) -> (Vec3, f32) {
        let direction = self.points[1] - self.points[0];
        (self.points[0], (-direction.x).atan2(-direction.z))
    }

    pub fn spawn_at(&self, distance: f32) -> Option<(Vec3, f32)> {
        if !distance.is_finite() || distance < 0. || distance >= *self.distances.last()? {
            return None;
        }
        let point = self.sample(distance);
        let direction = self.sample(distance + 0.5) - point;
        Some((point, (-direction.x).atan2(-direction.z)))
    }

    pub(crate) fn length(&self) -> f32 {
        self.distances.last().copied().unwrap_or_default()
    }

    pub(crate) fn reset(&mut self) {
        self.segment = 0;
    }

    fn sample_index(&self, distance: f32) -> (usize, f32) {
        let index = self
            .distances
            .partition_point(|&along| along <= distance)
            .saturating_sub(1)
            .min(self.points.len() - 2);
        let t = ((distance - self.distances[index])
            / (self.distances[index + 1] - self.distances[index]))
            .clamp(0., 1.);
        (index, t)
    }

    fn sample(&self, distance: f32) -> Vec3 {
        let (index, t) = self.sample_index(distance);
        self.points[index].lerp(self.points[index + 1], t)
    }

    pub(crate) fn lane(&self) -> u32 {
        self.lanes[self.segment]
    }

    pub(crate) fn terminal(&self) -> u32 {
        *self.lanes.last().unwrap()
    }

    pub(crate) fn append(&mut self, network: &Network, lanes: &[u32]) -> bool {
        let Some(tail) = Self::new(network, &Route { lanes: lanes.to_vec(), cost: 0. }) else {
            return false;
        };
        // Keep the local projection window and every committed point ahead.
        // Drop old history so long-lived cars retain bounded storage.
        let drop = self.segment.saturating_sub(2);
        self.segment -= drop;
        self.points.drain(..drop);
        self.adjacent_points.drain(..drop);
        self.lanes.drain(..drop);
        self.lane_counts.drain(..drop);
        let skip = usize::from(self.points.last().unwrap().distance_squared(tail.points[0]) <= 1e-6);
        self.points.extend_from_slice(&tail.points[skip..]);
        self.adjacent_points.extend_from_slice(&tail.adjacent_points[skip..]);
        self.lanes.extend_from_slice(&tail.lanes[skip..]);
        self.lane_counts.extend_from_slice(&tail.lane_counts[skip..]);
        self.distances.clear();
        self.distances.push(0.);
        for pair in self.points.windows(2) {
            self.distances.push(self.length() + pair[0].distance(pair[1]));
        }
        true
    }

    pub(crate) fn has_remaining_lane(&self, lane: u32) -> bool {
        self.lanes[self.segment..].contains(&lane)
    }

    pub(crate) fn projected_position(&self, position: Vec3) -> Vec3 {
        let start = self.points[self.segment];
        let delta = self.points[self.segment + 1] - start;
        start + delta * ((position - start).dot(delta) / delta.length_squared()).clamp(0., 1.)
    }

    /// Horizontal distances from the car to the two sides of its current road.
    pub(crate) fn pursuit_edges(
        &self, network: &Network, position: Vec3, high_heat: bool,
    ) -> Option<(Vec3, f32, f32)> {
        let tangent = self.points[self.segment + 1] - self.points[self.segment];
        let side = tangent.cross(Vec3::Y).try_normalize()?;
        let lateral = (position - self.projected_position(position)).dot(side);
        let (_, [low, high]) = network.pursuit_road_profile(
            self.lanes[self.segment + 1], lateral, high_heat,
        )?;
        Some((side, lateral - low, high - lateral))
    }

    pub(crate) fn pursuit_route_offset(
        &self,
        network: &Network,
        position: Vec3,
        center_offset: f32,
        high_heat: bool,
    ) -> f32 {
        if center_offset > 5. {
            if let Some((side, left, right)) = self.pursuit_edges(network, position, high_heat) {
                if left >= 0. && right >= 0. {
                    let delta = position - self.projected_position(position);
                    // Inside the road profile, only displacement along or above the route remains.
                    return (delta - side * delta.dot(side)).length();
                }
            }
        }
        center_offset
    }

    pub(crate) fn pursuit_road_position(
        &self,
        network: &Network,
        position: Vec3,
        high_heat: bool,
    ) -> Vec3 {
        let center = self.projected_position(position);
        let tangent = self.points[self.segment + 1] - self.points[self.segment];
        network.pursuit_road_anchor(
            self.lanes[self.segment + 1],
            center,
            tangent,
            position,
            high_heat,
        )
    }

    pub(crate) fn pursuit_road_command(
        &self,
        network: &Network,
        position: Vec3,
        remaining: f32,
        command: Vec3,
        high_heat: bool,
    ) -> Option<Vec3> {
        let goal = position + command;
        let mut progress = self.length() - remaining;
        loop {
            let (i, t) = self.sample_index(progress);
            let base = self.points[i].lerp(self.points[i + 1], t);
            let tangent = (self.points[i + 1] - self.points[i]).normalize_or_zero();
            let delta = goal - base;
            let ahead = delta.dot(tangent);
            if ahead < -5. {
                return None;
            }
            if ahead > 5. {
                if progress + 5. >= self.length() {
                    return None;
                }
                progress += 5.;
                continue;
            }
            let side = tangent.cross(Vec3::Y).normalize_or_zero();
            let lateral = side.dot(delta);
            let clamped = network.pursuit_lateral_offset(self.lanes[i + 1], lateral, high_heat)?;
            if (clamped - lateral).abs() >= 4. {
                return None;
            }
            let projected = self.sample(progress + ahead.max(0.1)) + side * clamped - position;
            return Some(
                projected
                    .try_normalize()
                    .map_or(command, |v| v * command.length()),
            );
        }
    }

    pub fn target(&mut self, position: Vec3, speed: f32, body_extent: f32) -> RouteTarget {
        let project = |index: usize| {
            let start = self.points[index];
            let delta = self.points[index + 1] - start;
            let t = ((position - start).dot(delta) / delta.length_squared()).clamp(0., 1.);
            (index, t, position.distance_squared(start + delta * t))
        };
        let end = self.points.len() - 1;
        let mut closest = (self.segment.saturating_sub(2)..(self.segment + 9).min(end))
            .map(project)
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .expect("route segment");
        if closest.2 > 225. {
            closest = (0..end)
                .map(project)
                .min_by(|a, b| a.2.total_cmp(&b.2))
                .expect("route segment");
        }
        let (index, t, error) = closest;
        self.segment = index;
        let progress =
            self.distances[index] + t * (self.distances[index + 1] - self.distances[index]);
        let lookahead = (5. + 0.75 * speed.abs()).clamp(5., 28.);
        let point = self.sample(progress + lookahead);
        let (next, fraction) = self.sample_index(progress + lookahead);
        let adjacent = (self.lanes[index] == self.lanes[next + 1])
            .then_some(self.adjacent_points[index]).flatten()
            .and(self.adjacent_points[next])
            .zip(self.adjacent_points[next + 1])
            .map(|(a, b)| a.lerp(b, fraction));
        let curvature_at = |distance| {
            let center = self.sample(progress + distance);
            let before = center - self.sample(progress);
            let after = self.sample(progress + 2. * distance) - center;
            let a = Vec3::new(before.x, 0., before.z).normalize_or_zero();
            let b = Vec3::new(after.x, 0., after.z).normalize_or_zero();
            a.cross(b).length().atan2(a.dot(b)) / distance
        };
        // AIActionTraffic 0x411cf0 builds the forward road query distance.
        let speed = speed.max(0.);
        let preview = 10. + 20. * (speed / 25.).min(1.) + speed * 0.1 + body_extent;
        RouteTarget {
            point,
            adjacent,
            remaining: self.distances[end] - progress,
            curvature: curvature_at(lookahead).max(curvature_at(preview)),
            offset: error.sqrt(),
            road_lanes: self.lane_counts[index + 1],
            lane: self.lanes[index + 1],
        }
    }
}

pub(crate) fn curvature_speed(curvature: f32, road_limit: f32, grip: f32) -> f32 {
    let lateral_acceleration = grip * 9.8;
    (lateral_acceleration
        / curvature
            .abs()
            .max(lateral_acceleration / (road_limit * road_limit)))
    .sqrt()
}

// 0x411eb8 → 0x431c80 writes the request consumed at 0x42291c. The traffic
// vtable at 0x891c18 supplies the ten-sample curve (+0x78), its ceiling
// (+0x74), and a zero modifier (+0xcc → 0x431e70). Applying the pedal
// integrator first hid the native deceleration limit and reduced acceleration.
fn route_speed(current: f32, request: f32, curve: PursuitAcceleration, dt: f32) -> f32 {
    if current < 0. {
        // Our wall recovery hands back signed velocity. Brake to rest before
        // driving forward instead of instantly reflecting reverse momentum.
        return -reduced_speed(-current, 0., 0., curve.max_speed, 0., dt, false);
    }
    reduced_speed(current, request, curve.at(current), curve.max_speed, 0., dt, false)
}

/// Advance the speed used by the native reduced-motion branch at 0x422780.
///
/// The caller supplies the current and requested speeds, the vehicle's
/// acceleration at the current speed, its maximum speed, and the native
/// vehicle modifier. Physical driving and transmission remain separate.
pub fn reduced_speed(
    current: f32,
    requested: f32,
    acceleration: f32,
    maximum: f32,
    modifier: f32,
    dt: f32,
    reverse: bool,
) -> f32 {
    let next = if current <= requested {
        (current + (0.5 + 0.5 * modifier) * acceleration * dt).min(requested)
    } else {
        (current - 30.0 * dt).max(requested)
    };
    let next = next.max(0.0).min((0.75 + 0.25 * modifier) * maximum);
    if reverse {
        -0.5 * next
    } else {
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat_spawn() -> State {
        let ground = nfsmw_vehicle::Triangle::new(
            Vec3::new(-10., 0., -10.),
            Vec3::new(10., 0., -10.),
            Vec3::new(0., 0., 10.),
        );
        let world = CollisionWorld::new(vec![ground]).unwrap();
        nfsmw_vehicle::Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap().state
    }

    #[test]
    fn road_height_correction_does_not_launch_or_pitch_traffic() {
        let mut state = flat_spawn();
        let dt = nfsmw_vehicle::FIXED_DT;
        let end = Vec3::new(0., 0.5, -12. * dt);
        publish_ground_motion(&mut state, end, 0., 12., Vec3::Y, dt);
        assert_eq!(state.position, end);
        assert_eq!(state.velocity, Vec3::NEG_Z * 12.);
        assert_eq!((state.pitch, state.roll), (0., 0.));
    }

    #[test]
    fn narrow_strip_seam_requires_two_matching_resident_surfaces() {
        use nfsmw_vehicle::Triangle;
        let patch = |gap: f32, height: f32| {
            let mut world = CollisionWorld::new(vec![
                Triangle::new(Vec3::new(-1., 0., gap), Vec3::new(1., 0., gap), Vec3::Z),
                Triangle::new(
                    Vec3::new(-1., height, -gap),
                    Vec3::new(1., height, -gap),
                    Vec3::new(0., height, -1.),
                ),
            ]).unwrap();
            world.set_residency_bounds(-Vec3::ONE, Vec3::ONE).unwrap();
            world
        };
        let sample = |world: &CollisionWorld| road_support(world, Vec3::ZERO, Vec3::NEG_Z);
        let mut world = patch(0.02, 0.006);
        assert_eq!(world.ground_height(Vec3::ZERO, 1., 1.), None);
        assert_eq!(sample(&world), Some((0.003, Vec3::Y)));
        assert_eq!(sample(&patch(0.15, 0.006)), None);
        assert_eq!(sample(&patch(0.02, 0.1)), None);
        world.set_residency_bounds(-Vec3::ONE, Vec3::ONE.with_z(0.05)).unwrap();
        assert_eq!(sample(&world), None);
    }

    #[test]
    fn wheel_spin_uses_signed_longitudinal_motion_after_an_impact() {
        let mut state = flat_spawn();
        state.velocity = Vec3::X * 15.;
        roll_wheels(&mut state, 0.3, 0.1);
        assert_eq!(state.wheel_rotations, [0.; 4]);
        state.speed = -3.;
        roll_wheels(&mut state, 0.3, 0.1);
        for angle in state.wheel_rotations {
            assert!((angle - (std::f32::consts::TAU - 1.)).abs() < 1e-5);
        }
    }

    #[test]
    fn reduced_motion_follows_grade_and_bank_at_rest_forward_and_in_reverse() {
        let mut state = flat_spawn();
        let yaw = 1.32;
        let normal = Vec3::new(-0.11, 1., 0.22).normalize();
        for speed in [0., 19., -3.] {
            publish_ground_motion(&mut state, Vec3::ZERO, yaw, speed, normal, 1. / 120.);
            let basis = glam::Quat::from_euler(glam::EulerRot::YXZ, yaw, state.pitch, state.roll);
            assert!((basis * Vec3::Y).abs_diff_eq(normal, 1e-5));
            assert!(state.velocity.abs_diff_eq(basis * -Vec3::Z * speed, 1e-5));
            assert!(state.velocity.dot(normal).abs() < 1e-5);
        }
        let normal_at = |y: f32| Vec3::new((1. - y * y).sqrt(), y, 0.);
        assert_eq!(road_angles(yaw, normal_at(0.7069)), (0., 0.));
        assert_ne!(road_angles(yaw, normal_at(0.707)), (0., 0.));
    }

    #[test]
    fn reduced_motion_respects_request_vehicle_cap_and_reverse() {
        assert_eq!(reduced_speed(10., 12., 8., 40., 1., 0.5, false), 12.);
        assert_eq!(reduced_speed(10., 30., 8., 40., 0., 0.5, false), 12.);
        assert_eq!(reduced_speed(30., 10., 8., 40., 1., 0.5, false), 15.);
        assert_eq!(reduced_speed(30., 20., 8., 40., 1., 0.5, false), 20.);
        assert_eq!(reduced_speed(30., 40., 8., 40., 0., 0.5, true), -15.);
        assert_eq!(reduced_speed(1., -2., 8., 40., 1., 0.5, false), 0.);
    }

    #[test]
    #[ignore = "requires installed vehicle profiles via NFS_MW_ROOT"]
    fn installed_civilian_acceleration_curves() -> Result<(), Box<dyn std::error::Error>> {
        use rockport_assets::vehicles::{profile, Role, Source, CIVILIAN};
        let root = std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?;
        let source = Source::open(std::path::Path::new(&root))?;
        let index = source.attributes()?;
        for &definition in CIVILIAN.iter().filter(|d| d.role == Role::Powered) {
            let model = profile(&index, definition)?;
            let train = model.drivetrain()?.ok_or("missing civilian drivetrain")?;
            let curve = model.pursuit_acceleration(&index, definition, &train)?;
            eprintln!("{} max={} start={} cruise={}", definition.name, curve.max_speed, curve.at(0.), curve.at(15.));
            assert!(curve.max_speed.is_finite() && curve.max_speed > 0.);
            assert!(curve.at(0.) > 0. && curve.at(0.).is_finite());
            let dt = nfsmw_vehicle::FIXED_DT;
            assert_eq!(route_speed(0., 15., curve, dt), curve.at(0.) * 0.5 * dt);
            assert_eq!(route_speed(15., 15., curve, dt), 15.);
            assert_eq!(route_speed(15., 0., curve, dt), 14.75);
            assert_eq!(route_speed(-2., 15., curve, dt), -1.75);
            assert_eq!(route_speed(-0.1, 15., curve, dt), 0.);
        }
        Ok(())
    }
}

#[cfg(test)]
mod traffic_crossing_tests {
    use super::*;

    #[test]
    fn crossing_projects_both_approaches_and_rejects_parallel_or_separated_roads() {
        let delta = Vec3::new(6., 0., -8.);
        let (ours, theirs) = TrafficBody::crossing(delta, Vec3::NEG_Z, Vec3::NEG_X).unwrap();
        assert!((ours - 8.).abs() < 0.001);
        assert!((theirs - 6.).abs() < 0.001);
        assert!(TrafficBody::crossing(delta + Vec3::Y * 4., Vec3::NEG_Z, Vec3::NEG_X).is_none());
        assert!(TrafficBody::crossing(delta, Vec3::NEG_Z, Vec3::NEG_Z).is_none());
    }
}

impl CivilianDriver {
    pub(crate) fn collision_reach(&self) -> f32 {
        self.collision_shapes.iter().map(|p| p.bounding_radius()).fold(0., f32::max)
    }

    pub(crate) fn rigid_body(&self, state: State) -> nfsmw_vehicle::native_rigidbody::NativeRigidBody {
        use glam::{EulerRot, Quat};
        use nfsmw_vehicle::native_rigidbody::NativeRigidBody;
        let mut body = NativeRigidBody {
            position: state.position.to_array(),
            quaternion: Quat::from_euler(EulerRot::YXZ, state.yaw, state.pitch, state.roll).to_array(),
            velocity: state.velocity.to_array(),
            angular_velocity: state.angular_velocity.to_array(),
            local_inertia: (self.inertia_per_kg * self.mass).to_array(),
            inverse_mass: self.mass.recip(),
            orientation: [0.; 16],
            world_inverse_inertia: [0.; 16],
            local_com_offset: self.local_com.to_array(),
            forces: Default::default(),
            awake: true,
        };
        body.refresh_orientation();
        body
    }

    pub(crate) fn publish_rigid(state: &mut State, body: &nfsmw_vehicle::native_rigidbody::NativeRigidBody) {
        let rotation = glam::Quat::from_array(body.quaternion);
        (state.yaw, state.pitch, state.roll) = rotation.to_euler(glam::EulerRot::YXZ);
        state.position = body.position.into();
        state.velocity = body.velocity.into();
        state.angular_velocity = body.angular_velocity.into();
        state.speed = state.velocity.dot(rotation * -Vec3::Z);
    }

    pub(crate) fn crash_step(&mut self, state: &mut State, world: &CollisionWorld, dt: f32) -> (bool, Option<(Vec3, f32)>) {
        let previous = self.rigid_body(*state);
        let mut body = previous.clone();
        body.forces.force[1] = -9.81 * self.mass;
        let rotation = glam::Quat::from_array(body.quaternion);
        let up = rotation * Vec3::Y;
        let mut tire_support = false;
        if up.y > 0. {
            for wheel in self.crash_wheels.iter() {
                let hub = state.position + rotation * wheel.center;
                let Some(hit) = world.ground_contact(hub, wheel.travel, wheel.radius + wheel.travel) else { continue };
                let normal = Vec3::from(hit.normal).normalize_or_zero();
                let wheel_frame = rotation * wheel.orientation;
                let alignment = (wheel_frame * Vec3::Y).dot(normal);
                if alignment <= 0. { continue; }
                let distance = (hub - Vec3::from(hit.point)).dot(normal);
                let compression = (wheel.preload + (wheel.radius - distance) / alignment).min(wheel.travel);
                if compression <= 0. { continue; }
                let lever = rotation * (wheel.center - self.local_com);
                let speed = (state.velocity + state.angular_velocity.cross(lever)).dot(normal);
                let damping = if speed < 0. { wheel.bump } else { wheel.rebound };
                let force = normal * ((wheel.spring * compression - damping * speed).max(0.) * alignment);
                tire_support |= force.y > 0.;
                let side = (wheel_frame * -Vec3::Z).cross(normal).normalize_or_zero();
                let contact_arm = lever - normal * wheel.radius;
                let slip = (state.velocity + state.angular_velocity.cross(contact_arm)).dot(side);
                let torque_axis = contact_arm.cross(side);
                let inverse = nfsmw_vehicle::native_rigidbody::native_transform(
                    torque_axis.to_array(), &body.world_inverse_inertia);
                let inverse_mass = body.inverse_mass + torque_axis.dot(Vec3::from(inverse));
                let lateral = -slip / (inverse_mass * dt * self.crash_wheels.len() as f32);
                let capacity = force.length() * wheel.lateral_coefficient.max(0.);
                let friction = side * lateral.clamp(-capacity, capacity);
                body.forces.add_force_and_torque(friction.to_array(), contact_arm.cross(friction).to_array());
                body.forces.add_force_and_torque(force.to_array(), lever.cross(force).to_array());
            }
        }
        body.integrate(dt);
        let next = Vec3::from(body.position);
        if !world.resident_at(next) {
            return (false, None);
        }
        let reach = Vec3::splat(self.collision_reach());
        let triangles = world.static_triangles_near(state.position.min(next) - reach, state.position.max(next) + reach);
        use nfsmw_vehicle::static_collision::{self, Primitive};
        let (terrain, obstacles): (Vec<_>, Vec<_>) = triangles.into_iter().partition(|face| {
            let t = face.triangle;
            face.owner.is_none() && face.triangle_id & 0x8000_0000 == 0
                && (t.b - t.a).cross(t.c - t.a).normalize_or_zero().y.abs() > 0.5
        });
        let mut contacts = static_collision::resolve_traffic_obstacles(
            &mut body, &previous, &self.collision_shapes, &obstacles, dt,
        );
        if !terrain.is_empty() {
            // Recover one-sided support when the sweep starts in penetration.
            // Query only the lowest point
            // of each child so a tilted car does not snag on internal strip edges.
            let rotation = glam::Quat::from_array(body.quaternion);
            let down = rotation.conjugate() * -Vec3::Y;
            let mut probes = Vec::with_capacity(self.collision_shapes.len() * 4);
            for shape in self.collision_shapes.iter() {
                match *shape {
                    Primitive::Sphere { center, radius } => probes.push(center + down * radius),
                    Primitive::Box { center, rotation, half } => {
                        let direction = rotation.conjugate() * down;
                        for i in 0..8 {
                            let corner = half * Vec3::new(
                                if i & 1 == 0 { -1. } else { 1. },
                                if i & 2 == 0 { -1. } else { 1. },
                                if i & 4 == 0 { -1. } else { 1. },
                            );
                            if half.dot(direction.abs()) - direction.dot(corner) < 0.05 {
                                probes.push(center + rotation * corner);
                            }
                        }
                    }
                }
            }
            // A long trailer broadphase includes bridge decks above the road.
            // Only accept support beneath the previous probe on that same face.
            let previous_rotation = glam::Quat::from_array(previous.quaternion);
            contacts.extend(static_collision::resolve_ground_from_previous(
                &mut body, &previous, previous_rotation, &probes, &terrain, dt,
            ));
        }
        Self::publish_rigid(state, &body);
        if tire_support {
            roll_wheels(state, self.radius, dt);
        }
        if let Some(hit) = contacts.iter().find(|c| c.normal.y.abs() < 0.6 && c.normal_impulse > 0.) {
            self.obstacle = Some((hit.sector, hit.resource, hit.triangle_id));
        }
        // Grounded upright cars may return to the route controller once tire
        // forces can plausibly take over. Overturned cars remain obstacles.
        let rotation = glam::Quat::from_array(body.quaternion);
        let upright = (rotation * Vec3::Y).y > 0.94;
        let supported = tire_support || contacts.iter().any(|c| c.normal.y > 0.5);
        // publish_rigid measures signed speed along the actual chassis.
        // Climbing a hill at speed is not lateral slip.
        let aligned = state.speed >= 0.
            && (state.velocity - rotation * -Vec3::Z * state.speed).length_squared() < 1.;
        let recovered = supported && upright && state.angular_velocity.length_squared() < 0.25
            && ((self.autonomous && aligned) || state.velocity.length_squared() < 0.01);
        let impact = contacts.iter()
            .filter(|contact| contact.normal.y.abs() < 0.6 || !upright)
            .max_by(|a, b| a.normal_impulse.total_cmp(&b.normal_impulse))
            .map(|contact| (contact.point, contact.normal_impulse / self.mass));
        (recovered, impact)
    }
}
