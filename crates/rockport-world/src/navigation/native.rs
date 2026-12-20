use super::{
    lane_center_point, Connection, Lane, LanePosition, Network, NetworkData, NetworkError, Node,
    Route,
};
use glam::{DVec2, Vec3};
use nfsmw_formats::road_network::{self, Segment};
use serde::Deserialize;
use std::{
    cmp::Reverse,
    collections::{BTreeSet, BinaryHeap, HashMap},
    path::Path,
};

const ONE_WAY: u8 = 0x40;
const CURVED: u8 = 1;
// speed.exe initializes its road-search length scale to this f32 at 0x88d560.
const LENGTH_SCALE: f64 = f32::from_bits(0x3c7a00fa) as f64;
const HANDLE_LENGTH_SCALE: f32 = f32::from_bits(0x3bfa00fa);
const HANDLE_DIRECTION_SCALE: f32 = f32::from_bits(0x3c010204);
const CURVE_STEPS: u32 = 16;
const LANE_OFFSET_SCALE: f32 = f32::from_bits(0x3c480640);

/// The primary and secondary navigators retained by 0x442420 between searches.
pub struct PursuitNavigators {
    start: LanePosition,
    primary_distance: f32,
    primary: Vec3,
    secondary_distance: f32,
    secondary_lane: u32,
    secondary: Vec3,
    far: Vec3,
}

impl PursuitNavigators {
    pub fn frame(&self) -> (Vec3, Option<Vec3>) {
        (
            self.primary,
            (self.secondary - self.primary).try_normalize(),
        )
    }

    pub fn advance(&mut self, network: &Network, body: Vec3, velocity: Vec3) {
        let Some((_, _, tangent)) = network.pursuit_sample(&self.start, self.primary_distance, true)
        else {
            return;
        };
        let forward = (body - self.primary).dot(tangent.normalize_or_zero());
        if forward > 0.05 {
            let distance = self.primary_distance + forward;
            if let Some((lane, point, tangent)) = network.pursuit_sample(&self.start, distance, true) {
                self.primary = network.pursuit_road_anchor(lane, point, tangent, body, false);
                self.primary_distance = distance;
            }
        }
        let gap = velocity.length() - self.primary.distance(self.secondary);
        if gap <= 0.05 {
            return;
        }
        let Some((_, _, tangent)) = network.pursuit_sample(&self.start, self.secondary_distance, true)
        else {
            return;
        };
        let to_far = (self.far - self.secondary).normalize_or_zero();
        let distance = self.secondary_distance + gap * tangent.normalize_or_zero().dot(to_far);
        if let Some((lane, point, tangent)) = network.pursuit_sample(&self.start, distance, true) {
            let predicted = self.secondary + velocity.normalize_or_zero() * gap;
            self.secondary = network.pursuit_road_anchor(lane, point, tangent, predicted, false);
            self.secondary_distance = distance;
            self.secondary_lane = lane;
        }
    }
}

/// Lane metadata for the two ends of a directed road segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeEdgeRules {
    pub road: Option<u16>,
    pub departure_lanes: Option<u8>,
    pub arrival_lanes: Option<u8>,
    lane_center_units: [Option<i16>; 2],
    adjacent_center_units: [Option<i16>; 2],
    flags: u16,
}

impl NativeEdgeRules {
    pub fn is_connector(self) -> bool {
        self.flags & 1 != 0
    }
}

pub(super) struct NativeGraphRules {
    recovery_cells: Option<HashMap<(i32, i32), Vec<usize>>>,
    edges: Vec<NativeEdgeRules>,
    segments: Vec<Segment>,
    incident: Vec<Vec<u16>>,
    node_profiles: Vec<Option<u16>>,
    lane_profiles: Vec<road_network::LaneProfile>,
    road_count: usize,
    event_barriers: Vec<road_network::AuthoredBarrier>,
}

/// One active native barrier line in editor X/Z coordinates.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventBarrier {
    pub start: [f32; 2],
    pub end: [f32; 2],
    /// Installed track group. Explicit editor lines have no model reference.
    #[serde(default)]
    pub group: u32,
    /// Vertical bounds of the associated model group in world metres.
    #[serde(default)]
    pub height_span: Option<[f32; 2]>,
}
impl EventBarrier {
    pub fn crosses_road(&self, a: Vec3, b: Vec3) -> bool {
        let xz = |v: Vec3| DVec2::new(f64::from(v.x), f64::from(v.z));
        let Some(t) = crossing_fraction(
            xz(a),
            xz(b),
            DVec2::from_array(self.start.map(f64::from)),
            DVec2::from_array(self.end.map(f64::from)),
        ) else {
            return false;
        };
        // The native line test is planar. When the installed group provides
        // a volume, disambiguate bridge decks using the height at the hit.
        // Leave room for the car and small road spline / terrain differences.
        let y = a.y + (b.y - a.y) * t as f32;
        self.height_span
            .is_none_or(|[low, high]| y + 3. >= low && y <= high + 2.)
    }
}

/// Snapshot of native runtime gate decisions supplied by the event caller.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EventRouteState {
    /// Original segment IDs whose runtime closure flags are set.
    pub closed_segments: BTreeSet<u16>,
    /// Original RNrd IDs assigned to a shortcut whose event gate is closed.
    pub closed_shortcut_roads: BTreeSet<u16>,
    pub barriers: Vec<EventBarrier>,
    /// Active installed groups and their local-X reflection flags. Keep
    /// these alongside the resolved lines so scenery uses the same event.
    #[serde(skip)]
    pub barrier_switches: HashMap<u32, bool>,
    pub barrier_exempt_roads: BTreeSet<u16>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NativeRouteOptions {
    pub require_type_one_lanes: bool,
    pub event: Option<EventRouteState>,
    pub event_name: Option<String>,
}

impl Network {
    /// Innermost type-one lane centers at the departure and arrival, measured
    /// to the right of travel. An absent profile leaves that end unspecified.
    pub fn native_lane_center_offsets(&self, id: u32) -> Option<[Option<f32>; 2]> {
        self.native_lane_center_offsets_at(*self.lanes.get(&id)?)
    }

    pub(super) fn native_lane_center_offsets_at(&self, index: usize) -> Option<[Option<f32>; 2]> {
        Some(self.native_rules.as_ref()?.edges[index].lane_center_units
            .map(|offset| offset.map(|units| f32::from(units) * LANE_OFFSET_SCALE)))
    }
    pub fn native_adjacent_lane_offsets(&self, id: u32) -> Option<[f32; 2]> {
        let rule = self.native_edge_rules(id)?;
        let [Some(start), Some(end)] = rule.adjacent_center_units else { return None };
        Some([start, end].map(|units| f32::from(units) * LANE_OFFSET_SCALE))
    }

    pub fn load_installed(game_root: &Path) -> Result<Self, String> {
        let path = game_root.join("TRACKS/L2RA.BUN");
        let read = || -> Result<Self, Box<dyn std::error::Error>> {
            Ok(Self::from_track(&std::fs::read(&path)?)?)
        };
        read().map_err(|error| format!("Navigation data {}: {error}", path.display()))
    }

    /// Build the editor's directed segment graph from the installed resource.
    /// Edge IDs are twice the native segment ID, plus one for reverse travel.
    pub fn from_track(track: &[u8]) -> Result<Self, NetworkError> {
        let native = road_network::parse(track).map_err(|error| NetworkError(error.to_string()))?;
        let nodes = native
            .nodes
            .iter()
            .enumerate()
            .map(|(id, node)| {
                let [x, y, z] = node.position;
                Node {
                    id: id as u32,
                    position: [z, y, x],
                }
            })
            .collect::<Vec<_>>();
        let mut lanes = Vec::with_capacity(native.segments.len() * 2);
        for (id, segment) in native.segments.iter().enumerate() {
            let [a, b] = segment.endpoints.map(u32::from);
            let points = samples(
                segment,
                nodes[a as usize].position,
                nodes[b as usize].position,
                CURVE_STEPS,
            );
            let forward = Lane {
                id: id as u32 * 2,
                from: a,
                to: b,
                sector: None,
                points,
                speed_limit_mps: None,
            };
            if segment.flags[0] & ONE_WAY == 0 {
                let reverse = Lane {
                    id: forward.id + 1,
                    from: b,
                    to: a,
                    sector: None,
                    points: forward.points.iter().rev().copied().collect(),
                    speed_limit_mps: None,
                };
                lanes.push(forward);
                lanes.push(reverse);
            } else {
                lanes.push(forward);
            }
        }
        let mut connections = Vec::new();
        for lane in &lanes {
            for &next in &native.nodes[lane.to as usize].incident_segments {
                let next_edge = u32::from(next) * 2;
                if next_edge == (lane.id & !1) {
                    continue;
                }
                let next = &native.segments[usize::from(next)];
                let reverse = u32::from(next.endpoints[0]) != lane.to;
                if !reverse || next.flags[0] & ONE_WAY == 0 {
                    connections.push(Connection {
                        from_lane: lane.id,
                        to_lane: next_edge + u32::from(reverse),
                    });
                }
            }
        }
        let mut network = Self::new(NetworkData {
            nodes,
            lanes,
            connections,
        })?;
        let mut rules = NativeGraphRules {
            recovery_cells: Some(HashMap::new()),
            edges: Vec::with_capacity(network.data.lanes.len()),
            segments: Vec::new(),
            incident: Vec::new(),
            node_profiles: Vec::new(),
            lane_profiles: Vec::new(),
            road_count: native.roads.len(),
            event_barriers: Vec::new(),
        };
        for (index, (length, lane)) in network.lengths.iter_mut().zip(&network.data.lanes).enumerate() {
            let stored = native.segments[(lane.id / 2) as usize].stored_length;
            *length = f64::from(stored) * LENGTH_SCALE;
            let edge = edge_rules(&native, lane.id);
            // Every point within the 32 m police recovery query shares a cell
            // with the padded AABB. Lists keep the original lane iteration order.
            let lateral = edge.lane_center_units.into_iter().flatten().map(i16::unsigned_abs).max().unwrap_or(0);
            let padding = 32. + f64::from(f32::from(lateral) * LANE_OFFSET_SCALE);
            let (min, max) = network.bounds[index];
            let cell = |v: f64| (v / 64.).floor() as i32;
            let (x0, x1) = (cell(min.x - padding), cell(max.x + padding));
            let (z0, z1) = (cell(min.z - padding), cell(max.z + padding));
            let width = i64::from(x1) - i64::from(x0) + 1;
            let height = i64::from(z1) - i64::from(z0) + 1;
            if width.saturating_mul(height) > 4096 {
                // An unusually large custom track can still use the exhaustive
                // lookup without allocating all cells of an unbounded rectangle.
                rules.recovery_cells = None;
            } else if let Some(cells) = &mut rules.recovery_cells {
                for x in x0..=x1 {
                    for z in z0..=z1 {
                        cells.entry((x,z)).or_default().push(index);
                    }
                }
            }
            rules.edges.push(edge);
        }
        rules.node_profiles = native.nodes.iter().map(|node| node.lane_profile).collect();
        rules.incident = native.nodes.into_iter().map(|node| node.incident_segments).collect();
        rules.lane_profiles = native.lane_profiles;
        rules.event_barriers = native.event_barriers;
        rules.segments = native.segments;
        network.native_rules = Some(rules);
        Ok(network)
    }

    pub fn native_edge_rules(&self, id: u32) -> Option<NativeEdgeRules> {
        let index = *self.lanes.get(&id)?;
        Some(self.native_rules.as_ref()?.edges[index])
    }

    pub(super) fn pursuit_recovery_candidates(&self, position: Vec3) -> Option<&[usize]> {
        let cell = ((position.x / 64.).floor() as i32, (position.z / 64.).floor() as i32);
        Some(self.native_rules.as_ref()?.recovery_cells.as_ref()?.get(&cell).map_or(&[], Vec::as_slice))
    }

    /// Join the selected race's group names to its authored track barriers.
    pub fn resolve_route_event(
        &self,
        root: &Path,
        options: &mut NativeRouteOptions,
    ) -> Result<(), String> {
        let Some(name) = options.event_name.as_deref() else {
            return Ok(());
        };
        let rules = self
            .native_rules
            .as_ref()
            .ok_or("native event requires an installed graph")?;
        let gameplay = std::fs::read(root.join("GLOBAL/gameplay.bin"))
            .map_err(|error| format!("Reading installed event {name}: {error}"))?;
        let groups = nfsmw_formats::event_barriers::switches(&gameplay, name)
            .map_err(|error| format!("Event {name}: {error}"))?;
        let placements = nfsmw_formats::race_barriers::catalog(root)?;
        let state = options.event.get_or_insert_with(EventRouteState::default);
        state.barrier_switches = groups
            .into_iter()
            .map(|(group, mirror)| {
                let key = group.bytes().fold(u32::MAX, |hash, byte| {
                    hash.wrapping_mul(33).wrapping_add(u32::from(byte))
                });
                (key, mirror)
            })
            .collect();
        state.barriers.extend(
            rules
                .event_barriers
                .iter()
                .filter(|line| state.barrier_switches.contains_key(&line.group))
                .filter_map(|line| {
                    let [start, end] = line.endpoints.map(|[x, y]| [x, -y]);
                    (start != end).then_some(EventBarrier {
                        start,
                        end,
                        group: line.group,
                        height_span: placements.spans.get(&line.group).copied(),
                    })
                }),
        );
        options.event_name = None;
        Ok(())
    }

    /// Resolve immutable event lines once for all checkpoint legs. Keep the
    /// source lines separately for world presentation and physical contacts.
    pub fn bake_event_barriers(&self, state: &mut EventRouteState) -> Result<(), NetworkError> {
        let rules = self.native_rules.as_ref()
            .ok_or_else(|| NetworkError("event barriers require an installed graph".into()))?;
        let segments = self.segments_crossing_barriers(rules, state)?;
        state.closed_segments.extend(segments);
        state.barriers.clear();
        Ok(())
    }

    /// Physical CARP panels can bow away from the longer navigation chords.
    /// Check the actual polyline used for driving. The existing recovery
    /// index pads lane bounds by at least 32 m, so one midpoint lookup
    /// covers an entire panel up to 64 m across. Longer walls use all lanes.
    pub fn close_panel_crossings(&self, event: &mut EventRouteState, panels: &[EventBarrier]) {
        for panel in panels {
            let [a, b] = [panel.start, panel.end].map(|[x, z]| Vec3::new(x, 0., z));
            let mut test = |index: usize| {
                let lane = &self.data.lanes[index];
                // Native forward and reverse directions have identical samples.
                if lane.id & 1 == 0
                    && lane
                        .points
                        .windows(2)
                        .any(|p| panel.crosses_road(p[0].into(), p[1].into()))
                {
                    event.closed_segments.insert((lane.id / 2) as u16);
                }
            };
            if let Some(indices) = self
                .pursuit_recovery_candidates((a + b) * 0.5)
                .filter(|_| a.distance_squared(b) <= 64. * 64.)
            {
                indices.iter().copied().for_each(&mut test);
            } else {
                (0..self.data.lanes.len()).for_each(&mut test);
            }
        }
    }

    pub fn route_with_native_rules(
        &self,
        start: u32,
        goal: u32,
        options: &NativeRouteOptions,
    ) -> Result<Option<Route>, NetworkError> {
        self.route_with_native_cost(start, goal, options, |_, _, distance| distance)
    }

    /// With no requested arrival heading, 0x787c90 clears the destination
    /// endpoint. 0x788040 then accepts either direction on that road segment.
    pub fn pursuit_route_to_segment(
        &self,
        start: u32,
        goal_lane: u32,
        point: Vec3,
    ) -> Option<Route> {
        let rules = self.native_rules.as_ref()?;
        self.lanes.get(&goal_lane)?;
        if !point.is_finite() {
            return None;
        }
        let start = *self.lanes.get(&start)?;
        if self.data.lanes[start].id / 2 == goal_lane / 2 {
            return Some(Route {
                lanes: vec![self.data.lanes[start].id],
                cost: self.lengths[start],
            });
        }
        // 0x76d1e0 stores rounded quarter metres for each of g and h.
        // 0x772350 inserts equal scores toward the pop end of its ordered list.
        let quarters = |meters: f32| (meters * 4. + 0.5) as u32;
        let estimate = |edge: usize| {
            let lane = &self.data.lanes[edge];
            quarters(point.distance(Vec3::from(*lane.points.last().unwrap())))
        };
        let mut best = vec![u32::MAX; self.data.lanes.len()];
        let mut parent = vec![None; self.data.lanes.len()];
        let mut open = BinaryHeap::new();
        let mut serial = 0_u32;
        let reverse = self.lanes.get(&(self.data.lanes[start].id ^ 1)).copied();
        for edge in std::iter::once(start).chain(reverse) {
            open.push((Reverse(estimate(edge)), serial, edge, 0));
            best[edge] = 0;
            serial += 1;
        }
        while let Some((_, _, edge, distance)) = open.pop() {
            if distance != best[edge] {
                continue;
            }
            if self.data.lanes[edge].id / 2 == goal_lane / 2 {
                let mut lanes = Vec::new();
                let mut cost = 0.;
                let mut cursor = Some(edge);
                while let Some(id) = cursor {
                    lanes.push(self.data.lanes[id].id);
                    cost += self.lengths[id];
                    cursor = parent[id];
                }
                lanes.reverse();
                return Some(Route { lanes, cost });
            }
            for next in self.pursuit_exits(edge, rules) {
                let candidate = distance + quarters(self.lengths[next] as f32);
                if candidate < best[next] {
                    best[next] = candidate;
                    parent[next] = Some(edge);
                    open.push((Reverse(candidate + estimate(next)), serial, next, candidate));
                    serial += 1;
                }
            }
        }
        None
    }

    fn pursuit_exits<'a>(
        &'a self,
        index: usize,
        rules: &'a NativeGraphRules,
    ) -> impl Iterator<Item = usize> + 'a {
        let road = &self.data.lanes[index];
        rules.incident[road.to as usize]
            .iter()
            .filter_map(move |&id| {
                let segment = &rules.segments[usize::from(id)];
                let next =
                    u32::from(id) * 2 + u32::from(u32::from(segment.endpoints[0]) != road.to);
                if next / 2 == road.id / 2 {
                    None
                } else {
                    self.lanes.get(&next).copied()
                }
            })
    }

    /// Clamp a close-pursuit aim using the packed profile at the destination
    /// node. Mode 3 is the normal below-heat-3 mask in 0x76e340.
    pub fn pursuit_lateral_offset(&self, id: u32, desired: f32, high_heat: bool) -> Option<f32> {
        self.pursuit_road_profile(id, desired, high_heat)
            .map(|(clamped, _)| clamped)
    }

    /// 0x441c80 → 0x77beb0 projects the body onto a candidate segment, then
    /// 0x7749a0 constrains the lateral displacement to its allowed profile.
    pub fn pursuit_road_anchor(
        &self,
        id: u32,
        center: Vec3,
        tangent: Vec3,
        body: Vec3,
        high_heat: bool,
    ) -> Vec3 {
        let side = tangent.cross(Vec3::Y).normalize_or_zero();
        let lateral = (body - center).dot(side);
        center
            + side
                * self
                    .pursuit_lateral_offset(id, lateral, high_heat)
                    .unwrap_or(0.)
    }

    /// The clamped driving offset and physical edges of its contiguous group,
    /// all relative to the route's lane center. Edges exclude the 1.5 m inset.
    pub fn pursuit_road_profile(
        &self,
        id: u32,
        desired: f32,
        high_heat: bool,
    ) -> Option<(f32, [f32; 2])> {
        let rules = self.native_rules.as_ref()?;
        let edge = *self.lanes.get(&id)?;
        let lane = &self.data.lanes[edge];
        let profile = &rules.lane_profiles[usize::from(rules.node_profiles[lane.to as usize]?)];
        let end = usize::from(id & 1 == 0);
        let swap = rules.edges[edge].flags & (1 << (10 - end)) != 0;
        let reverse = (end == 0) ^ swap;
        let count = profile.entries.len();
        let split = if reverse {
            count - profile.split
        } else {
            profile.split
        };
        let entry = |i: usize| profile.entries[if reverse { count - i - 1 } else { i }];
        let center = |i| {
            let offset = (entry(i) as i32 >> 18) as f32 * LANE_OFFSET_SCALE;
            if i < split {
                -offset
            } else {
                offset
            }
        };
        let width = |i| ((entry(i) << 14) as i32 >> 18) as f32 * LANE_OFFSET_SCALE;
        let bit = |i| 1_u32 << (entry(i) & 15);
        let choose = if high_heat { 0xffff_df7f } else { 0x0472 };
        let pass = if high_heat { 0xffff_df7f } else { 0xffff_df7b };
        let lane_center = self.native_lane_center_offsets_at(edge)?[1].unwrap_or(0.);
        let offset = desired + lane_center;
        let selected = (0..count)
            .filter(|&i| bit(i) & choose != 0)
            .min_by(|&a, &b| {
                (center(a) - offset)
                    .abs()
                    .total_cmp(&(center(b) - offset).abs())
            })?;
        let mut first = selected;
        let mut last = selected;
        while first > 0 && bit(first - 1) & pass != 0 {
            first -= 1;
        }
        while last + 1 < count && bit(last + 1) & pass != 0 {
            last += 1;
        }
        let candidate = offset
            .max(center(selected) - width(selected) * 0.5)
            .min(center(selected) + width(selected) * 0.5);
        let low = center(first) - width(first) * 0.5;
        let high = center(last) + width(last) * 0.5;
        let clamped = candidate.max(low + 1.5).min(high - 1.5);
        Some((
            clamped - lane_center,
            [low - lane_center, high - lane_center],
        ))
    }

    /// 0x7755a0 advances the spline parameter by distance / endpoint chord.
    pub fn project_pursuit_target(
        &self,
        start: &LanePosition,
        distance: f32,
    ) -> Option<(u32, Vec3)> {
        self.pursuit_sample(start, distance, false)
            .map(|(lane, point, _)| (lane, point))
    }

    /// 0x441c80 supplies two reaches. 0x415f60 blends the predicted near
    /// point toward the far navigator before 0x408bc0 clamps its lateral offset.
    pub fn pursuit_navigators(
        &self,
        start: LanePosition,
        body: Vec3,
        velocity: Vec3,
        fallback: Vec3,
        previous: Option<&PursuitNavigators>,
    ) -> Option<PursuitNavigators> {
        let speed = velocity.length();
        let direction = if speed >= 1. {
            velocity / speed
        } else {
            fallback
        };
        let short = speed.max(2.);
        let far = (2. * speed).max(90.);
        let Some(indices) = self.pursuit_recovery_candidates(body) else {
            return self
                .project_navigators(start, body, direction, short, far)
                .map(|pair| pair.0);
        };
        // 0x441c80 ranks nearby starts before trying their forward continuations.
        let alignment_cost = |a: Vec3| 1. - a.with_y(0.).normalize_or_zero().dot(direction);
        let mut starts = Vec::new();
        for &index in indices {
            let Some(hit) = self.recover_geometry(
                body,
                25.,
                |_, _| true,
                true,
                Vec3::ZERO,
                std::iter::once(index),
            ) else {
                continue;
            };
            let origin =
                self.pursuit_road_anchor(hit.lane, hit.position, hit.direction, body, false);
            let delta = origin - body;
            let cost = (delta.with_y(0.).length() - 2.).max(0.)
                + 3. * (delta.y.abs() - 2.).max(0.)
                + 2. * alignment_cost(hit.direction);
            starts.push((cost, index, hit));
        }
        starts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut best_cost = f32::INFINITY;
        let mut best = None;
        let last = previous.map(|pair| pair.secondary_lane);
        let next = last.and_then(|lane| {
            let rules = self.native_rules.as_ref()?;
            let edge = *self.lanes.get(&lane)?;
            self.pursuit_exits(edge, rules)
                .find(|&i| rules.edges[i].flags & 1 == 0)
                .map(|i| self.data.lanes[i].id)
        });
        for (base_cost, _, hit) in starts.into_iter().take(10) {
            if base_cost >= best_cost {
                break;
            }
            let Some((pair, tangent)) = self.project_navigators(hit, body, direction, short, far)
            else {
                continue;
            };
            // 0x415f60 scores the reachable far and near points separately.
            let retained = [last, next]
                .into_iter()
                .flatten()
                .any(|id| id / 2 == pair.secondary_lane / 2);
            let cost = base_cost
                + 16. * alignment_cost(pair.far - pair.primary)
                + 24. * alignment_cost(pair.secondary - pair.primary)
                + 2. * alignment_cost(tangent)
                + if retained { 0. } else { 2. };
            if cost < best_cost {
                best_cost = cost;
                best = Some(pair);
            }
        }
        best.or_else(|| {
            self.project_navigators(start, body, direction, short, far)
                .map(|pair| pair.0)
        })
    }

    fn project_navigators(
        &self,
        start: LanePosition,
        body: Vec3,
        direction: Vec3,
        short: f32,
        far: f32,
    ) -> Option<(PursuitNavigators, Vec3)> {
        let ratio = short / far;
        let origin =
            self.pursuit_road_anchor(start.lane, start.position, start.direction, body, false);
        let (far_lane, far_center, far_tangent) = self.pursuit_sample(&start, far, true)?;
        let far_point = self.pursuit_road_anchor(
            far_lane,
            far_center,
            far_tangent,
            body + direction * far,
            false,
        );
        let near_prediction = (body + direction * short).lerp(origin.lerp(far_point, ratio), ratio);
        let (lane, center, tangent) = self.pursuit_sample(&start, short, true)?;
        let point = self.pursuit_road_anchor(lane, center, tangent, near_prediction, false);
        Some((
            PursuitNavigators {
                start,
                primary_distance: 0.,
                primary: origin,
                secondary_distance: short,
                secondary_lane: lane,
                secondary: point,
                far: far_point,
            },
            tangent,
        ))
    }

    fn pursuit_sample(
        &self,
        start: &LanePosition,
        distance: f32,
        stored_length: bool,
    ) -> Option<(u32, Vec3, Vec3)> {
        if !(0. ..=500.).contains(&distance) {
            return None;
        }
        let rules = self.native_rules.as_ref()?;
        let mut index = *self.lanes.get(&start.lane)?;
        let mut along = start.distance_along_m as f32;
        let mut left = distance;
        loop {
            let lane = &self.data.lanes[index];
            let offsets = self
                .native_lane_center_offsets_at(index)?
                .map(Option::unwrap_or_default);
            let steps = lane.points.len() - 1;
            let center = |i| lane_center_point(lane, i, offsets);
            let mut parameter = 0.;
            if along > 0. {
                for i in 0..steps {
                    let length = center(i).distance(center(i + 1));
                    if length > 0. && along <= length {
                        parameter = (i as f32 + along / length) / steps as f32;
                        break;
                    }
                    along -= length;
                    parameter = 1.;
                }
            }
            // 0x422d50 advances the near/far pair by encoded segment length;
            // 0x7755a0 advances the separate route forecast by endpoint chord.
            let length = if stored_length {
                self.lengths[index] as f32
            } else {
                Vec3::from(lane.points[0]).distance(Vec3::from(lane.points[steps]))
            }
            .max(0.01);
            let remaining = (1. - parameter) * length;
            if left <= remaining {
                let t = ((parameter + left / length) * steps as f32).clamp(0., steps as f32);
                let i = (t as usize).min(steps - 1);
                let delta = center(i + 1) - center(i);
                return Some((lane.id, center(i) + delta * (t - i as f32), delta));
            }
            let Some(next) = self.pursuit_continuation(index, rules) else {
                return Some((lane.id, center(steps), center(steps) - center(steps - 1)));
            };
            left -= remaining;
            along = 0.;
            index = next;
        }
    }

    fn pursuit_continuation(&self, index: usize, rules: &NativeGraphRules) -> Option<usize> {
        let lane = &self.data.lanes[index];
        let next_edges = |edge| self.pursuit_exits(edge, rules);
        // 0x766680 takes the first non-connector in authored incident order.
        let through = |edge| next_edges(edge).find(|&next| rules.edges[next].flags & 1 == 0);
        if let Some(next) = through(index) {
            return Some(next);
        }
        let segment = &rules.segments[(lane.id / 2) as usize];
        let offset = if lane.id & 1 == 0 { 4 } else { 7 };
        let handle = |i: usize| f32::from(segment.shape[offset + i] as i8);
        let heading = -Vec3::new(handle(2), handle(1), handle(0)).normalize_or_zero();
        // 0x774430 ranks connector exits by the worst mismatch along the
        // next 100 m, up to 20 continuations. Equal scores retain file order.
        let mut best = None;
        let mut best_error = 2.;
        if rules.edges[index].flags & 1 == 0 {
            for first in next_edges(index) {
                let mut edge = first;
                let mut budget = 100.;
                let mut error = 0.0_f32;
                for depth in 0..=20 {
                    let polyline = &self.data.lanes[edge].points;
                    let tangent = (Vec3::from(*polyline.last()?) - Vec3::from(polyline[0]))
                        .normalize_or_zero();
                    error = error.max((1. - heading.dot(tangent)).abs());
                    if error >= best_error {
                        break;
                    }
                    budget -= self.lengths[edge] as f32;
                    let next = through(edge);
                    if depth > 0 && (budget <= 0. || next.is_none() || depth == 20) {
                        best = Some(first);
                        best_error = error;
                        break;
                    }
                    let Some(next) = next else { break };
                    edge = next;
                }
            }
        }
        best.or_else(|| self.lanes.get(&(lane.id ^ 1)).copied())
    }

    pub fn route_with_native_cost(
        &self,
        start: u32,
        goal: u32,
        options: &NativeRouteOptions,
        cost: impl Fn(Option<&Lane>, &Lane, f64) -> f64,
    ) -> Result<Option<Route>, NetworkError> {
        if options.event_name.is_some() {
            return Err(NetworkError(
                "resolve the installed event before routing".into(),
            ));
        }
        let rules = self
            .native_rules
            .as_ref()
            .ok_or_else(|| NetworkError("native route rules require an installed graph".into()))?;
        let mut barrier_segments = BTreeSet::new();
        if let Some(event) = &options.event {
            if let Some(id) = event
                .closed_segments
                .iter()
                .find(|&&id| usize::from(id) >= rules.segments.len())
            {
                return Err(NetworkError(format!("unknown native segment {id}")));
            }
            if let Some(id) = event
                .closed_shortcut_roads
                .iter()
                .chain(&event.barrier_exempt_roads)
                .find(|&&id| usize::from(id) >= rules.road_count)
            {
                return Err(NetworkError(format!("unknown native road {id}")));
            }
            barrier_segments = self.segments_crossing_barriers(rules, event)?;
        }
        Ok(self.route(start, goal, |from, to, distance| {
            let edge = rules.edges[self.lanes[&to.id]];
            let connector = edge.is_connector();
            if options.require_type_one_lanes
                && !connector
                && (edge.departure_lanes == Some(0) || edge.arrival_lanes == Some(0))
            {
                return None;
            }
            if let Some(event) = &options.event {
                let previous_connector =
                    from.is_some_and(|lane| rules.edges[self.lanes[&lane.id]].is_connector());
                if (connector && previous_connector)
                    || edge.flags & 0x3000 != 0
                    || event.closed_segments.contains(&((to.id / 2) as u16))
                    || barrier_segments.contains(&((to.id / 2) as u16))
                    || edge
                        .road
                        .is_some_and(|road| event.closed_shortcut_roads.contains(&road))
                {
                    return None;
                }
            }
            Some(cost(from, to, distance))
        }))
    }

    fn segments_crossing_barriers(
        &self,
        rules: &NativeGraphRules,
        event: &EventRouteState,
    ) -> Result<BTreeSet<u16>, NetworkError> {
        let barriers = event
            .barriers
            .iter()
            .map(|barrier| {
                let start = DVec2::from_array(barrier.start.map(f64::from));
                let end = DVec2::from_array(barrier.end.map(f64::from));
                if !start.is_finite() || !end.is_finite() || start == end {
                    return Err(NetworkError(
                        "event barrier must have two distinct, finite endpoints".into(),
                    ));
                }
                if barrier
                    .height_span
                    .is_some_and(|[a, b]| !a.is_finite() || !b.is_finite() || a > b)
                {
                    return Err(NetworkError("invalid event barrier height range".into()));
                }
                Ok((barrier, start.min(end), start.max(end)))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut blocked = BTreeSet::new();
        if barriers.is_empty() {
            return Ok(blocked);
        }
        let xz = |p: [f32; 3]| DVec2::new(f64::from(p[0]), f64::from(p[2]));
        for (index, segment) in rules.segments.iter().enumerate() {
            if segment
                .road
                .is_some_and(|road| event.barrier_exempt_roads.contains(&road))
            {
                continue;
            }
            let [a, b] = segment
                .endpoints
                .map(|id| self.data.nodes[usize::from(id)].position);
            // Native 0x76d7a0 evaluates the curve at intervals no longer than
            // roughly ten meters, with at least four intervals.
            let intervals =
                ((f64::from(segment.stored_length) * LENGTH_SCALE / 10.).ceil() as u32).max(4);
            let points = samples(segment, a, b, intervals);
            if points.windows(2).any(|p| {
                let a = xz(p[0]);
                let b = xz(p[1]);
                let (lo, hi) = (a.min(b), a.max(b));
                barriers.iter().any(|&(barrier, min, max)| {
                    lo.cmple(max).all()
                        && min.cmple(hi).all()
                        && barrier.crosses_road(p[0].into(), p[1].into())
                })
            }) {
                blocked.insert(index as u16);
            }
        }
        Ok(blocked)
    }
}

fn crossing_fraction(a: DVec2, b: DVec2, start: DVec2, end: DVec2) -> Option<f64> {
    let road = b - a;
    let barrier = end - start;
    let determinant = road.perp_dot(barrier);
    if determinant == 0. {
        return None;
    }
    let delta = start - a;
    let t = delta.perp_dot(barrier) / determinant;
    ((0. ..=1.).contains(&t) && (0. ..=1.).contains(&(delta.perp_dot(road) / determinant)))
        .then_some(t)
}

fn edge_rules(native: &road_network::RoadNetwork, edge: u32) -> NativeEdgeRules {
    let segment = &native.segments[(edge / 2) as usize];
    let flags = u16::from_le_bytes(segment.flags);
    let entries = |endpoint: usize, arriving: bool| {
        let node = &native.nodes[usize::from(segment.endpoints[endpoint])];
        let profile = &native.lane_profiles[usize::from(node.lane_profile?)];
        // 0x76db50 picks the departure group using flag 10 at end 0 and
        // flag 9 at end 1. Arrival at the same end uses the opposite group.
        let swap = flags & (1 << (10 - endpoint)) != 0;
        let high = (endpoint == 1) ^ swap ^ arriving;
        let entries = if high {
            &profile.entries[profile.split..]
        } else {
            &profile.entries[..profile.split]
        };
        Some(entries)
    };
    let from = (edge & 1) as usize;
    let [departure, arrival] = [entries(from, false), entries(from ^ 1, true)];
    let type_one = |entry: &&u32| **entry & 0xf == 1;
    let center = |entries: &[u32]| {
        entries
            .iter()
            .filter(type_one)
            .map(|&entry| ((entry as i32) >> 18) as i16)
            .min_by_key(|offset| offset.unsigned_abs())
    };
    let adjacent = |entries: &[u32]| {
        let inner = center(entries)?;
        entries.iter().filter(type_one)
            .map(|&entry| ((entry as i32) >> 18) as i16)
            .filter(|offset| *offset != inner)
            .min_by_key(|offset| offset.unsigned_abs())
    };
    NativeEdgeRules {
        road: segment.road,
        adjacent_center_units: [departure.and_then(adjacent), arrival.and_then(adjacent)],
        departure_lanes: departure.map(|entries| entries.iter().filter(type_one).count() as u8),
        arrival_lanes: arrival.map(|entries| entries.iter().filter(type_one).count() as u8),
        lane_center_units: [departure.and_then(center), arrival.and_then(center)],
        flags,
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_lines_distinguish_decks_at_the_actual_crossing() {
        let mut barrier = EventBarrier {
            start: [0., -1.],
            end: [0., 1.],
            ..Default::default()
        };
        let ramp = [Vec3::new(-1., 3., 0.), Vec3::new(3., 23., 0.)];
        assert!(barrier.crosses_road(ramp[0], ramp[1]));
        barrier.height_span = Some([8., 14.]);
        assert!(barrier.crosses_road(ramp[0], ramp[1]));
        assert!(barrier.crosses_road(ramp[1], ramp[0]));
        barrier.height_span = Some([20., 26.]);
        assert!(!barrier.crosses_road(ramp[0], ramp[1]));
        assert!(!barrier.crosses_road(ramp[1], ramp[0]));
        assert!(!barrier.crosses_road(Vec3::NEG_X * 4., Vec3::NEG_X));
    }

    #[test]
    #[ignore = "requires original installed NFS_MW_ROOT assets"]
    fn indexed_recovery_matches_all_native_edges() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let network = Network::load_installed(&root).unwrap();
        assert!(network.native_rules.as_ref().unwrap().recovery_cells.is_some());
        for lane in network.data.lanes.iter().step_by(449) {
            let middle = lane.points.len() / 2;
            let point = Vec3::from(lane.points[middle]);
            let direction = (point - Vec3::from(lane.points[middle - 1]))
                .with_y(0.)
                .normalize_or_zero();
            for shift in [-31., 0., 31.] {
                let query = point + direction.cross(Vec3::Y) * shift;
                for heading in [Vec3::ZERO, direction] {
                    let reference = network.recover_geometry(
                        query,
                        32.,
                        |_, _| true,
                        true,
                        heading,
                        0..network.data.lanes.len(),
                    );
                    let actual = network.recover_pursuit_lane(query, heading);
                    assert_eq!(
                        actual.map(|p| (p.lane, p.position)),
                        reference.map(|p| (p.lane, p.position))
                    );
                }
            }
        }
    }

    #[test]
    #[ignore = "requires original installed NFS_MW_ROOT assets"]
    fn pursuit_can_reach_an_oncoming_target_from_the_near_end() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let network = Network::load_installed(&root).unwrap();
        let goal = &network.lane(10071).unwrap().points;
        let point = Vec3::from(goal[0]).lerp(Vec3::from(*goal.last().unwrap()), 0.5);
        let chase = network
            .pursuit_route_to_segment(10068, 10071, point)
            .unwrap();
        let directed = network
            .route_with_native_rules(10068, 10071, &Default::default())
            .unwrap()
            .unwrap();
        eprintln!(
            "oncoming target: pursuit {:?} ({:.1} m), heading-constrained {} lanes ({:.1} m)",
            chase.lanes,
            chase.cost,
            directed.lanes.len(),
            directed.cost
        );
        assert_eq!(chase.lanes, [10068, 10070]);
        assert!(chase.cost < directed.cost);

        // Project from the end of the first segment toward its native continuation.
        let lane = network.lane(10068).unwrap();
        let offsets = network
            .native_lane_center_offsets(10068)
            .unwrap()
            .map(Option::unwrap_or_default);
        let end = lane.points.len() - 1;
        let position = lane_center_point(lane, end, offsets);
        let direction = (position - lane_center_point(lane, end - 1, offsets)).normalize();
        let start = LanePosition {
            lane: 10068,
            position,
            direction,
            offset_m: 0.,
            distance_along_m: (0..end)
                .map(|i| {
                    f64::from(
                        lane_center_point(lane, i, offsets).distance(lane_center_point(
                            lane,
                            i + 1,
                            offsets,
                        )),
                    )
                })
                .sum(),
        };
        let (next, projected) = network.project_pursuit_target(&start, 8.).unwrap();
        assert_eq!(next, 10070);
        assert!((projected - position).dot(direction) > 0.);
        assert_eq!(network.project_pursuit_target(&start, 0.).unwrap().0, 10068);
        assert!(network.project_pursuit_target(&start, f32::NAN).is_none());
    }

    #[test]
    #[ignore = "requires original installed NFS_MW_ROOT assets"]
    fn installed_lane_profiles_and_event_state_change_route_selection() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let graph = Network::load_installed(&root).unwrap();
        let lane_policy = NativeRouteOptions {
            require_type_one_lanes: true,
            ..Default::default()
        };
        let start = graph.native_edge_rules(10111).unwrap();
        assert_eq!(
            (start.departure_lanes, start.arrival_lanes),
            (Some(3), Some(3))
        );
        assert_eq!(graph.native_edge_rules(360).unwrap().arrival_lanes, Some(0));
        assert_eq!(
            graph
                .route_with_native_rules(86, 88, &lane_policy)
                .unwrap()
                .unwrap()
                .lanes,
            [86, 88]
        );
        assert!(graph
            .route_with_native_rules(10111, 360, &lane_policy)
            .unwrap()
            .is_none());

        let event = |segments: &[u16], roads: &[u16]| NativeRouteOptions {
            event: Some(EventRouteState {
                closed_segments: segments.iter().copied().collect(),
                closed_shortcut_roads: roads.iter().copied().collect(),
                ..Default::default()
            }),
            ..Default::default()
        };
        let base = graph
            .route_with_native_rules(10111, 360, &event(&[], &[]))
            .unwrap()
            .unwrap();
        assert_eq!(base.lanes.len(), 7);
        assert!(base.lanes.contains(&10118));
        let detour = graph
            .route_with_native_rules(10111, 360, &event(&[5059], &[]))
            .unwrap()
            .unwrap();
        assert_eq!(detour.lanes.len(), 129);
        assert!((detour.cost - 6238.36).abs() < 0.1);
        assert!(detour.lanes.iter().all(|edge| edge / 2 != 5059));
        let shortcut_closed = graph
            .route_with_native_rules(10111, 360, &event(&[], &[144]))
            .unwrap()
            .unwrap();
        assert_eq!(shortcut_closed, detour);
        let middle = graph.lane(10118).unwrap();
        let a = Vec3::from_array(middle.points[0]);
        let b = Vec3::from_array(*middle.points.last().unwrap());
        let center = a.lerp(b, 0.5);
        let normal = Vec3::new(a.z - b.z, 0., b.x - a.x).normalize();
        let endpoints = [center - normal, center + normal].map(|point| [point.x, point.z]);
        let mut line = event(&[], &[]);
        line.event.as_mut().unwrap().barriers.push(EventBarrier {
            start: endpoints[0],
            end: endpoints[1],
            ..Default::default()
        });
        let geometric_detour = graph
            .route_with_native_rules(10111, 360, &line)
            .unwrap()
            .unwrap();
        assert_eq!(geometric_detour, detour);
        line.event
            .as_mut()
            .unwrap()
            .barrier_exempt_roads
            .insert(144);
        let exempt = graph
            .route_with_native_rules(10111, 360, &line)
            .unwrap()
            .unwrap();
        assert_eq!(exempt, base);
        assert!(graph
            .route_with_native_rules(10111, 360, &event(&[u16::MAX], &[]))
            .is_err());

        let mut named = NativeRouteOptions {
            event_name: Some("race_bin_10/10_2_1_sprint".into()),
            ..Default::default()
        };
        graph.resolve_route_event(&root, &mut named).unwrap();
        let resolved = named.event.as_ref().unwrap();
        assert_eq!(resolved.barrier_switches.len(), 36);
        assert_eq!(resolved.barriers.len(), 82);
        assert!(resolved.barriers.iter().all(|line| {
            resolved.barrier_switches.contains_key(&line.group) && line.height_span.is_some()
        }));
        assert!(graph
            .route_with_native_rules(312, 312, &NativeRouteOptions::default())
            .unwrap()
            .is_some());
        assert!(graph
            .route_with_native_rules(312, 312, &named)
            .unwrap()
            .is_none());
    }

    #[test]
    #[ignore = "requires original installed NFS_MW_ROOT assets"]
    fn installed_routes_cross_both_tunnels_and_city_regions() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let graph = Network::load_installed(&root).unwrap();
        let data = graph.data();
        assert_eq!((data.nodes.len(), data.lanes.len()), (4_385, 12_972));
        assert_eq!(data.connections.len(), 30_096);
        assert_eq!(
            data.lanes
                .iter()
                .filter(|edge| edge.id % 2 == 0 && graph.lane(edge.id + 1).is_none())
                .count(),
            104
        );
        let mut incoming = vec![Vec::new(); data.lanes.len()];
        for (index, destinations) in graph.outgoing.iter().enumerate() {
            for &next in destinations {
                incoming[next].push(index);
            }
        }
        let seed = graph.lanes[&10118];
        let reachable = |arcs: &[Vec<usize>]| {
            let mut seen = vec![false; arcs.len()];
            let mut pending = vec![seed];
            seen[seed] = true;
            while let Some(edge) = pending.pop() {
                for &next in &arcs[edge] {
                    if !std::mem::replace(&mut seen[next], true) {
                        pending.push(next);
                    }
                }
            }
            seen
        };
        let round_trip_edges = reachable(&graph.outgoing)
            .into_iter()
            .zip(reachable(&incoming))
            .filter(|(out, back)| *out && *back)
            .count();
        assert_eq!(round_trip_edges, 12_943);
        for (start, goal, through, expected_edges, expected_meters) in [
            (10068, 10070, 10068, 2, 205.),
            (10071, 10069, 10069, 2, 205.),
            (10111, 360, 10118, 7, 385.),
            (361, 10110, 10119, 7, 385.),
            (10118, 10068, 10068, 85, 4691.),
            (3872, 3008, 3008, 172, 6902.),
        ] {
            let route = graph
                .route(start, goal, |_, _, length| Some(length))
                .unwrap();
            assert_eq!(route.lanes.first(), Some(&start));
            assert_eq!(route.lanes.last(), Some(&goal));
            assert!(route.lanes.contains(&through));
            assert_eq!(route.lanes.len(), expected_edges);
            assert!((route.cost - expected_meters).abs() < 1., "{route:?}");
            for pair in route.lanes.windows(2) {
                assert_eq!(
                    graph.lane(pair[0]).unwrap().to,
                    graph.lane(pair[1]).unwrap().from
                );
                assert_ne!(pair[0] / 2, pair[1] / 2);
            }
        }
        for (point, corridor) in [
            (Vec3::new(1713.98, 225.65, -4314.65), &[5034][..]),
            (Vec3::new(151.33, 219.21, -2030.25), &[5059, 5060][..]),
        ] {
            let recovered = graph
                .recover(point, 15., |lane, _| corridor.contains(&(lane.id / 2)))
                .unwrap();
            assert!(recovered.offset_m < 12.);
        }
    }
}

fn samples(segment: &Segment, from: [f32; 3], to: [f32; 3], steps: u32) -> Vec<[f32; 3]> {
    if segment.flags[1] & CURVED == 0 {
        return vec![from, to];
    }
    let from = Vec3::from_array(from);
    let to = Vec3::from_array(to);
    // The native evaluator adds these packed offsets to the two endpoints
    // before applying its cubic Bézier basis (0x76e0d0 and 0x8a3180).
    let handle = |length_offset: usize, direction_offset: usize| {
        let bytes = &segment.shape;
        let length = u16::from_le_bytes([bytes[length_offset], bytes[length_offset + 1]]);
        let component = |index: usize| f32::from(bytes[direction_offset + index] as i8);
        Vec3::new(component(2), component(1), component(0))
            * (f32::from(length) * HANDLE_LENGTH_SCALE * HANDLE_DIRECTION_SCALE)
    };
    let from_control = from + handle(2, 7);
    let to_control = to + handle(0, 4);
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let s = 1. - t;
            (from * (s * s * s)
                + from_control * (3. * s * s * t)
                + to_control * (3. * s * t * t)
                + to * (t * t * t))
                .to_array()
        })
        .collect()
}
