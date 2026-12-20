//! Roadblocks use ordinary police bodies, contact resolution and patrol lights.
//! The blocking assignment is temporary. Once released the cruiser rejoins the
//! pursuit without teleporting or switching collision shapes.
use super::{PoliceCar, PoliceReserve, PoliceScenario, TrafficCar};
use crate::{
    police_prediction::Forecast,
    pursuit_director::{Phase, Random},
};
use glam::Vec3;
use nfsmw_render::{MeshTransform, Scene};
use nfsmw_vehicle::{CollisionWorld, Vehicle};
use rockport_world::navigation::Network;

#[path = "police_block/strip.rs"]
mod strip;

pub(super) struct Roadblock {
    mesh: usize,
    request_in: f32,
    moving_for: f32,
    pending: Option<Request>,
    random: Random,
    active: Option<Site>,
    // A released cruiser can join the pursuit in view. Return the slot
    // only after it drops behind, out of sight and out of contact range.
    leases: Vec<usize>,
}

struct Request {
    spikes: bool,
    mirror: bool,
}

struct Site {
    origin: Vec3,
    direction: Vec3,
    vehicles: Vec<(usize, Vec3)>,
    strip: Option<strip::Strip>,
    age: f32,
    off_route: f32,
    width: f32,
    clean: bool,
}

impl Roadblock {
    pub(super) fn load(scene: &mut Scene) -> Self {
        let mesh = scene.meshes.len();
        scene.meshes.push(strip::mesh());
        Self::new(mesh)
    }

    fn new(mesh: usize) -> Self {
        Self {
            mesh,
            // Allow the first route projection to settle before dispatch.
            request_in: 3.,
            moving_for: 0.,
            pending: None,
            random: Random(48),
            active: None,
            leases: Vec::new(),
        }
    }

    pub(super) fn reset(&mut self) {
        *self = Self::new(self.mesh);
    }

    pub(super) fn clear(&mut self) {
        let seed = self.random.0;
        self.reset();
        self.random.0 = seed;
    }

    pub(super) fn site(&self) -> Option<Vec3> {
        self.active
            .as_ref()
            .filter(|s| !s.vehicles.is_empty() || s.strip.is_some())
            .map(|s| s.origin)
    }

    pub(super) fn has_spikes(&self) -> bool {
        self.active
            .as_ref()
            .is_some_and(|site| site.strip.is_some())
    }

    pub(super) fn holding(&self, slot: usize) -> bool {
        self.active
            .as_ref()
            .is_some_and(|site| site.vehicles.iter().any(|&(id, _)| id == slot))
    }

    pub(super) fn leased(&self, slot: usize) -> bool {
        self.leases.contains(&slot)
    }

    pub(super) fn contact(&mut self, slot: usize) {
        if self.holding(slot) {
            if let Some(site) = &mut self.active {
                site.clean = false;
            }
        }
    }

    pub(super) fn frame(&self, transforms: &mut Vec<MeshTransform>, _elapsed: f32) {
        if let Some(strip) = self.active.as_ref().and_then(|s| s.strip.as_ref()) {
            transforms.push(MeshTransform {
                mesh_index: self.mesh,
                matrix: strip.pose.to_cols_array_2d(),
            });
        }
    }
}

pub(super) struct Camera {
    pub(super) eye: Vec3,
    pub(super) forward: Vec3,
}

impl Camera {
    fn hidden(&self, world: &CollisionWorld, point: Vec3) -> bool {
        let delta = point - self.eye;
        delta.dot(self.forward) < delta.length() * 0.20
            || !crate::police_spawn::visible(world, self.eye, point)
    }

    pub(super) fn hidden_car(&self, world: &CollisionWorld, position: Vec3, nose: Vec3) -> bool {
        [-2.5, 0., 2.5]
            .into_iter()
            .all(|x| self.hidden(world, position + nose * x + Vec3::Y * 1.6))
    }
}

impl Site {
    fn dodge(&mut self, player: Vec3) -> Option<bool> {
        let offset = player - self.origin;
        let travel = offset.dot(self.direction);
        if travel <= 12. || !std::mem::take(&mut self.clean) {
            return None;
        }
        // Don't credit a route change, a teleport or another deck.
        (travel < 16.
            && offset.y.abs() < 4.
            && self.off_route < 1.
            && offset.dot(self.direction.cross(Vec3::Y)).abs() <= self.width * 0.5 + 2.)
            .then_some(self.strip.is_some())
    }

    // A brief change in the most likely exit shouldn't disband a block.
    // Only abandon a route on sustained evidence from a fresh observation.
    fn follow_route(&mut self, dt: f32, player: Vec3, forecast: &Forecast) {
        let distance = player.distance(self.origin);
        let changed = distance > 40.
            && forecast.speed > 8.
            && forecast.confidence > 0.35
            && !(0..=12).any(|step| {
                let ahead = distance - 20. + 15. * step as f32;
                forecast
                    .ahead(ahead)
                    .is_some_and(|sample| self.origin.distance_squared(sample.position) < 23. * 23.)
            });
        self.off_route = if changed { self.off_route + dt } else { 0. };
    }

    fn advance(
        &mut self,
        dt: f32,
        player: &mut Vehicle,
        cars: &[PoliceCar],
        world: &CollisionWorld,
        camera: &Camera,
    ) -> bool {
        self.age += dt;
        let offset = player.state.position - self.origin;
        let passed = offset.dot(self.direction) > 12.;
        let departed = passed
            || self.off_route > 1.0
            || self.age > 30.
            || offset.length_squared() > 380. * 380.;
        if departed {
            self.vehicles.clear();
        } else {
            self.vehicles.retain(|&(slot, start)| {
                cars.iter().any(|car| {
                    car.slot == slot
                        && car.patrol.status.damage < 1.
                        && !car.controller.lost_support
                        && (self.age < 0.35 || car.vehicle.telemetry.grounded)
                        && world.resident_at(car.vehicle.state.position)
                        && car.vehicle.state.position.distance_squared(start) < 3. * 3.
                        && car.vehicle.state.speed.abs() < 3.
                })
            });
        }
        if let Some(strip) = &mut self.strip {
            if strip.apply(player) {
                self.clean = false;
            }
            let point = strip.pose.w_axis.truncate();
            if (departed || self.vehicles.is_empty())
                && offset.length_squared() > 20. * 20.
                && camera.hidden_car(world, point, self.direction.cross(Vec3::Y))
            {
                self.strip = None;
            }
        }
        !self.vehicles.is_empty() || self.strip.is_some()
    }
}

struct Placement<'a> {
    network: &'a Network,
    world: &'a CollisionWorld,
    camera: &'a Camera,
    traffic: &'a [TrafficCar],
    cars: &'a [PoliceCar],
    player: Vec3,
    high_heat: bool,
}

struct Layout {
    origin: Vec3,
    width: f32,
    direction: Vec3,
    positions: Vec<Vec3>,
    strip: Option<strip::Strip>,
}

impl Placement<'_> {
    fn layout(
        &self,
        forecast: &Forecast,
        ahead: f32,
        request: &Request,
        available: usize,
    ) -> Option<Layout> {
        let sample = forecast.ahead(ahead)?;
        let origin = sample.position;
        let direction = sample.direction.with_y(0.).try_normalize()?;
        let side = direction.cross(Vec3::Y);
        if sample.confidence < 0.35
            || sample.eta < 3.0
            || origin.distance_squared(self.player) < 110. * 110.
            || !self.world.resident_at(origin)
            || !self.camera.hidden(self.world, origin + Vec3::Y * 1.5)
            || forecast.ahead(ahead - 8.)?.direction.dot(direction) < 0.94
            || forecast.ahead(ahead + 8.)?.direction.dot(direction) < 0.94
        {
            return None;
        }
        let (_, [left, right]) =
            self.network
                .pursuit_road_profile(sample.lane, 0., self.high_heat)?;
        let width = right - left;
        let (offsets, strip_offset) = cross_section(width, available, request)?;
        let middle = origin + side * ((left + right) * 0.5);
        let mut positions = Vec::with_capacity(offsets.len());
        for (index, offset) in offsets.into_iter().enumerate() {
            // Outer cars sit one car width downstream on broad roads. Keep
            // the clear lane straight through both rows.
            let setback = if index >= 2 { 3.5 } else { 0. };
            let p = middle + side * offset + direction * setback;
            let p = p.with_y(self.world.ground_height(p, 2., 3.)?);
            if !self.world.resident_at(p)
                || self
                    .cars
                    .iter()
                    .any(|car| car.vehicle.state.position.distance_squared(p) < 9. * 9.)
                || self
                    .traffic
                    .iter()
                    .any(|car| car.state.position.distance_squared(p) < 11. * 11.)
                || self
                    .world
                    .wall_segment_hit(p - side * 2.7 + Vec3::Y, p + side * 2.7 + Vec3::Y)
                    .is_some()
                || !self.camera.hidden_car(self.world, p, side)
            {
                return None;
            }
            positions.push(p);
        }
        let strip = if let Some(offset) = strip_offset {
            let p = middle + side * offset;
            if !self.camera.hidden(self.world, p + Vec3::Y * 0.3)
                || !self.camera.hidden_car(self.world, p, side)
                || self
                    .traffic
                    .iter()
                    .any(|car| car.state.position.distance_squared(p) < 11. * 11.)
            {
                return None;
            }
            Some(strip::Strip::place(self.world, p, side)?)
        } else {
            None
        };
        Some(Layout {
            origin: middle,
            width,
            direction,
            positions,
            strip,
        })
    }
}

// Only deploy where the packed road group has room for a drivable gap.
// Keep one side of the opening free, including when the strip is active.
fn cross_section(
    width: f32,
    available: usize,
    request: &Request,
) -> Option<(Vec<f32>, Option<f32>)> {
    const SLOT: f32 = 5.5;
    const GAP: f32 = 3.15;
    let mirror = if request.mirror { -1. } else { 1. };
    let spiked = request.spikes;
    let free = GAP + if spiked { 3.6 } else { 0. };
    let count = (((width - free) / SLOT).floor() as usize)
        .min(available)
        .min(4);
    if count == 0 {
        return None;
    }
    let span = (count as f32 * SLOT + free).min(width);
    // Alternate sides from the opening out. Odd-sized layouts leave the
    // extra car on the side selected for this request.
    let opening = -span * 0.5 + count.div_ceil(2) as f32 * SLOT;
    let mut slots = Vec::with_capacity(count);
    for i in 0..count {
        let distance = ((i / 2) as f32 + 0.5) * SLOT;
        let offset = if i % 2 == 0 {
            opening - distance
        } else {
            opening + free + distance
        };
        slots.push(mirror * offset);
    }
    Some((slots, spiked.then_some(mirror * (opening + 1.8))))
}

impl PoliceScenario {
    pub(super) fn update_block(
        &mut self,
        dt: f32,
        player: &mut Vehicle,
        world: &CollisionWorld,
        allow_placement: bool,
        traffic: &[TrafficCar],
        camera_eye: Vec3,
        camera_target: Vec3,
    ) {
        let (Some(block), Some(director)) = (&mut self.block, &mut self.director) else {
            return;
        };
        let camera = Camera {
            eye: camera_eye,
            forward: (camera_target - camera_eye).normalize_or_zero(),
        };
        let forecast = &self.predictor.forecast;
        // Held and recently released units are temporary. There can only
        // be one deployment per slot, even with a full ground pursuit.
        for lease in (0..block.leases.len()).rev() {
            let slot = block.leases[lease];
            if block.holding(slot) {
                continue;
            }
            let Some(index) = self.cars.iter().position(|car| car.slot == slot) else {
                block.leases.swap_remove(lease);
                continue;
            };
            let car = &self.cars[index];
            let state = car.vehicle.state;
            if state.position.distance_squared(player.state.position) > 80. * 80.
                && camera.hidden_car(world, state.position, nfsmw_vehicle::forward(state.yaw))
            {
                let destroyed = car.patrol.status.damage >= 1.;
                director.policy.retire(destroyed);
                director.return_to_reserve(self.cars.remove(index));
                block.leases.swap_remove(lease);
                self.tactical_tick = 0.;
            }
        }
        if let Some(site) = &mut block.active {
            if allow_placement {
                site.follow_route(dt, player.state.position, forecast);
            } else {
                site.off_route = 0.;
            }
            let held = site.vehicles.len();
            if let Some(spikes) = site.dodge(player.state.position) {
                if let Some(dispatch) = &mut self.dispatch {
                    dispatch.career.dodged(spikes);
                }
            }
            let alive = site.advance(dt, player, &self.cars, world, &camera);
            if held != site.vehicles.len() {
                self.tactical_tick = 0.;
            }
            if !alive {
                block.active = None;
                block.request_in = 12.;
            }
            return;
        }
        let profile = director.policy.profile();
        if !allow_placement
            || director.specials.wave_approaching()
            || director.policy.phase() != Phase::Chase
            || self.target.is_some()
            || profile.roadblock_probability <= 0.
        {
            block.pending = None;
            block.moving_for = 0.;
            return;
        }
        block.request_in -= dt;
        if forecast.speed < 14. || forecast.reversing || forecast.braking {
            block.moving_for = 0.;
            return;
        }
        block.moving_for += dt;
        let capacity = match director.policy.heat() {
            1..=3 => 2,
            4 => 3,
            _ => 4,
        };
        if block.moving_for < 1.
            || block.request_in > 0.
            || director.reserve.is_empty()
            || block.leases.len() >= capacity
        {
            return;
        }
        let ambient = self.dispatch.is_some();
        // An arrival already dispatched for this chase has first claim
        // on its model, including on two-car Testing Grounds rosters.
        let queued = director
            .policy
            .status(self.cars.len(), director.reserve.len())
            .arrival_in
            .and_then(|_| director.reserve_index(ambient));
        if queued.is_some() && director.reserve.len() == 1 {
            return;
        }

        // Draw only once per opportunity. A successful request survives
        // geometry misses and is checked against the latest route each retry.
        if block.pending.is_none() {
            if block.random.sample(100.) >= profile.roadblock_probability {
                block.request_in = 6.;
                return;
            }
            block.pending = Some(Request {
                spikes: block.random.sample(100.) < profile.roadblock_spike_chance,
                mirror: block.random.sample(1.) < 0.5,
            });
        }
        block.request_in = 0.5;
        let request = block.pending.as_ref().unwrap();
        let placement = Placement {
            network: &self.network,
            camera: &camera,
            world,
            traffic,
            player: player.state.position,
            cars: &self.cars,
            high_heat: director.policy.heat() >= 3,
        };
        let mut available: Vec<_> = (0..director.reserve.len())
            .rev()
            .filter(|&i| Some(i) != queued)
            .collect();
        if ambient {
            // Ambient slots are created in heat order. Prefer this tier,
            // then the strongest previous tier with a free car.
            let end = director
                .policy
                .fleets()
                .take(usize::from(director.policy.heat()))
                .map(|row| row.limit as usize)
                .sum::<usize>();
            available.retain(|&i| director.reserve[i].slot < end);
            available.sort_unstable_by_key(|&i| std::cmp::Reverse(director.reserve[i].slot));
        }
        available.truncate(capacity - block.leases.len());
        // Make all vehicles first. A failed wheel support check must not
        // consume a slot or leave an invisible obstacle in the simulation.
        let first = (forecast.speed * 4.5).clamp(135., 245.);
        let plain = Request {
            spikes: false,
            mirror: request.mirror,
        };
        let prepared = std::iter::once(request)
            .chain(request.spikes.then_some(&plain))
            .find_map(|request| {
                [0., 24., -20., 48., 72., 96., 120.]
                    .into_iter()
                    .find_map(|extra| {
                        let layout =
                            placement.layout(forecast, first + extra, request, available.len())?;
                        let mut cars = Vec::with_capacity(layout.positions.len());
                        for (i, &pos) in layout.positions.iter().enumerate() {
                            let index = available[i];
                            let unit = director.reserve[index].patrol.status.unit;
                            let nose = layout.direction.cross(Vec3::Y)
                                * if (i % 2 == 0) != request.mirror {
                                    1.
                                } else {
                                    -1.
                                };
                            let yaw = (-nose.x).atan2(-nose.z);
                            let vehicle = unit
                                .vehicle(world, (pos, yaw), director.handling.clone())
                                .ok()?;
                            cars.push((index, vehicle));
                        }
                        Some((layout, cars))
                    })
            });
        let Some((layout, mut cars)) = prepared else {
            return;
        };
        cars.sort_unstable_by_key(|(i, _)| std::cmp::Reverse(*i));
        let mut vehicles = Vec::with_capacity(cars.len());
        for (i, vehicle) in cars {
            let PoliceReserve {
                slot,
                parts,
                mut patrol,
            } = director.reserve.remove(i);
            vehicles.push((slot, vehicle.state.position));
            block.leases.push(slot);
            patrol.status.lights = true;
            self.cars.push(PoliceCar {
                slot,
                parts,
                patrol,
                vehicle,
                previous: None,
                controller: crate::police_driving::Controller::staggered(slot),
            });
        }
        block.active = Some(Site {
            origin: layout.origin,
            direction: layout.direction,
            vehicles,
            strip: layout.strip,
            age: 0.,
            off_route: 0.,
            width: layout.width,
            clean: true,
        });
        block.pending = None;
        block.moving_for = 0.;
        self.tactical_tick = 0.;
    }
}

#[test]
fn only_a_drive_reset_restarts_the_rolls() {
    let mut block = Roadblock::new(2);
    let first = block.random.sample(100.);
    block.clear();
    assert_ne!(block.random.sample(100.), first);
    block.reset();
    assert_eq!(block.random.sample(100.), first);
}

#[test]
fn credit_one_clean_pass_on_the_correct_road() {
    let mut site = Site {
        origin: Vec3::ZERO,
        direction: Vec3::Z,
        width: 15.,
        vehicles: Vec::new(),
        strip: None,
        age: 0.,
        off_route: 0.,
        clean: true,
    };
    assert_eq!(site.dodge(Vec3::Z), None);
    assert_eq!(site.dodge(Vec3::Z * 13.), Some(false));
    assert_eq!(site.dodge(Vec3::Z * 13.), None);
    for offset in [Vec3::Y * 5., Vec3::X * 12., Vec3::Z * 30.] {
        site.clean = true;
        assert_eq!(site.dodge(Vec3::Z * 13. + offset), None);
    }
}

#[test]
fn wide_blocks_keep_the_open_lane_clear_in_both_rows() {
    for n in 1..=4 {
        for mirror in [true, false] {
            let width = 6.75 + 5.5 * n as f32;
            let (cars, strip) = cross_section(
                width,
                6,
                &Request {
                    spikes: true,
                    mirror,
                },
            )
            .unwrap();
            let strip = strip.unwrap();
            let gap = strip + if mirror { -3.375 } else { 3.375 };
            assert_eq!(cars.len(), n);
            for (i, &car) in cars.iter().enumerate() {
                assert!(car.abs() + 2.75 <= width / 2.);
                assert!((car - strip).abs() >= 2.75 + 1.8 - 1e-5);
                assert!((car - gap).abs() >= 2.75 + 1.575 - 1e-5);
                assert!(cars[..i].iter().all(|x| (*x - car).abs() >= 5.5));
            }
        }
    }
}

#[test]
fn layouts_require_reserves_and_leave_a_gap() {
    let request = Request {
        spikes: true,
        mirror: false,
    };
    assert!(cross_section(8., 2, &request).is_none());
    assert!(cross_section(19., 0, &request).is_none());
    let (cars, strip) = cross_section(19., 2, &request).unwrap();
    let x = strip.unwrap();
    assert_eq!(cars.len(), 2);
    assert!(x - cars[0] > 2.6 + 1.65);
    assert!(cars[1] - x > 2.6 + 1.65 + 3.);
    let (mirrored, other) = cross_section(
        19.,
        2,
        &Request {
            mirror: true,
            ..request
        },
    )
    .unwrap();
    assert_eq!(mirrored, vec![-cars[0], -cars[1]]);
    assert_eq!(other, Some(-x));
    let (one, strip) = cross_section(13., 1, &request).unwrap();
    assert_eq!(one.len(), 1);
    assert!(strip.is_some());
}

#[test]
#[ignore = "requires NFS_MW_ROOT"]
fn installed_block_and_native_tire_contacts() -> Result<(), Box<dyn std::error::Error>> {
    use nfsmw_vehicle::{forward, Input, FIXED_DT};
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = rockport_document::Document::default();
    document.project.world_profile = rockport_document::SceneKind::PursuitTestingGrounds
        .profile()
        .into();
    document.project.extra.insert(crate::police_driving::FIELD.into(), serde_json::json!({
        "lane": 10068, "speed_kmh": 65., "units": ["COPMIDSIZE", "COPGTO", "COPGHOST"], "initial_heat": 5,
    }));
    let catalog = rockport_assets::catalog::Catalog {
        entries: Vec::new(),
    };
    let mut play = crate::project::prepare(&root, &document, &catalog)?;
    let drive = &mut play.driver;
    let start = drive.vehicle.state;
    let nose = forward(start.yaw);
    let mut strip = strip::Strip::place(
        &drive.world,
        start.position + nose * 6.,
        nose.cross(Vec3::Y),
    )
    .unwrap();
    for _ in 0..(1. / FIXED_DT) as usize {
        drive
            .vehicle
            .step(Default::default(), FIXED_DT, &drive.world);
        strip.apply(&mut drive.vehicle);
    }
    assert_eq!(drive.vehicle.punctured_tires(), [true; 4]);
    let brake = |car: &mut Vehicle| {
        for _ in 0..(0.45 / FIXED_DT) as usize {
            car.step(
                Input {
                    brake: 1.,
                    ..Default::default()
                },
                FIXED_DT,
                &drive.world,
            );
        }
        car.state.speed
    };
    let flat = brake(&mut drive.vehicle);
    drive.vehicle.reset();
    assert_eq!(drive.vehicle.punctured_tires(), [false; 4]);
    for _ in 0..(1. / FIXED_DT) as usize {
        drive
            .vehicle
            .step(Default::default(), FIXED_DT, &drive.world);
    }
    let intact = brake(&mut drive.vehicle);
    assert!(
        flat > intact + 0.2,
        "braking on flat tires: {flat}, intact: {intact}"
    );
    drive.vehicle.reset();
    let scenario = drive.police_scenario.as_mut().unwrap();
    scenario.predictor.update(&scenario.network, start, 0.125);
    let mut transforms = Vec::new();
    scenario.block.as_ref().unwrap().frame(&mut transforms, 0.);
    assert!(transforms.is_empty());
    let eye = start.position + Vec3::Y * 2.;
    let speed = scenario.predictor.forecast.speed;
    scenario.predictor.forecast.speed = 8.4;
    scenario.update_block(
        3.1,
        &mut drive.vehicle,
        &drive.world,
        true,
        &[],
        eye,
        eye + nose,
    );
    assert!(scenario.block.as_ref().unwrap().site().is_none());
    scenario.predictor.forecast.speed = speed;
    scenario.update_block(
        0.8,
        &mut drive.vehicle,
        &drive.world,
        true,
        &[],
        eye,
        eye + nose,
    );
    assert!(scenario.block.as_ref().unwrap().site().is_none());
    let director = scenario.director.as_mut().unwrap();
    director.policy.request(1, 2);
    let reserved = director.reserve.last().unwrap().slot;
    scenario.update_block(
        0.3,
        &mut drive.vehicle,
        &drive.world,
        true,
        &[],
        eye,
        eye + nose,
    );
    let block = scenario.block.as_ref().unwrap();
    assert!(block.site().is_some());
    assert!(block.has_spikes());
    block.frame(&mut transforms, 0.);
    assert_eq!(transforms.len(), 1);
    assert!(!block.holding(0));
    assert!(!block.leased(reserved));
    assert!(scenario.cars.len() > 1);
    assert!(scenario.cars.iter().skip(1).all(|c| block.holding(c.slot)));
    for _ in 0..(1. / FIXED_DT) as usize {
        for car in scenario.cars.iter_mut().skip(1) {
            car.vehicle.step(
                Input {
                    brake: 1.,
                    ..Default::default()
                },
                FIXED_DT,
                &drive.world,
            );
        }
        scenario.update_block(
            FIXED_DT,
            &mut drive.vehicle,
            &drive.world,
            true,
            &[],
            eye,
            eye + nose,
        );
    }
    let site = scenario.block.as_ref().unwrap().active.as_ref().unwrap();
    assert!(!site.vehicles.is_empty());
    drive.vehicle.state.position = site.origin + site.direction * 26.;
    let direction = site.direction;
    let eye = drive.vehicle.state.position + Vec3::Y * 2.;
    scenario.update_block(
        FIXED_DT,
        &mut drive.vehicle,
        &drive.world,
        true,
        &[],
        eye,
        eye + direction,
    );
    assert!(scenario.block.as_ref().unwrap().site().is_none());
    assert!(scenario.cars.len() > 1);
    drive.vehicle.state.position += direction * 85.;
    let eye = drive.vehicle.state.position + Vec3::Y * 2.;
    scenario.update_block(
        FIXED_DT,
        &mut drive.vehicle,
        &drive.world,
        true,
        &[],
        eye,
        eye + direction,
    );
    assert_eq!(scenario.cars.len(), 1);
    assert_eq!(scenario.director.as_ref().unwrap().reserve.len(), 2);

    // Exercise the installed ambient roster on the same known hill crest
    // with all of the current pursuit tier's models already assigned.
    drive.vehicle.reset();
    drive.police_scenario = None;
    drive.configure_ambient_police(&root, &mut play.scene)?;
    for _ in 1..5 {
        drive.force_heat_escalation();
    }
    let scenario = drive.police_scenario.as_mut().unwrap();
    scenario.predictor.update(&scenario.network, start, 0.125);
    let director = scenario.director.as_mut().unwrap();
    while let Some(index) = director.reserve_index(true) {
        director.reserve.remove(index);
    }
    let count = director.reserve.len();
    let eye = start.position + Vec3::Y * 2.;
    scenario.update_block(
        3.1,
        &mut drive.vehicle,
        &drive.world,
        true,
        &[],
        eye,
        eye + nose,
    );
    assert!(scenario.block.as_ref().unwrap().has_spikes());
    assert!(!scenario.cars.is_empty());
    // A different route first becomes likely, then persists.
    let mut elsewhere = start;
    elsewhere.position = scenario.predictor.forecast.ahead(140.).unwrap().position;
    scenario
        .predictor
        .update(&scenario.network, elsewhere, 0.125);
    scenario.update_block(
        0.6,
        &mut drive.vehicle,
        &drive.world,
        true,
        &[],
        eye,
        eye - nose,
    );
    assert!(scenario.block.as_ref().unwrap().site().is_some());
    scenario.update_block(
        0.6,
        &mut drive.vehicle,
        &drive.world,
        true,
        &[],
        eye,
        eye - nose,
    );
    scenario.update_block(
        FIXED_DT,
        &mut drive.vehicle,
        &drive.world,
        true,
        &[],
        eye,
        eye - nose,
    );
    assert!(scenario.block.as_ref().unwrap().site().is_none());
    assert_eq!(scenario.director.as_ref().unwrap().reserve.len(), count);
    Ok(())
}
