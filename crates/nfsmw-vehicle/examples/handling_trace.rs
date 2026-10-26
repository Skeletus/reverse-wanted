//! M5 baseline capture. This measures the provisional model, not original-game equivalence.
use glam::Vec3;
use nfsmw_vehicle::{CollisionWorld, Config, Input, PowertrainConfig, Triangle, Vehicle, FIXED_DT};
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scenario = std::env::args()
        .nth(1)
        .ok_or("scenario: acceleration | braking | circle | steering | cornering")?;
    if !["acceleration", "braking", "circle", "steering", "cornering"].contains(&scenario.as_str())
    {
        return Err("unknown scenario".into());
    }
    let p = |x, z| Vec3::new(x, 0., z);
    let mut ground = Vec::new();
    for x in -15..15 {
        for z in -15..15 {
            let (x, z) = (x as f32 * 200., z as f32 * 200.);
            ground.push(Triangle::new(
                p(x, z),
                p(x + 200., z),
                p(x + 200., z + 200.),
            ));
            ground.push(Triangle::new(
                p(x, z),
                p(x + 200., z + 200.),
                p(x, z + 200.),
            ));
        }
    }
    let world = CollisionWorld::new(ground)?;
    // Original ecar dimensions, expressed about the axle midpoint in Rust coordinates.
    let config = Config {
        wheel_offsets: [
            p(-0.91, -1.365),
            p(0.91, -1.365),
            p(-0.91, 1.365),
            p(0.91, 1.365),
        ],
        wheel_radius: 0.33,
    };
    let mut car = Vehicle::spawn_with_config(&world, Vec3::ZERO, 0., config)?;
    // M3 confirmed base powertrain values; mass/efficiency remain provisional.
    car.configure_powertrain(PowertrainConfig {
        torque_lb_ft: [170., 251., 340., 428., 467., 452., 411., 375., 350.],
        rpm_min: 800.,
        rpm_max: 9500.,
        rpm_limit: 8500.,
        forward_gears: vec![4.1, 2.53, 1.67, 1.23, 1., 0.83],
        reverse_ratio: 3.2,
        final_drive: 3.4,
        mass_kg: 1300.,
        efficiency: 0.85,
    })?;
    // Explicit switch preserves M5 baseline captures for before/after comparison.
    if std::env::args().any(|arg| arg == "--integrated") {
        car.configure_powertrain_dynamics(
            nfsmw_vehicle::native_powertrain::PowertrainDynamicsConfig {
                drag_factors: vec![0.7, 0.8, 0.9],
                rotational_scale: 10.,
                idle_rpm: 800.,
                domain_upper_rpm: 9500.,
                limiter_rpm: 8500.,
            },
        )?;
        car.configure_steering_dimensions(2.73, 1.608)?;
    }
    // Braking begins at 100 km/h. Other dynamic tests enter at the stated speed.
    car.state.speed = match scenario.as_str() {
        "braking" => 100. / 3.6,
        "circle" => 10. / 3.6,
        "steering" | "cornering" => 60. / 3.6,
        _ => 0.,
    };
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "time_s,x_m,y_m,z_m,yaw_rad,speed_mps,steering_rad,rpm,gear,throttle,brake,steer,handbrake,collision,boundary")?;
    let duration = if scenario == "acceleration" { 30. } else { 15. };
    for tick in 0..=(duration / FIXED_DT).round() as usize {
        let time = tick as f64 / 120.;
        let input = match scenario.as_str() {
            "acceleration" => Input {
                throttle: 1.,
                ..Input::default()
            },
            "braking" => Input {
                brake: 1.,
                ..Input::default()
            },
            // Coasting avoids introducing a speed-controller algorithm absent from the game.
            "circle" => Input {
                steer: 1.,
                ..Input::default()
            },
            "steering" => Input {
                steer: if (1. ..3.).contains(&time) { 1. } else { 0. },
                ..Input::default()
            },
            _ => Input {
                throttle: 0.5,
                steer: if time >= 1. { 0.5 } else { 0. },
                ..Input::default()
            },
        };
        let s = car.state;
        writeln!(
            out,
            "{time:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{},{},{},{},{},{},{}",
            s.position.x,
            s.position.y,
            s.position.z,
            s.yaw,
            s.speed,
            s.steering_angle,
            s.engine_rpm,
            s.gear,
            input.throttle,
            input.brake,
            input.steer,
            u8::from(input.handbrake),
            u8::from(car.telemetry.collided),
            u8::from(car.telemetry.boundary_blocked)
        )?;
        if tick < (duration / FIXED_DT).round() as usize {
            car.step(input, FIXED_DT, &world);
        }
    }
    Ok(())
}
