//! Original force-path profile, with a declared render-triangle/material adapter.
use nfsmw_vehicle::{
    native_force_path::ForcePathConfig, native_suspension as su, native_tire::TireCurve,
    native_tire_inputs as inputs,
};
use std::{error::Error, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn word(b: &[u8], at: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        b.get(at..at.checked_add(4).ok_or("PE overflow")?)
            .ok_or("PE bounds")?
            .try_into()?,
    ))
}
struct Executable(Vec<u8>);
impl Executable {
    fn mapped(&self, va: u32, size: usize) -> Result<&[u8]> {
        let b = &self.0;
        if b.starts_with(b"RPT1") {
            return Ok(crate::player_tables::get(b, va, size)?);
        }
        if b.get(..2) != Some(b"MZ") {
            return Err("original executable DOS header".into());
        }
        let pe = word(b, 0x3c)? as usize;
        if b.get(pe..pe + 4) != Some(b"PE\0\0") || word(b, pe + 52)? != 0x400000 {
            return Err("unsupported original executable image".into());
        }
        let short = |at: usize| -> Result<usize> {
            Ok(
                u16::from_le_bytes(b.get(at..at + 2).ok_or("PE section bounds")?.try_into()?)
                    as usize,
            )
        };
        let rva = va.checked_sub(0x400000).ok_or("original VA below image")?;
        let start = pe + 24 + short(pe + 20)?;
        for i in 0..short(pe + 6)? {
            let section = start + i * 40;
            let base = word(b, section + 12)?;
            let length = word(b, section + 16)?;
            if rva >= base && u64::from(rva) + size as u64 <= u64::from(base) + u64::from(length) {
                let offset = u64::from(word(b, section + 20)?) + u64::from(rva - base);
                let offset = usize::try_from(offset)?;
                return b
                    .get(offset..offset.checked_add(size).ok_or("mapped PE overflow")?)
                    .ok_or_else(|| "mapped PE bounds".into());
            }
        }
        Err("original VA not file-backed".into())
    }
    fn scalar(&self, va: u32) -> Result<f32> {
        scalar(self.mapped(va, 4)?, 0)
    }
}
fn scalar(b: &[u8], at: usize) -> Result<f32> {
    let f = f32::from_bits(word(b, at)?);
    if !f.is_finite() {
        return Err("nonfinite original force parameter".into());
    }
    Ok(f)
}

pub(crate) struct HandlingProfile {
    pub forces: ForcePathConfig,
    pub body: crate::native_body_profile::NativeBodyProfile,
    pub surface: nfsmw_vehicle::native_tire::TireSurface,
    pub minimum_radius: f32,
    pub aero: nfsmw_vehicle::native_aero::AeroConfig,
    pub com: su::CenterOfMassConfig,
    pub controls: nfsmw_vehicle::native_controls::ControlGlobals,
    pub differential: [f32; 3],
    pub front_drive_share: f32,
    pub crank_rpm_ramp_upper: f32,
    pub crank_ratio_boost: f32,
    pub crank_reaction_factor: f32,
    pub gear_efficiencies: Vec<f32>,
    pub automatic: nfsmw_vehicle::native_automatic::AutomaticConfig,
    pub induction: nfsmw_vehicle::native_crank::InductionConfig,
    pub player_steering: nfsmw_vehicle::native_steering::PlayerSteeringConfig,
    pub engine_speed_divisor: f32,
    pub tire_mix_samples: Vec<f32>,
    pub radius: [f32; 4],
    pub mapped_input: TireCurve,
    pub mode_c8: u16,
}

impl HandlingProfile {
    #[allow(clippy::approx_constant)] // Preserve original captured curve samples.
    pub fn into_config(self) -> nfsmw_vehicle::native_playable::NativeHandlingConfig {
        nfsmw_vehicle::native_playable::NativeHandlingConfig {
            collision_half_extents: self.body.half_extents,
            ground_probes: self.body.ground_probes,
            collision_primitives: self.body.collision_primitives,
            forces: self.forces,
            local_inertia: self.body.local_inertia,
            prop_collision_response: self.body.prop_collision_response,
            initial_com: self.body.local_com,
            radius: self.radius,
            minimum_radius: self.minimum_radius,
            surface: self.surface,
            aero: self.aero,
            com: self.com,
            controls: self.controls,
            differential: self.differential,
            front_drive_share: self.front_drive_share,
            launch_assist: true,
            crank_rpm_ramp_upper: self.crank_rpm_ramp_upper,
            crank_ratio_boost: self.crank_ratio_boost,
            crank_reaction_factor: self.crank_reaction_factor,
            gear_efficiencies: self.gear_efficiencies,
            automatic: self.automatic,
            induction: self.induction,
            player_steering: self.player_steering,
            ai_steering: false,
            performance: None,
            engine_speed_divisor: self.engine_speed_divisor,
            tire_mix_samples: self.tire_mix_samples,
            mapped_input: self.mapped_input,
            mode_c8: self.mode_c8,
            // Original initialized scalar correction curve938210 ->938364.
            // Raw bits retained in analysis/m5/runtime-force-curve.json.
            rear_assist_curve: vec![
                [0., 0.],
                [0.2617994, 0.1],
                [0.5235988, 0.45],
                [0.7853982, 0.85],
                [1.0471976, 0.95],
                [1.553343, 1.15],
                [1.5707964, 0.],
            ],
        }
    }
}

/// Reproducible flat-course scenarios using exactly the playable configuration.
/// Original assets provide inputs; these are Rust measurements, not game traces.
pub(crate) fn run_scenarios(root: &Path, destination: &Path) -> Result<()> {
    use glam::Vec3;
    use nfsmw_vehicle::{CollisionWorld, Input, Triangle, Vehicle, FIXED_DT};
    use std::io::Write;
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let (profile, report) = read(root, &attributes, 0)?;
    let native = profile.into_config();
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
    std::fs::create_dir_all(destination)?;
    std::fs::write(destination.join("profile.txt"), format!("{report}\nPlayable native force adapter on synthetic flat course. Original game driving measurements absent; map not expanded.\n"))?;
    for (name, target, duration) in [
        ("acceleration", 0., 30.),
        ("launch_efficiency_085_historical", 0., 3.),
        ("braking", 100. / 3.6, 15.),
        ("circle", 10. / 3.6, 15.),
        ("steering", 60. / 3.6, 15.),
        ("steering_low", 10. / 3.6, 3.),
        ("steering_medium", 60. / 3.6, 3.),
        ("steering_high", 160. / 3.6, 3.),
        ("cornering", 60. / 3.6, 15.),
    ] {
        let mut vehicle = Vehicle::spawn(&world, Vec3::ZERO, 0.)?;
        vehicle.configure_powertrain(crate::powertrain::read(&attributes)?.0)?;
        vehicle.configure_powertrain_dynamics(crate::powertrain::read_dynamics(&attributes)?)?;
        let dimensions = crate::powertrain::read_steering_dimensions(&attributes)?;
        vehicle.configure_steering_dimensions(dimensions.0, dimensions.1)?;
        let mut scenario_native = native.clone();
        if name == "launch_efficiency_085_historical" {
            // Controlled comparison of the removed .85 approximation only.
            // This never changes the playable configuration or original data.
            scenario_native.gear_efficiencies.fill(0.85);
        }
        vehicle.configure_native_handling(scenario_native)?;
        // A manual stationary launch begins with settled suspension rather
        // than the constructor's zero-load drop onto the road.
        for _ in 0..240 {
            vehicle.step(Input::default(), FIXED_DT, &world);
        }
        // Establish each rolling initial condition through actual drive inputs;
        // no body velocity, wheel speed, load or lock state is injected.
        for _ in 0..3600 {
            if target == 0. || vehicle.state.speed >= target {
                break;
            }
            vehicle.step(
                Input {
                    throttle: 1.,
                    ..Input::default()
                },
                FIXED_DT,
                &world,
            );
        }
        if vehicle.state.speed + 0.01 < target {
            return Err(format!("{name}: initial speed unreachable").into());
        }
        let mut file = std::io::BufWriter::new(std::fs::File::create(
            destination.join(format!("{name}.csv")),
        )?);
        write!(file,"time_s,x_m,y_m,z_m,yaw_rad,speed_mps,steering_rad,rpm,gear,throttle,brake,steer,handbrake,collision,boundary,vx_mps,vy_mps,vz_mps,omega_y_radps,load_native0_n,load_native1_n,load_native2_n,load_native3_n,clutch_state,clutch_remaining_s,clutch_duration_s,engine_omega_radps,coupled_omega_radps,prior_delta_rpm,launch_flags,launch_scale,induction_spool")?;
        for i in 0..4 {
            for field in [
                "omega_radps",
                "radius_m",
                "angular_acceleration_radps2",
                "drive_torque_nm",
                "other_torque_nm",
                "filtered_torque_nm",
                "slip_mps",
                "rolling_excess_mps",
                "lateral_velocity_mps",
                "last_long_velocity_mps",
                "grip_ratio",
                "compression_m",
                "long_force_n",
                "lat_force_n",
                "friction_multiplier",
                "capacity_multiplier",
                "slip_threshold_mps",
                "locked",
                "grounded",
            ] {
                write!(file, ",{field}_native{i}")?;
            }
        }
        writeln!(file, ",front_left_rad,front_right_rad")?;
        let origin = vehicle.state.position;
        for tick in 0..=(duration / FIXED_DT).round() as usize {
            let t = tick as f64 / 120.;
            let input = match name {
                "acceleration" | "launch_efficiency_085_historical" => Input {
                    throttle: 1.,
                    ..Input::default()
                },
                "braking" => Input {
                    brake: 1.,
                    ..Input::default()
                },
                "circle" => Input {
                    steer: 1.,
                    ..Input::default()
                },
                "steering_low" | "steering_medium" | "steering_high" => Input {
                    steer: if t < 0.5 { 1. } else { 0. },
                    ..Input::default()
                },
                "steering" => Input {
                    steer: if (1. ..3.).contains(&t) { 1. } else { 0. },
                    ..Input::default()
                },
                _ => Input {
                    throttle: 0.5,
                    steer: if t >= 1. { 0.5 } else { 0. },
                    ..Input::default()
                },
            };
            let s = &vehicle.state;
            let loads = vehicle.native_wheel_loads();
            let p = s.position - origin;
            write!(file,"{t:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{},{},{},{},{},{},{},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9}",
                p.x,p.y,p.z,s.yaw,s.speed,s.steering_angle,s.engine_rpm,s.gear,
                input.throttle,input.brake,input.steer,u8::from(input.handbrake),
                u8::from(vehicle.telemetry.collided),u8::from(vehicle.telemetry.boundary_blocked),
                s.velocity.x,s.velocity.y,s.velocity.z,s.angular_velocity.y,loads[0],loads[1],loads[2],loads[3])?;
            let crank = vehicle
                .native_crank_diagnostics()
                .ok_or("native crank diagnostics unavailable")?;
            write!(
                file,
                ",{},{:.9},{:.9},{:.9},{:.9},{:.9},{},{:.9},{:.9}",
                crank.clutch_state,
                crank.clutch_remaining,
                crank.clutch_duration,
                crank.engine_omega,
                crank.coupled_omega,
                crank.prior_delta_rpm,
                crank.launch_flags,
                crank.launch_scale,
                crank.induction_spool
            )?;
            for w in vehicle
                .native_wheel_diagnostics()
                .ok_or("native wheel diagnostics unavailable")?
            {
                write!(file,",{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{},{}",w.omega_rad_s,w.radius_m,w.angular_acceleration_rad_s2,w.drive_torque_nm,w.other_torque_nm,w.filtered_torque_nm,w.slip_velocity_mps,w.omega_rad_s*w.radius_m-w.last_longitudinal_velocity_mps,w.lateral_velocity_mps,w.last_longitudinal_velocity_mps,w.grip_ratio,w.compression_m,w.longitudinal_force_n,w.lateral_force_n,w.friction_multiplier,w.capacity_multiplier,w.slip_threshold_mps,u8::from(w.locked),u8::from(w.grounded))?;
            }
            writeln!(
                file,
                ",{:.9},{:.9}",
                s.front_steering[0], s.front_steering[1]
            )?;
            if !s.position.is_finite()
                || !s.velocity.is_finite()
                || !s.angular_velocity.is_finite()
                || vehicle.telemetry.collided
                || vehicle.telemetry.boundary_blocked
            {
                return Err(format!("{name}: invalid/contaminated force-path scenario").into());
            }
            vehicle.step(input, FIXED_DT, &world);
        }
        println!("Captured native-force Rust scenario {name}");
    }
    Ok(())
}

pub(crate) fn read(
    root: &Path,
    attributes: &[u8],
    mode_c8: u16,
) -> Result<(HandlingProfile, String)> {
    let exe = Executable(crate::player_tables::read(root)?);
    // Fixed-profile sentinels supplement the SHA-bound investigation ledger.
    if exe.scalar(0x890960)? != 360. || exe.scalar(0x89096c)? != 1. {
        return Err("unsupported native executable physics profile".into());
    }
    let (body, body_report) = crate::native_body_profile::read(
        attributes,
        &std::fs::read(root.join("GLOBAL/GLOBALB.BUN"))?,
    )?;
    let (chassis, _) = crate::powertrain::layout(attributes, 0xafa210f0, 0x74)?;
    let (tires, _) = crate::powertrain::layout(attributes, 0xbd38d1ca, 0x50)?;
    let (brakes, _) = crate::powertrain::layout(attributes, 0x36350867, 0x14)?;
    let (engine, _) = crate::powertrain::layout(attributes, 0xf1f5fbc7, 0x60)?;
    let (transmission, _) = crate::powertrain::layout(attributes, 0x07a7a3e5, 0x84)?;
    let (material, _) = crate::powertrain::record_layout(attributes, 0x90a4d09a, 0xfb111fef, 0xf8)?;
    let (surface, _) = inputs::surface_profile(material)?;
    // Initialized globals observed across four hash-bound runtime samples.
    // The encoded file sentinel is never used as the integer tire multiplier.
    let globals = inputs::globals_from_reader(
        |va| {
            exe.scalar(va)
                .map_err(|_| "native tire global bounds/profile")
        },
        0.44703_f32,
        1,
    )?;
    let unit_length = exe.scalar(0x8a9388)?;
    let unit_force = exe.scalar(0x8aae8c)?;
    let gravity = exe.scalar(0x891608)?;
    let (rigidbody_specs, _) =
        crate::powertrain::record_layout(attributes, 0xa6abc921, 0x7c90bb38, 0xf4)?;
    let body_gravity = -scalar(rigidbody_specs, 0xf0)?;
    if body_gravity <= 0. {
        return Err("unsupported racer gravity profile".into());
    }
    let suspension: [su::SuspensionParams; 2] = (0..2)
        .map(|axle| -> Result<_> {
            let offset = axle * 4;
            Ok(su::SuspensionParams {
                progressive: scalar(chassis, 8 + offset)?,
                spring_stiffness: scalar(chassis, 0x38 + offset)? * unit_force,
                compression_damping: scalar(chassis, 0x30 + offset)? * unit_force,
                rebound_damping: scalar(chassis, 0x28 + offset)? * unit_force,
                digression_velocity: scalar(chassis, 0x40 + offset)? * unit_length,
                digression_exponent: 1. - scalar(chassis, offset)?,
                damping_cutoff_per_context_mass: scalar(chassis, 0x58)? * gravity,
            })
        })
        .collect::<Result<Vec<_>>>()?
        .try_into()
        .map_err(|_| "suspension axle count")?;
    let mut curves = Vec::new();
    for i in 0..7 {
        let descriptor = exe.mapped(0x8f8e34 + i * 20, 20)?;
        if word(descriptor, 0)? != 6 {
            return Err("unsupported tire load curve count".into());
        }
        let pointer = word(descriptor, 16)?;
        let samples = if i == 0 {
            if pointer != 0x9377d8 {
                return Err("unexpected zero load curve".into());
            }
            vec![0.; 6] // Captured initialized BSS; explicit evidence, not guessed grip.
        } else {
            exe.mapped(pointer, 24)?
                .chunks_exact(4)
                .map(|v| f32::from_le_bytes(v.try_into().unwrap()))
                .collect()
        };
        curves.push(TireCurve {
            samples,
            x_min: scalar(descriptor, 4)?,
            reciprocal_step: scalar(descriptor, 12)?,
        });
    }
    let angle_bytes = exe.mapped(0x8ecb70, 514)?;
    let angle_table = std::array::from_fn(|i| {
        u16::from_le_bytes(angle_bytes[i * 2..i * 2 + 2].try_into().unwrap())
    });
    let wheel_positions = su::original_wheel_anchors(
        scalar(chassis, 0x20)?,
        scalar(chassis, 0x24)?,
        [scalar(tires, 0x40)?, scalar(tires, 0x44)?],
        scalar(chassis, 0x64)?,
        scalar(chassis, 0x54)?,
        body.half_extents[1],
    );
    let config = ForcePathConfig {
        mass: body.mass,
        wheel_positions,
        suspension,
        ride_offset: [
            scalar(chassis, 0x18)? * unit_length,
            scalar(chassis, 0x1c)? * unit_length,
        ],
        max_travel: [
            scalar(chassis, 0x10)? * unit_length,
            scalar(chassis, 0x14)? * unit_length,
        ],
        anti_roll: [
            scalar(chassis, 0x48)? * unit_force,
            scalar(chassis, 0x4c)? * unit_force,
        ],
        tires: [
            inputs::tire_params(tires, brakes, 0)?,
            inputs::tire_params(tires, brakes, 2)?,
        ],
        globals,
        curves: curves.try_into().map_err(|_| "tire curve count")?,
        angle_table,
        gravity: body_gravity,
        velocity_epsilon: exe.scalar(0x8aabe0)?,
        quarter_mass_scale: exe.scalar(0x8910f0)?,
        yaw_scale: scalar(tires, 0x4c)?,
        context_class_is_one: mode_c8 == 1,
        class_one_yaw_scale: exe.scalar(0x8aad98)?,
    };
    let report = format!("{body_report}\nNative tire/suspension force inputs loaded. Spatial triangle selection and missing-material mapping use declared host adapters (original fallback material 0x90a4d09a). Runtime-only tire globals use retained initialized samples; driving parity unmeasured.\n");
    let aero = nfsmw_vehicle::native_aero::AeroConfig {
        drag: scalar(chassis, 0x70)?,
        downforce: scalar(chassis, 0x68)?,
        downforce_bias_percent: scalar(chassis, 0x5c)?,
        coasting_drag_scale: exe.scalar(0x8f89d8)?,
        coasting_point_y: exe.scalar(0x8f89dc)?,
        velocity_epsilon: exe.scalar(0x891218)?,
        alignment_exponent: exe.scalar(0x8f89d0)?,
        minimum_alignment: exe.scalar(0x8f89d4)?,
        downforce_units: exe.scalar(0x8a9500)?,
        airborne_scale: exe.scalar(0x89119c)?,
        owner_scale: exe.scalar(0x8910f0)?,
        percent_units: exe.scalar(0x890dc4)?,
    };
    let com = su::CenterOfMassConfig {
        front_z: scalar(chassis, 0x64)?,
        rear_z: scalar(chassis, 0x64)? - scalar(chassis, 0x54)?,
        height_m: scalar(chassis, 0x50)? * unit_length,
        front_bias_percent: scalar(chassis, 0x6c)?,
        ride_offset_m: config.ride_offset,
        body_half_height: body.half_extents[1],
        length_units: unit_length,
        percent_units: exe.scalar(0x890dc4)?,
    };
    let controls = nfsmw_vehicle::native_controls::globals_from_reader(
        |va| exe.scalar(va).map_err(|_| "native control global bounds"),
        0.,
        0.,
    )?; //9377f4/f8 observed zero in runtime-force-globals/curve snapshots.
    let radius = |axle: usize| -> Result<f32> {
        Ok(inputs::radius_from_dimensions(
            scalar(tires, 0x28 + axle * 4)?,
            scalar(tires, 0x40 + axle * 4)?,
            scalar(tires, 0x30 + axle * 4)?,
            unit_length,
        ))
    };
    let radius = [radius(0)?, radius(0)?, radius(1)?, radius(1)?];
    let mapped = exe.mapped(0x8f8ee0, 20)?;
    let count = word(mapped, 0)? as usize;
    if count != 21 {
        return Err("unsupported steering input curve".into());
    }
    let mapped_input = TireCurve {
        samples: exe
            .mapped(word(mapped, 16)?, count * 4)?
            .chunks_exact(4)
            .map(|v| f32::from_le_bytes(v.try_into().unwrap()))
            .collect(),
        x_min: scalar(mapped, 4)?,
        reciprocal_step: scalar(mapped, 12)?,
    };
    let differential = [
        scalar(transmission, 0x34)?,
        scalar(transmission, 0x38)?,
        scalar(transmission, 0x3c)?,
    ];
    let front_drive_share = scalar(transmission, 0x70)?;
    let engine_speed_divisor = nfsmw_vehicle::native_controls::engine_tire_mix_divisor(
        engine,
        transmission,
        tires,
        0., //runtime9205e0 fallback observed zero.
    )?;
    let tire_mix_samples = nfsmw_vehicle::native_controls::tire_mix_samples(tires)?;
    // 691ed0 ->66c2d0 ->66c180 computes EngineRacer+190 from sampled,
    // induction-modified torque. 66bc60/66bcc0 supply the ordinary modifier.
    let (induction, _) = crate::powertrain::layout(attributes, 0xc92a0142, 0x20)?;
    let idle = scalar(engine, 0x5c)?;
    let domain = scalar(engine, 0x54)?;
    let limiter = scalar(engine, 0x58)?;
    let count = (word(engine, 0)? >> 16) as usize;
    if count != 9 || word(engine, 4)? != 4 {
        return Err("unsupported native crank torque array".into());
    }
    let mut torque = Vec::with_capacity(count);
    let mut boost = Vec::with_capacity(count);
    let mut rpm = idle;
    for n in 0..count {
        torque.push(scalar(engine, 8 + 4 * n)?);
        boost.push(nfsmw_vehicle::native_crank::ordinary_induction_boost(
            rpm,
            idle,
            limiter,
            scalar(induction, 0)?,
            scalar(induction, 8)?,
            scalar(induction, 0xc)?,
            scalar(induction, 0x18)?,
        )?);
        rpm = ((domain as f64 - idle as f64) / (count - 1) as f64 + rpm as f64) as f32;
    }
    let crank_rpm_ramp_upper =
        nfsmw_vehicle::native_crank::peak_torque_rpm(&torque, &boost, idle, domain, limiter)?;
    // 673400 compares raw base torque times full-spool induction for adjacent gears.
    let ratio_count = (word(transmission, 0)? >> 16) as usize;
    let ratios = (0..ratio_count)
        .map(|i| scalar(transmission, 8 + 4 * i))
        .collect::<Result<Vec<_>>>()?;
    let automatic = nfsmw_vehicle::native_automatic::AutomaticConfig::build(
        ratios,
        idle,
        limiter,
        scalar(transmission, 0x7c)?,
        |rpm| {
            let x = rpm.clamp(idle, limiter);
            let u = (x as f64 - idle as f64) / (domain as f64 - idle as f64) * (count - 1) as f64;
            let i = (u as usize).min(count - 1);
            let j = (i + 1).min(count - 1);
            let base = torque[i] as f64
                + (torque[j] as f64 - torque[i] as f64) * (u - i as f64) as f32 as f64;
            let boost = nfsmw_vehicle::native_crank::ordinary_induction_boost(
                rpm,
                idle,
                limiter,
                scalar(induction, 0).unwrap(),
                scalar(induction, 8).unwrap(),
                scalar(induction, 0xc).unwrap(),
                scalar(induction, 0x18).unwrap(),
            )
            .expect("validated induction");
            base * (1. + boost as f64) as f32 as f64
        },
    )?;
    Ok((
        HandlingProfile {
            forces: config,
            body,
            surface,
            minimum_radius: exe.scalar(0x890cd4)?,
            aero,
            com,
            controls,
            differential,
            front_drive_share,
            crank_rpm_ramp_upper,
            automatic,
            crank_ratio_boost: scalar(transmission, 0x6c)?,
            crank_reaction_factor: scalar(transmission, 0x74)?,
            gear_efficiencies: nfsmw_vehicle::native_crank::gear_efficiencies_from_layout(
                transmission,
            )?,
            induction: nfsmw_vehicle::native_crank::InductionConfig {
                low_boost: scalar(induction, 0)?,
                high_boost: scalar(induction, 0x18)?,
                vacuum: scalar(induction, 8)?,
                threshold_fraction: scalar(induction, 0xc)?,
                rise_seconds: scalar(induction, 0x10)?,
                fall_seconds: scalar(induction, 4)?,
            },
            player_steering: nfsmw_vehicle::native_steering::PlayerSteeringConfig {
                tire_scale: scalar(tires, 0x48)?,
                // Explicit raw normalized host input; native absent-controller
                // branch69e820 initializes mode0, not a device mapping claim.
                input_mode: 0,
                target_input_gain: exe.scalar(0x8f8ab4)?,
                transient_speed_scale: exe.scalar(0x8ab240)?,
            },
            engine_speed_divisor,
            tire_mix_samples,
            radius,
            mapped_input,
            mode_c8,
        },
        report,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires original NFS_MW_ROOT assets; context supplied explicitly"]
    fn original_force_profile_dependencies() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let a = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let (profile, _) = read(&root, &a, 0).unwrap();
        assert_eq!(profile.body.mass, 1300.);
        assert_eq!(profile.body.local_com, [0.; 3]);
        assert!(profile.body.local_inertia.iter().all(|v| *v > 0.));
        assert_eq!(profile.forces.globals.lateral_scale, 1);
        assert_eq!(
            profile.forces.curves[1].samples,
            [0., 1.2, 2.3, 3., 3., 2.8]
        );
        assert_eq!(profile.forces.angle_table[256], 8192);
        assert_eq!(profile.surface.lateral, 1.);
        assert_eq!(profile.gear_efficiencies, vec![1.; 9]);
        assert_eq!(
            profile.automatic.ratios,
            vec![3.2, 0., 4.1, 2.53, 1.67, 1.23, 1., 0.83]
        );
        assert_eq!(profile.automatic.shift_scale, 0.25);
        println!(
            "native automatic thresholds up={:?} down={:?}",
            profile.automatic.up_rpm, profile.automatic.down_rpm
        );
        assert_eq!(profile.player_steering.tire_scale, 0.9);
        assert_eq!(profile.player_steering.input_mode, 0);
        assert_eq!(profile.player_steering.target_input_gain, 1.45);
        assert_eq!(profile.forces.yaw_scale, 0.25);
        assert!(profile.minimum_radius > 0.);
        assert!(profile.forces.wheel_positions[0][1] < 0.);
    }
    fn playable_fixture() -> (nfsmw_vehicle::Vehicle, nfsmw_vehicle::CollisionWorld) {
        use glam::Vec3;
        use nfsmw_vehicle::{CollisionWorld, Triangle, Vehicle};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let a = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let world = CollisionWorld::new(vec![
            Triangle::new(
                Vec3::new(-200., 0., 200.),
                Vec3::new(200., 0., 200.),
                Vec3::new(200., 0., -1000.),
            ),
            Triangle::new(
                Vec3::new(-200., 0., 200.),
                Vec3::new(200., 0., -1000.),
                Vec3::new(-200., 0., -1000.),
            ),
        ])
        .unwrap();
        let mut v = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap();
        v.configure_powertrain(crate::powertrain::read(&a).unwrap().0)
            .unwrap();
        v.configure_powertrain_dynamics(crate::powertrain::read_dynamics(&a).unwrap())
            .unwrap();
        let dims = crate::powertrain::read_steering_dimensions(&a).unwrap();
        v.configure_steering_dimensions(dims.0, dims.1).unwrap();
        v.configure_native_handling(read(&root, &a, 0).unwrap().0.into_config())
            .unwrap();
        (v, world)
    }
    #[test]
    #[ignore = "requires original NFS_MW_ROOT assets"]
    fn original_playable_force_motion_and_reset() {
        use nfsmw_vehicle::{Input, FIXED_DT};
        let (mut v, w) = playable_fixture();
        for _ in 0..240 {
            v.step(Input::default(), FIXED_DT, &w);
        }
        assert!(v.state.speed.abs() < 0.1, "idle speed {}", v.state.speed);
        assert!(v
            .native_wheel_loads()
            .iter()
            .all(|x| x.is_finite() && *x > 0.));
        for _ in 0..240 {
            v.step(
                Input {
                    throttle: 1.,
                    ..Input::default()
                },
                FIXED_DT,
                &w,
            );
        }
        assert!(v.state.speed > 5., "full throttle {}", v.state.speed);
        let yaw = v.state.yaw;
        for _ in 0..120 {
            v.step(
                Input {
                    throttle: 0.5,
                    steer: 0.5,
                    ..Input::default()
                },
                FIXED_DT,
                &w,
            );
        }
        assert!((v.state.yaw - yaw).abs() > 0.05);
        assert!(v.state.velocity.is_finite() && v.state.angular_velocity.is_finite());
        assert!(v.state.angular_velocity.y.abs() > 0.01);
        let moving_speed = v.state.speed.abs();
        for _ in 0..240 {
            v.step(
                Input {
                    brake: 1.,
                    ..Input::default()
                },
                FIXED_DT,
                &w,
            );
        }
        assert!(
            v.state.speed.abs() < moving_speed * 0.25,
            "braking {} from {}",
            v.state.speed,
            moving_speed
        );
        for _ in 0..240 {
            v.step(
                Input {
                    throttle: 1.,
                    ..Input::default()
                },
                FIXED_DT,
                &w,
            );
        }
        assert!(v.state.speed > 2., "restart {}", v.state.speed);
        v.reset();
        assert!(v.state.position.length() < 0.001);
        assert_eq!(v.state.velocity, glam::Vec3::ZERO);
        assert_eq!(v.state.angular_velocity, glam::Vec3::ZERO);
        assert!(v.native_forces_active());
    }
    #[test]
    #[ignore = "requires original NFS_MW_ROOT assets"]
    fn original_playable_partial_throttle_preserves_forward_selection() {
        use nfsmw_vehicle::{Input, FIXED_DT};
        let (mut v, w) = playable_fixture();
        for _ in 0..240 {
            v.step(Input::default(), FIXED_DT, &w);
        }
        for _ in 0..360 {
            v.step(
                Input {
                    throttle: 0.3,
                    ..Input::default()
                },
                FIXED_DT,
                &w,
            );
        }
        assert!(v.state.speed.is_finite());
        assert!(
            v.state.gear > 0,
            "forward input must not select reverse from body drift"
        );
        println!(
            "Unmatched original behavior: partial throttle speed={} m/s",
            v.state.speed
        );
    }
}
