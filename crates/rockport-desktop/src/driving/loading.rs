use super::{present, pump, run, Driver, Options, Renderer, Result, Scene};
use nfsmw_render::{
    menu::{loading_offset, Screen},
    profile, validate_driving_frame, validate_scene_options,
};
use std::{
    sync::{mpsc, Arc},
    thread,
    time::{Duration, Instant, SystemTime},
};
use winit::window::Window;

const GRAPHICS_JOBS: usize = 3; // World pipelines, initial scene, streamed sectors.

pub(super) enum Update {
    Car(Scene),
    Stage(usize, usize, &'static str),
}

/// Producer used only by the asset worker. A closed window cancels the next
/// report, so expensive remaining stages can be skipped.
pub struct Loading(mpsc::Sender<Update>);
impl Loading {
    pub fn preview(&self, scene: Scene) -> Result<()> {
        self.0
            .send(Update::Car(scene))
            .map_err(|_| "window closed".into())
    }
    pub fn progress(&self, completed: u32, total: u32, stage: &'static str) -> Result<()> {
        self.0
            .send(Update::Stage(completed as usize, total as usize, stage))
            .map_err(|_| "window closed".into())
    }
}

/// Prepare assets alongside device creation. Driver state that cannot be
/// transferred between threads is finalized on the window thread.
pub fn run_loading<P: Send + 'static, D: Driver>(
    options: Options,
    worker: impl FnOnce(Loading) -> Result<(Scene, P)> + Send + 'static,
    finish: impl FnOnce(P) -> Result<D> + 'static,
) -> Result<()> {
    let (sender, updates) = mpsc::channel();
    let handle = thread::Builder::new()
        .name("rockport-loading".into())
        .spawn(move || {
            // Retain a sender until the worker returns even when its final
            // operation no longer needs the progress reporter.
            let result = worker(Loading(sender.clone())).map_err(|error| error.to_string());
            drop(sender);
            result
        })?;
    let complete = move || {
        let (scene, prepared) = handle.join().map_err(|_| "asset worker panicked")??;
        Ok((scene, Box::new(finish(prepared)?)))
    };
    run(
        options,
        false,
        Launch::Worker {
            updates,
            complete: Box::new(complete),
        },
    )
}

type Complete<D> = Box<dyn FnOnce() -> Result<(Scene, Box<D>)>>;

pub(super) enum Launch<D> {
    Prepared(Scene, Box<D>),
    Worker {
        updates: mpsc::Receiver<Update>,
        complete: Complete<D>,
    },
}

pub(super) struct Startup<D> {
    job: Option<(mpsc::Receiver<Update>, Complete<D>)>,
    uploading: Option<Box<D>>,
    driver: Option<Box<D>>,
    stage: (usize, usize, &'static str),
    started: Option<Instant>,
    shot_offset: f32,
    sectors: usize,
}

impl<D: Driver> Startup<D> {
    pub fn new(
        source: Launch<D>,
        window: Arc<Window>,
        options: &Options,
        benchmark: bool,
    ) -> Result<(Renderer, Self)> {
        // A fast load can finish within one shot. Rotate the opening angle
        // across launches, starting just past the black dip between cuts.
        let seed = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default();
        let mut startup = Self {
            job: None,
            uploading: None,
            driver: None,
            stage: (0, 0, "Preparing vehicle"),
            started: None,
            shot_offset: loading_offset(seed.as_millis() as u64),
            sectors: 0,
        };
        let renderer = match source {
            Launch::Prepared(scene, mut driver)
                if !benchmark && !driver.player_meshes().is_empty() =>
            {
                // Project preflight already assembled the car and applied the
                // suspension reference. Show that exact build during GPU work.
                driver.presentation_paused(true);
                let parts = scene
                    .meshes
                    .get(driver.player_meshes())
                    .ok_or("invalid project player mesh range")?;
                let mut renderer = pollster::block_on(Renderer::new_loading(window, options))?;
                renderer.replace_scene(Scene {
                    meshes: parts.to_vec(),
                })?;
                renderer.set_studio_car(0..parts.len())?;
                renderer.set_studio_suspension(driver.player_suspension_rest());
                renderer.start_scene_upload(scene)?;
                startup.uploading = Some(driver);
                startup.stage = (0, GRAPHICS_JOBS, "Preparing graphics");
                renderer
            }
            Launch::Prepared(scene, driver) => {
                let mut renderer = pollster::block_on(Renderer::new(window, scene, options))?;
                startup.install(&mut renderer, driver)?;
                renderer
            }
            Launch::Worker { updates, complete } => {
                startup.job = Some((updates, complete));
                pollster::block_on(Renderer::new_loading(window, options))?
            }
        };
        Ok((renderer, startup))
    }

    fn install(&mut self, renderer: &mut Renderer, mut driver: Box<D>) -> Result<()> {
        driver.presentation_started();
        driver.presentation_paused(true);
        renderer.set_default_fov(50.);
        renderer.set_studio_car(driver.player_meshes())?;
        renderer.set_studio_suspension(driver.player_suspension_rest());
        renderer.set_hud(driver.hud_assets())?;
        renderer.scene_updates(driver.take_scene_updates())?;
        self.sectors = renderer.pending_upload_count();
        self.driver = Some(driver);
        Ok(())
    }

    fn draw(
        &mut self,
        renderer: &mut Renderer,
        window: &Window,
        (done, total, label): (usize, usize, &str),
    ) -> Result<()> {
        let screen = Screen::Loading {
            done,
            total,
            label,
            time: self.shot_offset + self.started.map_or(0., |time| time.elapsed().as_secs_f32()),
        };
        let result = renderer.render_studio(screen, 1.);
        if profile::enabled() {
            profile::event("startup.studio", format!("{done}/{total} {label}"));
        }
        if result.is_ok() {
            // Neither device initialization nor first-use shader compilation
            // should consume the opening camera move.
            self.started.get_or_insert_with(Instant::now);
        }
        present(result, renderer, window)
    }

    /// Only yield for real pending work. Pump multiple existing upload chunks
    /// per redraw so an 8-mesh chunk never incurs a whole vsync by itself.
    pub fn poll(
        &mut self,
        renderer: &mut Renderer,
        window: &Window,
        options: &Options,
        automated: bool,
    ) -> Result<Option<Box<D>>> {
        if let Some((updates, _)) = &self.job {
            let graphics = renderer.world_ready()?;
            loop {
                match updates.try_recv() {
                    Ok(Update::Car(scene)) => {
                        let count = scene.meshes.len();
                        renderer.replace_scene(scene)?;
                        renderer.set_studio_car(0..count)?;
                    }
                    // Count GPU pipeline preparation, scene installation and
                    // initial sector uploads separately from the asset jobs.
                    Ok(Update::Stage(done, total, label)) => {
                        self.stage = (done, total + GRAPHICS_JOBS, label)
                    }
                    Err(mpsc::TryRecvError::Empty) => {
                        let (done, total, label) = self.stage;
                        self.draw(
                            renderer,
                            window,
                            (done + usize::from(graphics), total, label),
                        )?;
                        return Ok(None);
                    }
                    Err(mpsc::TryRecvError::Disconnected) => break,
                }
            }
            let (_, complete) = self.job.take().unwrap();
            let (scene, driver) = complete()?;
            validate_scene_options(&scene, options)?;
            validate_driving_frame(&driver.frame(), scene.meshes.len())?;
            renderer.start_scene_upload(scene)?;
            self.uploading = Some(driver);
        }
        // The scene, HUD and sectors only need the shared device and layouts.
        // They can finish before the world shaders on a cold launch.
        let graphics = renderer.world_ready()?;
        if self.uploading.is_some() {
            if !renderer.poll_scene_upload()? {
                let (done, total, _) = self.stage;
                self.draw(
                    renderer,
                    window,
                    (done + usize::from(graphics), total, "Preparing graphics"),
                )?;
                return Ok(None);
            }
            let driver = self.uploading.take().unwrap();
            self.install(renderer, driver)?;
        }
        let span = profile::span("startup.drain_stream_uploads");
        let batch = Instant::now();
        let driver = self.driver.as_deref_mut().expect("installed driver");
        while renderer.has_pending_uploads() {
            pump(renderer, driver)?;
            if !automated
                && batch.elapsed() >= Duration::from_millis(10)
                && renderer.has_pending_uploads()
            {
                let pending = renderer.pending_upload_count();
                let (done, total) = upload_progress(self.stage.1, self.sectors, pending, graphics);
                drop(span);
                self.draw(renderer, window, (done, total, "Uploading sectors"))?;
                return Ok(None);
            }
        }
        drop(span);
        if !graphics {
            let total = self.stage.1;
            self.draw(
                renderer,
                window,
                (total.saturating_sub(1), total, "World materials"),
            )?;
            return Ok(None);
        }
        renderer.driving_frame(&driver.frame())?;
        renderer.hud_frame(driver.hud_frame());
        Ok(self.driver.take())
    }
}

// Each resident sector earns a fraction of one job. Prebuilt sessions
// have no CPU progress reports, so their whole bar measures sector readiness.
fn upload_progress(jobs: usize, sectors: usize, pending: usize, graphics: bool) -> (usize, usize) {
    let total = jobs.max(1) * sectors;
    let remaining = pending + if graphics { 0 } else { sectors };
    (total.saturating_sub(remaining), total)
}

#[test]
fn progress_tracks_completed_stages_and_real_uploads() {
    let total = 9 + GRAPHICS_JOBS;
    assert_eq!(upload_progress(total, 4, 4, false), (40, 48));
    assert_eq!(upload_progress(total, 4, 0, false), (44, 48));
    assert_eq!(upload_progress(total, 4, 4, true), (44, 48));
    assert_eq!(upload_progress(total, 4, 2, true), (46, 48));
    assert_eq!(upload_progress(total, 4, 0, true), (48, 48));
    assert_eq!(upload_progress(0, 4, 2, true), (2, 4));
}
