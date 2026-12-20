//! One periodic, linear RGBA8 texture shared by all paving. RG stores height
//! slopes, B stores pavement roughness (zero is a fissure), A stores mineral
//! reflectance. The shader samples these fields at different physical scales.

const SIZE: usize = 1024;

fn index(x: usize, y: usize) -> usize {
    (y % SIZE) * SIZE + x % SIZE
}

fn random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.
}

// Sampling a toroidal lattice at powers of two keeps each octave seamless.
fn noise(grid: &[f32], x: usize, y: usize, step: usize) -> f32 {
    let fade = |v: usize| {
        let t = (v % step) as f32 / step as f32;
        t * t * (3. - 2. * t)
    };
    let (u, v) = (fade(x), fade(y));
    let (x, y) = (x - x % step, y - y % step);
    let row = |y| grid[index(x, y)] * (1. - u) + grid[index(x + step, y)] * u;
    row(y) * (1. - v) + row(y + step) * v
}

// Irregularly spaced crushed stone, 3–18 mm across at the fine sample scale.
// Rock type changes reflectance independently of height. Wrapping the footprint
// as well as the centre keeps the derivative continuous at the texture seam.
fn aggregate() -> Vec<[f32; 2]> {
    let mut seed = 1729;
    let mut rand = || random(&mut seed);
    let mut field = vec![[0., 0.]; SIZE * SIZE];
    for _ in 0..SIZE * SIZE / 7 {
        let x = rand() * SIZE as f32;
        let y = rand() * SIZE as f32;
        let radius = 0.8 + 2.3 * rand();
        let aspect = 1. + 1.1 * rand();
        let (s, c) = (rand() * std::f32::consts::PI).sin_cos();
        let tone = 0.15 + 0.76 * rand();
        let span = radius.ceil() as i32;
        for iy in y as i32 - span..=y as i32 + span {
            for ix in x as i32 - span..=x as i32 + span {
                let dx = ix as f32 - x;
                let dy = iy as f32 - y;
                let u = dx * c + dy * s;
                let v = (dy * c - dx * s) * aspect;
                let h = (1. - (u * u + v * v) / (radius * radius)) * 1.65;
                let pixel = &mut field[index(ix as usize, iy as usize)];
                if h > pixel[0] {
                    *pixel = [h.min(1.), tone];
                }
            }
        }
    }
    field
}

fn fractures(data: &mut [u8]) {
    let mut seed = 731;
    let mut rand = || random(&mut seed);
    // Walk in sub-texel steps, tapering the main split and lateral branches.
    let mut paths = (0..8)
        .map(|_| {
            (
                rand() * SIZE as f32,
                rand() * SIZE as f32,
                rand() * std::f32::consts::TAU,
                180 + (rand() * 400.) as usize,
            )
        })
        .collect::<Vec<_>>();
    while let Some((mut x, mut y, mut angle, len)) = paths.pop() {
        for i in 0..len {
            if i % 11 == 0 {
                angle += (rand() - 0.5) * 0.83;
            }
            if len >= 180 && i % 106 == 28 {
                paths.push((x, y, angle + if rand() > 0.5 { 1. } else { -1. }, 95));
            }
            let (dy, dx) = (angle + (rand() - 0.5) * 2.2).sin_cos();
            x += dx * 0.72;
            y += dy * 0.72;
            let width = (if len >= 180 { 1.22 } else { 0.90 }) * ((len - i) as f32 / 45.).min(1.);
            for iy in y.floor() as i32..=y.ceil() as i32 {
                for ix in x.floor() as i32..=x.ceil() as i32 {
                    let dist = ((ix as f32 - x).powi(2) + (iy as f32 - y).powi(2)).sqrt();
                    let b = &mut data[4 * index(ix as usize, iy as usize) + 2];
                    *b = (*b).min((255. * (1. - width + dist)) as u8);
                }
            }
        }
    }
}

fn pixels() -> Vec<u8> {
    let mut seed = 23;
    let grid: Vec<_> = (0..SIZE * SIZE).map(|_| random(&mut seed)).collect();
    let mut rock = aggregate();
    let mut data = Vec::with_capacity(4 * (4 * grid.len() - 1) / 3);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let i = index(x, y);
            let n = |step| noise(&grid, x, y, step);
            // Exposed chips have flatter, brighter tops than the pitted binder.
            let [chip, tone] = rock[i];
            let grain = grid[i] - 0.5;
            let pitting = (n(2) - 0.5) * 0.18;
            rock[i][0] = 0.46 * chip + grain * (0.48 - 0.28 * chip) + pitting;
            let reflectance = 0.45 + (tone - 0.41) * chip + grain * 0.32 + pitting;
            // Fine edge erosion breaks up the outlines of smoother tar repairs.
            let age = 0.53 * n(128) + 0.28 * n(64) + 0.12 * n(16) + 0.07 * n(4);
            let repair = (0.34 - age).clamp(0., 0.035) * 6.;
            let roughness = 0.59 + 0.36 * age - repair;
            data.extend([0, 0, (255. * roughness) as u8, (255. * reflectance) as u8]);
        }
    }
    fractures(&mut data);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let i = 4 * index(x, y);
            let slope = |a: usize, b: usize| (127.5 + 127.5 * (rock[a][0] - rock[b][0])) as u8;
            data[i] = slope(index(x + SIZE - 1, y), index(x + 1, y));
            data[i + 1] = slope(index(x, y + SIZE - 1), index(x, y + 1));
        }
    }
    data
}

pub(super) fn detail(d: &wgpu::Device, q: &wgpu::Queue) -> wgpu::TextureView {
    super::detail_texture(
        d,
        q,
        "paving slopes, roughness and aggregate",
        SIZE,
        pixels(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_paving_has_sparse_cracks_and_neutral_distant_normals() {
        let map = super::super::detail_mips(pixels(), SIZE);
        assert_eq!(map.len(), 4 * (4 * SIZE * SIZE - 1) / 3);
        let cracks = map[..4 * SIZE * SIZE]
            .chunks_exact(4)
            .filter(|p| p[2] < 75)
            .count();
        assert!((100..SIZE * SIZE / 100).contains(&cracks));
        let last = &map[map.len() - 4..];
        assert!(last[..2].iter().all(|c| (124..=132).contains(c)));
        assert!((160..=220).contains(&last[2]));
        assert!((104..=145).contains(&last[3]));
    }

    #[test]
    fn stone_has_both_binder_gaps_and_minerals_of_different_tones() {
        let stones = aggregate();
        let exposed = stones.iter().filter(|p| p[0] > 0.5).count();
        assert!((stones.len() / 4..stones.len() * 3 / 4).contains(&exposed));
        assert!(stones.iter().any(|p| p[0] > 0.9 && p[1] < 0.25));
        assert!(stones.iter().any(|p| p[0] > 0.9 && p[1] > 0.8));
        assert!(stones.iter().any(|p| p[0] == 0.));
    }
}
