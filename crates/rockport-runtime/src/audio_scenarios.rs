//! Reproducible audio diagnostics using the playable vehicle and realtime DSP.
//! The bounded flat floor is a test fixture; playable geography is unchanged.
use crate::{
    audio::{Audio, Diagnostics, Realtime},
    audio_output::Render,
    audio_state::{Mailbox, State},
};
use nfsmw_render::{Driver, DrivingInput};
use nfsmw_vehicle::{native_manual::TransmissionMode, FIXED_DT};
use std::{
    error::Error,
    io::Write,
    path::Path,
    sync::{atomic::Ordering, Arc},
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const SAMPLE_RATE: u32 = 48000;
const FRAMES_PER_TICK: usize = 400;

fn throttle(value: f32) -> DrivingInput {
    DrivingInput {
        throttle: value,
        ..Default::default()
    }
}

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    seconds: f32,
    target_kmh: f32,
    manual: bool,
}
const CASES: [Case; 11] = [
    Case {
        name: "idle",
        seconds: 3.,
        target_kmh: 0.,
        manual: false,
    },
    Case {
        name: "stationary_steering",
        seconds: 3.,
        target_kmh: 0.,
        manual: false,
    },
    Case {
        name: "gentle_acceleration",
        seconds: 5.,
        target_kmh: 0.,
        manual: false,
    },
    Case {
        name: "automatic_accel_coast_brake",
        seconds: 10.,
        target_kmh: 0.,
        manual: false,
    },
    Case {
        name: "manual_79_128_kmh_shifts",
        seconds: 8.,
        target_kmh: 0.,
        manual: true,
    },
    Case {
        name: "first_gear_high_rpm",
        seconds: 6.,
        target_kmh: 0.,
        manual: true,
    },
    Case {
        name: "corner_40_kmh",
        seconds: 2.5,
        target_kmh: 40.,
        manual: false,
    },
    Case {
        name: "corner_100_kmh",
        seconds: 2.5,
        target_kmh: 100.,
        manual: false,
    },
    Case {
        name: "corner_160_kmh",
        seconds: 2.5,
        target_kmh: 160.,
        manual: false,
    },
    Case {
        name: "brake_wheel_lock_handbrake",
        seconds: 5.,
        target_kmh: 100.,
        manual: false,
    },
    Case {
        name: "stop_pause_reset_resume",
        seconds: 6.,
        target_kmh: 0.,
        manual: false,
    },
];

#[derive(Default)]
struct Measurements {
    stems: Option<Vec<[f32; 5]>>,
    frames: u64,
    clipped: u64,
    peak: f32,
    energy: f64,
    max_adjacent_delta: f32,
    previous: [f32; 2],
    active_tire_ticks: u64,
    tire_starts: u64,
    previous_generations: [u64; 7],
    gear_changes: u64,
    previous_gear: Option<i32>,
    max_rpm: f32,
    max_kmh: f32,
    max_mapped_rpm: f32,
}
impl Measurements {
    fn sample(&mut self, pair: [f32; 2], pcm: &mut Vec<i16>) -> Result<()> {
        for (channel, value) in pair.into_iter().enumerate() {
            if !value.is_finite() {
                return Err("nonfinite rendered audio sample".into());
            }
            self.clipped += u64::from(value.abs() > 1.);
            self.peak = self.peak.max(value.abs());
            self.energy += f64::from(value) * f64::from(value);
            self.max_adjacent_delta = self
                .max_adjacent_delta
                .max((value - self.previous[channel]).abs());
            self.previous[channel] = value;
            // WAV/device conversion is the same explicit saturation boundary;
            // measured peak/clipping above are retained before saturation.
            pcm.push(
                (value.clamp(-1., 1.) * 32768.)
                    .round_ties_even()
                    .clamp(-32768., 32767.) as i16,
            );
        }
        self.frames += 1;
        Ok(())
    }
    fn tick(&mut self, state: State, renderer: &Realtime) {
        self.max_rpm = self.max_rpm.max(state.rpm);
        self.max_kmh = self.max_kmh.max(state.speed * 3.6);
        self.max_mapped_rpm = self.max_mapped_rpm.max(renderer.last_engine.mapped_rpm);
        self.active_tire_ticks +=
            u64::from(renderer.last_skid.iter().any(|v| v.playing && v.gain > 0.));
        for (voice, old) in renderer
            .last_skid
            .iter()
            .zip(&mut self.previous_generations)
        {
            if voice.generation != *old {
                self.tire_starts += 1;
            }
            *old = voice.generation;
        }
        if self.previous_gear.is_some_and(|gear| gear != state.gear) {
            self.gear_changes += 1;
        }
        self.previous_gear = Some(state.gear);
    }
    fn rms(&self) -> f64 {
        (self.energy / (self.frames.max(1) * 2) as f64).sqrt()
    }
}

fn wav(path: &Path, pcm: &[i16]) -> Result<()> {
    let bytes = u32::try_from(pcm.len().checked_mul(2).ok_or("WAV size overflow")?)?;
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    file.write_all(b"RIFF")?;
    file.write_all(&(36u32.checked_add(bytes).ok_or("WAV RIFF size overflow")?).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    file.write_all(&1u16.to_le_bytes())?; // PCM
    file.write_all(&2u16.to_le_bytes())?;
    file.write_all(&SAMPLE_RATE.to_le_bytes())?;
    file.write_all(&(SAMPLE_RATE * 4).to_le_bytes())?;
    file.write_all(&4u16.to_le_bytes())?;
    file.write_all(&16u16.to_le_bytes())?;
    file.write_all(b"data")?;
    file.write_all(&bytes.to_le_bytes())?;
    for sample in pcm {
        file.write_all(&sample.to_le_bytes())?;
    }
    file.flush()?;
    Ok(())
}

fn write_stems(directory: &Path, frames: &[[f32; 5]]) -> Result<()> {
    std::fs::create_dir_all(directory)?;
    let bytes = u32::try_from(frames.len().checked_mul(4).ok_or("stem size overflow")?)?;
    for (index, name) in [
        "gin_acceleration",
        "gin_deceleration",
        "car66",
        "tires",
        "car_tranny",
    ]
    .into_iter()
    .enumerate()
    {
        let mut file = std::io::BufWriter::new(std::fs::File::create(
            directory.join(format!("{name}.wav")),
        )?);
        file.write_all(b"RIFF")?;
        file.write_all(
            &bytes
                .checked_add(36)
                .ok_or("stem RIFF overflow")?
                .to_le_bytes(),
        )?;
        file.write_all(b"WAVEfmt ")?;
        file.write_all(&16u32.to_le_bytes())?;
        file.write_all(&3u16.to_le_bytes())?; // IEEE float, retain unclipped source amplitude.
        file.write_all(&1u16.to_le_bytes())?;
        file.write_all(&SAMPLE_RATE.to_le_bytes())?;
        file.write_all(&(SAMPLE_RATE * 4).to_le_bytes())?;
        file.write_all(&4u16.to_le_bytes())?;
        file.write_all(&32u16.to_le_bytes())?;
        file.write_all(b"data")?;
        file.write_all(&bytes.to_le_bytes())?;
        for frame in frames {
            if !frame[index].is_finite() {
                return Err("nonfinite stem".into());
            }
            file.write_all(&frame[index].to_le_bytes())?;
        }
        file.flush()?;
    }
    std::fs::write(directory.join("README.txt"), "Attribution only: 48000 Hz mono IEEE float WAV, original gain and sample phase, no normalization or saturation. Ginsu acceleration/deceleration, all CAR66 voices, all tires, and CAR_TRANNY are measured within one runtime render. Grouped stems may sum with different f32 rounding than the original sequential mixed output; use the adjacent stereo WAV for exact mix comparison. These are diagnostic exports, never runtime assets.")?;
    Ok(())
}

fn finite_and_guarded(drive: &crate::drive::Drive, phase: &str) -> Result<()> {
    let s = drive.vehicle.state;
    if drive.vehicle.telemetry.collided
        || drive.vehicle.telemetry.boundary_blocked
        || !s.position.is_finite()
        || !s.velocity.is_finite()
        || !s.angular_velocity.is_finite()
        || ![s.engine_rpm, s.roll, s.pitch, s.yaw]
            .into_iter()
            .all(f32::is_finite)
    {
        return Err(
            format!("{phase}: nonfinite physics or collision/boundary contamination").into(),
        );
    }
    Ok(())
}

fn header(file: &mut impl Write) -> Result<()> {
    let mut fields: Vec<String> = "time_s,phase,throttle,brake,steer,handbrake,shift_delta,shift_accepted,paused,reset_serial,x,y,z,speed_kmh,crank_rpm,filtered_rpm,mapped_rpm,gear,clutch_state,clutch_remaining,shift_remaining,net_engine_torque,roll,pitch,wx,wy,wz,accel_gain,decel_gain,rpm_delta_average,accel_q15,decel_q15,physics_collided,physics_boundary,pcm_peak,clipped_samples,grain_rejections,invalid_commands".split(',').map(str::to_owned).collect();
    for i in 0..4 {
        for field in [
            "omega",
            "slip_velocity",
            "lateral_velocity",
            "grip_ratio",
            "load",
            "compression",
            "long_force",
            "lat_force",
            "grounded",
            "locked",
            "brake_torque",
            "handbrake_torque",
        ] {
            fields.push(format!("wheel{i}_{field}"));
        }
    }
    for i in 0..7 {
        for field in ["sample", "playing", "gain", "pitch", "generation"] {
            fields.push(format!("voice{i}_{field}"));
        }
    }
    for i in 0..22 {
        fields.push(format!("skid_param{i}"));
    }
    for field in [
        "scaled_longitudinal",
        "scaled_lateral",
        "scaled_load",
        "grip_loss",
    ] {
        for i in 0..4 {
            fields.push(format!("skid_{field}_{i}"));
        }
    }
    fields.extend([
        "skid_front_contact_group".into(),
        "skid_rear_contact_group".into(),
    ]);
    fields.push("engine_auxiliary_q15".into());
    for i in 0..8 {
        for field in ["sample", "playing", "gain", "pitch", "generation"] {
            fields.push(format!("engine_bank_voice{i}_{field}"));
        }
    }
    for i in 0..26 {
        fields.push(format!("engine_bank_param{i}"));
    }
    fields.extend(
        [
            "audio_input_normalized_rpm",
            "audio_shaped_normalized_rpm",
            "audio_control_rpm",
            "audio_filtered_throttle_percent",
            "audio_engine_rpm",
            "audio_engine_rpm_delta",
            "audio_shift_state",
            "audio_shift_transition",
            "audio_engine_gain_q15",
            "audio_throttle_history_reset",
            "audio_delta_history_reset",
            "audio_gain_smoothing",
            "audio_shift_active",
            "audio_shift_rpm",
            "audio_shift_throttle_percent",
            "audio_shift_feedback_rpm",
            "audio_shift_gain_envelope",
            "audio_shift_rpm_oscillator",
            "audio_shift_throttle_oscillator",
            "audio_shift_gain_oscillator",
            "audio_shift_scheduled_event",
        ]
        .map(str::to_owned),
    );
    writeln!(file, "{}", fields.join(","))?;
    Ok(())
}

#[allow(clippy::too_many_arguments)] // Explicit synchronized physics/audio diagnostic sample.
fn row(
    file: &mut impl Write,
    drive: &crate::drive::Drive,
    renderer: &Realtime,
    input: DrivingInput,
    phase: &str,
    time: f64,
    measurements: &Measurements,
) -> Result<()> {
    let s = drive.vehicle.state;
    let audio = renderer.state();
    let wheels = drive
        .vehicle
        .native_wheel_diagnostics()
        .ok_or("native wheel diagnostics missing")?;
    let d = &renderer.diagnostics;
    let mut values = vec![
        format!("{time:.9}"),
        phase.to_owned(),
        input.throttle.to_string(),
        input.brake.to_string(),
        input.steering.to_string(),
        u8::from(input.handbrake).to_string(),
        input.shift_delta.to_string(),
        drive.last_shift_accepted.map_or(-1, i32::from).to_string(),
        u8::from(audio.paused).to_string(),
        audio.reset_serial.to_string(),
    ];
    values.extend(
        [
            s.position.x,
            s.position.y,
            s.position.z,
            audio.speed * 3.6,
            audio.rpm,
            audio.sound_rpm,
            renderer.last_engine.mapped_rpm,
        ]
        .map(|x| format!("{x:.9}")),
    );
    values.extend([audio.gear.to_string(), audio.clutch_state.to_string()]);
    values.extend(
        [
            audio.clutch_remaining,
            audio.shift_remaining,
            audio.engine_torque,
            s.roll,
            s.pitch,
            s.angular_velocity.x,
            s.angular_velocity.y,
            s.angular_velocity.z,
        ]
        .map(|x| format!("{x:.9}")),
    );
    values.extend([
        renderer.last_engine.acceleration_voice_gain.to_string(),
        renderer.last_engine.deceleration_voice_gain.to_string(),
        renderer.last_engine.rpm_delta_average.to_string(),
        renderer.last_engine.acceleration_q15.to_string(),
        renderer.last_engine.deceleration_q15.to_string(),
        u8::from(drive.vehicle.telemetry.collided).to_string(),
        u8::from(drive.vehicle.telemetry.boundary_blocked).to_string(),
        measurements.peak.to_string(),
        measurements.clipped.to_string(),
        d.rejected_regions.load(Ordering::Relaxed).to_string(),
        d.invalid_commands.load(Ordering::Relaxed).to_string(),
    ]);
    for wheel in wheels {
        values.extend(
            [
                wheel.omega_rad_s,
                wheel.slip_velocity_mps,
                wheel.lateral_velocity_mps,
                wheel.grip_ratio,
                wheel.normal_load_n,
                wheel.compression_m,
                wheel.longitudinal_force_n,
                wheel.lateral_force_n,
            ]
            .map(|x| format!("{x:.9}")),
        );
        values.extend([
            u8::from(wheel.grounded).to_string(),
            u8::from(wheel.locked).to_string(),
            wheel.brake_torque_nm.to_string(),
            wheel.handbrake_torque_nm.to_string(),
        ]);
    }
    for voice in renderer.last_skid {
        values.extend([
            voice.sample_index.to_string(),
            u8::from(voice.playing).to_string(),
            voice.gain.to_string(),
            voice.pitch.to_string(),
            voice.generation.to_string(),
        ]);
    }
    values.extend(renderer.last_packet.words.map(|v| v.to_string()));
    for signals in [
        renderer.last_packet.scaled_longitudinal,
        renderer.last_packet.scaled_lateral,
        renderer.last_packet.scaled_load,
        renderer.last_packet.grip_loss,
    ] {
        values.extend(signals.map(|v| v.to_string()));
    }
    values.extend(
        renderer
            .last_packet
            .contact_groups
            .map(|v| u8::from(v).to_string()),
    );
    values.push(renderer.last_engine.auxiliary_q15.to_string());
    for voice in renderer.last_engine_bank {
        values.extend([
            voice.sample_index.to_string(),
            u8::from(voice.playing).to_string(),
            voice.gain.to_string(),
            voice.pitch.to_string(),
            voice.generation.to_string(),
        ]);
    }
    values.extend(renderer.last_engine_packet.map(|v| v.to_string()));
    values.extend(
        [
            renderer.last_engine.input_normalized_rpm,
            renderer.last_engine.shaped_normalized_rpm,
            renderer.last_engine.control_rpm,
            renderer.last_engine.filtered_throttle_percent,
            renderer.last_engine.audio_engine_rpm,
            renderer.last_engine.audio_engine_rpm_delta,
        ]
        .map(|v| format!("{v:.9}")),
    );
    values.extend([
        renderer.last_engine.shift_state.to_string(),
        renderer.last_engine.shift_transition.to_string(),
        renderer.last_engine.engine_gain_q15.to_string(),
        u8::from(renderer.last_engine.throttle_history_reset).to_string(),
        u8::from(renderer.last_engine.delta_history_reset).to_string(),
        u8::from(renderer.last_engine.gain_smoothing).to_string(),
        u8::from(renderer.last_shift.active).to_string(),
    ]);
    values.extend(
        [
            renderer.last_shift.rpm,
            renderer.last_shift.throttle_percent,
            renderer.last_shift.feedback_rpm,
            renderer.last_shift.gain_envelope,
            renderer.last_shift.rpm_oscillator,
            renderer.last_shift.throttle_oscillator,
            renderer.last_shift.gain_oscillator,
        ]
        .map(|v| format!("{v:.9}")),
    );
    values.push(u8::from(renderer.last_shift.scheduled_shift_event).to_string());
    if values
        .iter()
        .any(|v| v == "NaN" || v == "inf" || v == "-inf")
    {
        return Err("nonfinite audio trace parameter".into());
    }
    writeln!(file, "{}", values.join(","))?;
    Ok(())
}

fn tick_audio(
    renderer: &mut Realtime,
    mailbox: &Mailbox,
    state: State,
    measurements: &mut Measurements,
    pcm: &mut Vec<i16>,
) -> Result<()> {
    mailbox.publish(state);
    renderer.begin_buffer();
    for _ in 0..FRAMES_PER_TICK {
        measurements.sample(renderer.next_stereo(), pcm)?;
        if let Some(stems) = &mut measurements.stems {
            stems.push(renderer.mixer.last_stems);
        }
    }
    measurements.tick(state, renderer);
    Ok(())
}

pub(crate) fn run(root: &Path, destination: &Path) -> Result<()> {
    run_with_stems(root, destination, false)
}

/// Same renderer and commands; diagnostic stems never mute or rerender voices.
pub(crate) fn run_with_stems(root: &Path, destination: &Path, capture_stems: bool) -> Result<()> {
    std::fs::create_dir_all(destination)?;
    let mut summary =
        std::io::BufWriter::new(std::fs::File::create(destination.join("summary.csv"))?);
    writeln!(summary,"scenario,frames,seconds,peak_before_saturation,rms_before_saturation,clipped_channel_samples,max_adjacent_delta,active_tire_ticks,tire_starts,gear_changes,max_crank_rpm,max_kmh,max_mapped_rpm,grain_rejections,invalid_commands,collision_steps,boundary_steps")?;
    std::fs::write(
        destination.join("README.txt"),
        concat!(
            "M5 vehicle audio offline diagnostics\n\n",
            "48000 Hz stereo PCM16 WAV. Original source assets are decoded at load. ",
            "Each 120 Hz playable physics tick publishes its actual audio snapshot, ",
            "then the exact realtime DSP renders 400 frames. Control and graph clocks, ",
            "Ginsu and the native skid graph use the playable audio path.\n\n",
            "The 500 m diagnostic flat floor is isolated from playable geography. ",
            "Warmup uses two seconds of natural settling followed by actual ",
            "acceleration to the named speed. No speed, RPM or pose is injected. ",
            "Warmup audio maintains DSP state but is omitted from each WAV and CSV.\n\n",
            "Gentle acceleration uses throttle 0.25, an explicit diagnostic input. ",
            "Its name describes the input, not a proven forward launch: the existing ",
            "partial-throttle reverse creep and rear-wheel slip remain physics ",
            "limitations. Signed speed and wheel forces are recorded without ",
            "changing physics to compensate for audio.\n\n",
            "Corners coast through left steering for 0.75 s, recovery for 0.5 s, ",
            "right steering for 0.75 s and recovery for 0.5 s after target-speed ",
            "warmup. The automatic case uses W for 6 s, coast for 2 s and brake for ",
            "2 s. Manual shifts request E at actual 79 and 128 km/h and Q at 6.5 s. ",
            "The first-gear case holds W in manual first and measures actual RPM. ",
            "Pause keeps the audio clock running while physics stops; reset invokes ",
            "the playable reset hook.\n\n",
            "Peak, clipping and adjacent-sample deltas are measured before device ",
            "and WAV saturation. These diagnostics establish neither matched ",
            "original fidelity nor click audibility. Original gain is preserved ",
            "when clipping occurs. Idle and stationary steering must have no ",
            "audible tire commands. Nonfinite samples, rejected GIN regions, invalid ",
            "commands and collision or boundary contamination fail the run.\n\n",
            "The original recording uses keyboard controls and manual Q/E. The ",
            "recordings are unsynchronized; automatic shifts require a separate ",
            "original automatic recording. Per-triangle surface identity, spatial ",
            "effects and the documented host audio adapters remain unresolved.\n",
        ),
    )?;
    for case in CASES {
        let (mut scene, mut drive, _) = crate::drive::load(root)?;
        drive.diagnostic_flat_scene(&mut scene)?;
        drive.presentation_started(); // No camera work in this audio-only fixture.
        drive.vehicle.set_native_transmission_mode(if case.manual {
            TransmissionMode::Manual
        } else {
            TransmissionMode::Automatic
        });
        let initial = drive.audio_snapshot();
        let mailbox = Arc::new(Mailbox::new(initial));
        let diagnostics = Arc::new(Diagnostics::default());
        let mut renderer = Realtime::load(
            root,
            SAMPLE_RATE,
            mailbox.clone(),
            initial,
            diagnostics.clone(),
        )?;
        std::fs::write(
            destination.join("source-profile.txt"),
            &renderer.source_description,
        )?;
        let mut warm = Measurements::default();
        let mut scratch = Vec::with_capacity(FRAMES_PER_TICK * 2);
        for _ in 0..240 {
            drive.step(DrivingInput::default(), FIXED_DT);
            scratch.clear();
            tick_audio(
                &mut renderer,
                &mailbox,
                drive.audio_snapshot(),
                &mut warm,
                &mut scratch,
            )?;
        }
        let mut warm_ticks = 0;
        while drive.vehicle.state.speed.abs() * 3.6 < case.target_kmh {
            if warm_ticks >= 3600 {
                return Err(format!("{}: speed warmup target unreachable", case.name).into());
            }
            drive.step(throttle(1.), FIXED_DT);
            finite_and_guarded(&drive, case.name)?;
            scratch.clear();
            tick_audio(
                &mut renderer,
                &mailbox,
                drive.audio_snapshot(),
                &mut warm,
                &mut scratch,
            )?;
            warm_ticks += 1;
        }
        let mut csv = std::io::BufWriter::new(std::fs::File::create(
            destination.join(format!("{}.csv", case.name)),
        )?);
        header(&mut csv)?;
        let mut tranny_csv = std::io::BufWriter::new(std::fs::File::create(
            destination.join(format!("{}-tranny.csv", case.name)),
        )?);
        write!(tranny_csv, "seconds")?;
        for i in 0..9 {
            write!(tranny_csv, ",p{i}")?;
        }
        for i in 0..3 {
            write!(
                tranny_csv,
                ",v{i}_sample,v{i}_playing,v{i}_gain,v{i}_pitch,v{i}_generation"
            )?;
        }
        writeln!(tranny_csv)?;
        let ticks = (case.seconds * 120.).round() as usize;
        let mut pcm = Vec::with_capacity(ticks * FRAMES_PER_TICK * 2);
        renderer.mixer.capture_stems = capture_stems;
        let mut measurements = Measurements {
            stems: capture_stems.then(Vec::new),
            previous: warm.previous,
            previous_generations: renderer.last_skid.map(|voice| voice.generation),
            previous_gear: Some(drive.vehicle.state.gear),
            ..Default::default()
        };
        let mut manual_up = 0;
        for tick in 0..ticks {
            let t = tick as f32 / 120.;
            let mut input = DrivingInput::default();
            let phase = match case.name {
                "idle" => "idle",
                "stationary_steering" => {
                    input.steering = if t < 1.5 { 1. } else { -1. };
                    "stationary_steering"
                }
                "gentle_acceleration" => {
                    input = throttle(0.25);
                    "gentle"
                }
                "automatic_accel_coast_brake" => {
                    if t < 6. {
                        input = throttle(1.);
                        "acceleration"
                    } else if t < 8. {
                        "coast"
                    } else {
                        input.brake = 1.;
                        "brake"
                    }
                }
                "manual_79_128_kmh_shifts" => {
                    input = throttle(1.);
                    let kmh = drive.vehicle.state.speed.abs() * 3.6;
                    if (manual_up == 0 && kmh >= 79.) || (manual_up == 1 && kmh >= 128.) {
                        input.shift_delta = 1;
                        manual_up += 1;
                    }
                    if tick == 780 {
                        input.shift_delta = -1;
                    }
                    "manual_shift"
                }
                "first_gear_high_rpm" => {
                    input = throttle(1.);
                    "manual_first_full_throttle"
                }
                "corner_40_kmh" | "corner_100_kmh" | "corner_160_kmh" => {
                    input.steering = if t < 0.75 {
                        1.
                    } else if t < 1.25 {
                        0.
                    } else if t < 2. {
                        -1.
                    } else {
                        0.
                    };
                    if input.steering > 0. {
                        "left"
                    } else if input.steering < 0. {
                        "right"
                    } else {
                        "recovery"
                    }
                }
                "brake_wheel_lock_handbrake" => {
                    if t < 2. {
                        input.brake = 1.;
                        "brake"
                    } else if t < 3. {
                        "release"
                    } else {
                        input = throttle(1.);
                        input.handbrake = true;
                        input.steering = 0.5;
                        "handbrake_launch"
                    }
                }
                "stop_pause_reset_resume" => {
                    if tick == 240 {
                        drive.presentation_paused(true);
                    }
                    if tick == 360 {
                        drive.presentation_paused(false);
                    }
                    if tick == 480 {
                        drive.reset();
                    }
                    if t < 1. {
                        input = throttle(1.);
                        "launch"
                    } else if t < 2. {
                        input.brake = 1.;
                        "stop"
                    } else if t < 3. {
                        "pause"
                    } else if t < 4. {
                        "resume"
                    } else if t < 5. {
                        "reset_idle"
                    } else {
                        input = throttle(1.);
                        "restart"
                    }
                }
                _ => unreachable!(),
            };
            if !drive.audio_snapshot().paused {
                drive.step(input, FIXED_DT);
            }
            finite_and_guarded(&drive, case.name)?;
            tick_audio(
                &mut renderer,
                &mailbox,
                drive.audio_snapshot(),
                &mut measurements,
                &mut pcm,
            )?;
            write!(tranny_csv, "{:.9}", (tick + 1) as f64 / 120.)?;
            for word in renderer.last_tranny_packet {
                write!(tranny_csv, ",{word}")?;
            }
            for voice in renderer.last_tranny {
                write!(
                    tranny_csv,
                    ",{},{},{:.9},{:.9},{}",
                    voice.sample_index,
                    u8::from(voice.playing),
                    voice.gain,
                    voice.pitch,
                    voice.generation
                )?;
            }
            writeln!(tranny_csv)?;
            row(
                &mut csv,
                &drive,
                &renderer,
                input,
                phase,
                (tick + 1) as f64 / 120.,
                &measurements,
            )?;
        }
        csv.flush()?;
        tranny_csv.flush()?;
        wav(&destination.join(format!("{}.wav", case.name)), &pcm)?;
        if let Some(stems) = &measurements.stems {
            write_stems(&destination.join(format!("{}-stems", case.name)), stems)?;
        }
        let rejected: u64 = renderer
            .mixer
            .engines
            .iter()
            .map(|voice| voice.synth.rejected_regions)
            .sum();
        let invalid = diagnostics.invalid_commands.load(Ordering::Relaxed);
        writeln!(
            summary,
            "{},{},{:.9},{:.9},{:.9},{},{:.9},{},{},{},{:.9},{:.9},{:.9},{},{},{},{}",
            case.name,
            measurements.frames,
            measurements.frames as f64 / f64::from(SAMPLE_RATE),
            measurements.peak,
            measurements.rms(),
            measurements.clipped,
            measurements.max_adjacent_delta,
            measurements.active_tire_ticks,
            measurements.tire_starts,
            measurements.gear_changes,
            measurements.max_rpm,
            measurements.max_kmh,
            measurements.max_mapped_rpm,
            rejected,
            invalid,
            drive.collision_steps,
            drive.boundary_steps
        )?;
        summary.flush()?;
        if rejected > 0 || invalid > 0 {
            return Err(format!(
                "{}: native grain regions rejected={rejected}, invalid player commands={invalid}",
                case.name
            )
            .into());
        }
        if measurements.energy == 0. {
            return Err(format!("{}: no rendered engine audio", case.name).into());
        }
        if matches!(case.name, "idle" | "stationary_steering")
            && measurements.active_tire_ticks != 0
        {
            return Err(format!(
                "{}: audible tire commands at settled neutral input",
                case.name
            )
            .into());
        }
        println!(
            "Audio scenario {}: {}frames, peak{:.4}, clipped{}, tireticks{}, changes{}",
            case.name,
            measurements.frames,
            measurements.peak,
            measurements.clipped,
            measurements.active_tire_ticks,
            measurements.gear_changes
        );
    }
    Ok(())
}

pub(crate) fn device_check(root: &Path, destination: &Path) -> Result<()> {
    std::fs::create_dir_all(destination)?;
    let (mut scene, mut drive, _) = crate::drive::load(root)?;
    drive.diagnostic_flat_scene(&mut scene)?;
    drive.presentation_started();
    drive
        .vehicle
        .set_native_transmission_mode(TransmissionMode::Automatic);
    let audio = Audio::start(root, drive.audio_snapshot())?;
    let mut file = std::io::BufWriter::new(std::fs::File::create(
        destination.join("device-main-thread.csv"),
    )?);
    writeln!(
        file,
        "tick,time_s,phase,physics_step_ns,scheduling_late_ns,speed_kmh,rpm,gear"
    )?;
    let start = Instant::now();
    let mut steps = Vec::with_capacity(1440);
    let mut delays = Vec::with_capacity(1440);
    for tick in 0..1440 {
        let scheduled = start + Duration::from_secs_f64(tick as f64 / 120.);
        if let Some(wait) = scheduled.checked_duration_since(Instant::now()) {
            std::thread::sleep(wait);
        }
        let lateness = Instant::now()
            .saturating_duration_since(scheduled)
            .as_nanos() as u64;
        let mut input = DrivingInput::default();
        let phase = if tick < 240 {
            "idle"
        } else if tick < 720 {
            input = throttle(1.);
            "launch"
        } else if tick < 840 {
            input = throttle(1.);
            input.steering = 0.7;
            "steer"
        } else if tick < 1080 {
            input.brake = 1.;
            "brake"
        } else if tick < 1200 {
            if tick == 1080 {
                drive.reset();
            }
            "reset_idle"
        } else {
            input = throttle(1.);
            "restart"
        };
        let before = Instant::now();
        drive.step(input, FIXED_DT);
        let step = before.elapsed().as_nanos() as u64;
        audio.publish(drive.audio_snapshot());
        finite_and_guarded(&drive, "device_check")?;
        steps.push(step);
        delays.push(lateness);
        writeln!(
            file,
            "{tick},{:.9},{phase},{step},{lateness},{:.9},{:.9},{}",
            tick as f64 / 120.,
            drive.vehicle.state.speed * 3.6,
            drive.vehicle.state.engine_rpm,
            drive.vehicle.state.gear
        )?;
    }
    file.flush()?;
    let telemetry = audio.telemetry();
    steps.sort_unstable();
    delays.sort_unstable();
    let percentile = |data: &[u64], p: f64| data[((data.len() - 1) as f64 * p).round() as usize];
    let report=format!("Twelve-second live audio-device diagnostic, same playable physics and native audio DSP; no renderer/streaming workload. Actual device callbacks run independently. Host scheduling latency is reported separately from physics computation.\n{telemetry}\nphysics_step_ns_p50={},p95={},p99={},max={}\nmain_scheduling_late_ns_p50={},p95={},p99={},max={}\ncollision_steps={},boundary_steps={}\nThis validates callback transport on this machine; it is not original-game timing or audible-parity evidence.\n",percentile(&steps,0.5),percentile(&steps,0.95),percentile(&steps,0.99),steps.last().unwrap(),percentile(&delays,0.5),percentile(&delays,0.95),percentile(&delays,0.99),delays.last().unwrap(),drive.collision_steps,drive.boundary_steps);
    std::fs::write(destination.join("device-report.txt"), &report)?;
    println!("{report}");
    let counter = |key: &str| {
        telemetry.split(',').find_map(|pair| {
            pair.strip_prefix(&format!("{key}="))
                .and_then(|v| v.parse::<u64>().ok())
        })
    };
    if counter("audio_frames").unwrap_or(0) == 0
        || counter("audio_errors").unwrap_or(1) > 0
        || counter("audio_invalid_commands").unwrap_or(1) > 0
        || counter("audio_grain_rejected").unwrap_or(1) > 0
    {
        return Err("live audio-device diagnostic failed; inspect device-report.txt".into());
    }
    Ok(())
}
