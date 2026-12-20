use crate::{npc_motion::RouteFollower, traffic_grounds::DrivingVehicle};
use glam::Vec3;
use rockport_assets::traffic_profiles::{Entry, Profile};
use rockport_world::navigation::{Network, Route};
use std::{collections::HashMap, ops::Range, sync::Arc};

pub const FIELD: &str = "traffic_population";
const CELL: f32 = 100.;
pub(crate) const OUTER: f32 = 420.;
pub(crate) const CAPACITY: usize = 12;

#[derive(Clone, Copy, Debug, serde::Deserialize, serde::Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub enabled: bool,
    pub density: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            density: 0.65,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Diagnostics {
    pub active: usize,
    pub target: usize,
    pub capacity: usize,
    pub spawned: u64,
    pub retired: u64,
    pub distant_cutoffs: u64,
    pub rejected: u64,
    pub reasons: [u64; 10],
}

pub const REJECTION_LABELS: [&str; 10] = [
    "Player clearance",
    "Vertical separation",
    "Vehicle spacing",
    "Road support",
    "Camera visibility",
    "Route",
    "Model timer",
    "Model cap",
    "No road candidates",
    "Model unavailable",
];

#[derive(Clone, Copy)]
pub(crate) enum Rejection {
    Clearance,
    Height,
    Spacing,
    Support,
    Visibility,
    Route,
    Timer,
    Cap,
    Empty,
    Unavailable,
}

impl Diagnostics {
    pub(crate) fn reject(&mut self, reason: Rejection) {
        self.rejected += 1;
        self.reasons[reason as usize] += 1;
    }
}

#[derive(Clone, Debug)]
pub struct ModelStats {
    pub name: &'static str,
    pub spawned: u64,
    pub active: usize,
    pub available: bool,
}

pub(crate) struct Slot {
    pub meshes: Range<usize>,
    pub model: usize,
}

#[derive(Clone, Copy)]
pub(crate) struct Sample {
    pub lane: u32,
    pub offset: f32,
    pub position: Vec3,
    pub yaw: f32,
}

pub(crate) struct Population {
    pub settings: Settings,
    pub stats: Diagnostics,
    pub network: Arc<Network>,
    pub models: Vec<DrivingVehicle>,
    pub slots: Vec<Slot>,
    pub model_stats: Vec<ModelStats>,
    pub model_keys: Vec<u32>,
    pub model_radii: Vec<f32>,
    pub unavailable: Vec<&'static str>,
    pub profiles: Vec<Profile>,
    pub regions: Vec<(u32, nfsmw_formats::world_visibility::Region)>,
    pub profile: usize,
    credits: Vec<f32>,
    cursor: usize,
    pub next_update: f32,
    pub(crate) roads: Arc<RoadIndex>,
    random: u32,
}

pub(crate) struct RoadIndex {
    cells: HashMap<(i32, i32), Vec<Sample>>,
    outgoing: HashMap<u32, Vec<u32>>,
}

fn cell(point: Vec3) -> (i32, i32) {
    (
        (point.x / CELL).floor() as i32,
        (point.z / CELL).floor() as i32,
    )
}

impl RoadIndex {
    pub fn new(network: &Network) -> Self {
        let mut cells = HashMap::<_, Vec<_>>::new();
        let mut outgoing = HashMap::<_, Vec<_>>::new();
        for connection in &network.data().connections {
            if connection.from_lane / 2 == connection.to_lane / 2 {
                continue;
            }
            if network
                .native_edge_rules(connection.to_lane)
                .is_some_and(|rule| {
                    rule.departure_lanes == Some(0) || rule.arrival_lanes == Some(0)
                })
            {
                continue;
            }
            outgoing
                .entry(connection.from_lane)
                .or_default()
                .push(connection.to_lane);
        }
        for lane in &network.data().lanes {
            if !outgoing.contains_key(&lane.id)
                || network.native_edge_rules(lane.id).is_some_and(|rule| {
                    rule.road.is_none()
                        || rule.departure_lanes == Some(0)
                        || rule.arrival_lanes == Some(0)
                })
            {
                continue;
            }
            let route = Route {
                lanes: vec![lane.id],
                cost: 0.,
            };
            let Some(follower) = RouteFollower::new(network, &route) else {
                continue;
            };
            let clearance = 6.;
            let mut offset = follower.length().min(24.) * 0.5;
            while offset + clearance < follower.length() {
                let Some((position, yaw)) = follower.spawn_at(offset) else {
                    break;
                };
                cells.entry(cell(position)).or_default().push(Sample {
                    lane: lane.id,
                    offset,
                    position,
                    yaw,
                });
                offset += 25.;
            }
        }
        Self { cells, outgoing }
    }

    pub fn candidates(&self, position: Vec3, radius: f32, result: &mut Vec<Sample>) {
        let (x0, z0) = cell(position - Vec3::splat(radius));
        let (x1, z1) = cell(position + Vec3::splat(radius));
        for x in x0..=x1 {
            for z in z0..=z1 {
                if let Some(samples) = self.cells.get(&(x, z)) {
                    result.extend(samples.iter().copied().filter(|sample| {
                        sample.position.distance_squared(position) <= radius * radius
                    }));
                }
            }
        }
    }

    pub fn patrol_route(&self, network: &Network, lane: u32) -> Option<RouteFollower> {
        let mut lanes = vec![lane];
        for _ in 0..6 {
            let previous = network.lane(*lanes.last()?)?;
            let end = previous.points.len() - 1;
            let heading = (Vec3::from(previous.points[end]) - Vec3::from(previous.points[end - 1]))
                .normalize_or_zero();
            let Some(next) = self.outgoing.get(&previous.id).into_iter().flatten()
                .filter_map(|id| network.lane(*id))
                .filter(|lane| !lanes.contains(&lane.id))
                .max_by(|a, b| {
                    let alignment = |lane: &rockport_world::navigation::Lane| heading.dot(
                        (Vec3::from(lane.points[1]) - Vec3::from(lane.points[0])).normalize_or_zero()
                    );
                    alignment(a).total_cmp(&alignment(b))
                })
            else { break };
            lanes.push(next.id);
        }
        RouteFollower::new(network, &Route { lanes, cost: 0. })
    }
}

impl Population {
    pub fn new(settings: Settings, network: Network) -> Self {
        let roads = Arc::new(RoadIndex::new(&network));
        Self {
            settings,
            network: Arc::new(network),
            models: Vec::new(),
            slots: Vec::new(),
            model_stats: Vec::new(),
            model_keys: Vec::new(),
            model_radii: Vec::new(),
            unavailable: Vec::new(),
            profiles: Vec::new(),
            regions: Vec::new(),
            profile: usize::MAX,
            credits: Vec::new(),
            cursor: 0,
            next_update: 0.,
            stats: Diagnostics::default(),
            roads,
            random: 0x7250_1977,
        }
    }

    pub fn profile_name(&self) -> &str {
        self.profiles
            .get(self.profile)
            .map_or("Waiting for road", |profile| &profile.name)
    }

    pub fn update_profile(&mut self, position: Vec3, dt: f32) {
        let point = [position.x, -position.z];
        let key = self
            .regions
            .iter()
            .find_map(|(key, polygon)| polygon.contains(point).then_some(*key));
        let index = key
            .and_then(|key| self.profiles.iter().position(|profile| profile.key == key))
            .or_else(|| self.profiles.get(self.profile).map(|_| self.profile))
            .or_else(|| {
                self.profiles
                    .iter()
                    .position(|profile| profile.name == "default")
            })
            .expect("validated default traffic profile");
        if self.profile != index {
            self.profile = index;
            self.cursor = 0;
            self.credits.clear();
            for row in 0..self.profiles[index].entries.len() {
                let phase = self.roll(65536) as f32 / 65536.;
                self.credits
                    .push(phase * self.profiles[index].entries[row].interval);
            }
        }
        // Data samples used by the native spawn-credit updater at 0x439bf0.
        const RATES: [f32; 11] = [0., 0.05, 0.1, 0.125, 0.2, 0.4, 0.6, 1., 3., 5., 8.];
        let sample = self.settings.density * 10.;
        let low = sample as usize;
        let rate = RATES[low] + (RATES[(low + 1).min(10)] - RATES[low]) * sample.fract();
        for credit in &mut self.credits {
            *credit += rate * dt;
        }
    }

    pub fn select(&mut self) -> Result<(usize, usize), Rejection> {
        let rows = &self.profiles[self.profile].entries;
        let mut reason = Rejection::Timer;
        for _ in 0..rows.len() {
            let row = self.cursor % rows.len();
            self.cursor = (row + 1) % rows.len();
            let entry = &rows[row];
            if entry.interval <= 0. || self.credits[row] <= entry.interval {
                continue;
            }
            let Some(model) = self.model_keys.iter().position(|&key| key == entry.model) else {
                reason = Rejection::Unavailable;
                continue;
            };
            if self.model_stats[model].active >= model_cap(entry) {
                reason = Rejection::Cap;
                continue;
            }
            return Ok((row, model));
        }
        Err(reason)
    }

    pub fn admitted(&mut self, row: usize, model: usize) {
        let key = self.profiles[self.profile].entries[row].model;
        for (entry, credit) in self.profiles[self.profile]
            .entries
            .iter()
            .zip(&mut self.credits)
        {
            if entry.model == key {
                *credit = 0.;
            }
        }
        self.model_stats[model].spawned += 1;
        self.model_stats[model].active += 1;
    }

    pub fn roll(&mut self, limit: usize) -> usize {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 17;
        self.random ^= self.random << 5;
        self.random as usize % limit
    }

    pub fn candidates(&self, position: Vec3, radius: f32, result: &mut Vec<Sample>) {
        self.roads.candidates(position, radius, result);
    }

    pub fn corridor_candidates(
        &self,
        candidates: &[Sample],
        position: Vec3,
        clearance: f32,
    ) -> Vec<Sample> {
        let nearest = candidates
            .iter()
            .filter(|sample| sample.position.distance_squared(position) <= 35. * 35.)
            .min_by(|a, b| {
                a.position
                    .distance_squared(position)
                    .total_cmp(&b.position.distance_squared(position))
            });
        let Some(road) = nearest
            .and_then(|sample| self.network.native_edge_rules(sample.lane))
            .filter(|rules| rules.departure_lanes.unwrap_or(0) >= 2)
            .and_then(|rules| rules.road)
        else {
            return Vec::new();
        };
        candidates
            .iter()
            .copied()
            .filter(|sample| {
                sample.position.distance_squared(position) >= clearance * clearance
                    && self
                        .network
                        .native_edge_rules(sample.lane)
                        .is_some_and(|rule| rule.road == Some(road))
            })
            .collect()
    }

    fn plan(&mut self, lane: u32, stranded: bool) -> Vec<u32> {
        let mut lanes = vec![lane];
        for _ in 0..32 {
            let from = *lanes.last().unwrap();
            let Some(next) = self.roads.outgoing.get(&from) else {
                break;
            };
            // Randomize comparable exits only. Never force a reversal just
            // because the straight continuation closes a loop.
            let index = self.roll(next.len());
            let next = &self.roads.outgoing[&from];
            let mut best = None;
            for &id in next[index..].iter().chain(&next[..index]) {
                let Some(dot) = alignment(&self.network, from, id) else { continue };
                if dot < -0.5 && !(stranded && lanes.len() == 1) {
                    continue;
                }
                if best.is_none_or(|(_, score)| dot > score + 0.08 || (score < -0.5 && dot >= -0.5)) {
                    best = Some((id, dot));
                }
            }
            let Some((lane, _)) = best else { break };
            if lanes.contains(&lane) {
                break;
            }
            lanes.push(lane);
        }
        lanes
    }

    pub fn extend(&mut self, route: &mut RouteFollower, stranded: bool) -> bool {
        let lanes = self.plan(route.terminal(), stranded);
        lanes.len() > 1 && route.append(&self.network, &lanes[1..])
    }

    pub fn route(&mut self, lane: u32) -> Option<RouteFollower> {
        let lanes = self.plan(lane, false);
        RouteFollower::new(&self.network, &Route { lanes, cost: 0. })
    }
}

pub(crate) fn alignment(network: &Network, from: u32, to: u32) -> Option<f32> {
    let a = network.lane(from)?;
    let b = network.lane(to)?;
    if a.to != b.from || from / 2 == to / 2 {
        return None;
    }
    let end = Vec3::from(*a.points.last()?);
    let incoming = a.points.iter().rev()
        .find_map(|&p| (end - Vec3::from(p)).with_y(0.).try_normalize())?;
    // Junction connectors can begin tangent to the carriageway yet end
    // facing the opposite direction (e.g. 5366 -> 5374). Compare the
    // entire connector. A long road may bend naturally after the junction.
    let connector = network.native_edge_rules(to).is_some_and(|rule| rule.road.is_none());
    let mut scores = b.points.windows(2).filter_map(|pair| {
        let tangent = (Vec3::from(pair[1]) - Vec3::from(pair[0])).with_y(0.);
        Some(incoming.dot(tangent.try_normalize()?))
    });
    if connector { scores.reduce(f32::min) } else { scores.next() }
}

pub(crate) fn model_cap(entry: &Entry) -> usize {
    let absolute = if entry.limit == 0 {
        CAPACITY
    } else {
        entry.limit
    };
    let proportional = if entry.percent == 0 {
        CAPACITY
    } else {
        (CAPACITY * entry.percent / 100).max(1)
    };
    absolute.min(proportional).min(CAPACITY)
}

#[test]
#[ignore = "requires installed Rockport via NFS_MW_ROOT"]
fn installed_m79_continuations() {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut population = Population::new(Settings::default(), Network::load_installed(&root).unwrap());
    for (from, to) in [(5405, 5420), (5366, 5374), (3783, 2064), (12311, 6157)] {
        assert!(alignment(&population.network, from, to).unwrap() < -0.5);
        assert_ne!(population.plan(from, false).get(1), Some(&to));
    }
    population.random = 0x7250_1977;
    let mut origins: Vec<_> = population.roads.outgoing.keys().copied().collect();
    origins.sort_unstable();
    let mut old_sharp = 0;
    let mut new_sharp = 0;
    let mut transitions = 0;
    let mut extensions = 0;
    let mut junctions = 0;
    let mut turns = 0;
    let mut recovery = 0;
    for &from in &origins {
        let exits = &population.roads.outgoing[&from];
        junctions += usize::from(exits.len() > 1);
        let mut legacy = vec![from];
        let seed = population.random;
        for _ in 0..32 {
            let id = legacy.last().unwrap();
            let Some(count) = population.roads.outgoing.get(id).map(Vec::len) else { break };
            let index = population.roll(count);
            let exits = &population.roads.outgoing[id];
            let Some(&next) = exits[index..].iter().chain(&exits[..index])
                .find(|lane| !legacy.contains(lane)) else { break };
            old_sharp += usize::from(alignment(&population.network, *id, next).is_some_and(|d| d < -0.5));
            legacy.push(next);
        }
        population.random = seed;
        let plan = population.plan(from, false);
        for pair in plan.windows(2) {
            let dot = alignment(&population.network, pair[0], pair[1]).unwrap();
            transitions += 1;
            turns += usize::from(dot < 0.5);
            new_sharp += usize::from(dot < -0.5);
        }
        if plan.len() == 1 {
            recovery += usize::from(population.plan(from, true).len() > 1);
            continue;
        }
        let Some(mut route) = RouteFollower::new(&population.network, &Route {
            lanes: plan[..2].to_vec(), cost: 0.,
        }) else { continue };
        let length = route.length();
        let point = route.spawn_at(length * 0.8).unwrap().0;
        let _ = route.target(point, 10., 2.);
        let committed = route.points().to_vec();
        if population.extend(&mut route, false) {
            assert!(route.points().starts_with(&committed));
            extensions += 1;
        }
    }
    eprintln!("origins={},junctions={junctions},legacy_over120={old_sharp},over120={new_sharp},transitions={transitions},turns_over60={turns},extensions={extensions},recovery_only={recovery}", origins.len());
    assert!(transitions > 1000 && extensions > 100 && turns > 0);
    assert_eq!(new_sharp, 0);
}
