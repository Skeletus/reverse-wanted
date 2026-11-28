//! Standalone application loop extracted without changing step order or input policy.
use nfsmw_render::{
    profile, validate_driving_frame, Driver, DrivingInput, Options, Renderer, Result, Scene,
};
use std::{
    collections::VecDeque,
    fs,
    io::Write,
    sync::{Arc, Mutex},
};
use winit::{
    dpi::PhysicalSize,
    event::{ElementState, Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::WindowBuilder,
};
#[derive(Default)]
struct HeldDrivingKeys {
    held: std::collections::HashSet<KeyCode>,
    shifts: VecDeque<i8>,
}
impl HeldDrivingKeys {
    fn key_event(&mut self, code: KeyCode, state: ElementState, repeat: bool) {
        if state == ElementState::Pressed {
            let initial_press = self.held.insert(code);
            if initial_press && !repeat {
                match code {
                    KeyCode::KeyE => self.shifts.push_back(1),
                    KeyCode::KeyQ => self.shifts.push_back(-1),
                    _ => {}
                }
            }
        } else {
            self.held.remove(&code);
        }
    }
    fn clear(&mut self) {
        self.held.clear();
        self.shifts.clear();
    }
    fn input(&mut self) -> DrivingInput {
        let held = |a, b| self.held.contains(&a) || self.held.contains(&b);
        DrivingInput {
            throttle: held(KeyCode::KeyW, KeyCode::ArrowUp) as u8 as f32,
            brake: held(KeyCode::KeyS, KeyCode::ArrowDown) as u8 as f32,
            steering: held(KeyCode::KeyA, KeyCode::ArrowLeft) as u8 as f32
                - held(KeyCode::KeyD, KeyCode::ArrowRight) as u8 as f32,
            handbrake: self.held.contains(&KeyCode::Space),
            shift_delta: self.shifts.pop_front().unwrap_or(0),
        }
    }
}
/// Deterministic smoke-test controls. These are test inputs, not original-game evidence.
fn scripted_input(step: u64) -> DrivingInput {
    let mut input = DrivingInput::default();
    match step {
        0..=359 => input.throttle = 1.0,
        360..=599 => input.brake = 1.0,
        600..=959 => {
            input.throttle = 0.7;
            input.steering = 0.6;
        }
        960..=1199 => input.handbrake = true,
        1200..=1559 => input.brake = 1.0,
        _ => {}
    }
    input
}

/// Admit at most twelve 120 Hz steps after an event-loop delay. Discarded wall
/// time is telemetry, never a larger physics timestep or an unbounded catch-up.
fn bounded_frame_time(elapsed: f64) -> (f64, f64) {
    let admitted = elapsed.clamp(0.0, 0.1);
    (admitted, (elapsed - admitted).max(0.0))
}

/// Run a simulation with WASD/arrows, Q/E shifts, Space handbrake, R reset, F12/P capture and Esc quit.
/// Focus loss clears held keys and queued shifts and pauses simulation. Scripted mode ignores focus and runs
/// 13 seconds of deterministic controls followed by reset, recording captures and telemetry.
pub fn run_driving<D: Driver>(
    scene: Scene,
    options: Options,
    mut driver: D,
    scripted: bool,
) -> Result<()> {
    nfsmw_render::validate_scene_options(&scene, &options)?;
    if options.width == 0 || options.height == 0 {
        return Err("window dimensions must be positive".into());
    }
    if scripted && options.capture_dir.is_none() {
        return Err("scripted driving requires capture_dir".into());
    }
    validate_driving_frame(&driver.frame(), scene.meshes.len())?;
    driver.presentation_started();
    if let Some(path) = &options.capture_dir {
        fs::create_dir_all(path)?;
    }
    let mut telemetry = options
        .capture_dir
        .as_ref()
        .map(|p| fs::File::create(p.join("driving-telemetry.log")))
        .transpose()?;
    if let Some(log) = &mut telemetry {
        writeln!(log,"Independent Rust simulation. Scripted inputs are not OS input or evidence of native physics equivalence.")?;
    }
    let event_loop = EventLoop::new()?;
    let window = Arc::new(
        WindowBuilder::new()
            .with_title(&options.title)
            .with_inner_size(PhysicalSize::new(options.width, options.height))
            .build(&event_loop)?,
    );
    let mut renderer = pollster::block_on(Renderer::new(window.clone(), scene, &options))?;
    println!("GPU: {}", renderer.adapter_name());
    // Driving profile fitted to the supplied 16:9 reference. Keep M1/M2 at 45°.
    renderer.set_default_fov(50.);
    renderer.set_hud(driver.hud_assets())?;
    renderer.scene_updates(driver.take_scene_updates())?;
    {
        let _span = profile::span("startup.drain_stream_uploads");
        while renderer.has_pending_uploads() {
            let completed = renderer.pump_stream_uploads()?;
            if !completed.is_empty() {
                driver.sectors_ready(&completed);
                renderer.scene_updates(driver.residency_scene_updates())?;
            }
        }
    }
    renderer.driving_frame(&driver.frame())?;
    renderer.hud_frame(driver.hud_frame());
    let errors = Arc::new(Mutex::new(None::<String>));
    let final_errors = errors.clone();
    let mut held = HeldDrivingKeys::default();
    let mut focused = window.has_focus();
    let mut visible = true;
    let mut last = std::time::Instant::now();
    let mut accumulator = 0.0f64;
    let mut step = 0u64;
    let mut captures = 0u32;
    let mut first_frame = true;
    let profile_frames = std::env::var("NFS_MW_PROFILE_FRAMES")
        .ok()
        .and_then(|v| v.parse::<u64>().ok());
    let profile_input = std::env::var("NFS_MW_PROFILE_INPUT").ok();
    driver.presentation_paused(!(scripted || profile_input.is_some() || focused && visible));
    let mut frame_number = 0u64;
    const DT: f64 = 1.0 / 120.0;
    event_loop.run(move |event,target| {
        target.set_control_flow(if (focused && visible) || scripted || profile_input.is_some() { ControlFlow::Poll } else { ControlFlow::Wait });
        let result = (|| -> Result<()> {
            match event {
                Event::WindowEvent {window_id,event} if window_id == window.id() => match event {
                    WindowEvent::CloseRequested => target.exit(),
                    WindowEvent::Resized(size) => { visible = size.width > 0 && size.height > 0; renderer.resize(size); driver.presentation_paused(!(scripted || profile_input.is_some() || focused && visible)); last=std::time::Instant::now(); accumulator=0.0; window.request_redraw(); }
                    WindowEvent::Focused(value) => { focused=value; held.clear(); driver.presentation_paused(!(scripted || profile_input.is_some() || focused && visible)); accumulator=0.0; last=std::time::Instant::now(); window.request_redraw(); }
                    WindowEvent::KeyboardInput {event,..} => if let PhysicalKey::Code(code)=event.physical_key {
                        held.key_event(code,event.state,event.repeat);
                        if event.state == ElementState::Pressed && !event.repeat {
                            match code {
                                KeyCode::Escape => target.exit(),
                                KeyCode::KeyR => { driver.reset(); held.clear(); accumulator=0.0; last=std::time::Instant::now(); renderer.scene_updates(driver.take_scene_updates())?; renderer.driving_frame(&driver.frame())?; renderer.hud_frame(driver.hud_frame()); }
                                KeyCode::F12 | KeyCode::KeyP => if let Some(path)=&options.capture_dir { captures+=1; let label=format!("manual-{captures:03}"); renderer.scene_updates(driver.take_scene_updates())?; renderer.driving_frame(&driver.frame())?; renderer.hud_frame(driver.hud_frame()); renderer.capture(path,&label)?; fs::write(path.join(format!("{label}-vehicle.txt")),driver.telemetry())?; },
                                _ => {},
                            }
                        }
                    },
                    WindowEvent::RedrawRequested => {
                        let now=std::time::Instant::now();
                        let gap_ms=(now-last).as_secs_f64()*1000.0;
                        let mut dropped_ms=0.0;
                        if !first_frame {
                            if scripted { accumulator=DT*4.0; }
                            else if (focused && visible) || profile_input.is_some() { let (admitted,dropped)=bounded_frame_time((now-last).as_secs_f64()); dropped_ms=dropped*1000.0; accumulator+=admitted; }
                        }
                        last=now;
                        let mut steps=0;
                        let physics_span=profile::span("frame.physics");
                        while accumulator+1e-10>=DT && steps<12 {
                            let input = if scripted || profile_input.as_deref() == Some("scripted") {
                                scripted_input(step)
                            } else if profile_input.as_deref() == Some("stress") {
                                scripted_input(step % 1560)
                            } else if profile_input.as_deref() == Some("idle") {
                                DrivingInput::default()
                            } else {
                                held.input()
                            };
                            driver.step(input,DT as f32); step+=1; steps+=1; accumulator=(accumulator-DT).max(0.0);
                            if let Some(log)=&mut telemetry { let _span=profile::span("telemetry.write"); writeln!(log,"step={step} t={:.6} input={input:?} {}",step as f64*DT,driver.telemetry())?; }
                        }
                        drop(physics_span);
                        if steps==12 { dropped_ms+=accumulator*1000.0; accumulator=0.0; }
                        { let _span=profile::span("frame.scene_updates"); renderer.scene_updates(driver.take_scene_updates())?; }
                        let completed = renderer.pump_stream_uploads()?;
                        if !completed.is_empty() {
                            driver.sectors_ready(&completed);
                            renderer.scene_updates(driver.residency_scene_updates())?;
                        }
                        // Original663d30 ->642e60 ->64a680 updates the camera
                        // once with scheduler duration after the physics batch.
                        // Use admitted simulated duration, not wall time/stalls.
                        let visual_dt = steps as f32 * DT as f32;
                        if !first_frame { driver.update_visuals(visual_dt); }
                        let frame={ let _span=profile::span("frame.driver_frame"); driver.frame() };
                        { let _span=profile::span("frame.driving_upload"); renderer.driving_frame(&frame)?; renderer.hud_frame(driver.hud_frame()); }
                        window.set_title(&format!("{} | {:.0} km/h | WASD/arrows · Q/E shifts · Space handbrake · R reset · F12 capture | {}{}",options.title,frame.speed_kmh,driver.status(),if !focused&&!scripted {" | PAUSED"} else {""}));
                        match renderer.render() {
                            Ok(()) => driver.rendered_props(&renderer.rendered_props()),
                            Err(wgpu::SurfaceError::Lost|wgpu::SurfaceError::Outdated)=>renderer.resize(window.inner_size()),
                            Err(wgpu::SurfaceError::Timeout)=>{},
                            Err(wgpu::SurfaceError::OutOfMemory)=>return Err("GPU out of memory".into()),
                        }
                        if scripted {
                            let label=match step {0=>Some("01-initial"),360=>Some("02-accelerate"),600=>Some("03-brake"),960=>Some("04-steer"),1200=>Some("05-handbrake"),1560=>Some("06-reverse"),_=>None};
                            if let Some(label)=label { let path=options.capture_dir.as_ref().unwrap(); renderer.capture(path,label)?; fs::write(path.join(format!("{label}-vehicle.txt")),driver.telemetry())?; }
                            if step>=1560 { driver.reset(); renderer.scene_updates(driver.take_scene_updates())?; renderer.driving_frame(&driver.frame())?; renderer.hud_frame(driver.hud_frame()); renderer.render().map_err(|e|format!("reset render: {e}"))?; let path=options.capture_dir.as_ref().unwrap(); renderer.capture(path,"07-reset")?; fs::write(path.join("07-reset-vehicle.txt"),driver.telemetry())?; target.exit(); }
                        }
                        profile::frame(now.elapsed().as_secs_f64()*1000.0,gap_ms,steps,dropped_ms);
                        frame_number+=1;
                        if profile_frames.is_some_and(|limit| frame_number>=limit) { target.exit(); }
                        first_frame=false;
                    },
                    _=>{},
                },
                Event::AboutToWait if (focused && visible) || scripted || profile_input.is_some() => window.request_redraw(),
                Event::Resumed=>window.request_redraw(),
                _=>{},
            }
            Ok(())
        })();
        if let Err(error)=result { *errors.lock().expect("error lock")=Some(error.to_string()); target.exit(); }
    })?;
    profile::flush();
    if let Some(error) = final_errors.lock().expect("error lock").take() {
        return Err(error.into());
    }
    Ok(())
}
