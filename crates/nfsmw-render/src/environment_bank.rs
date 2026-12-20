//! Shared, immutable PBR textures. This is one allocation per channel for the
//! entire resident world. Never charge the same maps to individual sectors.
use super::{environment, environment_enabled};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, io::Read, path::Path};
use wgpu::util::DeviceExt;

#[derive(serde::Deserialize)]
struct Manifest {
    version: u32,
    size: u32,
    layers: Vec<environment::Layer>,
    files: BTreeMap<String, String>,
    validated: bool,
}
const ROOT: &str = ".rockport/environment";
const FACADES: &str = ".rockport/environment/facades";
const SURFACES: &str = ".rockport/environment/surfaces";

fn extension(folder: &str, size: u32, specification: &str) -> Result<Manifest, String> {
    let raw = fs::read(Path::new(folder).join("manifest.json")).map_err(|e| e.to_string())?;
    let extra: Manifest = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
    let spec: Vec<environment::Layer> = serde_json::from_str(specification).unwrap();
    if extra.version != 1 || !extra.validated || extra.size != size || extra.layers != spec {
        return Err(format!("incompatible or unverified {folder} pack"));
    }
    Ok(extra)
}

fn append_channel(
    bytes: &mut Vec<u8>,
    dir: &Path,
    meta: &Manifest,
    name: &str,
    stride: usize,
) -> Result<(), String> {
    let mut file = nfsmw_formats::pack::Reader::open(dir.join(name)).map_err(|e| e.to_string())?;
    let expected = stride * meta.layers.len();
    if file.logical_len() != expected as u64 {
        return Err(format!("invalid length for {name}"));
    }
    let start = bytes.len();
    bytes.resize(start + expected, 0);
    file.read_exact(&mut bytes[start..])
        .map_err(|e| e.to_string())?;
    let hash = format!("{:x}", Sha256::digest(&bytes[start..]));
    if meta.files.get(name) != Some(&hash) {
        return Err(format!("checksum mismatch for {name}"));
    }
    Ok(())
}

fn manifest() -> Result<Manifest, String> {
    let raw = fs::read(Path::new(ROOT).join("manifest.json")).map_err(|e| e.to_string())?;
    let m: Manifest = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
    if m.version != 1 || !matches!(m.size, 1024 | 2048 | 4096) || m.layers != environment::library()
    {
        return Err("incompatible environment library or layer order".into());
    }
    Ok(m)
}

pub(super) fn validated() -> bool {
    manifest().is_ok_and(|m| m.validated)
}

fn chain_size(width: u32) -> usize {
    (2..=width.ilog2()).map(|i| 1usize << (i * 2)).sum()
}

pub(super) struct Bank {
    pub views: [wgpu::TextureView; 3],
    pub ready: bool,
}
fn map(
    d: &wgpu::Device,
    q: &wgpu::Queue,
    data: &[u8],
    width: u32,
    layers: u32,
    format: wgpu::TextureFormat,
) -> wgpu::TextureView {
    let texture = d.create_texture_with_data(
        q,
        &wgpu::TextureDescriptor {
            label: Some("Rockport environment library"),
            size: wgpu::Extent3d {
                width,
                height: width,
                depth_or_array_layers: layers,
            },
            mip_level_count: width.ilog2() - 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        },
        wgpu::util::TextureDataOrder::LayerMajor,
        data,
    );
    texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    })
}

impl Bank {
    pub fn new(d: &wgpu::Device, q: &wgpu::Queue) -> Self {
        if environment_enabled() {
            // Read the optional extension separately so a failed or interrupted
            // upgrade still leaves the original 14-layer material pack usable.
            if Path::new(FACADES).join("manifest.json").exists() {
                if Path::new(SURFACES).join("manifest.json").exists() {
                    match Self::load(d, q, 2) {
                        Ok(bank) => return bank,
                        Err(e) => eprintln!(
                            "Detailed surfaces unavailable ({e}). Trying the facade pack."
                        ),
                    }
                }
                match Self::load(d, q, 1) {
                    Ok(bank) => return bank,
                    Err(e) => eprintln!(
                        "Custom facades unavailable ({e}). Using standard environment maps."
                    ),
                }
            }
            match Self::load(d, q, 0) {
                Ok(bank) => return bank,
                Err(e) => {
                    eprintln!("Environment materials unavailable ({e}). Using base materials.")
                }
            }
        }
        Self {
            views: std::array::from_fn(|_| {
                map(d, q, &[0; 64], 4, 1, wgpu::TextureFormat::Rgba8Unorm)
            }),
            ready: false,
        }
    }

    fn load(d: &wgpu::Device, q: &wgpu::Queue, extensions: usize) -> Result<Self, String> {
        let meta = manifest()?;
        let mut extra = Vec::new();
        for (folder, spec) in [
            (
                FACADES,
                include_str!("../../../tools/environment-facades.json"),
            ),
            (
                SURFACES,
                include_str!("../../../tools/environment-surfaces.json"),
            ),
        ]
        .into_iter()
        .take(extensions)
        {
            extra.push((Path::new(folder), extension(folder, meta.size, spec)?));
        }
        let bc = d
            .features()
            .contains(wgpu::Features::TEXTURE_COMPRESSION_BC);
        let high = std::env::var("ROCKPORT_CAPTURE_QUALITY").as_deref() == Ok("high")
            || std::env::var("ROCKPORT_ENVIRONMENT_SIZE").as_deref() == Ok("4096");
        let stored = if bc { meta.size } else { 512 };
        let width = stored.min(if high { 4096 } else { 2048 });
        let bpp = if bc { 1 } else { 4 };
        let layers = meta.layers.len() + extra.iter().map(|(_, v)| v.layers.len()).sum::<usize>();
        let budget = if high { 3u64 << 30 } else { 2u64 << 30 };
        let bytes = chain_size(width) * bpp * layers * 3;
        if bytes as u64 > budget
            || layers as u32 > d.limits().max_texture_array_layers
            || width > d.limits().max_texture_dimension_2d
        {
            return Err("material library exceeds device budget".into());
        }
        let mut views = Vec::with_capacity(3);
        for (index, channel) in ["base", "normal", "orm"].into_iter().enumerate() {
            let name = format!("{channel}.{}", if bc { "bc" } else { "rgba" });
            let stride = chain_size(stored) * bpp;
            let mut data = Vec::with_capacity(stride * layers);
            append_channel(&mut data, Path::new(ROOT), &meta, &name, stride)?;
            for (folder, addition) in &extra {
                append_channel(&mut data, folder, addition, &name, stride)?;
            }
            if width != stored {
                let used = chain_size(width) * bpp;
                for layer in 0..layers {
                    data.copy_within(
                        (layer + 1) * stride - used..(layer + 1) * stride,
                        layer * used,
                    )
                }
                data.truncate(used * layers);
            }
            use wgpu::TextureFormat::*;
            let format = if bc {
                [Bc7RgbaUnormSrgb, Bc5RgUnorm, Bc7RgbaUnorm]
            } else {
                [Rgba8UnormSrgb, Rgba8Unorm, Rgba8Unorm]
            }[index];
            views.push(map(d, q, &data, width, layers as u32, format));
        }
        eprintln!(
            "Rockport environment: {layers} surfaces, {width}px, {} MiB, BC={bc}",
            bytes >> 20
        );
        Ok(Self {
            views: views.try_into().unwrap(),
            ready: true,
        })
    }
}

#[test]
fn layer_sizes_exclude_partial_blocks() {
    assert_eq!(chain_size(4), 16);
    assert_eq!(chain_size(2048) * 14, 78_293_600);
    assert_eq!(chain_size(512) * 14 * 4, 19_573_120);
}
