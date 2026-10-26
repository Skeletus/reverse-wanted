//! Synthetic integration fixtures, NOT BMW parameters or original-game parity.
use nfsmw_vehicle::{
    native_force_path::{ForcePathConfig, NativeForcePath, WheelForceInput},
    native_rigidbody::{NativeForceAccumulator, NativeRigidBody},
    native_suspension::{ContactHit, SuspensionParams, WheelContactState},
    native_tire::{NativeTireState, TireCurve, TireGlobals, TireParams, TireSurface},
};

fn fixture() -> NativeForcePath {
    let globals = TireGlobals {
        brake_units: 1.0,
        brake_scale: 1.0,
        handbrake_scale: 1.0,
        slip_epsilon: 0.0001,
        speed_threshold: 0.4,
        friction_threshold: 1.0,
        wheel_inertia: 2.0,
        traction_boost: 1.5,
        traction_boost_inverse: 2.0 / 3.0,
        force_epsilon: 0.001,
        turns_to_radians: std::f32::consts::TAU,
        torque_filter: 0.5,
        spin_damping: 0.0,
        rear_speed_start: 0.0,
        rear_speed_scale: 1.0,
        rear_grip_slope: 0.0,
        rear_grip_base: 1.0,
        reverse_epsilon: -0.0001,
        angle_curve_scale: 180.0,
        load_curve_scale: 0.0008,
        lateral_scale: 1,
        lateral_force_scale: 2500.0,
        lock_brake_scale: 1.0,
        lock_spin_scale: 1.0,
    };
    let suspension = SuspensionParams {
        progressive: 0.0,
        spring_stiffness: 25000.0,
        compression_damping: 100.0,
        rebound_damping: 100.0,
        digression_velocity: 1.0,
        digression_exponent: 1.0,
        damping_cutoff_per_context_mass: 100.0,
    };
    let tires = TireParams {
        brake_torque: 20.0,
        brake_lock_factor: 1.0,
        handbrake_torque: 20.0,
        lateral_coefficient: 1.0,
        sliding_coefficient: 1.0,
        grip_coefficient: 1.0,
    };
    let config = ForcePathConfig {
        mass: 1000.0,
        wheel_positions: [
            [-0.75, -0.5, 1.25],
            [0.75, -0.5, 1.25],
            [-0.75, -0.5, -1.25],
            [0.75, -0.5, -1.25],
        ],
        suspension: [suspension; 2],
        ride_offset: [0.1; 2],
        max_travel: [0.2; 2],
        anti_roll: [100.0; 2],
        tires: [tires; 2],
        globals,
        curves: std::array::from_fn(|i| TireCurve {
            samples: vec![0.0, i as f32],
            x_min: 0.0,
            reciprocal_step: 1.0,
        }),
        // Explicit manufactured monotonic table exercises the recovered integer
        // interpolation. It is not the executable's trigonometric table.
        angle_table: std::array::from_fn(|i| (i * 32) as u16),
        gravity: 9.81,
        velocity_epsilon: 0.0001,
        quarter_mass_scale: 0.25,
        yaw_scale: 1.0,
        context_class_is_one: false,
        class_one_yaw_scale: 1.6,
    };
    let mut body = NativeRigidBody {
        position: [0.0, 0.5, 0.0],
        velocity: [0.0; 3],
        angular_velocity: [0.0; 3],
        quaternion: [0.0, 0.0, 0.0, 1.0],
        orientation: [0.0; 16],
        world_inverse_inertia: [0.0; 16],
        local_inertia: [1000.0; 3],
        local_com_offset: [0.0; 3],
        inverse_mass: 0.001,
        forces: NativeForceAccumulator::default(),
        awake: true,
    };
    body.refresh_orientation();
    let wheels = std::array::from_fn(|i| NativeTireState {
        radius: 0.5,
        normal_load: 2500.0,
        lateral_multiplier: 1.0,
        friction_multiplier: 1.0,
        wheel_index: i,
        grip_ratio: 1.0,
        lateral_grip: 1.0,
        longitudinal_grip: 1.0,
        slip_threshold: 100.0,
        curve_multiplier: 1.0,
        capacity_multiplier: 1.0,
        spin_direction: 1,
        ..Default::default()
    });
    NativeForcePath {
        config,
        body,
        wheels,
        compression: [0.1; 4],
        contacts: [WheelContactState::default(); 4],
        wheel_forces: [[0.0; 3]; 4],
        grounded: [false; 4],
    }
}

fn inputs(steer: f32) -> [WheelForceInput; 4] {
    std::array::from_fn(|i| WheelForceInput {
        // A deliberately explicit flat native plane, rather than host triangle
        // selection. Normal generation and its .9999 cap have separate tests.
        contact: Some(ContactHit {
            point: [0.0; 3],
            normal: [0.0, 1.0, 0.0],
        }),
        forward: if i < 2 {
            [steer.sin(), 0.0, steer.cos()]
        } else {
            [0.0, 0.0, 1.0]
        },
        surface: TireSurface {
            spin_damping: 1.0,
            longitudinal: 1.0,
            lateral: 1.0,
        },
    })
}
fn rolling(path: &mut NativeForcePath, velocity: [f32; 3]) {
    path.body.velocity = velocity;
    for wheel in &mut path.wheels {
        wheel.omega = velocity[2] / wheel.radius;
        wheel.last_long_speed = velocity[2];
        wheel.grip_ratio = 0.5;
        wheel.spin_direction = 0;
    }
}

#[test]
fn symmetric_loaded_contact_produces_support_without_yaw() {
    let mut path = fixture();
    path.begin_body_step(0.01);
    path.accumulate_wheel_forces(0.01, inputs(0.0));
    assert_eq!(path.grounded, [true; 4]);
    for wheel in path.wheel_forces {
        assert_eq!(wheel, [0.0, 2500.0, 0.0]);
    }
    assert_eq!(path.body.forces.torque, [0.0; 3]);
    assert!((path.body.forces.force[1] - 190.0).abs() < 0.01);
    path.begin_body_step(0.01);
    assert!(path.body.velocity[1] > 0.0);
    assert_eq!(path.body.angular_velocity, [0.0; 3]);
}

#[test]
fn lateral_sliding_force_reaches_body_and_reduces_lateral_velocity() {
    let mut path = fixture();
    rolling(&mut path, [2.0, 0.0, 10.0]);
    path.accumulate_wheel_forces(0.01, inputs(0.0));
    assert!(path.wheel_forces.iter().all(|f| f[0] < 0.0));
    assert!(path.body.forces.force[0] < 0.0);
    assert!(path.body.forces.torque[1].abs() < 0.001);
    path.begin_body_step(0.01);
    assert!(path.body.velocity[0] < 2.0 && path.body.velocity[0] > 0.0);
    assert!(path.body.velocity.iter().all(|v| v.is_finite()));
}

#[test]
fn front_steering_generates_opposite_yaw_for_opposite_inputs() {
    let mut right = fixture();
    rolling(&mut right, [0.0, 0.0, 10.0]);
    let mut left = right.clone();
    right.accumulate_wheel_forces(0.01, inputs(0.1));
    left.accumulate_wheel_forces(0.01, inputs(-0.1));
    assert!(right.body.forces.torque[1] > 0.0);
    assert!(left.body.forces.torque[1] < 0.0);
    assert!((right.body.forces.torque[1] + left.body.forces.torque[1]).abs() < 0.01);
    right.begin_body_step(0.01);
    left.begin_body_step(0.01);
    assert!(right.body.angular_velocity[1] > 0.0 && left.body.angular_velocity[1] < 0.0);
}

#[test]
fn body_pass_consumes_previous_force_once_then_clears_and_seeds_gravity() {
    let mut path = fixture();
    path.body.forces.force = [1000.0, 2000.0, 0.0];
    path.body.forces.torque = [0.0, 1000.0, 0.0];
    path.begin_body_step(0.1);
    assert!((path.body.velocity[0] - 0.1).abs() < 1e-6);
    assert!((path.body.velocity[1] - 0.2).abs() < 1e-6);
    assert_eq!(path.body.forces.force, [0.0, -9810.0, 0.0]);
    assert_eq!(path.body.forces.torque, [0.0; 3]);
    path.begin_body_step(0.1);
    assert!((path.body.velocity[0] - 0.1).abs() < 1e-6);
    assert!((path.body.velocity[1] + 0.781).abs() < 1e-5);
    assert!((path.body.angular_velocity[1] - 0.1).abs() < 1e-6);
}

#[test]
fn caller_resets_wheel_torque_accumulators_before_each_force_pass() {
    let mut path = fixture();
    rolling(&mut path, [0.0, 0.0, 10.0]);
    for _ in 0..2 {
        // The original caller 68dfe0 resets these before drivetrain assignment.
        // The force kernel deliberately does not own or silently repeat it.
        for wheel in &mut path.wheels {
            wheel.drive_torque = 0.0;
            wheel.other_torque = 0.0;
            wheel.brake = 0.5;
        }
        path.accumulate_wheel_forces(0.01, inputs(0.0));
        assert!(path.wheels.iter().all(|w| w.other_torque == -10.0));
        path.begin_body_step(0.01);
    }
}

#[test]
fn partial_and_full_separation_suppress_forces_despite_native_retention() {
    for lost in [1, 2, 4] {
        let mut path = fixture();
        path.accumulate_wheel_forces(0.01, inputs(0.0));
        assert_eq!(path.grounded, [true; 4]);
        // Synthetic step: remaining wheels find a raised platform while the
        // missing wheels retain the old lower plane. Lift exceeds ride reach.
        path.body.position[1] += 0.5;
        let mut next = inputs(0.0);
        for (i, input) in next.iter_mut().enumerate() {
            input.contact = if i < lost {
                None
            } else {
                Some(ContactHit {
                    point: [0.0, 0.5, 0.0],
                    normal: [0.0, 1.0, 0.0],
                })
            };
        }
        path.accumulate_wheel_forces(0.01, next);
        assert_eq!(path.grounded.iter().filter(|v| **v).count(), 4 - lost);
        for i in 0..lost {
            assert_eq!(path.compression[i], 0.0);
            assert_eq!(path.wheel_forces[i], [0.0; 3]);
            assert_eq!(path.wheels[i].normal_load, 0.0);
            assert_eq!(path.wheels[i].longitudinal_force, 0.0);
            assert_eq!(path.wheels[i].lateral_force, 0.0);
        }
        // Zero prior compression does not revoke native fallback consent.
        // Retained geometry remains too far away to exert ground forces;
        // finite-domain invalidation is separately owned by the world adapter.
        path.accumulate_wheel_forces(0.01, next);
        assert!(path.contacts[..lost].iter().all(|c| c.retained.is_some()));
        assert!(path.grounded[..lost].iter().all(|g| !g));
        assert!(path.wheel_forces[..lost].iter().all(|f| *f == [0.; 3]));
    }
}

#[test]
fn airborne_body_falls_and_rotates_without_wheel_support() {
    let mut path = fixture();
    path.accumulate_wheel_forces(0.01, inputs(0.0));
    path.body.position[1] = 10.0;
    let missing = inputs(0.0).map(|mut input| {
        input.contact = None;
        input
    });
    path.accumulate_wheel_forces(0.01, missing);
    path.body.forces = NativeForceAccumulator::default();
    path.body.forces.force[1] = -path.config.mass * path.config.gravity;
    path.body.angular_velocity = [0.2, 0.3, 0.4];
    let start_y = path.body.position[1];
    let start_q = path.body.quaternion;
    for _ in 0..20 {
        path.begin_body_step(0.01);
        path.accumulate_wheel_forces(0.01, missing);
        assert_eq!(path.grounded, [false; 4]);
        assert_eq!(path.wheel_forces, [[0.0; 3]; 4]);
        assert_eq!(path.body.forces.force, [0.0, -9810.0, 0.0]);
    }
    assert!((path.body.velocity[1] + 9.81 * 0.2).abs() < 1e-5);
    assert!(path.body.position[1] < start_y);
    assert_ne!(path.body.quaternion, start_q);
    let norm = path.body.quaternion.iter().map(|v| v * v).sum::<f32>();
    assert!((norm - 1.0).abs() < 1e-5);
}

#[test]
fn landing_recovers_load_and_applies_angular_response_only_on_first_contact() {
    let mut path = fixture();
    path.compression = [0.0; 4];
    path.body.angular_velocity = [0.4, 0.6, 0.8];
    path.accumulate_wheel_forces(0.01, inputs(0.0));
    assert_eq!(path.grounded, [true; 4]);
    assert_eq!(path.body.angular_velocity, [0.4, 0.3, 0.4]);
    assert!(path.wheels.iter().all(|w| w.normal_load > 0.0));
    path.accumulate_wheel_forces(0.01, inputs(0.0));
    assert_eq!(path.body.angular_velocity, [0.4, 0.3, 0.4]);
}

#[test]
fn slope_and_one_wheel_step_change_suspension_and_body_moments() {
    let mut slope = fixture();
    let normal = [0.0, 1.0 / 1.0025_f32.sqrt(), -0.05 / 1.0025_f32.sqrt()];
    let ramp = inputs(0.0).map(|mut input| {
        input.contact = Some(ContactHit {
            point: [0.0; 3],
            normal,
        });
        input
    });
    slope.accumulate_wheel_forces(0.01, ramp);
    assert_eq!(slope.grounded, [true; 4]);
    assert!(slope.compression[0] > slope.compression[2]);
    assert!(slope.body.forces.torque[0].abs() > 1.0);
    let mut uneven = fixture();
    let mut stepped = inputs(0.0);
    stepped[0].contact.as_mut().unwrap().point[1] = 0.05;
    uneven.accumulate_wheel_forces(0.01, stepped);
    assert!(uneven.compression[0] > uneven.compression[1]);
    assert!(uneven.wheel_forces[0][1] > uneven.wheel_forces[1][1]);
    assert!(uneven.body.forces.torque[2].abs() > 1.0);
    assert_eq!(uneven.body.quaternion, [0.0, 0.0, 0.0, 1.0]);
}

#[test]
fn synthetic_drop_lands_finitely_at_multiple_timesteps() {
    for dt in [1.0 / 60.0, 1.0 / 120.0, 1.0 / 240.0] {
        let mut path = fixture();
        path.body.position[1] = 1.5;
        path.compression = [0.0; 4];
        path.body.forces.force[1] = -path.config.mass * path.config.gravity;
        let mut was_airborne = false;
        let mut landed = false;
        for _ in 0..(2.0 / dt) as usize {
            path.begin_body_step(dt);
            path.accumulate_wheel_forces(dt, inputs(0.0));
            if path.grounded.iter().any(|v| *v) {
                landed |= was_airborne;
            } else {
                was_airborne = true;
                assert_eq!(path.wheel_forces, [[0.0; 3]; 4]);
            }
            assert!(path
                .body
                .position
                .iter()
                .chain(path.body.velocity.iter())
                .chain(path.body.quaternion.iter())
                .all(|v| v.is_finite()));
            assert!(path.compression.iter().all(|v| *v >= 0.0 && *v <= 0.2));
            assert!(path.wheel_forces.iter().flatten().all(|v| v.is_finite()));
        }
        assert!(was_airborne && landed, "dt={dt}");
    }
}

#[test]
fn both_front_wheels_step_and_steep_transition_preserve_finite_pitch_response() {
    let mut path = fixture();
    path.accumulate_wheel_forces(0.01, inputs(0.0));
    path.body.forces = NativeForceAccumulator::default();
    let mut stepped = inputs(0.0);
    for input in &mut stepped[..2] {
        input.contact.as_mut().unwrap().point[1] = 0.05;
    }
    path.accumulate_wheel_forces(0.01, stepped);
    assert_eq!(path.compression[0], path.compression[1]);
    assert!(path.compression[0] > path.compression[2]);
    assert!(path.body.forces.torque[0].abs() > 1.0);
    assert!(path.body.forces.torque[2].abs() < 1e-4);
    path.begin_body_step(0.01);
    assert!(path.body.angular_velocity[0].abs() > 0.0);

    // Synthetic 36.9-degree front surface at the same raised edge; this is
    // not a recovered Rockport curb or a native broadphase selection test.
    for input in &mut stepped[..2] {
        input.contact = Some(ContactHit {
            point: [0.0, 0.05, 1.25],
            normal: [0.0, 0.8, -0.6],
        });
    }
    path.accumulate_wheel_forces(0.01, stepped);
    assert!(path.grounded[..2].iter().all(|v| *v));
    assert!(path.wheel_forces.iter().flatten().all(|v| v.is_finite()));
    assert!(path.compression.iter().all(|c| *c >= 0.0 && *c <= 0.2));
}

#[test]
fn one_wheel_grass_surface_changes_its_force_without_changing_other_wheels() {
    let mut asphalt = fixture();
    rolling(&mut asphalt, [2.0, 0.0, 10.0]);
    for wheel in &mut asphalt.wheels {
        wheel.omega += 3.0;
        wheel.drive_torque = 100.0;
    }
    let mut mixed = asphalt.clone();
    let mut surfaces = inputs(0.0);
    // Original asset coefficients from M5 tire-inputs.md; explicit synthetic
    // assignment does not validate collision material lookup or hold timers.
    surfaces[0].surface = TireSurface {
        spin_damping: 6.0,
        longitudinal: 0.7,
        lateral: 0.6,
    };
    asphalt.accumulate_wheel_forces(0.01, inputs(0.0));
    mixed.accumulate_wheel_forces(0.01, surfaces);
    assert!(asphalt.wheels[0].lateral_force.abs() > 0.0);
    assert!(mixed.wheels[0].lateral_force.abs() < asphalt.wheels[0].lateral_force.abs());
    assert_ne!(
        mixed.wheels[0].longitudinal_force,
        asphalt.wheels[0].longitudinal_force
    );
    assert_eq!(mixed.wheels[0].normal_load, asphalt.wheels[0].normal_load);
    assert_eq!(mixed.wheel_forces[1..], asphalt.wheel_forces[1..]);
}

#[test]
fn road_edge_query_miss_alone_preserves_original_consented_plane_fallback() {
    let mut path = fixture();
    path.accumulate_wheel_forces(0.01, inputs(0.0));
    let previous_compression = path.compression;
    // Mimic moving beyond supplied geometry while retaining positive spring
    // compression. 789cc0 explicitly restores prior valid bit on a consented
    // miss: do not fabricate contact loss by imposing triangle containment here.
    path.body.position[0] += 20.0;
    let missing = inputs(0.0).map(|mut input| {
        input.contact = None;
        input
    });
    path.accumulate_wheel_forces(0.01, missing);
    assert_eq!(path.grounded, [true; 4]);
    assert_eq!(path.compression, previous_compression);
    assert!(path.contacts.iter().all(|c| c.retained.is_some()));
    assert!(path.wheel_forces.iter().all(|f| f[1] > 0.0));
    // Geometry selection alone cannot prove original road-edge parity; actual
    // loss after vertical separation is covered by the independent loss test.
}

#[test]
fn native_fallback_consent_is_independent_of_previous_compression() {
    let mut path = fixture();
    path.accumulate_wheel_forces(0.01, inputs(0.0));
    // 6716cc pushes literal one as 789cc0's fifth argument. Prior positive
    // compression controls its third argument (cached-triangle fast path).
    path.compression = [0.; 4];
    path.grounded = [false; 4];
    let missing = inputs(0.0).map(|mut input| {
        input.contact = None;
        input
    });
    path.accumulate_wheel_forces(0.01, missing);
    assert_eq!(path.grounded, [true; 4]);
    assert!(path.contacts.iter().all(|c| c.retained.is_some()));
    // Finite-world invalidation belongs to the playable adapter; this test
    // intentionally exercises the recovered native helper in isolation.
}
