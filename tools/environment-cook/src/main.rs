//! Offline build of the shared surface library. Byte layout per channel is
//! layer-major, then mip-major. Both GPU representations end at 4x4.
use image::{imageops::FilterType, RgbaImage};
use intel_tex_2::{bc5, bc7, RgSurface, RgbaSurface};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
mod facades;
mod surfaces;
use std::{
    error::Error,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CHANNELS: [&str; 3] = ["base", "normal", "orm"];

fn checksum(path: &Path) -> Result<String> {
    let mut input = fs::File::open(path)?;
    let mut sha = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
    }
    Ok(format!("{:x}", sha.finalize()))
}

fn source(stem: &str, channel: &str, size: u32, default: Option<u8>) -> Result<RgbaImage> {
    let path = PathBuf::from(format!("{stem}_{channel}.jpg"));
    if !path.exists() {
        if let Some(v) = default {
            return Ok(RgbaImage::from_pixel(size, size, image::Rgba([v; 4])));
        }
    }
    let img = image::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(img
        .resize_exact(size, size, FilterType::Triangle)
        .into_rgba8())
}

fn maps(stem: &str, size: u32) -> Result<[RgbaImage; 3]> {
    let color = source(stem, "Color", size, None)?;
    let normals = source(stem, "NormalGL", size, None)?;
    let mut orm = source(stem, "AmbientOcclusion", size, Some(255))?;
    for (p, r) in orm
        .pixels_mut()
        .zip(source(stem, "Roughness", size, None)?.pixels())
    {
        p[1] = r[0];
    }
    for (p, m) in orm
        .pixels_mut()
        .zip(source(stem, "Metalness", size, Some(0))?.pixels())
    {
        p[2] = m[0];
        p[3] = 255;
    }
    Ok([color, normals, orm])
}

fn downsample(src: &RgbaImage, channel: usize) -> RgbaImage {
    let size = src.width() / 2;
    let lut: [f32; 256] = std::array::from_fn(|i| {
        let v = i as f32 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    RgbaImage::from_fn(size, size, |x, y| {
        let mut sum = [0.; 3];
        for j in 0..2 {
            for i in 0..2 {
                let p = src.get_pixel(2 * x + i, 2 * y + j);
                for k in 0..3 {
                    sum[k] += if channel == 0 {
                        lut[p[k] as usize]
                    } else {
                        p[k] as f32 / 255.
                    };
                }
            }
        }
        let mut v = sum.map(|v| v * 0.25);
        if channel == 0 {
            v = v.map(|l| {
                if l <= 0.0031308 {
                    l * 12.92
                } else {
                    1.055 * l.powf(1. / 2.4) - 0.055
                }
            });
        } else if channel == 1 {
            let n = v.map(|a| a * 2. - 1.);
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-5);
            v = n.map(|a| a * 0.5 / len + 0.5);
        }
        let [r, g, b] = v.map(|a| (a * 255. + 0.5) as u8);
        image::Rgba([r, g, b, 255])
    })
}

fn compress(img: &RgbaImage, channel: usize) -> Vec<u8> {
    let width = img.width();
    let height = img.height();
    if channel == 1 {
        let data: Vec<u8> = img.pixels().flat_map(|p| [p[0], p[1]]).collect();
        bc5::compress_blocks(&RgSurface {
            data: &data,
            width,
            height,
            stride: width * 2,
        })
    } else {
        bc7::compress_blocks(
            &bc7::opaque_fast_settings(),
            &RgbaSurface {
                data: img.as_raw(),
                width,
                height,
                stride: width * 4,
            },
        )
    }
}

fn main() -> Result<()> {
    let k = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "2".into())
        .parse::<u32>()?;
    if !matches!(k, 1 | 2 | 4) {
        return Err("choose 1, 2 or 4 (K)".into());
    }
    let size = k * 1024;
    let (folder, specification) = match std::env::args().nth(2).as_deref() {
        Some("--surfaces") => ("surfaces", include_str!("../../environment-surfaces.json")),
        Some("--facades") => ("facades", include_str!("../../environment-facades.json")),
        None => ("", include_str!("../../environment-library.json")),
        Some(_) => return Err("unknown environment pack".into()),
    };
    let dir = Path::new(".rockport/environment").join(folder);
    fs::create_dir_all(&dir)?;
    let mut library: Vec<Value> = serde_json::from_str(specification)?;
    let mut output = Vec::new();
    for channel in CHANNELS {
        for encoding in ["bc", "rgba"] {
            let name = format!("{channel}.{encoding}");
            output.push((
                name.clone(),
                fs::File::create(dir.join(format!("{name}.part")))?,
            ));
        }
    }
    for layer in &mut library {
        let id = layer["id"].as_str().ok_or("missing asset ID")?.to_owned();
        let stem = format!("target/environment-sources/{id}_{k}K-JPG");
        println!("Building {id} at {size}px");
        let images = if folder == "surfaces" {
            let metres = serde_json::from_value(layer["metres"].clone())?;
            surfaces::generate(layer["kind"].as_str().ok_or("missing kind")?, size, metres)?
        } else if folder == "facades" {
            let metres = serde_json::from_value(layer["metres"].clone())?;
            facades::generate(layer["kind"].as_str().ok_or("missing kind")?, size, metres)?
        } else {
            layer["license"] = json!("CC0-1.0");
            layer["url"] = json!(format!("https://ambientcg.com/a/{id}"));
            layer["archive_sha256"] = json!(checksum(Path::new(&format!("{stem}.zip")))?);
            maps(&stem, size)?
        };
        for (index, mut img) in images.into_iter().enumerate() {
            if !folder.is_empty() && index == 0 {
                let proof = Path::new(if folder == "surfaces" {
                    "target/surface-materials"
                } else {
                    "target/facade-materials"
                });
                fs::create_dir_all(proof)?;
                image::imageops::resize(&img, 512, 512, FilterType::Lanczos3)
                    .save(proof.join(format!("{id}.png")))?;
            }
            while img.width() >= 4 {
                output[index * 2].1.write_all(&compress(&img, index))?;
                if img.width() <= 512 {
                    output[index * 2 + 1].1.write_all(img.as_raw())?;
                }
                img = downsample(&img, index);
            }
        }
    }
    let mut files = json!({});
    for (name, file) in output {
        file.sync_all()?;
        drop(file);
        let part = dir.join(format!("{name}.part"));
        let digest = checksum(&part)?;
        files[&name] = json!(digest);
        fs::rename(part, dir.join(name))?;
    }
    let manifest =
        json!({"version":1,"size":size,"layers":library,"files":files,"validated":false});
    fs::write(
        dir.join("manifest.json.part"),
        serde_json::to_vec_pretty(&manifest)?,
    )?;
    fs::rename(dir.join("manifest.json.part"), dir.join("manifest.json"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn material_filters_keep_physical_channel_meaning() {
        let img = RgbaImage::from_fn(4, 4, |x, _| {
            image::Rgba([(x % 2 * 255) as u8, 128, 255, 255])
        });
        assert_eq!(downsample(&img, 0).get_pixel(0, 0)[0], 188);
        assert_eq!(downsample(&img, 1).get_pixel(0, 0)[2], 255);
        assert_eq!(downsample(&img, 2).get_pixel(0, 0)[0], 128);
        for i in 0..3 {
            assert_eq!(compress(&img, i).len(), 16);
        }
    }
}
