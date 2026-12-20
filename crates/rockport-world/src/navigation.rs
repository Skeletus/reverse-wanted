//! Directed road navigation independent of vehicle control and scenery residency.
#[path = "navigation/native.rs"]
mod native;
use glam::{DVec3, Vec3};
pub use native::{EventBarrier, EventRouteState, NativeEdgeRules, NativeRouteOptions, PursuitNavigators};
use serde::Deserialize;
use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap},
    fmt,
};

#[derive(Debug, Deserialize)]
pub struct Node {
    pub id: u32,
    pub position: [f32; 3],
}

/// Geometry is ordered from the entry node to the exit node.
#[derive(Debug, Deserialize)]
pub struct Lane {
    pub id: u32,
    pub from: u32,
    pub to: u32,
    pub sector: Option<u32>,
    pub points: Vec<[f32; 3]>,
    pub speed_limit_mps: Option<f32>,
}

#[derive(Debug, Deserialize)]
pub struct Connection {
    pub from_lane: u32,
    pub to_lane: u32,
}

#[derive(Debug, Deserialize)]
pub struct NetworkData {
    pub nodes: Vec<Node>,
    pub lanes: Vec<Lane>,
    pub connections: Vec<Connection>,
}

#[derive(Debug)]
pub struct NetworkError(String);

impl fmt::Display for NetworkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for NetworkError {}

pub struct Network {
    data: NetworkData,
    nodes: HashMap<u32, usize>,
    lanes: HashMap<u32, usize>,
    lengths: Vec<f64>,
    bounds: Vec<(DVec3, DVec3)>,
    outgoing: Vec<Vec<usize>>,
    native_rules: Option<native::NativeGraphRules>,
}

#[derive(Debug, PartialEq)]
pub struct Route {
    pub lanes: Vec<u32>,
    pub cost: f64,
}

#[derive(Debug)]
pub struct LanePosition {
    pub lane: u32,
    pub position: Vec3,
    pub direction: Vec3,
    pub distance_along_m: f64,
    pub offset_m: f64,
}

impl Network {
    pub fn new(data: NetworkData) -> Result<Self, NetworkError> {
        let mut nodes = HashMap::with_capacity(data.nodes.len());
        for (index, node) in data.nodes.iter().enumerate() {
            if !Vec3::from(node.position).is_finite() || nodes.insert(node.id, index).is_some() {
                return Err(NetworkError(format!(
                    "invalid or duplicate node {}",
                    node.id
                )));
            }
        }
        let mut lanes = HashMap::with_capacity(data.lanes.len());
        let mut lengths = Vec::with_capacity(data.lanes.len());
        let mut bounds = Vec::with_capacity(data.lanes.len());
        for (index, lane) in data.lanes.iter().enumerate() {
            if lanes.insert(lane.id, index).is_some() {
                return Err(NetworkError(format!("duplicate lane {}", lane.id)));
            }
            let length: f64 = lane
                .points
                .windows(2)
                .map(|p| point(p[0]).distance(point(p[1])))
                .sum();
            if !nodes.contains_key(&lane.from)
                || !nodes.contains_key(&lane.to)
                || !length.is_finite()
                || length == 0.
                || lane
                    .speed_limit_mps
                    .is_some_and(|v| !v.is_finite() || v <= 0.)
            {
                return Err(NetworkError(format!(
                    "invalid endpoints, geometry or speed on lane {}",
                    lane.id
                )));
            }
            lengths.push(length);
            let first = point(lane.points[0]);
            bounds.push(
                lane.points
                    .iter()
                    .skip(1)
                    .fold((first, first), |(min, max), &p| {
                        let p = point(p);
                        (min.min(p), max.max(p))
                    }),
            );
        }
        let mut outgoing = vec![Vec::new(); data.lanes.len()];
        for link in &data.connections {
            let endpoints = lanes.get(&link.from_lane).zip(lanes.get(&link.to_lane));
            let Some((&from, &to)) = endpoints else {
                return Err(NetworkError(format!(
                    "unknown lane in connection {} to {}",
                    link.from_lane, link.to_lane
                )));
            };
            if data.lanes[from].to != data.lanes[to].from {
                return Err(NetworkError(format!(
                    "connection {} to {} has no common node",
                    link.from_lane, link.to_lane
                )));
            }
            outgoing[from].push(to);
        }
        for destinations in &mut outgoing {
            destinations.sort_unstable_by_key(|&index| data.lanes[index].id);
            destinations.dedup();
        }
        Ok(Self {
            data,
            nodes,
            lanes,
            lengths,
            bounds,
            outgoing,
            native_rules: None,
        })
    }

    pub fn data(&self) -> &NetworkData {
        &self.data
    }

    pub fn lanes_with_bounds(&self) -> impl Iterator<Item = (&Lane, Vec3, Vec3)> {
        self.data
            .lanes
            .iter()
            .zip(&self.bounds)
            .map(|(lane, &(min, max))| (lane, min.as_vec3(), max.as_vec3()))
    }

    pub fn node(&self, id: u32) -> Option<&Node> {
        Some(&self.data.nodes[*self.nodes.get(&id)?])
    }

    pub fn lane(&self, id: u32) -> Option<&Lane> {
        Some(&self.data.lanes[*self.lanes.get(&id)?])
    }

    /// Legal directed continuations, deduplicated and sorted by lane ID.
    pub fn successors(&self, id: u32) -> impl Iterator<Item = &Lane> {
        self.lanes.get(&id).into_iter()
            .flat_map(|&i| self.outgoing[i].iter())
            .map(|&i| &self.data.lanes[i])
    }

    /// Find a least-cost route over explicit directed lane connections.
    /// Each cost covers a full lane, including the first lane. The callback
    /// may add a turn penalty or return None to disallow a lane or turn.
    pub fn route(
        &self,
        start: u32,
        goal: u32,
        cost: impl Fn(Option<&Lane>, &Lane, f64) -> Option<f64>,
    ) -> Option<Route> {
        let (&start, &goal) = self.lanes.get(&start).zip(self.lanes.get(&goal))?;
        let mut best = vec![f64::INFINITY; self.data.lanes.len()];
        let mut previous = vec![None; self.data.lanes.len()];
        let start_cost =
            cost(None, &self.data.lanes[start], self.lengths[start]).filter(valid_cost)?;
        best[start] = start_cost;
        let mut queue = BinaryHeap::from([Candidate {
            lane: start,
            cost: start_cost,
        }]);
        while let Some(Candidate { lane, cost: total }) = queue.pop() {
            if total > best[lane] {
                continue;
            }
            if lane == goal {
                let mut lanes = vec![self.data.lanes[goal].id];
                let mut cursor = goal;
                while let Some(parent) = previous[cursor] {
                    cursor = parent;
                    lanes.push(self.data.lanes[cursor].id);
                }
                lanes.reverse();
                return Some(Route { lanes, cost: total });
            }
            for &next in &self.outgoing[lane] {
                let Some(step) = cost(
                    Some(&self.data.lanes[lane]),
                    &self.data.lanes[next],
                    self.lengths[next],
                )
                .filter(valid_cost) else {
                    continue;
                };
                let new_total = total + step;
                if new_total < best[next] {
                    best[next] = new_total;
                    previous[next] = Some(lane);
                    queue.push(Candidate {
                        lane: next,
                        cost: new_total,
                    });
                }
            }
        }
        None
    }

    /// Recover a position on an eligible centerline. The predicate can restrict
    /// sectors, lanes or travel headings. Distances use all three world axes.
    pub fn recover(
        &self,
        position: Vec3,
        radius_m: f64,
        permits: impl Fn(&Lane, Vec3) -> bool,
    ) -> Option<LanePosition> {
        self.recover_geometry(position, radius_m, permits, false, Vec3::ZERO, 0..self.data.lanes.len())
    }

    /// Project a wide timing gate onto nearby roads in both directions.
    /// Use the existing spline projections and spatial index. A caller can
    /// resolve ambiguous roads with the preceding and following controls.
    pub fn roads_at_gate(&self, point: Vec3, radius: f64) -> Vec<LanePosition> {
        let project = |index| self.recover_geometry(
            point, radius, |_, _| true, false, Vec3::ZERO, std::iter::once(index));
        if radius <= 32. {
            if let Some(indices) = self.pursuit_recovery_candidates(point) {
                return indices.iter().copied().filter_map(project).collect();
            }
        }
        (0..self.data.lanes.len()).filter_map(project).collect()
    }

    /// Project onto the same authored lane center used by route followers.
    pub fn recover_lane_center(
        &self,
        position: Vec3,
        radius_m: f64,
        direction: Vec3,
    ) -> Option<LanePosition> {
        self.recover_geometry(position, radius_m, |_, tangent| tangent.dot(direction) > 0.45, true, Vec3::ZERO, 0..self.data.lanes.len())
    }

    /// Recovery score from 0x785a00, evaluated on directed lane centers.
    pub fn recover_pursuit_lane(&self, position: Vec3, direction: Vec3) -> Option<LanePosition> {
        let direction = direction.with_y(0.).normalize_or_zero();
        if let Some(candidates) = self.pursuit_recovery_candidates(position) {
            return self.recover_geometry(position, 32., |_, _| true, true, direction, candidates.iter().copied());
        }
        self.recover_geometry(position, 32., |_, _| true, true, direction, 0..self.data.lanes.len())
    }

    fn recover_geometry(
        &self,
        position: Vec3,
        radius_m: f64,
        permits: impl Fn(&Lane, Vec3) -> bool,
        centers: bool,
        heading: Vec3,
        candidates: impl Iterator<Item = usize>,
    ) -> Option<LanePosition> {
        if !position.is_finite() || !valid_cost(&radius_m) {
            return None;
        }
        let query = position.as_dvec3();
        let mut best: Option<LanePosition> = None;
        let mut best_score = f64::INFINITY;
        for index in candidates {
            let lane = &self.data.lanes[index];
            let (min, max) = self.bounds[index];
            let limit = best_score.min(radius_m);
            let offsets = if centers {
                self.native_lane_center_offsets_at(index).unwrap_or([None; 2])
            } else {
                [None; 2]
            }.map(|offset| offset.unwrap_or(0.));
            let extent = f64::from(offsets[0].abs().max(offsets[1].abs()));
            if query.distance(query.clamp(min, max)) > limit + extent {
                continue;
            }
            let mut along = 0.;
            let sample = |index| if centers {
                lane_center_point(lane, index, offsets).as_dvec3()
            } else {
                point(lane.points[index])
            };
            let mut start = sample(0);
            for index in 1..lane.points.len() {
                let next = sample(index);
                let delta = next - start;
                let length = delta.length();
                if length == 0. {
                    continue;
                }
                let direction = delta / length;
                let projected = (query - start).dot(direction).clamp(0., length);
                let candidate = start + direction * projected;
                let offset = candidate.distance(query);
                let score = if heading == Vec3::ZERO {
                    offset
                } else {
                    let alignment = direction.as_vec3().with_y(0.).normalize_or_zero().dot(heading);
                    offset + f64::from(10. * (1. - alignment.clamp(-1., 1.)))
                };
                if offset <= radius_m
                    && (score < best_score
                        || (score == best_score && best.as_ref().is_some_and(|hit| lane.id < hit.lane)))
                    && permits(lane, direction.as_vec3())
                {
                    best_score = score;
                    best = Some(LanePosition {
                        lane: lane.id,
                        position: candidate.as_vec3(),
                        direction: direction.as_vec3(),
                        distance_along_m: along + projected,
                        offset_m: offset,
                    });
                }
                along += length;
                start = next;
            }
        }
        best
    }
}

/// Sample one lane vertex with interpolated offsets to the right of travel.
pub fn lane_center_point(lane: &Lane, index: usize, offsets: [f32; 2]) -> Vec3 {
    let previous = Vec3::from(lane.points[index.saturating_sub(1)]);
    let next = Vec3::from(lane.points[(index + 1).min(lane.points.len() - 1)]);
    let right = (next - previous).cross(Vec3::Y).normalize_or_zero();
    let fraction = index as f32 / (lane.points.len() - 1) as f32;
    Vec3::from(lane.points[index]) + right * (offsets[0] + (offsets[1] - offsets[0]) * fraction)
}

fn point(value: [f32; 3]) -> DVec3 {
    Vec3::from(value).as_dvec3()
}

fn valid_cost(value: &f64) -> bool {
    value.is_finite() && *value >= 0.
}

struct Candidate {
    lane: usize,
    cost: f64,
}

impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| other.lane.cmp(&self.lane))
    }
}

impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Candidate {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Candidate {}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> NetworkData {
        let nodes = [[0., 0., 0.], [10., 0., 0.], [20., 0., 0.], [30., 0., 0.]]
            .into_iter()
            .enumerate()
            .map(|(id, position)| Node {
                id: id as u32,
                position,
            })
            .collect::<Vec<_>>();
        let lane = |id, from: u32, to: u32, sector, mut points: Vec<[f32; 3]>, speed_limit_mps| {
            points.insert(0, nodes[from as usize].position);
            points.push(nodes[to as usize].position);
            Lane {
                id,
                from,
                to,
                sector: Some(sector),
                points,
                speed_limit_mps,
            }
        };
        let lanes = vec![
            lane(10, 0, 1, 1, vec![], None),
            lane(20, 1, 2, 2, vec![], Some(10.)),
            lane(30, 1, 2, 2, vec![[15., -5., 0.]], Some(30.)),
            lane(40, 2, 3, 3, vec![], None),
            lane(50, 2, 1, 2, vec![], None),
        ];
        let connections = [(10, 20), (10, 30), (20, 40), (30, 40)]
            .into_iter()
            .map(|(from_lane, to_lane)| Connection { from_lane, to_lane })
            .collect();
        NetworkData {
            nodes,
            lanes,
            connections,
        }
    }

    #[test]
    fn routes_cross_sector_boundaries_and_honor_direction_and_turn_policy() {
        let network = Network::new(data()).unwrap();
        let distance = |_: Option<&Lane>, _: &Lane, length| Some(length);
        assert_eq!(
            network.route(10, 40, distance),
            Some(Route {
                lanes: vec![10, 20, 40],
                cost: 30.
            })
        );
        assert!(network.route(40, 10, distance).is_none());
        assert!(network.route(10, 50, distance).is_none());
        let restricted = network
            .route(10, 40, |from, to, length| {
                (from.map(|lane| lane.id) != Some(10) || to.id != 20).then_some(length)
            })
            .unwrap();
        assert_eq!(restricted.lanes, [10, 30, 40]);
        let fastest = network
            .route(10, 40, |_, lane, length| {
                Some(length / f64::from(lane.speed_limit_mps.unwrap_or(15.)))
            })
            .unwrap();
        assert_eq!(fastest.lanes, [10, 30, 40]);
        assert!(network.route(10, 40, |_, _, _| Some(-1.)).is_none());
    }

    #[test]
    fn recovery_uses_height_heading_and_bounded_distance() {
        let network = Network::new(data()).unwrap();
        let underground = network
            .recover(Vec3::new(15., -5., 0.), 2., |_, _| true)
            .unwrap();
        assert_eq!(underground.lane, 30);
        assert!((underground.distance_along_m - 5.0_f64.hypot(5.)).abs() < 1e-10);
        let westbound = network
            .recover(Vec3::new(15., 0., 1.), 2., |_, direction| direction.x < 0.)
            .unwrap();
        assert_eq!(westbound.lane, 50);
        assert_eq!(westbound.position, Vec3::new(15., 0., 0.));
        assert_eq!(network.recover_pursuit_lane(westbound.position, Vec3::NEG_X).unwrap().lane, 50);
        assert_eq!(network.recover_pursuit_lane(westbound.position, Vec3::X).unwrap().lane, 20);
        assert!(network.recover_pursuit_lane(Vec3::new(15., 40., 0.), Vec3::X).is_none());
        assert!(network
            .recover(Vec3::new(15., 0., 5.), 2., |_, _| true)
            .is_none());
    }

    #[test]
    fn rejects_invalid_graph_input_before_querying() {
        let mut invalid = data();
        invalid.connections.push(Connection {
            from_lane: 10,
            to_lane: 40,
        });
        assert!(Network::new(invalid).is_err());
        let mut invalid = data();
        invalid.lanes[0].points[1][0] = f32::NAN;
        assert!(Network::new(invalid).is_err());
        let mut invalid = data();
        invalid.lanes[1].id = invalid.lanes[0].id;
        assert!(Network::new(invalid).is_err());
    }
}
