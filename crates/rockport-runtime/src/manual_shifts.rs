//! Manual shift comparisons on the existing bounded diagnostic floor.
//! Video lacks button timestamps; speed-matched requests test transition shape,
//! not original input latency or matched launch/road conditions.
use nfsmw_render::{Driver, DrivingInput, Options};
use nfsmw_vehicle::{native_manual::TransmissionMode, FIXED_DT};
use std::{error::Error, io::Write, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct Trace {
    csv: std::io::BufWriter<std::fs::File>,
    ticks: u32,
}
impl Trace {
    fn step(
        &mut self,
        drive: &mut crate::drive::Drive,
        phase: &str,
        input: DrivingInput,
    ) -> Result<()> {
        let before = drive.vehicle.state;
        let before_hud_rpm = drive.hud_frame().rpm;
        drive.step(input, FIXED_DT);
        self.ticks += 1;
        let v = &drive.vehicle;
        let s = &v.state;
        let crank = v.native_crank_diagnostics().ok_or("native crank missing")?;
        let body = v.native_body_diagnostics().ok_or("native body missing")?;
        let wheels = v
            .native_wheel_diagnostics()
            .ok_or("native wheels missing")?;
        if v.telemetry.collided
            || v.telemetry.boundary_blocked
            || !s.velocity.is_finite()
            || !s.engine_rpm.is_finite()
        {
            return Err(format!("{phase}: invalid or contaminated shift scenario").into());
        }
        write!(self.csv,"{:.9},{phase},{},{},{:.9},{:.9},{:.9},{:.9},{:.9},{},{},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9}",
            f64::from(self.ticks) / 120., input.shift_delta,
            drive.last_shift_accepted.map_or(-1, i32::from),
            input.throttle,input.brake,before.speed*3.6,s.speed*3.6,before.engine_rpm,
            before.gear,s.gear,s.engine_rpm,crank.coupled_omega,crank.shift_remaining,
            crank.clutch_remaining,crank.clutch_duration,body.shaft_torque_nm,s.roll,s.pitch)?;
        write!(self.csv, ",{}", crank.clutch_state)?;
        write!(
            self.csv,
            ",{:.9},{:.9}",
            before_hud_rpm,
            drive.hud_frame().rpm
        )?;
        for w in wheels {
            write!(
                self.csv,
                ",{:.9},{:.9},{:.9},{:.9},{:.9},{}",
                w.omega_rad_s,
                w.longitudinal_force_n,
                w.normal_load_n,
                w.compression_m,
                w.brake_torque_nm,
                u8::from(w.grounded)
            )?;
        }
        writeln!(self.csv)?;
        Ok(())
    }
}
fn throttle() -> DrivingInput {
    DrivingInput {
        throttle: 1.,
        ..Default::default()
    }
}
fn shift(delta: i8) -> DrivingInput {
    DrivingInput {
        shift_delta: delta,
        ..throttle()
    }
}
fn warmup(trace: &mut Trace, drive: &mut crate::drive::Drive, kmh: f32) -> Result<()> {
    for _ in 0..7200 {
        if drive.vehicle.state.speed * 3.6 >= kmh {
            return Ok(());
        }
        trace.step(drive, "warmup", throttle())?;
    }
    Err(format!(
        "manual gear{} cannot reach {kmh} km/h; actual{}",
        drive.vehicle.state.gear,
        drive.vehicle.state.speed * 3.6
    )
    .into())
}
pub(crate) fn run(root: &Path, destination: &Path, capture: Option<Options>) -> Result<()> {
    std::fs::create_dir_all(destination)?;
    let (mut scene, mut drive, report) = crate::drive::load(root)?;
    drive.diagnostic_flat_scene(&mut scene)?;
    drive
        .vehicle
        .set_native_transmission_mode(TransmissionMode::Manual);
    // Check the setter separately from integration: no manufactured RPM or
    // driven-wheel change, no added rejection while its timer is positive.
    let initial = drive.vehicle.native_crank_diagnostics().unwrap();
    let wheels = drive.vehicle.native_wheel_diagnostics().unwrap();
    if !drive.vehicle.request_manual_shift(1) {
        return Err("direct manual request failed".into());
    }
    let changed = drive.vehicle.native_crank_diagnostics().unwrap();
    if changed.engine_omega != initial.engine_omega
        || changed.coupled_omega != initial.coupled_omega
        || drive
            .vehicle
            .native_wheel_diagnostics()
            .unwrap()
            .iter()
            .zip(wheels)
            .any(|(after, before)| after.omega_rad_s != before.omega_rad_s)
        || (changed.shift_remaining - 0.6325).abs() > 1e-6
        || changed.clutch_state != 2
    {
        return Err("manual setter overwrote rotation or native shift state".into());
    }
    drive.step(throttle(), FIXED_DT); // Native crank requests timed engagement.
    let timed = drive.vehicle.native_crank_diagnostics().unwrap();
    if timed.clutch_state != 1 || !drive.vehicle.request_manual_shift(1) {
        return Err("manual timed shift rejected".into());
    }
    let interrupted = drive.vehicle.native_crank_diagnostics().unwrap();
    if interrupted.clutch_state != timed.clutch_state
        || interrupted.clutch_remaining != timed.clutch_remaining
        || interrupted.engine_omega != timed.engine_omega
        || (interrupted.shift_remaining - 0.4175).abs() > 1e-6
    {
        return Err("manual action restarted existing timed clutch or RPM".into());
    }
    drive.reset();
    std::fs::write(destination.join("profile.txt"),format!("{report}\nManual mode, Q/E action path before native pedal preparation. Original car assets and native suspension/forces/crank/clutch are unchanged. Bounded flat diagnostic floor only; playable geography unchanged. No injected RPM, wheel speed, chassis velocity or orientation. Full throttle is a TEST input, not recovered original pedal timing. Warmup to79/128km/h approximates the recording's first two manual upshift speeds. Video events(32.3,32.4]1->2 and(33.9,34.0]2->3 lack key timestamps: no matched latency or time-to-speed claim. Captures use the recovered Engine+180 filtered RPM feed and domain9500 ->10000 dial; physical crank RPM is logged separately. Alternate HUD RPM interface remains unresolved.\n"))?;
    let mut header="time_s,phase,shift_delta,accepted,raw_throttle,raw_brake,before_speed_kmh,speed_kmh,before_rpm,before_gear,gear,rpm,coupled_omega,shift_remaining_s,clutch_remaining_s,clutch_duration_s,shaft_torque_nm,roll_rad,pitch_rad,clutch_state,before_hud_rpm,hud_rpm".to_owned();
    for i in 0..4 {
        header.push_str(&format!(",wheel{i}_omega,wheel{i}_long_force,wheel{i}_load,wheel{i}_compression,wheel{i}_brake_torque,wheel{i}_grounded"));
    }
    let mut trace = Trace {
        csv: std::io::BufWriter::new(std::fs::File::create(destination.join("manual.csv"))?),
        ticks: 0,
    };
    writeln!(trace.csv, "{header}")?;
    for _ in 0..240 {
        trace.step(&mut drive, "settle", DrivingInput::default())?;
    }
    warmup(&mut trace, &mut drive, 79.)?;
    for _ in 0..120 {
        trace.step(&mut drive, "first_limiter_hold", throttle())?;
    }
    if drive.vehicle.state.gear != 1 {
        return Err("manual first gear auto-shifted".into());
    }
    let mut frames = Vec::new();
    for (name, target_speed, expected) in [("first-second", 79., 2), ("second-third", 128., 3)] {
        warmup(&mut trace, &mut drive, target_speed)?;
        let before_rpm = drive.vehicle.state.engine_rpm;
        trace.step(&mut drive, &format!("{name}-request"), shift(1))?;
        if drive.last_shift_accepted != Some(true) || drive.vehicle.state.gear != expected {
            return Err(format!("{name} rejected").into());
        }
        let crank = drive.vehicle.native_crank_diagnostics().unwrap();
        if crank.clutch_state != 1 || (crank.clutch_duration - 0.25).abs() > 1e-6 {
            return Err("native higher-gear clutch request changed".into());
        }
        std::fs::write(
            destination.join(format!("{name}-request-vehicle.txt")),
            drive.telemetry(),
        )?;
        frames.push((format!("{name}-request"), drive.frame(), drive.hud_frame()));
        let request_rpm = drive.vehicle.state.engine_rpm;
        for tick in 1..=180 {
            trace.step(&mut drive, &format!("{name}-response"), throttle())?;
            if [12, 30, 60, 120].contains(&tick) {
                let label = format!("{name}-after-{tick:03}");
                std::fs::write(
                    destination.join(format!("{label}-vehicle.txt")),
                    drive.telemetry(),
                )?;
                frames.push((label, drive.frame(), drive.hud_frame()));
            }
        }
        println!(
            "{name}: RPM before{before_rpm:.2},request tick{request_rpm:.2},after1.5s{:.2}",
            drive.vehicle.state.engine_rpm
        );
    }
    // Native fully manual requests have no extra shift-timer rejection.
    for expected in [4, 5, 6] {
        trace.step(&mut drive, "rapid_up", shift(1))?;
        if drive.last_shift_accepted != Some(true) || drive.vehicle.state.gear != expected {
            return Err("rapid manual request was filtered".into());
        }
    }
    trace.step(&mut drive, "top_reject", shift(1))?;
    if drive.last_shift_accepted != Some(false) || drive.vehicle.state.gear != 6 {
        return Err("top gear action escaped clamp".into());
    }
    trace.step(&mut drive, "downshift", shift(-1))?;
    if drive.last_shift_accepted != Some(true) || drive.vehicle.state.gear != 5 {
        return Err("manual downshift failed".into());
    }
    // Reset must preserve selected mode and restore ordinary first-gear spawn.
    drive.reset();
    if drive.vehicle.native_transmission_mode() != Some(TransmissionMode::Manual)
        || drive.vehicle.state.gear != 1
    {
        return Err("manual reset mode/gear lost".into());
    }
    for _ in 0..240 {
        trace.step(&mut drive, "reset_settle", DrivingInput::default())?;
    }
    trace.step(
        &mut drive,
        "first_neutral",
        DrivingInput {
            shift_delta: -1,
            ..Default::default()
        },
    )?;
    if drive.last_shift_accepted != Some(true) || drive.vehicle.state.gear != 0 {
        return Err("manual first to neutral failed".into());
    }
    trace.step(
        &mut drive,
        "neutral_lower_reject",
        DrivingInput {
            shift_delta: -1,
            ..Default::default()
        },
    )?;
    if drive.last_shift_accepted != Some(false) {
        return Err("manual delta entered reverse from neutral".into());
    }
    for _ in 0..120 {
        trace.step(&mut drive, "neutral_rev", throttle())?;
        if drive.vehicle.state.gear != 0
            || drive
                .vehicle
                .native_body_diagnostics()
                .unwrap()
                .shaft_torque_nm
                != 0.
        {
            return Err("neutral delivered drivetrain torque or auto-selected first".into());
        }
    }
    trace.step(&mut drive, "neutral_first", shift(1))?;
    if drive.vehicle.state.gear != 1 || drive.last_shift_accepted != Some(true) {
        return Err("neutral to first failed".into());
    }
    drive.reset();
    for _ in 0..240 {
        trace.step(&mut drive, "reverse_settle", DrivingInput::default())?;
    }
    let brake = DrivingInput {
        brake: 1.,
        ..Default::default()
    };
    trace.step(&mut drive, "pedal_reverse", brake)?;
    if drive.vehicle.state.gear != -1 {
        return Err("existing pedal reverse selection changed".into());
    }
    trace.step(
        &mut drive,
        "reverse_manual_reject",
        DrivingInput {
            shift_delta: 1,
            ..brake
        },
    )?;
    if drive.last_shift_accepted != Some(false) || drive.vehicle.state.gear != -1 {
        return Err("manual action escaped original reverse gate".into());
    }
    trace.step(&mut drive, "pedal_forward", throttle())?;
    if drive.vehicle.state.gear != 1 {
        return Err("existing reverse/forward pedal selection changed".into());
    }
    trace.csv.flush()?;
    if let Some(mut options) = capture {
        options.capture_dir = Some(destination.into());
        nfsmw_render::capture_driving_frames(scene, options, frames, drive.hud_assets())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires original installed assets"]
    fn manual_mode_shift_scenarios_and_reset_preserve_native_dynamics() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("NFS_MW_ROOT");
        let output =
            std::env::temp_dir().join(format!("nfsmw-manual-shifts-{}", std::process::id()));
        run(Path::new(&root), &output, None).unwrap();
    }
}
