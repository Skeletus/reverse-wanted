//! Upload-only reconstructions. The decoded texture and its fingerprint stay intact.
use super::Texture;
use std::sync::LazyLock;

const CUT: u8 = 108; // ceil(0.42 * 255), shared with the foliage depth test.

// Sparse 128px fall crowns have roughly one texel per leaf. Use those texels as
// seeds, keeping their original placement, palette, gaps and branch structure.
// Each seed gets a tapered blade, a midrib and two differently lit sides.
fn blades(t: &Texture) -> Texture {
    let width = t.width * 4;
    let height = t.height * 4;
    let mut rgba = vec![0u8; (width * height * 4) as usize];
    for (i, p) in t.rgba.chunks_exact(4).enumerate() {
        if p[3] < 26 {
            continue;
        }
        let seed = (i as u32).wrapping_mul(0x9e37_79b9);
        let hash = (seed ^ (seed >> 16)).wrapping_mul(0x85eb_ca6b);
        let (s, c) = (hash as f32 * (std::f32::consts::PI / u32::MAX as f32)).sin_cos();
        let cx = (i as u32 % t.width * 4 + 2) as i32;
        let cy = (i as u32 / t.width * 4 + 2) as i32;
        let radius = 2.2 + p[3] as f32 * 0.008;
        let (s, c) = (s / radius, c / radius);
        let tone = 0.84 + (hash & 255) as f32 * 0.0012;
        for y in (cy - 5).max(0)..(cy + 5).min(height as i32) {
            for x in (cx - 5).max(0)..(cx + 5).min(width as i32) {
                let dx = (x - cx) as f32 + (hash >> 8 & 255) as f32 / 100. - 0.775;
                let dy = (y - cy) as f32 + (hash >> 16 & 255) as f32 / 100. - 0.775;
                let u = dx * c + dy * s;
                let v = (dy * c - dx * s) * 1.5;
                let r2 = u * u + v * v * (1. + u * u);
                if r2 >= 1.36 {
                    continue;
                }
                let alpha = ((1.36 - r2) * 330.).min(p[3] as f32 * 3.) as u8;
                let j = (y as usize * width as usize + x as usize) * 4;
                if alpha > rgba[j + 3] {
                    let shade = tone + 0.18 * v + (0.16 - v.abs() * 0.7).max(0.);
                    for k in 0..3 {
                        rgba[j + k] = (p[k] as f32 * shade) as u8;
                    }
                    rgba[j + 3] = alpha;
                }
            }
        }
    }
    Texture {
        width,
        height,
        rgba: rgba.into(),
    }
}

// Fine sprays and needles need their original silhouettes. Reconstruct the
// quarter-texel samples with a tighter opacity transition and a mild density
// lift. Keep the center's color except on a transparent sample beside a leaf.
fn sprays(t: &Texture) -> Texture {
    let width = t.width * 2;
    let height = t.height * 2;
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    let pixel = |x: u32, y: u32| {
        let i = ((y * t.width + x) * 4) as usize;
        &t.rgba[i..i + 4]
    };
    let neighbor = |i: u32, n: u32| {
        if i % 2 == 0 {
            (i / 2 + n - 1) % n
        } else {
            (i / 2 + 1) % n
        }
    };
    for y in 0..height {
        let y1 = neighbor(y, t.height);
        for x in 0..width {
            let x1 = neighbor(x, t.width);
            let p = pixel(x / 2, y / 2);
            let h = pixel(x1, y / 2);
            let v = pixel(x / 2, y1);
            let d = pixel(x1, y1);
            let a = 9 * p[3] as u32 + 3 * (h[3] as u32 + v[3] as u32) + d[3] as u32;
            let color = if p[3] > 32 {
                p
            } else if d[3] > h[3].max(v[3]) {
                d
            } else if h[3] > v[3] {
                h
            } else {
                v
            };
            rgba.extend_from_slice(&color[..3]);
            // Map the bilinear 9:3:3:1 sum from roughly 10..73% to 0..1.
            rgba.push((a.saturating_sub(420) / 10).min(255) as u8);
        }
    }
    Texture {
        width,
        height,
        rgba: rgba.into(),
    }
}

// Cheap lookup tables keep sRGB filtering off the powf hot path.
static LINEAR: LazyLock<[u32; 256]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let v = i as f32 / 255.;
        let l = if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        };
        (l * 4095.).round() as u32
    })
});
static SRGB: LazyLock<[u8; 4096]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let l = i as f32 / 4095.;
        let v = if l <= 0.0031308 {
            l * 12.92
        } else {
            1.055 * l.powf(1. / 2.4) - 0.055
        };
        (v * 255.).round() as u8
    })
});

fn shrink(t: &Texture, cutout: bool) -> Texture {
    // Nearly every facade and paving atlas is power-of-two. Their fourth
    // channel is data, independent of color, so all four taps weigh equally.
    if !cutout && t.width % 2 == 0 && t.height % 2 == 0 && t.width > 0 && t.height > 0 {
        let stride = t.width as usize * 4;
        let mut rgba = Vec::with_capacity(t.rgba.len() / 4);
        let linear = &*LINEAR;
        let srgb = &*SRGB;
        for rows in t.rgba.chunks_exact(stride * 2) {
            let (a, b) = rows.split_at(stride);
            for (top, bottom) in a.chunks_exact(8).zip(b.chunks_exact(8)) {
                let channel = |i: usize| {
                    let sum = linear[top[i] as usize]
                        + linear[top[i + 4] as usize]
                        + linear[bottom[i] as usize]
                        + linear[bottom[i + 4] as usize];
                    srgb[((sum + 2) / 4) as usize]
                };
                let alpha = top[3] as u32 + top[7] as u32 + bottom[3] as u32 + bottom[7] as u32;
                rgba.extend_from_slice(&[
                    channel(0),
                    channel(1),
                    channel(2),
                    ((alpha + 2) / 4) as u8,
                ]);
            }
        }
        return Texture {
            width: t.width / 2,
            height: t.height / 2,
            rgba: rgba.into(),
        };
    }
    shrink_weighted(t, cutout)
}

fn shrink_weighted(t: &Texture, cutout: bool) -> Texture {
    let width = (t.width / 2).max(1);
    let height = (t.height / 2).max(1);
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    let linear = &*LINEAR;
    let srgb = &*SRGB;
    // Include the trailing texel on odd-size levels.
    let footprint = |i: u32, n: u32| {
        i * 2..if i + 1 == (n / 2).max(1) {
            n
        } else {
            i * 2 + 2
        }
    };
    for y in 0..height {
        for x in 0..width {
            let mut rgb = [0; 3];
            let (mut weight, mut alpha, mut count) = (0, 0, 0);
            for sy in footprint(y, t.height) {
                for sx in footprint(x, t.width) {
                    let i = ((sy * t.width + sx) * 4) as usize;
                    let a = t.rgba[i + 3] as u32;
                    let w = if cutout { a } else { 1 };
                    for k in 0..3 {
                        rgb[k] += w * linear[t.rgba[i + k] as usize];
                    }
                    weight += w;
                    alpha += a;
                    count += 1;
                }
            }
            for c in rgb {
                rgba.push(srgb[((c + weight / 2) / weight.max(1)) as usize]);
            }
            rgba.push(((alpha + count / 2) / count) as u8);
        }
    }
    Texture {
        width,
        height,
        rgba: rgba.into(),
    }
}

// Bilinear taps at a cutout edge must pick up the plant's color rather than
// transparent black. Only paint a one-texel gutter. Alpha stays untouched.
fn extend_color(t: &mut Texture) {
    let stride = t.width as usize * 4;
    let rgba = std::sync::Arc::make_mut(&mut t.rgba);
    for i in (0..rgba.len()).step_by(4) {
        if rgba[i + 3] != 0 {
            continue;
        }
        let x = i % stride;
        let donor = if x >= 4 && rgba[i - 1] != 0 {
            i - 4
        } else if x + 4 < stride && rgba[i + 7] != 0 {
            i + 4
        } else if i >= stride && rgba[i - stride + 3] != 0 {
            i - stride
        } else if i + stride < rgba.len() && rgba[i + stride + 3] != 0 {
            i + stride
        } else {
            continue;
        };
        rgba.copy_within(donor..donor + 3, i);
    }
}

fn coverage(t: &Texture) -> f32 {
    let n = t.rgba.chunks_exact(4).filter(|p| p[3] >= CUT).count();
    n as f32 / (t.width * t.height) as f32
}

// Find the alpha quantile closest to the base cutout area. Leave the tiny tail
// alone: a single texel cannot represent fractional coverage with a binary test.
fn preserve_area(t: &mut Texture, target: f32) {
    if t.width * t.height < 16 {
        return;
    }
    let mut bins = [0u32; 256];
    for p in t.rgba.chunks_exact(4) {
        bins[p[3] as usize] += 1;
    }
    let goal = (target * (t.width * t.height) as f32).round() as u32;
    let mut covered = 0u32;
    let mut cut = CUT as usize;
    let mut error = u32::MAX;
    for i in (32..256).rev() {
        covered += bins[i];
        let diff = covered.abs_diff(goal);
        if (diff, i.abs_diff(CUT as usize)) < (error, cut.abs_diff(CUT as usize)) {
            cut = i;
            error = diff;
        }
    }
    if cut != CUT as usize {
        for p in std::sync::Arc::make_mut(&mut t.rgba).chunks_exact_mut(4) {
            p[3] = (p[3] as usize * CUT as usize / cut).min(255) as u8;
        }
    }
}

pub(super) fn mip_chain(t: &Texture, leaves: bool) -> Vec<Texture> {
    let base = if leaves && t.width == 128 && t.height == 128 && coverage(t) < 0.4 {
        blades(t)
    } else if leaves
        && matches!(
            (t.width, t.height),
            (256, 256) | (128, 256) | (256, 128) | (64, 256)
        )
    {
        // Include the tall cypress and juniper cutouts seen at arm's length.
        sprays(t)
    } else {
        t.clone()
    };
    let mut levels = vec![base];
    while let Some(last) = levels.last() {
        if last.width == 1 && last.height == 1 {
            break;
        }
        levels.push(shrink(last, leaves));
    }
    if leaves {
        let target = coverage(&levels[0]);
        extend_color(&mut levels[0]);
        for mip in &mut levels[1..] {
            preserve_area(mip, target);
            extend_color(mip);
        }
    }
    levels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solid_atlas_fast_path_matches_general_filter_including_window_masks() {
        let t = Texture {
            width: 64,
            height: 32,
            rgba: (0..64 * 32 * 4).map(|i| (i * 79 + i / 7) as u8).collect(),
        };
        for levels in mip_chain(&t, false).windows(2) {
            let expected = shrink_weighted(&levels[0], false);
            assert_eq!(levels[1].rgba, expected.rgba);
        }
    }

    #[test]
    fn srgb_and_alpha_weighted_filtering_differ_at_cutouts() {
        let t = Texture {
            width: 2,
            height: 1,
            rgba: [255, 175, 25, 255, 0, 0, 0, 0].into(),
        };
        let solid = mip_chain(&t, false);
        let plants = mip_chain(&t, true);
        assert_eq!(solid[1].rgba[0], 188);
        assert_eq!(&plants[1].rgba[..], &[255, 175, 25, 128]);
        assert_eq!(&plants[0].rgba[4..], &[255, 175, 25, 0]);
        assert_eq!(&t.rgba[4..], &[0; 4]);
    }

    #[test]
    fn narrow_cypress_cutouts_keep_their_aspect_and_coverage() {
        let mut rgba = vec![0; 128 * 256 * 4];
        for row in rgba.chunks_exact_mut(128 * 4) {
            for pixel in row[32 * 4..96 * 4].chunks_exact_mut(4) {
                pixel.copy_from_slice(&[40, 76, 42, 255]);
            }
        }
        let source = Texture {
            width: 128,
            height: 256,
            rgba: rgba.into(),
        };
        let levels = mip_chain(&source, true);
        assert_eq!((levels[0].width, levels[0].height), (256, 512));
        for mip in &levels[..7] {
            assert_eq!(mip.width * 2, mip.height);
            assert!((coverage(mip) - 0.5).abs() < 0.03);
        }
        assert_eq!(mip_chain(&source, false)[0].width, 128);
    }

    #[test]
    fn leaf_reconstruction_and_mips_keep_silhouette_coverage() {
        for size in [128, 256] {
            let mut rgba = vec![0; size * size * 4];
            for p in rgba.chunks_exact_mut(4).take(size * size / 4) {
                p.copy_from_slice(&[110, 80, 15, 255]);
            }
            let t = Texture {
                width: size as u32,
                height: size as u32,
                rgba: rgba.into(),
            };
            let levels = mip_chain(&t, true);
            assert_eq!(levels.len(), 10);
            assert_eq!(levels[0].width, 512);
            for mip in &levels[..8] {
                assert!((coverage(mip) - 0.25).abs() < 0.03);
            }
        }
    }
}
