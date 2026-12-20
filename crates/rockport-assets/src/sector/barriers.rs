//! Draw the installed race solids with their own layers. Road network edges
//! are not meshes, and CARP rectangle heights are not visual bounds.
use super::*;
use nfsmw_formats::race_barriers::{Catalog, Part, LOCKED, PLAYER, TRAFFIC};
use std::{
    collections::BTreeMap,
    sync::{Mutex, Weak},
};

struct Layer {
    texture: Texture,
    additive: bool,
    uv: [f32; 4],
}
impl Layer {
    fn from_descriptor(texture: Texture, d: &[u8]) -> Result<Self> {
        // 6c68b0 selects SRCALPHA / INVSRCALPHA or SRCALPHA / ONE.
        let additive = match d[0x56] {
            1 => false,
            2 => true,
            _ => return Err("unsupported race texture blend".into()),
        };
        let word = |i: usize| i16::from_le_bytes([d[i], d[i + 1]]) as f32;
        let uv = [
            word(0x5a) / 1024.,
            word(0x5c) / 1024.,
            word(0x58) / 256.,
            d[0x52] as f32,
        ];
        if uv[3] > 2. || (uv[3] == 2. && uv[2] <= 0.) {
            return Err("invalid race texture animation".into());
        }
        Ok(Self {
            texture,
            additive,
            uv,
        })
    }
}

pub struct Bank {
    models: HashMap<u32, OwnedSolid>,
    layers: HashMap<u32, Layer>,
}

impl Bank {
    /// Share the decoded solids and texture pixels across event selection,
    /// restarts, and tests, scoped to the installed catalog revision.
    pub fn load(root: &Path, catalog: &Arc<Catalog>) -> std::result::Result<Arc<Self>, String> {
        static BANK: Mutex<Option<(Weak<Catalog>, Arc<Bank>)>> = Mutex::new(None);
        let mut cache = BANK.lock().map_err(|_| "race model bank lock")?;
        let id = Arc::downgrade(catalog);
        if let Some((prev, bank)) = &*cache {
            if prev.ptr_eq(&id) {
                return Ok(Arc::clone(bank));
            }
        }
        let bank = Arc::new(Self::decode(root).map_err(|e| format!("Installed race assets: {e}"))?);
        *cache = Some((id, Arc::clone(&bank)));
        Ok(bank)
    }
    fn decode(root: &Path) -> Result<Self> {
        let loader = SectorLoader::new(root)?;
        let mut models = HashMap::new();
        let mut layers = HashMap::new();
        let mut keys = Vec::new();
        for solid in world_mesh::parse(&loader.shared, loader.shared_base)? {
            if matches!(solid.key, PLAYER | TRAFFIC | LOCKED) {
                keys.extend_from_slice(&solid.texture_keys);
                models.insert(solid.key, OwnedSolid::decode(&solid)?);
            }
        }
        for (base, bytes) in &loader.texture_packs {
            for src in profiled_textures(bytes, *base, Some(&keys), Limits::default())? {
                let at = src
                    .descriptor_offset
                    .checked_sub(*base)
                    .ok_or("invalid barrier descriptor")?;
                let d = bytes
                    .get(at..at + 124)
                    .ok_or("incomplete barrier descriptor")?;
                let key = src.key;
                let texture = SourceAtlas::decoded(src).image.clone();
                layers.insert(key, Layer::from_descriptor(texture, d)?);
            }
        }
        if models.len() != 3 || keys.iter().any(|k| !layers.contains_key(k)) {
            return Err("missing original track barrier models or textures".into());
        }
        Ok(Self { models, layers })
    }

    /// Batch within an activation group, keeping sort centres local to a
    /// junction. Each instance keeps its own affine transform and UV stream.
    pub fn meshes(&self, catalog: &Catalog, switches: &HashMap<u32, bool>) -> Vec<Mesh> {
        let mut batches = BTreeMap::new();
        for part in &catalog.parts {
            let Some(&flip) = switches.get(&part.key) else {
                continue;
            };
            // SCENERY_GROUP_DOOR is ordinary world scenery, not an arrow.
            let Some(model) = self.models.get(&part.solid) else {
                continue;
            };
            let (matrix, translation) = placement(part, flip);
            let normal = matrix.inverse().transpose();
            for draw in &model.draws {
                let key = model.texture_keys[draw.texture_slots[0] as usize];
                let layer = &self.layers[&key];
                let mesh = batches.entry((part.group, key)).or_insert_with(|| {
                    let label = format!("{} | {} | {:08x}", part.group, draw.name, key);
                    nfsmw_render::track_barrier_mesh(
                        &label,
                        layer.texture.clone(),
                        layer.additive,
                        layer.uv,
                    )
                });
                let stream = &model.streams[draw.stream].vertices;
                let base = mesh.vertices.len() as u32;
                for &index in &draw.indices {
                    let v = &stream[index as usize];
                    let c = v.color_argb;
                    mesh.vertices.push(Vertex {
                        position: viewer(
                            (matrix * Vec3::from_array(v.position) + translation).to_array(),
                        ),
                        normal: viewer(
                            (normal * Vec3::from_array(v.normal))
                                .normalize_or_zero()
                                .to_array(),
                        ),
                        uv: v.uv,
                        color: [16, 8, 0, 24].map(|n| ((c >> n) & 255u32) as f32 / 255.),
                    });
                }
                let start = mesh.indices.len();
                mesh.indices.extend(base..mesh.vertices.len() as u32);
                if matrix.determinant() < 0. {
                    for tri in mesh.indices[start..].chunks_exact_mut(3) {
                        tri.swap(1, 2);
                    }
                }
            }
        }
        batches.into_values().collect()
    }
}

fn placement(part: &Part, flip: bool) -> (Mat3, Vec3) {
    let p = &part.placement;
    let mut matrix = Mat3::from_cols_array(&p.matrix.map(|s| s as f32 / 8192.));
    // 728850 mirrors model X before the affine placement. The translation
    // and the slope of the actual road stay fixed.
    if flip && p.flags & 0x0080_0000 != 0 {
        matrix.x_axis = -matrix.x_axis;
    }
    (matrix, Vec3::from_array(p.translation))
}

#[test]
fn event_mirror_preserves_authored_deck_and_shear() {
    let mut part = Part {
        key: 0,
        group: 1,
        disk: 2,
        scene: 3,
        index: 0,
        solid: PLAYER,
        placement: scenery::Placement {
            bounds_min: [0.; 3],
            bounds_max: [0.; 3],
            translation: [100., 400., 18.],
            flags: 0x0280_8070,
            matrix: [4096, 6990, 615, -8013, 5029, 0, 0, 0, 8000],
            model_index: 0,
            raw_word_1c: 0,
        },
    };
    let local = Vec3::new(3.25, 0.049, 2.75);
    let transformed = |part: &Part, flip| {
        let (m, t) = placement(part, flip);
        viewer((m * local + t).to_array())
    };
    for flip in [true, false] {
        let x = if flip { -local.x } else { local.x };
        let expected = viewer(part.placement.transform_point([x, local.y, local.z]));
        assert!(Vec3::from_array(transformed(&part, flip)).distance(expected.into()) < 0.0001);
    }
    part.placement.flags &= !0x0080_0000;
    assert_eq!(transformed(&part, true), transformed(&part, false));
}
