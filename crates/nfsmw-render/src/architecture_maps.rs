//! Two shared linear detail maps. Each channel is a tileable height field
//! around 0.5. The original diffuse textures supply the color and identity.
use super::graphics::detail_texture;

const SIZE: usize = 1024;

// R: 8 × 16 running bond. G: 5 × 8 courses of stone. B: cast concrete
// and render. A: 10 × 12 overlapping shingles with V pointing uphill.
pub(super) fn mineral(d: &wgpu::Device, q: &wgpu::Queue) -> wgpu::TextureView {
    detail_texture(
        d,
        q,
        "brick, stone, plaster, slate",
        SIZE,
        pixels(mineral_texel),
    )
}

// R: timber (grain along V). G: metal (brushed along U). B: canvas (folds
// along V). A: weathering, sampled at a broader scale across all materials.
pub(super) fn finish(d: &wgpu::Device, q: &wgpu::Queue) -> wgpu::TextureView {
    detail_texture(
        d,
        q,
        "timber, metal, canvas, weathering",
        SIZE,
        pixels(finish_texel),
    )
}

fn pixels(field: impl Fn(usize, usize) -> [f32; 4]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(4 * (4 * SIZE * SIZE - 1) / 3);
    for y in 0..SIZE {
        for x in 0..SIZE {
            rgba.extend(field(x, y).map(|v| (255. * v + 0.5) as u8));
        }
    }
    rgba
}

fn random(x: usize, y: usize) -> f32 {
    let mut s = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
    s = (s ^ (s >> 16)).wrapping_mul(0x7feb_352d);
    s = (s ^ (s >> 15)).wrapping_mul(0x846c_a68b);
    ((s ^ (s >> 16)) >> 8) as f32 / 16777216. - 0.5
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Powers of two in texels. Wrap both ends of each lattice interval so
// elongated features are continuous across the map and its mip levels.
#[inline]
fn noise(x: usize, y: usize, dx: usize, dy: usize) -> f32 {
    let u = smooth((x % dx) as f32 / dx as f32);
    let v = smooth((y % dy) as f32 / dy as f32);
    let x0 = x - x % dx;
    let y0 = y - y % dy;
    let row = |j| random(x0, j) * (1. - u) + random((x0 + dx) % SIZE, j) * u;
    row(y0) * (1. - v) + row((y0 + dy) % SIZE) * v
}

// Return distances to the nearest upright and horizontal joint, the height
// up the course and the individual unit's relief. Jitter the shared joint
// instead of each block, so adjacent edges always agree.
#[inline]
fn courses(u: f32, v: f32, cols: usize, rows: usize, jitter: f32) -> [f32; 4] {
    let y = v * rows as f32;
    let row = (y.floor() as i32).rem_euclid(rows as i32) as usize;
    let x = u * cols as f32 + 0.5 * (row % 2) as f32;
    let edge = (x.round() as i32).rem_euclid(cols as i32) as usize;
    let offset = x - x.round() + jitter * random(edge, row);
    let col = if offset < 0. {
        (edge + cols - 1) % cols
    } else {
        edge
    };
    [
        offset.abs(),
        (y - y.round()).abs(),
        y - y.floor(),
        random(col + 37, row),
    ]
}

fn mineral_texel(x: usize, y: usize) -> [f32; 4] {
    let grit = random(x, y);
    let sand = noise(x, y, 2, 2);
    let chip = noise(x, y, 8, 8);
    let strata = noise(x, y, 32, 8);
    let cloud = noise(x, y, 64, 64);
    let u = (x as f32 + 0.5) / SIZE as f32;
    let v = (y as f32 + 0.5) / SIZE as f32;
    let du = (2.2 * chip + sand) / SIZE as f32;
    let dv = (2.4 * strata + grit) / SIZE as f32;

    let [bx, by, _, clay] = courses(u + du, v + dv, 8, 16, 0.04);
    let face = smooth((bx.min(by * 0.5) - 0.008) * 47.);
    let brick = 0.16 + face * (0.41 + 0.16 * clay) + 0.09 * grit + 0.11 * chip + 0.07 * sand;

    let [sx, sy, _, slab] = courses(u + 3. * du, v + 3. * dv, 5, 8, 0.38);
    let bevel = smooth((sx.min(sy * 0.71) - 0.003) * 18.);
    let stone = 0.18
        + bevel * (0.38 + 0.21 * slab + 0.16 * strata + 0.13 * cloud)
        + 0.10 * sand
        + 0.08 * grit;

    // Fine sand and aggregate, with occasional recessed air pockets.
    let pit = smooth((sand + 0.32 * chip - 0.30) * 6.);
    let plaster = 0.51 + 0.18 * grit + 0.10 * chip + 0.08 * cloud - 0.29 * pit;

    let [tx, ty, rise, tile] = courses(u + du, v + dv, 10, 12, 0.06);
    let lip = smooth((tx.min(ty) - 0.004) * 35.);
    let slate = 0.12 + lip * (0.56 - 0.27 * rise + 0.12 * tile) + 0.09 * strata + 0.07 * grit;
    [brick, stone, plaster, slate]
}

fn finish_texel(x: usize, y: usize) -> [f32; 4] {
    let grit = random(x, y);
    let cloud = noise(x, y, 128, 128);
    let warp = noise(x, y, 64, 128);
    let stain = noise(x, y, 16, 32);
    let fibre = noise(x, y, 2, 64);
    let u = (x as f32 + 0.5) / SIZE as f32;
    // Uneven latewood lines bend around a loose knot in the grain.
    let kx = (u - 0.38) * 14.;
    let ky = (y as f32 / SIZE as f32 - 0.61) * 19.;
    let knot = (1. - kx * kx - ky * ky).max(0.).powi(2);
    let rings = u * 53. + 2.3 * warp + 0.39 * stain + 2.7 * knot;
    let groove = smooth(1. - 6. * (rings - rings.round()).abs());
    let wood = 0.55 - 0.24 * groove + 0.19 * fibre + 0.11 * warp + 0.07 * grit - 0.18 * knot;

    let brush = noise(x, y, 64, 1);
    let scuff = smooth((noise(x, y, 16, 2) + 0.22 * stain - 0.35) * 9.);
    let metal = 0.51 + 0.24 * brush + 0.06 * grit + 0.06 * cloud - 0.23 * scuff;

    // Alternate the over/under thread at every crossing. The weave averages
    // out in the mips before the broader fabric folds disappear.
    let thread = |i: usize| [0.924, 0.383, -0.383, -0.924, -0.924, -0.383, 0.383, 0.924][i % 8];
    let weave = thread(x) * thread(y);
    let fold = u * 11. + 0.32 * warp + 0.04 * stain;
    let drape = smooth(2. * (fold - fold.round()).abs());
    let canvas = 0.39 + 0.22 * drape + 0.16 * weave + 0.06 * grit;
    let weather = 0.5 + 0.56 * cloud + 0.26 * stain + 0.12 * fibre + 0.06 * grit;
    [wood, metal, canvas, weather]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stagger_and_joint_jitter_repeat_across_both_seams() {
        for (cols, rows, jitter) in [(8, 16, 0.04), (5, 8, 0.38), (10, 12, 0.06)] {
            for (u, v) in [(-0.002, 0.24), (0.66, -0.002), (0.82, 0.88)] {
                let a = courses(u, v, cols, rows, jitter);
                let b = courses(u + 1., v + 1., cols, rows, jitter);
                assert!(a.into_iter().zip(b).all(|(x, y)| (x - y).abs() < 0.00001));
            }
        }
    }

    #[test]
    fn packed_channels_have_detail_but_average_to_neutral() {
        for texel in [mineral_texel as fn(usize, usize) -> [f32; 4], finish_texel] {
            let mut mean = [0.; 4];
            let mut square = [0.; 4];
            let mut count = 0.;
            for y in (0..SIZE).step_by(17) {
                for x in (0..SIZE).step_by(19) {
                    for (i, value) in texel(x, y).into_iter().enumerate() {
                        mean[i] += value;
                        square[i] += value * value;
                    }
                    count += 1.;
                }
            }
            for i in 0..4 {
                let avg = mean[i] / count;
                assert!((0.40..0.62).contains(&avg));
                assert!(square[i] / count - avg * avg > 0.001);
            }
        }
    }
}
