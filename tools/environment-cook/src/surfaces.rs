//! Bake square material studies to periodic albedo, tangent-space normals
//! and an AO / roughness / height map. Here B stores height. The renderer
//! obtains metalness from the substrate under the weathering layer.
use crate::{Result, RgbaImage};
use image::{
    imageops::{self, FilterType},
    Rgba,
};

fn byte(x: f32) -> u8 {
    (255. * x.clamp(0., 1.) + 0.5) as u8
}

fn rand(x: u32, y: u32) -> f32 {
    let mut v = x.wrapping_mul(0xb5297a4d) ^ y.wrapping_mul(0x68e31da4);
    v = (v ^ (v >> 16)).wrapping_mul(0x7feb352d);
    v = (v ^ (v >> 15)).wrapping_mul(0x846ca68b);
    (v ^ (v >> 16)) as f32 / u32::MAX as f32 - 0.5
}
fn ramp(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn noise(u: f32, v: f32, w: u32, h: u32) -> f32 {
    let (a, b) = (u * w as f32, v * h as f32);
    let (x, y) = (a.floor() as i32, b.floor() as i32);
    let lookup = |i: i32, j: i32| {
        rand(
            (x + i).rem_euclid(w as i32) as u32,
            (y + j).rem_euclid(h as i32) as u32,
        )
    };
    let (s, t) = (ramp(a - x as f32), ramp(b - y as f32));
    mix(
        mix(lookup(0, 0), lookup(1, 0), s),
        mix(lookup(0, 1), lookup(1, 1), s),
        t,
    )
}

// Cross-fade the source on a torus before resizing. Four-way feathering
// avoids a hard corner where two independent edge blends would intersect.
fn tile(sheet: &RgbaImage, cell: u32, size: u32) -> RgbaImage {
    let half = sheet.width() / 2;
    let margin = 6;
    let overlap = half / 8;
    let period = half - 2 * margin - overlap;
    let x0 = half * (cell % 2) + margin;
    let y0 = half * (cell / 2) + margin;
    let weight = |p: u32| ramp((p as f32 / overlap as f32).min(1.));
    // Leave guard pixels so Lanczos also sees a continuous surface.
    let side = period + 2 * (period / 6);
    let source = RgbaImage::from_fn(side, side, |i, j| {
        let x = (i + period - period / 6) % period;
        let y = (j + period - period / 6) % period;
        let fetch = |a: u32, b: u32| sheet.get_pixel(x0 + x + a, y0 + y + b);
        let (s, t) = (weight(x), weight(y));
        let (xx, yy) = (
            if x < overlap { period } else { 0 },
            if y < overlap { period } else { 0 },
        );
        let texel = |k: usize| {
            let tap = |a, b| fetch(a, b)[k] as f32;
            mix(
                mix(tap(xx, yy), tap(0, yy), s),
                mix(tap(xx, 0), tap(0, 0), s),
                t,
            )
            .round() as u8
        };
        Rgba([texel(0), texel(1), texel(2), 255])
    });
    let pad = (size as f32 * (period / 6) as f32 / period as f32).round() as u32;
    let full = imageops::resize(
        &source,
        size + 2 * pad,
        size + 2 * pad,
        FilterType::Lanczos3,
    );
    imageops::crop_imm(&full, pad, pad, size, size).to_image()
}

pub(super) fn generate(kind: &str, size: u32, metres: [f32; 2]) -> Result<[RgbaImage; 3]> {
    let (cell, mid, relief, rough, channels) = match kind {
        "maple" => (0, 0.46, 12.0, 0.85, [0.91, 0.92, 0.91]),
        "cedar" => (1, 0.39, 11.0, 0.82, [0.88, 0.94, 0.99]),
        "poplar" => (2, 0.53, 9.5, 0.86, [0.87, 0.88, 0.84]),
        "birch" => (3, 0.77, 4.4, 0.75, [0.89, 0.9, 0.91]),
        "clay" => (4, 0.45, 3.8, 0.83, [0.91, 0.9, 0.95]),
        "aggregate" => (5, 0.55, 4.8, 0.86, [0.92, 0.93, 0.96]),
        "enamel" => (6, 0.78, 2.4, 0.64, [0.91, 0.93, 0.96]),
        "zinc" => (7, 0.54, 1.6, 0.49, [0.98, 0.98, 0.97]),
        _ => return Err(format!("unknown material {kind}").into()),
    };
    let src = if cell < 4 {
        include_bytes!("../art/bark-study.png").as_slice()
    } else {
        include_bytes!("../art/wall-study.png").as_slice()
    };
    let sheet = image::load_from_memory(src)?.into_rgba8();
    let mut color = tile(&sheet, cell % 4, size);
    let mut maps = RgbaImage::new(size, size);
    let side = size as usize;
    let mut heights = vec![0.; side * side];
    for (x, y, p) in color.enumerate_pixels_mut() {
        let u = (x as f32 + 0.5) / size as f32;
        let v = (y as f32 + 0.5) / size as f32;
        let tone = (0.28 * p[0] as f32 + 0.6 * p[1] as f32 + 0.12 * p[2] as f32) / 255.;
        let warp = noise(u, v, 34, 18);
        let fine = match cell {
            0..=2 => noise(u + 0.012 * warp, v, 737, 141),
            3 | 6 => noise(u, v + 0.006 * warp, 156, 653),
            _ => noise(u, v, 817, 817),
        };
        let pore = noise(u, v, 1384, 1384);
        let grain = fine * 0.65 + pore * 0.35;
        let trough = (mid - tone).max(0.);
        let pigment = if cell == 7 {
            ((p[0] as f32 - p[2] as f32) / 46.).clamp(0., 1.)
        } else {
            0.
        };
        let h = (0.57 + (tone - mid) * 1.34 + fine * 0.116 + 0.054 * pore + 0.053 * warp
            - 0.22 * pigment)
            .clamp(0., 1.);
        heights[y as usize * side + x as usize] = h;
        let r = rough + 0.26 * trough + 0.12 * grain + 0.32 * pigment;
        maps.put_pixel(x, y, Rgba([255, byte(r), byte(h), 255]));
        for k in 0..3 {
            p[k] = byte((p[k] as f32 / 255. * channels[k] + 0.093 * grain) * (1. + 0.043 * warp));
        }
    }
    let normal = RgbaImage::from_fn(size, size, |i, j| {
        let (x, y) = (i as usize, j as usize);
        let height = |a: usize, b: usize| heights[(b % side) * side + a % side];
        let at = height(x, y);
        let gradient = |d: usize| {
            let left = height(x + side - d, y);
            let right = height(x + d, y);
            let up = height(x, y + side - d);
            let down = height(x, y + d);
            [
                (left - right) / d as f32,
                (down - up) / d as f32,
                ((left + right + up + down) * 0.25 - at).max(0.),
            ]
        };
        let a = gradient(1);
        let b = gradient((side / 512).max(2));
        let c = gradient((side / 128).max(4));
        let slope = |k: usize| {
            (a[k] * 0.38 + b[k] * 0.43 + c[k] * 0.19) * relief * size as f32 / (2000. * metres[k])
        };
        let (sx, sy) = (slope(0), slope(1));
        let inv = 0.5 / (1. + sx * sx + sy * sy).sqrt();
        maps.get_pixel_mut(i, j)[0] =
            byte(1. - (0.55 * a[2] + 0.74 * b[2] + 0.43 * c[2]).min(0.52));
        Rgba([
            byte(0.5 + sx * inv),
            byte(0.5 + sy * inv),
            byte(0.5 + inv),
            255,
        ])
    });
    Ok([color, normal, maps])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edges_wrap_and_have_valid_roughness_and_normals() {
        for kind in [
            "maple",
            "cedar",
            "poplar",
            "birch",
            "clay",
            "aggregate",
            "enamel",
            "zinc",
        ] {
            let [albedo, normal, packed] = generate(kind, 512, [1.25; 2]).unwrap();
            for vertical in [false, true] {
                let get = |i, j| {
                    if vertical {
                        albedo.get_pixel(j, i)
                    } else {
                        albedo.get_pixel(i, j)
                    }
                };
                let delta = |i: u32| -> usize {
                    (0..512)
                        .map(|j| get(i, j)[1].abs_diff(get((i + 1) % 512, j)[1]) as usize)
                        .sum()
                };
                let interior = (0..511).step_by(8).map(delta).sum::<usize>() / 64;
                assert!(delta(511) < interior * 2, "{kind} has a seam");
            }
            assert!(normal.pixels().all(|p| p[2] >= 128));
            assert!(packed.pixels().all(|p| p[0] > 100 && p[1] > 85));
            assert!(packed.pixels().any(|p| p[0] < 235));
        }
    }
}
