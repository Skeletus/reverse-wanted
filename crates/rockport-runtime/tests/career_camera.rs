//! Drive the first unlocked speed camera using the same session and map as the editor.
use glam::Vec3;
use nfsmw_render::{DrivingInput, SceneUpdate};
use rockport_runtime::{
    career::{point, Activity, Book, Profile, Stage},
    project::prepare,
    session::RuntimeSession,
};
use std::{
    error::Error,
    path::PathBuf,
    time::{Duration, Instant},
};

#[test]
#[ignore = "requires the installed PC data"]
fn installed_camera_run() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("Set NFS_MW_ROOT")?);
    let book = Book::load(&root)?;
    let profile = Profile::fixture(&book, Stage::Open, 15)?;
    let objective = book
        .rank(15)
        .unwrap()
        .objectives
        .iter()
        .find(|o| o.camera.is_some())
        .unwrap();
    let target = point(objective.camera.unwrap());
    let trial = profile.launch(&book, Activity::Objective(objective.id.clone()))?;
    let drive = prepare(
        &root,
        &trial.document(&book, true)?,
        &rockport_assets::catalog::Catalog { entries: vec![] },
    )?;
    let mut s = RuntimeSession::new(drive.driver, &drive.document)?;
    s.attach_career(trial)?;
    // Follow the right lane, looking ahead three map dots.
    let offset = 2.;
    let look = 30.;
    let deadline = Instant::now() + Duration::from_secs(180);
    for i in 0..60 * 60 {
        if i % 6 == 0 {
            loop {
                let ids: Vec<_> = s
                    .scene_updates()
                    .into_iter()
                    .filter_map(|u| match u {
                        SceneUpdate::Load { id, .. } | SceneUpdate::PreparedLoad { id, .. } => {
                            Some(id)
                        }
                        _ => None,
                    })
                    .collect();
                s.sectors_ready(&ids);
                if s.streaming_ready() {
                    break;
                }
                if Instant::now() > deadline {
                    return Err("Streaming deadline".into());
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        let map = s.hud_frame().map.ok_or("Missing minimap")?;
        let [x, z] = map.player.xz;
        let origin = Vec3::new(x, 0., z);
        let relative = target.with_y(0.) - origin;
        let nose = nfsmw_vehicle::forward(map.player.yaw);
        let aim = map
            .course
            .iter()
            .flatten()
            .map(|&[x, z]| Vec3::new(x, 0., z) - origin)
            .find(|v| v.length() > look && v.dot(nose) > 0. && v.length() < relative.length())
            .unwrap_or(relative);
        let aim = aim + nose.cross(Vec3::Y) * offset;
        // Carry the current line through the camera, avoiding a U-turn as the target passes.
        let steering = if relative.length() < 25. {
            0.
        } else {
            (nose.cross(aim).y.atan2(nose.dot(aim)) * 2.25).clamp(-1., 1.)
        };
        let ticks = s.advance(
            1. / 60.,
            DrivingInput {
                steering,
                throttle: 1.,
                ..Default::default()
            },
        );
        s.present(ticks);
        let t = s.career().unwrap();
        if i % 120 == 0 || t.report.is_some() {
            eprintln!(
                "{} ticks, {} km/h, {:.1} m remaining, {:.2} steer, {} dots, active {}",
                s.inspect().ticks,
                t.speed,
                relative.length(),
                steering,
                map.course.iter().flatten().count(),
                t.status.active
            );
        }
        if t.report.is_some() {
            break;
        }
    }
    let t = s.career().unwrap();
    let next = profile.settle(&book, t)?;
    assert!(t.report.as_ref().unwrap().won);
    assert!(next.milestones.contains(&objective.id));
    assert!(next.stats.bounty >= objective.bounty.into());
    assert!(next.stats.top_kmh >= objective.target);
    Ok(())
}
