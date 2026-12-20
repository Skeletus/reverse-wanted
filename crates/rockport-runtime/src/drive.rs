use glam::{Mat4, Quat, Vec3};
#[cfg(test)]
#[path = "police_trace_replay.rs"]
mod police_trace_replay;
#[cfg(test)]
#[path = "police_encounters.rs"]
mod police_encounters;
#[path = "police_block.rs"]
mod police_block;
#[path = "pursuit_sites.rs"]
mod pursuit_sites;
#[path = "racing/contacts.rs"]
mod race_contacts;
#[cfg(test)]
#[path = "racing/field_tests.rs"]
mod race_field_tests;
#[cfg(test)]
#[path = "racing/matrix.rs"]
mod race_matrix;
#[path = "police_special.rs"]
mod police_special;
use police_special::Specials;
use crate::police_air::AirSupport;
use police_block::Roadblock;
use nfsmw_render::{Driver, DrivingFrame, DrivingInput, MeshTransform, Scene};
use nfsmw_vehicle::{CollisionWorld, Input, Triangle, Vehicle};
use std::{error::Error, path::Path};
use crate::police_coordination::{self, Candidate, Order, Role, Tactic};
use crate::traffic_population::{self, Population};
use crate::traffic_visual::{LightState, PREVIEW_DURATION};

// User-requested visual width calibration; not an original asset dimension.
const WIDTH_SCALE: f32 = 1.08;

pub struct CarPart {
    pub(crate) index: usize,
    pub(crate) wheel: Option<(Vec3, bool, bool)>,
}
struct PoliceCar {
    slot: usize,
    vehicle: Vehicle,
    patrol: crate::pursuit_grounds::Patrol,
    parts: Vec<CarPart>,
    controller: crate::police_driving::Controller,
    previous: Option<nfsmw_vehicle::native_rigidbody::NativeRigidBody>,
}

struct PoliceScenario {
    predictor: crate::police_prediction::Predictor,
    command: police_coordination::Command,
    air: Option<AirSupport>,
    block: Option<Roadblock>,
    tracking: bool,
    network: std::sync::Arc<rockport_world::navigation::Network>,
    cars: Vec<PoliceCar>,
    target: Option<usize>,
    target_acceleration: rockport_assets::vehicles::PursuitAcceleration,
    obstacles: Vec<crate::npc_motion::TrafficBody>,
    dispatch: Option<PoliceDispatch>,
    director: Option<ScenarioDirector>,
    tactic: Tactic,
    tactical_tick: f32,
    candidates: Vec<Candidate>,
    orders: Vec<Order>,
}

struct PoliceReserve {
    slot: usize,
    parts: Vec<CarPart>,
    patrol: crate::pursuit_grounds::Patrol,
}

impl PoliceScenario {
    fn witnessed_impact(&mut self, world: &CollisionWorld, player: nfsmw_vehicle::State) -> Option<&mut crate::pursuit_career::Career> {
        use crate::police_spawn::{self, Phase, Reason};
        let dispatch = self.dispatch.as_mut()?;
        if dispatch.status.phase == Phase::Patrolling {
            let car = self.cars.first_mut()?;
            if police_spawn::witnessed_collision(world, car.vehicle.state, player) {
                dispatch.begin(car, Reason::WitnessedCollision);
            }
        }
        (dispatch.status.phase == Phase::Pursuing).then_some(&mut dispatch.career)
    }

    fn chase_count(&self) -> usize {
        self.cars.iter().filter(|car|
            !self.block.as_ref().is_some_and(|site| site.leased(car.slot))).count()
    }

    fn patrol_radar(&self, player: nfsmw_vehicle::State) -> Option<[f32; 2]> {
        if self.target.is_some() || self.dispatch.as_ref()?.status.phase != crate::police_spawn::Phase::Patrolling {
            return None;
        }
        nearest_patrol(player.position, player.yaw, self.cars.iter()
            .filter(|car| car.patrol.status.damage < 1.)
            .map(|car| car.vehicle.state.position))
    }
}

fn nearest_patrol(origin: Vec3, yaw: f32, officers: impl Iterator<Item = Vec3>) -> Option<[f32; 2]> {
    if !yaw.is_finite() { return None; }
    let offset = officers.map(|p| p - origin).filter(|v| v.is_finite())
        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))?;
    let right = offset.dot(nfsmw_vehicle::right(yaw));
    let ahead = offset.dot(nfsmw_vehicle::forward(yaw));
    Some([offset.length(), right.atan2(ahead)])
}

/// Presentation only. The career clock includes cooldown, and a recycled
/// vehicle slot may represent several distinct patrols during a long chase.
#[derive(Clone, Copy, Default)]
struct PursuitReadings {
    display_time: f64,
    damaged: u32,
}

struct ScenarioDirector {
    policy: crate::pursuit_director::Director,
    readings: PursuitReadings,
    specials: Specials,
    formation: police_coordination::Formation,
    handling: nfsmw_vehicle::native_playable::NativeHandlingConfig,
    roads: std::sync::Arc<traffic_population::RoadIndex>,
    reserve: Vec<PoliceReserve>,
    samples: Vec<traffic_population::Sample>,
    last_seen: Option<nfsmw_vehicle::State>,
}

impl ScenarioDirector {
    fn reserve_index(&self, ambient: bool) -> Option<usize> {
        if !ambient {
            return self.reserve.len().checked_sub(1);
        }
        let key = self.policy.profile().fleet[0].model();
        let name = rockport_assets::vehicles::POLICE.iter().find(|unit| unit.collection == key)?.name;
        self.reserve.iter().rposition(|car| car.patrol.status.unit.name == name)
    }

    fn return_to_reserve(&mut self, car: PoliceCar) {
        let PoliceCar { slot, parts, mut patrol, .. } = car;
        self.readings.damaged += u32::from(patrol.status.damage > 0.);
        patrol.reset();
        patrol.status.lights = false;
        if self.specials.owns(slot) {
            self.specials.reserve.push(PoliceReserve { slot, parts, patrol });
            return;
        }
        self.reserve.push(PoliceReserve { slot, parts, patrol });
        self.reserve.sort_unstable_by_key(|car| std::cmp::Reverse(car.slot));
    }
}

#[derive(Default)]
struct PoliceDispatch {
    guidance: Option<crate::npc_motion::RouteFollower>,
    route_goal: Option<Vec3>,
    reroute_at: f32,
    dots: [Option<[f32; 2]>; 24],
    campaign: bool,
    start_on_admission: bool,
    final_chase: bool,
    career: crate::pursuit_career::Career,
    last_readings: PursuitReadings,
    radio: crate::scanner::Dispatch,
    status: crate::police_spawn::Status,
    patrol_destination: Option<nfsmw_vehicle::State>,
    next_check: f32,
    witnessed: f32,
    next_observation: f32,
    damage_ready_at: f32,
}

impl PoliceDispatch {
    fn record_impact(&mut self, now: f32, delta_v: f32) {
        if self.status.phase != crate::police_spawn::Phase::Pursuing
            || now < self.damage_ready_at || delta_v <= 3.
        {
            return;
        }
        // Use the normal impulse actually transferred to the player. A
        // sustained scrape must not count as a new crash every physics tick.
        let damage = ((delta_v - 3.) * 0.04).min(0.6);
        self.status.player_damage = (self.status.player_damage + damage).min(1.);
        self.damage_ready_at = now + if self.status.player_damage >= 1. { 3. } else { 0.45 };
    }

    fn wrecked(&self) -> bool {
        self.status.player_damage >= 1.
    }

    fn begin(&mut self, car: &mut PoliceCar, reason: crate::police_spawn::Reason) {
        use crate::police_spawn::Phase;
        if self.status.phase != Phase::Patrolling || self.career.impounded() {
            return;
        }
        self.status.phase = Phase::Pursuing;
        self.career.begin(reason);
        self.status.player_damage = 0.;
        self.damage_ready_at = 0.;
        self.status.reason = Some(reason);
        self.status.started += 1;
        self.patrol_destination = None;
        car.controller.begin_ambient_pursuit();
        car.controller.sight.confirm();
        car.patrol.status.lights = true;
    }

    fn recycle(&mut self, director: &mut ScenarioDirector, cars: &mut Vec<PoliceCar>) {
        for car in cars.drain(..) {
            director.return_to_reserve(car);
        }
        if self.status.phase == crate::police_spawn::Phase::Pursuing {
            self.last_readings = director.readings;
        }
        director.readings = PursuitReadings::default();
        director.policy.restart_chase();
        director.specials.reset();
        director.formation = Default::default();
        director.last_seen = None;
        self.status.phase = crate::police_spawn::Phase::Waiting;
        if !self.wrecked() {
            self.status.player_damage = 0.;
        }
        self.status.reason = None;
        self.patrol_destination = None;
        self.witnessed = 0.;
    }
}

struct TrafficCar {
    effect_id: usize,
    truck_audio: bool,
    lights: LightState,
    horn: f32,
    horn_cooldown: f32,
    impact: f32,
    impact_position: Option<Vec3>,
    impact_cooldown: f32,
    skid_cooldown: f32,
    skid: f32,
    marks: std::collections::VecDeque<crate::traffic_visual::Mark>,
    damage: f32,
    driver: crate::npc_motion::CivilianDriver,
    state: nfsmw_vehicle::State,
    meshes: std::ops::Range<usize>,
    phase: f32,
    slot: Option<usize>,
    visibility_radius: f32,
    collision_radius: f32,
    contact_bounds: (Vec3, Vec3),
    pending_time: f32,
    previous: nfsmw_vehicle::State,
    crash: bool,
    recovery_ready: bool,
}
pub struct Drive {
    pub(crate) race: Option<Box<crate::racing::Race>>,
    initial_sector: u32,
    pub vehicle: Vehicle,
    pub world: CollisionWorld,
    pub props: crate::props::PropRuntime,
    custom_collision: Option<std::sync::Arc<CollisionWorld>>,
    parts: Vec<CarPart>,
    pursuit: Option<Box<crate::pursuit_grounds::Patrol>>,
    garage_car: Option<Box<crate::pursuit_grounds::Unit>>,
    sites: pursuit_sites::Sites,
    police_scenario: Option<PoliceScenario>,
    civilian: Option<Box<crate::npc_motion::CivilianDriver>>,
    civilian_lights: LightState,
    traffic: Vec<TrafficCar>,
    traffic_audio_enabled: bool,
    traffic_visuals_enabled: bool,
    traffic_preview: crate::traffic_grounds::EffectPreview,
    traffic_preview_time: f32,
    traffic_snapshot: Vec<crate::npc_motion::TrafficBody>,
    population: Option<Population>,
    camera_eye: Vec3,
    camera_target: Vec3,
    camera_anchor: Vec3,
    camera_obstacles: bool,
    modern_camera: Option<crate::modern_chase::ModernChase>,
    native_camera: crate::native_chase::NativeChase,
    camera_vehicle_state: crate::native_chase::VehicleCameraState,
    camera_up: Vec3,
    camera_fov_turn_units: u16,
    presentation_camera: bool,
    camera_pending_time: f32,
    camera_look: crate::camera_framing::LookAround,
    camera_stretch_speed: f32,
    camera_recording_fov: bool,
    lift: f32,
    suspension_rest: f32,
    pub elapsed: f32,
    pub collision_steps: usize,
    pub boundary_steps: usize,
    last_input: DrivingInput,
    pub(crate) last_shift_accepted: Option<bool>,
    streaming: Option<crate::streaming::Streaming>,
    hud: nfsmw_render::hud::HudAssets,
    audio: Option<crate::audio::Audio>,
    pursuit_output: Option<(crate::audio_output::Output, crate::audio_weather::Mailbox)>,
    audio_paused: bool,
    audio_reset_serial: u32,
    audio_throttle: f32,
}
/// Prepared state can cross a worker boundary before the native audio device exists.
pub struct PreparedDrive {
    race: Option<Box<crate::racing::Race>>,
    initial_sector: u32,
    pub vehicle: Vehicle,
    pub world: CollisionWorld,
    pub props: crate::props::PropRuntime,
    custom_collision: Option<std::sync::Arc<CollisionWorld>>,
    parts: Vec<CarPart>,
    pursuit: Option<Box<crate::pursuit_grounds::Patrol>>,
    garage_car: Option<Box<crate::pursuit_grounds::Unit>>,
    sites: pursuit_sites::Sites,
    police_scenario: Option<PoliceScenario>,
    civilian: Option<Box<crate::npc_motion::CivilianDriver>>,
    civilian_lights: LightState,
    traffic: Vec<TrafficCar>,
    traffic_audio_enabled: bool,
    traffic_visuals_enabled: bool,
    traffic_preview: crate::traffic_grounds::EffectPreview,
    traffic_preview_time: f32,
    traffic_snapshot: Vec<crate::npc_motion::TrafficBody>,
    population: Option<Population>,
    camera_eye: Vec3,
    camera_target: Vec3,
    camera_anchor: Vec3,
    camera_obstacles: bool,
    modern_camera: Option<crate::modern_chase::ModernChase>,
    native_camera: crate::native_chase::NativeChase,
    camera_vehicle_state: crate::native_chase::VehicleCameraState,
    camera_up: Vec3,
    camera_fov_turn_units: u16,
    presentation_camera: bool,
    camera_pending_time: f32,
    camera_look: crate::camera_framing::LookAround,
    camera_stretch_speed: f32,
    camera_recording_fov: bool,
    lift: f32,
    suspension_rest: f32,
    pub elapsed: f32,
    pub collision_steps: usize,
    pub boundary_steps: usize,
    last_input: DrivingInput,
    pub(crate) last_shift_accepted: Option<bool>,
    streaming: Option<crate::streaming::Streaming>,
    hud: nfsmw_render::hud::HudAssets,
    audio_paused: bool,
    audio_reset_serial: u32,
    audio_throttle: f32,
}
impl Drive {
    /// Mesh identities for an actor cutscene. Reuse the player and currently
    /// loaded patrols without touching vehicle poses or the pursuit director.
    pub(crate) fn cinematic_meshes(&self) -> Vec<Vec<usize>> {
        let group = |parts:&[CarPart]| parts.iter().filter(|p|p.wheel.is_none())
            .chain(parts.iter().filter(|p|p.wheel.is_some())).map(|p|p.index).collect();
        let mut actors=vec![group(&self.parts)];
        if let Some(scenario)=&self.police_scenario{
            actors.extend(scenario.cars.iter().map(|car|group(&car.parts)));
        }
        actors
    }
    /// Frame a diagnostic view until the next chase camera update.
    pub fn set_inspection_camera(&mut self, eye: Vec3, target: Vec3) {
        self.camera_eye = eye;
        self.camera_target = target;
        self.camera_up = Vec3::Y;
        self.camera_anchor = self.vehicle.state.position;
    }

    fn pursuit_target_acceleration(
        &self, index: &rockport_assets::attribute_layout::AttributeIndex<'_>, name: Option<&str>,
    ) -> Result<rockport_assets::vehicles::PursuitAcceleration, String> {
        use rockport_assets::vehicles;
        let definition = if let Some(name) = name {
            *vehicles::CIVILIAN.iter().find(|car| car.name == name)
                .ok_or_else(|| format!("Unknown pursuit target {name}"))?
        } else if let Some(driver) = &self.civilian {
            driver.definition
        } else if let Some(curve) = self.garage_car.as_ref().and_then(|car| car.acceleration) {
            return Ok(curve);
        } else if let Some(curve) = self.pursuit.as_ref().and_then(|patrol| patrol.status.unit.acceleration) {
            return Ok(curve);
        } else {
            vehicles::RACE_BMW
        };
        let profile = vehicles::profile(index, definition).map_err(|e| e.to_string())?;
        let drivetrain = profile.drivetrain().map_err(|e| e.to_string())?.ok_or("Missing pursuit target drivetrain")?;
        profile.pursuit_acceleration(index, definition, &drivetrain).map_err(|e| e.to_string())
    }

    pub(crate) fn configure_police(
        &mut self,
        root: &Path,
        scene: &mut Scene,
        request: crate::police_driving::Scenario,
        network: rockport_world::navigation::Network,
        lane: crate::npc_motion::RouteFollower,
    ) -> Result<(), String> {
        let source = rockport_assets::vehicles::Source::open(root).map_err(|e| e.to_string())?;
        let attributes = source.attributes().map_err(|e| e.to_string())?;
        let target_acceleration = self.pursuit_target_acceleration(
            &attributes, request.civilian_target.as_ref().map(|target| target.vehicle.as_str()),
        )?;
        let handling_bytes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).map_err(|e| e.to_string())?;
        let mut handling = crate::native_handling::read(root, &handling_bytes, 0)
            .map_err(|e| e.to_string())?.0.into_config();
        handling.ai_steering = true;
        let network = std::sync::Arc::new(network);
        let mut cars = Vec::new();
        let policy = request.initial_heat.map(|heat| {
            crate::pursuit_director::Director::installed(heat, &handling_bytes, request.heat_factor_index.unwrap_or(14))
        }).transpose().map_err(|e| e.to_string())?;
        let mut director = policy.map(|policy| ScenarioDirector {
            policy,
            readings: PursuitReadings::default(),
            specials: Specials::default(),
            formation: Default::default(),
            last_seen: None,
            handling: handling.clone(),
            roads: std::sync::Arc::new(traffic_population::RoadIndex::new(&network)),
            reserve: Vec::new(),
            samples: Vec::new(),
        });
        for (index, name) in request.units.iter().enumerate() {
            let definition = rockport_assets::vehicles::POLICE.into_iter()
                .find(|def| def.name == name).ok_or_else(|| format!("Unknown police unit {name}"))?;
            let (unit, model) = crate::pursuit_grounds::Unit::installed(&source, &attributes, definition)
                .map_err(|e| e.to_string())?;
            if let Some(director) = director.as_mut().filter(|_| index > 0) {
                let (parts, patrol) = police_model(scene, unit, Some(model));
                director.reserve.push(PoliceReserve { slot: index, parts, patrol });
                continue;
            }
            let first = if request.civilian_target.is_some() { 10. } else { 3. };
            let spawn = lane.spawn_at(first + index as f32 * 10.).ok_or("Police start is outside its lane")?;
            let vehicle = unit.vehicle(&self.world, spawn, handling.clone())?;
            let (parts, mut patrol) = police_model(scene, unit, Some(model));
            // Fixed-roster chases also start in pursuit. Free-roam cruisers
            // still switch on only when dispatched.
            patrol.status.lights = true;
            cars.push(PoliceCar {
                slot: index, vehicle, parts, patrol, previous: None,
                controller: crate::police_driving::Controller::staggered(index),
            });
        }
        let target = if let Some(spec) = &request.civilian_target {
            let route = network.route_with_native_rules(request.lane, spec.goal, &Default::default())
                .map_err(|e| e.to_string())?.ok_or("Civilian target has no route to its goal")?;
            let follower = crate::npc_motion::RouteFollower::new(&network, &route)
                .ok_or("Civilian target route has no geometry")?;
            let setup = crate::traffic_grounds::CollisionSetup {
                speed_kmh: request.speed_kmh, ..Default::default()
            };
            let resource = crate::traffic_grounds::driving_vehicle(root, &spec.vehicle)
                .map_err(|error| error.to_string())?;
            self.add_traffic_car(root, scene, resource, follower, request.target_offset(),
                false, network.clone(), spec.goal, setup)?;
            self.traffic.last().map(|car| car.effect_id)
        } else {
            self.vehicle.scenario_initial_speed(request.speed_kmh / 3.6)?;
            None
        };
        if let Some(director) = &mut director {
            director.reserve.reverse();
        }
        let support = target.is_none() && director.is_some() && request.tactic == Tactic::Auto;
        self.police_scenario = Some(PoliceScenario {
            predictor: Default::default(), command: Default::default(), tracking: false,
            air: support.then(|| AirSupport::load(&source, scene)).transpose()?,
            block: support.then(|| Roadblock::load(scene)),
            network, cars, target, target_acceleration, obstacles: Vec::new(), dispatch: None, director,
            tactic: request.tactic, tactical_tick: 0., candidates: Vec::new(), orders: Vec::new(),
        });
        Ok(())
    }

    pub(crate) fn configure_free_roam_sites(&mut self, root: &Path, scene: &mut Scene) -> Result<(), String> {
        self.props.preload_breaker_particles(root).map_err(|e| e.to_string())?;
        self.sites = pursuit_sites::Sites::load(root, scene)?;
        Ok(())
    }

    pub fn configure_ambient_police(&mut self, root: &Path, scene: &mut Scene) -> Result<(), String> {
        self.configure_ambient_grid(root, scene, None)
    }

    pub(crate) fn configure_ambient_grid(&mut self, root: &Path, scene: &mut Scene,
        grid: Option<(String, u32)>) -> Result<(), String> {
        if self.police_scenario.is_some() {
            return Err("Police scenario already configured".into());
        }
        let source = rockport_assets::vehicles::Source::open(root).map_err(|e| e.to_string())?;
        let attributes = source.attributes().map_err(|e| e.to_string())?;
        let target_acceleration = self.pursuit_target_acceleration(&attributes, None)?;
        let bytes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).map_err(|e| e.to_string())?;
        let mut policy = crate::pursuit_director::Director::free_roam(&bytes).map_err(|e| e.to_string())?;
        if let Some(race) = &self.race {
            policy.race_heat(race.course.src.forced_heat, race.course.src.max_heat);
        }
        let mut handling = crate::native_handling::read(root, &bytes, 0)
            .map_err(|e| e.to_string())?.0.into_config();
        handling.ai_steering = true;
        let (network, roads) = if let Some(population) = &self.population {
            (population.network.clone(), population.roads.clone())
        } else {
            let network = rockport_world::navigation::Network::load_installed(root)?;
            let roads = traffic_population::RoadIndex::new(&network);
            (std::sync::Arc::new(network), std::sync::Arc::new(roads))
        };
        // Load one resource per ground model. Share GPU geometry across its slots
        // using the same instance keys as the civilian population.
        let mut reserve = Vec::new();
        let mut models = std::collections::HashMap::new();
        let ground = policy.fleets().map(|row| (row.model(), row.limit));
        let initial = grid.map(|(model, count)| {
            rockport_assets::vehicles::POLICE.iter()
                .find(|d| d.name == model && (1..=8).contains(&count))
                .map(|d| (d.collection, count)).ok_or("Invalid career police grid")
        }).transpose()?;
        for (key, limit) in ground.chain(initial).chain(police_special::roster()) {
            if !(1..=32).contains(&limit) {
                return Err(format!("Unsupported ground fleet size {limit}"));
            }
            if let std::collections::hash_map::Entry::Vacant(entry) = models.entry(key) {
                let definition = rockport_assets::vehicles::POLICE.into_iter()
                    .find(|definition| definition.collection == key)
                    .ok_or_else(|| format!("Unknown police vehicle {key:08x}"))?;
                entry.insert(crate::pursuit_grounds::Unit::installed(&source, &attributes, definition)
                    .map_err(|e| e.to_string())?);
            }
            let (unit, model) = &models[&key];
            for _ in 0..limit {
                let first = scene.meshes.len();
                let copy = rockport_assets::vehicles::VehicleModel {
                    scene: model.scene.clone(), wheels: model.wheels.clone(),
                };
                let (parts, patrol) = police_model(scene, *unit, Some(copy));
                for (part, mesh) in scene.meshes[first..].iter_mut().enumerate() {
                    mesh.name = format!("{}{key:08x}/{part}/{}", nfsmw_render::TRAFFIC_SLOT_PREFIX, mesh.name);
                }
                reserve.push(PoliceReserve { slot: reserve.len(), parts, patrol });
            }
        }
        let specials = Specials::split(&mut reserve);
        reserve.reverse();
        let mut career = crate::pursuit_career::Career::default();
        career.load_prop_values(&bytes);
        self.configure_free_roam_sites(root, scene)?;
        self.police_scenario = Some(PoliceScenario {
            predictor: Default::default(), command: Default::default(), tracking: false,
            air: Some(AirSupport::load(&source, scene)?),
            block: Some(Roadblock::load(scene)),
            network, cars: Vec::new(), target: None, target_acceleration, obstacles: Vec::new(),
            director: Some(ScenarioDirector {
                policy, specials, handling, roads, reserve, samples: Vec::new(),
                readings: PursuitReadings::default(),
                formation: Default::default(), last_seen: None,
            }),
            tactic: Tactic::Auto, tactical_tick: 0., candidates: Vec::new(), orders: Vec::new(),
            dispatch: Some(PoliceDispatch {
                career,
                next_check: self.elapsed + 2.,
                ..Default::default()
            }),
        });
        Ok(())
    }

    /// Only interactive free roam opens a save. Replay and validation sessions
    /// can still exercise the same rules without modifying a player's career.
    pub fn open_pursuit_career(&mut self) {
        let Some(scenario) = &mut self.police_scenario else { return };
        if let (Some(dispatch), Some(director)) = (&mut scenario.dispatch, &mut scenario.director) {
            let name = self.civilian.as_ref().map_or(rockport_assets::vehicles::RACE_BMW.name, |c| c.definition.name);
            dispatch.career.open(name);
            director.policy.restore_heat(dispatch.career.heat());
        }
    }

    pub fn pursuit_career(&self) -> Option<crate::pursuit_career::Status> {
        let scenario = self.police_scenario.as_ref()?;
        let dispatch = scenario.dispatch.as_ref()?;
        let mut status = dispatch.career.status();
        if let Some(director) = &scenario.director {
            status.damaged = if status.summary.is_some() {
                dispatch.last_readings.damaged
            } else {
                director.readings.damaged + scenario.cars.iter()
                    .filter(|car| car.patrol.status.damage > 0.).count() as u32
            };
        }
        Some(status)
    }
    pub(crate) fn in_post_race_chase(&self) -> bool {
        // Speedtrap can wait for other scores for another minute. Release
        // player input at the line while rivals and the director keep ticking.
        self.race.as_ref().is_some_and(|r| r.player_finished()) &&
            self.police_scenario.as_ref().and_then(|s| s.dispatch.as_ref())
                .is_some_and(|d| d.campaign && d.status.phase == crate::police_spawn::Phase::Pursuing)
    }

    pub(crate) fn attach_career(&mut self, trial: &crate::career::Trial) -> Result<(), String> {
        if self.race.as_ref().map(|r| &r.course.event.id) != trial.event.as_ref() {
            return Err("Career launch and loaded event disagree".into());
        }
        let Some(scenario) = &mut self.police_scenario else {
            return if trial.force { Err("Missing pursuit director".into()) } else { Ok(()) };
        };
        let dispatch = scenario.dispatch.as_mut().ok_or("Missing career dispatch")?;
        let director = scenario.director.as_mut().ok_or("Missing police policy")?;
        let policy = &mut director.policy;
        if self.race.is_none() {
            policy.race_heat(trial.heat, trial.cap);
        }
        policy.restore_heat(trial.ride.heat);
        dispatch.campaign = true;
        dispatch.start_on_admission = trial.force;
        dispatch.final_chase = trial.finale.is_some();
        dispatch.career.attach_profile(trial, policy.value());
        self.sites.limit_safehouses(&trial.sites);
        if let Some(grid) = &trial.police {
            // Streamed support can be incomplete at the most distant markers.
            // Leave any unsupported slot in reserve for normal M8 admission.
            for gate in &grid.starts {
                let Some(index) = director.reserve.iter()
                    .position(|c| c.patrol.status.unit.name == grid.model) else { break };
                let spawn = (crate::career::point(*gate), gate.heading_deg.to_radians() - std::f32::consts::FRAC_PI_2);
                let Ok(vehicle) = director.reserve[index].patrol.status.unit
                    .vehicle(&self.world, spawn, director.handling.clone()) else { continue };
                let PoliceReserve {slot, parts, mut patrol} = director.reserve.remove(index);
                patrol.status.lights = true;
                let mut controller = crate::police_driving::Controller::staggered(slot);
                controller.begin_ambient_pursuit();
                scenario.cars.push(PoliceCar {slot, vehicle, parts, patrol, controller, previous: None});
            }
            let admitted = scenario.cars.len() as u32;
            if let Some(first) = scenario.cars.first_mut() {
                dispatch.status.phase = crate::police_spawn::Phase::Patrolling;
                dispatch.status.spawned += admitted;
                dispatch.begin(first, crate::police_spawn::Reason::WitnessedSpeeding);
                dispatch.start_on_admission = false;
            }
        }
        Ok(())
    }

    /// Reuse the navigation graph and the race HUD's route dots for a
    /// camera or bridge approach. Replan only after leaving the road.
    pub(crate) fn career_route(&mut self, destination: Option<Vec3>) {
        let Some(scenario) = &mut self.police_scenario else { return };
        let Some(dispatch) = &mut scenario.dispatch else { return };
        if destination != dispatch.route_goal {
            dispatch.route_goal = destination;
            dispatch.guidance = None;
            dispatch.reroute_at = 0.;
            dispatch.dots.fill(None);
        }
        let Some(goal) = destination else { return };
        let state = self.vehicle.state;
        let network = &scenario.network;
        if dispatch.guidance.is_none() && self.elapsed >= dispatch.reroute_at {
            dispatch.reroute_at = self.elapsed + 2.;
            let direction = nfsmw_vehicle::forward(state.yaw);
            let start = network.recover_lane_center(state.position, 32., direction);
            let target = network.recover(goal, 90., |_, _| true);
            if let Some((a,b)) = start.zip(target) {
                dispatch.guidance = network.route_with_native_rules(a.lane, b.lane, &Default::default())
                    .ok().flatten().and_then(|r| crate::npc_motion::RouteFollower::new(network, &r));
            }
        }
        dispatch.dots.fill(None);
        let Some(route) = dispatch.guidance.as_mut() else { return };
        let target = route.target(state.position, state.speed, 2.);
        if target.offset > 26. {
            dispatch.guidance = None;
            return;
        }
        let at = route.length() - target.remaining;
        for (i, dot) in dispatch.dots.iter_mut().enumerate() {
            let Some((v,_)) = route.spawn_at(at + (i+1) as f32 * 10.) else { break };
            *dot = Some([v.x,v.z]);
        }
    }

    pub fn ambient_police_status(&self) -> Option<crate::police_spawn::Status> {
        Some(self.police_scenario.as_ref()?.dispatch.as_ref()?.status)
    }

    /// In-memory pursuit capture. Starts an encounter before a patrol has
    /// been admitted so a specific support can be tested reproducibly.
    pub fn diagnostic_breaker_approach(&mut self) -> Result<(), String> {
        use crate::police_spawn::{Phase, Reason};
        let d = self.police_scenario.as_mut().and_then(|s|s.dispatch.as_mut())
            .ok_or("diagnostic needs ambient police")?;
        if d.status.phase != Phase::Waiting {return Err("expected a new drive".into());}
        d.status.phase = Phase::Pursuing;
        d.career.begin(Reason::WitnessedSpeeding);
        d.status.reason = Some(Reason::WitnessedSpeeding);
        d.status.started += 1;
        self.update_camera(1.);
        Ok(())
    }

    pub fn pursuit_diagnostics(&self) -> Option<crate::pursuit_director::Diagnostics> {
        let scenario = self.police_scenario.as_ref()?;
        let director = scenario.director.as_ref()?;
        let reserve = if scenario.dispatch.is_some() {
            director.reserve_index(true).map_or(0, |index| {
                let model = director.reserve[index].patrol.status.unit.name;
                director.reserve.iter().filter(|unit| unit.patrol.status.unit.name == model).count()
            })
        } else {
            director.reserve.len()
        };
        let mut status = director.policy.status(scenario.cars.len(), reserve);
        let air = scenario.air.as_ref().and_then(AirSupport::marker);
        let forecast = &scenario.predictor.forecast;
        status.support = crate::pursuit_director::Support {
            block_units: scenario.cars.len() - scenario.chase_count(),
            plan: scenario.command.plan,
            unseen: scenario.command.unseen,
            confidence: forecast.in_seconds(3.).map_or(0., |s| s.confidence),
            fork_metres: forecast.fork_distance,
            airborne: air.is_some(),
            air_sight: air.is_some_and(|a| a.lights),
            roadblock: scenario.block.as_ref().and_then(Roadblock::site).is_some(),
            spikes: scenario.block.as_ref().is_some_and(Roadblock::has_spikes),
            flats: self.vehicle.punctured_tires(),
        };
        Some(status)
    }

    pub fn force_heat_escalation(&mut self) {
        if let Some(director) = self.police_scenario.as_mut().and_then(|scenario| scenario.director.as_mut()) {
            director.policy.escalate();
        }
    }

    pub fn request_reinforcement(&mut self) {
        if let Some(scenario) = &mut self.police_scenario {
            let active = scenario.chase_count();
            if let Some(director) = &mut scenario.director {
                director.policy.request(active, director.reserve.len());
            }
        }
    }

    // Only the explicitly selected Testing Grounds target can use this
    // recovery. An impact can take it off the resident collision mesh while
    // the observer is parked several sectors away.
    fn recover_pursuit_target(&mut self) {
        let Some(scenario) = &self.police_scenario else { return };
        let Some(id) = scenario.target else { return };
        let Some(index) = self.traffic.iter().position(|car| car.effect_id == id) else { return };
        let car = &self.traffic[index];
        if !car.crash || car.state.velocity.y >= 0. {
            return;
        }
        let route = &car.driver.route;
        let road = route.projected_position(car.state.position);
        if car.state.position.y > road.y - 8.
            || self.world.ground_height(car.state.position, 2., 30.).is_some()
        {
            return;
        }
        let Some(aim) = car.driver.target else { return };
        let progress = route.length() - aim.remaining;
        for offset in [0., -8., 8., -16., 16., -24., 24.] {
            let Some((point, yaw)) = route.spawn_at(progress + offset) else { continue };
            let Some(y) = self.world.ground_height(point, 2., 3.) else { continue };
            let position = point.with_y(y + car.driver.height);
            let clearance = car.driver.half_length + 4.;
            if !self.world.resident_at(position)
                || self.vehicle.state.position.distance(position) < clearance
                || scenario.cars.iter().any(|cop| cop.vehicle.state.position.distance(position) < clearance)
                || self.traffic.iter().any(|other| other.effect_id != id &&
                    other.state.position.distance(position) < clearance + other.driver.half_length)
            {
                continue;
            }
            let car = &mut self.traffic[index];
            #[cfg(debug_assertions)]
            eprintln!("Pursuit target support reset at {:.2}s: {:?} -> {position:?}", self.elapsed, car.state.position);
            car.state = nfsmw_vehicle::State {
                position, yaw, speed: 0., velocity: Vec3::ZERO, angular_velocity: Vec3::ZERO,
                pitch: 0., roll: 0., ..car.driver.initial
            };
            car.previous = car.state;
            car.driver.reset_trailer();
            car.crash = false;
            car.recovery_ready = false;
            car.driver.timer = 0.;
            car.driver.reverse_time = 0.;
            car.driver.incident = 0.;
            car.driver.target = None;
            break;
        }
    }

    fn update_breakers(&mut self, dt: f32) {
        // The structure and its effects belong to free roam. Only pursuing
        // units participate in the stop-cops cue and the career ledger.
        let (cars, career) = match &mut self.police_scenario {
            Some(PoliceScenario { dispatch: Some(dispatch), cars, .. })
                if dispatch.status.phase == crate::police_spawn::Phase::Pursuing =>
            {
                (cars.as_mut_slice(), Some(&mut dispatch.career))
            }
            _ => (&mut [][..], None),
        };
        let triggered = self.sites.triggered;
        let disabled = self.sites.disabled;
        self.sites.update(dt, self.vehicle.state, cars, &self.world);
        for (effect, pos, seed, stop_after) in self.sites.effects.drain(..) {
            self.props.breaker_effect(&effect, pos, seed, stop_after);
        }
        for (origin, pulse) in self.sites.pulses.drain(..) {
            self.props.breaker_expansion(origin, pulse);
        }
        if let Some(career) = career {
            for _ in triggered..self.sites.triggered {
                career.breaker();
            }
            for _ in disabled..self.sites.disabled {
                career.disabled();
            }
        }
    }

    fn pursuit_director_tick(&mut self, dt: f32) {
        use crate::pursuit_director::{Observation, Phase};
        // Placement and retirement distances are host streaming constraints.
        const ARRIVAL_NEAR: f32 = 80.;
        const ARRIVAL_FAR: f32 = 180.;
        const RETIRE_RANGE: f32 = 320.;
        // A turn or short occlusion can separate the last witness from a
        // fast car by several hundred metres. Keep its simulated chassis
        // while the radio report is still useful.
        const FAST_RETIRE_RANGE: f32 = 600.;
        const CLEARANCE: f32 = 14.;
        let Some(scenario) = &mut self.police_scenario else { return };
        let Some(director) = &mut scenario.director else { return };
        let ambient = scenario.dispatch.is_some();
        if scenario.dispatch.as_ref().is_some_and(|d| d.status.phase != crate::police_spawn::Phase::Pursuing) {
            return;
        }
        let target = scenario.target.and_then(|id| self.traffic.iter().find(|car| car.effect_id == id))
            .map_or(self.vehicle.state, |car| car.state);
        let player_pursuit = scenario.block.is_some() && scenario.target.is_none();
        let retire_range = if player_pursuit && scenario.predictor.forecast.fast_search(scenario.command.fix_age) {
            FAST_RETIRE_RANGE
        } else {
            RETIRE_RANGE
        };
        let camera = self.camera_eye;
        let view = (self.camera_target - camera).normalize_or_zero();
        let hidden = |position: Vec3| {
            let point = position + Vec3::Y * 1.2;
            let offset = point - camera;
            offset.dot(view) < offset.length() * 0.25
                || !crate::police_spawn::visible(&self.world, camera, point)
        };
        if let Some(index) = scenario.cars.iter().position(|car| {
            let position = car.vehicle.state.position;
            if !ambient && car.slot == 0 { return false; }
            if scenario.block.as_ref().is_some_and(|site| site.leased(car.slot)) { return false; }
            if car.controller.lost_support {
                return true;
            }
            (car.patrol.status.damage >= 1.
                    || position.distance_squared(target.position) > retire_range.powi(2))
                && position.distance_squared(self.vehicle.state.position) > CLEARANCE.powi(2)
                && hidden(position)
        }) {
            let removed = scenario.cars.remove(index);
            director.policy.retire(removed.patrol.status.damage >= 1.);
            director.return_to_reserve(removed);
            scenario.tactical_tick = 0.;
        }
        let mut nearest = f32::INFINITY;
        let mut visible = false;
        let mut reported = false;
        let mut nearby = 0;
        for car in scenario.cars.iter_mut().filter(|car| car.patrol.status.damage < 1.) {
            let position = car.vehicle.state.position;
            let distance = position.distance(target.position);
            let profile = director.policy.profile();
            nearby += u32::from(distance < profile.near_unit_range);
            let seen = car.controller.sight.sample(dt, &self.world, car.vehicle.state, target.position,
                profile, player_pursuit);
            visible |= seen;
            reported |= car.controller.sight.reported;
            // Authored civilian runs measure proximity throughout a hold.
            // Only a ground officer with sight can bust a player.
            if seen || scenario.target.is_some() {
                nearest = nearest.min(distance);
            }
        }
        if let Some(air) = &mut scenario.air {
            let lead = scenario.predictor.forecast.in_seconds(1.5).map(|s| s.position);
            visible |= air.update(dt, &self.world, director.policy.profile(), target, reported, lead);
            reported |= air.reported();
        }
        if scenario.tracking != visible {
            if visible && scenario.command.unseen > 0.5 {
                scenario.predictor.reset();
            }
            scenario.tactical_tick = 0.;
            scenario.tracking = visible;
        }
        scenario.command.unseen = if visible { 0. } else { scenario.command.unseen + dt };
        scenario.command.fix_age += dt;
        if reported || director.last_seen.is_none() {
            director.last_seen = Some(target);
            if scenario.block.is_some() {
                scenario.predictor.update(&scenario.network, target, scenario.command.fix_age);
            }
            scenario.command.fix_age = 0.;
        }
        let before = (director.policy.phase(), director.policy.strategy(), director.policy.heat());
        if before.0 == Phase::Chase {
            director.readings.display_time += f64::from(dt);
        }
        let active = scenario.cars.iter().filter(|car|
            !director.specials.owns(car.slot)
            && !scenario.block.as_ref().is_some_and(|b| b.leased(car.slot))).count();
        let ready = director.policy.tick(dt, Observation { visible, nearest, speed: target.speed, nearby },
            active, director.reserve.len());
        if let Some(dispatch) = &mut scenario.dispatch {
            if dispatch.final_chase {
                // The bridge trigger is the only escape from the last pursuit.
                if matches!(director.policy.phase(), Phase::Cooldown | Phase::Escaped) {
                    director.policy.restart_chase();
                }
            } else {
                self.sites.shelter(&mut director.policy, visible, dt);
            }
            if before.0 == Phase::Chase && director.policy.phase() == Phase::Cooldown {
                dispatch.career.lost_contact();
            }
            dispatch.career.observe(dt, director.policy.value(), director.policy.profile().bounty,
                target.speed, visible);
            if visible && self.elapsed >= dispatch.next_observation && target.speed.abs() > 3. {
                dispatch.next_observation = self.elapsed + 0.125;
                if self.streaming.as_ref().is_some_and(|s| s.on_sidewalk(target.position)) {
                    dispatch.career.sidewalk();
                }
            }
        }
        if before != (director.policy.phase(), director.policy.strategy(), director.policy.heat()) {
            scenario.tactical_tick = 0.;
        }
        let outcome = if scenario.dispatch.as_ref().is_some_and(PoliceDispatch::wrecked) {
            Phase::Wrecked
        } else {
            director.policy.phase()
        };
        if matches!(outcome, Phase::Escaped | Phase::Busted | Phase::Wrecked) {
            scenario.tracking = false;
            scenario.command = Default::default();
            scenario.predictor.reset();
            if let Some(air) = &mut scenario.air { air.reset(); }
            if let Some(block) = &mut scenario.block { block.clear(); }
            if let Some(dispatch) = &mut scenario.dispatch {
                self.sites.clear();
                director.policy.restore_heat(dispatch.career.finish(outcome));
                dispatch.status.last_outcome = Some(outcome);
                dispatch.recycle(director, &mut scenario.cars);
                dispatch.next_check = self.elapsed + 10.;
            }
            return;
        }
        if !ready { return; }
        // An already dispatched backup can respond to the last radio
        // report if the first patrol falls behind. Never place it at a
        // hidden player's live position.
        let reported_route = ambient && active < 2 && scenario.command.fix_age <= 4.
            && scenario.predictor.forecast.fast_search(scenario.command.fix_age)
            && director.last_seen.is_some();
        if !visible && scenario.block.is_some() && !reported_route {
            director.policy.placement(false);
            return;
        }
        let target = director.last_seen.filter(|_| scenario.block.is_some())
            .map_or(target, |last| scenario.command.estimate(last, &scenario.predictor.forecast));
        let Some(index) = director.reserve_index(ambient) else {
            director.policy.placement(false);
            return;
        };
        let reserve = &director.reserve[index];
        director.samples.clear();
        director.roads.candidates(target.position, ARRIVAL_FAR, &mut director.samples);
        let forecast = &scenario.predictor.forecast;
        let site = scenario.block.as_ref().and_then(Roadblock::site);
        if !forecast.braking && !forecast.reversing && forecast.speed > 9. {
            let lead = (forecast.speed * 4.5).clamp(100., 160.);
            // Cover an uncertain exit only with a spare unit. Never discard
            // the through route because a low-confidence branch exists.
            let predicted = (active >= 2 && active % 2 == 0)
                .then(|| forecast.alternative(lead)).flatten()
                .filter(|s| s.confidence >= 0.28)
                .or_else(|| forecast.ahead(lead));
            let goal = predicted.filter(|s| s.confidence > 0.15);
            let motion = target.velocity.with_y(0.).normalize_or_zero();
            let cost = |sample: &traffic_population::Sample| {
                let delta = sample.position - target.position;
                // A reserve behind the player and heading away first needs
                // a U-turn. Keep that option only if no better approach fits.
                let wrong_way = delta.dot(motion) < -10.
                    && nfsmw_vehicle::forward(sample.yaw).dot(motion) < -0.5;
                let distance = goal.map_or(delta.length_squared(), |goal| {
                    sample.position.distance_squared(goal.position)
                        + if sample.lane == goal.lane { 0. } else { 400. }
                });
                distance + if wrong_way { 400. * 400. } else { 0. }
            };
            director.samples.sort_by(|a, b| cost(a).total_cmp(&cost(b)));
        }
        let vehicle = director.samples.iter().find_map(|sample| {
            let distance = sample.position.distance_squared(target.position);
            if !(ARRIVAL_NEAR.powi(2)..=ARRIVAL_FAR.powi(2)).contains(&distance)
                || (sample.position.y - target.position.y).abs() > 8.
                || site.is_some_and(|p| sample.position.distance_squared(p) < 42. * 42.)
                || sample.position.distance_squared(self.vehicle.state.position) < CLEARANCE.powi(2)
                || self.traffic.iter().any(|car| car.state.position.distance_squared(sample.position) < CLEARANCE.powi(2))
                || scenario.cars.iter().any(|car| car.vehicle.state.position.distance_squared(sample.position) < CLEARANCE.powi(2))
                || self.world.ground_height(sample.position, 2., 3.).is_none()
                || !hidden(sample.position)
            {
                return None;
            }
            let route = director.roads.patrol_route(&scenario.network, sample.lane)?;
            let spawn = route.spawn_at(sample.offset)?;
            reserve.patrol.status.unit.vehicle(&self.world, spawn, director.handling.clone())
                .ok().filter(|vehicle| hidden(vehicle.state.position))
        });
        director.policy.placement(vehicle.is_some());
        if let Some(vehicle) = vehicle {
            scenario.tactical_tick = 0.;
            let PoliceReserve { slot, parts, mut patrol } = director.reserve.remove(index);
            patrol.status.lights = true;
            scenario.cars.push(PoliceCar {
                slot, vehicle, parts, patrol, previous: None,
                controller: crate::police_driving::Controller::staggered(slot),
            });
        }
    }

    fn pursuit_hud(
        &self,
        map: &nfsmw_render::hud::MapState,
        mobile_units: usize,
    ) -> Option<nfsmw_render::hud::PursuitState> {
        use crate::pursuit_director::Phase;
        use nfsmw_render::hud::{PursuitPhase, PursuitState};

        // Do not attribute a scripted civilian chase to the player.
        let scenario = self.police_scenario.as_ref().filter(|s| s.target.is_none())?;
        let director = scenario.director.as_ref()?;
        let dispatch = scenario.dispatch.as_ref();
        let stats = dispatch.map(|d| d.career.status()).unwrap_or_default();
        let authored = dispatch.is_none();
        let active = authored || stats.active;
        let phase = match stats.summary {
            Some(Phase::Escaped) => PursuitPhase::Escaped,
            Some(Phase::Wrecked) => PursuitPhase::Wrecked,
            Some(Phase::Busted) => PursuitPhase::Busted,
            _ if stats.release_in > 0 => PursuitPhase::Impounded,
            _ if active && director.policy.phase() == Phase::Cooldown => PursuitPhase::Cooldown,
            _ if active => PursuitPhase::Chase,
            _ if stats.save_error => PursuitPhase::Idle,
            _ => return None,
        };

        let (suvs, elite) = self.special_units();
        let d = director.policy.status(scenario.cars.len(), director.reserve.len());
        let readings = if let Some(dispatch) = dispatch.filter(|_| stats.summary.is_some()) {
            dispatch.last_readings
        } else {
            let mut readings = director.readings;
            readings.damaged += scenario.cars.iter().filter(|car| car.patrol.status.damage > 0.).count() as u32;
            readings
        };
        Some(PursuitState {
            authored,
            phase,
            elapsed: if authored { director.policy.elapsed() } else { stats.elapsed },
            display_time: (active || stats.summary.is_some()).then_some(readings.display_time as f32),
            summary_age: stats.summary_age,
            heat: if stats.summary.is_some() { stats.peak_heat } else { d.heat },
            units: mobile_units,
            bust: d.bust_progress,
            evade: director.policy.evade_progress(),
            cooldown: director.policy.cooldown_meter(),
            hiding_rate: if self.sites.hiding {
                1. + director.policy.profile().shelter_bonus
            } else {
                0.
            },
            backup_in: d.backup_in,
            air: map.air.is_some(),
            spikes: map.spikes,
            roadblock: map.roadblock.is_some(),
            suv: suvs > 0,
            elite,
            caption: dispatch.map_or("", |d| d.radio.caption()),
            infraction_bits: stats.infraction_bits,
            infractions: stats.infractions,
            last_infraction: stats.last_infraction,
            ticket_age: if authored { f32::INFINITY } else { stats.ticket_age },
            ticket_lines: if authored { [("", f32::INFINITY); 4] } else { stats.ticket_lines },
            bounty: stats.bounty,
            cost_to_state: stats.cost_to_state,
            damaged: readings.damaged,
            disabled: stats.disabled,
            roadblocks: stats.roadblocks,
            spikes_dodged: stats.spikes,
            milestones: stats.milestones,
            completed_goals: stats.completed_goals,
            goal_count: stats.goal_count,
            goal_flags: stats.goal_flags,
            objective: stats.objective,
            total_bounty: stats.total_bounty,
            cash: stats.cash,
            fine: stats.fine,
            reward: stats.reward,
            strikes: stats.strikes,
            release_in: stats.release_in,
            release_fee: crate::pursuit_career::RELEASE_FEE,
            save_error: stats.save_error,
        })
    }

    fn update_scanner(&mut self, dt: f32) {
        let (suvs, elite) = self.special_units();
        let Some(scenario) = &mut self.police_scenario else { return };
        let Some(dispatch) = &mut scenario.dispatch else { return };
        let Some(director) = &scenario.director else { return };
        let events = crate::scanner::Events {
            active: dispatch.status.phase == crate::police_spawn::Phase::Pursuing,
            outcome: dispatch.status.last_outcome,
            cooldown: director.policy.phase() == crate::pursuit_director::Phase::Cooldown,
            heat: director.policy.heat(),
            block: scenario.block.as_ref().and_then(Roadblock::site).is_some(),
            spikes: scenario.block.as_ref().is_some_and(Roadblock::has_spikes),
            air: scenario.air.as_ref().and_then(AirSupport::marker).is_some(),
            suv: suvs > 0, elite,
            breakers: self.sites.triggered,
            disabled: dispatch.career.status().disabled,
        };
        if let Some(call) = dispatch.radio.update(dt, events) {
            if let Some(audio) = &self.audio { audio.scanner.force_push(call); }
        }
    }

    fn police_population_tick(&mut self) {
        use crate::police_spawn::{self, Phase};
        let Some(scenario) = &mut self.police_scenario else { return };
        let Some(dispatch) = &mut scenario.dispatch else { return };
        let Some(director) = &mut scenario.director else { return };
        if dispatch.career.impounded() || dispatch.status.phase == Phase::Pursuing || self.elapsed < dispatch.next_check || self.streaming.is_none() {
            return;
        }
        dispatch.next_check = self.elapsed + 0.5;
        let player = self.vehicle.state;
        let camera = self.camera_eye;
        let view = (self.camera_target - camera).normalize_or_zero();
        let hidden = |position: Vec3| {
            let point = position + Vec3::Y * 1.2;
            let offset = point - camera;
            let side = offset.cross(Vec3::Y).normalize_or_zero() * 1.4;
            view.dot(offset) + 4. < offset.length() * 0.35
                || [point, point + side, point - side].into_iter()
                    .all(|probe| !police_spawn::visible(&self.world, camera, probe))
        };
        if let Some(car) = scenario.cars.first_mut() {
            if car.vehicle.state.position.distance_squared(player.position) > 450. * 450.
                && hidden(car.vehicle.state.position)
            {
                dispatch.recycle(director, &mut scenario.cars);
                dispatch.next_check = self.elapsed + 10.;
            } else if dispatch.status.phase == Phase::Patrolling {
                let state = car.vehicle.state;
                if dispatch.patrol_destination.is_some_and(|destination| {
                    destination.position.distance_squared(state.position) < 12. * 12.
                }) {
                    if let Some((position, yaw)) = scenario.network.recover_lane_center(
                        state.position, 12., nfsmw_vehicle::forward(state.yaw),
                    ).and_then(|hit| {
                        let mut route = director.roads.patrol_route(&scenario.network, hit.lane)?;
                        let at = route.target(state.position, state.speed, 2.5);
                        route.spawn_at((route.length() - at.remaining + 140.).min(route.length() - 1.))
                    }).filter(|(point, _)| point.distance_squared(state.position) > 25. * 25.) {
                        dispatch.patrol_destination = Some(nfsmw_vehicle::State {
                            position, yaw, speed: 0., velocity: Vec3::ZERO,
                            angular_velocity: Vec3::ZERO, ..state
                        });
                    }
                }
            }
            return;
        }
        let Some(index) = director.reserve_index(true) else { return };
        let unit = director.reserve[index].patrol.status.unit;
        let clearance = police_spawn::MIN_ADMISSION_DISTANCE;
        director.samples.clear();
        director.roads.candidates(player.position, police_spawn::MAX_ADMISSION_DISTANCE, &mut director.samples);
        director.samples.sort_unstable_by(|a, b| {
            let score = |sample: &traffic_population::Sample| {
                (sample.position.distance(player.position) - (clearance + 18.)).abs()
            };
            score(a).total_cmp(&score(b)).then_with(|| a.lane.cmp(&b.lane))
                .then_with(|| a.offset.total_cmp(&b.offset))
        });
        for sample in &director.samples {
            let delta = sample.position - player.position;
            if delta.length_squared() < clearance * clearance || delta.y.abs() > 12.
                || self.traffic.iter().any(|car| car.state.position.distance_squared(sample.position) < 14. * 14.)
                || self.world.ground_height(sample.position, 2., 3.).is_none()
                || !hidden(sample.position)
            {
                continue;
            }
            let Some(route) = director.roads.patrol_route(&scenario.network, sample.lane) else { continue };
            let Some(spawn) = route.spawn_at(sample.offset) else { continue };
            let Some((position, yaw)) = route.spawn_at((sample.offset + 140.).min(route.length() - 1.))
                .filter(|(point, _)| point.distance_squared(spawn.0) > 20. * 20.)
            else { continue };
            let Ok(vehicle) = unit.vehicle(&self.world, spawn, director.handling.clone()) else { continue };
            if !hidden(vehicle.state.position) {
                continue;
            }
            let PoliceReserve { slot, parts, patrol } = director.reserve.remove(index);
            dispatch.patrol_destination = Some(nfsmw_vehicle::State {
                position, yaw, speed: 0., velocity: Vec3::ZERO, angular_velocity: Vec3::ZERO,
                ..player
            });
            dispatch.status.phase = Phase::Patrolling;
            dispatch.status.spawned += 1;
            dispatch.next_observation = self.elapsed;
            let mut controller = crate::police_driving::Controller::staggered(0);
            controller.cruise_speed = Some(17.);
            scenario.cars.push(PoliceCar { slot, vehicle, patrol, parts, controller, previous: None });
            if std::mem::take(&mut dispatch.start_on_admission) {
                dispatch.begin(&mut scenario.cars[0], police_spawn::Reason::WitnessedSpeeding);
            }
            break;
        }
    }

    pub fn police_debug(&self) -> impl Iterator<Item = crate::police_driving::DebugView<'_>> {
        self.police_scenario.iter().flat_map(|scenario| scenario.cars.iter().map(|car| {
            crate::police_driving::DebugView {
                unit: car.patrol.status.unit.name,
                position: car.vehicle.state.position,
                yaw: car.vehicle.state.yaw,
                speed_kmh: car.vehicle.state.speed * 3.6,
                requested_kmh: car.controller.speed * 3.6,
                assist_mps2: car.controller.assist_mps2 * car.controller.last_input.throttle,
                collided: car.vehicle.telemetry.collided,
                mode: if car.controller.mode == "Pursuing" && scenario.dispatch.as_ref()
                    .is_some_and(|dispatch| dispatch.status.phase == crate::police_spawn::Phase::Patrolling) {
                    "Patrolling"
                } else {
                    car.controller.mode
                },
                route: car.controller.points(),
                prediction: car.controller.prediction,
                aim: car.controller.aim,
                goal_lane: car.controller.goal,
                assignment: car.controller.assignment,
            }
        }))
    }

    pub fn configure_traffic(
        &mut self,
        root: &Path,
        scene: &mut Scene,
        settings: traffic_population::Settings,
    ) -> Result<(), String> {
        if !settings.density.is_finite() || !(0. ..=1.).contains(&settings.density) {
            return Err("traffic density must be between zero and one".into());
        }
        if self.population.is_some() {
            return Err("traffic pool already configured".into());
        }
        if !settings.enabled || settings.density == 0. {
            return Ok(());
        }
        let network = rockport_world::navigation::Network::load_installed(root)?;
        let mut population = Population::new(settings, network);
        self.props.preload_traffic_particles(root).map_err(|error| error.to_string())?;
        use rockport_assets::{traffic_profiles, vehicles};
        let read = |path: &str| std::fs::read(root.join(path)).map_err(|error| error.to_string());
        population.profiles = traffic_profiles::profiles(&read("GLOBAL/ATTRIBUTES.BIN")?)
            .map_err(|error| error.to_string())?;
        population.regions = traffic_profiles::regions(&read("TRACKS/L2RA.BUN")?)
            .map_err(|error| error.to_string())?;
        if !population
            .profiles
            .iter()
            .any(|profile| profile.name == "default")
        {
            return Err("default traffic profile missing".into());
        }
        let source = vehicles::Source::open(root).map_err(|error| error.to_string())?;
        let attributes = source.attributes().map_err(|error| error.to_string())?;
        let mut registry = std::collections::BTreeMap::new();
        for entry in population
            .profiles
            .iter()
            .flat_map(|profile| &profile.entries)
        {
            if entry.interval <= 0. {
                continue;
            }
            let cap = traffic_population::model_cap(entry);
            registry
                .entry(entry.model)
                .and_modify(|value: &mut usize| *value = (*value).max(cap))
                .or_insert(cap);
        }
        if let Some(race) = self.race.as_ref().filter(|race| !race.spawned.is_empty()) {
            registry.clear();
            for trigger in &race.course.src.traffic_spawns {
                if let Some(def) = vehicles::CIVILIAN.iter().find(|def| def.name == trigger.model) {
                    let count = registry.entry(def.collection).or_insert(0);
                    *count = (*count + 1).min(traffic_population::CAPACITY);
                }
            }
        }
        for (key, copies) in registry {
            let Some(definition) = vehicles::CIVILIAN
                .iter()
                .copied()
                .find(|model| model.collection == key)
            else {
                continue;
            };
            let Ok(mut resource) = crate::traffic_grounds::driving_vehicle_from_source(
                &source,
                &attributes,
                definition,
            ) else {
                population.unavailable.push(definition.name);
                continue;
            };
            population.model_keys.push(key);
            population.model_radii.push(
                resource
                    .model
                    .scene
                    .meshes
                    .iter()
                    .filter(|mesh| !mesh.name.ends_with("::CIVILIAN_OPTICS"))
                    .flat_map(|mesh| &mesh.vertices)
                    .map(|vertex| Vec3::from(vertex.position).length())
                    .fold(resource.half_extents[2], f32::max),
            );
            population.model_stats.push(traffic_population::ModelStats {
                name: definition.name,
                spawned: 0,
                active: 0,
                available: true,
            });
            for _ in 0..copies {
                let start = scene.meshes.len();
                scene
                    .meshes
                    .extend(resource.model.scene.meshes.iter().cloned().enumerate().map(
                        |(part, mut mesh)| {
                            mesh.name =
                                format!("{}{key:08x}/{part}/{}", nfsmw_render::TRAFFIC_SLOT_PREFIX, mesh.name);
                            mesh
                        },
                    ));
                population.slots.push(traffic_population::Slot {
                    meshes: start..scene.meshes.len(),
                    model: population.models.len(),
                });
            }
            resource.model.scene.meshes = Vec::new();
            population.models.push(resource);
        }
        population.stats.capacity = traffic_population::CAPACITY;
        self.population = Some(population);
        Ok(())
    }

    pub fn traffic_population(&self) -> traffic_population::Diagnostics {
        self.population
            .as_ref()
            .map_or_else(Default::default, |population| population.stats)
    }

    pub fn traffic_models(&self) -> impl Iterator<Item = traffic_population::ModelStats> + '_ {
        self.population.iter().flat_map(|population| {
            population
                .model_stats
                .iter()
                .cloned()
                .chain(
                    population
                        .unavailable
                        .iter()
                        .map(|&name| traffic_population::ModelStats {
                            name,
                            spawned: 0,
                            active: 0,
                            available: false,
                        }),
                )
        })
    }

    pub fn traffic_region(&self) -> Option<&str> {
        self.population.as_ref().map(Population::profile_name)
    }

    fn population_tick(&mut self) {
        let Some(mut population) = self.population.take() else {
            return;
        };
        if self.elapsed >= population.next_update && self.streaming.is_some() {
            let _profile = nfsmw_render::profile::span("traffic.population");
            let dt = (self.elapsed - population.next_update + 0.3).min(0.6);
            population.next_update = self.elapsed + 0.3;
            population.update_profile(self.vehicle.state.position, dt);
            self.update_population(&mut population);
            if nfsmw_render::profile::enabled() {
                nfsmw_render::profile::event(
                    "traffic.population_counts",
                    format!("{:?}", population.stats),
                );
            }
        }
        self.population = Some(population);
    }

    fn update_population(&mut self, population: &mut Population) {
        use traffic_population::{Rejection, CAPACITY, OUTER};
        let player = self.vehicle.state;
        let camera = self.camera_eye;
        let view = (self.camera_target - camera).normalize_or_zero();
        let in_view = |point: Vec3, radius: f32| {
            let offset = point - camera;
            view.dot(offset) + radius > offset.length() * 0.30
        };
        let occluded = |point: Vec3, radius: f32| {
            let end = point + Vec3::Y * 1.4;
            let side = (end - camera).cross(Vec3::Y).normalize_or_zero() * radius;
            [end, end + side, end - side].into_iter().all(|probe| {
                self.world
                    .segment_hit(camera, probe, 1.)
                    .is_some_and(|hit| hit + 4. < camera.distance(probe))
            })
        };
        let before = self.traffic.len();
        let props = &mut self.props;
        self.traffic.retain(|car| {
            if car.slot.is_none() {
                return true;
            }
            let distance = car.state.position.distance(player.position);
            if distance >= 1150. {
                population.stats.distant_cutoffs += 1;
                props.remove_traffic_particles(car.effect_id);
                return false;
            }
            let retire = distance > 155.
                && (distance > OUTER
                    || car
                        .driver
                        .target
                        .is_some_and(|target| target.remaining < 35.)
                    || view.dot(car.state.position - camera) < -100.)
                && (!in_view(car.state.position, car.visibility_radius)
                    || occluded(car.state.position, car.visibility_radius));
            if retire {
                props.remove_traffic_particles(car.effect_id);
            }
            !retire
        });
        population.stats.retired += (before - self.traffic.len()) as u64;
        population.stats.active = self.traffic.iter().filter(|car| car.slot.is_some()).count();
        for car in self.traffic.iter_mut().filter(|car| car.slot.is_some()) {
            if !car
                .driver
                .target
                .is_some_and(|target| target.remaining < 50.)
            {
                continue;
            }
            let target = car.driver.target.unwrap();
            let stranded = target.remaining < 1. && car.state.speed.abs() < 0.25
                && target.offset < 2. && !car.crash;
            if population.extend(&mut car.driver.route, stranded) {
                car.driver.timer = 0.;
            }
        }
        for model in &mut population.model_stats {
            model.active = 0;
        }
        for slot in self.traffic.iter().filter_map(|car| car.slot) {
            population.model_stats[population.slots[slot].model].active += 1;
        }
        if self.race.as_ref().is_some_and(|r| !r.spawned.is_empty()) {
            self.scripted_traffic(population);
            return;
        }
        let speed = player.speed.abs();
        let forward = nfsmw_vehicle::forward(player.yaw) * player.speed.signum();
        let center = player.position + forward * (speed * 1.6).min(135.);
        let mut candidates = Vec::new();
        population.candidates(center, 280., &mut candidates);
        // Nearby road coverage scales the population in sparse areas.
        let local_limit = (candidates.len() / 5).min(CAPACITY);
        population.stats.target =
            (local_limit as f32 * population.settings.density).ceil() as usize;
        if candidates.is_empty() {
            population.stats.reject(Rejection::Empty);
            return;
        }
        if population.stats.active >= population.stats.target {
            return;
        }
        let (row, model) = match population.select() {
            Ok(choice) => choice,
            Err(reason) => {
                population.stats.reject(reason);
                return;
            }
        };
        let Some(slot_index) = population
            .slots
            .iter()
            .enumerate()
            .find_map(|(index, slot)| {
                (slot.model == model && self.traffic.iter().all(|car| car.slot != Some(index)))
                    .then_some(index)
            })
        else {
            population.stats.reject(Rejection::Cap);
            return;
        };
        let radius = population.model_radii[model];
        let lead_margin = speed * 0.55;
        let min_distance = 55. + lead_margin;
        let mut corridor =
            population.corridor_candidates(&candidates, player.position, min_distance);
        for attempt in 0..24 {
            let candidates = if !corridor.is_empty() && (attempt < 10 || candidates.is_empty()) {
                &mut corridor
            } else {
                &mut candidates
            };
            if candidates.is_empty() {
                break;
            }
            let sample = candidates.swap_remove(population.roll(candidates.len()));
            let delta = sample.position - player.position;
            let distance = delta.length();
            let rejection = if distance < min_distance {
                Some(Rejection::Clearance)
            } else if delta.y.abs() > 24. {
                Some(Rejection::Height)
            } else if self.traffic.iter().any(|car| {
                let gap = (radius + car.visibility_radius + 6.).max(20.);
                car.state.position.distance_squared(sample.position) < gap * gap
            }) {
                Some(Rejection::Spacing)
            } else {
                None
            };
            if let Some(reason) = rejection {
                population.stats.reject(reason);
                continue;
            }
            let Some(ground) = self.world.ground_height(sample.position, 2., 3.) else {
                population.stats.reject(Rejection::Support);
                continue;
            };
            if (distance < 82. + lead_margin || in_view(sample.position, radius))
                && !occluded(sample.position, radius)
            {
                population.stats.reject(Rejection::Visibility);
                continue;
            }
            let Some(route) = population.route(sample.lane) else {
                population.stats.reject(Rejection::Route);
                continue;
            };
            if route.length() < sample.offset + 110. {
                population.stats.reject(Rejection::Route);
                continue;
            }
            let Some((point, yaw)) = route.spawn_at(sample.offset) else {
                population.stats.reject(Rejection::Route);
                continue;
            };
            // The player often outruns the rendering radius of a trailing
            // unit. Avoid spawning a new civilian directly into its approach.
            let approaching = |cop: nfsmw_vehicle::State| {
                let delta = point - cop.position;
                let relative = cop.velocity - nfsmw_vehicle::forward(yaw) * 11.;
                let t = (delta.dot(relative) / relative.length_squared().max(1.)).clamp(0., 1.2);
                delta.length_squared() < 20. * 20. || (delta - relative * t).length_squared() < 7. * 7.
            };
            if self.police_scenario.as_ref().is_some_and(|s| s.cars.iter().any(|car| approaching(car.vehicle.state)))
                || self.race.as_ref().is_some_and(|r| r.cars.iter().any(|car| !car.removed && approaching(car.vehicle.state))) {
                population.stats.reject(Rejection::Spacing);
                continue;
            }
            self.admit_traffic(population, slot_index, route, point.with_y(ground), yaw, 11.);
            population.admitted(row, model);
            break;
        }
    }

    fn admit_traffic(&mut self, population: &mut Population, slot_index: usize,
        mut route: crate::npc_motion::RouteFollower, point: Vec3, yaw: f32, speed: f32) {
        let radius = population.model_radii[population.slots[slot_index].model];
        let slot = &population.slots[slot_index];
        let resource = &population.models[slot.model];
        let [half_width, height, half_length] = resource.half_extents;
        let state = nfsmw_vehicle::State {
            position: Vec3::new(point.x, point.y + height, point.z),
            yaw,
            pitch: 0.,
            roll: 0.,
            speed,
            velocity: nfsmw_vehicle::forward(yaw) * speed,
            angular_velocity: Vec3::ZERO,
            steering_angle: 0.,
            front_steering: [0.; 2],
            wheel_rotation: 0.,
            wheel_rotations: [0.; 4],
            engine_rpm: resource.drivetrain.idle_rpm,
            gear: 2,
        };
        let target = route.target(point, state.speed, half_length);
        let phase = (slot_index % 10) as f32 * 0.01;
        self.traffic.push(TrafficCar {
            state,
            phase,
            meshes: slot.meshes.clone(),
            slot: Some(slot_index),
            effect_id: (population.stats.spawned as usize).wrapping_add(1) | (usize::MAX / 2 + 1),
            truck_audio: resource.mass > 3000.,
            lights: LightState::new(&self.world, &state, phase),
            horn: 0.,
            horn_cooldown: 0.,
            impact: 0.,
            impact_position: None,
            impact_cooldown: 0.,
            skid_cooldown: 0.,
            skid: 0.,
            marks: Default::default(),
            damage: 0.,
            visibility_radius: radius,
            collision_radius: collision_radius(&resource.collision_shapes),
            contact_bounds: Default::default(),
            pending_time: 0.,
            previous: state,
            recovery_ready: false,
            crash: false,
            driver: crate::npc_motion::CivilianDriver {
                definition: resource.definition,
                acceleration: resource.acceleration,
                trailer: resource.trailer.clone(),
                wheel_meshes: resource.wheel_meshes.clone(),
                autonomous: true,
                target: Some(target),
                controls: DrivingInput::default(),
                applied: DrivingInput::default(),
                route,
                drivetrain: resource.drivetrain.clone(),
                mass: resource.mass,
                radius: resource.radius,
                wheelbase: resource.wheelbase,
                half_width,
                half_length,
                height,
                crash_wheels: resource.crash_wheels.clone(),
                collision_shapes: resource.collision_shapes.clone(),
                inertia_per_kg: resource.inertia_per_kg,
                local_com: resource.local_com,
                timer: phase,
                reverse_time: 0.,
                target_speed: speed,
                obstacle: None,
                initial: state,
                lead: None,
                yielding: false,
                adjacent: false,
                incident: 0.,
                reroutes: 0,
                reroute_delay: 0.,
                navigation: None,
            },
        });
        population.stats.spawned += 1;
        population.stats.active += 1;
    }

    pub(crate) fn use_civilian(
        &mut self,
        root: &Path,
        scene: &mut Scene,
        name: &str,
        route: crate::npc_motion::RouteFollower,
        autonomous: bool,
    ) -> Result<(), String> {
        let crate::traffic_grounds::DrivingVehicle {
            acceleration, trailer, wheel_meshes,
            definition, model, drivetrain, mass, radius, wheelbase, crash_wheels, collision_shapes, inertia_per_kg, local_com, half_extents: [half_width, height, half_length], ..
        } = crate::traffic_grounds::driving_vehicle(root, name).map_err(|e| e.to_string())?;
        let start = self.parts.first().ok_or("car has no parts")?.index;
        scene.meshes.truncate(start);
        self.parts = (start..start + model.scene.meshes.len())
            .map(|index| CarPart { index, wheel: None }).collect();
        scene.meshes.extend(model.scene.meshes);
        let state = &mut self.vehicle.state;
        let (point, yaw) = route.start();
        let ground = self.world.ground_height(point, 2., 3.)
            .ok_or("civilian route start has no resident road surface")?;
        state.position = Vec3::new(point.x, ground + height, point.z);
        state.yaw = yaw;
        state.gear = 1;
        state.engine_rpm = drivetrain.idle_rpm;
        self.civilian_lights = LightState::new(&self.world, state, 0.);
        self.civilian = Some(Box::new(crate::npc_motion::CivilianDriver {
            acceleration, trailer, wheel_meshes,
            definition,
            autonomous, target: None, controls: DrivingInput::default(), applied: DrivingInput::default(), route, drivetrain,
            mass, radius, wheelbase, half_width, half_length, height, crash_wheels, collision_shapes, inertia_per_kg, local_com, timer: 0., reverse_time: 0.,
            target_speed: 0., obstacle: None, initial: *state, lead: None, yielding: false,
            adjacent: false, incident: 0., reroutes: 0, reroute_delay: 0., navigation: None,
        }));
        self.update_camera(1.);
        Ok(())
    }

    pub(crate) fn add_traffic_car(
        &mut self,
        root: &Path,
        scene: &mut Scene,
        resource: crate::traffic_grounds::DrivingVehicle,
        route: crate::npc_motion::RouteFollower,
        offset: f32,
        stationary: bool,
        network: std::sync::Arc<rockport_world::navigation::Network>,
        goal: u32,
        setup: crate::traffic_grounds::CollisionSetup,
    ) -> Result<(), String> {
        self.props.preload_traffic_particles(root).map_err(|error| error.to_string())?;
        let [half_width, height, half_length] = resource.half_extents;
        let mut route = route;
        let (point, yaw) = route.spawn_at(offset).ok_or("invalid traffic car start offset")?;
        let point = point + nfsmw_vehicle::forward(yaw).cross(Vec3::Y) * setup.lateral_offset_m;
        let ground = self.world.ground_height(point, 2., 3.)
            .ok_or("traffic car start has no resident road surface")?;
        let mut state = self.vehicle.state;
        state.position = Vec3::new(point.x, ground + height, point.z);
        state.yaw = yaw + setup.heading_degrees.to_radians();
        if let Some(support) = self.world.ground_contact(point, 2., 3.) {
            let n = Quat::from_rotation_y(-state.yaw) * Vec3::from(support.normal).normalize();
            state.pitch = n.z.atan2(n.y);
            state.roll = -n.x.clamp(-1., 1.).asin();
        }
        state.speed = setup.speed_kmh / 3.6;
        state.velocity = nfsmw_vehicle::forward(state.yaw) * state.speed;
        state.angular_velocity = Vec3::ZERO;
        state.gear = 1;
        state.engine_rpm = resource.drivetrain.idle_rpm;
        route.target(point, 0., half_length);
        let navigation = Some((network, goal, route.clone()));
        let start = scene.meshes.len();
        let phase = (self.traffic.len() % 10) as f32 * 0.01;
        let candidate = TrafficCar {
            state,
            phase,
            slot: None,
            effect_id: start + 1,
            truck_audio: resource.mass > 3000.,
            lights: LightState::new(&self.world, &state, phase),
            horn: 0.,
            horn_cooldown: 0.,
            impact: 0.,
            impact_position: None,
            impact_cooldown: 0.,
            skid_cooldown: 0.,
            skid: 0.,
            marks: Default::default(),
            damage: 0.,
            visibility_radius: half_length,
            collision_radius: collision_radius(&resource.collision_shapes),
            contact_bounds: Default::default(),
            pending_time: 0.,
            previous: state,
            recovery_ready: false,
            crash: stationary && state.speed > 0.,
            meshes: start..start + resource.model.scene.meshes.len(),
            driver: crate::npc_motion::CivilianDriver {
                autonomous: !stationary, target: None, controls: DrivingInput::default(),
                definition: resource.definition,
                acceleration: resource.acceleration,
                trailer: resource.trailer,
                wheel_meshes: resource.wheel_meshes,
                applied: DrivingInput::default(), route, drivetrain: resource.drivetrain,
                mass: setup.mass_kg.unwrap_or(resource.mass), radius: resource.radius, wheelbase: resource.wheelbase,
                half_width, half_length, height, crash_wheels: resource.crash_wheels, collision_shapes: resource.collision_shapes, inertia_per_kg: resource.inertia_per_kg, local_com: resource.local_com, timer: phase, reverse_time: 0.,
                target_speed: 0., obstacle: None, initial: state, lead: None, yielding: false,
                adjacent: false, incident: 0., reroutes: 0, reroute_delay: 0., navigation,
            },
        };
        if self.traffic.iter().any(|car| {
            if car.driver.trailer.is_none() && candidate.driver.trailer.is_none() {
                return car.state.position.distance(state.position) < car.driver.half_length + half_length;
            }
            // A rig's origin is in its cab, well ahead of the trailer's rear axle.
            nfsmw_vehicle::dynamic_props::vehicle_contact::touching(
                &car.driver.rigid_body(car.state), &car.driver.collision_shapes,
                &candidate.driver.rigid_body(state), &candidate.driver.collision_shapes,
            )
        }) {
            return Err("traffic car start overlaps another traffic car".into());
        }
        scene.meshes.extend(resource.model.scene.meshes);
        self.traffic.push(candidate);
        Ok(())
    }

    pub(crate) fn traffic_effect_controls(&self) -> Option<(bool, bool)> {
        self.traffic.first().filter(|car| car.slot.is_none())
            .map(|_| (self.traffic_audio_enabled, self.traffic_visuals_enabled))
    }

    pub fn set_traffic_effects(
        &mut self, audio: bool, visuals: bool, action: crate::traffic_grounds::EffectPreview,
    ) {
        if self.traffic_effect_controls().is_none() {
            return;
        }
        self.traffic_audio_enabled = audio;
        self.traffic_visuals_enabled = visuals;
        if !visuals {
            for car in &mut self.traffic {
                car.marks.clear();
                self.props.remove_traffic_particles(car.effect_id);
            }
        }
        if action != crate::traffic_grounds::EffectPreview::Driving {
            self.traffic_preview = action;
            self.traffic_preview_time = PREVIEW_DURATION;
            if let Some(car) = self.traffic.first_mut() {
                match action {
                    crate::traffic_grounds::EffectPreview::Horn => car.horn = 1.2,
                    crate::traffic_grounds::EffectPreview::Impact => {
                        car.impact = 8.;
                        car.impact_position = Some(car.state.position);
                        car.impact_cooldown = 0.;
                    }
                    _ => {}
                }
            }
        }
        self.publish_audio();
    }

    pub fn traffic_decisions(&self) -> impl Iterator<Item = crate::npc_motion::TrafficDecision> + '_ {
        self.traffic.iter().map(|car| crate::npc_motion::TrafficDecision {
            vehicle_id: car.effect_id,
            mass_kg: car.driver.mass,
            inertia: car.driver.inertia_per_kg * car.driver.mass,
            local_com: car.driver.local_com,
            state: car.state,
            obstacle: car.driver.obstacle,
            position: car.state.position,
            forward: nfsmw_vehicle::forward(car.state.yaw),
            lead: car.driver.lead,
            yielding: car.driver.yielding,
            range: crate::npc_motion::detection_range(car.state.speed),
            target: car.driver.target,
            target_speed: car.driver.target_speed,
            recovering: car.driver.reverse_time > 0.,
            incident: car.crash || car.driver.incident > 0.,
            adjacent: car.driver.adjacent,
            reroutes: car.driver.reroutes,
        })
    }

    pub fn civilian_autonomy(&self) -> Option<bool> {
        self.civilian.as_ref().map(|driver| driver.autonomous)
    }

    pub fn set_civilian_autonomy(&mut self, autonomous: bool) {
        if let Some(driver) = &mut self.civilian {
            driver.autonomous = autonomous;
            driver.timer = 0.;
            driver.reverse_time = 0.;
            driver.target_speed = 0.;
            driver.target = None;
        }
    }

    pub fn civilian_target(&self) -> Option<crate::npc_motion::RouteTarget> {
        self.civilian.as_ref()?.target
    }
    /// Session-owned immutable authored colliders, retained across world streaming.
    pub fn set_custom_colliders(
        &mut self,
        geometry: Vec<nfsmw_vehicle::static_collision::CollisionTriangle>,
    ) -> Result<(), String> {
        self.install_colliders(geometry, None)
    }
    pub(crate) fn install_colliders(
        &mut self,
        geometry: Vec<nfsmw_vehicle::static_collision::CollisionTriangle>,
        bridge: Option<crate::racing::BridgeDoor>,
    ) -> Result<(), String> {
        if self.custom_collision.is_some() || self.sites.bridge.is_some() {
            return Err("custom colliders already installed in this session".into());
        }
        if geometry.is_empty() && bridge.is_none() {
            return Ok(());
        }
        if !geometry.is_empty() {
            let mut custom = CollisionWorld::unloaded();
            custom.set_static_geometry(geometry)?;
            self.custom_collision = Some(std::sync::Arc::new(custom));
        }
        self.sites.bridge = bridge;
        let original = std::mem::replace(&mut self.world, CollisionWorld::unloaded());
        self.replace_collision_world(original);
        Ok(())
    }

    pub(crate) fn set_career_bridge_open(&mut self, open: bool) {
        let Some(door) = self.sites.bridge.as_mut().filter(|door| door.open != open) else { return };
        let Some(stream) = &mut self.streaming else { return };
        match stream.collision_world() {
            Ok(world) => {
                door.open = open;
                door.dirty = true;
                self.replace_collision_world(world);
            }
            Err(error) => stream.error = Some(error),
        }
    }

    fn replace_collision_world(&mut self, original: CollisionWorld) {
        let door = self.sites.bridge.as_ref().and_then(|door| door.closed_collision());
        if self.custom_collision.is_none() && door.is_none() {
            self.world = original;
            return;
        }
        let mut layers = vec![std::sync::Arc::new(original)];
        layers.extend(self.custom_collision.clone());
        layers.extend(door);
        self.world = CollisionWorld::from_sectors(layers).expect("base world is always present");
    }
    pub fn into_prepared(self) -> Result<PreparedDrive, String> {
        if self.audio.is_some() || self.pursuit_output.is_some() {
            return Err("cannot transfer a drive with an active audio device".into());
        }
        let Self {
            initial_sector,
            vehicle,
            world,
            custom_collision,
            props,
            parts,
            pursuit,
            garage_car,
            sites,
            police_scenario,
            race,
            civilian,
            civilian_lights,
            traffic,
            traffic_audio_enabled,
            traffic_visuals_enabled,
            traffic_preview,
            traffic_preview_time,
            traffic_snapshot,
            population,
            camera_eye,
            camera_target,
            camera_anchor,
            camera_obstacles,
            modern_camera,
            native_camera,
            camera_vehicle_state,
            camera_up,
            camera_fov_turn_units,
            presentation_camera,
            camera_pending_time,
            camera_look,
            camera_stretch_speed,
            camera_recording_fov,
            lift,
            suspension_rest,
            elapsed,
            collision_steps,
            boundary_steps,
            last_input,
            last_shift_accepted,
            streaming,
            hud,
            audio_paused,
            audio_reset_serial,
            audio_throttle,
            audio: _,
            pursuit_output: _,
        } = self;
        Ok(PreparedDrive {
            initial_sector,
            vehicle,
            world,
            custom_collision,
            props,
            parts,
            pursuit,
            garage_car,
            sites,
            police_scenario,
            race,
            civilian,
            civilian_lights,
            traffic,
            traffic_audio_enabled,
            traffic_visuals_enabled,
            traffic_preview,
            traffic_preview_time,
            traffic_snapshot,
            population,
            camera_eye,
            camera_target,
            camera_anchor,
            camera_obstacles,
            modern_camera,
            native_camera,
            camera_vehicle_state,
            camera_up,
            camera_fov_turn_units,
            presentation_camera,
            camera_pending_time,
            camera_look,
            camera_stretch_speed,
            camera_recording_fov,
            lift,
            suspension_rest,
            elapsed,
            collision_steps,
            boundary_steps,
            last_input,
            last_shift_accepted,
            streaming,
            hud,
            audio_paused,
            audio_reset_serial,
            audio_throttle,
        })
    }
}
impl PreparedDrive {
    pub fn activate(self) -> Drive {
        let Self {
            initial_sector,
            vehicle,
            world,
            custom_collision,
            props,
            parts,
            pursuit,
            garage_car,
            sites,
            police_scenario,
            race,
            civilian,
            civilian_lights,
            traffic,
            traffic_audio_enabled,
            traffic_visuals_enabled,
            traffic_preview,
            traffic_preview_time,
            traffic_snapshot,
            population,
            camera_eye,
            camera_target,
            camera_anchor,
            camera_obstacles,
            modern_camera,
            native_camera,
            camera_vehicle_state,
            camera_up,
            camera_fov_turn_units,
            presentation_camera,
            camera_pending_time,
            camera_look,
            camera_stretch_speed,
            camera_recording_fov,
            lift,
            suspension_rest,
            elapsed,
            collision_steps,
            boundary_steps,
            last_input,
            last_shift_accepted,
            streaming,
            hud,
            audio_paused,
            audio_reset_serial,
            audio_throttle,
        } = self;
        Drive {
            initial_sector,
            vehicle,
            world,
            custom_collision,
            props,
            parts,
            pursuit,
            garage_car,
            sites,
            police_scenario,
            race,
            civilian,
            civilian_lights,
            traffic,
            traffic_audio_enabled,
            traffic_visuals_enabled,
            traffic_preview,
            traffic_preview_time,
            traffic_snapshot,
            population,
            camera_eye,
            camera_target,
            camera_anchor,
            camera_obstacles,
            modern_camera,
            native_camera,
            camera_vehicle_state,
            camera_up,
            camera_fov_turn_units,
            presentation_camera,
            camera_pending_time,
            camera_look,
            camera_stretch_speed,
            camera_recording_fov,
            lift,
            suspension_rest,
            elapsed,
            collision_steps,
            boundary_steps,
            last_input,
            last_shift_accepted,
            streaming,
            hud,
            audio_paused,
            audio_reset_serial,
            audio_throttle,
            audio: None,
            pursuit_output: None,
        }
    }
}

pub fn load(root: &Path) -> Result<(Scene, Drive, String), Box<dyn Error>> {
    load_at(root, None)
}
pub fn load_at(
    root: &Path,
    spawn: Option<(Vec3, f32)>,
) -> Result<(Scene, Drive, String), Box<dyn Error>> {
    let loaded = load_world(root, spawn, rockport_document::SceneKind::Rockport, &[])?;
    Ok((loaded.scene, loaded.driver, loaded.report))
}

pub(crate) struct LoadedWorld {
    pub scene: Scene,
    pub driver: Drive,
    pub report: String,
    pub rockport_loader: Option<rockport_assets::sector::SectorLoader>,
}

/// The studio uses the same assembled, width-calibrated model as the driver.
/// Its shell is still at ride height here. The simulation adds the full-droop
/// suspension reference only after the preview has been submitted.
struct BmwModel {
    scene: Scene,
    report: String,
    wheels: rockport_assets::attributes::Wheels,
    hubs: [Vec3; 4],
    centers: [Vec3; 4],
}

fn bmw_model(root: &Path, attributes: &[u8]) -> nfsmw_render::Result<BmwModel> {
    let (mut scene, report) = rockport_assets::bmw::load_with_car(root, "BMWM3GTRE46")?;
    let wheels = rockport_assets::attributes::wheels(attributes, "BMWM3GTRE46")?;
    let axle_midpoint = (wheels.vectors[0][0] + wheels.vectors[2][0]) * 0.5;
    let centers = wheels
        .vectors
        .map(|v| Vec3::new(-v[1] * WIDTH_SCALE, v[2], -v[0] + axle_midpoint));
    // The attribute X offset in driving space is the OUTER mounting
    // plane. Find each hub from its tire cross-section before applying
    // chassis-only width calibration. Brakes use the same kingpin.
    let mut hubs = centers;
    for (slot, hub) in hubs.iter_mut().enumerate() {
        let tread = scene
            .meshes
            .iter()
            .find(|mesh| {
                mesh.name.contains("::TIRE_KIT00_TREAD::")
                    && mesh.name.ends_with(&format!("::{slot}"))
            })
            .ok_or("missing BMW wheel tread")?;
        let (lo, hi) = tread
            .vertices
            .iter()
            .map(|v| v.position[2])
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), x| {
                (lo.min(x), hi.max(x))
            });
        hub.x = (lo + hi) * 0.5;
    }
    for mesh in &mut scene.meshes {
        let solid = mesh.name.split("::").next().unwrap_or("");
        let width = if solid.ends_with("_TIRE_A") || solid.ends_with("_BRAKE_A") {
            1.
        } else {
            WIDTH_SCALE
        };
        for v in &mut mesh.vertices {
            // M1 +X-forward -> driving -Z-forward, centered between axles.
            let [x, y, z] = v.position;
            v.position = [z * width, y, -x + axle_midpoint];
            let [x, y, z] = v.normal;
            v.normal = Vec3::new(z / width, y, -x).normalize_or_zero().to_array();
        }
    }
    Ok(BmwModel {
        scene,
        report,
        wheels,
        hubs,
        centers,
    })
}

/// Load the neutral player model for GPU captures without preparing a world.
pub fn load_studio_car(root: &Path) -> nfsmw_render::Result<Scene> {
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    Ok(bmw_model(root, &attributes)?.scene)
}

/// Completed CPU work. The callback may cancel if the window has closed.
pub(crate) enum Loaded<'a> {
    Player(&'a Scene),
    SectorIndex,
    Streets,
    Handling,
    Props,
}

pub(crate) fn load_world(
    root: &Path,
    spawn: Option<(Vec3, f32)>,
    kind: rockport_document::SceneKind,
    authored: &[(uuid::Uuid, rockport_assets::props::OriginalProp)],
) -> Result<LoadedWorld, Box<dyn Error>> {
    load_world_with_unit(root, spawn, kind, authored, None, None, false, &mut |_| Ok(()))
}

pub(crate) fn load_world_with_unit(
    root: &Path,
    spawn: Option<(Vec3, f32)>,
    kind: rockport_document::SceneKind,
    authored: &[(uuid::Uuid, rockport_assets::props::OriginalProp)],
    unit: Option<crate::pursuit_grounds::Unit>,
    installed_model: Option<rockport_assets::vehicles::VehicleModel>,
    career_spawn: bool,
    loaded: &mut dyn FnMut(Loaded<'_>) -> nfsmw_render::Result<()>,
) -> Result<LoadedWorld, Box<dyn Error>> {
    let race_grid = kind == rockport_document::SceneKind::RaceTestingGrounds;
    let testing = kind != rockport_document::SceneKind::Rockport && !race_grid;
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let bmw = unit
        .is_none_or(|unit| unit.name == rockport_assets::vehicles::RACE_BMW.name)
        .then(|| bmw_model(root, &attributes))
        .transpose()?;
    if let Some(car) = &bmw {
        loaded(Loaded::Player(&car.scene))?;
    }
    let mut rockport_loader = (!testing)
        .then(|| rockport_assets::sector::SectorLoader::new(root))
        .transpose()?;
    loaded(Loaded::SectorIndex)?;
    let (mut scene, sector_report, initial_sector, world) = if testing {
        let (scene, triangles, barriers) = if unit.is_some() {
            crate::pursuit_grounds::terrain()
        } else {
            let (scene, ground) = crate::testing_grounds::terrain();
            (scene, ground, Vec::new())
        };
        let ground_count = triangles.len();
        let mut world = CollisionWorld::new(triangles.clone())?;
        // The authored surface supports both suspension queries and rigid
        // props/fragments. Wheel support alone does not populate body faces.
        world.set_static_geometry(
            triangles
                .into_iter()
                .chain(barriers)
                .enumerate()
                .map(
                    |(id, triangle)| nfsmw_vehicle::static_collision::CollisionTriangle {
                        owner: None,
                        triangle,
                        sector: 0,
                        resource: u32::from(id >= ground_count),
                        triangle_id: id as u32 | if id >= ground_count { 0x8000_0000 } else { 0 },
                        material: 0,
                    },
                )
                .collect(),
        )?;
        (
            scene,
            "Engine-authored testing surface".into(),
            0,
            world,
        )
    } else {
        let loader = rockport_loader.as_mut().expect("Rockport asset loader");
        let initial_sector = if let Some((position, _)) = spawn {
            if !position.is_finite() {
                return Err("spawn position must be finite".into());
            }
            loader
                .streaming_inventory()?
                .iter()
                .min_by(|a, b| {
                    let distance = |s: &rockport_assets::sector::SectorInfo| {
                        let min = Vec3::from(s.bounds_min);
                        let max = Vec3::from(s.bounds_max);
                        position.distance_squared(position.clamp(min, max))
                    };
                    distance(a).total_cmp(&distance(b))
                })
                .ok_or("empty scenery inventory")?
                .id
        } else {
            141
        };
        let ((scene, sector_report, _), collision) = loader.load_with_collision(initial_sector)?;
        let bounds = loader
            .inventory()?
            .into_iter()
            .find(|s| s.id == initial_sector)
            .ok_or("initial sector bounds absent")?;
        let surfaces = crate::streaming::surfaces(&scene);
        let mut world = crate::ground_world::build(
            collision, &bounds, &attributes, surfaces.support, surfaces.obstacles,
        )?;
        world.set_movable_obstacles(surfaces.movable);
        // An event start may straddle a sector boundary, or the closest
        // bounding box can belong to a non-drivable overlay. Supply wheel
        // support for the whole grid until the first streaming admission.
        if let Some((origin, _)) = spawn.filter(|_| race_grid || career_spawn) {
            let mut sectors = vec![std::sync::Arc::new(world)];
            let roads = if career_spawn {
                let visibility = nfsmw_formats::world_visibility::WorldVisibility::parse(
                    &std::fs::read(root.join("TRACKS/L2RA.BUN"))?,
                )?;
                crate::project::career_start_disks(origin, &visibility, &loader.scene_owners()?)
            } else {
                Default::default()
            };
            for sector in loader.streaming_inventory()? {
                let near = origin.clamp(sector.bounds_min.into(), sector.bounds_max.into());
                if sector.id == initial_sector
                    || (near.distance_squared(origin) > 45. * 45. && !roads.contains(&sector.id))
                {
                    continue;
                }
                let geometry = loader.collision_geometry(sector.id)?;
                if !geometry.triangles.is_empty() || !geometry.walls.is_empty() {
                    sectors.push(std::sync::Arc::new(crate::ground_world::build(
                        geometry, &sector, &attributes, Vec::new(), Vec::new(),
                    )?));
                }
            }
            world = CollisionWorld::from_sectors(sectors)?;
        }
        (scene, sector_report, initial_sector, world)
    };
    loaded(Loaded::Streets)?;
    let spawn = if race_grid {
        spawn.map(|pose| crate::racing::Course::supported(pose, &world))
    } else if career_spawn {
        spawn.map(|(position, yaw)| (crate::project::career_spawn(position, &world), yaw))
    } else { spawn };
    let (camera_profiles, camera_report) = crate::camera_profile::read(&attributes)?;
    let camera_keys =
        crate::camera_profile::read_response_keys(&crate::player_tables::read(root)?, 2)?;
    let (native_profile, native_report) = crate::native_handling::read(root, &attributes, 0)?;
    let camera_stretch_speed = unit.map_or(native_profile.engine_speed_divisor, |unit| unit.camera_speed_divisor());
    // The assembled car is at static ride height. The force adapter reports
    // absolute travel from full droop, including the load of the car itself.
    // Solve k*x*(1+progressive*x) = axle load per wheel. Offset the shell
    // once, leaving the rolling contact patches and all physics inputs alone.
    let forces = &native_profile.forces;
    let front_load = native_profile.com.front_bias_percent * native_profile.com.percent_units;
    let mut rest = [0.; 2];
    for (axle, fraction) in [front_load, 1. - front_load].into_iter().enumerate() {
        let spring = forces.suspension[axle];
        let load = 0.5 * fraction * forces.mass * forces.gravity;
        let linear = load / spring.spring_stiffness;
        rest[axle] = (2. * linear / (1. + (1. + 4. * spring.progressive * linear).sqrt()))
            .clamp(0., forces.max_travel[axle]);
    }
    let rest_height = (rest[0] + rest[1]) * 0.5;
    let handling = native_profile.into_config();
    let (
        vehicle, parts, lift, hud_engine_domain, car_report, mut powertrain_report,
        wheel_dimensions, pursuit,
    ) = if let Some(unit) = unit.filter(|_| testing) {
        let (parts, pursuit) = police_model(&mut scene, unit, installed_model);
        let spawn = spawn.unwrap_or((crate::pursuit_grounds::START, 0.));
        (
            unit.vehicle(&world, spawn, handling)?, parts, 0., unit.rpm_limit(), unit.name.into(),
            "Engine-authored unit with native player dynamics and static contact solver.".into(),
            [0.; 3], Some(Box::new(pursuit)),
        )
    } else if let Some(unit) = unit.filter(|_| bmw.is_none()) {
        let model = installed_model.ok_or("Missing installed career vehicle")?;
        let parts = install_car_model(&mut scene, model);
        let spawn = spawn.unwrap_or((Vec3::new(373.0, 168.0, -2468.0), 0.54));
        (
            unit.build_vehicle(&world, spawn, handling, true)?, parts, 0., unit.rpm_limit(),
            unit.name.into(), "Installed career vehicle with configured player handling.".into(),
            [unit.wheelbase, unit.track, unit.radius], None,
        )
    } else {
        let BmwModel {
            scene: mut car,
            report: car_report,
            wheels,
            hubs,
            centers,
        } = bmw.ok_or("missing BMW player model")?;
        let lift = wheels.vectors[0][3] - wheels.vectors[0][2];
        let mut parts = Vec::new();
        for m in &mut car.meshes {
            let solid = m.name.split("::").next().unwrap_or("");
            let instance: usize = m
                .name
                .rsplit("::")
                .next()
                .ok_or("missing car instance")?
                .parse()?;
            let wheel = if solid.ends_with("_FRONT_TIRE_A") {
                Some((hubs[instance], instance < 2, true))
            } else if solid.ends_with("_FRONT_BRAKE_A") {
                Some((hubs[instance], true, m.name.contains("ROTOR")))
            } else if solid.ends_with("_REAR_BRAKE_A") {
                Some((hubs[instance + 2], false, m.name.contains("ROTOR")))
            } else {
                None
            };
            if wheel.is_none() {
                for vertex in &mut m.vertices {
                    vertex.position[1] += rest_height;
                }
            }
            parts.push(CarPart {
                index: scene.meshes.len() + parts.len(),
                wheel,
            });
        }
        scene.meshes.extend(car.meshes);
        let config = nfsmw_vehicle::Config {
            wheel_offsets: [centers[0], centers[1], centers[3], centers[2]]
                .map(|v| Vec3::new(v.x, 0., v.z)),
            wheel_radius: wheels.vectors[0][3],
        };
        let wheel_dimensions = [
            wheels.vectors[0][0] - wheels.vectors[2][0],
            (wheels.vectors[0][1] - wheels.vectors[1][1]).abs(),
            wheels.vectors[0][3],
        ];
        if let Some(unit) = unit {
            let spawn = spawn.ok_or("Career start requires a race grid")?;
            (unit.build_vehicle(&world, spawn, handling, true)?, parts, lift, unit.rpm_limit(),
             car_report, "Career start BMW drivetrain.".into(), wheel_dimensions, None)
        } else {
            let mut vehicle = Vehicle::spawn_with_config(
                &world,
                spawn.map_or(Vec3::new(373.0, 168.0, -2468.0), |s| s.0),
                spawn.map_or(0.54, |s| s.1),
                config,
            )?;
            let (powertrain, mut powertrain_report) = crate::powertrain::read(&attributes)?;
            vehicle.configure_powertrain(powertrain)?;
            let dynamics = crate::powertrain::read_dynamics(&attributes)?;
            let hud_engine_domain = dynamics.domain_upper_rpm;
            vehicle.configure_powertrain_dynamics(dynamics)?;
            let (wheelbase, track) = crate::powertrain::read_steering_dimensions(&attributes)?;
            vehicle.configure_steering_dimensions(wheelbase, track)?;
            // Derived racer IVehicle8aa828+30 ->6880c0 returns owner144, initialized0
            // at6891fe. Damage/performance/controller interfaces are absent in this host.
            vehicle.configure_native_handling(handling)?;
            powertrain_report.push_str(&format!("Visual spring sag front/rear {rest:?} m, shell reference lift {rest_height} m. Hubs {hubs:?}\n"));
            powertrain_report.push_str(&native_report);
            powertrain_report.push_str(&format!("Native force adapter ACTIVE: per-wheel suspension, tire slip/grip/braking, differential, force/torque accumulation, body integration and aero. Independent front-wheel directions use native split with chassis wheelbase {wheelbase}, track {track}. Native crank/clutch coupling and induction spool are active. Native central player steering is active; ordinary original automatic decisions, shift timers and clutch transitions are active. Original pedal/direction/idle-brake arithmetic is active with declared host signed-speed input; original speed cache/device override, spatial collision selection remains provisional; original collision strips and surface collections are active; original driving parity is unmeasured.\n"));
            (vehicle, parts, lift, hud_engine_domain, car_report, powertrain_report, wheel_dimensions, None)
        }
    };
    loaded(Loaded::Handling)?;
    powertrain_report.push_str(&camera_report);
    let mut props = crate::props::PropRuntime::default();
    if !testing
        || authored.iter().any(|(_, source)| {
            source.destruction.is_some()
                || source.kind == rockport_assets::props::PropKind::BreakableGlass
        })
    {
        let destruction = if let Some(loader) = &rockport_loader {
            loader.prop_catalog().destruction.clone()
        } else {
            let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
            std::sync::Arc::new(
                rockport_assets::destruction::StorefrontResources::from_sources(
                    &track,
                    &attributes,
                )?,
            )
        };
        props.preload_destruction(root, destruction)?;
    }
    if testing {
        // Authored tests do not stream sectors. Prepare the same original
        // programs and visuals, once for each resource actually in the scene.
        let resources: std::collections::BTreeMap<_, _> = authored
            .iter()
            .filter_map(|(_, source)| source.barrel.as_ref())
            .map(|r| ((r.solid_key, r.collision_key), std::sync::Arc::clone(r)))
            .collect();
        props.preload_barrels(root, resources.into_values())?;
    } else if let Some(loader) = &mut rockport_loader {
        props.preload_barrels(root, loader.prop_catalog().barrel_resources().cloned())?;
        props.sync(loader.load_prop_registrations(initial_sector)?, 0.);
    }
    loaded(Loaded::Props)?;
    let mut drive = Drive {
        initial_sector,
        vehicle,
        world,
        custom_collision: None,
        props,
        parts,
        pursuit,
        garage_car: unit.filter(|_| !testing).map(Box::new),
        sites: Default::default(),
        police_scenario: None,
        race: None,
        civilian: None,
        civilian_lights: LightState::default(),
        traffic: Vec::new(),
        traffic_audio_enabled: true,
        traffic_visuals_enabled: true,
        traffic_preview: Default::default(),
        traffic_preview_time: 0.,
        traffic_snapshot: Vec::new(),
        population: None,
        camera_eye: Vec3::ZERO,
        camera_target: Vec3::ZERO,
        camera_anchor: Vec3::ZERO,
        camera_obstacles: true,
        modern_camera: None,
        native_camera: crate::native_chase::NativeChase::new(camera_profiles.close, camera_keys),
        camera_vehicle_state: crate::native_chase::VehicleCameraState::default(),
        camera_up: Vec3::Y,
        camera_fov_turn_units: 0,
        presentation_camera: false,
        camera_pending_time: 0.,
        camera_look: Default::default(),
        camera_stretch_speed,
        camera_recording_fov: false,
        lift,
        suspension_rest: if unit.is_some() && lift == 0. { 0. } else { rest_height },
        elapsed: 0.,
        collision_steps: 0,
        boundary_steps: 0,
        last_input: DrivingInput::default(),
        last_shift_accepted: None,
        streaming: None,
        hud: match unit.map_or(0, |u| u.custom_hud) {
            0 => crate::hud_assets::load(root, hud_engine_domain)?,
            id => crate::hud_assets::load_variant(root, hud_engine_domain, id)?,
        },
        audio: None,
        pursuit_output: None,
        audio_paused: false,
        audio_reset_serial: 0,
        audio_throttle: 0.,
    };
    drive.update_camera(1.0);
    if testing {
        let report = format!(
            "{}\nEngine-authored ground, {} support triangles.\n{car_report}\n{powertrain_report}",
            kind.title(),
            drive.world.triangle_count()
        );
        return Ok(LoadedWorld {
            scene,
            driver: drive,
            report,
            rockport_loader,
        });
    }
    let report = format!("M3 BMW M3 GTR / Rockport 141\nOriginal assets; independent Rust runtime.\nCollision triangles: {}. Car render parts: {}. Body ground lift: {lift:.4}.\nWheelbase {:.4}, track {:.4}, radius {:.4} from original BMW attribute data.\nDriving dynamics, collision selection and chase camera are provisional reconstruction rules; original behavioral equivalence is not established.\nOriginal CARP collision strips supply wheel support and surface keys. M6.2 decodes original wall rectangles and uses a provisional swept oriented chassis and impulse response. Camera obstruction still uses visual meshes; native impact parity remains unmeasured. All scene data is local/read-only.\n\n{sector_report}\n{car_report}", drive.world.triangle_count(),drive.parts.len(), wheel_dimensions[0], wheel_dimensions[1], wheel_dimensions[2]);
    Ok(LoadedWorld {
        scene,
        driver: drive,
        report: format!("{report}\nDriving body width scale: {WIDTH_SCALE}. BMW wheel and brake assemblies use authored width and tread-centered pivots. Physics support offsets are unchanged.\n{powertrain_report}"),
        rockport_loader,
    })
}

impl Drive {
    pub(crate) fn audio_snapshot(&self) -> crate::audio_state::State {
        crate::audio_state::State::read(
            &self.vehicle,
            self.audio_throttle,
            self.audio_paused || (self.race.as_ref().is_some_and(|r| r.complete()) && !self.in_post_race_chase()),
            self.audio_reset_serial,
        )
    }
    pub fn pursuit_status(&self) -> Option<crate::pursuit_grounds::Status> {
        self.pursuit.as_ref().map(|patrol| patrol.status)
    }

    pub fn set_pursuit_equipment(&mut self, lights: bool, siren: bool) {
        if let Some(patrol) = &mut self.pursuit {
            patrol.status.lights = lights;
            patrol.status.siren = siren;
            self.publish_audio();
        }
    }

    fn publish_audio(&mut self) {
        if let Some(patrol) = &self.pursuit {
            if self.pursuit_output.is_some() {
                patrol.publish(self.hud_frame().rpm, self.audio_throttle, self.audio_paused);
            }
            return;
        }
        if self.audio.is_none() {
            return;
        }
        let state = self.audio_snapshot();
        if let Some(audio) = &mut self.audio {
            let forward = (self.camera_target - self.camera_eye).normalize_or_zero();
            audio.update_environment(
                crate::audio_environment::Listener {
                    position: self.camera_eye,
                    car_position: self.vehicle.state.position,
                    forward: Vec3::new(forward.x, 0., forward.z).normalize_or_zero(),
                },
                &self.props.bodies,
            );
            let traffic_profile = nfsmw_render::profile::span("traffic.audio_publish");
            let mut frame = crate::traffic_audio::Frame::default();
            let mut priority = [0.; crate::traffic_audio::VOICES];
            for car in self.traffic.iter().filter(|_| self.traffic_audio_enabled) {
                let position = car.state.position;
                let mut gain = audio.traffic_gain(position);
                let load = car.driver.applied.throttle.clamp(0., 1.);
                gain.iter_mut().for_each(|gain| *gain *= 0.6 + 0.4 * load);
                let score = gain[0].max(gain[1]) * (1. + car.horn);
                let Some((index, &weakest)) = priority.iter().enumerate()
                    .min_by(|(_, a), (_, b)| f32::total_cmp(a, b)) else { continue };
                if score <= weakest {
                    continue;
                }
                priority[index] = score;
                let heading = (position - self.camera_eye).normalize_or_zero();
                let doppler = (343. + self.vehicle.state.velocity.dot(heading))
                    / (343. + car.state.velocity.dot(heading)).max(100.);
                let train = &car.driver.drivetrain;
                let engine_rpm = if self.traffic_preview == crate::traffic_grounds::EffectPreview::Rev
                    && self.traffic_preview_time > 0. && self.traffic.first().is_some_and(|first| first.effect_id == car.effect_id)
                {
                    let ramp = 1. - (self.traffic_preview_time / 0.75 - 1.).abs();
                    train.idle_rpm + ramp * (train.limiter_rpm - train.idle_rpm)
                } else {
                    car.state.engine_rpm
                };
                let rpm = (engine_rpm.max(train.idle_rpm) - train.idle_rpm)
                    / (train.limiter_rpm - train.idle_rpm).max(1.);
                frame.cars[index] = crate::traffic_audio::Source {
                    id: car.effect_id,
                    truck: car.truck_audio,
                    gain,
                    pitch: (0.67 + rpm.clamp(0., 1.) * 1.05) * doppler.clamp(0.75, 1.3),
                    gear: car.state.gear,
                    horn: car.horn,
                    skid: car.skid,
                };
            }
            if let Some(race) = &self.race {
                for (slot, car) in race.cars.iter().enumerate() {
                    if car.removed { continue; }
                    let (rpm, load) = car.engine_load();
                    let state = car.vehicle.state;
                    let mut gain = audio.traffic_gain(state.position);
                    gain.iter_mut().for_each(|g| *g *= 0.55 + 0.45 * load);
                    let score = gain[0].max(gain[1]);
                    let Some((index, &weakest)) = priority.iter().enumerate()
                        .min_by(|(_, a), (_, b)| f32::total_cmp(a, b)) else { continue };
                    if score <= weakest { continue; }
                    priority[index] = score;
                    let dir = (state.position - self.camera_eye).normalize_or_zero();
                    let doppler = (343. + self.vehicle.state.velocity.dot(dir))
                        / (343. + state.velocity.dot(dir)).max(100.);
                    frame.cars[index] = crate::traffic_audio::Source {
                        id: usize::MAX - slot - 1,
                        gain,
                        pitch: (0.55 + 1.3 * rpm.clamp(0., 1.)) * doppler.clamp(0.75, 1.3),
                        gear: state.gear,
                        ..Default::default()
                    };
                }
            }
            frame.air = self.police_scenario.as_ref().and_then(|scenario| scenario.air.as_ref())
                .and_then(|air| air.sound(self.camera_eye, self.vehicle.state.velocity, |p| audio.traffic_gain(p)));
            audio.publish_traffic(frame);
            drop(traffic_profile);
            audio.publish(state);
        }
    }
    pub fn enable_audio(&mut self, root: &Path) -> Result<(), String> {
        self.enable_audio_with_master(root, crate::MasterGain::new(1.))
    }
    fn traffic_voices(&self) -> bool {
        self.population.is_some() || !self.traffic.is_empty()
            || self.police_scenario.as_ref().is_some_and(|s| s.air.is_some())
    }
    /// Tap the same game mixer as the live device for fixed-step capture.
    /// Supply weather_audio once per presented frame, then begin_buffer and
    /// request rate / 120 stereo frames per simulated tick.
    pub fn enable_audio_capture(
        &mut self, root: &Path, rate: u32,
    ) -> Result<Box<dyn crate::AudioRender>, String> {
        if !(8000..=192000).contains(&rate) || self.audio.is_some() || self.pursuit_output.is_some() {
            return Err("invalid capture rate or audio already enabled".into());
        }
        if self.pursuit.is_some() || self.civilian.is_some() || !self.vehicle.native_forces_active() {
            return Err("audio capture requires a native player vehicle".into());
        }
        let (audio, renderer) = crate::audio::Audio::session_mix(
            root,
            self.audio_snapshot(),
            rate,
            self.traffic_voices(),
            self.garage_car.as_ref().and_then(|car| car.player_sound()),
        )?;
        self.audio = Some(audio);
        self.publish_audio();
        Ok(Box::new(renderer))
    }
    pub fn enable_audio_with_master(
        &mut self,
        root: &Path,
        master: crate::MasterGain,
    ) -> Result<(), String> {
        if let Some(patrol) = &self.pursuit {
            self.pursuit_output = Some(patrol.output(root, master)?);
            self.publish_audio();
            return Ok(());
        }
        if self.civilian.is_some() {
            return Ok(());
        }
        if !self.vehicle.native_forces_active() {
            return Err("vehicle audio requires the native BMW diagnostics".into());
        }
        self.audio = Some(crate::audio::Audio::start_session(
            root,
            self.audio_snapshot(),
            master,
            self.traffic_voices(),
            self.garage_car.as_ref().and_then(|car| car.player_sound()),
        )?);
        self.publish_audio();
        Ok(())
    }
    /// Isolated capture fixture; never used by the playable Rosewood path.
    pub fn diagnostic_flat_scene(&mut self, scene: &mut Scene) -> Result<(), String> {
        let start = self.parts.first().ok_or("car has no parts")?.index;
        scene.meshes = scene.meshes.split_off(start);
        for part in &mut self.parts {
            part.index -= start;
        }
        let origin = self.vehicle.state.position;
        let p = |x, z| origin + Vec3::new(x, 0., z);
        let corners = [
            p(-500., 500.),
            p(500., 500.),
            p(500., -500.),
            p(-500., -500.),
        ];
        self.world = CollisionWorld::new(vec![
            Triangle::new(corners[0], corners[1], corners[2]),
            Triangle::new(corners[0], corners[2], corners[3]),
        ])?;
        scene.meshes.push(nfsmw_render::Mesh {
            environment: None,
            name: "diagnostic flat checker; not Rockport geometry".into(),
            vertices: corners
                .into_iter()
                .zip([[0., 0.], [100., 0.], [100., 100.], [0., 100.]])
                .map(|(position, uv)| nfsmw_render::Vertex {
                    position: position.to_array(),
                    normal: [0., 1., 0.],
                    uv,
                    color: [1.; 4],
                })
                .collect(),
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: nfsmw_render::Texture {
                width: 2,
                height: 2,
                rgba: vec![
                    90, 90, 90, 255, 115, 115, 115, 255, 115, 115, 115, 255, 90, 90, 90, 255,
                ]
                .into(),
            },
            tint: [1.; 4],
            transparent: false,
        });
        Ok(())
    }
    /// Synthetic contact-contract fixtures only; preserves the installed BMW and camera.
    pub(crate) fn diagnostic_ground_scene(
        &mut self,
        scene: &mut Scene,
        triangles: &[Triangle],
    ) -> Result<(), String> {
        let start = self.parts.first().ok_or("car has no parts")?.index;
        scene.meshes = scene.meshes.split_off(start);
        for part in &mut self.parts {
            part.index -= start;
        }
        let mut vertices = Vec::new();
        for t in triangles {
            let normal = (t.b - t.a).cross(t.c - t.a).normalize_or_zero().to_array();
            for p in [t.a, t.b, t.c] {
                vertices.push(nfsmw_render::Vertex {
                    position: p.to_array(),
                    normal,
                    uv: [p.x / 2., p.z / 2.],
                    color: [1.; 4],
                });
            }
        }
        scene.meshes.push(nfsmw_render::Mesh {
            environment: None,
            name: "SYNTHETIC ground contract fixture; not Rockport".into(),
            indices: (0..vertices.len() as u32).collect(),
            vertices,
            texture: nfsmw_render::Texture {
                width: 2,
                height: 2,
                rgba: vec![
                    90, 90, 90, 255, 150, 150, 150, 255, 150, 150, 150, 255, 90, 90, 90, 255,
                ]
                .into(),
            },
            tint: [1.; 4],
            transparent: false,
        });
        Ok(())
    }
    pub fn streaming_ready(&self) -> bool {
        self.streaming.as_ref().is_some_and(|s| s.ready())
    }
    pub fn sector_resident(&self, id: u32) -> bool {
        self.streaming
            .as_ref()
            .is_some_and(|s| s.resident.contains_key(&id))
    }
    pub fn enable_rockport(&mut self, root: &Path, scene: &mut Scene) -> Result<(), String> {
        let loader =
            rockport_assets::sector::SectorLoader::new(root).map_err(|error| error.to_string())?;
        self.enable_rockport_with_loader(root, scene, loader)
    }

    pub(crate) fn enable_rockport_with_loader(
        &mut self,
        root: &Path,
        scene: &mut Scene,
        loader: rockport_assets::sector::SectorLoader,
    ) -> Result<(), String> {
        let start = self.parts.first().ok_or("car has no parts")?.index;
        let car = scene.meshes.split_off(start);
        let initial = Scene {
            meshes: std::mem::replace(&mut scene.meshes, car),
        };
        for part in &mut self.parts {
            part.index -= start;
        }
        for vehicle in &mut self.traffic {
            vehicle.meshes = vehicle.meshes.start - start..vehicle.meshes.end - start;
        }
        self.streaming = Some(crate::streaming::Streaming::from_loaded_sector(
            root,
            loader,
            initial,
            self.initial_sector,
        )?);
        Ok(())
    }
    /// Headless regression consumes CPU-prepared sectors without GPU resources.
    pub fn headless_stream_poll(&mut self) {
        let updates = self.take_scene_updates();
        let ids: Vec<_> = updates
            .iter()
            .filter_map(|u| match u {
                nfsmw_render::SceneUpdate::Load { id, .. }
                | nfsmw_render::SceneUpdate::PreparedLoad { id, .. } => Some(*id),
                _ => None,
            })
            .collect();
        self.sectors_ready(&ids);
    }
    pub(crate) fn set_stream_horizon(&mut self, seconds: f32) {
        if let Some(stream) = &mut self.streaming {
            stream.horizon = seconds;
        }
    }
    fn stream_tick(&mut self) {
        let _profile = nfsmw_render::profile::span("drive.stream_tick");
        let Some(stream) = &mut self.streaming else {
            return;
        };
        // Include late-arriving units and roadblock leases at high Heat.
        // Vehicles near the player share the player's existing road plan.
        // Ten primary slots, a roadblock, two SUVs and the elite unit.
        let mut actors = [(Vec3::ZERO, Vec3::ZERO); 21];
        let mut count = 0;
        if let Some(race) = &self.race {
            for car in &race.cars {
                if car.removed { continue; }
                let s = car.vehicle.state;
                actors[count] = (s.position, s.velocity);
                count += 1;
            }
        }
        if let Some(scenario) = &self.police_scenario {
            let target = scenario.target.and_then(|id| self.traffic.iter().find(|car| car.effect_id == id));
            for state in target.map(|car| car.state).into_iter()
                .chain(scenario.cars.iter().map(|car| car.vehicle.state))
                .take(actors.len() - count)
            {
                if state.position.distance_squared(self.vehicle.state.position) > 12. * 12. {
                    actors[count] = (state.position, state.velocity);
                    count += 1;
                }
            }
        }
        stream.sight = self.camera_target - self.camera_eye;
        let state = self.vehicle.state;
        let reach = (state.velocity.length() * stream.horizon + 120.).min(600.);
        stream.route = std::array::from_fn(|i| {
            let metres = reach * (i + 1) as f32 / 6.;
            if let Some(race) = &self.race {
                return race.preload_point(metres);
            }
            let dots = &self.police_scenario.as_ref()?.dispatch.as_ref()?.dots;
            let [x, z] = dots.get((metres / 10.) as usize - 1).copied().flatten()?;
            Some(Vec3::new(x, state.position.y, z))
        });
        if stream.tick_with_pursuit(
            self.vehicle.state.position,
            state.velocity,
            self.camera_eye,
            &actors[..count],
        ) {
            let _rebuild_profile = nfsmw_render::profile::span("drive.collision_rebuild");
            match stream.collision_world() {
                Ok(world) => self.replace_collision_world(world),
                Err(error) => stream.error = Some(error),
            }
        }
    }
    /// Camera-only diagnostics may move the observed pose without stepping physics.
    pub(crate) fn diagnostic_camera_update(&mut self, dt: f32) {
        self.update_camera(dt);
    }

    /// Synthetic grade fixtures render their own plane; no native road claim.
    pub(crate) fn diagnostic_disable_camera_obstacles(&mut self) {
        self.camera_obstacles = false;
    }

    pub fn set_recording_projection(&mut self, enabled: bool) {
        self.camera_recording_fov = enabled;
    }

    pub fn modern_chase(&self) -> bool {
        self.modern_camera.is_some()
    }

    pub(crate) fn set_submix(&self, engine: f32, effects: f32, scanner: f32) {
        if let Some(audio) = &self.audio {
            audio.set_submix(engine, effects, scanner);
        }
    }

    pub(crate) fn stabilize_camera(&mut self, enabled: bool) {
        if let Some(camera) = &mut self.modern_camera {
            camera.stabilize = enabled;
        }
    }

    pub fn set_modern_chase(&mut self, enabled: bool) {
        if enabled != self.modern_chase() {
            self.modern_camera = enabled.then(Default::default);
            self.update_camera(1.);
        }
    }

    pub(crate) fn select_chase_camera(
        &mut self,
        root: &Path,
        close: bool,
    ) -> Result<(), Box<dyn Error>> {
        let (profiles, _) =
            crate::camera_profile::read(&std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?)?;
        let profile = if close { profiles.close } else { profiles.far };
        let keys = crate::camera_profile::read_response_keys(
            &crate::player_tables::read(root)?,
            profile.index,
        )?;
        self.modern_camera = None;
        self.native_camera = crate::native_chase::NativeChase::new(profile, keys);
        self.update_camera(1.);
        Ok(())
    }

    fn sample_modern(&mut self, dt: f32) {
        if let Some(camera) = &mut self.modern_camera {
            let s = self.vehicle.state;
            let translation = self.civilian.as_ref().map_or_else(
                || self.vehicle.render_body_translation(self.lift),
                |driver| s.position - Vec3::Y * driver.height,
            );
            camera.record(
                s,
                translation,
                self.vehicle.suspension_displacements(),
                self.vehicle.nitrous_remaining(),
                dt,
            );
        }
    }

    fn finish_camera_tick(&mut self, dt: f32) {
        if self.presentation_camera {
            self.sample_modern(dt);
        } else {
            self.update_camera(dt);
        }
    }

    fn update_camera(&mut self, dt: f32) {
        self.sample_modern(if dt >= 1. { 0. } else { dt });
        self.present_camera(dt, 1.);
    }

    fn present_camera(&mut self, dt: f32, fraction: f32) {
        let _profile = nfsmw_render::profile::span("drive.camera");
        let reset = dt >= 1.;
        let dt = if reset { 0. } else { dt };
        let (output, anchor) = if let Some(camera) = &mut self.modern_camera {
            let sample = camera.sample(fraction);
            (sample.pose, sample.car.position)
        } else {
            let s = &self.vehicle.state;
            let forward = (Quat::from_rotation_y(s.yaw) * Quat::from_rotation_x(s.pitch)) * -Vec3::Z;
            let response_world = self
                .camera_vehicle_state
                .update(s.position, s.velocity, forward, dt, reset);
            let output = self.native_camera.update(crate::native_chase::ChaseInput {
                anchor: s.position,
                velocity: s.velocity,
                forward,
                response_world,
                speed: s.velocity.length(),
                stretch_speed: self.camera_stretch_speed,
                distance_scale: 1.,
                dt,
                reset,
            });
            (crate::camera_framing::apply(output, self.native_camera.profile_index()), s.position)
        };
        let output = self.camera_look.apply(output, anchor, self.last_input, dt);
        (self.camera_eye, self.camera_target) = if self.camera_obstacles {
            crate::camera_framing::avoid_obstacles(
                &self.world, anchor, output.eye, output.target, self.modern_camera.as_mut(), dt, reset,
            )
        } else {
            (output.eye, output.target)
        };
        self.camera_anchor = anchor;
        self.camera_up = output.up;
        self.camera_fov_turn_units = output.fov_turn_units;
    }
}
impl Driver for Drive {
    fn weather_audio(&mut self, sample: nfsmw_render::weather::WeatherSample) {
        if let Some(audio) = &self.audio {
            audio.weather.force_push(sample);
        } else if let Some((_, weather)) = &self.pursuit_output {
            weather.force_push(sample);
        }
    }
    fn player_name(&self) -> &'static str {
        if let Some(civilian) = &self.civilian {
            civilian.definition.name
        } else if let Some(patrol) = &self.pursuit {
            patrol.status.unit.name
        } else if let Some(car) = &self.garage_car {
            car.name
        } else {
            "BMW M3 GTR"
        }
    }
    fn player_meshes(&self) -> std::ops::Range<usize> {
        // Parts are appended together and rebased when the sector moves
        // into streaming. NPCs, project scenery and effects are separate.
        let start = self.parts.first().map_or(0, |part| part.index);
        start..start + self.parts.len()
    }
    fn player_suspension_rest(&self) -> f32 {
        if self.civilian.is_some() || self.pursuit.is_some() {
            0.
        } else {
            self.suspension_rest
        }
    }
    fn career(&self) -> Option<nfsmw_render::menu::Career> {
        let status = self.pursuit_career()?;
        Some(nfsmw_render::menu::Career {
            total_bounty: status.total_bounty,
            cash: status.cash,
            completed_goals: status.completed_goals,
            goal_count: status.goal_count,
            objective: status.objective,
            strikes: status.strikes,
        })
    }
    fn presentation_paused(&mut self, paused: bool) {
        self.audio_paused = paused;
        self.publish_audio();
    }
    fn toggle_chase_camera(&mut self) {
        self.set_modern_chase(!self.modern_chase());
    }
    fn presentation_started(&mut self) {
        self.presentation_camera = true;
    }
    fn update_visuals(&mut self, dt: f32) {
        self.present_interpolated(dt, 1.);
    }
    fn present_interpolated(&mut self, dt: f32, fraction: f32) {
        if self.modern_chase() {
            // Only the pose is sampled here. Spring integration already ran
            // once per fixed step. Raycast once for the displayed boom.
            self.present_camera(dt, fraction);
            return;
        }
        // Original scheduler ctor6660ff uses0x3c888889 (1/60s);642e60
        // returns aggregate N*step and64a680 calls the camera once afterward.
        // Keep the established120Hz vehicle simulation independent of this clock.
        let quantum = f32::from_bits(0x3c88_8889);
        self.camera_pending_time += dt;
        let ticks = (self.camera_pending_time / quantum).trunc();
        if ticks >= 1. {
            let elapsed = ticks * quantum;
            self.camera_pending_time -= elapsed;
            self.update_camera(elapsed);
        }
    }
    fn hud_assets(&self) -> Option<nfsmw_render::hud::HudAssets> {
        Some(self.hud.clone())
    }
    fn hud_frame(&self) -> nfsmw_render::hud::HudState {
        use nfsmw_render::hud::{MapCar, MapState};
        let marker = |vehicle: &Vehicle, lights| MapCar {
            xz: [vehicle.state.position.x, vehicle.state.position.z],
            yaw: vehicle.state.yaw,
            lights,
        };
        let mut map = MapState {
            player: marker(&self.vehicle, false),
            flash: ((self.elapsed * 60.) as u32 % 9) as u8,
            ..Default::default()
        };
        let mut mobile_units = 0;
        if let Some(scenario) = &self.police_scenario {
            if let Some(dispatch) = scenario.dispatch.as_ref().filter(|d|d.campaign && self.race.is_none()) {
                map.course = dispatch.dots;
                self.sites.markers(&mut map, self.vehicle.state.position);
            }
            let active = scenario.dispatch.as_ref().is_none_or(|dispatch|
                dispatch.status.phase == crate::police_spawn::Phase::Pursuing);
            if active {
                self.sites.markers(&mut map, self.vehicle.state.position);
                map.air = scenario.air.as_ref().and_then(AirSupport::marker);
                map.rotor_angle = self.elapsed * 23.;
                map.roadblock = scenario.block.as_ref().and_then(Roadblock::site).map(|v| [v.x, v.z]);
                map.spikes = scenario.block.as_ref().is_some_and(Roadblock::has_spikes);
                let units = scenario.cars.iter().filter(|car| car.patrol.status.damage < 1.
                    && !scenario.block.as_ref().is_some_and(|site| site.holding(car.slot)));
                for car in units {
                    if let Some(slot) = map.police.get_mut(mobile_units) {
                        *slot = Some(marker(&car.vehicle, car.patrol.status.lights));
                    }
                    // Include mobile units beyond the map's fixed marker capacity.
                    mobile_units += 1;
                }
            }
        }
        nfsmw_render::hud::HudState {
            // A first-place finish with active police still needs an escape.
            // Remove the finished race overlay and its old route until then.
            race: self.race.as_ref().filter(|_| !self.in_post_race_chase())
                .map(|r| r.hud(&self.vehicle, &mut map)),
            cinematic: self.sites.camera_weight(),
            pursuit: self.pursuit_hud(&map, mobile_units),
            police_radar: self.police_scenario.as_ref().and_then(|s| s.patrol_radar(self.vehicle.state)),
            map: Some(map),
            police_damage: self.ambient_police_status().map(|s| s.player_damage),
            heat: self.police_scenario.as_ref().filter(|scenario| scenario.target.is_none())
                .and_then(|scenario| scenario.director.as_ref()).map(|d| d.policy.value()),
            time_seconds: self.elapsed,
            speed_mps: self.vehicle.state.speed,
            rpm: if self.civilian.is_some() { self.vehicle.state.engine_rpm } else { self
                .vehicle
                .native_display_rpm()
                .unwrap_or(self.vehicle.state.engine_rpm) },
            gear: self.vehicle.state.gear,
            nitrous: self.vehicle.nitrous_remaining(),
        }
    }
    fn sectors_ready(&mut self, ids: &[u32]) {
        self.props.mark_visual_ready(ids, self.elapsed);
        if ids.is_empty() {
            return;
        }
        if let Some(stream) = &mut self.streaming {
            stream.mark_visual_ready(ids);
            self.props
                .sync_stream(&stream.props, |id| stream.visually_ready(id), self.elapsed);
            match stream.collision_world() {
                Ok(world) => self.replace_collision_world(world),
                Err(error) => stream.error = Some(error),
            }
        }
    }
    fn rendered_props(&mut self, instances: &[(u32, usize)]) {
        self.props.rendered_props(instances);
    }
    fn take_scene_updates(&mut self) -> Vec<nfsmw_render::SceneUpdate> {
        self.stream_tick();
        let population_before = self.traffic_population();
        self.population_tick();
        self.police_population_tick();
        let population_after = self.traffic_population();
        if population_before.retired != population_after.retired
            || population_before.spawned != population_after.spawned
        {
            self.publish_audio();
        }
        if nfsmw_render::profile::enabled() {
            let snapshot = nfsmw_vehicle::profile::take_snapshot();
            nfsmw_render::profile::event("collision.snapshot", format!("{snapshot:?}"));
            nfsmw_render::profile::event(
                "drive.context",
                format!(
                    "position={:?},speed={},stream_resident_pending_active_bounds={:?}",
                    self.vehicle.state.position,
                    self.vehicle.state.speed,
                    self.streaming.as_ref().map(|s| (
                        s.resident.keys().copied().collect::<Vec<_>>(),
                        s.pending_id(),
                        s.active_sectors(self.vehicle.state.position)
                    ))
                ),
            );
        }
        if let Some(stream) = &self.streaming {
            self.props
                .sync_stream(&stream.props, |id| stream.visually_ready(id), self.elapsed);
        }
        let mut updates = self
            .streaming
            .as_mut()
            .map(|s| s.take_updates())
            .unwrap_or_default();
        updates.extend(self.props.take_render_updates());
        self.sites.drain(&mut updates);
        // Billboards need the shot's basis, including roll during the handoff.
        let chase = crate::breaker_camera::Pose {
            eye: self.camera_eye, target: self.camera_target, up: self.camera_up,
            fov_turn_units: self.camera_fov_turn_units,
        };
        let view = self.sites.view(chase);
        let forward = (view.target - view.eye).normalize_or_zero();
        let right = forward.cross(view.up).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        let mut particles = self.props.particle_render_updates(right, up);
        if let nfsmw_render::SceneUpdate::Particles { batches } = &mut particles {
            let _profile = nfsmw_render::profile::span("traffic.visual_batches");
            if self.traffic_visuals_enabled {
                let used = batches.iter().map(|batch| batch.mesh.vertices.len() / 4).sum::<usize>();
                if let Some(marks) = crate::traffic_visual::marks(
                    self.traffic.iter().flat_map(|car| &car.marks), view.eye, self.elapsed,
                    1024usize.saturating_sub(used),
                ) {
                    batches.push(marks);
                }
            }
        }
        updates.push(particles);
        updates
    }

    fn residency_scene_updates(&self) -> Vec<nfsmw_render::SceneUpdate> {
        let mut updates = self.props.changed_render_updates();
        self.sites.submit(&mut updates);
        updates
    }

    fn status(&self) -> &'static str {
        if self.streaming.as_ref().is_some_and(|s| s.error.is_some()) {
            "Rockport asset error: see telemetry"
        } else if self.vehicle.telemetry.boundary_blocked
            && self.streaming.as_ref().is_some_and(|s| s.waiting())
        {
            "Loading adjoining Rockport sectors"
        } else if self.vehicle.telemetry.boundary_blocked {
            if self.streaming.is_some() {
                "Unloaded world boundary: reverse or R to reset"
            } else {
                "Sector edge: reverse or R to reset"
            }
        } else if self.vehicle.telemetry.collided {
            "Obstacle: reverse or R to reset"
        } else if self.modern_chase() {
            "Modern Chase Camera · C to switch"
        } else {
            "Most Wanted 2005 · C to switch"
        }
    }
    fn reset(&mut self) {
        if let Some(driver) = &mut self.civilian {
            self.vehicle.state = driver.initial;
            driver.reset_trailer();
            self.civilian_lights = LightState::new(&self.world, &driver.initial, 0.);
            driver.timer = 0.;
            driver.reverse_time = 0.;
            driver.route.reset();
            driver.target_speed = 0.;
            driver.obstacle = None;
            driver.target = None;
            self.update_camera(1.);
            return;
        }
        self.traffic.retain(|car| car.slot.is_none());
        self.traffic_preview_time = 0.;
        if let Some(population) = &mut self.population {
            population.stats.retired += population.stats.active as u64;
            population.stats.active = 0;
            for model in &mut population.model_stats {
                model.active = 0;
            }
            population.next_update = self.elapsed;
        }
        for car in &mut self.traffic {
            car.state = car.driver.initial;
            car.driver.reset_trailer();
            car.previous = car.state;
            car.recovery_ready = false;
            car.crash = !car.driver.autonomous && car.state.speed != 0.;
            car.horn = 0.;
            car.horn_cooldown = 0.;
            car.impact = 0.;
            car.impact_position = None;
            car.impact_cooldown = 0.;
            car.skid_cooldown = 0.;
            car.skid = 0.;
            car.marks.clear();
            car.damage = 0.;
            car.lights = LightState::new(&self.world, &car.state, car.phase);
            car.pending_time = 0.;
            if let Some((_, _, route)) = &car.driver.navigation {
                car.driver.route = route.clone();
            }
            car.driver.adjacent = false;
            car.driver.incident = 0.;
            car.driver.reroutes = 0;
            car.driver.reroute_delay = 0.;
            car.driver.timer = car.phase;
            car.driver.reverse_time = 0.;
            car.driver.lead = None;
            car.driver.yielding = false;
            car.driver.target = None;
            car.driver.obstacle = None;
            car.driver.controls = DrivingInput::default();
        }
        self.vehicle.reset();
        if let Some(race) = &mut self.race {
            race.reset(&self.vehicle);
        }
        self.sites.reset();
        if let Some(scenario) = &mut self.police_scenario {
            scenario.tactical_tick = 0.;
            scenario.orders.clear();
            scenario.tracking = false;
            scenario.command = Default::default();
            scenario.predictor.reset();
            if let Some(air) = &mut scenario.air { air.reset(); }
            if let Some(block) = &mut scenario.block { block.reset(); }
            if let Some(director) = &mut scenario.director {
                while scenario.cars.len() > 1 {
                    director.return_to_reserve(scenario.cars.pop().expect("extra pursuit car"));
                }
                director.policy.reset();
                director.readings = PursuitReadings::default();
                director.formation = Default::default();
                director.last_seen = None;
            }
            if let (Some(dispatch), Some(director)) = (&mut scenario.dispatch, &mut scenario.director) {
                dispatch.recycle(director, &mut scenario.cars);
                let mut career = std::mem::take(&mut dispatch.career);
                director.policy.restore_heat(career.reset());
                *dispatch = PoliceDispatch { career, next_check: self.elapsed + 2., ..Default::default() };
            }
            for (index, car) in scenario.cars.iter_mut().enumerate() {
                car.vehicle.reset();
                car.patrol.reset();
                car.controller = crate::police_driving::Controller::staggered(index);
                car.previous = None;
            }
        }
        if let Some(patrol) = &mut self.pursuit {
            patrol.reset();
        }
        self.props.reset();
        if let Some(audio) = &mut self.audio {
            audio.reset_environment();
        }
        self.camera_pending_time = 0.;
        self.camera_look = Default::default();
        self.last_input = DrivingInput::default();
        self.last_shift_accepted = None;
        self.audio_throttle = 0.;
        self.audio_reset_serial = self.audio_reset_serial.wrapping_add(1);
        self.publish_audio();
        self.update_camera(1.0);
    }
    fn step(&mut self, input: DrivingInput, dt: f32) {
        let _profile = nfsmw_render::profile::span("drive.step");
        if let Some(driver) = &mut self.civilian {
            let previous = self.vehicle.state;
            let collision = driver.step(&mut self.vehicle.state, &self.world, input, &[], dt);
            driver.follow_trailer(previous, self.vehicle.state, &self.world);
            self.civilian_lights.advance(&self.world, driver, &self.vehicle.state, false, dt);
            self.elapsed += dt;
            self.last_input = DrivingInput {
                look_side: input.look_side,
                look_back: input.look_back,
                ..driver.applied
            };
            self.collision_steps += usize::from(collision);
            self.finish_camera_tick(dt);
            return;
        }
        // Never feed fractional physics ticks to the native car solver,
        // CARP or particle systems. The camera still advances on every tick.
        let mut input = input;
        if !self.sites.simulation_due(dt, &mut input.shift_delta) {
            return;
        }
        let chase = self.in_post_race_chase();
        if let Some(race) = &mut self.race {
            if !chase && !race.controls(&self.vehicle, &self.world, &mut input, dt) {
                self.finish_camera_tick(dt);
                return;
            }
        }
        self.recover_pursuit_target();
        if let Some(scenario) = &mut self.police_scenario {
            use crate::police_spawn::{self, Phase, Reason};
            if let Some(dispatch) = &mut scenario.dispatch {
                dispatch.career.tick(dt);
                if dispatch.career.impounded() && input.shift_delta > 0 {
                    dispatch.career.release();
                    input.shift_delta = 0;
                }
                if dispatch.career.impounded() {
                    input = DrivingInput { brake: 1., handbrake: true, ..Default::default() };
                }
                if dispatch.wrecked() && self.elapsed >= dispatch.damage_ready_at {
                    dispatch.status.player_damage = 0.;
                }
            }
            if let Some((dispatch, car)) = scenario.dispatch.as_mut().zip(scenario.cars.first_mut()) {
                if dispatch.status.phase == Phase::Patrolling && self.elapsed >= dispatch.next_observation {
                    dispatch.next_observation = self.elapsed + 0.125;
                    dispatch.witnessed = if police_spawn::witnessed(&self.world, car.vehicle.state, self.vehicle.state) {
                        dispatch.witnessed + 0.125
                    } else {
                        0.
                    };
                    if dispatch.witnessed >= 0.65 {
                        dispatch.begin(car, Reason::WitnessedSpeeding);
                        scenario.tactical_tick = 0.;
                    }
                }
            }
        }
        self.update_breakers(dt);
        self.pursuit_director_tick(dt);
        self.update_scanner(dt);
        if let Some(scenario) = &mut self.police_scenario {
            scenario.update_block(dt, &mut self.vehicle, &self.world, scenario.tracking,
                &self.traffic, self.camera_eye, self.camera_target);
            scenario.update_specials(dt, self.vehicle.state, &self.world, &self.traffic,
                self.camera_eye, self.camera_target);
            use crate::npc_motion::TrafficBody;
            let traffic = &self.traffic;
            let (target, target_body) = scenario.target.and_then(|id| traffic.iter().find(|car| car.effect_id == id))
                .map_or_else(|| (self.vehicle.state, self.vehicle.rigid_body_position()), |car| (car.state, car.state.position));
            let patrol_target = scenario.dispatch.as_ref().and_then(|dispatch| dispatch.patrol_destination);
            let searching = scenario.block.is_some() && !scenario.tracking;
            // Fixed-fleet tests and civilian chases have no radio observations.
            // Their target is already supplied to the drivers every tick.
            if scenario.block.is_none() {
                scenario.predictor.update(&scenario.network, target, dt);
            }
            let observed_player = scenario.target.is_none() && patrol_target.is_none() && !searching
                && (scenario.block.is_none() || scenario.command.fix_age <= 0.5)
                && !scenario.predictor.forecast.reversing;
            let player_chase = observed_player && !scenario.predictor.forecast.braking;
            let fast_search = searching && patrol_target.is_none() && scenario.target.is_none()
                && scenario.predictor.forecast.fast_search(scenario.command.fix_age);
            let path = (!searching && patrol_target.is_none()).then(|| {
                let age = if scenario.block.is_some() { scenario.command.fix_age } else { 0. };
                crate::police_driving::ChasePath::observed(&scenario.predictor.forecast, age)
            }).flatten();
            let estimate = scenario.director.as_ref().and_then(|d| d.last_seen)
                .filter(|_| scenario.block.is_some() && scenario.command.fix_age > 0.)
                .map(|last| scenario.command.estimate(last, &scenario.predictor.forecast));
            let (target, target_body) = estimate.map_or((target, target_body), |s| {
                let offset = if searching { Vec3::Y * 0.5 } else { target_body - target.position };
                (s, s.position + offset)
            });
            let automatic = scenario.tactic == Tactic::Auto && scenario.director.is_some() && patrol_target.is_none();
            scenario.obstacles.clear();
            scenario.obstacles.extend(traffic.iter().filter(|car| Some(car.effect_id) != scenario.target)
                .filter_map(|car| car.driver.trailer.as_ref()
                    .map(|rig| rig.obstacle(&car.driver, car.state, car.crash))));
            scenario.obstacles.extend(traffic.iter().filter(|car| Some(car.effect_id) != scenario.target).map(|car| TrafficBody {
                state: car.state, half_length: car.driver.half_length, half_width: car.driver.half_width,
                lane: Some(car.driver.route.lane()), blocked: car.crash,
            }));
            if let Some(race) = &self.race {
                scenario.obstacles.extend(race.obstacles());
            }
            scenario.obstacles.extend(scenario.cars.iter().map(|car| {
                let [width, _, length] = car.patrol.status.unit.dimensions;
                TrafficBody { state: car.vehicle.state, half_length: length * 0.5,
                    half_width: width * 0.5, lane: None, blocked: false }
            }));
            let first_police = scenario.obstacles.len() - scenario.cars.len();
            if scenario.target.is_some() || patrol_target.is_some() || searching {
                scenario.obstacles.push(TrafficBody {
                    state: self.vehicle.state, half_length: 2.4, half_width: 1.,
                    lane: None, blocked: self.vehicle.telemetry.collided,
                });
            }
            scenario.tactical_tick -= dt;
            let mut replan = scenario.tactical_tick <= 0. || scenario.orders.len() != scenario.cars.len();
            scenario.candidates.clear();
            for (index, car) in scenario.cars.iter_mut().enumerate() {
                let state = car.vehicle.state;
                let action_unavailable = car.controller.unavailable_for_tactics();
                let assignment = &mut car.controller.assignment;
                assignment.cooldown = (assignment.cooldown - dt).max(0.);
                if assignment.role == Role::Contact {
                    assignment.contact_time += dt;
                    if !automatic && !scenario.orders.get(index).is_some_and(|o| o.fast_ram())
                        && assignment.contact_time >= police_coordination::CONTACT_WINDOW {
                        assignment.cooldown = police_coordination::CONTACT_COOLDOWN;
                        replan = true;
                    }
                } else {
                    assignment.contact_time = 0.;
                }
                car.controller.too_damaged = car.patrol.status.damage >= 1.;
                let recovering = car.controller.too_damaged
                    || scenario.block.as_ref().is_some_and(|site| site.holding(car.slot))
                    || state.roll.abs() > 0.85 || state.pitch.abs() > 0.85
                    || action_unavailable
                    || assignment.cooldown > 0.;
                replan |= recovering != matches!(assignment.role, Role::Recover | Role::Roadblock);
                scenario.candidates.push(Candidate {
                    state, heavy: car.patrol.status.unit.name.starts_with("COPSUV"),
                    recovering, role: assignment.role,
                });
            }
            let heat = scenario.director.as_ref().map_or(2, |director| director.policy.heat());
            if replan {
                if let Some(director) = scenario.director.as_mut().filter(|_| automatic) {
                    scenario.tactical_tick = 4. / 60.;
                    if searching {
                        director.formation = Default::default();
                        scenario.orders.clear();
                        scenario.orders.extend(scenario.candidates.iter().map(|unit|
                            if unit.recovering { Order::RECOVER } else { Order::TRAIL }));
                    } else {
                        police_coordination::plan_strategy(&mut director.formation, director.policy.strategy(),
                            self.elapsed, director.policy.profile(), target, &scenario.network,
                            &scenario.obstacles[..first_police], &scenario.candidates, &mut scenario.orders);
                    }
                    if let Some(block) = &scenario.block {
                        let witness = scenario.cars.iter().enumerate()
                            .filter(|(i, car)| car.controller.sight.seen && !scenario.candidates[*i].recovering)
                            .min_by(|(_, a), (_, b)| a.vehicle.state.position.distance_squared(target.position)
                                .total_cmp(&b.vehicle.state.position.distance_squared(target.position)))
                            .map(|(i, _)| i);
                        scenario.command.coordinate(target, &scenario.predictor.forecast, block.site(), witness,
                            &scenario.obstacles[..first_police], &scenario.candidates, &mut scenario.orders);
                    }
                    if observed_player && director.policy.phase() == crate::pursuit_director::Phase::Chase
                        && scenario.block.as_ref().and_then(Roadblock::site).is_none() {
                        director.specials.coordinate(target, &scenario.predictor.forecast,
                            &scenario.cars, &scenario.candidates, &mut scenario.orders,
                            &scenario.obstacles[..first_police], &self.world);
                    }
                    police_coordination::approach_limits(target, &scenario.candidates, &mut scenario.orders);
                } else {
                    scenario.tactical_tick = police_coordination::ASSIGNMENT_PERIOD;
                    let tactic = if patrol_target.is_some() { Tactic::Follow } else { scenario.tactic };
                    police_coordination::plan(tactic, heat, target, &scenario.network,
                        &scenario.obstacles[..first_police], &scenario.candidates, &mut scenario.orders);
                    if matches!(tactic, Tactic::Auto | Tactic::Ram) && observed_player {
                        police_coordination::assign_fast_ram(target, scenario.predictor.forecast.braking,
                            &scenario.obstacles[..first_police],
                            &scenario.candidates, &mut scenario.orders);
                    }
                }
            }
            for (index, car) in scenario.cars.iter_mut().enumerate() {
                let holding = scenario.block.as_ref().is_some_and(|site| site.holding(car.slot));
                let order = if holding { Order::ROADBLOCK } else { scenario.orders[index] };
                car.controller.assign(order);
                let own = first_police + index;
                // The player occupies the final obstacle slot in search.
                // A distant, unseen suspect must not make the driver yield
                // as if it were ordinary traffic. Keep near collision checks.
                let hidden_player = searching && patrol_target.is_none() && scenario.target.is_none()
                    && !crate::police_spawn::near_contact(car.vehicle.state, self.vehicle.state);
                let last = scenario.obstacles.len() - 1 - usize::from(hidden_player);
                scenario.obstacles.swap(own, last);
                if !holding && car.controller.check_support(
                    &mut car.vehicle, &self.world, target.position, &scenario.obstacles[..last],
                ) {
                    #[cfg(debug_assertions)]
                    eprintln!("Police support reset at {:.2}s: {:?} -> {:?}", self.elapsed,
                        scenario.obstacles[last].state.position, car.vehicle.state.position);
                    scenario.obstacles[last].state = car.vehicle.state;
                    scenario.tactical_tick = 0.;
                }
                car.controller.speed_lag = scenario.director.as_ref().filter(|_| patrol_target.is_none())
                    .map_or(0., |d| d.policy.profile().speed_lag);
                let input = if holding {
                    car.controller.mode = "Holding roadblock";
                    car.controller.assist_mps2 = 0.;
                    Input { brake: 1., ..Default::default() }
                } else { car.controller.step(&mut car.vehicle, car.patrol.status.unit, patrol_target.unwrap_or(target),
                    patrol_target.map_or(target_body, |target| target.position), scenario.target_acceleration,
                    &scenario.network, &self.world, &scenario.obstacles[..last], dt, self.elapsed + dt, order, heat, path,
                    player_chase || (observed_player && order.fast_ram()) || (fast_search && order.fast_search())) };
                scenario.obstacles.swap(own, last);
                car.controller.last_input = input;
                car.previous = car.vehicle.diagnostic_native_body();
                car.vehicle.step_with_pursuit_assist(input, dt, &self.world, car.controller.assist_mps2);
                let operational = car.patrol.status.damage < 1.;
                car.patrol.step(&car.vehicle, dt);
                if operational && car.patrol.status.damage >= 1. {
                    if let Some(dispatch) = &mut scenario.dispatch {
                        dispatch.career.disabled();
                    }
                }
            }
        }
        if !self.traffic.is_empty() {
            let _profile = nfsmw_render::profile::span("traffic.motion");
            self.traffic_snapshot.clear();
            use crate::npc_motion::TrafficBody;
            // Articulated rigs occupy two oriented footprints. Store the
            // trailers first so we can exclude both parts of the observer.
            self.traffic_snapshot.extend(self.traffic.iter().filter_map(|car| {
                let rig = car.driver.trailer.as_ref()?;
                Some(rig.obstacle(&car.driver, car.state, car.blocked()))
            }));
            let trailer_count = self.traffic_snapshot.len();
            self.traffic_snapshot.push(TrafficBody {
                state: self.vehicle.state, half_length: 2.4, half_width: 1.,
                lane: None, blocked: self.vehicle.telemetry.collided,
            });
            self.traffic_snapshot.extend(self.traffic.iter().map(|car| TrafficBody {
                state: car.state,
                half_length: car.driver.half_length,
                half_width: car.driver.half_width,
                lane: Some(car.driver.route.lane()),
                blocked: car.blocked(),
            }));
            if let Some(scenario) = &self.police_scenario {
                self.traffic_snapshot.extend(scenario.cars.iter().map(|car| {
                    let [width, _, length] = car.patrol.status.unit.dimensions;
                    TrafficBody { state: car.vehicle.state, half_length: length * 0.5,
                        half_width: width * 0.5, lane: None, blocked: false }
                }));
            }
            if let Some(race) = &self.race {
                self.traffic_snapshot.extend(race.obstacles());
            }
            let mut next_trailer = 0;
            for (index, car) in self.traffic.iter_mut().enumerate() {
                let own_trailer = car.driver.trailer.as_ref().map(|_| {
                    next_trailer += 1;
                    next_trailer - 1
                });
                car.previous = car.state;
                if car.crash {
                    let _profile = nfsmw_render::profile::span("traffic.crash_step");
                    let (recovered, impact) = car.driver.crash_step(&mut car.state, &self.world, dt);
                    car.recovery_ready = recovered;
                    if let Some((point, strength)) = impact {
                        car.driver.strike_load(car.state, point, strength);
                        if strength > car.impact {
                            car.impact = strength;
                            car.impact_position = Some(point);
                        }
                    }
                    continue;
                }
                if !car.driver.autonomous { continue; }
                car.pending_time += dt;
                if car.slot.is_some()
                    && car.state.position.distance_squared(self.vehicle.state.position) > 140. * 140.
                    && car.pending_time < 1. / 60.
                {
                    continue;
                }
                let dt = std::mem::take(&mut car.pending_time);
                let own = trailer_count + index + 1;
                let last = self.traffic_snapshot.len() - 1;
                self.traffic_snapshot.swap(own, last);
                let end = last - usize::from(own_trailer.is_some());
                if let Some(i) = own_trailer { self.traffic_snapshot.swap(i, end); }
                let wall = car.driver.step(&mut car.state, &self.world, DrivingInput::default(),
                    &self.traffic_snapshot[..end], dt);
                if let Some(i) = own_trailer {
                    self.traffic_snapshot.swap(i, end);
                    car.driver.follow_trailer(car.previous, car.state, &self.world);
                    car.collision_radius = car.driver.collision_reach();
                }
                if wall && car.previous.speed.abs() > car.impact {
                    car.impact = car.previous.speed.abs();
                    let nose = nfsmw_vehicle::forward(car.previous.yaw)
                        * (car.driver.half_length * car.previous.speed.signum());
                    car.impact_position = Some(car.previous.position + nose);
                }
                self.traffic_snapshot.swap(own, last);
            }
        }
        // Admissions are processed once per render frame, not once per catch-up
        // physics tick. The simulation reads an immutable resident collision set.
        // InputPlayer6a8870 runs69ce20 manual action before69cef0/69cd70 pedals.
        self.last_shift_accepted = (input.shift_delta != 0).then(|| {
            self.vehicle
                .request_manual_shift(i32::from(input.shift_delta))
        });
        // Original InputPlayer69cef0/69cd70 direction, pedal swap and idle
        // brake arithmetic. Its IVehicle speed cache is still an explicit
        // host signed-forward-speed adapter (see native_input).
        let mut prepared = self.vehicle.prepare_player_input(Input {
            throttle: input.throttle,
            brake: input.brake,
            steer: input.steering,
            handbrake: input.handbrake,
            nitrous: input.nitrous,
        });
        // Apply after the reverse-pedal adapter. Steering remains available
        // while the wreck rolls to a stop under normal tyre forces.
        if self.police_scenario.as_ref().and_then(|s| s.dispatch.as_ref())
            .is_some_and(|d| d.wrecked() || d.career.impounded()) {
            prepared.throttle = 0.;
            prepared.brake = 1.;
        }
        let physics_profile = nfsmw_render::profile::span("drive.vehicle_step");
        let gravity_y = self
            .props
            .originals
            .values()
            .next()
            .map_or(0., |p| p.gravity_y);
        let approach_speed = self.vehicle.state.velocity.length() * 3.6;
        if self.race.is_some() { self.step_rivals(dt); }
        let previous = if self.race.is_none() && self.traffic.is_empty() && self.police_scenario.as_ref().is_none_or(|scenario| scenario.cars.is_empty()) { None } else { self.vehicle.diagnostic_native_body() };
        let mut report = self.vehicle.step_with_props(
            prepared,
            dt,
            &self.world,
            &mut self.props.bodies,
            gravity_y,
        );
        if let Some(patrol) = &mut self.pursuit {
            patrol.step(&self.vehicle, dt);
        }
        if let Some(test) = &mut self.props.impact_test {
            for hit in report.impacts.iter().filter(|hit| hit.id == test.body_id) {
                test.speed.get_or_insert(approach_speed);
                test.vehicle_impulse =
                    (Vec3::from(test.vehicle_impulse) + hit.vehicle_linear_impulse).to_array();
                test.vehicle_angular_delta = (Vec3::from(test.vehicle_angular_delta)
                    + hit.vehicle_delta_angular_velocity)
                    .to_array();
            }
        }
        // Native source observer runs after contact resolution and before the
        // detach sequence can remove its owner. Severity uses the solved normal
        // impulse and the post-solver fixed state, not a guessed speed-to-gain.
        if !report.impacts.is_empty() {
            if let Some(career) = self.police_scenario.as_mut()
                .and_then(|s| s.witnessed_impact(&self.world, self.vehicle.state)) {
                for hit in &report.impacts {
                    if let Some((attribute, _)) = self.props.contact_attribute(hit.id) {
                        career.prop_contact(hit.id, attribute);
                    }
                }
            }
            if let (Some(audio), Some(car)) =
                (&mut self.audio, self.vehicle.diagnostic_native_body())
            {
                for hit in &report.impacts {
                    let Some((attribute, mass)) = self.props.contact_attribute(hit.id) else {
                        continue;
                    };
                    let Some(body) = self.props.bodies.iter().find(|b| b.id == hit.id) else {
                        continue;
                    };
                    let result = audio.prop_impact(
                        attribute,
                        hit,
                        body.pin.is_some_and(|p| p.pinned),
                        [mass, car.inverse_mass.recip()],
                    );
                    if let Some(test) = &mut self.props.impact_test {
                        if test.body_id == hit.id {
                            match result {
                                Ok(true) => test.audio_requests += 1,
                                Ok(false) => {}
                                Err(error) if !test.errors.contains(&error) => {
                                    test.errors.push(error)
                                }
                                Err(_) => {}
                            }
                        }
                    }
                }
            }
        }
        if let Some(audio) = &mut self.audio {
            for (id, contact) in &report.world_contacts {
                if let Some((attribute, mass)) = self.props.contact_attribute(*id) {
                    let sent = audio.prop_world_impact(attribute, *id, mass, contact);
                    if let Some(test) = self
                        .props
                        .impact_test
                        .as_mut()
                        .filter(|test| test.body_id == *id)
                    {
                        match sent {
                            Ok(true) => test.audio_requests += 1,
                            Err(error) if !test.errors.contains(&error) => test.errors.push(error),
                            _ => {}
                        }
                    }
                }
            }
        }
        // Integrate each prop once in the BMW pass, then reuse the same
        // contact and release rules for civilians and record their hits.
        let traffic_prop_profile = nfsmw_render::profile::span("traffic.prop_contacts");
        if !self.traffic.is_empty() && !self.props.bodies.is_empty() {
            let mut props = nfsmw_vehicle::dynamic_props::SteppedProps::new(
                &mut self.props.bodies,
                &mut self.props.traffic_contact_radii,
            );
            for car in &mut self.traffic {
                if car.state.position == car.previous.position
                        && car.state.yaw == car.previous.yaw
                        && car.state.pitch == car.previous.pitch
                        && car.state.roll == car.previous.roll
                {
                    continue;
                }
                let response = car.contact_props(&mut props, &self.world, dt);
                report.impacts.extend(response.impacts);
                report.world_contacts.extend(response.world_contacts);
                report.broadphase_candidates += response.broadphase_candidates;
                report.narrowphase_hits += response.narrowphase_hits;
                report.rejected_ids.extend(response.rejected_ids);
                report.residency_blocked_ids.extend(response.residency_blocked_ids);
            }
        }
        drop(traffic_prop_profile);
        self.props.record(report);
        self.props.update_impact_destruction();
        for effect in self.props.take_barrel_release_audio_requests() {
            let Some(audio) = &mut self.audio else {
                continue;
            };
            let (Some(pose), Some(vector)) = (effect.resolved_pose, effect.resolved_vector) else {
                continue;
            };
            let owner =
                crate::audio_environment::BodyPose::find(&self.props.bodies, effect.emitter_body);
            let result = audio.script_release_audio(
                &effect.resource_name,
                pose.w_axis.truncate().to_array(),
                vector.length(),
                owner,
            );
            if let Some(test) = &mut self.props.impact_test {
                if test.body_id == effect.owner {
                    match result {
                        Ok(true) => test.audio_requests += 1,
                        Ok(false) => {}
                        Err(error) if !test.errors.contains(&error) => test.errors.push(error),
                        Err(_) => {}
                    }
                }
            }
        }
        for effect in self.props.take_sequence_sounds() {
            let result = if let Some(audio) = &mut self.audio {
                // Both named sounds use a single original intensity band.
                let owner = crate::audio_environment::BodyPose::find(
                    &self.props.bodies,
                    effect.emitter_body,
                );
                audio.named_impact(
                    &effect.resource_name,
                    owner,
                    effect
                        .resolved_pose
                        .unwrap_or(effect.source_body_pose)
                        .w_axis
                        .truncate()
                        .to_array(),
                    f32::from_bits(effect.raw_words[3]).clamp(0., 1.),
                )
            } else {
                Err("Audio device unavailable".into())
            };
            if let Some(test) = &mut self.props.impact_test {
                if test.body_id == effect.owner {
                    match &result {
                        Ok(true) => test.audio_requests += 1,
                        Ok(false) => {}
                        Err(error) if !test.errors.contains(error) => {
                            test.errors.push(error.clone())
                        }
                        Err(_) => {}
                    }
                }
            }
            if let Err(error) = result {
                if self.audio.is_some() {
                    eprintln!(
                        "Original {} audio request rejected: {error}",
                        effect.resource_name
                    );
                }
            }
        }
        if let Some(previous) = previous {
            // Integrate each detached load once, then let the other vehicles
            // contact it. The source rig is excluded during separation.
            for i in 0..self.traffic.len() {
                let (head, tail) = self.traffic.split_at_mut(i);
                let (owner, tail) = tail.split_first_mut().unwrap();
                let Some(load) = owner.driver.trailer.as_mut().and_then(|rig| rig.cargo.as_mut()) else {
                    continue;
                };
                load.step(&mut self.vehicle, &previous, &self.world, dt);
                let bodies = load.released();
                if bodies.is_empty() { continue; }
                let mut props = nfsmw_vehicle::dynamic_props::SteppedProps::new(
                    bodies, &mut self.props.traffic_contact_radii,
                );
                for car in head.iter_mut().chain(tail) {
                    car.contact_props(&mut props, &self.world, dt);
                }
                if let Some(scenario) = &mut self.police_scenario {
                    for car in &mut scenario.cars {
                        let Some(before) = &car.previous else { continue };
                        let Some(mut body) = car.vehicle.diagnostic_native_body() else { continue };
                        let hit = props.contact(&mut body, before, car.vehicle.vehicle_contact_shapes(), &self.world, dt);
                        if !hit.impacts.is_empty() { car.vehicle.publish_vehicle_contact(body); }
                    }
                }
            }
            self.resolve_police_contacts(&previous);
            if self.race.is_some() { self.resolve_rival_contacts(&previous, dt); }
            self.resolve_vehicle_contacts(previous);
        }
        if let Some(race) = &mut self.race {
            use crate::pursuit_director::Phase;
            let retired = match self.police_scenario.as_ref().and_then(|p| p.dispatch.as_ref())
                .and_then(|d| d.status.last_outcome) {
                Some(Phase::Busted) => Some("Busted"),
                Some(Phase::Wrecked) => Some("Wrecked"),
                _ => None,
            };
            race.score(&self.vehicle, dt, retired);
        }
        {
            let _profile = nfsmw_render::profile::span("traffic.effects");
            self.tick_traffic_effects(dt);
        }
        self.audio_throttle = prepared.throttle;
        self.publish_audio();
        drop(physics_profile);
        self.elapsed += dt;
        self.last_input = input;
        self.collision_steps += usize::from(self.vehicle.telemetry.collided);
        self.boundary_steps += usize::from(self.vehicle.telemetry.boundary_blocked);
        self.finish_camera_tick(dt);
    }
    fn frame(&self) -> DrivingFrame {
        let sample = self.modern_camera.as_ref().and_then(|camera| camera.displayed.as_ref());
        let s = sample.map_or(&self.vehicle.state, |sample| &sample.car);
        // Classic keeps its original translation compensation between updates.
        let camera_translation = if self.presentation_camera && sample.is_none() {
            s.position - self.camera_anchor
        } else {
            Vec3::ZERO
        };
        let eye = self.camera_eye + camera_translation;
        let target = self.camera_target + camera_translation;
        // Between classic 60 Hz updates the car can back into a wall. Guard the
        // translated render pose without advancing the camera clock a second time.
        let (eye, target) = if self.camera_obstacles && camera_translation != Vec3::ZERO {
            crate::camera_framing::avoid_obstacles(&self.world, s.position, eye, target, None, 0., false)
        } else {
            (eye, target)
        };
        let (translation, suspension) = if let Some(sample) = sample {
            (sample.translation, sample.suspension)
        } else {
            let translation = self.civilian.as_ref().map_or_else(
                || self.vehicle.render_body_translation(self.lift),
                |driver| s.position - Vec3::Y * driver.height,
            );
            (translation, self.vehicle.suspension_displacements())
        };
        let mut transforms: Vec<_> = if let Some(driver) = &self.civilian {
            let first = self.parts[0].index;
            driver.transforms(*s, first..first + self.parts.len()).collect()
        } else {
            car_transforms(s, suspension, &self.parts,
                self.pursuit.as_deref().map(|patrol| (patrol, 0)), translation).collect()
        };
        let mut brakes = Vec::new();
        let mut civilian_lights = Vec::new();
        if self.civilian.is_some() {
            if self.traffic_visuals_enabled {
                civilian_lights.push((0..transforms.len(),
                    self.civilian_lights.lights(s.gear, 0., None)));
            }
        } else if self.last_input.brake > 0. {
            brakes.push((0..transforms.len(), self.last_input.brake.min(1.)));
        }
        self.sites.frame(&mut transforms, self.elapsed);
        if let Some(race) = &self.race {
            race.frame(&mut transforms, &mut brakes);
        }
        if let Some(scenario) = &self.police_scenario {
            if let Some(director) = scenario.director.as_ref().filter(|_| scenario.dispatch.is_none()) {
                transforms.extend(director.reserve.iter().flat_map(|car| car.parts.iter()).map(|part| MeshTransform {
                    mesh_index: part.index,
                    matrix: Mat4::from_translation(Vec3::Y * -3000.).to_cols_array_2d(),
                }));
            }
            if let Some(air) = &scenario.air { air.frame(&mut transforms); }
            if let Some(block) = &scenario.block { block.frame(&mut transforms, self.elapsed); }
            for car in &scenario.cars {
                let start = transforms.len();
                transforms.extend(car_transforms(&car.vehicle.state, car.vehicle.suspension_displacements(), &car.parts, Some((&car.patrol, car.slot)),
                    car.vehicle.render_body_translation(0.)));
                if car.controller.last_input.brake > 0. {
                    brakes.push((start..transforms.len(), car.controller.last_input.brake.min(1.)));
                }
            }
        }
        let mut first = transforms.len();
        transforms.extend(self.traffic.iter().enumerate().flat_map(|(index, car)| {
            let end = first + car.meshes.len();
            if self.traffic_visuals_enabled {
                let preview = (index == 0 && car.slot.is_none() && self.traffic_preview_time > 0.)
                    .then_some((self.traffic_preview, self.traffic_preview_time));
                civilian_lights.push((first..end,
                    car.lights.lights(car.state.gear, car.damage, preview)));
            }
            first = end;
            car.driver.transforms(car.state, car.meshes.clone())
        }));
        let mut frame = DrivingFrame {
            brakes,
            civilian_lights,
            mesh_transforms: transforms,
            camera_eye: eye.to_array(),
            camera_target: target.to_array(),
            camera_motion: sample.map(|_| nfsmw_render::ChaseMotion {
                anchor: s.position, velocity: s.velocity,
            }),
            camera_vertical_fov_degrees: if let Some(sample) = sample {
                sample.fov
            } else if self.camera_recording_fov {
                nfsmw_render::chase_projection::recording_vertical_fov_degrees(
                    self.camera_fov_turn_units,
                    1280. / 720.,
                )
            } else {
                nfsmw_render::chase_projection::vertical_fov_degrees(
                    self.camera_fov_turn_units,
                    1280. / 720.,
                )
            },
            camera_up: self.camera_up.to_array(),
            camera_native_fov_turns: (!self.modern_chase()).then_some(self.camera_fov_turn_units),
            camera_recording_fov: !self.modern_chase() && self.camera_recording_fov,
            speed_kmh: s.speed * 3.6,
        };
        self.sites.camera(&mut frame);
        frame
    }
    fn telemetry(&self) -> String {
        let s = &self.vehicle.state;
        let t = &self.vehicle.telemetry;
        if let Some(driver) = &self.civilian {
            return format!(
                "t={:.3},position={:?},speed_kmh={:.3},gear={},rpm={:.1},steer={:.4},throttle={:.3},brake={:.3},collision_steps={},resident={},autonomous={},recovering={},target_kmh={:.1},last_obstacle={:?}",
                self.elapsed, s.position.to_array(), s.speed * 3.6, s.gear,
                s.engine_rpm, s.steering_angle, self.last_input.throttle, self.last_input.brake,
                self.collision_steps, self.streaming.as_ref().map_or(0, |s| s.resident.len()),
                driver.autonomous, driver.reverse_time > 0., driver.target_speed * 3.6, driver.obstacle,
            );
        }
        let base = format!("t={:.3},position={:.4}/{:.4}/{:.4},yaw={:.5},speed_kmh={:.3},gear={},rpm={:.1},steer={:.4},pitch={:.5},roll={:.5},grounded={},wall={},boundary={},throttle={},brake={},handbrake={},collision_steps={},boundary_steps={}",self.elapsed,s.position.x,s.position.y,s.position.z,s.yaw,s.speed*3.6,s.gear,s.engine_rpm,s.steering_angle,s.pitch,s.roll,t.grounded,t.collided,t.boundary_blocked,self.last_input.throttle,self.last_input.brake,self.last_input.handbrake,self.collision_steps,self.boundary_steps);
        let base = format!(
            "{base},native_forces={},velocity={:?},angular_velocity={:?},wheel_loads={:?},transmission_mode={:?},shift_delta={},shift_accepted={:?},hud_rpm={:?},camera_eye={:?},camera_target={:?},camera_up={:?},camera_native_fov_turns={},camera_projection={},camera_recording_fov={}",
            self.vehicle.native_forces_active(),
            s.velocity.to_array(),
            s.angular_velocity.to_array(),
            self.vehicle.native_wheel_loads(),
            self.vehicle.native_transmission_mode(),
            self.last_input.shift_delta,
            self.last_shift_accepted,
            self.vehicle.native_display_rpm(),
            self.camera_eye,
            self.camera_target,
            self.camera_up,
            self.camera_fov_turn_units,
            if self.modern_chase() { "modern-perspective" } else { "native-primary-view" },
            !self.modern_chase() && self.camera_recording_fov,
        );
        let base = if let Some(body) = self.vehicle.native_body_diagnostics() {
            let delta: [f32; 3] = std::array::from_fn(|i| {
                body.integrated_position[i] - body.integration_position_before[i]
            });
            format!("{base},hud_speed_unrounded_kmh={:.9},hud_speed_rounded={:.0},integration_displacement_m={delta:?},native_body={body:?},native_crank={:?},native_wheels={:?},native_automatic={:?}", s.speed * 3.6, s.speed * 3.6, self.vehicle.native_crank_diagnostics(), self.vehicle.native_wheel_diagnostics(), self.vehicle.native_automatic_diagnostics())
        } else {
            base
        };
        if let Some(stream) = &self.streaming {
            format!(
                "{base},resident={},loads={},unloads={},stream_error={:?},bytes={},wanted={},pending={:?}",
                stream.resident.len(),
                stream.loads,
                stream.unloads,
                stream.error,stream.resident_bytes(),stream.wanted_count(),stream.pending_id()
            )
        } else {
            base
        }
    }
}

#[cfg(test)]
fn ray_triangle(origin: Vec3, direction: Vec3, t: Triangle) -> Option<f32> {
    let e1 = t.b - t.a;
    let e2 = t.c - t.a;
    let p = direction.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-6 {
        return None;
    }
    let inv = det.recip();
    let v = origin - t.a;
    let u = v.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = v.cross(e1);
    let w = direction.dot(q) * inv;
    if w < 0. || u + w > 1. {
        return None;
    }
    let distance = e2.dot(q) * inv;
    (distance > 0.).then_some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires installed NFS_MW_ROOT assets"]
    fn installed_studio_uses_the_driving_car_without_advancing_it() -> nfsmw_render::Result<()> {
        use std::{path::PathBuf, sync::Arc};
        let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let worker = std::thread::spawn(move || -> Result<_, String> {
            let mut preview = None;
            let mut jobs = Vec::new();
            let LoadedWorld {
                mut scene,
                mut driver,
                rockport_loader,
                ..
            } = load_world_with_unit(
                &root,
                None,
                rockport_document::SceneKind::Rockport,
                &[],
                None,
                None,
                false,
                &mut |loaded| {
                    jobs.push(match loaded {
                        Loaded::Player(car) => {
                            preview = Some(car.clone());
                            "player"
                        }
                        Loaded::SectorIndex => "index",
                        Loaded::Streets => "streets",
                        Loaded::Handling => "handling",
                        Loaded::Props => "props",
                    });
                    Ok(())
                },
            )
            .map_err(|e| e.to_string())?;
            assert_eq!(jobs, ["player", "index", "streets", "handling", "props"]);
            let preview = preview.unwrap();
            assert!(driver.player_meshes().start > 0);
            driver.enable_rockport_with_loader(&root, &mut scene, rockport_loader.unwrap())?;
            // Exercise the real in-memory ledger without opening a player save.
            driver.configure_ambient_police(&root, &mut scene)?;
            let range = driver.player_meshes();
            assert_eq!(range, 0..preview.meshes.len());
            assert!(range.end < scene.meshes.len());
            let rest = driver.player_suspension_rest();
            assert!(rest > 0.);
            for (part, model) in driver.parts.iter().zip(&preview.meshes) {
                let actual = &scene.meshes[part.index];
                assert_eq!(model.name, actual.name);
                assert!(Arc::ptr_eq(&model.texture.rgba, &actual.texture.rgba));
                assert_eq!(model.tint, actual.tint);
                assert_eq!(model.indices, actual.indices);
                let lift = if part.wheel.is_none() { rest } else { 0. };
                for (a, b) in model.vertices.iter().zip(&actual.vertices) {
                    let [x, y, z] = a.position;
                    assert_eq!([x, y + lift, z], b.position);
                    assert_eq!(a.uv, b.uv);
                }
            }
            Ok((driver.into_prepared()?, range, rest))
        });
        let (prepared, range, rest) = worker.join().unwrap()?;
        let mut driver = prepared.activate();
        driver.headless_stream_poll();
        let mut session =
            crate::session::SessionDriver::new(driver, &rockport_document::Document::default())?;
        let dt = nfsmw_vehicle::FIXED_DT;
        let input = DrivingInput {
            throttle: 1.,
            ..Default::default()
        };
        for _ in 0..60 {
            session.step(input, dt);
            session.update_visuals(dt);
        }
        let before = session.telemetry();
        let camera = session.frame().camera_eye;
        session.presentation_paused(true);
        assert_eq!(session.player_name(), "BMW M3 GTR");
        assert_eq!(session.player_meshes(), range);
        assert_eq!(session.player_suspension_rest(), rest);
        let career = session.career().unwrap();
        assert!(career.goal_count > 0 && !career.objective.is_empty());
        for _ in 0..120 {
            session.step(input, dt);
            session.update_visuals(dt);
        }
        session.presentation_paused(false);
        assert_eq!(session.telemetry(), before);
        assert_eq!(session.frame().camera_eye, camera);
        session.step(input, dt);
        assert_ne!(session.telemetry(), before);
        Ok(())
    }

    #[test]
    #[ignore = "requires original installed assets"]
    fn wheel_hubs_stay_centered_under_steering_spin_and_compression() {
        let root = std::env::var_os("NFS_MW_ROOT").unwrap();
        let (scene, mut drive, _) = load(Path::new(&root)).unwrap();
        let mut treads = 0;
        for p in &drive.parts {
            let mesh = &scene.meshes[p.index];
            if mesh.name.contains("::TIRE_KIT00_TREAD::") {
                let (hub, _, _) = p.wheel.unwrap();
                let xs = mesh.vertices.iter().map(|v| v.position[0]);
                let middle = (xs.clone().fold(f32::INFINITY, f32::min)
                    + xs.fold(f32::NEG_INFINITY, f32::max)) * 0.5;
                assert!((hub.x - middle).abs() < 1e-5);
                treads += 1;
            }
        }
        assert_eq!(treads, 4);
        for steering in [1., -1., 0.] {
            for _ in 0..120 {
                drive.step(DrivingInput { steering, throttle: if steering == 0. { 1. } else { 0. },
                    ..Default::default() }, 1. / 120.);
            }
            let frame = drive.frame();
            let body = Mat4::from_cols_array_2d(&frame.mesh_transforms[0].matrix);
            let travel = drive.vehicle.suspension_displacements();
            for (part, transform) in drive.parts.iter().zip(&frame.mesh_transforms) {
                if let Some((hub, front, _)) = part.wheel {
                    let slot = if front { 0 } else { 2 } + usize::from(hub.x >= 0.);
                    let expected = body.transform_point3(hub + Vec3::Y * travel[slot]);
                    let actual = Mat4::from_cols_array_2d(&transform.matrix).transform_point3(hub);
                    assert!(actual.distance(expected) < 0.001, "hub drift at slot {slot}");
                }
            }
        }
    }

    #[test]
    #[ignore = "requires original installed assets"]
    fn classic_reverse_checks_the_displayed_eye_between_camera_ticks() {
        let root = std::env::var_os("NFS_MW_ROOT").unwrap();
        let (_, mut drive, _) = load(Path::new(&root)).unwrap();
        let anchor = drive.vehicle.state.position;
        let back = (drive.camera_eye - anchor).with_y(0.).normalize();
        let wall = drive.camera_eye + back * 0.35;
        let side = Vec3::Y.cross(back) * 10.;
        drive.world = CollisionWorld::new(vec![Triangle::new(
            wall - side - Vec3::Y * 5.,
            wall + side - Vec3::Y * 5.,
            wall + Vec3::Y * 5.,
        )]).unwrap();
        drive.presentation_started();
        let eye = drive.camera_eye;
        drive.vehicle.state.position += back * 0.15;
        drive.update_visuals(nfsmw_vehicle::FIXED_DT);
        assert_eq!(drive.camera_eye, eye);
        let rendered = Vec3::from(drive.frame().camera_eye);
        assert!(((wall - rendered).dot(back) - 0.3).abs() < 0.002);
    }

    #[test]
    #[ignore = "requires original installed assets"]
    fn moving_camera_stays_with_car_and_width_preserves_other_dimensions() {
        let root = std::env::var_os("NFS_MW_ROOT").unwrap();
        let (scene, mut drive, _) = load(Path::new(&root)).unwrap();
        let (original, _) =
            rockport_assets::bmw::load_with_car(Path::new(&root), "BMWM3GTRE46").unwrap();
        let bounds = |meshes: &[nfsmw_render::Mesh]| {
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = Vec3::splat(f32::NEG_INFINITY);
            for v in meshes.iter().flat_map(|m| &m.vertices) {
                lo = lo.min(Vec3::from_array(v.position));
                hi = hi.max(Vec3::from_array(v.position));
            }
            hi - lo
        };
        // Compare the shell separately from the suspension, which starts
        // at full extension and uses the original wheel width.
        let mut old_body = Vec::new();
        let mut new_body = Vec::new();
        for (part, old) in drive.parts.iter().zip(&original.meshes) {
            let new = &scene.meshes[part.index];
            if part.wheel.is_some() {
                let old_size = bounds(std::slice::from_ref(old));
                let new_size = bounds(std::slice::from_ref(new));
                assert!((new_size.x - old_size.z).abs() < 1e-4);
                assert!((new_size.y - old_size.y).abs() < 1e-4);
                assert!((new_size.z - old_size.x).abs() < 1e-4);
            } else {
                old_body.push(old.clone());
                new_body.push(new.clone());
            }
        }
        let before = bounds(&old_body);
        let after = bounds(&new_body);
        assert!((after.x - before.z * WIDTH_SCALE).abs() < 1e-4);
        assert!((after.y - before.y).abs() < 1e-4);
        assert!((after.z - before.x).abs() < 1e-4);
        println!(
            "Car dimensions: width {} -> {}, height {}, length {}",
            before.z, after.x, after.y, after.z
        );
        drive.camera_obstacles = false; // isolate follow behavior from boom collisions
        let attributes = std::fs::read(Path::new(&root).join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let (profiles, _) = crate::camera_profile::read(&attributes).unwrap();
        for speed in [0., 105. / 3.6, 170. / 3.6, 80., 0., -12.] {
            drive.vehicle.state.speed = speed;
            drive.vehicle.state.velocity = nfsmw_vehicle::forward(drive.vehicle.state.yaw) * speed;
            for _ in 0..600 {
                drive.vehicle.state.position += nfsmw_vehicle::forward(drive.vehicle.state.yaw)
                    * speed
                    * nfsmw_vehicle::FIXED_DT;
                drive.update_camera(nfsmw_vehicle::FIXED_DT);
            }
            let offset = drive.camera_eye - drive.vehicle.state.position;
            let distance = Vec3::new(offset.x, 0., offset.z).length();
            assert!(
                distance >= profiles.close.distance.abs() - 0.02
                    && distance <= profiles.close.distance.abs() * 1.2 + 0.02,
                "{speed}: {distance}"
            );
            println!(
                "Speed {} km/h: horizontal camera distance {distance}",
                speed * 3.6
            );
        }
        // A turn should ease the viewing offset, rather than snapping it.
        let before = drive.camera_eye - drive.vehicle.state.position;
        drive.vehicle.state.yaw += 0.5;
        drive.update_camera(nfsmw_vehicle::FIXED_DT);
        let after = drive.camera_eye - drive.vehicle.state.position;
        assert!(before.distance(after) < 0.2);
        // Visual scheduling must neither advance physics nor call the camera at
        // every120Hz host tick. The original scheduler quantum is1/60s.
        drive.presentation_started();
        let eye = drive.camera_eye;
        let frame = drive.frame();
        drive.vehicle.state.position += Vec3::X;
        let state = format!("{:?}", drive.vehicle.state);
        drive.update_visuals(nfsmw_vehicle::FIXED_DT);
        assert_eq!(eye, drive.camera_eye);
        let moved = drive.frame();
        assert_eq!(
            Vec3::from(moved.camera_eye),
            Vec3::from(frame.camera_eye) + Vec3::X
        );
        assert_eq!(
            Vec3::from(moved.camera_target),
            Vec3::from(frame.camera_target) + Vec3::X
        );
        drive.update_visuals(nfsmw_vehicle::FIXED_DT);
        assert!(eye.distance(drive.camera_eye) > 0.5);
        assert_eq!(drive.frame().camera_eye, drive.camera_eye.to_array());
        assert_eq!(state, format!("{:?}", drive.vehicle.state));
    }
    #[test]
    #[ignore = "requires original installed assets"]
    fn road_to_sidewalk_crossing_on_original_sector() {
        let root = std::env::var_os("NFS_MW_ROOT").unwrap();
        let (scene, drive, _) = load(Path::new(&root)).unwrap();
        let mut sidewalks = Vec::new();
        let mut road = Vec::new();
        for m in &scene.meshes {
            if !m.name.contains(":TRN_CT_ROAD_") {
                continue;
            }
            for ids in m.indices.chunks_exact(3) {
                let p = |i: u32| Vec3::from_array(m.vertices[i as usize].position);
                let t = Triangle::new(p(ids[0]), p(ids[1]), p(ids[2]));
                if m.name.contains("Sidewalk") {
                    sidewalks.push(t);
                } else {
                    road.push(t);
                }
            }
        }
        let on = |p: Vec3, ts: &[Triangle]| {
            ts.iter()
                .any(|t| ray_triangle(p + Vec3::Y * 0.4, -Vec3::Y, *t).is_some_and(|d| d < 0.8))
        };
        for t in &sidewalks {
            let center = (t.a + t.b + t.c) / 3.;
            for angle in 0..16 {
                let yaw = angle as f32 * std::f32::consts::TAU / 16.;
                let start = center - nfsmw_vehicle::forward(yaw) * 8.;
                let Ok(mut v) =
                    Vehicle::spawn_with_config(&drive.world, start, yaw, drive.vehicle.config)
                else {
                    continue;
                };
                if !on(v.state.position, &road) || on(v.state.position, &sidewalks) {
                    continue;
                }
                let start = v.state.position;
                v.state.speed = 5.;
                for _ in 0..240 {
                    v.step(Input::default(), nfsmw_vehicle::FIXED_DT, &drive.world);
                    if v.state.position.distance(start) > 7. && on(v.state.position, &sidewalks) {
                        println!(
                            "Verified asphalt -> sidewalk: {start:?} -> {:?}, yaw={yaw}",
                            v.state.position
                        );
                        return;
                    }
                }
            }
        }
        panic!("No asphalt-to-sidewalk route could be traversed");
    }
    #[test]
    fn chase_boom_hits_only_faces_ahead_inside_triangle() {
        let face = Triangle::new(
            Vec3::new(-2., 0., -3.),
            Vec3::new(2., 0., -3.),
            Vec3::new(0., 4., -3.),
        );
        assert!((ray_triangle(Vec3::Y, -Vec3::Z, face).unwrap() - 3.).abs() < 1e-6);
        assert!(ray_triangle(Vec3::Y, Vec3::Z, face).is_none());
        assert!(ray_triangle(Vec3::new(10., 1., 0.), -Vec3::Z, face).is_none());
        assert!(ray_triangle(Vec3::Y, Vec3::X, face).is_none());
    }
}

impl TrafficCar {
    fn contact_props(
        &mut self, props: &mut nfsmw_vehicle::dynamic_props::SteppedProps<'_>,
        world: &CollisionWorld, dt: f32,
    ) -> nfsmw_vehicle::dynamic_props::StepReport {
        let previous = self.driver.rigid_body(self.previous);
        let mut body = self.driver.rigid_body(self.state);
        let response = props.contact(&mut body, &previous, &self.driver.collision_shapes, world, dt);
        if let Some(hit) = response.impacts.iter()
            .filter(|hit| hit.vehicle_linear_impulse != Vec3::ZERO || hit.vehicle_delta_angular_velocity != Vec3::ZERO)
            .max_by(|a, b| a.impulse.total_cmp(&b.impulse))
        {
            let delta_speed = (Vec3::from(body.velocity) - self.state.velocity).length();
            if delta_speed > self.impact {
                self.impact = delta_speed;
                self.impact_position = Some(hit.point);
            }
            crate::npc_motion::CivilianDriver::publish_rigid(&mut self.state, &body);
            self.driver.strike_load(self.state, hit.point, delta_speed);
            self.recovery_ready = false;
            self.crash = true;
            self.pending_time = 0.;
        }
        response
    }

    fn blocked(&self) -> bool {
        self.crash || !self.driver.autonomous || self.driver.incident > 0. || self.driver.reverse_time > 0.
    }

    fn struck(&mut self, body: &nfsmw_vehicle::native_rigidbody::NativeRigidBody, impulse: f32, point: Vec3, emit: bool) {
        let delta_speed = impulse / self.driver.mass;
        if delta_speed > self.impact {
            self.impact = delta_speed;
            self.impact_position = emit.then_some(point);
        }
        crate::npc_motion::CivilianDriver::publish_rigid(&mut self.state, body);
        self.driver.strike_load(self.state, point, delta_speed);
        self.previous = self.state;
        self.contact_bounds = self.sweep_bounds();
        self.recovery_ready = false;
        self.crash = true;
        self.pending_time = 0.;
    }

    fn sweep_bounds(&self) -> (Vec3, Vec3) {
        let reach = Vec3::splat(self.collision_radius);
        (self.previous.position.min(self.state.position) - reach,
         self.previous.position.max(self.state.position) + reach)
    }
}

impl Drive {
    fn tick_traffic_effects(&mut self, dt: f32) {
        use rockport_assets::particles::{GLASS_EMITTERS, HIT_DUST_EMITTERS, SPARK_EMITTERS};

        use crate::traffic_grounds::EffectPreview;
        self.traffic_preview_time = (self.traffic_preview_time - dt).max(0.);
        for (index, car) in self.traffic.iter_mut().enumerate() {
            let preview_skid = index == 0 && self.traffic_preview == EffectPreview::Skid
                && self.traffic_preview_time > 0.;
            car.horn = (car.horn - dt).max(0.);
            car.horn_cooldown = (car.horn_cooldown - dt).max(0.);
            car.impact_cooldown = (car.impact_cooldown - dt).max(0.);
            car.skid_cooldown = (car.skid_cooldown - dt).max(0.);
            let state = car.state;
            let controls = car.driver.applied;
            if self.traffic_visuals_enabled {
                car.lights.advance(&self.world, &car.driver, &state, car.crash, dt);
            }
            if car.driver.autonomous && !car.crash && car.horn_cooldown == 0.
                && controls.brake > 0.65 && state.speed > 4.
                && car.driver.lead.is_some_and(|lead| lead.distance_squared(state.position) <= 400.)
            {
                car.horn = 1.2;
                car.horn_cooldown = 3. + car.phase * 10.;
            }
            let impact = std::mem::take(&mut car.impact);
            let impact_position = car.impact_position.take();
            if impact > 1.5 {
                car.damage = (car.damage + impact * 0.06).min(1.);
            }
            if state.position.distance_squared(self.camera_eye) > 90. * 90. {
                car.skid = 0.;
                continue;
            }
            let forward = nfsmw_vehicle::forward(state.yaw);
            let side = forward.cross(Vec3::Y);
            let slip = (state.velocity.dot(side).abs() - 2.5) * 0.2;
            let brake_skid = (controls.brake - 0.8).max(0.) * (state.speed - 10.).max(0.) * 0.3;
            let ground = if preview_skid || slip.max(brake_skid) > 0. {
                self.world.ground_height(state.position, 0.2, car.driver.height + 0.7)
            } else {
                None
            };
            car.skid = if preview_skid { 1. } else if ground.is_some() {
                slip.max(brake_skid).clamp(0., 1.)
            } else { 0. };
            let seed = (car.effect_id as u32).wrapping_add(self.elapsed.to_bits());
            if let Some(position) = impact_position.filter(|_| impact > 1.5 && car.impact_cooldown == 0.) {
                car.impact_cooldown = 0.2;
                if let Some(audio) = self.audio.as_mut().filter(|_| self.traffic_audio_enabled) {
                    audio.traffic_impact(position, impact, car.effect_id);
                }
                if self.traffic_visuals_enabled {
                    self.props.traffic_particles(car.effect_id, position, state.velocity * 0.15, seed,
                        &SPARK_EMITTERS);
                }
                if impact > 4. {
                    if self.traffic_visuals_enabled {
                        self.props.traffic_particles(car.effect_id, position, state.velocity * 0.12, seed,
                            &GLASS_EMITTERS);
                    }
                    if let Some(audio) = self.audio.as_mut().filter(|_| self.traffic_audio_enabled) {
                        let _ = audio.named_impact("sfx_glass_shatter", None, position.to_array(),
                            (impact / 12.).clamp(0., 1.));
                    }
                }
            }
            if self.traffic_visuals_enabled && car.skid > 0. && car.skid_cooldown == 0. {
                car.skid_cooldown = 0.12;
                let rear = state.position - forward * car.driver.wheelbase * 0.5;
                let rear = Vec3::new(rear.x, ground.unwrap_or(rear.y) + 0.07, rear.z);
                if ground.is_some() && (state.speed.abs() > 3. || preview_skid) {
                    for offset in [-0.72, 0.72] {
                        let at = rear + side * (offset * car.driver.half_width);
                        if let Some(y) = self.world.ground_height(at, 0.6, 0.6) {
                            if car.marks.len() == 32 {
                                car.marks.pop_front();
                            }
                            car.marks.push_back(crate::traffic_visual::Mark {
                                center: Vec3::new(at.x, y + 0.025, at.z),
                                side,
                                tangent: state.velocity.with_y(0.).try_normalize().unwrap_or(forward),
                                length: (state.speed.abs() * 0.12).clamp(0.45, 3.),
                                time: self.elapsed,
                            });
                        }
                    }
                }
                self.props.traffic_particles(car.effect_id, rear, state.velocity * 0.05, seed,
                    &HIT_DUST_EMITTERS);
            }
        }
    }

    fn resolve_police_contacts(&mut self, player_before: &nfsmw_vehicle::native_rigidbody::NativeRigidBody) {
        let Some(scenario) = &mut self.police_scenario else { return };
        let pursuing = scenario.dispatch.as_ref().is_some_and(|d|
            d.status.phase == crate::police_spawn::Phase::Pursuing);
        let mut strongest_hit = 0_f32;
        for index in 0..scenario.cars.len() {
            let (head, tail) = scenario.cars.split_at_mut(index + 1);
            let car = &mut head[index];
            let Some(before) = &car.previous else { continue };
            let police = &mut car.vehicle;
            let player_velocity = Vec3::from(player_before.velocity);
            let approaching_contact = player_velocity.length_squared() > 9.
                && player_velocity.dot(Vec3::from(before.position) - Vec3::from(player_before.position)) > 0.;
            let player_hit = resolve_physical_pair(police, before, &mut self.vehicle, player_before);
            if player_hit.is_some() {
                if let Some(block) = &mut scenario.block { block.contact(car.slot); }
            }
            if let Some(impulse) = player_hit.filter(|_| pursuing && scenario.target.is_none()) {
                let toward = (Vec3::from(player_before.position) - Vec3::from(before.position))
                    .with_y(0.).normalize_or_zero();
                let police_speed = Vec3::from(before.velocity).dot(toward);
                if police_speed > 5. && police_speed > player_velocity.dot(toward) + 3. {
                    strongest_hit = strongest_hit.max(impulse * player_before.inverse_mass);
                }
            }
            for other in tail {
                if let Some(other_before) = &other.previous {
                    resolve_physical_pair(police, before, &mut other.vehicle, other_before);
                }
            }
            for traffic in &mut self.traffic {
                if traffic.contact_vehicle(police, before) {
                    if Some(traffic.effect_id) == scenario.target && car.controller.assignment.role == Role::Contact {
                        car.controller.assignment.cooldown = police_coordination::CONTACT_COOLDOWN;
                    }
                }
            }
            if player_hit.is_some() && scenario.target.is_none() && car.controller.assignment.role == Role::Contact {
                car.controller.assignment.cooldown = police_coordination::CONTACT_COOLDOWN;
                scenario.tactical_tick = 0.;
            }
            if player_hit.is_some() && approaching_contact {
                if let Some(dispatch) = &mut scenario.dispatch {
                    if pursuing {
                        dispatch.career.police_hit();
                    } else {
                        dispatch.begin(car, crate::police_spawn::Reason::PoliceContact);
                    }
                }
            }
        }
        if let Some(dispatch) = &mut scenario.dispatch {
            dispatch.record_impact(self.elapsed, strongest_hit);
        }
    }

    fn resolve_vehicle_contacts(&mut self, mut previous: nfsmw_vehicle::native_rigidbody::NativeRigidBody) {
        use nfsmw_vehicle::dynamic_props::vehicle_contact::{collide_with_point, Motion};
        let _profile = nfsmw_render::profile::span("traffic.vehicle_contacts");

        // Independent material choices shared by all traffic participants.
        const RESTITUTION: f32 = 0.1;
        const FRICTION: f32 = 0.5;
        let overlapping = |(amin, amax): (Vec3, Vec3), (bmin, bmax): (Vec3, Vec3)| {
            !amin.cmpgt(bmax).any() && !bmin.cmpgt(amax).any()
        };
        let Some(mut player) = self.vehicle.diagnostic_native_body() else { return };
        let shapes = self.vehicle.vehicle_contact_shapes();
        let response = self.vehicle.vehicle_contact_response();
        let reach = Vec3::splat(collision_radius(shapes));
        for car in &mut self.traffic {
            car.contact_bounds = car.sweep_bounds();
        }
        let mut player_hit = false;
        for pass in 0..4 {
            let mut changed = false;
            let restitution = if pass == 0 { RESTITUTION } else { 0. };
            for car in &mut self.traffic {
                let from = Vec3::from(previous.position);
                let to = Vec3::from(player.position);
                if !overlapping((from.min(to) - reach, from.max(to) + reach), car.contact_bounds) {
                    continue;
                }
                let start = car.driver.rigid_body(car.previous);
                let mut body = car.driver.rigid_body(car.state);
                let hit = collide_with_point(
                    Motion { previous: &previous, body: &mut player, response, shapes },
                    Motion { previous: &start, body: &mut body, response: Default::default(), shapes: &car.driver.collision_shapes },
                    restitution, FRICTION,
                );
                if let Some((impulse, point)) = hit {
                    car.struck(&body, impulse, point, true);
                    previous = player.clone();
                    player_hit = true;
                    changed = true;
                }
            }
            // Only near pairs reach compound SAT or build inverse inertia matrices.
            for index in 0..self.traffic.len() {
                let (head, tail) = self.traffic.split_at_mut(index + 1);
                let a = &mut head[index];
                for b in tail {
                    if !overlapping(a.contact_bounds, b.contact_bounds) {
                        continue;
                    }
                    let start_a = a.driver.rigid_body(a.previous);
                    let start_b = b.driver.rigid_body(b.previous);
                    let mut body_a = a.driver.rigid_body(a.state);
                    let mut body_b = b.driver.rigid_body(b.state);
                    let hit = collide_with_point(
                        Motion { previous: &start_a, body: &mut body_a, response: Default::default(), shapes: &a.driver.collision_shapes },
                        Motion { previous: &start_b, body: &mut body_b, response: Default::default(), shapes: &b.driver.collision_shapes },
                        restitution, FRICTION,
                    );
                    if let Some((impulse, point)) = hit {
                        // Both vehicles take damage. The lighter vehicle owns the shared effect.
                        let a_emits = a.driver.mass <= b.driver.mass;
                        a.struck(&body_a, impulse, point, a_emits);
                        b.struck(&body_b, impulse, point, !a_emits);
                        changed = true;
                    }
                }
            }
            if !changed { break; }
        }
        for index in 0..self.traffic.len() {
            let car = &self.traffic[index];
            if !car.recovery_ready { continue; }
            let body = car.driver.rigid_body(car.state);
            let bounds = car.contact_bounds;
            let p = Vec3::from(player.position);
            use nfsmw_vehicle::dynamic_props::vehicle_contact::touching;
            let still_touching = (overlapping(bounds, (p - reach, p + reach))
                && touching(&body, &car.driver.collision_shapes, &player, shapes))
                || self.traffic.iter().enumerate().any(|(j, other)| j != index
                    && overlapping(bounds, other.contact_bounds)
                    && touching(&body, &car.driver.collision_shapes,
                        &other.driver.rigid_body(other.state), &other.driver.collision_shapes));
            if !still_touching {
                let car = &mut self.traffic[index];
                car.crash = false;
                car.driver.timer = 0.;
                car.driver.reverse_time = 0.;
                car.driver.incident = 0.;
                if !car.driver.autonomous {
                    car.state.velocity = Vec3::ZERO;
                    car.state.speed = 0.;
                }
                car.state.angular_velocity = Vec3::ZERO;
                car.state.roll = 0.;
            }
            self.traffic[index].recovery_ready = false;
        }
        if player_hit {
            self.vehicle.publish_vehicle_contact(player);
            if let Some(career) = self.police_scenario.as_mut()
                .and_then(|s| s.witnessed_impact(&self.world, self.vehicle.state)) {
                career.traffic_hit();
            }
        }
    }
}

fn resolve_physical_pair(
    a: &mut Vehicle,
    before_a: &nfsmw_vehicle::native_rigidbody::NativeRigidBody,
    b: &mut Vehicle,
    before_b: &nfsmw_vehicle::native_rigidbody::NativeRigidBody,
) -> Option<f32> {
    use nfsmw_vehicle::dynamic_props::vehicle_contact::{collide_with_point, Motion};
    if a.state.position.distance_squared(b.state.position) > 24. * 24. {
        return None;
    }
    let (mut body_a, mut body_b) = a.diagnostic_native_body().zip(b.diagnostic_native_body())?;
    let (impulse, _) = collide_with_point(
        Motion { previous: before_a, body: &mut body_a, response: a.vehicle_contact_response(),
            shapes: a.vehicle_contact_shapes() },
        Motion { previous: before_b, body: &mut body_b, response: b.vehicle_contact_response(),
            shapes: b.vehicle_contact_shapes() },
        0.1, 0.5,
    )?;
    a.publish_vehicle_contact(body_a);
    b.publish_vehicle_contact(body_b);
    Some(impulse)
}

fn collision_radius(shapes: &[nfsmw_vehicle::static_collision::Primitive]) -> f32 {
    shapes.iter().map(|p| p.bounding_radius()).fold(0., f32::max)
}

pub(crate) fn install_car_model(
    scene: &mut Scene, model: rockport_assets::vehicles::VehicleModel,
) -> Vec<CarPart> {
    let first = scene.meshes.len();
    let parts = (0..model.scene.meshes.len())
        .map(|mesh| CarPart {
            index: first + mesh,
            wheel: model.wheels.iter().find(|(j, _, _)| *j == mesh)
                .map(|&(_, slot, center)| (Vec3::from(center), slot < 2, true)),
        })
        .collect();
    scene.meshes.extend(model.scene.meshes);
    parts
}

fn police_model(
    scene: &mut Scene,
    unit: crate::pursuit_grounds::Unit,
    installed_model: Option<rockport_assets::vehicles::VehicleModel>,
) -> (Vec<CarPart>, crate::pursuit_grounds::Patrol) {
    let first = scene.meshes.len();
    let (parts, lamps, bumpers, variants) = if let Some(mut installed) = installed_model {
        // Keep the installed housing and damage stages separate from the LED banks.
        let original_count = installed.scene.meshes.len();
        let overlays = crate::pursuit_grounds::installed_lamps(&installed.scene);
        let variants = crate::pursuit_grounds::damage_variants(&installed.scene, first);
        let parts = (0..original_count + overlays.len())
            .map(|i| CarPart {
                index: first + i,
                wheel: installed
                    .wheels
                    .iter()
                    .find(|(mesh, _, _)| *mesh == i)
                    .map(|&(_, slot, center)| (Vec3::from(center), slot < 2, true)),
            })
            .collect();
        let lamps = overlays
            .into_iter()
            .enumerate()
            .map(|(i, (mesh, side))| {
                installed.scene.meshes.push(mesh);
                (first + original_count + i, side)
            })
            .collect();
        scene.meshes.extend(installed.scene.meshes);
        (parts, lamps, Vec::new(), variants)
    } else {
        let (meshes, centers, lamps, bumper) = unit.model();
        let first_wheel = meshes.len() - centers.len();
        let parts = (0..meshes.len())
            .map(|i| CarPart {
                index: first + i,
                wheel: i
                    .checked_sub(first_wheel)
                    .map(|slot| (centers[slot], slot < 2, true)),
            })
            .collect();
        scene.meshes.extend(meshes);
        (
            parts,
            vec![(first + lamps[0], 0), (first + lamps[1], 1)],
            vec![first + bumper],
            Vec::new(),
        )
    };
    (
        parts,
        crate::pursuit_grounds::Patrol::new(unit, lamps, bumpers, variants),
    )
}

pub(crate) fn car_transforms<'a>(
    s: &'a nfsmw_vehicle::State,
    suspension: [f32; 4],
    parts: &'a [CarPart],
    patrol: Option<(&'a crate::pursuit_grounds::Patrol, usize)>,
    translation: Vec3,
) -> impl Iterator<Item = MeshTransform> + 'a {
    let rotation = Quat::from_rotation_y(s.yaw)
        * Quat::from_rotation_x(s.pitch)
        * Quat::from_rotation_z(s.roll);
    let body = Mat4::from_rotation_translation(rotation, translation);
    parts.iter().map(move |p| {
        let local = if let Some((center, front, tire)) = p.wheel {
            let steer = if front {
                s.front_steering[usize::from(center.x >= 0.)]
            } else {
                0.
            };
            let wheel_index = if front { 0 } else { 2 } + usize::from(center.x >= 0.);
            let spin = if tire {
                -s.wheel_rotations[wheel_index]
            } else {
                0.
            };
            let pivot = center + Vec3::Y * suspension[wheel_index];
            Mat4::from_translation(pivot)
                * Mat4::from_rotation_y(steer)
                * Mat4::from_rotation_x(spin)
                * Mat4::from_translation(-center)
        } else {
            patrol
                .and_then(|(patrol, slot)| patrol.local_transform(p.index, slot))
                .unwrap_or(Mat4::IDENTITY)
        };
        MeshTransform {
            mesh_index: p.index,
            matrix: (body * local).to_cols_array_2d(),
        }
    })
}

#[test]
fn patrol_radar_uses_nearest_range_and_signed_player_bearing() {
    let origin = Vec3::new(5., 1., -8.);
    for yaw in [0., 1.2, -2.7] {
        let forward = nfsmw_vehicle::forward(yaw);
        let right = nfsmw_vehicle::right(yaw);
        for sign in [-1., 1.] {
            let near = origin + forward * 4. + right * (sign * 3.);
            let far = origin - forward * 40.;
            let [distance, angle] = nearest_patrol(origin, yaw, [far, Vec3::NAN, near].into_iter()).unwrap();
            assert!((distance - 5.).abs() < 0.001);
            assert!((angle - sign * 3_f32.atan2(4.)).abs() < 0.001);
        }
    }
    assert!(nearest_patrol(origin, 0., std::iter::empty()).is_none());
}

#[cfg(test)]
#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_pursuit_target_recovers_only_below_support() -> Result<(), Box<dyn Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = rockport_document::Document::default();
    document.project.world_profile = rockport_document::SceneKind::PursuitTestingGrounds.profile().into();
    document.project.extra.insert(crate::police_driving::FIELD.into(), serde_json::json!({
        "lane": 10068, "speed_kmh": 48., "units": ["COPMIDSIZE"],
        "civilian_target": {"vehicle": "TRAFTAXI", "goal": 6361}
    }));
    let catalog = rockport_assets::catalog::Catalog { entries: Vec::new() };
    let mut play = crate::project::prepare(&root, &document, &catalog)?;
    let drive = &mut play.driver;
    drive.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
    assert!(drive.hud_frame().pursuit.is_none());
    assert!(drive.hud_frame().police_radar.is_none());
    let car = &mut drive.traffic[0];
    let original = car.state.position;
    car.crash = true;
    car.state.velocity.y = -3.;
    drive.recover_pursuit_target();
    assert!(drive.traffic[0].crash);
    drive.traffic[0].state.position.y -= 50.;
    drive.recover_pursuit_target();
    assert!(!drive.traffic[0].crash);
    assert!(drive.traffic[0].state.position.distance(original) < 25.);
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_director_stages_admits_and_resets_reinforcements() -> Result<(), Box<dyn Error>> {
    use crate::pursuit_director::Decision;

    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = rockport_document::Document::default();
    document.project.world_profile = rockport_document::SceneKind::PursuitTestingGrounds.profile().into();
    document.project.extra.insert(crate::police_driving::FIELD.into(), serde_json::json!({
        "lane": 10068, "speed_kmh": 0., "units": ["COPMIDSIZE", "COPSUV"], "initial_heat": 1,
    }));
    let catalog = rockport_assets::catalog::Catalog { entries: Vec::new() };
    let mut play = crate::project::prepare(&root, &document, &catalog)?;
    let drive = &mut play.driver;
    let status = drive.pursuit_diagnostics().unwrap();
    assert_eq!((status.active, status.reserve, status.heat), (1, 1, 1));
    let initial = drive.hud_frame().pursuit.unwrap();
    assert!(initial.authored && initial.objective.is_empty());
    assert_eq!((initial.elapsed, initial.units), (0., 1));
    assert_eq!(initial.display_time, Some(0.));
    assert_eq!(initial.goal_count, 0);
    assert!(drive.hud_frame().police_radar.is_none());
    drive.request_reinforcement();
    assert_eq!(drive.pursuit_diagnostics().unwrap().decision, Decision::AtLimit);
    drive.force_heat_escalation();
    drive.request_reinforcement();
    for _ in 0..(2. / nfsmw_vehicle::FIXED_DT).ceil() as usize {
        drive.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
    }
    assert_eq!(drive.pursuit_diagnostics().unwrap().arrivals, 0);
    for _ in 0..(8. / nfsmw_vehicle::FIXED_DT).ceil() as usize {
        drive.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
        if drive.pursuit_diagnostics().unwrap().arrivals == 1 {
            break;
        }
    }
    let status = drive.pursuit_diagnostics().unwrap();
    assert_eq!((status.active, status.reserve, status.arrivals), (2, 0, 1), "{status:?}");
    assert_eq!(drive.police_debug().nth(1).unwrap().unit, "COPSUV");
    let hud = drive.hud_frame().pursuit.unwrap();
    assert_eq!((hud.units, hud.heat), (2, 2));
    assert!(hud.elapsed >= 4.9);
    let reinforcement = &mut drive.police_scenario.as_mut().unwrap().cars[1];
    reinforcement.patrol.status.damage = 1.;
    drive.camera_eye = drive.vehicle.state.position + Vec3::Y;
    drive.camera_target = drive.camera_eye - (reinforcement.vehicle.state.position - drive.camera_eye).normalize();
    let damaged = drive.hud_frame().pursuit.unwrap().damaged;
    assert!(damaged >= 1);
    drive.pursuit_director_tick(0.);
    let status = drive.pursuit_diagnostics().unwrap();
    assert_eq!((status.active, status.reserve, status.retired), (1, 1, 1));
    assert_eq!(drive.hud_frame().pursuit.unwrap().units, 1);
    assert_eq!(drive.hud_frame().pursuit.unwrap().damaged, damaged);
    drive.reset();
    assert_eq!(drive.hud_frame().pursuit.unwrap().elapsed, 0.);
    assert_eq!(drive.hud_frame().pursuit.unwrap().damaged, 0);
    let status = drive.pursuit_diagnostics().unwrap();
    assert_eq!((status.active, status.reserve, status.heat, status.arrivals), (1, 1, 1, 0));
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_sector_141_detects_unseeded_wall_stall() -> Result<(), Box<dyn Error>> {
    measure_sector_141_recovery("COPMIDSIZE", 2., 0.)?;
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_recovery_responsiveness() -> Result<(), Box<dyn Error>> {
    for (unit, width, angle) in [("COPGTO", 1.7, 0.22), ("COPSUV", 1.5, -0.20)] {
        measure_sector_141_recovery(unit, width, angle)?;
    }
    Ok(())
}

#[cfg(test)]
fn measure_sector_141_recovery(unit: &str, width: f32, angle: f32) -> Result<(), Box<dyn Error>> {
    use crate::npc_motion::RouteFollower;
    use nfsmw_vehicle::{static_collision::CollisionTriangle, Triangle, FIXED_DT};
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let LoadedWorld {
        mut driver,
        mut scene,
        ..
    } = load_world(&root, None, rockport_document::SceneKind::Rockport, &[])?;
    assert_eq!(driver.initial_sector, 141);
    let network = rockport_world::navigation::Network::load_installed(&root)?;
    let start = driver.vehicle.state;
    let (lane, lane_path, _, target_pose) = network
        .lanes_with_bounds()
        .filter_map(|(lane, lo, hi)| {
            if start
                .position
                .distance_squared(start.position.clamp(lo, hi))
                > 90. * 90.
            {
                return None;
            }
            let route = rockport_world::navigation::Route {
                lanes: vec![lane.id],
                cost: 0.,
            };
            let lane_path = RouteFollower::new(&network, &route)?;
            let cop = lane_path.spawn_at(3.)?;
            let target = lane_path.spawn_at(25.)?;
            for (point, _) in [cop, target] {
                driver.world.ground_height(point, 2., 3.)?;
            }
            Some((lane.id, lane_path, cop, target))
        })
        .min_by(|a, b| {
            a.2 .0
                .distance_squared(start.position)
                .total_cmp(&b.2 .0.distance_squared(start.position))
        })
        .expect("sector 141 road with room for a cruiser and target");
    driver
        .vehicle
        .diagnostic_place_native(target_pose.0, target_pose.1)?;
    driver.configure_police(
        &root,
        &mut scene,
        crate::police_driving::Scenario {
            lane,
            speed_kmh: 0.,
            units: vec![unit.into()],
            traffic: false,
            civilian_target: None,
            initial_heat: None,
            heat_factor_index: None,
            tactic: Default::default(),
        },
        network,
        lane_path,
    )?;
    // A finite barrier across the cruiser-to-player line, on sector 141's
    // installed road surface. The controller and gearbox start unseeded.
    let car = &mut driver.police_scenario.as_mut().unwrap().cars[0];
    let p = car.vehicle.rigid_body_position();
    let forward = nfsmw_vehicle::forward(car.vehicle.state.yaw);
    let side = Quat::from_rotation_y(angle) * forward.cross(Vec3::Y);
    let middle = p + forward * (car.patrol.status.unit.dimensions[2] * 0.5 + 0.3);
    let a = middle - side * width - Vec3::Y * 2.;
    let b = middle + side * width - Vec3::Y * 2.;
    let c = a + Vec3::Y * 4.;
    let d = b + Vec3::Y * 4.;
    let mut barrier = CollisionWorld::empty_resident_sector(p, p)?;
    barrier.set_static_geometry(
        [Triangle::new(a, b, c), Triangle::new(b, d, c)]
            .into_iter()
            .enumerate()
            .map(|(id, triangle)| CollisionTriangle {
                triangle,
                owner: None,
                sector: 141,
                resource: u32::MAX,
                triangle_id: 0x8000_0000 | id as u32,
                material: 0,
            })
            .collect(),
    )?;
    let road = std::mem::replace(&mut driver.world, CollisionWorld::unloaded());
    driver.world = CollisionWorld::from_sectors(vec![
        std::sync::Arc::new(road),
        std::sync::Arc::new(barrier),
    ])?;
    let mut hit_at = None;
    let mut recovered = false;
    let mut cleared = false;
    let mut reversed = 0_f32;
    let mut reverse_start = None;
    let mut previous_mode = "";
    let mut renewed_stall = 0.;
    let mut selected_at = None;
    let mut gear_at = None;
    let mut first_forward_gear_at = None;
    let mut turn_at = None;
    let mut forward_at = None;
    let mut peak_reverse = 0_f32;
    let mut peak_wheel_angle = 0_f32;
    let mut half_second_acceleration = None;
    for tick in 0..3600 {
        driver.step(DrivingInput::default(), FIXED_DT);
        let car = &driver.police_scenario.as_ref().unwrap().cars[0];
        let state = car.vehicle.state;
        let controller = &car.controller;
        let time = tick as f32 * FIXED_DT;
        assert!(state.position.y > p.y - 15., "{unit} fell below sector 141 at {time}s");
        if controller.recovery_selected() {
            selected_at.get_or_insert((time, state.yaw));
        }
        let barrier_contact = car
            .vehicle
            .static_contacts()
            .iter()
            .any(|contact| contact.resource == u32::MAX);
        if barrier_contact {
            hit_at.get_or_insert(time);
        }
        if recovered
            && barrier_contact
            && state.velocity.length() < 1.
            && controller.last_input.throttle > 0.
        {
            renewed_stall += FIXED_DT;
        }
        if state.gear < 0 && !recovered {
            let origin = *reverse_start.get_or_insert(state.position);
            reversed = reversed.max((origin - state.position).dot(forward));
            let (start_time, start_speed) = *gear_at.get_or_insert((time, state.speed));
            peak_reverse = peak_reverse.max(-state.speed);
            peak_wheel_angle = state
                .front_steering
                .iter()
                .fold(peak_wheel_angle, |peak, wheel| peak.max(wheel.abs()));
            if time - start_time >= 0.5 {
                half_second_acceleration
                    .get_or_insert((start_speed - state.speed) / (time - start_time));
            }
        }
        if gear_at.is_some() && state.gear > 0 {
            first_forward_gear_at.get_or_insert(time);
        }
        if let Some((start, yaw)) = selected_at {
            if nfsmw_vehicle::forward(yaw)
                .angle_between(nfsmw_vehicle::forward(state.yaw))
                .to_degrees()
                >= 30.
            {
                turn_at.get_or_insert(time - start);
            }
        }
        recovered |= reversed > 0.5
            && state.gear > 0
            && state.speed > 2.
            && !controller.points().is_empty()
            && controller.mode == "Pursuing";
        if recovered {
            forward_at.get_or_insert(time);
            cleared |= (state.position - middle).dot(forward) > car.patrol.status.unit.dimensions[2] * 0.5;
        }
        if tick % 120 == 0 || previous_mode != controller.mode || controller.recovery_eligible {
            eprintln!("141 t={:.2} mode={} throttle={:.2} speed={:.2} gear={} contacts={} barrier={} eligible={} selected={} route={} pos={:?} aim={:?}",
                tick as f32 * FIXED_DT, controller.mode, controller.last_input.throttle, state.speed,
                state.gear, car.vehicle.static_contacts().len(), barrier_contact, controller.recovery_eligible,
                controller.recovery_selected(), !controller.points().is_empty(), state.position,
                controller.last_command_aim);
            previous_mode = controller.mode;
        }
    }
    eprintln!("Sector 141 barrier contact={hit_at:?}, reverse travel={reversed:.2} m, pursuit resumed={recovered}, cleared={cleared}, second low-speed contact under throttle={renewed_stall:.3} s");
    eprintln!("{unit} recovery selected={selected_at:?} reverse_gear={gear_at:?} peak_reverse_mps={peak_reverse:.3} mean_initial_reverse_acceleration={half_second_acceleration:?} peak_wheel_angle_deg={:.2} turn_30_deg_s={turn_at:?} forward_gear={first_forward_gear_at:?} resumed={forward_at:?}", peak_wheel_angle.to_degrees());
    let hit_at = hit_at.expect("fixture must reach the barrier");
    let delay = gear_at.expect("engaged reverse").0 - hit_at;
    assert!((0.0..=2. * FIXED_DT).contains(&delay), "{unit} reverse delay {delay:.3} s");
    assert!(forward_at.is_some_and(|t| t - hit_at < 2.5), "{unit} resumed at {forward_at:?}");
    assert!(cleared && renewed_stall < 0.25);
    assert!(peak_reverse > 2. && turn_at.is_some_and(|seconds| seconds < 2.));
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_police_reverses_without_a_forward_route() -> Result<(), Box<dyn Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = rockport_document::Document::default();
    document.project.world_profile = rockport_document::SceneKind::PursuitTestingGrounds
        .profile().into();
    document.project.extra.insert(crate::police_driving::FIELD.into(), serde_json::json!({
        "lane": 10068, "speed_kmh": 0., "units": ["COPMIDSIZE"],
    }));
    let catalog = rockport_assets::catalog::Catalog { entries: Vec::new() };
    let mut play = crate::project::prepare(&root, &document, &catalog)?;
    let drive = &mut play.driver;
    let car = &mut drive.police_scenario.as_mut().unwrap().cars[0];
    let start = car.vehicle.state.position;
    let nose = nfsmw_vehicle::forward(car.vehicle.state.yaw);
    car.controller.seed_recovery(car.vehicle.rigid_body_position(), start + nose * 20.);
    let mut reverse_travel = 0_f32;
    let mut reverse_speed = 0_f32;
    let mut forward_restored = false;
    for _ in 0..480 {
        drive.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
        let car = &drive.police_scenario.as_ref().unwrap().cars[0];
        if car.vehicle.state.gear < 0 {
            reverse_travel = reverse_travel.max((start - car.vehicle.state.position).dot(nose));
            reverse_speed = reverse_speed.max(-car.vehicle.state.speed);
        } else if reverse_speed > 1. && car.vehicle.state.gear > 0 {
            forward_restored |= !car.controller.points().is_empty();
        }
    }
    eprintln!("Reverse travel {reverse_travel:.2} m, peak reverse speed {reverse_speed:.2} m/s");
    assert!((1.0..7.0).contains(&reverse_travel) && (1.0..9.0).contains(&reverse_speed));
    assert!(forward_restored);
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_police_resumes_after_roll_disturbance() -> Result<(), Box<dyn Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = rockport_document::Document::default();
    document.project.world_profile = rockport_document::SceneKind::PursuitTestingGrounds
        .profile().into();
    document.project.extra.insert(crate::police_driving::FIELD.into(), serde_json::json!({
        "lane": 10068, "speed_kmh": 0., "units": ["COPSUV"],
    }));
    let catalog = rockport_assets::catalog::Catalog { entries: Vec::new() };
    let mut play = crate::project::prepare(&root, &document, &catalog)?;
    let drive = &mut play.driver;
    let car = &mut drive.police_scenario.as_mut().unwrap().cars[0];
    let yaw = Quat::from_rotation_y(car.vehicle.state.yaw);
    let mut body = car.vehicle.diagnostic_native_body().unwrap();
    body.position[1] += 0.8;
    body.quaternion = (yaw * Quat::from_rotation_z(1.1)).to_array();
    body.angular_velocity = (yaw * -Vec3::Z * 3.).to_array();
    car.vehicle.publish_vehicle_contact(body);

    let initial = car.vehicle.state.position;
    let mut previous = initial;
    let mut settled = false;
    let mut resumed = false;
    for _ in 0..850 {
        drive.step(DrivingInput::default(), nfsmw_vehicle::FIXED_DT);
        let car = drive.police_debug().next().unwrap();
        assert!(car.position.is_finite() && car.position.distance(previous) < 1.);
        previous = car.position;
        settled |= car.mode == "Settling" && car.assignment.role == Role::Recover;
        resumed |= settled && car.mode == "Pursuing" && car.assignment.role == Role::Trail
            && car.speed_kmh > 10.
            && car.position.distance(initial) > 6.;
    }
    assert!(settled && resumed, "settling={settled}, resumed={resumed}");
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_ambient_police_admission_and_initiation() -> Result<(), Box<dyn Error>> {
    use nfsmw_render::hud::PursuitPhase;
    use crate::police_spawn::{Phase, Reason};
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let network = rockport_world::navigation::Network::load_installed(&root)?;
    let route = rockport_world::navigation::Route { lanes: vec![10068], cost: 0. };
    let start = crate::npc_motion::RouteFollower::new(&network, &route).unwrap()
        .spawn_at(110.).unwrap();
    let LoadedWorld { mut scene, mut driver, rockport_loader, .. } = load_world(
        &root, Some(start), rockport_document::SceneKind::Rockport, &[],
    )?;
    driver.enable_rockport_with_loader(&root, &mut scene, rockport_loader.unwrap())?;
    driver.configure_ambient_police(&root, &mut scene)?;
    driver.presentation_started();
    let dt = nfsmw_vehicle::FIXED_DT;
    assert_eq!(driver.hud_frame().heat, Some(1.));
    assert_eq!(driver.pursuit_diagnostics().unwrap().population_limit, 4);
    assert!(driver.police_debug().next().is_none());
    nfsmw_render::validate_driving_frame(&driver.frame(), scene.meshes.len())?;
    for reason in [Reason::WitnessedSpeeding, Reason::PoliceContact] {
        for tick in 0..1200 {
            driver.step(DrivingInput::default(), dt);
            if tick % 8 == 0 {
                driver.update_visuals(dt * 8.);
                driver.headless_stream_poll();
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            if driver.ambient_police_status().unwrap().phase == Phase::Patrolling {
                break;
            }
        }
        let status = driver.ambient_police_status().unwrap();
        assert_eq!(status.phase, Phase::Patrolling);
        assert!(driver.hud_frame().pursuit.is_none());
        assert_eq!(driver.hud_frame().heat, Some(1.));
        assert!(driver.hud_frame().map.unwrap().police.iter().all(Option::is_none));
        assert_eq!((status.spawned, status.started), (1, 0));
        let scenario = driver.police_scenario.as_ref().unwrap();
        let cop = scenario.cars[0].vehicle.state;
        let nose = nfsmw_vehicle::forward(cop.yaw);
        let distance = cop.position.distance(driver.vehicle.state.position);
        assert!((149. ..=401.).contains(&distance));
        let [range, bearing] = driver.hud_frame().police_radar.expect("patrol radar");
        assert!((range - distance).abs() < 0.001 && bearing.is_finite());
        let cop_lane = scenario.network.recover_lane_center(cop.position, 8., nose).unwrap();
        let mut lane = scenario.director.as_ref().unwrap().roads.patrol_route(&scenario.network, cop_lane.lane).unwrap();
        let sample = lane.target(cop.position, 0., 2.);
        let ahead = lane.length() - sample.remaining + 18.;
        let (mut observer, yaw) = if reason == Reason::PoliceContact {
            (cop.position - nose * 8., cop.yaw)
        } else {
            lane.spawn_at(ahead).unwrap()
        };
        observer.y = driver.world.ground_height(observer, 2., 3.).expect("approach has road support");
        driver.vehicle.diagnostic_place_native(observer, yaw)?;
        for _ in 0..96 {
            driver.step(DrivingInput::default(), dt);
        }
        assert_eq!(driver.ambient_police_status().unwrap().started, 0);
        driver.vehicle.diagnostic_place_native(observer, yaw)?;
        driver.vehicle.diagnostic_initial_motion(nfsmw_vehicle::forward(yaw) * if reason == Reason::PoliceContact { 26. } else { 38. }, Vec3::ZERO)?;
        for _ in 0..180 {
            driver.step(DrivingInput { throttle: 0.65, ..Default::default() }, dt);
            if driver.ambient_police_status().unwrap().phase == Phase::Pursuing { break; }
        }
        let status = driver.ambient_police_status().unwrap();
        eprintln!("Ambient {reason:?}: initial separation {distance:.1} m, state {status:?}");
        assert_eq!(status.reason, Some(reason));
        assert_eq!((status.spawned, status.started), (1, 1));
        assert!(driver.police_scenario.as_ref().unwrap().cars[0].patrol.status.lights);
        if reason == Reason::WitnessedSpeeding {
            let input = driver.police_scenario.as_ref().unwrap().cars[0].controller.last_input;
            assert_eq!((input.throttle, input.brake), (1., 0.), "first tick after witnessing the getaway");
        }
        for _ in 0..20 { driver.step(DrivingInput::default(), dt); }
        assert_eq!(driver.ambient_police_status().unwrap().started, 1);
        assert!(driver.pursuit_career().unwrap().active);
        assert!(driver.pursuit_career().unwrap().infractions > 0);
        let live = driver.hud_frame().pursuit.unwrap();
        assert_eq!(live.phase, PursuitPhase::Chase);
        assert!(driver.hud_frame().police_radar.is_none());
        assert_eq!(live.ticket_lines[0], (live.last_infraction, live.ticket_age));
        assert_eq!((live.completed_goals, live.goal_count), (0, 7));
        assert_eq!(live.display_time, Some(live.elapsed));
        assert!(!live.authored && !live.caption.is_empty() && !live.objective.is_empty());
        assert_eq!(live.units, 1);
        assert_eq!(live.infraction_bits.count_ones(), live.infractions);
        assert!(live.elapsed > 0. && live.ticket_age <= live.elapsed);
        assert!(driver.hud_frame().heat.unwrap() > 1.);
        let patrol = driver.police_debug().next().unwrap();
        let hud = driver.hud_frame().map.unwrap();
        let marker = hud.police[0].expect("pursuit car on minimap");
        assert!(marker.lights);
        assert_eq!(marker.xz, [patrol.position.x, patrol.position.z]);
        assert_eq!(marker.yaw, driver.police_scenario.as_ref().unwrap().cars[0].vehicle.state.yaw);
        assert_eq!(hud.player.xz, [driver.vehicle.state.position.x, driver.vehicle.state.position.z]);
        assert_eq!(hud.player.yaw, driver.vehicle.state.yaw);
        assert!(!patrol.route.is_empty());
        assert_ne!(patrol.assignment.tactic, Tactic::Ram);
        nfsmw_render::validate_driving_frame(&driver.frame(), scene.meshes.len())?;
        if reason == Reason::WitnessedSpeeding {
            // Establish a clear, same-direction getaway after the real ambient handoff.
            let road = crate::npc_motion::RouteFollower::new(&network, &route).unwrap();
            let (cop_start, cop_yaw) = road.spawn_at(38.).unwrap();
            let (player_start, player_yaw) = road.spawn_at(62.).unwrap();
            let cop = &mut driver.police_scenario.as_mut().unwrap().cars[0];
            cop.vehicle.diagnostic_place_native(cop_start, cop_yaw)?;
            cop.vehicle.scenario_initial_speed(9.)?;
            cop.controller = crate::police_driving::Controller::staggered(0);
            cop.controller.begin_ambient_pursuit();
            driver.vehicle.diagnostic_place_native(player_start, player_yaw)?;
            driver.vehicle.scenario_initial_speed(14.)?;
            let mut peak_speed = 0_f32;
            let mut closest = f32::INFINITY;
            for tick in 0..600 {
                let throttle = ((14. - driver.vehicle.state.speed) * 0.3 + 0.3).clamp(0., 0.75);
                driver.step(DrivingInput { throttle, ..Default::default() }, dt);
                if tick % 8 == 0 {
                    driver.update_visuals(dt * 8.);
                    driver.headless_stream_poll();
                }
                let car = &driver.police_scenario.as_ref().unwrap().cars[0];
                let cop = &car.vehicle.state;
                let hud = driver.hud_frame().map.unwrap();
                let unit = hud.police[0].expect("cruiser stays visible during pursuit");
                assert_eq!(unit.xz, [cop.position.x, cop.position.z]);
                assert_eq!(unit.yaw, cop.yaw);
                assert_eq!(hud.player.xz, [driver.vehicle.state.position.x, driver.vehicle.state.position.z]);
                if tick % 60 == 0 {
                    let input = car.controller.last_input;
                    eprintln!("ambient,{tick},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{},{:?},{}",
                        cop.speed, driver.vehicle.state.speed,
                        cop.position.distance(driver.vehicle.state.position),
                        input.throttle, input.brake, input.steer, cop.gear,
                        car.controller.goal, car.controller.mode);
                }
                peak_speed = peak_speed.max(cop.speed);
                closest = closest.min(cop.position.distance(driver.vehicle.state.position));
                assert!(nfsmw_vehicle::forward(cop.yaw).dot(nfsmw_vehicle::forward(cop_yaw)) > 0.,
                    "same-direction chase turned back on itself");
            }
            eprintln!("Ambient getaway: peak police speed {peak_speed:.1} m/s, closest {closest:.1} m");
            assert!(peak_speed > 17. && closest < 18., "patrol failed to accelerate and close");
            // Keep the live poses fixed while the director admits each new
            // tier. Verify the scene, ground fleet and HUD use the same row.
            for (tier, model) in [(2, "COPGHOST"), (3, "COPGTO"), (4, "COPGTOGHOST"),
                                  (5, "COPSPORTHENCH"), (6, "COPSPORTGHOST"), (7, "COPSUVPATROL")] {
                if tier == 7 {
                    // Heat 7 lowers the active limit to six. Free a slot for its patrol.
                    let scenario = driver.police_scenario.as_mut().unwrap();
                    while scenario.cars.len() >= 6 {
                        scenario.director.as_mut().unwrap().return_to_reserve(scenario.cars.remove(1));
                    }
                }
                driver.force_heat_escalation();
                assert_eq!(driver.hud_frame().heat, Some(tier as f32));
                let previous = driver.pursuit_diagnostics().unwrap().arrivals;
                driver.request_reinforcement();
                for _ in 0..(9. / dt) as usize {
                    driver.pursuit_director_tick(dt);
                    if driver.pursuit_diagnostics().unwrap().arrivals > previous { break; }
                }
                assert!(driver.police_debug().any(|car| car.unit == model), "{model} {:?}", driver.pursuit_diagnostics());
                nfsmw_render::validate_driving_frame(&driver.frame(), scene.meshes.len())?;
            }
        }
        if reason == Reason::PoliceContact {
            let detached = driver.police_debug().next().unwrap().position + nose * 500.;
            driver.vehicle.diagnostic_place_native(detached, cop.yaw)?;
            driver.camera_eye = detached;
            driver.camera_target = detached + nose;
            driver.police_scenario.as_mut().unwrap().dispatch.as_mut().unwrap().next_check = driver.elapsed;
            driver.police_population_tick();
            // Streaming distance alone cannot end a pursuit. State 2 pauses
            // the Heat clock until the installed cooldown elapses.
            for _ in 0..(9. / dt) as usize { driver.pursuit_director_tick(dt); }
            assert_eq!(driver.pursuit_diagnostics().unwrap().phase, crate::pursuit_director::Phase::Chase);
            assert!((0.1..1.).contains(&driver.hud_frame().pursuit.unwrap().evade));
            for _ in 0..(4. / dt) as usize { driver.pursuit_director_tick(dt); }
            let cooldown = driver.pursuit_diagnostics().unwrap();
            assert_eq!(cooldown.phase, crate::pursuit_director::Phase::Cooldown);
            let hud = driver.hud_frame().pursuit.unwrap();
            assert_eq!(hud.phase, PursuitPhase::Cooldown);
            assert!((0.0..=cooldown.cooldown_progress).contains(&hud.cooldown));
            let frozen = hud.display_time.unwrap();
            assert!(driver.hud_frame().police_radar.is_none());
            for _ in 0..(6. / dt) as usize { driver.pursuit_director_tick(dt); }
            assert_eq!(driver.pursuit_diagnostics().unwrap().heat_value, cooldown.heat_value);
            let later = driver.hud_frame().pursuit.unwrap();
            assert!(later.elapsed > hud.elapsed);
            assert_eq!(later.display_time, Some(frozen));
            for _ in 0..(12. / dt) as usize { driver.pursuit_director_tick(dt); }
            assert_eq!(driver.ambient_police_status().unwrap().last_outcome, Some(crate::pursuit_director::Phase::Escaped));
            let result = driver.pursuit_career().unwrap();
            assert_eq!(result.summary, Some(crate::pursuit_director::Phase::Escaped));
            assert!(result.total_bounty > 0 && !result.active);
            let hud = driver.hud_frame().pursuit.unwrap();
            assert_eq!(hud.phase, PursuitPhase::Escaped);
            assert_eq!(hud.elapsed, result.elapsed);
            assert_eq!(hud.display_time, Some(frozen));
            assert_eq!(hud.total_bounty, result.total_bounty);
            assert_eq!(hud.reward, result.reward);
            assert!(hud.reward > 0);
            assert_eq!(driver.ambient_police_status().unwrap().phase, Phase::Waiting);
            driver.police_population_tick();
            assert_eq!(driver.ambient_police_status().unwrap().spawned, 1);
        }
        driver.vehicle.diagnostic_place_native(start.0, start.1)?;
        driver.reset();
        if reason == Reason::WitnessedSpeeding {
            assert_eq!(driver.hud_frame().heat, Some(7.));
            // The contact fixture is an independent drive with a fresh car.
            let scenario = driver.police_scenario.as_mut().unwrap();
            scenario.dispatch.as_mut().unwrap().career = Default::default();
            scenario.director.as_mut().unwrap().policy.restore_heat(1.);
        }
        assert_eq!(driver.ambient_police_status().unwrap().phase, Phase::Waiting);
        assert!(driver.police_debug().next().is_none());
    }
    // A third strike must show both the final result and the release option,
    // then retain the release UI when the result timer expires.
    let career = &mut driver.police_scenario.as_mut().unwrap().dispatch.as_mut().unwrap().career;
    for _ in 0..3 {
        career.begin(Reason::PoliceContact);
        career.observe(1., 3., 1000, 0., true);
        career.finish(crate::pursuit_director::Phase::Busted);
    }
    let busted = driver.hud_frame().pursuit.unwrap();
    assert_eq!(busted.phase, PursuitPhase::Busted);
    assert_eq!((busted.heat, busted.strikes, busted.release_in), (3, 3, 30));
    assert!(busted.cash >= busted.release_fee && busted.fine > 0);
    let career = &mut driver.police_scenario.as_mut().unwrap().dispatch.as_mut().unwrap().career;
    career.tick(13.);
    let hold = driver.hud_frame().pursuit.unwrap();
    assert_eq!(hold.phase, PursuitPhase::Impounded);
    assert_eq!(hold.release_in, 17);
    driver.step(DrivingInput { shift_delta: 1, ..Default::default() }, dt);
    assert!(driver.hud_frame().pursuit.is_none());
    Ok(())
}

#[cfg(test)]
#[test]
#[ignore = "requires installed NFS_MW_ROOT assets"]
fn installed_tactical_contact_enters_cooldown() -> Result<(), Box<dyn Error>> {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let mut document = rockport_document::Document::default();
    document.project.world_profile = rockport_document::SceneKind::PursuitTestingGrounds
        .profile()
        .into();
    let catalog = rockport_assets::catalog::Catalog {
        entries: Vec::new(),
    };

    for (tactic, model, lateral) in [
        (Tactic::Ram, "COPSUV", 0.),
        (Tactic::Pit, "COPMIDSIZE", 2.5),
    ] {
        document.project.extra.insert(
            crate::police_driving::FIELD.into(),
            serde_json::json!({
                "lane": 10067, "speed_kmh": 34., "units": [model], "tactic": tactic,
            }),
        );
        let mut play = crate::project::prepare(&root, &document, &catalog)?;
        let drive = &mut play.driver;
        let target = drive.vehicle.state;
        let unit = &mut drive.police_scenario.as_mut().unwrap().cars[0].vehicle;
        let heading = nfsmw_vehicle::forward(target.yaw);
        let mut start = target.position - heading * 6. + heading.cross(Vec3::Y) * lateral;
        start.y = drive
            .world
            .ground_height(start, 1., 1.)
            .ok_or("contact fixture has no road surface")?;
        let mut body = unit.diagnostic_native_body().unwrap();
        body.position = (start + Vec3::from(body.position) - unit.state.position).to_array();
        unit.publish_vehicle_contact(body);
        unit.scenario_initial_speed(11.5)?;
        drive.presentation_started();
        let dt = nfsmw_vehicle::FIXED_DT;
        let mut closed = false;
        let mut recovered = false;
        let mut nearest = f32::INFINITY;
        for _ in 0..440 {
            let throttle = ((9.4 - drive.vehicle.state.speed) * 0.3 + 0.25).clamp(0., 0.6);
            drive.step(
                DrivingInput {
                    throttle,
                    ..Default::default()
                },
                dt,
            );
            let car = drive.police_debug().next().unwrap();
            closed |= car.mode == "Closing for contact";
            nearest = nearest.min(car.position.distance(drive.vehicle.state.position));
            if closed && car.assignment.role == Role::Recover && car.assignment.cooldown > 0. {
                recovered = car.assignment.contact_time < police_coordination::CONTACT_WINDOW;
                break;
            }
        }
        eprintln!("{tactic:?}: closing={closed}, recovery={recovered}, closest {nearest:.2} m");
        assert!(
            closed && recovered,
            "{tactic:?} failed to close and enter recovery"
        );
    }
    Ok(())
}
