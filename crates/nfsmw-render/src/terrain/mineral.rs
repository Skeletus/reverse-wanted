//! Rock relief shared by all terrains. RG is a signed surface gradient, B is
//! diffuse sky visibility and A is mineral tone. All channels are linear.
use crate::graphics::detail_texture;

const SIZE: usize = 512;

pub(crate) fn detail(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
    detail_texture(device, queue, "weathered bedrock", SIZE, pixels())
}

fn random(x: usize, y: usize) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x85eb_ca6b) ^ (y as u32).wrapping_mul(0xc2b2_ae35);
    h = (h ^ (h >> 16)).wrapping_mul(0x7feb_352d);
    h = (h ^ (h >> 15)).wrapping_mul(0x846c_a68b);
    (h >> 8) as f32 / 16777216. - 0.5
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn noise(x: usize, y: usize, dx: usize, dy: usize) -> f32 {
    let u = smooth((x % dx) as f32 / dx as f32);
    let v = smooth((y % dy) as f32 / dy as f32);
    let x0 = x - x % dx;
    let y0 = y - y % dy;
    let row = |j| random(x0 % SIZE, j % SIZE) * (1. - u) + random((x0 + dx) % SIZE, j % SIZE) * u;
    (1. - v) * row(y0) + v * row(y0 + dy)
}

// Distance between the two closest sites vanishes along the fracture.
// Wrap the *seed* of each site but keep its offset in the local tile.
fn joint(u: f32, v: f32, nx: i32, ny: i32) -> f32 {
    let x = u * nx as f32;
    let y = v * ny as f32;
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (mut first, mut second) = (f32::MAX, f32::MAX);
    for j in iy - 1..=iy + 1 {
        for i in ix - 1..=ix + 1 {
            let a = i.rem_euclid(nx) as usize;
            let b = j.rem_euclid(ny) as usize;
            let dx = x - i as f32 - 0.5 + random(a, b) * 0.81;
            let dy = y - j as f32 - 0.5 + random(a + 31, b) * 0.83;
            let d = dx * dx + dy * dy;
            second = second.min(first.max(d));
            first = first.min(d);
        }
    }
    second.sqrt() - first.sqrt()
}

fn relief(x: usize, y: usize) -> [f32; 2] {
    let cloud = noise(x, y, 64, 64);
    let band = noise(x, y, 32, 8);
    let chip = noise(x, y, 8, 4);
    let sand = noise(x, y, 2, 2);
    let grit = random(x % SIZE, y % SIZE);
    let u = (x as f32 + 23. * cloud + 6. * chip + 1.5 * sand) / SIZE as f32;
    let v = (y as f32 + 15. * noise(x + 59, y, 64, 32) + 5. * band + grit) / SIZE as f32;
    // Slanted, discontinuous joints cut through a finer grain. Interrupt
    // individual splits so the entire cellular pattern is never exposed.
    let edge = joint(u, v, 6, 10);
    let flake = joint(v, u, 26, 16);
    let opening = smooth(0.47 + 1.8 * noise(x, y, 32, 64) + 0.52 * chip);
    let cleft = opening * (1. - smooth(edge * 7.));
    let shoulder = (1. - smooth(edge * 2.7)) * (0.25 + 0.75 * opening);
    let chip_out = (1. - smooth(flake * 3.7)) * smooth(0.61 - cloud + band);
    let grain = 1.38 * band + 0.95 * chip + 0.48 * sand + 0.32 * grit;
    let height = 3. * cloud + grain - 3.1 * cleft - 2.5 * shoulder - 1.2 * chip_out;
    let tone = 0.56 + 0.42 * cloud + 0.21 * grain - 0.17 * chip_out - 0.26 * cleft;
    [height, tone]
}

fn pixels() -> Vec<u8> {
    let field: Vec<_> = (0..SIZE * SIZE)
        .map(|i| relief(i % SIZE, i / SIZE))
        .collect();
    let mut rgba = Vec::with_capacity(4 * (4 * field.len() - 1) / 3);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let [height, tone] = field[y * SIZE + x];
            let sample = |i: usize, j: usize| field[(j % SIZE) * SIZE + i % SIZE][0];
            // Estimate local horizons in four directions. Higher neighbors
            // block more of the sky, especially in deep, narrow splits.
            let mut horizon = [0f32; 4];
            let mut slope = [0.; 2];
            for d in [1, 4, 12] {
                let ring = [
                    sample(x + SIZE - d, y),
                    sample(x + d, y),
                    sample(x, y + SIZE - d),
                    sample(x, y + d),
                ];
                if d == 1 {
                    slope = [ring[0] - ring[1], ring[2] - ring[3]];
                }
                for (peak, neighbor) in horizon.iter_mut().zip(ring) {
                    *peak = peak.max((neighbor - height) / d as f32);
                }
            }
            let sky = 1. - 0.25 * horizon.map(|s| s / (1. + s * s).sqrt()).iter().sum::<f32>();
            let [r, g] = slope.map(|v| 0.5 + 0.22 * v);
            rgba.extend([r, g, sky, tone].map(|v| (v * 255. + 0.5) as u8));
        }
    }
    rgba
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractures_wrap_in_both_axes() {
        for i in 0..SIZE {
            for (a, b) in [
                (relief(0, i), relief(SIZE, i)),
                (relief(i, 0), relief(i, SIZE)),
            ] {
                assert!((a[0] - b[0]).abs() < 0.001);
                assert!((a[1] - b[1]).abs() < 0.001);
            }
        }
    }

    #[test]
    fn distant_slopes_are_neutral_and_deep_cavities_remain_local() {
        let map = pixels();
        assert_eq!(map.len(), SIZE * SIZE * 4);
        for channel in [0, 1] {
            let sum: u32 = map.chunks_exact(4).map(|v| v[channel] as u32).sum();
            assert!((124..=131).contains(&(sum / (SIZE * SIZE) as u32)));
        }
        let dark = map.chunks_exact(4).filter(|v| v[2] < 128).count();
        assert!((100..SIZE * SIZE / 8).contains(&dark));
    }
}
