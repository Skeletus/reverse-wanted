//! Police lamps use the same poses, visibility and tiled light budget as traffic.
//! A horizontal slice through solid scenery gives each bank a small radial
//! depth map, including walls outside the camera frustum.
use super::{
    civilian::{smooth, Beam, LightGrid},
    graphics::Quality,
    *,
};
use glam::{Vec2, Vec3Swizzles};
use std::sync::LazyLock;

#[derive(Clone)]
pub(super) enum Geometry {
    None,
    PoliceHeadlight,
    Lens(Vec4),
    Walls(Box<[[Vec3; 3]]>),
}

impl Geometry {
    pub fn new(mesh: &Mesh, surface: Surface) -> Self {
        if surface == Surface::Emergency {
            // RGB and mounting direction are constant across a bank.
            return Self::Lens(mesh.vertices[0].color.into());
        }
        if surface == Surface::Head
            && mesh
                .name
                .rsplit('/')
                .next()
                .is_some_and(|part| part.starts_with("COP"))
        {
            return Self::PoliceHeadlight;
        }
        if mesh.transparent
            || prop_instance(&mesh.name).is_some()
            || !(surface.is_architecture()
                || mesh.name == "Impact barrier"
                || (world_scene_id(&mesh.name).is_some()
                    && matches!(surface, Surface::Concrete | Surface::Base | Surface::Rock)))
        {
            return Self::None;
        }
        // Streamed material batches span many buildings. Keep individual
        // opaque faces, excluding pavement, thin trim and small details.
        let walls: Box<[_]> = mesh
            .indices
            .chunks_exact(3)
            .filter_map(|tri| {
                let points =
                    std::array::from_fn(|i| Vec3::from(mesh.vertices[tri[i] as usize].position));
                let [a, b, c] = points;
                let height = a.y.max(b.y).max(c.y) - a.y.min(b.y).min(c.y);
                let normal = (b - a).cross(c - a);
                (height > 0.65 && normal.xz().length_squared() > 1. + 2. * normal.y * normal.y)
                    .then_some(points)
            })
            .collect();
        if walls.is_empty() {
            Self::None
        } else {
            Self::Walls(walls)
        }
    }
}

// Project onto a diamond with 16 samples per side. The matching shader
// lookup needs no trigonometry, even for light leaking around a corner.
fn bin(p: Vec2) -> f32 {
    let t = p.y / (p.x.abs() + p.y.abs());
    (if p.x < 0. { 2. - t } else { 4. + t }) * 16.
}

static RAYS: LazyLock<[Vec2; 64]> = LazyLock::new(|| {
    let corners = [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y, Vec2::X];
    std::array::from_fn(|i| {
        let face = i / 16;
        corners[face]
            .lerp(corners[face + 1], (i % 16) as f32 / 16.)
            .normalize()
    })
});

fn shadow_segment(map: &mut [f32; 64], source: Vec3, points: [Vec3; 3]) {
    let [a, b, c] = points.map(|p| p - source);
    if a.y.min(b.y).min(c.y) > 0. || a.y.max(b.y).max(c.y) <= 0. {
        return;
    }
    // Put the vertex alone on one side of the slice first.
    let (a, b, c) = if (a.y > 0.) == (b.y > 0.) {
        (c, a, b)
    } else if (a.y > 0.) == (c.y > 0.) {
        (b, c, a)
    } else {
        (a, b, c)
    };
    let cut = |p: Vec3| a.lerp(p, a.y / (a.y - p.y)).xz();
    let (mut start, mut end) = (cut(b), cut(c));
    let cross = start.perp_dot(end);
    if cross.abs() < 1e-5 {
        return;
    }
    if cross < 0. {
        std::mem::swap(&mut start, &mut end);
    }
    // Rasterize just the angular interval subtended by this wall, including
    // intervals that wrap through bin zero. Both endpoints are inclusive.
    let lo = bin(start);
    let mut hi = bin(end);
    if hi < lo {
        hi += 64.;
    }
    let edge = end - start;
    let rays = &*RAYS;
    for i in lo.ceil() as usize..=hi as usize {
        let k = i & 63;
        let t = cross.abs() / rays[k].perp_dot(edge);
        if t > 0.08 && t < map[k] {
            map[k] = t;
        }
    }
}

fn bank(pose: Mat4, bounds: Bounds, lens: Vec4, night: f32) -> Beam {
    let center = pose.transform_point3(bounds.center);
    let right = pose.x_axis.truncate().normalize_or_zero();
    let (axis, kind, range, power) = match lens.w {
        2. => (Vec3::NEG_Y, -3., 40., 128.), // pylon
        0. => (Vec3::NEG_Z, -1., 25., 83.),  // lightbar
        z => (Vec3::Z * z, -2., 22., 66.),   // recessed front or rear
    };
    let axis = pose.transform_vector3(axis).normalize_or_zero();
    let energy = lens.truncate() * power * (0.32 + 0.68 * night);
    Beam {
        origin: center.extend(range).into(),
        axis: axis.extend(kind).into(),
        right: right
            .extend(bounds.extent.x.max(bounds.extent.z).clamp(0.08, 0.45))
            .into(),
        flux: energy.extend(0.).into(),
    }
}

impl LightGrid {
    pub fn emergency_lights<'a>(
        &mut self,
        strobes: &[&GpuMesh],
        view: &Frustum,
        quality: Quality,
        eye: Vec3,
        sun: f32,
        walls: impl Iterator<Item = (Bounds, &'a [[Vec3; 3]])>,
    ) {
        let (budget, far) = match quality {
            Quality::Low => (3, 44.),
            Quality::Balanced => (6, 66.),
            Quality::High => (8, 84.),
        };
        let night = 1. - smooth((sun + 0.14) / 0.39);
        let mut lights = Vec::new();
        for mesh in strobes {
            let Geometry::Lens(lens) = mesh.emergency else {
                continue;
            };
            let mut beam = bank(mesh.model_matrix, mesh.bounds, lens, night);
            let p = Vec4::from(beam.origin).truncate();
            let distance = p.distance(eye);
            let range = beam.origin[3];
            // Cull the illuminated volume, never just the visible LEDs.
            if distance >= far
                || !view.intersects(Bounds {
                    center: p,
                    extent: Vec3::splat(range),
                })
            {
                continue;
            }
            let fade = 1. - smooth((distance / far - 0.75) * 4.);
            for channel in &mut beam.flux[..3] {
                *channel *= fade;
            }
            lights.push((distance, p, beam));
        }
        if lights.is_empty() {
            return;
        }
        lights.sort_by(|a, b| a.0.total_cmp(&b.0));
        lights.truncate(budget);
        for (depths, (_, _, beam)) in self.shadows.iter_mut().zip(&lights) {
            depths.fill(beam.origin[3]);
        }
        for (bounds, faces) in walls {
            for (depths, &(_, p, beam)) in self.shadows.iter_mut().zip(&lights) {
                let gap = (p - bounds.center).abs() - bounds.extent;
                if gap.y > 0. || gap.xz().max_element() >= beam.origin[3] {
                    continue;
                }
                for &tri in faces.iter() {
                    shadow_segment(depths, p, tri);
                }
            }
        }
        for (index, (_, _, mut beam)) in lights.into_iter().enumerate() {
            if self.shadows[index].iter().any(|&d| d < beam.origin[3]) {
                beam.flux[3] = (index + 1) as f32;
            }
            self.insert(beam, eye);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapped_intervals_agree_with_intersecting_every_ray() {
        for i in 0..64 {
            assert!((bin(RAYS[i]) % 64. - i as f32).abs() < 1e-4);
            let n = Vec2::from_angle(i as f32 * 0.10);
            let a = n * 3. + n.perp() * 2.5;
            let b = n * 3. - n.perp() * 2.5;
            let mut map = [25.; 64];
            let point = |v: Vec2, y| Vec3::new(v.x, y, v.y);
            shadow_segment(
                &mut map,
                Vec3::ZERO,
                [point(a, 0.), point(b, 0.), point(a, 1.)],
            );
            for (&depth, &ray) in map.iter().zip(RAYS.iter()) {
                let d = 3. / ray.dot(n);
                let hit = d > 0. && (d * ray.dot(n.perp())).abs() <= 2.5;
                let expected = if hit { d } else { 25. };
                assert!(
                    (depth - expected).abs() < 1e-4,
                    "{n:?} {ray:?}: {depth} vs {expected}"
                );
            }
        }
    }

    #[test]
    fn nearest_wall_wins_across_both_windings_and_different_decks() {
        let mut map = [25.; 64];
        let wall = |x| {
            [
                Vec3::new(x, -2., -6.),
                Vec3::new(x, -2., 6.),
                Vec3::new(x, 3., 0.),
            ]
        };
        shadow_segment(&mut map, Vec3::ZERO, wall(9.));
        assert_eq!(map[0], 9.);
        let [a, b, c] = wall(4.);
        shadow_segment(&mut map, Vec3::ZERO, [b, a, c]);
        shadow_segment(&mut map, Vec3::ZERO, wall(5.));
        shadow_segment(&mut map, Vec3::Y * 5., wall(1.));
        assert_eq!(map[0], 4.);
        assert!(map[63] < 4.1 && map[1] < 4.1);
        assert_eq!(map[32], 25.);
        assert_eq!(map[16], 25.);
    }

    #[test]
    fn mounting_pose_colour_and_solar_gain_are_independent_of_camera() {
        let bounds = Bounds {
            center: Vec3::new(-0.3, 1.6, 0.1),
            extent: Vec3::splat(0.2),
        };
        let pose = Mat4::from_rotation_translation(
            glam::Quat::from_euler(glam::EulerRot::YXZ, 1.4, 0.2, -0.1),
            Vec3::new(-111., 30., 448.),
        );
        let blue = Vec4::new(0.012, 0.115, 1., -1.);
        let day = bank(pose, bounds, blue, 0.);
        let night = bank(pose, bounds, blue, 1.);
        assert_eq!(
            Vec4::from(day.origin).truncate(),
            pose.transform_point3(bounds.center)
        );
        assert!(Vec4::from(night.axis)
            .truncate()
            .abs_diff_eq(-pose.z_axis.truncate(), 1e-5));
        assert!(day.flux[2] > day.flux[0] && night.flux[2] > 3. * day.flux[2]);
    }
}
