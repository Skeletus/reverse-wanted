use super::{
    director::{Director, Outcome, Sample},
    driver, Course, Mode, Participant, Settings, Status,
};
use crate::{
    drive::{car_transforms, CarPart},
    npc_motion::TrafficBody,
    pursuit_grounds::Unit,
};
use glam::Vec3;
use nfsmw_render::{
    hud::{MapCar, MapState, RaceHud, RaceRow},
    DrivingInput, MeshTransform, Scene,
};
use nfsmw_vehicle::{
    forward, native_rigidbody::NativeRigidBody, right, CollisionWorld, Input, Vehicle,
};
use std::{ops::Range, path::Path};

pub(crate) struct Rival {
    pub vehicle: Vehicle,
    pub(crate) removed: bool,
    pub previous: Option<NativeRigidBody>,
    unit: Unit,
    parts: Vec<CarPart>,
    controller: driver::Driver,
}
impl Rival {
    pub(crate) fn engine_load(&self) -> (f32, f32) {
        (
            self.vehicle.state.engine_rpm / self.unit.rpm_limit().max(1.),
            self.controller.last_input.throttle,
        )
    }
    fn body(&self) -> TrafficBody {
        let [w, _, l] = self.unit.dimensions;
        TrafficBody {
            state: self.vehicle.state,
            half_length: l * 0.5,
            half_width: w * 0.5,
            lane: None,
            blocked: self.vehicle.telemetry.collided,
        }
    }
}
#[derive(Default)]
struct Drag {
    lane: f32,
    held: bool,
    heat: f32,
    rpm: f32,
}
pub(crate) struct Race {
    pub course: Course,
    settings: Settings,
    pub cars: Vec<Rival>,
    pub spawned: Vec<bool>,
    pub(super) director: Director,
    obstacles: Vec<TrafficBody>,
    drag: Drag,
    limiter: f32,
}
fn configure(src: &Course, i: usize) -> driver::Driver {
    let mut driver = driver::Driver::new(i);
    driver.boss = src.src.boss;
    driver.configure(
        src.src
            .skills
            .get(i)
            .copied()
            .unwrap_or(src.src.difficulty_level),
        src.src.catch_up,
    );
    driver
}
impl Race {
    #[cfg(test)]
    pub(crate) fn set_test_difficulty(&mut self, difficulty: super::Difficulty) {
        self.settings.difficulty = difficulty;
    }

    #[cfg(test)]
    pub(crate) fn test_route_points(&self) -> &[Vec3] {
        &self.course.route.points
    }

    #[cfg(test)]
    pub(crate) fn test_drag_lane(&self) -> f32 {
        self.drag.lane
    }

    #[cfg(test)]
    pub(crate) fn test_traffic(&self) -> &[TrafficBody] {
        // The previous fixed tick contains rivals, player, then the civilian,
        // trailer and police bodies passed by Drive. Ignore the previous race
        // when starting a rematch and omit the pilot's own car.
        if self.director.elapsed == 0. {
            &[]
        } else {
            self.obstacles
                .get(self.cars.iter().filter(|c| !c.removed).count() + 1..)
                .unwrap_or_default()
        }
    }

    pub(crate) fn complete(&self) -> bool {
        self.director.complete
    }
    pub(crate) fn player_finished(&self) -> bool {
        matches!(self.director.players[0].outcome, Outcome::Finished(_))
    }
    pub(crate) fn player_result(&self) -> Option<bool> {
        self.complete().then_some(self.player_finished() && self.director.players[0].rank == 1)
    }
    pub fn load(
        root: &Path,
        course: Course,
        settings: Settings,
        scene: &mut Scene,
        world: &CollisionWorld,
        player: &mut Vehicle,
        player_limit: Option<f32>,
    ) -> Result<Self, String> {
        let bytes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).map_err(|e| e.to_string())?;
        let limiter = match player_limit {
            Some(limit) => limit,
            None => crate::powertrain::read(&bytes).map_err(|e| e.to_string())?.0.rpm_limit,
        };
        if course.event.mode == Mode::Drag || !settings.automatic {
            player.set_native_transmission_mode(
                nfsmw_vehicle::native_manual::TransmissionMode::Manual,
            );
        }
        let mut cars = Vec::new();
        if !settings.rivals.is_empty() {
            let source =
                rockport_assets::vehicles::Source::open(root).map_err(|e| e.to_string())?;
            let index = source.attributes().map_err(|e| e.to_string())?;
            let presets = nfsmw_formats::event_barriers::races::presets(source.global_carrier())
                .map_err(|e| e.to_string())?;
            let mut handling = crate::native_handling::read(root, &bytes, 0)
                .map_err(|e| e.to_string())?
                .0
                .into_config();
            handling.ai_steering = true;
            for (i, id) in settings.rivals.iter().enumerate() {
                let preset = course.src.opponent_presets.get(i)
                    .and_then(Option::as_ref)
                    .and_then(|name| presets.get(name))
                    .filter(|preset| preset.model == *id);
                let (unit, model) = if let Some(preset) = preset {
                    let &definition = rockport_assets::vehicles::RACERS.iter()
                        .find(|def| def.name == id).ok_or("Unknown race preset model")?;
                    Unit::equipped(&source, &index, definition, None, Some(preset))
                } else {
                    driver::installed(&source, &index, id)
                }.map_err(|e| format!("Rival {id}: {e}"))?;
                let (grid, yaw) = course.supported_grid(i + 1, world);
                let vehicle = unit
                    .vehicle(world, (grid, yaw), handling.clone())
                    .map_err(|e| format!("Grid slot {} ({id}): {e}", i + 2))?;
                let parts = crate::drive::install_car_model(scene, model);
                cars.push(Rival {
                    vehicle,
                    removed: false,
                    unit,
                    parts,
                    previous: None,
                    controller: configure(&course, i),
                });
            }
        }
        let director = Director::new(
            &course,
            std::iter::once(player.state.position)
                .chain(cars.iter().map(|c| c.vehicle.state.position)),
        );
        let spawned = vec![false; course.src.traffic_spawns.len()];
        Ok(Self {
            course,
            settings,
            cars,
            spawned,
            director,
            obstacles: Vec::with_capacity(48),
            limiter,
            drag: Drag::default(),
        })
    }
    pub fn reset(&mut self, player: &Vehicle) {
        self.spawned.fill(false);
        for (i, car) in self.cars.iter_mut().enumerate() {
            car.vehicle.reset();
            car.removed = false;
            car.previous = None;
            car.controller = configure(&self.course, i);
        }
        self.director = Director::new(
            &self.course,
            std::iter::once(player.state.position)
                .chain(self.cars.iter().map(|c| c.vehicle.state.position)),
        );
        self.drag = Drag::default();
    }
    pub fn controls(
        &mut self,
        player: &Vehicle,
        world: &CollisionWorld,
        input: &mut DrivingInput,
        dt: f32,
    ) -> bool {
        if self.director.countdown > 0.
            && self.director.countdown <= dt + 1e-4
            && std::iter::once(player)
                .chain(self.cars.iter().map(|r| &r.vehicle))
                .any(|v| world.ground_height(v.state.position, 1.5, 2.).is_none())
        {
            return false;
        }
        if self.director.hold(dt) {
            return false;
        }
        if !self.director.players[0].active() {
            *input = DrivingInput {
                brake: 1.,
                handbrake: true,
                ..Default::default()
            };
        } else if self.course.event.mode == Mode::Drag {
            // A tap requests a lane, the normal steering and tyre model turns the car.
            let d = self.director.players[0].along;
            let route = &self.course.route;
            let s = player.state;
            let preview = d + (s.speed * 0.55).clamp(9., 40.);
            let width = (route.width(preview) - 1.2).max(0.);
            if self.director.elapsed == 0. {
                self.drag.lane =
                    (s.position - route.sample(d)).dot(route.tangent(d).cross(Vec3::Y));
            }
            let pressed = input.steering.abs() > 0.4;
            if pressed && !self.drag.held {
                self.drag.lane -= input.steering.signum() * 3.3;
            }
            self.drag.held = pressed;
            self.drag.lane = self.drag.lane.clamp(-width, width);
            let target =
                route.sample(preview) + route.tangent(preview).cross(Vec3::Y) * self.drag.lane;
            let aim = (target - s.position).with_y(0.).normalize_or_zero();
            let nose = forward(s.yaw);
            input.steering = (nose.cross(aim).y.atan2(nose.dot(aim)) * 2.25).clamp(-1., 1.);
            self.drag.rpm = s.engine_rpm / self.limiter;
            if input.shift_delta > 0 {
                self.director.notice(
                    if self.drag.rpm > 0.987 {
                        "Late shift"
                    } else if self.drag.rpm > 0.91 {
                        "Perfect shift"
                    } else {
                        "Early shift"
                    },
                    0.,
                );
            }
            let hot = self.drag.rpm >= 0.985 && input.throttle > 0.8 && s.gear > 0;
            self.drag.heat = (self.drag.heat + dt * if hot { 0.42 } else { -0.18 }).clamp(0., 1.);
            if self.drag.heat >= 1. {
                self.director.players[0].outcome = Outcome::Out("Engine blown");
                self.director.players[0].elimination = 1;
            }
        }
        true
    }
    pub fn obstacles(&self) -> impl Iterator<Item = TrafficBody> + '_ {
        self.cars.iter().filter(|c| !c.removed).map(Rival::body)
    }
    pub fn step(
        &mut self,
        player: &Vehicle,
        others: impl Iterator<Item = TrafficBody>,
        world: &CollisionWorld,
        dt: f32,
    ) {
        // Clear a retired entrant between laps. Keep the original car in the
        // solver until it is well away from the player and any live contact.
        // Preserve its final state and result through the rest of the race.
        let racers = &self.director.players;
        for i in 0..self.cars.len() {
            if self.cars[i].removed || racers[i + 1].active() {
                continue;
            }
            let p = self.cars[i].vehicle.state.position;
            if p.distance_squared(player.state.position) > 160. * 160.
                && self.cars.iter().zip(&racers[1..]).all(|(other, r)| {
                    !r.active() || p.distance_squared(other.vehicle.state.position) > 25. * 25.
                })
            {
                self.cars[i].removed = true;
                self.cars[i].previous = None;
            }
        }
        self.obstacles.clear();
        self.obstacles
            .extend(self.cars.iter().filter(|c| !c.removed).map(Rival::body));
        self.obstacles.push(TrafficBody {
            state: player.state,
            half_length: 2.4,
            half_width: 1.,
            lane: None,
            blocked: player.telemetry.collided,
        });
        self.obstacles.extend(others);
        let last = self.obstacles.len() - 1;
        for (slot, (i, car)) in self
            .cars
            .iter_mut()
            .enumerate()
            .filter(|(_, c)| !c.removed)
            .enumerate()
        {
            let r = &self.director.players[i + 1];
            car.previous = car.vehicle.diagnostic_native_body();
            let controls = if r.active() {
                self.obstacles.swap(slot, last);
                car.controller.progress = (r.total
                    / (self.course.route.length() * self.director.laps as f32))
                    .clamp(0., 1.);
                let input = car.controller.step(
                    &car.vehicle,
                    &car.unit,
                    &self.course.route,
                    r.along,
                    self.director.players[0].total - r.total,
                    self.settings.difficulty,
                    self.course.event.mode,
                    &self.obstacles[..last],
                    world,
                    dt,
                );
                self.obstacles.swap(slot, last);
                input
            } else {
                Input {
                    brake: 1.,
                    handbrake: true,
                    ..Default::default()
                }
            };
            car.controller.last_input = controls;
            car.vehicle.step(controls, dt, world);
        }
    }
    pub fn score(&mut self, player: &Vehicle, dt: f32, retired: Option<&'static str>) {
        if let Some(reason) = retired.filter(|_| self.director.players[0].active()) {
            let p = &mut self.director.players[0];
            p.outcome = Outcome::Out(reason);
            p.elimination = 1;
        }
        let sample = |car: &Vehicle| Sample {
            position: car.state.position,
            speed: car.state.velocity.length(),
            impact: car.telemetry.collided,
        };
        self.director.advance(
            &self.course,
            dt,
            std::iter::once(sample(player)).chain(self.cars.iter().map(|r| sample(&r.vehicle))),
        );
    }
    pub fn frame(
        &self,
        transforms: &mut Vec<MeshTransform>,
        brakes: &mut Vec<(Range<usize>, f32)>,
    ) {
        for car in &self.cars {
            if car.removed {
                // Reuse the reserve-patrol rendering convention. This affects
                // only the allocated draw slots, never the vehicle pose.
                transforms.extend(car.parts.iter().map(|part| MeshTransform {
                    mesh_index: part.index,
                    matrix: glam::Mat4::from_translation(Vec3::Y * -3000.).to_cols_array_2d(),
                }));
                continue;
            }
            let start = transforms.len();
            let vehicle = &car.vehicle;
            transforms.extend(car_transforms(
                &vehicle.state,
                vehicle.suspension_displacements(),
                &car.parts,
                None,
                vehicle.render_body_translation(0.),
            ));
            if car.controller.last_input.brake > 0. {
                brakes.push((start..transforms.len(), car.controller.last_input.brake));
            }
        }
    }
    pub fn status(&self, player: &Vehicle, input: DrivingInput) -> Status {
        let d = &self.director;
        let participants = d
            .players
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let rival = i.checked_sub(1).map(|n| &self.cars[n]);
                let vehicle = rival.map_or(player, |c| &c.vehicle);
                let controls = rival.map_or(
                    Input {
                        steer: input.steering,
                        throttle: input.throttle,
                        brake: input.brake,
                        handbrake: input.handbrake,
                        nitrous: input.nitrous,
                    },
                    |c| c.controller.last_input,
                );
                let action = match r.outcome {
                    Outcome::Finished(t) => format!("Finished {t:.2} s"),
                    Outcome::Out(reason) => reason.to_owned(),
                    Outcome::Running => rival.map_or_else(
                        || d.phase().to_owned(),
                        |c| format!("{} / {}", c.controller.personality, c.controller.mode),
                    ),
                };
                Participant {
                    name: rival.map_or("Player", |c| c.unit.name).into(),
                    position: vehicle.state.position,
                    rank: r.rank,
                    lap: r.lap,
                    checkpoint: r.next,
                    distance: r.total,
                    speed_kmh: vehicle.state.speed * 3.6,
                    target_kmh: rival.map_or(0., |c| c.controller.target_speed * 3.6),
                    steer: controls.steer,
                    throttle: controls.throttle,
                    brake: controls.brake,
                    action,
                    target: rival.map_or_else(
                        || self.course.route.sample(r.along + 30.),
                        |c| c.controller.aim,
                    ),
                }
            })
            .collect();
        Status {
            phase: d.phase().into(),
            elapsed: d.elapsed,
            participants,
        }
    }
    pub(crate) fn preload_point(&self, distance: f32) -> Option<Vec3> {
        let p = &self.director.players[0];
        let route = &self.course.route;
        let at = p.along + distance;
        (at <= route.length() || p.lap < self.director.laps).then(|| route.sample(at))
    }
    pub fn hud(&self, player: &Vehicle, map: &mut MapState) -> RaceHud {
        let route = &self.course.route;
        let d = &self.director;
        let p = &d.players[0];
        let s = player.state;
        let mut rows = [RaceRow::default(); 4];
        for (i, (row, r)) in rows.iter_mut().zip(&d.players).enumerate() {
            row.rank = r.rank;
            row.player = i == 0;
            row.score = r.score;
            if let Outcome::Finished(t) = r.outcome {
                row.finish = Some(t);
            }
            if let Outcome::Out(reason) = r.outcome {
                row.retired = Some(reason);
            }
            if i != 0 {
                let c = &self.cars[i - 1];
                row.car = c.unit.name;
                if c.removed {
                    continue;
                }
                let v = c.vehicle.state;
                map.rivals[i - 1] = Some(MapCar {
                    xz: [v.position.x, v.position.z],
                    yaw: v.yaw,
                    lights: false,
                });
            }
        }
        for (i, pt) in map.course.iter_mut().enumerate() {
            let metres = p.along + 10. * (i + 1) as f32;
            if metres > route.length() && p.lap == d.laps {
                break;
            }
            let v = route.sample(metres);
            *pt = Some([v.x, v.z]);
        }
        let idx = p.next.min(self.course.gates.len() - 1);
        let gate = self.course.gates[idx];
        let ahead = (p.along + 25. + s.speed.max(0.) * 0.65).min(gate.distance);
        let aim = if ahead == gate.distance {
            gate.point
        } else {
            route.sample(ahead)
        };
        let toward = aim - s.position;
        let debug = self
            .cars
            .first()
            .filter(|_| self.settings.debug)
            .map(|c| (c.controller.mode, c.controller.target_speed * 3.6));
        RaceHud {
            mode: self.course.event.mode.label(),
            lap: p.lap,
            laps: d.laps,
            elapsed: d.elapsed,
            remaining: (self.course.event.mode == Mode::Tollbooth)
                .then_some((d.time_limit - d.elapsed).max(0.)),
            countdown: d.countdown,
            progress: ((p.total - self.course.grid_distance)
                / (route.length() * d.laps as f32 - self.course.grid_distance).max(1.))
            .clamp(0., 1.),
            next: idx + 1,
            gates: self.course.gates.len(),
            metres: (gate.distance - p.along).max(s.position.distance(gate.point)),
            bearing: toward.dot(right(s.yaw)).atan2(toward.dot(forward(s.yaw))),
            wrong_way: s.velocity.dot(route.tangent(p.along)) < -3.,
            results: d.complete,
            phase: d.phase(),
            notice: if !p.active() {
                d.phase()
            } else if d.elapsed < d.notice_until {
                d.notice
            } else {
                ""
            },
            value: d.last_value,
            rows,
            count: d.players.len(),
            cameras: self.course.cameras.len(),
            passed: p.traps,
            drag: self.course.event.mode == Mode::Drag,
            heat: self.drag.heat,
            rpm_fraction: self.drag.rpm,
            best_lap: p.best_lap,
            debug,
        }
    }
}

#[test]
#[ignore = "requires streaming original assets"]
fn installed_speedtrap_finish_in_pursuit() -> Result<(), String> {
    use crate::career::{Activity, Book, Profile};
    use nfsmw_render::Driver;

    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let b = Book::load(&root)?;
    let id = b.data.ranks.iter().flat_map(|r| &r.races)
        .find(|id| b.races[*id].mode == Mode::Speedtrap && b.races[*id].police)
        .ok_or("No speedtrap with patrols")?;
    let mut trial = Profile::new(&b, "Testing".into(), 1)
        .launch(&b, Activity::Quick(id.clone()))?;
    let mut drive = crate::project::prepare(
        &root,
        &trial.document(&b, true)?,
        &rockport_assets::catalog::Catalog { entries: vec![] },
    )?.driver;
    drive.attach_career(&trial)?;
    // Inject just the line crossing. Exercise ordinary fixed steps, player
    // controls, rival updates, score ordering and the M11 observer below.
    let race = drive.race.as_mut().unwrap();
    race.director.countdown = 0.;
    race.director.players[0].outcome = Outcome::Finished(0.);
    race.director.players[0].score = 200.;
    assert!(!race.complete());
    assert!(!drive.in_post_race_chase());
    drive.diagnostic_breaker_approach()?;
    assert!(drive.in_post_race_chase());
    let input = DrivingInput { throttle: 1., ..Default::default() };
    drive.step(input, nfsmw_vehicle::FIXED_DT);
    trial.tick(&mut drive);
    let s = drive.race_status().unwrap();
    assert_eq!(s.phase, "Awaiting scores");
    assert!(s.elapsed > 0.);
    assert_eq!((s.participants[0].throttle, s.participants[0].brake), (1., 0.));
    assert!(trial.report.is_none());
    let race = drive.race.as_mut().unwrap();
    assert!(!race.obstacles.is_empty(), "rival step did not run");
    for rival in &mut race.director.players[1..] {
        rival.outcome = Outcome::Finished(1.);
    }
    drive.step(input, nfsmw_vehicle::FIXED_DT);
    trial.tick(&mut drive);
    assert_eq!(drive.race.as_ref().unwrap().player_result(), Some(true));
    assert!(drive.hud_frame().race.is_none());
    assert!(trial.status.active && trial.report.is_none());
    Ok(())
}
