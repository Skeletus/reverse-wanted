//! Bounded Rockport residency; independent scheduling policy, not native equivalence.
use glam::Vec3;
use nfsmw_render::{PreparedScene, Scene, SceneUpdate};
use nfsmw_sector_viewer::scene::{SectorInfo, SectorLoader};
use nfsmw_vehicle::{CollisionWorld, Triangle};
use std::{
    collections::{BTreeMap, HashSet},
    path::Path,
    sync::{mpsc, Arc},
    thread,
};

const MAX_RESIDENT: usize = 20;
const LOAD_RADIUS: f32 = 450.;
const KEEP_RADIUS: f32 = 650.;
const RESIDENT_BYTES: u64 = 384 * 1024 * 1024;

pub struct Surfaces {
    pub support: Vec<Triangle>,
    pub obstacles: Vec<Triangle>,
}
pub fn surfaces(scene: &Scene) -> Surfaces {
    let _profile = nfsmw_render::profile::span("stream.surfaces");
    let mut out = Surfaces {
        support: Vec::new(),
        obstacles: Vec::new(),
    };
    for mesh in &scene.meshes {
        if mesh.name.contains(":XT_") || mesh.name.contains(":XS_") {
            continue;
        }
        for indices in mesh.indices.chunks_exact(3) {
            let p = |i: u32| Vec3::from_array(mesh.vertices[i as usize].position);
            let t = Triangle::new(p(indices[0]), p(indices[1]), p(indices[2]));
            out.obstacles.push(t);
            if mesh.name.contains(":TRN_") {
                out.support.push(t);
            }
        }
    }
    out
}

struct PreparedSector {
    prepared: PreparedScene,
    source_bytes: u64,
    world: Arc<CollisionWorld>,
}
fn prepare(
    scene: Scene,
    collision: nfsmw_formats::collision::CollisionGeometry,
    bounds: &SectorInfo,
    attributes: &[u8],
) -> Result<PreparedSector, String> {
    let _profile = nfsmw_render::profile::span("stream.prepare_collision");
    let source_bytes = nfsmw_render::scene_payload_bytes(&scene);
    let geometry = surfaces(&scene);
    let world = Arc::new(crate::ground_world::build(
        collision,
        bounds,
        attributes,
        geometry.support,
        geometry.obstacles,
    )?);
    if nfsmw_render::profile::enabled() {
        nfsmw_render::profile::event(
            "collision.worker_snapshot",
            format!("{:?}", nfsmw_vehicle::profile::take_snapshot()),
        );
    }
    let prepared = nfsmw_render::prepare_stream_scene(scene).map_err(|e| e.to_string())?;
    Ok(PreparedSector {
        prepared,
        source_bytes,
        world,
    })
}
pub struct Streaming {
    inventory: Vec<SectorInfo>,
    pub resident: BTreeMap<u32, Arc<CollisionWorld>>,
    visual_ready: HashSet<u32>,
    // Retain decoded sizes after eviction: budget-excluded sectors must not thrash.
    sizes: BTreeMap<u32, u64>,
    wanted: HashSet<u32>,
    commands: mpsc::Sender<u32>,
    results: mpsc::Receiver<(u32, Result<PreparedSector, String>)>,
    pending: Option<u32>,
    failed: HashSet<u32>,
    updates: Vec<SceneUpdate>,
    pub loads: usize,
    pub unloads: usize,
    pub error: Option<String>,
}

fn distance(info: &SectorInfo, position: Vec3) -> f32 {
    let lo = Vec3::from_array(info.bounds_min);
    let hi = Vec3::from_array(info.bounds_max);
    let closest = position.clamp(lo, hi);
    let delta = position - closest;
    Vec3::new(delta.x, 0., delta.z).length()
}

impl Streaming {
    pub fn new(root: &Path, initial: Scene) -> Result<Self, String> {
        let mut loader = SectorLoader::new(root).map_err(|e| e.to_string())?;
        // Register authored scenery, not a hand-built geographic district mask.
        // File ranges, placements and supported geometry remain checked by the loader.
        let inventory = loader.streaming_inventory().map_err(|e| e.to_string())?;
        if !inventory.iter().any(|s| s.id == 141) {
            return Err("Rockport inventory must include initial sector 141".into());
        }
        if inventory.iter().any(|s| {
            let lo = Vec3::from_array(s.bounds_min);
            let hi = Vec3::from_array(s.bounds_max);
            !lo.is_finite() || !hi.is_finite() || lo.cmpgt(hi).any()
        }) {
            return Err("invalid Rockport scenery bounds".into());
        }
        if nfsmw_render::scene_payload_bytes(&initial) > RESIDENT_BYTES {
            return Err("initial sector exceeds residency budget".into());
        }
        let (commands, rx) = mpsc::channel();
        let (tx, results) = mpsc::sync_channel(1);
        let attributes =
            std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).map_err(|e| e.to_string())?;
        let initial_collision = loader.collision_geometry(141).map_err(|e| e.to_string())?;
        let initial_prepared = prepare(
            initial.clone(),
            initial_collision,
            inventory.iter().find(|s| s.id == 141).unwrap(),
            &attributes,
        )?;
        let worker_inventory = inventory.clone();
        thread::Builder::new()
            .name("rockport-assets".into())
            .spawn(move || {
                while let Ok(id) = rx.recv() {
                    nfsmw_render::profile::event("stream.load.begin", format!("sector={id}"));
                    let _load_profile = nfsmw_render::profile::span("stream.worker.load");
                    let result = (|| {
                        let bounds = worker_inventory
                            .iter()
                            .find(|s| s.id == id)
                            .ok_or("collision outside registered sectors")?;
                        let scene = loader.load(id).map_err(|e| e.to_string())?.0;
                        let collision = loader.collision_geometry(id).map_err(|e| e.to_string())?;
                        prepare(scene, collision, bounds, &attributes)
                    })();
                    drop(_load_profile);
                    nfsmw_render::profile::event(
                        "stream.load.end",
                        format!("sector={id},ok={}", result.is_ok()),
                    );
                    let _send_profile = nfsmw_render::profile::span("stream.worker.send_wait");
                    if tx.send((id, result)).is_err() {
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        let mut sizes = BTreeMap::new();
        sizes.insert(141, nfsmw_render::scene_payload_bytes(&initial));
        let mut resident = BTreeMap::new();
        let initial = initial_prepared;
        resident.insert(141, initial.world);
        Ok(Self {
            inventory,
            resident,
            visual_ready: HashSet::from([141]),
            sizes,
            wanted: HashSet::from([141]),
            commands,
            results,
            pending: None,
            failed: HashSet::new(),
            updates: vec![SceneUpdate::PreparedLoad {
                id: 141,
                prepared: initial.prepared,
            }],
            loads: 1,
            unloads: 0,
            error: None,
        })
    }

    fn plan(&self, position: Vec3, velocity: Vec3) -> Vec<u32> {
        // Never let look-ahead priority displace a sector under/around the car.
        let ahead = position + velocity.clamp_length_max(60.) * 3.;
        let mut ranked: Vec<_> = self
            .inventory
            .iter()
            .map(|s| {
                (
                    s.id,
                    distance(s, position),
                    distance(s, position).min(distance(s, ahead)),
                )
            })
            .collect();
        ranked.sort_by(|a, b| {
            (a.1 > 12.)
                .cmp(&(b.1 > 12.))
                .then(a.2.total_cmp(&b.2))
                .then(a.0.cmp(&b.0))
        });
        let mut plan = Vec::new();
        let mut bytes = 0;
        // Already-resident overlapping sectors are pinned before optional prefetch.
        for &(id, current, _) in &ranked {
            if current <= 12. && self.resident.contains_key(&id) {
                plan.push(id);
                bytes += self.sizes.get(&id).copied().unwrap_or(0);
            }
        }
        for (id, _, priority) in ranked {
            if plan.contains(&id) || priority >= LOAD_RADIUS || self.failed.contains(&id) {
                continue;
            }
            let size = self.sizes.get(&id).copied().unwrap_or(0);
            if plan.len() < MAX_RESIDENT && bytes + size <= RESIDENT_BYTES {
                plan.push(id);
                bytes += size;
            }
        }
        plan
    }
    fn evict(&mut self, id: u32) {
        if self.resident.remove(&id).is_some() {
            self.visual_ready.remove(&id);
            nfsmw_render::profile::event("stream.evict", format!("sector={id}"));
            self.updates.push(SceneUpdate::Unload { id });
            self.unloads += 1;
        }
    }
    /// Poll decoded work without blocking rendering. Returns whether collision changed.
    pub fn tick(&mut self, position: Vec3, velocity: Vec3) -> bool {
        let _profile = nfsmw_render::profile::span("stream.tick");
        let mut changed = false;
        while let Ok((id, result)) = self.results.try_recv() {
            nfsmw_render::profile::event(
                "stream.receive",
                format!(
                    "sector={id},position={position:?},resident={}",
                    self.resident.len()
                ),
            );
            if self.pending == Some(id) {
                self.pending = None;
            }
            match result {
                Ok(PreparedSector {
                    prepared,
                    source_bytes: bytes,
                    world,
                }) => {
                    self.sizes.insert(id, bytes);
                    if bytes > RESIDENT_BYTES {
                        self.failed.insert(id);
                        self.error = Some(format!("sector {id} exceeds residency budget"));
                        continue;
                    }
                    let plan = self.plan(position, velocity);
                    // A turn/reset can make an outstanding request obsolete. Drop its
                    // CPU scene without uploading it or disturbing current ground.
                    if !plan.contains(&id) || self.resident.contains_key(&id) {
                        continue;
                    }
                    let mut evictable: Vec<_> = self
                        .inventory
                        .iter()
                        .filter(|s| self.resident.contains_key(&s.id) && !plan.contains(&s.id))
                        .map(|s| (s.id, distance(s, position)))
                        .collect();
                    evictable.sort_by(|a, b| b.1.total_cmp(&a.1));
                    for (old, _) in evictable {
                        if self.resident_bytes() + bytes <= RESIDENT_BYTES
                            && self.resident.len() < MAX_RESIDENT
                        {
                            break;
                        }
                        self.evict(old);
                        changed = true;
                    }
                    if self.resident_bytes() + bytes > RESIDENT_BYTES
                        || self.resident.len() >= MAX_RESIDENT
                    {
                        continue;
                    }
                    self.resident.insert(id, world);
                    nfsmw_render::profile::event(
                        "stream.admit",
                        format!("sector={id},bytes={bytes},resident={}", self.resident.len()),
                    );
                    self.updates
                        .push(SceneUpdate::PreparedLoad { id, prepared });
                    self.loads += 1;
                    changed = true;
                }
                Err(error) => {
                    self.failed.insert(id);
                    self.error = Some(format!("sector {id}: {error}"));
                    eprintln!("Rockport streaming: {:?}", self.error);
                }
            }
        }
        let plan = self.plan(position, velocity);
        self.wanted = plan.iter().copied().collect();
        let evict: Vec<_> = self
            .inventory
            .iter()
            .filter(|s| {
                self.resident.contains_key(&s.id)
                    && !self.wanted.contains(&s.id)
                    && distance(s, position) > KEEP_RADIUS
            })
            .map(|s| s.id)
            .collect();
        for id in evict {
            self.evict(id);
            changed = true;
        }
        // Keep the producer bounded through GPU publication, not merely CPU
        // decoding. Pending uploads retain both CPU data and GPU reservations.
        if self.pending.is_none()
            && self
                .resident
                .keys()
                .all(|id| self.visual_ready.contains(id))
        {
            if let Some(&id) = plan.iter().find(|id| !self.resident.contains_key(id)) {
                match self.commands.send(id) {
                    Ok(()) => self.pending = Some(id),
                    Err(_) => self.error = Some("Rockport asset worker disconnected".into()),
                }
            }
        }
        changed
    }
    /// Bounds-overlapping sectors; overlaps are reported rather than inventing
    /// a unique native active-sector identity from render metadata.
    pub fn active_sectors(&self, position: Vec3) -> Vec<u32> {
        self.inventory
            .iter()
            .filter(|s| self.resident.contains_key(&s.id) && distance(s, position) <= 0.001)
            .map(|s| s.id)
            .collect()
    }
    pub fn resident_bytes(&self) -> u64 {
        self.resident
            .keys()
            .map(|id| self.sizes.get(id).copied().unwrap_or(0))
            .sum()
    }
    pub fn wanted_count(&self) -> usize {
        self.wanted.len()
    }
    pub fn pending_id(&self) -> Option<u32> {
        self.pending
    }
    pub fn ready(&self) -> bool {
        self.pending.is_none()
            && self
                .wanted
                .iter()
                .all(|id| self.resident.contains_key(id) && self.visual_ready.contains(id))
    }
    pub fn take_updates(&mut self) -> Vec<SceneUpdate> {
        std::mem::take(&mut self.updates)
    }
    pub fn waiting(&self) -> bool {
        self.pending.is_some()
            || self
                .resident
                .keys()
                .any(|id| !self.visual_ready.contains(id))
    }
    pub fn mark_visual_ready(&mut self, ids: &[u32]) {
        self.visual_ready.extend(
            ids.iter()
                .filter(|id| self.resident.contains_key(id))
                .copied(),
        );
    }
    pub fn collision_world(&self) -> Result<CollisionWorld, String> {
        let published: Vec<_> = self.resident
            .iter()
            .filter(|(id, _)| self.visual_ready.contains(id))
            .map(|(_, world)| Arc::clone(world))
            .collect();
        if published.is_empty() {
            Ok(CollisionWorld::unloaded())
        } else {
            CollisionWorld::from_sectors(published)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use nfsmw_render::{Mesh, Texture, Vertex};
    // These tests isolate residency scheduling, not installed collision parsing.
    fn prepare(scene: Scene) -> Result<PreparedSector, String> {
        let source_bytes = nfsmw_render::scene_payload_bytes(&scene);
        let geometry = surfaces(&scene);
        let world = Arc::new(CollisionWorld::from_surfaces(
            geometry.support,
            geometry.obstacles,
        )?);
        let prepared = nfsmw_render::prepare_stream_scene(scene).map_err(|e| e.to_string())?;
        Ok(PreparedSector {
            prepared,
            source_bytes,
            world,
        })
    }
    fn info(id: u32, x: f32) -> SectorInfo {
        SectorInfo {
            id,
            bounds_min: [x, -10., -10.],
            bounds_max: [x + 10., 10., 10.],
        }
    }
    fn empty_surfaces() -> Arc<CollisionWorld> {
        prepare(scene()).unwrap().world
    }
    fn scene() -> Scene {
        Scene {
            meshes: vec![Mesh {
                name: "sector:TRN_test".into(),
                vertices: [[0., 0., 0.], [1., 0., 0.], [0., 0., 1.]]
                    .map(|position| Vertex {
                        position,
                        normal: [0., 1., 0.],
                        uv: [0.; 2],
                        color: [1.; 4],
                    })
                    .to_vec(),
                indices: vec![0, 1, 2],
                texture: Texture {
                    width: 1,
                    height: 1,
                    rgba: vec![255; 4].into(),
                },
                tint: [1.; 4],
                transparent: false,
            }],
        }
    }
    type ResponseSender = mpsc::SyncSender<(u32, Result<PreparedSector, String>)>;
    fn fixture(inventory: Vec<SectorInfo>) -> (Streaming, mpsc::Receiver<u32>, ResponseSender) {
        let (commands, requests) = mpsc::channel();
        let (responses, results) = mpsc::sync_channel(1);
        (
            Streaming {
                inventory,
                resident: BTreeMap::new(),
                visual_ready: HashSet::new(),
                sizes: BTreeMap::new(),
                wanted: HashSet::new(),
                commands,
                results,
                pending: None,
                failed: HashSet::new(),
                updates: vec![],
                loads: 0,
                unloads: 0,
                error: None,
            },
            requests,
            responses,
        )
    }
    #[test]
    fn budget_pressure_preserves_current_ground_and_does_not_thrash_far_sector() {
        let (mut s, requests, responses) = fixture(vec![info(1, 0.), info(2, 400.), info(3, 30.)]);
        for id in [1, 2] {
            s.resident.insert(id, empty_surfaces());
            s.sizes.insert(id, RESIDENT_BYTES / 2);
        }
        s.pending = Some(3);
        responses.send((3, prepare(scene()))).unwrap();
        assert!(s.tick(Vec3::ZERO, Vec3::ZERO));
        assert!(s.resident.contains_key(&1));
        assert!(s.resident.contains_key(&3));
        assert!(!s.resident.contains_key(&2));
        assert!(s.resident_bytes() <= RESIDENT_BYTES);
        assert_eq!(s.unloads, 1);
        for _ in 0..100 {
            assert!(!s.tick(Vec3::ZERO, Vec3::ZERO));
        }
        assert!(requests.try_recv().is_err());
        s.mark_visual_ready(&[1, 3]);
        assert!(s.ready());
        assert_eq!(s.wanted_count(), 2);
        assert_eq!(s.pending_id(), None);
        assert_eq!(s.loads, 1);
    }
    #[test]
    fn stale_async_result_after_reset_is_dropped_without_gpu_upload_or_ground_eviction() {
        let (mut s, requests, responses) = fixture(vec![info(1, 0.), info(9, 2000.)]);
        s.resident.insert(1, empty_surfaces());
        s.mark_visual_ready(&[1]);
        s.sizes.insert(1, RESIDENT_BYTES);
        s.pending = Some(9);
        responses.send((9, prepare(scene()))).unwrap();
        assert!(!s.tick(Vec3::ZERO, Vec3::ZERO));
        assert!(s.resident.contains_key(&1));
        assert!(!s.resident.contains_key(&9));
        assert!(s.take_updates().is_empty());
        assert!(requests.try_recv().is_err());
        assert!(s.ready());
    }
    #[test]
    fn current_ground_wins_over_high_speed_lookahead_and_failed_sectors_do_not_retry() {
        let (mut s, _, _) = fixture(vec![info(1, 0.), info(2, 180.)]);
        s.resident.insert(1, empty_surfaces());
        s.mark_visual_ready(&[1]);
        s.sizes.insert(1, RESIDENT_BYTES);
        s.sizes.insert(2, 100);
        assert_eq!(s.plan(Vec3::ZERO, Vec3::X * 60.), vec![1]);
        s.sizes.insert(1, 100);
        s.failed.insert(2);
        assert_eq!(s.plan(Vec3::ZERO, Vec3::X * 60.), vec![1]);
    }
    #[test]
    fn prepared_sector_is_not_collision_resident_until_gpu_ready() {
        let (mut s, _, responses) = fixture(vec![info(1, 0.), info(3, 30.)]);
        s.resident.insert(1, empty_surfaces());
        s.sizes.insert(1, 100);
        s.mark_visual_ready(&[1]);
        let original = s.collision_world().unwrap().triangle_count();
        s.pending = Some(3);
        responses.send((3, prepare(scene()))).unwrap();
        assert!(s.tick(Vec3::ZERO, Vec3::ZERO));
        assert_eq!(s.collision_world().unwrap().triangle_count(), original);
        s.mark_visual_ready(&[3]);
        assert_eq!(s.collision_world().unwrap().triangle_count(), original * 2);
        s.evict(3);
        s.mark_visual_ready(&[3]);
        assert_eq!(s.collision_world().unwrap().triangle_count(), original);
    }
    #[test]
    fn distant_district_revisits_evict_and_do_not_duplicate_residency() {
        let (mut s, requests, responses) = fixture(vec![info(141, 0.), info(901, 2000.), info(2201, 4000.)]);
        for lap in 0..4 {
            for (id, x) in [(141, 0.), (901, 2000.), (2201, 4000.), (901, 2000.)] {
                let position = Vec3::X * x;
                s.tick(position, Vec3::ZERO);
                assert_eq!(requests.try_recv().unwrap(), id);
                responses.send((id, prepare(scene()))).unwrap();
                s.tick(position, Vec3::ZERO);
                s.mark_visual_ready(&[id]);
                assert_eq!(s.resident.keys().copied().collect::<Vec<_>>(), vec![id]);
                assert!(s.ready());
                for _ in 0..3 { s.tick(position, Vec3::ZERO); }
                assert!(requests.try_recv().is_err());
                assert!(s.resident_bytes() <= RESIDENT_BYTES);
            }
            assert_eq!(s.loads, (lap + 1) * 4);
            assert_eq!(s.unloads, s.loads - 1);
        }
    }

    #[test]
    fn boundary_neighbor_stays_pinned_until_car_clears_contact_margin() {
        let (mut s, _, _) = fixture(vec![info(141, 0.), info(901, 10.)]);
        for id in [141, 901] {
            s.resident.insert(id, empty_surfaces());
            s.sizes.insert(id, 100);
        }
        s.mark_visual_ready(&[141, 901]);
        for x in [9., 10., 11., 20., 11., 10., 9.] {
            let plan = s.plan(Vec3::X * x, Vec3::X * 60.);
            assert!(plan.contains(&141) && plan.contains(&901));
            s.tick(Vec3::X * x, Vec3::X * 60.);
            assert_eq!(s.resident.len(), 2);
        }
    }

    #[test]
    fn empty_publication_has_no_stale_contacts_or_residency() {
        let (mut s, _, _) = fixture(vec![info(141, 0.)]);
        s.resident.insert(141, empty_surfaces());
        s.mark_visual_ready(&[141]);
        assert!(s.collision_world().unwrap().triangle_count() > 0);
        s.evict(141);
        let world = s.collision_world().unwrap();
        assert_eq!(world.triangle_count(), 0);
        assert!(!world.resident_at(Vec3::ZERO));
        assert!(world.ground_contact(Vec3::ZERO, 1., 750.).is_none());
    }

}
