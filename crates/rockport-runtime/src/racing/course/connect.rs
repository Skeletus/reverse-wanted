use super::*;

struct Path {
    cost: f64,
    from: usize,
    lanes: Vec<u32>,
    fallback_legs: usize,
}
/// At junctions, a single nearest-point query can attach the gate to the
/// wrong carriageway. Keep alternatives until both incident legs are known.
fn choices(graph: &Network, gate: &Gate) -> Result<Vec<LanePosition>, String> {
    let p = point(gate);
    let dir = heading(gate);
    let mut roads = graph.roads_at_gate(p, 25.);
    if roads.is_empty() {
        // A small number of test/trigger heights have no road at their Z.
        // Find the closest horizontal road, then recover its two headings.
        let mut dist = 225. * 225.;
        let mut level = None;
        for (lane, lo, hi) in graph.lanes_with_bounds() {
            if (p - p.clamp(lo, hi)).with_y(0.).length_squared() > dist {
                continue;
            }
            for pair in lane.points.windows(2) {
                let a = Vec3::from(pair[0]);
                let delta = Vec3::from(pair[1]) - a;
                let t =
                    (p - a).with_y(0.).dot(delta) / delta.with_y(0.).length_squared().max(0.001);
                let hit = a + delta * t.clamp(0., 1.);
                let d = (p - hit).with_y(0.).length_squared();
                if d < dist {
                    dist = d;
                    level = Some(hit.y);
                }
            }
        }
        if let Some(y) = level {
            roads = graph.roads_at_gate(p.with_y(y), f64::from((dist.sqrt() + 12.).max(33.)));
        }
    }
    let score = |a: &LanePosition| a.offset_m + f64::from(1. - a.direction.dot(dir)) * 6.;
    roads.sort_by(|a, b| score(a).total_cmp(&score(b)));
    if roads.is_empty() {
        return Err(format!("No road near event marker {p:?}"));
    }
    let cutoff = score(&roads[0]) + 19.;
    roads.retain(|a| score(a) < cutoff);
    roads.truncate(4);
    Ok(roads)
}

pub(super) type Turns = std::collections::BTreeMap<u32, Vec<[f32; 3]>>;
type Connection = (Vec<LanePosition>, Vec<Vec<u32>>, usize);
pub(super) fn connect(
    graph: &Network,
    gates: &[&Gate],
    options: &mut NativeRouteOptions,
    panels: &[EventBarrier],
) -> Result<(Connection, Turns), String> {
    let mut turns = Turns::new();
    let Some(event) = options.event.as_mut() else {
        return Ok((solve(graph, gates, options)?, turns));
    };
    let original = event.clone();
    graph
        .bake_event_barriers(event)
        .map_err(|e| e.to_string())?;
    graph.close_panel_crossings(event, panels);
    let solution = solve(graph, gates, options)?;
    if solution.2 == 0 {
        return Ok((solution, turns));
    }

    // Only revisit a blocked internal turn when no complete legal sequence
    // was available. Never override an explicit event closure, a gate lane,
    // a shortcut rule, or a connector whose endpoints straddle the barrier.
    let mut retry = options.clone();
    let state = retry.event.as_mut().unwrap();
    for leg in &solution.1 {
        for &id in leg.iter().skip(1).take(leg.len().saturating_sub(2)) {
            let segment = (id / 2) as u16;
            if !state.closed_segments.contains(&segment)
                || original.closed_segments.contains(&segment)
            {
                continue;
            }
            if let Some(curve) = inside_turn(graph, id, &original.barriers, panels) {
                state.closed_segments.remove(&segment);
                turns.insert(id ^ 1, curve.iter().rev().copied().collect());
                turns.insert(id, curve);
            }
        }
    }
    if !turns.is_empty() {
        let repaired = solve(graph, gates, &retry)?;
        if repaired.2 < solution.2 && !repaired.0.iter().any(|p| turns.contains_key(&p.lane)) {
            turns.retain(|id, _| repaired.1.iter().any(|leg| leg.contains(id)));
            *options = retry;
            return Ok((repaired, turns));
        }
    }
    Ok((solution, Turns::new()))
}

/// A junction spline can bulge through the outside of a curved closure even
/// though the inside lane connects both endpoints. Keep the same graph edge,
/// elevations and endpoints. Bound lateral movement by both native profiles.
fn inside_turn(
    graph: &Network,
    id: u32,
    barriers: &[EventBarrier],
    panels: &[EventBarrier],
) -> Option<Vec<[f32; 3]>> {
    if !graph.native_edge_rules(id)?.is_connector() {
        return None;
    }
    let points = &graph.lane(id)?.points;
    let half_width = |lane| {
        graph
            .pursuit_road_profile(lane, 0., false)
            .map(|(_, [lo, hi])| (hi - lo) * 0.5)
    };
    let allowance = (half_width(id)?.min(half_width(id ^ 1)?) - 1.).min(3.5);
    if allowance <= 0. || points.len() < 3 {
        return None;
    }
    let crosses = |line: &EventBarrier, path: &[[f32; 3]]| {
        path.windows(2)
            .any(|p| line.crosses_road(p[0].into(), p[1].into()))
    };
    let mut bounds = Vec::new();
    for line in barriers.iter().filter(|line| crosses(line, points)) {
        line.height_span?;
        let [a, b] = [line.start, line.end].map(|[x, z]| Vec3::new(x, 0., z));
        let normal = (b - a).cross(Vec3::Y).try_normalize()?;
        let side = normal * normal.dot(Vec3::from(points[0]) - a).signum();
        if side.dot(Vec3::from(points[0]) - a) <= 0.
            || side.dot(Vec3::from(*points.last()?) - a) <= 0.
        {
            return None;
        }
        bounds.push((a, side));
    }
    if bounds.is_empty() {
        return None;
    }
    for clearance in [1.5_f32, 1.15] {
        let mut curve = points.clone();
        let end = curve.len() - 1;
        for sample in &mut curve[1..end] {
            let mut p = Vec3::from(*sample);
            for &(a, side) in &bounds {
                p += side * (clearance - side.dot(p - a)).max(0.);
            }
            *sample = p.to_array();
        }
        // Round the clipped corners without changing the endpoint heights.
        for _ in 0..3 {
            let prev = curve.clone();
            for i in 1..end {
                for axis in [0, 2] {
                    curve[i][axis] =
                        (prev[i - 1][axis] + 2. * prev[i][axis] + prev[i + 1][axis]) * 0.25;
                }
            }
        }
        let shift = curve
            .iter()
            .zip(points)
            .map(|(a, b)| Vec3::from(*a).distance((*b).into()))
            .fold(0_f32, f32::max);
        if shift <= allowance
            && !barriers
                .iter()
                .chain(panels)
                .any(|line| crosses(line, &curve))
        {
            #[cfg(test)]
            println!(
                "INSIDE_TURN {id} shift={shift:.3} limit={allowance:.3} clearance={clearance:.2}"
            );
            return Some(curve);
        }
    }
    None
}

fn solve(
    graph: &Network,
    gates: &[&Gate],
    options: &NativeRouteOptions,
) -> Result<Connection, String> {
    let mut nodes = gates
        .iter()
        .map(|g| choices(graph, g))
        .collect::<Result<Vec<_>, _>>()?;
    // Minimize unrestricted legs before distance. A short blocked turn must
    // never beat a legal detour just because the detour adds hundreds of metres.
    let mut costs = vec![(0_usize, 0_f64); nodes[0].len()];
    let mut paths = Vec::new();
    for (i, pair) in nodes.windows(2).enumerate() {
        let mut links = Vec::new();
        for b in &pair[1] {
            let mut best = Path {
                cost: f64::INFINITY,
                from: 0,
                lanes: vec![],
                fallback_legs: usize::MAX,
            };
            for (j, a) in pair[0].iter().enumerate() {
                if !costs[j].1.is_finite()
                    || (a.lane == b.lane && b.distance_along_m <= a.distance_along_m)
                {
                    continue;
                }
                let mut unrestricted = false;
                let road = graph
                    .route_with_native_cost(a.lane, b.lane, options, |_, lane, distance| {
                        // Installed trials found repeated stalls on road 302
                        // and rollovers on one-way drops (20, 15, 858).
                        // Keep the shortcut available if the main road is closed.
                        if matches!(lane.id, 12574 | 12644 | 6062..=6067 | 6742 | 9895) {
                            distance + 35.
                        } else {
                            distance
                        }
                    })
                    .map_err(|e| e.to_string())?
                    .or_else(|| {
                        unrestricted = true;
                        graph.route(a.lane, b.lane, |_, _, d| Some(d))
                    });
                let Some(road) = road else { continue };
                let geometry = |p: &LanePosition, gate: &Gate| {
                    p.offset_m * 10. + f64::from(1. - heading(gate).dot(p.direction)) * 155.
                };
                let end = graph.lane(b.lane).unwrap();
                let span = end
                    .points
                    .windows(2)
                    .map(|w| Vec3::from(w[1]).distance(Vec3::from(w[0])) as f64)
                    .sum::<f64>();
                let length = (road.cost - a.distance_along_m - (span - b.distance_along_m)).max(0.);
                let cost = costs[j].1
                    + length
                    + geometry(b, gates[i + 1])
                    + if i == 0 { geometry(a, gates[0]) } else { 0. };
                let fallback_legs = costs[j].0 + usize::from(unrestricted);
                if (fallback_legs, cost) < (best.fallback_legs, best.cost) {
                    best = Path {
                        cost,
                        from: j,
                        lanes: road.lanes,
                        fallback_legs,
                    };
                }
            }
            links.push(best);
        }
        costs = links.iter().map(|l| (l.fallback_legs, l.cost)).collect();
        paths.push(links);
    }
    let mut index = costs
        .iter()
        .enumerate()
        .filter(|(_, v)| v.1.is_finite())
        .min_by(|(_, a), (_, b)| a.0.cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)))
        .ok_or("No connected road through all controls")?
        .0;
    let mut selected = Vec::new();
    let mut legs = Vec::new();
    let unknown = costs[index].0;
    for mut row in paths.into_iter().rev() {
        let path = row.swap_remove(index);
        selected.push(nodes.pop().unwrap().swap_remove(index));
        index = path.from;
        legs.push(path.lanes);
    }
    selected.push(nodes.pop().unwrap().swap_remove(index));
    selected.reverse();
    legs.reverse();
    Ok((selected, legs, unknown))
}
