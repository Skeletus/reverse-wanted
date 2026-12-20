//! Optional local GLB models. Match a source subdraw and retain its draw index,
//! transforms, ownership and event state. Inputs are Y-up metres at source pivot.
use super::{environment_enabled, Mesh, Result, Scene, Texture, Vertex};
use glam::{Mat3, Vec3};
use serde_json::Value;
use std::{
    collections::HashMap,
    fs::File,
    io::{Cursor, Read},
    path::Path,
    sync::{Arc, OnceLock},
};

type Pack = HashMap<String, HashMap<u32, Arc<Model>>>;
const MAX_FILE: usize = 8 << 20;
const MAX_RESIDENT: usize = 64 << 20;
const MAX_VERTICES: usize = 65_536;
const MAX_INDICES: usize = 300_000;

struct Model {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    counts: [u32; 3],
    texture: Texture,
    tint: [f32; 4],
    lo: Vec3,
    hi: Vec3,
}

fn bounded(path: &Path, cap: usize) -> Result<Vec<u8>> {
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err("expected a regular file".into());
    }
    let mut bytes = Vec::new();
    file.take(cap as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > cap {
        return Err("model input exceeds byte budget".into());
    }
    Ok(bytes)
}

fn read_pack(root: &Path) -> Result<Pack> {
    let file = root.join("models.json");
    if !file.exists() {
        return Ok(Pack::new());
    }
    let root = root.canonicalize()?;
    let manifest: Value = serde_json::from_slice(&bounded(&file, 2 << 20)?)?;
    if manifest["version"] != 1 {
        return Err("unsupported model pack version".into());
    }
    let mut pack = Pack::new();
    let mut files = HashMap::new();
    let mut resident = 0;
    for (id, draws) in manifest["models"]
        .as_object()
        .ok_or("missing model table")?
    {
        let mut models = HashMap::new();
        for (ordinal, name) in draws.as_object().ok_or("missing draw table")? {
            let draw = ordinal.parse::<u32>()?;
            let name = name.as_str().ok_or("missing GLB filename")?;
            let path = Path::new(name);
            if !path
                .components()
                .all(|component| matches!(component, std::path::Component::Normal(_)))
                || path.extension().and_then(|e| e.to_str()) != Some("glb")
            {
                eprintln!("Ignoring invalid environment model path {name:?}");
                continue;
            }
            let entry = files.entry(name).or_insert_with(|| -> Result<Arc<Model>> {
                let path = root.join(path).canonicalize()?;
                if !path.starts_with(&root) {
                    return Err("model outside pack".into());
                }
                let model = Model::decode(&bounded(&path, MAX_FILE)?)?;
                let bytes = model.vertices.capacity() * size_of::<Vertex>()
                    + model.indices.capacity() * 4
                    + model.texture.rgba.len();
                if resident + bytes > MAX_RESIDENT {
                    return Err("model memory budget exceeded".into());
                }
                resident += bytes;
                Ok(Arc::new(model))
            });
            match entry {
                Ok(model) => {
                    models.insert(draw, Arc::clone(model));
                }
                Err(error) => eprintln!("Skipping environment model {name:?}: {error}"),
            }
        }
        if !models.is_empty() {
            pack.insert(id.clone(), models);
        }
    }
    Ok(pack)
}

fn models() -> &'static Pack {
    static PACK: OnceLock<Pack> = OnceLock::new();
    PACK.get_or_init(|| {
        read_pack(Path::new(".rockport/environment")).unwrap_or_else(|error| {
            eprintln!("Environment model pack unavailable: {error}");
            Pack::new()
        })
    })
}

/// Reject a replacement with a different pivot or envelope. The original
/// collision proxy and road clearance must remain credible at every LOD.
fn find<'a>(pack: &'a Pack, mesh: &Mesh) -> Option<&'a Model> {
    let source = mesh.environment.as_ref()?;
    let model = pack.get(source.catalog_id.as_ref())?.get(&source.draw)?;
    let inverse = source.local_to_world.inverse();
    if !inverse.is_finite() {
        return None;
    }
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for &index in &mesh.indices {
        let p = inverse.transform_point3(mesh.vertices.get(index as usize)?.position.into());
        lo = lo.min(p);
        hi = hi.max(p);
    }
    let tolerance = Vec3::splat(0.08) + ((hi - lo) * 0.05).min(Vec3::splat(0.25));
    ((model.lo - lo)
        .abs()
        .max((model.hi - hi).abs())
        .cmple(tolerance)
        .all())
    .then_some(model)
}

pub(super) fn has_replacement(mesh: &Mesh) -> bool {
    find(models(), mesh).is_some()
}

pub(super) fn replace(scene: &mut Scene) {
    if !environment_enabled() || models().is_empty() {
        return;
    }
    for mesh in &mut scene.meshes {
        if mesh
            .environment
            .as_ref()
            .is_none_or(|s| s.model_lods.is_some())
        {
            continue;
        }
        if let Some(model) = find(models(), mesh) {
            model.apply(mesh);
        }
    }
}

impl Model {
    fn apply(&self, mesh: &mut Mesh) {
        let source = mesh
            .environment
            .as_mut()
            .expect("matched environment model");
        let pose = source.local_to_world;
        let normal = Mat3::from_mat4(pose).inverse().transpose();
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        mesh.vertices = self
            .vertices
            .iter()
            .map(|v| {
                let p = pose.transform_point3(v.position.into());
                lo = lo.min(p);
                hi = hi.max(p);
                Vertex {
                    position: p.to_array(),
                    normal: (normal * Vec3::from(v.normal))
                        .normalize_or_zero()
                        .to_array(),
                    ..*v
                }
            })
            .collect();
        mesh.indices.clone_from(&self.indices);
        if pose.determinant() < 0. {
            for tri in mesh.indices.chunks_exact_mut(3) {
                tri.swap(1, 2);
            }
        }
        source.model_lods = Some(self.counts);
        source.model_bounds = Some((((hi + lo) * 0.5).to_array(), ((hi - lo) * 0.5).to_array()));
        mesh.texture = self.texture.clone();
        mesh.tint = self.tint;
        let insert = [":m63", ":breaker"]
            .iter()
            .find_map(|s| mesh.name.strip_suffix(s).map(str::len))
            .unwrap_or(mesh.name.len());
        mesh.name.insert_str(insert, ":REBUILT");
    }
}

// Restricted, embedded glTF 2.0. Buffer ranges and counts are checked before
// allocating vertex buffers. Unsupported data fails closed to source art.
fn number(value: &Value) -> Result<usize> {
    usize::try_from(value.as_u64().ok_or("expected nonnegative integer")?).map_err(Into::into)
}
fn or_number(value: &Value, default: usize) -> Result<usize> {
    if value.is_null() {
        Ok(default)
    } else {
        number(value)
    }
}
fn word(bytes: &[u8], start: usize) -> Result<usize> {
    Ok(u32::from_le_bytes(bytes.get(start..start + 4).ok_or("short GLB")?.try_into()?) as usize)
}
fn chunk<'a>(bytes: &mut &'a [u8], expected: usize) -> Result<&'a [u8]> {
    let len = word(bytes, 0)?;
    if len % 4 != 0 || word(bytes, 4)? != expected || len > bytes.len() - 8 {
        return Err("invalid GLB chunk".into());
    }
    let (head, rest) = bytes[8..].split_at(len);
    *bytes = rest;
    Ok(head)
}

struct Glb<'a> {
    doc: Value,
    bin: &'a [u8],
}
struct Data<'a> {
    bytes: &'a [u8],
    count: usize,
    stride: usize,
    component: usize,
    width: usize,
}
impl Data<'_> {
    fn floats<const N: usize>(&self, i: usize) -> Result<[f32; N]> {
        if self.component != 5126 || self.width != N || i >= self.count {
            return Err("unsupported float attribute".into());
        }
        let mut result = [0.; N];
        for (j, f) in result.iter_mut().enumerate() {
            *f = f32::from_bits(word(self.bytes, i * self.stride + j * 4)? as u32);
            if !f.is_finite() {
                return Err("nonfinite vertex data".into());
            }
        }
        Ok(result)
    }
    fn index(&self, i: usize) -> Result<u32> {
        let bytes = &self.bytes[i * self.stride..];
        Ok(match self.component {
            5121 => bytes[0].into(),
            5123 => u16::from_le_bytes(bytes[..2].try_into()?).into(),
            5125 => word(bytes, 0)? as u32,
            _ => return Err("unsupported index format".into()),
        })
    }
}

impl<'a> Glb<'a> {
    fn read(bytes: &'a [u8]) -> Result<Self> {
        if bytes.len() > MAX_FILE
            || word(bytes, 0)? != 0x46546c67
            || word(bytes, 4)? != 2
            || word(bytes, 8)? != bytes.len()
        {
            return Err("invalid GLB 2 header".into());
        }
        let mut rest = &bytes[12..];
        let json = chunk(&mut rest, 0x4e4f534a)?;
        if json.len() > 1024 * 1024 {
            return Err("GLB metadata too large".into());
        }
        let doc: Value = serde_json::from_slice(json)?;
        let bin = chunk(&mut rest, 0x004e4942)?;
        let len = number(&doc["buffers"][0]["byteLength"])?;
        if !rest.is_empty()
            || doc["asset"]["version"] != "2.0"
            || doc["buffers"].as_array().map(Vec::len) != Some(1)
            || !doc["buffers"][0]["uri"].is_null()
            || len > bin.len()
            || bin.len() - len > 3
            || ["skins", "animations", "extensionsRequired"]
                .iter()
                .any(|key| !doc[*key].is_null())
        {
            return Err("only embedded uncompressed static GLB 2 models supported".into());
        }
        Ok(Self {
            doc,
            bin: &bin[..len],
        })
    }

    fn view(&self, id: usize) -> Result<&[u8]> {
        let view = &self.doc["bufferViews"][id];
        let offset = or_number(&view["byteOffset"], 0)?;
        let length = number(&view["byteLength"])?;
        if number(&view["buffer"])? != 0 || !view["extensions"].is_null() {
            return Err("unsupported GLB buffer view".into());
        }
        self.bin
            .get(offset..)
            .and_then(|b| b.get(..length))
            .ok_or_else(|| "buffer view outside GLB".into())
    }

    fn data(&self, accessor: &Value) -> Result<Data<'_>> {
        let a = &self.doc["accessors"][number(accessor)?];
        let view = number(&a["bufferView"])?;
        let bytes = self
            .view(view)?
            .get(or_number(&a["byteOffset"], 0)?..)
            .ok_or("invalid attribute offset")?;
        let count = number(&a["count"])?;
        let width = match a["type"].as_str() {
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4") => 4,
            Some("SCALAR") => 1,
            _ => return Err("unsupported accessor".into()),
        };
        let component = number(&a["componentType"])?;
        let size = width
            * match component {
                5121 => 1,
                5123 => 2,
                5125 | 5126 => 4,
                _ => return Err("unsupported component type".into()),
            };
        let stride = or_number(&self.doc["bufferViews"][view]["byteStride"], size)?;
        if !a["sparse"].is_null()
            || a["normalized"] == true
            || count == 0
            || count > MAX_INDICES
            || !(size..=252).contains(&stride)
            || (count - 1) * stride + size > bytes.len()
        {
            return Err("invalid accessor layout".into());
        }
        Ok(Data {
            bytes,
            count,
            stride,
            component,
            width,
        })
    }

    fn material(&self, id: Option<usize>) -> Result<(Texture, [f32; 4])> {
        let material = match id {
            Some(i) => self.doc["materials"].get(i).ok_or("missing material")?,
            None => &Value::Null,
        };
        if !material["alphaMode"].is_null() && material["alphaMode"] != "OPAQUE" {
            return Err("GLB override requires an opaque material".into());
        }
        let base = &material["pbrMetallicRoughness"];
        let mut tint = [1.; 4];
        if !base["baseColorFactor"].is_null() {
            tint = serde_json::from_value(base["baseColorFactor"].clone())?;
            if !tint.iter().all(|c| (0.0..=1.0).contains(c)) {
                return Err("invalid base color".into());
            }
            tint[3] = 1.;
        }
        let info = &base["baseColorTexture"];
        if info.is_null() {
            return Ok((
                Texture {
                    width: 1,
                    height: 1,
                    rgba: Arc::from([255; 4]),
                },
                tint,
            ));
        }
        let texture = &self.doc["textures"][number(&info["index"])?];
        let image = &self.doc["images"][number(&texture["source"])?];
        if image["mimeType"] != "image/png"
            || !image["uri"].is_null()
            || or_number(&info["texCoord"], 0)? != 0
        {
            return Err("expected embedded PNG with TEXCOORD_0".into());
        }
        let png = self.view(number(&image["bufferView"])?)?;
        let mut reader = image::io::Reader::with_format(Cursor::new(png), image::ImageFormat::Png);
        let mut limits = image::io::Limits::default();
        limits.max_image_width = Some(1024);
        limits.max_image_height = Some(1024);
        limits.max_alloc = Some(32 << 20);
        reader.limits(limits);
        let mut rgba = reader.decode()?.into_rgba8();
        for pixel in rgba.pixels_mut() {
            pixel[3] = 255;
        }
        Ok((
            Texture {
                width: rgba.width(),
                height: rgba.height(),
                rgba: rgba.into_raw().into(),
            },
            tint,
        ))
    }
}

impl Model {
    fn decode(bytes: &[u8]) -> Result<Model> {
        let glb = Glb::read(bytes)?;
        let nodes = glb.doc["nodes"].as_array().ok_or("missing LOD nodes")?;
        if nodes.len() != 3 {
            return Err("expected three LOD nodes".into());
        }
        let mut counts = [0; 3];
        let mut vertices = vec![];
        let mut indices = vec![];
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        let mut material = None;
        for (lod, name) in ["LOD0", "LOD1", "LOD2"].into_iter().enumerate() {
            let node = nodes
                .iter()
                .find(|node| node["name"] == name)
                .ok_or("missing named LOD")?;
            if [
                "matrix",
                "translation",
                "scale",
                "rotation",
                "children",
                "skin",
            ]
            .iter()
            .any(|key| !node[*key].is_null())
            {
                return Err("bake transforms before exporting GLB".into());
            }
            let mesh = &glb.doc["meshes"][number(&node["mesh"])?];
            let [primitive] = mesh["primitives"]
                .as_array()
                .ok_or("no primitives")?
                .as_slice()
            else {
                return Err("expected one primitive per draw".into());
            };
            if or_number(&primitive["mode"], 4)? != 4
                || !primitive["targets"].is_null()
                || !primitive["extensions"].is_null()
            {
                return Err("expected uncompressed triangle list".into());
            }
            let id = primitive.get("material").map(number).transpose()?;
            if lod > 0 && material != id {
                return Err("LOD material mismatch".into());
            }
            material = id;
            let a = &primitive["attributes"];
            let p = glb.data(&a["POSITION"])?;
            let n = glb.data(&a["NORMAL"])?;
            let uv = a.get("TEXCOORD_0").map(|v| glb.data(v)).transpose()?;
            let color = a.get("COLOR_0").map(|v| glb.data(v)).transpose()?;
            let idx = glb.data(&primitive["indices"])?;
            if n.count != p.count
                || uv.as_ref().is_some_and(|v| v.count != p.count)
                || color.as_ref().is_some_and(|v| v.count != p.count)
                || idx.width != 1
                || idx.count % 3 != 0
                || vertices.len() + p.count > MAX_VERTICES
                || indices.len() + idx.count > MAX_INDICES
                || (lod > 0 && idx.count > counts[lod - 1] as usize)
            {
                return Err("invalid LOD size".into());
            }
            if uv.is_none()
                && material.is_some_and(|i| {
                    !glb.doc["materials"][i]["pbrMetallicRoughness"]["baseColorTexture"].is_null()
                })
            {
                return Err("missing UVs".into());
            }
            let first = vertices.len() as u32;
            for i in 0..p.count {
                let point = Vec3::from(p.floats::<3>(i)?);
                if point.abs().max_element() > 16384. {
                    return Err("oversized GLB".into());
                }
                lo = lo.min(point);
                hi = hi.max(point);
                let normal = Vec3::from(n.floats::<3>(i)?)
                    .try_normalize()
                    .ok_or("bad normal")?;
                let mut rgba = match &color {
                    Some(c) if c.width == 3 => Vec3::from(c.floats::<3>(i)?).extend(1.).to_array(),
                    Some(c) => c.floats::<4>(i)?,
                    None => [1.; 4],
                };
                if !rgba.iter().all(|v| (0.0..=1.0).contains(v)) {
                    return Err("invalid vertex color".into());
                }
                rgba[3] = 1.;
                vertices.push(Vertex {
                    position: point.to_array(),
                    normal: normal.to_array(),
                    uv: uv
                        .as_ref()
                        .map(|v| v.floats::<2>(i))
                        .transpose()?
                        .unwrap_or([0.; 2]),
                    color: rgba,
                });
            }
            counts[lod] = idx.count as u32;
            for i in 0..idx.count {
                let index = idx.index(i)?;
                if index as usize >= p.count {
                    return Err("invalid triangle index".into());
                }
                indices.push(first + index);
            }
        }
        let (texture, tint) = glb.material(material)?;
        Ok(Model {
            vertices,
            indices,
            counts,
            texture,
            tint,
            lo,
            hi,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EnvironmentAlpha, EnvironmentSource};
    use glam::Mat4;
    use serde_json::json;

    fn triangle(edit: impl FnOnce(&mut Value)) -> Vec<u8> {
        let mut doc = json!({
            "asset":{"version":"2.0"}, "buffers":[{"byteLength":76}],
            "bufferViews":[{"buffer":0,"byteLength":72,"byteStride":24},{"buffer":0,"byteOffset":72,"byteLength":3}],
            "accessors":[{"bufferView":0,"componentType":5126,"type":"VEC3","count":3},
                         {"bufferView":0,"byteOffset":12,"componentType":5126,"type":"VEC3","count":3},
                         {"bufferView":1,"componentType":5121,"type":"SCALAR","count":3}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0,"NORMAL":1},"indices":2}]}],
            "nodes":[{"name":"LOD0","mesh":0},{"name":"LOD1","mesh":0},{"name":"LOD2","mesh":0}]
        });
        edit(&mut doc);
        let mut text = serde_json::to_vec(&doc).unwrap();
        text.resize(text.len().next_multiple_of(4), b' ');
        let mut glb = Vec::new();
        for word in [
            0x46546c67,
            2,
            28 + text.len() as u32 + 76,
            text.len() as u32,
            0x4e4f534a,
        ] {
            glb.extend(word.to_le_bytes());
        }
        glb.extend(text);
        glb.extend(76u32.to_le_bytes());
        glb.extend(0x004e4942u32.to_le_bytes());
        for p in [Vec3::ZERO, Vec3::X, Vec3::Y] {
            for f in p.to_array().into_iter().chain(Vec3::Z.to_array()) {
                glb.extend(f.to_le_bytes());
            }
        }
        glb.extend([0, 1, 2, 0]);
        glb
    }

    #[test]
    fn interleaved_glb_preserves_ownership_and_mirrored_winding() {
        let model = Model::decode(&triangle(|_| {})).unwrap();
        let mut mesh = Mesh {
            name: "121:3:prop:body:m63".into(),
            environment: Some(EnvironmentSource {
                catalog_id: "test".into(),
                disk: 161,
                scene: 121,
                placement: 3,
                solid: 5,
                draw: 0,
                texture_key: 6,
                atlas: "source".into(),
                fingerprint: [1; 32],
                alpha: EnvironmentAlpha::Opaque,
                local_to_world: Mat4::from_scale(Vec3::new(-2., 1., 1.)),
                model_lods: None,
                model_bounds: None,
            }),
            texture: model.texture.clone(),
            tint: [1.; 4],
            transparent: false,
            vertices: vec![],
            indices: vec![],
        };
        model.apply(&mut mesh);
        assert_eq!(mesh.name, "121:3:prop:body:REBUILT:m63");
        assert_eq!(mesh.indices, [0, 2, 1, 3, 5, 4, 6, 8, 7]);
        assert_eq!(mesh.vertices[1].position, [-2., 0., 0.]);
        assert_eq!(mesh.environment.as_ref().unwrap().model_lods, Some([3; 3]));
        let pack = HashMap::from([("test".into(), HashMap::from([(0, Arc::new(model))]))]);
        assert!(find(&pack, &mesh).is_some());
        mesh.vertices[0].position[0] = 3.;
        assert!(find(&pack, &mesh).is_none());
    }

    #[test]
    fn rejects_unsafe_layouts_and_unbaked_nodes_without_panicking() {
        let mut bytes = triangle(|_| {});
        for n in 0..bytes.len() {
            assert!(Model::decode(&bytes[..n]).is_err());
        }
        let last = bytes.len() - 2;
        bytes[last] = 3;
        assert!(Model::decode(&bytes).is_err());
        for f in [
            (|d: &mut Value| d["accessors"][0]["count"] = json!(u64::MAX)) as fn(&mut Value),
            |d| d["bufferViews"][0]["byteOffset"] = json!(u64::MAX),
            |d| d["bufferViews"][0]["byteStride"] = json!(0),
            |d| d["buffers"][0]["uri"] = json!("external.bin"),
            |d| d["nodes"][1]["scale"] = json!([2, 1, 1]),
            |d| d["nodes"][0]["name"] = json!("LOD1"),
        ] {
            assert!(Model::decode(&triangle(f)).is_err());
        }
    }
}
