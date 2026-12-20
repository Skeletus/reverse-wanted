//! CPU streaming stress. Time follows the route even while resources are pending.
//! Acknowledge scene uploads immediately to isolate the loader from GPU work.
use glam::Vec3;
use nfsmw_render::SceneUpdate;
use rockport_assets::sector::SectorLoader;
use rockport_world::{navigation::Network, streaming::Streaming};
use std::{
    error::Error,
    path::PathBuf,
    time::{Duration, Instant},
};

fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(std::env::args_os().nth(1).ok_or("specify data directory")?);
    let graph = Network::load_installed(&root)?;
    let route = graph
        .route(10118, 10068, |_, _, d| Some(d))
        .ok_or("route missing")?;
    let mut samples = Vec::new();
    let mut meters = 0.;
    const SPEED: f32 = 320. / 3.6;
    for id in route.lanes {
        for edge in graph.lane(id).unwrap().points.windows(2) {
            let a = Vec3::from_array(edge[0]);
            let delta = Vec3::from_array(edge[1]) - a;
            let length = delta.length();
            let dir = delta.normalize_or_zero();
            while (samples.len() as f32) * SPEED / 60. < meters + length {
                samples.push((
                    a + dir * (samples.len() as f32 * SPEED / 60. - meters),
                    dir * SPEED,
                ));
            }
            meters += length;
        }
    }
    let mut loader = SectorLoader::new(&root)?;
    // Overlapping scenery AABBs alone cannot establish that the road one
    // second ahead is available. Check its authored selector and disk owners.
    let visibility = nfsmw_formats::world_visibility::WorldVisibility::parse(
        &std::fs::read(root.join("TRACKS/L2RA.BUN"))?,
    )?;
    let owners = loader.scene_owners()?;
    let mut previous = None;
    let roads: Vec<_> = samples
        .iter()
        .map(|(p, _)| {
            previous = visibility.select([p.x, -p.z], previous).map(|r| r.id);
            previous.and_then(|id| owners.get(&u32::from(id)))
        })
        .collect();
    let initial = loader.load(141)?.0;
    let mut stream = Streaming::from_loaded_sector(&root, loader, initial, 141)?;
    let tick = |s: &mut Streaming, p, v| {
        s.tick(p, v);
        for u in s.take_updates() {
            if let SceneUpdate::Load { id, .. } | SceneUpdate::PreparedLoad { id, .. } = u {
                s.mark_visual_ready(&[id]);
            }
        }
    };
    let warmup = Instant::now();
    loop {
        tick(&mut stream, samples[0].0, samples[0].1);
        if stream.ready() {
            break;
        }
        assert!(
            warmup.elapsed().as_secs() < 30,
            "warmup timed out: {:?}",
            stream.error
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    println!("warmup {:.3}s", warmup.elapsed().as_secs_f64());
    let start = Instant::now();
    let mut pending = 0;
    let mut peak = 0;
    let mut times = vec![];
    let mut empty = 0;
    let mut unowned = 0;
    let mut missed = [0; 3];
    for (i, (p, v)) in samples.iter().copied().enumerate() {
        let due = Duration::from_secs_f64(i as f64 / 60.);
        std::thread::sleep(due.saturating_sub(start.elapsed()));
        let t = Instant::now();
        tick(&mut stream, p, v);
        times.push(t.elapsed().as_micros());
        if !stream.ready() {
            pending += 1
        }
        if stream.active_sectors(p).is_empty() {
            empty += 1
        }
        if roads[i].is_none() {
            unowned += 1;
        }
        for (seconds, count) in missed.iter_mut().enumerate() {
            if let Some(Some(ids)) = roads.get(i + seconds * 60) {
                if ids.iter().any(|id| !stream.visually_ready(*id)) {
                    *count += 1;
                }
            }
        }
        peak = peak.max(stream.resident_bytes());
    }
    times.sort_unstable();
    println!("samples missing road owner at 0/1/2 seconds {missed:?}, unmapped {unowned}");
    println!("{meters:.0} m 320 km/h {:.2} s samples {} loads {} evictions {} pending {pending} no_active {empty} peak_bytes {peak} tick_p99_us {} worst_us {} failed {:?}",start.elapsed().as_secs_f64(),samples.len(),stream.loads,stream.unloads,times[times.len()*99/100],times.last().unwrap(),stream.failed_ids());
    assert!(stream.failed_ids().is_empty() && stream.error.is_none());
    Ok(())
}
