//! Dynamic traffic optics. Emitters live on the actual lens mesh, so parked
//! displays, attached trailers and pooled actors use exactly the draw pose.
use super::*;
use glam::{Vec2, Vec3Swizzles};
use graphics::Quality;

#[derive(Clone, Copy, Default, Debug)]
pub struct CivilianLightStats {
    pub emergency: usize,
    pub carriers: usize,
    pub active: usize,
    pub fronts: usize,
    pub rears: usize,
    pub culled: usize,
}

#[derive(Clone)]
pub(super) struct Optics {
    // Left/right pairs of head, tail, front turn, rear turn and reverse.
    points: [Option<Vec3>; 10],
    color: Vec3,
    pub state: Option<CivilianLights>,
    pub signals: Cell<[f32; 4]>,
}
impl Optics {
    pub fn new(mesh: &Mesh) -> Self {
        let mut lo = [Vec3::splat(f32::INFINITY); 10];
        let mut hi = [Vec3::splat(f32::NEG_INFINITY); 10];
        for &i in &mesh.indices {
            let v = mesh.vertices[i as usize];
            let code = v.color[0] as usize;
            if (1..=5).contains(&code) {
                let index = 2 * (code - 1) + usize::from(v.color[1] > 0.);
                lo[index] = lo[index].min(v.position.into());
                hi[index] = hi[index].max(v.position.into());
            }
        }
        Self {
            points: std::array::from_fn(|i| lo[i].is_finite().then(|| (lo[i] + hi[i]) * 0.5)),
            color: Vec4::from(mesh.tint).truncate(),
            state: Some(CivilianLights::default()),
            signals: Cell::default(),
        }
    }
}

pub(super) fn smooth(x: f32) -> f32 {
    let a = x.clamp(0., 1.);
    a * a * (3. - 2. * a)
}

fn activation(sun: f32, roof: f32, p: Vec3, fixtures: &[Vec3]) -> f32 {
    let natural = (1. - smooth((sun + 0.025) / 0.22)).max(roof);
    if natural >= 1. {
        return 1.;
    }
    // Some tunnels have scenery light strips and no collision ceiling.
    // Exclude the road on top of the tunnel and the lower deck below it.
    let nearest = fixtures
        .iter()
        .filter(|f| (1.6..11.).contains(&(f.y - p.y)))
        .map(|f| f.xz().distance_squared(p.xz()))
        .fold(f32::INFINITY, f32::min);
    natural.max(1. - smooth((nearest - 64.) / 132.))
}

// Static bounds for the uniform and all shading passes. A bit per light
// selects an overlapping 6 m square in a camera-centred 192 m grid.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Beam {
    pub origin: [f32; 4], // xyz, range
    pub axis: [f32; 4],   // 1 dipped, 0 small lens, negative emergency pattern
    pub right: [f32; 4],  // unit vehicle right, emitter half width
    pub flux: [f32; 4],   // linear RGB, one-based occlusion map index
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct LightGrid {
    meta: [u32; 4],
    cells: [[u32; 4]; 256],
    lights: [Beam; 32],
    pub(super) shadows: [[f32; 64]; 8],
}

impl LightGrid {
    // No view-dependent flipping. Clip the swept volume even for sources
    // behind the camera that can light the road in front of the viewer.
    pub(super) fn insert(&mut self, beam: Beam, eye: Vec3) {
        let idx = self.meta[0] as usize;
        self.lights[idx] = beam;
        self.meta[0] += 1;
        let origin = Vec4::from(beam.origin).truncate().xz() - eye.xz();
        let axis = Vec4::from(beam.axis).truncate().xz();
        let head = beam.axis[3] > 0.;
        let reach = beam.origin[3];
        // Eight short sections bound the spreading volume. Each square
        // conservatively contains the projected circular cross section.
        let slices = if head { 8 } else { 1 };
        for k in 0..slices {
            let length = reach / slices as f32;
            let a = origin + axis * (k as f32 * length);
            let b = if head { a + axis * length } else { a };
            let r = if head {
                0.64 * (k + 1) as f32 * length + 0.45
            } else {
                reach
            };
            let cell = |p: Vec2| (p / 6. + Vec2::splat(16.)).floor().as_ivec2();
            let lo = cell(a.min(b) - r).max(glam::IVec2::ZERO);
            let hi = cell(a.max(b) + r).min(glam::IVec2::splat(31));
            for row in lo.y..=hi.y {
                for x in lo.x..=hi.x {
                    let cell = (row * 32 + x) as usize;
                    self.cells[cell / 4][cell % 4] |= 1u32 << idx;
                }
            }
        }
    }

    pub fn prepare(
        &mut self,
        queue: &wgpu::Queue,
        carriers: &[(&GpuMesh, &Optics)],
        view: &Frustum,
        quality: Quality,
        eye: Vec3,
        sun: f32,
        tunnel: &[Vec3],
    ) -> CivilianLightStats {
        let mut stats = CivilianLightStats {
            emergency: self.meta[0] as usize,
            ..Default::default()
        };
        let (budget, max_distance) = match quality {
            Quality::Low => (8, 44.),
            Quality::Balanced => (20, 68.),
            Quality::High => (32, 86.),
        };
        let budget = budget - stats.emergency;
        let mut candidates = Vec::new();
        for &(m, optics) in carriers {
            let pose = m.model_matrix;
            let center = pose.transform_point3(m.bounds.center);
            let distance = center.distance(eye);
            if distance >= 190. {
                continue;
            }
            stats.carriers += 1;
            let s = optics.state.unwrap_or_default();
            let low = if optics.state.is_some() {
                activation(sun, s.tunnel, center, tunnel)
            } else {
                0.
            };
            let signals = [
                s.brake,
                f32::from(s.reverse) + 2. * f32::from(s.damaged_left),
                s.signal as f32,
                low,
            ];
            if optics.signals.replace(signals) != signals {
                queue.write_buffer(&m.model_buffer, 0, bytemuck::cast_slice(&signals));
            }
            if low > 0. {
                stats.active += 1;
            }
            if distance >= max_distance || optics.state.is_none() {
                continue;
            }

            let forward = pose.transform_vector3(Vec3::NEG_Z).normalize_or_zero();
            let right = pose.transform_vector3(Vec3::X).normalize_or_zero();
            let mut emit = |local: Vec3, axis: Vec3, range: f32, head: bool, flux: Vec3| {
                let p = pose.transform_point3(local);
                let half = range * 0.5;
                let volume = if head {
                    Bounds {
                        center: p + axis * half,
                        extent: axis.abs() * half + Vec3::splat(0.64 * range + 0.45),
                    }
                } else {
                    Bounds {
                        center: p,
                        extent: Vec3::splat(range),
                    }
                };
                let fade = 1. - smooth((distance / max_distance - 0.72) / 0.28);
                if fade <= 0. || !view.intersects(volume) || flux.max_element() < 0.001 {
                    stats.culled += 1;
                    return;
                }
                // Resolve ties in submission order. A distant tail should
                // never evict a low beam reaching the viewer's stretch of road.
                let priority = p.distance_squared(eye) * if head { 0.55 } else { 1. };
                candidates.push((
                    priority,
                    Beam {
                        origin: p.extend(range).to_array(),
                        axis: axis.extend(f32::from(head)).to_array(),
                        right: right.extend(0.).to_array(),
                        flux: (flux * fade).extend(0.).to_array(),
                    },
                ));
            };
            let pts = &optics.points;
            let merge = distance > if quality == Quality::Low { 14. } else { 32. }
                && pts[0].is_some()
                && pts[1].is_some()
                && !s.damaged_left;
            if low > 0. && merge {
                emit(
                    (pts[0].unwrap() + pts[1].unwrap()) * 0.5,
                    forward,
                    37.,
                    true,
                    optics.color * (2. * low),
                );
            }
            for side in 0..2 {
                if side == 0 && s.damaged_left {
                    continue;
                }
                let sign = if side == 0 { -1 } else { 1 };
                if low > 0. && !merge {
                    if let Some(p) = pts[side] {
                        emit(p, forward, 37., true, optics.color * low);
                    }
                }
                if distance > 36. {
                    continue;
                }
                let fade = 1. - smooth((distance - 22.) / 14.);
                if let Some(p) = pts[side + 2] {
                    let energy = (low * 0.85 + s.brake * 4.5) * fade;
                    if energy > 0. {
                        emit(
                            p,
                            -forward,
                            4.6,
                            false,
                            Vec3::new(1., 0.022, 0.006) * energy,
                        );
                    }
                }
                if s.reverse {
                    if let Some(p) = pts[side + 8] {
                        emit(
                            p,
                            -forward,
                            8.,
                            false,
                            Vec3::new(1., 0.87, 0.69) * (8. * fade),
                        );
                    }
                }
                if s.signal == sign {
                    for (offset, axis) in [(4, forward), (6, -forward)] {
                        if let Some(p) = pts[side + offset] {
                            emit(
                                p,
                                axis,
                                3.8,
                                false,
                                Vec3::new(1., 0.28, 0.012) * (2.3 * fade),
                            );
                        }
                    }
                }
            }
        }
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
        stats.culled += candidates.len().saturating_sub(budget);
        for (_, beam) in candidates.into_iter().take(budget) {
            if beam.axis[3] > 0. {
                stats.fronts += 1;
            } else {
                stats.rears += 1;
            }
            self.insert(beam, eye);
        }
        stats
    }
}
impl Renderer {
    pub fn civilian_light_stats(&self) -> CivilianLightStats {
        self.world().graphics.civilian_stats.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sun_and_tunnel_control_lights_even_when_camera_is_outside() {
        let p = Vec3::new(36., 40., -70.);
        let ceiling = p + Vec3::new(1., 4., -6.);
        assert_eq!(activation(0.81, 0., p, &[]), 0.);
        assert_eq!(activation(-0.6, 0., p, &[]), 1.);
        assert!((0.1..0.9).contains(&activation(0.08, 0., p, &[])));
        assert_eq!(activation(0.81, 0., p, &[ceiling]), 1.);
        assert_eq!(activation(0.81, 0.46, p, &[]), 0.46);
        assert_eq!(activation(0.81, 0., p + Vec3::Y * 9., &[ceiling]), 0.);
        assert_eq!(activation(0.81, 0., p - Vec3::Y * 12., &[ceiling]), 0.);
    }

    #[test]
    fn masks_preserve_lit_points_across_cells_and_vehicle_roll() {
        let mut grid = LightGrid::zeroed();
        let eye = Vec3::new(-1722., 145., 2351.);
        for i in 0..32 {
            let pose = glam::Quat::from_euler(glam::EulerRot::YXZ, i as f32 * 0.5, 0.11, 0.23);
            let center = eye + pose * Vec3::new(3., -1., 8.);
            let beam = Beam {
                origin: center.extend(37.).into(),
                axis: (pose * Vec3::NEG_Z).extend(1.).into(),
                right: (pose * Vec3::X).extend(0.).into(),
                flux: [1.; 4],
            };
            grid.insert(beam, eye);
            for d in 1..37 {
                for side in [-0.52, 0., 0.52] {
                    let p = center + pose * Vec3::new(side, -0.25, -1.) * d as f32;
                    let cell = ((p - eye).xz() / 6. + 16.).floor().as_uvec2();
                    let key = (cell.x + 32 * cell.y) as usize;
                    assert_ne!(grid.cells[key / 4][key % 4] & (1 << i), 0);
                }
            }
        }
        assert_eq!(grid.meta[0], 32);
        assert_eq!(grid.cells[0], [0; 4]);
        assert_eq!(std::mem::size_of::<LightGrid>(), 8208);
    }
}
