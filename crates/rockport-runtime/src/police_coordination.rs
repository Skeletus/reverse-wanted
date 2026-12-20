use glam::Vec3;
use nfsmw_vehicle::{forward, State};
use rockport_world::navigation::Network;

use crate::npc_motion::TrafficBody;

mod formation;
mod command;
pub(crate) use command::Command;
pub(crate) use formation::{plan_strategy, Formation};

pub(crate) const ASSIGNMENT_PERIOD: f32 = 0.25;
pub(crate) const CONTACT_WINDOW: f32 = 2.;
pub(crate) const CONTACT_COOLDOWN: f32 = 2.5;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub enum Tactic {
    #[default]
    Auto,
    Follow,
    Flank,
    Intercept,
    Contain,
    Pit,
    Ram,
}

impl Tactic {
    pub const OPTIONS: [Self; 7] = [
        Self::Auto,
        Self::Follow,
        Self::Flank,
        Self::Intercept,
        Self::Contain,
        Self::Pit,
        Self::Ram,
    ];
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Role {
    #[default]
    Trail,
    Left,
    Right,
    Lead,
    Contact,
    Block,
    Cutoff,
    Cover,
    Search,
    Roadblock,
    Recover,
}

impl Role {
    pub(crate) fn route_task(self) -> bool {
        matches!(self, Self::Cutoff | Self::Cover | Self::Search)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Assignment {
    pub role: Role,
    pub tactic: Tactic,
    pub point: Option<Vec3>,
    pub reason: &'static str,
    pub transitions: u32,
    pub previous_role: Role,
    pub cooldown: f32,
    pub(crate) contact_time: f32,
}

impl Assignment {
    pub(crate) fn update(&mut self, next: Order) {
        if (self.role, self.tactic) != (next.role, next.tactic) {
            self.transitions += 1;
            self.previous_role = self.role;
        }
        self.role = next.role;
        self.tactic = next.tactic;
        self.point = next.point;
        self.reason = next.reason;
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Order {
    role: Role,
    pub tactic: Tactic,
    pub point: Option<Vec3>,
    pub pace: Option<f32>,
    pub contact: bool,
    fast_ram: bool,
    pub(crate) lane: Option<u32>,
    reason: &'static str,
}

impl Order {
    /// Keep one elite unit on the trail. Only switch to the existing PIT
    /// driver when already alongside, with a modest relative speed.
    pub(crate) fn meridian(self, unit: State, target: State, clear: bool) -> Self {
        let axis = forward(target.yaw);
        let delta = target.position - unit.position;
        let gap = delta.dot(axis);
        if clear && (9. ..=25.).contains(&target.speed)
            && (1.5..=9.).contains(&gap)
            && (1.5..=4.5).contains(&delta.dot(axis.cross(Vec3::Y)).abs())
            && delta.y.abs() < 1.5 && target.angular_velocity.y.abs() < 0.3
            && forward(unit.yaw).dot(axis) > 0.9
            && (unit.velocity - target.velocity).dot(axis).abs() < 6.
        {
            Self {
                role: Role::Contact,
                tactic: Tactic::Pit,
                contact: true,
                point: Some(target.position),
                pace: Some(target.speed + 2.5),
                reason: "Meridian at rear quarter",
                ..Self::TRAIL
            }
        } else if gap > 6. && target.speed >= 9. {
            Self {
                reason: "Meridian tracking the suspect",
                pace: if self.role == Role::Trail { self.pace } else { None },
                ..Self::TRAIL
            }
        } else {
            self
        }
    }

    pub(crate) fn wave_route(lane: u32, point: Vec3) -> Self {
        Self {
            role: Role::Cutoff,
            tactic: Tactic::Intercept,
            point: Some(point),
            pace: Some(50. / 3.6),
            lane: Some(lane),
            reason: "SUV incoming",
            ..Self::TRAIL
        }
    }

    pub(crate) fn wave_contact(point: Vec3) -> Self {
        Self {
            role: Role::Contact,
            tactic: Tactic::Intercept,
            point: Some(point),
            pace: Some(50. / 3.6),
            contact: true,
            reason: "SUV head-on approach",
            ..Self::TRAIL
        }
    }

    pub(crate) fn head_on(self) -> bool {
        self.contact && self.tactic == Tactic::Intercept
    }

    pub(crate) fn fast_ram(self) -> bool {
        self.fast_ram
    }

    pub(crate) fn oncoming_block(self) -> bool {
        self.role == Role::Block
    }

    pub(crate) fn route_task(self) -> bool {
        self.role.route_task()
    }

    pub const ROADBLOCK: Self = Self {
        role: Role::Roadblock,
        reason: "Holding the roadblock",
        pace: Some(0.),
        ..Self::TRAIL
    };

    pub const TRAIL: Self = Self {
        role: Role::Trail,
        tactic: Tactic::Follow,
        point: None,
        pace: None,
        contact: false,
        fast_ram: false,
        lane: None,
        reason: "Pursuit coverage",
    };

    pub const RECOVER: Self = Self {
        role: Role::Recover,
        reason: "Vehicle recovery",
        ..Self::TRAIL
    };
}

pub(crate) struct Candidate {
    pub state: State,
    pub heavy: bool,
    pub recovering: bool,
    pub role: Role,
}

const HIGH_SPEED: f32 = 130. / 3.6;

// A formation change must not break off a committed approach. The prior
// role belongs to the physical cruiser and survives fleet reordering.
pub(crate) fn assign_fast_ram(
    target: State,
    braking: bool,
    traffic: &[TrafficBody],
    units: &[Candidate],
    orders: &mut [Order],
) -> Option<usize> {
    let motion = target.velocity.with_y(0.);
    let speed = motion.length();
    if speed < 14. || target.angular_velocity.y.abs() > 0.45 {
        return None;
    }
    let axis = motion / speed;
    if axis.dot(forward(target.yaw)) < 0.9 {
        return None;
    }
    let side = axis.cross(Vec3::Y);
    let (winner, _) = units
        .iter()
        .enumerate()
        .filter_map(|(index, unit)| {
            let state = unit.state;
            let incumbent = unit.role == Role::Contact;
            let delta = target.position - state.position;
            let gap = delta.dot(axis);
            let across = delta.dot(side).abs();
            let pace = state.velocity.dot(axis);
            let nose = forward(state.yaw);
            let reach = if incumbent { 105. } else { 80. };
            if unit.recovering
                || braking && (!incumbent || gap > 45. || pace < HIGH_SPEED)
                || gap <= 0.
                || gap > reach
                || pace < 20.
                || speed.max(pace) < HIGH_SPEED - if incumbent { 5. } else { 0. }
                || nose.dot(axis) < if incumbent { 0.82 } else { 0.92 }
                || state.angular_velocity.y.abs() > 0.55
                || delta.y.abs() > 2.5 + 0.10 * gap
                || across > (1.5 + 0.09 * gap).min(5.) + if incumbent { 0.6 } else { 0. }
            {
                return None;
            }

            // Check the actual diagonal from this patrol to the rear of the
            // target, including any teammate now between the two vehicles.
            let blocked = |body: State, width: f32| {
                let offset = body.position - state.position;
                let along = offset.dot(axis);
                if along <= 0. || along > gap + 2. {
                    return false;
                }
                let separation = offset - delta * (along / gap);
                separation.y.abs() < 2.5 && separation.dot(side).abs() < width + 1.2
            };
            if traffic
                .iter()
                .any(|body| blocked(body.state, body.extent(side)))
                || units
                    .iter()
                    .enumerate()
                    .any(|(j, other)| j != index && blocked(other.state, 1.1))
            {
                return None;
            }
            // A fast getaway can still be accelerating away. Rank by the
            // likely gap half a second from now, without requiring a gain.
            let cost = (gap + 0.5 * (speed - pace)).max(0.) + across * 3.;
            Some((index, if incumbent { -1. } else { cost }))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    // A fixed fleet may already have a pending contact or crossing order.
    for order in orders.iter_mut() {
        if order.contact || order.oncoming_block() {
            *order = Order::TRAIL;
        }
    }
    orders[winner] = Order {
        role: Role::Contact,
        tactic: Tactic::Ram,
        contact: true,
        fast_ram: true,
        point: Some(target.position),
        reason: "Closing from behind at speed",
        ..Order::TRAIL
    };
    Some(winner)
}

pub(crate) fn block_window(across: f32, eta: f32) -> bool {
    across <= 9. && eta >= 0.32 + 0.07 * across && eta <= 1.85
}

// Allow the observed grade of Rockport approaches at a distance. Near
// the crossing, a large height difference still indicates another deck.
pub(crate) fn block_height(ahead: f32) -> f32 {
    (2.5 + 0.065 * ahead.abs()).min(5.)
}

// Only one unit may turn across the projected path. Keep the reservation
// through the turn, then release it as soon as the target passes. The driver
// still checks road support, walls, traffic and the actual time to cross.
fn reserve_oncoming_block(target: State, units: &[Candidate], orders: &mut [Order]) {
    let velocity = target.velocity.with_y(0.);
    let speed = velocity.length();
    if speed < 6. || target.angular_velocity.y.abs() > 0.72 {
        return;
    }
    let axis = velocity / speed;
    if axis.dot(forward(target.yaw)) < 0.65 {
        return;
    }
    let side = axis.cross(Vec3::Y);
    let choice = units
        .iter()
        .enumerate()
        .filter_map(|(i, unit)| {
            let delta = unit.state.position - target.position;
            let ahead = delta.dot(axis);
            let across = delta.dot(side).abs();
            let facing = forward(unit.state.yaw).dot(axis);
            if unit.recovering
                || orders[i].contact
                || unit.state.speed < -0.8
                || delta.y.abs() > block_height(ahead)
                || ahead <= 0.
                || ahead > 100.
                || across > 14.
            {
                return None;
            }
            if unit.role == Role::Block && facing < 0.25 {
                return Some((i, -1.));
            }
            let eta = ahead / (speed - unit.state.velocity.dot(axis)).max(speed);
            if facing > -0.58 || !block_window(across, eta) {
                return None;
            }
            // Prefer the car with time to cross, especially from the far lane.
            let cost = (eta - (0.7 + across * 0.11)).abs() + across * 0.05;
            Some((i, cost))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((i, _)) = choice {
        orders[i] = Order {
            role: Role::Block,
            tactic: Tactic::Intercept,
            reason: "Oncoming interception",
            ..Order::TRAIL
        };
    }
}

/// A unit assigned ahead of a slower car still needs clearance to pass.
/// Cap the closing speed while their footprints overlap laterally. Explicit
/// contact actions and cars already alongside retain their own approach.
pub(crate) fn approach_limits(target: State, units: &[Candidate], orders: &mut [Order]) {
    for (unit, order) in units.iter().zip(orders) {
        if unit.recovering || order.contact || order.route_task() {
            continue;
        }
        let nose = forward(unit.state.yaw);
        let delta = target.position - unit.state.position;
        let distance = delta.dot(nose);
        if !(3.0..50.).contains(&distance) || delta.y.abs() > 5.
            || delta.dot(nose.cross(Vec3::Y)).abs() > 2.25
            || nose.dot(forward(target.yaw)) < 0.8 {
            continue;
        }
        let closing = (10. * (distance - 5.5).max(0.)).sqrt();
        let limit = target.velocity.dot(nose).max(0.) + closing;
        order.pace = Some(order.pace.unwrap_or(f32::INFINITY).min(limit));
    }
}

// 0x443300 transforms the candidate into target space. 0x4407e0 chooses
// the slot in the most separated pair, then gives it to its nearest unit.
fn match_formation(
    slots: &mut [Option<Order>],
    units: &[Candidate],
    orders: &mut [Order],
    target_nose: Vec3,
    eligible: impl Fn(&Candidate) -> bool,
) {
    let side = target_nose.cross(Vec3::Y);
    let distance = |unit: &Candidate, point| {
        let d: Vec3 = unit.state.position - point;
        let x = d.dot(side);
        let z = 0.25 * d.dot(target_nose);
        (eligible(unit) && d.length_squared() < 95. * 95. && forward(unit.state.yaw).dot(target_nose) > 0.45)
            .then_some(x * x + z * z)
    };
    loop {
        let mut farthest = -1.;
        let mut selected = None;
        for (unit, order) in units.iter().zip(orders.iter()) {
            if order.role != Role::Trail || order.point.is_some() {
                continue;
            }
            for (j, slot) in slots.iter().enumerate() {
                let Some(point) = slot.and_then(|s| s.point) else {
                    continue;
                };
                if let Some(d) = distance(unit, point) {
                    if d > farthest {
                        farthest = d;
                        selected = Some(j);
                    }
                }
            }
        }
        let Some(slot_index) = selected else { break };
        let slot = slots[slot_index].take().unwrap();
        let point = slot.point.unwrap();
        if let Some((i, _)) = units
            .iter()
            .enumerate()
            .filter(|(i, _)| orders[*i].role == Role::Trail && orders[*i].point.is_none())
            .filter_map(|(i, u)| {
                // Do not swap sides for a marginal improvement each replan.
                let incumbent = u.role == slot.role && slot.role != Role::Trail;
                Some((i, distance(u, point)?.sqrt() - if incumbent { 1.5 } else { 0. }))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
        {
            orders[i] = slot;
        }
    }
}

fn reset_orders(units: &[Candidate], orders: &mut Vec<Order>) {
    orders.clear();
    orders.extend(units.iter().map(|unit| {
        if unit.recovering {
            Order::RECOVER
        } else {
            Order::TRAIL
        }
    }));
}

pub(crate) fn plan(
    tactic: Tactic,
    heat: u8,
    target: State,
    network: &Network,
    traffic: &[TrafficBody],
    units: &[Candidate],
    orders: &mut Vec<Order>,
) {
    reset_orders(units, orders);
    if tactic == Tactic::Auto {
        reserve_oncoming_block(target, units, orders);
    }
    if tactic == Tactic::Follow || units.is_empty() || (tactic == Tactic::Auto && units.len() < 2) {
        return;
    }

    let velocity = target.velocity.with_y(0.);
    let speed = velocity.length();
    let direction = if speed > 2. {
        velocity / speed
    } else {
        forward(target.yaw)
    };
    let side = direction.cross(Vec3::Y);
    let future = target.position
        + glam::Quat::from_rotation_y((target.angular_velocity.y * 0.55).clamp(-0.5, 0.5))
            * velocity
            * 0.8;
    let Some(current) = network.recover_lane_center(target.position, 5., direction) else {
        return;
    };
    let automatic = tactic == Tactic::Auto;
    let mut assign = |role, tactic, point: Vec3, lane, pace, contact: bool, reason| -> bool {
        let winner = units
            .iter()
            .enumerate()
            .filter(|(i, unit)| {
                orders[*i].role == Role::Trail
                    && (!contact || (unit.heavy == (tactic == Tactic::Ram) || !automatic))
                    && unit.state.position.distance_squared(point)
                        < if contact { 24. * 24. } else { 95. * 95. }
                    && forward(unit.state.yaw).dot(direction) > 0.45
                    && (!contact || {
                        let delta = unit.state.position - target.position;
                        let closing = (unit.state.velocity - velocity).dot(direction);
                        delta.dot(direction) < -1.
                            && closing.abs() < 9.
                            && (tactic != Tactic::Pit || delta.dot(side).abs() > 1.5)
                    })
            })
            .min_by(|(_, a), (_, b)| {
                let cost = |unit: &Candidate| {
                    unit.state.position.distance(point) + if unit.role == role { -12. } else { 0. }
                };
                cost(a).total_cmp(&cost(b))
            });
        if let Some((index, _)) = winner {
            orders[index] = Order {
                role,
                tactic,
                point: Some(point),
                pace,
                lane,
                contact,
                fast_ram: false,
                reason,
            };
        }
        winner.is_some()
    };
    let clear = |point: Vec3| {
        traffic.iter().all(|body| {
            body.state.position.distance_squared(point) > (body.half_length + 4.).powi(2)
        })
    };

    let mut contact_assigned = false;
    if target.angular_velocity.y.abs() < 0.35 {
        for (selected, min_speed, max_speed) in [(Tactic::Pit, 7., 20.), (Tactic::Ram, 2., 15.)] {
            if (tactic == selected
                || (automatic && heat >= if selected == Tactic::Pit { 2 } else { 3 }))
                && (min_speed..=max_speed).contains(&speed)
                && clear(target.position)
            {
                // The driver picks the approach side from its own position.
                if assign(
                    Role::Contact,
                    selected,
                    target.position,
                    None,
                    Some(speed + 2.5),
                    true,
                    "Contact opportunity",
                ) {
                    contact_assigned = true;
                    break;
                }
            }
        }
    }
    let mut slots = [None; 3];
    if matches!(tactic, Tactic::Intercept | Tactic::Contain) || (automatic && heat >= 2) {
        if let Some(lead) =
            network.recover_lane_center(future + direction * (speed * 0.7 + 10.), 5., direction)
        {
            if clear(lead.position) {
                slots[0] = Some(Order {
                    role: Role::Lead,
                    tactic: Tactic::Intercept,
                    point: Some(lead.position),
                    lane: Some(lead.lane),
                    pace: Some(speed + 7.),
                    contact: false,
                    fast_ram: false,
                    reason: "Predicting an intercept",
                });
            }
        }
    }
    let flank = if tactic == Tactic::Contain || (automatic && heat >= 2 && speed < 13.) {
        Tactic::Contain
    } else {
        Tactic::Flank
    };
    let pit_setup = tactic == Tactic::Pit && !contact_assigned && (7. ..=20.).contains(&speed);
    if (automatic || tactic == flank || pit_setup)
        && speed <= 35.
        && (flank == Tactic::Contain || speed >= 3.)
    {
        for (j, (sign, role)) in [(-1., Role::Left), (1., Role::Right)]
            .into_iter()
            .enumerate()
        {
            let offset = side * (sign * 3.5);
            let anchor = if flank == Tactic::Contain {
                future - direction * 13.
            } else {
                future
            };

            let independent = network
                .recover_lane_center(anchor + offset, 2.2, direction)
                .filter(|lane| {
                    lane.lane != current.lane
                        && (lane.position - current.position).dot(side) * sign > 2.
                })
                .map(|lane| (lane.lane, lane.position));
            let authored = || {
                let lane = network.recover_lane_center(anchor, 4., direction)?;
                let [Some(inner_start), Some(inner_end)] =
                    network.native_lane_center_offsets(lane.lane)?
                else {
                    return None;
                };
                let [outer_start, outer_end] = network.native_adjacent_lane_offsets(lane.lane)?;
                let right = lane.direction.cross(Vec3::Y);
                let shift = ((outer_start - inner_start) + (outer_end - inner_end)) * 0.5;
                (shift * right.dot(side) * sign > 2.)
                    .then_some((lane.lane, lane.position + right * shift))
            };
            if let Some((lane, point)) = authored().or(independent) {
                if clear(point) {
                    let pace = if flank == Tactic::Contain && speed < 3. {
                        None
                    } else {
                        Some(speed + if flank == Tactic::Contain { 2. } else { 5. })
                    };
                    if !pit_setup {
                        slots[j + 1] = Some(Order {
                            role,
                            tactic: flank,
                            point: Some(point),
                            pace,
                            contact: false,
                            fast_ram: false,
                            lane: Some(lane),
                            reason: "Adjacent lane available",
                        });
                    } else if assign(
                        role,
                        Tactic::Pit,
                        point,
                        Some(lane),
                        pace,
                        false,
                        "Setting up alongside",
                    ) {
                        break;
                    }
                }
            }
        }
    }
    if speed < 8. {
        if let Some(lead @ Order { point: Some(point), .. }) = slots[0].take() {
            // A nearby cruiser already ahead can hold the front as the target slows.
            if let Some((index, _)) = units.iter().enumerate().find(|(i, unit)| {
                orders[*i].role == Role::Trail
                    && unit.role == Role::Lead
                    && (unit.state.position - target.position).dot(direction) > 0.
                    && unit.state.position.distance_squared(point) < 24. * 24.
                    && forward(unit.state.yaw).dot(direction) > 0.45
            }) {
                orders[index] = Order { pace: Some(speed), ..lead };
            }
        }
    }
    match_formation(&mut slots, units, orders, forward(target.yaw), |_| true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use rockport_world::navigation::{Lane, NetworkData, Node};

    #[test]
    fn meridian_requires_open_aligned_rear_quarter_before_contact() {
        let target = crate::police_prediction::tests::car();
        let officer = State { position: target.position + Vec3::new(3., 0., 4.), ..target };
        let order = Order::TRAIL.meridian(officer, target, true);
        assert!(order.contact && order.tactic == Tactic::Pit);
        assert!(!Order::TRAIL.meridian(officer, target, false).contact);
        for offset in [Vec3::Y * 7., Vec3::X * -3., Vec3::Z * -6.] {
            let outside = State { position: officer.position + offset, ..officer };
            assert!(!Order::TRAIL.meridian(outside, target, true).contact);
        }
    }

    #[test]
    fn formation_reserves_the_extreme_slot_before_filling_the_nearer_one() {
        let (_, faces, _) = crate::pursuit_grounds::terrain();
        let world = nfsmw_vehicle::CollisionWorld::new(faces).unwrap();
        let state = nfsmw_vehicle::Vehicle::spawn(&world, crate::pursuit_grounds::START, 0.)
            .unwrap()
            .state;
        let units = [-9., -20.].map(|z| Candidate {
            state: State {
                position: Vec3::Z * z,
                ..state
            },
            heavy: false,
            recovering: false,
            role: Role::Trail,
        });
        let mut slots = [
            Some(Order {
                role: Role::Lead,
                point: Some(Vec3::Z * -10.),
                ..Order::TRAIL
            }),
            Some(Order {
                role: Role::Right,
                point: Some(Vec3::ZERO),
                ..Order::TRAIL
            }),
            None,
        ];
        let mut orders = [Order::TRAIL; 2];
        match_formation(&mut slots, &units, &mut orders, Vec3::NEG_Z, |_| true);
        assert_eq!([orders[0].role, orders[1].role], [Role::Right, Role::Lead]);
    }

    fn network(lateral_lanes: bool) -> Network {
        let mut data = NetworkData {
            nodes: vec![],
            lanes: vec![],
            connections: vec![],
        };
        for (id, x) in [0., -3.5, 3.5]
            .into_iter()
            .enumerate()
            .take(if lateral_lanes { 3 } else { 1 })
        {
            let id = id as u32;
            let points = [[x, 0., 60.], [x, 0., -90.]];
            data.nodes.extend([
                Node {
                    id: id * 2,
                    position: points[0],
                },
                Node {
                    id: id * 2 + 1,
                    position: points[1],
                },
            ]);
            data.lanes.push(Lane {
                id,
                from: id * 2,
                to: id * 2 + 1,
                sector: None,
                points: points.to_vec(),
                speed_limit_mps: None,
            });
        }
        Network::new(data).unwrap()
    }

    #[test]
    fn native_strategies_use_distinct_slots_and_wait_for_contact() {
        let net = network(true);
        let (_, faces, _) = crate::pursuit_grounds::terrain();
        let world = nfsmw_vehicle::CollisionWorld::new(faces).unwrap();
        let target = State {
            position: Vec3::ZERO,
            velocity: Vec3::NEG_Z * 20.,
            ..nfsmw_vehicle::Vehicle::spawn(&world, crate::pursuit_grounds::START, 0.)
                .unwrap()
                .state
        };
        let mut units = [Vec3::new(4., 0., 2.7), Vec3::Z * 11., Vec3::Z * -14., Vec3::Z * -62.]
            .map(|position| Candidate {
                state: State { position, ..target },
                heavy: false,
                recovering: false,
                role: Role::Trail,
            });
        let profile = rockport_assets::pursuit_profiles::Profile {
            speed_gate_kmh: 36.,
            ring_count: 2,
            ring: [8., 4.],
            formation_2: [0.6, 5.],
            ..Default::default()
        };
        let mut orders = Vec::new();
        let mut state = Formation::default();
        for (time, contact) in [(0., false), (1., false), (1.25, true)] {
            plan_strategy(&mut state, 1, time, &profile, target, &net, &[], &units, &mut orders);
            assert_eq!(orders[0].contact, contact);
            assert_eq!(orders[1].point, Some(Vec3::Z * 25.));
            assert_eq!(orders[2].point, Some(Vec3::NEG_Z * 25.));
            assert!(orders[3].point.is_none());
            if contact {
                assert_eq!(orders[0].tactic, Tactic::Pit);
            } else {
                assert_eq!(orders[0].point, Some(units[0].state.position));
            }
        }
        for id in 2..=7 {
            plan_strategy(&mut state, id, 1.5, &profile, target, &net, &[], &units, &mut orders);
            assert!(orders.iter().all(|o| !o.contact));
            assert!(orders[3].point.is_none());
            for i in 0..3 {
                let point = orders[i].point.unwrap();
                assert!(orders[..i].iter().all(|o| o.point != Some(point)));
                match id {
                    3 => assert_eq!(point.z, -14.),
                    4 | 5 => assert_eq!(point.z, 13.),
                    6 => assert_eq!(point.x, -3.),
                    7 => assert_eq!(point.z.abs(), 13.),
                    _ => {}
                }
            }
        }
        let slow = State { velocity: Vec3::ZERO, ..target };
        plan_strategy(&mut state, 7, 2., &profile, slow, &net, &[], &units, &mut orders);
        assert_eq!(orders[0].point.unwrap().length(), 8.);
        assert_eq!(orders[1].point.unwrap().length(), 4.);
        assert_eq!(orders[2].point, Some(Vec3::NEG_Z * 4.));
        units[0].recovering = true;
        let traffic = [TrafficBody {
            state: slow, half_length: 2., half_width: 1., lane: Some(0), blocked: true,
        }];
        plan_strategy(&mut state, 7, 2.25, &profile, slow, &net, &traffic, &units, &mut orders);
        assert_eq!(orders[0].role, Role::Recover);
        assert!(orders.iter().all(|o| o.point.is_none()));
    }

    #[test]
    fn native_box_closes_and_requires_two_units_before_ram() {
        let (_, faces, _) = crate::pursuit_grounds::terrain();
        let world = nfsmw_vehicle::CollisionWorld::new(faces).unwrap();
        let target = State {
            position: Vec3::ZERO,
            velocity: Vec3::NEG_Z * 25.,
            ..nfsmw_vehicle::Vehicle::spawn(&world, crate::pursuit_grounds::START, 0.)
                .unwrap()
                .state
        };
        let net = network(true);
        let profile = rockport_assets::pursuit_profiles::Profile {
            formation_2: [0.5, 4.],
            ..Default::default()
        };
        let units = [Vec3::NEG_Z * 12., Vec3::X * 3.5].map(|position| Candidate {
            state: State { position, ..target },
            heavy: false,
            recovering: false,
            role: Role::Trail,
        });
        let mut state = Formation::default();
        let mut orders = Vec::new();
        for time in 0..=4 {
            plan_strategy(&mut state, 2, time as f32, &profile, target, &net, &[], &units[..1], &mut orders);
            assert!(!orders[0].contact);
        }
        assert!(orders[0].point.unwrap().length() < 12.);
        plan_strategy(&mut state, 2, 4.1, &profile, target, &net, &[], &units, &mut orders);
        assert!(orders.iter().all(|o| o.contact && o.tactic == Tactic::Ram));
        plan_strategy(&mut state, 7, 4.2, &profile, target, &net, &[], &units, &mut orders);
        assert!(orders.iter().all(|o| !o.contact));
    }

    #[test]
    fn assigns_distinct_positions_and_reassigns_after_contact() {
        let net = network(true);
        let (_, faces, _) = crate::pursuit_grounds::terrain();
        let world = nfsmw_vehicle::CollisionWorld::new(faces).unwrap();
        let target = State {
            position: Vec3::ZERO,
            velocity: Vec3::NEG_Z * 11.,
            ..nfsmw_vehicle::Vehicle::spawn(&world, crate::pursuit_grounds::START, 0.)
                .unwrap()
                .state
        };
        let mut units = [
            (3.5, 12., false),
            (0., 8., true),
            (0., -13., false),
            (-3.5, 17., false),
        ]
        .map(|(x, z, heavy)| Candidate {
            state: State {
                position: Vec3::new(x, 0., z),
                ..target
            },
            heavy,
            recovering: false,
            role: Role::Trail,
        });
        let mut orders = Vec::new();
        plan(Tactic::Auto, 3, target, &net, &[], &units, &mut orders);
        assert_eq!(orders[0].tactic, Tactic::Pit);
        assert_eq!(orders[2].role, Role::Lead);
        assert_eq!(
            orders
                .iter()
                .filter(|order| order.role == Role::Contact)
                .count(),
            1
        );
        assert!(orders.iter().any(|order| order.tactic == Tactic::Contain));
        units[0].recovering = true;
        units[3].recovering = true;
        plan(Tactic::Auto, 3, target, &net, &[], &units, &mut orders);
        assert_eq!(orders[0].role, Role::Recover);
        assert_eq!(orders[1].tactic, Tactic::Ram);
        choose_recovered_roles(target, &net, &mut units, &mut orders);

        let stopped = State { speed: 0., velocity: Vec3::ZERO, ..target };
        plan(Tactic::Auto, 3, stopped, &net, &[], &units, &mut orders);
        assert!(orders.iter().all(|order| order.role != Role::Lead));
        units[2].recovering = false;
        units[2].role = Role::Lead;
        plan(Tactic::Auto, 3, stopped, &net, &[], &units, &mut orders);
        assert_eq!(orders[2].role, Role::Lead);
        assert_eq!(orders[2].pace, Some(0.));
        assert!(orders.iter().any(|order| order.tactic == Tactic::Contain
            && order.point.is_some()
            && order.pace.is_none()));
        assert!(orders.iter().all(|order| !order.contact));
        units[2].state.position = Vec3::Z * 4.;
        plan(Tactic::Auto, 3, stopped, &net, &[], &units, &mut orders);
        assert!(orders.iter().all(|order| order.role != Role::Lead));
    }

    fn choose_recovered_roles(
        target: State,
        net: &Network,
        units: &mut [Candidate],
        orders: &mut Vec<Order>,
    ) {
        units[0].recovering = false;
        let traffic = [TrafficBody {
            state: target,
            half_length: 2.3,
            half_width: 1.,
            lane: Some(0),
            blocked: false,
        }];
        plan(Tactic::Auto, 3, target, net, &traffic, units, orders);
        assert_ne!(orders[0].role, Role::Recover);
        assert!(orders.iter().all(|order| !order.contact));
        plan(Tactic::Auto, 1, target, &network(false), &[], units, orders);
        assert!(orders.iter().all(|order| order.point.is_none()));
    }
}
