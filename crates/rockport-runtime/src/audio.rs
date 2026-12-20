//! Playable vehicle audio ownership. Audio receives read-only simulation state.
//! Original controls and Ginsu run on the audio callback; device transport and
//! its logical scheduling are explicitly separate from original physics.
use crate::{
    audio_assets,
    audio_mix::Mixer,
    audio_native::{EngineController, EngineInput, EngineOutput, EngineProfile},
    audio_output::{Output, Render},
    audio_state::{Mailbox, State},
};
use std::{
    path::Path,
    sync::{
        atomic::{AtomicU32, AtomicU64, Ordering},
        Arc,
    },
};

#[derive(Default)]
pub struct Diagnostics {
    pub updates: AtomicU64,
    pub mapped_rpm: AtomicU32,
    pub reported_rpm: AtomicU32,
    pub accel_gain: AtomicU32,
    pub decel_gain: AtomicU32,
    pub rejected_regions: AtomicU64,
    pub splices: AtomicU64,
    pub invalid_commands: AtomicU64,
}

pub struct Realtime {
    // Engine, road effects and scanner gain. Advance all sources while muted.
    buses: [crate::MasterGain; 3],
    gains: [f32; 3],
    targets: [f32; 3],
    scanner: crate::scanner::Receiver,
    weather: crate::audio_weather::Weather,
    traffic: Option<crate::traffic_audio::Renderer>,
    environment: Option<crate::audio_environment::EnvironmentRenderer>,
    environment_sender: Option<crate::audio_environment::EnvironmentSender>,
    pub mixer: Mixer,
    pub source_description: String,
    mailbox: Arc<Mailbox>,
    state: State,
    controller: EngineController,
    shift_controller: crate::audio_shift::ShiftController,
    previous_audio_gear: i32,
    control_time_seconds: f32,
    pub last_shift: crate::audio_shift::ShiftOutput,
    initial_profile: EngineProfile,
    idle: f32,
    limiter: f32,
    skid_controller: crate::audio_skid::SkidController,
    engine_bank: Option<crate::audio_engine_bank::EngineBankController>,
    tranny_bank: Option<crate::audio_tranny_bank::TrannyBankController>,
    pub last_tranny: [crate::audio_tranny_bank::TrannyBankVoice; 3],
    pub last_tranny_packet: [i32; 9],
    bank_index: i32,
    engine_filter_cap: i32,
    pub last_engine_bank: [crate::audio_engine_bank::EngineBankVoice; 8],
    pub last_engine_packet: [i32; 26],
    pub last_skid: [crate::audio_skid::SkidVoice; 7],
    pub last_packet: crate::audio_native::SkidParameters,
    surface_class: i32,
    skid_clock: u32,
    control_clock: u32,
    resetting: bool,
    reset_serial: u32,
    pub last_engine: EngineOutput,
    pub diagnostics: Arc<Diagnostics>,
}

impl Realtime {
    pub fn load(
        root: &Path,
        sample_rate: u32,
        mailbox: Arc<Mailbox>,
        initial: State,
        diagnostics: Arc<Diagnostics>,
    ) -> Result<Self, String> {
        Self::load_vehicle(root, sample_rate, mailbox, initial, diagnostics, None)
    }

    fn load_vehicle(
        root: &Path,
        sample_rate: u32,
        mailbox: Arc<Mailbox>,
        initial: State,
        diagnostics: Arc<Diagnostics>,
        sound: Option<crate::garage::EngineSound>,
    ) -> Result<Self, String> {
        let (profile, idle, limiter) = if let Some(sound) = sound {
            (audio_assets::load_engine_profile(root, sound.node)?, sound.idle, sound.limiter)
        } else {
            let (engine, _) = crate::powertrain::read(
                &std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).map_err(|e| e.to_string())?,
            ).map_err(|e| e.to_string())?;
            (audio_assets::load_bmw_profile(root)?, engine.rpm_min, engine.rpm_limit)
        };
        let shifting = crate::audio_shift_assets::load(root)?;
        let source_description = format!(
            "Player engineaudio{:08x} {}: acceleration={}, deceleration={}; enginebank={} ({} original samples), sparse e3836473={} (device filtering isolated). Static installed reference; original resource-residency substitution is not emulated.",
            profile.node, profile.name, profile.acceleration_file, profile.deceleration_file,
            profile.bank_file, profile.bank.len(), profile.sparse_e3836473);
        let source_description = format!(
            "{source_description} Ordinary audio shifting {:08x}/{:08x}: {}.",
            shifting.class, shifting.node, shifting.description
        );
        let shift_controller =
            crate::audio_shift::ShiftController::new(shifting.profile, shifting.envelope_lut)?;
        let initial_profile = EngineProfile::new(profile.layout_words, profile.idle_accel_level)
            .and_then(|p| p.with_player_rpm_curve(profile.player_rpm_curve))
            .ok_or("invalid original player engine audio control profile")?;
        let engine_bank = match crate::audio_engine_bank::EngineBankController::new(
            &std::fs::read(root.join("SOUND/ENGINE").join(&profile.bank_file))
                .map_err(|e| e.to_string())?,
        ) {
            Ok(controller) => Some(controller),
            // Only CAR66's auxiliary graph is decoded. Retain the selected
            // GIN voices, skid, scanner and environment buses on other cars.
            Err(error) if sound.is_some() => {
                eprintln!("{} auxiliary graph unavailable: {error}", profile.bank_file);
                None
            }
            Err(error) => return Err(error),
        };
        let bank_index = profile.layout_words[0x94 / 4] as i32;
        let engine_filter_cap = profile.sparse_e3836473 as i32;
        let skids = audio_assets::load_abk(&root.join("SOUND/SKIDS/SKID_BIG_MB.abk"))?;
        let skid_controller = crate::audio_skid::SkidController::new(
            &std::fs::read(root.join("SOUND/SKIDS/SKID_BIG_MB.abk")).map_err(|e| e.to_string())?,
        )?;
        let surface_class = audio_assets::fallback_surface_class(root)?;
        //4ee1c0 local role0 and selected engineaudio+a3 own the secondary bank.
        // The BMW profile sets+a3=1; do not infer activation from a filename.
        let tranny_enabled =
            crate::audio_tranny_native::enabled(0, (profile.layout_words[0xa0 / 4] >> 24) as u8);
        let mut mixer = Mixer::new(profile, skids, sample_rate)?;
        let tranny_bank = if tranny_enabled {
            let path = root.join("SOUND/ENGINE/CAR_TRANNY.abk");
            let controller = crate::audio_tranny_bank::TrannyBankController::new(
                &std::fs::read(&path).map_err(|e| e.to_string())?,
            )?;
            mixer.tranny = Some(crate::audio_bank_mix::BankMix::new(
                audio_assets::load_engine_abk(&path)?,
            )?);
            Some(controller)
        } else {
            None
        };
        let source_description = format!("{source_description} CAR_TRANNY enabled={tranny_enabled}: separate native speed/shift-controlled three-player graph; centered listener/open-air adapters.");
        let last_packet = Self::wheel_packet(initial, surface_class);
        let (environment, environment_sender) =
            match crate::audio_environment::EnvironmentRenderer::load(root, sample_rate) {
                Ok((renderer, sender)) => (Some(renderer), Some(sender)),
                Err(error) => {
                    eprintln!("Environmental audio unavailable: {error}");
                    (None, None)
                }
            };
        Ok(Self {
            buses: std::array::from_fn(|_| crate::MasterGain::new(1.)),
            gains: [1.; 3],
            targets: [1.; 3],
            scanner: crate::scanner::Receiver::new(sample_rate),
            weather: crate::audio_weather::Weather::load(root, sample_rate),
            traffic: None,
            environment,
            environment_sender,
            mixer,
            source_description,
            mailbox,
            state: initial,
            controller: EngineController::new(initial_profile.clone()),
            shift_controller,
            previous_audio_gear: initial.gear + 1,
            control_time_seconds: 0.,
            last_shift: crate::audio_shift::ShiftOutput::default(),
            initial_profile,
            idle,
            limiter,
            skid_controller,
            engine_bank,
            tranny_bank,
            last_tranny: [crate::audio_tranny_bank::TrannyBankVoice::default(); 3],
            last_tranny_packet: crate::audio_tranny_native::initial_packet(bank_index),
            bank_index,
            engine_filter_cap,
            last_engine_bank: [crate::audio_engine_bank::EngineBankVoice::default(); 8],
            last_engine_packet: [0; 26],
            last_skid: [crate::audio_skid::SkidVoice::default(); 7],
            //82049e advances phase .1+.5 BEFORE filling the first10ms
            // chunk, so default20ms graph updates precede samples0/20/40ms.
            last_packet,
            surface_class,
            skid_clock: sample_rate,
            control_clock: sample_rate,
            resetting: false,
            reset_serial: initial.reset_serial,
            last_engine: EngineOutput::default(),
            diagnostics,
        })
    }
    fn controls(&mut self) {
        let normalized_rpm = crate::audio_native::normalized_engine_rpm(
            self.state.sound_rpm,
            self.idle,
            self.limiter,
        );
        let (engine_rpm, previous_engine_rpm, engine_throttle_percent) =
            self.controller.audio_rpm_state();
        // Original Physics+8c uses 0=reverse, 1=neutral, 2=first; the vehicle
        // uses -1/0/1. No physical clutch timer or RPM is modified here.
        let gear = self.state.gear + 1;
        let shift = self.shift_controller.step(crate::audio_shift::ShiftInput {
            dt: 1. / 60.,
            time_seconds: self.control_time_seconds,
            gear,
            previous_gear: self.previous_audio_gear,
            control_rpm: self.initial_profile.control_rpm(normalized_rpm),
            throttle_percent: self.state.throttle * 100.,
            engine_rpm,
            previous_engine_rpm,
            engine_throttle_percent,
            // EAXCar ctor4eb610@4eb709: +c0=0. Ordinary untuned local path;
            // external mutations and scripted/NIS states remain unresolved.
            component_level: 0,
        });
        self.previous_audio_gear = gear;
        self.control_time_seconds += 1. / 60.;
        let Ok(shift) = shift else {
            self.diagnostics
                .invalid_commands
                .fetch_add(1, Ordering::Relaxed);
            return;
        };
        self.last_shift = shift;
        self.last_engine = self.controller.step_with_shift(
            EngineInput {
                normalized_rpm,
                throttle_percent: self.state.throttle * 100.,
                engine_gain_q15: 32767,
                modulation_gain: 1.,
                smooth: true,
            },
            &self.last_shift,
        );
        let transport = self.mixer.sample_rate.div_ceil(60);
        self.mixer.engine_targets(self.last_engine, transport);
        let d = &self.diagnostics;
        d.updates.fetch_add(1, Ordering::Relaxed);
        d.mapped_rpm
            .store(self.last_engine.mapped_rpm.to_bits(), Ordering::Relaxed);
        d.reported_rpm
            .store(self.mixer.reported_rpm().to_bits(), Ordering::Relaxed);
        d.accel_gain.store(
            u32::from(self.last_engine.acceleration_voice_gain),
            Ordering::Relaxed,
        );
        d.decel_gain.store(
            u32::from(self.last_engine.deceleration_voice_gain),
            Ordering::Relaxed,
        );
        d.rejected_regions.store(
            self.mixer
                .engines
                .iter()
                .map(|v| v.synth.rejected_regions)
                .sum(),
            Ordering::Relaxed,
        );
        d.splices.store(
            self.mixer.engines.iter().map(|v| v.synth.splices).sum(),
            Ordering::Relaxed,
        );
    }
    pub fn state(&self) -> State {
        self.state
    }
    fn wheel_packet(state: State, surface_class: i32) -> crate::audio_native::SkidParameters {
        use crate::audio_native::{SkidContext, WheelController, WheelInput};
        let wheels = state.wheels.map(|w| WheelInput {
            slip_velocity_mps: w.slip_velocity,
            slip_threshold_mps: w.slip_threshold,
            lateral_velocity_mps: w.lateral_velocity,
            grip_ratio: w.grip_ratio,
            normal_load_n: w.load,
            contacting: w.grounded,
        });
        let [x, y, z] = state.velocity;
        let body_speed = (x * x + y * y + z * z).sqrt();
        // Reuse the explicitly declared signed-speed owner-cache adapter.
        let (cache_240, cache_23c) = crate::audio_native::skid_motion_ratios(
            wheels,
            state.front_steering,
            body_speed,
            state.speed,
        );
        WheelController.step(
            wheels,
            SkidContext {
                velocity_mps: state.velocity,
                // Explicit centered player/listener and current world material adapter.
                spatial_gains_q15: [32767; 4],
                pan: 0,
                doppler_pitch_q12: 4096,
                player_kind: 0,
                surface_classes: [surface_class; 2],
                cache_240,
                cache_23c,
            },
        )
    }
    fn tire_controls(&mut self) {
        self.last_packet = Self::wheel_packet(self.state, self.surface_class);
        let voices = self.skid_controller.step(&self.last_packet.words);
        for (i, voice) in voices.into_iter().enumerate() {
            let restart = voice.generation != self.last_skid[i].generation;
            if self
                .mixer
                .tire_target(i, voice, self.mixer.sample_rate.div_ceil(50), restart)
                .is_err()
            {
                self.diagnostics
                    .invalid_commands
                    .fetch_add(1, Ordering::Relaxed);
            }
            self.last_skid[i] = voice;
        }
    }

    fn tranny_controls(&mut self) {
        let Some(controller) = &mut self.tranny_bank else {
            return;
        };
        self.last_tranny_packet = crate::audio_tranny_native::packet(
            self.state.velocity,
            self.bank_index,
            self.last_shift.state,
            crate::audio_tranny_native::SpatialContext {
                // Existing centered player listener/open-air boundary, not a
                // fitted whine gain. CAR_TRANNY has independent source gain.
                transmission_gain_q15: 32767,
                pan: 0,
                doppler_ratio_q12: 4096,
                filter: 32767,
                tunnel_cc: 0,
                tunnel_d0: 0,
            },
        );
        let voices = controller.step(&self.last_tranny_packet);
        let mixer = self
            .mixer
            .tranny
            .as_mut()
            .expect("loaded transmission graph has samples");
        for (index, voice) in voices.into_iter().enumerate() {
            let restart = voice.generation != self.last_tranny[index].generation;
            let command = crate::audio_bank_mix::Command {
                sample_index: voice.sample_index,
                playing: voice.playing,
                gain: voice.gain,
                pitch: voice.pitch,
            };
            if mixer
                .target(index, command, self.mixer.sample_rate.div_ceil(50), restart)
                .is_err()
            {
                self.diagnostics
                    .invalid_commands
                    .fetch_add(1, Ordering::Relaxed);
            }
            self.last_tranny[index] = voice;
        }
    }

    fn engine_bank_controls(&mut self) {
        use crate::audio_native::{engine_bank_packet, EngineBankContext};
        self.last_engine_packet = engine_bank_packet(
            self.last_engine,
            EngineBankContext {
                bank_index: self.bank_index,
                // Original DualGinsu resource init4e8a46 stores component+2c=1;
                //4ee1c0 copies it to packet p12. This is not SKID's player-kind.
                component_mode: 1,
                spatial_gain_q15: 32767,
                filter_spatial_q15: 32767,
                pan: 0,
                doppler_pitch_q12: 4096,
                // Explicit centered/open-air transport adapters. The CAR66 graph
                //routes these tunnel/filter fields only to unapplied device controls,
                //not to its sample selection, gain or pitch. See graph evidence.
                tunnel_gate_q15: 0,
                tunnel_gain_q15: 0,
                engine_filter: 150, // Original4b3cf0 constructor; graph p17 is unused.
                engine_filter_cap_q15: self.engine_filter_cap,
                hybrid_special: false, // Ordinary4bd650 explicitly clears Hybrid+80.
                sputter_q15: 0,        // Ordinary Engine+ec; special modulation remains isolated.
            },
        );
        let Some(bank) = &mut self.engine_bank else { return };
        let voices = bank.step(&self.last_engine_packet);
        for (index, voice) in voices.into_iter().enumerate() {
            let restart = voice.generation != self.last_engine_bank[index].generation;
            let command = crate::audio_bank_mix::Command {
                sample_index: voice.sample_index,
                playing: voice.playing,
                gain: voice.gain,
                pitch: voice.pitch,
            };
            if self
                .mixer
                .auxiliary
                .target(index, command, self.mixer.sample_rate.div_ceil(50), restart)
                .is_err()
            {
                self.diagnostics
                    .invalid_commands
                    .fetch_add(1, Ordering::Relaxed);
            }
            self.last_engine_bank[index] = voice;
        }
    }
}

impl Render for Realtime {
    fn begin_buffer(&mut self) {
        self.targets = self.buses.each_ref().map(crate::MasterGain::get);
        if let Some(state) = self.mailbox.read() {
            self.state = state;
        }
        if self.state.reset_serial != self.reset_serial {
            self.resetting = true;
        }
        self.mixer.paused(self.state.paused || self.resetting);
        self.scanner.begin(self.resetting);
        let grounded = self.state.wheels.iter().filter(|wheel| wheel.grounded).count() as f32 * 0.25;
        self.weather.begin(self.state.paused, self.resetting, grounded);
        if let Some(traffic) = &mut self.traffic {
            traffic.begin_buffer(self.resetting);
        }
        if let Some(environment) = &mut self.environment {
            environment.set_paused(self.state.paused || self.resetting);
            environment.begin_buffer();
        }
    }
    fn next_stereo(&mut self) -> [f32; 2] {
        if self.resetting && self.mixer.silent() {
            self.controller = EngineController::new(self.initial_profile.clone());
            self.shift_controller.reset();
            self.last_shift = crate::audio_shift::ShiftOutput::default();
            self.previous_audio_gear = self.state.gear + 1;
            self.control_time_seconds = 0.;
            let rpm = self
                .initial_profile
                .mapped_rpm(self.initial_profile.control_rpm(
                    crate::audio_native::normalized_engine_rpm(
                        self.state.sound_rpm,
                        self.idle,
                        self.limiter,
                    ),
                ));
            self.mixer.reset(rpm);
            if let Some(environment) = &mut self.environment {
                environment.reset();
                environment.set_paused(self.state.paused);
            }
            self.skid_controller.reset();
            if let Some(bank) = &mut self.engine_bank { bank.reset(); }
            if let Some(controller) = &mut self.tranny_bank {
                controller.reset();
            }
            self.last_tranny = [crate::audio_tranny_bank::TrannyBankVoice::default(); 3];
            self.last_tranny_packet = crate::audio_tranny_native::initial_packet(self.bank_index);
            self.last_engine_bank = [crate::audio_engine_bank::EngineBankVoice::default(); 8];
            self.last_engine_packet = [0; 26];
            self.last_skid = [crate::audio_skid::SkidVoice::default(); 7];
            self.reset_serial = self.state.reset_serial;
            self.resetting = false;
            self.control_clock = self.mixer.sample_rate;
            self.skid_clock = self.mixer.sample_rate;
            self.mixer.paused(self.state.paused);
        }
        if !self.state.paused && !self.resetting {
            // Explicit host 60Hz control adapter. The original per-owner call
            // chain is recovered, but its wall-clock frequency remains open.
            // Ginsu's independent11ms buffers /60ms seek horizon are native.
            if self.control_clock >= self.mixer.sample_rate {
                self.control_clock -= self.mixer.sample_rate;
                self.controls();
            }
            self.control_clock += 60;
            // Native AEMS default graph clock is20ms(81ed47/81e668).
            //82049e ->81bb18 ->81f98a advances compiled graphs at the
            // default50Hz independently of rendering. Global/per-instance
            // phase alignment and pause/reset ownership remain host adapters.
            if self.skid_clock >= self.mixer.sample_rate {
                self.skid_clock -= self.mixer.sample_rate;
                self.engine_bank_controls();
                self.tire_controls();
                self.tranny_controls();
            }
            self.skid_clock += 50;
        }
        let step = 200. / self.mixer.sample_rate as f32;
        for (gain, target) in self.gains.iter_mut().zip(self.targets) {
            *gain = target.clamp(*gain - step, *gain + step);
        }
        let [engine, effects, scanner] = self.gains;
        let mut pair = self.mixer.next_stereo(engine, effects);
        if let Some(environment) = &mut self.environment {
            let effect = environment.next_stereo();
            if effect != [0.; 2] {
                pair[0] += effect[0] * effects;
                pair[1] += effect[1] * effects;
            }
        }
        if !self.state.paused && !self.resetting {
            let voice = self.scanner.next() * scanner;
            pair[0] += voice;
            pair[1] += voice;
            if let Some(traffic) = &mut self.traffic {
                for (sample, effect) in pair.iter_mut().zip(traffic.next_stereo()) {
                    *sample += effect * effects;
                }
            }
        }
        self.weather.mix(pair, effects)
    }
}

pub struct Audio {
    buses: [crate::MasterGain; 3],
    pub(crate) scanner: crate::scanner::Mailbox,
    pub(crate) weather: crate::audio_weather::Mailbox,
    traffic: Option<crate::traffic_audio::Mailbox>,
    spatial: crate::audio_environment::SpatialScene,
    environment_sender: Option<crate::audio_environment::EnvironmentSender>,
    glass_profile: Option<crate::audio_environment::GlassAudioProfile>,
    shrub_profile: Option<crate::audio_environment::GlassAudioProfile>,
    tree_profile: Option<crate::audio_environment::GlassAudioProfile>,
    booth_profile: Option<crate::audio_environment::GlassAudioProfile>,
    spray_profile: Option<crate::audio_environment::GlassAudioProfile>,
    wood_profile: Option<crate::audio_environment::GlassAudioProfile>,
    contact_profiles: Option<crate::audio_environment::PropContactAudio>,
    coin_release_profile: Option<crate::audio_environment::GlassAudioProfile>,
    barrel_release_profile: Option<crate::audio_environment::GlassAudioProfile>,
    mailbox: Arc<Mailbox>,
    output: Option<Output>,
    diagnostics: Arc<Diagnostics>,
}
impl Audio {
    pub fn start(root: &Path, initial: State) -> Result<Self, String> {
        Self::start_with_master(root, initial, crate::audio_output::MasterGain::new(1.))
    }
    pub fn start_with_master(
        root: &Path,
        initial: State,
        master: crate::audio_output::MasterGain,
    ) -> Result<Self, String> {
        Self::start_session(root, initial, master, false, None)
    }
    pub(crate) fn start_session(
        root: &Path,
        initial: State,
        master: crate::audio_output::MasterGain,
        traffic_enabled: bool,
        sound: Option<crate::garage::EngineSound>,
    ) -> Result<Self, String> {
        let mut session = None;
        let output = Output::start_with_master(
            |rate| {
                let (audio, renderer) = Self::session_mix(root, initial, rate, traffic_enabled, sound)?;
                println!("{}", renderer.source_description);
                session = Some(audio);
                Ok(renderer)
            },
            master,
        )?;
        println!("Vehicle audio: {}. Installed player RPM profile, dual Ginsu, 60 Hz host control clock.", output.description);
        let mut session = session.ok_or("Missing session mixer")?;
        session.output = Some(output);
        Ok(session)
    }
    // Both CPAL and fixed-step gameplay recordings consume this same graph.
    pub(crate) fn session_mix(
        root: &Path,
        initial: State,
        rate: u32,
        traffic_enabled: bool,
        sound: Option<crate::garage::EngineSound>,
    ) -> Result<(Self, Realtime), String> {
        let mailbox = Arc::new(Mailbox::new(initial));
        let diagnostics = Arc::new(Diagnostics::default());
        let mut renderer =
            Realtime::load_vehicle(root, rate, mailbox.clone(), initial, diagnostics.clone(), sound)?;
        if traffic_enabled {
            renderer.traffic = crate::traffic_audio::Renderer::load(root, rate);
        }
        let audio = Self {
            buses: renderer.buses.clone(),
            scanner: renderer.scanner.mailbox.clone(),
            weather: renderer.weather.mailbox.clone(),
            traffic: renderer.traffic.as_ref().map(|traffic| traffic.mailbox.clone()),
            spatial: crate::audio_environment::SpatialScene::load(root),
            environment_sender: renderer.environment_sender.clone(),
            shrub_profile: crate::audio_environment::GlassAudioProfile::load_shrub_break(root, 1)
                .map_err(|error| eprintln!("Original shrub break audio unavailable: {error}"))
                .ok(),
            tree_profile: crate::audio_environment::GlassAudioProfile::load_tree_break(root, 1)
                .map_err(|error| eprintln!("Original tree break audio unavailable: {error}"))
                .ok(),
            booth_profile: crate::audio_environment::GlassAudioProfile::load_street(
                root, 0x454f8bb6,
            )
            .map_err(|e| eprintln!("booth sound: {e}"))
            .ok(),
            spray_profile: crate::audio_environment::GlassAudioProfile::load_street(
                root, 0x69d9bab5,
            )
            .map_err(|e| eprintln!("spray sound: {e}"))
            .ok(),
            wood_profile: crate::audio_environment::GlassAudioProfile::load_wood_impact(root, 1)
                .map_err(|error| eprintln!("Original wood impact audio unavailable: {error}"))
                .ok(),
            glass_profile: crate::audio_environment::GlassAudioProfile::load(root, 1)
                .map_err(|error| {
                    eprintln!("Original glass audio mapping unavailable: {error}");
                    error
                })
                .ok(),
            contact_profiles: crate::audio_environment::PropContactAudio::load(root, 1)
                .map_err(|error| {
                    eprintln!("Original prop contact audio unavailable: {error}");
                    error
                })
                .ok(),
            coin_release_profile: crate::audio_environment::GlassAudioProfile::load_coin(root, 1)
                .map_err(|e| eprintln!("Original coin audio unavailable: {e}"))
                .ok(),
            barrel_release_profile:
                crate::audio_environment::GlassAudioProfile::load_barrel_release(root, 1)
                    .map_err(|error| {
                        eprintln!("Original barrel release audio mapping unavailable: {error}");
                        error
                    })
                    .ok(),
            mailbox,
            output: None,
            diagnostics,
        };
        Ok((audio, renderer))
    }
    pub(crate) fn set_submix(&self, engine: f32, effects: f32, scanner: f32) {
        for (bus, level) in self.buses.iter().zip([engine, effects, scanner]) {
            bus.set(level);
        }
    }
    pub fn publish(&self, state: State) {
        self.mailbox.publish(state);
    }
    pub(crate) fn update_environment(
        &mut self,
        listener: crate::audio_environment::Listener,
        bodies: &[nfsmw_vehicle::dynamic_props::DynamicBody],
    ) {
        self.spatial.update(listener, |id| {
            crate::audio_environment::BodyPose::find(bodies, id)
        });
    }
    pub(crate) fn traffic_gain(&self, position: glam::Vec3) -> [f32; 2] {
        self.spatial.world_gain(position)
    }
    pub(crate) fn publish_traffic(&self, frame: crate::traffic_audio::Frame) {
        if let Some(traffic) = &self.traffic {
            traffic.force_push(frame);
        }
    }
    pub fn reset_environment(&mut self) {
        if let Some(profile) = &mut self.shrub_profile {
            profile.reset();
        }
        if let Some(profile) = &mut self.tree_profile {
            profile.reset();
        }
        for profile in [&mut self.booth_profile, &mut self.spray_profile]
            .into_iter()
            .flatten()
        {
            profile.reset();
        }
        if let Some(profile) = &mut self.wood_profile {
            profile.reset();
        }
        if let Some(profile) = &mut self.coin_release_profile {
            profile.reset();
        }
        if let Some(profile) = &mut self.barrel_release_profile {
            profile.reset();
        }
        if let Some(contacts) = &mut self.contact_profiles {
            contacts.reset();
        }
        if let Some(profile) = &mut self.glass_profile {
            profile.reset();
        }
    }
    pub(crate) fn traffic_impact(&mut self, position: glam::Vec3, delta_speed: f32, id: usize) {
        if !self.spatial.admits(position) {
            return;
        }
        if let (Some(contacts), Some(sender)) =
            (&mut self.contact_profiles, &self.environment_sender)
        {
            if let Ok(Some(request)) = contacts.prepare_traffic_impact(position, delta_speed) {
                sender.publish_world(
                    request,
                    &mut self.spatial,
                    None,
                    Some(crate::audio_environment::Pair::World(
                        (1u64 << 63) | id as u64,
                    )),
                );
            }
        }
    }
    /// Sequence-dispatched glass or wood sound in the original single-band registry.
    pub(crate) fn named_impact(
        &mut self,
        name: &str,
        owner: Option<crate::audio_environment::BodyPose>,
        position: [f32; 3],
        strength: f32,
    ) -> Result<bool, String> {
        if !self.spatial.admits(position.into()) {
            return Ok(false);
        }
        let profile = match name {
            "sfx_shrub_brk" => &mut self.shrub_profile,
            "sfx_tree_brk" => &mut self.tree_profile,
            "sfx_tollbooth_brk" => &mut self.booth_profile,
            "sfx_coin_spray" => &mut self.spray_profile,
            "sfx_glass_shatter" => &mut self.glass_profile,
            rockport_assets::wood_impact::EFFECT_NAME => &mut self.wood_profile,
            _ => return Err("unknown sequence impact sound".into()),
        };
        let (Some(profile), Some(sender)) = (profile, &self.environment_sender) else {
            return Ok(false);
        };
        let controls = crate::audio_environment_event::EnvironmentOwnerControls {
            gain_q15: 32767,
            pitch_offset_q12: 0,
            pan_offset: 0,
            raw_control7: 0,
        };
        let strength = profile
            .strength_for_magnitude(strength)
            .ok_or("invalid sequence effect magnitude")?;
        Ok(profile
            .prepare_glass(position, strength, controls, [1.; 2])?
            .is_some_and(|request| sender.publish_world(request, &mut self.spatial, owner, None)))
    }
    /// Car and world collisions start at the solved contact and keep the original impact azimuth.
    pub(crate) fn prop_impact(
        &mut self,
        attribute: u32,
        hit: &nfsmw_vehicle::dynamic_props::PropImpact,
        fixed_after_solver: bool,
        masses: [f32; 2],
    ) -> Result<bool, String> {
        if !self.spatial.admits(hit.point) {
            return Ok(false);
        }
        let (Some(contacts), Some(sender)) = (&mut self.contact_profiles, &self.environment_sender)
        else {
            return Ok(false);
        };
        Ok(contacts
            .prepare(attribute, hit, fixed_after_solver, masses)?
            .is_some_and(|request| {
                sender.publish_world(
                    request,
                    &mut self.spatial,
                    None,
                    Some(crate::audio_environment::Pair::Bmw(hit.id)),
                )
            }))
    }
    pub(crate) fn prop_world_impact(
        &mut self,
        attribute: u32,
        body_id: u64,
        mass: f32,
        contact: &nfsmw_vehicle::static_collision::Contact,
    ) -> Result<bool, String> {
        if !self.spatial.admits(contact.point) {
            return Ok(false);
        }
        let (Some(contacts), Some(sender)) = (&mut self.contact_profiles, &self.environment_sender)
        else {
            return Ok(false);
        };
        Ok(contacts
            .prepare_world(attribute, mass, contact)?
            .is_some_and(|request| {
                sender.publish_world(
                    request,
                    &mut self.spatial,
                    None,
                    Some(crate::audio_environment::Pair::World(body_id)),
                )
            }))
    }
    /// Use the original sequence's effect-vector magnitude for sound selection.
    pub(crate) fn script_release_audio(
        &mut self,
        resource: &str,
        position: [f32; 3],
        magnitude: f32,
        owner: Option<crate::audio_environment::BodyPose>,
    ) -> Result<bool, String> {
        if !self.spatial.admits(position.into()) {
            return Ok(false);
        }
        let selected = match resource {
            "waterbarrel_sm1" => &mut self.barrel_release_profile,
            "hitcoin1" => &mut self.coin_release_profile,
            _ => return Err("unknown release sound".into()),
        };
        let (Some(profile), Some(sender)) = (selected, &self.environment_sender) else {
            return Ok(false);
        };
        let strength = profile
            .strength_for_magnitude(magnitude)
            .ok_or("invalid release effect magnitude")?;
        let controls = crate::audio_environment_event::EnvironmentOwnerControls {
            gain_q15: 32767,
            pitch_offset_q12: 0,
            pan_offset: 0,
            raw_control7: 0,
        };
        Ok(profile
            .prepare_glass(position, strength, controls, [1.; 2])?
            .is_some_and(|request| sender.publish_world(request, &mut self.spatial, owner, None)))
    }
    pub fn telemetry(&self) -> String {
        let d = &self.diagnostics;
        let Some(output) = &self.output else {
            return format!("audio_offline_updates={}", d.updates.load(Ordering::Relaxed));
        };
        let s = &output.stats;
        format!("audio_buffers={},audio_frames={},audio_errors={},audio_callback_max_ns={},audio_deadline_overruns={},audio_clipped_samples={},audio_updates={},audio_mapped_rpm={},audio_accel_gain={},audio_decel_gain={},audio_grain_rejected={},audio_splices={},audio_invalid_commands={},audio_reported_rpm={}",
            s.buffers.load(Ordering::Relaxed),s.frames.load(Ordering::Relaxed),s.errors.load(Ordering::Relaxed),
            s.max_callback_ns.load(Ordering::Relaxed),s.deadline_overruns.load(Ordering::Relaxed),s.clipped_samples.load(Ordering::Relaxed),
            d.updates.load(Ordering::Relaxed),f32::from_bits(d.mapped_rpm.load(Ordering::Relaxed)),
            d.accel_gain.load(Ordering::Relaxed),d.decel_gain.load(Ordering::Relaxed),
            d.rejected_regions.load(Ordering::Relaxed),d.splices.load(Ordering::Relaxed),d.invalid_commands.load(Ordering::Relaxed),
            f32::from_bits(d.reported_rpm.load(Ordering::Relaxed)))
    }
}
impl Drop for Audio {
    fn drop(&mut self) {
        println!("Vehicle audio shutdown: {}", self.telemetry());
    }
}
