//! One branching skeleton for all three shrub LODs. Each side shoot carries
//! a folded spray, with separate twigs and blades at arm's length.
use super::*;

fn strip(mesh: &mut Vec<Point>, a: Point, b: Point, c: Point, d: Point) {
    mesh.extend([a, b, c, b, d, c]);
}

fn stem(mesh: &mut Vec<Point>, a: Vec3, b: Vec3, r: f32, tone: f32, crossed: bool) {
    let axis = (b - a).normalize();
    let side = axis
        .cross(if axis.y.abs() > 0.93 {
            Vec3::X
        } else {
            Vec3::Y
        })
        .normalize();
    for t in [side, axis.cross(side)]
        .into_iter()
        .take(if crossed { 2 } else { 1 })
    {
        let p = |x: f32, y: f32| {
            point(
                a.lerp(b, y) + t * x * r * (1. - 0.52 * y),
                t.cross(axis),
                x,
                y,
                1.,
                tone,
            )
        };
        strip(mesh, p(-1., 0.), p(1., 0.), p(-1., 1.), p(1., 1.));
    }
}

// Two sides of a spray turn away from its spine. Changing the roll of
// each shoot leaves skylight between adjacent fans even in silhouette.
fn spray(
    mesh: &mut Vec<Point>,
    a: Vec3,
    b: Vec3,
    dir: Vec3,
    half_width: f32,
    seed: u32,
    folded: bool,
) {
    let axis = (b - a).normalize();
    let cross = axis.cross(dir + Vec3::Y * 0.28).normalize();
    let roll = (unit(seed ^ 6) - 0.5) * 2.55;
    let side = cross * roll.cos() + axis.cross(cross) * roll.sin();
    let face = side.cross(axis);
    let curl = 0.17 + unit(seed ^ 71) * 0.41;
    let tone = unit(seed ^ 141);
    let p = |x: f32, y: f32| {
        let pos = a.lerp(b, y) + half_width * (side * x + face * (x.abs() * curl + x * y * 0.41));
        let n = (dir * 0.88 + Vec3::Y * (0.18 + y * 0.66) + side * (0.72 * x) + face * 0.43)
            .normalize();
        point(pos, n, x, y, 3., tone)
    };
    let breaks: &[f32] = if folded { &[-1., 0., 1.] } else { &[-1., 1.] };
    for pair in breaks.windows(2) {
        strip(
            mesh,
            p(pair[0], 0.),
            p(pair[1], 0.),
            p(pair[0], 1.),
            p(pair[1], 1.),
        );
    }
}

fn blades(mesh: &mut Vec<Point>, a: Vec3, b: Vec3, out: Vec3, seed: u32) {
    let shoot = (b - a).normalize();
    let side = shoot
        .cross(if shoot.y.abs() > 0.94 {
            Vec3::Z
        } else {
            Vec3::Y
        })
        .normalize();
    let count = 6 + (hash(seed) % 7);
    let phase = unit(seed ^ 77) * std::f32::consts::TAU;
    let vigor = 0.84 + 0.28 * unit(seed ^ 703);
    for j in 0..count {
        let k = hash(seed ^ (91 * j + 5));
        // Unequal internodes and a different divergence angle on each twig.
        let t = 0.16 + 0.84 * (j as f32 + unit(k) * 0.88) / count as f32;
        let start = a.lerp(b, t);
        let angle = phase + j as f32 * (2.17 + unit(seed ^ 72) * 0.73) + 0.72 * unit(k ^ 19);
        let lateral = side * angle.cos() + shoot.cross(side) * angle.sin();
        let axis = (lateral
            + shoot * (0.14 + 0.83 * t)
            + out * 0.28
            + Vec3::Y * (0.85 * unit(k ^ 12) + 0.58 * t - 0.71))
            .normalize();
        let roll = (unit(k ^ 2) - 0.5) * 2.1;
        let tangent = axis
            .cross(if axis.y.abs() > 0.965 { out } else { Vec3::Y })
            .normalize();
        let width = tangent * roll.cos() + tangent.cross(axis) * roll.sin();
        let up = width.cross(axis);
        let length = (0.028 + unit(k ^ 4) * 0.041) * vigor * (1.04 - 0.17 * t);
        let blade = length * (0.21 + unit(k ^ 3) * 0.15);
        let tone = 0.09 + 0.36 * t + 0.55 * unit(k ^ 29);
        let curl = unit(k ^ 55) * 0.3 - 0.2;
        let p = |x: f32, y: f32| {
            let pos = start
                + length * (axis * y + up * (curl * y + 0.09 * x.abs()))
                + width * blade * (x + 0.30 * y);
            let n =
                (up * 0.81 + out * 0.54 + Vec3::Y * 0.34 - width * (x * 0.37) - axis * (curl * y))
                    .normalize();
            point(pos, n, x, y, 2., tone)
        };
        for x in [-1., 1.] {
            strip(mesh, p(0., 0.), p(x, 0.), p(0., 1.), p(x, 1.));
        }
    }
}

pub(super) fn shrub(level: usize) -> Vec<Point> {
    let mut mesh = Vec::new();
    // Mix spreading and upright canes. Each starts from its own location
    // inside the crown and branches both above and below the main fork.
    for i in 0..12u32 {
        let seed = hash(i + 107);
        let dir = radial(i as f32 * 2.39996 + unit(seed) * 0.86);
        let side = dir.cross(Vec3::Y);
        let extent = (0.17 + 0.83 * unit(seed ^ 42)).sqrt();
        let start = dir * (0.02 + unit(seed ^ 9) * 0.085);
        let rise = 0.88 - 0.43 * extent.powi(4) + 0.19 * (unit(seed ^ 37) - 0.5);
        let end = dir * (0.457 * extent) + Vec3::Y * rise;
        let joint = start.lerp(end, 0.31 + unit(seed ^ 31) * 0.24)
            + side * (unit(seed ^ 30) - 0.5) * 0.126
            + dir * (0.097 * unit(seed ^ 92));
        let tip = end
            + Vec3::Y * (0.033 + 0.113 * unit(seed ^ 47))
            + dir * 0.031
            + side * (unit(seed ^ 71) - 0.5) * 0.19;
        if level == 2 {
            spray(
                &mut mesh,
                start,
                tip,
                dir,
                0.28 + 0.069 * unit(seed ^ 15),
                seed,
                i % 2 == 0,
            );
            continue;
        }
        let tone = unit(seed ^ 102);
        stem(&mut mesh, start, joint, 0.009, tone, level == 0);
        stem(&mut mesh, joint, end, 0.0045, tone, level == 0);
        // A fork below the apex supports a spreading, uneven shoulder.
        // Keep this secondary fan when the individual blades are culled.
        let fork = joint.lerp(end, 0.69);
        let lateral = side * if unit(seed ^ 12) > 0.5 { 1. } else { -1. };
        let outer = end
            + lateral * (0.16 + 0.078 * unit(seed ^ 44))
            + Vec3::Y * (0.15 * unit(seed ^ 303) - 0.065);
        spray(
            &mut mesh,
            fork,
            outer,
            (dir + lateral).normalize(),
            0.148,
            seed ^ 187,
            true,
        );
        let shoots = 3 + hash(seed ^ 13) % 3;
        for j in 0..shoots {
            let k = hash(seed ^ (111 + j * 31));
            let t = (j as f32 + 0.22 + 0.56 * unit(k)) / shoots as f32;
            let base = if j == 0 {
                start.lerp(joint, 0.46 + 0.37 * unit(k ^ 46))
            } else {
                joint.lerp(end, 0.78 * t)
            };
            let spin = unit(seed ^ 8) * 6.28 + j as f32 * 2.38 + unit(k ^ 6);
            let spread = side * spin.cos() + dir * spin.sin();
            let top = if j + 1 == shoots {
                tip
            } else {
                base.lerp(end, 0.32 + 0.35 * unit(k ^ 9))
                    + spread * (0.16 + 0.13 * unit(k ^ 11))
                    + Vec3::Y * (0.266 * unit(k ^ 255) - 0.066)
            };
            let out = (dir + 0.61 * spread).normalize();
            let width = (top.distance(base) * 0.46).clamp(0.105, 0.202);
            spray(
                &mut mesh,
                base,
                top,
                out,
                width * if level == 0 { 0.94 } else { 1.02 },
                k,
                true,
            );
            if level == 0 {
                stem(&mut mesh, base, top, 0.0029, unit(k ^ 7), false);
                blades(&mut mesh, base, top, out, k);
                // Break up the outer edge with sprays of real leaves
                // growing across the card plane on thin lateral shoots.
                if unit(k ^ 321) < 0.44 {
                    let fork = base.lerp(top, 0.39 + unit(k ^ 332) * 0.41);
                    let last = fork
                        + out * 0.079
                        + side * (unit(k ^ 129) - 0.5) * 0.38
                        + Vec3::Y * (unit(k ^ 301) * 0.19 - 0.048);
                    stem(&mut mesh, fork, last, 0.0017, unit(k ^ 34), false);
                    blades(&mut mesh, fork, last, out, hash(k ^ 611));
                }
            }
        }
    }
    // Compress only the tips of exceptionally long shoots. A hard box
    // clamp would leave straight edges on a turned hedge or a tall bush.
    for v in &mut mesh {
        let p = Vec3::from(v.p);
        let r = p.xz().length();
        let scale = if r > 0.40 {
            (0.4 + 0.099 * ((r - 0.4) / 0.099).tanh()) / r
        } else {
            1.
        };
        let y = if p.y > 0.90 {
            0.90 + 0.099 * ((p.y - 0.90) / 0.099).tanh()
        } else {
            p.y.max(0.)
        };
        v.p = [p.x * scale, y, p.z * scale];
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lods_fit_the_same_crown_and_stay_inside_the_original_triangle_budget() {
        let mut heights = Vec::new();
        for (lod, limit) in [3264, 312, 36].into_iter().enumerate() {
            let vertices = shrub(lod);
            let count = vertices.len() / 3;
            assert!(count <= limit, "LOD {lod} used {count} triangles");
            let mut height = 0f32;
            let mut radius = 0f32;
            for v in &vertices {
                let p = Vec3::from(v.p);
                assert!(p.is_finite() && p.y >= 0. && Vec3::from(v.n).is_normalized());
                height = height.max(p.y);
                radius = radius.max(p.xz().length());
            }
            assert!((0.88..=1.).contains(&height) && (0.4..=0.5).contains(&radius));
            heights.push(height);
            for triangle in vertices.chunks_exact(3) {
                assert!(triangle
                    .iter()
                    .all(|v| v.part == triangle[0].part && v.tone == triangle[0].tone));
            }
            assert_eq!(
                bytemuck::cast_slice::<Point, u8>(&vertices),
                bytemuck::cast_slice::<Point, u8>(&shrub(lod))
            );
            eprintln!("shrub LOD {lod}: {count} triangles, height {height}, radius {radius}");
        }
        assert!(heights.iter().all(|&h| (h - heights[0]).abs() < 0.06));
    }

    #[test]
    fn individual_leaves_are_small_and_have_variable_lengths_and_inclinations() {
        let mut lengths = vec![];
        let mut slopes = vec![];
        let vertices = shrub(0);
        for tri in vertices
            .chunks_exact(3)
            .filter(|t| t[0].part == 2. && t[0].uv == [0., 0.])
        {
            let axis = Vec3::from(tri[2].p) - Vec3::from(tri[0].p);
            lengths.push(axis.length());
            slopes.push(axis.normalize_or_zero().y);
        }
        assert!(lengths.len() > 600);
        assert!(lengths.iter().all(|&l| l < 0.085));
        assert!(lengths.iter().any(|&l| l < 0.03) && lengths.iter().any(|&l| l > 0.055));
        assert!(slopes.iter().any(|&y| y < -0.4) && slopes.iter().any(|&y| y > 0.8));
    }
}
