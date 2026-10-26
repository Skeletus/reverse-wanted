//! Reproducible fifth/sixth force audit; test strip is not playable geography.
use glam::Vec3;
use nfsmw_vehicle::{
    native_manual::TransmissionMode, CollisionWorld, Input, Triangle, Vehicle, FIXED_DT,
};
use std::{error::Error, io::Write, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub(crate) fn run(root: &Path, destination: &Path) -> Result<()> {
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let (profile, report) = crate::native_handling::read(root, &attributes, 0)?;
    let native = profile.into_config();
    let (powertrain, powertrain_report) = crate::powertrain::read(&attributes)?;
    let dynamics = crate::powertrain::read_dynamics(&attributes)?;
    let (wheelbase, track) = crate::powertrain::read_steering_dimensions(&attributes)?;
    let p = |x, z| Vec3::new(x, 0., z);
    let world = CollisionWorld::new(vec![
        Triangle::new(p(-140., 100.), p(140., 100.), p(140., -20000.)),
        Triangle::new(p(-140., 100.), p(140., -20000.), p(-140., -20000.)),
    ])?;
    std::fs::create_dir_all(destination)?;
    std::fs::write(destination.join("profile.txt"),format!("{report}\n{powertrain_report}\nAero:{:?}\nInduction:{:?}\nGear efficiencies:{:?}\nNative surface:{:?}\nDiagnostic flat strip only. Actual full-throttle warmup and manual requests at test speed thresholds60/110/160/220/280km/h; not original input timing. No injected speed, RPM or pose; original collision guards stay active. Hold selected fifth or sixth for60s, then coast10s. Test geography never enters playable Rockport. No NOS.\n",native.aero,native.induction,native.gear_efficiencies,native.surface))?;
    for held_gear in [5, 6] {
        let mut vehicle = Vehicle::spawn(&world, Vec3::ZERO, 0.)?;
        vehicle.configure_powertrain(powertrain.clone())?;
        vehicle.configure_powertrain_dynamics(dynamics.clone())?;
        vehicle.configure_steering_dimensions(wheelbase, track)?;
        vehicle.configure_native_handling(native.clone())?;
        vehicle.set_native_transmission_mode(TransmissionMode::Manual);
        for _ in 0..240 {
            let input = vehicle.prepare_player_input(Input::default());
            vehicle.step(input, FIXED_DT, &world);
        }
        let mut file = std::io::BufWriter::new(std::fs::File::create(
            destination.join(format!("gear{held_gear}.csv")),
        )?);
        let mut header="time_s,phase,gear,shift_request,speed_kmh,accel_mps2,rpm,display_rpm,coupled_omega,engine_accel,net_engine_nm,shaft_torque_nm,effective_ratio,induction_spool,clutch_state,shift_remaining_s,drag_fx,drag_fy,drag_fz,downforce_fx,downforce_fy,downforce_fz,aero_total_fx,aero_total_fy,aero_total_fz,velocity_x,velocity_y,velocity_z,integration_fx,integration_fy,integration_fz,next_fx,next_fy,next_fz,x_m,y_m,z_m,roll,pitch".to_owned();
        for i in 0..4 {
            header.push_str(&format!(",wheel{i}_omega,wheel{i}_slip,wheel{i}_grip_ratio,wheel{i}_long_force,wheel{i}_drive_torque,wheel{i}_load,wheel{i}_compression,wheel{i}_grounded"));
        }
        writeln!(file, "{header}")?;
        let mut held_ticks = 0;
        let mut peak = 0.0_f32;
        for tick in 0..(150 * 120) {
            let current = vehicle.state.gear;
            let speed = vehicle.state.speed * 3.6;
            let threshold = [60., 110., 160., 220., 280.][(current - 1).clamp(0, 4) as usize];
            let request = current < held_gear && speed >= threshold;
            if request && !vehicle.request_manual_shift(1) {
                return Err("high-speed manual warmup request rejected".into());
            }
            let held = vehicle.state.gear == held_gear;
            let coast = held_ticks >= 60 * 120;
            let raw = Input {
                throttle: if coast { 0. } else { 1. },
                ..Default::default()
            };
            let before = vehicle.state.speed;
            let input = vehicle.prepare_player_input(raw);
            vehicle.step(input, FIXED_DT, &world);
            let s = &vehicle.state;
            let b = vehicle.native_body_diagnostics().unwrap();
            let c = vehicle.native_crank_diagnostics().unwrap();
            let wheels = vehicle.native_wheel_diagnostics().unwrap();
            if vehicle.telemetry.collided
                || vehicle.telemetry.boundary_blocked
                || !s.velocity.is_finite()
            {
                return Err(
                    format!("gear{held_gear}: invalid/contact-guard sample at{tick}").into(),
                );
            }
            let phase = if coast {
                "coast"
            } else if held {
                "hold"
            } else {
                "warmup"
            };
            let mut row = vec![
                format!("{:.9}", f64::from(tick + 1) / 120.),
                phase.into(),
                s.gear.to_string(),
                u8::from(request).to_string(),
            ];
            row.extend(
                [
                    s.speed * 3.6,
                    (s.speed - before) / FIXED_DT,
                    s.engine_rpm,
                    vehicle.native_display_rpm().unwrap(),
                    c.coupled_omega,
                    b.engine_accel,
                    b.net_engine_torque_nm,
                    b.shaft_torque_nm,
                    b.effective_ratio,
                    c.induction_spool,
                ]
                .map(|v| format!("{v:.9}")),
            );
            row.push(c.clutch_state.to_string());
            row.push(format!("{:.9}", c.shift_remaining));
            for values in [
                b.aero_drag_n,
                b.aero_downforce_n,
                b.aero_force_n,
                s.velocity.to_array(),
                b.integration_force_n,
                b.next_force_n,
                s.position.to_array(),
            ] {
                row.extend(values.map(|v| format!("{v:.9}")));
            }
            row.extend([s.roll, s.pitch].map(|v| format!("{v:.9}")));
            for w in wheels {
                row.extend(
                    [
                        w.omega_rad_s,
                        w.slip_velocity_mps,
                        w.grip_ratio,
                        w.longitudinal_force_n,
                        w.drive_torque_nm,
                        w.normal_load_n,
                        w.compression_m,
                    ]
                    .map(|v| format!("{v:.9}")),
                );
                row.push(u8::from(w.grounded).to_string());
            }
            writeln!(file, "{}", row.join(","))?;
            peak = peak.max(s.speed * 3.6);
            if held {
                held_ticks += 1;
            }
            if held_ticks >= 70 * 120 {
                break;
            }
        }
        file.flush()?;
        if held_ticks < 70 * 120 {
            return Err(format!("gear{held_gear} warmup/hold incomplete").into());
        }
        println!(
            "gear{held_gear}: peak{peak:.3}km/h; coast end{:.3}km/h",
            vehicle.state.speed * 3.6
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires original installed assets"]
    fn high_gear_force_traces_preserve_manual_selection_and_guards() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("NFS_MW_ROOT");
        let out = std::env::temp_dir().join(format!("nfsmw-high-speed-{}", std::process::id()));
        run(Path::new(&root), &out).unwrap();
        for gear in [5, 6] {
            let text = std::fs::read_to_string(out.join(format!("gear{gear}.csv"))).unwrap();
            let mut lines = text.lines();
            let header: Vec<_> = lines.next().unwrap().split(',').collect();
            let index = |name: &str| header.iter().position(|h| *h == name).unwrap();
            let mut hold = 0;
            let mut coast = 0;
            for line in lines {
                let row: Vec<_> = line.split(',').collect();
                assert_eq!(row.len(), header.len());
                let value = |name: &str| row[index(name)].parse::<f32>().unwrap();
                if row[index("phase")] != "warmup" {
                    assert_eq!(value("gear"), gear as f32);
                }
                if row[index("phase")] == "hold" {
                    hold += 1;
                }
                if row[index("phase")] == "coast" {
                    coast += 1;
                }
                assert!(
                    value("drag_fx") * value("velocity_x") + value("drag_fz") * value("velocity_z")
                        <= 0.01
                );
                assert!(value("speed_kmh").is_finite());
            }
            assert_eq!(hold, 60 * 120);
            assert_eq!(coast, 10 * 120);
        }
    }
}
