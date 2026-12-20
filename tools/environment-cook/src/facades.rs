//! Metric architectural materials for the second Rockport pass. Generate these
//! offline, once per installation. Coordinates wrap at every noise frequency.
//! Height is measured in mm. The normal and cavity maps are derived from it.
use super::{Result, RgbaImage};
use image::{imageops::FilterType, Rgba};

#[inline]
fn random(x: i32, y: i32) -> f32 {
    let mut s =
        (x as u32).wrapping_mul(0x1f123bb5) ^ (y as u32).wrapping_mul(0x54ab711b) ^ 0x99174653;
    s = (s ^ (s >> 16)).wrapping_mul(0x7feb352d);
    s = (s ^ (s >> 15)).wrapping_mul(0x846ca68b);
    ((s ^ (s >> 16)) >> 8) as f32 / 16777216.
}
#[inline]
fn ramp(x: f32) -> f32 {
    let s = x.clamp(0., 1.);
    s * s * (3. - 2. * s)
}
#[inline]
fn mix(a: f32, b: f32, x: f32) -> f32 {
    a + (b - a) * x
}
#[inline]
fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}

fn noise(u: f32, v: f32, w: i32, h: i32) -> f32 {
    let x = u * w as f32;
    let y = v * h as f32;
    let a = x.floor() as i32;
    let b = y.floor() as i32;
    let dx = ramp(x - a as f32);
    let dy = ramp(y - b as f32);
    let row = |row: i32| {
        let j = row.rem_euclid(h);
        mix(
            random(a.rem_euclid(w), j),
            random((a + 1).rem_euclid(w), j),
            dx,
        )
    };
    mix(row(b), row(b + 1), dy) - 0.5
}

struct Texel {
    rgb: [f32; 3],
    height: f32,
    rough: f32,
    metal: f32,
}
fn sample(kind: &str, u: f32, v: f32) -> Texel {
    let n = |w, h| noise(u, v, w, h);
    let fleck = n(1536, 1536);
    let grit = n(695, 695);
    let chip = n(242, 235);
    let smear = n(37, 41);
    let cloud = n(7, 6) + 0.5 * n(14, 12);
    let rain = n(97, 4) * 0.52 + n(51, 7) * 0.48;
    let pits = ramp((-0.31 - grit) * 8.);
    let sand = 0.29 * fleck + 0.46 * grit + 0.25 * chip;
    let discoloration = 1. + 0.14 * cloud + 0.12 * smear + 0.24 * sand - 0.21 * pits;
    let mut metal = 0.;
    let (rgb, h, r) = match kind {
        "brick" | "stone" | "roof" => {
            let slate = kind == "roof";
            let stone = kind == "stone";
            let (columns, rows, ratio) = if slate {
                (10, 12, 0.74)
            } else if stone {
                (6, 8, 0.56)
            } else {
                (10, 26, 0.357)
            };
            let y = v * rows as f32 + chip * 0.021 + smear * 0.019 + grit * 0.014;
            let row = (y.floor() as i32).rem_euclid(rows);
            let x = u * columns as f32 + 0.5 * (row % 2) as f32 + chip * 0.013 + rain * 0.018;
            let edge = x.round();
            let offset = x - edge
                + (random((edge as i32).rem_euclid(columns), row) - 0.5)
                    * if stone { 0.51 } else { 0.05 };
            let col = (edge as i32 - i32::from(offset < 0.)).rem_euclid(columns);
            let unit = random(col + 57, row);
            let firing = random(col, row + 125);
            let across = offset.abs();
            let down = (y - y.round()).abs() * ratio;
            let joint = across.min(down);
            let broken = ramp((0.67 * chip + grit * 0.34 + 0.4 * smear - 0.18) * 8.);
            let d = joint - 0.017 * broken - 0.006 * pits;
            let face = ramp(
                (d - if slate {
                    0.006
                } else if stone {
                    0.009
                } else {
                    0.016
                }) / 0.013,
            );
            let bevel = ramp((d - 0.006) / if stone { 0.047 } else { 0.034 });
            let washed = ramp((rain + cloud + smear * 0.6 - 0.37) * 3.);
            let stain = 1. - 0.22 * washed + 0.18 * rain;
            if slate {
                let pigment = blend([54., 60., 61.], [113., 118., 113.], unit);
                let lap = y - y.floor();
                let shade = 0.63 + 0.37 * ramp(lap * 9.);
                let growth = ramp((cloud + rain + chip * 0.36 - 0.39) * 4.);
                let rock = blend(pigment, [96., 107., 62.], 0.52 * growth);
                (
                    blend([26., 25., 24.], rock, face).map(|a| a * shade * stain),
                    3.2 * bevel + 7. * lap + 2. * unit + 0.45 * grit,
                    0.74 + grit * 0.2,
                )
            } else if stone {
                let limestone = blend([128., 120., 105.], [194., 181., 155.], unit);
                let vein = n(23, 87) + 0.58 * chip;
                let grain = 1. + 0.19 * vein + 0.11 * smear;
                (
                    blend([85., 79., 69.], limestone, face).map(|a| a * grain * stain),
                    (9. + unit * 4.) * bevel + 1.95 * vein + 0.7 * sand,
                    0.78 + 0.13 * chip,
                )
            } else {
                let clay = blend([106., 54., 38.], [179., 94., 60.], unit);
                let kiln = blend(clay, [88., 63., 53.], 0.61 * ramp((firing - 0.64) * 3.5));
                let lime = ramp((cloud + smear * 0.56 - rain * 0.38 - 0.31) * 4.);
                let rubbed = blend(kiln, [198., 172., 141.], lime * 0.33);
                let mortar = blend([130., 125., 111.], [178., 164., 137.], 0.5 + chip);
                (
                    blend(mortar, rubbed, face).map(|a| a * stain),
                    (5. + unit * 2.2) * bevel + 0.91 * chip + 0.67 * sand - 0.56 * broken,
                    0.88 - 0.1 * face + 0.11 * grit,
                )
            }
        }
        "plaster" => {
            let flaking = ramp((cloud * 0.85 + smear * 0.51 + chip * 0.32 - 0.42) * 7.);
            let chalk = blend([195., 181., 153.], [125., 113., 93.], flaking);
            let drip = ramp((rain + 0.57 * cloud - 0.34) * 4.);
            (
                chalk.map(|a| a * (1. - 0.17 * drip)),
                sand * 1.1 + 0.64 * smear - 1.85 * flaking,
                0.91,
            )
        }
        "wood" => {
            let y = v * 14. + 0.016 * n(11, 6);
            let row = (y.floor() as i32).rem_euclid(14);
            let lap = y - y.floor();
            let seam = ramp(lap * 9.);
            let grain = noise(u, v + 0.004 * n(7, 14), 19, 715);
            let scuff =
                ramp((grain * 0.49 + cloud * 0.42 + chip * 0.61 + smear * 0.31 - 0.29) * 7.);
            let nail =
                ramp((0.019 - (u * 6. - (u * 6.).round()).hypot((lap - 0.79) * 0.28)) * 106.);
            let paint = blend([198., 192., 170.], [113., 82., 55.], scuff);
            let shade =
                (0.53 + seam * 0.47) * (0.92 + 0.12 * random(row, 3) + 0.19 * grain - 0.48 * nail);
            (
                paint.map(|x| x * shade),
                lap * 6.8 + grain * 0.66 - 1.4 * nail - 0.56 * scuff,
                0.61 + 0.26 * scuff,
            )
        }
        "siding" => {
            let x = u * 16.;
            let rib = ramp(((x - x.round()).abs() - 0.13) * 5.);
            let y = v * 4.;
            let rivet = ramp((0.064 - (x - x.round()).hypot((y - y.round()) * 5.)) * 45.);
            let rust = ramp((rain + 0.6 * chip + 0.6 * cloud + 0.85 * rivet - 0.43) * 5.);
            metal = 0.68 - 0.55 * rust;
            let zinc = blend([136., 145., 145.], [128., 69., 31.], rust);
            (
                zinc.map(|x| x * (1. + 0.15 * rain + 0.24 * rivet - 0.17 * rib)),
                12. * rib + 3. * rivet + grit * 0.16,
                0.41 + 0.38 * rust,
            )
        }
        "awning" => {
            let x = (u * std::f32::consts::TAU * 256.).sin();
            let y = (v * std::f32::consts::TAU * 256.).cos();
            let thread = (x + y) * 0.5;
            let selvedge = ramp((0.009 - (u - u.round()).abs()) * 180.);
            (
                [180., 173., 158.].map(|x| x * (1. + 0.2 * thread - 0.26 * selvedge)),
                0.37 * thread + 0.6 * selvedge,
                0.91,
            )
        }
        "concrete" => {
            let x = u * 4.;
            let y = v * 2.;
            let seam = ramp((0.007 - (x - x.round()).abs().min((y - y.round()).abs())) * 240.);
            let hole = ramp(
                (0.017 - ((x - x.round()).abs() - 0.128).hypot((y - y.round()).abs() - 0.131))
                    * 175.,
            );
            let patch =
                0.9 + 0.17 * random(x.floor() as i32 % 4, y.floor() as i32 % 2) + 0.11 * rain;
            (
                [163., 158., 147.].map(|a| a * (patch - 0.4 * seam - 0.55 * hole)),
                0.8 * smear - 1.5 * seam - 5. * hole + 0.8 * chip,
                0.83,
            )
        }
        "bark" => {
            let x = u + 0.035 * n(8, 4) + 0.014 * n(18, 9) + 0.006 * chip;
            let fissure =
                noise(x, v, 24, 6) + 0.61 * noise(x, v, 64, 21) + 0.46 * noise(x, v, 102, 29);
            let furrow = ramp(2.9 * (fissure + 0.23));
            let lichen = ramp((chip + cloud * 0.83 + smear * 0.33 - 0.41) * 5.);
            let oak = blend([46., 35., 28.], [133., 110., 89.], furrow);
            (
                blend(oak, [144., 150., 111.], lichen * 0.63),
                7.1 * furrow + 2.4 * fissure + 1.15 * chip,
                0.85,
            )
        }
        _ => unreachable!(),
    };
    Texel {
        rgb: rgb.map(|c| c * discoloration),
        height: h + 0.49 * sand - 0.71 * pits,
        rough: r + 0.15 * sand,
        metal,
    }
}

pub fn generate(kind: &str, size: u32, metres: [f32; 2]) -> Result<[RgbaImage; 3]> {
    if kind == "storefront" {
        let rooms = image::load_from_memory(include_bytes!("../art/interiors.png"))?
            .resize_exact(size, size, FilterType::Lanczos3)
            .into_rgba8();
        let flat = |pixel| RgbaImage::from_pixel(size, size, Rgba(pixel));
        return Ok([rooms, flat([128, 128, 255, 255]), flat([255, 66, 0, 255])]);
    }
    let side = size as usize;
    let mut heights = vec![0f32; side * side];
    let mut base = RgbaImage::new(size, size);
    let mut orm = RgbaImage::new(size, size);
    let byte = |c: f32| (c.clamp(0., 1.) * 255. + 0.5) as u8;
    for (x, y, p) in base.enumerate_pixels_mut() {
        let texel = sample(
            kind,
            (x as f32 + 0.5) / size as f32,
            (y as f32 + 0.5) / size as f32,
        );
        heights[y as usize * side + x as usize] = texel.height;
        let [r, g, b] = texel.rgb.map(|q| q.round() as u8);
        *p = Rgba([r, g, b, 255]);
        orm.put_pixel(x, y, Rgba([255, byte(texel.rough), byte(texel.metal), 255]));
    }
    let normal = RgbaImage::from_fn(size, size, |x, y| {
        let (x, y) = (x as usize, y as usize);
        let at = |i: usize, j: usize| heights[(j % side) * side + i % side];
        let factor = size as f32 / 2000.;
        let sx = (at(x + side - 1, y) - at(x + 1, y)) * factor / metres[0];
        let sy = (at(x, y + 1) - at(x, y + side - 1)) * factor / metres[1];
        let k = 0.5 / (1. + sx * sx + sy * sy).sqrt();
        let cavity = |d: usize| {
            ((at(x + d, y) + at(x + side - d, y) + at(x, y + d) + at(x, y + side - d)) * 0.25
                - at(x, y))
            .max(0.)
        };
        let shadow = cavity(2) * 0.088 + cavity(8) * 0.061 + cavity(22) * 0.031;
        orm.get_pixel_mut(x as u32, y as u32).0[0] = byte(1. - shadow.min(0.59));
        Rgba([byte(0.5 + k * sx), byte(0.5 + k * sy), byte(0.5 + k), 255])
    });
    Ok([base, normal, orm])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_surfaces_tile_at_both_axes() {
        for kind in [
            "brick", "stone", "wood", "roof", "siding", "plaster", "concrete", "bark", "awning",
        ] {
            for (u, v) in [(0.0, 0.3), (0.2, 0.), (0., 0.)] {
                let p = sample(kind, u, v);
                let q = sample(
                    kind,
                    if u == 0. { 1. } else { u },
                    if v == 0. { 1. } else { v },
                );
                assert!((p.height - q.height).abs() < 0.02, "{kind} {u} {v}");
                assert!((p.rgb[0] - q.rgb[0]).abs() < 1.5, "{kind} {u} {v}");
            }
        }
    }
}
