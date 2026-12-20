//! A shared estimate from observed poses. No access to the player's input,
//! destination or route. The branching scores are host driving heuristics.
//! One forecast covers the whole squad. Route geometry is refreshed every
//! 125 ms (immediately on a heading change), with progress along the route
//! updated between observations. Callers decide when a sighting is available.
use glam::{Quat, Vec3};
use nfsmw_vehicle::{forward, State};
use rockport_world::navigation::{lane_center_point, Lane, Network};

const REPLAN: f32 = 0.125;
const HORIZON: f32 = 550.;
const ACCEL_TIME: f32 = 1.5;
const FAST_SEARCH_TIME: f32 = 8.5;
const SEARCH_TAPER: f32 = 1.5;
const SEARCH_LIMIT: f32 = 850.;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Sample {
    pub position: Vec3,
    pub direction: Vec3,
    pub lane: u32,
    /// Seconds from the most recent observation at estimated rolling speed.
    pub eta: f32,
    /// Relative certainty from 0 to 1, reduced at ambiguous junctions.
    pub confidence: f32,
}

struct Segment {
    end: f32,
    position: Vec3,
    direction: Vec3,
    lane: u32,
    probability: f32,
}

#[derive(Default)]
pub(crate) struct Forecast {
    pub speed: f32,
    pub braking: bool,
    pub reversing: bool,
    pub turn_rate: f32,
    pub confidence: f32,
    pub fork_distance: Option<f32>,
    acceleration: f32,
    advanced: f32,
    primary: Vec<Segment>,
    alternate: Vec<Segment>,
}

impl Forecast {
    /// Distance along connected lane centers, up to 550 m. Never extrapolate
    /// off the end of a road or repeat the last point at a dead end.
    pub fn ahead(&self, metres: f32) -> Option<Sample> {
        self.sample(&self.primary, metres)
    }

    /// Only distinct predictions beyond the first useful fork.
    pub fn alternative(&self, metres: f32) -> Option<Sample> {
        if metres <= self.fork_distance? {
            return None;
        }
        self.sample(&self.alternate, metres)
    }

    // Extrapolate acceleration briefly, then coast. Use a minimum rolling
    // speed for distant ETA queries so a stop cannot yield infinite times.
    fn projected_speed(&self) -> (f32, f32) {
        let start = self.speed.max(4.);
        let end = (start + self.acceleration * ACCEL_TIME).max(4.);
        (start, end)
    }

    fn projected_motion(&self, t: f32) -> (f32, f32) {
        let (start, end) = self.projected_speed();
        let ramp = t.min(ACCEL_TIME);
        let gain = (end - start) * ramp / ACCEL_TIME;
        let distance = ramp * (start + 0.5 * gain) + (t - ramp) * end;
        // At a stop, keep the time prediction near the last position.
        (distance * (self.speed / 4.).min(1.), start + gain)
    }

    pub fn in_seconds(&self, t: f32) -> Option<Sample> {
        if !t.is_finite() || t < 0. {
            return None;
        }
        self.ahead(self.projected_motion(t).0)
    }

    pub(crate) fn fast_report(&self) -> bool {
        self.speed >= 30.
            && self.confidence > 0.45
            && !self.reversing
            // A brief lift at a crest can still leave the car doing over
            // 140 km/h after the predicted deceleration. Follow that slower
            // projection instead of immediately falling to city search pace.
            && (!self.braking || self.speed >= 50. && self.projected_speed().1 >= 40.)
            && self.turn_rate.abs() <= 0.72
    }

    pub(crate) fn fast_search(&self, fix_age: f32) -> bool {
        self.fast_report() && self.search(fix_age).is_some_and(|(_, speed)| speed > 0.)
    }

    /// Search from the last sighting only. Returns a pose on the most likely
    /// connected route and signed speed in m/s. A patrol arriving late still
    /// checks the furthest supported point, even after the estimate expires.
    pub(crate) fn search(&self, fix_age: f32) -> Option<(Sample, f32)> {
        if !fix_age.is_finite() || fix_age < 0. {
            return None;
        }
        let (distance, speed) = if self.fast_report() {
            // Coast through a missed sighting or U-turn. Over the last 1.5 s
            // integrate a linear speed fade, so the search point never retreats.
            let horizon = if self.braking { 5. } else { FAST_SEARCH_TIME };
            let remaining = (horizon - fix_age).clamp(0., SEARCH_TAPER);
            let fraction = remaining / SEARCH_TAPER;
            let t = fix_age.min(horizon - 0.5 * (SEARCH_TAPER + remaining * fraction));
            let (distance, speed) = self.projected_motion(t);
            (distance, speed * fraction)
        } else {
            let sign = if self.reversing { -1. } else { 1. };
            let speed = sign * self.speed * (1. - fix_age / 3.).max(0.);
            (self.projected_motion(fix_age.min(3.)).0, speed)
        };
        let end = self.primary.last()?.end.min(self.advanced + SEARCH_LIMIT);
        let at = (self.advanced + distance).min(end);
        let sample = self.sample_at(&self.primary, at)?;
        Some((sample, if at >= end { 0. } else { speed }))
    }

    fn sample(&self, path: &[Segment], metres: f32) -> Option<Sample> {
        if !(0. ..=HORIZON).contains(&metres) {
            return None;
        }
        self.sample_at(path, self.advanced + metres)
    }

    fn sample_at(&self, path: &[Segment], at: f32) -> Option<Sample> {
        let metres = (at - self.advanced).max(0.);
        let segment = path.get(path.partition_point(|s| s.end < at))?;
        let (start, end) = self.projected_speed();
        let distance = (start + end) * 0.5 * ACCEL_TIME;
        let eta = if metres < distance {
            let velocity = (start * start + 2. * metres * (end - start) / ACCEL_TIME).sqrt();
            2. * metres / (velocity + start)
        } else {
            ACCEL_TIME + (metres - distance) / end
        };
        Some(Sample {
            position: segment.position + segment.direction * (at - segment.end),
            direction: segment.direction,
            lane: segment.lane,
            eta,
            confidence: self.confidence * segment.probability * (1. - 0.32 * metres / HORIZON),
        })
    }
}

#[derive(Default)]
pub(crate) struct Predictor {
    pub forecast: Forecast,
    last_position: Option<Vec3>,
    elapsed: f32,
    heading: Vec3,
    retained: Option<(u32, u32)>,
}

impl Predictor {
    pub fn reset(&mut self) {
        self.forecast.primary.clear();
        self.forecast.alternate.clear();
        self.forecast = Forecast {
            primary: std::mem::take(&mut self.forecast.primary),
            alternate: std::mem::take(&mut self.forecast.alternate),
            ..Default::default()
        };
        self.last_position = None;
        self.retained = None;
    }

    pub fn update(&mut self, network: &Network, target: State, dt: f32) {
        if !target.position.is_finite()
            || !target.velocity.is_finite()
            || !target.yaw.is_finite()
            || !target.speed.is_finite()
            || !target.angular_velocity.is_finite()
            || !dt.is_finite()
            || dt < 0.
        {
            self.reset();
            return;
        }
        let nose = forward(target.yaw);
        let motion = target.velocity.with_y(0.);
        let speed = if motion.length_squared() > 0.01 {
            motion.length()
        } else {
            target.speed.abs()
        };
        let reversing = if motion.length_squared() > 1. {
            motion.dot(nose) < -0.5
        } else {
            target.speed < -0.1
        };
        let facing = if reversing { -nose } else { nose };
        let heading = if speed > 1. {
            motion
                .try_normalize()
                .unwrap_or(facing)
                .lerp(facing, 0.2)
                .normalize_or_zero()
        } else {
            facing
        };
        let displacement = self.last_position.map(|p| target.position - p);
        let f = &mut self.forecast;
        let discontinuity = displacement.is_none_or(|v| v.length() > 6. + speed * dt * 2.)
            || reversing != f.reversing
            || dt > 0.5;
        if discontinuity {
            self.retained = None;
            f.acceleration = 0.;
            f.turn_rate = target.angular_velocity.y.clamp(-2., 2.);
        } else if dt > 0. {
            // Ignore single-frame collision spikes and damp speed jitter.
            let gain = dt / (0.18 + dt);
            f.acceleration += (((speed - f.speed) / dt).clamp(-14., 10.) - f.acceleration) * gain;
            f.turn_rate += (target.angular_velocity.y.clamp(-2., 2.) - f.turn_rate) * gain;
        }
        f.speed = speed;
        f.braking = f.acceleration < -2.5;
        f.reversing = reversing;
        self.last_position = Some(target.position);
        self.elapsed += dt;
        let step = displacement.unwrap_or_default().dot(heading).max(0.);
        // Recheck the actual exit as soon as the car crosses the fork. A
        // shallow lane change can commit to a ramp without a large yaw change.
        let crossing = f.fork_distance.is_some_and(|d| step > 0. && step >= d);
        if !discontinuity && !crossing && self.elapsed < REPLAN && self.heading.dot(heading) > 0.995
        {
            f.advanced += step;
            if let Some(d) = &mut f.fork_distance {
                *d = (*d - step).max(0.);
            }
            return;
        }
        let previous = (!discontinuity && speed >= 20.)
            .then(|| f.ahead(step))
            .flatten();
        self.elapsed = 0.;
        self.heading = heading;
        f.advanced = 0.;
        f.fork_distance = None;
        f.primary.clear();
        f.alternate.clear();
        f.confidence = 0.;
        let retained = self.retained.take();
        let Some(hit) = network.recover_pursuit_lane(target.position, heading) else {
            return;
        };
        let alignment = hit.direction.dot(heading);
        if hit.offset_m > 24. || (hit.position.y - target.position.y).abs() > 5. || alignment < 0.1
        {
            return;
        }
        // Avoid overcommitting to a route while sliding or nearly stationary.
        let distance_penalty = ((hit.offset_m as f32 - 4.).max(0.) / 20.).min(1.);
        f.confidence = (speed / 10.).min(1.)
            * alignment.min(1.)
            * (1. - distance_penalty)
            * if f.braking { 0.8 } else { 1. };
        // A yaw impulse alone is not a turn. Require two observations and
        // discard the filtered tail immediately when the player straightens.
        let yaw = target.angular_velocity.y;
        let intent = Intent {
            heading,
            speed,
            horizon: if f.fast_report() {
                f.projected_motion(FAST_SEARCH_TIME)
                    .0
                    .clamp(HORIZON, SEARCH_LIMIT)
            } else {
                HORIZON
            },
            turn: if discontinuity {
                0.
            } else {
                f.turn_rate.clamp(yaw.min(0.), yaw.max(0.))
            },
            retained,
        };
        // Just beyond the split the lane centers can still overlap. Resolve
        // near-ties using the observed travel direction over the two exits,
        // rather than lane ID or a few centimetres of lateral displacement.
        // Require matching origins and tangents before reusing lane progress.
        let lane = previous
            .filter(|p| {
                p.lane != hit.lane
                    && hit.distance_along_m < 35.
                    && p.direction.dot(hit.direction) > 0.995
                    && p.position.distance(hit.position) < 1.5
            })
            .and_then(|p| {
                let prior = network.lane(p.lane)?;
                let current = network.lane(hit.lane)?;
                if prior.from != current.from {
                    return None;
                }
                let miss = |lane| exit_direction(network, lane).map(|d| 10. * d.distance(heading));
                let previous_cost = p.position.distance(target.position) + miss(prior)?;
                let current_cost = hit.offset_m as f32 + miss(current)?;
                (previous_cost <= current_cost).then_some(p.lane)
            })
            .unwrap_or(hit.lane);
        if let Some(fork) = trace(
            network,
            &mut f.primary,
            &intent,
            lane,
            hit.distance_along_m as f32,
            0.,
            1.,
            true,
        ) {
            f.fork_distance = Some(fork.at);
            self.retained = Some((fork.from, fork.primary));
            trace(
                network,
                &mut f.alternate,
                &intent,
                fork.alternate,
                0.,
                fork.at,
                fork.probability,
                false,
            );
        }
    }
}

struct Intent {
    heading: Vec3,
    speed: f32,
    horizon: f32,
    turn: f32,
    retained: Option<(u32, u32)>,
}

impl Intent {
    fn desired(&self, incoming: Vec3, distance: f32) -> Vec3 {
        let seconds = distance / self.speed.max(6.);
        // At highway speed, wait for the velocity to start pointing into
        // the exit. Ordinary lane corrections and braking are common there.
        // At lower speed a sustained sharp yaw can precede a tight turn.
        let departing = incoming.cross(self.heading).y * self.turn.signum() > 0.09;
        let sharp = self.speed < 25. && self.turn.abs() > 0.5;
        let aim = if departing || sharp {
            Quat::from_rotation_y(self.turn * 0.6) * self.heading
        } else {
            self.heading
        };
        let near = ((1.9 - seconds) / 1.5).clamp(0., 1.);
        incoming.lerp(aim, near).normalize_or_zero()
    }
}

struct Fork {
    from: u32,
    primary: u32,
    alternate: u32,
    at: f32,
    probability: f32,
}

// Rockport ramps often share the first 25 m of tangent with the main road.
// Look through short connectors, stopping at the next independent choice.
fn exit_direction<'a>(network: &'a Network, mut lane: &'a Lane) -> Option<Vec3> {
    let mut span = Vec3::ZERO;
    let mut left = 60.;
    for _ in 0..4 {
        for pair in lane.points.windows(2) {
            let delta = Vec3::from(pair[1]) - Vec3::from(pair[0]);
            let length = delta.length();
            if length >= left {
                span += delta * (left / length);
                return span.with_y(0.).try_normalize();
            }
            span += delta;
            left -= length;
        }
        let mut next = network
            .successors(lane.id)
            .filter(|exit| exit.to != lane.from);
        let Some(through) = next.next() else { break };
        if next.next().is_some() {
            break;
        }
        lane = through;
    }
    span.with_y(0.).try_normalize()
}

fn trace(
    network: &Network,
    path: &mut Vec<Segment>,
    intent: &Intent,
    mut id: u32,
    mut skip: f32,
    mut at: f32,
    mut probability: f32,
    branch: bool,
) -> Option<Fork> {
    let mut fork = None;
    // Only the primary search route can need more than the usual 550 m.
    let horizon = if branch { intent.horizon } else { HORIZON };
    // Work is bounded even on a tiny cyclic custom track.
    for _ in 0..64 {
        let Some(lane) = network.lane(id) else { break };
        let offsets = network
            .native_lane_center_offsets(id)
            .unwrap_or([None; 2])
            .map(Option::unwrap_or_default);
        let mut start = lane_center_point(lane, 0, offsets);
        let mut incoming = Vec3::ZERO;
        for i in 1..lane.points.len() {
            let end = lane_center_point(lane, i, offsets);
            let delta = end - start;
            start = end;
            let length = delta.length();
            if length <= 0.0001 {
                continue;
            }
            incoming = delta / length;
            if skip >= length {
                skip -= length;
                continue;
            }
            at += length - skip;
            skip = 0.;
            path.push(Segment {
                end: at,
                position: end,
                direction: incoming,
                lane: id,
                probability,
            });
            if at >= horizon + 20. {
                return fork;
            }
        }
        skip = 0.;
        let mut exits = network
            .successors(id)
            .filter(|exit| exit.to != lane.from)
            .peekable();
        let Some(first) = exits.next() else { break };
        if exits.peek().is_none() {
            id = first.id;
            continue;
        }
        let incoming = incoming.with_y(0.).normalize_or_zero();
        // The current turn only informs the first choice, never a second
        // turn further down the projected road or the alternative route.
        let desired = if branch && fork.is_none() {
            intent.desired(incoming, at)
        } else {
            incoming
        };
        let road = network.native_edge_rules(id).and_then(|r| r.road);
        let mut best = None;
        let mut runner_up = None;
        for exit in std::iter::once(first).chain(exits) {
            let Some(direction) = exit_direction(network, exit) else {
                continue;
            };
            let same_road =
                road.is_some() && network.native_edge_rules(exit.id).and_then(|r| r.road) == road;
            // Chord distance stays sensitive at small angles. Keep the
            // previous route and road ID as tie-breakers worth ~1–2° each.
            let mut score = 1. - direction.distance(desired);
            if same_road {
                score += 0.03;
            }
            if intent.retained == Some((id, exit.id)) {
                score += 0.02;
            }
            let candidate = (score, exit.id, direction);
            if best.is_none_or(|(s, _, _)| score > s) {
                runner_up = best;
                best = Some(candidate);
            } else if runner_up.is_none_or(|(s, _, _)| score > s) {
                runner_up = Some(candidate);
            }
        }
        let Some((score, primary, direction)) = best else {
            break;
        };
        if let Some((second, alternate, other)) = runner_up {
            if other.dot(direction) < 0.995 && second > -0.8 {
                let certainty = (0.54 + 0.24 * (score - second)).min(0.96);
                if branch && fork.is_none() && at < HORIZON {
                    fork = Some(Fork {
                        from: id,
                        primary,
                        alternate,
                        at,
                        probability: probability * (1. - certainty),
                    });
                }
                probability *= certainty;
            }
        }
        id = primary;
    }
    fork
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use rockport_world::navigation::{Connection, NetworkData, Node};

    pub(crate) fn junction() -> Network {
        Network::new(junction_data()).unwrap()
    }

    fn junction_data() -> NetworkData {
        let nodes: Vec<_> = [
            [0., 0., 120.],
            [0., 0., 0.],
            [0., 0., -200.],
            [-90., 0., 0.],
        ]
        .into_iter()
        .enumerate()
        .map(|(id, position)| Node {
            id: id as u32,
            position,
        })
        .collect();
        let lanes = [(0, 1), (1, 0), (1, 2), (1, 3)]
            .into_iter()
            .enumerate()
            .map(|(id, (from, to))| Lane {
                id: id as u32,
                from: from as u32,
                to: to as u32,
                points: vec![nodes[from].position, nodes[to].position],
                sector: None,
                speed_limit_mps: None,
            })
            .collect();
        let connections = [3, 2, 2]
            .map(|to_lane| Connection {
                from_lane: 0,
                to_lane,
            })
            .into();
        NetworkData {
            nodes,
            lanes,
            connections,
        }
    }

    pub(crate) fn car() -> State {
        State {
            position: Vec3::Z * 10.,
            yaw: 0.,
            pitch: 0.,
            roll: 0.,
            speed: 20.,
            velocity: Vec3::NEG_Z * 20.,
            angular_velocity: Vec3::ZERO,
            steering_angle: 0.,
            front_steering: [0.; 2],
            wheel_rotation: 0.,
            wheel_rotations: [0.; 4],
            engine_rpm: 0.,
            gear: 2,
        }
    }

    #[test]
    fn anticipates_turn_and_switches_to_alternate_without_using_player_input() {
        let graph = junction();
        assert_eq!(
            graph.successors(0).map(|l| l.id).collect::<Vec<_>>(),
            [2, 3]
        );
        let mut predictor = Predictor::default();
        let mut target = car();
        predictor.update(&graph, target, 0.1);
        let f = &predictor.forecast;
        assert_eq!(f.fork_distance, Some(10.));
        assert!(f.alternative(5.).is_none());
        let straight = f.ahead(30.).unwrap();
        let left = f.alternative(30.).unwrap();
        assert_eq!(straight.position, Vec3::NEG_Z * 20.);
        assert_eq!(left.position, Vec3::NEG_X * 20.);
        assert!(straight.confidence > left.confidence);
        assert_eq!(straight.eta, 1.5);
        assert!(f.ahead(211.).is_none());
        target.angular_velocity.y = 2.;
        for _ in 0..3 {
            predictor.update(&graph, target, REPLAN);
        }
        assert_eq!(predictor.forecast.ahead(30.).unwrap().lane, 3);
        assert_eq!(predictor.forecast.alternative(30.).unwrap().lane, 2);
    }

    #[test]
    fn braking_changes_arrival_time_and_reversing_reprojects_immediately() {
        let graph = junction();
        let mut target = car();
        let mut predictor = Predictor::default();
        predictor.update(&graph, target, 0.);
        target.position += target.velocity * 0.05;
        predictor.update(&graph, target, 0.05);
        assert_eq!(predictor.forecast.fork_distance, Some(9.));
        target.speed = 18.;
        target.velocity = Vec3::NEG_Z * target.speed;
        predictor.update(&graph, target, REPLAN);
        let f = &predictor.forecast;
        assert!(f.braking && f.ahead(36.).unwrap().eta > 2.);
        for seconds in [0.3, 1., 2., 4.] {
            assert!((f.in_seconds(seconds).unwrap().eta - seconds).abs() < 0.001);
        }
        target.speed = -10.;
        target.velocity = Vec3::NEG_Z * target.speed;
        predictor.update(&graph, target, 0.01);
        let f = &predictor.forecast;
        assert!(f.reversing && !f.braking);
        let reverse = f.ahead(30.).unwrap();
        assert_eq!(reverse.lane, 1);
        assert_eq!(reverse.direction, Vec3::Z);
        assert_eq!(reverse.position, target.position + Vec3::Z * 30.);
        assert!(f.fork_distance.is_none());
    }

    #[test]
    fn stationary_search_and_teleport_do_not_publish_a_stale_destination() {
        let graph = junction();
        let mut target = State {
            speed: 0.,
            velocity: Vec3::ZERO,
            ..car()
        };
        let mut predictor = Predictor::default();
        predictor.update(&graph, target, REPLAN);
        let sample = predictor.forecast.in_seconds(2.).unwrap();
        assert_eq!(sample.position, target.position);
        assert_eq!(sample.confidence, 0.);
        assert!(predictor.forecast.ahead(90.).unwrap().eta.is_finite());
        target.position.y += 12.;
        predictor.update(&graph, target, 0.01);
        assert!(predictor.forecast.ahead(0.).is_none());
        predictor.reset();
        assert!(predictor.forecast.alternative(25.).is_none());
        assert!(predictor.forecast.in_seconds(f32::NAN).is_none());
    }

    pub(crate) fn long_junction() -> Network {
        let mut data = junction_data();
        data.nodes[3].position = [-700., 0., 0.];
        data.lanes[3].points[1] = data.nodes[3].position;
        data.nodes.push(Node {
            id: 4,
            position: [-300., 0., -600.],
        });
        data.lanes.push(Lane {
            id: 4,
            from: 2,
            to: 4,
            // The first vertex beyond 550 m tests the extra search geometry.
            points: vec![
                data.nodes[2].position,
                [-225., 0., -500.],
                data.nodes[4].position,
            ],
            sector: None,
            speed_limit_mps: None,
        });
        data.connections.push(Connection {
            from_lane: 2,
            to_lane: 4,
        });
        Network::new(data).unwrap()
    }

    #[test]
    fn fast_search_follows_the_through_road_past_the_normal_horizon_then_stops() {
        let graph = long_junction();
        let target = State {
            speed: 80.,
            velocity: Vec3::NEG_Z * 80.,
            ..car()
        };
        let mut predictor = Predictor::default();
        predictor.update(&graph, target, REPLAN);
        let f = &predictor.forecast;
        assert!(f.fast_report() && f.fast_search(8.));
        assert!(f.ahead(560.).is_none());
        assert_eq!(f.alternative(60.).unwrap().lane, 3);
        assert_eq!(f.search(0.75).unwrap().0.lane, 2);
        let (moving, speed) = f.search(7.).unwrap();
        assert_eq!((moving.lane, speed), (4, 80.));
        assert!(moving.position.distance(Vec3::new(-210., 0., -480.)) < 0.01);
        let mut previous = moving.eta;
        for tick in 1..=180 {
            let (sample, speed) = f.search(7. + tick as f32 / 60.).unwrap();
            assert!(sample.eta >= previous && (0. ..=80.).contains(&speed));
            previous = sample.eta;
        }
        let (stop, speed) = f.search(FAST_SEARCH_TIME).unwrap();
        assert_eq!(speed, 0.);
        assert!(!f.fast_search(FAST_SEARCH_TIME));
        assert!(stop.position.distance(Vec3::new(-246., 0., -528.)) < 0.01);
        assert_eq!(f.search(40.).unwrap().0.position, stop.position);
        // Re-querying from the same report must not accumulate movement.
        assert_eq!(f.search(7.).unwrap().0.position, moving.position);
    }

    #[test]
    fn fast_search_stays_at_the_end_of_the_selected_exit() {
        let mut data = junction_data();
        data.nodes[3].position = [-700., 0., 0.];
        data.lanes[3].points[1] = data.nodes[3].position;
        let graph = Network::new(data).unwrap();
        let mut predictor = Predictor::default();
        let target = State {
            speed: 60.,
            velocity: Vec3::NEG_Z * 60.,
            ..car()
        };
        predictor.update(&graph, target, REPLAN);
        let f = &predictor.forecast;
        assert!(f.fast_search(3.4));
        assert!(!f.fast_search(3.5));
        assert!(f.alternative(420.).is_some() && f.ahead(420.).is_none());
        for age in [3.5, 7., 20.] {
            let (sample, speed) = f.search(age).unwrap();
            assert_eq!(
                (sample.lane, sample.position, speed),
                (2, Vec3::NEG_Z * 200., 0.)
            );
        }
        predictor.reset();
        assert!(predictor.forecast.search(1.).is_none());
    }

    #[test]
    fn brief_highway_braking_preserves_a_shorter_moving_search() {
        let graph = long_junction();
        let mut predictor = Predictor::default();
        for speed in [75., 72.] {
            let target = State {
                speed,
                velocity: Vec3::NEG_Z * speed,
                ..car()
            };
            predictor.update(&graph, target, REPLAN);
        }
        let f = &predictor.forecast;
        assert!(f.braking && f.fast_search(3.));
        let (_, speed) = f.search(3.).unwrap();
        assert!((40. ..72.).contains(&speed));
        assert!(!f.fast_search(5.));
    }

    #[test]
    fn slow_or_uncertain_reports_keep_the_short_search() {
        let graph = junction();
        let mut predictor = Predictor::default();
        let mut target = car();
        predictor.update(&graph, target, REPLAN);
        let f = &predictor.forecast;
        assert!(!f.fast_report());
        assert_eq!(f.search(1.5).unwrap().1, 10.);
        let (stop, speed) = f.search(7.).unwrap();
        assert_eq!(stop.position, f.in_seconds(3.).unwrap().position);
        assert_eq!(speed, 0.);
        assert!(f.search(-1.).is_none() && f.search(f32::NAN).is_none());

        target.speed = -40.;
        target.velocity = Vec3::NEG_Z * target.speed;
        predictor.update(&graph, target, REPLAN);
        let f = &predictor.forecast;
        assert!(!f.fast_report());
        assert_eq!(f.search(0.75).unwrap().1, -30.);
        target.speed = 50.;
        target.velocity = Vec3::NEG_Z * target.speed;
        predictor.update(&graph, target, REPLAN);
        assert!(predictor.forecast.fast_report());
        target.speed = 45.;
        target.velocity = Vec3::NEG_Z * target.speed;
        predictor.update(&graph, target, REPLAN);
        assert!(predictor.forecast.braking && !predictor.forecast.fast_report());
    }

    #[test]
    fn highway_fork_rejects_corrections_but_switches_with_travel_direction() {
        let mut data = junction_data();
        // Exit 2 wins by ID if both branches are judged on their first 25 m.
        // A short connector hides the turn until the next lane.
        data.nodes[3].position = [0., 0., -25.];
        data.lanes[3].points[1] = data.nodes[2].position;
        data.lanes[3].to = 2;
        data.lanes[2].points[1] = data.nodes[3].position;
        data.lanes[2].to = 3;
        data.nodes.push(Node {
            id: 4,
            position: [-90., 0., -200.],
        });
        data.lanes.push(Lane {
            id: 4,
            from: 3,
            to: 4,
            points: vec![data.nodes[3].position, data.nodes[4].position],
            sector: None,
            speed_limit_mps: None,
        });
        data.connections.push(Connection {
            from_lane: 2,
            to_lane: 4,
        });
        let graph = Network::new(data).unwrap();

        let mut target = State {
            position: Vec3::Z * 35.,
            speed: 42.,
            velocity: Vec3::NEG_Z * 42.,
            ..car()
        };
        let mut predictor = Predictor::default();
        predictor.update(&graph, target, REPLAN);
        assert_eq!(predictor.forecast.ahead(48.).unwrap().lane, 3);

        target.speed = 40.;
        target.velocity = Vec3::NEG_Z * target.speed;
        target.position += target.velocity * REPLAN;
        target.angular_velocity.y = 0.55;
        predictor.update(&graph, target, REPLAN);
        assert!(predictor.forecast.braking);
        assert_eq!(predictor.forecast.ahead(48.).unwrap().lane, 3);
        assert_eq!(predictor.forecast.alternative(48.).unwrap().lane, 2);

        // A real change of course revises the forecast before the next
        // scheduled update. Straightening again cancels the previous guess.
        for (yaw, lane) in [(0.31, 2), (0., 3)] {
            target.angular_velocity.y = 0.;
            target.yaw = yaw;
            target.velocity = forward(yaw) * target.speed;
            target.position += target.velocity * 0.04;
            predictor.update(&graph, target, 0.04);
            assert_eq!(predictor.forecast.ahead(48.).unwrap().lane, lane);
        }
        // Crossing the common part of the split must not snap onto lane 2
        // just because both lane centers coincide and its ID sorts first.
        target.position = Vec3::Z * 8.;
        predictor.update(&graph, target, 0.5);
        for _ in 0..3 {
            target.position += target.velocity * 0.25;
            predictor.update(&graph, target, 0.25);
            assert_eq!(predictor.forecast.ahead(40.).unwrap().lane, 3);
        }
    }

    #[test]
    fn crossing_a_shallow_split_drops_the_old_branch_immediately() {
        let mut data = junction_data();
        data.nodes[3].position = [-20., 0., -100.];
        data.lanes[3].points[1] = data.nodes[3].position;
        let graph = Network::new(data).unwrap();
        let mut target = State {
            position: Vec3::Z,
            ..car()
        };
        let mut predictor = Predictor::default();
        predictor.update(&graph, target, REPLAN);
        assert_eq!(predictor.forecast.ahead(12.).unwrap().lane, 2);
        // Only a four-degree heading change, but already on the ramp.
        target.position = Vec3::new(-0.2, 0., -1.);
        target.yaw = 0.07;
        target.velocity = forward(target.yaw) * target.speed;
        predictor.update(&graph, target, 0.1);
        assert_eq!(predictor.forecast.ahead(0.).unwrap().lane, 3);
        assert!(predictor.forecast.alternative(12.).is_none());
    }

    #[test]
    #[ignore = "requires installed Rockport via NFS_MW_ROOT"]
    fn installed_multilane_splits_favor_through_road_at_highway_speed() {
        let root = std::env::var_os("NFS_MW_ROOT").unwrap();
        let net = Network::load_installed(root.as_ref()).unwrap();
        // On each of these approaches a ramp is initially better aligned
        // than the through road, then bends away within the junction.
        for (id, through) in [
            (1197, 3353),
            (1973, 6005),
            (3267, 4843),
            (3280, 4844),
            (4771, 4891),
            (4874, 4799),
            (11105, 789),
            (12576, 83),
            (12733, 12762),
        ] {
            let lane = net.lane(id).unwrap();
            let offsets = net
                .native_lane_center_offsets(id)
                .unwrap()
                .map(Option::unwrap_or_default);
            let n = lane.points.len() - 1;
            let end = lane_center_point(lane, n, offsets);
            let heading = (end - lane_center_point(lane, n - 1, offsets))
                .with_y(0.)
                .normalize();
            let target = State {
                position: end - heading * 9.,
                yaw: (-heading.x).atan2(-heading.z),
                speed: 40.,
                velocity: heading * 40.,
                ..car()
            };
            let mut predictor = Predictor::default();
            predictor.update(&net, target, REPLAN);
            assert_eq!(predictor.forecast.ahead(0.).unwrap().lane, id);
            assert_eq!(
                predictor.forecast.ahead(12.).unwrap().lane,
                through,
                "approach {id}"
            );
            let path = crate::police_driving::ChasePath::observed(&predictor.forecast, 0.).unwrap();
            let route = net
                .pursuit_route_to_segment(id, path.goal.lane, path.goal.position)
                .unwrap();
            assert!(
                route.lanes.contains(&through),
                "driver approach {id}: {route:?}"
            );
            let mut crossed = target;
            crossed.position += target.velocity * 0.25;
            predictor.update(&net, crossed, 0.25);
            assert_eq!(
                predictor.forecast.ahead(0.).unwrap().lane,
                through,
                "crossing {id}"
            );
        }
    }

    #[test]
    #[ignore = "requires installed Rockport via NFS_MW_ROOT"]
    fn installed_prediction_follows_connected_directed_roads() {
        let root = std::env::var_os("NFS_MW_ROOT").unwrap();
        let net = Network::load_installed(root.as_ref()).unwrap();
        for id in [10068, 3872, 10111, 361] {
            let mut predictor = Predictor::default();
            let lane = net.lane(id).unwrap();
            let offsets = net
                .native_lane_center_offsets(id)
                .unwrap()
                .map(Option::unwrap_or_default);
            let first = lane_center_point(lane, 0, offsets);
            let second = lane_center_point(lane, 1, offsets);
            let direction = (second - first).with_y(0.).normalize();
            let target = State {
                position: first.lerp(second, 0.5),
                yaw: (-direction.x).atan2(-direction.z),
                velocity: direction * 30.,
                speed: 30.,
                ..car()
            };
            predictor.update(&net, target, REPLAN);
            let f = &predictor.forecast;
            let mut previous = f.ahead(0.).unwrap();
            assert_eq!(previous.lane, id);
            assert!(previous.confidence > 0.9);
            for pair in f.primary.windows(2).filter(|s| s[0].lane != s[1].lane) {
                assert!(net.successors(pair[0].lane).any(|l| l.id == pair[1].lane));
            }
            for d in 1..=550 {
                let Some(sample) = f.ahead(d as f32) else {
                    break;
                };
                assert!(sample.position.is_finite() && sample.direction.is_normalized());
                assert!((0. ..=1.).contains(&sample.confidence));
                assert!(sample.eta > previous.eta);
                previous = sample;
            }
            eprintln!(
                "lane {id}, horizon {:.1} m, first fork {:?}, at 180 m {:?}",
                f.primary.last().unwrap().end,
                f.fork_distance,
                f.ahead(180.)
            );
            assert!(f.ahead(120.).is_some(), "lane {id} ended too early");
        }
    }
}
