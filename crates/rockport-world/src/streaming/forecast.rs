use super::Streaming;
use glam::{Vec2, Vec3};
use nfsmw_formats::world_visibility::Region;
use std::collections::{HashMap, HashSet};

/// Visibility polygons use the source game's horizontal XY plane.
fn xy(p: Vec3) -> Vec2 {
    Vec2::new(p.x, -p.z)
}

struct Segment {
    from: Vec2,
    delta: Vec2,
    min: Vec2,
    max: Vec2,
    start: f32,
    length: f32,
}

impl Segment {
    fn new(from: Vec3, to: Vec3, start: f32) -> Self {
        let (from, to) = (xy(from), xy(to));
        let delta = to - from;
        Self {
            from,
            delta,
            min: from.min(to),
            max: from.max(to),
            start,
            length: delta.length(),
        }
    }

    /// First crossing in metres, including narrow polygons between samples.
    fn entry(&self, region: &Region) -> Option<f32> {
        if self.min.cmpgt(region.bounds_max.into()).any()
            || self.max.cmplt(region.bounds_min.into()).any()
        {
            return None;
        }
        if region.contains(self.from.to_array()) {
            return Some(self.start);
        }
        let mut first = f32::INFINITY;
        for (a, b) in region
            .points
            .iter()
            .zip(region.points.iter().cycle().skip(1))
        {
            let edge = Vec2::from(*b) - Vec2::from(*a);
            let det = self.delta.perp_dot(edge);
            if det.abs() < f32::EPSILON {
                continue;
            }
            let offset = Vec2::from(*a) - self.from;
            let t = offset.perp_dot(edge) / det;
            let u = offset.perp_dot(self.delta) / det;
            if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                first = first.min(t);
            }
        }
        first
            .is_finite()
            .then_some(self.start + first * self.length)
    }
}

#[derive(Default)]
pub(super) struct Forecast {
    /// Disk owners for the current player and camera selectors.
    pub current: HashSet<u32>,
    pub roads: HashMap<u32, f32>,
    pub approaching: HashMap<u32, f32>,
    pub terrain: HashSet<u32>,
    /// Drawing remains per scene. Never enable a panorama from a future
    /// selector simply because it shares a disk with a stretch of road.
    pub scenes: Vec<u32>,
}

fn earliest(map: &mut HashMap<u32, f32>, id: u32, distance: f32) {
    let nearest = map.entry(id).or_insert(distance);
    *nearest = nearest.min(distance);
}

impl Streaming {
    pub(super) fn forecast(&self, position: Vec3, velocity: Vec3) -> Forecast {
        let mut out = Forecast::default();
        let Some(v) = &self.visibility else {
            return out;
        };
        let car = v.select(xy(position).into(), self.active_region);
        // A chase camera can briefly leave the authored polygons during a
        // jump or turn. Use the player's selector while it stays on the map.
        let camera = self
            .active_region
            .and_then(|id| v.regions.iter().find(|r| r.id == id))
            .or(car);
        out.scenes = camera.map(|r| r.scene_ids.clone()).unwrap_or_else(|| {
            // Native 731870 fallback outside visibility-list coverage.
            self.scene_owners
                .keys()
                .filter(|id| **id % 100 < 10)
                .copied()
                .collect()
        });
        if camera.is_some() {
            out.scenes.extend(
                self.scene_owners
                    .keys()
                    .filter(|id| (2600..2700).contains(*id)),
            );
        }
        let owners = |scene: &u32| self.scene_owners.get(scene).into_iter().flatten().copied();
        if camera.is_some() {
            out.current.extend(out.scenes.iter().flat_map(owners));
        }
        // Use the full horizontal path, independent of vertical speed on ramps.
        let motion = velocity.with_y(0.).clamp_length_max(105.) * self.horizon.clamp(2., 5.);
        let travel = Segment::new(position, position + motion, 0.);
        let sight = self.sight.with_y(0.).normalize_or_zero();
        let view = Segment::new(position, position + sight * (120. + travel.length), 0.);
        let mut path = Vec::with_capacity(self.route.len());
        let (mut from, mut start) = (position, 0.);
        for &to in self.route.iter().flatten() {
            let leg = Segment::new(from, to, start);
            // A stale route after a reset must not claim the intervening city.
            if !leg.length.is_finite() || leg.length > 150. || start > travel.length + 120. {
                break;
            }
            start += leg.length;
            from = to;
            path.push(leg);
        }
        for region in &v.regions {
            let current =
                car.is_some_and(|r| r.id == region.id) || self.active_region == Some(region.id);
            let entry = path
                .iter()
                .chain([&travel])
                .filter_map(|line| line.entry(region))
                .min_by(f32::total_cmp);
            if let Some(metres) = entry {
                for id in owners(&u32::from(region.id)) {
                    earliest(&mut out.roads, id, metres);
                }
            }
            let distance = entry
                .unwrap_or(f32::INFINITY)
                .min(view.entry(region).unwrap_or(f32::INFINITY));
            if !current && !distance.is_finite() {
                continue;
            }
            for scene in &region.scene_ids {
                if current {
                    out.current.extend(owners(scene));
                } else {
                    for id in owners(scene) {
                        earliest(&mut out.approaching, id, distance);
                    }
                }
                if self.terrain_scenes.contains(scene) {
                    out.terrain.extend(owners(scene));
                    if camera.is_some() {
                        out.scenes.push(*scene);
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_polygon_between_endpoints_uses_first_entry_in_driving_direction() {
        let region = Region {
            id: 1,
            bounds_min: [50., -11.],
            bounds_max: [52., -9.],
            points: vec![[50., -11.], [52., -11.], [52., -9.], [50., -9.]],
            scene_ids: vec![],
        };
        let from = Vec3::new(0., 0., 10.);
        let to = Vec3::new(100., 40., 10.);
        assert_eq!(Segment::new(from, to, 0.).entry(&region), Some(50.));
        assert_eq!(Segment::new(to, from, 10.).entry(&region), Some(58.));
        assert_eq!(Segment::new(-from, -to, 0.).entry(&region), None);
        assert_eq!(
            Segment::new(from.lerp(to, 0.51), to, 4.).entry(&region),
            Some(4.)
        );
    }
}
