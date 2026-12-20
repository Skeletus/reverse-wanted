//! Shared player pursuit decisions layered on the installed formation strategy.
//! Times, scoring weights and speed margins are host tuning in SI units.
use super::*;
use crate::police_prediction::{Forecast, Sample};

impl Order {
    // This is still a route task. Never enable contact or direct pursuit
    // controls against an unobserved target.
    pub(crate) fn fast_search(self) -> bool {
        self.role == Role::Search && self.tactic == Tactic::Intercept
    }
}

#[derive(Default)]
pub(crate) struct Command {
    meetings: [Option<Sample>; 2],
    pub unseen: f32,
    pub fix_age: f32,
    pub plan: &'static str,
}

impl Command {
    // Poses for ground navigation must stop following the player behind cover.
    // Keep the last observation immutable so the extrapolation cannot drift.
    pub fn estimate(&self, mut last: State, forecast: &Forecast) -> State {
        if self.unseen == 0. {
            // Coast only between sight samples. Keep lateral lane offsets.
            last.position += last.velocity * self.fix_age;
            last.yaw += last.angular_velocity.y * self.fix_age;
            return last;
        }
        if let Some((sample, speed)) = forecast.search(self.fix_age) {
            last.position = sample.position;
            last.speed = speed;
            let nose = if forecast.reversing {
                -sample.direction
            } else {
                sample.direction
            };
            last.yaw = (-nose.x).atan2(-nose.z);
        } else {
            last.speed *= (1. - self.fix_age / 3.).max(0.);
        }
        last.velocity = forward(last.yaw) * last.speed;
        last.angular_velocity = Vec3::ZERO;
        last
    }

    pub fn coordinate(
        &mut self,
        target: State,
        forecast: &Forecast,
        site: Option<Vec3>,
        witness: Option<usize>,
        traffic: &[TrafficBody],
        units: &[Candidate],
        orders: &mut [Order],
    ) {
        let searching = self.unseen > 0.;
        let turning = forecast.reversing || forecast.turn_rate.abs() > 0.72;
        let approach = site.filter(|&p| {
            let delta = p - target.position;
            delta.dot(forward(target.yaw)) > 0.
                && delta.length() < (forecast.speed * 4.).clamp(65., 165.)
        });
        let slow = forecast.speed < 9.;
        let report = searching.then(|| forecast.search(self.fix_age)).flatten();
        // Aim down the remembered route so a fast chaser doesn't brake for
        // the projected car's current lane end. Both samples freeze at the
        // same endpoint when the forecast runs out.
        let fast_report = searching && forecast.fast_report();
        let sprint = report
            .filter(|_| approach.is_none() && forecast.fast_search(self.fix_age))
            .map(|(current, speed)| {
                let goal = forecast
                    .search(self.fix_age + 1.25)
                    .map_or(current, |s| s.0);
                (current, goal, speed)
            });
        self.plan = if searching {
            "Search last route"
        } else if turning || forecast.braking {
            "Regroup"
        } else if approach.is_some() {
            "Hold behind roadblock"
        } else if slow {
            "Contain"
        } else {
            "Pursue"
        };

        // Never pull the closest available observer away from the player.
        let observer = witness.or_else(|| {
            units
                .iter()
                .enumerate()
                .filter(|(_, u)| !u.recovering)
                .min_by(|(_, a), (_, b)| {
                    a.state
                        .position
                        .distance_squared(target.position)
                        .total_cmp(&b.state.position.distance_squared(target.position))
                })
                .map(|(i, _)| i)
        });
        // Only a recent ground sighting permits a high-speed approach. A
        // predicted search point or helicopter report alone is insufficient.
        let moving = !turning && !forecast.braking && approach.is_none();
        let fast_contact = if !searching
            && !turning
            && approach.is_none()
            && witness.is_some()
            && self.fix_age <= 0.28
        {
            assign_fast_ram(target, forecast.braking, traffic, units, orders)
        } else {
            None
        };
        // A formation action can invite several units. Prefer one aligned
        // participant with a clear approach, retaining it on a close bid.
        let formation_contact = units
            .iter()
            .zip(orders.iter())
            .enumerate()
            .filter(|(_, (unit, order))| {
                // Never fall back to a formation invitation after rejecting
                // a fast approach for traffic, loss of sight or overtaking.
                order.contact
                    && !order.fast_ram()
                    && !unit.recovering
                    && forecast.speed < HIGH_SPEED
                    && unit.state.speed < HIGH_SPEED
            })
            .filter_map(|(i, (u, _))| {
                let delta = target.position - u.state.position;
                let approach = forward(u.state.yaw);
                if delta.y.abs() > 2.5
                    || delta.dot(approach) < -2.
                    || approach.dot(forward(target.yaw)) < 0.45
                {
                    return None;
                }
                let cost = delta.length() + delta.dot(approach.cross(Vec3::Y)).abs()
                    - if u.role == Role::Contact { 3. } else { 0. };
                Some((i, cost))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index);
        let contact = fast_contact.or(formation_contact);
        let mut search_leader = None;
        for (i, (unit, order)) in units.iter().zip(orders.iter_mut()).enumerate() {
            if unit.recovering {
                if order.contact {
                    *order = Order::RECOVER;
                }
                continue;
            }
            if searching {
                if let Some((current, goal, speed)) = sprint {
                    if let Some((cost, pursuit)) = search_order(unit, current, goal, speed) {
                        *order = pursuit;
                        if search_leader.is_none_or(|(_, best)| cost < best) {
                            search_leader = Some((i, cost));
                        }
                        continue;
                    }
                }
                let point = report.map_or(target.position, |(sample, _)| sample.position);
                let gap = point.distance(unit.state.position);
                let pace = if !fast_report
                    && self.fix_age < 5.
                    && !turning
                    && !forecast.braking
                    && forecast.confidence > 0.45
                {
                    (forecast.speed + 10.)
                        .min((12. * gap).sqrt())
                        .clamp(22., 52.)
                } else {
                    22.
                };
                *order = Order {
                    role: Role::Search,
                    point: Some(point),
                    lane: report.map(|(sample, _)| sample.lane),
                    pace: Some(pace),
                    reason: "Check last known route",
                    ..Order::TRAIL
                };
                continue;
            }
            if let Some(site) = approach {
                let offset = unit.state.position - site;
                let axis = forward(target.yaw);
                let facing = forward(unit.state.yaw).dot(axis);
                // Leave a second line beyond the barricade. If oncoming
                // reserves stop right against it, the released officers
                // and the units making a U-turn block one another.
                let downstream = offset.dot(axis) > 0.;
                let clearance = if downstream { 36. } else { 13. };
                let pace = if downstream && facing > 0.5 {
                    (forecast.speed + 0.6 * (clearance - offset.dot(axis)))
                        .clamp(0., forecast.speed + 6.)
                } else {
                    ((offset.length() - clearance).max(0.) * 10.).sqrt()
                };
                *order = Order {
                    pace: Some(pace),
                    reason: if downstream {
                        "Cover the roadblock exit"
                    } else {
                        "Leave space for the roadblock"
                    },
                    ..Order::TRAIL
                };
            } else if fast_contact == Some(i) {
                // A brief straight-line deceleration can be a gear change.
                // Keep the already committed car on a clear final approach.
                self.plan = "High-speed ram";
            } else if turning || (forecast.braking && !slow) {
                *order = Order {
                    pace: Some((forecast.speed + 6.).max(14.)),
                    reason: "Reassess target direction",
                    ..Order::TRAIL
                };
            } else if order.contact && (contact != Some(i) || forecast.braking) {
                *order = Order::TRAIL;
            }
        }

        if !searching && moving && contact.is_none() {
            reserve_oncoming_block(target, units, orders);
        }
        // The nearest witness may be ahead or facing the wrong direction.
        // Keep a real chase car behind the target while the others intercept.
        let pursuer = if let Some((index, _)) = search_leader {
            Some(index)
        } else if !searching && moving && !slow {
            reserve_pursuer(target, units, orders)
        } else {
            None
        };
        let previous = std::mem::take(&mut self.meetings);
        if !slow && moving && forecast.confidence > 0.38 && (!fast_report || sprint.is_some()) {
            let distance = (forecast.speed * (3.8 + self.unseen.min(6.))).clamp(55., 365.);
            let primary = forecast.ahead(distance);
            // Do not send two cars to neighbouring lanes on the same exit.
            let secondary = forecast
                .fork_distance
                .filter(|&d| d < distance + 18.)
                .and_then(|fork| {
                    let past = distance.max(fork + 38.);
                    let other = forecast.alternative(past)?;
                    let main = forecast.ahead(past)?;
                    (other.position.distance(main.position) > 14. && other.confidence > 0.07)
                        .then_some(other)
                });
            let mut first = None;
            for (slot, (role, sample)) in [(Role::Cutoff, primary), (Role::Cover, secondary)]
                .into_iter()
                .enumerate()
            {
                let Some(mut goal) = sample else { continue };
                // A long, fast search can overtake the ordinary intercept
                // horizon. Don't dispatch units back to a passed rendezvous.
                if sprint.is_some_and(|(_, lead, _)| goal.eta <= lead.eta) {
                    continue;
                }
                // A continuously rolling goal would drive the interceptor
                // away from the chase. Hold a meeting point until the player
                // approaches it, or that exit leaves the projected route.
                if let Some(old) = previous[slot].filter(|_| !searching) {
                    let gap = old.position.distance(target.position);
                    if gap < 33. {
                        continue;
                    }
                    for n in 0..=10 {
                        let at = gap + 6. * n as f32;
                        let probe = if slot == 0 {
                            forecast.ahead(at)
                        } else {
                            forecast.alternative(at)
                        };
                        if let Some(sample) = probe.filter(|s| {
                            s.lane == old.lane && s.position.distance(old.position) < 6.
                        }) {
                            goal = Sample {
                                eta: sample.eta,
                                confidence: sample.confidence,
                                ..old
                            };
                            break;
                        }
                    }
                }
                if role == Role::Cutoff && goal.confidence < 0.26 {
                    continue;
                }
                if site.is_some_and(|p| p.distance(goal.position) < 42.)
                    || traffic.iter().any(|body| {
                        body.state.position.distance(goal.position) < body.half_length + 5.
                    })
                {
                    continue;
                }
                let choice = units
                    .iter()
                    .enumerate()
                    .filter(|(i, u)| {
                        !u.recovering
                            && Some(*i) != observer
                            && Some(*i) != pursuer
                            && Some(*i) != first
                            && !orders[*i].contact
                            && !orders[*i].oncoming_block()
                            && !(role == Role::Cutoff && orders[*i].fast_search())
                            && (searching || u.state.position.distance(target.position) > 24.)
                    })
                    .filter(|(_, u)| {
                        // A car behind on the same road cannot take a shortcut
                        // through the player. A low-probability exit is worth
                        // covering only if someone is already on that arm.
                        if searching {
                            return true;
                        }
                        let delta = u.state.position - target.position;
                        let nose = forward(target.yaw);
                        let across = delta.dot(nose.cross(Vec3::Y)).abs();
                        if delta.dot(nose) < -5. && across < 10. {
                            return false;
                        }
                        role != Role::Cover
                            || goal.confidence >= 0.25
                            || (across > 10.
                                && delta.dot(goal.direction) > 8.
                                && forward(u.state.yaw).dot(goal.direction) > 0.5)
                    })
                    .filter_map(|(i, u)| Some((i, arrival_score(u, goal, role, searching)?)))
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                let Some((i, _)) = choice else { continue };
                self.meetings[slot] = Some(goal);
                first = Some(i);
                if !searching {
                    self.plan = if role == Role::Cover {
                        "Cover exits"
                    } else {
                        "Intercept"
                    };
                }
                let remaining = units[i].state.position.distance(goal.position);
                let pace = if searching {
                    28.
                } else {
                    (forecast.speed + 12.).clamp(24., 58.)
                };
                orders[i] = Order {
                    role,
                    tactic: Tactic::Intercept,
                    lane: Some(goal.lane),
                    point: Some(goal.position),
                    pace: Some(pace.min((remaining * 11.).sqrt().max(4.))),
                    reason: if role == Role::Cover {
                        "Cover alternate exit"
                    } else if searching {
                        "Sweep predicted route"
                    } else {
                        "Intercept predicted exit"
                    },
                    ..Order::TRAIL
                };
            }
        }
        space_followers(units, orders);
    }
}

fn search_order(
    unit: &Candidate,
    current: Sample,
    goal: Sample,
    speed: f32,
) -> Option<(f32, Order)> {
    let state = unit.state;
    let delta = current.position - state.position;
    let nose = forward(state.yaw);
    let gap = delta.with_y(0.).length();
    // Through a bend, the chaser and the report may have different
    // tangents. Accept a car approaching along either stretch, but not one
    // already beyond the estimate or rushing towards it head-on.
    if delta.dot(nose) <= 0.
        || nose.dot(current.direction) < -0.35
        || delta.y.abs() > 4. + 0.13 * gap
    {
        return None;
    }
    let alignment = nose.dot(delta.with_y(0.).normalize_or_zero());
    let cost = gap + 30. * (1. - alignment) - 0.6 * state.speed.max(0.);
    let surplus = ((gap - 8.).max(0.) * 0.4).min(34.);
    let pace = (speed + surplus).clamp(22., 400. / 3.6);
    Some((
        cost,
        Order {
            role: Role::Search,
            tactic: Tactic::Intercept,
            point: Some(goal.position),
            lane: Some(goal.lane),
            pace: Some(pace),
            reason: "Pursue last reported route",
            ..Order::TRAIL
        },
    ))
}

fn reserve_pursuer(target: State, units: &[Candidate], orders: &mut [Order]) -> Option<usize> {
    let axis = target.velocity.with_y(0.).try_normalize()?;
    let side = axis.cross(Vec3::Y);
    let (i, _) = units
        .iter()
        .enumerate()
        .filter_map(|(i, u)| {
            let delta = target.position - u.state.position;
            let gap = delta.dot(axis);
            let lateral = delta.dot(side).abs();
            let alignment = forward(u.state.yaw).dot(axis);
            if u.recovering
                || orders[i].contact
                || delta.y.abs() > 4.
                || gap < 2.
                || lateral > 12.
                || alignment < 0.55
            {
                return None;
            }
            // Weigh separation half a second from now. A faster backup
            // can take over from a stalled or badly aligned incumbent.
            let separation = gap + 0.5 * (target.velocity - u.state.velocity).dot(axis);
            let cost = separation.max(0.) + lateral * 2. + (1. - alignment) * 15.
                - if u.role == Role::Trail { 4. } else { 0. };
            Some((i, cost))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    // Keep the final approach into a flank/contact slot and leave the
    // low-speed surround intact. Further back, chase the moving target
    // directly instead of braking for a slot 13–25 m behind it.
    let close_flank = matches!(orders[i].role, Role::Left | Role::Right)
        && units[i].state.position.distance_squared(target.position) < 12. * 12.;
    if !close_flank {
        orders[i] = Order {
            reason: "Maintain pursuit pressure",
            ..Order::TRAIL
        };
    }
    Some(i)
}

// Estimate time to the meeting point including acceleration and steering.
// Prefer the incumbent on similar bids. Role is stored on the physical unit,
// so a retirement that renumbers the vector cannot transfer its assignment.
fn arrival_score(unit: &Candidate, goal: Sample, role: Role, searching: bool) -> Option<f32> {
    let delta = goal.position - unit.state.position;
    let distance = delta.length();
    let alignment = forward(unit.state.yaw).dot(delta.normalize_or_zero());
    if delta.y.abs() > 9. || (alignment < -0.45 && distance > 9.) {
        return None;
    }
    let v = unit.state.speed.max(0.) * alignment.max(0.);
    let acceleration = if unit.heavy { 4. } else { 6. };
    let t = (2. * distance / ((v * v + 2. * acceleration * distance).sqrt() + v).max(1.))
        .max(distance / 50.)
        + (1. - alignment) * 0.85;
    if !searching && t > goal.eta + 0.85 {
        return None;
    }
    Some(t - if unit.role == role { 0.85 } else { 0. })
}

fn space_followers(units: &[Candidate], orders: &mut [Order]) {
    for (i, (unit, order)) in units.iter().zip(orders).enumerate() {
        if unit.recovering || order.contact || order.oncoming_block() {
            continue;
        }
        let nose = forward(unit.state.yaw);
        let side = nose.cross(Vec3::Y);
        let speed = unit.state.speed.max(0.);
        let spacing = 6. + 0.32 * speed;
        for (j, other) in units.iter().enumerate() {
            if i == j {
                continue;
            }
            let delta = other.state.position - unit.state.position;
            let gap = delta.dot(nose);
            if gap > 0.
                && gap < spacing + 18.
                && delta.dot(side).abs() < 2.4
                && delta.y.abs() < 2.5
                && forward(other.state.yaw).dot(nose) > 0.7
            {
                // Ease off before a rapidly closing gap collapses. Keep
                // adjacent lanes and cars accelerating away unconstrained.
                let front = other.state.velocity.dot(nose);
                if gap >= spacing && gap - spacing >= (speed - front).max(0.) * 0.65 {
                    continue;
                }
                let pace = (front + 0.8 * (gap - spacing)).max(0.);
                order.pace = Some(order.pace.unwrap_or(f32::INFINITY).min(pace));
                order.reason = "Space out behind another unit";
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::police_prediction::{
        tests::{car, junction, long_junction},
        Predictor,
    };

    fn unit(position: Vec3, yaw: f32) -> Candidate {
        Candidate {
            state: State {
                position,
                yaw,
                ..car()
            },
            heavy: false,
            recovering: false,
            role: Role::Trail,
        }
    }

    fn fast_unit(position: Vec3, speed: f32) -> Candidate {
        let mut candidate = unit(position, 0.);
        candidate.state.speed = speed;
        candidate.state.velocity = Vec3::NEG_Z * speed;
        candidate
    }

    #[test]
    fn fast_ram_commits_one_chaser_across_strategy_changes_and_hands_off_on_cooldown() {
        let target = fast_unit(car().position, 65.).state;
        let mut predictor = Predictor::default();
        predictor.update(&long_junction(), target, 0.125);
        let mut command = Command::default();
        let mut units = [
            fast_unit(target.position + Vec3::Z * 75., 32.),
            fast_unit(target.position + Vec3::new(3.7, 0., 31.), 80.),
            fast_unit(target.position - Vec3::Z * 90., 65.),
        ];
        let mut orders = [Order::TRAIL; 3];
        command.coordinate(
            target,
            &predictor.forecast,
            None,
            Some(0),
            &[],
            &units[..1],
            &mut orders[..1],
        );
        assert!(
            orders[0].fast_ram(),
            "the sole chaser is still accelerating"
        );
        assert_eq!(
            (orders[0].role, orders[0].tactic),
            (Role::Contact, Tactic::Ram)
        );
        assert_eq!(orders[0].point, Some(target.position));
        units[0].role = orders[0].role;
        units[0].state.position.z += 10.;
        // The next strategy invites a nearer, faster car to make contact.
        orders[0] = Order::TRAIL;
        orders[1] = Order {
            role: Role::Contact,
            tactic: Tactic::Pit,
            contact: true,
            ..Order::TRAIL
        };
        command.coordinate(
            target,
            &predictor.forecast,
            None,
            Some(1),
            &[],
            &units,
            &mut orders,
        );
        assert!(orders[0].fast_ram() && orders[0].contact);
        assert!(!orders[1].contact);
        assert_eq!(orders[2].role, Role::Cutoff);

        // The ordinary approach limit must not cancel a committed run
        // when the officer gets close enough to touch the player's car.
        units[0].state.position = target.position + Vec3::Z * 5.;
        units[0].state.velocity = Vec3::NEG_Z * 75.;
        units[0].state.speed = 75.;
        command.coordinate(
            target,
            &predictor.forecast,
            None,
            Some(0),
            &[],
            &units,
            &mut orders,
        );
        approach_limits(target, &units, &mut orders);
        assert!(orders[0].fast_ram() && orders[0].pace.is_none());

        // Drive marks a unit recovering while the impact cooldown is active.
        units[0].recovering = true;
        units[0].state.position.x = -5.;
        orders[0] = Order::RECOVER;
        command.coordinate(
            target,
            &predictor.forecast,
            None,
            Some(1),
            &[],
            &units,
            &mut orders,
        );
        assert_eq!(orders[0].role, Role::Recover);
        assert!(orders[1].fast_ram());
        assert_eq!(orders.iter().filter(|o| o.contact).count(), 1);
    }

    #[test]
    fn fast_ram_can_finish_but_cannot_start_while_the_target_brakes() {
        let target = fast_unit(car().position, 55.).state;
        let mut predictor = Predictor::default();
        predictor.update(&long_junction(), target, 0.125);
        predictor.forecast.braking = true;
        let mut command = Command::default();
        let mut near = fast_unit(target.position + Vec3::Z * 20., 78.);
        let mut check = |unit| {
            let mut orders = [Order::TRAIL];
            command.coordinate(
                target,
                &predictor.forecast,
                None,
                Some(0),
                &[],
                &[unit],
                &mut orders,
            );
            orders[0].fast_ram()
        };
        assert!(!check(fast_unit(near.state.position, 78.)));
        near.role = Role::Contact;
        assert!(check(near));
        let mut far = fast_unit(target.position + Vec3::Z * 60., 78.);
        far.role = Role::Contact;
        assert!(!check(far));
    }

    #[test]
    fn fast_ram_requires_fresh_sight_and_an_open_rear_approach() {
        let target = fast_unit(car().position, 60.).state;
        let mut predictor = Predictor::default();
        predictor.update(&long_junction(), target, 0.125);
        let mut command = Command::default();
        let mut units = [fast_unit(target.position + Vec3::Z * 45., 70.)];
        let mut orders = [Order::TRAIL];
        let blocked = TrafficBody {
            state: fast_unit(target.position + Vec3::Z * 24., 10.).state,
            half_length: 2.3,
            half_width: 1.,
            lane: Some(0),
            blocked: false,
        };
        let mut check =
            |cmd: &mut Command, units: &[Candidate], witness, traffic: &[TrafficBody]| {
                cmd.coordinate(
                    target,
                    &predictor.forecast,
                    None,
                    witness,
                    traffic,
                    units,
                    &mut orders,
                );
                orders[0]
            };
        assert!(check(&mut command, &units, Some(0), &[]).fast_ram());
        units[0].role = Role::Contact;
        assert!(!check(&mut command, &units, Some(0), &[blocked]).contact);
        assert!(check(&mut command, &units, Some(0), &[]).fast_ram());
        assert!(!check(&mut command, &units, None, &[]).contact);
        command.fix_age = 0.5;
        assert!(!check(&mut command, &units, Some(0), &[]).contact);
        command.unseen = 0.5;
        let search = check(&mut command, &units, None, &[]);
        assert!(search.route_task() && !search.contact);
        command.unseen = 0.;
        command.fix_age = 0.;
        assert!(check(&mut command, &units, Some(0), &[]).fast_ram());
        units[0].state.position = target.position - Vec3::Z * 2.;
        assert!(!check(&mut command, &units, Some(0), &[]).contact);
    }

    #[test]
    fn fast_ram_never_drives_through_a_disabled_teammate() {
        let target = fast_unit(car().position, 55.).state;
        let mut units = [
            fast_unit(target.position + Vec3::Z * 44., 60.),
            fast_unit(target.position + Vec3::Z * 24., 0.),
        ];
        units[1].recovering = true;
        let mut orders = [Order::TRAIL, Order::RECOVER];
        assert_eq!(
            assign_fast_ram(target, false, &[], &units, &mut orders),
            None
        );
        units[1].state.position.x = 4.;
        assert_eq!(
            assign_fast_ram(target, false, &[], &units, &mut orders),
            Some(0)
        );
        assert!(orders[0].fast_ram());
        assert_eq!(orders[1].role, Role::Recover);
    }

    #[test]
    fn front_witness_keeps_a_chaser_and_only_a_spare_takes_the_shortcut() {
        let mut predictor = Predictor::default();
        let target = car();
        predictor.update(&junction(), target, 0.125);
        let mut command = Command::default();
        let mut units = [
            unit(Vec3::NEG_Z * 5., 0.),
            unit(Vec3::Z * 37., 0.),
            unit(Vec3::NEG_Z * 36., 0.),
            unit(Vec3::Z * 58., 0.),
        ];
        let formation = Order {
            point: Some(target.position + Vec3::Z * 25.),
            lane: Some(0),
            ..Order::TRAIL
        };
        for chaser in [1, 3] {
            let mut orders = [Order::TRAIL, formation, Order::TRAIL, formation];
            if chaser == 3 {
                units[1].recovering = true;
                orders[1] = Order::RECOVER;
            }
            command.coordinate(
                target,
                &predictor.forecast,
                None,
                Some(0),
                &[],
                &units,
                &mut orders,
            );
            assert_eq!(orders[0].role, Role::Trail);
            assert_eq!(orders[2].role, Role::Cutoff);
            assert_eq!(orders[chaser].role, Role::Trail);
            assert!(orders[chaser].point.is_none() && orders[chaser].lane.is_none());
            assert!(!orders.iter().any(|o| o.role == Role::Cover));
        }
    }

    #[test]
    fn one_oncoming_blocker_keeps_the_crossing_until_passed() {
        let mut predictor = Predictor::default();
        let target = car();
        let graph = junction();
        predictor.update(&graph, target, 0.125);
        let mut command = Command::default();
        let oncoming = |x, y, z| {
            let mut u = unit(Vec3::new(x, y, z), std::f32::consts::PI);
            u.state.velocity = Vec3::Z * 20.;
            u
        };
        let mut units = [
            // 4.2 m rise over 48 m matches the grade on lane 10068.
            oncoming(4., 4.2, -38.),
            oncoming(9., 0., -42.),
            oncoming(0., 6., -18.),
            Candidate {
                recovering: true,
                ..oncoming(0., 0., -18.)
            },
        ];
        let mut orders = Vec::new();
        plan(
            Tactic::Auto,
            1,
            target,
            &graph,
            &[],
            &units[..1],
            &mut orders,
        );
        assert!(orders[0].oncoming_block());
        let mut check = |command: &mut Command, units: &[Candidate], expected| {
            reset_orders(units, &mut orders);
            command.coordinate(
                target,
                &predictor.forecast,
                None,
                Some(0),
                &[],
                units,
                &mut orders,
            );
            assert_eq!(orders.iter().position(|o| o.oncoming_block()), expected);
            assert!(orders.iter().filter(|o| o.oncoming_block()).count() <= 1);
        };
        check(&mut command, &units, Some(0));
        units[0].role = Role::Block;
        units[0].state.yaw = std::f32::consts::FRAC_PI_2;
        units[0].state.position = Vec3::new(1., 0.8, 0.);
        check(&mut command, &units, Some(0));
        units[0].state.position.z = target.position.z + 1.;
        check(&mut command, &units, Some(1));
        command.unseen = 1.;
        check(&mut command, &units, None);
    }

    #[test]
    fn tiny_position_changes_do_not_make_flankers_trade_sides() {
        let mut units = [unit(Vec3::X * 0.2, 0.), unit(Vec3::NEG_X * 0.2, 0.)];
        units[0].role = Role::Left;
        units[1].role = Role::Right;
        let assign = |units: &[Candidate]| {
            let mut slots = [(Role::Left, -3.5), (Role::Right, 3.5)].map(|(role, x)| {
                Some(Order {
                    role,
                    point: Some(Vec3::X * x),
                    ..Order::TRAIL
                })
            });
            let mut orders = [Order::TRAIL; 2];
            match_formation(&mut slots, units, &mut orders, Vec3::NEG_Z, |_| true);
            orders.map(|o| o.role)
        };
        assert_eq!(assign(&units), [Role::Left, Role::Right]);
        units[0].state.position.x = 3.;
        units[1].state.position.x = -3.;
        assert_eq!(assign(&units), [Role::Right, Role::Left]);
    }

    #[test]
    fn formation_cars_anticipate_a_slow_teammate_but_leave_the_next_lane_free() {
        let mut front = unit(Vec3::ZERO, 0.);
        front.state.velocity = Vec3::NEG_Z * 10.;
        let mut rear = unit(Vec3::Z * 20., 0.);
        rear.state.speed = 40.;
        rear.state.velocity = Vec3::NEG_Z * rear.state.speed;
        let next_lane = unit(Vec3::new(3.5, 0., 20.), 0.);
        let mut orders = [Order {
            role: Role::Left,
            ..Order::TRAIL
        }; 3];
        space_followers(&[front, rear, next_lane], &mut orders);
        assert!(orders[0].pace.is_none() && orders[2].pace.is_none());
        assert!((10. ..12.).contains(&orders[1].pace.unwrap()));
    }

    #[test]
    fn approach_leaves_room_to_pass_until_contact_is_authorized() {
        let target = car();
        let mut following = unit(Vec3::Z * 18., 0.);
        following.state.speed = 36.;
        let alongside = unit(Vec3::new(3.5, 0., 18.), 0.);
        let mut orders = [
            Order {
                role: Role::Lead,
                ..Order::TRAIL
            },
            Order::TRAIL,
            Order {
                contact: true,
                ..Order::TRAIL
            },
        ];
        approach_limits(
            target,
            &[following, alongside, unit(Vec3::Z * 18., 0.)],
            &mut orders,
        );
        assert_eq!(orders[0].pace, Some(25.));
        assert!(orders[1].pace.is_none() && orders[2].pace.is_none());
    }

    #[test]
    fn split_at_a_fork_keep_the_witness_then_cancel_on_reversal() {
        let graph = junction();
        let mut predictor = Predictor::default();
        let mut target = car();
        predictor.update(&graph, target, 0.125);
        let mut command = Command::default();
        let units = [
            unit(Vec3::Z * 19., 0.),
            unit(Vec3::NEG_Z * 36., 0.),
            unit(Vec3::NEG_X * 36., std::f32::consts::FRAC_PI_2),
            Candidate {
                recovering: true,
                ..unit(Vec3::NEG_Z * 65., 0.)
            },
        ];
        let mut orders = [Order::TRAIL, Order::TRAIL, Order::TRAIL, Order::RECOVER];
        command.coordinate(
            target,
            &predictor.forecast,
            None,
            Some(0),
            &[],
            &units,
            &mut orders,
        );
        assert_eq!(
            orders.map(|o| o.role),
            [Role::Trail, Role::Cutoff, Role::Cover, Role::Recover]
        );
        assert_eq!(orders.map(|o| o.lane), [None, Some(2), Some(3), None]);
        let rendezvous = orders[1].point;
        target.position.z -= 2.5;
        predictor.update(&graph, target, 0.125);
        command.coordinate(
            target,
            &predictor.forecast,
            None,
            Some(0),
            &[],
            &units,
            &mut orders,
        );
        assert_eq!(orders[1].point, rendezvous);
        target.velocity *= -1.;
        target.speed *= -1.;
        predictor.update(&graph, target, 0.125);
        command.coordinate(
            target,
            &predictor.forecast,
            None,
            Some(0),
            &[],
            &units,
            &mut orders,
        );
        assert!(orders.iter().all(|o| !o.route_task() && !o.contact));
        assert_eq!(command.plan, "Regroup");
        command.unseen = 1.;
        command.fix_age = 1.;
        let estimate = command.estimate(target, &predictor.forecast);
        assert!(estimate.velocity.z > 0. && estimate.position.z > target.position.z);
    }

    #[test]
    fn roadblock_approach_leaves_the_release_lane_open() {
        let mut predictor = Predictor::default();
        let target = car();
        predictor.update(&junction(), target, 0.125);
        let site = target.position + Vec3::NEG_Z * 55.;
        let units = [
            unit(target.position + Vec3::Z * 9., 0.),
            unit(site + Vec3::NEG_Z * 30., std::f32::consts::PI),
            unit(site + Vec3::NEG_Z * 20., 0.),
        ];
        let mut orders = [Order::TRAIL; 3];
        Command::default().coordinate(
            target,
            &predictor.forecast,
            Some(site),
            Some(0),
            &[],
            &units,
            &mut orders,
        );
        assert!(orders[0].pace.unwrap() >= target.speed);
        assert_eq!(orders[1].pace, Some(0.));
        assert!(orders[2].pace.unwrap() > target.speed);
        assert!(orders
            .iter()
            .all(|o| !o.oncoming_block() && !o.route_task()));
    }

    #[test]
    fn fast_search_keeps_chasers_on_the_main_road_and_covers_the_other_exit() {
        let target = State {
            speed: 300. / 3.6,
            velocity: Vec3::NEG_Z * (300. / 3.6),
            ..car()
        };
        let mut predictor = Predictor::default();
        predictor.update(&long_junction(), target, 0.125);
        let mut command = Command {
            unseen: 0.06,
            fix_age: 0.06,
            ..Default::default()
        };
        let estimate = command.estimate(target, &predictor.forecast);
        assert!(
            estimate.position.z > 0.,
            "estimate is still before the fork"
        );
        let units = [
            unit(Vec3::Z * 109., 0.),
            unit(Vec3::new(4., 0., 101.), 0.),
            unit(Vec3::NEG_X * 300., std::f32::consts::FRAC_PI_2),
            Candidate {
                recovering: true,
                ..unit(Vec3::NEG_X * 10., 0.)
            },
        ];
        let mut orders = [Order::TRAIL, Order::TRAIL, Order::TRAIL, Order::RECOVER];
        command.coordinate(
            estimate,
            &predictor.forecast,
            None,
            None,
            &[],
            &units,
            &mut orders,
        );
        for order in &orders[..2] {
            assert!(order.fast_search() && order.route_task());
            assert_eq!(order.lane, Some(2));
            assert!(order.point.unwrap().z < -90.);
            assert_eq!(order.pace, Some(400. / 3.6));
        }
        assert_eq!(orders[2].role, Role::Cover);
        assert_eq!(orders[2].lane, Some(3));
        assert!(!orders[2].fast_search());
        assert_eq!(orders[3].role, Role::Recover);
        assert!(orders.iter().all(|order| !order.contact));
    }

    #[test]
    fn fast_search_looks_through_bends_and_stays_at_the_last_waypoint_on_expiry() {
        let target = State {
            speed: 75.,
            velocity: Vec3::NEG_Z * 75.,
            ..car()
        };
        let mut predictor = Predictor::default();
        predictor.update(&long_junction(), target, 0.125);
        let mut command = Command::default();
        let units = [unit(Vec3::Z * 50., 0.)];
        let mut orders = [Order::TRAIL];
        let mut previous = None;
        for age in [2., 4., 8., 8.5, 10.] {
            command.unseen = age;
            command.fix_age = age;
            let estimate = command.estimate(target, &predictor.forecast);
            command.coordinate(
                estimate,
                &predictor.forecast,
                None,
                None,
                &[],
                &units,
                &mut orders,
            );
            let order = orders[0];
            assert_eq!(order.lane, Some(4));
            let goal = order.point.unwrap();
            assert!(goal.x < 0. && goal.z <= estimate.position.z);
            if age <= 4. {
                assert!(order.fast_search());
                assert!(order.pace.unwrap() >= 105.);
            }
            if age >= 8.5 {
                assert!(!order.fast_search());
                assert_eq!(order.pace, Some(22.));
                assert_eq!(previous, Some(goal));
                assert_eq!(estimate.position, goal);
            }
            previous = Some(goal);
        }
    }

    #[test]
    fn search_closes_on_the_last_report_then_reduces_speed() {
        let target = car();
        let mut predictor = Predictor::default();
        predictor.update(&junction(), target, 0.125);
        let units = [unit(target.position + Vec3::Z * 95., 0.)];
        let mut orders = [Order::TRAIL];
        for (age, pace) in [(1., 30.), (6., 22.)] {
            let mut command = Command {
                unseen: age,
                fix_age: age,
                ..Default::default()
            };
            let estimate = command.estimate(target, &predictor.forecast);
            command.coordinate(
                estimate,
                &predictor.forecast,
                None,
                None,
                &[],
                &units,
                &mut orders,
            );
            assert_eq!(orders[0].role, Role::Search);
            assert_eq!(orders[0].pace, Some(pace));
            assert!(!orders[0].fast_search());
            assert!(!orders[0].contact);
        }
    }

    #[test]
    fn roadblock_and_lost_sight_cancel_contact_and_keep_route_search_bounded() {
        let mut predictor = Predictor::default();
        let target = car();
        predictor.update(&junction(), target, 0.125);
        let mut command = Command::default();
        let units = [unit(Vec3::Z * 28., 0.), unit(Vec3::Z * 20., 0.)];
        let mut orders = [Order {
            role: Role::Contact,
            contact: true,
            ..Order::TRAIL
        }; 2];
        command.coordinate(
            target,
            &predictor.forecast,
            None,
            Some(1),
            &[],
            &units,
            &mut orders,
        );
        assert_eq!(orders.map(|o| o.contact), [false, true]);
        command.coordinate(
            target,
            &predictor.forecast,
            Some(Vec3::NEG_Z * 42.),
            Some(1),
            &[],
            &units,
            &mut orders,
        );
        assert!(orders.iter().all(|o| !o.contact && o.pace.is_some()));
        assert!(orders[0].pace.unwrap() < units[1].state.speed);
        command.unseen = 7.;
        command.fix_age = 7.;
        let estimate = command.estimate(target, &predictor.forecast);
        assert_eq!(estimate.speed, 0.);
        assert_eq!(
            estimate.position,
            predictor.forecast.in_seconds(3.).unwrap().position
        );
        command.coordinate(
            estimate,
            &predictor.forecast,
            None,
            None,
            &[],
            &units,
            &mut orders,
        );
        assert!(orders.iter().all(|o| o.route_task() && !o.contact));
        assert_eq!(orders[1].role, Role::Search);
        assert_eq!(orders[1].lane, Some(2));
    }
}
