//! Deterministic synthetic native-body telemetry, not original-game parity.
use glam::{Quat, Vec3};
use nfsmw_vehicle::{
    dynamic_props::{step, DynamicBody},
    native_rigidbody::{NativeForceAccumulator, NativeRigidBody},
    static_collision::Primitive,
    CollisionWorld,
};

fn body(position: Vec3, velocity: Vec3, mass: f32, half: Vec3) -> NativeRigidBody {
    let mut body = NativeRigidBody {
        position: position.to_array(),
        velocity: velocity.to_array(),
        angular_velocity: [0.; 3],
        quaternion: Quat::IDENTITY.to_array(),
        orientation: [0.; 16],
        world_inverse_inertia: [0.; 16],
        local_inertia: [
            mass * (half.y * half.y + half.z * half.z),
            mass * (half.x * half.x + half.z * half.z),
            mass * (half.x * half.x + half.y * half.y),
        ],
        local_com_offset: [0.; 3],
        inverse_mass: 1. / mass,
        forces: NativeForceAccumulator::default(),
        awake: true,
    };
    body.refresh_orientation();
    body
}
fn main() {
    let world =
        CollisionWorld::empty_resident_sector(Vec3::splat(-1000.), Vec3::splat(1000.)).unwrap();
    let shape = [Primitive::Box {
        center: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        half: Vec3::new(1., 0.5, 2.),
    }];
    println!("fixture,speed_kmh,offset_x,tick,vehicle_vz,prop_x,prop_y,prop_z,prop_vx,prop_vy,prop_vz,prop_wx,prop_wy,prop_wz,impact_count,impulse");
    for speed in [20., 60., 120., 180.] {
        for offset in [-1.1, 0., 1.1] {
            let mut car = body(
                Vec3::new(0., 0., -2.273),
                Vec3::Z * (speed / 3.6),
                1300.,
                Vec3::new(1., 0.5, 2.),
            );
            let half = Vec3::new(0.263, 0.370, 0.263);
            let mut prop = body(Vec3::new(offset, 0., 0.), Vec3::ZERO, 100., half);
            prop.awake = false;
            let mut props = vec![DynamicBody::new(1, prop, half)];
            for tick in 0..240 {
                let old = car.clone();
                car.integrate(1. / 120.);
                let report = step(&mut props, &mut car, &old, &shape, &world, 1. / 120., 0.);
                let p = &props[0].body;
                println!("synthetic_native_body,{speed},{offset},{tick},{},{},{},{},{},{},{},{},{},{},{},{}",car.velocity[2],p.position[0],p.position[1],p.position[2],p.velocity[0],p.velocity[1],p.velocity[2],p.angular_velocity[0],p.angular_velocity[1],p.angular_velocity[2],report.impacts.len(),report.impacts.iter().map(|i|i.impulse).sum::<f32>());
            }
        }
    }
}
