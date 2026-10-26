//! 0x68d8e0 with chassis getter0x66bae0; no conventional drag law substituted.
use crate::native_rigidbody::{native_transform, NativeForceAccumulator, NativeRigidBody};

#[derive(Clone, Copy, Debug)]
pub struct AeroConfig {
    pub drag: f32,                   // chassis+70
    pub downforce: f32,              // chassis+68
    pub downforce_bias_percent: f32, // chassis+5c
    pub coasting_drag_scale: f32,    //8f89d8
    pub coasting_point_y: f32,       //8f89dc
    pub velocity_epsilon: f32,       //891218
    pub alignment_exponent: f32,     //8f89d0
    pub minimum_alignment: f32,      //8f89d4
    pub downforce_units: f32,        //8a9500
    pub airborne_scale: f32,         //89119c
    pub owner_scale: f32,            //8910f0
    pub percent_units: f32,          //890dc4
}

#[derive(Clone, Copy, Debug)]
pub struct AeroInput {
    pub throttle: f32,
    pub grounded_fraction: f32, //context6c
    pub drag_scale: f32,        //arg3
    pub downforce_scale: f32,   //arg4
    pub owner_bonus: f32,       //optional owner+10
    pub front_z: f32,
    pub rear_z: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AeroForces {
    pub drag: [f32; 3],
    pub downforce: [f32; 3],
}

/// Caller supplies original state, selected chassis and mode scalars.
/// Forces are accumulated for the next external body integration pass.
pub fn accumulate(body: &mut NativeRigidBody, c: &AeroConfig, input: AeroInput) -> AeroForces {
    let mut diagnostics = AeroForces::default();
    let speed = body.velocity.iter().map(|v| v * v).sum::<f32>().sqrt();
    let coast = 1. - input.throttle;
    let owner = 1. + input.owner_bonus * c.owner_scale;
    let com = native_transform(body.local_com_offset, &body.orientation);
    let mut result = NativeForceAccumulator::default();
    if input.drag_scale > 0. {
        let scale = -((c.coasting_drag_scale - 1.) * coast + 1.)
            * c.drag
            * speed
            * input.drag_scale
            * owner;
        let force = body.velocity.map(|v| v * scale);
        diagnostics.drag = force;
        let mut local = body.local_com_offset;
        if input.grounded_fraction >= 0.5 {
            local[1] += coast * c.coasting_point_y;
        }
        let point = native_transform(local, &body.orientation);
        result.add_force_at_lever_arm(force, std::array::from_fn(|i| point[i] - com[i]));
    }
    if input.downforce_scale > 0. {
        let up = [
            body.orientation[4],
            body.orientation[5],
            body.orientation[6],
        ];
        let forward = [
            body.orientation[8],
            body.orientation[9],
            body.orientation[10],
        ];
        let mut up_alignment = up[1].max(0.);
        if input.grounded_fraction >= 0.5 {
            up_alignment = 1.;
        }
        let alignment = if speed > c.velocity_epsilon {
            body.velocity
                .iter()
                .zip(forward)
                .map(|(v, f)| v / speed * f)
                .sum::<f32>()
        } else {
            forward.iter().map(|v| v * v).sum()
        };
        let alignment = alignment
            .max(0.)
            .powf(c.alignment_exponent)
            .max(c.minimum_alignment);
        let mut magnitude = speed
            * c.downforce
            * c.downforce_units
            * alignment
            * up_alignment
            * input.downforce_scale
            * owner;
        if input.grounded_fraction == 0. {
            magnitude *= c.airborne_scale;
        }
        if magnitude > 0. {
            let mut local = body.local_com_offset;
            if input.grounded_fraction != 0. {
                local[2] =
                    (input.front_z - input.rear_z) * c.downforce_bias_percent * c.percent_units
                        + input.rear_z;
            }
            let point = native_transform(local, &body.orientation);
            let force = up.map(|v| -magnitude * v);
            diagnostics.downforce = force;
            result.add_force_at_lever_arm(force, std::array::from_fn(|i| point[i] - com[i]));
        }
    }
    body.forces
        .add_force_and_torque(result.force, result.torque);
    diagnostics
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (NativeRigidBody, AeroConfig, AeroInput) {
        let mut body = NativeRigidBody {
            position: [0.; 3],
            velocity: [0., 0., 10.],
            angular_velocity: [0.; 3],
            quaternion: [0., 0., 0., 1.],
            orientation: [0.; 16],
            world_inverse_inertia: [0.; 16],
            local_inertia: [1.; 3],
            local_com_offset: [0.; 3],
            inverse_mass: 1.,
            forces: NativeForceAccumulator::default(),
            awake: true,
        };
        body.refresh_orientation();
        let config = AeroConfig {
            drag: 1.,
            downforce: 1.,
            downforce_bias_percent: 50.,
            coasting_drag_scale: 2.,
            coasting_point_y: -0.1,
            velocity_epsilon: 0.0001,
            alignment_exponent: 0.5,
            minimum_alignment: 0.4,
            downforce_units: 2000.,
            airborne_scale: 0.8,
            owner_scale: 0.25,
            percent_units: 0.01,
        };
        let input = AeroInput {
            throttle: 1.,
            grounded_fraction: 1.,
            drag_scale: 1.,
            downforce_scale: 1.,
            owner_bonus: 0.,
            front_z: 1.,
            rear_z: -1.,
        };
        (body, config, input)
    }
    #[test]
    fn lift_off_doubles_drag_and_moves_application_point() {
        let (mut body, c, mut input) = fixture();
        input.downforce_scale = 0.;
        accumulate(&mut body, &c, input);
        assert_eq!(body.forces.force, [0., 0., -100.]);
        assert_eq!(body.forces.torque, [0.; 3]);
        body.forces = NativeForceAccumulator::default();
        input.throttle = 0.;
        accumulate(&mut body, &c, input);
        assert_eq!(body.forces.force, [0., 0., -200.]);
        assert_eq!(body.forces.torque, [20., 0., 0.]);
    }
    #[test]
    fn downforce_is_native_speed_linear_and_has_airborne_branch() {
        let (mut body, c, mut input) = fixture();
        input.drag_scale = 0.;
        accumulate(&mut body, &c, input);
        assert_eq!(body.forces.force, [0., -20000., 0.]);
        body.forces = NativeForceAccumulator::default();
        input.grounded_fraction = 0.;
        accumulate(&mut body, &c, input);
        assert_eq!(body.forces.force, [0., -16000., 0.]);
    }
    #[test]
    fn reverse_alignment_uses_native_floor() {
        let (mut body, c, mut input) = fixture();
        input.drag_scale = 0.;
        body.velocity[2] = -10.;
        accumulate(&mut body, &c, input);
        assert_eq!(body.forces.force, [0., -8000., 0.]);
    }
}
