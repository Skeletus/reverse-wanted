//! Opt-in, per-thread CPU observations. Timings overlap (queries include lookup).
//! Reading a snapshot never changes collision or simulation behavior.
use std::{cell::RefCell, sync::OnceLock, time::Instant};

#[derive(Clone, Copy, Debug, Default)]
pub struct Measurement {
    pub calls: u64,
    pub total_ns: u64,
    pub max_ns: u64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Snapshot {
    pub grid_build: Measurement,
    pub nearby: Measurement,
    pub ground: Measurement,
    pub body: Measurement,
    pub segment: Measurement,
    pub physics: Measurement,
    pub physics_substeps: u64,
    pub cells_visited: u64,
    /// Raw cell references before deduplication.
    pub candidate_references: u64,
    pub unique_candidates: u64,
    pub grid_triangles: u64,
    pub grid_cells: u64,
}
#[derive(Clone, Copy)]
pub(crate) enum Stage {
    GridBuild,
    Nearby,
    Ground,
    Body,
    Segment,
    Physics,
}
thread_local! { static DATA: RefCell<Snapshot> = RefCell::new(Snapshot::default()); }

pub fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("NFS_MW_PROFILE_DIR").is_some())
}
/// Drain counters for the calling thread, e.g. once per rendered frame.
pub fn take_snapshot() -> Snapshot {
    DATA.with(|data| std::mem::take(&mut *data.borrow_mut()))
}
pub(crate) struct Timer(Option<(Stage, Instant)>);
impl Timer {
    pub(crate) fn new(stage: Stage) -> Self {
        Self(enabled().then(|| (stage, Instant::now())))
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        if let Some((stage, start)) = self.0 {
            let ns = start.elapsed().as_nanos().min(u64::MAX as u128) as u64;
            DATA.with(|data| {
                let mut data = data.borrow_mut();
                let value = match stage {
                    Stage::GridBuild => &mut data.grid_build,
                    Stage::Nearby => &mut data.nearby,
                    Stage::Ground => &mut data.ground,
                    Stage::Body => &mut data.body,
                    Stage::Segment => &mut data.segment,
                    Stage::Physics => &mut data.physics,
                };
                value.calls += 1;
                value.total_ns = value.total_ns.saturating_add(ns);
                value.max_ns = value.max_ns.max(ns);
            });
        }
    }
}
pub(crate) fn lookup(cells: u64, references: u64, unique: u64) {
    if enabled() {
        DATA.with(|data| {
            let mut data = data.borrow_mut();
            data.cells_visited += cells;
            data.candidate_references += references;
            data.unique_candidates += unique;
        });
    }
}
pub(crate) fn grid(triangles: usize, cells: usize) {
    if enabled() {
        DATA.with(|data| {
            let mut data = data.borrow_mut();
            data.grid_triangles += triangles as u64;
            data.grid_cells += cells as u64;
        });
    }
}
pub(crate) fn substeps(count: usize) {
    if enabled() {
        DATA.with(|data| data.borrow_mut().physics_substeps += count as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn snapshots_are_thread_local_and_drained() {
        DATA.with(|data| data.borrow_mut().physics_substeps = 7);
        let other = std::thread::spawn(take_snapshot).join().unwrap();
        assert_eq!(other.physics_substeps, 0);
        assert_eq!(take_snapshot().physics_substeps, 7);
        assert_eq!(take_snapshot().physics_substeps, 0);
    }

    #[test]
    fn enabled_collision_queries_report_without_changing_contacts() {
        // Run with NFS_MW_PROFILE_DIR set to exercise the opt-in runtime path.
        if !enabled() {
            return;
        }
        use crate::{CollisionWorld, Triangle};
        use glam::Vec3;
        take_snapshot();
        let world = CollisionWorld::new(vec![Triangle::new(
            Vec3::new(-4., 0., -4.),
            Vec3::new(4., 0., -4.),
            Vec3::new(0., 0., 4.),
        )])
        .unwrap();
        assert_eq!(world.ground_height(Vec3::Y, 0., 2.), Some(0.));
        assert_eq!(world.ground_height(Vec3::Y, 0., 2.), Some(0.));
        let snapshot = take_snapshot();
        assert_eq!(snapshot.grid_build.calls, 1);
        assert_eq!(snapshot.grid_triangles, 1);
        assert_eq!(snapshot.ground.calls, 2);
        assert_eq!(snapshot.nearby.calls, 2);
        assert_eq!(snapshot.unique_candidates, 2);
        assert!(snapshot.candidate_references >= snapshot.unique_candidates);
        assert!(snapshot.cells_visited > 0);
        assert_eq!(take_snapshot().ground.calls, 0);
    }
}
