//! Read-only native physics state for reproducible handling comparisons.
//! Original wheel ordinals are preserved; no values are synthesized for visuals.
use crate::{native_rigidbody as rb, native_suspension as su, Vehicle};

#[derive(Clone, Copy, Debug)]
pub struct WheelDiagnostics {
    pub omega_rad_s: f32,
    pub radius_m: f32,
    pub angular_acceleration_rad_s2: f32,
    pub drive_torque_nm: f32,
    pub other_torque_nm: f32,
    pub filtered_torque_nm: f32,
    pub slip_velocity_mps: f32,
    pub lateral_velocity_mps: f32,
    pub last_longitudinal_velocity_mps: f32,
    pub grip_ratio: f32,
    pub normal_load_n: f32,
    pub compression_m: f32,
    pub longitudinal_force_n: f32,
    pub lateral_force_n: f32,
    pub friction_multiplier: f32,
    pub capacity_multiplier: f32,
    pub slip_threshold_mps: f32,
    pub brake_input: f32,
    pub handbrake_input: f32,
    pub brake_torque_nm: f32,
    pub handbrake_torque_nm: f32,
    pub contact_normal: Option<[f32; 3]>,
    /// Selected triangle vertex zero, formerly exposed as contact_point.
    pub contact_plane_vertex: Option<[f32; 3]>,
    /// Derived vertical intersection below/above the current wheel query anchor.
    /// This is a plane intersection, not a measured native contact patch or a
    /// guarantee that the point is inside the selected triangle.
    pub contact_point: Option<[f32; 3]>,
    pub query_anchor: [f32; 3],
    /// dot(plane_vertex - query_anchor, normal), at the current body pose.
    /// Includes any post-query native penetration correction already applied.
    pub signed_contact_distance_m: Option<f32>,
    /// Current rigid-body velocity at the query anchor, including rotation/COM.
    pub wheel_point_velocity_mps: [f32; 3],
    /// Available plane validity, including native retained-plane fallback.
    pub contact_valid: bool,
    /// Fresh spatial-query validity before native retained-plane fallback.
    pub query_valid: Option<bool>,
    /// Active surface collection key; a failed lookup explicitly uses fallback.
    pub surface_material_id: Option<u32>,
    pub world_force_n: [f32; 3],
    pub locked: bool,
    pub grounded: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct CrankDiagnostics {
    pub clutch_state: u32,
    pub clutch_remaining: f32,
    pub clutch_duration: f32,
    pub engine_omega: f32,
    pub coupled_omega: f32,
    pub prior_delta_rpm: f32,
    pub launch_flags: u32,
    pub launch_scale: f32,
    pub induction_spool: f32,
    pub automatic_candidate: u32,
    pub shift_remaining: f32,
    pub manual_shift_lockout: f32,
}

impl Vehicle {
    /// Snapshot for controlled collision diagnostics; cannot mutate live handling.
    pub fn diagnostic_native_body(&self) -> Option<rb::NativeRigidBody> {
        self.native_handling.as_ref().map(|n| n.force.body.clone())
    }

    pub fn diagnostic_collision_response(&self) -> Option<crate::dynamic_props::CollisionResponse> {
        self.native_handling
            .as_ref()
            .map(|n| n.settings.prop_collision_response)
    }

    pub fn native_wheel_diagnostics(&self) -> Option<[WheelDiagnostics; 4]> {
        let native = self.native_handling.as_ref()?;
        Some(std::array::from_fn(|i| {
            let w = native.force.wheels[i];
            let body = &native.force.body;
            let offset =
                rb::native_transform(native.force.config.wheel_positions[i], &body.orientation);
            let query_anchor = std::array::from_fn(|axis| body.position[axis] + offset[axis]);
            let com = rb::native_transform(body.local_com_offset, &body.orientation);
            let contact = native.force.contacts[i].retained;
            let signed_distance = contact.map(|plane| {
                (0..3)
                    .map(|axis| (plane.point[axis] - query_anchor[axis]) * plane.normal[axis])
                    .sum::<f32>()
            });
            let contact_point = contact.zip(signed_distance).and_then(|(plane, distance)| {
                if plane.normal[1] == 0.0 {
                    return None;
                }
                let mut point = query_anchor;
                point[1] += distance / plane.normal[1];
                point.iter().all(|v| v.is_finite()).then_some(point)
            });
            WheelDiagnostics {
                omega_rad_s: w.omega,
                radius_m: w.radius,
                angular_acceleration_rad_s2: w.accel,
                drive_torque_nm: w.drive_torque,
                other_torque_nm: w.other_torque,
                filtered_torque_nm: w.filtered_torque,
                slip_velocity_mps: w.slip_velocity,
                lateral_velocity_mps: w.lateral_velocity,
                last_longitudinal_velocity_mps: w.last_long_speed,
                grip_ratio: w.grip_ratio,
                normal_load_n: w.normal_load,
                compression_m: native.force.compression[i],
                longitudinal_force_n: w.longitudinal_force,
                lateral_force_n: w.lateral_force,
                friction_multiplier: w.friction_multiplier,
                capacity_multiplier: w.capacity_multiplier,
                slip_threshold_mps: w.slip_threshold,
                brake_input: w.brake,
                handbrake_input: w.handbrake,
                brake_torque_nm: native.force.config.tires[i >> 1].brake_torque
                    * native.force.config.globals.brake_units
                    * native.force.config.globals.brake_scale
                    * w.brake,
                handbrake_torque_nm: native.force.config.tires[i >> 1].handbrake_torque
                    * native.force.config.globals.brake_units
                    * native.force.config.globals.handbrake_scale
                    * w.handbrake,
                contact_normal: contact.map(|c| c.normal),
                contact_plane_vertex: contact.map(|c| c.point),
                contact_point,
                query_anchor,
                signed_contact_distance_m: signed_distance,
                wheel_point_velocity_mps: su::wheel_point_velocity(
                    offset,
                    com,
                    body.angular_velocity,
                    body.velocity,
                ),
                contact_valid: contact.is_some(),
                query_valid: Some(native.fresh_contacts[i]),
                surface_material_id: Some(native.surfaces[i].profile.key),
                world_force_n: native.force.wheel_forces[i],
                locked: w.locked,
                grounded: native.force.grounded[i],
            }
        }))
    }
}

/// Captured phase boundaries: forces entering integration belong to the prior
/// tick; accumulated forces are for the next tick. No diagnostics alter state.
#[derive(Clone, Copy, Debug, Default)]
pub struct BodyDiagnostics {
    pub dt: f32,
    pub integration_position_before: [f32; 3],
    pub integration_velocity_before: [f32; 3],
    pub integrated_position: [f32; 3],
    pub integrated_velocity: [f32; 3],
    pub integration_force_n: [f32; 3],
    pub integration_torque_nm: [f32; 3],
    pub next_force_before_stop_n: [f32; 3],
    pub next_torque_before_stop_nm: [f32; 3],
    pub next_force_n: [f32; 3],
    pub next_torque_nm: [f32; 3],
    pub velocity_before_stop: [f32; 3],
    pub velocity_after_stop: [f32; 3],
    pub stop_action: u32,
    pub shaft_torque_nm: f32,
    pub net_engine_torque_nm: f32,
    pub engine_accel: f32,
    pub effective_ratio: f32,
    /// Exact difference across the active native aero accumulation call.
    pub aero_force_n: [f32; 3],
    pub aero_drag_n: [f32; 3],
    pub aero_downforce_n: [f32; 3],
    pub awake: bool,
}
impl BodyDiagnostics {
    /// World-up acceleration across the integration phase only. Excludes later
    /// stop/landing velocity changes and is unknown for an uninitialized step.
    pub fn vertical_acceleration_mps2(&self) -> Option<f32> {
        if !self.dt.is_finite() || self.dt <= 0.0 {
            return None;
        }
        let acceleration =
            (self.integrated_velocity[1] - self.integration_velocity_before[1]) / self.dt;
        acceleration.is_finite().then_some(acceleration)
    }
}
impl Vehicle {
    pub fn native_body_diagnostics(&self) -> Option<BodyDiagnostics> {
        self.native_handling.as_ref().map(|n| n.diagnostics)
    }
}

/// Exact native chassis pose and inertial data; diagnostics only.
#[derive(Clone, Copy, Debug)]
pub struct PoseDiagnostics {
    pub world_com: [f32; 3],
    pub quaternion: [f32; 4],
    pub local_com_offset: [f32; 3],
    pub local_inertia: [f32; 3],
}
impl Vehicle {
    pub fn native_pose_diagnostics(&self) -> Option<PoseDiagnostics> {
        let body = &self.native_handling.as_ref()?.force.body;
        Some(PoseDiagnostics {
            world_com: {
                let offset = rb::native_transform(body.local_com_offset, &body.orientation);
                std::array::from_fn(|axis| body.position[axis] + offset[axis])
            },
            quaternion: body.quaternion,
            local_com_offset: body.local_com_offset,
            local_inertia: body.local_inertia,
        })
    }
}
