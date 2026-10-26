//! Recovered contact -> suspension -> tire -> body caller boundary.
//! World queries, material selection and drivetrain inputs remain explicit.
use crate::{native_rigidbody as rb, native_suspension as su, native_tire as ti};

#[derive(Clone, Debug)]
pub struct ForcePathConfig {
    pub mass: f32,
    pub wheel_positions: [[f32; 3]; 4],
    pub suspension: [su::SuspensionParams; 2],
    pub ride_offset: [f32; 2],
    pub max_travel: [f32; 2],
    pub anti_roll: [f32; 2],
    pub tires: [ti::TireParams; 2],
    pub globals: ti::TireGlobals,
    pub curves: [ti::TireCurve; 7],
    pub angle_table: [u16; 257],
    pub gravity: f32,
    pub velocity_epsilon: f32,
    pub quarter_mass_scale: f32,
    pub yaw_scale: f32,
    pub context_class_is_one: bool,
    pub class_one_yaw_scale: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct WheelForceInput {
    pub contact: Option<su::ContactHit>,
    pub forward: [f32; 3],
    pub surface: ti::TireSurface,
}

#[derive(Clone, Debug)]
pub struct NativeForcePath {
    pub config: ForcePathConfig,
    pub body: rb::NativeRigidBody,
    pub wheels: [ti::NativeTireState; 4],
    pub compression: [f32; 4],
    pub contacts: [su::WheelContactState; 4],
    pub wheel_forces: [[f32; 3]; 4],
    pub grounded: [bool; 4],
}

impl NativeForcePath {
    /// Original external body pass 0x6a7050: integrate the previously
    /// accumulated forces, clear them, then seed gravity for the next pass.
    /// Callers query contacts at this resulting pose, not the old pose.
    pub fn begin_body_step(&mut self, dt: f32) {
        assert!(dt > 0. && dt.is_finite());
        self.body.integrate(dt);
        self.body.forces = rb::NativeForceAccumulator::default();
        self.body.forces.force[1] = -self.config.gravity * self.config.mass;
    }

    /// Ordinary contact-force portion of 0x6aa020. Wheel torque, brakes and
    /// per-step grip modifiers must be assigned before calling this routine.
    /// Spatial geometry is supplied by an explicitly declared host adapter.
    pub fn accumulate_wheel_forces(&mut self, dt: f32, inputs: [WheelForceInput; 4]) {
        assert!(dt > 0. && dt.is_finite());
        let matrix = self.body.orientation;
        let up = [matrix[4], matrix[5], matrix[6]];
        let com = rb::native_transform(self.body.local_com_offset, &matrix);
        let previous = self.compression;
        let previously_contacted = self.grounded.iter().any(|v| *v);
        let mut anti_roll = [0.; 4];
        for axle in 0..2 {
            let pair = su::axle_anti_roll(
                previous[axle * 2],
                previous[axle * 2 + 1],
                self.config.anti_roll[axle],
            );
            anti_roll[axle * 2..axle * 2 + 2].copy_from_slice(&pair);
        }
        let speed = self.body.velocity.iter().map(|v| v * v).sum::<f32>().sqrt();
        let mut correction = 0.0;
        let mut forces = rb::NativeForceAccumulator::default();
        for (index, input) in inputs.into_iter().enumerate() {
            let axle = index >> 1;
            let offset = rb::native_transform(self.config.wheel_positions[index], &matrix);
            let center = std::array::from_fn(|i| self.body.position[i] + offset[i]);
            let velocity = su::wheel_point_velocity(
                offset,
                com,
                self.body.angular_velocity,
                self.body.velocity,
            );
            let plane = su::triangle_contact_adapter(
                &mut self.contacts[index],
                input.contact,
                center,
                // 6716cc: fifth argument is literal fallback consent. Prior
                // compression gates cached triangle reuse, not this fallback.
                true,
            );
            let geometry = su::contact_geometry(
                plane,
                up,
                input.forward,
                self.config.ride_offset[axle],
                self.config.max_travel[axle],
                previous[index],
                correction,
            );
            correction = geometry.penetration_correction;
            self.compression[index] = geometry.compression;
            self.grounded[index] = geometry.active;
            if !geometry.active {
                ti::update_unloaded_wheel(
                    &mut self.wheels[index],
                    &self.config.tires[axle],
                    &self.config.globals,
                    dt,
                );
                self.wheel_forces[index] = [0.; 3];
                continue;
            }
            let spring = su::suspension_force(
                &self.config.suspension[axle],
                geometry.compression,
                previous[index],
                dt,
                anti_roll[index],
                self.config.mass,
                self.config.velocity_epsilon,
            );
            let dot = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
            // Native wheel lateral velocity is projected on contact normal
            // crossed with steering direction, not the body's global X velocity.
            let lateral = dot(geometry.lateral_axis, velocity);
            let longitudinal = dot(input.forward, velocity);
            let angle = ti::original_slip_angle_turns(
                lateral,
                longitudinal.abs(),
                &self.config.angle_table,
            );
            let tire = ti::update_loaded_wheel(
                &mut self.wheels[index],
                &self.config.tires[axle],
                &self.config.globals,
                &input.surface,
                &self.config.curves,
                ti::TireInput {
                    lateral_velocity: lateral,
                    longitudinal_velocity: longitudinal,
                    vehicle_speed: speed,
                    normal_load: spring.total * geometry.tire_load_factor,
                    dt,
                    slip_angle_turns: angle,
                },
            );
            let force = su::compose_wheel_force(
                &geometry,
                up,
                spring.total,
                tire.lateral,
                tire.longitudinal,
                lateral,
                self.config.mass,
                dt,
                self.config.quarter_mass_scale,
            );
            self.wheel_forces[index] = force;
            let local_point = su::suspension_application_point(
                self.config.wheel_positions[index],
                geometry.compression,
                self.config.ride_offset[axle],
            );
            let point = rb::native_transform(local_point, &matrix);
            let arm = std::array::from_fn(|i| point[i] - com[i]);
            forces.add_force_and_torque(force, su::wheel_force_moment(arm, force));
        }
        forces.torque = su::scale_yaw_moment(
            forces.torque,
            up,
            self.config.yaw_scale,
            self.config.context_class_is_one,
            self.config.class_one_yaw_scale,
        );
        self.body
            .forces
            .add_force_and_torque(forces.force, forces.torque);
        // Native caller raises world Y by the maximum wheel penetration;
        // it does not add four corrections or move along the triangle normal.
        self.body.position[1] += correction.max(0.);
        // 6aaeaa..6aaf31: first contact after an airborne step halves local
        // angular Y/Z, then writes the transformed world angular velocity.
        if !previously_contacted && self.grounded.iter().any(|v| *v) {
            let mut omega = std::array::from_fn::<_, 3, _>(|row| {
                (0..3)
                    .map(|i| self.body.angular_velocity[i] * matrix[row * 4 + i])
                    .sum::<f32>()
            });
            omega[1] *= self.config.globals.torque_filter; //same original global8933d4=.5
            omega[2] *= self.config.globals.torque_filter;
            self.body.angular_velocity = rb::native_transform(omega, &matrix);
        }
    }
}
