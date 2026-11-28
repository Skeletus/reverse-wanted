//! Native rigid-body integration and force kernels, isolated from the playable chassis.
//!
//! Evidence: analysis/m5/ghidra-rigidbody/0x697620.txt and 0x6977f0.txt,
//! executable SHA256 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c.
//! Inputs must already be in the original world basis. Native integrator:
//! 0x6978f0; mathematical dependencies 0x401670/0x4866c0/0x5ca910,
//! 0x486bd0/0x4665b0/0x5cab00. Wake callbacks, caller clearing/gravity seeding,
//! original BMW initialization and collisions remain separate dependencies.
//! f64 intermediates are not a bit-exact x87 emulator.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NativeForceAccumulator {
    /// Original pooled state +0x50/+0x54/+0x58.
    pub force: [f32; 3],
    /// Original pooled state +0x60/+0x64/+0x68.
    pub torque: [f32; 3],
}

/// 0x685298..0x6852e2 signed model-record bounds decoding, each component
/// stored to f32 after multiplying executable 0x890d60. These are collision
/// half-extents in the native body basis, not visual wheelbase/track values.
pub fn native_model_half_extents(encoded: [i16; 3]) -> [f32; 3] {
    let scale = f32::from_bits(0x3a83126f) as f64;
    encoded.map(|v| (v as f64 * scale) as f32)
}

/// Racer owner initialization helper 0x6e8f50. Unlike generic prop setup
/// 0x688660, this does NOT double the final inertia. The three scale factors
/// are read from layout +0/+4/+8 by the original helper.
pub fn native_racer_inertia(mass: f32, half_extents: [f32; 3], layout_scale: [f32; 3]) -> [f32; 3] {
    let squared = half_extents.map(|v| {
        let doubled = 2. * v as f64;
        doubled * doubled
    });
    let coefficient = f32::from_bits(0x3daaaaab) as f64; // 0x8a939c
    std::array::from_fn(|axis| {
        let sum = squared[(axis + 1) % 3] + squared[(axis + 2) % 3];
        let geometric = (sum * coefficient) as f32;
        let mass_scaled = (geometric as f64 * mass as f64) as f32;
        (mass_scaled as f64 * layout_scale[axis] as f64) as f32
    })
}

/// Native row-vector transform (0x401670), excluding matrix translation.
pub fn native_transform(vector: [f32; 3], matrix: &[f32; 16]) -> [f32; 3] {
    std::array::from_fn(|j| {
        (vector[2] as f64 * matrix[8 + j] as f64
            + vector[1] as f64 * matrix[4 + j] as f64
            + vector[0] as f64 * matrix[j] as f64) as f32
    })
}

/// 0x4866c0. Native argument order reverses the familiar Hamilton product:
/// this returns `second * first`, with quaternions stored x,y,z,w.
pub fn native_quaternion_product(first: [f32; 4], second: [f32; 4]) -> [f32; 4] {
    let a = first.map(f64::from);
    let b = second.map(f64::from);
    [
        ((b[1] * a[2] - b[2] * a[1]) + a[0] * b[3] + a[3] * b[0]) as f32,
        ((a[0] * b[2] - b[0] * a[2]) + a[3] * b[1] + b[3] * a[1]) as f32,
        ((b[0] * a[1] - a[0] * b[1]) + a[3] * b[2] + b[3] * a[2]) as f32,
        (((a[3] * b[3] - a[0] * b[0]) - b[1] * a[1]) - b[2] * a[2]) as f32,
    ]
}

/// Quaternion-to-matrix rule 0x5ca910; explicit native storage/signs.
pub fn native_orientation_matrix(q: [f32; 4]) -> [f32; 16] {
    let [x, y, z, w] = q.map(f64::from);
    [
        (1. - (2. * z * z + 2. * y * y)) as f32,
        (2. * w * z + 2. * y * x) as f32,
        (2. * z * x - 2. * w * y) as f32,
        0.,
        (2. * y * x - 2. * w * z) as f32,
        (1. - (2. * z * z + 2. * x * x)) as f32,
        (2. * z * y + 2. * w * x) as f32,
        0.,
        (2. * w * y + 2. * z * x) as f32,
        (2. * z * y - 2. * w * x) as f32,
        (1. - (2. * y * y + 2. * x * x)) as f32,
        0.,
        0.,
        0.,
        0.,
        1.,
    ]
}

/// Native 0x5d06a0. A nonrigid matrix can produce a nonunit quaternion.
pub fn native_matrix_quaternion(matrix: &[f32; 16]) -> [f32; 4] {
    let m = matrix.map(f64::from);
    let trace = m[5] + m[10] + m[0];
    if trace > 0. {
        let root = (trace + 1.).sqrt();
        let gain = 0.5 / root;
        return [
            (m[6] - m[9]) * gain,
            (m[8] - m[2]) * gain,
            (m[1] - m[4]) * gain,
            root * 0.5,
        ]
        .map(|v| v as f32);
    }
    let mut i = if m[5] > m[0] { 1 } else { 0 };
    if m[10] > m[5 * i] {
        i = 2;
    }
    let j = (i + 1) % 3;
    let k = (j + 1) % 3;
    let root = (m[i * 5] - (m[j * 5] + m[k * 5]) + 1.).sqrt();
    let gain = if root == 0. { 0. } else { 0.5 / root };
    let mut q = [0.; 4];
    q[i] = root * 0.5;
    q[j] = (m[i * 4 + j] + m[j * 4 + i]) * gain;
    q[k] = (m[i * 4 + k] + m[k * 4 + i]) * gain;
    q[3] = (m[j * 4 + k] - m[k * 4 + j]) * gain;
    q.map(|v| v as f32)
}

/// Native 0x5cab00 matrix product; row-major addressing, f32 result stores.
fn native_matrix_product(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    std::array::from_fn(|index| {
        let i = index / 4;
        let j = index % 4;
        (a[i * 4 + 3] as f64 * b[12 + j] as f64
            + a[i * 4 + 1] as f64 * b[4 + j] as f64
            + a[i * 4 + 2] as f64 * b[8 + j] as f64
            + a[i * 4] as f64 * b[j] as f64) as f32
    })
}

/// 0x486bd0 uses R-transpose * reciprocal-diagonal * R. The <=1e-6 branch
/// preserves the supplied component; it does not replace it with a reciprocal.
pub fn native_world_inverse_inertia(inertia: [f32; 3], orientation: &[f32; 16]) -> [f32; 16] {
    let mut diagonal = [0.; 16];
    for axis in 0..3 {
        diagonal[axis * 5] = if inertia[axis] > 1e-6 {
            (1. / inertia[axis] as f64) as f32
        } else {
            inertia[axis]
        };
    }
    diagonal[15] = 1.;
    let transpose = std::array::from_fn(|i| orientation[(i % 4) * 4 + i / 4]);
    native_matrix_product(&transpose, &native_matrix_product(&diagonal, orientation))
}

/// State needed by integrator 0x6978f0. Collision, gravity seeding, wake events
/// and caller-owned force clearing are outside this bounded native port.
#[derive(Clone, Debug)]
pub struct NativeRigidBody {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub angular_velocity: [f32; 3],
    pub quaternion: [f32; 4],
    pub orientation: [f32; 16],
    pub world_inverse_inertia: [f32; 16],
    pub local_inertia: [f32; 3],
    pub local_com_offset: [f32; 3],
    pub inverse_mass: f32,
    pub forces: NativeForceAccumulator,
    /// Equivalent to native state+0x5d == 0.
    pub awake: bool,
}

/// Suspension post-wheel routine 0x69d120 context. Offset names deliberately
/// retain the recovered layout where the gameplay meaning remains unverified.
#[derive(Clone, Debug)]
pub struct NativeStopContext {
    pub matrix: [f32; 16],
    pub local_velocity: [f32; 3], // +40
    pub input_4c: f32,
    pub brake_5c: f32,
    pub motion_60: [f32; 3],
    pub brake_7c: f32,
    pub local_angular_velocity: [f32; 3], // +90
    pub speed_bc: f32,
    pub flags_c4: u32,
    pub contact_count: usize,
    /// Body state flags+1c & 0x0c, exposed through interface+40.
    pub body_flags_0c: bool,
}

impl NativeRigidBody {
    /// Complete finite-input 0x69d120 branches. Return value is native 0/1/2.
    /// The wheel callback only writes angular speed; it never clears lock flags.
    pub fn apply_native_stop(&mut self, c: &NativeStopContext, wheel_speeds: &mut [f32]) -> u32 {
        if c.flags_c4 & 1 != 0 {
            return 0;
        }
        let motion_norm = ((c.motion_60[2] as f64).powi(2)
            + (c.motion_60[1] as f64).powi(2)
            + (c.motion_60[0] as f64).powi(2))
        .sqrt();
        if c.speed_bc < 0.5
            && c.contact_count == wheel_speeds.len()
            && c.brake_7c as f64 + c.brake_5c as f64 > 0.
            && c.input_4c == 0.
            && motion_norm < 0.25
            && !c.body_flags_0c
        {
            let amount = if c.speed_bc < f32::from_bits(0x358637bd) {
                1.
            } else {
                1. - c.speed_bc
            };
            self.damp_motion_and_forces(amount);
            wheel_speeds.fill(0.);
            return 1;
        }
        if c.speed_bc < 1. && motion_norm < 0.25 && c.input_4c <= 0. {
            // 0x6975c0(false): transpose the current BODY orientation, not
            // the suspension context matrix, when projecting accumulators.
            let mut inverse = self.orientation;
            for row in 0..3 {
                for col in 0..3 {
                    inverse[row * 4 + col] = self.orientation[col * 4 + row];
                }
            }
            let mut force = native_transform(self.forces.force, &inverse);
            let mut torque = native_transform(self.forces.torque, &inverse);
            let mut velocity = c.local_velocity;
            let mut omega = c.local_angular_velocity;
            velocity[0] = (velocity[0] as f64 * c.speed_bc as f64) as f32;
            omega[1] = (omega[1] as f64 * c.speed_bc as f64) as f32;
            let removed = 1. - c.speed_bc as f64;
            force[0] = -(force[0] as f64 * removed) as f32;
            torque[1] = -(torque[1] as f64 * removed) as f32;
            // Other correction components are retained by the original stack
            // copies. Do not replace this with axis-only force cancellation.
            self.forces.add_force_and_torque(
                native_transform(force, &c.matrix),
                native_transform(torque, &c.matrix),
            );
            self.velocity = native_transform(velocity, &c.matrix);
            self.angular_velocity = native_transform(omega, &c.matrix);
            return 2;
        }
        0
    }
    /// Body interface+0x14, native0x699fb0. Multiplies linear/angular velocity
    /// and both accumulated vectors by(1-amount), without timestep scaling.
    /// Caller69d120 uses this for its verified stationary brake-hold branch.
    pub fn damp_motion_and_forces(&mut self, amount: f32) {
        let retained = 1. - amount as f64;
        for vector in [
            &mut self.velocity,
            &mut self.angular_velocity,
            &mut self.forces.force,
            &mut self.forces.torque,
        ] {
            for value in vector {
                *value = (*value as f64 * retained) as f32;
            }
        }
    }
    /// Rebuild matrices as original initialization/set-orientation paths do.
    pub fn refresh_orientation(&mut self) {
        self.orientation = native_orientation_matrix(self.quaternion);
        self.world_inverse_inertia =
            native_world_inverse_inertia(self.local_inertia, &self.orientation);
    }

    /// Observed sequence from 0x6978f0, including native quaternion sign/order
    /// and position correction for rotation about an offset COM. Uses f64
    /// arithmetic around native f32 stores; exact x87 bit parity is unclaimed.
    pub fn integrate(&mut self, dt: f32) {
        if !self.awake {
            self.velocity = [0.; 3];
            self.angular_velocity = [0.; 3];
            return;
        }
        let previous_com = native_transform(self.local_com_offset, &self.orientation);
        (self.position, self.velocity) = integrate_native_linear_segment(
            self.position,
            self.velocity,
            self.forces.force,
            self.inverse_mass,
            dt,
        );
        self.forces.torque = self.forces.torque.map(|v| (dt as f64 * v as f64) as f32);
        self.forces.torque = native_transform(self.forces.torque, &self.world_inverse_inertia);
        for axis in 0..3 {
            self.angular_velocity[axis] =
                (self.angular_velocity[axis] as f64 + self.forces.torque[axis] as f64) as f32;
            self.angular_velocity[axis] = self.angular_velocity[axis].clamp(-30., 30.);
        }
        if self.angular_velocity.iter().any(|v| *v != 0.) {
            let angular_step = [
                (dt as f64 * self.angular_velocity[0] as f64) as f32,
                (dt as f64 * self.angular_velocity[1] as f64) as f32,
                (dt as f64 * self.angular_velocity[2] as f64) as f32,
                0.,
            ];
            let product = native_quaternion_product(self.quaternion, angular_step);
            let q: [f64; 4] =
                std::array::from_fn(|i| self.quaternion[i] as f64 + 0.5 * product[i] as f64);
            let reciprocal_norm = 1. / q.iter().map(|v| v * v).sum::<f64>().sqrt();
            self.quaternion = q.map(|v| (v * reciprocal_norm) as f32);
            self.orientation = native_orientation_matrix(self.quaternion);
        }
        self.world_inverse_inertia =
            native_world_inverse_inertia(self.local_inertia, &self.orientation);
        let next_com = native_transform(self.local_com_offset, &self.orientation);
        for axis in 0..3 {
            self.position[axis] = (previous_com[axis] as f64 - next_com[axis] as f64
                + self.position[axis] as f64) as f32;
        }
    }
}

/// Linear segment of 0x6978f0, 0x69793a..0x6979ac, followed by its velocity
/// clamp. Position advances with the new, *unclamped* velocity. This is only
/// the awake branch; quaternion/COM correction and collision are not included.
pub fn integrate_native_linear_segment(
    position: [f32; 3],
    velocity: [f32; 3],
    force: [f32; 3],
    inverse_mass: f32,
    dt: f32,
) -> ([f32; 3], [f32; 3]) {
    let scale = dt as f64 * inverse_mass as f64;
    let mut next_position = position;
    let mut next_velocity = velocity;
    for axis in 0..3 {
        let updated = (scale * force[axis] as f64 + velocity[axis] as f64) as f32;
        next_position[axis] = (dt as f64 * updated as f64 + position[axis] as f64) as f32;
        // Executable float globals 0x8ab380 / 0x8aabf4.
        next_velocity[axis] = updated.clamp(-300., 300.);
    }
    (next_position, next_velocity)
}

impl NativeForceAccumulator {
    /// Rigid-body interface+0x94, native0x697680, after its wake/state gate.
    /// This adds torque only; it is not a linear impulse or velocity setter.
    pub fn add_torque(&mut self, torque: [f32; 3]) {
        for (stored, supplied) in self.torque.iter_mut().zip(torque) {
            *stored = (*stored as f64 + supplied as f64) as f32;
        }
    }
    /// Arithmetic of 0x697620 after its state/wake gate.
    pub fn add_force_and_torque(&mut self, force: [f32; 3], torque: [f32; 3]) {
        for axis in 0..3 {
            self.force[axis] = (self.force[axis] as f64 + force[axis] as f64) as f32;
            self.torque[axis] = (self.torque[axis] as f64 + torque[axis] as f64) as f32;
        }
    }

    /// Arithmetic of 0x6977f0 after its COM transform and state/wake gate.
    /// `lever_arm` is world_point - world_COM, supplied by the native caller.
    /// Cross products are spilled to f32 before adding to accumulated torque.
    pub fn add_force_at_lever_arm(&mut self, force: [f32; 3], lever_arm: [f32; 3]) {
        let f = force.map(f64::from);
        let r = lever_arm.map(f64::from);
        let torque = [
            (r[1] * f[2] - r[2] * f[1]) as f32,
            (r[2] * f[0] - r[0] * f[2]) as f32,
            (r[0] * f[1] - r[1] * f[0]) as f32,
        ];
        self.add_force_and_torque(force, torque);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rigid_body() -> NativeRigidBody {
        let mut body = NativeRigidBody {
            position: [0.; 3],
            velocity: [0.; 3],
            angular_velocity: [0.; 3],
            quaternion: [0., 0., 0., 1.],
            orientation: [0.; 16],
            world_inverse_inertia: [0.; 16],
            local_inertia: [2., 4., 8.],
            local_com_offset: [0.; 3],
            inverse_mass: 0.5,
            forces: NativeForceAccumulator::default(),
            awake: true,
        };
        body.refresh_orientation();
        body
    }

    #[test]
    fn native_quaternion_product_preserves_recovered_operand_order() {
        // i then j returns j*i = -k, distinguishing both possible conventions.
        assert_eq!(
            native_quaternion_product([1., 0., 0., 0.], [0., 1., 0., 0.]),
            [0., 0., -1., 0.]
        );
    }

    #[test]
    fn racer_inertia_uses_layout_axis_scales_without_generic_prop_doubling() {
        // Synthetic dimensions; this test does not invent BMW body bounds.
        let result = native_racer_inertia(12., [1., 2., 3.], [1., 2., 1.]);
        assert!((result[0] - 52.).abs() < 1e-5);
        assert!((result[1] - 80.).abs() < 1e-5);
        assert!((result[2] - 20.).abs() < 1e-5);
    }

    #[test]
    fn bmw_collision_record_bounds_feed_original_racer_inertia() {
        // Hash-bound original GLOBALB.BUN record0x2340b0, half-extents +0x10.
        // See analysis/m5/bmw-rigidbody-parameters.json for all source offsets.
        let half_extents = native_model_half_extents([938, 621, 2284]);
        assert_eq!(
            half_extents,
            [0x3f7020c5, 0x3f1ef9dc, 0x40122d0f].map(f32::from_bits)
        );
        let inertia = native_racer_inertia(1300., half_extents, [1., 2., 1.]);
        for (actual, expected) in inertia.into_iter().zip([2427.6624, 5283.6343, 548.3769]) {
            assert!((actual - expected).abs() < 0.001);
        }
    }

    #[test]
    fn positive_y_rotation_maps_forward_z_towards_positive_x() {
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let matrix = native_orientation_matrix([0., half, 0., half]);
        let forward = native_transform([0., 0., 1.], &matrix);
        assert!((forward[0] - 1.).abs() < 1e-6);
        assert!(forward[1].abs() < 1e-6 && forward[2].abs() < 1e-6);
    }

    #[test]
    fn rotated_world_inertia_swaps_native_local_axes() {
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let matrix = native_orientation_matrix([0., half, 0., half]);
        let inverse = native_world_inverse_inertia([2., 4., 8.], &matrix);
        assert!((inverse[0] - 0.125).abs() < 1e-6);
        assert!((inverse[5] - 0.25).abs() < 1e-6);
        assert!((inverse[10] - 0.5).abs() < 1e-6);
        let small = native_world_inverse_inertia(
            [0., 1e-7, 1.],
            &native_orientation_matrix([0., 0., 0., 1.]),
        );
        assert_eq!(small[0], 0.);
        assert_eq!(small[5], 1e-7);
    }

    #[test]
    fn torque_integration_normalizes_quaternion_and_keeps_world_com_fixed() {
        let mut body = rigid_body();
        body.local_com_offset = [1., 2., 3.];
        body.forces.torque = [0., 8., 0.];
        body.integrate(0.5);
        assert_eq!(body.angular_velocity, [0., 1., 0.]);
        assert_eq!(body.forces.torque, [0., 1., 0.]);
        let norm: f32 = body.quaternion.iter().map(|v| v * v).sum();
        assert!((norm - 1.).abs() < 1e-6);
        assert!(body.quaternion[1] > 0. && body.quaternion[3] > 0.);
        let offset = native_transform(body.local_com_offset, &body.orientation);
        for (axis, value) in offset.iter().enumerate() {
            assert!((body.position[axis] + value - body.local_com_offset[axis]).abs() < 1e-6);
        }
    }

    #[test]
    fn sleeping_native_body_clears_velocity_without_advancing_pose() {
        let mut body = rigid_body();
        body.awake = false;
        body.velocity = [1., 2., 3.];
        body.angular_velocity = [4., 5., 6.];
        body.integrate(1.);
        assert_eq!(body.position, [0.; 3]);
        assert_eq!(body.quaternion, [0., 0., 0., 1.]);
        assert_eq!(body.velocity, [0.; 3]);
        assert_eq!(body.angular_velocity, [0.; 3]);
    }

    #[test]
    fn stop_branches_preserve_callbacks_and_non_lateral_force_components() {
        let mut body = rigid_body();
        let mut context = NativeStopContext {
            matrix: native_orientation_matrix([0., 0., 0., 1.]),
            local_velocity: [4., 8., 12.],
            local_angular_velocity: [2., 4., 6.],
            input_4c: 0.,
            brake_5c: 0.,
            motion_60: [0.; 3],
            brake_7c: 0.,
            speed_bc: 0.5,
            flags_c4: 0,
            contact_count: 4,
            body_flags_0c: false,
        };
        body.forces.force = [10., 20., 30.];
        body.forces.torque = [40., 50., 60.];
        let mut wheels = [10.; 4];
        assert_eq!(body.apply_native_stop(&context, &mut wheels), 2);
        assert_eq!(body.velocity, [2., 8., 12.]);
        assert_eq!(body.angular_velocity, [2., 2., 6.]);
        assert_eq!(body.forces.force, [5., 40., 60.]);
        assert_eq!(body.forces.torque, [80., 25., 120.]);
        assert_eq!(wheels, [10.; 4]);
        context.speed_bc = 0.;
        context.brake_5c = 1.;
        assert_eq!(body.apply_native_stop(&context, &mut wheels), 1);
        assert_eq!(body.velocity, [0.; 3]);
        assert_eq!(body.forces.force, [0.; 3]);
        assert_eq!(wheels, [0.; 4]);
        context.input_4c = 1.;
        assert_eq!(body.apply_native_stop(&context, &mut wheels), 0);
        context.input_4c = 0.;
        context.flags_c4 = 1;
        assert_eq!(body.apply_native_stop(&context, &mut wheels), 0);
    }

    #[test]
    fn stationary_damping_scales_velocity_and_forces_together_without_pose_change() {
        let mut body = rigid_body();
        body.velocity = [4., 8., 12.];
        body.angular_velocity = [2., 4., 6.];
        body.forces.force = [40., 80., 120.];
        body.forces.torque = [20., 40., 60.];
        body.damp_motion_and_forces(0.75);
        assert_eq!(body.velocity, [1., 2., 3.]);
        assert_eq!(body.angular_velocity, [0.5, 1., 1.5]);
        assert_eq!(body.forces.force, [10., 20., 30.]);
        assert_eq!(body.forces.torque, [5., 10., 15.]);
        assert_eq!(body.position, [0.; 3]);
        assert_eq!(body.quaternion, [0., 0., 0., 1.]);
        body.damp_motion_and_forces(1.);
        assert_eq!(body.velocity, [0.; 3]);
        assert_eq!(body.angular_velocity, [0.; 3]);
        assert_eq!(body.forces.force, [0.; 3]);
        assert_eq!(body.forces.torque, [0.; 3]);
    }

    #[test]
    fn native_linear_step_advances_with_updated_velocity() {
        let (position, velocity) =
            integrate_native_linear_segment([1., 2., 3.], [4., 5., 6.], [10., -20., 30.], 0.5, 0.2);
        assert_eq!(velocity, [5., 3., 9.]);
        assert!((position[0] - 2.).abs() < 1e-6);
        assert!((position[1] - 2.6).abs() < 1e-6);
        assert!((position[2] - 4.8).abs() < 1e-6);
    }

    #[test]
    fn position_is_advanced_before_velocity_clamping() {
        let (position, velocity) =
            integrate_native_linear_segment([0.; 3], [290., -290., 0.], [200., -200., 0.], 1., 0.1);
        assert_eq!(position, [31., -31., 0.]);
        assert_eq!(velocity, [300., -300., 0.]);
    }

    #[test]
    fn direct_vectors_accumulate_without_mass_or_timestep_scaling() {
        let mut state = NativeForceAccumulator {
            force: [1., 2., 3.],
            torque: [-1., -2., -3.],
        };
        state.add_force_and_torque([4., 5., 6.], [7., 8., 9.]);
        assert_eq!(state.force, [5., 7., 9.]);
        assert_eq!(state.torque, [6., 6., 6.]);
    }

    #[test]
    fn interface_94_adds_only_torque_and_preserves_force_bits() {
        let mut state = NativeForceAccumulator {
            force: [-0., 2., 3.],
            torque: [1., 2., 3.],
        };
        state.add_torque([4., 5., 6.]);
        assert_eq!(
            state.force.map(f32::to_bits),
            [-0., 2., 3.].map(f32::to_bits)
        );
        assert_eq!(state.torque, [5., 7., 9.]);
    }

    #[test]
    fn off_center_force_uses_native_cross_product_signs() {
        let mut state = NativeForceAccumulator::default();
        state.add_force_at_lever_arm([2., 3., 5.], [7., 11., 13.]);
        assert_eq!(state.force, [2., 3., 5.]);
        assert_eq!(state.torque, [16., -9., -1.]);
    }

    #[test]
    fn equal_opposite_forces_preserve_couple() {
        let mut state = NativeForceAccumulator::default();
        state.add_force_at_lever_arm([0., 0., 10.], [1., 0., 0.]);
        state.add_force_at_lever_arm([0., 0., -10.], [-1., 0., 0.]);
        assert_eq!(state.force, [0.; 3]);
        assert_eq!(state.torque, [0., -20., 0.]);
    }

    #[test]
    fn force_through_com_adds_no_torque() {
        let mut state = NativeForceAccumulator::default();
        state.add_force_at_lever_arm([10., -20., 30.], [0.; 3]);
        assert_eq!(state.torque, [0.; 3]);
    }
}
