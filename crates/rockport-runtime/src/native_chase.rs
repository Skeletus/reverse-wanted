//! Ordinary type-1 chase-camera kernels recovered from speed.exe SHA 80774c2e5d61.
//!
//! Evidence: analysis/m5/chase-camera-native-evidence.md and *-math exports.
//! Vehicle state adaptation, scene collision and projection-aspect conversion belong
//! to the caller. This module never changes the vehicle or smooths world position.

use glam::Vec3;

/// The selected `camerainfo` element, not a low/high-speed pair.
#[derive(Clone, Copy, Debug)]
pub struct ChaseProfile {
    pub index: usize,
    pub distance: f32,
    pub lateral_offset: f32,
    pub height: f32,
    pub pitch_degrees: f32,
    pub fov_degrees: f32,
    pub acceleration_up: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct ChaseInput {
    pub anchor: Vec3,
    pub velocity: Vec3,
    pub forward: Vec3,
    /// Original camera vehicle state +0x40 after its acquisition adapter.
    /// Caller must label how this was obtained until acquisition is recovered.
    pub response_world: Vec3,
    pub speed: f32,
    /// Original camera vehicle state +0x14. A nonpositive value disables stretch.
    pub stretch_speed: f32,
    /// Original state +0xc4: positive scale divisor, otherwise native fallback 1.
    pub distance_scale: f32,
    pub dt: f32,
    pub reset: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct ChaseOutput {
    pub eye: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    /// Native 16-bit-turn angle as consumed by the original projection path.
    /// The renderer adapter must establish horizontal/vertical/aspect semantics.
    pub fov_turn_units: u16,
}

/// Vehicle-state acquisition from `0x468fa0`. The original response is the change
/// in scalar speed along the supplied vehicle frame axis, not the full derivative
/// of the velocity vector. The anchor displacement guard suppresses teleport spikes.
#[derive(Clone, Copy, Debug, Default)]
pub struct VehicleCameraState {
    previous_anchor: Vec3,
    previous_speed: f32,
    initialized: bool,
}

impl VehicleCameraState {
    pub fn update(
        &mut self,
        anchor: Vec3,
        velocity: Vec3,
        forward: Vec3,
        dt: f32,
        reset: bool,
    ) -> Vec3 {
        let displacement = anchor.distance(self.previous_anchor);
        let old_speed = self.previous_speed;
        let speed = velocity.length();
        let was_initialized = self.initialized;
        self.previous_anchor = anchor;
        self.previous_speed = speed;
        self.initialized = true;
        // First acquisition/reset is the original constructor's dt=0 call.
        let inverse_dt = 1.0 / dt;
        if reset || !was_initialized || dt <= 0.0 || displacement * inverse_dt >= 300.0 {
            Vec3::ZERO
        } else {
            forward * ((speed - old_speed) * inverse_dt)
        }
    }
}

/// Original 44-byte scalar transition (`0x6513c0`). Derivatives are stored in
/// normalized polynomial coordinates; they are deliberately not multiplied by dt.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScalarTransition {
    value: f32,
    derivative: f32,
    target: f32,
    target_derivative: f32,
    coefficients: [f32; 4],
    phase: f32,
    duration: f32,
    state: u16,
}

impl ScalarTransition {
    fn new(value: f32, duration: f32) -> Self {
        Self {
            value,
            target: value,
            duration,
            ..Self::default()
        }
    }

    fn retarget(&mut self, target: f32) {
        self.target = target;
        if self.target != self.value {
            self.state = 2;
        }
    }

    fn snap(&mut self) {
        self.value = self.target;
        self.derivative = self.target_derivative;
        self.state = 0;
    }

    fn advance(&mut self, dt: f32) {
        if self.state != 1 && self.state != 2 {
            return;
        }
        if self.state == 2 {
            // Chase constructors set flag +0x2a=1, so state stays 2 and the
            // polynomial is rebuilt every camera update until convergence.
            self.phase = 0.0;
            let delta = self.target - self.value;
            self.coefficients = [
                (self.target_derivative + self.derivative) - (delta + delta),
                (delta * 3.0 - self.target_derivative) - (self.derivative + self.derivative),
                self.derivative,
                self.value,
            ];
        }
        self.phase = if self.duration <= f32::from_bits(0x3727_c5ac) {
            1.0
        } else {
            dt / self.duration + self.phase
        };
        if self.phase > 1.0 {
            self.phase = 1.0;
            self.value = self.target;
            self.derivative = self.target_derivative;
            self.state = 0;
        }
        let [a, b, c, d] = self.coefficients;
        let t = self.phase;
        self.value = ((t * a + b) * t + c) * t + d;
        self.derivative = ((b + b) + t * a * 3.0) * t + c;
    }
}

#[derive(Clone, Copy, Debug)]
struct VectorTransition([ScalarTransition; 3]);

impl VectorTransition {
    fn new(value: Vec3, duration: f32) -> Self {
        Self(value.to_array().map(|v| ScalarTransition::new(v, duration)))
    }
    fn value(&self) -> Vec3 {
        Vec3::from_array(self.0.map(|s| s.value))
    }
    fn retarget(&mut self, value: Vec3) {
        for (s, v) in self.0.iter_mut().zip(value.to_array()) {
            s.retarget(v);
        }
    }
    fn duration(&mut self, value: Vec3) {
        for (s, v) in self.0.iter_mut().zip(value.to_array()) {
            s.duration = v;
        }
    }
    fn advance(&mut self, dt: f32) {
        for s in &mut self.0 {
            s.advance(dt);
        }
    }
    fn snap(&mut self) {
        for s in &mut self.0 {
            s.snap();
        }
    }
}

#[derive(Debug)]
pub struct NativeChase {
    profile: ChaseProfile,
    response_keys: [[f32; 44]; 2],
    eye: VectorTransition,
    target: VectorTransition,
    heading: VectorTransition,
    up: VectorTransition,
    fov: ScalarTransition,
    response_samples: [Vec3; 5],
    response_sum: Vec3,
    sample_count: usize,
    sample_cursor: usize,
    initialized: bool,
}

impl NativeChase {
    pub(crate) fn profile_index(&self) -> usize {
        self.profile.index
    }

    /// The response keys are original executable records, not new camera tunables.
    pub fn new(profile: ChaseProfile, response_keys: [[f32; 44]; 2]) -> Self {
        Self {
            profile,
            response_keys,
            eye: VectorTransition::new(Vec3::ZERO, response_keys[0][0]),
            target: VectorTransition::new(Vec3::ZERO, response_keys[0][1]),
            heading: VectorTransition::new(Vec3::ZERO, response_keys[0][40]),
            up: VectorTransition::new(Vec3::ZERO, response_keys[0][3]),
            fov: ScalarTransition::new(0.0, response_keys[0][2]),
            response_samples: [Vec3::ZERO; 5],
            response_sum: Vec3::ZERO,
            sample_count: 0,
            sample_cursor: 0,
            initialized: false,
        }
    }

    /// `0x47d3c0` ordinary path, excluding separately named event/scene adapters.
    pub fn update(&mut self, input: ChaseInput) -> ChaseOutput {
        let reset = input.reset || !self.initialized;
        let blend = (input.speed * f32::from_bits(0x3c66_c2b4)).clamp(0.0, 1.0);
        let mut p = [0.0; 44];
        for (i, value) in p.iter_mut().enumerate() {
            *value = self.response_keys[0][i] * (1.0 - blend) + self.response_keys[1][i] * blend;
        }
        self.eye.duration(Vec3::splat(p[0]));
        self.target.duration(Vec3::splat(p[1]));
        self.fov.duration = p[2];
        self.heading.duration(Vec3::new(p[40], p[41], p[42]));
        self.up.duration(Vec3::splat(p[3]));
        // Original advances old targets before calculating/retargeting this frame.
        self.heading.advance(input.dt);
        self.fov.advance(input.dt);
        self.eye.advance(input.dt);
        self.target.advance(input.dt);
        self.up.advance(input.dt);

        let forward = input.forward.normalize_or_zero();
        let mut velocity = input.velocity;
        let dot = velocity.dot(forward);
        if dot < 0.0 {
            velocity += forward * (dot * -2.0);
        }
        let weight = ((input.speed - 8.0) / (13.0 - 8.0)).clamp(0.0, 1.0);
        let direction = velocity.normalize_or_zero() * weight + forward * (1.0 - weight);
        // The original event timer can suppress vertical heading. The ordinary
        // event-free path has zero vertical contribution; scene adapter unresolved.
        let heading_target = Vec3::new(direction.x, 0.0, direction.z);
        self.heading.retarget(heading_target);
        if reset {
            self.heading.snap();
        }
        let basis_forward = self.heading.value().normalize_or_zero();
        let basis_right = basis_forward.cross(Vec3::Y).normalize_or_zero();
        let basis_up = basis_right.cross(basis_forward);

        let mapped = input.response_world.to_array().map(map_response);
        let mapped = Vec3::from_array(mapped);
        self.sample_count = (self.sample_count + 1).min(5);
        self.response_sum -= self.response_samples[self.sample_cursor];
        self.response_sum += mapped;
        self.response_samples[self.sample_cursor] = mapped;
        self.sample_cursor = (self.sample_cursor + 1) % 5;
        let average = self.response_sum / self.sample_count as f32;
        // Native local axes are forward, lateral, up. Caller supplies world-Y-up.
        let local = Vec3::new(
            average.dot(basis_forward),
            average.dot(basis_right),
            average.dot(basis_up),
        );
        let stretch = distance_stretch(input.speed, input.stretch_speed);
        let divisor = if input.distance_scale > 0.0 {
            input.distance_scale
        } else {
            1.0
        };
        let distance = self.profile.distance / divisor * stretch;
        let height = self.profile.height;
        let pitch = turn_units(self.profile.pitch_degrees);
        let eye_base = Vec3::new(distance, self.profile.lateral_offset, height);
        let target_base = Vec3::new(
            0.0,
            0.0,
            native_sine(pitch) / native_sine(pitch.wrapping_add(0x4000)) * distance + height,
        );
        self.eye
            .retarget(eye_base + response(local, &p, 16, 20, 24));
        self.target
            .retarget(target_base + response(local, &p, 28, 32, 36));
        let up = if self.profile.acceleration_up {
            // 47d1ad..47d1cc rereads the world-space response average at
            // filter+20/+24/+28, not the inverse-heading result used above.
            // 472740 camera-world coordinates are (host.z, -host.x, host.y).
            let native_world = Vec3::new(average.z, -average.x, average.y);
            Vec3::new(
                native_world.x * p[4],
                native_world.y * p[5],
                1.0 + native_world.z * p[6],
            )
        } else {
            Vec3::Z
        };
        let up = Vec3::new(
            up.x.clamp(p[8], p[12]),
            up.y.clamp(p[9], p[13]),
            up.z.clamp(p[10], p[14]),
        );
        self.up.retarget(up.normalize_or_zero());
        self.fov
            .retarget(turn_units(self.profile.fov_degrees) as f32);
        if reset {
            self.eye.snap();
            self.target.snap();
            self.up.snap();
            self.fov.snap();
            self.initialized = true;
        }
        let transform = |v: Vec3| basis_forward * v.x + basis_right * v.y + basis_up * v.z;
        ChaseOutput {
            eye: input.anchor + transform(self.eye.value()),
            target: input.anchor + transform(self.target.value()),
            // 47d3c0 passes this up vector directly to the world-space look-at;
            // unlike eye/target, it is not multiplied by the heading frame.
            // Camera world (physics.z,-physics.x,physics.y) converts back here.
            up: Vec3::new(-self.up.value().y, 1.0, self.up.value().x),
            fov_turn_units: native_fov(self.fov.value),
        }
    }
}

fn turn_units(degrees: f32) -> u16 {
    ((degrees * 65536.0) as i32 / 360) as u16
}

/// `0x45db30` range reduction and ninth-order polynomial, using executable bits.
fn native_sine(angle: u16) -> f32 {
    let mut x = angle as f32 * f32::from_bits(0x38c9_0fdb);
    let mut sign = 1.0;
    if x >= f32::from_bits(0x4096_cbe4) {
        x -= f32::from_bits(0x40c9_0fdb);
    } else if x >= f32::from_bits(0x3fc9_0fdb) {
        x -= f32::from_bits(0x4049_0fdb);
        sign = -1.0;
    }
    let x2 = x * x;
    let x5 = x2 * x * x2;
    let x7 = x5 * x2;
    (x7 * x2 * f32::from_bits(0x3638_ef1d)
        + ((x5 * f32::from_bits(0x3c08_8889) + (x - x2 * x * f32::from_bits(0x3e2a_aaab)))
            - x7 * f32::from_bits(0x3950_0d01)))
        * sign
}

/// `0x45ded0`: integer lookup interpolation for atan2(second, first).
pub(crate) fn native_atan(first: f32, second: f32) -> u16 {
    let mut quadrant = u16::from(first < 0.0);
    let first = first.abs();
    let second = if second < 0.0 {
        quadrant ^= 3;
        -second
    } else {
        second
    };
    let lookup = |ratio: f32| {
        let scaled = (ratio * 65536.0) as usize;
        let index = scaled >> 8;
        let low = i32::from(ATAN_TABLE[index]);
        let delta = i32::from(ATAN_TABLE[index + 1]) - low;
        low + ((delta * (scaled as i32 & 255)) >> 8)
    };
    let value = if first > second {
        lookup(second / first)
    } else if second > first {
        0x4000 - lookup(first / second)
    } else if second == 0.0 {
        0
    } else {
        0x2000
    };
    match quadrant {
        0 => value as u16,
        3 => (-value) as u16,
        1 => (0x8000 - value) as u16,
        _ => (value + 0x8000) as u16,
    }
}

fn native_fov(filtered: f32) -> u16 {
    let half = (filtered as u16) >> 1;
    let ratio = native_sine(half) / native_sine(half.wrapping_add(0x4000));
    native_atan(1.0, ratio).wrapping_shl(1)
}

fn response(v: Vec3, p: &[f32; 44], weight: usize, low: usize, high: usize) -> Vec3 {
    Vec3::new(
        (v.x * p[weight]).clamp(p[low], p[high]),
        (v.y * p[weight + 1]).clamp(p[low + 1], p[high + 1]),
        (v.z * p[weight + 2]).clamp(p[low + 2], p[high + 2]),
    )
}

fn map_response(value: f32) -> f32 {
    let t = ((value + 30.0) * f32::from_bits(0x3d88_8889)).clamp(0.0, 4.0);
    let keys = [-1.0, -0.1, 0.0, 0.1, 1.0];
    let index = (t as usize).min(3);
    (keys[index] * (1.0 - (t - index as f32)) + keys[index + 1] * (t - index as f32)) * 30.0
}

fn distance_stretch(speed: f32, maximum: f32) -> f32 {
    if maximum <= 0.0 {
        return 1.0;
    }
    let t = (speed * (4.0 / maximum)).clamp(0.0, 4.0);
    let keys = [1.0, 1.0, 1.02, 1.125, 1.2];
    let index = (t as usize).min(3);
    keys[index] * (1.0 - (t - index as f32)) + keys[index + 1] * (t - index as f32)
}

// Exact executable atan lookup table at 0x8ecb70, SHA 80774c2e5d61
const ATAN_TABLE: [u16; 258] = [
    0, 41, 81, 122, 163, 204, 244, 285, 326, 367, 407, 448, 489, 529, 570, 610, 651, 692, 732, 773,
    813, 854, 894, 935, 975, 1015, 1056, 1096, 1136, 1177, 1217, 1257, 1297, 1337, 1377, 1417,
    1457, 1497, 1537, 1577, 1617, 1656, 1696, 1736, 1775, 1815, 1854, 1894, 1933, 1973, 2012, 2051,
    2090, 2129, 2168, 2207, 2246, 2285, 2324, 2363, 2401, 2440, 2478, 2517, 2555, 2594, 2632, 2670,
    2708, 2746, 2784, 2822, 2860, 2897, 2935, 2973, 3010, 3047, 3085, 3122, 3159, 3196, 3233, 3270,
    3307, 3344, 3380, 3417, 3453, 3490, 3526, 3562, 3599, 3635, 3670, 3706, 3742, 3778, 3813, 3849,
    3884, 3920, 3955, 3990, 4025, 4060, 4095, 4129, 4164, 4199, 4233, 4267, 4302, 4336, 4370, 4404,
    4438, 4471, 4505, 4539, 4572, 4605, 4639, 4672, 4705, 4738, 4771, 4803, 4836, 4869, 4901, 4933,
    4966, 4998, 5030, 5062, 5094, 5125, 5157, 5188, 5220, 5251, 5282, 5313, 5344, 5375, 5406, 5437,
    5467, 5498, 5528, 5559, 5589, 5619, 5649, 5679, 5708, 5738, 5768, 5797, 5826, 5856, 5885, 5914,
    5943, 5972, 6000, 6029, 6058, 6086, 6114, 6142, 6171, 6199, 6227, 6254, 6282, 6310, 6337, 6365,
    6392, 6419, 6446, 6473, 6500, 6527, 6554, 6580, 6607, 6633, 6660, 6686, 6712, 6738, 6764, 6790,
    6815, 6841, 6867, 6892, 6917, 6943, 6968, 6993, 7018, 7043, 7068, 7092, 7117, 7141, 7166, 7190,
    7214, 7238, 7262, 7286, 7310, 7334, 7358, 7381, 7405, 7428, 7451, 7475, 7498, 7521, 7544, 7566,
    7589, 7612, 7635, 7657, 7679, 7702, 7724, 7746, 7768, 7790, 7812, 7834, 7856, 7877, 7899, 7920,
    7942, 7963, 7984, 8005, 8026, 8047, 8068, 8089, 8110, 8131, 8151, 8172, 8192, 8192,
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceleration_up_uses_world_response_independent_of_heading() {
        // Deliberately anisotropic test weights expose both axis permutation
        // and accidental reuse of the heading-local eye/target response.
        // These are test inputs, not claimed original profile values.
        let profile = ChaseProfile {
            index: 2,
            distance: -4.7,
            lateral_offset: 0.0,
            height: 1.0,
            pitch_degrees: 0.0,
            fov_degrees: 78.0,
            acceleration_up: true,
        };
        let mut key = [0.0; 44];
        key[4] = 0.01;
        key[5] = 0.02;
        key[6] = 0.03;
        key[8..11].fill(-10.0);
        key[12..15].fill(10.0);
        for (response_world, expected_native) in [
            (Vec3::X * 30.0, Vec3::new(0.0, -0.6, 1.0)),
            (-Vec3::X * 30.0, Vec3::new(0.0, 0.6, 1.0)),
            (Vec3::Z * 30.0, Vec3::new(0.3, 0.0, 1.0)),
        ] {
            let normalized = expected_native.normalize();
            // 47d3c0 retains filtered native X/Y and replaces native Z by 1.
            let expected = Vec3::new(-normalized.y, 1.0, normalized.x);
            for forward in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
                let output = NativeChase::new(profile, [key; 2]).update(ChaseInput {
                    anchor: Vec3::ZERO,
                    velocity: Vec3::ZERO,
                    forward,
                    response_world,
                    speed: 0.0,
                    stretch_speed: 0.0,
                    distance_scale: 1.0,
                    dt: 0.0,
                    reset: true,
                });
                assert!(
                    output.up.abs_diff_eq(expected, 1e-6),
                    "response {response_world:?}, heading {forward:?}: {:?} != {expected:?}",
                    output.up
                );
            }
        }
    }

    #[test]
    fn native_recompute_flag_carries_normalized_derivative() {
        let mut transition = ScalarTransition::new(0.0, 1.0);
        transition.retarget(1.0);
        transition.advance(0.5);
        assert_eq!(transition.value, 0.5);
        assert_eq!(transition.derivative, 1.5);
        transition.advance(0.5);
        assert_eq!(transition.value, 0.9375);
        assert_eq!(transition.derivative, 0.375);
        assert_eq!(transition.state, 2);
    }
    #[test]
    fn original_stretch_table_is_bounded_and_acceleration_map_is_signed() {
        assert_eq!(distance_stretch(0.0, 80.0), 1.0);
        assert_eq!(distance_stretch(80.0, 80.0), 1.2);
        assert_eq!(distance_stretch(800.0, 80.0), 1.2);
        assert_eq!(map_response(-30.0), -30.0);
        assert_eq!(map_response(0.0), 0.0);
        assert_eq!(map_response(30.0), 30.0);
    }

    #[test]
    fn acquisition_uses_scalar_speed_and_original_teleport_guard() {
        let mut state = VehicleCameraState::default();
        assert_eq!(
            state.update(Vec3::ZERO, Vec3::ZERO, Vec3::Z, 0.1, true),
            Vec3::ZERO
        );
        assert_eq!(
            state.update(Vec3::Z, Vec3::Z, Vec3::Z, 0.1, false),
            Vec3::Z * 10.0
        );
        // A direction change at constant scalar speed adds no new response.
        assert_eq!(
            state.update(Vec3::Z, Vec3::X, Vec3::Z, 0.1, false),
            Vec3::ZERO
        );
        // 301 m/s displacement suppresses the otherwise nonzero speed derivative.
        assert_eq!(
            state.update(Vec3::Z + Vec3::X * 30.1, Vec3::X * 2.0, Vec3::Z, 0.1, false),
            Vec3::ZERO
        );
    }
}
