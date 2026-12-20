//! Derived world textures and near-field canopy detail. Only renderer-owned
//! copies are modified, after collision and editor picking have been built.
use super::*;

// During the last quarter of a detail range draw both meshes with
// complementary pixel masks. Zero skips a draw, one covers every pixel.
// A negative mask selects the other side of the same threshold (lighting.wgsl).
pub(super) fn lod_masks(distance: f32, limit: f32) -> [f32; 2] {
    let t = ((limit - distance) * 4. / limit).clamp(0., 1.);
    let near = t * t * (3. - 2. * t);
    if near <= 0. {
        [0., 1.]
    } else if near >= 1. {
        [1., 0.]
    } else {
        [near, -near]
    }
}

#[test]
fn detail_coverage_is_continuous_and_exactly_one_mesh_owns_each_sample() {
    for limit in [3.8, 16., 32.] {
        assert_eq!(lod_masks(0., limit), [1., 0.]);
        assert_eq!(lod_masks(limit, limit), [0., 1.]);
        let mut previous = 1.;
        for i in 0..=100 {
            let masks = lod_masks(limit * i as f32 / 100., limit);
            assert!(masks[0] <= previous && previous - masks[0] < 0.061);
            previous = masks[0];
            for j in 0..64 {
                let sample = j as f32 / 64.;
                let visible = |mask: f32| {
                    if mask < 0. {
                        sample >= -mask
                    } else {
                        sample < mask
                    }
                };
                assert_ne!(visible(masks[0]), visible(masks[1]));
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Filter {
    Source,
    Solid,
    Cutout,
}

pub(super) fn key(mesh: &Mesh, surface: Surface, cache: &mut TextureFingerprints) -> TextureKey {
    let mut key = texture_key(&mesh.texture, cache);
    key.3 = match surface {
        Surface::Foliage => Filter::Cutout,
        Surface::Base if environment_signs::reconstructed(mesh) => Filter::Solid,
        s if s.is_architecture() => Filter::Solid,
        Surface::Turf | Surface::Rock | Surface::Bark | Surface::Asphalt | Surface::Marking | Surface::Concrete => Filter::Solid,
        _ => Filter::Source,
    };
    key
}

// Store the source alongside each chain for hash collision checks. The worker
// builds each chain once per sector. Release it as soon as the upload is queued.
#[derive(Debug, Default)]
pub(super) struct Maps(HashMap<TextureKey, Vec<(Texture, Vec<Texture>)>>);

// Keep expensive canopy reconstructions resident across a run of unique
// facades. Both queues hold immutable CPU data on the asset worker only.
fn filtered(key: TextureKey, source: &Texture) -> Vec<Texture> {
    struct Entry {
        key: TextureKey,
        source: Texture,
        levels: Vec<Texture>,
        bytes: usize,
    }
    thread_local! {
        static CUTOUTS: RefCell<VecDeque<Entry>> = const { RefCell::new(VecDeque::new()) };
        static SOLIDS: RefCell<VecDeque<Entry>> = const { RefCell::new(VecDeque::new()) };
    }
    let (recent, capacity, limit) = if key.3 == Filter::Cutout {
        (&CUTOUTS, 32, 20 * 1024 * 1024)
    } else {
        (&SOLIDS, 128, 16 * 1024 * 1024)
    };
    recent.with_borrow_mut(|cache| {
        if let Some(i) = cache.iter().position(|e| {
            e.key == key
                && (Arc::ptr_eq(&e.source.rgba, &source.rgba) || e.source.rgba == source.rgba)
        }) {
            let hit = cache.remove(i).unwrap();
            let levels = hit.levels.clone();
            cache.push_front(hit);
            return levels;
        }
        let levels = foliage::mip_chain(source, key.3 == Filter::Cutout);
        let bytes = source.rgba.len() + levels.iter()
            .filter(|t| !Arc::ptr_eq(&t.rgba, &source.rgba))
            .map(|t| t.rgba.len()).sum::<usize>();
        if bytes <= limit {
            let mut used = cache.iter().map(|e| e.bytes).sum::<usize>();
            while used + bytes > limit || cache.len() >= capacity {
                used -= cache.pop_back().unwrap().bytes;
            }
            cache.push_front(Entry {
                key,
                source: source.clone(),
                levels: levels.clone(),
                bytes,
            });
        }
        levels
    })
}

impl Maps {
    // The pump finishes one sector at a time. Reuse the GPU view of any
    // resident copy of this atlas, retaining it only until the last eviction.
    pub fn reuse(&mut self, sectors: &BTreeMap<u32, GpuSector>, textures: &mut UploadedTextures) {
        for (key, bucket) in &mut self.0 {
            bucket.retain(|(source, _)| {
                let found = sectors
                    .values()
                    .filter(|s| !s.refinements.contains(*key))
                    .filter_map(|s| s.shared.get(key))
                    .flatten()
                    .find(|(t, _, _)| Arc::ptr_eq(&source.rgba, &t.rgba) || source.rgba == t.rgba);
                if let Some(entry) = found {
                    textures.entry(*key).or_default().push(entry.clone());
                }
                found.is_none()
            });
        }
    }

    pub fn prepare(&mut self, key: TextureKey, source: &Texture) -> u64 {
        if key.3 == Filter::Source {
            return 0;
        }
        let bucket = self.0.entry(key).or_default();
        if bucket
            .iter()
            .any(|(t, _)| Arc::ptr_eq(&t.rgba, &source.rgba) || t.rgba == source.rgba)
        {
            return 0;
        }
        let levels = filtered(key, source);
        let size = levels.iter().map(|m| m.rgba.len()).sum::<usize>();
        bucket.push((source.clone(), levels));
        (size - source.rgba.len()) as u64
    }
    pub fn take(&mut self, key: TextureKey, source: &Texture) -> Vec<Texture> {
        if key.3 == Filter::Source {
            return vec![source.clone()];
        }
        if let Some(bucket) = self.0.get_mut(&key) {
            if let Some(i) = bucket
                .iter()
                .position(|(t, _)| Arc::ptr_eq(&t.rgba, &source.rgba) || t.rgba == source.rgba)
            {
                return bucket.swap_remove(i).1;
            }
        }
        // Direct non-streamed editor scenes.
        foliage::mip_chain(source, key.3 == Filter::Cutout)
    }
}

// Reuse the terrain range mechanism for the folds in the forest canopy.
// Every spray keeps its own orientation and outer corners even in the most
// distant shadow pass. Indices have been remapped by the material batcher.
pub(super) fn stand_lods(scene: &mut Scene, coarse: &mut [u32]) {
    for (mesh, count) in scene.meshes.iter_mut().zip(coarse) {
        if *count != 0 || !mesh.name.contains(":treecards:STAND") || prop_instance(&mesh.name).is_some() {
            continue;
        }
        let ids = &mut mesh.indices;
        let len = ids.len();
        if len % 12 != 0 || !ids.chunks_exact(12).all(|t| {
            t[1] == t[3] && t[2] == t[5] && t[2] == t[6] && t[4] == t[7]
                && t[7] == t[9] && t[8] == t[11]
        }) {
            continue;
        }
        ids.reserve(len / 2);
        for i in (0..len).step_by(12) {
            let corners = [ids[i], ids[i+1], ids[i+8], ids[i+1], ids[i+10], ids[i+8]];
            ids.extend_from_slice(&corners);
        }
        *count = (len / 2) as u32;
    }
}

pub(super) fn add_sprays(mesh: &mut Mesh, surface: Surface) {
    // Add small angled clusters inside individual crowns. Never duplicate a
    // skyline billboard, a combined treeline or a trunk.
    if surface != Surface::Foliage
        || mesh.name.contains(":treecards:STAND")
        || !mesh.name.contains(":treeleaves")
        || mesh.name.contains("TREELINE")
        || mesh.name.contains("DEINST")
    {
        return;
    }
    let bounds = indexed_bounds(mesh);
    if bounds.extent.max_element() > 18. {
        return;
    }
    let count = mesh.indices.len();
    for start in (0..count).step_by(12) {
        let Some(pair) = mesh.indices.get(start..start + 6) else {
            break;
        };
        let mut ids = [0; 4];
        let mut n = 0;
        for &i in pair {
            if !ids[..n].contains(&i) {
                if n == 4 {
                    n = 5;
                    break;
                }
                ids[n] = i;
                n += 1;
            }
        }
        if n != 4 {
            continue;
        }
        let card = ids.map(|i| mesh.vertices[i as usize]);
        let center = card.iter().map(|v| Vec3::from(v.position)).sum::<Vec3>() * 0.25;
        let offset = center - bounds.center;
        let roll = (center.x * 1.7 + center.z * 0.6).sin();
        let rotation = glam::Mat3::from_rotation_y(0.83 + roll * 0.4)
            * glam::Mat3::from_rotation_x(roll * 0.6);
        let base = mesh.vertices.len() as u32;
        let indices = std::array::from_fn::<_, 6, _>(|i| {
            base + ids.iter().position(|id| *id == pair[i]).unwrap() as u32
        });
        for mut v in card {
            let p =
                offset * 0.82 + rotation * (Vec3::from(v.position) - center) * (0.51 + 0.08 * roll);
            v.position = (bounds.center + p.clamp(-bounds.extent, bounds.extent)).into();
            v.normal = (rotation * Vec3::from(v.normal)).into();
            // Negative alpha is an internal vertex tag for the distance fade.
            v.color[3] = -1.;
            mesh.vertices.push(v);
        }
        mesh.indices.extend(indices);
    }
}

// Tileable, elongated ridged noise. R/G are tangent-space slopes, B carries
// fissure depth and A the fine fibres. One shared linear map for all species.
pub(super) fn bark_map(d: &wgpu::Device, q: &wgpu::Queue) -> wgpu::TextureView {
    const N: usize = 512;
    fn noise(x: f32, y: f32, n: i32, m: i32) -> f32 {
        let u = x * n as f32;
        let v = y * m as f32;
        let at = |i: i32, j: i32| {
            let mut seed = ((u.floor() as i32 + i).rem_euclid(n) as u32).wrapping_mul(0x9e3779b9)
                ^ ((v.floor() as i32 + j).rem_euclid(m) as u32).wrapping_mul(0x85ebca6b);
            seed = (seed ^ (seed >> 16)).wrapping_mul(0x7feb352d);
            (seed ^ (seed >> 15)) as f32 / u32::MAX as f32
        };
        let smooth = |s: f32| s * s * (3. - 2. * s);
        let a = smooth(u - u.floor());
        let b = smooth(v - v.floor());
        (at(0, 0) * (1. - a) + at(1, 0) * a) * (1. - b) + (at(0, 1) * (1. - a) + at(1, 1) * a) * b
    }
    let field: Vec<_> = (0..N * N)
        .map(|i| {
            let y = (i / N) as f32 / N as f32;
            let x = (i % N) as f32 / N as f32;
            let u = x + 0.043 * noise(x, y, 5, 6) + 0.012 * noise(x, y, 18, 17);
            let grooves = (2. * noise(u, y, 18, 4) - 1.).abs();
            let fibre = noise(u, y, 157, 31);
            let h = grooves.sqrt() * 0.56 + noise(u, y, 56, 11) * 0.32 + fibre * 0.12;
            (h, fibre)
        })
        .collect();
    let mut data = Vec::with_capacity(N * N * 6);
    for (i, &(h, f)) in field.iter().enumerate() {
        let at = |x: usize, y: usize| field[((i / N + y) % N) * N + (i % N + x) % N].0;
        let sx = at(N - 1, 0) - at(1, 0);
        let sy = at(0, N - 1) - at(0, 1);
        data.extend([0.5 + sx, 0.5 + sy, h, f].map(|v| (v * 255.) as u8));
    }
    graphics::detail_texture(d, q, "Bark relief", N, data)
}
