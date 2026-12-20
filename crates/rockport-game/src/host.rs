use super::*;
use egui::{pos2, vec2, Pos2, Rect};
use nfsmw_render::Result;
use winit::{
    dpi::PhysicalSize,
    event::{ElementState, Event, MouseButton, MouseScrollDelta, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    keyboard::PhysicalKey,
    window::WindowBuilder,
};

struct Host {
    g: Game,
    r: Renderer,
    ctx: egui::Context,
    skin: ui::Skin,
    overlay: egui_wgpu::Renderer,
    loader: garage::Loader,
    shown: Option<Preview>,
    world: bool,
    cursor: Pos2,
    drag: Option<Pos2>,
    last: Instant,
    #[cfg(debug_assertions)]
    tour: Option<tour::Tour>,
}
fn scale(size: PhysicalSize<u32>) -> f32 {
    (size.width as f32 / 1280.)
        .min(size.height as f32 / 720.)
        .max(0.1)
}
fn screen(size: PhysicalSize<u32>) -> Rect {
    Rect::from_min_size(
        Pos2::ZERO,
        vec2(size.width as f32, size.height as f32) / scale(size),
    )
}
pub fn run() -> Result<()> {
    #[cfg(feature = "standalone")]
    let root = std::env::current_dir()?.join("data");
    #[cfg(not(feature = "standalone"))]
    let root = {
        let mut args = std::env::args_os().skip(1);
        args
        .find(|a| a == "--game-root")
        .and_then(|_| args.next())
        .or_else(|| std::env::var_os("NFS_MW_ROOT"))
        .or_else(|| std::env::var_os("NFSMW_GAME_ROOT"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\NFS MW 2005"))
    };
    #[cfg(debug_assertions)]
    let tour = tour::Tour::load()?;
    #[cfg(debug_assertions)]
    let visible = tour.as_ref().is_none_or(|t| t.present);
    #[cfg(not(debug_assertions))]
    let visible = true;
    let events = EventLoop::new()?;
    let window = Arc::new(
        WindowBuilder::new()
            .with_title("Rockport")
            .with_visible(visible)
            .with_inner_size(PhysicalSize::new(1280, 720))
            .build(&events)?,
    );
    let options = nfsmw_render::Options {
        weather_root: Some(root.clone()),
        // new_loading starts with a one-metre placeholder. Its bounds must
        // never determine the near/far planes of the driving camera.
        camera_limits: Some(nfsmw_render::CameraLimits {
            near: 0.05,
            far: 1500.,
            min_distance: 0.1,
            max_distance: 2000.,
        }),
        ..Default::default()
    };
    let r = pollster::block_on(Renderer::new_loading(window.clone(), &options))?;
    let ctx = egui::Context::default();
    let skin = ui::Skin::new(&ctx, &root);
    let overlay = egui_wgpu::Renderer::new(r.device(), r.format(), None, 1);
    let mut g = Game::new(root.clone())?;
    match atlas::Atlas::load(&root, &ctx) {
        Ok(map) => g.map = Some(map),
        Err(e) => g.toast(format!("Map unavailable   /   {e}")),
    }
    let mut h = Host {
        g,
        r,
        ctx,
        skin,
        overlay,
        loader: garage::Loader::new(root),
        shown: None,
        world: false,
        cursor: Pos2::ZERO,
        drag: None,
        last: Instant::now(),
        #[cfg(debug_assertions)]
        tour,
    };
    // Invisible Win32 windows are not guaranteed to receive WM_PAINT.
    #[cfg(debug_assertions)]
    if !visible {
        eprintln!("Validating on {}", h.r.adapter_name());
        while !h.g.exit {
            h.frame(&window)?;
        }
        return Ok(());
    }
    let mut next = Instant::now();
    let error = std::rc::Rc::new(std::cell::RefCell::new(None));
    let failure = error.clone();
    events.run(move |event, el| {
        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested if h.g.unsaved => {
                    h.g.ask("Discard this unsaved result and exit?", Cmd::Quit);
                }
                WindowEvent::CloseRequested => h.g.exit = true,
                WindowEvent::Focused(focus) if visible => {
                    h.g.focused = focus;
                    h.g.clear();
                    h.drag = None;
                    if !focus {
                        h.g.pause();
                        h.g.settings.music(false);
                    }
                }
                WindowEvent::Resized(size) if size.width > 0 && size.height > 0 => {
                    h.r.resize(size);
                    h.skin.targets.clear();
                }
                WindowEvent::KeyboardInput {
                    event,
                    is_synthetic: false,
                    ..
                } => {
                    if let PhysicalKey::Code(k) = event.physical_key {
                        h.g.key(
                            k,
                            event.text.as_deref(),
                            event.state == ElementState::Pressed,
                            event.repeat,
                        );
                    }
                }
                WindowEvent::CursorMoved { position, .. } => {
                    let p = pos2(position.x as f32, position.y as f32) / scale(window.inner_size());
                    if let Some(from) = h.drag {
                        if let Some(map) = &mut h.g.map {
                            let side = map.bounds(screen(window.inner_size())).width();
                            map.pan((from - p) * map.zoom / side);
                        }
                        h.drag = Some(p);
                    } else if p != h.cursor {
                        h.pointer(p, false, screen(window.inner_size()));
                    }
                    h.cursor = p;
                }
                WindowEvent::MouseInput { state, button, .. } if h.g.focused => {
                    if state == ElementState::Released {
                        h.drag = None
                    } else if button == MouseButton::Right
                        && !h.g.media.phone_pointer(h.cursor, false)
                    {
                        h.g.nav(Nav::Back)
                    } else if button == MouseButton::Left {
                        h.pointer(h.cursor, true, screen(window.inner_size()));
                    }
                }
                WindowEvent::MouseWheel { delta, .. }
                    if h.g.focused
                        && !h.g.media.screening()
                        && !h.g.media.phone_pointer(h.cursor, false)
                        && h.g.dialog.is_none()
                        && h.g.page != Page::Drive =>
                {
                    let d = match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.,
                    };
                    if h.g.page == Page::Map {
                        if let Some(m) = &mut h.g.map {
                            m.scale(d.clamp(-3., 3.));
                        }
                    } else {
                        h.g.nav(if d > 0. { Nav::Up } else { Nav::Down });
                    }
                }
                WindowEvent::RedrawRequested => {
                    let now = Instant::now();
                    if window.inner_size().width > 0 && window.inner_size().height > 0 {
                        if let Err(e) = h.frame(&window) {
                            *failure.borrow_mut() = Some(e);
                            h.g.exit = true;
                        }
                    }
                    let show_pointer =
                        h.g.page != Page::Drive || h.g.media.call_active() || h.g.media.screening();
                    window.set_cursor_visible(show_pointer && !h.g.gamepad);
                    let interval = if !visible {
                        Duration::ZERO
                    } else if !h.g.focused {
                        Duration::from_millis(80)
                    } else {
                        h.g.settings.frame_interval().unwrap_or_default()
                    };
                    // Preserve the deadline through small timer overshoots. Reset
                    // after stalls, focus changes or switching the frame cap.
                    next = if next <= now && now - next < interval / 4 {
                        next + interval
                    } else {
                        now + interval
                    };
                }
                _ => (),
            },
            Event::AboutToWait => {
                // Short WaitUntil deadlines on Win32 can cost an extra timer
                // tick. Use the standard library's high-resolution sleep for
                // the final active frame interval. Keep idle windows event driven.
                let remaining = next.saturating_duration_since(Instant::now());
                if cfg!(windows) && h.g.focused && remaining <= Duration::from_millis(18) {
                    if !remaining.is_zero() {
                        std::thread::sleep(remaining);
                    }
                    window.request_redraw();
                    el.set_control_flow(ControlFlow::Poll);
                } else if Instant::now() >= next {
                    window.request_redraw();
                    el.set_control_flow(ControlFlow::Poll);
                } else {
                    el.set_control_flow(ControlFlow::WaitUntil(next));
                }
            }
            _ => (),
        }
        if h.g.exit {
            h.g.clear();
            h.g.settings.music(false);
            el.exit();
        }
    })?;
    if let Some(e) = error.take() {
        return Err(e);
    }
    Ok(())
}
impl Host {
    fn pointer(&mut self, p: Pos2, click: bool, screen: Rect) {
        if !self.g.focused {
            return;
        }
        self.g.gamepad = false;
        if self.g.media.phone_pointer(p, click) {
            return;
        }
        if self.g.media.screening() {
            if click {
                self.g.nav(Nav::Back)
            }
            return;
        }
        if self.g.page == Page::Drive {
            if click {
                self.g.nav(Nav::Select)
            }
            return;
        }
        if self.g.page == Page::Loading {
            return;
        }
        if let Some((_, cmd)) = self
            .skin
            .targets
            .iter()
            .rev()
            .find(|(rect, _)| rect.contains(p))
        {
            if click {
                self.g.execute(cmd.clone())
            } else if let Cmd::Choose(i) = cmd {
                self.g.execute(Cmd::Move(*i));
            }
        } else if self.g.page == Page::Map && self.g.dialog.is_none() && click {
            if let Some(map) = &self.g.map {
                if let Some(i) = map.hit(screen, p) {
                    if let Some(k) = map
                        .marks
                        .iter()
                        .enumerate()
                        .filter(|(_, m)| m.matches(map.filter))
                        .position(|(j, _)| i == j)
                    {
                        self.g.execute(Cmd::Move(k));
                    }
                } else {
                    self.drag = Some(p);
                }
            }
        }
    }
    fn frame(&mut self, window: &Window) -> Result<()> {
        let now = Instant::now();
        let gap = now - self.last;
        let dt = gap.as_secs_f64().min(0.1);
        if self.g.page == Page::Drive {
            nfsmw_render::profile::value("game.gap_ms", gap.as_secs_f64() * 1000.);
        }
        let _frame = nfsmw_render::profile::span("game.frame");
        self.last = now;
        #[cfg(debug_assertions)]
        let dt = self.tour.as_ref().filter(|t| !t.present).map_or(dt, |tour| tour.interval(&self.g));
        let g = &mut self.g;
        g.time += dt as f32;
        let r = &mut self.r;
        if !self.world && r.world_ready()? {
            self.world = true;
            g.apply = true;
        }
        if g.apply {
            g.apply_settings(window, r);
        }
        g.controller();
        #[cfg(debug_assertions)]
        let capture = if let Some(t) = &mut self.tour {
            t.tick(g, self.shown.as_ref(), window)?
        } else {
            None
        };
        #[cfg(not(debug_assertions))]
        let capture: Option<PathBuf> = None;
        if !g.media.screening() {
            if let Some(name) = g.films.pop_front() {
                if let Err(e) = g.media.play(&name) {
                    g.toast(e);
                }
            }
        }
        if let Err(e) = g.advance_loading(r, self.world) {
            let quick = g
                .loading
                .as_ref()
                .is_some_and(|l| matches!(l.trial.activity, Activity::Quick(_)));
            g.loading = None;
            g.films.clear();
            g.media.skip();
            g.session = None;
            if quick || g.slot.is_none() {
                g.root_page(Page::Main);
            } else {
                g.hub();
            }
            g.message(format!("Could not start the drive. {e}"));
        }
        let screening = g.media.screening() || !g.films.is_empty();
        if !screening && g.page == Page::Drive && g.focused {
            let reset = std::mem::take(&mut g.reset_clock);
            let input = g.pad.driving(g.input.driving(true), true);
            #[cfg(debug_assertions)]
            let input = self
                .tour
                .as_ref()
                .and_then(|tour| tour.camera_input(g))
                .unwrap_or(input);
            g.drive(r, if reset { 0. } else { dt }, input)?;
        }
        let ending = g.media.ending.is_some();
        let audible = g.focused && !screening && !ending && g.page != Page::Loading;
        g.settings.music(audible);
        if audible {
            use settings::Scene;
            let scene = match g.page {
                Page::Drive if g.trial().is_some_and(|t| t.event.is_some()) => Scene::Race,
                Page::Drive => Scene::Roam,
                Page::Garage(_) | Page::Hub(1) => Scene::Garage,
                _ => Scene::Menu,
            };
            let session = g.session.as_ref().filter(|_| matches!(g.page, Page::Drive | Page::Result));
            g.settings.update_music(scene, session, g.page == Page::Settings(settings::TRAX), g.media.call_active());
            let song = g.settings.now_playing();
            if g.song.map(|s| s.0) != song {
                g.song = song.map(|i| (i, g.time + 5.));
            }
        }
        if let Some(scene) = &g.media.ending {
            if let Some(mut f) = g.session.as_ref().and_then(RuntimeSession::frame) {
                scene.present(&mut f);
                r.driving_frame(&f)?;
            }
        }
        let driving = g.page == Page::Drive || ending;
        let rows = g.rows();
        let row = rows.get(g.focus);
        let preview = g.preview(row);
        if !driving {
            self.loader.request(&preview);
            if let Some((key, result)) = self.loader.poll() {
                match result {
                    Ok(scene) => {
                        r.set_showroom_preview(Some(scene))?;
                        self.shown = Some(key);
                    }
                    Err(e) => g.toast(format!("Vehicle unavailable   /   {e}")),
                }
            }
        }
        let size = window.inner_size();
        let dims = [size.width, size.height];
        let rect = screen(size);
        let mut raw = egui::RawInput {
            screen_rect: Some(rect),
            time: Some(g.time as f64),
            ..Default::default()
        };
        raw.viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .native_pixels_per_point = Some(scale(size));
        #[cfg(debug_assertions)]
        let offscreen = self.tour.as_ref().is_some_and(|t| !t.present);
        #[cfg(not(debug_assertions))]
        let offscreen = false;
        let frame = if offscreen {
            None
        } else {
            let _acquire = nfsmw_render::profile::span("game.acquire");
            match r.surface_frame() {
                Ok(f) => Some(f),
                Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                    r.resize(size);
                    return Ok(());
                }
                Err(wgpu::SurfaceError::Timeout) => return Ok(()),
                Err(e) => return Err(e.into()),
            }
        };
        let texture = offscreen.then(|| {
            r.device().create_texture(&wgpu::TextureDescriptor {
                label: Some("Presentation capture"),
                size: wgpu::Extent3d {
                    width: size.width,
                    height: size.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: r.format(),
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            })
        });
        let view = texture
            .as_ref()
            .unwrap_or_else(|| &frame.as_ref().unwrap().texture)
            .create_view(&Default::default());
        let output = self.ctx.run(raw, |ctx| {
            self.skin.targets.clear();
            if !g.media.overlay(ctx) {
                self.skin.draw(
                    ctx,
                    g,
                    &rows,
                    &preview,
                    self.shown.as_ref() == Some(&preview),
                );
            }
        });
        for (id, delta) in output.textures_delta.set {
            self.overlay
                .update_texture(r.device(), r.queue(), id, &delta);
        }
        let jobs = self.ctx.tessellate(output.shapes, output.pixels_per_point);
        let mut encoder = r.device().create_command_encoder(&Default::default());
        if driving {
            let s = g.session.as_mut().unwrap();
            let mut hud = if ending {
                Default::default()
            } else {
                s.hud_frame()
            };
            g.settings.hud(&mut hud);
            r.render_target(&mut encoder, &view, dims, hud);
            s.weather_audio(r.weather_sample());
            s.rendered_props(&r.rendered_props());
        } else {
            r.render_showroom_target(
                &mut encoder,
                &view,
                dims,
                g.shot(row),
                g.time,
                g.settings.motion(),
                1.,
            );
        }
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: dims,
            pixels_per_point: output.pixels_per_point,
        };
        let buffers =
            self.overlay
                .update_buffers(r.device(), r.queue(), &mut encoder, &jobs, &screen);
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Rockport HUD"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            self.overlay.render(&mut pass, &jobs, &screen);
        }
        r.queue()
            .submit(buffers.into_iter().chain(Some(encoder.finish())));
        if let Some(f) = frame {
            let _present = nfsmw_render::profile::span("game.present");
            f.present();
        }
        for id in output.textures_delta.free {
            self.overlay.free_texture(&id);
        }
        if let Some((texture, path)) = texture.zip(capture) {
            r.capture_texture(&texture, &path)?;
        }
        Ok(())
    }
}
