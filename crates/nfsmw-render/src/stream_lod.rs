//! Coverage for the main view. Terrain positions already collapse onto their
//! parent edges in the vertex shader. The two index lists still interpolate
//! different vertex normals, tint and UV derivatives across those edges.
use super::{graphics::GraphicsSettings, GpuMesh, Surface, Vec3};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Draw {
    first: u32,
    split: u32,
    end: u32,
    near: u8,
    coverage: u8,
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Draw {
    fn single(range: Range<u32>) -> Self {
        Self {
            first: range.start,
            split: range.end,
            end: range.end,
            near: 255,
            coverage: 255,
        }
    }

    fn blend(first: u32, split: u32, end: u32, near: f32) -> Self {
        match (255. * smooth(near)).round() as u8 {
            0 => Self::single(split..end),
            255 => Self::single(first..split),
            near => Self {
                first,
                split,
                end,
                near,
                coverage: 255,
            },
        }
    }

    fn terrain(fine: u32, coarse: u32, gap: f32) -> Self {
        // Never draw the coarser triangles until the most distant end of
        // the 72..110 m position morph is reached by *all* vertices.
        Self::blend(0, fine, fine + coarse, (132. - gap) / 22.)
    }

    fn model([near, mid, far]: [u32; 3], size: f32) -> Self {
        if size > 0.03 {
            Self::blend(0, near, near + mid, (size - 0.05) / 0.01)
        } else {
            Self::blend(near, near + mid, near + mid + far, (size - 0.013) / 0.003)
        }
    }

    fn fade(mut self, gap: f32, limit: f32) -> Self {
        let weight = smooth((limit - gap) / (limit * 0.12).min(36.));
        self.coverage = (weight * 255.).round() as u8;
        self.near = (weight * self.near as f32).round() as u8;
        self
    }

    pub fn indices(self) -> u32 {
        self.end - self.first
    }

    // Geometry is non-instanced. Pass two complementary half-open intervals
    // via first_instance without allocating or writing per-frame uniforms.
    // Zero selects the fast path at full coverage.
    pub fn submit(self, mut draw: impl FnMut(Range<u32>, Range<u32>)) {
        let mut emit = |range, lo: u8, hi: u8| {
            if lo < hi {
                let mask = if (lo, hi) == (0, 255) {
                    0
                } else {
                    lo as u32 | ((hi as u32) << 8)
                };
                draw(range, mask..mask + 1);
            }
        };
        emit(self.first..self.split, 0, self.near);
        emit(self.split..self.end, self.near, self.coverage);
    }
}

impl GpuMesh {
    pub(super) fn main_draw(&self, eye: Vec3, settings: &GraphicsSettings) -> Draw {
        let gap = || {
            ((eye - self.bounds.center).abs() - self.bounds.extent)
                .max(Vec3::ZERO)
                .length()
        };
        let mut draw = if let Some(lods) = self.model_lods {
            let center = self.model_matrix.transform_point3(self.bounds.center);
            Draw::model(
                lods,
                self.bounds.extent.length() / center.distance(eye).max(0.01),
            )
        } else if self.coarse != 0 && self.surface != Surface::Foliage {
            Draw::terrain(self.count, self.coarse, gap())
        } else {
            Draw::single(0..self.count)
        };
        if self.close_detail {
            draw = draw.fade(gap(), settings.detail_distance);
        } else if settings.scenery_distance.is_finite()
            && self.world_scene.is_some_and(|id| id != 0)
            && self.prop_instance.is_none()
        {
            draw = draw.fade(gap(), settings.scenery_distance);
        }
        draw
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coverage(draw: Draw) -> usize {
        let mut samples = [false; 255];
        draw.submit(|range, masks| {
            assert!(!range.is_empty());
            assert_eq!(masks.len(), 1);
            let mask = masks.start as usize;
            let hi = if mask == 0 { 255 } else { mask >> 8 };
            for covered in &mut samples[(mask & 255)..hi] {
                assert!(!*covered, "overlapping LOD masks");
                *covered = true;
            }
        });
        samples.into_iter().filter(|v| *v).count()
    }

    #[test]
    fn terrain_reaches_parent_positions_before_blending_and_never_opens_holes() {
        assert_eq!(Draw::terrain(66, 30, 110.), Draw::single(0..66));
        assert_eq!(Draw::terrain(66, 30, 132.), Draw::single(66..96));
        let mut previous = 255;
        for i in 0..=220 {
            let lod = Draw::terrain(66, 30, 110. + i as f32 * 0.1);
            assert_eq!(coverage(lod), 255);
            let fine = if lod.first == 0 { lod.near } else { 0 };
            assert!(fine <= previous && previous - fine <= 2);
            previous = fine;
        }
    }

    #[test]
    fn both_model_switches_and_view_limit_use_non_overlapping_masks() {
        let model = |size| Draw::model([66, 30, 12], size);
        for size in [0.055, 0.0145] {
            assert_eq!(coverage(model(size)), 255);
            assert_eq!(coverage(model(size).fade(180., 180.)), 0);
            assert!((126..=129).contains(&coverage(model(size).fade(169.2, 180.))));
        }
        assert_eq!(model(0.1), Draw::single(0..66));
        assert_eq!(model(0.04), Draw::single(66..96));
        assert_eq!(model(0.01), Draw::single(96..108));
    }
}
