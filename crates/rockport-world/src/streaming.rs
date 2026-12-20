//! Bounded Rockport residency; independent scheduling policy, not native equivalence.
mod forecast;
use forecast::Forecast;
use glam::Vec3;
use nfsmw_render::{PreparedScene, Scene, SceneUpdate};
use nfsmw_vehicle::{CollisionWorld, Triangle};
use rockport_assets::sector::{SectorInfo, SectorLoader};
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    path::Path,
    sync::{mpsc, Arc},
    thread,
};

// Installed native selectors reference at most 42 scenery packages. The
// measured individual lists fit the unchanged byte budget; transition unions
// and collision prefetch must still pass both independent admission limits.
const MAX_RESIDENT: usize = 42;
const LOAD_RADIUS: f32 = 450.;
const KEEP_RADIUS: f32 = 650.;
const RESIDENT_BYTES: u64 = 384 * 1024 * 1024;
const MAX_IN_FLIGHT: usize = 2;

pub struct Surfaces {
    pub support: Vec<Triangle>,
    pub obstacles: Vec<Triangle>,
    pub movable: Vec<bool>,
    // Visual classification only. Never changes wheel support or friction.
    sidewalks: Vec<Triangle>,
}
pub fn surfaces(scene: &Scene) -> Surfaces {
    let _profile = nfsmw_render::profile::span("stream.surfaces");
    let mut out = Surfaces {
        support: Vec::new(),
        obstacles: Vec::new(),
        movable: Vec::new(),
        sidewalks: Vec::new(),
    };
    for mesh in &scene.meshes {
        // Panoramas are background representations selected by original scene
        // visibility. They are not original road support or obstacle geometry.
        // Keep their visual assets; never synthesize chassis collisions from them.
        let solid_name = mesh
            .name
            .split(':')
            .nth(2)
            .unwrap_or("")
            .to_ascii_uppercase();
        if mesh.name.contains(":XT_")
            || mesh.name.contains(":XS_")
            || solid_name.starts_with("PAN_")
            || solid_name.starts_with("PANORAMA_")
        {
            continue;
        }
        // These placements get instance transforms or disappear on destruction.
        // Their baked poses must never pull the chase camera toward the player.
        let movable = mesh.name.ends_with(":m63") || mesh.name.ends_with(":breaker");
        let sidewalk = solid_name.starts_with("TRN_")
            && mesh.name.rsplit(':').next().is_some_and(|s| s.to_ascii_uppercase().contains("SIDEWALK"));
        for indices in mesh.indices.chunks_exact(3) {
            let p = |i: u32| Vec3::from_array(mesh.vertices[i as usize].position);
            let t = Triangle::new(p(indices[0]), p(indices[1]), p(indices[2]));
            out.obstacles.push(t);
            out.movable.push(movable);
            if sidewalk {
                out.sidewalks.push(t);
            }
            if mesh.name.contains(":TRN_") {
                out.support.push(t);
            }
        }
    }
    out
}

struct PreparedSector {
    sidewalks: Vec<Triangle>,
    props: Vec<rockport_assets::props::OriginalProp>,
    pick: Option<crate::picking::PickSector>,
    prepared: PreparedScene,
    source_bytes: u64,
    world: Arc<CollisionWorld>,
}
fn prepare(
    scene: Scene,
    collision: nfsmw_formats::collision::CollisionGeometry,
    bounds: &SectorInfo,
    materials: &crate::ground_materials::GroundMaterials<'_>,
    clearance: &nfsmw_render::TerrainClearance,
) -> Result<PreparedSector, String> {
    let _profile = nfsmw_render::profile::span("stream.prepare_collision");
    let geometry = surfaces(&scene);
    let source_bytes = nfsmw_render::scene_payload_bytes(&scene)
        + std::mem::size_of_val(geometry.sidewalks.as_slice()) as u64;
    let mut world = crate::ground_world::build_with_materials(
        collision,
        bounds,
        materials,
        geometry.obstacles,
    )?;
    world.set_movable_obstacles(geometry.movable);
    if nfsmw_render::profile::enabled() {
        nfsmw_render::profile::event(
            "collision.worker_snapshot",
            format!("{:?}", nfsmw_vehicle::profile::take_snapshot()),
        );
    }
    let prepared = nfsmw_render::prepare_stream_scene_with_clearance(scene, clearance)
        .map_err(|e| e.to_string())?;
    Ok(PreparedSector {
        sidewalks: geometry.sidewalks,
        props: Vec::new(),
        pick: None,
        prepared,
        source_bytes,
        world: Arc::new(world),
    })
}
pub struct Streaming {
    sidewalks: BTreeMap<u32, Vec<Triangle>>,
    pub props: BTreeMap<u32, Vec<rockport_assets::props::OriginalProp>>,
    editor_mode: bool,
    editor_target: Option<u32>,
    editor_settled_at: Option<Vec3>,
    pub horizon: f32,
    pub sight: Vec3,
    pub route: [Option<Vec3>; 6],
    picking: BTreeMap<u32, crate::picking::PickSector>,
    inventory: Vec<SectorInfo>,
    visibility: Option<nfsmw_formats::world_visibility::WorldVisibility>,
    scene_owners: HashMap<u32, Vec<u32>>,
    terrain_scenes: HashSet<u32>,
    recent_terrain: HashMap<u32, Vec3>,
    region_disks: HashSet<u32>,
    active_region: Option<u16>,
    visibility_history: Vec<u16>,
    visible_scenes: Option<Vec<u32>>,
    pub resident: BTreeMap<u32, Arc<CollisionWorld>>,
    visual_ready: HashSet<u32>,
    // Retain decoded sizes after eviction: budget-excluded sectors must not thrash.
    sizes: BTreeMap<u32, u64>,
    wanted: HashSet<u32>,
    last_wanted: HashMap<u32, Vec3>,
    commands: mpsc::Sender<u32>,
    results: mpsc::Receiver<(u32, Result<PreparedSector, String>)>,
    pending: VecDeque<u32>,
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
    /// A local terrain tag used by the pursuit observer. Check height too so
    /// a sidewalk below a bridge cannot report a car on the upper deck.
    pub fn on_sidewalk(&self, point: Vec3) -> bool {
        self.sidewalks.values().flatten().any(|t| {
            t.height(point).is_some_and(|h| (point.y - h).abs() < 1.0)
        })
    }

    pub fn new(root: &Path, initial: Scene) -> Result<Self, String> {
        Self::new_at(root, initial, 141, false)
    }
    pub fn new_editor(root: &Path) -> Result<Self, String> {
        let loader = SectorLoader::new(root).map_err(|error| error.to_string())?;
        Self::initialize(root, loader, None, 141, true)
    }
    pub fn new_at(
        root: &Path,
        initial: Scene,
        initial_id: u32,
        editor: bool,
    ) -> Result<Self, String> {
        let loader = SectorLoader::new(root).map_err(|error| error.to_string())?;
        Self::initialize(root, loader, Some(initial), initial_id, editor)
    }

    /// Continue streaming from the same decoder that loaded the initial Play sector.
    pub fn from_loaded_sector(
        root: &Path,
        loader: SectorLoader,
        initial: Scene,
        initial_id: u32,
    ) -> Result<Self, String> {
        Self::initialize(root, loader, Some(initial), initial_id, false)
    }

    fn initialize(
        root: &Path,
        mut loader: SectorLoader,
        initial: Option<Scene>,
        initial_id: u32,
        editor: bool,
    ) -> Result<Self, String> {
        let _profile = nfsmw_render::profile::span("stream.initialize");
        // Register authored scenery, not a hand-built geographic district mask.
        // File ranges, placements and supported geometry remain checked by the loader.
        let inventory = loader.streaming_inventory().map_err(|e| e.to_string())?;
        let terrain_scenes = loader.terrain_scenes().map_err(|e| e.to_string())?;
        let (visibility, scene_owners, region_disks) = if editor {
            (None, HashMap::new(), HashSet::new())
        } else {
            let visibility = nfsmw_formats::world_visibility::WorldVisibility::parse(
                &std::fs::read(root.join("TRACKS/L2RA.BUN")).map_err(|e| e.to_string())?,
            )
            .map_err(|e| e.to_string())?;
            let scene_owners = loader.scene_owners().map_err(|e| e.to_string())?;
            let region_disks = visibility
                .regions
                .iter()
                .filter_map(|r| scene_owners.get(&u32::from(r.id)))
                .flatten()
                .copied()
                .collect();
            (Some(visibility), scene_owners, region_disks)
        };
        if !inventory.iter().any(|s| s.id == initial_id) {
            return Err("Rockport inventory must include initial sector 141".into());
        }
        if inventory.iter().any(|s| {
            let lo = Vec3::from_array(s.bounds_min);
            let hi = Vec3::from_array(s.bounds_max);
            !lo.is_finite() || !hi.is_finite() || lo.cmpgt(hi).any()
        }) {
            return Err("invalid Rockport scenery bounds".into());
        }
        let (commands, rx) = mpsc::channel();
        let (tx, results) = mpsc::sync_channel(1);
        let attributes =
            std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).map_err(|e| e.to_string())?;
        let (initial, collision) = match initial {
            Some(scene) => (
                scene,
                loader
                    .collision_geometry(initial_id)
                    .map_err(|e| e.to_string())?,
            ),
            None => {
                let ((scene, _, _), collision) = loader
                    .load_with_collision(initial_id)
                    .map_err(|e| e.to_string())?;
                (scene, collision)
            }
        };
        if nfsmw_render::scene_payload_bytes(&initial) > RESIDENT_BYTES {
            return Err("initial sector exceeds residency budget".into());
        }
        let initial_pick = editor.then(|| crate::picking::PickSector::new(&initial));
        let clearance = loader.terrain_clearance().map_err(|e| e.to_string())?;
        let materials = crate::ground_materials::GroundMaterials::new(&attributes)
            .map_err(|error| error.to_string())?;
        let initial = prepare(
            initial,
            collision,
            inventory.iter().find(|s| s.id == initial_id).unwrap(),
            &materials,
            &clearance,
        )?;
        drop(materials);
        let worker_inventory = inventory.clone();
        let initial_props = loader
            .load_prop_registrations(initial_id)
            .map_err(|e| e.to_string())?;
        // The decoder owns the file/cache, and can begin the next sector
        // while the second worker builds collision and batches the first.
        // Rendezvous handoff + two outstanding requests bounds staging.
        let (decoded_tx, decoded_rx) = mpsc::sync_channel(0);
        thread::Builder::new()
            .name("rockport-assets".into())
            .spawn(move || {
                while let Ok(id) = rx.recv() {
                    nfsmw_render::profile::event("stream.load.begin", format!("sector={id}"));
                    let load = nfsmw_render::profile::span("stream.worker.load");
                    let decoded = (|| -> Result<_, String> {
                        let _decode = nfsmw_render::profile::span("stream.worker.decode");
                        let ((scene, _, _), collision) =
                            loader.load_with_collision(id).map_err(|e| e.to_string())?;
                        let props = loader.load_prop_registrations(id).map_err(|e| e.to_string())?;
                        Ok((scene, collision, props))
                    })();
                    if decoded_tx.send((id, decoded, load)).is_err() {
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        thread::Builder::new()
            .name("rockport-prepare".into())
            .spawn(move || {
                let materials = crate::ground_materials::GroundMaterials::new(&attributes)
                    .map_err(|error| error.to_string());
                while let Ok((id, decoded, load)) = decoded_rx.recv() {
                    let result = decoded.and_then(|(scene, collision, props)| {
                        let _prepare = nfsmw_render::profile::span("stream.worker.prepare");
                        let bounds = worker_inventory
                            .iter()
                            .find(|s| s.id == id)
                            .ok_or("collision outside registered sectors")?;
                        let pick = editor.then(|| crate::picking::PickSector::new(&scene));
                        let mut result = prepare(
                            scene,
                            collision,
                            bounds,
                            materials.as_ref().map_err(Clone::clone)?,
                            &clearance,
                        )?;
                        result.props = props;
                        result.pick = pick;
                        Ok(result)
                    });
                    drop(load);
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
        sizes.insert(initial_id, initial.source_bytes);
        let mut resident = BTreeMap::new();
        resident.insert(initial_id, initial.world);
        Ok(Self {
            props: BTreeMap::from([(initial_id, initial_props)]),
            sidewalks: BTreeMap::from([(initial_id, initial.sidewalks)]),
            editor_mode: editor,
            editor_target: None,
            editor_settled_at: None,
            horizon: 3.,
            sight: Vec3::ZERO,
            route: [None; 6],
            picking: initial_pick.into_iter().map(|p| (initial_id, p)).collect(),
            inventory,
            visibility,
            scene_owners,
            terrain_scenes,
            recent_terrain: HashMap::new(),
            region_disks,
            active_region: None,
            visibility_history: Vec::new(),
            visible_scenes: None,
            resident,
            visual_ready: if editor {
                HashSet::new()
            } else {
                HashSet::from([initial_id])
            },
            sizes,
            wanted: HashSet::from([initial_id]),
            last_wanted: HashMap::new(),
            commands,
            results,
            pending: VecDeque::new(),
            failed: HashSet::new(),
            updates: vec![SceneUpdate::PreparedLoad {
                id: initial_id,
                prepared: initial.prepared,
            }],
            loads: 1,
            unloads: 0,
            error: None,
        })
    }

    pub fn visually_ready(&self, id: u32) -> bool {
        self.visual_ready.contains(&id) && self.resident.contains_key(&id)
    }
    pub fn registry(&self) -> &[SectorInfo] {
        &self.inventory
    }
    pub fn navigate_to(&mut self, id: u32) -> Option<Vec3> {
        let sector = self.inventory.iter().find(|s| s.id == id)?;
        let center =
            (Vec3::from_array(sector.bounds_min) + Vec3::from_array(sector.bounds_max)) * 0.5;
        self.editor_target = Some(id);
        self.editor_settled_at = None;
        self.failed.remove(&id);
        Some(center)
    }
    pub fn retry_failed(&mut self) {
        self.editor_settled_at = None;
        self.failed.clear();
        self.error = None;
    }
    pub fn failed_ids(&self) -> Vec<u32> {
        let mut ids: Vec<_> = self.failed.iter().copied().collect();
        ids.sort_unstable();
        ids
    }
    fn editor_plan(&self, eye: Vec3) -> Vec<u32> {
        let mut ranked: Vec<_> = self
            .inventory
            .iter()
            .filter(|s| !self.failed.contains(&s.id))
            .map(|s| {
                let center =
                    (Vec3::from_array(s.bounds_min) + Vec3::from_array(s.bounds_max)) * 0.5;
                (s.id, distance(s, eye), center.distance(eye))
            })
            .filter(|(id, d, _)| *d < LOAD_RADIUS || Some(*id) == self.editor_target)
            .collect();
        ranked.sort_by(|a, b| {
            (Some(b.0) == self.editor_target)
                .cmp(&(Some(a.0) == self.editor_target))
                .then(a.1.total_cmp(&b.1))
                .then(a.2.total_cmp(&b.2))
                .then(a.0.cmp(&b.0))
        });
        let mut bytes = 0;
        let mut result = Vec::new();
        for (id, _, _) in ranked {
            let size = self.sizes.get(&id).copied().unwrap_or(0);
            if result.len() < MAX_RESIDENT && bytes + size <= RESIDENT_BYTES {
                result.push(id);
                bytes += size;
            }
        }
        result
    }
    #[cfg(test)]
    fn plan(&self, position: Vec3, velocity: Vec3) -> Vec<u32> {
        self.plan_with_target(position, velocity, &[])
    }

    #[cfg(test)]
    fn plan_with_target(&self, position: Vec3, velocity: Vec3, vehicles: &[(Vec3, Vec3)]) -> Vec<u32> {
        self.rank(position, velocity, vehicles, &self.forecast(position, velocity))
    }

    fn rank(
        &self,
        position: Vec3,
        velocity: Vec3,
        vehicles: &[(Vec3, Vec3)],
        preview: &Forecast,
    ) -> Vec<u32> {
        if self.editor_mode {
            return self.editor_plan(position);
        }
        // Never let look-ahead priority displace a sector under/around the car.
        let motion = velocity.with_y(0.).clamp_length_max(105.) * self.horizon.clamp(2., 5.);
        let ahead = position + motion;
        // M6.2 host residency guard: a wall owner may have no nearby road and
        // its geometry can extend outside its visual sector bounds. Retain
        // existing nearby physical resources independently of camera visibility.
        // The 4 m body envelope and quarter-second forecast are host scheduling
        // margins, not native constants; admission limits remain unchanged.
        let collision_ahead = position + velocity * 0.25;
        let collision_min = position.min(collision_ahead) - Vec3::splat(4.);
        let collision_max = position.max(collision_ahead) + Vec3::splat(4.);
        let collision_pins: HashSet<_> = self
            .resident
            .iter()
            .filter_map(|(&id, world)| {
                (!world
                    .static_triangles_near(collision_min, collision_max)
                    .is_empty())
                .then_some(id)
            })
            .collect();
        let mut road_distances = HashMap::<u32, (f32, f32)>::new();
        if let Some(v) = &self.visibility {
            for region in &v.regions {
                let proximity = |p: Vec3| {
                    let point = [p.x, -p.z];
                    if region.near_bounds(point, LOAD_RADIUS) {
                        region.distance(point)
                    } else {
                        f32::INFINITY
                    }
                };
                let current = proximity(position);
                let forecast = if motion == Vec3::ZERO { current } else { current.min(proximity(ahead)) };
                if !forecast.is_finite() {
                    continue;
                }
                for id in self
                    .scene_owners
                    .get(&u32::from(region.id))
                    .into_iter()
                    .flatten()
                {
                    road_distances
                        .entry(*id)
                        .and_modify(|d| {
                            d.0 = d.0.min(current);
                            d.1 = d.1.min(forecast);
                        })
                        .or_insert((current, forecast));
                }
            }
        }
        // A civilian pursuit can move several sectors away from the parked
        // player. Rank its road owners after local player support and before
        // distant scenery, without changing camera visibility or budgets.
        let mut pursuit_distance = HashMap::<u32, f32>::new();
        if let Some(v) = &self.visibility {
            for &(at, motion) in vehicles {
                // Include the next road even when the heading still points
                // along the approach to a turn. Decode closer boundaries
                // first, independently of distance from the camera.
                let radius = (motion.length() * 3.).clamp(45., 120.);
                for region in &v.regions {
                    if !region.near_bounds([at.x, -at.z], radius) {
                        continue;
                    }
                    let gap = region.distance([at.x, -at.z]);
                    if gap <= radius {
                        if let Some(owners) = self.scene_owners.get(&u32::from(region.id)) {
                            for &id in owners {
                                pursuit_distance.entry(id).and_modify(|d| *d = d.min(gap)).or_insert(gap);
                            }
                        }
                    }
                }
                for p in [at, at + motion.clamp_length_max(60.) * 2.] {
                    if let Some(region) = v.select([p.x, -p.z], None) {
                        if let Some(owners) = self.scene_owners.get(&u32::from(region.id)) {
                            let gap = p.distance(at);
                            for &id in owners {
                                pursuit_distance.entry(id).and_modify(|d| *d = d.min(gap)).or_insert(gap);
                            }
                        }
                    }
                }
            }
        }
        // Bridge decks and overlapping road polygons can have different
        // collision and scene owners. Keep the actual supporting sector
        // eligible even when the visibility selector changes under a car.
        for (&id, world) in &self.resident {
            if vehicles.iter().any(|&(at, _)| {
                world.resident_at(at) && world.ground_contact(at, 2., 3.).is_some()
            }) {
                pursuit_distance.insert(id, 0.);
            }
        }
        #[derive(PartialEq, Eq, PartialOrd, Ord)]
        enum Priority {
            Contact,
            Road,
            LocalTerrain,
            FutureRoad,
            Visible,
            FutureTerrain,
            FutureScenery,
            Spare,
        }
        // A long route or several distant pursuits can together exhaust
        // residency. Keep immediate crossings ahead of nearby terrain, but
        // do not evict that terrain for a road several seconds away.
        let imminent = (velocity.with_y(0.).length() * 1.5).clamp(60., 160.);
        let mut ranked: Vec<_> = self
            .inventory
            .iter()
            .filter_map(|s| {
                let id = s.id;
                let visible = preview.current.contains(&id);
                let approaching = preview.approaching.get(&id).copied();
                let crossing = preview.roads.get(&id).copied();
                let pursuit = pursuit_distance.contains_key(&id);
                let road = road_distances.get(&id).copied();
                if self.visibility.is_some()
                    && !visible && approaching.is_none() && crossing.is_none()
                    && !pursuit && !collision_pins.contains(&id)
                    && road.is_none()
                    && !self.resident.contains_key(&id)
                {
                    return None;
                }
                let gap = distance(s, position);
                let (current, forecast) = road.unwrap_or_else(|| {
                    if self.region_disks.contains(&id) {
                        (f32::INFINITY, f32::INFINITY)
                    } else {
                        (gap, gap.min(distance(s, ahead)))
                    }
                });
                // A package can include scenery far outside its road polygon.
                // Such a broad AABB must not pin invisible remote roads ahead
                // of the selected local bridge/tunnel/support packages.
                let local_road = (self.visibility.is_none() || road.is_some()) && current <= 12.;
                let contact = self.resident.get(&s.id).is_some_and(|world| {
                    gap <= 12.
                        && [
                            Vec3::ZERO,
                            Vec3::new(-2., 0., -2.),
                            Vec3::new(-2., 0., 2.),
                            Vec3::new(2., 0., -2.),
                            Vec3::new(2., 0., 2.),
                        ]
                        .iter()
                        .any(|offset| world.ground_contact(position + *offset, 2., 3.).is_some())
                });
                let terrain = preview.terrain.contains(&id);
                // Weigh progress along the path as well as proximity to its
                // endpoint so the far end cannot starve the next crossing.
                let along = gap.min(distance(s, ahead) + 0.35 * motion.length());
                let actor_gap = pursuit_distance.get(&id).copied().unwrap_or(f32::INFINITY);
                let road_gap = crossing.unwrap_or(f32::INFINITY).min(actor_gap);
                let (priority, score) = if local_road || contact || collision_pins.contains(&id) {
                    (Priority::Contact, current)
                } else if crossing.is_some_and(|d| d <= imminent) || actor_gap <= 45. {
                    (Priority::Road, road_gap)
                } else if terrain && (visible || approaching.is_some()) && along < 160. {
                    (Priority::LocalTerrain, along)
                } else if pursuit || crossing.is_some() {
                    (Priority::FutureRoad, road_gap)
                } else if visible {
                    (Priority::Visible, along)
                } else if let Some(entry) = approaching {
                    let group = if terrain { Priority::FutureTerrain } else { Priority::FutureScenery };
                    (group, entry + along)
                } else if forecast < LOAD_RADIUS && (self.visibility.is_none() || road.is_some()) {
                    (Priority::Spare, forecast)
                } else {
                    return None;
                };
                // Give equally useful work already decoded or in flight a
                // small lead, avoiding thrash at bends and package limits.
                let keep = self.resident.contains_key(&id) || self.pending.contains(&id);
                let score = if keep && priority >= Priority::Visible { score - 35. } else { score };
                Some((id, priority, score))
            })
            .collect();
        ranked.sort_unstable_by(|a, b| {
            a.1.cmp(&b.1)
                .then(a.2.total_cmp(&b.2))
                .then(a.0.cmp(&b.0))
        });
        let mut plan = Vec::new();
        let mut bytes = 0;
        // Always retain actual contact owners even when visibility changes.
        for &(id, ref priority, _) in &ranked {
            if *priority == Priority::Contact && self.resident.contains_key(&id) {
                plan.push(id);
                bytes += self.sizes.get(&id).copied().unwrap_or(0);
            }
        }
        for (id, _, _) in ranked {
            if plan.contains(&id) || self.failed.contains(&id) {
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
    fn admit(&mut self, id: u32, sector: PreparedSector, position: Vec3, plan: &[u32]) {
        let bytes = sector.source_bytes;
        // The plan already accounts for this sector's actual size and all
        // contact pins. Only reclaim space outside that plan, farthest first.
        let mut evictable: Vec<_> = self.inventory.iter()
            .filter(|s| self.resident.contains_key(&s.id) && !plan.contains(&s.id))
            .map(|s| (s.id, distance(s, position)))
            .collect();
        evictable.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (old, _) in evictable {
            if self.resident_bytes() + bytes <= RESIDENT_BYTES && self.resident.len() < MAX_RESIDENT {
                break;
            }
            self.evict(old);
        }
        if self.resident_bytes() + bytes > RESIDENT_BYTES || self.resident.len() >= MAX_RESIDENT {
            return;
        }
        if let Some(pick) = sector.pick {
            let used: usize = self.picking.values().map(|p| p.bytes).sum();
            if used + pick.bytes <= 64 * 1024 * 1024 {
                self.picking.insert(id, pick);
            } else {
                self.error = Some("Editor picking budget exceeded; geometry is visible but not selectable".into());
            }
        }
        self.props.insert(id, sector.props);
        self.sidewalks.insert(id, sector.sidewalks);
        self.resident.insert(id, sector.world);
        nfsmw_render::profile::event(
            "stream.admit",
            format!("sector={id},bytes={bytes},resident={}", self.resident.len()),
        );
        self.updates.push(SceneUpdate::PreparedLoad { id, prepared: sector.prepared });
        self.loads += 1;
    }
    fn evict(&mut self, id: u32) {
        self.last_wanted.remove(&id);
        self.props.remove(&id);
        self.sidewalks.remove(&id);
        self.picking.remove(&id);
        if self.resident.remove(&id).is_some() {
            self.visual_ready.remove(&id);
            nfsmw_render::profile::event("stream.evict", format!("sector={id}"));
            self.updates.push(SceneUpdate::Unload { id });
            self.unloads += 1;
        }
    }
    /// Poll decoded work without blocking rendering. Returns whether collision changed.
    pub fn tick(&mut self, position: Vec3, velocity: Vec3) -> bool {
        self.tick_with_view(position, velocity, position)
    }
    /// Residency follows the car; native scene visibility follows the camera.
    pub fn tick_with_view(&mut self, position: Vec3, velocity: Vec3, view: Vec3) -> bool {
        self.tick_with_pursuit(position, velocity, view, &[])
    }

    pub fn tick_with_pursuit(&mut self, position: Vec3, velocity: Vec3, view: Vec3, vehicles: &[(Vec3, Vec3)]) -> bool {
        let _profile = nfsmw_render::profile::span("stream.tick");
        if self.editor_settled_at == Some(position) {
            return false;
        }
        self.editor_settled_at = None;
        let mut changed = false;
        if self.editor_mode
            && self.editor_target.is_some_and(|id| {
                self.inventory
                    .iter()
                    .find(|s| s.id == id)
                    .is_none_or(|s| distance(s, position) > KEEP_RADIUS)
            })
        {
            self.editor_target = None;
        }
        if let Some(v) = &self.visibility {
            let selected = v.select_ordered([view.x, -view.z], &self.visibility_history);
            self.active_region = selected.map(|r| r.id);
            if let Some(id) = self.active_region {
                self.visibility_history.retain(|old| *old != id);
                self.visibility_history.insert(0, id);
            }
        }
        let mut preview = self.forecast(position, velocity);
        if self.visibility.is_some() {
            self.updates.push(SceneUpdate::LookAhead {
                position: position.to_array(),
                velocity: velocity.to_array(),
            });
            // Keep the previous stretch of road visible through camera lag,
            // switchbacks and short gaps between authored selectors. Historical
            // scenes get no new residency priority and cannot pin a package.
            let mut scenes = std::mem::take(&mut preview.scenes);
            for &id in &scenes {
                if self.terrain_scenes.contains(&id) {
                    self.recent_terrain.insert(id, position);
                }
            }
            self.recent_terrain.retain(|_, p| p.distance_squared(position) <= 90. * 90.);
            scenes.extend(self.recent_terrain.keys().copied());
            scenes.sort_unstable();
            scenes.dedup();
            if self.visible_scenes.as_ref() != Some(&scenes) {
                self.updates.push(SceneUpdate::Visibility {
                    scene_ids: scenes.clone(),
                });
                self.visible_scenes = Some(scenes);
            }
        }
        // At most one GPU publication at a time. Re-evaluate a completed
        // request against the current path and actual size before evicting
        // anything. A reset/turn can make either outstanding job obsolete.
        let mut staged = None;
        if self.resident.keys().all(|id| self.visual_ready.contains(id)) {
            match self.results.try_recv() {
                Ok((id, result)) => {
                    nfsmw_render::profile::event(
                        "stream.receive",
                        format!("sector={id},position={position:?},resident={}", self.resident.len()),
                    );
                    match result {
                        Ok(sector) if sector.source_bytes <= RESIDENT_BYTES => {
                            self.sizes.insert(id, sector.source_bytes);
                            staged = Some((id, sector));
                        }
                        other => {
                            self.pending.retain(|&p| p != id);
                            self.failed.insert(id);
                            let error = other.err().unwrap_or_else(|| "exceeds residency budget".into());
                            self.error = Some(format!("sector {id}: {error}"));
                            eprintln!("Rockport streaming: {:?}", self.error);
                        }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) if !self.pending.is_empty() => {
                    self.pending.clear();
                    self.error = Some("Rockport asset worker disconnected".into());
                }
                Err(_) => {}
            }
        }
        let plan = self.rank(position, velocity, vehicles, &preview);
        if let Some((id, sector)) = staged {
            // Keep the in-flight tie-break through the last ranking pass.
            // Otherwise a sector can lose its spot solely by completing.
            self.pending.retain(|&p| p != id);
            if plan.contains(&id) && !self.resident.contains_key(&id) {
                self.admit(id, sector, position, &plan);
                changed = true;
            }
        }
        self.wanted.clear();
        self.wanted.extend(plan.iter().copied());
        for &id in &plan {
            if self.resident.contains_key(&id) {
                self.last_wanted.insert(id, position);
            }
        }
        let evict: Vec<_> = self
            .inventory
            .iter()
            .filter(|s| {
                self.resident.contains_key(&s.id)
                    && !self.wanted.contains(&s.id)
                    && distance(s, position) > KEEP_RADIUS
                    && (self.editor_mode || self.last_wanted.get(&s.id)
                        .is_none_or(|p| p.distance_squared(position) > 140. * 140.))
            })
            .map(|s| s.id)
            .collect();
        for id in evict {
            self.evict(id);
            changed = true;
        }
        for &id in &plan {
            if self.pending.len() == MAX_IN_FLIGHT {
                break;
            }
            if self.resident.contains_key(&id) || self.pending.contains(&id) {
                continue;
            }
            if self.commands.send(id).is_err() {
                self.error = Some("Rockport asset worker disconnected".into());
                break;
            }
            self.pending.push_back(id);
        }
        if self.editor_mode && self.ready() {
            self.editor_settled_at = Some(position);
        }
        changed
    }
    /// Bounds-overlapping sectors; overlaps are reported rather than inventing
    /// a unique native active-sector identity from render metadata.
    pub fn pick(&self, origin: Vec3, direction: Vec3) -> Option<crate::picking::PickHit> {
        self.picking
            .iter()
            .filter(|(id, _)| self.visual_ready.contains(id))
            .filter_map(|(&id, sector)| {
                sector.hit(id, origin, direction, self.visible_scenes.as_deref())
            })
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
    }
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
        self.pending.front().copied()
    }
    pub fn ready(&self) -> bool {
        self.pending.is_empty()
            && self
                .wanted
                .iter()
                .all(|id| self.resident.contains_key(id) && self.visual_ready.contains(id))
    }
    pub fn take_updates(&mut self) -> Vec<SceneUpdate> {
        std::mem::take(&mut self.updates)
    }
    pub fn waiting(&self) -> bool {
        !self.pending.is_empty()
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
        let published: Vec<_> = self
            .resident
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
            sidewalks: geometry.sidewalks,
            props: Vec::new(),
            pick: None,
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
                environment: None,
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
    #[test]
    fn chase_ignores_baked_prop_positions_but_keeps_the_wall_and_visibility_rays() {
        let mut scene = scene();
        let template = scene.meshes.pop().unwrap();
        for (name, y) in [
            ("141:1:XO_POLE:metal:m63", 1.),
            ("141:2:XO_SIGN:board:breaker", 2.),
            ("141:3:XB_WALL:brick", 4.),
        ] {
            let mut mesh = template.clone();
            mesh.name = name.into();
            for vertex in &mut mesh.vertices {
                vertex.position[1] = y;
            }
            scene.meshes.push(mesh);
        }
        let geometry = surfaces(&scene);
        let mut world = CollisionWorld::from_collision_surfaces(vec![], geometry.obstacles).unwrap();
        world.set_movable_obstacles(geometry.movable);
        let world = CollisionWorld::from_sectors(vec![Arc::new(world)]).unwrap();
        let start = Vec3::new(0.25, 0., 0.25);
        let end = start + Vec3::Y * 5.;
        assert_eq!(world.segment_hit(start, end, 0.), Some(1.));
        assert_eq!(world.camera_fraction(start, start + Vec3::Y * 3., 0.3), 1.);
        assert!((world.camera_fraction(start, end, 0.3) * 5. - 3.7).abs() < 1e-4);
    }

    type ResponseSender = mpsc::SyncSender<(u32, Result<PreparedSector, String>)>;
    fn fixture(inventory: Vec<SectorInfo>) -> (Streaming, mpsc::Receiver<u32>, ResponseSender) {
        let (commands, requests) = mpsc::channel();
        let (responses, results) = mpsc::sync_channel(1);
        (
            Streaming {
                sidewalks: BTreeMap::new(),
                props: BTreeMap::new(),
                editor_mode: false,
                editor_target: None,
                editor_settled_at: None,
                horizon: 3.,
                sight: Vec3::ZERO,
                route: [None; 6],
                picking: BTreeMap::new(),
                inventory,
                visibility: None,
                scene_owners: HashMap::new(),
                terrain_scenes: HashSet::new(),
                recent_terrain: HashMap::new(),
                region_disks: HashSet::new(),
                active_region: None,
                visibility_history: Vec::new(),
                visible_scenes: None,
                resident: BTreeMap::new(),
                visual_ready: HashSet::new(),
                sizes: BTreeMap::new(),
                wanted: HashSet::new(),
                last_wanted: HashMap::new(),
                commands,
                results,
                pending: VecDeque::new(),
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
    fn sidewalk_uses_terrain_material_and_rejects_other_decks() {
        let (mut stream, _, _) = fixture(vec![info(1, 0.)]);
        let mut mesh = scene();
        mesh.meshes[0].name = "101:29:TRN_CT_ROAD:SPEC_TRNS_All_LZ_SidewalkA_01".into();
        stream.sidewalks.insert(1, surfaces(&mesh).sidewalks);
        assert!(stream.on_sidewalk(Vec3::new(0.25, 0.1, 0.25)));
        assert!(!stream.on_sidewalk(Vec3::new(0.25, 4., 0.25)));
        assert!(!stream.on_sidewalk(Vec3::new(0.9, 0., 0.9)));
        mesh.meshes[0].name = "101:29:XO_SidewalkRailing:Metal".into();
        assert!(surfaces(&mesh).sidewalks.is_empty());
        stream.evict(1);
        assert!(!stream.on_sidewalk(Vec3::new(0.25, 0.1, 0.25)));
    }
    #[test]
    fn editor_visits_distant_registry_and_reloads_without_road_visibility() {
        let (mut stream, requests, responses) =
            fixture(vec![info(141, 0.), info(777, 5000.), info(999, -5000.)]);
        stream.editor_mode = true;
        for id in [141, 777, 999, 141] {
            let eye = stream.navigate_to(id).unwrap();
            stream.tick(eye, Vec3::ZERO);
            assert_eq!(requests.recv().unwrap(), id);
            responses.send((id, prepare(scene()))).unwrap();
            stream.tick(eye, Vec3::ZERO);
            stream.mark_visual_ready(&[id]);
            assert!(stream.visually_ready(id));
            assert!(stream.ready());
        }
        assert_eq!(stream.loads, 4);
        assert!(stream.unloads >= 3);
    }
    #[test]
    #[ignore = "requires original game installation"]
    fn editor_registry_all_spatial_sectors_are_reachable() {
        let root = std::env::var_os("NFS_MW_ROOT")
            .or_else(|| std::env::var_os("NFSMW_GAME_ROOT"))
            .expect("game root");
        let mut loader = SectorLoader::new(Path::new(&root)).unwrap();
        let (mut stream, _, _) = fixture(loader.streaming_inventory().unwrap());
        stream.editor_mode = true;
        assert_eq!(stream.registry().len(), 605);
        let ids: Vec<_> = stream.registry().iter().map(|s| s.id).collect();
        for id in ids {
            let eye = stream.navigate_to(id).unwrap();
            assert!(
                stream.plan(eye, Vec3::ZERO).contains(&id),
                "unreachable {id}"
            );
        }
    }
    #[test]
    fn long_forecasts_cannot_starve_an_adjacent_terrain_sheet() {
        let (mut s, _, _) = fixture(vec![info(1, 0.), info(2, 50.), info(3, 80.), info(4, 350.)]);
        for id in 1..=4 {
            s.sizes.insert(id, RESIDENT_BYTES / 3);
        }
        let mut forecast = Forecast::default();
        forecast.terrain.insert(3);
        forecast.current.insert(3);
        forecast.roads.extend([(2, 50.), (4, 350.)]);
        let plan = s.rank(Vec3::ZERO, Vec3::X * 90., &[], &forecast);
        assert_eq!(plan, [1, 2, 3]);
    }

    #[test]
    fn budget_pressure_preserves_current_ground_and_does_not_thrash_far_sector() {
        let (mut s, requests, responses) = fixture(vec![info(1, 0.), info(2, 400.), info(3, 30.)]);
        for id in [1, 2] {
            s.resident.insert(id, empty_surfaces());
            s.sizes.insert(id, RESIDENT_BYTES / 2);
        }
        s.mark_visual_ready(&[1, 2]);
        s.pending.push_back(3);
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
        s.pending.push_back(9);
        responses.send((9, prepare(scene()))).unwrap();
        assert!(!s.tick(Vec3::ZERO, Vec3::ZERO));
        assert!(s.resident.contains_key(&1));
        assert!(!s.resident.contains_key(&9));
        assert!(s.take_updates().is_empty());
        assert!(requests.try_recv().is_err());
        assert!(s.ready());
    }
    #[test]
    fn teleport_discards_both_pipeline_jobs_and_reschedules_the_new_road() {
        let (mut s, requests, responses) =
            fixture(vec![info(1, 0.), info(2, 80.), info(3, 3000.)]);
        s.tick(Vec3::ZERO, Vec3::ZERO);
        assert_eq!(requests.try_recv().unwrap(), 1);
        assert_eq!(requests.try_recv().unwrap(), 2);
        let destination = Vec3::X * 3000.;
        for old in [1, 2] {
            responses.send((old, prepare(scene()))).unwrap();
            assert!(!s.tick(destination, Vec3::ZERO));
            assert!(s.take_updates().is_empty());
        }
        assert_eq!(requests.try_recv().unwrap(), 3);
        assert!(requests.try_recv().is_err());
        responses.send((3, prepare(scene()))).unwrap();
        assert!(s.tick(destination, Vec3::ZERO));
        assert!(!s.ready());
        s.mark_visual_ready(&[3]);
        assert!(s.ready());
    }
    #[test]
    fn decoding_overlaps_preparation_and_upload_but_publication_waits() {
        let (mut s, requests, responses) = fixture(vec![info(1, 0.), info(2, 50.), info(3, 70.)]);
        s.tick(Vec3::ZERO, Vec3::ZERO);
        assert_eq!(requests.try_recv().unwrap(), 1);
        assert_eq!(requests.try_recv().unwrap(), 2);
        assert!(requests.try_recv().is_err());
        responses.send((1, prepare(scene()))).unwrap();
        s.tick(Vec3::ZERO, Vec3::ZERO);
        assert_eq!(requests.try_recv().unwrap(), 3);
        responses.send((2, prepare(scene()))).unwrap();
        assert!(!s.tick(Vec3::ZERO, Vec3::ZERO));
        assert_eq!(s.loads, 1);
        assert!(requests.try_recv().is_err());
        s.mark_visual_ready(&[1]);
        assert!(s.tick(Vec3::ZERO, Vec3::ZERO));
        assert_eq!(s.loads, 2);
        assert!(requests.try_recv().is_err());
    }
    #[test]
    fn fast_drive_prefetches_three_seconds_without_displacing_current_ground() {
        let (mut s, _, _) = fixture(vec![info(1, 0.), info(2, 680.), info(3, 730.)]);
        let velocity = Vec3::X * (300. / 3.6);
        assert_eq!(s.plan(Vec3::ZERO, Vec3::ZERO), vec![1]);
        assert_eq!(s.plan(Vec3::ZERO, velocity), vec![1, 2]);
        assert_eq!(s.plan(Vec3::ZERO, velocity * 3.), vec![1, 2, 3]);
        s.resident.insert(1, empty_surfaces());
        s.sizes.insert(1, RESIDENT_BYTES);
        s.sizes.insert(2, 1);
        assert_eq!(s.plan(Vec3::ZERO, velocity), vec![1]);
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
    fn airborne_wall_owner_is_retained_outside_visual_bounds_until_clear() {
        let (mut s, _, _) = fixture(vec![info(1, 0.), info(2, 2000.)]);
        let mut wall = CollisionWorld::unloaded();
        wall.set_static_geometry(vec![nfsmw_vehicle::static_collision::CollisionTriangle {
            triangle: Triangle::new(
                Vec3::new(1., 90., -5.),
                Vec3::new(1., 110., -5.),
                Vec3::new(1., 100., 5.),
            ),
            sector: 2,
            resource: 0,
            triangle_id: 0x8000_0000,
            material: 0,
            owner: None,
        }])
        .unwrap();
        s.resident.insert(2, Arc::new(wall));
        s.sizes.insert(2, RESIDENT_BYTES);
        s.sizes.insert(1, 100);
        assert_eq!(s.plan(Vec3::new(0., 100., 0.), Vec3::ZERO), vec![2]);
        assert!(!s.plan(Vec3::new(30., 100., 0.), Vec3::ZERO).contains(&2));
        s.editor_mode = true;
        assert!(!s.plan(Vec3::new(0., 100., 0.), Vec3::ZERO).contains(&2));
    }
    #[test]
    fn prepared_sector_is_not_collision_resident_until_gpu_ready() {
        let (mut s, _, responses) = fixture(vec![info(1, 0.), info(3, 30.)]);
        s.resident.insert(1, empty_surfaces());
        s.sizes.insert(1, 100);
        s.mark_visual_ready(&[1]);
        let original = s.collision_world().unwrap().triangle_count();
        s.pending.push_back(3);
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
        let (mut s, requests, responses) =
            fixture(vec![info(141, 0.), info(901, 2000.), info(2201, 4000.)]);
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
                for _ in 0..3 {
                    s.tick(position, Vec3::ZERO);
                }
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
    #[ignore = "requires installed game collision packages"]
    fn installed_pursuit_support_owners() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut loader = SectorLoader::new(&root).unwrap();
        let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let materials = crate::ground_materials::GroundMaterials::new(&attributes).unwrap();
        let inventory = loader.streaming_inventory().unwrap();
        // Last supported pose and the horizontal location of the subsequent
        // fall, sampled at road height in each case.
        let samples = [
            Vec3::new(4801.55, 13.70, -1062.09), Vec3::new(4798.28, 13.70, -1042.78),
            Vec3::new(382.55, 166.10, -2476.98), Vec3::new(397.64, 166.10, -2467.16),
        ];
        let mut owners = [vec![], vec![], vec![], vec![]];
        let mut crossing = [0; 21];
        for sector in &inventory {
            if samples.iter().all(|&at| super::distance(sector, at) > 30.) { continue; }
            let world = super::prepare(loader.load(sector.id).unwrap().0,
                loader.collision_geometry(sector.id).unwrap(), sector, &materials,
                &nfsmw_render::TerrainClearance::default()).unwrap().world;
            for (i, owner) in crossing.iter_mut().enumerate() {
                let at = samples[0].lerp(samples[1], i as f32 / 20.);
                if world.ground_height(at, 3., 4.).is_some() { *owner = sector.id; }
            }
            for (list, &at) in owners.iter_mut().zip(&samples) {
                if let Some(y) = world.ground_height(at, 3., 4.) {
                    list.push((sector.id, y));
                }
            }
        }
        eprintln!("Pursuit support owners {owners:?}, crossing {crossing:?}");
        assert!(crossing.iter().all(|&id| id != 0));
        assert!(owners[0].iter().any(|v| v.0 == 1675));
        assert!(owners[1].iter().any(|v| v.0 == 1665));
        assert!(owners[2].iter().any(|v| v.0 == 141));
    }

    #[test]
    #[ignore = "requires original installed game assets"]
    fn installed_forecast_prioritizes_the_next_road_without_revealing_its_panorama() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut loader = SectorLoader::new(&root).unwrap();
        let (mut stream, requests, _) = fixture(loader.streaming_inventory().unwrap());
        stream.visibility = Some(nfsmw_formats::world_visibility::WorldVisibility::parse(
            &std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap(),
        ).unwrap());
        stream.scene_owners = loader.scene_owners().unwrap();
        stream.terrain_scenes = loader.terrain_scenes().unwrap();
        let spawn = Vec3::new(373., 166., -2468.);
        let speed = Vec3::Z * 100.;
        // 101 -> 103 -> 904. The last selector owns terrain scene 904
        // and can see PAN scene 197, which overlaps the initial road.
        stream.tick(spawn, speed);
        assert_eq!(requests.try_recv().unwrap(), 141);
        assert_eq!(requests.try_recv().unwrap(), 143);
        let visible = stream.visible_scenes.as_ref().unwrap();
        assert!(visible.contains(&101) && visible.contains(&904));
        assert!(!visible.contains(&197));
        let preview = stream.forecast(spawn, speed);
        assert!(preview.roads[&143] < preview.roads[&944]);
        assert!(!stream.forecast(spawn, -speed).roads.contains_key(&944));
        assert!(!stream.forecast(spawn, speed / 3.).roads.contains_key(&944));
        // A brief camera excursion out of bounds should retain the car's
        // terrain, then let an expired approach disappear after travel.
        stream.tick_with_view(spawn, Vec3::ZERO, Vec3::splat(1.0e5));
        assert!(stream.visible_scenes.as_ref().unwrap().contains(&904));
        stream.tick(spawn - Vec3::X * 95., Vec3::ZERO);
        assert!(!stream.visible_scenes.as_ref().unwrap().contains(&904));
    }

    #[test]
    #[ignore = "requires original installed game assets"]
    fn original_industrial_visibility_prioritizes_support_over_remote_road_packages() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
        let root = Path::new(&root);
        let mut loader = SectorLoader::new(root).unwrap();
        let (mut stream, _, _) = fixture(loader.streaming_inventory().unwrap());
        let visibility = nfsmw_formats::world_visibility::WorldVisibility::parse(
            &std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap(),
        )
        .unwrap();
        stream.scene_owners = loader.scene_owners().unwrap();
        stream.terrain_scenes = loader.terrain_scenes().unwrap();
        stream.region_disks = visibility
            .regions
            .iter()
            .filter_map(|r| stream.scene_owners.get(&u32::from(r.id)))
            .flatten()
            .copied()
            .collect();
        stream.visibility = Some(visibility);
        let position = Vec3::new(2253.4583, 133.83855, -931.2083);
        let plan = stream.plan(position, Vec3::ZERO);
        assert!(
            plan.contains(&221),
            "original road must be loaded: {plan:?}"
        );
        assert!(
            plan.contains(&261),
            "original overpass shell must not be starved: {plan:?}"
        );
        assert!(
            plan.contains(&258),
            "selected local structure must not be starved: {plan:?}"
        );
        if let Some(remote) = plan.iter().position(|id| *id == 464) {
            assert!(
                plan.iter().position(|id| *id == 261).unwrap() < remote,
                "remote invisible road must not displace local scenery: {plan:?}"
            );
        }
        assert!(plan.len() <= MAX_RESIDENT);

        // A second vehicle in a city pursuit needs its collision owner
        // without taking the industrial player's local road out of the plan.
        let target = Vec3::new(4725.64, 21.27, -819.64);
        let region = stream.visibility.as_ref().unwrap()
            .select([target.x, -target.z], None).unwrap();
        let owners = &stream.scene_owners[&u32::from(region.id)];
        let pursuit = stream.plan_with_target(position, Vec3::ZERO, &[(target, Vec3::ZERO)]);
        assert!(!owners.is_empty() && owners.iter().all(|id| pursuit.contains(id)));
        assert!(pursuit.contains(&221) && pursuit.len() <= MAX_RESIDENT);
        assert_eq!(stream.plan(position, Vec3::ZERO), plan);

        // Original selector 1515 omits the collision owner's scenes here.
        // Visibility must not evict its still-valid ground beneath the car.
        let position = Vec3::new(2980.7083, 36.61133, -317.58334);
        let region = stream
            .visibility
            .as_ref()
            .unwrap()
            .select([position.x, -position.z], None)
            .unwrap();
        assert!(!region.scene_ids.contains(&1837) && !region.scene_ids.contains(&1877));
        let scene = loader.load(1877).unwrap().0;
        let bounds = stream.inventory.iter().find(|s| s.id == 1877).unwrap();
        let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let materials = crate::ground_materials::GroundMaterials::new(&attributes).unwrap();
        let prepared = super::prepare(
            scene,
            loader.collision_geometry(1877).unwrap(),
            bounds,
            &materials,
            &nfsmw_render::TerrainClearance::default(),
        )
        .unwrap();
        assert!(prepared.world.ground_contact(position, 2., 3.).is_some());
        stream.sizes.insert(1877, prepared.source_bytes);
        stream.resident.insert(1877, prepared.world);
        assert!(stream.plan(position, Vec3::ZERO).contains(&1877));
        let remote = stream.plan_with_target(target, Vec3::ZERO, &[(position, Vec3::ZERO)]);
        assert!(remote.contains(&1877) && remote.len() <= MAX_RESIDENT);
        let crossing = Vec3::new(4801.55, 13.70, -1062.09);
        let city = stream.plan_with_target(target, Vec3::ZERO, &[(crossing, Vec3::Z * 10.)]);
        assert!(city.contains(&1665) && city.contains(&1675), "{city:?}");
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
