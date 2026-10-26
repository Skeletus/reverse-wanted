//! Diagnostic synthetic courses only; these never change playable geography.
use glam::Vec3;
use nfsmw_vehicle::{CollisionWorld, Input, Triangle, Vehicle, FIXED_DT};
use std::{error::Error, io::Write, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn course(slope: f32) -> Result<CollisionWorld> {
    let p = |x, z| Vec3::new(x, slope * z, z);
    Ok(CollisionWorld::new(vec![
        Triangle::new(p(-500., 500.), p(500., 500.), p(500., -4500.)),
        Triangle::new(p(-500., 500.), p(500., -4500.), p(-500., -4500.)),
    ])?)
}
fn append(row: &mut Vec<String>, values: impl IntoIterator<Item = f32>) {
    row.extend(values.into_iter().map(|v| format!("{v:.9}")));
}
pub(crate) fn run(root: &Path, destination: &Path) -> Result<()> {
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let (profile, report) = crate::native_handling::read(root, &attributes, 0)?;
    let native = profile.into_config();
    std::fs::create_dir_all(destination)?;
    std::fs::write(destination.join("profile.txt"), format!("{report}\nSynthetic flat and +/-3 percent slope diagnostic courses. Inputs are direct physics inputs except recovered_keyboard_* through shared native pedal arithmetic with the declared HOST signed-forward-m/s speed adapter; original speed-cache units/producer/cadence remain unresolved. keyboard_brake_hold is the historical host S heuristic, not the recovered adapter. Time begins after 2s suspension settling. Every row records the just-completed tick; body forces entering integration belong to the previous tick. These are reconstruction measurements, not original game measurements.\n"))?;
    for (name, slope, target, duration) in [
        ("idle_first_flat", 0., 0., 20.),
        ("idle_first_positive_z_grade", 0.03, 0., 20.),
        ("idle_first_negative_z_grade", -0.03, 0., 20.),
        ("brake_hold_flat", 0., 5. / 3.6, 20.),
        ("brake_then_neutral_flat", 0., 5. / 3.6, 20.),
        ("brake_hold_positive_z_grade", 0.03, 0., 20.),
        ("brake_hold_negative_z_grade", -0.03, 0., 20.),
        ("keyboard_brake_hold", 0., 5. / 3.6, 3.),
        ("partial_throttle", 0., 0., 10.),
        ("full_launch", 0., 0., 15.),
        ("upshift_downshift", 0., 0., 30.),
        ("reverse_to_forward", 0., 0., 15.),
        ("recovered_keyboard_idle_flat", 0., 0., 20.),
        ("recovered_keyboard_idle_positive_z_grade", 0.03, 0., 20.),
        ("recovered_keyboard_idle_negative_z_grade", -0.03, 0., 20.),
        ("recovered_keyboard_brake_release", 0., 10. / 3.6, 20.),
        ("recovered_keyboard_brake_hold", 0., 5. / 3.6, 3.),
        ("recovered_keyboard_partial", 0., 0., 10.),
        ("recovered_keyboard_launch", 0., 0., 15.),
        ("recovered_keyboard_reverse_forward", 0., 0., 15.),
    ] {
        let world = course(slope)?;
        let mut vehicle = Vehicle::spawn(&world, Vec3::ZERO, 0.)?;
        vehicle.configure_powertrain(crate::powertrain::read(&attributes)?.0)?;
        vehicle.configure_powertrain_dynamics(crate::powertrain::read_dynamics(&attributes)?)?;
        let (wheelbase, track) = crate::powertrain::read_steering_dimensions(&attributes)?;
        vehicle.configure_steering_dimensions(wheelbase, track)?;
        vehicle.configure_native_handling(native.clone())?;
        let recovered_keyboard = name.starts_with("recovered_keyboard_");
        for _ in 0..240 {
            let input = if recovered_keyboard {
                vehicle.prepare_player_input(Input::default())
            } else {
                Input::default()
            };
            vehicle.step(input, FIXED_DT, &world);
        }
        for _ in 0..3600 {
            if target == 0. || vehicle.state.speed >= target {
                break;
            }
            let input = Input {
                throttle: 1.,
                ..Default::default()
            };
            let input = if recovered_keyboard {
                vehicle.prepare_player_input(input)
            } else {
                input
            };
            vehicle.step(input, FIXED_DT, &world);
        }
        if target > 0. && vehicle.state.speed + 0.01 < target {
            return Err(format!("{name}: warmup target unreachable").into());
        }
        let origin = vehicle.state.position;
        let mut prior = origin;
        let mut file = std::io::BufWriter::new(std::fs::File::create(
            destination.join(format!("{name}.csv")),
        )?);
        let mut headers: Vec<String> = "time_s,slope_z,phase,raw_throttle,raw_brake,throttle,brake,handbrake,x_m,y_m,z_m,step_dx_m,step_dy_m,step_dz_m,speed_mps,hud_unrounded_kmh,hud_rounded_kmh,rpm,gear,vx_mps,vy_mps,vz_mps,wx_radps,wy_radps,wz_radps,clutch_state,clutch_remaining_s,clutch_duration_s,engine_omega,coupled_omega,launch_flags,shaft_torque_nm,net_engine_nm,engine_accel,effective_ratio,stop_action,awake,automatic_shift_remaining_s,automatic_manual_lockout_s,automatic_candidate".split(',').map(str::to_owned).collect();
        for field in [
            "integration_position_before",
            "integration_velocity_before",
            "integrated_position",
            "integrated_velocity",
            "integration_force_n",
            "integration_torque_nm",
            "next_force_before_stop_n",
            "next_torque_before_stop_nm",
            "next_force_n",
            "next_torque_nm",
            "velocity_before_stop",
            "velocity_after_stop",
        ] {
            for axis in ["x", "y", "z"] {
                headers.push(format!("{field}_{axis}"));
            }
        }
        for i in 0..4 {
            for field in [
                "omega_radps",
                "drive_torque_nm",
                "other_torque_nm",
                "filtered_torque_nm",
                "long_force_n",
                "lat_force_n",
                "normal_load_n",
                "compression_m",
                "slip_mps",
                "last_long_speed_mps",
                "brake_input",
                "handbrake_input",
                "brake_torque_nm",
                "handbrake_torque_nm",
                "locked",
                "grounded",
                "normal_x",
                "normal_y",
                "normal_z",
                "point_x",
                "point_y",
                "point_z",
                "force_x",
                "force_y",
                "force_z",
            ] {
                headers.push(format!("{field}_{i}"));
            }
        }
        writeln!(file, "{}", headers.join(","))?;
        let mut released = false;
        for tick in 0..(duration / FIXED_DT).round() as usize {
            let t = tick as f32 * FIXED_DT;
            let (phase, raw_input) = match name {
                "recovered_keyboard_brake_release" => {
                    // Reproduce release at the displayed zero; subsequent idle
                    // braking must establish the actual stop. This is a test
                    // input transition, never a physics velocity clamp.
                    if vehicle.state.speed.abs() < 0.5 / 3.6 {
                        released = true;
                    }
                    if released {
                        ("released", Input::default())
                    } else {
                        (
                            "braking",
                            Input {
                                brake: 1.,
                                ..Default::default()
                            },
                        )
                    }
                }
                "recovered_keyboard_brake_hold" => (
                    "braking",
                    Input {
                        brake: 1.,
                        ..Default::default()
                    },
                ),
                "recovered_keyboard_partial" => (
                    "partial",
                    Input {
                        throttle: 0.3,
                        ..Default::default()
                    },
                ),
                "recovered_keyboard_launch" => (
                    "launch",
                    Input {
                        throttle: 1.,
                        ..Default::default()
                    },
                ),
                "recovered_keyboard_reverse_forward" => {
                    if t < 3. {
                        (
                            "reverse_request",
                            Input {
                                brake: 1.,
                                ..Default::default()
                            },
                        )
                    } else {
                        (
                            "forward_request",
                            Input {
                                throttle: 1.,
                                ..Default::default()
                            },
                        )
                    }
                }
                "brake_then_neutral_flat" => {
                    if vehicle.state.speed.abs() < 0.001 {
                        released = true;
                    }
                    if released {
                        ("released", Input::default())
                    } else {
                        (
                            "braking",
                            Input {
                                brake: 1.,
                                ..Default::default()
                            },
                        )
                    }
                }
                "brake_hold_flat"
                | "brake_hold_positive_z_grade"
                | "brake_hold_negative_z_grade" => (
                    "braking",
                    Input {
                        brake: 1.,
                        ..Default::default()
                    },
                ),
                "keyboard_brake_hold" => {
                    if vehicle.state.speed <= 0.1 {
                        (
                            "reverse",
                            Input {
                                throttle: -1.,
                                ..Default::default()
                            },
                        )
                    } else {
                        (
                            "braking",
                            Input {
                                brake: 1.,
                                ..Default::default()
                            },
                        )
                    }
                }
                "partial_throttle" => (
                    "partial",
                    Input {
                        throttle: 0.3,
                        ..Default::default()
                    },
                ),
                "full_launch" => (
                    "launch",
                    Input {
                        throttle: 1.,
                        ..Default::default()
                    },
                ),
                "upshift_downshift" => {
                    if t < 15. {
                        (
                            "acceleration",
                            Input {
                                throttle: 1.,
                                ..Default::default()
                            },
                        )
                    } else {
                        (
                            "braking",
                            Input {
                                brake: 0.5,
                                ..Default::default()
                            },
                        )
                    }
                }
                "reverse_to_forward" => {
                    if t < 3. {
                        (
                            "reverse",
                            Input {
                                throttle: -1.,
                                ..Default::default()
                            },
                        )
                    } else if vehicle.state.speed < -0.1 {
                        (
                            "direction_brake",
                            Input {
                                brake: 1.,
                                ..Default::default()
                            },
                        )
                    } else {
                        (
                            "forward",
                            Input {
                                throttle: 1.,
                                ..Default::default()
                            },
                        )
                    }
                }
                _ => ("idle", Input::default()),
            };
            let input = if recovered_keyboard {
                vehicle.prepare_player_input(raw_input)
            } else {
                raw_input
            };
            vehicle.step(input, FIXED_DT, &world);
            let s = &vehicle.state;
            if !s.position.is_finite()
                || !s.velocity.is_finite()
                || vehicle.telemetry.collided
                || vehicle.telemetry.boundary_blocked
            {
                return Err(format!("{name}: contaminated scenario at {t}").into());
            }
            let c = vehicle
                .native_crank_diagnostics()
                .ok_or("missing crank diagnostics")?;
            let b = vehicle
                .native_body_diagnostics()
                .ok_or("missing body diagnostics")?;
            let mut row = vec![
                format!("{:.9}", (tick + 1) as f64 / 120.),
                slope.to_string(),
                phase.into(),
            ];
            append(
                &mut row,
                [
                    raw_input.throttle,
                    raw_input.brake,
                    input.throttle,
                    input.brake,
                    f32::from(u8::from(input.handbrake)),
                ],
            );
            append(&mut row, (s.position - origin).to_array());
            append(&mut row, (s.position - prior).to_array());
            prior = s.position;
            append(&mut row, [s.speed, s.speed * 3.6]);
            row.push(format!("{:.0}", s.speed * 3.6));
            append(&mut row, [s.engine_rpm, s.gear as f32]);
            append(&mut row, s.velocity.to_array());
            append(&mut row, s.angular_velocity.to_array());
            append(
                &mut row,
                [
                    c.clutch_state as f32,
                    c.clutch_remaining,
                    c.clutch_duration,
                    c.engine_omega,
                    c.coupled_omega,
                    c.launch_flags as f32,
                    b.shaft_torque_nm,
                    b.net_engine_torque_nm,
                    b.engine_accel,
                    b.effective_ratio,
                    b.stop_action as f32,
                    f32::from(u8::from(b.awake)),
                ],
            );
            let automatic = vehicle
                .native_automatic_diagnostics()
                .ok_or("missing automatic diagnostics")?;
            append(
                &mut row,
                [
                    automatic.shift_remaining,
                    automatic.manual_lockout,
                    automatic.candidate as f32,
                ],
            );
            for vector in [
                b.integration_position_before,
                b.integration_velocity_before,
                b.integrated_position,
                b.integrated_velocity,
                b.integration_force_n,
                b.integration_torque_nm,
                b.next_force_before_stop_n,
                b.next_torque_before_stop_nm,
                b.next_force_n,
                b.next_torque_nm,
                b.velocity_before_stop,
                b.velocity_after_stop,
            ] {
                append(&mut row, vector);
            }
            for w in vehicle
                .native_wheel_diagnostics()
                .ok_or("missing wheel diagnostics")?
            {
                append(
                    &mut row,
                    [
                        w.omega_rad_s,
                        w.drive_torque_nm,
                        w.other_torque_nm,
                        w.filtered_torque_nm,
                        w.longitudinal_force_n,
                        w.lateral_force_n,
                        w.normal_load_n,
                        w.compression_m,
                        w.slip_velocity_mps,
                        w.last_longitudinal_velocity_mps,
                        w.brake_input,
                        w.handbrake_input,
                        w.brake_torque_nm,
                        w.handbrake_torque_nm,
                        f32::from(u8::from(w.locked)),
                        f32::from(u8::from(w.grounded)),
                    ],
                );
                append(&mut row, w.contact_normal.unwrap_or([f32::NAN; 3]));
                append(&mut row, w.contact_point.unwrap_or([f32::NAN; 3]));
                append(&mut row, w.world_force_n);
            }
            assert_eq!(row.len(), headers.len());
            writeln!(file, "{}", row.join(","))?;
        }
        println!("Captured low-speed scenario {name}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires original installed assets"]
    fn recovered_keyboard_idle_brake_holds_flat_vehicle_after_settling() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("NFS_MW_ROOT");
        let root = Path::new(&root);
        let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let native = crate::native_handling::read(root, &attributes, 0)
            .unwrap()
            .0
            .into_config();
        let world = course(0.).unwrap();
        let mut vehicle = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap();
        vehicle
            .configure_powertrain(crate::powertrain::read(&attributes).unwrap().0)
            .unwrap();
        vehicle
            .configure_powertrain_dynamics(crate::powertrain::read_dynamics(&attributes).unwrap())
            .unwrap();
        let (wheelbase, track) = crate::powertrain::read_steering_dimensions(&attributes).unwrap();
        vehicle
            .configure_steering_dimensions(wheelbase, track)
            .unwrap();
        vehicle.configure_native_handling(native).unwrap();
        for _ in 0..240 {
            let input = vehicle.prepare_player_input(Input::default());
            vehicle.step(input, FIXED_DT, &world);
        }
        let origin = vehicle.state.position;
        for _ in 0..2400 {
            let input = vehicle.prepare_player_input(Input::default());
            assert_eq!(input.throttle, 0.);
            assert!(input.brake > 0.99, "original idle-brake dependency missing");
            vehicle.step(input, FIXED_DT, &world);
            assert!(vehicle.state.velocity.length() < 0.00001);
            assert_eq!(vehicle.native_body_diagnostics().unwrap().stop_action, 1);
        }
        assert!((vehicle.state.position - origin).length() < 0.00001);
    }
}
