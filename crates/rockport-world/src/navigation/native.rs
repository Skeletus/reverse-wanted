use super::{Connection, Lane, Network, NetworkData, NetworkError, Node, Route};
use glam::{DVec2, Vec3};
use nfsmw_formats::road_network::{self, Segment};
use serde::Deserialize;
use std::{collections::BTreeSet, path::Path};

const ONE_WAY: u8 = 0x40;
const CURVED: u8 = 1;
// speed.exe initializes its road-search length scale to this f32 at 0x88d560.
const LENGTH_SCALE: f64 = f32::from_bits(0x3c7a00fa) as f64;
const HANDLE_LENGTH_SCALE: f32 = f32::from_bits(0x3bfa00fa);
const HANDLE_DIRECTION_SCALE: f32 = f32::from_bits(0x3c010204);
const CURVE_STEPS: u32 = 16;

/// Lane metadata for the two ends of a directed road segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NativeEdgeRules {
    pub road: Option<u16>,
    pub departure_lanes: Option<u8>,
    pub arrival_lanes: Option<u8>,
    flags: u16,
}

pub(super) struct NativeGraphRules {
    edges: Vec<NativeEdgeRules>,
    segments: Vec<Segment>,
    road_count: usize,
    event_barriers: Vec<road_network::AuthoredBarrier>,
}

/// One active native barrier line in editor X/Z coordinates.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventBarrier {
    pub start: [f32; 2],
    pub end: [f32; 2],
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
            edges: Vec::with_capacity(network.data.lanes.len()),
            segments: Vec::new(),
            road_count: native.roads.len(),
            event_barriers: Vec::new(),
        };
        for (length, lane) in network.lengths.iter_mut().zip(&network.data.lanes) {
            let stored = native.segments[(lane.id / 2) as usize].stored_length;
            *length = f64::from(stored) * LENGTH_SCALE;
            rules.edges.push(edge_rules(&native, lane.id));
        }
        rules.event_barriers = native.event_barriers;
        rules.segments = native.segments;
        network.native_rules = Some(rules);
        Ok(network)
    }

    pub fn native_edge_rules(&self, id: u32) -> Option<NativeEdgeRules> {
        let index = *self.lanes.get(&id)?;
        Some(self.native_rules.as_ref()?.edges[index])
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
        let groups = nfsmw_formats::event_barriers::groups(&gameplay, name)
            .map_err(|error| format!("Event {name}: {error}"))?;
        let active = groups
            .iter()
            .map(|group| {
                group.bytes().fold(u32::MAX, |hash, byte| {
                    hash.wrapping_mul(33).wrapping_add(u32::from(byte))
                })
            })
            .collect::<BTreeSet<_>>();
        let state = options.event.get_or_insert_with(EventRouteState::default);
        state.barriers.extend(
            rules
                .event_barriers
                .iter()
                .filter(|line| active.contains(&line.group))
                .filter_map(|line| {
                    let [start, end] = line.endpoints.map(|[x, y]| [x, -y]);
                    (start != end).then_some(EventBarrier { start, end })
                }),
        );
        options.event_name = None;
        Ok(())
    }

    pub fn route_with_native_rules(
        &self,
        start: u32,
        goal: u32,
        options: &NativeRouteOptions,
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
            let connector = edge.flags & 1 != 0;
            if options.require_type_one_lanes
                && !connector
                && (edge.departure_lanes == Some(0) || edge.arrival_lanes == Some(0))
            {
                return None;
            }
            if let Some(event) = &options.event {
                let previous_connector =
                    from.is_some_and(|lane| rules.edges[self.lanes[&lane.id]].flags & 1 != 0);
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
            Some(distance)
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
                Ok((start, end, start.min(end), start.max(end)))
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
                barriers.iter().any(|&(start, end, min, max)| {
                    lo.cmple(max).all() && min.cmple(hi).all() && line_crosses(a, b, start, end)
                })
            }) {
                blocked.insert(index as u16);
            }
        }
        Ok(blocked)
    }
}

fn line_crosses(a: DVec2, b: DVec2, start: DVec2, end: DVec2) -> bool {
    let road = b - a;
    let barrier = end - start;
    let determinant = road.perp_dot(barrier);
    if determinant == 0. {
        return false;
    }
    let delta = start - a;
    (0. ..=1.).contains(&(delta.perp_dot(barrier) / determinant))
        && (0. ..=1.).contains(&(delta.perp_dot(road) / determinant))
}

fn edge_rules(native: &road_network::RoadNetwork, edge: u32) -> NativeEdgeRules {
    let segment = &native.segments[(edge / 2) as usize];
    let flags = u16::from_le_bytes(segment.flags);
    let count = |endpoint: usize, arriving: bool| {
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
        Some(entries.iter().filter(|&&lane| lane & 0xf == 1).count() as u8)
    };
    let from = (edge & 1) as usize;
    NativeEdgeRules {
        road: segment.road,
        departure_lanes: count(from, false),
        arrival_lanes: count(from ^ 1, true),
        flags,
    }
}
#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(named.event.as_ref().unwrap().barriers.len(), 82);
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
