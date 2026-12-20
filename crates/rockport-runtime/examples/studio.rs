//! Render deterministic inspection frames through the shipping studio pipelines.
//! Outputs go under target/studio. No simulated load delays or game save writes.
use nfsmw_render::{
    menu::{Action, Menu, Screen},
    Driver, Options, Renderer, Result, Showroom,
};
use std::{path::PathBuf, sync::Arc};
use winit::{dpi::PhysicalSize, event_loop::EventLoop, window::WindowBuilder};

fn main() -> Result<()> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let path = PathBuf::from("target/studio");
    std::fs::create_dir_all(&path)?;
    let event_loop = EventLoop::new()?;
    let size = PhysicalSize::new(1280, 720);
    let window = Arc::new(
        WindowBuilder::new()
            .with_visible(false)
            .with_inner_size(size)
            .build(&event_loop)?,
    );
    let mut renderer = pollster::block_on(Renderer::new_loading(window, &Options::default()))?;
    println!("{}", renderer.adapter_name());
    let car = rockport_runtime::drive::load_studio_car(&root)?;
    if std::env::args().any(|arg| arg == "--showroom") {
        renderer.set_showroom_preview(Some(car))?;
        return showroom(&mut renderer, &path);
    }
    let count = car.meshes.len();
    renderer.replace_scene(car)?;
    renderer.set_studio_car(0..count)?;
    for (i, name) in ["white", "blue", "red", "orange", "rear", "front"]
        .into_iter()
        .enumerate()
    {
        // Snapshot completed diagnostic captures as the progress counter.
        let screen = Screen::Loading {
            label: "Studio captures",
            done: i,
            total: 6,
            time: nfsmw_render::menu::loading_offset(i as u64) + 1.,
        };
        renderer.capture_studio(screen, &path.join(format!("load-{name}.png")))?;
    }

    // Use the actual world scene to catch index or suspension regressions.
    let (mut scene, mut drive, _) = rockport_runtime::drive::load(&root)?;
    drive.enable_rockport(&root, &mut scene)?;
    drive.configure_ambient_police(&root, &mut scene)?;
    drive.presentation_started();
    drive.headless_stream_poll();
    drive.step(nfsmw_render::DrivingInput::default(), 1. / 120.);
    let before = drive.telemetry();
    let hud = drive.hud_frame();
    renderer.start_scene_upload(scene)?;
    let start = std::time::Instant::now();
    while !renderer.world_ready()? || !renderer.poll_scene_upload()? {
        renderer.render_studio(
            Screen::Loading {
                label: "Preparing graphics",
                done: 1,
                total: 2,
                time: start.elapsed().as_secs_f32(),
            },
            1.,
        )?;
    }
    renderer.set_studio_car(drive.player_meshes())?;
    renderer.set_studio_suspension(drive.player_suspension_rest());
    renderer.driving_frame(&drive.frame())?;
    renderer.render_with_fade(0.42)?;
    let view = renderer.view_projection(size.into());
    let mut menu = Menu::default();
    menu.open();
    menu.set_player_name(drive.player_name());
    menu.set_career(drive.career());
    menu.tick(1.);
    let hour = renderer.graphics().hour;
    renderer.capture_studio(Screen::Pause(&menu, &hud), &path.join("play.png"))?;
    for (action, name) in [
        (Action::NextTab, "garage"),
        (Action::Right, "garage-front"),
        (Action::Right, "garage-rear"),
        (Action::NextTab, "progression"),
        (Action::NextTab, "settings"),
    ] {
        menu.action(action);
        let screen = Screen::Pause(&menu, &hud);
        renderer.render_studio(screen, 1.)?;
        menu.tick(1.);
        renderer.capture_studio(
            Screen::Pause(&menu, &hud),
            &path.join(format!("{name}.png")),
        )?;
    }
    assert_eq!(renderer.graphics().hour, hour);
    assert_eq!(renderer.view_projection(size.into()), view);
    assert_eq!(drive.telemetry(), before);
    renderer.render_with_fade(0.8)?;
    renderer.render()?;
    assert!((renderer.graphics().hour - hour).abs() < 0.001);
    Ok(())
}

// Test the real external-target composition path without requiring a profile.
fn showroom(renderer: &mut Renderer, path: &std::path::Path) -> Result<()> {
    use Showroom::*;
    for (view, size, file) in [
        (Main, [1280, 720], "main"),
        (Settings, [1280, 720], "settings-right"),
        (Play(0), [1280, 720], "play-left"),
        (Play(1), [1280, 720], "play-right"),
        (Garage(2), [1280, 720], "garage-left"),
        (Blacklist(3), [1280, 720], "blacklist-right"),
        (Progression(0), [1280, 720], "progression-left"),
        (Wheel, [1280, 720], "wheel"),
        (Hood, [1280, 720], "hood"),
        (Spoiler, [1280, 720], "spoiler"),
        (Side, [1024, 768], "side-tall"),
        (Paint, [1680, 720], "paint-wide"),
        (Front, [1280, 720], "front"),
        (Rear, [1280, 720], "rear"),
    ] {
        renderer.capture_showroom(view, size, &path.join(format!("showroom-{file}.png")))?;
    }
    renderer.set_showroom_preview(None)?;
    Ok(())
}
