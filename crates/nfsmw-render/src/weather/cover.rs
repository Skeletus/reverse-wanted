//! A top-down rain shadow in world metres. CPU and GPU read the same surface
//! heights, so listener cover and tires never need a synchronous GPU readback.
use super::*;
use glam::Vec3Swizzles;
use std::ops::Range;

const SIDE: usize = 256;
const SCALE: f32 = 2.; // texels per metre
const EMPTY: f32 = -1e5;

pub(crate) struct Face {
    points: [Vec3; 3],
    retention: f32,
}

pub(crate) fn faces(mesh: &Mesh, surface: Surface, retention: f32) -> Box<[Face]> {
    if mesh.transparent
        || prop_instance(&mesh.name).is_some()
        || (world_scene_id(&mesh.name).is_none() && mesh.environment.is_none())
        || !matches!(
            surface,
            Surface::Base
                | Surface::Asphalt
                | Surface::Marking
                | Surface::Concrete
                | Surface::Metal
                | Surface::Wall(_)
                | Surface::Glazed(_)
                | Surface::Rock
                | Surface::Turf
        )
    {
        return Box::default();
    }
    mesh.indices
        .chunks_exact(3)
        .filter_map(|ids| {
            let points =
                std::array::from_fn(|i| Vec3::from(mesh.vertices[ids[i] as usize].position));
            let [a, b, c] = points;
            let normal = (b - a).cross(c - a);
            // Reject vertical walls, skinny trim and sub-texel debris.
            (normal.y.abs() > 0.10 && normal.y.abs() > normal.length() * 0.15).then_some(Face {
                points,
                retention: if normal.y.abs() > normal.length() * 0.992 {
                    retention
                } else {
                    0.
                },
            })
        })
        .collect()
}

pub(crate) struct Cover {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    field: RefCell<Field>,
    pub dirty: Cell<bool>,
}

struct Field {
    origin: Vec2,
    pixels: Vec<[f32; 2]>,
    retained_rows: Range<usize>,
    new_columns: Range<usize>,
}
impl Field {
    fn new() -> Self {
        Self {
            origin: Vec2::ZERO,
            pixels: vec![[EMPTY, 0.]; SIDE * SIDE],
            retained_rows: 0..0,
            new_columns: 0..SIDE,
        }
    }
    // The grid moves in whole texels. Keep the overlapping rectangle and
    // rasterize only the exposed strips. A jump or a local mesh change
    // invalidates all heights, including any previously covered lower deck.
    fn begin(&mut self, origin: Vec2, dirty: bool) {
        let delta = (origin - self.origin) * SCALE;
        self.origin = origin;
        if dirty || delta.abs().max_element() >= SIDE as f32 {
            self.retained_rows = 0..0;
            self.pixels.fill([EMPTY, 0.]);
            return;
        }
        let dx = delta.x as isize;
        let dz = delta.y as isize;
        let offset = dz * SIDE as isize + dx;
        let len = self.pixels.len();
        if offset > 0 {
            self.pixels.copy_within(offset as usize.., 0);
        } else if offset < 0 {
            self.pixels
                .copy_within(..len - offset.unsigned_abs(), offset.unsigned_abs());
        }
        self.retained_rows = (-dz).max(0) as usize..SIDE - dz.max(0) as usize;
        self.new_columns = if dx > 0 {
            SIDE - dx as usize..SIDE
        } else {
            0..(-dx) as usize
        };
        // Clear the wrapped ends of rows as well as the newly exposed rows.
        for j in 0..SIDE {
            let cols = self.columns(j);
            self.pixels[j * SIDE + cols.start..j * SIDE + cols.end].fill([EMPTY, 0.]);
        }
    }
    fn columns(&self, row: usize) -> Range<usize> {
        if self.retained_rows.contains(&row) {
            self.new_columns.clone()
        } else {
            0..SIDE
        }
    }
    fn raster(&mut self, face: &Face) {
        let [a, b, c] = face.points;
        let [x, y, z] = [a, b, c].map(|p| (p.xz() - self.origin) * SCALE - Vec2::splat(0.5));
        let lo = x.min(y).min(z).ceil().max(Vec2::ZERO);
        let hi = x.max(y).max(z).floor().min(Vec2::splat((SIDE - 1) as f32));
        if lo.cmpgt(hi).any() {
            return;
        }
        let u = y - x;
        let v = z - x;
        let inv = 1. / u.perp_dot(v);
        let du = Vec2::new(v.y, -v.x) * inv;
        let dv = Vec2::new(-u.y, u.x) * inv;
        for j in lo.y as usize..=hi.y as usize {
            let cols = self.columns(j);
            for i in cols.start.max(lo.x as usize)..cols.end.min(hi.x as usize + 1) {
                let d = Vec2::new(i as f32, j as f32) - x;
                let s = d.dot(du);
                let t = d.dot(dv);
                if s >= -0.0001 && t >= -0.0001 && s + t <= 1.0001 {
                    let h = a.y + (b.y - a.y) * s + (c.y - a.y) * t;
                    let dst = &mut self.pixels[j * SIDE + i];
                    if h > dst[0] {
                        *dst = [h, face.retention];
                    }
                }
            }
        }
    }
    fn sample(&self, p: Vec3) -> [f32; 2] {
        let uv = ((p.xz() - self.origin) * SCALE).floor();
        if uv.min_element() < 0. || uv.max_element() >= SIDE as f32 {
            return [EMPTY, 0.];
        }
        self.pixels[uv.y as usize * SIDE + uv.x as usize]
    }
}

impl Cover {
    // Streaming can publish or retire a sector hundreds of metres away.
    // Only changes inside the previously computed field invalidate its overlap.
    pub(crate) fn changed<'a>(&self, mut meshes: impl Iterator<Item = &'a GpuMesh>) {
        if self.dirty.get() {
            return;
        }
        let radius = SIDE as f32 / SCALE * 0.5;
        let center = self.field.borrow().origin + Vec2::splat(radius);
        if meshes.any(|m| {
            !m.rain_faces.is_empty()
                && ((m.bounds.center.xz() - center).abs() - m.bounds.extent.xz()).max_element()
                    <= radius + 1.
        }) {
            self.dirty.set(true);
        }
    }

    pub fn new(d: &wgpu::Device) -> Self {
        let texture = d.create_texture(&wgpu::TextureDescriptor {
            label: Some("rain shadow and water retention"),
            size: wgpu::Extent3d {
                width: SIDE as u32,
                height: SIDE as u32,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rg32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        Self {
            texture,
            view,
            field: RefCell::new(Field::new()),
            dirty: Cell::new(true),
        }
    }
    pub fn update(
        &self,
        r: &Renderer,
        eye: Vec3,
        active: bool,
        map: Option<&WeatherMap>,
    ) -> [f32; 4] {
        let mut f = self.field.borrow_mut();
        let span = SIDE as f32 / SCALE;
        let origin = (eye.xz() / 8.).round() * 8. - Vec2::splat(span * 0.5);
        if active && (self.dirty.get() || f.origin != origin) {
            let _timer = profile::span("weather.cover");
            f.begin(origin, self.dirty.replace(false));
            for m in r
                .meshes
                .iter()
                .chain(r.sectors.values().flat_map(|s| &s.meshes))
            {
                if m.rain_faces.is_empty()
                    || !m.prop_visible
                    || !world_scene_visible(m.world_scene, r.active_world_scenes.as_ref())
                {
                    continue;
                }
                let gap = (m.bounds.center.xz() - eye.xz()).abs() - m.bounds.extent.xz();
                if gap.max_element() > span * 0.5 + 5. {
                    continue;
                }
                for face in &m.rain_faces {
                    f.raster(face);
                }
            }
            if let Some(map) = map {
                map.raster_cover(origin.to_array(), 1. / SCALE, SIDE, &mut f.pixels);
            }
            r.queue.write_texture(
                self.texture.as_image_copy(),
                bytemuck::cast_slice(&f.pixels),
                wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(SIDE as u32 * 8),
                    rows_per_image: None,
                },
                self.texture.size(),
            );
        }
        [f.origin.x, f.origin.y, SCALE, span]
    }
    pub fn sample(&self, p: Vec3) -> [f32; 2] {
        self.field.borrow().sample(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rolling_cover_matches_rebuilding_after_turns_jumps_and_eviction() {
        let faces = [
            Face {
                points: [
                    Vec3::new(-112., 1., -96.),
                    Vec3::new(144., 5., -80.),
                    Vec3::new(32., 2., 160.),
                ],
                retention: 0.58,
            },
            Face {
                points: [
                    Vec3::new(-72., 9., -96.),
                    Vec3::new(144., 9., -48.),
                    Vec3::new(-16., 9., 160.),
                ],
                retention: 0.,
            },
        ];
        let mut moving = Field::new();
        for (x, z, dirty) in [
            (-64., -64., true),
            (-56., -64., false),
            (-56., -72., false),
            (-72., -64., false),
            (-64., -80., false),
            (-80., -88., false),
            (-56., -56., false),
            (256., 0., false),
            (-64., -64., false),
            (-64., -64., true),
        ] {
            let origin = Vec2::new(x, z);
            let mut full = Field::new();
            full.begin(origin, true);
            moving.begin(origin, dirty);
            for face in &faces {
                moving.raster(face);
                full.raster(face);
            }
            assert!(moving.pixels == full.pixels, "origin {origin:?}");
        }
        moving.begin(moving.origin, true);
        moving.raster(&faces[0]);
        assert!(moving.sample(Vec3::ZERO)[0] < 5.);
    }
    #[test]
    fn upper_deck_blocks_rain_independent_of_order_and_winding() {
        let mut f = Field::new();
        let face = |h| Face {
            points: [
                Vec3::new(-1., h, -1.),
                Vec3::new(10., h, -1.),
                Vec3::new(-1., h, 10.),
            ],
            retention: f32::from(h == 0.),
        };
        let mut bridge = face(5.);
        bridge.points.swap(1, 2);
        f.raster(&bridge);
        f.raster(&face(0.));
        assert_eq!(f.sample(Vec3::ONE), [5., 0.]);
        assert_eq!(f.sample(Vec3::splat(9.)), [EMPTY, 0.]);
        assert_eq!(f.sample(-Vec3::X), [EMPTY, 0.]);
    }
}
