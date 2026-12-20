//! Bounded catalog of original scenery placements and evidence-gated prop registrations.
use glam::{Mat4, Vec3};
use nfsmw_render::{Mesh, Scene};
use std::{collections::BTreeMap, path::Path};
#[path = "catalog_discovery.rs"]
mod discovery;
#[path = "catalog_registration.rs"]
mod registration;
pub use registration::RegistrationMetadata;

/// Stable identity shared by catalog entries, streamed draws and replacement
/// manifests. The first tail word is intentionally outside the catalog key.
pub fn scenery_id(model: &nfsmw_formats::scenery::Model) -> String {
    use std::fmt::Write;
    let mut id = String::with_capacity(80 + 2 * model.name.len());
    id.push_str("nfsmw-scenery/");
    for byte in model.name.bytes() {
        write!(&mut id, "{byte:02x}").unwrap();
    }
    for values in [&model.keys[..], &model.raw_tail[1..]] {
        for (index, value) in values.iter().enumerate() {
            let sep = if index == 0 { '/' } else { ',' };
            write!(&mut id, "{sep}{value:08x}").unwrap();
        }
    }
    id
}

// Catalog rebasing changes the draw space while the original disk and
// placement IDs remain useful for identifying the correct art.
fn rebase_source(mesh: &mut Mesh, transform: Mat4) {
    if let Some(source) = &mut mesh.environment {
        source.local_to_world = transform * source.local_to_world;
    }
}

struct PreviewCache {
    loader: crate::sector::SectorLoader,
    last: Option<(String, Scene, String)>,
}

/// Original model identity and representative placement; no inferred physics.
pub struct OriginalSource {
    preview_cache: std::sync::Arc<std::sync::Mutex<PreviewCache>>,
    pub root: std::path::PathBuf,
    pub sector: Option<u32>,
    pub scene: u32,
    pub placement: Option<usize>,
    pub pose: Mat4,
    pub solid_keys: [u32; 4],
    pub placement_count: usize,
    pub registrations: Vec<RegistrationMetadata>,
    pub group_placements: BTreeMap<nfsmw_formats::props::SceneryGroup, usize>,
    pub representative_groups: Vec<nfsmw_formats::props::SceneryGroup>,
}

pub struct CatalogEntry {
    pub original: Option<OriginalSource>,
    pub id: String,
    pub name: String,
    pub meshes: Vec<Mesh>,
    pub bounds: [Vec3; 2],
    pub prop: Option<crate::props::OriginalProp>,
}
pub struct Catalog {
    pub entries: Vec<CatalogEntry>,
}
impl Catalog {
    pub fn load(root: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut loader = crate::sector::SectorLoader::new(root)?;
        let mut entries = Vec::new();
        let (scene, _, _) = loader.load(141)?;
        collect_visuals(&mut entries, scene, 141);
        if entries.is_empty() {
            return Err("no compatible static catalog entries in sector141".into());
        }
        // Exact registered original meshes, rebased to their source pose origin.
        // The sampled sectors contain accepted cone, pylon and storefront sources.
        for sector in [171, 1848, 757] {
            let (scene, _, _) = loader.load(sector)?;
            for prop in loader.load_prop_registrations(sector)? {
                let id = format!(
                    "nfsmw-prop/{:08x}/{:08x}",
                    prop.attribute_key, prop.collision_key
                );
                if entries.iter().any(|entry| entry.id == id) {
                    continue;
                }
                let prefix = format!(
                    "{}:{}:",
                    prop.identity.scene_id, prop.identity.placement_index
                );
                let mut meshes: Vec<_> = scene
                    .meshes
                    .iter()
                    .filter(|m| m.name.starts_with(&prefix) && m.name.ends_with(":m63"))
                    .cloned()
                    .collect();
                if meshes.is_empty() {
                    continue;
                }
                let inverse = prop.original_pose.inverse();
                let mut min = Vec3::splat(f32::INFINITY);
                let mut max = Vec3::splat(f32::NEG_INFINITY);
                for mesh in &mut meshes {
                    rebase_source(mesh, inverse);
                    for vertex in &mut mesh.vertices {
                        let position = inverse.transform_point3(vertex.position.into());
                        vertex.position = position.to_array();
                        vertex.normal = inverse
                            .transform_vector3(vertex.normal.into())
                            .normalize_or_zero()
                            .to_array();
                        min = min.min(position);
                        max = max.max(position);
                    }
                }
                entries.push(CatalogEntry {
                    original: None,
                    id,
                    name: format!(
                        "{} {}",
                        if prop.destruction.is_some() {
                            "Breakable"
                        } else {
                            "Movable"
                        },
                        prop.model_name
                    ),
                    meshes,
                    bounds: [min, max],
                    prop: Some(prop),
                });
            }
            collect_visuals(&mut entries, scene, sector);
        }
        discovery::discover(root, &mut entries, loader)?;
        Ok(Self { entries })
    }
    pub fn instance(&self, id: &str, transform: Mat4, label: &str) -> Result<Scene, String> {
        if !transform.is_finite() {
            return Err("nonfinite instance transform".into());
        }
        let entry = self
            .entries
            .iter()
            .find(|e| e.id == id)
            .ok_or_else(|| format!("asset reference unavailable: {id}"))?;
        let mut meshes = entry.load_meshes()?;
        for mesh in &mut meshes {
            rebase_source(mesh, transform);
            mesh.name = if entry.prop.is_some() {
                format!("0:0:entity/{label}/{}:m63", mesh.name)
            } else {
                format!("entity/{label}/{}", mesh.name)
            };
            for vertex in &mut mesh.vertices {
                vertex.position = transform
                    .transform_point3(vertex.position.into())
                    .to_array();
                vertex.normal = transform
                    .transform_vector3(vertex.normal.into())
                    .normalize_or_zero()
                    .to_array();
            }
        }
        Ok(Scene { meshes })
    }
}

fn collect_visuals(entries: &mut Vec<CatalogEntry>, scene: Scene, sector: u32) {
    let mut groups = BTreeMap::<String, Vec<Mesh>>::new();
    for mesh in scene.meshes {
        let parts: Vec<_> = mesh.name.split(':').collect();
        if parts.len() < 4
            || mesh.name.ends_with(":m63")
            || ["TRN_", "PAN_", "PANORAMA_", "SHD_"]
                .iter()
                .any(|p| parts[2].starts_with(p))
        {
            continue;
        }
        let key = format!("nfsmw-pc-l2ra/{sector}/{}/{}", parts[0], parts[1]);
        groups.entry(key).or_default().push(mesh);
    }
    for (id, mut meshes) in groups {
        if entries.len() >= 36 {
            break;
        }
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for mesh in &meshes {
            for &i in &mesh.indices {
                let p = Vec3::from(mesh.vertices[i as usize].position);
                min = min.min(p);
                max = max.max(p);
            }
        }
        let extent = max - min;
        if !extent.is_finite()
            || extent.max_element() > 20.
            || extent.max_element() < 0.1
            || meshes.iter().map(|m| m.indices.len()).sum::<usize>() > 6000
        {
            continue;
        }
        let pivot = (min + max) * 0.5;
        for mesh in &mut meshes {
            rebase_source(mesh, Mat4::from_translation(-pivot));
            for v in &mut mesh.vertices {
                v.position = (Vec3::from(v.position) - pivot).to_array();
            }
        }
        let name = meshes[0].name.split(':').nth(2).unwrap_or("Original asset");
        if entries.len() >= 8
            && (visual_category(name) == "Other scenery"
                || entries.iter().any(|entry| entry.name == name))
        {
            continue;
        }
        entries.push(CatalogEntry {
            original: None,
            prop: None,
            id,
            name: name.into(),
            meshes,
            bounds: [min - pivot, max - pivot],
        });
    }
}

pub fn visual_category(name: &str) -> &'static str {
    let name = name.to_ascii_lowercase();
    if ["tree", "bush", "plant", "shrub"]
        .iter()
        .any(|word| name.contains(word))
    {
        "Vegetation"
    } else if ["fence", "rail", "barrier", "barricade"]
        .iter()
        .any(|word| name.contains(word))
    {
        "Fences and barriers"
    } else if ["sign", "pole", "post", "light"]
        .iter()
        .any(|word| name.contains(word))
    {
        "Signs, poles and lights"
    } else if ["bench", "hydrant", "trash", "crate", "mailbox", "bin"]
        .iter()
        .any(|word| name.contains(word))
    {
        "Street furniture"
    } else if ["glass", "breakdoor", "storefront"]
        .iter()
        .any(|word| name.contains(word))
    {
        "Glass and storefront candidates"
    } else {
        "Other scenery"
    }
}

impl CatalogEntry {
    /// Compatibility entries retain old project asset IDs, but are not additional archetypes.
    pub fn catalog_visible(&self) -> bool {
        self.original.is_some() && !self.registered_archetype()
    }

    pub fn registered_archetype(&self) -> bool {
        self.id.starts_with("nfsmw-registration/")
    }

    pub fn registered_model(&self) -> bool {
        self.catalog_visible()
            && self
                .original
                .as_ref()
                .is_some_and(|source| !source.registrations.is_empty())
    }

    pub fn grouped_model(&self) -> bool {
        self.catalog_visible()
            && self
                .original
                .as_ref()
                .is_some_and(|source| !source.group_placements.is_empty())
    }

    pub fn diagnostic(&self) -> &'static str {
        match &self.original {
            None => "Decoded legacy preview (compatibility alias)",
            Some(source) if source.placement.is_none() => "Unplaced model: no representative placement; direct solid preview unsupported",
            Some(source) if source.sector.is_none() => "Global scenery placement: global preview submission unsupported",
            Some(_) => "Metadata decoded; geometry/material dependencies checked lazily when selected; original physics unknown unless explicitly supported",
        }
    }

    pub fn can_preview(&self) -> bool {
        !self.meshes.is_empty()
            || self
                .original
                .as_ref()
                .is_some_and(|source| source.sector.is_some() && source.placement.is_some())
    }

    /// At most one original sector is decoded for a request; no catalog-wide mesh cache.
    pub fn load_meshes(&self) -> Result<Vec<Mesh>, String> {
        self.load_preview().map(|(meshes, _)| meshes)
    }

    pub fn load_preview(&self) -> Result<(Vec<Mesh>, String), String> {
        if !self.meshes.is_empty() {
            return Ok((self.meshes.clone(), self.diagnostic().into()));
        }
        let source = self.original.as_ref().ok_or("No source resource")?;
        let sector = source.sector.ok_or(self.diagnostic())?;
        let ordinal = source.placement.ok_or(self.diagnostic())?;
        // Reuse the editor selection for document validation and drawing. One shared
        // slot bounds residency regardless of how many entries the user browses.
        let mut cached = source
            .preview_cache
            .lock()
            .map_err(|_| "Preview cache unavailable")?;
        if let Some((id, scene, report)) = cached.last.as_ref() {
            if id == &self.id {
                return Ok((scene.meshes.clone(), report.clone()));
            }
        }
        cached.last = None;
        let (scene, report, _) = cached
            .loader
            .load_placement(sector, source.scene, ordinal)
            .map_err(|e| e.to_string())?;
        let prefix = format!("{}:{ordinal}:", source.scene);
        let mut meshes = scene
            .meshes
            .into_iter()
            .filter(|mesh| mesh.name.starts_with(&prefix))
            .collect::<Vec<_>>();
        if meshes.is_empty() {
            return Err(format!("{}: no submitted geometry for section {sector}, scene {}, placement {ordinal}; resource {:?}; missing dependency or unsupported view/event/shadow pass", self.name, source.scene, source.solid_keys));
        }
        let inverse = source.pose.inverse();
        if !inverse.is_finite() {
            return Err("Singular source placement".into());
        }
        let normal = source.pose.transpose();
        for mesh in &mut meshes {
            rebase_source(mesh, inverse);
            for vertex in &mut mesh.vertices {
                vertex.position = inverse.transform_point3(vertex.position.into()).to_array();
                vertex.normal = normal
                    .transform_vector3(vertex.normal.into())
                    .normalize_or_zero()
                    .to_array();
            }
        }
        let scene = Scene { meshes };
        if nfsmw_render::scene_payload_bytes(&scene) + report.len() as u64 <= 8 * 1024 * 1024 {
            cached.last = Some((self.id.clone(), scene.clone(), report.clone()));
        }
        Ok((scene.meshes, report))
    }
}
