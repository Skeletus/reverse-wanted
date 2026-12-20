//! Instanced crown meshes, grown in a local, Y-up frame. A template covers
//! just the crown, from the end of the existing trunk to the upper leader.
//! Keep woody growth independent of leaf count so both LODs share a scaffold.
use crate::Vertex;
use glam::Vec3;
use std::f32::consts::TAU;

const TURN: f32 = 2.399_963;

/// Independent streams per shoot keep a change in one twig local to that twig.
struct Rng(u32);
impl Rng {
    fn bits(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * (self.bits() >> 8) as f32 / 16_777_216.
    }
    fn fork(&mut self) -> Self {
        Self(self.bits().wrapping_mul(0x9e37_79b9))
    }
}

fn radial(angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    Vec3::new(c, 0., s)
}

fn lateral(axis: Vec3) -> Vec3 {
    let guide = if axis.y.abs() < 0.96 {
        Vec3::Y
    } else {
        Vec3::X
    };
    axis.cross(guide).normalize()
}

/// Compress the outermost twigs and leaves smoothly into the source bounds.
/// Clipping individual points onto a box would create flat edges and slivers.
fn envelope(x: f32) -> f32 {
    let over = x.abs() - 0.68;
    if over > 0. {
        x.signum() * (1. - 0.32 * (-over / 0.32).exp())
    } else {
        x
    }
}

struct Crown {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
    near: bool,
    species: usize,
    autumn: f32,
    yaw: f32,
}

impl Crown {
    fn vertex(&mut self, p: Vec3, n: Vec3, uv: [f32; 2], color: Vec3, leaf: bool) {
        let y = if p.y == -1. && !leaf {
            -1.
        } else {
            envelope(p.y)
        };
        let radius = p.x.hypot(p.z);
        let stretch = if radius > 0.68 {
            envelope(radius) / radius
        } else {
            1.
        };
        self.vertices.push(Vertex {
            position: [p.x * stretch, y, p.z * stretch],
            normal: n.to_array(),
            uv,
            color: color
                .min(Vec3::splat(0.90))
                .extend(if leaf { 1. } else { 0. })
                .to_array(),
        });
    }

    /// Circular cross sections follow the transported branch frame. Taper
    /// continues through elbows and the side facing the ground stays darker.
    fn wood(&mut self, spine: &[(Vec3, f32)], sides: u32) {
        let mut x = lateral((spine[1].0 - spine[0].0).normalize());
        let mut length = 0.;
        for (i, &(p, r)) in spine.iter().enumerate() {
            let prev = spine[i.saturating_sub(1)].0;
            let next = spine[(i + 1).min(spine.len() - 1)].0;
            let axis = if i == 0 && p.y == -1. {
                Vec3::Y
            } else {
                (next - prev).normalize()
            };
            x = (x - axis * axis.dot(x))
                .try_normalize()
                .unwrap_or_else(|| lateral(axis));
            let z = axis.cross(x);
            length += p.distance(prev);
            let start = self.vertices.len() as u32;
            for j in 0..=sides {
                let u = j as f32 / sides as f32;
                let (s, c) = (u * TAU).sin_cos();
                let n = x * c + z * s;
                let bark = Vec3::new(0.108, 0.073, 0.048)
                    * (0.68 + 0.18 * n.y + 0.12 * c + 0.25 * r.min(0.026) / 0.026);
                self.vertex(p + n * r, n, [u, length * 6.], bark, false);
                if i > 0 && j > 0 {
                    let k = start + j;
                    let a = k - sides - 2;
                    self.indices.extend([a, a + 1, k, a, k, k - 1]);
                }
            }
            if i == 0 && p.y == -1. {
                let root = self.vertices.len() as u32;
                self.vertex(p, -Vec3::Y, [0.5, 0.], Vec3::splat(0.041), false);
                for j in 0..sides {
                    self.indices.extend([root, start + j + 1, start + j]);
                }
            }
        }
    }

    fn leader(&self, t: f32) -> Vec3 {
        let bend = if self.species == 2 { 0.035 } else { 0.095 };
        Vec3::Y * (-1. + 1.93 * t)
            + radial(self.yaw + 3.1 * t) * bend * t
            + radial(self.yaw - 0.94) * bend * (5.8 * t).sin()
    }

    fn trunk(&mut self, steps: usize) {
        let path: Vec<_> = (0..=steps)
            .map(|i| {
                let t = i as f32 / steps as f32;
                // A recessed first ring avoids a sawn-off stump where
                // the new leader enters an inclined source limb.
                let collar = if i == 0 { 0.85 } else { 1. };
                (
                    self.leader(t),
                    collar * (0.002 + 0.024 * (1. - t).powf(1.22)),
                )
            })
            .collect();
        self.wood(&path, if self.near { 8 } else { 4 });
    }

    // Autumn colour is correlated along an entire shoot. Exposed tips
    // turn before shaded growth near the trunk.
    fn palette(&self, p: Vec3, local: f32) -> Vec3 {
        let exposure = (p.y * 0.24 + p.length() * 0.44).clamp(0., 1.);
        let warm = (self.autumn + local + 0.16 * exposure).clamp(0., 1.);
        let (low, mid, high) = match self.species {
            0 => (
                Vec3::new(0.135, 0.019, 0.012),
                Vec3::new(0.32, 0.082, 0.022),
                Vec3::new(0.49, 0.239, 0.051),
            ),
            1 => (
                Vec3::new(0.118, 0.125, 0.031),
                Vec3::new(0.373, 0.219, 0.028),
                Vec3::new(0.58, 0.39, 0.094),
            ),
            _ => (
                Vec3::new(0.025, 0.041, 0.023),
                Vec3::new(0.056, 0.087, 0.038),
                Vec3::new(0.148, 0.166, 0.062),
            ),
        };
        let rgb = if warm < 0.5 {
            low.lerp(mid, warm * 2.)
        } else {
            mid.lerp(high, warm * 2. - 1.)
        };
        rgb * (0.52 + exposure * 0.58)
    }

    /// One continuous leaf with opposed lobes, a folded lamina and a
    /// raised midrib. UV.x is the distance across, UV.y runs from petiole
    /// to tip. The far mesh uses the same cupping at lower resolution.
    fn leaf(&mut self, root: Vec3, axis: Vec3, len: f32, rgb: Vec3, r: &mut Rng) {
        let twist = r.range(-0.86, 0.86);
        let tangent = lateral(axis);
        let side = tangent * twist.cos() + axis.cross(tangent) * twist.sin();
        let face = side.cross(axis);
        let curl = r.range(-0.23, 0.065);
        let width = r.range(0.77, 1.08);
        let start = self.vertices.len() as u32;
        let (near, maple) = (self.near, self.species == 0);
        let mut point = |x: f32, t: f32, rib: bool| {
            let h = curl * t * t + 0.37 * x * x + if rib { 0.039 } else { 0. };
            let p = root + (axis * t + side * x * width + face * h) * len;
            let n =
                (face - axis * (2. * curl * t) - side * (x * 0.83) + Vec3::Y * 0.17).normalize();
            let light = if rib {
                1.21
            } else {
                0.78 + 0.26 * t + 0.19 * x
            };
            self.vertex(p, n, [0.5 + x, t], rgb * light, true);
        };
        // Perimeter follows the right side to the tip, then returns on
        // the left. Variation in petiole roll prevents planar fans.
        if near {
            let profile = if maple {
                [
                    (0.34, 0.16),
                    (0.21, 0.30),
                    (0.48, 0.55),
                    (0.17, 0.52),
                    (0.185, 0.71),
                ]
            } else {
                [
                    (0.22, 0.13),
                    (0.36, 0.30),
                    (0.34, 0.48),
                    (0.26, 0.63),
                    (0.15, 0.79),
                ]
            };
            point(0., 0., false);
            for (x, t) in profile {
                point(x, t, false);
            }
            point(0., 1., false);
            for (x, t) in profile.into_iter().rev() {
                point(-x, t, false);
            }
            point(0., 0.44, true);
            for i in 0..12 {
                self.indices
                    .extend([start + 12, start + i, start + (i + 1) % 12]);
            }
        } else {
            point(0., 0., false);
            point(0.46, 0.32, false);
            point(0.26, 0.73, false);
            point(0., 1., false);
            point(-0.26, 0.73, false);
            point(-0.46, 0.32, false);
            for [a, b, c] in [[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 5]] {
                self.indices.extend([start + a, start + b, start + c]);
            }
        }
    }

    fn shoot(&mut self, root: Vec3, end: Vec3, mut r: Rng) {
        let axis = (end - root).normalize();
        let x = lateral(axis);
        let y = axis.cross(x);
        let elbow = root.lerp(end, 0.5) + Vec3::Y * 0.014 + x * r.range(-0.017, 0.017);
        if self.near {
            self.wood(&[(root, 0.00165), (elbow, 0.00108), (end, 0.00039)], 3);
        } else {
            self.wood(&[(root, 0.0017), (end, 0.00052)], 3);
        }
        let hue = r.range(-0.34, 0.31);
        let color = self.palette(end, hue);
        let yaw = r.range(0., TAU);
        let count = if self.near { 16 } else { 6 };
        for i in 0..count {
            let t = (i as f32 + r.range(0.38, 0.95)) / count as f32;
            let (s, c) = (yaw + i as f32 * TURN + r.range(-0.22, 0.22)).sin_cos();
            let p = if self.near {
                if t < 0.5 {
                    root.lerp(elbow, 2. * t)
                } else {
                    elbow.lerp(end, 2. * t - 1.)
                }
            } else {
                root.lerp(end, t)
            };
            let dir = (x * c + y * s + axis * r.range(0.08, 1.1) + Vec3::Y * r.range(-0.59, 0.16))
                .normalize();
            let len = r.range(0.052, 0.088) * if self.near { 1. } else { 1.44 };
            let tone = color * r.range(0.71, 1.24) * (0.86 + 0.24 * t);
            self.leaf(p, dir, len, tone, &mut r);
        }
    }

    fn deciduous(&mut self, mut r: Rng) {
        self.trunk(20);
        for i in 0..20 {
            let t = i as f32 / 20.;
            let angle = self.yaw + i as f32 * TURN + r.range(-0.24, 0.24);
            let dir = radial(angle);
            let side = dir.cross(Vec3::Y);
            let root = self.leader(t * 0.85 + 0.05);
            let upper = (t - 0.75).max(0.) * 5.;
            let height = -0.49 + 1.29 * t + upper * 0.115 + r.range(-0.09, 0.075);
            let shape = (1. - (height * 1.1).powi(2)).max(0.08).sqrt();
            let reach = (0.16 + 0.62 * shape) * r.range(0.78, 1.04) * (1. - 0.68 * upper);
            let end = dir * reach + Vec3::Y * height;
            let swing = r.range(-0.125, 0.125);
            let mut path = [(root, 0.); 6];
            for (j, knot) in path.iter_mut().enumerate() {
                let u = j as f32 / 5.;
                let bow = 4. * u * (1. - u);
                let rise = if self.species == 1 { 0.053 } else { -0.078 };
                let p = root.lerp(end, u)
                    + bow
                        * (side * (swing + r.range(-0.024, 0.024))
                            + Vec3::Y * (rise + r.range(-0.041, 0.041)));
                *knot = (p, 0.0017 + 0.016 * (1. - u) * (1. - t * 0.54));
            }
            self.wood(&path, if self.near { 5 } else { 3 });
            for j in 0..6 {
                let sign = if j % 2 == 0 { -1. } else { 1. };
                let h = if j == 5 {
                    5.
                } else {
                    1.42 + j as f32 * 0.68 + r.range(-0.25, 0.24)
                };
                let base = path[h as usize]
                    .0
                    .lerp(path[(h as usize + 1).min(5)].0, h.fract());
                let forward = dir * r.range(0.13, 0.31) * if j < 2 { 0.21 } else { 1. }
                    + side * sign * r.range(0.12, 0.34);
                let rise = if self.species == 1 { 0.075 } else { -0.01 };
                let finish = base
                    + forward * (1. - t * 0.23)
                    + Vec3::Y
                        * (rise + r.range(-0.11, 0.19) + if j == 0 { 0.13 } else { 0. }
                            - 0.09 * upper);
                let knots = [
                    base,
                    base.lerp(finish, 0.32) - Vec3::Y * 0.038,
                    base.lerp(finish, 0.73) + side * r.range(-0.04, 0.04),
                    finish,
                ];
                self.wood(
                    &[
                        (base, 0.0047),
                        (knots[1], 0.0036),
                        (knots[2], 0.0024),
                        (finish, 0.0009),
                    ],
                    if self.near { 4 } else { 3 },
                );
                for k in 0..4 {
                    let node = knots[1 + k / 2]
                        .lerp(knots[2 + k / 2], if k % 2 == 0 { 0.2 } else { 0.95 });
                    let turn = angle + k as f32 * TURN + r.range(-0.35, 0.35);
                    let stem = radial(turn) * r.range(0.084, 0.163) + dir * 0.04;
                    let y = r.range(-0.097, 0.134) - height * 0.081;
                    self.shoot(node, node + stem + Vec3::Y * y, r.fork());
                }
            }
        }
    }

    fn needle(&mut self, p: Vec3, axis: Vec3, width: f32, rgb: Vec3) {
        let rim = lateral(axis.normalize());
        let face = rim.cross(axis).normalize();
        let base = self.vertices.len() as u32;
        let left = p - rim * width * 0.5;
        let right = p + rim * width * 0.5;
        let bend = Vec3::Y * axis.length() * 0.047;
        let tip = p + axis + bend;
        let n = (face + Vec3::Y * 0.21).normalize();
        self.vertex(
            left,
            (n - rim * 0.31).normalize(),
            [0., 0.],
            rgb * 0.68,
            true,
        );
        self.vertex(
            right,
            (n + rim * 0.31).normalize(),
            [1., 0.],
            rgb * 0.82,
            true,
        );
        if self.near {
            // A single narrowing blade with a fold at the inflection.
            self.vertex(
                p + axis * 0.53 - rim * width * 0.55,
                n,
                [0.12, 0.53],
                rgb,
                true,
            );
            self.vertex(tip, n, [0.5, 1.], rgb * 1.18, true);
            self.indices
                .extend([base, base + 1, base + 2, base + 2, base + 1, base + 3]);
        } else {
            self.vertex(tip, n, [0.5, 1.], rgb * 1.12, true);
            self.indices.extend([base, base + 1, base + 2]);
        }
    }

    fn frond(&mut self, a: Vec3, b: Vec3, color: Vec3, mut r: Rng) {
        self.wood(&[(a, 0.0016), (b, 0.00048)], 3);
        let forward = (b - a).normalize();
        let side = lateral(forward);
        let up = side.cross(forward);
        let scale = if self.near { 1. } else { 2.15 };
        for k in 0..16 {
            let t = (k as f32 + r.range(0.12, 0.94)) / 16.;
            let root = a.lerp(b, t);
            let sign = if k % 2 == 0 { 1. } else { -1. };
            let length = r.range(0.038, 0.062) * (1.1 - 0.35 * t) * scale;
            let width = r.range(0.008, 0.016) * scale;
            let dir = (forward * (t + 0.22) + side * sign + up * r.range(-0.59, 0.44)).normalize();
            // Flatten lateral sprays before fitting the tall cedar envelope.
            let dir = dir * Vec3::new(1., 0.36, 1.);
            let rgb = color * r.range(0.72, 1.24) * (0.87 + t * 0.26);
            self.needle(root, dir * length, width, rgb);
        }
    }

    fn evergreen(&mut self, mut r: Rng) {
        self.trunk(22);
        // Staggered tiers. Old lower limbs sag under their own weight, while
        // the younger shoots and the leader turn upward toward daylight.
        for tier in 0..22 {
            let h = (tier + 1) as f32 / 22.;
            let angle = self.yaw + tier as f32 * TURN + r.range(-0.38, 0.38);
            for i in 0..4 {
                let yaw = angle + TAU * 0.25 * i as f32 + r.range(-0.27, 0.27);
                let dir = radial(yaw);
                let side = dir.cross(Vec3::Y);
                let base = self.leader(h - 0.017 + 0.016 * (yaw * 3.6).sin());
                let span = (1. - h).powf(0.68) * 0.89 + 0.025;
                let vigor = 1. - 0.72 * ((h - 0.82) / 0.18).clamp(0., 1.);
                let width = span * r.range(0.74, 1.1);
                let out = dir * width + side * r.range(-0.13, 0.13) * width;
                let drop = Vec3::Y * (0.059 - width * r.range(0.12, 0.31));
                let tip = base + out + drop;
                let elbow = base.lerp(tip, 0.37) + Vec3::Y * 0.035 * span;
                let wrist = base.lerp(tip, 0.73) - Vec3::Y * 0.062 * span
                    + side * r.range(-0.041, 0.041) * span;
                let thick = 0.003 + span * 0.009;
                let path = [base, elbow, wrist, tip];
                self.wood(
                    &[
                        (base, thick),
                        (elbow, thick * 0.71),
                        (wrist, thick * 0.38),
                        (tip, 0.00084),
                    ],
                    if self.near { 5 } else { 3 },
                );
                for j in 0..8 {
                    let t = (j as f32 + r.range(0.22, 0.92)) / 8.;
                    let u = 0.15 + 2.83 * t;
                    let k = u as usize;
                    let a = path[k].lerp(path[k + 1], u.fract());
                    let sign = if j % 2 == 0 { -1. } else { 1. };
                    let length = (0.048 + 0.16 * span) * (1.13 - 0.36 * t) * vigor;
                    let fan =
                        (side * sign + dir * r.range(0.28, 0.91) + Vec3::Y * r.range(-0.54, 0.37))
                            .normalize();
                    let b = a + fan * length;
                    let color = self.palette(b, r.range(-0.39, 0.29));
                    let mut shoot = r.fork();
                    if self.near {
                        let joint = a.lerp(b, 0.58) - Vec3::Y * 0.018 * span;
                        self.wood(&[(a, 0.003), (joint, 0.0019), (b, 0.00064)], 3);
                        for m in 0..3 {
                            let start = if m == 0 {
                                a.lerp(joint, 0.41)
                            } else if m == 1 {
                                joint
                            } else {
                                b
                            };
                            let facing = if m == 0 {
                                1.
                            } else if m == 1 {
                                -1.
                            } else {
                                0.
                            };
                            let end = start
                                + (fan + dir * facing + Vec3::Y * shoot.range(-0.28, 0.25))
                                    .normalize()
                                    * shoot.range(0.051, 0.099)
                                    * vigor;
                            self.frond(start, end, color, shoot.fork());
                        }
                    } else {
                        self.frond(a, b, color, shoot);
                    }
                }
            }
        }
    }
}

pub(super) fn tree(species: usize, variant: usize, near: bool) -> (Vec<Vertex>, Vec<u32>) {
    let mut r = Rng(0x95ae_27df
        ^ (species as u32).wrapping_mul(0x6a09_e667)
        ^ (variant as u32).wrapping_mul(0x3141_5927));
    let mut tree = Crown {
        vertices: Vec::with_capacity(if near { 120_000 } else { 27_000 }),
        indices: Vec::with_capacity(if near { 310_000 } else { 54_000 }),
        near,
        species,
        autumn: if variant == 0 { 0.37 } else { 0.55 },
        yaw: r.range(0., TAU),
    };
    if species == 2 {
        tree.evergreen(r);
    } else {
        tree.deciduous(r);
    }
    (tree.vertices, tree.indices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_templates_are_bounded_solid_and_within_the_draw_budget() {
        for species in 0..3 {
            for variant in 0..2 {
                let mut areas = [0.; 2];
                let mut extents = [Vec3::ZERO; 2];
                for (lod, near) in [true, false].into_iter().enumerate() {
                    let (v, i) = tree(species, variant, near);
                    let budget = if near {
                        60_000..=110_000
                    } else {
                        9_000..=18_000
                    };
                    assert!(budget.contains(&(i.len() / 3)));
                    assert_eq!(i.len() % 3, 0);
                    assert!(v
                        .iter()
                        .any(|p| p.position == [0., -1., 0.] && p.color[3] == 0.));
                    let mut wood = 0;
                    for p in &v {
                        let point = Vec3::from(p.position);
                        assert!(point.is_finite() && point.abs().max_element() <= 1.);
                        assert!(Vec3::from(p.normal).is_normalized());
                        assert!(p.uv.iter().all(|x| x.is_finite()));
                        assert!(p.color.iter().all(|x| (0.0..=1.0).contains(x)));
                        extents[lod] = extents[lod].max(point);
                    }
                    for tri in i.chunks_exact(3) {
                        let t = [tri[0], tri[1], tri[2]].map(|j| v[j as usize]);
                        let [a, b, c] = t.map(|p| Vec3::from(p.position));
                        let cross = (b - a).cross(c - a);
                        assert!(cross.length_squared() > 1e-18);
                        let alpha = t[0].color[3];
                        assert!(t.iter().all(|p| p.color[3] == alpha));
                        if alpha == 0. {
                            wood += 1;
                        } else {
                            assert_eq!(alpha, 1.);
                            // Even the coarser model uses individual blades.
                            assert!(a.distance(b).max(a.distance(c)).max(b.distance(c)) < 0.18);
                            areas[lod] += 0.5 * cross.length();
                        }
                    }
                    assert!(wood > 1_000);
                }
                assert!((extents[0] - extents[1]).abs().max_element() < 0.085);
                assert!((0.78..1.27).contains(&(areas[1] / areas[0])));
            }
        }
    }

    #[test]
    fn maple_has_folded_lobes_and_local_colour_variation() {
        let (v, i) = tree(0, 0, true);
        let first = v.iter().position(|p| p.color[3] == 1.).unwrap();
        let p = |j: usize| Vec3::from(v[first + j].position);
        let plane = (p(1) - p(0)).cross(p(11) - p(0)).normalize();
        assert!(plane.dot(p(12) - p(0)).abs() > 0.0001);
        assert_eq!(v[first + 12].uv, [0.5, 0.44]);
        assert!(v[first + 3].uv[0] > v[first + 4].uv[0]);
        assert_eq!(v.iter().filter(|p| p.color[3] == 1.).count(), 7_680 * 13);
        let (same, indices) = tree(0, 0, true);
        assert_eq!(i, indices);
        assert!(v
            .iter()
            .zip(same)
            .all(|(a, b)| a.position == b.position && a.color == b.color));
        let (other, _) = tree(0, 1, true);
        assert_ne!(other[first].position, v[first].position);
        assert_ne!(other[first].color, v[first].color);
    }
}
