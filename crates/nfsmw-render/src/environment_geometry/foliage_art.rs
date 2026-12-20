//! Original cutout clusters. A branch is painted from the dark inner shoots
//! out to the sunlit tips. Each species shares one immutable atlas citywide.
use super::{Texture, Vec2, Vec3};
use std::sync::LazyLock;

const SIZE: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Species {
    Poplar,
    Maple,
    Evergreen,
}

impl Species {
    pub(super) fn texture(self) -> Texture {
        static POPLAR: LazyLock<Texture> = LazyLock::new(|| paint(Species::Poplar, 103));
        static MAPLE: LazyLock<Texture> = LazyLock::new(|| paint(Species::Maple, 133));
        static EVERGREEN: LazyLock<Texture> = LazyLock::new(|| paint(Species::Evergreen, 151));
        match self {
            Self::Poplar => POPLAR.clone(),
            Self::Maple => MAPLE.clone(),
            Self::Evergreen => EVERGREEN.clone(),
        }
    }
}

struct Noise(u32);
impl Noise {
    fn range(&mut self, low: f32, high: f32) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        low + (high - low) * (self.0 >> 8) as f32 / 16_777_216.
    }
}

struct Canvas(Vec<u8>);
impl Canvas {
    // Work in local blade coordinates to draw a tapered outline and folded
    // halves independent of the twig angle. None denotes a woody stem.
    fn stroke(&mut self, a: Vec2, b: Vec2, radius: f32, rgb: Vec3, blade: Option<Species>) {
        let axis = b - a;
        let scale = axis.length_recip();
        let dir = axis * scale;
        let margin = Vec2::splat(radius + 1.);
        let lo = (a.min(b) - margin).max(Vec2::splat(2.)).as_ivec2();
        let hi = (a.max(b) + margin)
            .min(Vec2::splat(SIZE as f32 - 2.))
            .as_ivec2();
        for y in lo.y..hi.y {
            for x in lo.x..hi.x {
                let delta = Vec2::new(x as f32, y as f32) - a;
                let t = delta.dot(dir) * scale;
                if !(0.0..=1.0).contains(&t) {
                    continue;
                }
                let v = dir.perp_dot(delta);
                let profile = match blade {
                    None => 1. - 0.83 * t,
                    Some(Species::Evergreen) => (1. - t * t).sqrt(),
                    Some(kind) => {
                        let mut width = (4. * t * (1. - t)).sqrt() * (1.17 - 0.56 * t);
                        if kind == Species::Maple {
                            // Two pairs of lateral lobes and a pointed apex.
                            width *= 0.64
                                + 0.52 * (1. - 7. * (t - 0.28).abs()).max(0.)
                                + 0.61 * (1. - 5. * (t - 0.59).abs()).max(0.);
                        }
                        width * (0.89 + 0.11 * (t * 8.).fract())
                    }
                };
                let alpha = (0.5 + radius * profile - v.abs()).clamp(0., 1.);
                if alpha <= 0. {
                    continue;
                }
                let midrib = (1. - v.abs() * 1.6).max(0.);
                let vein = ((t * 5. - v.abs() * 0.16).fract().abs() - 0.77).max(0.);
                let light = 0.82 + 0.18 * t + 0.10 * v.signum() + 0.22 * midrib + 0.42 * vein;
                let i = (y as usize * SIZE + x as usize) * 4;
                let pixel = &mut self.0[i..i + 4];
                let under = (1. - alpha) * pixel[3] as f32 / 255.;
                let opacity = alpha + under;
                for c in 0..3 {
                    pixel[c] = ((pixel[c] as f32 * under + rgb[c] * light * alpha) / opacity) as u8;
                }
                pixel[3] = (opacity * 255.) as u8;
            }
        }
    }
}

fn paint(kind: Species, seed: u32) -> Texture {
    let mut art = Canvas(vec![0; SIZE * SIZE * 4]);
    let mut rng = Noise(seed);
    let conifer = kind == Species::Evergreen;
    let wood = Vec3::new(91., 68., 44.);
    let base = Vec2::new(255., 488.);
    let leader = Vec2::new(280., 42.);
    art.stroke(base, leader, 6., wood, None);
    let (shade, sun) = match kind {
        Species::Poplar => (Vec3::new(94., 73., 34.), Vec3::new(179., 142., 71.)),
        Species::Maple => (Vec3::new(104., 39., 30.), Vec3::new(166., 99., 56.)),
        Species::Evergreen => (Vec3::new(43., 60., 44.), Vec3::new(126., 129., 76.)),
    };
    // Vary the angle of secondary shoots so the silhouette has both voids
    // and overlapping clumps. Younger needles flare out around the leader.
    let branches = if conifer { 31 } else { 24 };
    for i in 0..branches {
        let f = rng.range(0.03, 0.91);
        let from = base.lerp(leader, f);
        let side = if i % 2 == 0 { -1. } else { 1. };
        let span = if conifer {
            1.15 - f * 0.78
        } else {
            1. - (f - 0.42).abs() * 0.61
        };
        let tip = from
            + Vec2::new(
                side * span * rng.range(80., 212.),
                rng.range(-137., 20.).max(65. - from.y),
            );
        let light = rng.range(0.56, 1.01) + 0.24 * i as f32 / branches as f32;
        art.stroke(from, tip, 2.5, wood * light, None);
        let shoots = 10;
        for j in 0..shoots {
            let p = from.lerp(tip, 0.08 + 0.92 * j as f32 / shoots as f32);
            let tangent = (tip - from).normalize();
            let sign = if j % 2 == 0 { -1. } else { 1. };
            let q = p + tangent * rng.range(18., 46.) + tangent.perp() * sign * rng.range(22., 60.);
            // Round off the spray without cropping the outermost leaves.
            let center = Vec2::new(256., 251.);
            let q = center + (q - center).clamp_length_max(223.);
            if p.distance_squared(q) < 1. {
                continue;
            }
            let green = shade.lerp(sun, rng.range(0., 1.));
            art.stroke(p, q, 1.2, wood, None);
            let n = if conifer { 22 } else { 8 };
            for k in 0..n {
                let u = k as f32 / n as f32;
                let root = p.lerp(q, u);
                let turn = if k % 2 == 0 { -1. } else { 1. };
                let angle = rng.range(0.37, if conifer { 1.18 } else { 2.12 }) * turn;
                let dir = Vec2::from_angle(angle).rotate((q - p).normalize());
                let (length, radius) = if conifer {
                    (rng.range(11., 26.), rng.range(1.0, 2.3))
                } else {
                    (rng.range(7., 18.), rng.range(2.3, 5.1))
                };
                let tint = green.lerp(sun, rng.range(0., 0.31)) * light * rng.range(0.74, 1.31);
                art.stroke(root, root + dir * length, radius, tint, Some(kind));
            }
        }
    }
    Texture {
        width: SIZE as u32,
        height: SIZE as u32,
        rgba: art.0.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silhouettes_survive_cutout_mips_and_share_storage() {
        for kind in [Species::Poplar, Species::Maple, Species::Evergreen] {
            let texture = kind.texture();
            assert!(std::sync::Arc::ptr_eq(&texture.rgba, &kind.texture().rgba));
            let area = |t: &Texture| {
                let pixels = t.rgba.chunks_exact(4).filter(|p| p[3] >= 108).count();
                pixels as f32 / (t.width * t.height) as f32
            };
            let target = area(&texture);
            assert!((0.21..0.63).contains(&target), "{kind:?} {target}");
            for mip in crate::foliage::mip_chain(&texture, true).iter().take(5) {
                assert!((area(mip) - target).abs() < 0.05);
            }
        }
    }
}
