//! Pursuit strategy slots and action timing from the installed x86 build.
//! The host still owns road support, obstacle filtering and the actual pedals.
//!
//! Ghidra 12.2, speed.exe SHA-256
//! 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c.
//! Use tools/M5Focused.java with the entries below, 0x443300 and 0x4407e0.
//! Static coverage includes the initial slot vectors, thresholds and priority
//! ordering. Rust interprets +Z as forward and updates the world point on each
//! plan. The separate action vectors, native interface eligibility and
//! strategy 6's lateral road adjustment (0x42b130) remain approximate.
use super::*;
use rockport_assets::pursuit_profiles::Profile;

#[derive(Default)]
pub(crate) struct Formation {
    strategy: u32,
    last_update: f32,
    buildup: f32,
    contact_until: f32,
    ring: Vec<(usize, f32, f32)>,
    overflow: Vec<Option<Order>>,
}

// (lateral, longitudinal, priority) in target space. 0x440330 dispatches to
// 0x43fe90, 0x43f1a0, 0x43f520, 0x43f770, 0x440050 and 0x43fb00.
// Strategy 3 has five alternatives at 0x890e58 but admits only four.
type Slot = (f32, f32, u8);
fn slots(strategy: u32) -> (&'static [Slot], usize) {
    match strategy {
        1 => (&[(4., -2.7, 1), (-4., -2.7, 1)], 1),
        2 => (
            &[(0., 14., 1), (-3.5, 0., 2), (3.5, 0., 2), (0., -7.5, 4)],
            4,
        ),
        3 => (
            &[
                (0., 14., 1),
                (-2.5, 14., 2),
                (2.5, 14., 2),
                (-5., 14., 3),
                (5., 14., 3),
            ],
            4,
        ),
        4 | 5 => (
            &[
                (0., -13., 1),
                (3.5, -13., 2),
                (-3.5, -13., 2),
                (0., -17., 3),
                (3.5, -17., 4),
                (-3.5, -17., 4),
            ],
            6,
        ),
        6 => (&[(-3., 0., 1), (-3., 5., 2), (-3., -5., 3)], 3),
        7 => (
            &[
                (0., -13., 1),
                (0., 13., 1),
                (3.5, -13., 2),
                (-3.5, 13., 2),
                (-3.5, -13., 3),
                (3.5, 13., 3),
            ],
            6,
        ),
        _ => (&[], 0),
    }
}

fn clear(traffic: &[TrafficBody], point: Vec3) -> bool {
    traffic
        .iter()
        .all(|car| car.state.position.distance_squared(point) > (car.half_length + 4.).powi(2))
}

// 0x4410a0, 0x40abb0. Split by distance, order by angle, rotate so the
// unit nearest angle zero receives the forward slot of each circle.
fn surround(
    group: &mut [(usize, f32, f32)],
    radius: f32,
    center: Vec3,
    nose: Vec3,
    traffic: &[TrafficBody],
    orders: &mut [Order],
) {
    group.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
    let Some((first, _)) = group
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| a.1.abs().total_cmp(&b.1.abs()))
    else {
        return;
    };
    let step = std::f32::consts::TAU / group.len() as f32;
    for i in 0..group.len() {
        let index = group[(i + first) % group.len()].0;
        let (x, z) = (i as f32 * step).sin_cos();
        let point = center + (nose.cross(Vec3::Y) * x + nose * z) * radius;
        if clear(traffic, point) {
            orders[index] = Order {
                role: if i == 0 {
                    Role::Lead
                } else if x > 0. {
                    Role::Right
                } else {
                    Role::Left
                },
                tactic: Tactic::Contain,
                point: Some(point),
                reason: "Surrounding a slow target",
                ..Order::TRAIL
            };
        }
    }
}

pub(crate) fn plan_strategy(
    formation: &mut Formation,
    strategy: u32,
    now: f32,
    profile: &Profile,
    target: State,
    network: &Network,
    traffic: &[TrafficBody],
    units: &[Candidate],
    orders: &mut Vec<Order>,
) {
    reset_orders(units, orders);
    let dt = if formation.strategy != strategy || now < formation.last_update {
        formation.strategy = strategy;
        formation.buildup = 0.;
        formation.contact_until = 0.;
        0.
    } else {
        now - formation.last_update
    };
    formation.last_update = now;
    let nose = forward(target.yaw);
    let side = nose.cross(Vec3::Y);
    let velocity = target.velocity.with_y(0.);
    let speed = velocity.length();
    let axis = if speed >= 1.388889 {
        velocity / speed
    } else {
        nose
    };
    let eligible = |unit: &Candidate| {
        !unit.recovering && unit.state.position.distance_squared(target.position) <= 60. * 60.
    };
    formation.ring.clear();
    for (i, unit) in units.iter().enumerate() {
        let delta = unit.state.position - target.position;
        if eligible(unit) {
            let angle = delta.dot(axis.cross(Vec3::Y)).atan2(delta.dot(axis));
            formation.ring.push((i, angle, delta.length_squared()));
        }
    }
    if formation.ring.is_empty() {
        formation.buildup = 0.;
        return;
    }
    if now >= formation.contact_until && speed < profile.speed_gate_kmh / 3.6 {
        formation.buildup = 0.;
        let split = formation
            .ring
            .len()
            .saturating_sub(profile.ring_count as usize);
        if split > 0 {
            formation.ring.sort_unstable_by(|a, b| a.2.total_cmp(&b.2));
        }
        let (outer, inner) = formation.ring.split_at_mut(split);
        let radius = profile.ring[1].max(3.);
        surround(
            outer,
            profile.ring[0].max(radius + 1.),
            target.position,
            axis,
            traffic,
            orders,
        );
        surround(inner, radius, target.position, axis, traffic, orders);
        return;
    }

    // 0x42f630/0x42f730 use the remaining setup time from 0x40aea0.
    let shrink = match strategy {
        2 => (1. + profile.formation_2[0]) * 0.2,
        3 => profile.formation_3[0] * 0.4,
        _ => 0.,
    };
    let scale = 1. - shrink * (formation.buildup / 4.).min(1.);
    let (rows, cap) = slots(strategy);
    let slot_at = |x: f32, z: f32| {
        let point = target.position + side * x + nose * z;
        if !clear(traffic, point) {
            return None;
        }
        let lane = network
            .recover_pursuit_lane(point, nose)
            .filter(|hit| hit.offset_m <= 5. && hit.direction.dot(nose) > 0.45)?;
        let role = if x < 0. {
            Role::Left
        } else if x > 0. {
            Role::Right
        } else if z > 0. {
            Role::Lead
        } else {
            Role::Trail
        };
        Some(Order {
            role,
            tactic: match role {
                Role::Lead => Tactic::Intercept,
                Role::Trail => Tactic::Follow,
                _ => Tactic::Flank,
            },
            point: Some(point),
            lane: Some(lane.lane),
            reason: "Moving into pursuit formation",
            ..Order::TRAIL
        })
    };
    let mut candidates = [None; 6];
    for (i, &(x, z, priority)) in rows.iter().enumerate() {
        let Some(order) = slot_at(x * scale, z * scale) else {
            continue;
        };
        let point = order.point.unwrap();
        let cost: f32 = formation
            .ring
            .iter()
            .map(|&(i, _, _)| units[i].state.position.distance(point))
            .sum();
        candidates[i] = Some((priority, cost, order));
    }

    // 0x4404f0 visits sorted priorities, takes the smaller total separation
    // within each tier (last row wins ties), then removes the selected slot.
    let mut chosen = [None; 6];
    for slot in chosen.iter_mut().take(cap.min(formation.ring.len())) {
        let mut best = (u8::MAX, f32::INFINITY);
        let mut index = None;
        for (i, &candidate) in candidates.iter().enumerate() {
            if let Some((priority, cost, _)) = candidate {
                if priority <= best.0 && cost <= best.1 {
                    index = Some(i);
                    best = (priority, cost);
                }
            }
        }
        let Some(i) = index else { break };
        *slot = candidates[i].take().map(|(_, _, order)| order);
    }
    match_formation(&mut chosen, units, orders, nose, eligible);
    if (1..=3).contains(&strategy) {
        update_action(
            formation, strategy, profile, now, dt, target, traffic, units, orders,
        );
    }

    // 0x4414e0 assigns excess units to alternating forward / rear slots.
    // These use the default goal and cannot contribute to the contact timer.
    let count = formation
        .ring
        .iter()
        .filter(|&&(i, _, _)| orders[i].point.is_none())
        .count();
    if count > 0 {
        formation.overflow.clear();
        for i in 0..count {
            let x = [0., 3.5, -3.5][i / 2 % 3];
            let z = 25. + 5. * (i / 6) as f32;
            formation
                .overflow
                .push(slot_at(x, if i % 2 == 0 { z } else { -z }));
        }
        match_formation(&mut formation.overflow, units, orders, nose, eligible);
    }
}

fn update_action(
    formation: &mut Formation,
    strategy: u32,
    profile: &Profile,
    now: f32,
    dt: f32,
    target: State,
    traffic: &[TrafficBody],
    units: &[Candidate],
    orders: &mut [Order],
) {
    // 0x443627..0x443aec. Only 1, 2 and 3 enable contact. The goal strings
    // at 0x892f84 and 0x892f00 identify PIT and Ram respectively.
    let (action, minimum, threshold, tolerance, duration) = match strategy {
        1 => (Tactic::Pit, 1, 1.2, 2., 2.),
        2 => (Tactic::Ram, 2, 4., 4., profile.formation_2[1]),
        3 => (Tactic::Ram, 2, 4., 4., profile.formation_3[1]),
        _ => return,
    };
    if now >= formation.contact_until {
        let mut count = 0;
        let mut error = 0.;
        for (unit, order) in units.iter().zip(orders.iter()) {
            let Some(point) = order.point else { continue };
            let distance = (unit.state.position - point).with_y(0.).length();
            if distance < 4. {
                count += 1;
                error += distance;
            }
        }
        if count == 0 || !clear(traffic, target.position) {
            formation.buildup = 0.;
            return;
        }
        let rate = (2. - error / count as f32 / tolerance).clamp(-1., 1.);
        formation.buildup = (formation.buildup + dt * rate).max(0.);
        if formation.buildup < threshold {
            return;
        }
        if count < minimum {
            formation.buildup = threshold - 0.01;
            return;
        }
        formation.buildup = 0.;
        formation.contact_until = now + duration;
    }
    if clear(traffic, target.position) {
        for order in orders.iter_mut().filter(|order| order.point.is_some()) {
            *order = Order {
                role: Role::Contact,
                tactic: action,
                point: Some(target.position),
                contact: true,
                reason: "Formation ready for contact",
                ..Order::TRAIL
            };
        }
    }
}
