//! Authored fleet for the isolated manual test scene.
use crate::audio_output::{MasterGain, Output, Render};
use glam::{Mat4, Quat, Vec3};
use nfsmw_render::{Mesh, Scene, Texture, Vertex};
use nfsmw_vehicle::{
    native_playable::NativeHandlingConfig, native_powertrain::PowertrainDynamicsConfig,
    static_collision::Primitive, Config, PowertrainConfig, Triangle, Vehicle,
};
use std::sync::{
    atomic::{AtomicU32, Ordering::Relaxed},
    Arc,
};

pub const FIELD: &str = "pursuit_vehicle";
pub const START: Vec3 = Vec3::new(0., 0., 650.);
const BARRIER: Vec3 = Vec3::new(0., 0.85, 612.);
const BARRIER_HALF: Vec3 = Vec3::new(10., 0.85, 0.55);

#[derive(Clone, Copy, Debug)]
struct InstalledChassis {
    // Installed CTS and ELISE have nine participating child volumes.
    shapes: [Option<Primitive>; 9],
    probes: [Vec3; 16],
    roof_points: [Option<Vec3>; 9],
    inertia: [f32; 3],
    initial_com: [f32; 3],
    wheel_positions: [[f32; 3]; 4],
    radius: [f32; 4],
    travel: [f32; 2],
    ride: [f32; 2],
    com_height: f32,
    front_bias: f32,
    aero: [f32; 3],
    tires: [nfsmw_vehicle::native_tire::TireParams; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub id: &'static str,
    pub name: &'static str,
    pub role: &'static str,
    pub mass_kg: f32,
    /// Width, body height (without roof equipment), and length in meters.
    pub dimensions: [f32; 3],
    pub wheelbase: f32,
    pub track: f32,
    pub radius: f32,
    pub com_height: f32,
    torque: [f32; 9],
    gears: [f32; 8],
    installed_gears: Option<(f32, f32)>,
    gear_efficiencies: [f32; 10],
    shift_scale: f32,
    final_drive: f32,
    idle: f32,
    limiter: f32,
    front_drive: f32,
    spring: [f32; 2],
    installed_suspension: Option<rockport_assets::vehicles::SuspensionRates>,
    installed_chassis: Option<InstalledChassis>,
    race_engine: Option<rockport_assets::vehicles::StockEngine>,
    performance: Option<nfsmw_vehicle::performance::Performance>,
    brake: [f32; 2],
    grip: f32,
    pub(crate) pursuit_ceiling: f32,
    pub(crate) pursuit_velocity_mix: f32,
    pub(crate) cornering: Option<[f32; 2]>,
    steer: f32,
    installed_steering: Option<f32>,
    pub(crate) acceleration: Option<rockport_assets::vehicles::PursuitAcceleration>,
    pub(crate) sound_node: Option<u32>,
    pub(crate) custom_hud: u8,
    pub(crate) speed_gains: [f32; 2],
    drag: f32,
    cabin: [f32; 3],
    paint: [u8; 4],
    stripe: Option<[u8; 4]>,
    siren_hz: [f32; 2],
    siren_period: f32,
    flash_period: f32,
    damage_speed: f32,
    cylinders: f32,
}

pub const FLEET: [Unit; 3] = [
    Unit {
        id: "alder",
        name: "Alder Patrol",
        role: "Marked patrol sedan",
        mass_kg: 1640.,
        dimensions: [1.86, 1.47, 4.82],
        wheelbase: 2.82,
        track: 1.64,
        radius: 0.34,
        com_height: 0.52,
        torque: [132., 166., 199., 220., 235., 228., 213., 187., 159.],
        gears: [3.57, 2.15, 1.46, 1.00, 0.77, 0., 0., 0.],
        installed_gears: None,
        gear_efficiencies: [0.89; 10],
        shift_scale: 0.86,
        final_drive: 3.54,
        idle: 750.,
        limiter: 6200.,
        front_drive: 0.,
        spring: [32500., 30000.],
        installed_suspension: None,
        installed_chassis: None,
        race_engine: None,
        performance: None,
        brake: [1620., 1110.],
        grip: 1.04,
        pursuit_ceiling: 200. / 3.6,
        pursuit_velocity_mix: 0.,
        cornering: None,
        steer: 1.,
        installed_steering: None,
        acceleration: None,
        sound_node: None,
        custom_hud: 0,
        speed_gains: [1.; 2],
        drag: 0.42,
        cabin: [0.8, 0.50, 0.05],
        paint: [31, 62, 88, 255],
        stripe: Some([236, 211, 138, 255]),
        siren_hz: [610., 1220.],
        siren_period: 2.1,
        flash_period: 0.72,
        damage_speed: 10.,
        cylinders: 6.,
    },
    Unit {
        id: "kestrel",
        name: "Kestrel Interceptor",
        role: "Unmarked interceptor coupe",
        mass_kg: 1515.,
        dimensions: [1.92, 1.29, 4.42],
        wheelbase: 2.61,
        track: 1.68,
        radius: 0.33,
        com_height: 0.45,
        torque: [170., 211., 253., 290., 322., 337., 328., 301., 266.],
        gears: [3.28, 2.19, 1.60, 1.24, 0.97, 0., 0., 0.],
        installed_gears: None,
        gear_efficiencies: [0.89; 10],
        shift_scale: 0.86,
        final_drive: 3.67,
        idle: 850.,
        limiter: 7400.,
        front_drive: 0.34,
        spring: [42000., 39000.],
        installed_suspension: None,
        installed_chassis: None,
        race_engine: None,
        performance: None,
        brake: [2090., 1440.],
        grip: 1.17,
        pursuit_ceiling: 200. / 3.6,
        pursuit_velocity_mix: 0.,
        cornering: None,
        steer: 1.13,
        installed_steering: None,
        acceleration: None,
        sound_node: None,
        custom_hud: 0,
        speed_gains: [1.; 2],
        drag: 0.37,
        cabin: [0.76, 0.38, 0.31],
        paint: [61, 70, 70, 255],
        stripe: None,
        siren_hz: [810., 1510.],
        siren_period: 0.72,
        flash_period: 0.46,
        damage_speed: 9.,
        cylinders: 8.,
    },
    Unit {
        id: "granite",
        name: "Granite Heavy",
        role: "Marked heavy utility vehicle",
        mass_kg: 2870.,
        dimensions: [2.08, 1.94, 5.24],
        wheelbase: 3.07,
        track: 1.81,
        radius: 0.41,
        com_height: 0.76,
        torque: [260., 335., 400., 436., 429., 405., 370., 323., 275.],
        gears: [4.10, 2.46, 1.61, 1.13, 0.82, 0., 0., 0.],
        installed_gears: None,
        gear_efficiencies: [0.89; 10],
        shift_scale: 0.86,
        final_drive: 3.92,
        idle: 650.,
        limiter: 5200.,
        front_drive: 0.48,
        spring: [50600., 54500.],
        installed_suspension: None,
        installed_chassis: None,
        race_engine: None,
        performance: None,
        brake: [2790., 2180.],
        grip: 0.92,
        pursuit_ceiling: 200. / 3.6,
        pursuit_velocity_mix: 0.,
        cornering: None,
        steer: 0.83,
        installed_steering: None,
        acceleration: None,
        sound_node: None,
        custom_hud: 0,
        speed_gains: [1.; 2],
        drag: 0.74,
        cabin: [0.88, 0.76, 0.20],
        paint: [41, 74, 62, 255],
        stripe: Some([220, 230, 205, 255]),
        siren_hz: [455., 890.],
        siren_period: 3.1,
        flash_period: 0.94,
        damage_speed: 13.,
        cylinders: 8.,
    },
];

impl Unit {
    pub(crate) fn installed(
        source: &rockport_assets::vehicles::Source,
        index: &rockport_assets::attribute_layout::AttributeIndex<'_>,
        definition: rockport_assets::vehicles::Definition,
    ) -> Result<(Self, rockport_assets::vehicles::VehicleModel), Box<dyn std::error::Error>> {
        Self::equipped(source, index, definition, None, None)
    }

    pub(crate) fn equipped(
        source: &rockport_assets::vehicles::Source,
        index: &rockport_assets::attribute_layout::AttributeIndex<'_>,
        definition: rockport_assets::vehicles::Definition,
        selection: Option<&crate::garage::Selection>,
        preset: Option<&nfsmw_formats::event_barriers::races::Preset>,
    ) -> Result<(Self, rockport_assets::vehicles::VehicleModel), Box<dyn std::error::Error>> {
        use rockport_assets::vehicles;
        let mut profile = vehicles::profile(index, definition)?;
        if let Some(car) = selection {
            rockport_assets::garage::tune(index, definition, &mut profile, &car.upgrades)?;
            rockport_assets::garage::apply_junkman(index, definition, &mut profile, &car.junkman)?;
        }
        let mut model = source.equipped_model(definition, &profile, preset)?;
        let dynamics = profile.drivetrain()?.ok_or("No installed drivetrain")?;
        let axles = profile.axle_tuning().ok_or("No installed axle tuning")?;
        let (bounds, first, count, end) = crate::native_body_profile::collision_model(
            source.global_carrier(),
            profile.collision_key,
        )?;
        let [w, h, l] = nfsmw_vehicle::native_rigidbody::native_model_half_extents(bounds);
        let global = source.global_carrier();
        let primitives = crate::native_body_profile::world_primitives(global, first, count, Vec3::ZERO)?;
        let mut shapes = [None; 9];
        if primitives.len() > shapes.len() {
            return Err("Unsupported installed vehicle collision shape count".into());
        }
        for (slot, primitive) in shapes.iter_mut().zip(primitives) {
            *slot = Some(primitive);
        }
        let probes = crate::native_body_profile::ground_probes(&global[first..end], count)?
            .try_into()
            .map_err(|_| "Unsupported installed vehicle ground probe count")?;
        let wheel_positions = nfsmw_vehicle::native_suspension::original_wheel_anchors(
            axles.track_m[0], axles.track_m[1], axles.tire_width_mm, axles.front_z, axles.wheelbase_m, h,
        );
        let reference_height = h + axles.ride_offset_m[0].max(axles.ride_offset_m[1]);
        // Fill gaps in the coarse strip-contact point list with upper-body
        // support from the rendered shell. Leave tire and equipment meshes out.
        let kit_prefix = format!("{}_KIT", definition.model_name);
        let roof = model.scene.meshes.iter()
            .filter(|mesh| mesh.name.contains("_DAMAGE0_BODY_A::")
                || (!definition.name.starts_with("COP")
                    && mesh.name.starts_with(&kit_prefix)
                    && mesh.name.contains("_BODY_A::")))
            .flat_map(|mesh| mesh.vertices.iter())
            .map(|vertex| Vec3::new(-vertex.position[0], vertex.position[1] - reference_height, -vertex.position[2]))
            .filter(|point| point.y >= 0.);
        let roof_points = std::array::from_fn(|index| {
            let direction = Vec3::new((index / 3) as f32 - 1., 1., (index % 3) as f32 - 1.);
            roof.clone().max_by(|a, b| a.dot(direction).total_cmp(&b.dot(direction)))
        });
        let mut unit = if definition.name.starts_with("COPSUV") {
            FLEET[2]
        } else if definition.name.starts_with("COPSPORT") {
            FLEET[1]
        } else {
            FLEET[0]
        };
        unit.id = definition.name;
        unit.name = definition.name;
        unit.role = if definition.name.starts_with("COP") {
            "Installed police vehicle"
        } else {
            "Challenge vehicle"
        };
        if vehicles::RACERS.iter().any(|car| car.name == definition.name) {
            let mut engine = profile.stock_engine(index, definition, &dynamics)?;
            unit.role = "Stock racer";
            if let Some(s) = selection {
                if !s.upgrades.is_empty() || !s.junkman.is_empty() {
                    unit.role = "Upgraded racer";
                }
                let t = s.tuning;
                if !t.fits_parts(&s.upgrades, &s.junkman, &s.visuals, engine.induction.kind() != 0) {
                    return Err("Invalid tuning settings".into());
                }
                let value = |n: i8| f32::from(n) / 5.;
                engine.induction = engine.induction.tuned(value(t.turbo));
                unit.performance = Some(nfsmw_vehicle::performance::Performance {
                    steering: value(t.steering),
                    handling: value(t.handling),
                    brakes: value(t.brakes),
                    ride_height: value(t.ride_height),
                    aerodynamics: value(t.aerodynamics),
                    nitrous: rockport_assets::garage::nitrous(&profile)
                        .map(|kit| kit.tuned(value(t.nitrous))),
                });
            }
            unit.race_engine = Some(engine);
        }
        unit.mass_kg = profile.mass;
        unit.installed_suspension = Some(
            profile.suspension_rates().ok_or("No installed suspension rates")?,
        );
        unit.installed_chassis = Some(InstalledChassis {
            shapes,
            probes,
            roof_points,
            inertia: nfsmw_vehicle::native_rigidbody::native_racer_inertia(profile.mass, [w, h, l], profile.inertia_scale),
            initial_com: profile.local_com(),
            wheel_positions,
            radius: std::array::from_fn(|i| {
                let axle = i / 2;
                nfsmw_vehicle::native_tire_inputs::radius_from_dimensions(
                    axles.tire_aspect_percent[axle], axles.tire_width_mm[axle],
                    axles.rim_diameter_in[axle], 0.0254,
                )
            }),
            travel: axles.travel_m,
            ride: axles.ride_offset_m,
            com_height: axles.com_height_m,
            front_bias: axles.front_bias_percent,
            aero: [axles.drag, axles.downforce, axles.downforce_bias_percent],
            tires: profile.axle_tire_forces().ok_or("No installed tire force tuning")?,
        });
        if let Some((mix, ceiling)) = profile.pursuit_velocity_controls() {
            unit.pursuit_ceiling = ceiling;
            unit.pursuit_velocity_mix = mix;
        }
        unit.dimensions = [2. * w, 2. * h, 2. * l];
        unit.wheelbase = axles.wheelbase_m;
        unit.installed_steering = Some(axles.steering_scale);
        let acceleration = profile.pursuit_acceleration(index, definition, &dynamics)?;
        unit.cornering = profile.pursuit_cornering(acceleration.max_speed);
        unit.acceleration = Some(acceleration);
        unit.speed_gains = profile.pursuit_speed_gains(index)?;
        unit.track = axles.track_m[0];
        unit.radius = profile.wheels[0][3];
        unit.com_height = h + profile.local_com()[1];
        unit.idle = dynamics.idle_rpm;
        unit.limiter = dynamics.limiter_rpm;
        unit.final_drive = dynamics.final_drive;
        unit.front_drive = dynamics.front_drive_share;
        unit.torque = dynamics
            .torque_lb_ft
            .try_into()
            .map_err(|_| "Unsupported installed torque curve")?;
        let forward = dynamics
            .ratios
            .get(2..)
            .ok_or("Missing installed forward gears")?;
        unit.installed_gears = Some((dynamics.ratios[0], dynamics.torque_domain_max_rpm));
        unit.shift_scale = dynamics.shift_scale;
        unit.gear_efficiencies[..dynamics.ratios.len()]
            .copy_from_slice(&dynamics.efficiencies[..dynamics.ratios.len()]);
        if forward.len() > unit.gears.len() || forward.len() < 2 {
            return Err("Unsupported installed forward gear count".into());
        }
        unit.gears = [0.; 8];
        unit.gears[..forward.len()].copy_from_slice(forward);
        // The playable transform publishes the suspension axle-centre origin.
        let midpoint = (wheel_positions[0][2] + wheel_positions[2][2]) * 0.5;
        for mesh in &mut model.scene.meshes {
            for vertex in &mut mesh.vertices {
                vertex.position[2] += midpoint;
            }
        }
        for (_, _, center) in &mut model.wheels {
            center[2] += midpoint;
        }
        Ok((unit, model))
    }

    pub(crate) fn adjust_final_drive(&mut self, setting: crate::career::FinalDrive) {
        self.final_drive *= 1. + f32::from(setting.percent()) * 0.01;
    }

    pub fn rpm_limit(self) -> f32 {
        self.limiter
    }

    pub(crate) fn camera_speed_divisor(&self) -> f32 {
        self.race_engine.map_or(54., |engine| engine.engine_speed_divisor)
    }

    pub(crate) fn player_sound(&self) -> Option<crate::garage::EngineSound> {
        Some(crate::garage::EngineSound {
            node: self.sound_node?, idle: self.idle, limiter: self.limiter,
        })
    }

    pub(crate) fn driving_grip(self) -> f32 {
        self.grip * 0.55
    }

    pub(crate) fn launch_acceleration(self, gear: i32) -> f32 {
        let gear = (gear.max(1) as usize - 1).min(self.gears.len() - 1);
        let torque = self.torque.into_iter().fold(0_f32, f32::max) * 1.355818;
        torque * self.gears[gear] * self.final_drive * 0.89 / (self.radius * self.mass_kg)
    }

    fn wheels(self) -> [Vec3; 4] {
        std::array::from_fn(|i| {
            Vec3::new(
                if i % 2 == 0 {
                    -self.track / 2.
                } else {
                    self.track / 2.
                },
                0.,
                if i < 2 {
                    -self.wheelbase / 2.
                } else {
                    self.wheelbase / 2.
                },
            )
        })
    }

    pub(crate) fn vehicle(
        self,
        world: &nfsmw_vehicle::CollisionWorld,
        spawn: (Vec3, f32),
        handling: NativeHandlingConfig,
    ) -> Result<Vehicle, String> {
        self.build_vehicle(world, spawn, handling, false)
    }

    pub(crate) fn build_vehicle(
        self,
        world: &nfsmw_vehicle::CollisionWorld,
        spawn: (Vec3, f32),
        mut handling: NativeHandlingConfig,
        career_player: bool,
    ) -> Result<Vehicle, String> {
        let offsets = self.wheels();
        let mut vehicle = Vehicle::spawn_with_config(
            world,
            spawn.0,
            spawn.1,
            Config {
                wheel_offsets: offsets,
                wheel_radius: self.radius,
            },
        )?;
        let (reverse_ratio, domain) = self.installed_gears.unwrap_or((3.4, self.limiter));
        let power = PowertrainConfig {
            torque_lb_ft: self.torque,
            rpm_min: self.idle,
            rpm_max: domain,
            rpm_limit: self.limiter,
            forward_gears: self.gears.into_iter().take_while(|r| *r > 0.).collect(),
            reverse_ratio,
            final_drive: self.final_drive,
            mass_kg: self.mass_kg,
            efficiency: 0.89,
        };
        let ratio_count = power.forward_gears.len() + 2;
        let ratios = [power.reverse_ratio, 0.]
            .into_iter()
            .chain(power.forward_gears.iter().copied())
            .collect();
        handling.automatic = nfsmw_vehicle::native_automatic::AutomaticConfig::build(
            ratios,
            self.idle,
            self.limiter,
            self.shift_scale,
            |rpm| {
                let boost = self.race_engine.map_or(0., |stock| stock.boost(rpm, self.idle, self.limiter));
                f64::from(power.torque_nm_at(rpm)) * f64::from(1. + boost)
            },
        )?;
        vehicle.configure_powertrain(power)?;
        let mut dynamics = PowertrainDynamicsConfig {
            drag_factors: vec![0.18, 0.25, 0.42, 0.62],
            rotational_scale: self.cylinders / 20.,
            idle_rpm: self.idle,
            domain_upper_rpm: domain,
            limiter_rpm: self.limiter,
        };
        vehicle.configure_steering_dimensions(self.wheelbase, self.track)?;
        let [w, h, l] = self.dimensions;
        let half = Vec3::new(w / 2., h / 2., l / 2.);
        handling.collision_half_extents = half.to_array();
        handling.com.body_half_height = half.y;
        handling.forces.mass = self.mass_kg;
        handling.prop_collision_response = Default::default();
        if let Some(suspension) = self.installed_suspension {
            handling.forces.suspension = suspension.axles;
            handling.forces.anti_roll = suspension.anti_roll;
        } else {
            handling.forces.anti_roll = self.spring.map(|spring| spring * 0.34);
            for (suspension, spring) in handling.forces.suspension.iter_mut().zip(self.spring) {
                suspension.spring_stiffness = spring;
                let critical = 2. * (spring * self.mass_kg * 0.25).sqrt();
                suspension.compression_damping = critical * 0.27;
                suspension.rebound_damping = critical * 0.45;
                suspension.progressive = 2.;
            }
        }
        if let Some(chassis) = self.installed_chassis {
            handling.collision_primitives = chassis.shapes.into_iter().flatten().collect();
            handling.ground_probes = chassis.probes.to_vec();
            handling.ground_probes.extend(chassis.roof_points.into_iter().flatten());
            handling.local_inertia = chassis.inertia;
            handling.initial_com = chassis.initial_com;
            handling.forces.wheel_positions = chassis.wheel_positions;
            handling.forces.ride_offset = chassis.ride;
            handling.forces.max_travel = chassis.travel;
            handling.com.ride_offset_m = chassis.ride;
            handling.com.height_m = chassis.com_height;
            handling.com.front_bias_percent = chassis.front_bias;
            handling.com.front_z = chassis.wheel_positions[0][2];
            handling.com.rear_z = chassis.wheel_positions[2][2];
            handling.forces.tires = chassis.tires;
            handling.radius = chassis.radius;
            [handling.aero.drag, handling.aero.downforce, handling.aero.downforce_bias_percent] = chassis.aero;
        } else {
            handling.minimum_radius = self.radius * 0.85;
            handling.aero.drag = self.drag;
            handling.aero.downforce = 0.;
            let shell = self.shell();
            let ride = self.radius * 0.58;
            let reference = half.y + ride;
            handling.collision_primitives = shell
                .iter()
                .map(|&(center, half, _, _)| Primitive::Box {
                    center: Vec3::new(-center.x, center.y - reference, -center.z),
                    rotation: Quat::IDENTITY,
                    half,
                })
                .collect();
            handling.ground_probes = offsets.map(|p| Vec3::new(-p.x, -half.y, -p.z)).to_vec();
            handling.local_inertia =
                [h * h + l * l, w * w + l * l, w * w + h * h].map(|v| self.mass_kg * v / 12.);
            handling.com.front_z = self.wheelbase / 2.;
            handling.com.rear_z = -self.wheelbase / 2.;
            handling.com.height_m = self.com_height;
            handling.com.front_bias_percent = 54.;
            handling.com.ride_offset_m = [ride; 2];
            handling.initial_com =
                nfsmw_vehicle::native_suspension::suspension_center_of_mass(&handling.com, 4, 0., 0.);
            handling.forces.wheel_positions = offsets.map(|p| [-p.x, -half.y, -p.z]);
            // Native wheel indices start at the body's local left, which is render right.
            handling.forces.wheel_positions.swap(0, 1);
            handling.forces.wheel_positions.swap(2, 3);
            handling.forces.ride_offset = [ride; 2];
            handling.forces.max_travel = [ride * 1.4; 2];
            for i in 0..2 {
                let tire = &mut handling.forces.tires[i];
                tire.brake_torque = self.brake[i];
                tire.handbrake_torque = if i == 1 { self.brake[i] * 1.15 } else { 0. };
                tire.grip_coefficient *= self.grip;
                tire.lateral_coefficient *= self.grip;
                tire.sliding_coefficient *= self.grip;
            }
            handling.radius = [self.radius; 4];
        }
        handling.front_drive_share = self.front_drive;
        handling.launch_assist = career_player;
        handling.performance = self.performance;
        handling.differential = [0.12, 0.24, 0.08];
        handling.player_steering.tire_scale = self.installed_steering.unwrap_or(self.steer);
        handling.engine_speed_divisor = 54.;
        handling.crank_rpm_ramp_upper = self.limiter;
        handling.gear_efficiencies = self.gear_efficiencies[..ratio_count].to_vec();
        handling.induction.low_boost = 0.;
        handling.induction.high_boost = 0.;
        if let Some(stock) = self.race_engine {
            dynamics.drag_factors = stock.drag.to_vec();
            dynamics.rotational_scale = stock.rotational_scale;
            handling.ai_steering = !career_player;
            handling.induction = stock.induction;
            handling.differential = stock.differential;
            handling.crank_ratio_boost = stock.converter;
            handling.crank_reaction_factor = stock.reaction;
            handling.crank_rpm_ramp_upper = stock.peak_rpm;
            handling.engine_speed_divisor = stock.engine_speed_divisor;
            handling.tire_mix_samples = stock.tire_mix[..stock.mix_count].to_vec();
            handling.forces.yaw_scale = stock.yaw_scale;
        }
        vehicle.configure_powertrain_dynamics(dynamics)?;
        vehicle.configure_native_handling(handling)?;
        Ok(vehicle)
    }

    fn shell(self) -> [(Vec3, Vec3, [u8; 4], &'static str); 2] {
        let [w, h, l] = self.dimensions;
        let [cabin_width, cabin_height, cabin_z] = self.cabin;
        let sill = self.radius * 0.63;
        let belt = h - cabin_height;
        [
            (
                Vec3::new(0., (sill + belt) / 2., 0.),
                Vec3::new(w / 2., (belt - sill) / 2., l / 2.),
                self.paint,
                "body",
            ),
            (
                Vec3::new(0., (belt + h) / 2., cabin_z),
                Vec3::new(
                    w * cabin_width / 2.,
                    cabin_height / 2.,
                    l * if self.id == "granite" { 0.36 } else { 0.25 },
                ),
                [40, 57, 70, 255],
                "cabin",
            ),
        ]
    }

    pub(crate) fn model(self) -> (Vec<Mesh>, [Vec3; 4], [usize; 2], usize) {
        let [w, h, l] = self.dimensions;
        let wheel_centers = self.wheels().map(|v| v + Vec3::Y * self.radius);
        let [(body_center, body_half, body_color, body_name), (cabin_center, cabin_half, glass, cabin_name)] =
            self.shell();
        let roof_scale = match self.id {
            "alder" => Vec3::new(0.84, 1., 0.70),
            "kestrel" => Vec3::new(0.88, 1., 0.54),
            _ => Vec3::new(0.94, 1., 0.86),
        };
        let mut meshes = vec![
            cuboid(body_name, body_center, body_half, body_color),
            tapered_box(cabin_name, cabin_center, cabin_half, glass, roof_scale),
            cuboid(
                "roof",
                cabin_center + Vec3::Y * (cabin_half.y - 0.015),
                Vec3::new(
                    cabin_half.x * roof_scale.x,
                    0.016,
                    cabin_half.z * roof_scale.z,
                ),
                self.paint,
            ),
        ];
        if let Some(paint) = self.stripe {
            for sign in [-1., 1.] {
                meshes.push(cuboid(
                    "fleet stripe",
                    Vec3::new(sign * w / 2., h - self.cabin[1] - 0.18, 0.),
                    Vec3::new(0.012, 0.07, l * 0.44),
                    paint,
                ));
            }
        }
        let bumper = meshes.len();
        meshes.push(cuboid(
            "front bumper",
            Vec3::new(0., self.radius + 0.03, -l / 2.),
            Vec3::new(w * 0.48, 0.11, 0.07),
            [124, 129, 125, 255],
        ));
        meshes.push(cuboid(
            "rear bumper",
            Vec3::new(0., self.radius + 0.03, l / 2.),
            Vec3::new(w * 0.48, 0.09, 0.06),
            [55, 60, 61, 255],
        ));
        meshes.push(cuboid(
            "rear plate",
            Vec3::new(0., self.radius + 0.245, l / 2.),
            Vec3::new(0.14, 0.055, 0.015),
            [194, 194, 173, 255],
        ));
        for sign in [-1., 1.] {
            for (end, paint) in [(-1., [244, 229, 187, 255]), (1., [155, 31, 39, 255])] {
                meshes.push(cuboid(
                    "road lamp",
                    Vec3::new(sign * w * 0.34, self.radius + 0.25, end * l / 2.),
                    Vec3::new(w * 0.12, 0.065, 0.018),
                    paint,
                ));
            }
        }
        let mut lamps = [0; 2];
        let (mount, half, direction) = match self.id {
            // The unmarked coupe hides its lights in the grille above the bumper.
            "kestrel" => (
                Vec3::new(0.245, self.radius + 0.215, -l / 2.),
                Vec3::new(0.155, 0.034, 0.018),
                -1.,
            ),
            "granite" => (
                Vec3::new(0.375, h + 0.062, self.cabin[2] - 0.55),
                Vec3::new(0.32, 0.06, 0.115),
                0.,
            ),
            _ => (
                Vec3::new(0.315, h + 0.052, self.cabin[2]),
                Vec3::new(0.275, 0.05, 0.105),
                0.,
            ),
        };
        for (i, sign) in [-1., 1.].into_iter().enumerate() {
            let center = mount.with_x(sign * mount.x);
            meshes.push(cuboid(
                "emergency lamp housing",
                center,
                half,
                [26, 29, 34, 255],
            ));
            lamps[i] = meshes.len();
            meshes.push(emergency_lens(
                "emergency lamp active",
                center,
                half + Vec3::new(0.003, -0.008, 0.003),
                i,
                direction,
            ));
        }
        meshes.extend(wheel_centers.map(|center| wheel(center, self.radius)));
        (meshes, wheel_centers, lamps, bumper)
    }
}

fn surface(name: &str, vertices: Vec<Vertex>, indices: Vec<u32>, color: [u8; 4]) -> Mesh {
    Mesh {
        environment: None,
        name: name.into(),
        vertices,
        indices,
        texture: Texture {
            width: 1,
            height: 1,
            rgba: color.to_vec().into(),
        },
        tint: [1.; 4],
        transparent: false,
    }
}

fn vertex(position: Vec3, normal: Vec3) -> Vertex {
    Vertex {
        position: position.to_array(),
        normal: normal.to_array(),
        uv: [0.; 2],
        color: [1.; 4],
    }
}

fn cuboid(name: &str, center: Vec3, half: Vec3, color: [u8; 4]) -> Mesh {
    tapered_box(name, center, half, color, Vec3::ONE)
}

fn tapered_box(name: &str, center: Vec3, half: Vec3, color: [u8; 4], top: Vec3) -> Mesh {
    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);
    for (n, u, v) in [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (-Vec3::X, Vec3::Z, Vec3::Y),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (-Vec3::Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (-Vec3::Z, Vec3::Y, Vec3::X),
    ] {
        let i = vertices.len() as u32;
        let points = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(a, b)| {
            let face = n + u * a + v * b;
            center + half * if face.y > 0. { face * top } else { face }
        });
        let normal = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize();
        vertices.extend(points.map(|p| vertex(p, normal)));
        indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    surface(name, vertices, indices, color)
}

fn wheel(center: Vec3, radius: f32) -> Mesh {
    const SIDES: usize = 16;
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for i in 0..SIDES {
        let radial = |segment| {
            let angle = std::f32::consts::TAU * segment as f32 / SIDES as f32;
            Vec3::new(0., angle.cos(), angle.sin())
        };
        let (a, b) = (radial(i), radial(i + 1));
        let x = Vec3::X * radius * 0.47;
        let i = vertices.len() as u32;
        vertices.extend([
            vertex(center - x + a * radius, a),
            vertex(center - x + b * radius, b),
            vertex(center + x + b * radius, b),
            vertex(center + x + a * radius, a),
            vertex(center - x, -Vec3::X),
            vertex(center - x + a * radius, -Vec3::X),
            vertex(center - x + b * radius, -Vec3::X),
            vertex(center + x, Vec3::X),
            vertex(center + x + a * radius, Vec3::X),
            vertex(center + x + b * radius, Vec3::X),
        ]);
        indices.extend([0, 1, 2, 0, 2, 3, 4, 6, 5, 7, 8, 9].map(|j| i + j));
        for v in &mut vertices[i as usize..] {
            v.color = [0.14, 0.15, 0.16, 1.];
        }
        let offset = if center.x < 0. { -x } else { x };
        let normal = offset.normalize();
        let hub = center + offset + normal * 0.002;
        let j = vertices.len() as u32;
        vertices.extend(
            [hub, hub + a * radius * 0.49, hub + b * radius * 0.49].map(|p| {
                let mut rim = vertex(p, normal);
                let shade = if (i / 2) % 2 == 0 { 0.63 } else { 0.34 };
                rim.color = [shade, shade, shade, 1.];
                rim
            }),
        );
        indices.extend(if center.x < 0. {
            [j, j + 2, j + 1]
        } else {
            [j, j + 1, j + 2]
        });
    }
    surface("wheel", vertices, indices, [255; 4])
}

mod lamps;
pub(crate) use lamps::{emergency_lens, installed_lamps};

pub(crate) fn damage_variants(model: &Scene, first: usize) -> Vec<(usize, bool)> {
    let part = |name: &str| name.split("::").next().unwrap_or(name).to_owned();
    let replacements: std::collections::BTreeSet<_> = model
        .meshes
        .iter()
        .filter(|mesh| mesh.name.contains("_DAMAGE1_"))
        .map(|mesh| part(&mesh.name))
        .collect();
    model
        .meshes
        .iter()
        .enumerate()
        .filter_map(|(i, mesh)| {
            if mesh.name.contains("_DAMAGE1_") {
                Some((first + i, true))
            } else if mesh.name.contains("_DAMAGE0_")
                && replacements.contains(&part(&mesh.name.replace("_DAMAGE0_", "_DAMAGE1_")))
            {
                Some((first + i, false))
            } else {
                None
            }
        })
        .collect()
}

pub(crate) fn terrain() -> (Scene, Vec<Triangle>, Vec<Triangle>) {
    let (mut scene, ground) = crate::testing_grounds::terrain();
    let wall = cuboid("Impact barrier", BARRIER, BARRIER_HALF, [197, 140, 71, 255]);
    let collision = wall
        .indices
        .chunks_exact(3)
        .map(|i| {
            let p = |j: usize| Vec3::from(wall.vertices[i[j] as usize].position);
            Triangle::new(p(0), p(1), p(2))
        })
        .collect();
    scene.meshes.push(wall);
    for x in [-8., -4., 0., 4., 8.] {
        scene.meshes.push(cuboid(
            "Barrier marker",
            Vec3::new(x, 1.34, BARRIER.z + BARRIER_HALF.z),
            Vec3::new(0.68, 0.12, 0.01),
            [241, 221, 180, 255],
        ));
    }
    (scene, ground, collision)
}

pub fn display_position(index: usize) -> Vec3 {
    Vec3::new(12. + 5. * index as f32, 0., 640.)
}

pub fn preview_installed(
    root: &std::path::Path,
) -> Result<(Scene, Vec<Result<Unit, String>>), Box<dyn std::error::Error>> {
    use rockport_assets::vehicles::{Source, POLICE};
    let source = Source::open(root)?;
    let index = source.attributes()?;
    let (mut scene, _, _) = terrain();
    let vehicles = POLICE
        .into_iter()
        .enumerate()
        .map(|(i, definition)| {
            let (unit, model) =
                Unit::installed(&source, &index, definition).map_err(|e| e.to_string())?;
            scene.meshes.extend(
                model
                    .scene
                    .meshes
                    .into_iter()
                    .filter(|m| !m.name.contains("_DAMAGE1_"))
                    .map(|mut mesh| {
                        for v in &mut mesh.vertices {
                            v.position = (Vec3::from(v.position) + display_position(i)).to_array();
                        }
                        mesh
                    }),
            );
            Ok(unit)
        })
        .collect();
    Ok((scene, vehicles))
}

pub fn preview() -> Scene {
    let (mut scene, _, _) = terrain();
    for (i, unit) in FLEET.iter().enumerate() {
        let (meshes, _, lamps, _) = unit.model();
        scene.meshes.extend(
            meshes
                .into_iter()
                .enumerate()
                .filter_map(|(index, mut mesh)| {
                    if lamps.contains(&index) {
                        return None;
                    }
                    for v in &mut mesh.vertices {
                        v.position = (Vec3::from(v.position) + display_position(i)).to_array();
                    }
                    Some(mesh)
                }),
        );
    }
    scene
}

#[derive(Clone, Copy, Debug)]
pub struct Status {
    pub unit: Unit,
    pub lights: bool,
    pub siren: bool,
    pub damage: f32,
    pub impact_mps: f32,
}

/// Two LED pulses on each bank with a short dark interval before handoff.
/// The fixed simulation clock freezes both the lamps and their spill on pause.
pub(crate) fn flash_bank(cycles: f32) -> Option<usize> {
    let half = cycles.fract() * 2.;
    let pulse = half.fract();
    (pulse < 0.37 || (0.52..0.90).contains(&pulse)).then_some(half as usize)
}

pub(crate) struct Patrol {
    pub status: Status,
    pub lamps: Vec<(usize, usize)>,
    pub damage_variants: Vec<(usize, bool)>,
    pub bumpers: Vec<usize>,
    time: f32,
    sound: Arc<Sound>,
}
impl Patrol {
    pub fn new(
        unit: Unit,
        lamps: Vec<(usize, usize)>,
        bumpers: Vec<usize>,
        damage_variants: Vec<(usize, bool)>,
    ) -> Self {
        Self {
            status: Status {
                unit,
                lights: false,
                siren: false,
                damage: 0.,
                impact_mps: 0.,
            },
            lamps,
            damage_variants,
            bumpers,
            time: 0.,
            sound: Arc::new(Sound::default()),
        }
    }
    pub fn step(&mut self, vehicle: &Vehicle, dt: f32) {
        self.time = (self.time + dt) % self.status.unit.flash_period;
        let impact = vehicle
            .static_contacts()
            .iter()
            .filter(|c| c.normal.y.abs() < 0.5 && c.normal_impulse > 0. && c.resource == 1)
            .map(|c| -c.relative_velocity.dot(c.normal))
            .fold(0., f32::max);
        if impact > self.status.impact_mps {
            self.status.impact_mps = impact;
        }
        if impact > 2.5 {
            let severity = ((impact - 2.5) / self.status.unit.damage_speed).min(1.);
            self.status.damage = (self.status.damage + severity).min(1.);
            if severity > 0.18 {
                self.sound.impact.fetch_add(1, Relaxed);
            }
        }
    }
    pub fn reset(&mut self) {
        self.status.damage = 0.;
        self.status.impact_mps = 0.;
        self.time = 0.;
    }
    pub fn local_transform(&self, mesh_index: usize, vehicle_slot: usize) -> Option<Mat4> {
        let damaged = self.status.damage >= 0.45;
        if self
            .damage_variants
            .binary_search_by_key(&mesh_index, |&(idx, _)| idx)
            .is_ok_and(|variant| self.damage_variants[variant].1 != damaged)
        {
            return Some(Mat4::from_translation(Vec3::Y * -3000.));
        }
        if let Ok(lamp) = self
            .lamps
            .binary_search_by_key(&mesh_index, |&(idx, _)| idx)
        {
            // A stable offset per pool slot survives changes in pursuit order.
            let cycles = self.time / self.status.unit.flash_period + vehicle_slot as f32 * 0.381966;
            return (!self.status.lights || flash_bank(cycles) != Some(self.lamps[lamp].1))
                .then(|| Mat4::from_translation(Vec3::Y * -3000.));
        }
        (self.status.damage > 0. && self.bumpers.contains(&mesh_index)).then(|| {
            let damage = self.status.damage;
            Mat4::from_translation(Vec3::new(0., -0.16 * damage, 0.24 * damage))
        })
    }
    pub fn publish(&self, rpm: f32, throttle: f32, paused: bool) {
        self.sound.rpm.store(rpm.to_bits(), Relaxed);
        self.sound.throttle.store(throttle.to_bits(), Relaxed);
        self.sound.flags.store(
            u32::from(paused) | (u32::from(self.status.siren) << 1),
            Relaxed,
        );
    }
    pub fn output(&self, root: &std::path::Path, master: MasterGain)
        -> Result<(Output, crate::audio_weather::Mailbox), String> {
        let sample = if self.status.unit.installed_gears.is_some() {
            Some(installed_siren(root)?)
        } else {
            None
        };
        let mut channel = None;
        let output = Output::start_with_master(
            |rate| {
                let mut synth = Synth::new(self.status.unit, self.sound.clone(), rate);
                synth.bank_siren = sample.map(crate::audio_voice::BankVoice::new);
                let weather = crate::audio_weather::Weather::load(root, rate);
                channel = Some(weather.mailbox.clone());
                synth.weather = Some(weather);
                Ok(synth)
            },
            master,
        )?;
        Ok((output, channel.ok_or("missing weather channel")?))
    }
}

fn installed_siren(root: &std::path::Path) -> Result<Arc<crate::audio_assets::BankSample>, String> {
    use std::io::Read;
    let mut bank = Vec::new();
    std::fs::File::open(root.join("SOUND/IG_GLOBAL/SIREN_MB.abk"))
        .and_then(|file| file.take(16 * 1024 * 1024 + 1).read_to_end(&mut bank))
        .map_err(|error| format!("Installed siren bank: {error}"))?;
    let samples = crate::audio_assets::decode_abk(&bank)?;
    // The test's single continuous siren uses player 2 of the original SIREN module.
    let index = siren_route(&bank, b"SIREN\0", 0x0362, 2)
        .ok_or("Installed ABK lacks the registered SIREN player")?;
    samples
        .into_iter()
        .find(|sample| sample.index == index && sample.loop_region.is_some())
        .map(Arc::new)
        .ok_or_else(|| format!("Installed SIREN player maps to unavailable looping sample {index}"))
}

fn siren_route(bank: &[u8], name: &[u8], event: u16, player: usize) -> Option<usize> {
    let registration = u32::from(event) << 16 | 0x4683;
    crate::audio_assets::abk_player(bank, name, registration, player).map(|p| p.index)
}

#[derive(Default)]
struct Sound {
    rpm: AtomicU32,
    throttle: AtomicU32,
    flags: AtomicU32,
    impact: AtomicU32,
}

struct Synth {
    unit: Unit,
    sound: Arc<Sound>,
    dt: f32,
    time: f32,
    engine: f32,
    siren: f32,
    rpm: f32,
    throttle: f32,
    flags: u32,
    siren_gain: f32,
    bank_siren: Option<crate::audio_voice::BankVoice>,
    weather: Option<crate::audio_weather::Weather>,
    output_rate: u32,
    engine_gain: f32,
    impact: u32,
    crash: f32,
    noise: u32,
}
impl Synth {
    fn new(unit: Unit, sound: Arc<Sound>, rate: u32) -> Self {
        Self {
            unit,
            sound,
            dt: 1. / rate as f32,
            time: 0.,
            engine: 0.,
            siren: 0.,
            rpm: unit.idle,
            throttle: 0.,
            flags: 0,
            siren_gain: 0.,
            bank_siren: None,
            weather: None,
            output_rate: rate,
            engine_gain: 0.,
            impact: 0,
            crash: 0.,
            noise: 2937,
        }
    }
}
impl Render for Synth {
    fn begin_buffer(&mut self) {
        self.rpm = f32::from_bits(self.sound.rpm.load(Relaxed)).max(self.unit.idle);
        self.throttle = f32::from_bits(self.sound.throttle.load(Relaxed))
            .abs()
            .min(1.);
        self.flags = self.sound.flags.load(Relaxed);
        if let Some(weather) = &mut self.weather {
            weather.begin(self.flags & 1 != 0, false, 1.);
        }
        let impact = self.sound.impact.load(Relaxed);
        if impact != self.impact {
            self.impact = impact;
            self.crash = 0.18;
        }
        if self.flags & 1 != 0 {
            self.crash = 0.;
        }
    }
    fn next_stereo(&mut self) -> [f32; 2] {
        use std::f32::consts::TAU;
        let ramp = (self.dt * 160.).min(1.);
        self.engine_gain += (f32::from(self.flags & 1 == 0) - self.engine_gain) * ramp;
        self.siren_gain += (f32::from(self.flags == 2) - self.siren_gain) * ramp;
        self.engine = (self.engine + self.dt * self.rpm * self.unit.cylinders / 120.).fract();
        let engine = (TAU * self.engine).sin() + 0.27 * (2. * TAU * self.engine).sin();
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        let crash = self.crash * (self.noise as i32 as f32 / i32::MAX as f32);
        self.crash *= 1. - self.dt * 12.;
        let siren = if let Some(voice) = &mut self.bank_siren {
            if self.flags == 2 && !voice.playing() {
                voice.start();
            } else if self.flags != 2 && self.siren_gain < 0.0001 {
                voice.stop();
            }
            voice.next(self.output_rate, 1.)
        } else {
            self.time = (self.time + self.dt) % self.unit.siren_period;
            let sweep = 1. - (2. * self.time / self.unit.siren_period - 1.).abs();
            let [low, high] = self.unit.siren_hz;
            self.siren = (self.siren + self.dt * (low + (high - low) * sweep)).fract();
            (TAU * self.siren).sin()
        };
        let output = self.engine_gain * (0.035 + 0.055 * self.throttle) * engine
            + self.siren_gain * 0.15 * siren
            + crash;
        self.weather.as_mut().map_or([output; 2], |weather| weather.mix([output; 2], 1.))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nfsmw_render::{Driver, DrivingInput};
    use rockport_document::{Document, SceneKind};

    #[test]
    fn alternating_banks_have_dark_gaps_and_independent_vehicle_phases() {
        let mut patrol = Patrol::new(FLEET[0], vec![(1, 0), (2, 1)], vec![], vec![]);
        let visible = |p: &Patrol, slot| [1, 2].map(|i| p.local_transform(i, slot).is_none());
        assert_eq!(visible(&patrol, 0), [false; 2]);
        patrol.status.lights = true;
        for (i, bank) in [Some(0), None, Some(0), None, Some(1), None, Some(1), None]
            .into_iter().enumerate()
        {
            let phase = [0., 0.21, 0.31, 0.48][i % 4] + (i / 4) as f32 * 0.5;
            patrol.time = phase * FLEET[0].flash_period;
            assert_eq!(visible(&patrol, 0), [bank == Some(0), bank == Some(1)]);
        }
        patrol.reset();
        assert_eq!(visible(&patrol, 0), [true, false]);
        assert_eq!(visible(&patrol, 2), [false, true]);
    }

    #[test]
    fn fleet_sirens_render_and_mute() {
        let mut signatures = Vec::new();
        for unit in FLEET {
            let mut patrol = Patrol::new(unit, vec![(1, 0), (2, 1)], vec![3], Vec::new());
            let mut synth = Synth::new(unit, patrol.sound.clone(), 48_000);
            let render = |synth: &mut Synth| {
                synth.begin_buffer();
                (0..9600)
                    .map(|_| synth.next_stereo()[0])
                    .collect::<Vec<_>>()
            };
            patrol.publish(unit.idle, 0., true);
            assert!(render(&mut synth).iter().all(|&x| x == 0.));
            patrol.status.siren = true;
            patrol.publish(unit.idle, 0., false);
            let audio = render(&mut synth);
            assert!(audio.iter().all(|x| x.is_finite() && x.abs() < 1.));
            assert!(audio.iter().any(|x| x.abs() > 0.12), "{}", unit.name);
            assert!(signatures.iter().all(|samples| *samples != audio));
            signatures.push(audio);
            patrol.status.siren = false;
            patrol.publish(unit.idle, 0., false);
            let engine = render(&mut synth);
            assert!(engine[4800..].iter().all(|x| x.abs() < 0.05));
            assert!(engine[4800..].iter().any(|x| x.abs() > 0.02));
            patrol.publish(unit.idle, 0., true);
            assert!(render(&mut synth)[4800..].iter().all(|x| x.abs() < 1e-5));
        }
    }

    fn validate_unit(index: usize) -> Result<(), Box<dyn std::error::Error>> {
        let root =
            std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
        let unit = FLEET[index];
        let mut document = Document::default();
        document.project.world_profile = SceneKind::PursuitTestingGrounds.profile().into();
        document.add_layer("Main");
        document
            .project
            .extra
            .insert(FIELD.into(), serde_json::json!(unit.id));
        let catalog = rockport_assets::catalog::Catalog {
            entries: Vec::new(),
        };
        let prepared = crate::project::prepare_transfer(&root, &document, &catalog)?.activate();
        let mut drive = prepared.driver;
        let dt = nfsmw_vehicle::FIXED_DT;
        let throttle = DrivingInput {
            throttle: 1.,
            ..Default::default()
        };
        let step = |drive: &mut crate::drive::Drive, input, ticks| {
            for _ in 0..ticks {
                drive.step(input, dt);
            }
        };
        let light_meshes: Vec<_> = prepared
            .scene
            .meshes
            .iter()
            .enumerate()
            .filter(|(_, mesh)| mesh.name == "emergency lamp active")
            .map(|(i, _)| i)
            .collect();
        let lights = |drive: &crate::drive::Drive| {
            drive
                .frame()
                .mesh_transforms
                .iter()
                .filter(|t| light_meshes.contains(&t.mesh_index))
                .map(|t| t.matrix[3][1] > -1000.)
                .collect::<Vec<_>>()
        };
        assert_eq!(lights(&drive), [false, false]);
        drive.set_pursuit_equipment(true, true);
        assert_eq!(lights(&drive), [true, false]);
        step(
            &mut drive,
            DrivingInput::default(),
            (unit.flash_period * 0.66 / dt) as usize,
        );
        assert_eq!(lights(&drive), [false, true]);
        assert!(drive.pursuit_status().unwrap().siren);
        drive.set_pursuit_equipment(false, false);
        drive.reset();

        step(&mut drive, throttle, 280);
        let accelerated = drive.vehicle.state.speed;
        let initial = drive.vehicle.state.position;
        eprintln!(
            "{} speed after 280 ticks {accelerated:.2} m/s {initial:?}",
            unit.name
        );
        assert!(accelerated > 8. && initial.z < START.z - 7. && initial.x.abs() < 0.1);
        step(
            &mut drive,
            DrivingInput {
                brake: 1.,
                ..Default::default()
            },
            120,
        );
        assert!(drive.vehicle.state.speed.abs() < accelerated * 0.8);
        drive.reset();
        step(&mut drive, throttle, 150);
        step(
            &mut drive,
            DrivingInput {
                steering: 0.7,
                ..throttle
            },
            180,
        );
        assert!(drive.vehicle.state.steering_angle > 0.05);
        assert!(drive.vehicle.state.yaw > 0.04);
        assert!(drive.vehicle.state.position.x < -0.5);

        drive.reset();
        let mut impact = false;
        for _ in 0..1600 {
            drive.step(throttle, dt);
            if drive
                .vehicle
                .static_contacts()
                .iter()
                .any(|c| c.resource == 1 && c.normal_impulse > 0.)
            {
                impact = true;
                break;
            }
        }
        let status = drive.pursuit_status().unwrap();
        eprintln!(
            "{} barrier {:.2} m/s, damage {:.0}%, position {:?}",
            unit.name,
            status.impact_mps,
            status.damage * 100.,
            drive.vehicle.state.position
        );
        assert!(impact);
        assert!(status.impact_mps > 5. && status.damage > 0.);
        assert!(
            drive.vehicle.state.position.is_finite() && drive.vehicle.state.velocity.is_finite()
        );
        assert!(drive.vehicle.state.position.z > BARRIER.z + BARRIER_HALF.z);
        let bumper = prepared
            .scene
            .meshes
            .iter()
            .position(|mesh| mesh.name == "front bumper")
            .unwrap();
        let body = prepared
            .scene
            .meshes
            .iter()
            .position(|mesh| mesh.name == "body")
            .unwrap();
        let bumper_offset = |drive: &crate::drive::Drive| {
            let frame = drive.frame();
            let pose = |index| {
                Mat4::from_cols_array_2d(
                    &frame
                        .mesh_transforms
                        .iter()
                        .find(|t| t.mesh_index == index)
                        .unwrap()
                        .matrix,
                )
            };
            (pose(body).inverse() * pose(bumper)).transform_point3(Vec3::ZERO)
        };
        assert!(bumper_offset(&drive).y < 0.);
        drive.reset();
        assert!(drive.vehicle.state.position.distance(START) < 0.01);
        assert_eq!(drive.pursuit_status().unwrap().damage, 0.);
        assert!(bumper_offset(&drive).length() < 1e-4);
        assert_eq!(drive.traffic_population().active, 0);
        Ok(())
    }

    #[test]
    #[ignore = "requires installed assets via NFS_MW_ROOT"]
    fn alder_patrol() -> Result<(), Box<dyn std::error::Error>> {
        validate_unit(0)
    }

    #[test]
    #[ignore = "requires installed assets via NFS_MW_ROOT"]
    fn kestrel_interceptor() -> Result<(), Box<dyn std::error::Error>> {
        validate_unit(1)
    }

    #[test]
    #[ignore = "requires installed assets via NFS_MW_ROOT"]
    fn granite_heavy() -> Result<(), Box<dyn std::error::Error>> {
        validate_unit(2)
    }
}

#[cfg(test)]
mod installed_police_tests {
    use glam::Vec3;
    use nfsmw_vehicle::{CollisionWorld, Input, Triangle, FIXED_DT};

    fn road_world(floor: Vec<Triangle>) -> CollisionWorld {
        let mut world = CollisionWorld::new(floor.clone()).unwrap();
        world
            .set_static_geometry(
                floor
                    .into_iter()
                    .enumerate()
                    .map(
                        |(id, triangle)| nfsmw_vehicle::static_collision::CollisionTriangle {
                            triangle,
                            triangle_id: id as u32,
                            owner: None,
                            sector: 0,
                            resource: 0,
                            material: 0,
                        },
                    )
                    .collect(),
            )
            .unwrap();
        world
    }

    fn strip(near: f32, far: f32, near_height: f32, far_height: f32, bank: f32) -> [Triangle; 2] {
        let a = Vec3::new(-100., near_height - bank, near);
        let b = Vec3::new(-100., far_height - bank, far);
        let c = Vec3::new(100., near_height + bank, near);
        let d = Vec3::new(100., far_height + bank, far);
        [Triangle::new(a, b, c), Triangle::new(b, d, c)]
    }

    #[test]
    #[ignore = "requires NFS_MW_ROOT"]
    fn installed_chassis_corner_brake_and_land_without_ai() {
        use rockport_assets::vehicles::{self, POLICE};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let source = vehicles::Source::open(&root).unwrap();
        let attributes = source.attributes().unwrap();
        let bytes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let handling = crate::native_handling::read(&root, &bytes, 0)
            .unwrap()
            .0
            .into_config();
        let bank = road_world(strip(-100., 100., 0., 0., 8.).to_vec());
        let jump = road_world(
            [
                strip(-120., -20., 0., 0., 0.),
                strip(-20., -10., 0.10, 1.6, 0.),
                strip(-10., 100., 0., 0., 0.),
            ]
            .concat(),
        );
        for definition in POLICE {
            let (unit, _) = super::Unit::installed(&source, &attributes, definition).unwrap();
            let mut car = unit
                .vehicle(&bank, (Vec3::ZERO, 0.), handling.clone())
                .unwrap();
            for _ in 0..120 {
                car.step(Input::default(), FIXED_DT, &bank);
            }
            let start = car.state.position;
            for _ in 0..240 {
                car.step(
                    Input {
                        throttle: 1.,
                        ..Input::default()
                    },
                    FIXED_DT,
                    &bank,
                );
            }
            assert!(
                car.state.position.distance(start) > 2.,
                "{}",
                definition.name
            );
            car.scenario_initial_speed(30.).unwrap();
            let entry_yaw = car.state.yaw;
            let mut peak_roll = 0_f32;
            for _ in 0..120 {
                car.step(
                    Input {
                        steer: 0.28,
                        ..Input::default()
                    },
                    FIXED_DT,
                    &bank,
                );
                peak_roll = peak_roll.max(car.state.roll.abs());
            }
            for _ in 0..180 {
                car.step(
                    Input {
                        brake: 1.,
                        ..Input::default()
                    },
                    FIXED_DT,
                    &bank,
                );
            }
            let brake_speed = car.state.velocity.length();
            let turn = (car.state.yaw - entry_yaw).abs();
            assert!(
                peak_roll < std::f32::consts::FRAC_PI_2 && brake_speed < 20. && turn > 0.35,
                "{}",
                definition.name
            );
            let mut car = unit
                .vehicle(
                    &jump,
                    (Vec3::new(0., 0., -24.), std::f32::consts::PI),
                    handling.clone(),
                )
                .unwrap();
            car.scenario_initial_speed(24.).unwrap();
            let mut airborne = false;
            let mut landed = false;
            for _ in 0..330 {
                car.step(Input::default(), FIXED_DT, &jump);
                if car.state.position.z > -10.
                    && car.rigid_body_position().y > 1.
                    && car.native_wheel_loads() == [0.; 4]
                {
                    airborne = true;
                }
                landed |= airborne && car.native_wheel_loads().iter().any(|load| *load > 0.);
            }
            eprintln!("{} bank roll {:.1} deg, yaw change {:.1} deg, post-braking {:.1} m/s, ramp airborne {airborne}, landed {landed}, end {:?}, pitch {:.1} deg, road loads {:?}",
                definition.name, peak_roll.to_degrees(), turn.to_degrees(), brake_speed, car.rigid_body_position(),
                car.state.pitch.to_degrees(), car.native_wheel_loads());
            assert!(
                landed && car.state.roll.abs() < std::f32::consts::FRAC_PI_2,
                "{}",
                definition.name
            );
        }
    }

    #[test]
    #[ignore = "requires NFS_MW_ROOT"]
    fn installed_chassis_inverted_landing() {
        use glam::{EulerRot, Quat};
        use nfsmw_vehicle::static_collision::Primitive;
        use rockport_assets::vehicles::{self, POLICE};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let source = vehicles::Source::open(&root).unwrap();
        let attributes = source.attributes().unwrap();
        let bytes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let handling = crate::native_handling::read(&root, &bytes, 0)
            .unwrap()
            .0
            .into_config();
        let world = road_world(strip(-100., 100., 0., 0., 0.).to_vec());
        let mut deepest = 0_f32;
        for definition in POLICE {
            let (unit, model) = super::Unit::installed(&source, &attributes, definition).unwrap();
            let profile = vehicles::profile(&attributes, definition).unwrap();
            let preview = source.model(definition, &profile).unwrap();
            let preview_midpoint = (profile.wheels[0][0] + profile.wheels[2][0]) * 0.5;
            let mut before = unit;
            before.installed_chassis = None;
            for (label, unit, visual, axle_offset) in [
                ("before", before, &preview, preview_midpoint),
                ("asset", unit, &model, 0.),
            ] {
                let roof = visual
                    .scene
                    .meshes
                    .iter()
                    .filter(|mesh| mesh.name.contains("_DAMAGE0_BODY_A::"))
                    .flat_map(|mesh| {
                        mesh.vertices
                            .iter()
                            .map(|v| Vec3::from(v.position) + Vec3::Z * axle_offset)
                    })
                    .collect::<Vec<_>>();
                assert!(!roof.is_empty());
                let mut car = unit
                    .vehicle(&world, (Vec3::ZERO, 0.), handling.clone())
                    .unwrap();
                let mut body = car.diagnostic_native_body().unwrap();
                body.quaternion = (Quat::from_rotation_z(std::f32::consts::PI)
                    * Quat::from_array(body.quaternion))
                .to_array();
                body.position[1] += 2.;
                body.refresh_orientation();
                car.publish_vehicle_contact(body);
                let mut lowest = 0_f32;
                let mut lowest_mesh = 0_f32;
                let mut lowest_point = 0_f32;
                let mut worst_sample = (0, 0., 0., 0);
                for tick in 0..360 {
                    car.step(Input::default(), FIXED_DT, &world);
                    let rotation = Quat::from_euler(
                        EulerRot::YXZ,
                        car.state.yaw,
                        car.state.pitch,
                        car.state.roll,
                    );
                    let origin = car.render_body_translation(0.);
                    for vertex in &roof {
                        lowest_mesh = lowest_mesh.min((origin + rotation * *vertex).y);
                    }
                    if let Some(asset) = unit.installed_chassis {
                        let body = car.diagnostic_native_body().unwrap();
                        for probe in asset.probes {
                            lowest_point = lowest_point.min(
                                (Vec3::from(body.position)
                                    + Quat::from_array(body.quaternion) * probe)
                                    .y,
                            );
                        }
                    }
                    for shape in car.static_collision_primitives_world() {
                        let y = match shape {
                            Primitive::Box {
                                center,
                                rotation,
                                half,
                            } => center.y - (rotation.conjugate() * Vec3::Y).abs().dot(half),
                            Primitive::Sphere { center, radius } => center.y - radius,
                        };
                        if y < lowest {
                            lowest = y;
                            worst_sample = (
                                tick,
                                car.state.pitch,
                                car.state.roll,
                                car.static_contacts().len(),
                            );
                        }
                    }
                }
                eprintln!("{} {label} inverted landing: min wall hull {lowest:.3}, visible shell {lowest_mesh:.3}, terrain probe {lowest_point:.3}, final body Y {:.3}, roll {:.3}, lowest hull tick/pitch/roll/contacts {worst_sample:?}",
                definition.name, car.rigid_body_position().y, car.state.roll);
                assert!(car.rigid_body_position().is_finite());
                if label == "asset" {
                    deepest = deepest.min(lowest_mesh);
                    assert!(lowest_point >= -0.005 && car.rigid_body_position().y > 0.);
                }
            }
        }
        assert!(deepest >= -0.015, "roof penetration {deepest:.3} m");
    }

    #[test]
    #[ignore = "requires NFS_MW_ROOT"]
    fn installed_chassis_assets() {
        use rockport_assets::vehicles::{self, POLICE};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let source = vehicles::Source::open(&root).unwrap();
        let attributes = source.attributes().unwrap();
        let global = source.global_carrier();
        for definition in POLICE {
            let profile = vehicles::profile(&attributes, definition).unwrap();
            let (_, first, count, end) =
                crate::native_body_profile::collision_model(global, profile.collision_key).unwrap();
            let shapes = crate::native_body_profile::world_primitives(
                global,
                first,
                count,
                glam::Vec3::ZERO,
            );
            let points = crate::native_body_profile::ground_probes(&global[first..end], count);
            eprintln!(
                "{} mass={} inertia={:?} com={:?} shapes={shapes:?} points={points:?}",
                definition.name,
                profile.mass,
                profile.inertia_scale,
                profile.local_com()
            );
        }
    }

    #[test]
    #[ignore = "requires NFS_MW_ROOT"]
    fn installed_models_spawn_drive_and_hit_barrier() {
        use rockport_assets::vehicles::{self, POLICE};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let source = vehicles::Source::open(&root).unwrap();
        let attributes = source.attributes().unwrap();
        let mut admitted = 0;
        for definition in POLICE {
            let result = super::Unit::installed(&source, &attributes, definition);
            if let Err(error) = &result {
                eprintln!("{}: {error}", definition.name);
                continue;
            }
            let (_, model) = result.unwrap();
            assert!(!model.wheels.is_empty());
            assert!(model
                .scene
                .meshes
                .iter()
                .any(|mesh| mesh.name.contains("_DAMAGE0_BODY_A::")));
            assert!(model
                .scene
                .meshes
                .iter()
                .all(|mesh| mesh.name.starts_with(definition.model_name)));
            let mut doc = rockport_document::Document::default();
            doc.project.world_profile = rockport_document::SceneKind::PursuitTestingGrounds
                .profile()
                .into();
            doc.project
                .extra
                .insert(super::FIELD.into(), serde_json::json!(definition.name));
            let catalog = rockport_assets::catalog::Catalog {
                entries: Vec::new(),
            };
            let mut play = crate::project::prepare(&root, &doc, &catalog)
                .unwrap_or_else(|e| panic!("{}: {e}", definition.name));
            use nfsmw_render::{Driver, DrivingInput};
            let dt = nfsmw_vehicle::FIXED_DT;
            let visible_mesh = |driver: &crate::drive::Drive, needle: &str| {
                driver.frame().mesh_transforms.iter().any(|t| {
                    t.matrix[3][1] > -1000. && play.scene.meshes[t.mesh_index].name.contains(needle)
                })
            };
            assert!(visible_mesh(&play.driver, "_DAMAGE0_BODY_A::"));
            assert!(!visible_mesh(&play.driver, "_DAMAGE1_BODY_A::"));
            assert!(!visible_mesh(&play.driver, "::flash"));
            play.driver.set_pursuit_equipment(true, true);
            assert!(visible_mesh(&play.driver, "::flash"), "{}", definition.name);
            let flashed = |driver: &crate::drive::Drive| {
                driver
                    .frame()
                    .mesh_transforms
                    .iter()
                    .filter(|t| {
                        t.matrix[3][1] > -1000.
                            && play.scene.meshes[t.mesh_index].name.ends_with("::flash")
                    })
                    .map(|t| t.mesh_index)
                    .collect::<Vec<_>>()
            };
            let first_flash = flashed(&play.driver);
            let period = play.driver.pursuit_status().unwrap().unit.flash_period;
            for _ in 0..(period * 0.66 / dt) as usize {
                play.driver.step(DrivingInput::default(), dt);
            }
            assert!(!flashed(&play.driver).is_empty() && flashed(&play.driver) != first_flash);
            play.driver.reset();
            for _ in 0..240 {
                play.driver.step(
                    DrivingInput {
                        throttle: 1.,
                        ..Default::default()
                    },
                    dt,
                );
            }
            let state = play.driver.vehicle.state;
            eprintln!(
                "{}: {:?}, {:.1} m/s",
                definition.name, state.position, state.speed
            );
            assert!(state.position.is_finite() && state.speed > 1.);
            for _ in 0..54 {
                play.driver.step(
                    DrivingInput {
                        brake: 1.,
                        ..Default::default()
                    },
                    dt,
                );
            }
            assert!(play.driver.vehicle.state.speed < state.speed);
            for _ in 0..50 {
                play.driver.step(
                    DrivingInput {
                        steering: 0.6,
                        ..Default::default()
                    },
                    dt,
                );
            }
            assert!(play.driver.vehicle.state.steering_angle > 0.05);
            play.driver.reset();
            play.driver.set_pursuit_equipment(true, true);
            let mut hit = false;
            for _ in 0..360 {
                play.driver.step(
                    DrivingInput {
                        throttle: 1.,
                        ..Default::default()
                    },
                    dt,
                );
                if play.driver.pursuit_status().unwrap().damage >= 0.45 {
                    hit = true;
                    break;
                }
            }
            assert!(
                hit,
                "{} did not register a damaging barrier hit",
                definition.name
            );
            let status = play.driver.pursuit_status().unwrap();
            assert!(status.lights && status.siren && status.impact_mps > 2.5);
            assert!(play.driver.vehicle.state.position.is_finite());
            assert!(
                visible_mesh(&play.driver, "_DAMAGE1_BODY_A::"),
                "{}",
                definition.name
            );
            assert!(!visible_mesh(&play.driver, "_DAMAGE0_BODY_A::"));
            play.driver.reset();
            assert_eq!(play.driver.pursuit_status().unwrap().damage, 0.);
            assert!(visible_mesh(&play.driver, "_DAMAGE0_BODY_A::"));
            assert!(!visible_mesh(&play.driver, "_DAMAGE1_BODY_A::"));
            admitted += 1;
        }
        assert_eq!(admitted, POLICE.len());
    }
}

#[cfg(test)]
#[test]
#[ignore = "requires NFS_MW_ROOT"]
fn installed_siren_plays_pcm_and_repeats_bank_loop() {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let bank = std::fs::read(root.join("SOUND/IG_GLOBAL/SIREN_MB.abk")).unwrap();
    let voices = (0..5)
        .map(|player| siren_route(&bank, b"SIREN\0", 0x0362, player))
        .collect::<Vec<_>>();
    assert_eq!(voices, [Some(2), Some(1), Some(3), Some(4), Some(5)]);
    assert_eq!(siren_route(&bank, b"SIREN_BED\0", 0x4321, 0), Some(4));
    assert_eq!(siren_route(&bank, b"SIREN\0", 0x0362, 5), None);
    let sample = installed_siren(&root).unwrap();
    let (start, end) = sample.loop_region.unwrap();
    let patrol = Patrol::new(FLEET[0], Vec::new(), Vec::new(), Vec::new());
    let mut synth = Synth::new(FLEET[0], patrol.sound.clone(), sample.sample_rate);
    synth.bank_siren = Some(crate::audio_voice::BankVoice::new(sample.clone()));
    patrol.sound.flags.store(2, Relaxed);
    synth.begin_buffer();
    let mut active = 0.;
    for _ in 0..end {
        let output = synth.next_stereo()[0];
        assert!(output.is_finite());
        active += output.abs();
    }
    assert!(active > 100.);
    assert_eq!(
        synth
            .bank_siren
            .as_mut()
            .unwrap()
            .next(sample.sample_rate, 1.),
        sample.pcm[start]
    );
    patrol.sound.flags.store(1, Relaxed);
    synth.begin_buffer();
    for _ in 0..6000 {
        synth.next_stereo();
    }
    assert!(synth.next_stereo()[0].abs() < 1e-5);
}
