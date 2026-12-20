//! Playable native force path with explicit world/input adapter boundaries.
use crate::{
    native_aero as aero, native_controls as controls, native_crank as crank,
    native_differential as diff,
    native_force_path::{ForcePathConfig, NativeForcePath, WheelForceInput},
    native_launch as launch, native_powertrain as power, native_rigidbody as rb,
    native_steering::{PlayerSteeringConfig, PlayerSteeringContext, PlayerSteeringHistory},
    native_suspension as su, native_tire as ti, native_tire_inputs as wi, CollisionWorld, Input,
    performance::{Performance, Reservoir},
    Vehicle,
};
use glam::{EulerRot, Quat, Vec3};

#[derive(Clone, Debug)]
pub struct NativeHandlingConfig {
    pub collision_half_extents: [f32; 3],
    pub collision_primitives: Vec<crate::static_collision::Primitive>,
    pub ground_probes: Vec<Vec3>,
    pub forces: ForcePathConfig,
    pub local_inertia: [f32; 3],
    /// Original dynamic-pair contact response; does not alter integration inertia.
    pub prop_collision_response: crate::dynamic_props::CollisionResponse,
    pub initial_com: [f32; 3],
    pub radius: [f32; 4],
    pub minimum_radius: f32,
    pub surface: ti::TireSurface,
    pub aero: aero::AeroConfig,
    pub com: su::CenterOfMassConfig,
    pub controls: controls::ControlGlobals,
    pub differential: [f32; 3],
    pub front_drive_share: f32,
    /// Enable the original asymmetric full-throttle first-gear launch behavior.
    pub launch_assist: bool,
    pub engine_speed_divisor: f32,
    pub tire_mix_samples: Vec<f32>,
    pub mapped_input: ti::TireCurve,
    pub rear_assist_curve: Vec<[f32; 2]>,
    pub mode_c8: u16,
    pub crank_rpm_ramp_upper: f32,
    pub crank_ratio_boost: f32,
    pub crank_reaction_factor: f32,
    pub gear_efficiencies: Vec<f32>,
    pub automatic: crate::native_automatic::AutomaticConfig,
    pub induction: crank::InductionConfig,
    pub player_steering: PlayerSteeringConfig,
    pub ai_steering: bool,
    pub performance: Option<Performance>,
}

impl NativeHandlingConfig {
    fn ai_steering_lock_turns(&self) -> f32 {
        // Suspension+0x128 at 0x69ea0c, exposed by 0x6a9700 in turns.
        if self.mode_c8 == 1 {
            0.125
        } else {
            0.125 * self.player_steering.tire_scale
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct NativePlayable {
    pub static_contacts: Vec<crate::static_collision::Contact>,
    pub settings: NativeHandlingConfig,
    pub force: NativeForcePath,
    pub diagnostics: crate::native_diagnostics::BodyDiagnostics,
    controls: controls::ControlState,
    rear_assist: controls::RearAssistState,
    launch: launch::LaunchState,
    player_steering: PlayerSteeringHistory,
    elapsed: f32,
    rotations: [f32; 4],
    crank: crank::CrankState,
    induction_spool: f32,
    reservoir: Reservoir,
    automatic: crate::native_automatic::AutomaticState,
    transmission_mode: crate::native_manual::TransmissionMode,
    display_rpm: f32,
    original_input_adapter: bool,
    pub(crate) surfaces: [crate::native_ground::SurfaceState; 4],
    pub(crate) fresh_contacts: [bool; 4],
    // Indexed in the force solver's wheel order. The untouched spawn snapshot
    // restores all four tires when the drive is reset.
    flat_tires: [bool; 4],
}
impl NativePlayable {
    fn reference_height(&self) -> f32 {
        self.settings.com.body_half_height
            + self.settings.com.ride_offset_m[0].max(self.settings.com.ride_offset_m[1])
    }
    fn axle_midpoint(&self) -> [f32; 3] {
        [
            0.,
            0.,
            (self.settings.com.front_z + self.settings.com.rear_z) * 0.5,
        ]
    }
    fn render_pose(&self) -> (Vec3, Quat) {
        let offset = Vec3::from_array(rb::native_transform(
            self.axle_midpoint(),
            &self.force.body.orientation,
        ));
        let rotation = Quat::from_array(self.force.body.quaternion)
            * Quat::from_rotation_y(std::f32::consts::PI);
        (
            Vec3::from_array(self.force.body.position) + offset - Vec3::Y * self.reference_height(),
            rotation,
        )
    }
}

impl Vehicle {
    pub fn ai_steering_lock_radians(&self) -> Option<f32> {
        let native = self.native_handling.as_ref()?;
        native.settings.ai_steering.then(|| {
            native.settings.ai_steering_lock_turns() * std::f32::consts::TAU
        })
    }

    /// Session-owned prop coupling after the vehicle/static step.
    /// This split contact adapter is provisional, not original solver parity.
    pub fn step_with_props(
        &mut self,
        input: Input,
        dt: f32,
        world: &CollisionWorld,
        props: &mut [crate::dynamic_props::DynamicBody],
        gravity_y: f32,
    ) -> crate::dynamic_props::StepReport {
        let previous = self.native_handling.as_ref().map(|n| n.force.body.clone());
        self.step(input, dt, world);
        let (Some(previous), Some(native)) = (previous, self.native_handling.as_mut()) else {
            return Default::default();
        };
        let report = crate::dynamic_props::step_with_vehicle_response(
            props,
            &mut native.force.body,
            &previous,
            &native.settings.collision_primitives,
            world,
            dt,
            gravity_y,
            native.settings.prop_collision_response,
        );
        // A native unaffected-vehicle contact must not even republish speed
        // through a different floating-point dot product: driving stays exact.
        if report.impacts.iter().any(|hit| {
            hit.vehicle_linear_impulse != Vec3::ZERO
                || hit.vehicle_delta_angular_velocity != Vec3::ZERO
        }) {
            self.state.velocity = Vec3::from(native.force.body.velocity);
            self.state.angular_velocity = Vec3::from(native.force.body.angular_velocity);
            self.state.speed = native
                .force
                .body
                .velocity
                .iter()
                .enumerate()
                .map(|(i, v)| v * native.force.body.orientation[8 + i])
                .sum();
        }
        report
    }
    pub fn static_contacts(&self) -> &[crate::static_collision::Contact] {
        self.native_handling
            .as_ref()
            .map_or(&[], |n| n.static_contacts.as_slice())
    }
    pub fn static_collision_primitives_world(&self) -> Vec<crate::static_collision::Primitive> {
        use crate::static_collision::Primitive;
        let Some(n) = &self.native_handling else {
            return Vec::new();
        };
        let q = Quat::from_array(n.force.body.quaternion);
        let p = Vec3::from(n.force.body.position);
        n.settings
            .collision_primitives
            .iter()
            .map(|shape| match shape {
                Primitive::Box {
                    center,
                    rotation,
                    half,
                } => Primitive::Box {
                    center: p + q * *center,
                    rotation: q * *rotation,
                    half: *half,
                },
                Primitive::Sphere { center, radius } => Primitive::Sphere {
                    center: p + q * *center,
                    radius: *radius,
                },
            })
            .collect()
    }
    /// Reference bounds using the asset-decoded native half-extents.
    pub fn static_collision_bounds(&self) -> Option<[Vec3; 8]> {
        let n = self.native_handling.as_ref()?;
        let half = Vec3::from(n.settings.collision_half_extents);
        let q = Quat::from_array(n.force.body.quaternion);
        let p = Vec3::from(n.force.body.position);
        Some(std::array::from_fn(|i| {
            p + q
                * (half
                    * Vec3::new(
                        if i & 1 == 0 { -1. } else { 1. },
                        if i & 2 == 0 { -1. } else { 1. },
                        if i & 4 == 0 { -1. } else { 1. },
                    ))
        }))
    }
    /// Host selection for the recovered owner's automatic-enabled gate. Store
    /// in both live and reset state; changing mode does not change gear or RPM.
    pub fn set_native_transmission_mode(&mut self, mode: crate::native_manual::TransmissionMode) {
        for native in [&mut self.native_handling, &mut self.native_spawn]
            .into_iter()
            .flatten()
        {
            native.transmission_mode = mode;
        }
    }
    pub fn native_transmission_mode(&self) -> Option<crate::native_manual::TransmissionMode> {
        self.native_handling.as_ref().map(|n| n.transmission_mode)
    }
    /// Original Engine+180 HUD feed; physical crank RPM remains in State.
    pub fn native_display_rpm(&self) -> Option<f32> {
        self.native_handling.as_ref().map(|n| n.display_rpm)
    }
    pub fn nitrous_remaining(&self) -> Option<f32> {
        let car = self.native_handling.as_ref()?;
        car.settings.performance?.nitrous?;
        Some(car.reservoir.remaining)
    }
    /// Fully manual69ce20 action, before the pedal/direction helpers. This is
    /// not6af600's automatic override. Healthy owner and direct ITransmission
    /// interface are the declared playable context. No added RPM/timer gate.
    pub fn request_manual_shift(&mut self, delta: i32) -> bool {
        let Some(native) = self.native_handling.as_ref() else {
            return false;
        };
        if native.transmission_mode != crate::native_manual::TransmissionMode::Manual {
            return false;
        }
        let ordinal = if self.state.gear < 0 {
            0
        } else {
            (self.state.gear + 1) as usize
        };
        let Some(target) = crate::native_manual::action_target(
            ordinal,
            native.settings.automatic.ratios.len() - 1,
            delta,
            false,
        ) else {
            return false;
        };
        self.request_native_gear(target)
    }
    /// 6a0aa0 / 6920d0 gear request used by the recovered player pedal adapter.
    pub fn request_native_gear(&mut self, ordinal: usize) -> bool {
        let Some(native) = self.native_handling.as_mut() else {
            return false;
        };
        native.original_input_adapter = true;
        let current = if self.state.gear < 0 {
            0
        } else {
            (self.state.gear + 1) as usize
        };
        if native.settings.automatic.change(
            &mut native.automatic,
            current,
            ordinal,
            &mut native.crank.clutch,
        ) {
            self.state.gear = if ordinal == 0 { -1 } else { ordinal as i32 - 1 };
            true
        } else {
            false
        }
    }
    pub fn native_automatic_diagnostics(&self) -> Option<crate::native_automatic::AutomaticState> {
        self.native_handling.as_ref().map(|n| n.automatic)
    }

    /// Read-only evidence capture; no simulation state is advanced or changed.
    pub fn native_crank_diagnostics(&self) -> Option<crate::native_diagnostics::CrankDiagnostics> {
        let n = self.native_handling.as_ref()?;
        Some(crate::native_diagnostics::CrankDiagnostics {
            clutch_state: n.crank.clutch.state,
            clutch_remaining: n.crank.clutch.remaining,
            clutch_duration: n.crank.clutch.duration,
            engine_omega: n.crank.omega,
            coupled_omega: n.crank.coupled_omega,
            prior_delta_rpm: n.crank.prior_delta_rpm,
            launch_flags: n.launch.flags,
            launch_scale: n.launch.scale,
            induction_spool: n.induction_spool,
            automatic_candidate: n.automatic.candidate,
            shift_remaining: n.automatic.shift_remaining,
            manual_shift_lockout: n.automatic.manual_lockout,
        })
    }
    pub fn configure_native_handling(
        &mut self,
        config: NativeHandlingConfig,
    ) -> Result<(), String> {
        if self.powertrain.is_none()
            || self.powertrain_dynamics.is_none()
            || self.steering_dimensions.is_none()
        {
            return Err("configure verified base powertrain, blend and steering first".into());
        }
        config.player_steering.validate()?;
        config.automatic.validate()?;
        if config.performance.is_some_and(|p| !p.valid()) {
            return Err("invalid player performance tuning".into());
        }
        if !config
            .prop_collision_response
            .valid_for_inertia(config.local_inertia)
        {
            return Err("invalid dynamic-pair collision response".into());
        }
        let p = self.powertrain.as_ref().unwrap();
        if config.automatic.ratios.len() != p.forward_gears.len() + 2
            || config.automatic.ratios[0] != p.reverse_ratio
            || config.automatic.ratios[2..] != p.forward_gears
            || config.automatic.idle_rpm != p.rpm_min
        {
            return Err("native automatic/base powertrain mismatch".into());
        }
        if config.forces.mass != self.powertrain.as_ref().unwrap().mass_kg
            || config
                .collision_half_extents
                .iter()
                .any(|v| !v.is_finite() || *v <= 0.)
            || config.collision_primitives.is_empty()
            || config.collision_primitives.iter().any(|p| !p.valid())
            || config.ground_probes.is_empty()
            || config.ground_probes.len() > 25
            || config.ground_probes.iter().any(|p| !p.is_finite())
            || config
                .local_inertia
                .iter()
                .any(|v| !v.is_finite() || *v <= 0.)
            || ![
                config.crank_rpm_ramp_upper,
                config.crank_ratio_boost,
                config.crank_reaction_factor,
            ]
            .iter()
            .all(|v| v.is_finite())
            || config.crank_rpm_ramp_upper <= self.powertrain.as_ref().unwrap().rpm_min
            || config.gear_efficiencies.len()
                < self.powertrain.as_ref().unwrap().forward_gears.len() + 2
            || config.gear_efficiencies.iter().any(|v| !v.is_finite())
            || config.engine_speed_divisor <= 0.
            || !config.engine_speed_divisor.is_finite()
            || config.tire_mix_samples.is_empty()
            || config.mapped_input.samples.is_empty()
            || config.forces.mass <= 0.
            || !config.forces.mass.is_finite()
        {
            return Err("invalid native handling dependencies".into());
        }
        launch::piecewise_curve(&config.rear_assist_curve, 0.)?;
        let orientation = Quat::from_rotation_y(self.spawn.yaw + std::f32::consts::PI);
        let reference_height = config.com.body_half_height
            + config.com.ride_offset_m[0].max(config.com.ride_offset_m[1]);
        let midpoint = Vec3::new(0., 0., (config.com.front_z + config.com.rear_z) * 0.5);
        let mut body = rb::NativeRigidBody {
            position: (self.spawn.position + Vec3::Y * reference_height - orientation * midpoint)
                .to_array(),
            velocity: [0.; 3],
            angular_velocity: [0.; 3],
            quaternion: orientation.to_array(),
            orientation: [0.; 16],
            world_inverse_inertia: [0.; 16],
            local_inertia: config.local_inertia,
            local_com_offset: config.initial_com,
            inverse_mass: 1. / config.forces.mass,
            forces: rb::NativeForceAccumulator::default(),
            awake: true,
        };
        body.refresh_orientation();
        let wheels = (0..4)
            .map(|i| wi::initialize_wheel(config.radius[i], i, config.minimum_radius))
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .map_err(|_| "wheel count")?;
        // 0x6aa020 adds the owner's ride-height delta to the wheel geometry.
        // Retain the original model's reference height for the render pivot.
        let mut forces = config.forces.clone();
        if let Some(tuning) = config.performance {
            for ride in &mut forces.ride_offset {
                *ride += tuning.ride_height * config.com.length_units;
            }
        }
        let force = NativeForcePath {
            config: forces,
            body,
            wheels,
            compression: [0.; 4],
            contacts: [su::WheelContactState::default(); 4],
            wheel_forces: [[0.; 3]; 4],
            grounded: [false; 4],
        };
        let idle = self.powertrain.as_ref().unwrap().rpm_min;
        let fallback_surface = config.surface;
        let native = NativePlayable {
            static_contacts: Vec::new(),
            settings: config,
            force,
            diagnostics: crate::native_diagnostics::BodyDiagnostics::default(),
            controls: controls::ControlState::default(),
            rear_assist: controls::RearAssistState::default(),
            launch: launch::LaunchState::default(),
            player_steering: PlayerSteeringHistory::new(),
            elapsed: 0.,
            rotations: [0.; 4],
            automatic: crate::native_automatic::AutomaticState::default(),
            transmission_mode: crate::native_manual::TransmissionMode::Automatic,
            display_rpm: idle, //6a0760 reset ->engine layout5c idle RPM.
            original_input_adapter: false,
            surfaces: [crate::native_ground::SurfaceState::new(
                crate::native_ground::SurfaceProfile {
                    key: 0x90a4d09a,
                    tire: fallback_surface,
                    hold_seconds: 0.,
                },
            ); 4],
            fresh_contacts: [false; 4],
            flat_tires: [false; 4],
            reservoir: Reservoir::full(),
            induction_spool: 0., //6a0760 initializes engine+90 and+98 to zero.
            crank: crank::CrankState {
                omega: idle * f32::from_bits(0x3dd67750),
                coupled_omega: 0.,
                prior_delta_rpm: 0.,
                clutch: power::ClutchTransition {
                    state: 0,
                    remaining: 0.,
                    duration: 0.,
                },
            },
        };
        self.native_spawn = Some(native.clone());
        self.native_handling = Some(native);
        Ok(())
    }

    pub fn native_forces_active(&self) -> bool {
        self.native_handling.is_some()
    }

    /// Grounded wheel footprints in the same order as State::wheel_rotations.
    /// ContactHit::point is a triangle vertex, so intersect the wheel's
    /// vertical line with that plane before checking road features.
    pub fn tire_footprints(&self) -> [Option<Vec3>; 4] {
        let Some(native) = &self.native_handling else { return [None; 4] };
        let body = &native.force.body;
        std::array::from_fn(|wheel| {
            let i = wheel ^ 1;
            if !native.force.grounded[i] || !native.fresh_contacts[i] { return None; }
            let hit = native.force.contacts[i].retained?;
            let n = Vec3::from(hit.normal);
            if n.y.abs() < 0.5 { return None; }
            let p = Vec3::from(body.position) + Vec3::from(rb::native_transform(
                native.settings.forces.wheel_positions[i], &body.orientation,
            ));
            Some(p + Vec3::Y * ((Vec3::from(hit.point) - p).dot(n) / n.y))
        })
    }

    pub fn puncture_tire(&mut self, wheel: usize) {
        if let Some(flat) = self.native_handling.as_mut()
            .and_then(|n| n.flat_tires.get_mut(wheel ^ 1)) {
            *flat = true;
        }
    }

    pub fn punctured_tires(&self) -> [bool; 4] {
        self.native_handling.as_ref().map_or([false; 4], |n| {
            std::array::from_fn(|i| n.flat_tires[i ^ 1])
        })
    }

    /// World position used by the original rigid-body interface. The public
    /// driving pose uses the ground-level axle midpoint for rendering.
    pub fn rigid_body_position(&self) -> Vec3 {
        self.native_handling.as_ref().map_or(self.state.position, |native| {
            Vec3::from_array(native.force.body.position)
        })
    }
    /// Initial heading setup for the existing route checker. Keeps both state
    /// representations aligned; normal driving changes orientation by torque.
    pub fn set_heading(&mut self, yaw: f32) -> Result<(), String> {
        if !yaw.is_finite() {
            return Err("nonfinite heading".into());
        }
        self.state.yaw = yaw;
        if let Some(native) = &mut self.native_handling {
            let rotation = Quat::from_rotation_y(yaw + std::f32::consts::PI);
            native.force.body.quaternion = rotation.to_array();
            native.force.body.refresh_orientation();
            native.force.body.position = (self.state.position
                + Vec3::Y * native.reference_height()
                - rotation * Vec3::from_array(native.axle_midpoint()))
            .to_array();
        }
        Ok(())
    }
    pub fn native_wheel_loads(&self) -> [f32; 4] {
        self.native_handling
            .as_ref()
            .map(|p| p.force.wheels.map(|w| w.normal_load))
            .unwrap_or([0.; 4])
    }
    /// Rotate the existing render-asset pivot offset with the native body.
    pub fn render_body_translation(&self, visual_lift: f32) -> Vec3 {
        if let Some(native) = &self.native_handling {
            let mut local = native.axle_midpoint();
            local[1] = visual_lift - native.reference_height();
            Vec3::from_array(native.force.body.position)
                + Vec3::from_array(rb::native_transform(local, &native.force.body.orientation))
        } else {
            self.state.position + Vec3::Y * visual_lift
        }
    }
    /// Native ordinals mapped to FL/FR/RL/RR for rendering.
    pub fn suspension_displacements(&self) -> [f32; 4] {
        self.native_handling
            .as_ref()
            .map(|n| {
                let delta = n.settings.performance.map_or(0., |p| p.ride_height * n.settings.com.length_units);
                [
                    n.force.compression[1],
                    n.force.compression[0],
                    n.force.compression[3],
                    n.force.compression[2],
                ].map(|x| x - delta)
            })
            .unwrap_or([0.; 4])
    }

    pub(crate) fn native_substep(
        &mut self,
        input: Input,
        dt: f32,
        world: &CollisionWorld,
        extra_accel_mps2: f32,
    ) {
        let mut native = self
            .native_handling
            .take()
            .expect("configured native force path");
        // Use the same contact frame as the wheel forces. The body pass consumes
        // and clears both together, so no boost leaks into a subsequent brake.
        if extra_accel_mps2 > 0. {
            let acceleration = pursuit_acceleration(
                input,
                self.state.gear,
                native.force.grounded,
                extra_accel_mps2,
            );
            if acceleration > 0. {
                let thrust = acceleration * native.force.config.mass;
                let body = &mut native.force.body;
                let force = rb::native_transform([0., 0., thrust], &body.orientation);
                body.forces.add_force_and_torque(force, [0.; 3]);
            }
        }
        let previous_body = native.force.body.clone();
        native.static_contacts.clear();
        native.diagnostics = crate::native_diagnostics::BodyDiagnostics {
            dt,
            integration_position_before: native.force.body.position,
            integration_velocity_before: native.force.body.velocity,
            integration_force_n: native.force.body.forces.force,
            integration_torque_nm: native.force.body.forces.torque,
            ..Default::default()
        };
        native.force.begin_body_step(dt);
        native.diagnostics.integrated_position = native.force.body.position;
        native.diagnostics.integrated_velocity = native.force.body.velocity;
        let (candidate, _) = native.render_pose();
        // Residency is geographic, not a requirement that all wheels touch ground.
        // Preserve the loaded-sector boundary while allowing vertical free motion.
        let delta = candidate - self.state.position;
        let samples = (delta.length() / 0.15).ceil().max(1.) as usize;
        let mut boundary = false;
        for sample in 1..=samples {
            let fraction = sample as f32 / samples as f32;
            let p = self.state.position + delta * fraction;
            boundary = !world.resident_at(p);
            if boundary {
                break;
            }
        }
        if boundary {
            native.force.body = previous_body;
            native.force.body.velocity = [0.; 3];
            native.force.body.angular_velocity = [0.; 3];
            native.force.body.forces = rb::NativeForceAccumulator::default();
            self.state.speed = 0.;
            self.state.velocity = Vec3::ZERO;
            self.state.angular_velocity = Vec3::ZERO;
            self.telemetry.boundary_blocked |= boundary;
            self.native_handling = Some(native);
            return;
        }
        let before = Vec3::from(previous_body.position);
        let after = Vec3::from(native.force.body.position);
        let half = Vec3::from(native.settings.collision_half_extents);
        // Include the remaining path length in every direction: an off-center
        // impulse can redirect this tick's motion towards a second obstacle.
        let shape_radius = native
            .settings
            .collision_primitives
            .iter()
            .map(|p| p.bounding_radius())
            .chain(native.settings.ground_probes.iter().map(|p| p.length()))
            .fold(half.length(), f32::max);
        let body = &native.force.body;
        let local_omega =
            Quat::from_array(body.quaternion).conjugate() * Vec3::from(body.angular_velocity);
        let angular_energy_twice = (local_omega * local_omega).dot(Vec3::from(body.local_inertia));
        let maximum_passive_speed = (Vec3::from(body.velocity).length_squared()
            + angular_energy_twice * body.inverse_mass)
            .sqrt();
        let redirected_reach = (maximum_passive_speed * dt).max(before.distance(after))
            + 2. * Vec3::from(body.local_com_offset).length();
        let radius = Vec3::splat(shape_radius + redirected_reach + 0.02);
        let candidates =
            world.static_triangles_near(before.min(after) - radius, before.max(after) + radius);
        let (terrain, obstacles): (Vec<_>, Vec<_>) = candidates
            .into_iter()
            .partition(|source| source.owner.is_none() && source.triangle_id & 0x8000_0000 == 0);
        native.static_contacts = crate::static_collision::resolve_world(
            &mut native.force.body,
            &previous_body,
            &native.settings.collision_primitives,
            half,
            &obstacles,
            dt,
        );
        native
            .static_contacts
            .extend(crate::static_collision::resolve_ground(
                &mut native.force.body,
                half,
                &native.settings.ground_probes,
                &terrain,
                dt,
            ));
        self.telemetry.collided |= !native.static_contacts.is_empty();
        let (candidate, visual_rotation) = native.render_pose();
        let (yaw, pitch, roll) = visual_rotation.to_euler(EulerRot::YXZ);
        self.state.position = candidate;
        self.state.yaw += (yaw - self.state.yaw + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        self.state.pitch = pitch;
        self.state.roll = roll;
        let matrix = native.force.body.orientation;
        let local = |v: [f32; 3], row: usize| {
            v.iter()
                .enumerate()
                .map(|(i, x)| x * matrix[row * 4 + i])
                .sum::<f32>()
        };
        let velocity = native.force.body.velocity;
        let local_velocity = [local(velocity, 0), local(velocity, 1), local(velocity, 2)];
        self.state.speed = local_velocity[2];
        self.state.velocity = Vec3::from_array(velocity);
        self.state.angular_velocity = Vec3::from_array(native.force.body.angular_velocity);
        native.elapsed += dt;
        let steering_turns = if native.settings.ai_steering {
            input.steer * native.settings.ai_steering_lock_turns()
        } else {
            native
                .player_steering
                .step_context(
                    PlayerSteeringContext {
                        raw_input: input.steer,
                        forward_velocity: local_velocity[2],
                        throttle: input.throttle.abs(),
                        brake: input.brake,
                        handbrake: f32::from(u8::from(input.handbrake)),
                        dt,
                        rear_slip_turns: [
                            native.force.wheels[2].slip_angle,
                            native.force.wheels[3].slip_angle,
                        ],
                        owner_modifier: native.settings.performance.map(|p| p.steering),
                        // Reset68df60 and the ordinary no-event loop preserve zero.
                        transient_remaining: 0.,
                        transient_curve_output: None,
                        transient_blend: 0.,
                    },
                    native.settings.player_steering,
                    native.elapsed,
                )
                .expect("verified player steering dependencies")
                .turns
        };
        self.state.steering_angle = steering_turns * std::f32::consts::TAU;
        let (wheelbase, track) = self
            .steering_dimensions
            .expect("configured native steering dimensions");
        let pair = crate::native::steering_angles(steering_turns, wheelbase, track)
            .expect("verified per-wheel steering split");
        self.state.front_steering = [pair[1], pair[0]];
        let previous_contacts = native.force.grounded.iter().filter(|v| **v).count();
        native.force.body.local_com_offset = su::suspension_center_of_mass(
            &native.settings.com, previous_contacts, 0.,
            native.settings.performance.map_or(0., |p| p.ride_height),
        );
        let engine = self.powertrain.as_ref().unwrap();
        let dynamics = self.powertrain_dynamics.as_ref().unwrap();
        // 0x6af7b8 queries nitrous before shift dispatch. 0x691d40 applies
        // its result to the induction-adjusted crank torque, before the clutch.
        let nitrous = native.settings.performance.and_then(|p| p.nitrous).map_or(1., |kit| {
            native.reservoir.step(kit, input, self.state.gear, self.state.speed, dt)
        });
        // 692c50 induction precedes 6af670 gear dispatch in the native loop.
        let prior_shifting = native.automatic.shift_remaining > 0.;
        // 6af670 dispatches the PREVIOUS crank candidate before stepping timers.
        // Direction selection remains an explicit host input adapter.
        let desired_reverse = if input.throttle != 0. {
            input.throttle < 0.
        } else {
            self.state.gear < 0
        };
        let mut ordinal = if self.state.gear < 0 {
            0
        } else {
            (self.state.gear + 1) as usize
        };
        let direction_target = if native.original_input_adapter {
            ordinal
        } else if desired_reverse {
            0
        } else if ordinal == 0 {
            2
        } else {
            ordinal
        };
        if direction_target != ordinal
            && native.settings.automatic.change(
                &mut native.automatic,
                ordinal,
                direction_target,
                &mut native.crank.clutch,
            )
        {
            ordinal = direction_target;
        }
        if let Some(target) = (native.transmission_mode
            == crate::native_manual::TransmissionMode::Automatic)
            .then(|| {
                native.settings.automatic.target(
                    &native.automatic,
                    ordinal,
                    native.crank.coupled_omega * 9.549296,
                    input.throttle.abs(),
                    native.force.grounded,
                    native.surfaces.map(|s| s.profile.tire.lateral),
                )
            })
            .flatten()
        {
            if native.settings.automatic.change(
                &mut native.automatic,
                ordinal,
                target,
                &mut native.crank.clutch,
            ) {
                ordinal = target;
            }
        }
        native.automatic.step_timers(dt, input.throttle.abs());
        let reverse = ordinal == 0;
        self.state.gear = if reverse { -1 } else { ordinal as i32 - 1 };
        let ratio = native.settings.automatic.ratios[ordinal];
        let rpm = native.crank.omega * 9.549296;
        let boost = native
            .settings
            .induction
            .step(
                &mut native.induction_spool,
                rpm,
                engine.rpm_min,
                engine.rpm_limit,
                input.throttle.abs(),
                prior_shifting,
                dt,
            )
            .expect("verified ordinary induction context");
        let positive = ((1. + boost as f64) * engine.torque_nm_at(rpm) as f64) as f32 * nitrous;
        let output = crank::step(
            &mut native.crank,
            crank::CrankInput {
                dt,
                gear: if reverse {
                    0
                } else {
                    (self.state.gear + 1) as u32
                },
                throttle: input.throttle.abs(),
                idle_rpm: engine.rpm_min,
                limiter_rpm: engine.rpm_limit,
                rpm_ramp_upper: native.settings.crank_rpm_ramp_upper,
                positive_torque_nm: positive,
                drag_torque_nm: dynamics
                    .engine_drag_nm(positive, rpm)
                    .expect("verified drag"),
                gear_ratio: ratio,
                final_drive: engine.final_drive,
                rotational_divisor: power::engine_rotational_divisor(
                    dynamics.rotational_scale,
                    ordinal == 1, //6af7f2..6af821: neutral uses the recovered0.35 scalar.
                )
                .expect("verified divisor"),
                front_drive_fraction: native.settings.front_drive_share,
                gear_efficiency: crank::gear_efficiency(
                    &native.settings.gear_efficiencies,
                    if reverse {
                        0
                    } else {
                        (self.state.gear + 1) as u32
                    },
                )
                .expect("validated original gear efficiency ordinal"),
                ratio_boost: native.settings.crank_ratio_boost,
                reaction_factor: native.settings.crank_reaction_factor,
                scale_ratio_boost_by_clutch: native.automatic.shift_remaining > 0.,
                wheel_omega: std::array::from_fn(|i| native.force.wheels[i].omega),
                wheel_contact: native.force.grounded,
                surface_lateral: native.surfaces.map(|s| s.profile.tire.lateral),
                owner_speed: self.state.speed,
            },
        )
        .expect("validated original crank dependencies");
        //6b0088 display output is stored separately before candidate generation.
        native.display_rpm = crate::native_rpm_display::step(
            native.automatic.shift_remaining > 0. || native.crank.clutch.state == 2,
            ordinal,
            dt,
            native.display_rpm,
            output.engine_rpm,
            (native.force.grounded.iter().filter(|g| **g).count() as f32 * 0.25).max(0.25),
        )
        .expect("verified ordinary display RPM context");
        // 6b0094: candidate uses post-crank coupled-wheel RPM, only fully coupled.
        native.automatic.candidate = if native.crank.clutch.state == 0 {
            native.settings.automatic.candidate(
                ordinal,
                native.crank.coupled_omega * 9.549296,
                input.throttle.abs(),
            )
        } else {
            0
        };
        self.state.engine_rpm = output.engine_rpm;
        for (wheel, omega) in native.force.wheels.iter_mut().zip(output.wheel_omega) {
            wheel.omega = omega;
        }
        let torque = output.shaft_torque_nm;
        native.diagnostics.shaft_torque_nm = torque;
        native.diagnostics.net_engine_torque_nm = output.net_engine_nm;
        native.diagnostics.engine_accel = output.engine_accel;
        native.diagnostics.effective_ratio = output.effective_ratio;
        let speed = Vec3::from_array(velocity).length();
        let mode_cc = if self.state.gear < 0 {
            0
        } else {
            (self.state.gear + 1) as u16
        };
        let modifiers = wi::wheel_step_modifiers(wi::WheelStepContext {
            speed_magnitude: speed,
            mode_c8: native.settings.mode_c8,
            mode_cc,
            transient_blend: 0.,
            context_flags: 0,
            owner_effect: 0.,
        })
        .expect("verified ordinary input context");
        for wheel in &mut native.force.wheels {
            wi::begin_wheel_step(
                wheel,
                modifiers.slip_threshold,
                modifiers.curve_multiplier,
                modifiers.friction_multiplier,
                modifiers.lateral_coupling,
            )
            .expect("finite native wheel modifiers");
        }
        let force_before_aero = native.force.body.forces.force;
        let aero_forces = aero::accumulate(
            &mut native.force.body,
            &native.settings.aero,
            aero::AeroInput {
                throttle: input.throttle.abs(),
                grounded_fraction: previous_contacts as f32
                    * native.settings.forces.quarter_mass_scale,
                drag_scale: 1.,
                downforce_scale: if native.settings.mode_c8 == 1 {
                    1.5
                } else {
                    1.
                },
                owner_bonus: native.settings.performance.map_or(0., |p| p.aerodynamics),
                front_z: native.settings.com.front_z,
                rear_z: native.settings.com.rear_z,
            },
        );
        native.diagnostics.aero_force_n =
            std::array::from_fn(|i| native.force.body.forces.force[i] - force_before_aero[i]);
        native.diagnostics.aero_drag_n = aero_forces.drag;
        native.diagnostics.aero_downforce_n = aero_forces.downforce;
        // Exact native order: allocation precedes current control modulation.
        let mut differential = std::array::from_fn(|i| {
            let w = native.force.wheels[i];
            diff::DifferentialWheel {
                angular_speed: w.omega,
                contact_load: native.force.compression[i],
                locked: w.locked,
                drive_torque: w.drive_torque,
                tire_factor: w.friction_multiplier,
                feedback_f0: w.slip_velocity,
                feedback_130: w.lateral_velocity,
            }
        });
        diff::allocate(
            diff::TorqueAllocation {
                engine_torque: torque,
                front_bias: native.settings.front_drive_share,
                differential: native.settings.differential,
                transient_flags: native.launch.flags,
                transient_scale: native.launch.scale,
                context_40: local_velocity[0],
                context_48: local_velocity[2],
                steering: input.steer,
            },
            &mut differential,
            &native.settings.forces.angle_table,
        )
        .expect("finite drivetrain inputs");
        for (wheel, d) in native.force.wheels.iter_mut().zip(differential) {
            wheel.drive_torque = d.drive_torque;
            wheel.friction_multiplier = d.tire_factor;
        }
        let slip = if local_velocity[2] >= 1. {
            ti::original_slip_angle_turns(
                local_velocity[0],
                local_velocity[2],
                &native.settings.forces.angle_table,
            )
        } else {
            0.
        };
        let context = controls::ControlContext {
            dt,
            throttle: input.throttle.abs(),
            brake: input.brake,
            handbrake: f32::from(u8::from(input.handbrake)),
            steering: input.steer,
            forward_velocity: local_velocity[2],
            speed_magnitude: speed,
            body_slip_turns: slip,
            orientation_24: matrix[9],
            mode_c8: native.settings.mode_c8,
            mode_cc,
            flags: 0,
            forced_brake_mask: 0,
            damage_factor: 1.,
            gameplay_grip_factor: 1.,
        };
        let mean = native.player_steering.input_history.mean();
        let mix = controls::rear_tire_mix(
            &native.settings.tire_mix_samples,
            speed,
            Some(native.settings.engine_speed_divisor),
        )
        .expect("verified tire-mix dependencies");
        let modulation = controls::modulate_wheel_inputs(
            &mut native.force.wheels,
            &mut native.controls,
            context,
            &native.settings.controls,
            native.settings.performance.map(|p| controls::OwnerControlModifiers {
                brake_bias: p.brakes,
                lateral_longitudinal_bias: p.handling,
            }),
            native.settings.front_drive_share,
            mix,
            false,
        )
        .expect("finite native wheel controls");
        if native.settings.launch_assist && modulation.launch_state_update_required {
            launch::update_launch(
                &mut native.launch,
                launch::LaunchInput {
                    dt,
                    forward_mph: local_velocity[2] * native.settings.controls.forward_to_mph,
                    largest_positive_slip: modulation.largest_positive_slip,
                    largest_slip_wheel: modulation.largest_slip_wheel,
                    body_slip_turns: slip,
                },
            )
            .expect("finite native launch state");
        } else {
            native.launch = launch::LaunchState::default();
        }
        let angular_y = local(native.force.body.angular_velocity, 1);
        let assist = controls::update_rear_assist(
            &mut native.rear_assist,
            controls::RearAssistInput {
                control: context,
                angular_context_94: angular_y,
                input_history_mean: mean,
                transient_blend: 0.,
                contacted_wheels: previous_contacts as u32,
                owner_callback_available: false,
            },
        )
        .expect("finite native rear-assist state");
        native.controls.grip_assist_amount = native.rear_assist.amount;
        if let Some(capacity) = assist.rear_capacity {
            native.force.wheels[2].capacity_multiplier = capacity;
            native.force.wheels[3].capacity_multiplier = capacity;
        }
        if assist.body_impulse_required {
            let torque = launch::rear_assist_torque(
                [matrix[4], matrix[5], matrix[6]],
                native.settings.local_inertia[1],
                native.rear_assist.amount,
                angular_y,
                &native.settings.rear_assist_curve,
                assist.body_curve_argument,
            )
            .expect("verified restoring curve");
            native.force.body.forces.add_torque(torque);
        }
        let inputs = std::array::from_fn(|i| {
            let offset = rb::native_transform(native.settings.forces.wheel_positions[i], &matrix);
            let point = Vec3::from_array(std::array::from_fn(|j| {
                native.force.body.position[j] + offset[j]
            }));
            let velocity = su::wheel_point_velocity(
                offset,
                rb::native_transform(native.force.body.local_com_offset, &matrix),
                native.force.body.angular_velocity,
                native.force.body.velocity,
            );
            // Recovered 671530 extent; spatial candidate selection remains the
            // bounded host adapter. The body half-height caps upward query reach.
            let extent = su::contact_query_extent(
                velocity,
                dt,
                native.settings.radius[i],
                native.settings.com.body_half_height,
            );
            // 778f80 alternate segment lower endpoint uses 8b5c98 = 750m.
            // Applying that reach to this static-strip adapter is a host choice;
            // ordinary 76c9b0 has different candidate acceptance. This is query
            // reach, not suspension travel or forced support.
            let selected = world.ground_contact_with_surface(point, extent, 750.);
            native.fresh_contacts[i] = selected.is_some();
            // Finite-domain HOST policy: an unavailable triangle cannot supply
            // an infinite cached support plane across a real gap. Native 789cc0
            // permits fallback (671530 passes literal true), but its outer cache
            // lifetime is not recovered. Keep this invalidation at the world
            // adapter boundary, not in the native suspension/landing kernel.
            // A missed seam may therefore lose support sooner than the original.
            if selected.is_none() {
                native.force.contacts[i].retained = None;
            }
            let fallback = crate::native_ground::SurfaceProfile {
                key: 0x90a4d09a,
                tire: native.settings.surface,
                hold_seconds: 0.,
            };
            native.surfaces[i].update(dt, selected.and_then(|c| c.1).unwrap_or(fallback));
            let contact = selected.map(|c| c.0);
            let angle = if i < 2 {
                self.state.front_steering[1 - i]
            } else {
                0.
            };
            let forward = rb::native_transform([angle.sin(), 0., angle.cos()], &matrix);
            // Gameplay tuning, applied once to the current surface sample.
            // Leave the native surface cache, brakes and suspension intact.
            let mut surface = native.surfaces[i].profile.tire;
            if native.flat_tires[i] {
                surface.longitudinal *= 0.22;
                surface.lateral *= 0.18;
                surface.spin_damping *= 2.;
            }
            WheelForceInput {
                contact,
                forward,
                surface,
            }
        });
        native.force.accumulate_wheel_forces(dt, inputs);
        let mut wheel_speeds = native.force.wheels.map(|w| w.omega);
        let current_omega = native.force.body.angular_velocity;
        native.diagnostics.velocity_before_stop = native.force.body.velocity;
        native.diagnostics.next_force_before_stop_n = native.force.body.forces.force;
        native.diagnostics.next_torque_before_stop_nm = native.force.body.forces.torque;
        native.diagnostics.stop_action = native.force.body.apply_native_stop(
            &rb::NativeStopContext {
                matrix,
                local_velocity,
                input_4c: input.throttle.abs(),
                brake_5c: input.brake,
                motion_60: current_omega,
                brake_7c: f32::from(u8::from(input.handbrake)),
                local_angular_velocity: [
                    local(current_omega, 0),
                    local(current_omega, 1),
                    local(current_omega, 2),
                ],
                speed_bc: speed,
                flags_c4: 0,
                contact_count: native.force.grounded.iter().filter(|v| **v).count(),
                body_flags_0c: false, //Host proxy collision has no native body collision flags.
            },
            &mut wheel_speeds,
        );
        native.diagnostics.velocity_after_stop = native.force.body.velocity;
        native.diagnostics.next_force_n = native.force.body.forces.force;
        native.diagnostics.next_torque_nm = native.force.body.forces.torque;
        native.diagnostics.awake = native.force.body.awake;
        for (wheel, omega) in native.force.wheels.iter_mut().zip(wheel_speeds) {
            wheel.omega = omega;
        }
        self.state.velocity = Vec3::from_array(native.force.body.velocity);
        self.state.angular_velocity = Vec3::from_array(native.force.body.angular_velocity);
        self.state.speed = local(native.force.body.velocity, 2);
        self.telemetry.grounded = native.force.grounded.iter().any(|v| *v);
        let (position, _) = native.render_pose();
        self.state.position = position;
        for i in 0..4 {
            native.rotations[i] =
                (native.rotations[i] + native.force.wheels[i].omega * dt) % std::f32::consts::TAU;
        }
        self.state.wheel_rotations = [
            native.rotations[1],
            native.rotations[0],
            native.rotations[3],
            native.rotations[2],
        ];
        self.state.wheel_rotation = self.state.wheel_rotations[0];
        self.native_handling = Some(native);
    }
}

impl Vehicle {
    /// Diagnostic fixture reset at an explicitly selected road pose. This resets
    /// the existing native configuration with zero velocity; it is not used by
    /// playable contact or landing handling.
    pub fn diagnostic_place_native(&mut self, position: Vec3, yaw: f32) -> Result<(), String> {
        if !position.is_finite() || !yaw.is_finite() {
            return Err("invalid diagnostic pose".into());
        }
        let config = self
            .native_handling
            .as_ref()
            .ok_or("native handling missing")?
            .settings
            .clone();
        self.spawn.position = position;
        self.spawn.yaw = yaw;
        self.spawn.pitch = 0.;
        self.spawn.roll = 0.;
        self.spawn.velocity = Vec3::ZERO;
        self.spawn.angular_velocity = Vec3::ZERO;
        self.spawn.speed = 0.;
        self.state = self.spawn;
        self.configure_native_handling(config)
    }

    /// Explicit scenario initial condition; never used by normal collision response.
    pub fn diagnostic_initial_motion(
        &mut self,
        velocity: Vec3,
        angular_velocity: Vec3,
    ) -> Result<(), String> {
        if !velocity.is_finite() || !angular_velocity.is_finite() {
            return Err("invalid diagnostic motion".into());
        }
        let native = self
            .native_handling
            .as_mut()
            .ok_or("native handling missing")?;
        native.force.body.velocity = velocity.to_array();
        native.force.body.angular_velocity = angular_velocity.to_array();
        self.state.velocity = velocity;
        self.state.angular_velocity = angular_velocity;
        self.state.speed = velocity.dot(crate::forward(self.state.yaw));
        Ok(())
    }
}
impl Vehicle {
    pub fn vehicle_contact_shapes(&self) -> &[crate::static_collision::Primitive] {
        self.native_handling
            .as_ref()
            .map_or(&[], |native| &native.settings.collision_primitives)
    }

    pub fn publish_vehicle_contact(&mut self, body: rb::NativeRigidBody) {
        let Some(native) = &mut self.native_handling else {
            return;
        };
        native.force.body = body;
        let (position, rotation) = native.render_pose();
        let (yaw, pitch, roll) = rotation.to_euler(EulerRot::YXZ);
        self.state.position = position;
        self.state.yaw += (yaw - self.state.yaw + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        self.state.pitch = pitch;
        self.state.roll = roll;
        self.state.velocity = native.force.body.velocity.into();
        self.state.angular_velocity = native.force.body.angular_velocity.into();
        self.state.speed = self.state.velocity.dot(rotation * -Vec3::Z);
        self.telemetry.collided = true;
    }

    pub fn scenario_initial_speed(&mut self, speed: f32) -> Result<(), String> {
        self.diagnostic_initial_motion(crate::forward(self.state.yaw) * speed, Vec3::ZERO)?;
        self.spawn = self.state;
        self.native_spawn = self.native_handling.clone();
        Ok(())
    }
}

impl Vehicle {
    pub fn vehicle_contact_response(&self) -> crate::dynamic_props::CollisionResponse {
        self.native_handling
            .as_ref()
            .map_or_else(Default::default, |native| {
                native.settings.prop_collision_response
            })
    }
}

fn pursuit_acceleration(input: Input, gear: i32, grounded: [bool; 4], requested: f32) -> f32 {
    if gear > 0 && input.throttle > 0. && input.brake == 0. && !input.handbrake
        && grounded.contains(&true) && requested.is_finite()
    {
        requested.clamp(0., 30.) * input.throttle
    } else {
        0.
    }
}

#[test]
fn pursuit_assist_is_bounded_and_requires_forward_traction() {
    let gas = Input { throttle: 0.5, ..Input::default() };
    let road = [true; 4];
    assert_eq!(pursuit_acceleration(gas, 2, road, 8.), 4.);
    assert_eq!(pursuit_acceleration(gas, 1, road, 100.), 15.);
    for disabled in [0., -5., f32::NAN, f32::INFINITY] {
        assert_eq!(pursuit_acceleration(gas, 1, road, disabled), 0.);
    }
    for gear in [-1, 0] {
        assert_eq!(pursuit_acceleration(gas, gear, road, 10.), 0.);
    }
    assert_eq!(pursuit_acceleration(gas, 1, [false; 4], 10.), 0.);
    for input in [
        Input::default(),
        Input { throttle: -1., ..gas },
        Input { brake: 0.1, ..gas },
        Input { handbrake: true, ..gas },
    ] {
        assert_eq!(pursuit_acceleration(input, 1, road, 10.), 0.);
    }
}
