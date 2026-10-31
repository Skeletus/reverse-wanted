//! Source-backed ordinary local BMW audio shift state machine.
//! No physical drivetrain state is modified. Source SHA80774c2e...53c;
//! 4c5510,4bbc10,4bbf10,4c4db0,4bbb60,4bbae0,4bc150,4bc0c0,
//! 4b0320,4b4110. See vehicle-audio-mp3-native evidence.
//! Scripted/NIS/rev-controller states and the unrelated +32 side-event gate
//! are outside this API. The original local profile's one pre-curve is required.

pub type Bezier = [[f32; 4]; 4];

#[derive(Clone, Debug)]
pub struct ShiftProfile {
    pub layout_words: [u32; 22],
    pub upshift_curves: Vec<Bezier>,
    pub upshift_pairs: Vec<[i16; 2]>,
    pub final_upshift_curve: Bezier,
    pub final_upshift_pair: [i16; 2],
    pub downshift_dip_rpm: u32,
}

impl ShiftProfile {
    fn f(&self, offset: usize) -> f32 {
        f32::from_bits(self.layout_words[offset / 4])
    }
    fn u(&self, offset: usize) -> u32 {
        self.layout_words[offset / 4]
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ShiftInput {
    pub dt: f32,
    pub time_seconds: f32,
    /// Physics audio component+8c/+90: native logical0=reverse,1=neutral,2=first.
    pub gear: i32,
    pub previous_gear: i32,
    /// Physics audio+2c: player-Bezier output*9000+1000, NOT physical RPM.
    pub control_rpm: f32,
    /// Physics audio.v34/+40.
    pub throttle_percent: f32,
    /// Original Engine+118/+11c BEFORE 4c5510, not crank RPM.
    pub engine_rpm: f32,
    pub previous_engine_rpm: f32,
    /// Original Engine.v4c/+124, used when beginning downshift throttle ramps.
    pub engine_throttle_percent: f32,
    /// Original EAXCar+c0 copied to Shifting+24. Producer remains caller-owned.
    pub component_level: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeltaPolicy {
    PushRaw,
    PushEngine,
    PushEngineAbs,
    FillRawAbs,
    FillEngine,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ShiftOutput {
    pub state: u32,
    pub transition: u32,
    pub active: bool,
    pub rpm: f32,
    pub throttle_percent: f32,
    pub feedback_rpm: f32,
    pub gain_envelope: f32,
    pub oscillator_amplitudes: [i32; 3], // gain, throttle, RPM
    pub oscillator_periods_ms: [u32; 3],
    pub rpm_oscillator: f32,
    pub throttle_oscillator: f32,
    pub gain_oscillator: f32,
    pub engine_gain_q15: i32,
    /// Native up/down entry swaps Engine+118/+11c before its normal update.
    pub capture_swap: bool,
    pub scheduled_shift_event: bool,
    pub upshift_started: bool,
    pub final_upshift_started: bool,
}

impl ShiftOutput {
    pub fn delta_policy(self) -> DeltaPolicy {
        if self.state == 0 {
            DeltaPolicy::PushRaw
        } else if self.state == 5 {
            DeltaPolicy::FillEngine
        } else if self.transition == 2 {
            DeltaPolicy::FillRawAbs
        } else if self.state == 2 || self.state == 3 {
            DeltaPolicy::PushEngineAbs
        } else {
            DeltaPolicy::PushEngine
        }
    }
    pub fn smooth_gains(self) -> bool {
        self.state != 2
    }
}

#[derive(Clone, Copy, Debug)]
struct Envelope {
    elapsed: f32,
    duration: f32,
    start: f32,
    target: f32,
    mode: u32,
    value: f32,
    done: bool,
}
impl Envelope {
    fn new(start: f32, target: f32, ms: i32, mode: u32) -> Self {
        let duration = ms as f32 * f32::from_bits(0x3a83_126f);
        Self {
            elapsed: 0.,
            duration: if duration <= 0. { 0.01 } else { duration },
            start,
            target,
            mode,
            value: start,
            done: false,
        }
    }
    fn step(&mut self, dt: f32, lut: &[i32; 513]) {
        if self.done {
            return;
        }
        self.elapsed += dt;
        if self.elapsed > self.duration {
            self.value = self.target;
            self.done = true;
            return;
        }
        let t = self.elapsed / self.duration;
        let factor = match self.mode {
            1 => t * t,
            2 => 1. - (t - 1.) * (t - 1.),
            5 => curve3(lut, (t * 32767.) as i32) as f32 * f32::from_bits(0x3800_0100),
            _ => t,
        };
        self.value = (self.target - self.start) * factor + self.start;
    }
}

/// Original4e42a0 case3 with param3=0, using actual executable table8f1550.
fn curve3(lut: &[i32; 513], input: i32) -> i32 {
    let x = 32767 - input.clamp(0, 32767);
    let index = (x >> 6) as usize;
    let low = lut[index];
    let value = if low == 0 {
        0
    } else {
        low + ((lut[index + 1] - low).wrapping_mul(((x & 0x1e) << 9) | 0x3ff) >> 15)
    };
    value.wrapping_mul(value) >> 15
}

/// 5ce2b0 matrix8a3180, sampled by4b3860 at i/6; full XY is retained.
fn sampled(curve: &Bezier, pair: [i16; 2]) -> [(f32, f32); 7] {
    std::array::from_fn(|i| {
        let t = i as f32 / 6.;
        let u = 1. - t;
        let evaluate = |axis: usize| {
            u * u * u * curve[0][axis]
                + 3. * u * u * t * curve[1][axis]
                + 3. * u * t * t * curve[2][axis]
                + t * t * t * curve[3][axis]
        };
        (evaluate(0) * pair[1] as f32, evaluate(1) * pair[0] as f32)
    })
}
fn sampled_value(points: &[(f32, f32); 7], x: f32) -> f32 {
    if x <= points[0].0 {
        return points[0].1;
    }
    if x >= points[6].0 {
        return points[6].1;
    }
    for pair in points.windows(2) {
        if pair[0].0 <= x && x < pair[1].0 {
            let width = pair[1].0 - pair[0].0;
            //653790 uses midpoint for nearly coincident X keys.
            let t = if width.abs() <= f32::from_bits(0x3586_37bd) {
                0.5
            } else {
                (x - pair[0].0) / width
            };
            return (pair[1].1 - pair[0].1) * t + pair[0].1;
        }
    }
    points[0].1
}

#[derive(Clone, Debug)]
pub struct ShiftController {
    profile: ShiftProfile,
    lut: [i32; 513],
    state: u32,
    rpm: Envelope,
    load: Envelope,
    gain: Envelope,
    feedback: Envelope,
    osc_rpm: Envelope,
    osc_gain: Envelope,
    osc_active: bool,
    points: [(f32, f32); 7],
    elapsed_ms: f32,
    base_rpm: u16,
    scheduled: bool,
    scheduled_at: f32,
    phases: [u16; 3],
    last_oscillators: [f32; 3],
}
impl ShiftController {
    pub fn new(profile: ShiftProfile, lut: [i32; 513]) -> Result<Self, &'static str> {
        if profile.upshift_curves.len() != 1 || profile.upshift_pairs.len() != 1 {
            return Err("Only the verified single-precurve BMW profile is supported");
        }
        for (c, p) in [
            (&profile.upshift_curves[0], profile.upshift_pairs[0]),
            (&profile.final_upshift_curve, profile.final_upshift_pair),
        ] {
            if !c.iter().flatten().all(|v| v.is_finite()) || p[1] <= 0 {
                return Err("Invalid original shift curve");
            }
            if !sampled(c, p).windows(2).all(|p| p[0].0 < p[1].0) {
                return Err("Unsupported nonmonotonic shift sample X");
            }
        }
        for o in [0x10, 0x14, 0x2c, 0x34] {
            if !profile.f(o).is_finite() {
                return Err("Invalid shift layout float");
            }
        }
        let empty = Envelope::new(0., 0., 0, 0);
        Ok(Self {
            profile,
            lut,
            state: 0,
            rpm: empty,
            load: empty,
            gain: empty,
            feedback: empty,
            osc_rpm: empty,
            osc_gain: empty,
            osc_active: false,
            points: [(0., 0.); 7],
            elapsed_ms: 0.,
            base_rpm: 0,
            scheduled: false,
            scheduled_at: 0.,
            phases: [0x4097; 3],
            last_oscillators: [0.; 3],
        })
    }
    pub fn reset(&mut self) {
        self.state = 0;
        self.osc_active = false;
        self.scheduled = false;
        self.phases = [0x4097; 3];
        self.last_oscillators = [0.; 3];
    }
    fn finish(&mut self) {
        self.state = 0;
        self.osc_active = false;
    }
    fn oscillators_start(&mut self, gear: i32) {
        if gear >= 7 {
            return;
        }
        let factor = match gear {
            3 => 0.85,
            4 => 0.7,
            5 => 0.55,
            6 => 0.4,
            _ => 1.,
        };
        self.osc_active = true;
        self.osc_rpm = Envelope::new(
            self.profile.u(0x18) as f32 * factor,
            0.,
            self.profile.u(0x28) as i32,
            0,
        );
        self.osc_gain = Envelope::new(
            self.profile.u(0x1c) as f32,
            0.,
            self.profile.u(0x54) as i32,
            0,
        );
    }
    fn osc_step(&mut self, dt: f32) {
        if self.osc_active {
            self.osc_rpm.step(dt, &self.lut);
            self.osc_gain.step(dt, &self.lut);
            if self.osc_rpm.done {
                self.finish()
            }
        }
    }
    /// One original audio-controller update, in dependency order. This API
    /// intentionally has no physical clutch input or RPM write-back.
    pub fn step(&mut self, i: ShiftInput) -> Result<ShiftOutput, &'static str> {
        if ![
            i.dt,
            i.time_seconds,
            i.control_rpm,
            i.throttle_percent,
            i.engine_rpm,
            i.previous_engine_rpm,
            i.engine_throttle_percent,
        ]
        .iter()
        .all(|f| f.is_finite())
            || i.dt < 0.
        {
            return Err("Invalid audio input");
        }
        let mut out = ShiftOutput::default();
        if i.gear > i.previous_gear {
            self.finish();
            if i.control_rpm >= 3000. {
                self.state = 1;
                out.transition = 1;
                out.capture_swap = true;
                out.upshift_started = true;
                self.points = sampled(
                    &self.profile.upshift_curves[0],
                    self.profile.upshift_pairs[0],
                );
                self.elapsed_ms = 0.;
                self.base_rpm = (i.previous_engine_rpm as i32) as u16;
                self.rpm = Envelope::new(i.previous_engine_rpm, i.previous_engine_rpm, 10, 0);
                self.load = Envelope::new(i.throttle_percent, 0., 100, 0);
                self.gain = Envelope::new(0., 0., 1, 0);
                let total = self.profile.upshift_pairs[0][1] as i32
                    + self.profile.final_upshift_pair[1] as i32;
                self.feedback =
                    Envelope::new(i.previous_engine_rpm, i.previous_engine_rpm - 50., total, 5);
                self.scheduled = true;
                self.scheduled_at = i.time_seconds + self.profile.f(0x34);
            }
        } else if i.gear < i.previous_gear && i.gear != 1 {
            self.finish();
            self.state = 4;
            out.transition = 4;
            out.capture_swap = true;
            self.load = Envelope::new(i.throttle_percent, 0., 50, 0);
            self.rpm = Envelope::new(
                i.previous_engine_rpm,
                (i.previous_engine_rpm - self.profile.u(0x44) as f32).clamp(1000., 10000.),
                self.profile.u(0x3c) as i32,
                0,
            );
            self.gain = Envelope::new(0., 0., 1, 0);
            self.scheduled_at = i.time_seconds + self.profile.f(0x10);
            if i.control_rpm > 3000. {
                self.scheduled = true
            }
        }
        if self.scheduled_at < i.time_seconds && self.scheduled {
            out.scheduled_shift_event = true;
            self.scheduled = false
        }
        if self.state != 0 {
            if !self.feedback.done {
                self.feedback.target = i.control_rpm;
                self.feedback.step(i.dt, &self.lut);
                if self.feedback.done {
                    self.feedback.value = i.control_rpm
                }
            }
            if matches!(self.state, 3 | 7) {
                self.rpm.target = i.control_rpm
            }
            self.rpm.step(i.dt, &self.lut);
            if matches!(self.state, 3 | 7) && self.rpm.done {
                self.rpm.value = i.control_rpm
            }
            if matches!(self.state, 2 | 3 | 7) {
                self.load.target = i.throttle_percent
            }
            self.load.step(i.dt, &self.lut);
            if matches!(self.state, 2 | 3 | 7) && self.load.done {
                self.load.value = i.throttle_percent
            }
            self.gain.step(i.dt, &self.lut);
            self.osc_step(i.dt);
            self.elapsed_ms += i.dt * 1000.;
            match self.state {
                1 | 2 => {
                    if self.state == 1 && self.elapsed_ms > self.points[6].0 {
                        self.state = 2;
                        out.transition = 2;
                        out.final_upshift_started = true;
                        self.points = sampled(
                            &self.profile.final_upshift_curve,
                            self.profile.final_upshift_pair,
                        );
                        self.elapsed_ms = 0.;
                        self.base_rpm = (i.control_rpm as i32) as u16;
                        let v = (sampled_value(&self.points, 0.) + self.base_rpm as f32)
                            .clamp(1000., 10000.);
                        self.rpm = Envelope::new(v, v, 0, 0);
                        self.load = Envelope::new(i.throttle_percent, i.throttle_percent, 0, 0);
                        self.gain =
                            Envelope::new(self.profile.f(0x14), 0., self.profile.u(0x24) as i32, 0);
                        self.oscillators_start(i.gear);
                        self.osc_step(i.dt);
                    } else if self.state == 2 && self.elapsed_ms > self.points[6].0 {
                        self.state = 3;
                        out.transition = 3;
                    } else {
                        if self.state == 2 {
                            self.base_rpm = (i.control_rpm as i32) as u16
                        }
                        let v = (sampled_value(&self.points, self.elapsed_ms)
                            + self.base_rpm as f32)
                            .clamp(1000., 10000.);
                        self.rpm = Envelope::new(v, v, 0, 0);
                    }
                }
                3 if (self.osc_rpm.done && self.osc_gain.done) || !self.osc_active => self.finish(),
                4 if self.rpm.done => {
                    self.state = 5;
                    out.transition = 5;
                    let ms = if i.gear < 3 {
                        (self.profile.u(0x20) as f32 * 0.7) as i32
                    } else {
                        self.profile.u(0x20) as i32
                    };
                    let gate = if i.engine_rpm < 1500. { 0. } else { 1. };
                    self.rpm = Envelope::new(
                        i.engine_rpm,
                        (i.control_rpm + self.profile.u(0x4c) as f32 * gate).clamp(1000., 10000.),
                        ms,
                        5,
                    );
                    self.load = Envelope::new(i.engine_throttle_percent, 100. * gate, 215, 0);
                }
                5 if self.rpm.done => {
                    self.state = 6;
                    out.transition = 6;
                    let ms = if i.gear < 3 && i.component_level < 2 {
                        (self.profile.u(0x30) as f32 * 0.7) as i32
                    } else {
                        self.profile.u(0x30) as i32
                    };
                    let gate = if i.engine_rpm < 1500. { 0. } else { 1. };
                    self.rpm = Envelope::new(
                        i.engine_rpm,
                        i.engine_rpm - self.profile.downshift_dip_rpm as f32 * gate,
                        ms,
                        0,
                    );
                    self.load = Envelope::new(100. * gate, 0., 215, 0);
                }
                6 if self.rpm.done => {
                    self.state = 7;
                    out.transition = 7;
                    let ms = ((i.engine_rpm - i.control_rpm).abs() * self.profile.f(0x2c))
                        .clamp(0., 800.) as i32;
                    self.rpm = Envelope::new(i.engine_rpm, i.control_rpm, ms, 5);
                    self.load = Envelope::new(0., i.throttle_percent, 60, 0);
                }
                7 if self.rpm.done => self.finish(),
                _ => {}
            }
        }
        out.state = self.state;
        out.active = self.state != 0;
        out.rpm = self.rpm.value;
        out.throttle_percent = self.load.value;
        out.feedback_rpm = self.feedback.value;
        out.gain_envelope = self.gain.value;
        if self.osc_active {
            out.oscillator_amplitudes = [self.osc_gain.value as i32, 0, self.osc_rpm.value as i32];
            out.oscillator_periods_ms = [self.profile.u(0x40), 0, self.profile.u(0x50)];
        }
        if out.active {
            let values = std::array::from_fn::<_, 3, _>(|n| {
                //4b4110 skips zero-amplitude channels, retaining their previous
                //Engine output until state0 clears them; it does not write0.
                if out.oscillator_amplitudes[n] == 0 {
                    return self.last_oscillators[n];
                }
                let period = out.oscillator_periods_ms[n].clamp(1, 10000) as f32;
                let step = (i.dt / (period * f32::from_bits(0x3a83_126f)) * -65535.) as i32;
                self.phases[n] = self.phases[n].wrapping_sub(step as u16) % 65535;
                self.last_oscillators[n] =
                    native_sine(self.phases[n]) * out.oscillator_amplitudes[n] as f32;
                self.last_oscillators[n]
            });
            out.gain_oscillator = values[0];
            out.throttle_oscillator = values[1];
            out.rpm_oscillator = values[2];
        } else {
            self.phases = [0x4097; 3];
            self.last_oscillators = [0.; 3]
        }
        out.engine_gain_q15 = if out.active {
            32767 - (out.gain_envelope * -32767.) as i32 + out.gain_oscillator as i32
        } else {
            32767
        };
        Ok(out)
    }
}

// Existing source-backed45db30 port, copied from native_chase.rs to keep this
// audio module independently testable without modifying the camera module.
fn native_sine(angle: u16) -> f32 {
    let mut x = angle as f32 * f32::from_bits(0x38c9_0fdb);
    let mut sign = 1.;
    if x >= f32::from_bits(0x4096_cbe4) {
        x -= f32::from_bits(0x40c9_0fdb)
    } else if x >= f32::from_bits(0x3fc9_0fdb) {
        x -= f32::from_bits(0x4049_0fdb);
        sign = -1.
    }
    let x2 = x * x;
    let x5 = x2 * x * x2;
    let x7 = x5 * x2;
    (x7 * x2 * f32::from_bits(0x3638_ef1d)
        + ((x5 * f32::from_bits(0x3c08_8889) + (x - x2 * x * f32::from_bits(0x3e2a_aaab)))
            - x7 * f32::from_bits(0x3950_0d01)))
        * sign
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_envelope_completion_is_strict_and_zero_duration_is_ten_ms() {
        let mut e = Envelope::new(1000., 2000., 0, 0);
        e.step(0.01, &[0; 513]);
        assert!(!e.done);
        assert_eq!(e.value, 2000.);
        e.step(0.0001, &[0; 513]);
        assert!(e.done);
        assert_eq!(e.value, 2000.);
    }
    #[test]
    fn native_lookup_interpolates_before_squaring_with_q15_arithmetic() {
        let mut lut = [0; 513];
        lut[511] = 12000;
        lut[512] = 16000;
        // Reverse0 ->32767: index511,fraction16383. Nativeintegergolden.
        let x = 12000 + ((4000 * 16383) >> 15);
        assert_eq!(curve3(&lut, 0), (x * x) >> 15);
        lut[511] = 0;
        assert_eq!(curve3(&lut, 0), 0);
    }
    #[test]
    fn original_sampled_upcurve_has_220ms_500rpm_drop() {
        let c = [
            [0., 0., 0., 0.],
            [
                f32::from_bits(0x3ef8_55d7),
                f32::from_bits(0xbe9e_e583),
                0.,
                0.,
            ],
            [
                f32::from_bits(0x3eb4_e2df),
                f32::from_bits(0xbf69_ee58),
                0.,
                0.,
            ],
            [1., -1., 0., 0.],
        ];
        let p = sampled(&c, [500, 220]);
        assert_eq!(p[0], (0., 0.));
        assert_eq!(p[6], (220., -500.));
        // t=.5 Bernsteinweights1/8,3/8,3/8,1/8; use XY, notY-onlyRPMcurve.
        assert!((p[3].0 - 96.663).abs() < 0.01);
        assert!((p[3].1 + 292.026).abs() < 0.02);
        assert_eq!(sampled_value(&p, 220.), -500.);
    }
    #[test]
    fn hybrid_delta_source_is_not_equivalent_to_overriding_normalized_rpm() {
        let mut o = ShiftOutput {
            state: 1,
            ..Default::default()
        };
        assert_eq!(o.delta_policy(), DeltaPolicy::PushEngine);
        o.state = 2;
        o.transition = 2;
        assert_eq!(o.delta_policy(), DeltaPolicy::FillRawAbs);
        assert!(!o.smooth_gains());
        o.transition = 0;
        assert_eq!(o.delta_policy(), DeltaPolicy::PushEngineAbs);
        o.state = 5;
        assert_eq!(o.delta_policy(), DeltaPolicy::FillEngine);
        o.state = 0;
        assert_eq!(o.delta_policy(), DeltaPolicy::PushRaw);
    }
}
