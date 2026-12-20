//! Local PC vehicle carriers and their VLT collection bindings.
use crate::attribute_layout::AttributeIndex;
use nfsmw_formats::{chunk, geometry, plain_tpk, texture, world_mesh};
use nfsmw_render::{Mesh, Scene, Texture, Vertex};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ECAR: u32 = 0xa5b543b7;
pub(crate) const PVEHICLE: u32 = 0x4a97ec8f;
const FRONT_TIRE_OFFSET: u32 = 0x8d5beb72;
const EXTRA_REAR_AXLE_OFFSET: u32 = 0xb1304fde;
const TRAFFIC_TIRE: u32 = 0x896efc91;
const RIGID_BODY: u32 = 0x7c90bb38;
pub(crate) const ENGINE: u32 = 0xf1f5fbc7;
pub(crate) const TRANSMISSION: u32 = 0x07a7a3e5;
pub(crate) const CHASSIS: u32 = 0xafa210f0;
pub(crate) const TIRES: u32 = 0xbd38d1ca;
pub(crate) const INDUCTION: u32 = 0xc92a0142;
pub(crate) const BRAKES: u32 = 0x36350867;
pub(crate) const NOS: u32 = 0xb1669f64;
pub(crate) const JUNKMAN: u32 = 0x171737e9;
const DAMAGE: u32 = 0xc1f0b434;
const CONTROLLER: u32 = 0x22515733;
const TOWED_VEHICLE: u32 = 0x9a5537fe;
const CLASSES: [u32; 13] = [
    ECAR,
    PVEHICLE,
    RIGID_BODY,
    ENGINE,
    TRANSMISSION,
    CHASSIS,
    TIRES,
    INDUCTION,
    BRAKES,
    NOS,
    JUNKMAN,
    CONTROLLER,
    DAMAGE,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Powered,
    Towable,
}

#[derive(Clone, Copy, Debug)]
pub struct Definition {
    pub name: &'static str,
    pub collection: u32,
    pub role: Role,
    pub model_name: &'static str,
    pub model_collection: u32,
}

impl Definition {
    const fn powered(name: &'static str, collection: u32) -> Self {
        Self::variant(name, collection, name, collection)
    }

    const fn towable(name: &'static str, collection: u32) -> Self {
        Self {
            role: Role::Towable,
            ..Self::powered(name, collection)
        }
    }

    const fn variant(
        name: &'static str,
        collection: u32,
        model_name: &'static str,
        model_collection: u32,
    ) -> Self {
        Self {
            name,
            collection,
            role: Role::Powered,
            model_name,
            model_collection,
        }
    }
}

/// Concrete PC pvehicle collections under the street, van, truck, tractor,
/// trailer, and challenge-traffic families. Each model name is checked against
/// its original pvehicle string relocation when loaded.
pub const CIVILIAN: &[Definition] = &[
    Definition::powered("TRAF4DSEDA", 0xdf9b16d9),
    Definition::powered("TRAF4DSEDB", 0x662b2923),
    Definition::powered("TRAF4DSEDC", 0x5ec98756),
    Definition::powered("TRAFAMB", 0x6f67f7f5),
    Definition::towable("TRAFCAMPER", 0x68451621),
    Definition::powered("TRAFCEMTR", 0x46334d6a),
    Definition::powered("TRAFCOURT", 0xe67c8836),
    Definition::powered("TRAFDMPTR", 0xc56c1339),
    Definition::powered("TRAFFICCOUP", 0x531a3488),
    Definition::powered("TRAFFIRE", 0x08c7ece0),
    Definition::powered("TRAFGARB", 0xcc361a94),
    Definition::powered("TRAFHA", 0xa0c7bb59),
    Definition::powered("TRAFMINIVAN", 0xe6d4bee9),
    Definition::powered("TRAFNEWS", 0xdbb93c72),
    Definition::powered("TRAFPICKUPA", 0x7dbe89dd),
    Definition::powered("TRAFPIZZA", 0xebaf2926),
    Definition::powered("TRAFSTWAG", 0x43ce4bc3),
    Definition::powered("TRAFSUVA", 0x3e8ea090),
    Definition::powered("TRAFTAXI", 0xd601789e),
    Definition::powered("TRAFVANB", 0x53e7af7a),
    Definition::powered("SEMI", 0xd50b48ba),
    Definition::towable("TRAILERA", 0xd82f8a),
    Definition::towable("TRAILERB", 0x1caa5b90),
    Definition::towable("TRAILERCMT", 0x370dfa46),
    Definition::towable("TRAILERCON", 0x45c6aa31),
    Definition::towable("TRAILERCRATE", 0xa0ee61c6),
    Definition::towable("TRAILERLOG", 0xdcfbf79e),
    Definition::variant("SEMIA", 0xdd4d5c2c, "SEMI", 0xd50b48ba),
    Definition::variant("SEMIB", 0xa9b509c4, "SEMI", 0xd50b48ba),
    Definition::variant("SEMICMT", 0xc027e7c2, "SEMI", 0xd50b48ba),
    Definition::variant("SEMICON", 0x250dfafa, "SEMI", 0xd50b48ba),
    Definition::variant("SEMICRATE", 0xe8f93b21, "SEMI", 0xd50b48ba),
    Definition::variant("SEMILOG", 0x0a92cc67, "SEMI", 0xd50b48ba),
    Definition::variant("CS_SEMI", 0x347edf46, "SEMI", 0xd50b48ba),
    Definition::variant("CS_CTS_TRAFFICTRUCK", 0x743b3949, "PICKUPA", 0xd5964f79),
    Definition::variant("CS_CTS_TRAF_MINIVAN", 0x71ece0d8, "MINIVAN", 0xcbd51548),
    Definition::variant("CS_TRAFGARB", 0xa7471ac7, "GARB", 0x2366c35c),
    Definition::variant("CS_TRAFCEMENT", 0x51d9fffa, "CEMTR", 0xd8a58ec4),
    Definition::variant("CS_CLIO_TRAFTAXI", 0x7af01af1, "TAXI", 0x9b4199e9),
    Definition::variant("CS_CLIO_TRAFPIZZA", 0xc5f2c74b, "PIZZA", 0x888507b0),
];

pub const RACE_BMW: Definition = Definition::powered("BMWM3GTRE46", 0x4e085fb3);

/// Stock car pvehicle/ecar pairs, checked against the relocated model name
/// by profile(). Keep the first few entries competitive with the race BMW.
pub const RACERS: &[Definition] = &[
    Definition::powered("CORVETTEC6R", 0x0165579e),
    Definition::powered("CARRERAGT", 0x67063dd4),
    Definition::powered("FORDGT", 0x42c0a5ea),
    Definition::powered("GALLARDO", 0x7b2cc40b),
    Definition::powered("MURCIELAGO", 0xc1cd77eb),
    Definition::powered("SLR", 0xe32ad9bb),
    Definition::powered("911GT2", 0x9b3ef46f),
    Definition::powered("911TURBO", 0xd27d5b8d),
    Definition::powered("997S", 0x3c4da7da),
    Definition::powered("A3", 0xd5c414e5),
    Definition::powered("A4", 0x9b7e42bf),
    Definition::powered("BMWM3GTR", 0xcd88083f),
    RACE_BMW,
    Definition::powered("CAMARO", 0x90944519),
    Definition::powered("CAYMANS", 0x41555beb),
    Definition::powered("CLIO", 0xeb1867eb),
    Definition::powered("CLK500", 0x8277af2f),
    Definition::powered("COBALTSS", 0x5a784095),
    Definition::powered("CORVETTE", 0x46118ce4),
    Definition::powered("CTS", 0xdf186520),
    Definition::powered("DB9", 0xa4b61c6a),
    Definition::powered("ECLIPSEGT", 0xa2d70bbd),
    Definition::powered("ELISE", 0x313d4936),
    Definition::powered("GTI", 0x79054b53),
    Definition::powered("GTO", 0xaa483dc6),
    Definition::powered("IMPREZAWRX", 0x5f3b560d),
    Definition::powered("IS300", 0x5bff2fb0),
    Definition::powered("LANCEREVO8", 0xcceefbb6),
    Definition::powered("MONARO", 0xd8d3e1a1),
    Definition::powered("MUSTANGGT", 0x9b93fd4d),
    Definition::powered("PUNTO", 0xa6ee7a11),
    Definition::powered("RX7", 0x8e09c833),
    Definition::powered("RX8", 0xd6334437),
    Definition::powered("RX8SPEEDT", 0x72123cd9),
    Definition::powered("SL500", 0xa800b5bb),
    Definition::powered("SL65", 0x7147f9a1),
    Definition::powered("SUPRA", 0x66f13434),
    Definition::powered("TT", 0x193a8bc8),
    Definition::powered("VIPER", 0x6ebed408),
];

#[derive(Debug)]
pub struct VehicleProfile {
    /// Original X-forward, Y-left, Z-up wheel pivots, with visual Z offset applied.
    pub wheels: [[f32; 4]; 4],
    /// Signed X-forward spacing of the second rear tire draw, in metres.
    pub extra_rear_axle_offset: f32,
    pub mass: f32,
    pub inertia_scale: [f32; 3],
    pub collision_key: u32,
    pub ecar_offset: usize,
    pub pvehicle_offset: usize,
    pub collections: Vec<Collection>,
    pub towed_collection: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct Drivetrain {
    pub torque_lb_ft: Vec<f32>,
    pub idle_rpm: f32,
    pub limiter_rpm: f32,
    pub torque_domain_max_rpm: f32,
    /// Original ordinal order: reverse, neutral, then each forward gear.
    pub ratios: Vec<f32>,
    pub efficiencies: Vec<f32>,
    pub shift_scale: f32,
    pub final_drive: f32,
    pub front_drive_share: f32,
}

/// Extra installed powertrain inputs needed to use the player force path
/// for another car. All values come from its stock (first) VLT loadout.
#[derive(Clone, Copy, Debug)]
pub struct StockEngine {
    pub induction: nfsmw_vehicle::native_crank::InductionConfig,
    pub drag: [f32; 3],
    pub rotational_scale: f32,
    pub differential: [f32; 3],
    pub converter: f32,
    pub reaction: f32,
    pub peak_rpm: f32,
    pub engine_speed_divisor: f32,
    pub tire_mix: [f32; 4],
    pub mix_count: usize,
    pub yaw_scale: f32,
}

impl StockEngine {
    pub fn boost(&self, rpm: f32, idle: f32, limiter: f32) -> f32 {
        let i = self.induction;
        nfsmw_vehicle::native_crank::ordinary_induction_boost(
            rpm, idle, limiter, i.low_boost, i.vacuum, i.threshold_fraction, i.high_boost,
        ).unwrap_or(f32::NAN) // AutomaticConfig::build rejects a nonfinite sample.
    }
}

#[derive(Debug)]
pub struct AxleTuning {
    pub steering_scale: f32,
    pub wheelbase_m: f32,
    pub track_m: [f32; 2],
    pub springs: [f32; 2],
    pub travel_m: [f32; 2],
    pub ride_offset_m: [f32; 2],
    pub com_height_m: f32,
    pub front_bias_percent: f32,
    pub front_z: f32,
    pub drag: f32,
    pub downforce: f32,
    pub downforce_bias_percent: f32,
    pub lateral_coefficient: [f32; 2],
    pub bump_damping: [f32; 2],
    pub rebound_damping: [f32; 2],
    pub tire_width_mm: [f32; 2],
    pub tire_aspect_percent: [f32; 2],
    pub rim_diameter_in: [f32; 2],
}

#[derive(Clone, Copy, Debug)]
pub struct SuspensionRates {
    pub axles: [nfsmw_vehicle::native_suspension::SuspensionParams; 2],
    pub anti_roll: [f32; 2],
}

impl VehicleProfile {
    /// Same fixed layouts as the race BMW (0x6a0910, 0x66bb00, 0x66c180).
    pub fn stock_engine(
        &self, index: &AttributeIndex<'_>, definition: Definition, drive: &Drivetrain,
    ) -> Result<StockEngine> {
        use nfsmw_vehicle::{native_controls, native_crank};
        let engine = self.collection(ENGINE).ok_or("missing racer engine")?;
        let transmission = self.collection(TRANSMISSION).ok_or("missing racer transmission")?;
        let tires = self.collection(TIRES).ok_or("missing racer tires")?;
        let reference = index.inherited_field(definition.collection, PVEHICLE, INDUCTION, 20)?
            .ok_or("missing racer induction")?;
        if word(reference, 0) >> 16 == 0 || word(reference, 4) != 12 || word(reference, 8) != INDUCTION
            || word(engine, 0x3c) != 0x00030003 || word(engine, 0x40) != 4
        {
            return Err("unsupported racer engine bindings".into());
        }
        let induction = self.collection(INDUCTION)
            .unwrap_or(index.layout(word(reference, 12), INDUCTION, 0x1c)?.0);
        let mix = native_controls::tire_mix_samples(tires)?;
        let mut tire_mix = [0.; 4];
        tire_mix.get_mut(..mix.len()).ok_or("invalid racer tire mix count")?.copy_from_slice(&mix);
        let mut stock = StockEngine {
            induction: native_crank::InductionConfig {
                low_boost: scalar(induction, 0),
                high_boost: scalar(induction, 0x18),
                vacuum: scalar(induction, 8),
                threshold_fraction: scalar(induction, 0xc),
                rise_seconds: scalar(induction, 0x10),
                fall_seconds: scalar(induction, 4),
            },
            drag: std::array::from_fn(|i| scalar(engine, 0x44 + i * 4)),
            rotational_scale: scalar(engine, 0x50),
            differential: std::array::from_fn(|i| scalar(transmission, 0x34 + i * 4)),
            converter: scalar(transmission, 0x6c),
            reaction: scalar(transmission, 0x74),
            peak_rpm: 0.,
            engine_speed_divisor: native_controls::engine_tire_mix_divisor(engine, transmission, tires, 0.)?,
            tire_mix,
            mix_count: mix.len(),
            yaw_scale: scalar(tires, 0x4c),
        };
        if ![stock.converter, stock.reaction, stock.yaw_scale,
            stock.induction.rise_seconds, stock.induction.fall_seconds]
            .into_iter().chain(stock.differential).all(f32::is_finite)
            || drive.torque_lb_ft.len() != 9
        {
            return Err("invalid racer crank profile".into());
        }
        let step = (drive.torque_domain_max_rpm - drive.idle_rpm) / 8.;
        let boost: [f32; 9] = std::array::from_fn(|n| {
            stock.boost(drive.idle_rpm + step * n as f32, drive.idle_rpm, drive.limiter_rpm)
        });
        stock.peak_rpm = native_crank::peak_torque_rpm(&drive.torque_lb_ft, &boost,
            drive.idle_rpm, drive.torque_domain_max_rpm, drive.limiter_rpm)?;
        Ok(stock)
    }

    pub fn suspension_rates(&self) -> Option<SuspensionRates> {
        let chassis = self.collection(CHASSIS)?.get(..0x5c)?;
        if (0..chassis.len()).step_by(4).any(|at| !scalar(chassis, at).is_finite()) {
            return None;
        }
        let force_units = 175.1268; // speed.exe 0x8aae8c
        let length_units = 0.0254; // speed.exe 0x8a9388
        let gravity = 9.81; // speed.exe 0x891608
        let axles = std::array::from_fn(|axle| {
            let at = |offset| scalar(chassis, offset + axle * 4);
            nfsmw_vehicle::native_suspension::SuspensionParams {
                progressive: at(0x08),
                spring_stiffness: at(0x38) * force_units,
                compression_damping: at(0x30) * force_units,
                rebound_damping: at(0x28) * force_units,
                digression_velocity: at(0x40) * length_units,
                digression_exponent: 1. - at(0x00),
                damping_cutoff_per_context_mass: scalar(chassis, 0x58) * gravity,
            }
        });
        let anti_roll = [scalar(chassis, 0x48), scalar(chassis, 0x4c)].map(|v| v * force_units);
        Some(SuspensionRates { axles, anti_roll })
    }

    /// AI vehicle constructor 0x43a9a0 builds these ten acceleration samples once.
    pub fn pursuit_acceleration(
        &self, index: &AttributeIndex<'_>, definition: Definition, drive: &Drivetrain,
    ) -> Result<PursuitAcceleration> {
        let tires = self.collection(TIRES).and_then(|b| b.get(..0x48)).ok_or("missing AI tire profile")?;
        let chassis = self.collection(CHASSIS).and_then(|b| b.get(..0x74)).ok_or("missing AI chassis profile")?;
        let transmission = self.collection(TRANSMISSION).and_then(|b| b.get(..0x70)).ok_or("missing AI transmission profile")?;
        if drive.ratios.len() < 3 || drive.efficiencies.len() < drive.ratios.len() {
            return Err("incomplete AI transmission profile".into());
        }
        if drive.torque_lb_ft.len() <= 1 {
            return Ok(PursuitAcceleration::default());
        }
        let mut boost = vec![0.; drive.torque_lb_ft.len()];
        let rpm_step = (drive.torque_domain_max_rpm - drive.idle_rpm) / (boost.len() - 1) as f32;
        if let Some(reference) = index.inherited_field(definition.collection, PVEHICLE, INDUCTION, 20)? {
            if word(reference, 0) >> 16 == 0 || word(reference, 4) != 12 || word(reference, 8) != INDUCTION {
                return Err("invalid AI induction reference".into());
            }
            let layout = self.collection(INDUCTION)
                .unwrap_or(index.layout(word(reference, 12), INDUCTION, 0x1c)?.0);
            let mut rpm = drive.idle_rpm;
            for sample in &mut boost {
                *sample = nfsmw_vehicle::native_crank::ordinary_induction_boost(
                    rpm, drive.idle_rpm, drive.limiter_rpm, scalar(layout, 0),
                    scalar(layout, 8), scalar(layout, 0xc), scalar(layout, 0x18),
                )?;
                rpm += rpm_step;
            }
        }
        let peak = nfsmw_vehicle::native_crank::peak_torque_rpm(
            &drive.torque_lb_ft, &boost, drive.idle_rpm, drive.torque_domain_max_rpm, drive.limiter_rpm,
        )?;
        let mut rpm = drive.idle_rpm;
        let mut count = 0;
        let mut total = 0.;
        for (&torque, modifier) in drive.torque_lb_ft.iter().zip(boost) {
            if rpm >= peak {
                let fraction = if peak - drive.idle_rpm > 1e-6 { 1. } else { 0. };
                let converter = 1. + (1. - fraction) * scalar(transmission, 0x6c);
                total += torque * (1. + modifier) * converter;
                count += 1;
            }
            rpm += rpm_step;
            if rpm >= drive.limiter_rpm { break; }
        }
        let mut result = PursuitAcceleration::default();
        if count == 0 { return Ok(result); }
        let torque_nm = total / count as f32 * 1.3558;
        if torque_nm <= 0. { return Ok(result); }
        let radius = 0.5 * (scalar(tires, 0x34) * 0.0254
            + scalar(tires, 0x2c) * 0.01 * scalar(tires, 0x44) * 0.002);
        let drag = scalar(chassis, 0x70);
        if radius <= 1e-6 || !radius.is_finite() || !drag.is_finite() {
            return Err("invalid AI tire radius or drag".into());
        }
        let mut knots: Vec<(f32, f32)> = Vec::new();
        for (&gear, &efficiency) in drive.ratios[2..].iter().zip(&drive.efficiencies[2..]) {
            let ratio = gear * drive.final_drive;
            if ratio <= 0. { break; }
            let mut speed = drive.limiter_rpm / ratio * radius * 0.10471976;
            let mut accel = (torque_nm * ratio * efficiency / radius - speed * drag * speed) / self.mass;
            if accel <= 0. {
                let (last_speed, last_accel) = knots.last().copied().unwrap_or_default();
                if last_accel <= 0. { break; }
                speed = (speed - last_speed) * (1. - last_accel / (last_accel - accel)) + last_speed;
                accel = 0.;
            }
            knots.push((speed, accel));
            result.max_speed = result.max_speed.max(speed);
            if accel == 0. { break; }
        }
        if let Some(&(first_speed, first_accel)) = knots.first() {
            for (i, sample) in result.samples.iter_mut().enumerate() {
                let speed = i as f32 * result.max_speed / 9.;
                *sample = if speed <= first_speed {
                    first_accel
                } else if let Some(span) = knots.windows(2).find(|s| speed < s[1].0) {
                    let width = span[1].0 - span[0].0;
                    let t = if width.abs() > 1e-6 { (speed - span[0].0) / width } else { 0.5 };
                    span[0].1 + t * (span[1].1 - span[0].1)
                } else {
                    knots.last().unwrap().1
                };
            }
        }
        Ok(result)
    }

    /// Controller layout consumed by AIActionPursueOffRoad and AIActionRace.
    pub fn pursuit_velocity_controls(&self) -> Option<(f32, f32)> {
        let layout = self.collection(CONTROLLER)?.get(..12)?;
        let mix = scalar(layout, 0);
        let kmh = scalar(layout, 8);
        (mix.is_finite() && kmh.is_finite() && kmh > 0.).then_some((mix * 0.01, kmh / 3.6))
    }

    /// AIActionRace 0x413ee0 derives the two cornering coefficients at rest
    /// and top speed. 0x66bae0 evaluates the chassis load term at that speed.
    pub fn pursuit_cornering(&self, max_speed: f32) -> Option<[f32; 2]> {
        let tires = self.collection(TIRES)?;
        let chassis = self.collection(CHASSIS)?;
        let body = self.collection(RIGID_BODY)?;
        let base = scalar(tires, 0x38).min(scalar(tires, 0x3c));
        let load = scalar(body, 0xf0);
        let aero = max_speed * scalar(chassis, 0x68) * 2000. / self.mass;
        let at_speed = (load - aero) / load * base;
        (base > 0. && max_speed > 0. && at_speed.is_finite()).then_some([base, at_speed])
    }

    /// 0x4271d0/0x4271fd read the gains from the cop's driving collection.
    pub fn pursuit_speed_gains(&self, index: &AttributeIndex<'_>) -> Result<[f32; 2]> {
        let owner = self.collections.iter().find(|row| row.class == CONTROLLER)
            .ok_or("missing pursuit controller")?.node;
        let read = |key| -> Result<f32> {
            let value = index.inherited_scalar(owner, CONTROLLER, key)?.unwrap_or(0.);
            if !value.is_finite() { return Err("invalid pursuit speed gain".into()); }
            Ok(value)
        };
        Ok([read(0xec57e16b)?, read(0xcc320329)?])
    }

    /// Rigid-body construction offset in the original collision-model frame.
    pub fn local_com(&self) -> [f32; 3] {
        self.collection(RIGID_BODY).map_or([0.; 3], |layout|
            std::array::from_fn(|axis| scalar(layout, 0x90 + axis * 4)))
    }

    fn collection(&self, class: u32) -> Option<&[u8]> {
        self.collections
            .iter()
            .find(|row| row.class == class)
            .map(|row| row.layout.as_slice())
    }

    pub fn drivetrain(&self) -> Result<Option<Drivetrain>> {
        let (Some(engine), Some(transmission)) =
            (self.collection(ENGINE), self.collection(TRANSMISSION))
        else {
            return Ok(None);
        };
        let array = |layout: &[u8], offset: usize, limit: usize| -> Result<Vec<f32>> {
            let header = word(layout, offset);
            let count = (header >> 16) as usize;
            let capacity = (header & 0xffff) as usize;
            if count == 0 || count > capacity || capacity > limit || word(layout, offset + 4) != 4 {
                return Err("invalid original drivetrain array".into());
            }
            let values: Vec<_> = (0..count)
                .map(|i| scalar(layout, offset + 8 + i * 4))
                .collect();
            if values.iter().any(|value| !value.is_finite()) {
                return Err("nonfinite original drivetrain value".into());
            }
            Ok(values)
        };
        let result = Drivetrain {
            torque_lb_ft: array(engine, 0, 9)?,
            idle_rpm: scalar(engine, 0x5c),
            limiter_rpm: scalar(engine, 0x58),
            torque_domain_max_rpm: scalar(engine, 0x54),
            ratios: array(transmission, 0, 9)?,
            efficiencies: array(transmission, 0x40, 9)?,
            shift_scale: scalar(transmission, 0x7c),
            final_drive: scalar(transmission, 0x80),
            front_drive_share: scalar(transmission, 0x70),
        };
        if result.ratios.len() < 3
            || result.ratios[1] != 0.
            || result.efficiencies.len() < result.ratios.len()
            || result.shift_scale < 0.
            || ![
                result.idle_rpm,
                result.shift_scale,
                result.limiter_rpm,
                result.torque_domain_max_rpm,
                result.final_drive,
            ]
            .iter()
            .all(|value| value.is_finite() && *value > 0.)
            || !(0. ..=1.).contains(&result.front_drive_share)
        {
            return Err("invalid original drivetrain scalars".into());
        }
        Ok(Some(result))
    }

    pub fn axle_tuning(&self) -> Option<AxleTuning> {
        let chassis = self.collection(CHASSIS)?;
        let tires = self.collection(TIRES)?;
        let pair = |bytes: &[u8], offset| [scalar(bytes, offset), scalar(bytes, offset + 4)];
        Some(AxleTuning {
            steering_scale: scalar(tires, 0x48),
            wheelbase_m: scalar(chassis, 0x54),
            track_m: pair(chassis, 0x20),
            springs: pair(chassis, 0x38),
            lateral_coefficient: pair(tires, 0x18),
            travel_m: pair(chassis, 0x10).map(|v| v * 0.0254),
            ride_offset_m: pair(chassis, 0x18).map(|v| v * 0.0254),
            com_height_m: scalar(chassis, 0x50) * 0.0254,
            front_bias_percent: scalar(chassis, 0x6c),
            front_z: scalar(chassis, 0x64),
            drag: scalar(chassis, 0x70),
            downforce: scalar(chassis, 0x68),
            downforce_bias_percent: scalar(chassis, 0x5c),
            bump_damping: pair(chassis, 0x30),
            rebound_damping: pair(chassis, 0x28),
            tire_width_mm: pair(tires, 0x40),
            tire_aspect_percent: pair(tires, 0x28),
            rim_diameter_in: pair(tires, 0x30),
        })
    }

    pub fn axle_tire_forces(&self) -> Option<[nfsmw_vehicle::native_tire::TireParams; 2]> {
        use nfsmw_vehicle::native_tire_inputs::tire_params;
        let tires = self.collection(TIRES)?;
        let brakes = self.collection(BRAKES)?;
        Some([tire_params(tires, brakes, 0).ok()?, tire_params(tires, brakes, 2).ok()?])
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PursuitAcceleration {
    pub max_speed: f32,
    samples: [f32; 10],
}

impl PursuitAcceleration {
    /// 0x4223e0 indexes the regular table by absolute speed.
    pub fn at(self, speed: f32) -> f32 {
        if self.max_speed <= 0. { return 0.; }
        let x = (speed.abs() * 9. / self.max_speed).min(9.);
        let lo = x as usize;
        self.samples[lo] + (x - lo as f32) * (self.samples[(lo + 1).min(9)] - self.samples[lo])
    }
}

#[test]
#[ignore = "requires installed original GLOBAL/ATTRIBUTES.BIN"]
fn installed_pursuit_driving_tables() -> Result<()> {
    let root = std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?;
    let source = Source::open(Path::new(&root))?;
    let index = source.attributes()?;
    for definition in std::iter::once(RACE_BMW).chain(POLICE) {
        let profile = profile(&index, definition)?;
        let suspension = profile.suspension_rates().ok_or("missing suspension rates")?;
        assert!(suspension.axles.iter().all(|axle| axle.spring_stiffness > 0.));
        let drivetrain = profile.drivetrain()?.ok_or("missing drivetrain")?;
        let curve = profile.pursuit_acceleration(&index, definition, &drivetrain)?;
        assert!(curve.max_speed > 0., "{}", definition.name);
        let cornering = profile.pursuit_cornering(curve.max_speed).ok_or("missing cornering coefficients")?;
        assert!(cornering.iter().all(|value| value.is_finite()));
        assert!(curve.at(0.) > 0.);
        assert_eq!(curve.at(-20.), curve.at(20.));
        assert!(curve.at(0.) >= curve.at(30.));
        let (_, ceiling) = profile.pursuit_velocity_controls().ok_or("missing driving controls")?;
        let gains = profile.pursuit_speed_gains(&index)?;
        match definition.name {
            "COPMIDSIZE" => {
                assert_eq!(ceiling, 280. / 3.6);
                assert_eq!(gains, [1.6, 1.05]);
            }
            "COPSUV" | "COPSUVL" => assert_eq!(ceiling, 50. / 3.6),
            _ => {}
        }
        eprintln!("{} ceiling={ceiling:.3} gains={gains:?} max={:.3} acceleration={:?}",
            definition.name, curve.max_speed, curve.samples);
        eprintln!("{} chassis rates: {suspension:?}", definition.name);
    }
    Ok(())
}

#[derive(Debug)]
pub struct Collection {
    pub class: u32,
    pub node: u32,
    pub offset: usize,
    /// Original fixed-layout bytes excluding the sparse overrides.
    pub layout: Vec<u8>,
}

impl Collection {
    pub fn name(&self) -> &'static str {
        match self.class {
            ENGINE => "Engine",
            TRANSMISSION => "Transmission",
            CHASSIS => "Chassis",
            TIRES => "Tires",
            BRAKES => "Brakes",
            INDUCTION => "Forced induction",
            NOS => "Nitrous",
            RIGID_BODY => "Rigid body",
            DAMAGE => "Damage",
            CONTROLLER => "Controller",
            _ => "Vehicle attribute",
        }
    }
}

pub(crate) fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

pub(crate) fn scalar(bytes: &[u8], offset: usize) -> f32 {
    f32::from_bits(word(bytes, offset))
}

pub fn profile(index: &AttributeIndex<'_>, definition: Definition) -> Result<VehicleProfile> {
    let name = definition.collection;
    let (ecar, ecar_offset) = index.layout(definition.model_collection, ECAR, 80)?;
    let (body, pvehicle_offset) = index.layout(name, PVEHICLE, 60)?;
    if index.layout_string(pvehicle_offset, 0x1c)? != definition.model_name {
        return Err("pvehicle model string differs from the catalog carrier".into());
    }
    if word(ecar, 0) != 0x00040004 || word(ecar, 4) & 0xffff != 16 {
        return Err("unsupported civilian wheel position array".into());
    }
    let height = index.inherited_field(definition.model_collection, ECAR, FRONT_TIRE_OFFSET, 16)?;
    if height.is_some_and(|bytes| word(bytes, 0) != 0x00020002 || word(bytes, 4) != 4) {
        return Err("unsupported civilian tire offset array".into());
    }
    let wheels = std::array::from_fn(|i| {
        let mut wheel = std::array::from_fn(|j| scalar(ecar, 16 + i * 16 + j * 4));
        wheel[2] += height.map_or(0., |bytes| scalar(bytes, 8 + (i / 2) * 4));
        wheel
    });
    let extra_rear_axle_offset = index
        .inherited_scalar(definition.model_collection, ECAR, EXTRA_REAR_AXLE_OFFSET)?
        .unwrap_or(0.);
    let mass = scalar(body, 56);
    let inertia_scale = std::array::from_fn(|i| scalar(body, i * 4));
    if !mass.is_finite()
        || mass <= 0.
        || inertia_scale.iter().any(|f| !f.is_finite() || *f <= 0.)
        || !extra_rear_axle_offset.is_finite()
        || wheels.iter().flatten().any(|f| !f.is_finite())
        || wheels.iter().any(|wheel| wheel[3] <= 0.)
    {
        return Err("invalid original vehicle dimensions or mass".into());
    }
    let mut collections = Vec::new();
    for (class, size, array) in [
        (ENGINE, 96, true),
        (TRANSMISSION, 132, true),
        (CHASSIS, 116, true),
        (TIRES, 80, true),
        (BRAKES, 20, true),
        (RIGID_BODY, 260, false),
        (CONTROLLER, 12, false),
        (DAMAGE, 104, false),
    ] {
        let Some(reference) =
            index.inherited_field(name, PVEHICLE, class, if array { 20 } else { 12 })?
        else {
            continue;
        };
        let start = if array {
            // First element corresponds to the ordinary (no upgrades) loadout.
            if word(reference, 0) >> 16 == 0 || word(reference, 4) != 12 {
                return Err("unsupported vehicle collection array".into());
            }
            8
        } else {
            0
        };
        if word(reference, start) != class {
            return Err("vehicle collection reference class mismatch".into());
        }
        let node = word(reference, start + 4);
        let (layout, offset) = index.layout(node, class, size)?;
        collections.push(Collection {
            class,
            node,
            offset,
            layout: layout.to_vec(),
        });
    }
    Ok(VehicleProfile {
        wheels,
        extra_rear_axle_offset,
        mass,
        inertia_scale,
        collision_key: word(body, 24),
        ecar_offset,
        pvehicle_offset,
        collections,
        towed_collection: index
            .inherited_field(name, PVEHICLE, TOWED_VEHICLE, 12)?
            .map(|reference| {
                if word(reference, 0) != PVEHICLE {
                    return Err("towed vehicle reference class mismatch");
                }
                Ok(word(reference, 4))
            })
            .transpose()?,
    })
}

pub struct Source {
    root: std::path::PathBuf,
    attributes: Vec<u8>,
    globals: Vec<u8>,
    shared: BTreeMap<u32, Texture>,
    common: Vec<u8>,
    common_keys: BTreeSet<u32>,
}

pub(crate) fn read(path: &Path) -> Result<Vec<u8>> {
    Ok(nfsmw_formats::pack::vehicle(path)?)
}

pub(crate) fn compressed_keys(bytes: &[u8]) -> Result<BTreeSet<u32>> {
    let mut keys = BTreeSet::new();
    chunk::walk(bytes, 8, 100_000, |part, _| {
        if part.id == 0x33310002 {
            keys.extend(part.payload.chunks_exact(8).map(|row| word(row, 0)));
        }
        Ok(())
    })?;
    Ok(keys)
}

fn compressed(bytes: &[u8], keys: &[u32]) -> Result<BTreeMap<u32, Texture>> {
    Ok(
        plain_tpk::parse_compressed_selected(bytes, keys, texture::Limits::default())?
            .into_iter()
            .map(|t| {
                (
                    t.key,
                    Texture {
                        width: t.width.into(),
                        height: t.height.into(),
                        rgba: t.rgba.into(),
                    },
                )
            })
            .collect(),
    )
}

fn stock_light_key(car: &str, key: u32, available: &BTreeSet<u32>) -> Option<u32> {
    use crate::bmw::hash;
    let aliases: [(&[&str], &[&str]); 4] = [
        (&["HEADLIGHT_LEFT", "HEADLIGHT_RIGHT"], &["HEADLIGHT_OFF", "HEADLIGHT_ON"]),
        (&["BRAKELIGHT_LEFT", "BRAKELIGHT_RIGHT", "BRAKELIGHT_CENTRE"], &["BRAKELIGHT_OFF"]),
        (&["HEADLIGHT_GLASS_LEFT", "HEADLIGHT_GLASS_RIGHT"], &["HEADLIGHT_GLASS_OFF", "HEADLIGHT_GLASS_ON"]),
        (&["BRAKELIGHT_GLASS_LEFT", "BRAKELIGHT_GLASS_RIGHT", "BRAKELIGHT_GLASS_CENTRE"], &["BRAKELIGHT_GLASS_OFF"]),
    ];
    aliases.iter().find(|(names, _)| names.iter().any(|name| hash(name) == key))?
        .1.iter().map(|target| hash(&format!("{car}_KIT00_{target}")))
        .find(|target| available.contains(target))
}

impl Source {
    pub fn open(root: &Path) -> Result<Self> {
        let globals = read(&root.join("GLOBAL/GLOBALB.BUN"))?;
        let shared = plain_tpk::parse(&globals, texture::Limits::default())?
            .into_iter()
            .map(|t| {
                (
                    t.key,
                    Texture {
                        width: t.width.into(),
                        height: t.height.into(),
                        rgba: t.rgba.into(),
                    },
                )
            })
            .collect();
        let common = read(&root.join("CARS/TEXTURES.BIN"))?;
        let common_keys = compressed_keys(&common)?;
        Ok(Self {
            root: root.to_owned(),
            attributes: read(&root.join("GLOBAL/ATTRIBUTES.BIN"))?,
            globals,
            shared,
            common,
            common_keys,
        })
    }

    pub fn attributes(&self) -> Result<AttributeIndex<'_>> {
        AttributeIndex::with_binary_relocations(&self.attributes, &CLASSES)
    }

    pub fn global_carrier(&self) -> &[u8] {
        &self.globals
    }

    pub fn model(&self, definition: Definition, profile: &VehicleProfile) -> Result<VehicleModel> {
        self.equipped_model(definition, profile, None)
    }

    pub fn equipped_model(
        &self, definition: Definition, profile: &VehicleProfile,
        preset: Option<&nfsmw_formats::event_barriers::races::Preset>,
    ) -> Result<VehicleModel> {
        if preset.is_some_and(|preset| preset.model != definition.model_name) {
            return Err("preset and model mismatch".into());
        }
        let appearance = if RACERS.iter().any(|car| car.name == definition.name) {
            let directory = self.root.join("CARS").join(definition.model_name);
            preset.map(|row| crate::garage::appearance::Appearance::read(&self.globals, &directory, row))
                .transpose()?
        } else {
            None
        };
        self.assemble_model(definition, &profile.wheels, profile.extra_rear_axle_offset, appearance)
    }

    /// COPHELI has no tire placements or ground-vehicle handling profile.
    pub fn helicopter(&self) -> Result<Scene> {
        Ok(self.assemble_model(COPHELI, &[], 0., None)?.scene)
    }

    fn assemble_model(
        &self, definition: Definition, wheels: &[[f32; 4]], extra_axle: f32,
        appearance: Option<crate::garage::appearance::Appearance>,
    ) -> Result<VehicleModel> {
        let police = POLICE.iter().any(|unit| unit.collection == definition.collection);
        let racer = RACERS.iter().any(|unit| unit.name == definition.name);
        let directory = self.root.join("CARS").join(definition.model_name);
        let bytes = read(&directory.join("GEOMETRY.BIN"))?;
        let texture_bytes = read(&directory.join("TEXTURES.BIN"))?;
        let local_keys = compressed_keys(&texture_bytes)?;
        let driver = (police || racer).then(|| format!("{}_KIT00_DRIVER_A", definition.model_name));
        let solids = geometry::parse_excluding(&bytes, driver.as_deref())?;
        let hood = appearance.as_ref().and_then(|look| {
            solids.iter().find(|s| look.matches_hood(s.name)).map(|s| s.name)
        });
        let body = appearance.as_ref().map_or("KIT00_BODY_A", |look| look.body.as_str());
        let mut extras = Vec::new();
        let mut wheel_textures = Vec::new();
        for item in appearance.iter().flat_map(|look| &look.extras) {
            let transform = if item.mount == "WHEEL" {
                wheel_textures = read(&self.root.join("CARS/WHEELS/TEXTURES.BIN"))?;
                None
            } else {
                let name = format!("{}_BASE_A", definition.model_name);
                let base = solids.iter().find(|s| s.name == name).ok_or("missing vehicle base")?;
                Some(crate::bmw::mount(&bytes, base, crate::bmw::hash(item.mount))?
                    .ok_or_else(|| format!("missing {} mount", item.mount))?)
            };
            extras.push((item.solid()?, item.mount, transform));
        }
        let wheel_keys = compressed_keys(&wheel_textures)?;
        let spoiler = extras.iter().any(|(_, mount, _)| *mount == "SPOILER");
        let mut model = VehicleModel {
            scene: Scene { meshes: Vec::new() },
            wheels: Vec::new(),
        };
        let mut textures = BTreeMap::new();
        // The display pose settles the lowest of the original tire circles.
        let lift = match wheels {
            [front, _, rear, _] => (front[3] - front[2]).max(rear[3] - rear[2]),
            [] => 0.,
            _ => return Err("invalid wheel placement count".into()),
        };
        let installed = solids.iter().map(|s| (s, None, None))
            .chain(extras.iter().map(|(s, mount, transform)| (s, Some(*mount), *transform)));
        for (solid, mount, transform) in installed {
            let Some(part) = mount.or_else(|| solid
                .name
                .strip_prefix(definition.model_name)
                .and_then(|n| n.strip_prefix('_')))
            else {
                continue;
            };
            if (spoiler && part == "KIT00_SPOILER_A")
                || (!wheel_textures.is_empty() && part == "KIT00_FRONT_TIRE_A")
            {
                continue;
            }
            let attachment = part.starts_with("KIT00_ATTACHMENT") && part.ends_with("_A");
            let police_body_part = police
                && (part.starts_with("KIT00_DAMAGE0_") || part.starts_with("KIT00_DAMAGE1_"))
                && part.ends_with("_A");
            let stock_part = racer && part.starts_with("KIT00_") && part.ends_with("_A")
                && part != "KIT00_BODY_A" && !(part == "KIT00_HOOD_A" && hood.is_some())
                && !["DECAL", "DAMAGE", "BRAKE_A", "BASE_A"].iter().any(|key| part.contains(key));
            if mount.is_none() && !attachment && !police_body_part && !stock_part
                && part != body && Some(solid.name) != hood
                && !matches!(
                    part,
                    "KIT00_FRONT_TIRE_A"
                        | "KIT00_FRONT_WINDOW_A"
                        | "KIT00_DRIVER_A"
                )
            {
                continue;
            }
            let decoded = world_mesh::decode(solid)?;
            let is_tire = part == "KIT00_FRONT_TIRE_A" || part == "WHEEL";
            if is_tire && wheels.is_empty() {
                continue;
            }
            // These rigs reuse one tire solid at every ecar pivot. Measure the
            // entire solid once so the tread, sidewalls and rim stay together.
            let tire_radius = if is_tire
                && (part == "WHEEL" || definition.model_name == "SEMI" || definition.model_name.starts_with("TRAILER"))
            {
                let radius = decoded
                    .draws
                    .iter()
                    .flat_map(|draw| {
                        let vertices = &decoded.streams[draw.stream].vertices;
                        draw.indices.iter().map(move |&i| vertices[i as usize].position)
                    })
                    .map(|[x, _, z]| x.hypot(z))
                    .fold(0., f32::max);
                if !radius.is_finite() || radius <= 0. {
                    return Err("invalid semi tire geometry radius".into());
                }
                Some(radius)
            } else {
                None
            };
            for draw in decoded.draws {
                let stored_key = solid.texture_keys[usize::from(draw.texture_slots[0])];
                // Draw initialization at 0x75f9eb installs TRAFFIC_TIRE for traffic.
                let key = if is_tire
                    && draw.name == "TIRE_KIT00_SIDEWALL"
                    && !local_keys.contains(&stored_key)
                    && !self.common_keys.contains(&stored_key)
                    && !self.shared.contains_key(&stored_key)
                {
                    TRAFFIC_TIRE
                } else {
                    stored_key
                };
                // 0x751860 binds the generic material aliases to the stock car's KIT00 textures.
                let key = if (police || racer) && !local_keys.contains(&key) {
                    let window_front = crate::bmw::hash("WINDOW_FRONT");
                    if key == crate::bmw::hash("WINDOW_REAR") && self.shared.contains_key(&window_front) {
                        // The shipped race viewer uses the shared window texture for this rear draw.
                        window_front
                    } else {
                        stock_light_key(definition.model_name, key, &local_keys).unwrap_or(key)
                    }
                } else {
                    key
                };
                let generated_skin = draw.name == "BODY" && matches!(key, 0xe8ca9939 | 0xeb424977);
                let skin = racer && ["SKIN1", "SKIN1B"].iter().any(|name| {
                    key == crate::bmw::hash(&format!("{}_{name}", definition.model_name))
                }) || (mount.is_some() && matches!(key, 0xdda11455 | 0xe9b62482 | 0x9f8a1249));
                let carbon = skin && Some(solid.name) == hood &&
                    appearance.as_ref().is_some_and(|look| look.carbon_hood(solid.name));
                let key = if carbon { crate::bmw::hash("CARBONFIBRE") } else { key };
                let stock_skin = skin && !carbon;
                let stock_glass = racer && (part.contains("_WINDOW_A") || draw.name.contains("GLASS"));
                let paint = appearance.as_ref().and_then(|look| {
                    if mount.is_some() { look.coat.as_ref() } else { look.paint.as_ref() }
                });
                if !textures.contains_key(&key) {
                    let texture = if stock_skin && paint.is_some() {
                        paint.cloned()
                    } else if local_keys.contains(&key) {
                        compressed(&texture_bytes, &[key])?.remove(&key)
                    } else if wheel_keys.contains(&key) {
                        compressed(&wheel_textures, &[key])?.remove(&key)
                    } else if self.common_keys.contains(&key) {
                        compressed(&self.common, &[key])?.remove(&key)
                    } else if generated_skin || stock_skin {
                        // These generated SKIN1 surfaces retain their original vertex
                        // colors in the editor preview pending the native compositor.
                        Some(Texture {
                            width: 1,
                            height: 1,
                            rgba: vec![255; 4].into(),
                        })
                    } else {
                        self.shared.get(&key).cloned()
                    };
                    let police_lens = police && ["_HEADLIGHT_A", "_BRAKELIGHT_A", "_FRONT_WINDOW_A", "_COP_LIGHTS_A"]
                        .iter().any(|suffix| part.ends_with(suffix));
                    if police_lens && texture.is_none() && draw.name.ends_with("_BULB") {
                        // Dynamic bulb materials are supplied by the test scene's lamp overlays.
                        continue;
                    }
                    let texture = texture.or_else(|| (police_lens || stock_glass).then(|| Texture {
                        width: 1,
                        height: 1,
                        rgba: if draw.name.contains("GLASS") || part.ends_with("_FRONT_WINDOW_A") {
                            [100, 113, 122, 160]
                        } else {
                            [55, 58, 61, 255]
                        }.to_vec().into(),
                    })).ok_or_else(|| {
                        format!("{} {} unresolved texture {:08x}", solid.name, draw.name, key)
                    })?;
                    textures.insert(key, texture);
                }
                let placements: &[Option<usize>] = if is_tire {
                    &[Some(0), Some(1), Some(2), Some(3)]
                } else {
                    &[None]
                };
                // 0x74f309 reads 0xb1304fde through 0x7329f0. When nonzero,
                // 0x74e160 draws both rear wheels again with a translated
                // matrix. They share the rear rotation and suspension slots.
                let tandem = [Some(2), Some(3)].into_iter()
                    .filter(|_| is_tire && extra_axle != 0.)
                    .map(|slot| (slot, extra_axle));
                for (wheel, offset) in placements.iter().map(|&slot| (slot, 0.)).chain(tandem) {
                    // Camper uses a single axle duplicated in the four-slot ecar array.
                    if let Some(i) = wheel {
                        if wheels[..i].contains(&wheels[i]) {
                            continue;
                        }
                    }
                    let radial_scale = tire_radius.zip(wheel).map(|(r, i)| wheels[i][3] / r);
                    if radial_scale.is_some_and(|s| !s.is_finite() || s <= 0.) {
                        return Err("invalid semi tire scale".into());
                    }
                    let mut vertices = Vec::new();
                    let mut indices = Vec::new();
                    let mut remap = BTreeMap::new();
                    for i in &draw.indices {
                        let next = vertices.len() as u32;
                        indices.push(*remap.entry(*i).or_insert_with(|| {
                            let source = decoded.streams[draw.stream].vertices[*i as usize];
                            let [mut x, mut y, mut z] = source.position;
                            let [mut nx, mut ny, mut nz] = source.normal;
                            if let Some(matrix) = transform {
                                [x, y, z] = matrix.transform_point3(source.position.into()).to_array();
                                [nx, ny, nz] = matrix.transform_vector3(source.normal.into()).normalize_or_zero().to_array();
                            }
                            if let Some(index) = wheel {
                                let anchor = wheels[index];
                                if let Some(scale) = radial_scale {
                                    // Y runs along the axle. Keep its width and apply
                                    // the inverse transpose to the surface normal.
                                    x *= scale;
                                    z *= scale;
                                    [nx, ny, nz] = glam::Vec3::new(nx / scale, ny, nz / scale)
                                        .normalize_or_zero()
                                        .to_array();
                                }
                                if anchor[1] > 0. {
                                    (x, y, nx, ny) = (-x, -y, -nx, -ny);
                                }
                                x += anchor[0] + offset;
                                y += anchor[1];
                                z += anchor[2];
                            }
                            vertices.push(Vertex {
                                position: [-y, z + lift, -x],
                                normal: [-ny, nz, -nx],
                                uv: source.uv,
                                color: if generated_skin {
                                    let [_, r, g, b] = source.color_argb.to_be_bytes();
                                    [r as f32 / 255., g as f32 / 255., b as f32 / 255., 1.]
                                } else {
                                    [1.; 4]
                                },
                            });
                            next
                        }));
                    }
                    if let Some(index) = wheel {
                        let [x, y, z, _] = wheels[index];
                        model
                            .wheels
                            .push((model.scene.meshes.len(), index, [-y, z + lift, -x - offset]));
                    }
                    model.scene.meshes.push(Mesh {
                        environment: None,
                        name: format!("{}::{}", solid.name, draw.name),
                        vertices,
                        indices,
                        texture: textures[&key].clone(),
                        // Distinct body paint for the dynamic SKIN1 material.
                        // Stock badge, lens and wheel materials keep their textures.
                        tint: if stock_skin && paint.is_none() {
                            match definition.collection % 7 {
                                0 => [0.92, 0.24, 0.06, 1.],
                                1 => [0.10, 0.46, 0.91, 1.],
                                2 => [0.93, 0.72, 0.09, 1.],
                                3 => [0.18, 0.69, 0.49, 1.],
                                4 => [0.84, 0.10, 0.18, 1.],
                                5 => [0.42, 0.21, 0.74, 1.],
                                _ => [0.47, 0.50, 0.55, 1.],
                            }
                        } else { [1.; 4] },
                        transparent: stock_glass || part.ends_with("_FRONT_WINDOW_A") || draw.name.contains("GLASS")
                            || (racer && matches!(draw.name, "BADGING" | "DOORLINE")),
                    });
                }
            }
        }
        if model.scene.meshes.is_empty() || (!wheels.is_empty() && model.wheels.is_empty()) {
            return Err("vehicle carrier lacks a body or wheels".into());
        }
        if CIVILIAN.iter().any(|v| v.name == definition.name) {
            attach_optics(&mut model.scene, definition.model_name);
        }
        Ok(model)
    }
}

// One opaque draw per carrier. Keep the tire pivots, material indices and
// authored body unchanged. Trailer and gallery offsets are applied later.
fn attach_optics(scene: &mut Scene, name: &str) {
    use crate::civilian_lamps::{calibrate, Kind};
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for lens in calibrate(name, scene) {
        let kind = match lens.kind {
            Kind::Head => 1.,
            Kind::Tail => 2.,
            Kind::FrontSignal => 3.,
            Kind::RearSignal => 4.,
            Kind::Reverse => 5.,
        };
        let offset = vertices.len() as u32;
        let mut lo = glam::Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for v in &lens.mesh.vertices {
            lo = lo.min(v.position.into());
            hi = hi.max(v.position.into());
        }
        let size = hi - lo;
        let aspect = (size.x.hypot(size.z) / size.y.max(0.01)).clamp(0.25, 5.);
        indices.extend(lens.mesh.indices.into_iter().map(|i| offset + i));
        vertices.extend(lens.mesh.vertices.into_iter().map(|mut v| {
            // This draw uses the existing vertex stream for circuit/side
            // identity and the width-to-height ratio of each aperture.
            v.color = [kind, lens.side as f32, aspect, 1.];
            v
        }));
    }
    if indices.is_empty() {
        return;
    }
    // Linear RGB. Warm sealed beams, neutral halogens and cooler projectors.
    let tint = match name {
        "TRAFAMB" | "TRAFFIRE" | "TRAFGARB" | "GARB" | "SEMI" | "TRAFCEMTR" | "CEMTR"
        | "TRAFDMPTR" | "TRAFCOURT" | "TRAFVANB" => [1., 0.71, 0.43, 1.],
        "TRAFSUVA" | "TRAF4DSEDC" | "TRAFFICCOUP" => [1., 0.92, 0.81, 1.],
        _ => [1., 0.81, 0.59, 1.],
    };
    scene.meshes.push(Mesh {
        environment: None,
        name: format!("{name}::CIVILIAN_OPTICS"),
        vertices,
        indices,
        texture: Texture { width: 1, height: 1, rgba: std::sync::Arc::from([255; 4]) },
        tint,
        transparent: false,
    });
}

pub struct VehicleModel {
    pub scene: Scene,
    /// Mesh index, native wheel slot, and display pivot for articulated rendering.
    pub wheels: Vec<(usize, usize, [f32; 3])>,
}

#[test]
#[ignore = "requires NFS_MW_ROOT"]
fn installed_racer_catalog() -> Result<()> {
    let root = std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?;
    let source = Source::open(Path::new(&root))?;
    let index = source.attributes()?;
    let mut errors = Vec::new();
    for &definition in RACERS {
        let check = || -> Result<()> {
            let profile = profile(&index, definition)?;
            let model = source.model(definition, &profile)?;
            assert!(model.scene.meshes.iter().any(|m| m.name.contains("KIT00_BODY_A::")));
            for slot in 0..4 {
                assert!(model.wheels.iter().any(|(_, n, _)| *n == slot));
            }
            let drive = profile.drivetrain()?.ok_or("missing racer drivetrain")?;
            let stock = profile.stock_engine(&index, definition, &drive)?;
            assert!(stock.peak_rpm >= drive.idle_rpm);
            let curve = profile.pursuit_acceleration(&index, definition, &drive)?;
            assert!(curve.max_speed > 0.);
            assert!(profile.pursuit_cornering(curve.max_speed).is_some());
            Ok(())
        };
        if let Err(error) = check() {
            errors.push(format!("{} {error}", definition.name));
        }
    }
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    Ok(())
}

#[test]
#[ignore = "requires installed original vehicle carriers via NFS_MW_ROOT"]
fn installed_tandems_repeat_only_the_rear_pair_at_the_signed_offset() -> Result<()> {
    let root = std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?;
    let source = Source::open(Path::new(&root))?;
    let index = source.attributes()?;
    for &definition in CIVILIAN {
        let profile = profile(&index, definition)?;
        let expected = match definition.model_name {
            "SEMI" => 1.5,
            "TRAFCEMTR" | "CEMTR" => 0.93,
            "TRAFDMPTR" => -1.,
            _ => 0.,
        };
        assert_eq!(profile.extra_rear_axle_offset, expected, "{}", definition.name);
        if expected == 0. && definition.name != "TRAFTAXI" {
            continue;
        }
        let model = source.model(definition, &profile)?;
        for (slot, wheel) in profile.wheels.iter().enumerate() {
            let mut positions = model.wheels.iter()
                .filter(|(_, i, _)| *i == slot)
                .map(|(_, _, p)| p[2]).collect::<Vec<_>>();
            let mut wanted = vec![-wheel[0]];
            if slot >= 2 && expected != 0. {
                wanted.push(-wheel[0] - expected);
            }
            positions.sort_by(f32::total_cmp);
            positions.dedup();
            wanted.sort_by(f32::total_cmp);
            assert_eq!(positions, wanted, "{} slot {slot}", definition.name);
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires installed original vehicle carriers via NFS_MW_ROOT"]
fn installed_semi_tire_geometry_matches_each_ecar_radius() -> Result<()> {
    let root = std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?;
    let source = Source::open(Path::new(&root))?;
    let index = source.attributes()?;
    for &definition in CIVILIAN
        .iter()
        .filter(|d| d.model_name == "SEMI" || d.name.starts_with("TRAILER"))
    {
        let profile = profile(&index, definition)?;
        let model = source.model(definition, &profile)?;
        let mut radii = [0.0_f32; 4];
        let mut bottom = [f32::INFINITY; 4];
        for &(mesh, slot, [_, y, z]) in &model.wheels {
            for v in &model.scene.meshes[mesh].vertices {
                let [_, vy, vz] = v.position;
                radii[slot] = radii[slot].max((vy - y).hypot(vz - z));
                bottom[slot] = bottom[slot].min(vy);
                assert!(glam::Vec3::from(v.normal).is_finite());
            }
        }
        for (slot, wheel) in profile.wheels.iter().enumerate() {
            assert!((radii[slot] - wheel[3]).abs() < 1e-5, "{} slot {slot}", definition.name);
            // The SEMI rear pair is authored 2 cm above the front contact plane.
            let gap = if definition.model_name == "SEMI" && slot >= 2 {
                0.02
            } else {
                0.
            };
            assert!(
                (bottom[slot] - gap).abs() < 0.004,
                "{} slot {slot}: {bottom:?}",
                definition.name
            );
        }
    }
    Ok(())
}

/// The airborne VLT slot is separate from the drivable ground catalog.
pub const COPHELI: Definition = Definition::powered("COPHELI", 0x06465eb2);

/// The patrol SUV has a separate PVEHICLE record and shares its parent's model.
pub const POLICE: [Definition; 10] = [
    Definition::powered("COPMIDSIZE", 0xbb9b2938),
    Definition::powered("COPGHOST", 0xa3a1d182),
    Definition::powered("COPGTO", 0xcc985356),
    Definition::powered("COPGTOGHOST", 0xe9ec1df6),
    Definition::powered("COPSPORT", 0x7a49cccb),
    Definition::powered("COPSPORTGHOST", 0xa4eb6688),
    Definition::powered("COPSPORTHENCH", 0xb2f32fe2),
    Definition::powered("COPSUV", 0x38b38226),
    Definition::powered("COPSUVL", 0x54b10e38),
    Definition::variant("COPSUVPATROL", 0x2e149eac, "COPSUV", 0x38b38226),
];
