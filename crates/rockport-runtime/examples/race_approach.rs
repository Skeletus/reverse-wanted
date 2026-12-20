//! GPU/streaming race inspection. ROCKPORT_DRIVE_FRAMES advances the same
//! fixed-step player, field and HUD as Play using the renderer's throttle run.
//! Optional numeric group IDs instead request independent static inspections.
//! These photos use diagnostic spawns, never the race start or director clock.
use glam::Vec3;
use nfsmw_render::{capture_streaming_driver, CameraLimits, Driver, Options};
use rockport_assets::catalog::Catalog;
use rockport_document::{Document, SceneKind};
use rockport_runtime::{
    project,
    racing::{self, Settings},
};
use std::{error::Error, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let mut args = std::env::args().skip(1);
    let id = args
        .next()
        .ok_or("expected event ID and output directory")?;
    let directory = PathBuf::from(args.next().ok_or("expected output directory")?);
    let groups = args
        .map(|n| n.parse::<u16>())
        .collect::<Result<Vec<_>, _>>()?;
    let mut poses = Vec::new();
    if !groups.is_empty() {
        if std::env::var_os("ROCKPORT_DRIVE_FRAMES").is_some() {
            return Err("Unset ROCKPORT_DRIVE_FRAMES for static inspections".into());
        }
        let route = racing::preview(&root, &id)?.points;
        let catalog = nfsmw_formats::race_barriers::catalog(&root)?;
        let data = std::fs::read(root.join("GLOBAL/gameplay.bin"))?;
        let switches = nfsmw_formats::event_barriers::switches(&data, &id)?;
        for &group in &groups {
            let panels = catalog
                .parts
                .iter()
                .filter(|p| {
                    p.group == group
                        && switches.iter().any(|(name, _)| {
                            name.bytes().fold(u32::MAX, |a, b| {
                                a.wrapping_mul(33).wrapping_add(u32::from(b))
                            }) == p.key
                        })
                })
                .map(|p| {
                    let [x, y, z] = p.placement.translation;
                    Vec3::new(x, z, -y)
                })
                .collect::<Vec<_>>();
            if panels.is_empty() {
                return Err(format!("inactive group {group}").into());
            }
            // Choose a forward-facing view, retaining the event's deck at stacked junctions.
            let mut best = None;
            for pair in route.windows(2) {
                let delta = pair[1] - pair[0];
                let dir = delta.with_y(0.).normalize_or_zero();
                let n = delta.length().ceil() as usize;
                for j in 0..n {
                    let pos = pair[0] + delta * (j as f32 / n as f32);
                    let score = panels
                        .iter()
                        .map(|p| {
                            let rel = *p - pos;
                            let d = rel.dot(dir);
                            (d - 17.).abs() + 2. * rel.y.abs() + 0.5 * (rel - d * dir).length()
                        })
                        .fold(f32::INFINITY, f32::min);
                    if best.is_none_or(|(old, _, _)| score < old) {
                        best = Some((score, pos, (-dir.x).atan2(-dir.z)));
                    }
                }
            }
            let (_, pos, yaw) = best.ok_or("empty route")?;
            poses.push((pos + 0.5 * Vec3::Y, yaw));
        }
    }
    let event = racing::catalog(&root)?
        .into_iter()
        .find(|e| e.id == id)
        .ok_or("unknown event")?;
    let mut doc = Document::default();
    doc.project.world_profile = SceneKind::RaceTestingGrounds.profile().into();
    doc.project.extra.insert(
        racing::FIELD.into(),
        serde_json::to_value(Settings {
            event: id,
            rivals: event.cars(),
            traffic: event.traffic,
            police: event.police,
            ..Default::default()
        })?,
    );
    let play = project::prepare(&root, &doc, &Catalog { entries: vec![] })?;
    if play.blocked() || play.requires_acceptance() {
        return Err(format!("{:?}", play.diagnostics).into());
    }
    capture_streaming_driver(
        play.scene,
        Options {
            width: 1280,
            height: 720,
            capture_dir: Some(directory),
            camera_limits: Some(CameraLimits {
                near: 0.05,
                far: 1500.,
                min_distance: 0.1,
                max_distance: 2000.,
            }),
            ..Default::default()
        },
        play.driver,
        if groups.is_empty() {
            vec!["grid".into()]
        } else {
            groups.iter().map(|g| format!("inspection-{g}")).collect()
        },
        |driver, i| {
            if let Some(&(p, yaw)) = poses.get(i) {
                driver.vehicle.diagnostic_place_native(p, yaw)?;
                driver.reset();
            }
            Ok(())
        },
        |driver| driver.streaming_ready(),
    )
}
