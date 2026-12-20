//! All weather voices read the installed PC recordings. Rockport supplies the
//! equal-power fades, shelter filter and contact envelopes. See WEATHER-EVIDENCE.md.
use crate::{
    audio_assets::{self, BankSample},
    audio_voice::BankVoice,
};
use crossbeam_queue::ArrayQueue;
use nfsmw_render::weather::WeatherSample;
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    path::Path,
    sync::Arc,
};

pub(crate) type Mailbox = Arc<ArrayQueue<WeatherSample>>;
const SLOTS: usize = 4;
const RAIN: &str = "SOUND/IG_GLOBAL/FX_Rain_MB.abk";
const WIND: &str = "SOUND/IG_GLOBAL/WIND_00_MB.abk";

// Prepare the short seam once, outside the device callback. Both reads stay
// within the BNKl region. After the overlap the incoming head has already
// played, so BankVoice must wrap to the next sample, including fractional phase.
fn prepare_loop(sample: &mut BankSample) -> Result<(), String> {
    let (start, end) = sample.loop_region.ok_or("missing weather loop")?;
    let length = end.saturating_sub(start);
    let overlap = (sample.sample_rate as usize * 12 / 1000).min(length / 4);
    if overlap < 2 || end > sample.pcm.len() {
        return Err("invalid weather loop".into());
    }
    for i in 0..overlap {
        let t = i as f32 / (overlap - 1) as f32;
        let (incoming, outgoing) = (t * FRAC_PI_2).sin_cos();
        let tail = end - overlap + i;
        sample.pcm[tail] = sample.pcm[tail] * outgoing + sample.pcm[start + i] * incoming;
    }
    sample.loop_region = Some((start + overlap, end));
    Ok(())
}

struct Bed {
    channels: [BankVoice; 2],
    pitch: [f32; 2],
    gain: f32,
}

impl Bed {
    fn new(mut sample: BankSample, pitch: [u16; 2]) -> Result<Self, String> {
        prepare_loop(&mut sample)?;
        let power = sample.pcm.iter().map(|v| v * v).sum::<f32>() / sample.pcm.len() as f32;
        Ok(Self::voices(
            Arc::new(sample),
            pitch,
            0.034 / power.sqrt().max(0.03),
        ))
    }

    fn voices(sample: Arc<BankSample>, pitch: [u16; 2], gain: f32) -> Self {
        Self {
            channels: std::array::from_fn(|_| {
                let mut voice = BankVoice::new(sample.clone());
                voice.start();
                voice
            }),
            pitch: pitch.map(|v| f32::from(v) / 4096.),
            gain,
        }
    }

    fn next(&mut self, side: usize, rate: u32) -> f32 {
        self.channels[side].next(rate, self.pitch[side]) * self.gain
    }
}

struct Recordings {
    rain: [Bed; 2],
    wind: Option<[Bed; 2]>,
    wash: Bed,
}

impl Recordings {
    fn new(rain: [Bed; 2], wind: Option<[Bed; 2]>) -> Self {
        // Independent transports share the bright recording. Wheel contacts
        // can still produce spray while the ambient rain transport is silent.
        let wash = Bed::voices(rain[0].channels[0].sample.clone(), [4096; 2], rain[0].gain);
        Self { rain, wind, wash }
    }
}

fn weather_beds(
    data: &[u8],
    name: &[u8],
    event: u32,
    pairs: [[usize; 2]; 2],
) -> Result<[Bed; 2], String> {
    let mut samples = audio_assets::decode_abk(data)?;
    let mut pair = |players: [usize; 2]| {
        let [Some(left), Some(right)] =
            players.map(|p| audio_assets::abk_player(data, name, event, p))
        else {
            return Err("missing weather players".into());
        };
        let (Some(l), Some(r)) = (left.pitch_q12, right.pitch_q12) else {
            return Err("missing weather pitch".into());
        };
        if left.index != right.index || l == 0 || r == 0 {
            return Err("invalid stereo weather pair".into());
        }
        let i = samples
            .iter()
            .position(|s| s.index == left.index)
            .ok_or("missing weather recording")?;
        Bed::new(samples.swap_remove(i), [l, r])
    };
    Ok([pair(pairs[0])?, pair(pairs[1])?])
}

fn rain_beds(root: &Path) -> Result<[Bed; 2], String> {
    let data = audio_assets::read_abk(&root.join(RAIN))?;
    weather_beds(&data, b"FX_Weather\0", 0x5390_3ee6, [[2, 3], [0, 1]])
}

fn wind_beds(root: &Path) -> Result<[Bed; 2], String> {
    let data = audio_assets::read_abk(&root.join(WIND))?;
    // Only the weather module drives precipitation wind. Players 2 and 3
    // pan in the opposite order from the first pair.
    weather_beds(&data, b"FX_WIND_Weather\0", 0x31ed_1981, [[3, 2], [0, 1]])
}

#[derive(Default)]
struct Channel {
    rumble: f32,
    sheltered: f32,
}

#[derive(Default)]
struct Levels {
    rain: f32,
    outside: f32,
    wind: f32,
    tires: f32,
    passing: [f32; 2],
}

pub(crate) struct Weather {
    pub mailbox: Mailbox,
    recordings: Option<Recordings>,
    rate: u32,
    dt: f32,
    shelter_filter: f32,
    body_filter: f32,
    cover_step: f32,
    tire_step: f32,
    channels: [Channel; 2],
    current: Levels,
    target: Levels,
    in_puddle: bool,
    splash: f32,
    surge: f32,
    gate: f32,
    paused: bool,
}

impl Weather {
    pub fn load(root: &Path, rate: u32) -> Self {
        let recordings = rain_beds(root)
            .map(|rain| {
                let wind = wind_beds(root)
                    .map_err(|error| eprintln!("Weather wind disabled ({WIND}): {error}"))
                    .ok();
                Recordings::new(rain, wind)
            })
            .map_err(|error| eprintln!("Weather audio disabled ({RAIN}): {error}"))
            .ok();
        Self::new(rate, recordings)
    }
    fn new(rate: u32, recordings: Option<Recordings>) -> Self {
        let dt = 1. / rate as f32;
        Self {
            mailbox: Arc::new(ArrayQueue::new(SLOTS)),
            recordings,
            rate,
            dt,
            shelter_filter: 1. - (-TAU * 550. * dt).exp(),
            body_filter: 1. - (-TAU * 320. * dt).exp(),
            cover_step: 1. - (-dt / 0.075).exp(),
            tire_step: 1. - (-dt / 0.018).exp(),
            channels: Default::default(),
            current: Levels::default(),
            target: Levels::default(),
            in_puddle: false,
            splash: 0.,
            surge: 0.,
            gate: 0.,
            paused: false,
        }
    }
    pub fn begin(&mut self, paused: bool, resetting: bool, grounded: f32) {
        self.paused = paused || resetting;
        // Never let a fast producer monopolize the callback. Keep edge events
        // even when a small puddle was crossed between two device buffers.
        for _ in 0..SLOTS {
            let Some(sample) = self.mailbox.pop() else {
                break;
            };
            let unit = |v: f32| if v.is_finite() { v.clamp(0., 1.) } else { 0. };
            // CARSFX_Rain 0x4dd070 gates fresh rain at 0.01. Residual tire
            // water and a splash can still be audible after the shower ends.
            let rain = unit(sample.intensity);
            let rain = if rain > 0.01 { rain } else { 0. };
            let speed = unit(sample.speed_mps.abs() / 52.);
            let depth = unit(sample.puddle);
            self.target = Levels {
                rain,
                outside: unit(sample.exposure) * 0.85 + unit(sample.vehicle_exposure) * 0.15,
                wind: unit(sample.wind_mps / 20.),
                tires: (unit(sample.wetness) + depth * 0.55) * speed.sqrt() * grounded,
                passing: sample.passing_tires.map(unit),
            };
            if depth < 0.07 || grounded == 0. {
                self.in_puddle = false;
            } else if !self.in_puddle && depth > 0.2 {
                self.in_puddle = true;
                if !self.paused && speed > 0.04 {
                    self.surge = self.surge.max((speed * depth * grounded).sqrt());
                }
            }
        }
        if self.paused {
            self.surge = 0.;
            if resetting {
                self.in_puddle = false;
                self.target = Levels::default();
            }
        }
    }

    /// The installed engine voices can already approach full scale. Add
    /// weather last, with a linked stereo soft knee for coincident transients.
    /// The dry mix and muted effects bus retain their exact sample values.
    pub fn mix(&mut self, mut pair: [f32; 2], effects: f32) -> [f32; 2] {
        let wet = self.next();
        if effects == 0. || wet == [0.; 2] {
            return pair;
        }
        for (sample, effect) in pair.iter_mut().zip(wet) {
            *sample += effect * effects;
        }
        const KNEE: f32 = 0.88;
        let peak = pair[0].abs().max(pair[1].abs());
        if peak > KNEE {
            let over = peak - KNEE;
            let limited = KNEE + over / (1. + over / (1. - KNEE));
            let scale = limited / peak;
            pair = pair.map(|v| v * scale);
        }
        pair
    }

    fn next(&mut self) -> [f32; 2] {
        let Some(recordings) = &mut self.recordings else {
            return [0.; 2];
        };
        let gate_step = 200. * self.dt;
        self.gate = f32::from(!self.paused).clamp(self.gate - gate_step, self.gate + gate_step);
        let c = &mut self.current;
        let t = &self.target;
        if self.gate == 0.
            || (t.rain == 0.
                && t.tires == 0.
                && t.passing == [0.; 2]
                && c.rain + c.tires + c.passing[0] + c.passing[1] + self.splash + self.surge < 1e-5)
        {
            self.splash = 0.;
            *c = Levels::default();
            return [0.; 2];
        }
        c.rain += (t.rain - c.rain) * self.cover_step;
        c.outside += (t.outside - c.outside) * self.cover_step;
        c.wind += (t.wind - c.wind) * self.cover_step;
        c.tires += (t.tires - c.tires) * self.tire_step;
        self.splash += (self.surge - self.splash) * (self.dt * 290.).min(1.);
        self.surge *= 1. - (self.dt / 0.14).min(1.);
        // Keep both loops running at their bank pitches through the
        // crossfade. Attenuate and muffle under cover.
        let heavy = c.rain * c.rain * (3. - 2. * c.rain) * 0.85;
        let gains = [(1. - heavy).sqrt(), heavy.sqrt()];
        let mut pair = [0.; 2];
        for (side, channel) in self.channels.iter_mut().enumerate() {
            let mut bed = 0.;
            if c.rain > 0. {
                let [a, b] = &mut recordings.rain;
                bed = a.next(side, self.rate) * gains[0] + b.next(side, self.rate) * gains[1];
                if let Some([a, b]) = &mut recordings.wind {
                    if c.wind > 0. {
                        bed +=
                            (a.next(side, self.rate) + b.next(side, self.rate)) * (0.28 * c.wind);
                    }
                }
            }
            channel.sheltered += (bed - channel.sheltered) * self.shelter_filter;
            let remote = channel.sheltered * 0.18;
            let rain = (remote + (bed - remote) * c.outside) * c.rain;

            c.passing[side] += (t.passing[side] - c.passing[side]) * self.tire_step;
            let mut contact = 0.;
            if c.tires + self.splash + c.passing[side] > 0. {
                let wash = recordings.wash.next(side, self.rate);
                channel.rumble += (wash - channel.rumble) * self.body_filter;
                contact = wash * (c.tires * 0.72 + c.passing[side] * 0.9)
                    + self.splash * (wash * 1.6 + channel.rumble * 2.);
            }
            pair[side] = (rain + contact) * self.gate;
        }
        pair
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Constant test buffers make clicks and amplitude steps measurable
    // independently of the installed recordings' natural transients.
    fn fixture(rate: u32) -> Weather {
        let beds = [1, 2].map(|index| {
            Bed::new(
                BankSample {
                    index,
                    sample_rate: 24000,
                    pcm: vec![0.25; 48000],
                    loop_region: Some((0, 48000)),
                },
                [4096; 2],
            )
            .unwrap()
        });
        Weather::new(rate, Some(Recordings::new(beds, None)))
    }

    fn update(w: &mut Weather, sample: WeatherSample) {
        w.mailbox.force_push(sample);
        w.begin(false, false, 1.);
    }
    fn rms(w: &mut Weather, n: usize) -> f32 {
        let mut sum = 0.;
        for _ in 0..n {
            let [l, r] = w.next();
            assert!(l.abs() < 1. && r.abs() < 1.);
            sum += l * l + r * r;
        }
        (sum / (n * 2) as f32).sqrt()
    }
    const OPEN: WeatherSample = WeatherSample {
        exposure: 1.,
        vehicle_exposure: 1.,
        intensity: 1.,
        wind_mps: 3.5,
        wetness: 1.,
        puddle: 0.,
        speed_mps: 0.,
        passing_tires: [0.; 2],
    };

    fn check_rain(w: &mut Weather) {
        update(
            w,
            WeatherSample {
                intensity: 0.01,
                ..OPEN
            },
        );
        assert_eq!(rms(w, 4800), 0.);
        update(
            w,
            WeatherSample {
                intensity: 0.18,
                ..OPEN
            },
        );
        let light = rms(w, 48000);
        update(w, OPEN);
        let heavy = rms(w, 48000);
        update(
            w,
            WeatherSample {
                exposure: 0.,
                vehicle_exposure: 0.,
                ..OPEN
            },
        );
        let entrance = rms(w, 2400);
        rms(w, 24000);
        let inside = rms(w, 24000);
        assert!(heavy > 2. * light && light > 0.001);
        assert!(entrance > 0.3 * heavy && inside < 0.2 * heavy && inside > 0.);
        update(w, OPEN);
        assert!(rms(w, 48000) > 3. * inside);
        w.begin(true, false, 1.);
        rms(w, 260);
        assert_eq!(rms(w, 512), 0.);
    }

    #[test]
    fn missing_bank_is_silent_even_in_heavy_rain_at_speed() {
        let mut w = Weather::load(Path::new("missing-weather-installation"), 48000);
        update(
            &mut w,
            WeatherSample {
                speed_mps: 45.,
                puddle: 1.,
                passing_tires: [1.; 2],
                ..OPEN
            },
        );
        assert_eq!(rms(&mut w, 48000), 0.);
        assert_eq!(w.mix([1.2, -1.1], 1.), [1.2, -1.1]);
    }

    #[test]
    fn loop_resumes_after_the_crossfaded_head() {
        let mut sample = BankSample {
            index: 1,
            sample_rate: 8000,
            pcm: vec![0.; 1010],
            loop_region: Some((5, 1005)),
        };
        sample.pcm[5..101].fill(0.5);
        sample.pcm[101] = 0.51;
        sample.pcm[909..1005].fill(-0.5);
        prepare_loop(&mut sample).unwrap();
        assert_eq!(sample.loop_region, Some((101, 1005)));
        assert_eq!(sample.pcm[909], -0.5);
        assert!(sample.pcm[909..1005]
            .windows(2)
            .all(|p| (p[1] - p[0]).abs() < 0.02));
        let mut voice = BankVoice::new(Arc::new(sample));
        voice.start();
        for _ in 0..1004 {
            voice.next(8000, 1.);
        }
        assert!((voice.next(8000, 1.) - 0.5).abs() < 1e-6);
        assert_eq!(voice.next(8000, 1.), 0.51);
    }

    #[test]
    fn abrupt_forecast_and_shelter_changes_are_slewed() {
        let mut w = fixture(48000);
        let mut previous = 0.;
        for (intensity, exposure) in [(0.12, 1.), (1., 1.), (1., 0.), (0., 0.)] {
            update(
                &mut w,
                WeatherSample {
                    intensity,
                    exposure,
                    vehicle_exposure: exposure,
                    ..OPEN
                },
            );
            for _ in 0..18000 {
                let v = w.next()[0];
                assert!((v - previous).abs() < 0.0001);
                previous = v;
            }
        }
        rms(&mut w, 48000);
        assert_eq!(rms(&mut w, 480), 0.);
    }

    #[test]
    fn wet_peaks_preserve_stereo_and_leave_dry_audio_alone() {
        let mut w = fixture(48000);
        let loud = [1.2, -1.1];
        assert_eq!(w.mix(loud, 1.), loud);
        update(&mut w, OPEN);
        assert_eq!(w.mix(loud, 0.), loud);
        for _ in 0..4800 {
            let [l, r] = w.mix(loud, 1.);
            assert!((0.7..1.).contains(&l) && (-1.0..-0.6).contains(&r));
        }
    }
    #[test]
    fn passing_vehicle_is_spatial_even_with_dry_player_tires() {
        let mut w = fixture(48000);
        update(
            &mut w,
            WeatherSample {
                passing_tires: [0.7, 0.],
                ..Default::default()
            },
        );
        let mut peak = 0f32;
        for _ in 0..4800 {
            let [left, right] = w.next();
            peak = peak.max(left.abs());
            assert_eq!(right, 0.);
        }
        assert!(peak > 0.02);
        update(&mut w, WeatherSample::default());
        rms(&mut w, 15000);
        assert_eq!(rms(&mut w, 480), 0.);
    }
    #[test]
    fn wet_contact_rolls_without_rain_and_splashes_once_per_crossing() {
        let mut w = fixture(44100);
        let mut frame = WeatherSample {
            intensity: 0.,
            ..OPEN
        };
        update(&mut w, frame);
        assert_eq!(rms(&mut w, 512), 0.);
        frame.speed_mps = 8.;
        update(&mut w, frame);
        let slow = rms(&mut w, 22050);
        frame.speed_mps = 42.;
        update(&mut w, frame);
        let quick = rms(&mut w, 22050);
        assert!(quick > 2. * slow && slow > 0.);
        frame.puddle = 1.;
        update(&mut w, frame);
        assert!(rms(&mut w, 2205) > quick * 1.5);
        rms(&mut w, 40000);
        update(&mut w, frame);
        assert!(w.surge < 0.01);
        frame.puddle = 0.;
        w.mailbox.force_push(frame);
        frame.puddle = 1.;
        update(&mut w, frame);
        assert!(w.surge > 0.75);
        w.begin(false, true, 1.);
        rms(&mut w, 240);
        update(&mut w, WeatherSample::default());
        assert_eq!(rms(&mut w, 512), 0.);
        w.mailbox.force_push(frame);
        w.begin(false, false, 0.);
        assert_eq!(rms(&mut w, 512), 0.);
    }

    #[test]
    #[ignore = "requires installed FX_Rain_MB.abk"]
    fn installed_weather_loops_ramp_and_muffle() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let samples = audio_assets::load_abk(&root.join(RAIN)).unwrap();
        let [a, b] = samples.as_slice() else {
            panic!("expected two original rain loops")
        };
        assert_eq!((a.sample_rate, a.loop_region), (32000, Some((0, 0x1580f))));
        assert_eq!((b.sample_rate, b.loop_region), (24000, Some((0, 0xa915))));
        let rain = rain_beds(&root).unwrap();
        assert_eq!(rain.each_ref().map(|b| b.channels[0].sample.index), [1, 2]);
        assert_eq!(rain[0].pitch, [0x105c, 0xf69].map(|v| v as f32 / 4096.));
        assert_eq!(rain[1].pitch, [0xf9c, 0x1064].map(|v| v as f32 / 4096.));
        // Intact PCM with damaged event registration must not play as rain.
        let mut data = audio_assets::read_abk(&root.join(RAIN)).unwrap();
        data[0x38..0x3c].fill(0xff);
        assert!(weather_beds(&data, b"FX_Weather\0", 0x5390_3ee6, [[2, 3], [0, 1]]).is_err());
        check_rain(&mut Weather::new(48000, Some(Recordings::new(rain, None))));
    }

    #[test]
    #[ignore = "requires installed rain and wind banks"]
    fn installed_weather_players_follow_wind_and_loop_at_device_rates() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        for rate in [44100, 48000, 96000] {
            let mut w = Weather::load(&root, rate);
            let wind = w.recordings.as_ref().unwrap().wind.as_ref().unwrap();
            assert_eq!(wind.each_ref().map(|b| b.channels[0].sample.index), [3, 4]);
            update(
                &mut w,
                WeatherSample {
                    wind_mps: 20.,
                    ..OPEN
                },
            );
            for _ in 0..16 {
                let level = rms(&mut w, rate as usize / 2);
                assert!((0.018..0.07).contains(&level), "rate {rate}, level {level}");
            }
        }
    }

    #[test]
    #[ignore = "requires installed vehicle and weather audio banks"]
    fn gameplay_effects_bus_and_pause_control_the_weather() {
        use crate::{audio::Audio, audio_state::State, AudioRender};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut state = State {
            rpm: 2400.,
            sound_rpm: 2400.,
            gear: 2,
            throttle: 0.3,
            ..Default::default()
        };
        let (audio, mut mix) = Audio::session_mix(&root, state, 48000, true, None).unwrap();
        for (gain, paused) in [(1., false), (0., false), (1., true), (1., false)] {
            audio.set_submix(0., gain, 0.);
            state.paused = paused;
            audio.publish(state);
            audio.weather.force_push(OPEN);
            mix.begin_buffer();
            let mut audible = 0;
            for i in 0..12000 {
                let frame = mix.next_stereo();
                if i >= 600 && frame != [0.; 2] {
                    audible += 1;
                }
            }
            if paused || gain == 0. {
                assert_eq!(audible, 0);
            } else {
                assert!(audible > 11000);
            }
        }
    }
}
