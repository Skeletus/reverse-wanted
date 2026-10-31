//! Projected 3D world-axis handles, measured in logical UI points (DPI independent).
use egui::{Pos2, Rect, Vec2};
use glam::{Mat4, Vec3, Vec4};
pub const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];
pub const COLORS: [egui::Color32; 3] = [
    egui::Color32::from_rgb(245, 65, 65),
    egui::Color32::from_rgb(65, 235, 90),
    egui::Color32::from_rgb(65, 140, 255),
];
#[derive(Clone)]
pub struct Geometry {
    pub center: Pos2,
    pub length: f32,
    pub paths: [Vec<Pos2>; 3],
    pub rotate: bool,
    clip: Vec4,
    clip_axes: [Vec4; 3],
    viewport: Vec2,
}
pub fn project(matrix: Mat4, rect: Rect, p: Vec3) -> Option<Pos2> {
    let c = matrix * p.extend(1.);
    if c.w <= 0.01 {
        return None;
    }
    let n = c.truncate() / c.w;
    Some(egui::pos2(
        rect.left() + (n.x + 1.) * rect.width() * 0.5,
        rect.top() + (1. - n.y) * rect.height() * 0.5,
    ))
}
fn segment(p: Pos2, a: Pos2, b: Pos2) -> (f32, f32) {
    let v = b - a;
    let t = ((p - a).dot(v) / v.length_sq().max(0.0001)).clamp(0., 1.);
    (p.distance(a + v * t), t)
}
impl Geometry {
    pub fn new(matrix: Mat4, rect: Rect, origin: Vec3, rotate: bool) -> Option<Self> {
        let center = project(matrix, rect, origin)?;
        let clip = matrix * origin.extend(1.);
        // Avoid inverse projection at far depth: subtracting large unprojected
        // coordinates loses precision. Row zero contains the view's scaled right axis.
        let length = 180. * clip.w / (rect.width() * matrix.row(0).truncate().length());
        if !length.is_finite() || length <= 0. {
            return None;
        }
        let paths = std::array::from_fn(|i| {
            if rotate {
                let u = AXES[(i + 1) % 3];
                let v = AXES[(i + 2) % 3];
                (0..=96)
                    .filter_map(|n| {
                        let a = n as f32 * std::f32::consts::TAU / 96.;
                        project(
                            matrix,
                            rect,
                            origin + (u * a.cos() + v * a.sin()) * length * 0.8,
                        )
                    })
                    .collect()
            } else {
                project(matrix, rect, origin + AXES[i] * length)
                    .map(|end| vec![center, end])
                    .unwrap_or_default()
            }
        });
        Some(Self {
            center,
            length,
            paths,
            rotate,
            clip,
            clip_axes: AXES.map(|axis| matrix * axis.extend(0.)),
            viewport: rect.size(),
        })
    }
    pub fn hit(&self, p: Pos2, allowed: [bool; 3]) -> Option<usize> {
        self.paths
            .iter()
            .enumerate()
            .filter(|(i, path)| allowed[*i] && path.len() >= 2)
            .map(|(i, path)| {
                let d = path
                    .windows(2)
                    .map(|s| segment(p, s[0], s[1]).0)
                    .fold(f32::INFINITY, f32::min);
                (i, d)
            })
            .filter(|(_, d)| *d <= 9.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0)
    }
    pub fn translation(&self, axis: usize, delta: Vec2) -> Vec3 {
        let path = &self.paths[axis];
        if path.len() != 2 {
            return Vec3::ZERO;
        }
        let v = path[1] - path[0];
        if v.length() < 4. {
            return Vec3::ZERO;
        }
        let motion = v * delta.dot(v) / v.length_sq();
        let direction = self.clip_axes[axis];
        let (start, slope, target) = if v.x.abs() > v.y.abs() {
            (
                self.clip.x,
                direction.x,
                self.clip.x / self.clip.w + 2. * motion.x / self.viewport.x,
            )
        } else {
            (
                self.clip.y,
                direction.y,
                self.clip.y / self.clip.w - 2. * motion.y / self.viewport.y,
            )
        };
        let divisor = slope - target * direction.w;
        if divisor.abs() < self.clip.w / self.length * 1e-6 {
            return Vec3::ZERO;
        }
        let distance = (target * self.clip.w - start) / divisor;
        if !distance.is_finite() || self.clip.w + distance * direction.w <= 0.01 {
            return Vec3::ZERO;
        }
        AXES[axis] * distance
    }
    pub fn angle(&self, axis: usize, p: Pos2) -> f32 {
        let path = &self.paths[axis];
        path.windows(2)
            .enumerate()
            .map(|(i, s)| {
                let (d, t) = segment(p, s[0], s[1]);
                (
                    d,
                    (i as f32 + t) * std::f32::consts::TAU / (path.len() - 1) as f32,
                )
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(0., |x| x.1)
    }
    pub fn paint(&self, painter: &egui::Painter, allowed: [bool; 3], highlight: Option<usize>) {
        for (i, path) in self.paths.iter().enumerate() {
            if !allowed[i] || path.len() < 2 {
                continue;
            }
            let color = if highlight == Some(i) {
                egui::Color32::YELLOW
            } else {
                COLORS[i]
            };
            for pair in path.windows(2) {
                painter.line_segment(
                    [pair[0], pair[1]],
                    egui::Stroke::new(7., egui::Color32::BLACK),
                );
                painter.line_segment(
                    [pair[0], pair[1]],
                    egui::Stroke::new(if highlight == Some(i) { 4. } else { 3. }, color),
                );
            }
            if !self.rotate {
                let end = *path.last().unwrap();
                let direction = (end - self.center).normalized();
                let side = egui::vec2(-direction.y, direction.x);
                let triangle = vec![
                    end + direction * 5.,
                    end - direction * 11. + side * 6.,
                    end - direction * 11. - side * 6.,
                ];
                painter.add(egui::Shape::convex_polygon(
                    triangle,
                    color,
                    egui::Stroke::new(1.5, egui::Color32::BLACK),
                ));
                painter.text(
                    end + direction * 15.,
                    egui::Align2::CENTER_CENTER,
                    ["X", "Y", "Z"][i],
                    egui::FontId::proportional(15.),
                    color,
                );
            }
        }
        painter.circle_filled(self.center, 4., egui::Color32::WHITE);
    }
}
pub fn signed_angle_delta(now: f32, before: f32) -> f32 {
    (now - before + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(distance: f32) -> Geometry {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(1000., 800.));
        let m = Mat4::perspective_rh(1., 1.25, 0.1, 10000.)
            * Mat4::look_at_rh(Vec3::new(distance, distance, distance), Vec3::ZERO, Vec3::Y);
        Geometry::new(m, rect, Vec3::ZERO, false).unwrap()
    }
    #[test]
    fn size_is_stable_and_translation_constrained() {
        let a = fixture(10.);
        let b = fixture(1000.);
        for (axis, direction) in AXES.iter().enumerate() {
            let la = (a.paths[axis][1] - a.center).length();
            let lb = (b.paths[axis][1] - b.center).length();
            assert!((la - lb).abs() < 0.05);
            let delta = a.translation(axis, (a.paths[axis][1] - a.center) * 0.5);
            assert!(delta.cross(*direction).length() < 0.0001);
            let c = a.clip + a.clip_axes[axis] * delta.dot(*direction);
            let projected = egui::pos2(
                (c.x / c.w + 1.) * a.viewport.x * 0.5,
                (1. - c.y / c.w) * a.viewport.y * 0.5,
            );
            assert!((projected - (a.center + (a.paths[axis][1] - a.center) * 0.5)).length() < 0.01);
        }
    }
    #[test]
    fn rings_colors_and_dpi_scaled_pointer_remain_consistent() {
        for size in [egui::vec2(800., 600.), egui::vec2(1600., 900.)] {
            let rect = Rect::from_min_size(egui::pos2(200., 80.), size);
            let matrix = Mat4::perspective_rh(1., size.x / size.y, 0.1, 10000.)
                * Mat4::look_at_rh(Vec3::splat(100.), Vec3::ZERO, Vec3::Y);
            let g = Geometry::new(matrix, rect, Vec3::ZERO, true).unwrap();
            for axis in 0..3 {
                assert_eq!(g.paths[axis].len(), 97);
                assert!(g.paths[axis][0].distance(g.paths[axis][96]) < 0.01);
                for dpi in [1., 1.25, 1.5, 2.] {
                    let logical = g.paths[axis][12];
                    let physical = logical.to_vec2() * dpi;
                    let pointer = Pos2::new(physical.x / dpi, physical.y / dpi);
                    let mut allowed = [false; 3];
                    allowed[axis] = true;
                    assert_eq!(g.hit(pointer, allowed), Some(axis));
                    assert!((g.angle(axis, pointer) - std::f32::consts::FRAC_PI_4).abs() < 0.001);
                }
            }
        }
        assert!(COLORS[0].r() > COLORS[0].g());
        assert!(COLORS[1].g() > COLORS[1].b());
        assert!(COLORS[2].b() > COLORS[2].r());
    }
    #[test]
    fn axis_hits_and_angle_wrap() {
        let g = fixture(50.);
        for i in 0..3 {
            let p = g.center + (g.paths[i][1] - g.center) * 0.8;
            assert_eq!(g.hit(p, [true; 3]), Some(i));
        }
        assert!((signed_angle_delta(0.1, 6.2) - 0.1831853).abs() < 0.001);
        assert_eq!(AXES[1], Vec3::Y);
    }
}
