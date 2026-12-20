//! Integrate the race field into the existing Drive broad phase and solvers.
use super::*;
use crate::npc_motion::TrafficBody;
use nfsmw_vehicle::native_rigidbody::NativeRigidBody;

impl Drive {
    /// Radius events use the civilian pool, contact solver and stream. Admission
    /// at the trigger centre and the km/h interpretation are host decisions.
    pub(super) fn scripted_traffic(&mut self, population: &mut Population) {
        let xyz = |[x, y, z]: [f32; 3]| Vec3::new(x, z, -y);
        let Some(mut race) = self.race.take() else {
            return;
        };
        for (trigger, spawned) in race.course.src.traffic_spawns.iter().zip(&mut race.spawned) {
            if *spawned || population.stats.active >= population.stats.capacity {
                continue;
            }
            let p = xyz(trigger.position);
            let distance = self.vehicle.state.position.distance(p);
            if distance > trigger.radius
                || distance < 15.
                || self
                    .traffic
                    .iter()
                    .any(|c| c.state.position.distance(p) < 10.)
                || race
                    .cars
                    .iter()
                    .any(|c| c.vehicle.state.position.distance(p) < 15.)
            {
                continue;
            }
            let Some(model) = population
                .models
                .iter()
                .position(|m| m.definition.name == trigger.model)
            else {
                continue;
            };
            let Some(slot) = population.slots.iter().enumerate().find_map(|(i, s)| {
                (s.model == model && self.traffic.iter().all(|c| c.slot != Some(i))).then_some(i)
            }) else {
                continue;
            };
            let target = xyz(trigger.target);
            let (sin, cos) = trigger.heading_deg.to_radians().sin_cos();
            let dir = Vec3::new(cos, 0., -sin);
            let Some(start) = population.network.recover_lane_center(p, 30., dir) else {
                continue;
            };
            let Some(ground) = self.world.ground_height(start.position, 2., 4.) else {
                continue;
            };
            let goal = population.network.recover_lane_center(
                target,
                30.,
                (target - p).normalize_or_zero(),
            );
            let authored = goal
                .and_then(|g| {
                    population
                        .network
                        .route(start.lane, g.lane, |_, _, d| Some(d))
                })
                .filter(|r| r.cost < target.distance(p) as f64 + 300.)
                .and_then(|r| crate::npc_motion::RouteFollower::new(&population.network, &r));
            let Some(mut route) = authored.or_else(|| population.route(start.lane)) else {
                continue;
            };
            if route.length() < start.distance_along_m as f32 + 60. {
                population.extend(&mut route, false);
            }
            let Some((pos, yaw)) = route.spawn_at(start.distance_along_m as f32) else {
                continue;
            };
            if self
                .traffic
                .iter()
                .any(|c| c.state.position.distance(pos) < 9.)
            {
                continue;
            }
            self.admit_traffic(
                population,
                slot,
                route,
                pos.with_y(ground),
                yaw,
                trigger.initial_speed / 3.6,
            );
            population.model_stats[model].spawned += 1;
            population.model_stats[model].active += 1;
            *spawned = true;
        }
        population.stats.target = population.stats.active;
        self.race = Some(race);
    }
    pub fn race_status(&self) -> Option<crate::racing::Status> {
        Some(self.race.as_ref()?.status(&self.vehicle, self.last_input))
    }

    pub(super) fn step_rivals(&mut self, dt: f32) {
        let Some(race) = self.race.as_mut() else {
            return;
        };
        let traffic = self.traffic.iter().map(|c| TrafficBody {
            state: c.state,
            half_width: c.driver.half_width,
            half_length: c.driver.half_length,
            lane: Some(c.driver.route.lane()),
            blocked: c.blocked(),
        });
        let trailers = self.traffic.iter().filter_map(|c| {
            c.driver
                .trailer
                .as_ref()
                .map(|rig| rig.obstacle(&c.driver, c.state, c.blocked()))
        });
        let police = self
            .police_scenario
            .iter()
            .flat_map(|s| s.cars.iter())
            .map(|c| {
                let [w, _, l] = c.patrol.status.unit.dimensions;
                TrafficBody {
                    state: c.vehicle.state,
                    half_width: w * 0.5,
                    half_length: l * 0.5,
                    lane: None,
                    blocked: false,
                }
            });
        race.step(
            &self.vehicle,
            traffic.chain(trailers).chain(police),
            &self.world,
            dt,
        );
    }
    pub(super) fn resolve_rival_contacts(&mut self, player_before: &NativeRigidBody, dt: f32) {
        let Some(race) = self.race.as_mut() else {
            return;
        };
        let mut props = (!self.props.bodies.is_empty()).then(|| {
            nfsmw_vehicle::dynamic_props::SteppedProps::new(
                &mut self.props.bodies,
                &mut self.props.traffic_contact_radii,
            )
        });
        for i in 0..race.cars.len() {
            let (left, tail) = race.cars.split_at_mut(i + 1);
            let car = &mut left[i];
            let Some(before) = &car.previous else {
                continue;
            };
            let vehicle = &mut car.vehicle;
            if let Some(props) = props.as_mut() {
                if let Some(mut body) = vehicle.diagnostic_native_body() {
                    let hit = props.contact(
                        &mut body,
                        before,
                        vehicle.vehicle_contact_shapes(),
                        &self.world,
                        dt,
                    );
                    if !hit.impacts.is_empty() {
                        vehicle.publish_vehicle_contact(body);
                    }
                }
            }
            resolve_physical_pair(vehicle, before, &mut self.vehicle, player_before);
            for other in tail {
                if let Some(start) = &other.previous {
                    resolve_physical_pair(vehicle, before, &mut other.vehicle, start);
                }
            }
            if let Some(scenario) = &mut self.police_scenario {
                for police in &mut scenario.cars {
                    if let Some(start) = &police.previous {
                        resolve_physical_pair(vehicle, before, &mut police.vehicle, start);
                    }
                }
            }
            for traffic in &mut self.traffic {
                traffic.contact_vehicle(vehicle, before);
            }
        }
    }
}

impl TrafficCar {
    pub(super) fn contact_vehicle(
        &mut self,
        vehicle: &mut Vehicle,
        before: &NativeRigidBody,
    ) -> bool {
        use nfsmw_vehicle::dynamic_props::vehicle_contact::{collide_with_point, Motion};
        if self.state.position.distance_squared(vehicle.state.position) > 24. * 24. {
            return false;
        }
        let Some(mut body) = vehicle.diagnostic_native_body() else {
            return false;
        };
        let start = self.driver.rigid_body(self.previous);
        let mut other = self.driver.rigid_body(self.state);
        let Some((impulse, point)) = collide_with_point(
            Motion {
                previous: before,
                body: &mut body,
                response: vehicle.vehicle_contact_response(),
                shapes: vehicle.vehicle_contact_shapes(),
            },
            Motion {
                previous: &start,
                body: &mut other,
                response: Default::default(),
                shapes: &self.driver.collision_shapes,
            },
            0.1,
            0.5,
        ) else {
            return false;
        };
        vehicle.publish_vehicle_contact(body);
        self.struck(&other, impulse, point, true);
        true
    }
}
