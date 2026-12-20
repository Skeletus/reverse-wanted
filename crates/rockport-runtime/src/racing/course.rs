use super::{read, Event, Mode};
use glam::Vec3;
use nfsmw_formats::event_barriers::races::{Gate, RaceEvent};
use rockport_world::navigation::{EventBarrier, LanePosition, NativeRouteOptions, Network};
use std::path::Path;
mod connect;
use connect::connect;

pub(super) fn point(gate: &Gate) -> Vec3 {
    let [x, y, z] = gate.position;
    Vec3::new(x, z, -y)
}
fn heading(gate: &Gate) -> Vec3 {
    let (sin, cos) = gate.heading_deg.to_radians().sin_cos();
    Vec3::new(cos, 0., -sin)
}
/// Distances are in world metres along one lap. Only sampling wraps at the seam.
/// The director keeps the lap count independent of geometric proximity.
#[derive(Debug)]
pub(crate) struct Route {
    pub(super) points: Vec<Vec3>,
    distances: Vec<f32>,
    widths: Vec<f32>,
    pub(super) closed: bool,
}
impl Route {
    pub(super) fn new(mut points: Vec<Vec3>, closed: bool) -> Result<Self, String> {
        if points.iter().any(|p| !p.is_finite()) {
            return Err("Nonfinite race road".into());
        }
        if closed && !points.is_empty() && points[0] != *points.last().unwrap() {
            points.push(points[0]);
        }
        points.dedup_by(|a, b| a.distance_squared(*b) < 0.01);
        let mut distances = vec![0.];
        for pair in points.windows(2) {
            distances.push(distances.last().unwrap() + pair[0].distance(pair[1]));
        }
        if *distances.last().unwrap() < 10. {
            return Err("Race road too short".into());
        }
        Ok(Self {
            widths: vec![5.5; points.len()],
            points,
            distances,
            closed,
        })
    }
    pub(super) fn length(&self) -> f32 {
        *self.distances.last().unwrap()
    }
    fn segment(&self, d: f32) -> usize {
        self.distances
            .partition_point(|&s| s <= d)
            .saturating_sub(1)
            .min(self.points.len() - 2)
    }
    fn along(&self, d: f32) -> f32 {
        if self.closed {
            d.rem_euclid(self.length())
        } else {
            d.clamp(0., self.length())
        }
    }
    pub(super) fn sample(&self, d: f32) -> Vec3 {
        let d = self.along(d);
        let i = self.segment(d);
        self.points[i].lerp(
            self.points[i + 1],
            (d - self.distances[i]) / (self.distances[i + 1] - self.distances[i]),
        )
    }
    pub(super) fn tangent(&self, d: f32) -> Vec3 {
        let s = self.along(d);
        (self.sample(s + 2.) - self.sample(s - 2.)).normalize_or_zero()
    }
    pub(super) fn width(&self, d: f32) -> f32 {
        self.widths[self.segment(self.along(d))]
    }
    /// Search a bounded interval so a figure-eight or an overpass cannot advance a lap.
    pub(super) fn project(&self, p: Vec3, near: f32) -> f32 {
        self.closest(p, (near - 45.).max(0.), (near + 65.).min(self.length()))
    }
    pub(super) fn closest(&self, p: Vec3, from: f32, to: f32) -> f32 {
        let mut best = (f32::INFINITY, from);
        for i in self.segment(from)..=self.segment(to) {
            let v = self.points[i + 1] - self.points[i];
            let t = ((p - self.points[i]).dot(v) / v.length_squared()).clamp(0., 1.);
            let score = p.distance_squared(self.points[i] + v * t);
            if score < best.0 {
                best = (
                    score,
                    self.distances[i] + t * (self.distances[i + 1] - self.distances[i]),
                );
            }
        }
        best.1.clamp(from, to)
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Control {
    pub point: Vec3,
    pub forward: Vec3,
    pub half_width: f32,
    pub distance: f32,
    pub bonus: f32,
}
impl Control {
    pub fn crossing(&self, a: Vec3, b: Vec3) -> Option<f32> {
        let start = (a - self.point).dot(self.forward);
        let end = (b - self.point).dot(self.forward);
        if start >= 0. || end < 0. {
            return None;
        }
        let t = start / (start - end);
        let delta = a.lerp(b, t) - self.point;
        (delta.y.abs() < 7. && delta.with_y(0.).length_squared() <= self.half_width.powi(2))
            .then_some(t)
    }
}
pub(crate) struct Course {
    pub(crate) event: Event,
    pub(crate) src: RaceEvent,
    pub(super) route: Route,
    pub(super) gates: Vec<Control>,
    pub(super) cameras: Vec<Control>,
    pub(super) scenery: super::environment::Scenery,
    pub(super) fallback_legs: usize,
    pub(super) grid_distance: f32,
}
impl Course {
    pub(crate) fn load(root: &Path, id: &str) -> Result<Self, String> {
        let event = read(root)?
            .into_iter()
            .find(|e| e.name.eq_ignore_ascii_case(id))
            .ok_or_else(|| format!("Unknown race {id}"))?;
        let graph = Network::load_installed(root)?;
        Self::build(root, event, &graph)
    }
    pub(super) fn build(root: &Path, src: RaceEvent, graph: &Network) -> Result<Self, String> {
        let mut options = NativeRouteOptions {
            event_name: Some(src.name.clone()),
            ..Default::default()
        };
        graph.resolve_route_event(root, &mut options)?;
        let event = options.event.as_mut().ok_or("unresolved race event")?;
        let scenery =
            super::environment::Scenery::load(root, std::mem::take(&mut event.barrier_switches))?;
        // A camera on a parallel branch is an extra road constraint. Its
        // position in SpeedTrapList does not imply checkpoint order.
        let mut guides = Vec::new();
        let mut course = Self::guided(src, graph, &guides, options.clone(), scenery)?;
        for _ in 0..course.src.speedtraps.len() {
            let missing = course.src.speedtraps.iter().find_map(|camera| {
                if guides.iter().any(|(_, g)| g == camera) {
                    return None;
                }
                let p = point(camera);
                let d = course.route.closest(p, 0., course.route.length());
                let gap = (course.route.sample(d) - p).with_y(0.).length();
                let leg = course
                    .gates
                    .partition_point(|g| g.distance < d)
                    .min(course.gates.len() - 1);
                (gap > 30.).then_some((leg, *camera))
            });
            let Some(guide) = missing else {
                break;
            };
            guides.push(guide);
            course = Self::guided(course.src, graph, &guides, options.clone(), course.scenery)?;
        }
        Ok(course)
    }
    fn guided(
        src: RaceEvent,
        graph: &Network,
        guides: &[(usize, Gate)],
        mut options: NativeRouteOptions,
        scenery: super::environment::Scenery,
    ) -> Result<Self, String> {
        let event = Event::from(&src);
        let gates = std::iter::once(&src.start)
            .chain(&src.checkpoints)
            .chain(std::iter::once(&src.finish))
            .collect::<Vec<_>>();
        let mut anchors = vec![gates[0]];
        let mut required = Vec::new();
        for (i, g) in gates.iter().skip(1).enumerate() {
            for (_, guide) in guides.iter().filter(|(leg, _)| *leg == i) {
                anchors.push(guide);
                required.push(false);
            }
            anchors.push(*g);
            required.push(true);
        }
        let panels = scenery
            .groups
            .iter()
            .flat_map(|group| {
                scenery
                    .catalog
                    .walls
                    .get(group)
                    .into_iter()
                    .flatten()
                    .map(|panel| {
                        let [a, b, _, d] = panel.wall.vertices;
                        EventBarrier {
                            start: [a[2], a[0]],
                            end: [b[2], b[0]],
                            height_span: Some([a[1].min(d[1]), a[1].max(d[1])]),
                            ..Default::default()
                        }
                    })
            })
            .collect::<Vec<_>>();
        let ((nodes, legs, fallback_legs), turns) =
            connect(graph, &anchors, &mut options, &panels)?;
        // Circuit grids are often tens of metres beyond the timing line.
        // Begin the polyline at the line and include the road back to the grid.
        let mut points = vec![nodes[0].position];
        let mut widths = vec![5.5];
        if event.mode.closed() {
            let finish = nodes.last().unwrap();
            let start = &nodes[0];
            points[0] = finish.position;
            if let Some(leg) = graph
                .route_with_native_rules(finish.lane, start.lane, &options)
                .map_err(|e| e.to_string())?
            {
                append_leg(
                    graph,
                    finish,
                    start,
                    &leg.lanes,
                    &turns,
                    &mut points,
                    &mut widths,
                );
            } else if finish.position.distance_squared(start.position) >= 0.01 {
                return Err(format!("{}: no road from finish to grid", src.name));
            }
        }
        let grid = points.len() - 1;
        let mut indices = Vec::new();
        for ((pair, leg), required) in nodes.windows(2).zip(legs).zip(required) {
            let [a, b] = [&pair[0], &pair[1]];
            append_leg(graph, a, b, &leg, &turns, &mut points, &mut widths);
            if required {
                indices.push(points.len() - 1);
            }
        }
        let mut route = Route::new(points, event.mode.closed())?;
        widths.resize(route.points.len(), 5.5);
        route.widths = widths;
        let control = |g: &Gate, d: f32| {
            let forward = route.tangent(d).with_y(0.).normalize_or_zero();
            // Large proxy volumes, raised triggers and alternate roads can
            // straddle several lanes. Time the crossing on the selected road.
            let center = route.sample(d);
            let lateral = (point(g) - center).dot(forward.cross(Vec3::Y));
            let half_width = (g.width * 0.5).max(route.width(d) + 1.5);
            let slack = (half_width - route.width(d) - 0.5).max(0.);
            Control {
                point: center + forward.cross(Vec3::Y) * lateral.clamp(-slack, slack),
                forward,
                half_width,
                distance: d,
                bonus: g.bonus_s,
            }
        };
        let gates = gates[1..]
            .iter()
            .zip(indices)
            .map(|(g, i)| control(g, route.distances[i]))
            .collect();
        let mut cameras: Vec<_> = src
            .speedtraps
            .iter()
            .map(|g| control(g, route.closest(point(g), 0., route.length())))
            .collect();
        cameras.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        let grid_distance = route.distances[grid];
        Ok(Self {
            event,
            scenery,
            src,
            route,
            gates,
            cameras,
            fallback_legs,
            grid_distance,
        })
    }
    pub(crate) fn supported_grid(
        &self,
        slot: usize,
        world: &nfsmw_vehicle::CollisionWorld,
    ) -> (Vec3, f32) {
        Self::supported(self.grid(slot), world)
    }
    pub(crate) fn supported(
        (p, yaw): (Vec3, f32),
        world: &nfsmw_vehicle::CollisionWorld,
    ) -> (Vec3, f32) {
        // A grid marker can sit just above a bank or a ramp. Only search
        // here during initial placement. Recovery never edits a live pose.
        let right = nfsmw_vehicle::right(yaw);
        let forward = nfsmw_vehicle::forward(yaw);
        for side in [0., -1., 1., -2., 2., -3.5, 3.5, -5., 5.] {
            for shift in [0., -0.75, 0.75] {
                let q = p + side * right + shift * forward;
                if let Some(y) = world
                    .ground_height(q, 4., 5.)
                    .or_else(|| world.ground_height(q, 8., 8.))
                {
                    let at = q.with_y(y + 0.3);
                    if nfsmw_vehicle::Vehicle::spawn(world, at, yaw).is_ok() {
                        return (at, yaw);
                    }
                }
            }
        }
        (p, yaw)
    }
    pub(crate) fn grid(&self, slot: usize) -> (Vec3, f32) {
        if let Some(Some(marker)) = slot
            .checked_sub(1)
            .and_then(|i| self.src.opponent_starts.get(i))
        {
            let dir = heading(marker);
            return (point(marker), (-dir.x).atan2(-dir.z));
        }
        let dir = heading(&self.src.start);
        let yaw = (-dir.x).atan2(-dir.z);
        let right = dir.cross(Vec3::Y);
        let lateral = if self.event.mode == Mode::Tollbooth {
            0.
        } else if slot % 2 == 0 {
            -1.5
        } else {
            1.5
        };
        let rear = slot as f32 * 7.;
        let origin = point(&self.src.start);
        let road = self.route.sample(self.grid_distance);
        let origin = if (origin.y - road.y).abs() > 5. {
            origin.with_y(road.y)
        } else {
            origin
        };
        (origin - dir * rear + right * lateral, yaw)
    }
}

#[test]
#[ignore = "requires NFS_MW_ROOT and local road graph"]
fn installed_routes() {
    let dir = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
    let root = Path::new(&dir);
    let graph = Network::load_installed(root).unwrap();
    let mut errors = Vec::new();
    for event in read(root).unwrap() {
        let id = event.name.clone();
        match Course::build(root, event, &graph) {
            Ok(c) => {
                if c.fallback_legs != 0 {
                    errors.push(format!("{id}: {} unrestricted legs", c.fallback_legs));
                }
                let mut options = NativeRouteOptions {
                    event_name: Some(id.clone()),
                    ..Default::default()
                };
                graph.resolve_route_event(root, &mut options).unwrap();
                let barriers = options.event.unwrap().barriers;
                for barrier in &barriers {
                    if let Some(pair) = c
                        .route
                        .points
                        .windows(2)
                        .find(|w| barrier.crosses_road(w[0], w[1]))
                    {
                        errors.push(format!(
                            "{id}: crosses group {:08x} at {:?}",
                            barrier.group, pair[0]
                        ));
                    }
                }
                let deviations = c
                    .gates
                    .iter()
                    .filter(|g| {
                        let delta = c.route.sample(g.distance) - g.point;
                        delta.with_y(0.).length() > g.half_width || delta.y.abs() >= 7.
                    })
                    .count();
                if deviations > 0
                    || c.gates.windows(2).any(|w| w[0].distance >= w[1].distance)
                    || c.gates
                        .iter()
                        .chain(&c.cameras)
                        .any(|g| g.forward.length_squared() < 0.99)
                {
                    errors.push(format!("{id}: invalid control span, direction or order"));
                }
                if let Err(reason) = super::tests::traverse(&c) {
                    errors.push(format!("{id}: {reason}"));
                }
                println!(
                    "COURSE {} {} {:.0} {:.0} {} {} {} {:.0}",
                    id,
                    c.event.laps,
                    c.route.length(),
                    c.src.length_m,
                    c.fallback_legs,
                    deviations,
                    barriers.len(),
                    c.grid_distance
                );
            }
            Err(e) => errors.push(format!("{id}: {e}")),
        }
    }
    assert!(errors.is_empty(), "{errors:?}");
}
fn append_leg(
    graph: &Network,
    a: &LanePosition,
    b: &LanePosition,
    lanes: &[u32],
    turns: &connect::Turns,
    points: &mut Vec<Vec3>,
    widths: &mut Vec<f32>,
) {
    for (i, &id) in lanes.iter().enumerate() {
        let lane = graph.lane(id).unwrap();
        let half = graph
            .pursuit_road_profile(id, 0., false)
            .map_or(5.5, |(_, edges)| {
                ((edges[1] - edges[0]) * 0.5).clamp(2.2, 10.)
            });
        let mut s = 0.;
        for pair in turns.get(&id).unwrap_or(&lane.points).windows(2) {
            let p = Vec3::from(pair[1]);
            s += p.as_dvec3().distance(Vec3::from(pair[0]).as_dvec3());
            if (i == 0 && s <= a.distance_along_m)
                || (i + 1 == lanes.len() && s >= b.distance_along_m)
            {
                continue;
            }
            if points.last().unwrap().distance_squared(p) >= 0.01 {
                points.push(p);
                widths.push(half);
            }
        }
        if i + 1 == lanes.len() && points.last().unwrap().distance_squared(b.position) >= 0.01 {
            points.push(b.position);
            widths.push(half);
        }
    }
}
