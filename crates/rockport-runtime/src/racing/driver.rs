//! Rival decision making. A driver owns only its plan and controls. The
//! caller advances the same Vehicle and contact solver used by the player.
use super::{Difficulty, Mode, Route};
use crate::{
    npc_motion::{curvature_speed, TrafficBody},
    police_driving::{bumper_clearance, rear_vehicle_gap, road_corner_speed},
    police_steering::Steering,
    pursuit_grounds::Unit,
};
use glam::Vec3;
use nfsmw_vehicle::{forward, CollisionWorld, Input, State, Vehicle};
use rockport_assets::{
    attribute_layout::AttributeIndex,
    vehicles::{Source, VehicleModel, RACERS},
};

pub const CARS: &[&str] = &{
    let mut names = [""; RACERS.len()];
    let mut n = 0;
    while n < names.len() {
        names[n] = RACERS[n].name;
        n += 1;
    }
    names
};

pub(crate) fn installed(
    source: &Source,
    index: &AttributeIndex<'_>,
    car: &str,
) -> Result<(Unit, VehicleModel), Box<dyn std::error::Error>> {
    let &definition = RACERS
        .iter()
        .find(|v| v.name == car)
        .ok_or("unknown racing car")?;
    Unit::installed(source, index, definition)
}

// Independent driver traits. The VLT supplies skill and catch-up, but it
// doesn't assign these styles. All three drive within the same force model.
#[derive(Clone, Copy)]
struct Style {
    name: &'static str,
    brake_margin: f32,
    pass_space: f32,
    protect_inside: f32,
    line_width: f32,
}

const STYLES: [Style; 3] = [
    Style {
        name: "Late braker",
        brake_margin: 0.08,
        pass_space: 0.35,
        protect_inside: 0.60,
        line_width: 0.55,
    },
    Style {
        name: "Precision",
        brake_margin: 0.18,
        pass_space: 0.55,
        protect_inside: 0.35,
        line_width: 0.78,
    },
    Style {
        name: "Defender",
        brake_margin: 0.13,
        pass_space: 0.48,
        protect_inside: 0.90,
        line_width: 0.45,
    },
];

#[derive(Default)]
struct Plan {
    speed: f32,
    offset: f32,
    action: &'static str,
}

pub(crate) struct Driver {
    pub aim: Vec3,
    pub mode: &'static str,
    pub target_speed: f32,
    /// Metres right of the centreline.
    pub offset: f32,
    pub last_input: Input,
    pub personality: &'static str,
    pub(crate) progress: f32,
    pub(crate) boss: bool,
    style: Style,
    skill: f32,
    catch_up: bool,
    elapsed: f32,
    plan_in: f32,
    plan: Plan,
    steering: Steering,
    grid_offset: Option<f32>,
    stall: f32,
    reverse_time: f32,
    reverse_steer: f32,
    reverse_origin: Vec3,
    reverse_distance: f32,
}

impl Driver {
    #[cfg(test)]
    pub(crate) fn planned_lane(&self) -> f32 {
        self.plan.offset
    }

    pub(crate) fn new(slot: usize) -> Self {
        let style = STYLES[slot % STYLES.len()];
        Self {
            aim: Vec3::ZERO,
            mode: "Grid",
            target_speed: 0.,
            offset: 0.,
            last_input: Input::default(),
            personality: style.name,
            progress: 0.,
            boss: false,
            style,
            skill: 0.5,
            catch_up: false,
            elapsed: 0.,
            plan_in: 0.,
            plan: Plan::default(),
            steering: Steering::default(),
            grid_offset: None,
            stall: 0.,
            reverse_time: 0.,
            reverse_steer: 0.,
            reverse_origin: Vec3::ZERO,
            reverse_distance: 0.,
        }
    }

    pub(crate) fn configure(&mut self, skill: u8, catch_up: bool) {
        self.skill = f32::from(skill.min(100)) * 0.01;
        self.catch_up = catch_up;
        self.plan_in = 0.;
    }

    // A player ahead by a few car lengths causes a delayed brake point and
    // earlier throttle application. No drive force, speed or grip override.
    fn commitment(&self, difficulty: Difficulty, gap: f32) -> f32 {
        // 0x408e30 context 0 selects 0x890724 or 0x890730 via CatchUp.
        // Context 2 separately normalizes SkillLevel. Blending the two here
        // and using gap as the feedback signal are independent decisions.
        let baseline = match difficulty {
            Difficulty::Easy => 0.15,
            Difficulty::Normal => 0.40,
            Difficulty::Hard if self.catch_up => 1.00,
            Difficulty::Hard => 0.80,
        };
        let pressure = if self.catch_up {
            catch_up_pressure(self.progress, difficulty, self.boss, gap)
        } else {
            0.
        };
        (0.70 * baseline + 0.30 * self.skill + pressure).clamp(0., 1.)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn step(
        &mut self,
        car: &Vehicle,
        unit: &Unit,
        route: &Route,
        distance: f32,
        player_gap: f32,
        difficulty: Difficulty,
        mode: Mode,
        bodies: &[TrafficBody],
        world: &CollisionWorld,
        dt: f32,
    ) -> Input {
        let state = car.state;
        self.elapsed += dt;
        let nose = forward(state.yaw);
        let speed = state.speed.max(0.);
        let lock = car
            .ai_steering_lock_radians()
            .unwrap_or(std::f32::consts::FRAC_PI_4);
        let road = route.tangent(distance).with_y(0.).normalize_or_zero();
        let delta = state.position - route.sample(distance);
        let lateral = delta.dot(road.cross(Vec3::Y));
        if self.grid_offset.is_none() {
            self.offset = lateral;
            self.grid_offset = Some(lateral);
        }
        let commitment = self.commitment(difficulty, player_gap);
        let preview = (6. + 0.46 * speed).clamp(6., 36.);
        self.plan_in -= dt;
        if self.plan_in <= 0. {
            self.plan_in = 0.065 + 0.045 * (1. - commitment);
            let pace = Pace::new(unit, commitment);
            self.plan = self.choose_line(
                route, distance, preview, lateral, state, road, mode, bodies, world, unit, pace,
            );
        }
        let passing = self.plan.action == "Pass" && speed < 15.;
        let shift = if passing {
            6. * dt
        } else {
            (2. + speed * 0.1).min(6.) * dt
        };
        self.offset += (self.plan.offset - self.offset).clamp(-shift, shift);
        // Progress clamps at the timing line, but a staggered grid can put
        // this car several lengths behind it. Start the steering preview at
        // the car to leave room to pass a stalled starter.
        let grid_back = if distance <= 0.1 {
            delta.dot(road).min(0.)
        } else {
            0.
        };
        let preview = if passing { 4. + speed * 0.25 } else { preview };
        self.aim = point(route, distance + grid_back + preview, self.offset);
        let bearing = (self.aim - state.position).with_y(0.).normalize_or_zero();
        let angle = nose.cross(bearing).y.atan2(nose.dot(bearing));
        self.mode = self.plan.action;
        self.target_speed = self.plan.speed;

        let sliding = car.telemetry.collided
            && angle.abs() > 0.85
            && state.velocity.dot(road) < 0.5
            && (1.2..3.).contains(&state.speed);
        let road_width = route.width(distance);
        if let Some(input) = self.recovery(car, unit, bodies, world, angle, dt, sliding, road_width)
        {
            self.last_input = input;
            return input;
        }

        let mut steer = self
            .steering
            .step(angle.clamp(-1.57, 1.57), speed, dt, lock, self.elapsed);
        if passing {
            // At parking speeds the pursuit heading loop alone needs more
            // room than a grid row. Use the kinematic bicycle steering
            // angle to reach the chosen point within the available gap.
            let reach = (self.aim - state.position).with_y(0.).length().max(2.);
            let wheel_angle = (2. * unit.wheelbase * angle.sin() / reach).atan();
            let demand = (wheel_angle / lock).clamp(-1., 1.);
            let blend = ((15. - speed) / 6.).clamp(0., 1.);
            steer += blend * (demand - steer);
        }
        // Correct overshoots and spins before committing to the racing line.
        if angle.abs() > 0.40 || lateral.abs() > road_width.max(self.offset.abs() + 0.5) {
            let turn = 2. * angle.sin().abs() / self.aim.distance(state.position).max(3.);
            let safe = if angle.abs() > 1.2 {
                6.
            } else {
                curvature_speed(turn, 22., 0.78)
            };
            self.target_speed = self.target_speed.min(safe);
            self.mode = "Rejoin";
        }
        let error = self.target_speed - speed;
        let brake = if self.target_speed < 0.35 || state.speed < -0.7 {
            1.
        } else {
            (-error / 3.).clamp(0., 1.)
        };
        let mut throttle = if brake > 0. {
            0.
        } else {
            (0.16 + error * (0.25 + 0.20 * commitment)).clamp(0., 1.)
        };
        if self.elapsed < 0.08 + (1. - commitment) * 0.35 {
            throttle = 0.;
        }
        if brake > 0.25 && self.mode == "Race line" {
            self.mode = "Brake";
        }
        self.last_input = Input {
            throttle,
            brake,
            steer,
            handbrake: false,
            nitrous: false,
        };
        self.last_input
    }

    #[allow(clippy::too_many_arguments)]
    fn choose_line(
        &self,
        route: &Route,
        distance: f32,
        preview: f32,
        lateral: f32,
        state: State,
        road: Vec3,
        mode: Mode,
        bodies: &[TrafficBody],
        world: &CollisionWorld,
        unit: &Unit,
        pace: Pace,
    ) -> Plan {
        let speed = state.speed.max(0.);
        let side = road.cross(Vec3::Y);
        let width = unit.dimensions[0] * 0.5;
        let length = unit.dimensions[2] * 0.5;
        let target = distance + preview;
        let span = (route.width(target).min(route.width(distance)) - width - 0.55).clamp(0., 5.);
        let grid = self.grid_offset.unwrap_or(0.).clamp(-span, span);
        let straight = mode == Mode::Drag;
        let entry = curvature(route, target + 28., 16.);
        let apex = curvature(route, target, 16.);
        // Move outside before turn-in, through the inside at the apex,
        // then unwind. A closing rival can be covered before overlap.
        let defending = !straight
            && bodies.iter().any(|other| {
                let delta = other.state.position - state.position;
                delta.y.abs() < 2.5
                    && other.lane.is_none()
                    && (-21. ..-6.).contains(&delta.dot(road))
                    && delta.dot(side).abs() < span + width
                    && other.state.velocity.dot(road) > speed
            });
        let takeoff = takeoff_plan(world, route, distance, speed, span);
        let line = if let Some(Takeoff::Diagonal { ahead, side }) = takeoff {
            // Cross as squarely as road width permits so the left and
            // right wheels unload together instead of rolling the chassis.
            ((ahead - preview - 4.) / 10.).clamp(-1., 1.) * side * span.min(3.5)
        } else if let Some(Takeoff::Banked(clear)) = takeoff {
            clear
        } else if straight || self.elapsed < 1.5 {
            grid
        } else if defending {
            -(entry * 55.).clamp(-1., 1.) * span * self.style.protect_inside
        } else {
            ((entry * 0.6 - apex) * 55.).clamp(-1., 1.) * span * self.style.line_width
        };
        let mut limit = pace.preview(route, distance, speed, self.style.brake_margin);
        if let Some(Takeoff::Diagonal { ahead, .. }) = takeoff {
            // Brake before steering across the bank. Leave the approach
            // unloaded by the brakes while the axles cross the edge.
            if ahead > 13. {
                let before_turn = (ahead - 19.).max(0.);
                limit = limit.min((18. * 18. + 2. * pace.braking * before_turn).sqrt());
            }
        }
        if let Some(Takeoff::Gap { width, rise }) = takeoff {
            // Carry both axles across the gap with at most one tire radius
            // of free fall. Allow for the climb before launch. Traffic,
            // wall checks and steering limits still take precedence.
            let flight = (2. * unit.radius / 9.81).sqrt();
            let crossing = (width + unit.wheelbase) / flight;
            let approach = (crossing * crossing + 2. * 9.81 * rise).sqrt();
            limit = limit.max(approach.min(pace.ceiling));
        }
        let longitudinal = state.velocity.dot(road).max(0.);
        let mut result = Plan::default();
        let mut best_cost = f32::INFINITY;
        let lane = span.min(3.35);
        let options = [
            line,
            self.offset.clamp(-span, span),
            -lane,
            lane,
            0.,
            -span,
            span,
            -3.5,
            3.5,
            -5.,
            5.,
        ];
        let mut blocked = true;
        for (i, &offset) in options.iter().enumerate() {
            if options[..i].contains(&offset) {
                continue;
            }
            // A divided carriageway can have a single narrow lane profile
            // that runs across a median. Only reach into an adjacent lane
            // when all normal options hit a wall and there is road support.
            let adjacent = i >= 7;
            if adjacent && (!blocked || offset.abs() <= span) {
                continue;
            }
            let mut risk = 0.;
            let mut candidate_speed = limit;
            let mut following = false;
            for &other in bodies {
                let delta = other.state.position - state.position;
                let along = delta.dot(road);
                if delta.y.abs() > 3. || along < -18. || along > 20. + speed * 2.4 {
                    continue;
                }
                let relative_speed = longitudinal - other.state.velocity.dot(road);
                let eta = if relative_speed.abs() > 0.1 {
                    (along / relative_speed).clamp(0., 1.5)
                } else {
                    0.
                };
                let gap = along - length - other.extent(road);
                let clearance = width + other.extent(side);
                // A standing start needs extra room. The car has to turn
                // across a lane from rest before clearing the rear bumper.
                let starting = other.state.speed.abs() < 1. && speed < 13. && along > 0.;
                let room = clearance + self.style.pass_space + if starting { 1. } else { 0. };
                let other_side = lateral + delta.dot(side);
                let projected = other_side + other.state.velocity.dot(side) * eta;
                let separation = (offset - projected).abs();
                // Never merge through a car already alongside or diving
                // up the inside. Penalise any plan crossing its centre.
                if along.abs() < length + other.extent(road) + 2.
                    || (along < 0. && relative_speed < along)
                {
                    if separation < room || (other_side - lateral) * (other_side - offset) < 0. {
                        risk += 70. + (room - separation).max(0.) * 20.;
                    }
                }
                if along <= 0. {
                    continue;
                }
                let lead_speed = other.state.velocity.dot(road).max(0.);
                let danger = (lateral - other_side).abs() < clearance + 0.15
                    && gap < relative_speed.max(0.) * 0.45 + 1.;
                if separation < room || danger {
                    let clear = (gap - 0.8).max(0.);
                    let safe = (lead_speed * lead_speed + 2. * pace.braking * clear).sqrt();
                    candidate_speed = candidate_speed.min(safe.min(lead_speed + clear * 1.7));
                    if separation < room {
                        following = true;
                        risk += (1. - gap / (20. + speed)).clamp(0., 1.) * 9.;
                    }
                }
            }
            let shift = (offset - self.offset).abs();
            let cost =
                risk + (limit - candidate_speed).min(24.) + (offset - line).abs() + 0.55 * shift;
            if cost >= best_cost {
                continue;
            }
            let wall = wall_distance(world, route, distance, state, width, offset);
            if adjacent {
                if wall.is_finite()
                    || [preview, preview + 12.].iter().any(|&ahead| {
                        world
                            .ground_height(point(route, distance + ahead, offset), 1.5, 1.5)
                            .is_none()
                    })
                {
                    continue;
                }
            } else if !wall.is_finite() {
                blocked = false;
            }
            let cost = cost
                + if wall.is_finite() {
                    45. + 65. / (1. + wall * 0.05)
                } else {
                    0.
                };
            if cost >= best_cost {
                continue;
            }
            best_cost = cost;
            let approach = (2. * pace.braking * (wall - length - 2.).max(0.))
                .sqrt()
                .max(5.);
            result = Plan {
                offset,
                speed: candidate_speed.min(approach),
                action: if wall.is_finite() {
                    "Wall"
                } else if following && candidate_speed < limit {
                    "Follow"
                } else if (offset - line).abs() > 0.8 && !bodies.is_empty() {
                    "Pass"
                } else if (offset - line).abs() > 0.8 {
                    "Avoid"
                } else if takeoff.is_some() {
                    "Takeoff"
                } else if defending {
                    "Defend"
                } else if straight {
                    "Drag lane"
                } else {
                    "Race line"
                },
            };
        }
        result
    }

    #[allow(clippy::too_many_arguments)]
    fn recovery(
        &mut self,
        car: &Vehicle,
        unit: &Unit,
        bodies: &[TrafficBody],
        world: &CollisionWorld,
        angle: f32,
        dt: f32,
        sliding: bool,
        road_width: f32,
    ) -> Option<Input> {
        let state = car.state;
        let width = unit.dimensions[0] * 0.5;
        let length = unit.dimensions[2] * 0.5;
        if self.reverse_time <= 0. {
            let stuck = self.elapsed > 1.
                && (state.velocity.length_squared() < 1.5 || sliding)
                && (self.last_input.throttle > 0.25
                    || self.mode == "Wall"
                    || self.target_speed < 0.5);
            self.stall = if stuck { self.stall + dt } else { 0. };
            if self.stall < 1.15 {
                return None;
            }
            self.reverse_time = if sliding { 3. } else { 2. };
            // At a narrow entrance a full backing turn can swing the
            // nose into the opposite wall. If the last maneuver failed
            // here, make a shorter correction toward the lane centre.
            let repeat = self.reverse_distance > 0.
                && state.position.distance_squared(self.reverse_origin) < 25.;
            self.reverse_distance = if repeat && road_width < 2.5 {
                road_width
            } else {
                4.5
            };
            self.reverse_origin = state.position;
            self.reverse_steer = if angle.abs() > 0.10 {
                -angle.signum()
            } else if self.offset > 0. {
                0.65
            } else {
                -0.65
            };
            self.stall = 0.;
            self.steering = Steering::default();
        }
        self.mode = "Reverse";
        let mut rear = state;
        rear.yaw += std::f32::consts::PI;
        let gap = rear_vehicle_gap(rear, width, length, bodies);
        let wall = bumper_clearance(
            world,
            state.position + Vec3::Y * 0.65,
            forward(rear.yaw),
            width,
            length,
            6.,
        );
        self.reverse_time -= dt;
        self.plan_in = 0.;
        let braking = state.speed.min(0.).powi(2) / 16.;
        if self.reverse_time <= 0.
            || gap.min(wall) < braking + 0.65
            || state.position.distance(self.reverse_origin) + braking > self.reverse_distance
        {
            self.reverse_time = 0.;
            self.target_speed = 0.;
            return Some(Input {
                brake: 1.,
                ..Default::default()
            });
        }
        self.target_speed = -4.;
        Some(Input {
            throttle: -(4. + state.speed).clamp(0., 0.7),
            // Unwind the nose from the side of the wall first. Then
            // countersteer to bring it back toward the road.
            steer: if self.reverse_time > 2. {
                -self.reverse_steer
            } else {
                self.reverse_steer
            },
            ..Default::default()
        })
    }
}

// The top of a vertical retaining wall can jut above the low side of a
// banked road. A normal bumper-height ray passes over it, but the underside
// of the car can snag. Approach the higher side of these takeoffs.
#[derive(Debug, Copy, Clone, PartialEq)]
enum Takeoff {
    Banked(f32),
    Diagonal { ahead: f32, side: f32 },
    Gap { width: f32, rise: f32 },
}

fn takeoff_plan(
    world: &CollisionWorld,
    route: &Route,
    distance: f32,
    speed: f32,
    span: f32,
) -> Option<Takeoff> {
    if speed < 8. || span < 1. {
        return None;
    }
    let reach = (speed * 2.).clamp(55., 95.);
    let mut start = route.sample(distance);
    let mut d = 0.;
    while d < reach {
        let next = (d + 15_f32).min(reach);
        let end = route.sample(distance + next);
        if let Some((hit, normal)) = world.wall_segment_hit(start, end) {
            let tangent = (end - start).normalize_or_zero();
            let p = start + tangent * hit;
            if normal.dot(tangent).abs() > 0.80 {
                if let Some(line) = clear_takeoff(world, p, tangent, span.min(3.5)) {
                    return Some(line);
                }
            }
        }
        if span >= 3. {
            let low = Vec3::Y * 0.45;
            if let Some((hit, normal)) = world.wall_segment_hit(start - low, end - low) {
                let tangent = (end - start).with_y(0.).normalize_or_zero();
                let p = start + tangent * hit;
                let across = normal.dot(tangent.cross(Vec3::Y));
                if (0.45..0.83).contains(&across.abs()) {
                    let from = world.ground_height(p - tangent * 2., 1., 1.);
                    let to = world.ground_height(p + tangent * 2., 1., 8.);
                    if matches!((from,to),(Some(y),Some(z)) if y-z > 3.) {
                        return Some(Takeoff::Diagonal {
                            ahead: d + hit,
                            side: across.signum(),
                        });
                    }
                }
            }
        }
        d = next;
        start = end;
    }
    None
}

fn clear_takeoff(world: &CollisionWorld, p: Vec3, tangent: Vec3, edge: f32) -> Option<Takeoff> {
    let before = p - tangent * 2.;
    let after = p + tangent * 2.;
    let y = world.ground_height(before, 4.5, 1.)?;
    if world.ground_height(after, 4.5, 7.)? >= y - 1.5 {
        return None;
    }
    let rise = y - before.y;
    if rise > 1.5 {
        let approach = world.ground_height(before - tangent * 8., 4.5, 1.)?;
        if y - approach < 0.8
            || world
                .wall_segment_hit(before.with_y(y + 0.55), after.with_y(y + 0.55))
                .is_some()
        {
            return None;
        }
        for step in 3..=8 {
            let width = step as f32;
            let landing = world.ground_height(p + tangent * width, 4.5, 7.)?;
            if (landing - y).abs() < 0.5 {
                return Some(Takeoff::Gap { width, rise });
            }
        }
        return None;
    }
    let side = tangent.cross(Vec3::Y) * edge;
    let left = world.ground_height(before - side, 1.5, 1.)?;
    let right = world.ground_height(before + side, 1.5, 1.)?;
    let blocked = |y| {
        world
            .wall_segment_hit(before.with_y(y), after.with_y(y))
            .is_some()
    };
    ((right - left).abs() > 0.08
        && blocked(left.min(right) + 0.10)
        && !blocked(left.max(right) + 0.15))
    .then_some(Takeoff::Banked((right - left).signum() * edge))
}

// Default 0x5ff990 curves and selector (0x8a37d8). Input is signed
// along-course separation. Unidentified additive terms are omitted.
fn catch_up_pressure(progress: f32, difficulty: Difficulty, boss: bool, gap: f32) -> f32 {
    let x = progress.clamp(0., 1.) * 4.;
    let index = (x as usize).min(3);
    let sample =
        |values: [f32; 5]| values[index] + (values[index + 1] - values[index]) * (x - index as f32);
    let selector = match difficulty {
        Difficulty::Easy => 0.,
        Difficulty::Normal => 0.5,
        Difficulty::Hard => 1.,
    };
    let d = if boss {
        0.5 * (1. + selector)
    } else {
        selector
    };
    let mix = |a, b| sample(a) * (1. - d) + sample(b) * d;
    let distance = mix(
        [1000., 900., 750., 600., 800.],
        [300., 275., 250., 150., 250.],
    );
    let gain = mix(
        [0.75, 0.75, 0.75, 0.5, 0.25],
        [0.75, 0.75, 0.75, 0.75, 0.25],
    );
    (2. * gap / distance.max(100.)).clamp(-1., 1.) * gain
}

// A clear line of sight from the centre of the car can still put the
// wheels through a median. Sweep the full width along the proposed line
// far enough ahead to begin a lane change at racing speed.
fn wall_distance(
    world: &CollisionWorld,
    route: &Route,
    distance: f32,
    state: State,
    width: f32,
    offset: f32,
) -> f32 {
    let height = Vec3::Y * 0.62;
    let reach = (state.speed * 1.75).clamp(12., 125.);
    let mut center = state.position + height;
    let mut side = forward(state.yaw).cross(Vec3::Y) * (width + 0.20);
    let mut d = 0.;
    while d < reach {
        let next = (d + 20_f32).min(reach);
        let right = route
            .tangent(distance + next)
            .cross(Vec3::Y)
            .normalize_or_zero();
        let target = route.sample(distance + next) + right * offset + height;
        let edge = right * (width + 0.20);
        for shift in [0., -1., 1.] {
            let origin = center + side * shift;
            let end = target + edge * shift;
            if let Some((hit, _)) = world.wall_segment_hit(origin, end) {
                // A downward chord can intersect the vertical face *below*
                // the lip of a jump. Test clearance at takeoff height too.
                if end.y < origin.y - 0.15 * (next - d)
                    && world
                        .wall_segment_hit(origin, end.with_y(origin.y))
                        .is_none()
                {
                    continue;
                }
                // Some ramp lanes describe the road below a raised deck.
                // If the approach surface itself climbs into this ray,
                // test for a barrier at the height of that surface.
                let dir = (end - origin).normalize_or_zero();
                let near = origin + dir * (hit - 1.);
                if let Some(y) = world.ground_height(near, 3.5, 0.) {
                    let lower = world.ground_height(near - dir * 6., 3.5, 2.);
                    if lower.is_some_and(|h| (0.45..2.5).contains(&(y - h)))
                        && world
                            .wall_segment_hit(origin.with_y(y + height.y), end.with_y(y + height.y))
                            .is_none()
                    {
                        continue;
                    }
                }
                return d + hit;
            }
        }
        center = target;
        side = edge;
        d = next;
    }
    f32::INFINITY
}

// Open routes extend their tangent past each end so a driver at the stripe
// aims beyond it and a staggered grid behind it has a stable lateral frame.
fn point(route: &Route, distance: f32, offset: f32) -> Vec3 {
    let at = if route.closed {
        distance
    } else {
        distance.clamp(0., route.length())
    };
    if offset == 0. && at == distance {
        return route.sample(at);
    }
    let tangent = route.tangent(at).with_y(0.).normalize_or_zero();
    route.sample(at) + (distance - at) * tangent + tangent.cross(Vec3::Y) * offset
}

fn curvature(route: &Route, distance: f32, step: f32) -> f32 {
    let center = point(route, distance, 0.);
    let a = (center - point(route, distance - step, 0.))
        .with_y(0.)
        .normalize_or_zero();
    let b = (point(route, distance + step, 0.) - center)
        .with_y(0.)
        .normalize_or_zero();
    a.cross(b).y.atan2(a.dot(b)) / step
}

#[derive(Clone, Copy)]
struct Pace {
    ceiling: f32,
    cornering: [f32; 2],
    braking: f32,
    half_width: f32,
}

impl Pace {
    fn new(unit: &Unit, commitment: f32) -> Self {
        let ceiling = unit
            .acceleration
            .map_or(unit.pursuit_ceiling, |a| a.max_speed);
        // The installed tire coefficients define the capability. The driver's
        // chosen lateral acceleration and braking margins are planning inputs.
        let utilization = 0.39 + 0.27 * commitment;
        Self {
            ceiling,
            cornering: unit.cornering.unwrap_or([1.8; 2]).map(|g| g * utilization),
            braking: 5.4 + 3.6 * commitment,
            half_width: unit.dimensions[0] * 0.5,
        }
    }

    fn preview(self, route: &Route, distance: f32, speed: f32, margin: f32) -> f32 {
        const STEP: f32 = 10.;
        let horizon = speed * speed / (2. * self.braking) + speed * margin + 50.;
        let mut limit = self.ceiling;
        let mut ahead = 0.;
        let mut before = point(route, distance - STEP, 0.);
        let mut center = point(route, distance, 0.);
        while ahead < horizon && (route.closed || distance + ahead < route.length()) {
            let after = point(route, distance + ahead + STEP, 0.);
            let a = (center - before).with_y(0.).normalize_or_zero();
            let b = (after - center).with_y(0.).normalize_or_zero();
            let bend = a.cross(b).y.atan2(a.dot(b)) / STEP;
            let mut corner = road_corner_speed(bend, self.cornering, self.ceiling);
            // A bend may be within tire capability but too narrow for a
            // long steering preview. Bound the chord error (k * L² / 8)
            // by the space between the body and a single-lane wall.
            let width = route.width(distance + ahead);
            if width < 3. && bend.abs() > 0.001 {
                let allowance = (width - self.half_width - 0.7).max(0.25);
                let preview = (8. * allowance / bend.abs()).sqrt();
                corner = corner.min(((preview - 6.) / 0.46).max(8.));
            }
            let crest = (2. * center.y - before.y - after.y).max(0.) / (STEP * STEP);
            // At a jump, creeping over the edge tips the car onto its nose.
            // Keep enough momentum to clear the lip and land wheels first.
            let drop = center.y - after.y;
            let safe = if drop > 0.15 * STEP {
                corner
            } else {
                curvature_speed(crest, corner, 0.70)
            };
            let available = (ahead - speed * margin - STEP).max(0.);
            limit = limit.min((safe * safe + 2. * self.braking * available).sqrt());
            before = center;
            center = after;
            ahead += STEP;
        }
        limit
    }
}

#[cfg(test)]
mod tests;
