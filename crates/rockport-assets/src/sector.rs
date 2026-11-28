use glam::{Mat3, Vec3};
use nfsmw_formats::{plain_tpk, scenery, texture::Limits, world_mesh};
use nfsmw_render::{Mesh, Scene, Texture, Vertex};
use std::{
    collections::{HashMap, HashSet},
    error::Error,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
    sync::Arc,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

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

fn profiled_textures(
    bytes: &[u8],
    base: usize,
    keys: Option<&[u32]>,
    limits: Limits,
) -> nfsmw_formats::Result<Vec<plain_tpk::Texture>> {
    let _profile = nfsmw_render::profile::span("assets.texture_decompress_decode");
    plain_tpk::parse_selected_at(bytes, base, keys, limits)
}

fn textures(
    file: &mut File,
    section: &scenery::Section,
    needed: &HashSet<u32>,
    out: &mut HashMap<u32, Texture>,
) -> Result<()> {
    let mut at = section.stream_offset;
    let end = at
        .checked_add(section.stream_bytes)
        .ok_or("section overflow")?;
    while at < end {
        let h = read_region(file, at, 8)?;
        let id = u32::from_le_bytes(h[..4].try_into()?);
        let size = u32::from_le_bytes(h[4..].try_into()?) as usize + 8;
        if at.checked_add(size).ok_or("chunk overflow")? > end {
            return Err("texture chunk outside section".into());
        }
        if id == 0xb3300000 {
            let bytes = read_region(file, at, size)?;
            let limits = Limits {
                max_decoded_total: 256 * 1024 * 1024,
                ..Limits::default()
            };
            let keys: Vec<_> = needed.iter().copied().collect();
            for t in profiled_textures(&bytes, at, Some(&keys), limits)? {
                if needed.contains(&t.key) {
                    out.insert(
                        t.key,
                        Texture {
                            width: t.width as u32,
                            height: t.height as u32,
                            rgba: t.rgba.into(),
                        },
                    );
                }
            }
        }
        at += size;
    }
    Ok(())
}

fn viewer(p: [f32; 3]) -> [f32; 3] {
    [p[0], p[2], -p[1]]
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

// Reflection enclosures are decoded assets for auxiliary views. Apply the
// native static flags gate for player views 1/2 (4fae40 -> 729120) before
// primary-view submission, rather than special-casing tunnel coordinates.
// The category bound keeps this focused correction from changing event props
// or other unresolved view passes. All 45 installed RFL placements reject this
// mask; ordinary TRN roads/shells and CARP collision remain intact.
// Evidence/audit: analysis/rockport-engine/second-tunnel-obstruction-fix/.
fn auxiliary_reflection_enclosure(solid: &OwnedSolid, flags: u32) -> bool {
    solid.name.starts_with("RFL_") && !scenery::placement_visible_in_view(flags, 0x12)
}

/// Metadata derived from authored scenery AABBs. Bounds prefer terrain models
/// and are in the renderer's X,Z,-Y coordinate system.
#[derive(Debug, Clone)]
pub struct SectorInfo {
    pub id: u32,
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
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

#[derive(Default)]
struct ResourceIndex {
    solids: HashMap<u32, (usize, usize)>,
    textures: HashMap<u32, (usize, usize)>,
}

/// Reuses directory and global source geometry across streaming loads. Only
/// global solids/textures are cached; sector scenes remain caller-owned.
/// Texture decoding cache is capped at 128 MiB and can be released explicitly.
pub struct SectorLoader {
    file: File,
    directory: Vec<scenery::Section>,
    shared: Vec<u8>,
    shared_base: usize,
    decoded_shared: HashMap<u32, Arc<OwnedSolid>>,
    shared_textures: HashMap<u32, Texture>,
    inventory_cache: Option<Vec<SectorInfo>>,
    texture_packs: Vec<(usize, Vec<u8>)>,
    resource_index: Option<ResourceIndex>,
    global_textures: Vec<u8>,
    gray_mid_a: Texture,
    prop_catalog: Arc<crate::props::PropCatalog>,
    last_prop_registrations: Option<(u32, Vec<crate::props::OriginalProp>)>,
}
impl SectorLoader {
    pub fn new(root: &Path) -> Result<Self> {
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN"))?;
        let prop_catalog = Arc::new(crate::props::PropCatalog::from_sources(
            &track,
            &std::fs::read(root.join("GLOBAL/attributes.bin"))?,
        )?);
        let mut file = File::open(root.join("TRACKS/STREAML2RA.BUN"))?;
        let directory = scenery::directory(&track, file.metadata()?.len() as usize)?;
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
            let h = read_region(&mut file, at, 8)?;
            let id = u32::from_le_bytes(h[..4].try_into()?);
            let size = u32::from_le_bytes(h[4..].try_into()?) as usize + 8;
            if at.checked_add(size).ok_or("chunk overflow")? > end {
                return Err("global texture chunk outside section".into());
            }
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
            texture_packs,
            resource_index: None,
            gray_mid_a: crate::destruction_visuals::gray_mid_a(root)?,
            global_textures: std::fs::read(root.join("GLOBAL/GLOBALB.BUN"))?,
            prop_catalog,
            last_prop_registrations: None,
        })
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
    // Cross-sector resources share keys but may be stored outside global packs.
    fn ensure_resource_index(&mut self) -> Result<()> {
        if self.resource_index.is_some() {
            return Ok(());
        }
        let mut index = ResourceIndex::default();
        for section in &self.directory {
            let mut at = section.stream_offset;
            let end = at
                .checked_add(section.stream_bytes)
                .ok_or("section overflow")?;
            while at < end {
                let h = read_region(&mut self.file, at, 8)?;
                let id = u32::from_le_bytes(h[..4].try_into()?);
                let size = u32::from_le_bytes(h[4..].try_into()?) as usize + 8;
                if at.checked_add(size).ok_or("chunk overflow")? > end {
                    return Err("resource index chunk outside section".into());
                }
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
        if let Some(cached) = &self.inventory_cache {
            return Ok(cached.clone());
        }
        let mut result = Vec::new();
        for section in &self.directory {
            let mut at = section.stream_offset;
            let end = at
                .checked_add(section.stream_bytes)
                .ok_or("section overflow")?;
            let mut scenes = Vec::new();
            while at < end {
                let h = read_region(&mut self.file, at, 8)?;
                let id = u32::from_le_bytes(h[..4].try_into()?);
                let size = u32::from_le_bytes(h[4..].try_into()?) as usize + 8;
                if at.checked_add(size).ok_or("chunk overflow")? > end {
                    return Err("inventory chunk outside section".into());
                }
                if id == 0x80034100 {
                    let bytes = read_region(&mut self.file, at, size)?;
                    scenes.extend(scenery::parse(&bytes, at)?);
                }
                at += size;
            }
            if scenes.is_empty() {
                continue;
            }
            let has_terrain = scenes.iter().any(|scene| {
                scene
                    .placements
                    .iter()
                    .any(|p| scene.models[p.model_index].name.starts_with("TRN_"))
            });
            let (mut min, mut max) = (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY));
            for scene in scenes {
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
        self.inventory_cache = Some(result.clone());
        Ok(result)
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
        let mut owners: HashMap<u32, Vec<u32>> = HashMap::new();
        for section in &self.directory {
            let mut at = section.stream_offset;
            let end = at + section.stream_bytes;
            while at < end {
                let h = read_region(&mut self.file, at, 8)?;
                let id = u32::from_le_bytes(h[..4].try_into()?);
                let size = u32::from_le_bytes(h[4..].try_into()?) as usize + 8;
                if at.checked_add(size).ok_or("scene owner overflow")? > end {
                    return Err("scene owner chunk outside section".into());
                }
                if id == 0x80034100 {
                    let bytes = read_region(&mut self.file, at, size)?;
                    for scene in scenery::parse(&bytes, at)? {
                        let disks = owners.entry(scene.section_id).or_default();
                        if !disks.contains(&section.id) {
                            disks.push(section.id);
                        }
                    }
                }
                at += size;
            }
        }
        Ok(owners)
    }
    pub fn load(&mut self, sector: u32) -> Result<(Scene, String, [f32; 3])> {
        self.load_selected(sector, None)
    }
    /// Isolated catalog preview. A user-selected race barrier can be inspected
    /// without enabling its event group or submitting it in free roam.
    pub fn load_placement(
        &mut self,
        sector: u32,
        scene: u32,
        ordinal: usize,
    ) -> Result<(Scene, String, [f32; 3])> {
        self.load_selected(sector, Some((scene, ordinal)))
    }
    fn load_selected(
        &mut self,
        sector: u32,
        selection: Option<(u32, usize)>,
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
        let _parse_profile = nfsmw_render::profile::span("assets.scenery_parse");
        let scenery = scenery::parse(&bytes, selected.stream_offset)?;
        let prop_batch = self.prop_catalog.sector_records_with_diagnostics(
            sector,
            &bytes,
            selected.stream_offset,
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
                        let index = &self.resource_index.as_ref().unwrap().solids;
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
                    self.shared_textures.insert(
                        texture.key,
                        Texture {
                            width: texture.width as u32,
                            height: texture.height as u32,
                            rgba: texture.rgba.into(),
                        },
                    );
                }
            }
        }
        let mut texture_map: HashMap<_, _> = needed
            .iter()
            .filter_map(|key| self.shared_textures.get(key).map(|t| (*key, t.clone())))
            .collect();
        textures(&mut self.file, &selected, &needed, &mut texture_map)?;
        if needed.contains(&crate::destruction_visuals::GRAY_MID_A) {
            texture_map
                .entry(crate::destruction_visuals::GRAY_MID_A)
                .or_insert_with(|| self.gray_mid_a.clone());
        }
        if self
            .shared_textures
            .values()
            .map(|t| t.rgba.len())
            .sum::<usize>()
            > 128 * 1024 * 1024
        {
            self.shared_textures.clear();
        }
        let mut dependency_packs: HashMap<(usize, usize), Vec<u32>> = HashMap::new();
        for key in &needed {
            if !texture_map.contains_key(key) {
                if let Some(span) = self.resource_index.as_ref().unwrap().textures.get(key) {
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
                let value = Texture {
                    width: texture.width as u32,
                    height: texture.height as u32,
                    rgba: texture.rgba.into(),
                };
                self.shared_textures.insert(texture.key, value.clone());
                texture_map.insert(texture.key, value);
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
                let value = Texture {
                    width: texture.width as u32,
                    height: texture.height as u32,
                    rgba: texture.rgba.into(),
                };
                self.shared_textures.insert(texture.key, value.clone());
                texture_map.insert(texture.key, value);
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
                texture_map.insert(
                    *key,
                    Texture {
                        width: 1,
                        height: 1,
                        rgba: vec![255; 4].into(),
                    },
                );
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
            for (instance, p) in scene.placements.iter().enumerate() {
                if selection.is_some_and(|key| key != (scene.section_id, instance)) {
                    continue;
                }
                count += 1;
                let model = &scene.models[p.model_index];
                let key = model.keys[0];
                if omitted.contains(&key) {
                    continue;
                }
                let solid = &decoded[&key];
                let mesh = &decoded[&key];
                if auxiliary_reflection_enclosure(solid, p.flags) {
                    report.push_str(&format!(
                        "auxiliary-view tunnel enclosure retained but not submitted: disk={sector} scene={} instance={instance} key={key:08x} flags={:08x} name={}\n",
                        scene.section_id, p.flags, solid.name
                    ));
                    continue;
                }
                // These separate SHD surfaces coincide with roads/terrain. Their
                // native blend state is unresolved; opaque submission causes z-fighting.
                // Retain decoded evidence, omit the unsupported shadow pass explicitly.
                if solid.name.starts_with("SHD_") {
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
                for draw in &mesh.draws {
                    let texture_key = solid.texture_keys[draw.texture_slots[0] as usize];
                    let format = mesh.streams[draw.stream].format;
                    // Cache one opacity variant per key, shared across all draws.
                    // This preserves foliage alpha without duplicating building
                    // pixel storage for every instance/material submission.
                    let texture = if matches!(format, 1 | 3 | 5) {
                        opaque_textures
                            .entry(texture_key)
                            .or_insert_with(|| {
                                let mut value = texture_map[&texture_key].clone();
                                for pixel in Arc::make_mut(&mut value.rgba).chunks_exact_mut(4) {
                                    pixel[3] = 255;
                                }
                                value
                            })
                            .clone()
                    } else {
                        texture_map[&texture_key].clone()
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
                    meshes.push(Mesh {
                        name: format!(
                            "{}:{instance}:{}:{}{}",
                            scene.section_id,
                            solid.name,
                            draw.name,
                            if prop_visuals.contains(&(scene.section_id, instance)) {
                                ":m63"
                            } else {
                                ""
                            }
                        ),
                        vertices,
                        indices,
                        texture,
                        tint: [2.0, 2.0, 2.0, 1.0], // Inspection exposure, not native lighting.
                        transparent: false,
                    });
                }
                report.push_str(&format!(
                "instance scene={} model={} key={key:08x} name={} determinant={determinant:.6}\n",
                scene.section_id, p.model_index, solid.name
            ));
            }
        }
        let triangles: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
        let center = ((min + max) * 0.5).to_array();
        report.push_str(&format!("\nRace barrier instances omitted: {event_barriers}. Formats 1/3/5 use opaque texture alpha; formats 0/6 retain cutouts. Inspection exposure multiplier 2.0. These are explicit viewer policies, not native shader/event equivalence.\n"));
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
            .map(|t| t.rgba.len())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires original installed game assets"]
    fn original_prop_draws_keep_exact_ownership_and_unsupported_scales() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
        let mut loader = SectorLoader::new(Path::new(&root)).unwrap();
        for sector in [171, 1848] {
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
                assert!(report.contains("disk=1848 scene=1808 instance=14"));
                assert!(report.contains("native promoted matrix exceeds rigid solver tolerance"));
                assert!(!identities.contains(&(1808, 14)));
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
