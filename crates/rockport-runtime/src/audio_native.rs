//! Source-backed ordinary dual-Ginsu control kernels.
//!
//! Evidence: speed.exe SHA80774c2e..., 4b4b60 (RPM envelope), 4b4ca0
//! (four-frame RPM-difference history), 4c5900 (RPM mapping), 4bd650
//! (dual-layer mix), 4b4dd0 (engine modulation), 4eea00 (voice gain).
//! Inputs use the ORIGINAL audio interface's normalized RPM and control fields.
//! Resolving the physics-to-audio interface is separate from these kernels.
//! Ordinary local audio shifting is supplied by audio_shift. NIS/scripted RPM,
//! rev-controller/limiter and side-event sound playback remain isolated.

use crate::audio_shift::{DeltaPolicy, ShiftOutput};

/// SoundRacer694160: Engine404020.v4 supplies native filtered display RPM.
/// The idle/limiter values are engine attributes +5c/+58, respectively.
pub fn normalized_engine_rpm(filtered_rpm: f32, idle_rpm: f32, limiter_rpm: f32) -> f32 {
    ((filtered_rpm - idle_rpm) / (limiter_rpm - idle_rpm)).clamp(0.0, 1.0)
}

#[derive(Clone, Debug)]
pub struct EngineProfile {
    words: [u32; 41],
    /// Original sparse engineaudio field 38afe02e.
    pub idle_accel_level: f32,
    /// 4c8740 applies sparse07e3c833 only to EAXTunerCar (owner type2).
    /// Retained as an explicit choice so AI/raw-controller studies stay linear.
    player_rpm_curve: Option<[f32; 4]>,
}

impl EngineProfile {
    pub fn new(words: [u32; 41], idle_accel_level: f32) -> Option<Self> {
        let p = Self {
            words,
            idle_accel_level,
            player_rpm_curve: None,
        };
        let floats = [
            0x48, 0x50, 0x58, 0x64, 0x68, 0x70, 0x78, 0x7c, 0x80, 0x88, 0x8c, 0x90, 0x98, 0x9c,
        ];
        (floats.iter().all(|&o| p.f(o).is_finite())
            && p.f(0x64) > 0.0
            && p.f(0x78) > 0.0
            && p.words[0x4c / 4] > p.words[0x60 / 4]
            && idle_accel_level.is_finite())
        .then_some(p)
    }

    /// Original player audio-RPM transform. These are the four Vec4 Y values;
    /// 73dab0 does not use the stored X values or invert a Bezier X coordinate.
    pub fn with_player_rpm_curve(mut self, y: [f32; 4]) -> Option<Self> {
        if !y.iter().all(|v| v.is_finite()) {
            return None;
        }
        self.player_rpm_curve = Some(y);
        Some(self)
    }

    pub(crate) fn control_rpm(&self, normalized_rpm: f32) -> f32 {
        let normalized = self
            .player_rpm_curve
            .map_or(normalized_rpm, |y| player_rpm_bezier(normalized_rpm, y));
        normalized * 9000.0 + 1000.0
    }

    fn f(&self, offset: usize) -> f32 {
        f32::from_bits(self.words[offset / 4])
    }
    fn u(&self, offset: usize) -> f32 {
        self.words[offset / 4] as f32
    }

    /// The five original HybridMotor curve keys, not a host RPM crossfade.
    pub fn envelope(&self) -> [(f32, f32); 5] {
        let low = self.u(0x60);
        let high = self.u(0x4c);
        let span = (self.words[0x4c / 4] as i64 - self.words[0x60 / 4] as i64) as f32;
        [
            (0.0, 0.0),
            (low, 0.0),
            (low + span * self.f(0x58), 1.0),
            (high - span * self.f(0x50), 1.0),
            (high, 0.0),
        ]
    }

    /// 4c5900 consumes the original 1000..10000 audio control RPM domain.
    pub fn mapped_rpm(&self, control_rpm: f32) -> f32 {
        let control = control_rpm.clamp(1000.0, 10000.0);
        (control - 1000.0) * f32::from_bits(0x38e9_0453) * (self.f(0x9c) - self.f(0x98))
            + self.f(0x98)
    }
}

/// 73dab0, called by4c8740 before writing owner+64. No clamp is present here:
/// the ordinary upstream SoundRacer interface already normalizes to0..1.
pub fn player_rpm_bezier(t: f32, y: [f32; 4]) -> f32 {
    let u = 1.0 - t;
    t * t * t * y[3] + u * u * u * y[0] + (t * y[2] + u * y[1]) * u * t * 3.0
}

#[derive(Clone, Copy, Debug)]
pub struct EngineInput {
    /// Original physics-audio packet +1dc, from `normalized_engine_rpm`.
    pub normalized_rpm: f32,
    /// Physics controller throttle output in percent (0..100). The original
    /// Engine controller's three-sample history is applied by `step`.
    pub throttle_percent: f32,
    /// Engine controller +d0; normal ordinary value is 32767.
    pub engine_gain_q15: i32,
    /// Engine controller +108, an audio modulation envelope (ordinary 1).
    /// This is NOT the physical clutch fraction. Rev-limit/sputter activation
    /// is separate until the original triggering state is completely recovered.
    pub modulation_gain: f32,
    /// Original branches disable both gain slews in selected transition states.
    pub smooth: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EngineOutput {
    pub input_normalized_rpm: f32,
    pub shaped_normalized_rpm: f32,
    pub control_rpm: f32,
    /// Engine+118 after native audio shift RPM/oscillator selection.
    pub audio_engine_rpm: f32,
    pub audio_engine_rpm_delta: f32,
    pub shift_state: u32,
    pub shift_transition: u32,
    pub engine_gain_q15: i32,
    pub throttle_history_reset: bool,
    pub delta_history_reset: bool,
    pub gain_smoothing: bool,
    pub mapped_rpm: f32,
    pub rpm_delta_average: f32,
    pub acceleration_q15: i32,
    pub deceleration_q15: i32,
    /// Hybrid+38, the ordinary AEMS bank layer. This is separate from both GINs.
    pub auxiliary_q15: i32,
    /// Engine.v4c after the original three-sample input history, in percent.
    pub filtered_throttle_percent: f32,
    /// 4eea00: full packed spatial gain (32767) and 8-bit reduction to 0..127.
    pub acceleration_voice_gain: u8,
    pub deceleration_voice_gain: u8,
}

#[derive(Clone, Debug)]
pub struct EngineController {
    profile: EngineProfile,
    previous_control_rpm: f32,
    engine_rpm: f32,
    previous_engine_rpm: f32,
    engine_throttle_percent: f32,
    delta_history: [f32; 4],
    delta_count: usize,
    delta_cursor: usize,
    delta_sum: f32,
    throttle_history: [f32; 3],
    throttle_count: usize,
    throttle_cursor: usize,
    throttle_sum: f32,
    levels: [f32; 3],
    gains: [i32; 3],
}

impl EngineController {
    pub fn new(profile: EngineProfile) -> Self {
        Self {
            profile,
            previous_control_rpm: 0.0,
            engine_rpm: 0.0,
            previous_engine_rpm: 0.0,
            engine_throttle_percent: 0.0,
            delta_history: [0.0; 4],
            // Hybrid constructor4b4a20 calls653bb0(0): all four zero samples
            // already count. Engine init4b3cf0 likewise fills its throttle ring.
            delta_count: 4,
            delta_cursor: 0,
            delta_sum: 0.0,
            throttle_history: [0.0; 3],
            throttle_count: 3,
            throttle_cursor: 0,
            throttle_sum: 0.0,
            levels: [0.0; 3],
            gains: [0; 3],
        }
    }

    /// Advance once per original audio parameter update. Slews are per update,
    /// not per physics substep. Choosing the host update cadence is an adapter.
    #[cfg(test)] // Retained no-shift reference path for native control goldens.
    pub fn step(&mut self, input: EngineInput) -> EngineOutput {
        self.step_internal(input, None)
    }

    /// Original Engine+118,+11c,+124 for the NEXT SFXCTL_Shifting update.
    /// These audio states must never be substituted with physical crank RPM.
    pub fn audio_rpm_state(&self) -> (f32, f32, f32) {
        (
            self.engine_rpm,
            self.previous_engine_rpm,
            self.engine_throttle_percent,
        )
    }

    /// Ordinary local SFXCTL_Shifting integration; scripted/NIS/rev-controller
    /// and limiter dependencies remain outside this entry point.
    pub fn step_with_shift(&mut self, input: EngineInput, shift: &ShiftOutput) -> EngineOutput {
        self.step_internal(input, Some(shift))
    }

    fn step_internal(&mut self, input: EngineInput, shift: Option<&ShiftOutput>) -> EngineOutput {
        let control_rpm = self.profile.control_rpm(input.normalized_rpm);
        let raw_difference = control_rpm - self.previous_control_rpm;
        self.previous_control_rpm = control_rpm;
        let previous_engine = if shift.is_some_and(|s| s.capture_swap) {
            self.previous_engine_rpm
        } else {
            self.engine_rpm
        };
        let selected_rpm = shift.filter(|s| s.active).map_or(control_rpm, |s| s.rpm);
        //4bc870 adds the same Engine+140 RPM oscillator twice. Engine+1c4
        // belongs to excluded scripted/rev-controller behavior and stays zero.
        let engine_rpm = selected_rpm + shift.map_or(0.0, |s| 2.0 * s.rpm_oscillator);
        let engine_difference = engine_rpm - previous_engine;
        self.previous_engine_rpm = previous_engine;
        self.engine_rpm = engine_rpm;
        let policy = shift.map_or(DeltaPolicy::PushRaw, |s| s.delta_policy());
        let difference = match policy {
            DeltaPolicy::PushRaw => raw_difference,
            DeltaPolicy::PushEngine | DeltaPolicy::FillEngine => engine_difference,
            DeltaPolicy::PushEngineAbs => engine_difference.abs(),
            DeltaPolicy::FillRawAbs => raw_difference.abs(),
        };
        let delta_history_reset =
            matches!(policy, DeltaPolicy::FillRawAbs | DeltaPolicy::FillEngine);
        if delta_history_reset {
            self.delta_history.fill(difference);
            self.delta_sum = difference * 4.0;
            self.delta_count = 4;
        } else {
            self.delta_count = (self.delta_count + 1).min(4);
            self.delta_sum = (self.delta_sum + difference) - self.delta_history[self.delta_cursor];
            self.delta_history[self.delta_cursor] = difference;
            self.delta_cursor = (self.delta_cursor + 1) % 4;
        }
        let average = self.delta_sum / self.delta_count as f32;
        let p = &self.profile;
        let rpm = p.mapped_rpm(engine_rpm);
        let rate = (average + 10.0).abs();
        let acc_rate = (1.0 - (p.f(0x78) - rate) / p.f(0x78)).clamp(0.0, 1.0);
        let dec_rate = (1.0 - (p.f(0x64) - rate) / p.f(0x64)).clamp(0.0, 1.0);
        let throttle_history_reset = shift.is_some_and(|s| s.active);
        if let Some(s) = shift.filter(|s| s.active) {
            //4b4080->653bb0 resets all entries, preserving the native cursor.
            self.throttle_history.fill(s.throttle_percent);
            self.throttle_sum = s.throttle_percent * 3.0;
            self.throttle_count = 3;
        } else {
            self.throttle_count = (self.throttle_count + 1).min(3);
            self.throttle_sum = (self.throttle_sum + input.throttle_percent)
                - self.throttle_history[self.throttle_cursor];
            self.throttle_history[self.throttle_cursor] = input.throttle_percent;
            self.throttle_cursor = (self.throttle_cursor + 1) % 3;
        }
        let filtered_throttle = self.throttle_sum / self.throttle_count as f32
            + shift.map_or(0.0, |s| s.throttle_oscillator);
        self.engine_throttle_percent = filtered_throttle;
        let throttle = (filtered_throttle / 35.0).clamp(0.0, 1.0);
        let acc_high = lerp(p.f(0x7c), p.f(0x90), acc_rate);
        let envelope = curve(&p.envelope(), rpm);
        let dec_base = envelope * lerp(p.f(0x48), p.f(0x80), dec_rate);
        //4bd7d7..4bd91c: the third Hybrid+C0 level belongs to the AEMS
        //bank, not the acceleration/deceleration GINs. Preserve the original
        //complementary envelope and load interpolation instead of muting it.
        let auxiliary_coast = envelope * lerp(p.f(0x8c), p.f(0x88), dec_rate) + (1.0 - envelope);
        let targets = [
            lerp(p.idle_accel_level, acc_high, throttle),
            -dec_base * throttle + dec_base,
            lerp(
                auxiliary_coast,
                lerp(p.f(0x68), p.f(0x70), acc_rate),
                throttle,
            ),
        ];
        let engine_gain_q15 = shift.map_or(input.engine_gain_q15, |s| s.engine_gain_q15);
        let smooth = input.smooth && shift.is_none_or(|s| s.smooth_gains());
        let scale = engine_gain_q15 as f32 * f32::from_bits(0x3800_0100);
        for (i, target) in targets.into_iter().enumerate() {
            self.levels[i] = if smooth {
                slew(self.levels[i], target, f32::from_bits(0x3e4c_cccd))
            } else {
                target
            };
            let volume = match i {
                0 => p.u(0x74),
                1 => p.u(0x5c),
                //4bdb1d..4bdb38 truncates the interpolated integer volume
                //before multiplying gain and the smoothed C0 level.
                _ => lerp(p.u(0x44), p.u(0x84), throttle) as i32 as f32,
            };
            let target_gain = if i == 2 {
                (volume * scale * self.levels[i]) as i32
            } else {
                (volume * self.levels[i] * scale) as i32
            };
            self.gains[i] = if smooth {
                target_gain.clamp(self.gains[i] - 7000, self.gains[i] + 7000)
            } else {
                target_gain
            };
        }
        let acc = (self.gains[0] as f32 * input.modulation_gain) as i32;
        let dec = (self.gains[1] as f32 * input.modulation_gain) as i32;
        EngineOutput {
            input_normalized_rpm: input.normalized_rpm,
            shaped_normalized_rpm: (control_rpm - 1000.0) / 9000.0,
            control_rpm,
            audio_engine_rpm: engine_rpm,
            audio_engine_rpm_delta: engine_difference,
            shift_state: shift.map_or(0, |s| s.state),
            shift_transition: shift.map_or(0, |s| s.transition),
            engine_gain_q15,
            throttle_history_reset,
            delta_history_reset,
            gain_smoothing: smooth,
            mapped_rpm: rpm,
            rpm_delta_average: average,
            acceleration_q15: acc,
            deceleration_q15: dec,
            auxiliary_q15: (self.gains[2] as f32 * input.modulation_gain) as i32,
            filtered_throttle_percent: filtered_throttle,
            acceleration_voice_gain: voice_gain(acc, 32767),
            deceleration_voice_gain: voice_gain(dec, 32767),
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    (b - a) * t + a
}
fn slew(current: f32, target: f32, delta: f32) -> f32 {
    target.clamp(current - delta, current + delta)
}

/// 653790's clamped piecewise-linear curve, with original epsilon fallback.
pub fn curve(keys: &[(f32, f32)], x: f32) -> f32 {
    assert!(!keys.is_empty());
    if keys.len() <= 1 || x <= keys[0].0 {
        return keys[0].1;
    }
    if x >= keys[keys.len() - 1].0 {
        return keys[keys.len() - 1].1;
    }
    for pair in keys.windows(2) {
        let [(x0, y0), (x1, y1)] = [pair[0], pair[1]];
        if x >= x0 && x < x1 {
            let span = x1 - x0;
            return if span.abs() > f32::from_bits(0x3586_37bd) {
                (y1 - y0) * ((x - x0) / span) + y0
            } else {
                (y1 - y0) * 0.5 + y0
            };
        }
    }
    keys[0].1
}

pub fn voice_gain(gain_q15: i32, spatial_q15: i32) -> u8 {
    (gain_q15.wrapping_mul(spatial_q15) >> 23).clamp(0, 127) as u8
}

/// Explicit dependencies of the native4ee3e0 main CAR_ENGINE packet.
/// Spatial/tunnel/filter inputs must come from their verified producers or be
/// labelled host adapters. This struct does not invent those missing states.
#[derive(Clone, Copy, Debug)]
pub struct EngineBankContext {
    /// engineaudio layout+94, TVR66;4ee1c0 clamps this to0..99.
    pub bank_index: i32,
    /// CARSFX+2c, set to1 by dual resource initialization4e8a46 and copied
    /// once by4ee1c0. This is unrelated to the SKID player-kind adapter.
    pub component_mode: i32,
    /// Spatial packed source+0 high15 and source+8 high15, respectively.
    pub spatial_gain_q15: i32,
    pub filter_spatial_q15: i32,
    pub pan: i32,
    pub doppler_pitch_q12: i32,
    /// Tunnel controller+d0 and+cc, before packet scaling.
    pub tunnel_gate_q15: i32,
    pub tunnel_gain_q15: i32,
    /// Engine controller+12c and+134, not guessed from road speed.
    pub engine_filter: i32,
    pub engine_filter_cap_q15: i32,
    /// Hybrid+80; ordinary dual4bd650 explicitly clears this flag.
    pub hybrid_special: bool,
    /// Hybrid+74 after4b4dd0 multiplies it byEngine+ec. Ordinary is0.
    pub sputter_q15: i32,
}

///4ee1c0 initialization +4ee3e0 updates, parameters+4..+68 (26words).
/// The bank's compiled controller consumes this packet; these are not direct
/// output-device voice gains and must not be mixed as one guessed loop.
pub fn engine_bank_packet(output: EngineOutput, c: EngineBankContext) -> [i32; 26] {
    let mut p = [0; 26];
    p[0] = c.bank_index.clamp(0, 99);
    p[1] = (output.mapped_rpm as i32).clamp(0, 10000);
    p[3] = ((output.filtered_throttle_percent * f32::from_bits(0x4123_d70a)) as i32).clamp(0, 1024);
    let auxiliary =
        ((output.auxiliary_q15.wrapping_mul(c.spatial_gain_q15) >> 15).wrapping_mul(32767) >> 15)
            .wrapping_sub(32767)
            .clamp(-32767, 0);
    p[4] = auxiliary;
    p[5] = auxiliary;
    p[12] = c.component_mode.clamp(0, 2);
    p[13] = c.tunnel_gate_q15.wrapping_sub(32767).clamp(-32767, 0);
    p[14] = (c.tunnel_gain_q15.wrapping_mul(c.spatial_gain_q15) >> 15).clamp(0, 32767);
    p[15] = c.pan.clamp(0, 65536);
    let doppler_ratio = c.doppler_pitch_q12 as f32 * f32::from_bits(0x3980_0000);
    p[16] = (-16383_i32)
        .wrapping_sub((doppler_ratio * -16383.0) as i32)
        .clamp(-16383, 16383);
    p[17] = c.engine_filter.clamp(0, 1024);
    p[21] = c
        .filter_spatial_q15
        .min(c.engine_filter_cap_q15)
        .clamp(0, 25000);
    p[22] = if c.hybrid_special { 11000 } else { 0 };
    p[25] = (c.sputter_q15.wrapping_mul(c.spatial_gain_q15) >> 15).clamp(0, 32767);
    p
}

/// Native suspension ordinals, before SoundRacer's [0,1,3,2] cache permutation.
#[derive(Clone, Copy, Debug, Default)]
pub struct WheelInput {
    /// Suspension.v30 -> wheel+f0.
    pub slip_velocity_mps: f32,
    /// Suspension.v34 -> wheel+124.
    pub slip_threshold_mps: f32,
    /// Suspension.v38 -> wheel+130.
    pub lateral_velocity_mps: f32,
    /// Suspension.v4 -> wheel+110.
    pub grip_ratio: f32,
    /// Suspension.v18 -> wheel+d4.
    pub normal_load_n: f32,
    /// Suspension.v24 -> wheel+78 > 0. Host contact guard supplies this.
    pub contacting: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct SkidContext {
    pub velocity_mps: [f32; 3],
    /// Decoded packed original spatial-controller Q15 fields. A host-centered
    /// listener may supply 32767, but that is an explicit spatial adapter.
    pub spatial_gains_q15: [i32; 4],
    pub pan: i32,
    /// 4ea620 converts signed packed cents via4e4060 and multiplies by4096.
    /// Unity is4096. The host may use this stationary-listener value while
    /// the original dynamic spatial-controller producer remains unresolved.
    pub doppler_pitch_q12: i32,
    /// Original component constructor's screen/player-kind field (0..3).
    pub player_kind: i32,
    /// Original d377b339 values from the two selected surface attributes.
    pub surface_classes: [i32; 2],
    /// Original input cache+240 and +23c; semantics remain separate from slip.
    pub cache_240: f32,
    pub cache_23c: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct SkidParameters {
    /// AEMS params+4, exactly 22 words, as consumed by the original bank code.
    pub words: [i32; 22],
    pub scaled_longitudinal: [f32; 4],
    pub scaled_lateral: [f32; 4],
    pub scaled_load: [f32; 4],
    pub contact_groups: [bool; 2],
    pub grip_loss: [f32; 4],
}

/// Suspension.v5c/v60 (68d340/68d540), returned as(cache240,cache23c).
/// `owner_speed_gate` is the original IVehicle.v90 result. Its cache producer
/// is unresolved: a host signed-forward-speed substitute must be declared as
/// an adapter. Wheel ordinals0/1 are front,2/3 rear, before cache permutation.
pub fn skid_motion_ratios(
    wheels: [WheelInput; 4],
    front_steer_radians: [f32; 2],
    body_speed_mps: f32,
    owner_speed_gate: f32,
) -> (f32, f32) {
    if !(owner_speed_gate > 0.0 && body_speed_mps > 1.0) {
        return (0.0, 0.0);
    }
    let front = (wheels[0].lateral_velocity_mps + wheels[1].lateral_velocity_mps) * 0.5;
    let steer_turns = ((front_steer_radians[0] * f32::from_bits(0x3e22_f983))
        + (front_steer_radians[1] * f32::from_bits(0x3e22_f983)))
        * 0.5;
    let rear = (wheels[2].lateral_velocity_mps + wheels[3].lateral_velocity_mps) * 0.5;
    let front_ratio = if front * steer_turns < 0.0 {
        (front.abs() / body_speed_mps).min(1.0)
    } else {
        0.0
    };
    (front_ratio, (rear.abs() / body_speed_mps).min(1.0))
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WheelController;

impl WheelController {
    /// SoundRacer694160/4b15e0 adapter -> Wheel4c4b90 -> CARSFX4ed9b0.
    /// The physics state is read only; no steering-key sound trigger exists.
    pub fn step(&self, wheels: [WheelInput; 4], context: SkidContext) -> SkidParameters {
        let mut long = [0.0; 4];
        let mut lateral = [0.0; 4];
        let mut load = [0.0; 4];
        let mut contact = [false; 4];
        let mut loss = [0.0; 4];
        for (source, cache) in [0usize, 1, 3, 2].into_iter().enumerate() {
            let w = wheels[source];
            let threshold = w.slip_threshold_mps * f32::from_bits(0x3e4c_cccd);
            let velocity = if w.slip_velocity_mps > threshold {
                w.slip_velocity_mps - threshold
            } else if w.slip_velocity_mps < -threshold {
                w.slip_velocity_mps + threshold
            } else {
                0.0
            };
            long[cache] = (velocity * 200.0).clamp(-1023.0, 1023.0);
            lateral[cache] = (-w.lateral_velocity_mps * 81.0).clamp(-1023.0, 1023.0);
            // 885850 sets the original global load curve endpoints from
            // 8ee6b8/8ee6bc: 4000 and 10000. Output range is 0..1023.
            load[cache] =
                ((w.normal_load_n - 4000.0) / (10000.0 - 4000.0)).clamp(0.0, 1.0) * 1023.0;
            contact[cache] = w.contacting;
            loss[cache] = (1.0 - w.grip_ratio).abs();
        }
        let groups = [contact[0] || contact[3], contact[1] || contact[2]];
        // Original registration4dbdb0 initializes +4c=25000, +54=32767;
        // the remaining unwritten parameters stay zero.
        let mut p = [0; 22];
        p[4] = context.player_kind.clamp(0, 3);
        p[18] = 25000;
        p[20] = 32767;
        for (index, gain) in [0usize, 1, 2, 21]
            .into_iter()
            .zip(context.spatial_gains_q15)
        {
            p[index] = gain.clamp(0, 32767);
        }
        p[3] = context.pan.clamp(0, 65535);
        p[5] = context.doppler_pitch_q12.clamp(-16384, 16384);
        let v = context.velocity_mps;
        let speed = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        p[7] = ((speed * f32::from_bits(0x400f_2ad8)) as i32).clamp(0, 1000);
        p[9] = (context.cache_240 as i32).clamp(0, 1023);
        p[10] = (context.cache_23c as i32).clamp(0, 1023);
        p[11] = context.surface_classes[0]
            .max(context.surface_classes[1])
            .clamp(0, 5);
        if groups[0] || groups[1] {
            for (pair, target) in [(0usize, 12usize), (2, 15)] {
                p[target] = (((long[pair] + long[pair + 1]) * 0.5) as i32).clamp(-1023, 1023);
                p[target + 1] =
                    (((lateral[pair] + lateral[pair + 1]) * 0.5) as i32).clamp(-1023, 1023);
                p[target + 2] = (((load[pair] + load[pair + 1]) * 0.5) as i32).clamp(0, 1023);
            }
        }
        SkidParameters {
            words: p,
            scaled_longitudinal: long,
            scaled_lateral: lateral,
            scaled_load: load,
            contact_groups: groups,
            grip_loss: loss,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn envelope_clamps_and_uses_original_plateau() {
        let k = [
            (0.0, 0.0),
            (1000.0, 0.0),
            (2000.0, 1.0),
            (7000.0, 1.0),
            (8000.0, 0.0),
        ];
        assert_eq!(curve(&k, -1.0), 0.0);
        assert_eq!(curve(&k, 1500.0), 0.5);
        assert_eq!(curve(&k, 5000.0), 1.0);
        assert_eq!(curve(&k, 8500.0), 0.0);
        assert_eq!(voice_gain(32767, 32767), 127);
        assert_eq!(voice_gain(0, 32767), 0);
    }

    fn installed_tvr_profile() -> EngineProfile {
        // Asset SHA3d0362f2..., engineaudio node799fb9ea fixed layout.
        let mut w = [0; 41];
        for (o, b) in [
            (0x44, 0x4650),
            (0x48, 0x3ee66666),
            (0x4c, 0x1d92),
            (0x50, 0x3a83126f),
            (0x58, 0x3e800000),
            (0x5c, 0x4e20),
            (0x60, 0x81f),
            (0x64, 0x42be051f),
            (0x68, 0x3f800000),
            (0x70, 0x3f000000),
            (0x74, 0x639c),
            (0x78, 0x42c80000),
            (0x7c, 0x3eae147b),
            (0x80, 0x3f4ccccd),
            (0x84, 0x5fb4),
            (0x88, 0x3f4ccccd),
            (0x8c, 0x3d4ccccd),
            (0x90, 0x3f800000),
            (0x98, 0x44bb8000),
            (0x9c, 0x45f34000),
        ] {
            w[o / 4] = b;
        }
        EngineProfile::new(w, f32::from_bits(0x3da3d70a)).unwrap()
    }

    #[test]
    fn installed_player_bezier_uses_y_only_before_both_rpm_consumers() {
        let y = [
            0.0,
            f32::from_bits(0x3ed3_dcb0),
            f32::from_bits(0x3f30_8d3e),
            1.0,
        ];
        // Native73dab0 x87 expression at the exact midpoint reduces to these
        // Bernstein weights. X controls (.7554,.9209) never enter the function.
        let shaped = 3.0 / 8.0 * (y[1] + y[2]) + 1.0 / 8.0;
        assert!((shaped - 0.5387931).abs() < 0.0000001);
        assert_eq!(player_rpm_bezier(0.0, y), 0.0);
        assert_eq!(player_rpm_bezier(1.0, y), 1.0);
        let mut c =
            EngineController::new(installed_tvr_profile().with_player_rpm_curve(y).unwrap());
        let out = c.step(EngineInput {
            normalized_rpm: 0.5,
            throttle_percent: 0.0,
            engine_gain_q15: 32767,
            modulation_gain: 1.0,
            smooth: true,
        });
        assert!((out.control_rpm - 5849.138).abs() < 0.001);
        assert!((out.rpm_delta_average - 1462.2845).abs() < 0.001);
        assert!((out.mapped_rpm - 4885.776).abs() < 0.001);
    }

    #[test]
    fn original_filled_throttle_history_preserves_start_and_release_transients() {
        // 4b3cf0(+50)->653bb0(0) initializes sum=0 and count=capacity=3.
        // These are the native ring's outputs for a pulse followed by release.
        let mut c = EngineController::new(installed_tvr_profile());
        let expected = [
            100.0 / 3.0,
            200.0 / 3.0,
            100.0,
            200.0 / 3.0,
            100.0 / 3.0,
            0.0,
        ];
        for (throttle, expected) in [100.0, 100.0, 100.0, 0.0, 0.0, 0.0]
            .into_iter()
            .zip(expected)
        {
            let out = c.step(EngineInput {
                normalized_rpm: 0.5,
                throttle_percent: throttle,
                engine_gain_q15: 32767,
                modulation_gain: 1.0,
                smooth: true,
            });
            assert!((out.filtered_throttle_percent - expected).abs() < 0.00001);
        }
    }

    #[test]
    fn installed_rpm_mapping_is_audio_domain_and_throttle_does_not_change_it() {
        let p = installed_tvr_profile();
        assert_eq!(p.mapped_rpm(0.0), 1500.0);
        assert_eq!(p.mapped_rpm(10000.0), 7784.0);
        let mut c = EngineController::new(p);
        let mut input = EngineInput {
            normalized_rpm: 0.5,
            throttle_percent: 100.0,
            engine_gain_q15: 32767,
            modulation_gain: 1.0,
            smooth: true,
        };
        let mut out = EngineOutput::default();
        for _ in 0..20 {
            out = c.step(input);
        }
        assert_eq!(out.mapped_rpm, 4642.0);
        assert!((out.acceleration_q15 - 10353).abs() <= 1);
        assert_eq!(out.deceleration_q15, 0);
        assert!((out.auxiliary_q15 - 23275).abs() <= 1);
        input.throttle_percent = 0.0;
        for _ in 0..20 {
            out = c.step(input);
        }
        assert_eq!(out.mapped_rpm, 4642.0);
        assert!((out.acceleration_q15 - 2040).abs() <= 1);
        assert!(out.deceleration_q15 > 9700 && out.deceleration_q15 < 9800);
        assert!((out.auxiliary_q15 - 2320).abs() <= 1);
    }

    #[test]
    fn hybrid_zero_history_has_four_entries_at_first_update() {
        let mut c = EngineController::new(installed_tvr_profile());
        let out = c.step(EngineInput {
            normalized_rpm: 0.0,
            throttle_percent: 0.0,
            engine_gain_q15: 32767,
            modulation_gain: 1.0,
            smooth: true,
        });
        assert_eq!(out.rpm_delta_average, 250.0);
    }

    #[test]
    fn source_normalization_uses_idle_and_limiter_not_road_speed() {
        assert_eq!(normalized_engine_rpm(600.0, 1000.0, 8000.0), 0.0);
        assert_eq!(normalized_engine_rpm(4500.0, 1000.0, 8000.0), 0.5);
        assert_eq!(normalized_engine_rpm(8500.0, 1000.0, 8000.0), 1.0);
    }

    #[test]
    fn engine_bank_packet_preserves_original_attenuation_and_field_domains() {
        let c = EngineBankContext {
            bank_index: 66,
            component_mode: 1,
            spatial_gain_q15: 32767,
            filter_spatial_q15: 32767,
            pan: 0,
            doppler_pitch_q12: 4096,
            tunnel_gate_q15: 32767,
            tunnel_gain_q15: 32767,
            engine_filter: 1200,
            engine_filter_cap_q15: 32767,
            hybrid_special: false,
            sputter_q15: 0,
        };
        let mut output = EngineOutput {
            mapped_rpm: 12345.0,
            filtered_throttle_percent: 50.0,
            auxiliary_q15: 32767,
            ..EngineOutput::default()
        };
        let p = engine_bank_packet(output, c);
        assert_eq!(&p[..6], &[66, 10000, 0, 512, -2, -2]);
        assert_eq!(p[13], 0);
        assert_eq!(p[14], 32766);
        assert_eq!(p[16], 0); // Original neutral Doppler is relative attenuation0.
        assert_eq!(p[17], 1024);
        assert_eq!(p[21], 25000);
        assert_eq!(p[25], 0); // The sputter sweetener is distinct from mainbank.
        output.auxiliary_q15 = 0;
        assert_eq!(engine_bank_packet(output, c)[4], -32767);
    }

    fn skid_context() -> SkidContext {
        SkidContext {
            velocity_mps: [10.0, 0.0, 0.0],
            spatial_gains_q15: [32767; 4],
            pan: 0,
            doppler_pitch_q12: 4096,
            player_kind: 0,
            surface_classes: [0, 0],
            cache_240: 0.0,
            cache_23c: 0.0,
        }
    }

    #[test]
    fn wheel_bridge_preserves_permutation_and_pair_averages() {
        let mut wheels = [WheelInput {
            slip_threshold_mps: 1.0,
            grip_ratio: 1.0,
            normal_load_n: 7000.0,
            contacting: true,
            ..WheelInput::default()
        }; 4];
        wheels[0].slip_velocity_mps = 1.0;
        wheels[1].slip_velocity_mps = -1.0;
        wheels[2].slip_velocity_mps = 2.0;
        wheels[3].slip_velocity_mps = 3.0;
        wheels[0].lateral_velocity_mps = 2.0;
        wheels[1].lateral_velocity_mps = -2.0;
        wheels[2].lateral_velocity_mps = 4.0;
        wheels[3].lateral_velocity_mps = 6.0;
        let p = WheelController.step(wheels, skid_context());
        assert_eq!(p.scaled_longitudinal, [160.0, -160.0, 560.0, 360.0]);
        assert_eq!(&p.words[12..18], &[0, 0, 511, 460, -405, 511]);
        assert_eq!(p.words[7], 22); // Original internal mph domain, despite km/h HUD.
        assert_eq!(p.words[5], 4096); // Packed cents0 is unity, not silent pitch0.
        assert_eq!(p.words[18], 25000);
        assert_eq!(p.words[20], 32767);
    }

    #[test]
    fn airborne_packet_clears_audible_slip_inputs_and_deadzone_comes_from_tire() {
        let mut wheels = [WheelInput {
            slip_velocity_mps: 4.0,
            slip_threshold_mps: 1.0,
            lateral_velocity_mps: 5.0,
            normal_load_n: 10000.0,
            contacting: false,
            ..WheelInput::default()
        }; 4];
        let p = WheelController.step(wheels, skid_context());
        assert_eq!(&p.words[12..18], &[0; 6]);
        wheels[2].contacting = true;
        wheels[2].slip_velocity_mps = 0.1;
        let p = WheelController.step(wheels, skid_context());
        assert_eq!(p.contact_groups, [true, false]);
        assert_eq!(p.scaled_longitudinal[3], 0.0);
        assert!(p.words[12] > 0);
    }

    #[test]
    fn native_motion_ratios_preserve_steering_sign_and_owner_gate() {
        let wheels = [WheelInput {
            lateral_velocity_mps: -4.0,
            ..WheelInput::default()
        }; 4];
        assert_eq!(skid_motion_ratios(wheels, [0.2; 2], 10.0, 1.0), (0.4, 0.4));
        assert_eq!(skid_motion_ratios(wheels, [-0.2; 2], 10.0, 1.0), (0.0, 0.4));
        assert_eq!(skid_motion_ratios(wheels, [0.2; 2], 10.0, -1.0), (0.0, 0.0));
        assert_eq!(skid_motion_ratios(wheels, [0.2; 2], 1.0, 1.0), (0.0, 0.0));
        assert_eq!(skid_motion_ratios(wheels, [0.2; 2], 2.0, 1.0), (1.0, 1.0));
    }
}
