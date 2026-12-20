//! Temporary free-roam assignments. Timing and tactics are local gameplay
//! choices. The fleet uses the installed handling and ordinary collision path.
use super::{
    police_block::Camera, Candidate, Drive, Order, PoliceCar, PoliceReserve, PoliceScenario,
    TrafficCar,
};
use crate::{police_driving::Controller, police_prediction::Forecast, pursuit_director::Phase};
use glam::Vec3;
use nfsmw_vehicle::{forward, CollisionWorld, State, Vehicle};

const LIGHT: u32 = 0x54b10e38;
const HEAVY: u32 = 0x38b38226;
const PATROL: u32 = 0x2e149eac;
const MERIDIAN: u32 = 0xa4eb6688;
const ROSTER: [(u32, u32); 4] = [(LIGHT, 1), (HEAVY, 2), (PATROL, 2), (MERIDIAN, 1)];

pub(super) fn roster() -> impl Iterator<Item = (u32, u32)> {
    ROSTER.into_iter()
}

#[derive(Default)]
pub(super) struct Specials {
    slots: std::ops::Range<usize>,
    pub(super) reserve: Vec<PoliceReserve>,
    wave_in: f32,
    wave_for: f32,
    elite_in: Option<f32>,
}

impl Specials {
    pub(super) fn split(pool: &mut Vec<PoliceReserve>) -> Self {
        // The same models can also belong to the standard Heat 6/7 fleets.
        // Slot identity keeps them out of one another's reserve queues.
        let count = roster().map(|(_, n)| n as usize).sum::<usize>();
        let slots = pool.len() - count..pool.len();
        let mut result = Self {
            reserve: pool.split_off(slots.start),
            slots,
            ..Self::default()
        };
        result.reset();
        result
    }

    pub(super) fn reset(&mut self) {
        self.wave_in = 9.;
        self.wave_for = 0.;
        self.elite_in = Some(4.);
    }

    pub(super) fn wave_approaching(&self) -> bool {
        self.wave_for > 0.
    }

    pub(super) fn owns(&self, slot: usize) -> bool {
        self.slots.contains(&slot)
    }

    fn counts(&self, cars: &[PoliceCar]) -> (usize, bool) {
        let mut result = (0, false);
        for car in cars
            .iter()
            .filter(|c| self.owns(c.slot) && c.patrol.status.damage < 1.)
        {
            if car.patrol.status.unit.name.starts_with("COPSUV") {
                result.0 += 1;
            } else {
                result.1 = true;
            }
        }
        result
    }

    fn coordinate_approach(
        &self,
        car: &PoliceCar,
        player: State,
        forecast: &Forecast,
    ) -> Option<Order> {
        let state = car.vehicle.state;
        let delta = state.position - player.position;
        let axis = player.velocity.with_y(0.).try_normalize()?;
        let gap = delta.dot(axis);
        if gap <= 2. || forward(state.yaw).dot(axis) > -0.5 {
            return None;
        }
        let sample = forecast.ahead(6.)?;
        Some(Order::wave_route(sample.lane ^ 1, sample.position))
    }

    pub(super) fn coordinate(
        &self,
        player: State,
        forecast: &Forecast,
        cars: &[PoliceCar],
        units: &[Candidate],
        orders: &mut [Order],
        traffic: &[crate::npc_motion::TrafficBody],
        world: &CollisionWorld,
    ) {
        if self.slots.is_empty() || forecast.reversing || forecast.turn_rate.abs() > 0.72 {
            return;
        }
        let mut attack = None;
        for (i, car) in cars.iter().enumerate() {
            if !self.owns(car.slot) || units[i].recovering {
                continue;
            }
            if !units[i].heavy {
                // Keep the elite car on the player's trail through forks
                // while other officers take the longer route to an exit.
                if !forecast.braking && !orders[i].contact && !orders[i].oncoming_block() {
                    let free = !orders.iter().any(|o| o.contact || o.oncoming_block())
                        && traffic.iter().all(|body| {
                            body.state.position.distance_squared(player.position)
                                > (body.half_length + 6.).powi(2)
                        });
                    orders[i] = orders[i].meridian(units[i].state, player, free);
                }
                continue;
            }
            if !self.wave_approaching() || forecast.braking || forecast.speed < 7. {
                continue;
            }
            if let Some(route) = self.coordinate_approach(car, player, forecast) {
                orders[i] = route;
                if let Some(point) = meeting(units[i].state, player, world) {
                    if traffic.iter().any(|body| {
                        body.state.position.distance_squared(point)
                            < (body.half_length + 5.).powi(2)
                    }) {
                        continue;
                    }
                    let cost = units[i].state.position.distance_squared(player.position);
                    if attack.is_none_or(|(_, _, best)| cost < best) {
                        attack = Some((i, point, cost));
                    }
                }
            }
        }
        // Never commit both cars to the same point. Keep the second on
        // its own road approach until the first has passed or disengaged.
        if let Some((i, point, _)) = attack {
            for order in orders
                .iter_mut()
                .filter(|o| o.contact || o.oncoming_block())
            {
                *order = Order::TRAIL;
            }
            orders[i] = Order::wave_contact(point);
        }
    }
}

fn meeting(state: State, target: State, world: &CollisionWorld) -> Option<Vec3> {
    let axis = target.velocity.with_y(0.).try_normalize()?;
    let delta = state.position - target.position;
    let gap = delta.dot(axis);
    let closing = (target.velocity - state.velocity).dot(axis);
    if !(2. ..=65.).contains(&gap)
        || closing < 10.
        || delta.dot(axis.cross(Vec3::Y)).abs() > 2.5 + gap * 0.12
        || delta.y.abs() > crate::police_coordination::block_height(gap)
        || forward(state.yaw).dot(axis) > -0.7
    {
        return None;
    }
    let point = target.position + target.velocity * ((gap - 6.).max(0.) / closing).min(0.8);
    let from = state.position;
    let lift = Vec3::Y * 0.7;
    if (point - from).dot(forward(state.yaw)) < 1.
        || world.segment_hit(from + lift, point + lift, 0.2).is_some()
        || [0.25, 0.5, 0.75, 1.]
            .into_iter()
            .any(|t| world.ground_height(from.lerp(point, t), 1.5, 1.5).is_none())
    {
        return None;
    }
    Some(point)
}

impl Drive {
    /// Active dedicated SUVs and presence of the elite officer Meridian.
    pub fn special_units(&self) -> (usize, bool) {
        self.police_scenario
            .as_ref()
            .and_then(|scenario| Some(scenario.director.as_ref()?.specials.counts(&scenario.cars)))
            .unwrap_or_default()
    }
}

impl PoliceScenario {
    pub(super) fn update_specials(
        &mut self,
        dt: f32,
        player: State,
        world: &CollisionWorld,
        traffic: &[TrafficCar],
        eye: Vec3,
        target: Vec3,
    ) {
        let Some(director) = &mut self.director else {
            return;
        };
        let team = &mut director.specials;
        team.wave_for = (team.wave_for - dt).max(0.);
        let heat = director.policy.heat();
        if heat < 3
            || !self.tracking
            || self.command.fix_age > 0.4
            || director.policy.phase() != Phase::Chase
            || team.slots.is_empty()
            || self
                .block
                .as_ref()
                .and_then(super::Roadblock::site)
                .is_some()
        {
            return;
        }
        let forecast = &self.predictor.forecast;
        let elite = heat >= 5
            && team.elite_in.as_mut().is_some_and(|time| {
                *time -= dt;
                *time <= 0.
            });
        team.wave_in -= dt;
        if !elite
            && (team.wave_in > 0.
                || forecast.speed < 14.
                || forecast.braking
                || forecast.reversing
                || team.counts(&self.cars).0 != 0)
        {
            return;
        }
        let (model, count) = if elite {
            team.elite_in = Some(1.);
            (MERIDIAN, 1)
        } else {
            team.wave_in = 0.75;
            let patrol = director
                .policy
                .profile()
                .fleet
                .iter()
                .skip(1)
                .find(|row| row.model() == PATROL && row.limit > 0);
            if let Some(row) = patrol {
                (row.model(), row.limit.min(2) as usize)
            } else if heat == 3 {
                (LIGHT, 1)
            } else {
                (HEAVY, 2)
            }
        };
        let name = rockport_assets::vehicles::POLICE
            .iter()
            .find(|d| d.collection == model)
            .expect("special fleet loaded at setup")
            .name;
        let slots: Vec<_> = team
            .reserve
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, r)| r.patrol.status.unit.name == name)
            .take(count)
            .map(|(i, _)| i)
            .collect();
        if slots.len() != count {
            return;
        }
        let camera = Camera {
            eye,
            forward: (target - eye).normalize_or_zero(),
        };
        let prepare = |index: usize, position: Vec3, nose: Vec3, speed: f32| -> Option<Vehicle> {
            if position.distance_squared(player.position) < 58. * 58.
                || !world.resident_at(position)
                || !camera.hidden_car(world, position, nose)
                || self
                    .cars
                    .iter()
                    .any(|c| c.vehicle.state.position.distance_squared(position) < 13. * 13.)
                || traffic
                    .iter()
                    .any(|c| c.state.position.distance_squared(position) < 14. * 14.)
                || world
                    .wall_segment_hit(
                        position + Vec3::Y - nose * 3.,
                        position + Vec3::Y + nose * 3.,
                    )
                    .is_some()
            {
                return None;
            }
            let y = world.ground_height(position, 2., 3.)?;
            let spawn = (position.with_y(y), (-nose.x).atan2(-nose.z));
            let mut vehicle = team.reserve[index]
                .patrol
                .status
                .unit
                .vehicle(world, spawn, director.handling.clone())
                .ok()?;
            vehicle.scenario_initial_speed(speed).ok()?;
            Some(vehicle)
        };
        let vehicles = if elite {
            director.samples.clear();
            director
                .roads
                .candidates(player.position, 155., &mut director.samples);
            let axis = forward(player.yaw);
            let ideal = player.position - axis * 85.;
            director.samples.sort_unstable_by(|a, b| {
                a.position
                    .distance_squared(ideal)
                    .total_cmp(&b.position.distance_squared(ideal))
            });
            director.samples.iter().find_map(|s| {
                let offset = s.position - player.position;
                let nose = forward(s.yaw);
                if offset.dot(axis) > -32. || nose.dot(axis) < 0.6 || offset.y.abs() > 8. {
                    return None;
                }
                let speed = (player.speed + 3.).clamp(12., 36.);
                Some(vec![prepare(slots[0], s.position, nose, speed)?])
            })
        } else {
            // Hidden, supported approaches only. Build the whole pair
            // before taking a slot so a failed site leaves no partial wave.
            let lead = ((forecast.speed + 13.) * 3.8).clamp(130., 250.);
            [0., 22., -20., 46., 70., 94.]
                .into_iter()
                .find_map(|extra| {
                    let mut wave = Vec::with_capacity(count);
                    for (i, &slot) in slots.iter().enumerate() {
                        let distance = lead + extra + i as f32 * 20.;
                        let sample = forecast.ahead(distance)?;
                        if sample.confidence < 0.32
                            || sample.eta < 2.7
                            || forecast
                                .ahead(distance - 16.)?
                                .direction
                                .dot(sample.direction)
                                < 0.9
                            || self.network.lane(sample.lane ^ 1).is_none()
                        {
                            return None;
                        }
                        let nose = -sample.direction.with_y(0.).try_normalize()?;
                        let car = prepare(slot, sample.position, nose, 13.)?;
                        if wave.iter().any(|other: &Vehicle| {
                            other.state.position.distance_squared(car.state.position) < 13. * 13.
                        }) {
                            return None;
                        }
                        wave.push(car);
                    }
                    Some(wave)
                })
        };
        let Some(vehicles) = vehicles else { return };
        for (index, vehicle) in slots.into_iter().zip(vehicles) {
            let PoliceReserve {
                slot,
                parts,
                mut patrol,
            } = team.reserve.remove(index);
            patrol.status.lights = true;
            let mut controller = Controller::staggered(slot);
            controller.begin_ambient_pursuit();
            self.cars.push(PoliceCar {
                slot,
                parts,
                vehicle,
                patrol,
                controller,
                previous: None,
            });
        }
        if elite {
            team.elite_in = None;
        } else {
            team.wave_for = 10.;
            team.wave_in = 60. - (heat - 3) as f32 * 8.;
        }
        self.tactical_tick = 0.;
    }
}

#[test]
fn head_on_contact_only_uses_a_supported_approach() {
    let (_, faces, _) = crate::pursuit_grounds::terrain();
    let world = CollisionWorld::new(faces).unwrap();
    let player = crate::police_prediction::tests::car();
    let unit = State {
        position: player.position - Vec3::Z * 32.,
        yaw: std::f32::consts::PI,
        velocity: Vec3::Z * 13.,
        speed: 13.,
        ..player
    };
    let point = meeting(unit, player, &world).unwrap();
    assert!(unit.position.z < point.z && point.z < player.position.z);
    assert!(meeting(State { yaw: 0., ..unit }, player, &world).is_none());
    for offset in [Vec3::Z * 40., Vec3::Y * 8., Vec3::X * 10.] {
        assert!(meeting(
            State {
                position: unit.position + offset,
                ..unit
            },
            player,
            &world
        )
        .is_none());
    }
}

#[test]
#[ignore = "requires installed Rockport via NFS_MW_ROOT"]
fn deployed_units_match_their_tiers_and_recycle_independently(
) -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = rockport_document::Document::default();
    document.project.world_profile = rockport_document::SceneKind::PursuitTestingGrounds
        .profile()
        .into();
    document.project.extra.insert(
        crate::police_driving::FIELD.into(),
        serde_json::json!({
            "lane": 10068, "speed_kmh": 65., "units": ["COPMIDSIZE"], "initial_heat": 3,
        }),
    );
    let catalog = rockport_assets::catalog::Catalog {
        entries: Vec::new(),
    };
    let mut play = crate::project::prepare(&root, &document, &catalog)?;
    let drive = &mut play.driver;
    drive.police_scenario = None;
    drive.configure_ambient_police(&root, &mut play.scene)?;
    let start = drive.vehicle.state;
    let eye = start.position + Vec3::Y * 2.;
    let nose = forward(start.yaw);
    for (heat, expected, count) in [
        (2, "", 0),
        (3, "COPSUVL", 1),
        (4, "COPSUV", 2),
        (5, "COPSUV", 2),
        (6, "COPSUVPATROL", 2),
        (7, "COPSUV", 2),
    ] {
        let scenario = drive.police_scenario.as_mut().unwrap();
        let d = scenario.director.as_mut().unwrap();
        d.policy.restore_heat(heat as f32);
        let primary = d.reserve.len();
        if heat == 6 {
            assert!(d
                .policy
                .profile()
                .fleet
                .iter()
                .any(|row| row.model() == PATROL && row.limit == 2));
        }
        scenario.tracking = true;
        scenario.predictor.update(&scenario.network, start, 0.125);
        // One opportunity for Meridian, then one for the incoming wave.
        scenario.update_specials(5., start, &drive.world, &[], eye, eye + nose);
        scenario.update_specials(5., start, &drive.world, &[], eye, eye + nose);
        assert_eq!(drive.special_units(), (count, heat >= 5), "Heat {heat}");
        let scenario = drive.police_scenario.as_mut().unwrap();
        let director = scenario.director.as_mut().unwrap();
        for car in scenario.cars.drain(..) {
            assert!(director.specials.owns(car.slot));
            if car.patrol.status.unit.name.starts_with("COPSUV") {
                assert_eq!(car.patrol.status.unit.name, expected);
                assert!(car.vehicle.state.velocity.dot(nose) < 0.);
            }
            director.return_to_reserve(car);
        }
        assert_eq!(director.reserve.len(), primary);
        assert_eq!(director.specials.reserve.len(), 6);
        director.specials.reset();
    }
    verify_wave_motion_and_replacement(drive);
    Ok(())
}

#[cfg(test)]
fn verify_wave_motion_and_replacement(drive: &mut Drive) {
    use nfsmw_render::{Driver, DrivingInput};
    use nfsmw_vehicle::FIXED_DT;
    let start = drive.vehicle.state;
    let eye = start.position + Vec3::Y * 2.;
    let nose = forward(start.yaw);
    let scenario = drive.police_scenario.as_mut().unwrap();
    scenario.director.as_mut().unwrap().policy.restore_heat(4.);
    scenario.dispatch.as_mut().unwrap().status.phase = crate::police_spawn::Phase::Pursuing;
    scenario.update_specials(10., start, &drive.world, &[], eye, eye + nose);
    let positions: Vec<_> = scenario
        .cars
        .iter()
        .map(|car| car.vehicle.state.position)
        .collect();
    assert_eq!(positions.len(), 2);
    // The original witness is outside this fixture. Keep dispatch supplied
    // with a current report while both SUVs clear the crest.
    let mut incoming = false;
    for _ in 0..(1.5 / FIXED_DT) as usize {
        drive.police_scenario.as_mut().unwrap().cars[0]
            .controller
            .sight
            .confirm();
        drive.step(
            DrivingInput {
                throttle: 0.4,
                ..Default::default()
            },
            FIXED_DT,
        );
        let scenario = drive.police_scenario.as_ref().unwrap();
        incoming |= scenario
            .cars
            .iter()
            .any(|car| car.controller.assignment.reason == "SUV incoming");
    }
    assert!(incoming);
    let scenario = drive.police_scenario.as_mut().unwrap();
    for (car, before) in scenario.cars.iter_mut().zip(&positions) {
        let travelled = (*before - car.vehicle.state.position).dot(nose);
        eprintln!("SUV slot {} covered {travelled:.2} m in 1.5 s", car.slot);
        assert!(travelled > 7. && car.vehicle.telemetry.grounded);
        car.patrol.status.damage = 1.;
    }
    assert_eq!(drive.special_units(), (0, false));
    drive.set_inspection_camera(eye, eye - nose);
    drive.pursuit_director_tick(FIXED_DT);
    drive.pursuit_director_tick(FIXED_DT);
    let scenario = drive.police_scenario.as_mut().unwrap();
    let director = scenario.director.as_ref().unwrap();
    assert_eq!(director.specials.reserve.len(), 6);
    assert!(director
        .specials
        .reserve
        .iter()
        .all(|r| r.patrol.status.damage == 0.));
    // Replay the same known-clear lane after the dispatch timer elapses.
    scenario.tracking = true;
    scenario.command.fix_age = 0.;
    scenario.predictor.reset();
    scenario.predictor.update(&scenario.network, start, 0.125);
    scenario.update_specials(53., start, &drive.world, &[], eye, eye + nose);
    assert_eq!(drive.special_units(), (2, false));
}
