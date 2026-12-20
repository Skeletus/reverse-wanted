//! Two upward-growing sprays in the right half of the shared cutout atlas.
//! Work in card space so that the leaves keep their proportions on the mesh.
use super::*;

const SIDE: usize = N / 2;
const ASPECT: f32 = 0.8;

struct Spray<'a> {
    pixels: &'a mut [u8],
    row: usize,
}

impl Spray<'_> {
    fn stroke(&mut self, a: Vec2, b: Vec2, pad: f32, mut shade: impl FnMut(Vec2, &mut [u8])) {
        let scale = Vec2::new(ASPECT, 1.);
        let lo = ((a.min(b) - pad) / scale).floor().max(Vec2::splat(8.));
        let hi = ((a.max(b) + pad) / scale)
            .ceil()
            .min(Vec2::splat((SIDE - 8) as f32));
        for y in lo.y as usize..hi.y as usize {
            for x in lo.x as usize..hi.x as usize {
                let i = 4 * ((self.row + y) * N + SIDE + x);
                let p = (Vec2::new(x as f32, y as f32) + 0.5) * scale;
                shade(p, &mut self.pixels[i..i + 4]);
            }
        }
    }

    fn stem(&mut self, a: Vec2, b: Vec2, radius: f32) {
        let axis = b - a;
        let inv = 1. / axis.length_squared();
        self.stroke(a, b, radius + 1., |p, texel| {
            let t = ((p - a).dot(axis) * inv).clamp(0., 1.);
            let d = p - a.lerp(b, t);
            let cover = byte(radius + 0.5 - d.length());
            if cover > 0 {
                let n = d * (0.32 / radius);
                texel.copy_from_slice(&[byte(0.5 + n.x), byte(0.5 + n.y), 28, cover.max(texel[3])]);
            }
        });
    }

    fn leaf(&mut self, base: Vec2, axis: Vec2, size: f32, seed: u32, light: f32) {
        let side = axis.perp();
        let width = size * (0.17 + 0.12 * unit(seed ^ 35));
        let bend = (unit(seed ^ 121) - 0.5) * 1.28;
        let teeth = 6. + (unit(seed ^ 87) * 5.).floor();
        let tone = light + 0.35 * unit(seed ^ 53);
        let curl = unit(seed ^ 49) * 0.32 - 0.16;
        self.stroke(base, base + axis * size, width * 1.8 + 3., |p, texel| {
            let d = p - base;
            let t = d.dot(axis) / size;
            if !(0.0..1.).contains(&t) {
                return;
            }
            // Each lateral vein curves out from the midrib to a tooth.
            let x = d.dot(side) / width - bend * (4. * t * (1. - t));
            let vein = (t - 0.17 * x.abs() + 0.05 * x * x) * teeth + 0.13 * x.signum();
            let phase = vein - vein.round();
            let profile = (4. * t * (1. - t)).powf(0.84) * (1.18 - t * 0.41);
            let margin = width * (profile * (0.97 + 0.14 * phase) - x.abs());
            // Draw back to front. Soften contact shade only on foliage
            // already under this blade, leaving empty gaps transparent.
            if margin < 0. {
                if margin > -3. && texel[3] > 0 {
                    texel[2] = (texel[2] as f32 * (0.7 - 0.1 * margin)) as u8;
                }
                return;
            }
            let rib = (1. - x.abs() * width * 0.86).max(0.);
            let vein = (1. - phase.abs() * 6.).max(0.);
            let slope = side * (0.27 * x + curl + 0.12 * rib * x.signum())
                + axis * (0.30 * (t - 0.5) + 0.07 * vein * phase.signum());
            let value = tone + 0.16 * t - 0.10 * x.abs() + 0.15 * rib + 0.069 * vein;
            texel.copy_from_slice(&[
                byte(0.5 + slope.x),
                byte(0.5 + slope.y),
                byte(value),
                byte(margin + 0.5).max(texel[3]),
            ]);
        });
    }

    fn shoot(&mut self, a: Vec2, b: Vec2, pairs: u32, seed: u32) -> Vec2 {
        let dir = (b - a).normalize();
        let bend = dir.perp() * ((unit(seed) - 0.5) * a.distance(b) * 0.29);
        let at = |t| a.lerp(b, t) + bend * (4. * t * (1. - t));
        for i in 0..6 {
            let t = i as f32 / 6.;
            self.stem(at(t), at(t + 1. / 6.), 1.54 - 0.81 * t);
        }
        // Opposite leaves stagger up the branch. The apical leaf points
        // along the local tangent, with smaller growth at the very tip.
        for i in 0..=pairs * 2 {
            let k = seed + i * 37;
            let t = 0.06 + 0.94 * i as f32 / (pairs * 2) as f32;
            let turn = if i == pairs * 2 {
                0.
            } else {
                let sign = if i % 2 == 0 { 1. } else { -1. };
                sign * (0.47 + 0.96 * unit(k) - 0.27 * t)
            };
            let axis = Vec2::from_angle(turn).rotate((at(t + 0.02) - at(t)).normalize());
            let size = (27. + 22. * unit(k ^ 401)) * (1. - 0.23 * t);
            let tip_light = 0.049 + 0.24 * t + 0.092 * unit(seed ^ 14);
            self.leaf(at(t), axis, size, k, tip_light);
        }
        at(0.35 + 0.30 * unit(seed ^ 16))
    }
}

pub(super) fn sprays(data: &mut [u8]) {
    let scale = Vec2::new(ASPECT, 1.) * SIDE as f32;
    for tile in 0..2 {
        let mut spray = Spray {
            pixels: data,
            row: tile * SIDE,
        };
        let seed = 191 + 5623 * tile as u32;
        let trunk = |t: f32| {
            let offset = (t * 6.8 + tile as f32 * 3.4).sin() * 0.048;
            scale
                * Vec2::new(
                    0.5 + offset + (tile as f32 - 0.5) * t * 0.09,
                    0.022 + 0.87 * t,
                )
        };
        for i in 0..24 {
            let t = i as f32 / 24.;
            spray.stem(trunk(t), trunk(t + 1. / 24.), 2.8 - 1.95 * t);
        }
        for i in 0..17 {
            let key = seed + i * 997;
            let sign = if i % 2 == 0 { 1. } else { -1. };
            let t = (i as f32 + unit(key) * 0.7) / 17.;
            let a = trunk(0.045 + t * 0.82);
            let reach = (0.32 + 0.064 * unit(key ^ 99)) * (1. - 0.54 * t.powi(3));
            let rise = 0.085 + 0.10 * unit(key ^ 36);
            let b = Vec2::new((0.5 + sign * reach) * scale.x, a.y + scale.y * rise);
            let fork = spray.shoot(a, b, 7, key);
            let mut end = fork + scale * Vec2::new(sign * 0.095, 0.142 - 0.30 * unit(key ^ 82));
            end.y = end.y.clamp(0.12 * scale.y, 0.88 * scale.y);
            spray.shoot(fork, end, 4, key + 513);
        }
        for i in 0..3 {
            let t = 0.17 + 0.22 * i as f32;
            let side = (unit(seed + 321 * i) - 0.5) * 0.24;
            spray.shoot(
                trunk(t),
                trunk(t + 0.17) + Vec2::X * scale.x * side,
                5,
                seed + 824 * i,
            );
        }
        spray.shoot(trunk(0.67), trunk(1.), 7, seed + 2882);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprays_are_repeatable_and_leave_the_individual_leaf_alone() {
        let mut atlas = vec![0; 4 * N * N];
        for row in atlas.chunks_exact_mut(4 * N) {
            row[..4 * SIDE].fill(31);
        }
        let mut copy = atlas.clone();
        sprays(&mut atlas);
        sprays(&mut copy);
        assert!(atlas == copy);
        assert!(atlas
            .chunks_exact(4 * N)
            .all(|row| row[..4 * SIDE].iter().all(|&b| b == 31)));
        assert!(atlas[..4 * SIDE * N] != atlas[4 * SIDE * N..]);
    }

    #[test]
    fn each_spray_has_open_edges_and_a_dense_core() {
        let mut atlas = vec![0; 4 * N * N];
        sprays(&mut atlas);
        for tile in atlas.chunks_exact(4 * SIDE * N) {
            let mut covered = 0;
            let mut core = 0;
            let middle = SIDE / 4..3 * SIDE / 4;
            for (y, row) in tile.chunks_exact(4 * N).enumerate() {
                for (x, texel) in row[4 * SIDE..].chunks_exact(4).enumerate() {
                    if texel[3] >= 82 {
                        assert!((8..SIDE - 8).contains(&x) && (8..SIDE - 8).contains(&y));
                        covered += 1;
                        core += usize::from(middle.contains(&x) && middle.contains(&y));
                    }
                }
            }
            assert!((0.39..0.46).contains(&(covered as f32 / (SIDE * SIDE) as f32)));
            assert!(core > SIDE * SIDE / 8);
        }
    }
}
