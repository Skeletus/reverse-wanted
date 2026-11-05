//! Synthetic symmetry invariant: relaunch without resetting rotation/omega.
use glam::{Quat, Vec3};
use nfsmw_vehicle::{
    native_rigidbody::{NativeForceAccumulator, NativeRigidBody},
    static_collision::{resolve_compound, CollisionTriangle, Primitive},
    Triangle,
};

#[test]
fn repeated_centered_impacts_do_not_accumulate_unjustified_yaw() {
    let shapes = [-0.75, 0.75].map(|x| Primitive::Sphere {
        center: Vec3::new(x, 0., 0.),
        radius: 0.3,
    });
    let p = [
        Vec3::new(-20., -20., 0.),
        Vec3::new(20., -20., 0.),
        Vec3::new(20., 20., 0.),
        Vec3::new(-20., 20., 0.),
    ];
    let faces = [[0, 1, 2], [0, 2, 3]].map(|ids| CollisionTriangle {
        owner: None,
        triangle: Triangle::new(p[ids[0]], p[ids[1]], p[ids[2]]),
        sector: 0,
        resource: 0,
        triangle_id: 0x80000000 | ids[1] as u32,
        material: 0,
    });
    for kmh in [30., 90., 180., 220.] {
        let speed = kmh / 3.6;
        let dt = 1. / 120.;
        let mut body = NativeRigidBody {
            position: [0.; 3],
            velocity: [0.; 3],
            angular_velocity: [0.; 3],
            quaternion: Quat::IDENTITY.to_array(),
            orientation: [0.; 16],
            world_inverse_inertia: [0.; 16],
            local_inertia: [2500., 4500., 1000.],
            local_com_offset: [0.; 3],
            inverse_mass: 1. / 1300.,
            forces: NativeForceAccumulator::default(),
            awake: true,
        };
        body.refresh_orientation();
        for impact in 0..16 {
            // Declared relaunch only: retain all orientation/angular motion from
            // the prior impact. This is a numerical fixture, not a drive loop.
            body.position = [0., 0., -0.3 - speed * dt * 0.5];
            body.velocity = [0., 0., speed];
            let mut impulse = 0.;
            let mut angular = Vec3::ZERO;
            let mut peak = 0f32;
            let mut count = 0;
            let mut penetration = 0f32;
            for _ in 0..4 {
                let previous = body.clone();
                body.integrate(dt);
                let contacts = resolve_compound(&mut body, &previous, &shapes, &faces, dt);
                for contact in contacts {
                    impulse += contact.normal_impulse;
                    angular += contact.angular_impulse;
                    penetration = penetration.max(contact.penetration);
                    count += 1;
                }
                peak = peak.max(body.angular_velocity[1].abs());
            }
            let velocity_budget = 128. * f32::EPSILON * speed;
            let angular_budget = velocity_budget / 0.75 * (impact + 1) as f32;
            assert!(count > 0);
            assert!(body.velocity[2].abs() < velocity_budget);
            assert!(peak < angular_budget, "{kmh}km/h impact{impact}: {peak}");
            println!("repeated {kmh}km/h #{impact}: after_speed={} yaw_peak={peak} normal_J={impulse} angular_J={angular:?} contacts={count} penetration={penetration} q={:?}",Vec3::from(body.velocity).length(),body.quaternion);
        }
    }
}
