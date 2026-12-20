use glam::{Mat3, Mat4, Vec3};
pub mod barriers;
use nfsmw_formats::{plain_tpk, scenery, texture::Limits, world_mesh};
use nfsmw_render::{EnvironmentAlpha, EnvironmentSource, Mesh, Scene, Texture, Vertex};
use sha2::{Digest, Sha256};
use nfsmw_formats::pack::Reader as File;
use std::{
    collections::{HashMap, HashSet},
    error::Error,
    io::{Read, Seek, SeekFrom},
    path::Path,
    sync::{Arc, OnceLock},
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

// Format 0/6 terrain can carry a material mask in alpha. On these ground
// sheets and tunnel linings there is no backing at the road edge. Treating
// them as holes exposes sky, with coverage changing as the mips stream in.
// TRN solids also contain railings, vegetation and water, so keep the scope
// to the structural atlases found in the world inventory.
fn continuous_surface(solid: &str, atlas: &str) -> bool {
    solid.starts_with("TRN_")
        && matches!(
            atlas,
            "TRNS_GRAVELA_LE_GRAVELA"
                | "TRNS_GRAVELA_LD_GRAVELA"
                | "TRN_CT_HILLS"
                | "TRN_CT_HILLS2"
                | "TRNS_ALL_LW_PAVEMENTB_I"
                | "TRNS_ALL_LZ_SIDEWALKA_0"
                | "ARC_TUNNEL_HIGHLANDS_JG"
        )
}

fn read_region(file: &mut File, base: usize, size: usize) -> Result<Vec<u8>> {
    let _profile = nfsmw_render::profile::span("assets.disk_read");
    if nfsmw_render::profile::enabled() {
        nfsmw_render::profile::value("assets.disk_bytes", size as f64);
    }
    if size > 64 * 1024 * 1024 {
        return Err("bounded region exceeds 64 MiB".into());
    }
    file.seek(SeekFrom::Start(base as u64))?;
    let mut bytes = vec![0; size];
    file.read_exact(&mut bytes)?;
    Ok(bytes)
}

fn chunk_header(file: &mut File, at: usize, end: usize) -> Result<(u32, usize)> {
    if end.saturating_sub(at) < 8 {
        return Err("truncated stream chunk header".into());
    }
    file.seek(SeekFrom::Start(at as u64))?;
    let mut header = [0; 8];
    file.read_exact(&mut header)?;
    let id = u32::from_le_bytes(header[..4].try_into().unwrap());
    let payload = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
    let size = payload.checked_add(8).ok_or("stream chunk size overflow")?;
    if size > end - at {
        return Err("stream chunk outside section".into());
    }
    Ok((id, size))
}

fn profiled_textures(
    bytes: &[u8],
    base: usize,
    keys: Option<&[u32]>,
    limits: Limits,
) -> nfsmw_formats::Result<Vec<plain_tpk::Texture>> {
    let _profile = nfsmw_render::profile::span("assets.texture_decompress_decode");
    plain_tpk::parse_selected_at(bytes, base, keys, limits)
}

// Keep name and evidence with the exact pixels. Some local packs override a
// shared key. Cache each digest once across placements and resident sectors.
struct SourceAtlas {
    name: Arc<str>,
    image: Texture,
    fingerprint: OnceLock<[u8; 32]>,
    masked: OnceLock<bool>,
}

impl SourceAtlas {
    fn new(name: &str, image: Texture) -> Arc<Self> {
        Arc::new(Self {
            name: name.into(),
            image,
            fingerprint: OnceLock::new(),
            masked: OnceLock::new(),
        })
    }

    fn decoded(t: plain_tpk::Texture) -> Arc<Self> {
        Self::new(&t.name, Texture {
            width: t.width.into(),
            height: t.height.into(),
            rgba: t.rgba.into(),
        })
    }

    fn unresolved() -> Arc<Self> {
        let atlas = Self::new("", Texture { width: 1, height: 1, rgba: Arc::from([255; 4]) });
        // Never mistake the white fallback for an actual source image.
        atlas.fingerprint.set([0; 32]).unwrap();
        atlas
    }

    fn fingerprint(&self) -> [u8; 32] {
        *self.fingerprint.get_or_init(|| Sha256::digest(&self.image.rgba).into())
    }

    fn has_mask(&self) -> bool {
        *self.masked.get_or_init(|| self.image.rgba.chunks_exact(4).any(|p| p[3] != 255))
    }
}

fn textures(
    bytes: &[u8],
    base: usize,
    needed: &HashSet<u32>,
    out: &mut HashMap<u32, Arc<SourceAtlas>>,
) -> Result<()> {
    let keys: Vec<_> = needed.iter().copied().collect();
    for chunk in nfsmw_formats::chunk::Chunks::new(bytes) {
        let chunk = chunk?;
        if chunk.id != 0xb3300000 {
            continue;
        }
        let offset = chunk.offset;
        let size = 8 + chunk.payload.len();
        let limits = Limits {
            max_decoded_total: 256 * 1024 * 1024,
            ..Limits::default()
        };
        for t in profiled_textures(
            &bytes[offset..offset + size],
            base + offset,
            Some(&keys),
            limits,
        )? {
            out.insert(t.key, SourceAtlas::decoded(t));
        }
    }
    Ok(())
}

// Two crossed flare cards share a beam axis. Their high-V edges meet at
// the housing. Replace them with a small luminous lens facing the roadway.
fn replace_tunnel_glow(mesh: &mut Mesh) -> bool {
    let v = &mesh.vertices;
    if v.len() != 8 {
        return false;
    }
    let point = |i: usize| Vec3::from_array(v[i].position);
    let Some(axis) = (point(0) - point(1)).try_normalize() else {
        return false;
    };
    let Some(side) = axis.cross(Vec3::Y).try_normalize() else {
        return false;
    };
    let up = axis.cross(side);
    let center = (point(1) + point(2)) * 0.5 + axis * 0.08;
    mesh.name.push_str(":TUNNEL_SPOT");
    mesh.texture = Texture { width: 1, height: 1, rgba: Arc::from([255; 4]) };
    mesh.vertices = (0..12).map(|i| {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 12.).sin_cos();
        Vertex {
            position: (center + 0.15 * (side * c + up * s)).to_array(),
            normal: axis.to_array(),
            uv: [0.5; 2],
            color: [1.; 4],
        }
    }).collect();
    mesh.indices = (1..11).flat_map(|i| [0, i, i + 1]).collect();
    true
}

fn viewer(p: [f32; 3]) -> [f32; 3] {
    [p[0], p[2], -p[1]]
}

// A replacement mesh uses the renderer's local, metre-scale Y-up basis.
// Conjugate the entire affine placement to retain reflection, shear and scale.
fn viewer_placement(matrix: Mat3, translation: [f32; 3]) -> Mat4 {
    let basis = Mat3::from_cols(Vec3::X, Vec3::NEG_Z, Vec3::Y);
    let mut pose = Mat4::from_mat3(basis * matrix * basis.transpose());
    pose.w_axis = Vec3::from_array(viewer(translation)).extend(1.);
    pose
}

// Preserve the four original ramp triangles and the rest of sector 1957 when
// this one unresolved material is encountered. This is an explicit appearance
// limitation, not a replacement texture or a blanket structural-asset fallback.
// Original record: STREAML2RA.BUN +445242688; see map-fidelity/ramp-materials.json.
fn documented_unresolved_material(solid: &OwnedSolid, key: u32) -> bool {
    solid.key == 0xb0810ba3
        && solid.name == "FISHMARKETRAMPB_CHOP_S17_R0"
        && key == 0x61a56b42
        && solid
            .draws
            .iter()
            .filter(|d| solid.texture_keys[d.texture_slots[0] as usize] == key)
            .all(|d| d.name == "ramp" && d.indices.len() == 12)
}

// Player views 1/2 (4fae40 -> 729120). Restrict the gate to known auxiliary
// geometry so event props and other unresolved passes retain their behavior.
// Evidence/audit: analysis/rockport-engine/second-tunnel-obstruction-fix/.
fn auxiliary_scenery(name: &str, flags: u32, catalog_preview: bool) -> Option<&'static str> {
    if scenery::placement_visible_in_view(flags, 0x12) {
        return None;
    }
    if name.starts_with("RFL_") {
        return Some("tunnel enclosure");
    }
    // Freeway frames, arrows and destination panels have separate lower
    // placements that can intersect tunnels. They share solids with the
    // overhead signs, so decide per placement and keep catalog access.
    if !catalog_preview
        && ["XS_FWY_", "XS_RW_", "XS_RP_", "XS_GP_", "XS_PC_"]
            .iter()
            .any(|prefix| name.starts_with(prefix))
    {
        return Some("direction sign");
    }
    None
}

/// Metadata derived from authored scenery AABBs. Bounds prefer terrain models
/// and are in the renderer's X,Z,-Y coordinate system.
#[derive(Debug, Clone)]
pub struct SectorInfo {
    pub id: u32,
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
}

/// Audit-only data. Free-roam exclusions never become visible for an audit.
#[derive(Default)]
pub struct SectorAudit {
    pub atlas_dimensions: HashMap<u32, [u32; 2]>,
    pub exclusions: Vec<ExcludedPlacement>,
}

pub struct ExcludedPlacement {
    pub scene: u32,
    pub placement: usize,
    pub catalog_id: String,
    pub reason: &'static str,
}

struct OwnedDraw {
    name: String,
    stream: usize,
    indices: Vec<u16>,
    texture_slots: [u8; 5],
}
struct OwnedSolid {
    key: u32,
    name: String,
    texture_keys: Vec<u32>,
    streams: Vec<world_mesh::Stream>,
    draws: Vec<OwnedDraw>,
}
impl OwnedSolid {
    fn decode(solid: &nfsmw_formats::geometry::Solid<'_>) -> Result<Self> {
        let _profile = nfsmw_render::profile::span("assets.mesh_decode");
        let decoded = world_mesh::decode(solid)?;
        Ok(Self {
            key: solid.key,
            name: solid.name.to_owned(),
            texture_keys: solid.texture_keys.clone(),
            streams: decoded.streams,
            draws: decoded
                .draws
                .into_iter()
                .map(|d| OwnedDraw {
                    name: d.name.to_owned(),
                    stream: d.stream,
                    indices: d.indices,
                    texture_slots: d.texture_slots,
                })
                .collect(),
        })
    }
}

use nfsmw_formats::pack::Resources as ResourceIndex;

/// Reuses directory and global source geometry across streaming loads. Only
/// global solids/textures are cached; sector scenes remain caller-owned.
/// Texture decoding cache is capped at 128 MiB and can be released explicitly.
pub struct SectorLoader {
    file: File,
    directory: Vec<scenery::Section>,
    shared: Vec<u8>,
    shared_base: usize,
    decoded_shared: HashMap<u32, Arc<OwnedSolid>>,
    shared_textures: HashMap<u32, Arc<SourceAtlas>>,
    inventory_cache: Option<Vec<SectorInfo>>,
    // Absolute chunk spans only. Ordinary inventory users never decode CARP.
    collision_chunks: Vec<(usize, usize)>,
    scene_owners_cache: HashMap<u32, Vec<u32>>,
    terrain_scenes: HashSet<u32>,
    texture_packs: Vec<(usize, Vec<u8>)>,
    resource_index: Option<ResourceIndex>,
    global_textures: Vec<u8>,
    gray_mid_a: Arc<SourceAtlas>,
    prop_catalog: Arc<crate::props::PropCatalog>,
    last_prop_registrations: Option<(u32, Vec<crate::props::OriginalProp>)>,
    switchable: HashSet<(u32, usize)>,
}
impl SectorLoader {
    pub fn new(root: &Path) -> Result<Self> {
        let _profile = nfsmw_render::profile::span("assets.sector_loader_open");
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
        let prop_catalog = Arc::new(crate::props::PropCatalog::from_sources(
            &track,
            &std::fs::read(root.join("GLOBAL/attributes.bin"))?,
        )?);
        let mut file = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
        let directory = scenery::directory(&track, file.logical_len() as usize)?;
        let global = directory
            .iter()
            .find(|s| s.id == 2400)
            .ok_or("shared geometry section absent")?;
        let shared = read_region(&mut file, global.stream_offset, global.stream_bytes)?;
        let shared_base = global.stream_offset;
        let global_textures = directory
            .iter()
            .find(|s| s.id == 2500)
            .ok_or("shared textures section absent")?;
        let mut texture_packs = Vec::new();
        let mut at = global_textures.stream_offset;
        let end = at
            .checked_add(global_textures.stream_bytes)
            .ok_or("section overflow")?;
        let mut total = 0usize;
        while at < end {
            let (id, size) = chunk_header(&mut file, at, end)?;
            if id == 0xb3300000 {
                total = total
                    .checked_add(size)
                    .ok_or("global texture source overflow")?;
                if total > 128 * 1024 * 1024 {
                    return Err("global texture source cap exceeded".into());
                }
                texture_packs.push((at, read_region(&mut file, at, size)?));
            }
            at += size;
        }
        Ok(Self {
            file,
            directory,
            shared,
            shared_base,
            decoded_shared: HashMap::new(),
            shared_textures: HashMap::new(),
            inventory_cache: None,
            collision_chunks: Vec::new(),
            scene_owners_cache: HashMap::new(),
            terrain_scenes: HashSet::new(),
            texture_packs,
            resource_index: None,
            gray_mid_a: SourceAtlas::new("GRAY_MID_A", crate::destruction_visuals::gray_mid_a(root)?),
            global_textures: std::fs::read(root.join("GLOBAL/GLOBALB.BUN"))?,
            prop_catalog,
            last_prop_registrations: None,
            switchable: HashSet::new(),
        })
    }
    /// Preserve individual draw identities for a session-controlled scenery
    /// group. Include the initial sector, already decoded before streaming.
    pub fn switchable_placements(
        &mut self,
        initial: &mut Scene,
        members: impl IntoIterator<Item = (u32, usize)>,
    ) {
        self.switchable.extend(members);
        for mesh in &mut initial.meshes {
            if mesh.environment.as_ref().is_some_and(|source| {
                self.switchable.contains(&(source.scene, source.placement))
            }) && !mesh.name.ends_with(":m63") {
                mesh.name.push_str(":m63");
            }
        }
    }
    /// Immutable verified archetypes and exact original handle table.
    pub fn prop_catalog(&self) -> Arc<crate::props::PropCatalog> {
        Arc::clone(&self.prop_catalog)
    }
    /// Metadata only. The same exact visual identity gates mesh tagging in load.
    pub fn load_prop_registrations(
        &mut self,
        sector: u32,
    ) -> Result<Vec<crate::props::OriginalProp>> {
        if let Some((loaded, records)) = &self.last_prop_registrations {
            if *loaded == sector {
                return Ok(records.clone());
            }
        }
        let section = self
            .directory
            .iter()
            .find(|s| s.id == sector)
            .ok_or("prop section absent")?
            .clone();
        let bytes = read_region(&mut self.file, section.stream_offset, section.stream_bytes)?;
        let records = self
            .prop_catalog
            .sector_records(sector, &bytes, section.stream_offset)?;
        self.last_prop_registrations = Some((sector, records.clone()));
        Ok(records)
    }
    /// Build once during packaging or lazily for a loose development installation.
    pub fn resource_directory(&mut self) -> Result<&ResourceIndex> {
        self.ensure_resource_index()?;
        Ok(self.file.resources().or(self.resource_index.as_ref()).unwrap())
    }

    // Cross-sector resources share keys but may be stored outside global packs.
    fn ensure_resource_index(&mut self) -> Result<()> {
        if self.file.resources().is_some() || self.resource_index.is_some() {
            return Ok(());
        }
        let _profile = nfsmw_render::profile::span("assets.resource_index");
        let mut index = ResourceIndex::default();
        for section in &self.directory {
            let mut at = section.stream_offset;
            let end = at
                .checked_add(section.stream_bytes)
                .ok_or("section overflow")?;
            while at < end {
                let (id, size) = chunk_header(&mut self.file, at, end)?;
                if id == 0x80134000 {
                    let bytes = read_region(&mut self.file, at, size)?;
                    for solid in world_mesh::parse(&bytes, at)? {
                        index.solids.entry(solid.key).or_insert((at, size));
                    }
                } else if id == 0xb3300000 {
                    let bytes = read_region(&mut self.file, at, size)?;
                    nfsmw_formats::chunk::walk(&bytes, 16, 100_000, |chunk, _| {
                        if chunk.id == 0x33310002 {
                            if chunk.payload.len() % 8 != 0 {
                                return Err(nfsmw_formats::Error("invalid texture index"));
                            }
                            for row in chunk.payload.chunks_exact(8) {
                                let key = u32::from_le_bytes(row[..4].try_into().unwrap());
                                index.textures.entry(key).or_insert((at, size));
                            }
                        }
                        Ok(())
                    })?;
                }
                at += size;
            }
        }
        self.resource_index = Some(index);
        Ok(())
    }
    pub fn clear_decoded_cache(&mut self) {
        self.decoded_shared.clear();
        self.shared_textures.clear();
    }
    /// Reads only scenery chunks, never mesh/texture payloads, for spatial selection.
    pub fn inventory(&mut self) -> Result<Vec<SectorInfo>> {
        let _profile = nfsmw_render::profile::span("assets.inventory");
        if let Some(cached) = &self.inventory_cache {
            return Ok(cached.clone());
        }
        let mut result = Vec::new();
        let mut owners = HashMap::<u32, Vec<u32>>::new();
        let mut terrain = HashSet::new();
        let mut panoramas = HashSet::new();
        let mut collision_chunks = Vec::new();
        for section in &self.directory {
            let mut at = section.stream_offset;
            let end = at
                .checked_add(section.stream_bytes)
                .ok_or("section overflow")?;
            let mut scenes = Vec::new();
            while at < end {
                let (id, size) = chunk_header(&mut self.file, at, end)?;
                if id == 0x80034100 {
                    let bytes = read_region(&mut self.file, at, size)?;
                    scenes.extend(scenery::parse(&bytes, at)?);
                } else if id == 0x3b801 {
                    collision_chunks.push((at, size));
                }
                at += size;
            }
            if scenes.is_empty() {
                continue;
            }
            let mut has_terrain = false;
            for scene in &scenes {
                for p in &scene.placements {
                    let name = &scene.models[p.model_index].name;
                    if name.starts_with("TRN_") {
                        terrain.insert(scene.section_id);
                        has_terrain = true;
                    } else if name.starts_with("PAN_") || name.starts_with("PANORAMA_") {
                        panoramas.insert(scene.section_id);
                    }
                }
            }
            let (mut min, mut max) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
            for scene in scenes {
                let disks = owners.entry(scene.section_id).or_default();
                if !disks.contains(&section.id) {
                    disks.push(section.id);
                }
                for p in scene.placements {
                    if has_terrain && !scene.models[p.model_index].name.starts_with("TRN_") {
                        continue;
                    }
                    let a = Vec3::from_array(viewer(p.bounds_min));
                    let b = Vec3::from_array(viewer(p.bounds_max));
                    min = min.min(a.min(b));
                    max = max.max(a.max(b));
                }
            }
            if min.is_finite() && max.is_finite() {
                result.push(SectorInfo {
                    id: section.id,
                    bounds_min: min.to_array(),
                    bounds_max: max.to_array(),
                });
            }
        }
        self.scene_owners_cache = owners;
        terrain.retain(|id| !panoramas.contains(id));
        self.terrain_scenes = terrain;
        self.collision_chunks = collision_chunks;
        self.inventory_cache = Some(result.clone());
        Ok(result)
    }
    /// Read just the physical surfaces needed by the terrain renderer. A road
    /// and its cliff can live on different disks with independent residency.
    pub fn terrain_clearance(&mut self) -> Result<nfsmw_render::TerrainClearance> {
        let _profile = nfsmw_render::profile::span("assets.terrain_clearance");
        if self.inventory_cache.is_none() {
            self.inventory()?;
        }
        let mut faces = Vec::new();
        for &(offset, size) in &self.collision_chunks {
            let bytes = read_region(&mut self.file, offset, size)?;
            let geometry = nfsmw_formats::collision::parse_sector(&bytes, offset)?;
            append_clearance(&mut faces, geometry);
        }
        Ok(nfsmw_render::TerrainClearance::new(faces))
    }

    /// Spatial driving inventory. Section2600 is the observed global sky/aircraft
    /// package, not a terrain sector. Keep it in the raw inventory/audit, but do
    /// not let its whole-map AABB compete with roads or create residency ground.
    /// The exclusion is content checked; unexpected scenery stays visible to the
    /// normal validation/error path. No unsupported mesh format guard is removed.
    pub fn streaming_inventory(&mut self) -> Result<Vec<SectorInfo>> {
        let mut inventory = self.inventory()?;
        if let Some(section) = self.directory.iter().find(|s| s.id == 2600).cloned() {
            let bytes = read_region(&mut self.file, section.stream_offset, section.stream_bytes)?;
            let scenes = scenery::parse(&bytes, section.stream_offset)?;
            let names: Vec<_> = scenes
                .iter()
                .flat_map(|s| {
                    s.placements
                        .iter()
                        .map(|p| s.models[p.model_index].name.as_str())
                })
                .collect();
            let background_only = !names.is_empty()
                && names.iter().all(|name| {
                    name.starts_with("SKY")
                        || name.starts_with("ANM_Airliner")
                        || name.starts_with("XO_Airliner")
                });
            let collision = nfsmw_formats::collision::parse_sector(&bytes, section.stream_offset)?;
            if background_only
                && collision.triangles.is_empty()
                && collision.unsupported_convex_records == 0
            {
                inventory.retain(|s| s.id != 2600);
            }
        }
        Ok(inventory)
    }
    pub fn collision_geometry(
        &mut self,
        sector: u32,
    ) -> Result<nfsmw_formats::collision::CollisionGeometry> {
        let section = self
            .directory
            .iter()
            .find(|s| s.id == sector)
            .ok_or("collision sector absent")?;
        let offset = section.stream_offset;
        let bytes = read_region(&mut self.file, offset, section.stream_bytes)?;
        Ok(nfsmw_formats::collision::parse_sector(&bytes, offset)?)
    }
    /// Resolve native scene visibility IDs to containing disk sections from the
    /// original scenery headers. A disk may own both near and companion scenes.
    pub fn scene_owners(&mut self) -> Result<HashMap<u32, Vec<u32>>> {
        if self.inventory_cache.is_none() {
            self.inventory()?;
        }
        Ok(self.scene_owners_cache.clone())
    }
    /// Only authored road/terrain scenes are safe to reveal ahead of a
    /// selector change. A panorama in the same disk can cover a nearby road.
    pub fn terrain_scenes(&mut self) -> Result<HashSet<u32>> {
        if self.inventory_cache.is_none() {
            self.inventory()?;
        }
        Ok(self.terrain_scenes.clone())
    }
    pub fn load(&mut self, sector: u32) -> Result<(Scene, String, [f32; 3])> {
        self.load_selected(sector, None, None, None)
    }

    /// Follow exactly the free-roam submission path, including masked uses
    /// and omitted placements. The regular streaming path skips this ledger.
    pub fn load_audited(&mut self, sector: u32) -> Result<(Scene, SectorAudit)> {
        let mut audit = SectorAudit::default();
        let (scene, _, _) = self.load_selected(sector, None, None, Some(&mut audit))?;
        Ok((scene, audit))
    }

    pub fn load_with_collision(
        &mut self,
        sector: u32,
    ) -> Result<(
        (Scene, String, [f32; 3]),
        nfsmw_formats::collision::CollisionGeometry,
    )> {
        let mut collision = nfsmw_formats::collision::CollisionGeometry::default();
        let scene = self.load_selected(sector, None, Some(&mut collision), None)?;
        Ok((scene, collision))
    }
    /// Isolated catalog preview. A user-selected race barrier can be inspected
    /// without enabling its event group or submitting it in free roam.
    pub fn load_placement(
        &mut self,
        sector: u32,
        scene: u32,
        ordinal: usize,
    ) -> Result<(Scene, String, [f32; 3])> {
        self.load_selected(sector, Some((scene, ordinal)), None, None)
    }
    fn load_selected(
        &mut self,
        sector: u32,
        selection: Option<(u32, usize)>,
        collision: Option<&mut nfsmw_formats::collision::CollisionGeometry>,
        mut audit: Option<&mut SectorAudit>,
    ) -> Result<(Scene, String, [f32; 3])> {
        let _profile = nfsmw_render::profile::span("assets.sector_load");
        nfsmw_render::profile::event("assets.sector", format!("sector={sector}"));
        let selected = self
            .directory
            .iter()
            .find(|s| s.id == sector)
            .ok_or_else(|| format!("section {sector} absent"))?
            .clone();
        let bytes = read_region(
            &mut self.file,
            selected.stream_offset,
            selected.stream_bytes,
        )?;
        if let Some(collision) = collision {
            let _span = nfsmw_render::profile::span("assets.collision_parse");
            *collision = nfsmw_formats::collision::parse_sector(&bytes, selected.stream_offset)?;
        }
        let _parse_profile = nfsmw_render::profile::span("assets.scenery_parse");
        let scenery = scenery::parse(&bytes, selected.stream_offset)?;
        let prop_batch = self.prop_catalog.records_for_scenery(
            sector,
            &bytes,
            selected.stream_offset,
            &scenery,
        )?;
        let prop_visuals: HashSet<_> = prop_batch
            .props
            .iter()
            .map(|prop| (prop.identity.scene_id, prop.identity.placement_index))
            .collect();
        self.last_prop_registrations = Some((sector, prop_batch.props));
        drop(_parse_profile);
        if scenery.is_empty() {
            return Err("selected section has no scenery".into());
        }
        self.ensure_resource_index()?;
        let shared_solids = world_mesh::parse(&self.shared, self.shared_base)?;
        let local_solids = world_mesh::parse(&bytes, selected.stream_offset)?;
        let local: HashMap<_, _> = local_solids.iter().map(|s| (s.key, s)).collect();
        let shared: HashMap<_, _> = shared_solids.iter().map(|s| (s.key, s)).collect();
        let mut decoded = HashMap::new();
        let mut omitted = HashSet::new();
        let mut limitations = prop_batch.diagnostics;
        let mut needed = HashSet::new();
        for scene in &scenery {
            for (instance, p) in scene.placements.iter().enumerate() {
                if selection.is_some_and(|key| key != (scene.section_id, instance)) {
                    continue;
                }
                let model = &scene.models[p.model_index];
                let key = model.keys[0];
                if decoded.contains_key(&key) || omitted.contains(&key) {
                    continue;
                }
                let mesh = if let Some(solid) = local.get(&key) {
                    Arc::new(OwnedSolid::decode(solid)?)
                } else if let Some(cached) = self.decoded_shared.get(&key) {
                    Arc::clone(cached)
                } else {
                    let mesh = if let Some(solid) = shared.get(&key) {
                        Arc::new(OwnedSolid::decode(solid)?)
                    } else {
                        let index = &self.file.resources().or(self.resource_index.as_ref()).unwrap().solids;
                        let Some((actual_key, (at, size))) =
                            model.keys.iter().find_map(|candidate| {
                                index.get(candidate).map(|span| (*candidate, *span))
                            })
                        else {
                            if model.name.starts_with("XO_")
                                || model.name.starts_with("XS_")
                                || model.name.starts_with("XT_")
                            {
                                omitted.insert(key);
                                limitations.push(format!(
                                    "decorative model omitted: {} authored keys {:x?} unavailable",
                                    model.name, model.keys
                                ));
                                continue;
                            }
                            return Err(format!(
                                "missing structural solid {key:08x} {} alternatives {:?}",
                                model.name, model.keys
                            )
                            .into());
                        };
                        let data = read_region(&mut self.file, at, size)?;
                        let solids = world_mesh::parse(&data, at)?;
                        let solid = solids
                            .iter()
                            .find(|s| s.key == actual_key)
                            .ok_or("indexed solid missing")?;
                        Arc::new(OwnedSolid::decode(solid)?)
                    };
                    self.decoded_shared.insert(key, Arc::clone(&mesh));
                    mesh
                };
                if mesh.key != key {
                    limitations.push(format!(
                        "authored lower-detail fallback {} {key:08x} -> {:08x}",
                        model.name, mesh.key
                    ));
                }
                for draw in &mesh.draws {
                    let texture_key = *mesh
                        .texture_keys
                        .get(draw.texture_slots[0] as usize)
                        .ok_or("primary texture slot outside solid")?;
                    needed.insert(texture_key);
                }
                decoded.insert(key, mesh);
            }
        }
        let missing: HashSet<_> = needed
            .iter()
            .filter(|key| !self.shared_textures.contains_key(key))
            .copied()
            .collect();
        if !missing.is_empty() {
            let keys: Vec<_> = missing.iter().copied().collect();
            for (base, bytes) in &self.texture_packs {
                for texture in profiled_textures(
                    bytes,
                    *base,
                    Some(&keys),
                    Limits {
                        max_decoded_total: 256 * 1024 * 1024,
                        ..Limits::default()
                    },
                )? {
                    self.shared_textures.insert(texture.key, SourceAtlas::decoded(texture));
                }
            }
        }
        let mut texture_map: HashMap<_, _> = needed
            .iter()
            .filter_map(|key| self.shared_textures.get(key).map(|t| (*key, t.clone())))
            .collect();
        textures(&bytes, selected.stream_offset, &needed, &mut texture_map)?;
        let gray_fallback = !texture_map.contains_key(&crate::destruction_visuals::GRAY_MID_A);
        if needed.contains(&crate::destruction_visuals::GRAY_MID_A) {
            texture_map
                .entry(crate::destruction_visuals::GRAY_MID_A)
                .or_insert_with(|| self.gray_mid_a.clone());
        }
        if self
            .shared_textures
            .values()
            .map(|t| t.image.rgba.len())
            .sum::<usize>()
            > 128 * 1024 * 1024
        {
            self.shared_textures.clear();
        }
        let mut dependency_packs: HashMap<(usize, usize), Vec<u32>> = HashMap::new();
        for key in &needed {
            if !texture_map.contains_key(key) {
                if let Some(span) = self.file.resources().or(self.resource_index.as_ref()).unwrap().textures.get(key) {
                    dependency_packs.entry(*span).or_default().push(*key);
                }
            }
        }
        let global_missing: Vec<_> = needed
            .iter()
            .filter(|key| !texture_map.contains_key(key))
            .copied()
            .collect();
        if !global_missing.is_empty() {
            for texture in profiled_textures(
                &self.global_textures,
                0,
                Some(&global_missing),
                Limits::default(),
            )? {
                let key = texture.key;
                let value = SourceAtlas::decoded(texture);
                self.shared_textures.insert(key, Arc::clone(&value));
                texture_map.insert(key, value);
            }
        }
        for ((at, size), keys) in dependency_packs {
            let data = read_region(&mut self.file, at, size)?;
            for texture in profiled_textures(
                &data,
                at,
                Some(&keys),
                Limits {
                    max_decoded_total: 256 * 1024 * 1024,
                    ..Limits::default()
                },
            )? {
                let key = texture.key;
                let value = SourceAtlas::decoded(texture);
                self.shared_textures.insert(key, Arc::clone(&value));
                texture_map.insert(key, value);
            }
        }
        for key in &needed {
            if !texture_map.contains_key(key) {
                let affected: Vec<_> = decoded
                    .values()
                    .filter(|s| {
                        s.draws
                            .iter()
                            .any(|d| s.texture_keys[d.texture_slots[0] as usize] == *key)
                    })
                    .collect();
                let description: Vec<_> = affected
                    .iter()
                    .map(|s| {
                        (
                            &s.name,
                            s.draws
                                .iter()
                                .filter(|d| s.texture_keys[d.texture_slots[0] as usize] == *key)
                                .map(|d| &d.name)
                                .collect::<Vec<_>>(),
                        )
                    })
                    .collect();
                // Keep authored props/buildings visible despite unresolved visual
                // material dependencies. Terrain/road textures fail closed.
                if affected.iter().any(|s| {
                    !["XO_", "XS_", "XT_", "XB_", "SHD_"]
                        .iter()
                        .any(|prefix| s.name.starts_with(prefix))
                        && !documented_unresolved_material(s, *key)
                }) {
                    return Err(format!(
                        "missing structural primary texture {key:08x} models {description:?}"
                    )
                    .into());
                }
                limitations.push(format!("unresolved primary texture {key:08x}: white diffuse + authored vertex RGB approximation, models/materials {description:?}"));
                texture_map.insert(*key, SourceAtlas::unresolved());
            }
        }
        if let Some(audit) = audit.as_deref_mut() {
            for (&key, atlas) in &texture_map {
                audit.atlas_dimensions.insert(key, [atlas.image.width, atlas.image.height]);
            }
        }
        let mut meshes = Vec::new();
        let mut opaque_textures: HashMap<u32, Texture> = HashMap::new();
        let (mut min, mut max) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
        let mut count = 0;
        let mut shadow_overlays = 0;
        let mut event_barriers = 0;
        let mut report = format!(
            "Rockport section {sector}\nStream offset {:#x}, bytes {}\n",
            selected.stream_offset, selected.stream_bytes
        );
        for note in limitations {
            report.push_str(&format!("{note}\n"));
        }
        for scene in &scenery {
            let mut model_ids = HashMap::<usize, Arc<str>>::new();
            for (instance, p) in scene.placements.iter().enumerate() {
                if selection.is_some_and(|key| key != (scene.section_id, instance)) {
                    continue;
                }
                count += 1;
                let model = &scene.models[p.model_index];
                let mut exclude = |reason| {
                    if let Some(audit) = audit.as_deref_mut() {
                        audit.exclusions.push(ExcludedPlacement {
                            scene: scene.section_id,
                            placement: instance,
                            catalog_id: crate::catalog::scenery_id(model),
                            reason,
                        });
                    }
                };
                let key = model.keys[0];
                if omitted.contains(&key) {
                    exclude("missing decorative solid");
                    continue;
                }
                let solid = &decoded[&key];
                let mesh = &decoded[&key];
                if let Some(kind) = auxiliary_scenery(&solid.name, p.flags, selection.is_some()) {
                    exclude(kind);
                    report.push_str(&format!(
                        "auxiliary-view {kind} retained but not submitted: disk={sector} scene={} instance={instance} key={key:08x} flags={:08x} name={}\n",
                        scene.section_id, p.flags, solid.name
                    ));
                    continue;
                }
                // These separate SHD surfaces coincide with roads/terrain. Their
                // native blend state is unresolved; opaque submission causes z-fighting.
                // Retain decoded evidence, omit the unsupported shadow pass explicitly.
                if solid.name.starts_with("SHD_")
                    || solid.name.starts_with("SHADOW_TUNNELWALL")
                    || solid.name.starts_with("SHADOW_TUNNELROOF")
                {
                    exclude("shadow overlay");
                    shadow_overlays += 1;
                    report.push_str(&format!(
                        "unsupported shadow overlay retained but not submitted: {}\n",
                        solid.name
                    ));
                    continue;
                }
                // Free-roam inspection excludes authored race-direction barrier meshes.
                // This is a viewer selection rule, not recovered event activation logic.
                if selection.is_none()
                    && (solid.name.starts_with("XO_TRACKBARRIERPLAYER_")
                        || solid.name.starts_with("XO_TRACKBARRIERTRAFFIC_")
                        || solid.name.starts_with("XO_TRACKBARRIERLOCKED_"))
                {
                    exclude("event barrier");
                    event_barriers += 1;
                    report.push_str(&format!(
                        "race barrier omitted by free-roam selection: disk={sector} scene={} instance={instance} model={} key={key:08x} name={} bounds={:?}..{:?}\n",
                        scene.section_id, p.model_index, solid.name, p.bounds_min, p.bounds_max
                    ));
                    continue;
                }
                let a = p.matrix.map(|v| v as f32 / 8192.0);
                // Stored rows become columns of the column-vector equivalent.
                let matrix = Mat3::from_cols_array(&a);
                let determinant = matrix.determinant();
                if determinant.abs() < 1e-8 {
                    return Err("singular instance transform".into());
                }
                let normal_matrix = matrix.inverse().transpose();
                let local_to_world = viewer_placement(matrix, p.translation);
                let catalog_id = model_ids.entry(p.model_index)
                    .or_insert_with(|| crate::catalog::scenery_id(model).into());
                let first = meshes.len();
                for (draw_index, draw) in mesh.draws.iter().enumerate() {
                    let texture_key = solid.texture_keys[draw.texture_slots[0] as usize];
                    let format = mesh.streams[draw.stream].format;
                    let raw = &texture_map[&texture_key];
                    // The supplemental gray texture historically has no name
                    // tag. Keep submission names byte-compatible for consumers.
                    let atlas = if gray_fallback && texture_key == crate::destruction_visuals::GRAY_MID_A {
                        ""
                    } else {
                        raw.name.as_ref()
                    };
                    // Format 5 glassreflect alpha marks panes, including panes
                    // painted into a shared brick atlas. The renderer treats
                    // these draws as opaque in color, shadow and probe passes.
                    let glass = draw.name.eq_ignore_ascii_case("glassreflect");
                    let masked = format == 5
                        && glass
                        && solid.name.starts_with("XB_")
                        && raw.has_mask();
                    let tag = if masked
                        || (!glass && ["XB_", "XW_", "TRN_"].iter()
                            .any(|prefix| solid.name.starts_with(prefix)))
                    {
                        format!("@{atlas}")
                    } else {
                        String::new()
                    };
                    // Cache one opacity variant per key, shared across all draws.
                    // This preserves foliage alpha without duplicating building
                    // pixel storage for every instance/material submission.
                    let alpha = if masked {
                        EnvironmentAlpha::Glazing
                    } else if matches!(format, 1 | 3 | 5)
                        || continuous_surface(&solid.name, atlas)
                    {
                        EnvironmentAlpha::Opaque
                    } else {
                        EnvironmentAlpha::Cutout
                    };
                    let texture = if alpha == EnvironmentAlpha::Opaque {
                        opaque_textures
                            .entry(texture_key)
                            .or_insert_with(|| {
                                let mut value = raw.image.clone();
                                for pixel in Arc::make_mut(&mut value.rgba).chunks_exact_mut(4) {
                                    pixel[3] = 255;
                                }
                                value
                            })
                            .clone()
                    } else {
                        raw.image.clone()
                    };
                    let vertices: Vec<_> = mesh.streams[draw.stream]
                        .vertices
                        .iter()
                        .map(|v| {
                            let position = viewer(p.transform_point(v.position));
                            min = min.min(Vec3::from_array(position));
                            max = max.max(Vec3::from_array(position));
                            let normal = viewer(
                                (normal_matrix * Vec3::from_array(v.normal))
                                    .normalize_or_zero()
                                    .to_array(),
                            );
                            let c = v.color_argb;
                            Vertex {
                                position,
                                normal,
                                uv: v.uv,
                                color: [
                                    ((c >> 16) & 255) as f32 / 255.,
                                    ((c >> 8) & 255) as f32 / 255.,
                                    (c & 255) as f32 / 255.,
                                    1.0, // Native vertex alpha is not established as opacity.
                                ],
                            }
                        })
                        .collect();
                    let mut indices: Vec<_> = draw.indices.iter().map(|&i| i as u32).collect();
                    if determinant < 0.0 {
                        for tri in indices.chunks_exact_mut(3) {
                            tri.swap(1, 2);
                        }
                    }
                    let mut submission = Mesh {
                        environment: Some(EnvironmentSource {
                            catalog_id: Arc::clone(catalog_id),
                            disk: sector,
                            scene: scene.section_id,
                            placement: instance,
                            solid: solid.key,
                            draw: draw_index as u32,
                            atlas: Arc::clone(&raw.name),
                            texture_key,
                            fingerprint: raw.fingerprint(),
                            alpha,
                            local_to_world,
                            model_lods: None,
                            model_bounds: None,
                        }),
                        name: format!(
                            "{}:{instance}:{}:{}{}{}",
                            scene.section_id,
                            solid.name,
                            draw.name,
                            tag,
                            if prop_visuals.contains(&(scene.section_id, instance))
                                || self.switchable.contains(&(scene.section_id, instance))
                            {
                                ":m63"
                            } else if crate::breaker_catalog::is_breaker_model(&model.name) {
                                ":breaker"
                            } else {
                                ""
                            }
                        ),
                        vertices,
                        indices,
                        texture,
                        tint: [2.0, 2.0, 2.0, 1.0], // Inspection exposure, not native lighting.
                        transparent: false,
                    };
                    if solid.name.starts_with("XO_TUNNELLIGHT")
                        && draw.name.starts_with("SFX_HeadlightGlow")
                    {
                        if !replace_tunnel_glow(&mut submission) {
                            continue;
                        }
                    }
                    meshes.push(submission);
                }
                if first == meshes.len() {
                    exclude("no submitted draw");
                }
                report.push_str(&format!(
                "instance scene={} model={} key={key:08x} name={} determinant={determinant:.6}\n",
                scene.section_id, p.model_index, solid.name
            ));
            }
        }
        let triangles: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
        let center = ((min + max) * 0.5).to_array();
        report.push_str(&format!("\nRace barrier instances omitted: {event_barriers}. Ground sheets and formats 1/3/5 use opaque coverage. Other formats 0/6 retain cutouts. Inspection exposure multiplier 2.0. These are viewer policies.\n"));
        report.push_str(&format!("\nModels {}, placements {count}, unsupported shadow overlays {shadow_overlays}, draws {}, triangles {triangles}, primary textures {} / {}\nViewer bounds {:?} .. {:?}\nOriginal XYZ -> viewer X,Z,-Y. Original affine placement and inverse-transpose normals.\nViewer policy: first model key, primary UV/texture and vertex RGB (vertex opacity forced 1); texture alpha discard, two-sided drawing, approximate lighting. SHD overlay passes omitted. Native multipass shader/LOD/visibility behavior not reproduced.\n",decoded.len(),meshes.len(),texture_map.len(),needed.len(),min,max));
        let decoded_bytes: usize = self
            .decoded_shared
            .values()
            .map(|s| {
                s.streams
                    .iter()
                    .map(|v| {
                        v.vertices.len() * std::mem::size_of::<nfsmw_formats::mesh::Vertex>()
                            + v.extra.len() * 24
                    })
                    .sum::<usize>()
                    + s.draws.iter().map(|d| d.indices.len() * 2).sum::<usize>()
            })
            .sum();
        if decoded_bytes > 64 * 1024 * 1024 {
            self.decoded_shared.clear();
        }
        if self
            .shared_textures
            .values()
            .map(|t| t.image.rgba.len())
            .sum::<usize>()
            > 128 * 1024 * 1024
        {
            self.shared_textures.clear();
        }
        Ok((Scene { meshes }, report, center))
    }
}

/// One-shot compatibility entry point used by the accepted M2 viewer.
pub fn load(root: &Path, sector: u32) -> Result<(Scene, String, [f32; 3])> {
    SectorLoader::new(root)?.load(sector)
}

fn append_clearance(
    faces: &mut Vec<[Vec3; 3]>,
    geometry: nfsmw_formats::collision::CollisionGeometry,
) {
    // CARP's native basis differs from the visual assets' basis. Mirror the
    // wheel-support filter in ground_world, including flags 1 and 2.
    let point = |[x, y, z]: [f32; 3]| Vec3::new(z, y, x);
    for triangle in geometry.triangles {
        if triangle.flags & 8 != 0 {
            continue;
        }
        let [a, b, c] = triangle.vertices.map(point);
        let n = (b - a).cross(c - a).normalize_or_zero();
        if n.y.abs() >= 0.84 {
            faces.push([a, b, c]);
        }
    }
    for wall in geometry.walls {
        if wall.activation_group != 0 {
            continue;
        }
        // Keep the contact band of each finite static barrier. Some walls
        // extend up entire mountains and would suppress all relief above them.
        let mut corners = wall.vertices.map(point);
        let top = corners[0].y.min(corners[2].y) + 1.5;
        for p in &mut corners {
            p.y = p.y.min(top);
        }
        let [a, b, c, d] = corners;
        faces.extend([[a, b, c], [a, c, d]]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_identity_and_affine_space_preserve_the_catalog_contract() {
        let mut model = scenery::Model {
            name: "A/B".into(),
            keys: [1, 0xab, 0, 0xcde],
            raw_tail: [123, 42, 0, 0],
        };
        let id = crate::catalog::scenery_id(&model);
        assert_eq!(id, "nfsmw-scenery/412f42/00000001,000000ab,00000000,00000cde/0000002a,00000000,00000000");
        model.raw_tail[0] += 1;
        assert_eq!(crate::catalog::scenery_id(&model), id);
        model.keys[1] += 1;
        assert_ne!(crate::catalog::scenery_id(&model), id);

        let placement = scenery::Placement {
            matrix: [-16384, 1024, 0, 512, 8192, 0, 0, 1536, 4096],
            translation: [10., 25., 3.],
            model_index: 0,
            flags: 0,
            bounds_min: [0.; 3],
            bounds_max: [0.; 3],
            raw_word_1c: 0,
        };
        let matrix = Mat3::from_cols_array(&placement.matrix.map(|v| v as f32 / 8192.));
        let pose = viewer_placement(matrix, placement.translation);
        let p = [3., 4., -5.];
        assert!(pose.determinant() < 0.);
        assert_eq!(pose.transform_point3(viewer(p).into()).to_array(), viewer(placement.transform_point(p)));
    }

    #[test]
    fn raw_mask_identity_survives_opaque_variants_and_distinguishes_missing() {
        let raw = SourceAtlas::new("test", Texture { width: 1, height: 1, rgba: Arc::from([255, 255, 255, 0]) });
        let mut opaque = raw.image.clone();
        Arc::make_mut(&mut opaque.rgba)[3] = 255;
        assert!(raw.has_mask());
        assert_ne!(raw.fingerprint(), SourceAtlas::new("test", opaque.clone()).fingerprint());
        assert_ne!(SourceAtlas::unresolved().fingerprint(), SourceAtlas::new("white", opaque).fingerprint());
    }

    #[test]
    fn direction_signs_use_the_placement_view_flags() {
        for name in [
            "XS_FWY_3FRAME_1B_EA_00",
            "XS_FWY_LRARROW_1B_EA",
            "XS_RW_ROSEWOOD_1B_EA_00",
            "XS_RP_MASTERSONSHIPYARD_1B_EA_00",
            "XS_GP_NORTHBAY_1B_EA_00",
            "XS_PC_OCEANHILLS_1B_EA_00",
        ] {
            for flags in [0x0200_8042, 0x0240_8042] {
                assert_eq!(
                    auxiliary_scenery(name, flags, false),
                    Some("direction sign")
                );
                assert_eq!(auxiliary_scenery(name, flags, true), None);
            }
            for flags in [0x0210_8040, 0x0250_8040] {
                assert_eq!(auxiliary_scenery(name, flags, false), None);
            }
        }
        assert_eq!(
            auxiliary_scenery("XS_BILLBOARDD_1B_00", 0x8042, false),
            None
        );
        assert_eq!(
            auxiliary_scenery("RFL_CT_REFWALL_28", 0x8042, false),
            Some("tunnel enclosure")
        );
    }

    #[test]
    #[ignore = "requires original installed game assets"]
    fn colonial_and_college_highway_keep_only_the_overhead_signs() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
        let mut loader = SectorLoader::new(Path::new(&root)).unwrap();
        let mut check = |disk, scene: u32, lower: &[usize], upper: &[usize]| {
            let (world, _, _) = loader.load(disk).unwrap();
            for (parts, expected) in [(lower, false), (upper, true)] {
                for ordinal in parts {
                    let prefix = format!("{scene}:{ordinal}:XS_");
                    let visible = world.meshes.iter().any(|m| m.name.starts_with(&prefix));
                    assert_eq!(visible, expected, "sign part {scene}:{ordinal}");
                }
            }
        };
        check(
            958,
            918,
            &[33, 36, 38, 40, 42, 45, 46],
            &[34, 37, 39, 41, 43, 44, 47],
        );
        check(
            417,
            417,
            &[72, 74, 76, 85, 88, 90],
            &[70, 75, 77, 86, 89, 91],
        );
        check(
            460,
            420,
            &[85, 88, 92, 95, 99, 109],
            &[86, 90, 91, 98, 102, 108],
        );
        check(219, 219, &[152, 159, 164], &[153, 157, 165]);
        let (preview, _, _) = loader.load_placement(958, 918, 38).unwrap();
        let source = preview.meshes.first().unwrap().environment.as_ref().unwrap();
        assert_eq!((source.disk, source.scene, source.placement), (958, 918, 38));
        assert_ne!(source.fingerprint, [0; 32]);
        let (world, audit) = loader.load_audited(958).unwrap();
        assert!(audit.exclusions.iter().any(|e| e.scene == 918 && e.placement == 38 && e.catalog_id == *source.catalog_id));
        assert!(world.meshes.iter().all(|m| m.environment.is_some()));
        assert!(preview
            .meshes
            .iter()
            .any(|m| m.name.starts_with("918:38:XS_FWY_")));
    }

    #[test]
    fn clearance_uses_physical_axes_support_flags_and_static_wall_bases() {
        use nfsmw_formats::collision::{CollisionGeometry, Triangle, Wall};
        let road = Triangle {
            vertices: [[0., 2., 40.], [10., 2., 40.], [0., 2., 50.]],
            material_key: 0,
            flags: 3,
            strip_flags: 0,
            instance_flags: 0,
            activation_group: 0,
            instance_index: 0,
            model_id: 0,
        };
        let wall = Wall {
            vertices: [[0., 24., 20.], [8., 24., 20.], [8., 4., 20.], [0., 4., 20.]],
            material_key: 0,
            flags: 0,
            instance_flags: 0,
            activation_group: 0,
            instance_index: 0,
            model_id: 0,
            wall_index: 0,
            reciprocal_length: 0.125,
        };
        let steep = Triangle {
            vertices: [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]],
            ..road.clone()
        };
        let mut faces = Vec::new();
        append_clearance(&mut faces, CollisionGeometry {
            triangles: vec![steep, Triangle { flags: 8, ..road.clone() }, road],
            walls: vec![Wall { activation_group: 7, ..wall.clone() }, wall],
            ..Default::default()
        });
        assert_eq!(faces.len(), 3);
        let index = nfsmw_render::TerrainClearance::new(faces);
        assert!(index.distance(Vec3::new(43., 2., 3.)) < 0.001);
        assert!(index.distance(Vec3::new(20., 5., 3.)) < 0.001);
        assert!((index.distance(Vec3::new(20., 8., 3.)) - 2.5).abs() < 0.001);
    }

    #[test]
    fn ground_masks_never_fill_unrelated_cutouts() {
        for atlas in ["TRNS_GRAVELA_LE_GRAVELA", "TRNS_GRAVELA_LD_GRAVELA",
                      "TRN_CT_HILLS", "TRN_CT_HILLS2", "TRNS_ALL_LW_PAVEMENTB_I",
                      "TRNS_ALL_LZ_SIDEWALKA_0", "ARC_TUNNEL_HIGHLANDS_JG"] {
            assert!(continuous_surface("TRN_CT_PROPS_HIGHLANDS", atlas));
            assert!(!continuous_surface("XT_TREE", atlas));
        }
        for atlas in ["ARC_CHAINLINKWALL", "TRNS_POND_LILYPADS_01", "TRNS_WATERBREAK_A",
                      "TRN_WATERFALL_A", "ARC_FRATFENCE1"] {
            assert!(!continuous_surface("TRN_CT_PROPS", atlas));
        }
    }

    #[test]
    #[ignore = "requires original installed game assets"]
    fn highlands_ground_and_tunnel_have_continuous_coverage() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
        let mut loader = SectorLoader::new(Path::new(&root)).unwrap();
        for (disk, id, placements, key) in [
            (650, 650, [13, 15], 0x5603_313f),
            (749, 709, [38, 40], 0x6bd5_a60b),
        ] {
            let (scene, _, _) = loader.load(disk).unwrap();
            for placement in placements {
                let mesh = scene.meshes.iter().find(|m| m.environment.as_ref().is_some_and(|s| {
                    s.scene == id && s.placement == placement && s.texture_key == key
                })).expect("Highlands structural surface");
                assert_eq!(mesh.environment.as_ref().unwrap().alpha, EnvironmentAlpha::Opaque);
                assert!(mesh.texture.rgba.chunks_exact(4).all(|p| p[3] == 255));
            }
        }
    }

    #[test]
    #[ignore = "requires original installed game assets"]
    fn terrain_clearance_finds_roads_before_loading_any_visual_sector() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
        let mut loader = SectorLoader::new(Path::new(&root)).unwrap();
        let index = loader.terrain_clearance().unwrap();
        let terrain = loader.terrain_scenes().unwrap();
        assert!(terrain.contains(&101) && terrain.contains(&904));
        assert!(!terrain.contains(&191) && !terrain.contains(&197));
        assert!(loader.decoded_shared.is_empty());
        assert!(loader.resource_index.is_none());
        // Highway 4 near the border of disks 944 and 1053, then North Junction.
        for p in [Vec3::new(151.33, 219.214, -2030.25), Vec3::new(2868.8, 47.2, -2709.4)] {
            assert!(index.distance(p) < 0.15, "{p:?} distance {}", index.distance(p));
        }
        assert_eq!(loader.streaming_inventory().unwrap().len(), 605);
    }

    #[test]
    #[ignore = "requires original installed game assets"]
    fn park_lamps_have_one_glass_emitter_per_placement() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
        let mut loader = SectorLoader::new(Path::new(&root)).unwrap();
        let mut lamps = HashSet::new();
        let mut supports = HashSet::new();
        // Disk sections from the original placement-bounds inventory.
        for disk in [
            311, 341, 347, 348, 354, 356, 843, 852, 853, 911, 950, 2006, 2017, 2047, 2049,
            2052, 2053, 2056,
        ] {
            for mesh in loader.load(disk).unwrap().0.meshes {
                let Some(source) = &mesh.environment else { continue };
                if source.solid != 0xbe0aa00f {
                    continue;
                }
                let id = (source.scene, source.placement);
                let role = nfsmw_render::graphics::material_role(&mesh.name);
                if source.draw == 0 {
                    assert_eq!(source.atlas.as_ref(), "OBJ_ETHNICSTREETLIGHT");
                    assert_eq!(role, "ParkLantern");
                    assert!(lamps.insert(id), "duplicate lamp {id:?}");
                } else {
                    assert!(!matches!(role.as_str(), "ParkLantern" | "Lamp" | "Neon"));
                    supports.insert(id);
                }
            }
        }
        assert_eq!(lamps, supports);
        assert_eq!(lamps.len(), 125);
        assert!(lamps.contains(&(2013, 69)));
    }

    #[test]
    #[ignore = "requires original installed game assets"]
    fn original_prop_draws_keep_exact_ownership_and_scaled_instances() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
        let mut loader = SectorLoader::new(Path::new(&root)).unwrap();
        for sector in [141, 143, 146, 162, 171, 348, 852, 1608, 1848] {
            let (scene, report, _) = loader.load(sector).unwrap();
            let props = loader.load_prop_registrations(sector).unwrap();
            let identities: HashSet<_> = props
                .iter()
                .map(|p| (p.identity.scene_id, p.identity.placement_index))
                .collect();
            let mut observed = HashSet::new();
            for mesh in scene.meshes {
                let mut parts = mesh.name.split(':');
                let identity = (
                    parts.next().unwrap().parse::<u32>().unwrap(),
                    parts.next().unwrap().parse::<usize>().unwrap(),
                );
                assert_eq!(mesh.name.ends_with(":m63"), identities.contains(&identity));
                if mesh.name.ends_with(":m63") {
                    observed.insert(identity);
                }
            }
            assert_eq!(observed, identities);
            if sector == 1848 {
                assert!(!report.contains("disk=1848 scene=1808 instance=14"));
                assert!(identities.contains(&(1808, 14)));
            }
        }
    }

    #[test]
    #[ignore = "requires original installed game assets"]
    fn fishmarket_keeps_original_ramp_and_roads_with_reported_material_limitation() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
        let mut loader = SectorLoader::new(Path::new(&root)).unwrap();
        let (scene, report, _) = loader.load(1957).unwrap();
        let ramp = scene
            .meshes
            .iter()
            .filter(|m| m.name.contains(":FISHMARKETRAMPB_CHOP_S17_R0:ramp"))
            .collect::<Vec<_>>();
        assert!(!ramp.is_empty());
        assert!(ramp.iter().all(|m| m.indices.len() == 12));
        assert!(ramp.iter().all(|m| m.environment.as_ref().is_some_and(
            |s| s.texture_key == 0x61a56b42 && s.fingerprint == [0; 32]
        )));
        assert!(scene
            .meshes
            .iter()
            .any(|m| m.name.contains(":TRN_CP_BE_ROAD_")));
        assert!(report.contains("unresolved primary texture 61a56b42"));
        assert!(!loader
            .collision_geometry(1957)
            .unwrap()
            .triangles
            .is_empty());
    }

    #[test]
    #[ignore = "requires original installed game assets"]
    fn full_spatial_inventory_preserves_roads_and_excludes_checked_global_sky() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
        let mut loader = SectorLoader::new(Path::new(&root)).unwrap();
        let raw = loader.inventory().unwrap();
        let spatial = loader.streaming_inventory().unwrap();
        assert_eq!(raw.len(), 606);
        assert_eq!(spatial.len(), 605);
        assert!(!spatial.iter().any(|s| s.id == 2600));
        for id in [141, 244, 464, 961, 1957] {
            assert!(spatial.iter().any(|s| s.id == id));
        }
        assert!(spatial.iter().all(|s| raw.iter().any(|r| r.id == s.id
            && r.bounds_min == s.bounds_min
            && r.bounds_max == s.bounds_max)));
    }
    #[test]
    #[ignore = "requires original installed game assets"]
    fn original_stream_inventory_and_sequential_sector_loads() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
        let mut loader = SectorLoader::new(Path::new(&root)).unwrap();
        let inventory = loader.inventory().unwrap();
        assert!(inventory.len() > 100);
        let sector = inventory.iter().find(|s| s.id == 141).unwrap();
        assert!(sector.bounds_min[0] < 373.0 && sector.bounds_max[0] > 373.0);
        let ids: Vec<u32> = std::env::var("NFS_MW_PROBE_SECTORS")
            .unwrap_or_else(|_| "141,142,143,141".into())
            .split(',')
            .map(|id| id.parse().unwrap())
            .collect();
        let mut failures = Vec::new();
        for id in ids {
            let start = std::time::Instant::now();
            match loader.load(id) {
                Ok((scene, report, center)) => {
                    for line in report.lines().filter(|l| {
                        l.contains("unresolved primary")
                            || l.contains("decorative model omitted")
                            || l.contains("lower-detail fallback")
                    }) {
                        println!("sector={id} {line}");
                    }
                    assert!(!scene.meshes.is_empty());
                    assert!(center.iter().all(|x| x.is_finite()));
                    let bytes: usize = scene
                        .meshes
                        .iter()
                        .map(|m| {
                            m.texture.rgba.len()
                                + m.vertices.len() * std::mem::size_of::<Vertex>()
                                + m.indices.len() * 4
                        })
                        .sum();
                    let mut pixels_seen = HashSet::new();
                    let unique_pixels: usize = scene
                        .meshes
                        .iter()
                        .filter_map(|m| {
                            pixels_seen
                                .insert(m.texture.rgba.as_ptr() as usize)
                                .then_some(m.texture.rgba.len())
                        })
                        .sum();
                    let geometry_bytes: usize = scene
                        .meshes
                        .iter()
                        .map(|m| {
                            m.vertices.len() * std::mem::size_of::<Vertex>() + m.indices.len() * 4
                        })
                        .sum();
                    println!(
                        "sector={id} draws={} logical_scene_bytes={bytes} unique_pixels={unique_pixels} resident_bytes={} seconds={:.3}",
                        scene.meshes.len(),
                        unique_pixels + geometry_bytes,
                        start.elapsed().as_secs_f32()
                    );
                }
                Err(error) => {
                    println!("sector={id} FAILED {error}");
                    failures.push((id, error.to_string()));
                }
            }
        }
        assert!(failures.is_empty(), "{failures:?}");
        loader.clear_decoded_cache();
        assert!(loader.decoded_shared.is_empty() && loader.shared_textures.is_empty());
    }
}
