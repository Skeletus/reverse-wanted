//! Standalone driving host. Only gameplay consumes the fixed-step clock.
#[cfg(windows)]
mod gamepad;
#[cfg(windows)]
pub use gamepad::Controller;
#[cfg(not(windows))]
#[derive(Default)]
pub struct Controller;

#[cfg(not(windows))]
impl Controller {
    pub fn poll(&mut self, _: Instant) -> Option<Button> { None }
    pub fn configure(&mut self, _: f32, _: f32, _: bool, _: bool) {}
    pub fn clear(&mut self) {}
    pub fn consume_back(&mut self) {}
    pub fn driving(&mut self, input: DrivingInput, _: bool) -> DrivingInput { input }
    pub fn rumble(&mut self, _: f32, _: bool) {}
}
mod loading;
mod pause;

pub use loading::{run_loading, Loading};
use loading::{Launch, Startup};
use nfsmw_render::{
    menu::{Action, Command},
    profile, validate_driving_frame, Driver, DrivingInput, Options, Renderer, Result, Scene,
};
use std::{
    fs,
    io::Write,
    path::Path,
    sync::{Arc, Mutex},
    time::Instant,
};
use winit::{
    dpi::PhysicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowBuilder},
};

pub enum Button {
    Start,
    Navigate(Action),
}

fn present(
    result: std::result::Result<(), wgpu::SurfaceError>,
    renderer: &mut Renderer,
    window: &Window,
) -> Result<()> {
    match result {
        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
            renderer.resize(window.inner_size())
        }
        Err(wgpu::SurfaceError::OutOfMemory) => return Err("GPU out of memory".into()),
        Ok(()) | Err(wgpu::SurfaceError::Timeout) => {}
    }
    Ok(())
}

fn pump(renderer: &mut Renderer, driver: &mut impl Driver) -> Result<()> {
    let completed = renderer.pump_stream_uploads()?;
    if !completed.is_empty() {
        driver.sectors_ready(&completed);
        renderer.scene_updates(driver.residency_scene_updates())?;
    }
    Ok(())
}

fn refresh(renderer: &mut Renderer, driver: &mut impl Driver) -> Result<()> {
    renderer.scene_updates(driver.take_scene_updates())?;
    renderer.driving_frame(&driver.frame())?;
    renderer.hud_frame(driver.hud_frame());
    Ok(())
}

fn checkpoint(renderer: &Renderer, driver: &impl Driver, path: &Path, label: &str) -> Result<()> {
    renderer.capture(path, label)?;
    fs::write(
        path.join(format!("{label}-vehicle.txt")),
        driver.telemetry(),
    )?;
    Ok(())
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

/// Run a simulation with WASD/arrows, Q/E shifts, J/K/L look-around, Space handbrake, R reset, F12/P capture and Esc pause.
/// Focus loss clears held keys and queued shifts and pauses simulation. Scripted mode ignores focus and runs
/// 13 seconds of deterministic controls followed by reset, recording captures and telemetry.
pub fn run_driving<D: Driver>(
    scene: Scene,
    options: Options,
    driver: D,
    scripted: bool,
) -> Result<()> {
    nfsmw_render::validate_scene_options(&scene, &options)?;
    validate_driving_frame(&driver.frame(), scene.meshes.len())?;
    run(options, scripted, Launch::Prepared(scene, Box::new(driver)))
}

fn run<D: Driver>(options: Options, scripted: bool, source: Launch<D>) -> Result<()> {
    if options.width == 0 || options.height == 0 {
        return Err("window dimensions must be positive".into());
    }
    if scripted && options.capture_dir.is_none() {
        return Err("scripted driving requires capture_dir".into());
    }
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
    let profile_frames = std::env::var("NFS_MW_PROFILE_FRAMES")
        .ok()
        .and_then(|v| v.parse::<u64>().ok());
    let profile_input = std::env::var("NFS_MW_PROFILE_INPUT").ok();
    let automated = scripted || profile_input.is_some();
    let benchmark = automated || profile_frames.is_some();
    let (mut renderer, mut startup) = Startup::new(source, window.clone(), &options, benchmark)?;
    println!("GPU: {}", renderer.adapter_name());
    let mut loaded: Option<Box<D>> = None;
    let errors = Arc::new(Mutex::new(None::<String>));
    let final_errors = errors.clone();
    let mut pause = pause::Pause::default();
    #[cfg(windows)]
    let mut controller = gamepad::Controller::default();
    let mut focused = window.has_focus();
    let mut size = window.inner_size();
    let mut last = Instant::now();
    let mut accumulator = 0.0f64;
    let mut step = 0u64;
    let mut captures = 0u32;
    let mut first_frame = true;
    let mut frame_number = 0u64;
    const DT: f64 = 1.0 / 120.0;
    event_loop.run(move |event, target| {
        let visible = size.width > 0 && size.height > 0;
        let running = automated || focused && visible;
        let redraw = running || (visible && loaded.is_none());
        target.set_control_flow(if redraw { ControlFlow::Poll } else { ControlFlow::Wait });
        let result = (|| -> Result<()> {
            let event = match event {
                Event::WindowEvent { window_id, event } if window_id == window.id() => event,
                Event::AboutToWait | Event::Resumed if redraw => {
                    window.request_redraw();
                    return Ok(());
                }
                _ => return Ok(()),
            };
            if matches!(event, WindowEvent::CloseRequested) {
                target.exit();
                return Ok(());
            }
            if matches!(event, WindowEvent::Resized(_) | WindowEvent::Focused(_)) {
                if let WindowEvent::Resized(new_size) = event {
                    size = new_size;
                    renderer.resize(size);
                } else if let WindowEvent::Focused(value) = event {
                    focused = value;
                    pause.held.clear();
                    #[cfg(windows)]
                    if focused && !benchmark {
                        // A controller press made in another window is not a
                        // fresh menu action when regaining keyboard focus.
                        let _ = controller.poll(Instant::now());
                    }
                }
                let active = automated || (focused && size.width > 0 && size.height > 0);
                if let Some(driver) = loaded.as_mut() {
                    driver.presentation_paused(!active || pause.active());
                }
                last = Instant::now();
                if !pause.active() {
                    accumulator = 0.;
                }
                window.request_redraw();
                return Ok(());
            }
            if loaded.is_none() {
                if !matches!(event, WindowEvent::RedrawRequested) || !redraw {
                    return Ok(());
                }
                let Some(mut driver) = startup.poll(&mut renderer, &window, &options, benchmark)? else {
                    return Ok(());
                };
                driver.presentation_paused(!running);
                loaded = Some(driver);
                if !running {
                    // Loading can finish in the background. Replace the last
                    // progress frame without ticking an unfocused simulation.
                    present(renderer.render(), &mut renderer, &window)?;
                }
                last = Instant::now();
            }
            if !running {
                return Ok(());
            }
            let driver = loaded.as_deref_mut().expect("completed startup");
            if !matches!(event, WindowEvent::RedrawRequested) {
                if !automated && pause.input(driver, &event, size.into()) == Command::Quit {
                    target.exit();
                }
                if let WindowEvent::KeyboardInput { event, is_synthetic: false, .. } = event {
                    if event.state.is_pressed() && !event.repeat {
                        match event.physical_key {
                            PhysicalKey::Code(KeyCode::Escape) if automated => target.exit(),
                            PhysicalKey::Code(KeyCode::KeyC) if !pause.active() => {
                                driver.toggle_chase_camera();
                            }
                            PhysicalKey::Code(KeyCode::KeyR) if !pause.active() => {
                                driver.reset();
                                pause.held.clear();
                                accumulator = 0.;
                                last = Instant::now();
                                refresh(&mut renderer, driver)?;
                            }
                            PhysicalKey::Code(KeyCode::F12 | KeyCode::KeyP) => if let Some(path) = &options.capture_dir {
                                captures += 1;
                                let label = format!("manual-{captures:03}");
                                if pause.active() {
                                    renderer.capture_studio(pause.screen(), &path.join(format!("{label}.png")))?;
                                    fs::write(path.join(format!("{label}-vehicle.txt")), driver.telemetry())?;
                                } else {
                                    refresh(&mut renderer, driver)?;
                                    checkpoint(&renderer, driver, path, &label)?;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                return Ok(());
            }
            let now = Instant::now();
            #[cfg(windows)]
            if !benchmark {
                if let Some(button) = controller.poll(now) {
                    if pause.button(driver, button, true) == Command::Quit {
                        target.exit();
                        return Ok(());
                    }
                }
            }
            if pause.active() {
                if pause.opening() {
                    window.set_title(&format!("{} | Paused", options.title));
                }
                let result = pause.render((now - last).as_secs_f32(), &mut renderer, driver);
                present(result, &mut renderer, &window)?;
                // Preserve any sub-tick remainder. No studio time (even a
                // slow final present) contributes to the next gameplay tick.
                last = if pause.active() { now } else { Instant::now() };
                return Ok(());
            }
            let gap = (now - last).as_secs_f64();
            let mut dropped_ms = 0.;
            if !first_frame {
                if scripted {
                    accumulator = DT * 4.;
                } else {
                    let (admitted, dropped) = bounded_frame_time(gap);
                    dropped_ms = dropped * 1000.;
                    accumulator += admitted;
                }
            }
            last = now;
            let mut steps = 0;
            let physics_span = profile::span("frame.physics");
            while accumulator + 1e-10 >= DT && steps < 12 {
                let input = if scripted || profile_input.as_deref() == Some("scripted") {
                    scripted_input(step)
                } else if profile_input.as_deref() == Some("stress") {
                    scripted_input(step % 1560)
                } else if profile_input.as_deref() == Some("idle") {
                    DrivingInput::default()
                } else {
                    pause.held.driving(true)
                };
                driver.step(input, DT as f32);
                step += 1;
                steps += 1;
                accumulator = (accumulator - DT).max(0.);
                if let Some(log) = &mut telemetry {
                    let _span = profile::span("telemetry.write");
                    writeln!(log, "step={step} t={:.6} input={input:?} {}", step as f64 * DT, driver.telemetry())?;
                }
            }
            drop(physics_span);
            if steps == 12 {
                dropped_ms += accumulator * 1000.;
                accumulator = 0.;
            }
            {
                let _span = profile::span("frame.scene_updates");
                renderer.scene_updates(driver.take_scene_updates())?;
            }
            pump(&mut renderer, driver)?;
            // Original663d30 ->642e60 ->64a680 updates the camera
            // once with scheduler duration after the physics batch.
            // Use admitted simulated duration, not wall time/stalls.
            if !first_frame {
                driver.present_interpolated(steps as f32 * DT as f32, (accumulator / DT) as f32);
            }
            let frame = {
                let _span = profile::span("frame.driver_frame");
                driver.frame()
            };
            {
                let _span = profile::span("frame.driving_upload");
                renderer.driving_frame(&frame)?;
                renderer.hud_frame(driver.hud_frame());
            }
            window.set_title(&format!(
                "{} | {:.0} km/h | WASD/arrows · Q/E shifts · J/K/L look · Space handbrake · R reset · Esc pause · F12 capture | {}",
                options.title, frame.speed_kmh, driver.status()
            ));
            let result = renderer.render();
            if result.is_ok() {
                driver.weather_audio(renderer.weather_sample());
                driver.rendered_props(&renderer.rendered_props());
            }
            present(result, &mut renderer, &window)?;
            if scripted {
                let path = options.capture_dir.as_deref().expect("scripted capture path");
                let label = match step {
                    0 => Some("01-initial"),
                    360 => Some("02-accelerate"),
                    600 => Some("03-brake"),
                    960 => Some("04-steer"),
                    1200 => Some("05-handbrake"),
                    1560 => Some("06-reverse"),
                    _ => None,
                };
                if let Some(label) = label {
                    checkpoint(&renderer, driver, path, label)?;
                }
                if step >= 1560 {
                    driver.reset();
                    refresh(&mut renderer, driver)?;
                    renderer.render().map_err(|e| format!("reset render: {e}"))?;
                    checkpoint(&renderer, driver, path, "07-reset")?;
                    target.exit();
                }
            }
            profile::frame(now.elapsed().as_secs_f64() * 1000., gap * 1000., steps, dropped_ms);
            frame_number += 1;
            if profile_frames.is_some_and(|limit| frame_number >= limit) {
                target.exit();
            }
            first_frame = false;
            Ok(())
        })();
        if let Err(error) = result {
            *errors.lock().expect("error lock") = Some(error.to_string());
            target.exit();
        }
    })?;
    profile::flush();
    if let Some(error) = final_errors.lock().expect("error lock").take() {
        return Err(error.into());
    }
    Ok(())
}
