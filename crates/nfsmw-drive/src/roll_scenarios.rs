//! Synthetic diagnostic course; does not change playable geography or dynamics.
use glam::{EulerRot, Quat, Vec3};
use nfsmw_vehicle::{CollisionWorld, Input, Triangle, Vehicle, FIXED_DT};
use std::{error::Error, io::Write, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub(crate) fn run(root: &Path, destination: &Path) -> Result<()> {
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let (profile, report) = crate::native_handling::read(root, &attributes, 0)?;
    let config = profile.into_config();
    std::fs::create_dir_all(destination)?;
    std::fs::write(destination.join("profile.txt"), format!("{report}\n{config:#?}\nRoll scenarios: actual throttle warmup to 10/60/160 km/h, 0.5 s full digital steer, both no-throttle and full-throttle variants, then 3.5 s neutral recovery, no injected velocity. Shared recovered playable input adapter. Flat synthetic course only; no original-game measurements. Lateral acceleration is actual world velocity finite difference projected on current native chassis X. Raw quaternion transformed by Y(pi) must agree with renderer Euler YXZ reconstruction. Wheel ordinals are native FR/FL/RR/RL.\n"))?;
    let world = CollisionWorld::new(vec![
        Triangle::new(
            Vec3::new(-500., 0., 500.),
            Vec3::new(500., 0., 500.),
            Vec3::new(500., 0., -4500.),
        ),
        Triangle::new(
            Vec3::new(-500., 0., 500.),
            Vec3::new(500., 0., -4500.),
            Vec3::new(-500., 0., -4500.),
        ),
    ])?;
    for (speed, label) in [(10., "low"), (60., "medium"), (160., "high")] {
        for (steer, direction) in [(1., "left"), (-1., "right")] {
            for powered in [false, true] {
                let case = format!(
                    "{label}_{direction}{}",
                    if powered { "_powered" } else { "" }
                );
                let mut vehicle = Vehicle::spawn(&world, Vec3::ZERO, 0.)?;
                vehicle.configure_powertrain(crate::powertrain::read(&attributes)?.0)?;
                vehicle.configure_powertrain_dynamics(crate::powertrain::read_dynamics(
                    &attributes,
                )?)?;
                let (wheelbase, track) = crate::powertrain::read_steering_dimensions(&attributes)?;
                vehicle.configure_steering_dimensions(wheelbase, track)?;
                vehicle.configure_native_handling(config.clone())?;
                for _ in 0..240 {
                    let input = vehicle.prepare_player_input(Input::default());
                    vehicle.step(input, FIXED_DT, &world);
                }
                for _ in 0..7200 {
                    if vehicle.state.speed * 3.6 >= speed {
                        break;
                    }
                    let input = vehicle.prepare_player_input(Input {
                        throttle: 1.,
                        ..Default::default()
                    });
                    vehicle.step(input, FIXED_DT, &world);
                }
                if vehicle.state.speed * 3.6 < speed {
                    return Err("roll warmup target unreachable".into());
                }
                let mut file = std::io::BufWriter::new(std::fs::File::create(
                    destination.join(format!("{case}.csv")),
                )?);
                let mut headers = "time_s,phase,steer,applied_throttle,applied_brake,speed_kmh,steering_rad,roll_rad,pitch_rad,yaw_rad,wx_radps,wy_radps,wz_radps,lateral_accel_mps2,render_quaternion_error,contact_count,boundary,collision".to_owned();
                for i in 0..4 {
                    headers.push_str(&format!(",wheel{i}_compression_m,wheel{i}_load_n,wheel{i}_lateral_force_n,wheel{i}_contact_nx,wheel{i}_contact_ny,wheel{i}_contact_nz"));
                }
                writeln!(file, "{headers}")?;
                for tick in 0..480 {
                    let t = tick as f32 * FIXED_DT;
                    let raw = Input {
                        steer: if t < 0.5 { steer } else { 0. },
                        throttle: if powered && t < 0.5 { 1. } else { 0. },
                        ..Default::default()
                    };
                    let before = vehicle.state.velocity;
                    let input = vehicle.prepare_player_input(raw);
                    vehicle.step(input, FIXED_DT, &world);
                    let s = &vehicle.state;
                    if !s.velocity.is_finite()
                        || !s.angular_velocity.is_finite()
                        || !s.roll.is_finite()
                        || vehicle.telemetry.boundary_blocked
                        || vehicle.telemetry.collided
                    {
                        return Err(format!(
                            "{label}_{direction}: invalid or contaminated roll sample"
                        )
                        .into());
                    }
                    let pose = vehicle
                        .native_pose_diagnostics()
                        .ok_or("native pose missing")?;
                    let native_q = Quat::from_array(pose.quaternion);
                    let rendered = Quat::from_euler(EulerRot::YXZ, s.yaw, s.pitch, s.roll);
                    let expected = native_q * Quat::from_rotation_y(std::f32::consts::PI);
                    let error = 1. - rendered.dot(expected).abs();
                    let lateral = (s.velocity - before).dot(native_q * Vec3::X) / FIXED_DT;
                    let wheels = vehicle
                        .native_wheel_diagnostics()
                        .ok_or("native wheels missing")?;
                    let mut row = vec![
                        format!("{:.9}", t + FIXED_DT),
                        if t < 0.5 {
                            "turn".into()
                        } else {
                            "recovery".into()
                        },
                    ];
                    row.extend(
                        [
                            raw.steer,
                            input.throttle,
                            input.brake,
                            s.speed * 3.6,
                            s.steering_angle,
                            s.roll,
                            s.pitch,
                            s.yaw,
                            s.angular_velocity.x,
                            s.angular_velocity.y,
                            s.angular_velocity.z,
                            lateral,
                            error,
                        ]
                        .map(|v| format!("{v:.9}")),
                    );
                    row.extend([
                        wheels.iter().filter(|w| w.grounded).count().to_string(),
                        u8::from(vehicle.telemetry.boundary_blocked).to_string(),
                        u8::from(vehicle.telemetry.collided).to_string(),
                    ]);
                    for w in wheels {
                        row.extend(
                            [
                                w.compression_m,
                                w.normal_load_n,
                                w.lateral_force_n,
                                w.contact_normal.unwrap_or([0.; 3])[0],
                                w.contact_normal.unwrap_or([0.; 3])[1],
                                w.contact_normal.unwrap_or([0.; 3])[2],
                            ]
                            .map(|v| format!("{v:.9}")),
                        );
                    }
                    writeln!(file, "{}", row.join(","))?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires original installed assets"]
    fn native_roll_turns_outward_recovers_and_reaches_renderer() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("NFS_MW_ROOT");
        let out =
            std::env::temp_dir().join(format!("nfsmw-roll-regression-{}", std::process::id()));
        run(Path::new(&root), &out).unwrap();
        for suffix in ["", "_powered"] {
            for level in ["low", "medium", "high"] {
                let mut peaks = [0.0_f32; 2];
                for (i, direction) in ["left", "right"].iter().enumerate() {
                    let data = std::fs::read_to_string(
                        out.join(format!("{level}_{direction}{suffix}.csv")),
                    )
                    .unwrap();
                    let mut lines = data.lines();
                    let header: Vec<_> = lines.next().unwrap().split(',').collect();
                    let field = |name: &str| header.iter().position(|h| *h == name).unwrap();
                    let mut end_roll = 0.;
                    let mut count = 0;
                    for line in lines {
                        let row: Vec<_> = line.split(',').collect();
                        assert_eq!(row.len(), header.len());
                        let value = |name: &str| row[field(name)].parse::<f32>().unwrap();
                        let roll = value("roll_rad");
                        if row[field("phase")] == "turn" && roll.abs() > peaks[i].abs() {
                            peaks[i] = roll;
                        }
                        end_roll = roll;
                        assert_eq!(value("contact_count"), 4.);
                        assert_eq!(value("boundary"), 0.);
                        assert_eq!(value("collision"), 0.);
                        assert!(value("render_quaternion_error").abs() < 1e-6);
                        for w in 0..4 {
                            let c = value(&format!("wheel{w}_compression_m"));
                            assert!(c > 0. && c < 8. * 0.0254);
                        }
                        count += 1;
                    }
                    assert_eq!(count, 480);
                    assert!(
                        end_roll.abs() < peaks[i].abs() * 0.2,
                        "body failed to recover"
                    );
                }
                assert!(
                    peaks[0] < 0. && peaks[1] > 0.,
                    "left/right must lean outward"
                );
                assert!(
                    (peaks[0] + peaks[1]).abs() < 0.001,
                    "left/right gross asymmetry"
                );
            }
        }
    }
}
