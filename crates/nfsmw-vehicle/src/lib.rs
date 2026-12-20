//! Independent M3 dynamics with a recovered base engine torque interpolation
//! rule and explicitly provisional drivetrain/chassis integration. Collision
//! accepts original collision strips through a bounded spatial adapter.
use glam::Vec3;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub mod dynamic_props;
pub mod native;
pub mod native_aero;
pub mod native_automatic;
pub mod native_controls;
pub mod native_crank;
pub mod native_diagnostics;
pub mod native_differential;
pub mod native_force_path;
pub mod native_ground;
pub mod native_input;
pub mod native_launch;
pub mod native_manual;
pub mod native_playable;
pub mod native_powertrain;
pub mod native_prop_release;
pub mod native_rigidbody;
pub mod native_rpm_display;
pub mod native_steering;
pub mod native_suspension;
pub mod native_tire;
pub mod native_tire_inputs;
pub mod performance;
pub mod profile;
pub mod static_collision;

pub const FIXED_DT: f32 = 1.0 / 120.0;
const CELL: f32 = 8.0;
const HALF_WHEELBASE: f32 = 1.365;
const HALF_TRACK: f32 = 0.79;
const BODY_RADIUS: f32 = 0.82;

#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub a: Vec3,
    pub b: Vec3,
    pub c: Vec3,
}
impl Triangle {
    pub fn new(a: Vec3, b: Vec3, c: Vec3) -> Self {
        Self { a, b, c }
    }
    fn normal(self) -> Vec3 {
        (self.b - self.a).cross(self.c - self.a).normalize_or_zero()
    }
    /// Interpolate Y at the sample's XZ, returning None outside the triangle.
    pub fn height(self, p: Vec3) -> Option<f32> {
        let a = self.a.xz();
        let b = self.b.xz();
        let c = self.c.xz();
        let v0 = b - a;
        let v1 = c - a;
        let v2 = p.xz() - a;
        let den = v0.perp_dot(v1);
        if den.abs() < 1e-7 {
            return None;
        }
        let u = v2.perp_dot(v1) / den;
        let v = v0.perp_dot(v2) / den;
        if u >= -1e-5 && v >= -1e-5 && u + v <= 1.00001 {
            Some(self.a.y + u * (self.b.y - self.a.y) + v * (self.c.y - self.a.y))
        } else {
            None
        }
    }
}
use glam::Vec3Swizzles;

/// Spatially indexed real scene triangles. Invalid/degenerate triangles are rejected.
pub struct CollisionWorld {
    triangles: Vec<Triangle>,
    cells: HashMap<(i32, i32), Vec<usize>>,
    support_count: usize,
    movable_obstacles: Vec<bool>,
    sectors: Vec<Arc<CollisionWorld>>,
    support_materials: Vec<Option<native_ground::SurfaceProfile>>,
    residency: Option<(Vec3, Vec3)>,
    original_support: bool,
    static_geometry: Vec<static_collision::CollisionTriangle>,
    static_cells: HashMap<(i32, i32), Vec<usize>>,
}
impl CollisionWorld {
    /// Independent physical geometry: visual camera obstructions never enter this index.
    pub fn set_static_geometry(
        &mut self,
        triangles: Vec<static_collision::CollisionTriangle>,
    ) -> Result<(), String> {
        let mut cells: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (i, item) in triangles.iter().enumerate() {
            let t = item.triangle;
            if !t.a.is_finite() || !t.b.is_finite() || !t.c.is_finite() {
                return Err("nonfinite static triangle".into());
            }
            let (x0, z0) = cell(t.a.min(t.b).min(t.c));
            let (x1, z1) = cell(t.a.max(t.b).max(t.c));
            if (i64::from(x1) - i64::from(x0) + 1)
                .checked_mul(i64::from(z1) - i64::from(z0) + 1)
                .is_none_or(|n| n > 100_000)
            {
                return Err("static triangle spans excessive grid cells".into());
            }
            if t.normal() == Vec3::ZERO {
                continue;
            }
            for x in x0..=x1 {
                for z in z0..=z1 {
                    cells.entry((x, z)).or_default().push(i);
                }
            }
        }
        self.static_geometry = triangles;
        self.static_cells = cells;
        Ok(())
    }

    /// Swept 3D bounds query over resident immutable sector grids. Geometry may
    /// extend beyond the sector's visual residency bounds. Exact shared faces
    /// are emitted once, with deterministic first-owner provenance.
    pub fn static_triangles_near(
        &self,
        min: Vec3,
        max: Vec3,
    ) -> Vec<static_collision::CollisionTriangle> {
        if !min.is_finite() || !max.is_finite() || min.cmpgt(max).any() {
            return Vec::new();
        }
        let mut out = Vec::new();
        self.collect_static(min, max, &mut out);
        let mut seen = HashSet::new();
        out.retain(|item| {
            let t = item.triangle;
            let mut key = [
                t.a.to_array().map(f32::to_bits),
                t.b.to_array().map(f32::to_bits),
                t.c.to_array().map(f32::to_bits),
            ];
            key.sort_unstable();
            // A referenced strip is a solid authored collider, even if an
            // original terrain strip has the same vertices.
            let wall = item.triangle_id & 0x8000_0000 != 0;
            seen.insert((wall, !wall && item.owner.is_some(), key))
        });
        out
    }
    fn collect_static(
        &self,
        min: Vec3,
        max: Vec3,
        out: &mut Vec<static_collision::CollisionTriangle>,
    ) {
        for sector in &self.sectors {
            sector.collect_static(min, max, out);
        }
        let (x0, z0) = cell(min);
        let (x1, z1) = cell(max);
        let mut indices: Vec<usize> = Vec::new();
        let ids = if (x0, z0) == (x1, z1) {
            self.static_cells.get(&(x0, z0)).map_or(&[][..], Vec::as_slice)
        } else {
            // Very large debug queries iterate occupied cells.
            if (i64::from(x1) - i64::from(x0) + 1)
                .checked_mul(i64::from(z1) - i64::from(z0) + 1)
                .is_none_or(|n| n > 4096)
            {
                for (&(x, z), values) in &self.static_cells {
                    if x >= x0 && x <= x1 && z >= z0 && z <= z1 {
                        indices.extend_from_slice(values);
                    }
                }
            } else {
                for x in x0..=x1 {
                    for z in z0..=z1 {
                        if let Some(values) = self.static_cells.get(&(x, z)) {
                            indices.extend_from_slice(values);
                        }
                    }
                }
            }
            indices.sort_unstable();
            indices.dedup();
            &indices
        };
        for &i in ids {
            let item = &self.static_geometry[i];
            let t = item.triangle;
            if t.a.min(t.b).min(t.c).cmple(max).all() && t.a.max(t.b).max(t.c).cmpge(min).all() {
                out.push(*item);
            }
        }
    }
    /// Cheap resident-sector view over immutable, already indexed collision worlds.
    /// Supply sectors in the same deterministic order as the former concatenation;
    /// equal-height ground contacts retain the last sector's contact.
    pub fn from_sectors(sectors: Vec<Arc<CollisionWorld>>) -> Result<Self, String> {
        if sectors.is_empty() {
            return Err("empty collision world".into());
        }
        Ok(Self {
            triangles: Vec::new(),
            cells: HashMap::new(),
            support_count: 0,
            movable_obstacles: Vec::new(),
            sectors,
            support_materials: Vec::new(),
            residency: None,
            original_support: false,
            static_geometry: Vec::new(),
            static_cells: HashMap::new(),
        })
    }
    pub fn new(triangles: Vec<Triangle>) -> Result<Self, String> {
        let support_count = triangles.len();
        Self::build(triangles, support_count)
    }
    /// Support is explicitly road/terrain only; obstacle faces cannot become ground.
    pub fn from_surfaces(
        mut support: Vec<Triangle>,
        obstacles: Vec<Triangle>,
    ) -> Result<Self, String> {
        let support_count = support.len();
        support.extend(obstacles);
        Self::build(support, support_count)
    }
    fn build(triangles: Vec<Triangle>, support_count: usize) -> Result<Self, String> {
        let _profile = profile::Timer::new(profile::Stage::GridBuild);
        let mut cells: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (i, t) in triangles.iter().enumerate() {
            if !t.a.is_finite() || !t.b.is_finite() || !t.c.is_finite() {
                return Err("non-finite collision triangle".into());
            }
            if t.normal() == Vec3::ZERO {
                continue;
            }
            let lo = t.a.min(t.b).min(t.c);
            let hi = t.a.max(t.b).max(t.c);
            let (x0, z0) = cell(lo);
            let (x1, z1) = cell(hi);
            let span = (x1 as i64 - x0 as i64 + 1).checked_mul(z1 as i64 - z0 as i64 + 1);
            if span.is_none_or(|n| n > 100_000) {
                return Err("collision triangle spans excessive grid cells".into());
            }
            for x in x0..=x1 {
                for z in z0..=z1 {
                    cells.entry((x, z)).or_default().push(i);
                }
            }
        }
        if cells.is_empty() {
            return Err("empty collision world".into());
        }
        profile::grid(triangles.len(), cells.len());
        Ok(Self {
            triangles,
            cells,
            support_count,
            movable_obstacles: Vec::new(),
            sectors: Vec::new(),
            support_materials: vec![None; support_count],
            residency: None,
            original_support: false,
            static_geometry: Vec::new(),
            static_cells: HashMap::new(),
        })
    }
    /// Original collision triangles with independently recovered material profiles.
    /// Spatial indexing remains a host adapter, not the native CGrd traversal.
    pub fn from_collision_surfaces(
        support: Vec<(Triangle, Option<native_ground::SurfaceProfile>)>,
        obstacles: Vec<Triangle>,
    ) -> Result<Self, String> {
        let (triangles, materials): (Vec<_>, Vec<_>) = support.into_iter().unzip();
        let mut world = Self::from_surfaces(triangles, obstacles)?;
        world.support_materials = materials;
        world.original_support = true;
        Ok(world)
    }
    /// No published sector: no geometry and no residency. This explicit streaming
    /// state prevents stale contacts while replacement GPU uploads are pending.
    pub fn unloaded() -> Self {
        Self {
            triangles: Vec::new(),
            cells: HashMap::new(),
            support_count: 0,
            movable_obstacles: Vec::new(),
            sectors: Vec::new(),
            support_materials: Vec::new(),
            residency: None,
            original_support: true,
            static_geometry: Vec::new(),
            static_cells: HashMap::new(),
        }
    }
    /// A valid visual-only sector has residency but contributes no surfaces.
    /// Empty scenery must never acquire a synthetic ground plane.
    pub fn empty_resident_sector(min: Vec3, max: Vec3) -> Result<Self, String> {
        let mut world = Self::unloaded();
        world.set_residency_bounds(min, max)?;
        Ok(world)
    }
    /// Existing sector bounds define residency independently of wheel support.
    /// No height constraint: airborne motion stays inside the same XZ geography.
    pub fn set_residency_bounds(&mut self, min: Vec3, max: Vec3) -> Result<(), String> {
        if !min.is_finite() || !max.is_finite() || min.x > max.x || min.z > max.z {
            return Err("invalid collision residency bounds".into());
        }
        self.residency = Some((min, max));
        Ok(())
    }
    pub fn resident_at(&self, point: Vec3) -> bool {
        if !self.sectors.is_empty() {
            return self.sectors.iter().any(|s| s.resident_at(point));
        }
        if let Some((min, max)) = self.residency {
            return point.x >= min.x && point.x <= max.x && point.z >= min.z && point.z <= max.z;
        }
        // Synthetic/legacy callers retain their supplied support footprint,
        // but vertical separation never makes resident geometry disappear.
        self.ground_height(point, f32::MAX, f32::MAX).is_some()
    }
    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
            + self
                .sectors
                .iter()
                .map(|s| s.triangle_count())
                .sum::<usize>()
    }
    /// One flag per visual obstacle, in the order passed to from_collision_surfaces.
    /// Dynamic placements retain their original triangles for other visibility queries.
    pub fn set_movable_obstacles(&mut self, movable: Vec<bool>) {
        assert_eq!(movable.len(), self.triangles.len() - self.support_count);
        self.movable_obstacles = movable;
    }

    /// Fraction of the chase boom that fits, including clearance around the lens.
    pub fn camera_fraction(&self, start: Vec3, end: Vec3, radius: f32) -> f32 {
        if !self.sectors.is_empty() {
            return self.sectors.iter()
                .map(|sector| sector.camera_fraction(start, end, radius))
                .fold(1., f32::min);
        }
        let delta = end - start;
        if !delta.is_finite() || !radius.is_finite() || radius <= 0. {
            return 1.;
        }
        let min = start.min(end) - radius;
        let max = start.max(end) + radius;
        let mut fraction = 1.0_f32;
        let mut check = |t: Triangle| {
            if t.a.min(t.b).min(t.c).cmple(max).all() && t.a.max(t.b).max(t.c).cmpge(min).all() {
                if let Some(hit) = static_collision::sphere_sweep(start, radius, delta, t) {
                    fraction = fraction.min(hit.fraction);
                }
            }
        };
        let padding = f64::from(radius) + 0.01;
        for &i in Self::segment_candidates(&self.cells, start, end, padding).iter() {
            if self.original_support && i < self.support_count {
                continue;
            }
            if i >= self.support_count && self.movable_obstacles.get(i - self.support_count) == Some(&true) {
                continue;
            }
            check(self.triangles[i]);
        }
        // A wall may have a collision rectangle before its visual sector is ready.
        for &i in Self::segment_candidates(&self.static_cells, start, end, padding).iter() {
            let face = &self.static_geometry[i];
            if face.triangle_id & 0x8000_0000 != 0 {
                check(face.triangle);
            }
        }
        fraction
    }

    /// Nearest segment obstruction, using the existing spatial grid rather than
    /// scanning every resident sector for each chase-camera update.
    pub fn segment_hit(&self, start: Vec3, end: Vec3, min_distance: f32) -> Option<f32> {
        self.segment_surface(start, end, min_distance, false)
            .map(|(d, _)| d)
    }

    /// Mode-2 AI ray at 0x7732b0 checks finite wall rectangles and returns
    /// a horizontal normal facing the ray origin.
    pub fn wall_segment_hit(&self, start: Vec3, end: Vec3) -> Option<(f32, Vec3)> {
        let (distance, triangle) = self.segment_surface(start, end, 0., true)?;
        let normal = triangle.normal().with_y(0.).try_normalize()?;
        let facing = if normal.dot(end - start) > 0. { -normal } else { normal };
        Some((distance, facing))
    }

    fn segment_surface(
        &self,
        start: Vec3,
        end: Vec3,
        min_distance: f32,
        walls_only: bool,
    ) -> Option<(f32, &Triangle)> {
        let _profile = profile::Timer::new(profile::Stage::Segment);
        if !self.sectors.is_empty() {
            return self
                .sectors
                .iter()
                .filter_map(|sector| sector.segment_surface(start, end, min_distance, walls_only))
                .min_by(|a, b| a.0.total_cmp(&b.0));
        }
        let delta = end - start;
        let length = delta.length();
        if !length.is_finite() || length < 0.001 {
            return None;
        }
        let direction = delta / length;
        let mut nearest = length;
        let mut found = None;
        let use_static = walls_only && (self.original_support || !self.static_geometry.is_empty());
        let cells = if use_static { &self.static_cells } else { &self.cells };
        for &i in Self::segment_candidates(cells, start, end, 0.01).iter() {
            let t = if use_static {
                let collider = &self.static_geometry[i];
                // Installed collision data marks the two faces of every wall
                // rectangle with bit 31. The remaining faces are strip data.
                if self.original_support && collider.triangle_id & 0x8000_0000 == 0 {
                    continue;
                }
                &collider.triangle
            } else {
                if self.original_support && i < self.support_count {
                    continue;
                }
                &self.triangles[i]
            };
            if walls_only && !self.original_support && t.normal().y.abs() > 1e-4 {
                continue;
            }
            let e1 = t.b - t.a;
            let e2 = t.c - t.a;
            let p = direction.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1e-6 {
                continue;
            }
            let inv = det.recip();
            let v = start - t.a;
            let u = v.dot(p) * inv;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            let q = v.cross(e1);
            let w = direction.dot(q) * inv;
            if w < 0. || u + w > 1. {
                continue;
            }
            let d = e2.dot(q) * inv;
            if d > min_distance && d < nearest {
                nearest = d;
                found = Some(t);
            }
        }
        found.map(|triangle| (nearest, triangle))
    }
    fn segment_candidates(
        cells: &HashMap<(i32, i32), Vec<usize>>,
        start: Vec3,
        end: Vec3,
        padding: f64,
    ) -> Cow<'_, [usize]> {
        let _profile = profile::Timer::new(profile::Stage::Nearby);
        // Overlap adjacent cells at grid boundaries and at corner crossings.
        let (x0, z0) = cell(start.min(end) - Vec3::splat(padding as f32));
        let (x1, z1) = cell(start.max(end) + Vec3::splat(padding as f32));
        if (x0, z0) == (x1, z1) {
            let ids = cells.get(&(x0, z0)).map_or(&[][..], Vec::as_slice);
            profile::lookup(1, ids.len() as u64, ids.len() as u64);
            return Cow::Borrowed(ids);
        }
        let (start, end) = if start.x > end.x { (end, start) } else { (start, end) };
        let dx = f64::from(end.x) - f64::from(start.x);
        let dz = f64::from(end.z) - f64::from(start.z);
        let start_z = f64::from(start.z);
        let width = f64::from(CELL);
        let mut ids = Vec::new();
        let mut visited = 0;
        for x in x0..=x1 {
            let (lo, hi) = if dx == 0. {
                (z0, z1)
            } else {
                let left = f64::from(x) * width - f64::from(start.x);
                let a = start_z + dz * ((left - padding) / dx).clamp(0., 1.);
                let b = start_z + dz * ((left + width + padding) / dx).clamp(0., 1.);
                (
                    ((a.min(b) - padding) / width).floor() as i32,
                    ((a.max(b) + padding) / width).floor() as i32,
                )
            };
            for z in lo..=hi {
                if let Some(indices) = cells.get(&(x, z)) {
                    ids.extend_from_slice(indices);
                }
            }
            visited += (i64::from(hi) - i64::from(lo) + 1) as u64;
        }
        let references = ids.len() as u64;
        ids.sort_unstable();
        ids.dedup();
        profile::lookup(visited, references, ids.len() as u64);
        Cow::Owned(ids)
    }
    fn nearby(&self, p: Vec3, r: f32) -> Cow<'_, [usize]> {
        let _profile = profile::Timer::new(profile::Stage::Nearby);
        let (x0, z0) = cell(p - Vec3::splat(r));
        let (x1, z1) = cell(p + Vec3::splat(r));
        // build() inserts triangle indices in order, once per covered cell.
        // Wheel and ground probes normally touch just one such list.
        if (x0, z0) == (x1, z1) {
            let ids = self.cells.get(&(x0, z0)).map_or(&[][..], Vec::as_slice);
            profile::lookup(1, ids.len() as u64, ids.len() as u64);
            return Cow::Borrowed(ids);
        }
        let mut ids = HashSet::new();
        let mut references = 0;
        for x in x0..=x1 {
            for z in z0..=z1 {
                if let Some(v) = self.cells.get(&(x, z)) {
                    if profile::enabled() {
                        references += v.len() as u64;
                    }
                    ids.extend(v.iter().copied());
                }
            }
        }
        // Deterministic contact order despite HashMap random seeding.
        let mut out: Vec<_> = ids.into_iter().collect();
        out.sort_unstable();
        profile::lookup(
            (x1 as i64 - x0 as i64 + 1).max(0) as u64 * (z1 as i64 - z0 as i64 + 1).max(0) as u64,
            references,
            out.len() as u64,
        );
        Cow::Owned(out)
    }
    /// Highest surface in the permitted vertical interval. Triangle winding is ignored.
    pub fn ground_height(&self, p: Vec3, max_up: f32, max_down: f32) -> Option<f32> {
        self.select_ground(p, max_up, max_down).map(|hit| hit.0)
    }
    /// Height at the query's XZ and the upward unit normal of the same surface.
    /// The contact's stored point is a triangle vertex, not the vertical hit.
    pub fn ground_height_and_normal(
        &self,
        p: Vec3,
        max_up: f32,
        max_down: f32,
    ) -> Option<(f32, Vec3)> {
        self.select_ground(p, max_up, max_down)
            .map(|(height, hit, _)| (height, Vec3::from(hit.normal).normalize()))
    }
    /// Existing render-triangle selection, now retaining its point and normal
    /// for the native contact-plane adapter. This is not native spatial lookup.
    pub fn ground_contact(
        &self,
        p: Vec3,
        max_up: f32,
        max_down: f32,
    ) -> Option<native_suspension::ContactHit> {
        self.select_ground(p, max_up, max_down).map(|hit| hit.1)
    }
    pub fn ground_contact_with_surface(
        &self,
        p: Vec3,
        max_up: f32,
        max_down: f32,
    ) -> Option<(
        native_suspension::ContactHit,
        Option<native_ground::SurfaceProfile>,
    )> {
        self.select_ground(p, max_up, max_down)
            .map(|hit| (hit.1, hit.2))
    }
    fn select_ground(
        &self,
        p: Vec3,
        max_up: f32,
        max_down: f32,
    ) -> Option<(
        f32,
        native_suspension::ContactHit,
        Option<native_ground::SurfaceProfile>,
    )> {
        let _profile = profile::Timer::new(profile::Stage::Ground);
        if !self.sectors.is_empty() {
            return self
                .sectors
                .iter()
                .filter_map(|sector| sector.select_ground(p, max_up, max_down))
                .max_by(|a, b| a.0.total_cmp(&b.0));
        }
        self.nearby(p, 0.001)
            .iter()
            .filter_map(|&i| {
                if i >= self.support_count {
                    return None;
                }
                let t = self.triangles[i];
                let y = t.height(p)?;
                (y <= p.y + max_up
                    && y >= p.y - max_down
                    && t.normal().y.abs() >= if self.original_support { 1e-6 } else { 0.6 })
                    .then_some((y, i))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(y, i)| {
                let t = self.triangles[i];
                (
                    y,
                    native_suspension::ContactHit {
                        // 789cc0 evaluates the selected triangle's first vertex
                        // against the query origin, using the capped native normal.
                        point: t.a.to_array(),
                        normal: native_suspension::original_triangle_normal([
                            t.a.to_array(),
                            t.b.to_array(),
                            t.c.to_array(),
                        ]),
                    },
                    self.support_materials[i],
                )
            })
    }
    fn wheel_ground(&self, p: Vec3, yaw: f32, config: &Config) -> Option<[f32; 4]> {
        let f = forward(yaw);
        let r = right(yaw);
        let probes = config.wheel_offsets.map(|v| p + r * v.x - f * v.z);
        let mut h = [0.; 4];
        for (i, q) in probes.into_iter().enumerate() {
            h[i] = self.ground_height(q, 0.7, 1.5)?;
        }
        Some(h)
    }
    fn body_hit(&self, p: Vec3, yaw: f32) -> bool {
        let _profile = profile::Timer::new(profile::Stage::Body);
        // Original-world bodies use the M6.2 resource index after native body
        // initialization. Visual camera triangles cannot reject their spawn.
        if self.original_support {
            return false;
        }
        if !self.sectors.is_empty() {
            return self.sectors.iter().any(|sector| sector.body_hit(p, yaw));
        }
        for along in [-1.25, 0., 1.25] {
            let center = p + forward(yaw) * along + Vec3::Y * 0.85;
            for &i in self.nearby(center, BODY_RADIUS).iter() {
                // This legacy chassis obstacle adapter is separate from the
                // recovered wheel surfaces; native convex response is unresolved.
                let t = self.triangles[i];
                if t.normal().y.abs() >= 0.6 {
                    continue;
                }
                let contact = closest_point(t, center);
                // Low curb faces are crossed by the wheel support probes. Treating
                // them as full body walls traps the car on the asphalt. Keep tall
                // walls solid; this clearance is provisional, not native physics.
                if contact.y <= p.y + 0.35 {
                    continue;
                }
                if contact.distance_squared(center) < BODY_RADIUS * BODY_RADIUS {
                    return true;
                }
            }
        }
        false
    }
}
fn cell(p: Vec3) -> (i32, i32) {
    ((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32)
}

#[cfg(test)]
mod static_index_tests {
    use super::*;

    #[test]
    #[ignore = "release-mode timing benchmark"]
    fn resident_ground_query_cost() {
        let triangles = (0..64)
            .map(|i| {
                let x = (i % 8) as f32;
                let z = (i / 8) as f32;
                Triangle::new(
                    Vec3::new(x, 0., z),
                    Vec3::new(x, 0., z + 1.),
                    Vec3::new(x + 1., 0., z),
                )
            })
            .collect();
        let world = CollisionWorld::new(triangles).unwrap();
        let mut samples = Vec::new();
        for iteration in 0..2200 {
            let start = std::time::Instant::now();
            for i in 0..64 {
                let p = Vec3::new((i % 8) as f32 + 0.25, 1., (i / 8) as f32 + 0.25);
                assert_eq!(
                    world.ground_height(std::hint::black_box(p), 1., 2.),
                    Some(0.)
                );
            }
            if iteration >= 200 {
                samples.push(start.elapsed().as_nanos());
            }
        }
        samples.sort_unstable();
        eprintln!(
            "64 ground queries: p50={} p95={} p99={} ns",
            samples[999], samples[1899], samples[1979]
        );
    }
    fn resource() -> static_collision::CollisionTriangle {
        static_collision::CollisionTriangle {
            triangle: Triangle::new(
                Vec3::new(7., 0., 0.),
                Vec3::new(9., 4., 0.),
                Vec3::new(9., 0., 0.),
            ),
            sector: 1,
            resource: 2,
            triangle_id: 3,
            material: 4,
            owner: None,
        }
    }
    #[test]
    fn boundary_spanning_geometry_is_deduplicated_and_height_bounded() {
        let mut sector =
            CollisionWorld::empty_resident_sector(Vec3::splat(-1.), Vec3::splat(1.)).unwrap();
        sector.set_static_geometry(vec![resource()]).unwrap();
        let sector = Arc::new(sector);
        let world = CollisionWorld::from_sectors(vec![sector.clone(), sector]).unwrap();
        assert_eq!(
            world
                .static_triangles_near(Vec3::new(8., 1., -1.), Vec3::new(10., 3., 1.))
                .len(),
            1
        );
        assert!(world
            .static_triangles_near(Vec3::new(8., 10., -1.), Vec3::new(10., 13., 1.))
            .is_empty());
        assert!(!world.resident_at(Vec3::new(8., 1., 0.)));
        assert!(CollisionWorld::unloaded()
            .static_triangles_near(Vec3::splat(-100.), Vec3::splat(100.))
            .is_empty());
    }
    #[test]
    fn visual_camera_triangles_never_become_static_body_candidates() {
        let world = CollisionWorld::new(vec![resource().triangle]).unwrap();
        assert_eq!(world.triangle_count(), 1);
        assert!(world
            .static_triangles_near(Vec3::splat(-100.), Vec3::splat(100.))
            .is_empty());
    }
    #[test]
    fn coincident_wall_and_strip_keep_distinct_shape_policies() {
        let strip = resource();
        let mut wall = strip;
        wall.triangle_id |= 0x8000_0000;
        let mut world = CollisionWorld::unloaded();
        world.set_static_geometry(vec![strip, wall, wall]).unwrap();
        let faces = world.static_triangles_near(Vec3::splat(-20.), Vec3::splat(20.));
        assert_eq!(faces.len(), 2);
        assert_eq!(faces[0].triangle_id & 0x8000_0000, 0);
        assert_ne!(faces[1].triangle_id & 0x8000_0000, 0);
    }
    #[test]
    fn extreme_finite_bounds_do_not_overflow_grid_span() {
        let mut world = CollisionWorld::unloaded();
        world.set_static_geometry(vec![resource()]).unwrap();
        assert_eq!(
            world
                .static_triangles_near(Vec3::splat(-f32::MAX), Vec3::splat(f32::MAX))
                .len(),
            1
        );
        let mut invalid = resource();
        invalid.triangle = Triangle::new(
            Vec3::new(-f32::MAX, 0., -f32::MAX),
            Vec3::new(f32::MAX, 0., -f32::MAX),
            Vec3::new(0., 1., f32::MAX),
        );
        assert!(world.set_static_geometry(vec![invalid]).is_err());
    }
}
pub fn forward(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0., -yaw.cos())
}
pub fn right(yaw: f32) -> Vec3 {
    Vec3::new(yaw.cos(), 0., -yaw.sin())
}

/// Defaults are provisional scale assumptions, not extracted handling parameters.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// Front-left, front-right, rear-left, rear-right in local Y-up / -Z forward.
    pub wheel_offsets: [Vec3; 4],
    pub wheel_radius: f32,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            wheel_offsets: [
                Vec3::new(-HALF_TRACK, 0., -HALF_WHEELBASE),
                Vec3::new(HALF_TRACK, 0., -HALF_WHEELBASE),
                Vec3::new(-HALF_TRACK, 0., HALF_WHEELBASE),
                Vec3::new(HALF_TRACK, 0., HALF_WHEELBASE),
            ],
            wheel_radius: 0.34,
        }
    }
}
impl Config {
    fn wheelbase(self) -> f32 {
        ((self.wheel_offsets[2].z + self.wheel_offsets[3].z
            - self.wheel_offsets[0].z
            - self.wheel_offsets[1].z)
            * 0.5)
            .abs()
            .max(0.1)
    }
    fn track(self) -> f32 {
        ((self.wheel_offsets[1].x + self.wheel_offsets[3].x
            - self.wheel_offsets[0].x
            - self.wheel_offsets[2].x)
            * 0.5)
            .abs()
            .max(0.1)
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    /// Signed accelerator: positive forward, negative reverse.
    pub throttle: f32,
    pub brake: f32,
    /// Positive is left. Values are clamped to [-1,1].
    pub steer: f32,
    pub handbrake: bool,
    pub nitrous: bool,
}
/// Original asset curve/ratios with explicit provisional drivetrain tuning.
#[derive(Clone, Debug)]
pub struct PowertrainConfig {
    pub torque_lb_ft: [f32; 9],
    pub rpm_min: f32,
    /// Endpoint of the nine evenly spaced samples (not the limiter).
    pub rpm_max: f32,
    pub rpm_limit: f32,
    pub forward_gears: Vec<f32>,
    pub reverse_ratio: f32,
    pub final_drive: f32,
    /// Original racer pvehicle+0x38; custom callers must provide their mass.
    pub mass_kg: f32,
    /// Provisional drivetrain loss factor, not a recovered attribute.
    pub efficiency: f32,
}
impl PowertrainConfig {
    fn validate(&self) -> Result<(), String> {
        if !self.rpm_min.is_finite()
            || !self.rpm_max.is_finite()
            || !self.rpm_limit.is_finite()
            || self.rpm_min <= 0.
            || self.rpm_max <= self.rpm_min
            || self.rpm_limit < self.rpm_min
            || self.rpm_limit > self.rpm_max
            || self.torque_lb_ft.iter().any(|x| !x.is_finite() || *x < 0.)
            || self.forward_gears.is_empty()
            || self.forward_gears.len() > 12
            || self
                .forward_gears
                .iter()
                .any(|x| !x.is_finite() || *x <= 0.)
            || !self.reverse_ratio.is_finite()
            || self.reverse_ratio <= 0.
            || !self.final_drive.is_finite()
            || self.final_drive <= 0.
            || !self.mass_kg.is_finite()
            || self.mass_kg <= 0.
            || !self.efficiency.is_finite()
            || self.efficiency <= 0.
            || self.efficiency > 1.
        {
            return Err("invalid powertrain configuration".into());
        }
        Ok(())
    }
    /// Native base-curve rule: 0x672fe0 clamps to rpm_limit, but spaces the
    /// samples using rpm_max; getter 0x691d40 multiplies lb-ft by 1.3558.
    pub fn torque_nm_at(&self, rpm: f32) -> f32 {
        let rpm = if rpm.is_finite() {
            rpm.clamp(self.rpm_min, self.rpm_limit)
        } else {
            self.rpm_min
        };
        let u = (rpm - self.rpm_min) / (self.rpm_max - self.rpm_min) * 8.;
        let i = (u.floor() as usize).min(8);
        let j = (i + 1).min(8);
        (self.torque_lb_ft[i] + (self.torque_lb_ft[j] - self.torque_lb_ft[i]) * (u - i as f32))
            * 1.3558
    }
    fn acceleration(
        &self,
        s: &mut State,
        throttle: f32,
        wheel_radius: f32,
        dynamics: Option<&native_powertrain::PowertrainDynamicsConfig>,
    ) -> f32 {
        let torque = self.wheel_torque_nm(s, throttle, wheel_radius, dynamics);
        (torque / wheel_radius / self.mass_kg).clamp(-9.5, 9.5)
    }
    fn wheel_torque_nm(
        &self,
        s: &mut State,
        throttle: f32,
        wheel_radius: f32,
        dynamics: Option<&native_powertrain::PowertrainDynamicsConfig>,
    ) -> f32 {
        // RPM-to-road-speed coupling, launch RPM, automatic shifting and grip
        // cap are independent provisional policies, not recovered native logic.
        let reverse = s.speed < -0.1 || (s.speed <= 0.1 && throttle < 0.);
        let wheel_rpm = s.speed.abs() / wheel_radius * 60. / std::f32::consts::TAU;
        let ratio = if reverse {
            s.gear = -1;
            self.reverse_ratio
        } else {
            let mut gear = (s.gear.max(1) as usize - 1).min(self.forward_gears.len() - 1);
            let rpm = wheel_rpm * self.final_drive * self.forward_gears[gear];
            if rpm > self.rpm_limit * 0.94 && gear + 1 < self.forward_gears.len() {
                gear += 1;
            } else if rpm < self.rpm_limit * 0.34 && gear > 0 {
                gear -= 1;
            }
            s.gear = gear as i32 + 1;
            self.forward_gears[gear]
        };
        let coupled_rpm = wheel_rpm * self.final_drive * ratio;
        let launch_rpm = self.rpm_min + throttle.abs() * 2000.;
        s.engine_rpm = coupled_rpm
            .max(launch_rpm)
            .clamp(self.rpm_min, self.rpm_limit);
        let cut = if coupled_rpm > self.rpm_limit { 0. } else { 1. };
        let positive_torque = self.torque_nm_at(s.engine_rpm);
        let torque = if let Some(dynamics) = dynamics {
            // Verified ordinary EngineRacer blend (0x6afadd..0x6afb07).
            // RPM coupling, shifts and road-force adapter remain provisional.
            let drag = dynamics
                .engine_drag_nm(positive_torque, s.engine_rpm)
                .expect("validated engine drag configuration");
            let magnitude = positive_torque * throttle.abs() + drag * (1. - throttle.abs());
            // Recovered low-gear open-clutch predicate, 0x6af91d..0x6af98f.
            // The complete timed clutch/wheel coupling is still a separate gate.
            let open_threshold = self.rpm_min + if reverse { 2400. } else { 800. };
            let low_gear = reverse || s.gear == 1;
            if low_gear
                && s.engine_rpm <= open_threshold
                && coupled_rpm <= open_threshold
                && throttle.abs() < 0.1
            {
                0.
            } else {
                magnitude * if reverse { -1. } else { 1. }
            }
        } else {
            positive_torque * throttle
        };
        torque * ratio * self.final_drive * self.efficiency * cut
    }
}
#[derive(Clone, Copy, Debug)]
pub struct State {
    /// Ground-plane origin between axles; the render model must be placed accordingly.
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    /// Signed longitudinal velocity in world units per second.
    pub speed: f32,
    /// Force-path world velocity; legacy mode derives it from scalar speed.
    pub velocity: Vec3,
    pub angular_velocity: Vec3,
    pub steering_angle: f32,
    /// Front-left / front-right direction angles; split only when configured.
    pub front_steering: [f32; 2],
    pub wheel_rotation: f32,
    /// Front-left, front-right, rear-left, rear-right.
    pub wheel_rotations: [f32; 4],
    pub engine_rpm: f32,
    /// -1 reverse, 1..N forward. Zero means unconfigured provisional drivetrain.
    pub gear: i32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Telemetry {
    pub grounded: bool,
    pub collided: bool,
    pub boundary_blocked: bool,
}
pub struct Vehicle {
    pub state: State,
    pub telemetry: Telemetry,
    pub config: Config,
    powertrain: Option<PowertrainConfig>,
    powertrain_dynamics: Option<native_powertrain::PowertrainDynamicsConfig>,
    steering_dimensions: Option<(f32, f32)>,
    native_handling: Option<native_playable::NativePlayable>,
    native_spawn: Option<native_playable::NativePlayable>,
    spawn: State,
}
impl Vehicle {
    pub fn spawn(world: &CollisionWorld, position: Vec3, yaw: f32) -> Result<Self, String> {
        Self::spawn_with_config(world, position, yaw, Config::default())
    }
    pub fn spawn_with_config(
        world: &CollisionWorld,
        position: Vec3,
        yaw: f32,
        config: Config,
    ) -> Result<Self, String> {
        if config.wheel_offsets.iter().any(|v| !v.is_finite())
            || !config.wheel_radius.is_finite()
            || config.wheel_radius <= 0.
        {
            return Err("invalid vehicle configuration".into());
        }
        if !position.is_finite() || !yaw.is_finite() {
            return Err("invalid spawn pose".into());
        }
        let y = world
            .ground_height(position, 2., 30.)
            .ok_or("spawn has no ground")?;
        let mut position = position;
        position.y = y;
        let h = world
            .wheel_ground(position, yaw, &config)
            .ok_or("spawn requires four supported wheels")?;
        position.y = h.iter().sum::<f32>() / 4.;
        if world.body_hit(position, yaw) {
            return Err("spawn overlaps scene obstacle".into());
        }
        let state = State {
            position,
            yaw,
            pitch: 0.,
            roll: 0.,
            speed: 0.,
            velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            steering_angle: 0.,
            front_steering: [0.; 2],
            wheel_rotation: 0.,
            wheel_rotations: [0.; 4],
            engine_rpm: 0.,
            gear: 0,
        };
        Ok(Self {
            state,
            spawn: state,
            config,
            powertrain: None,
            powertrain_dynamics: None,
            steering_dimensions: None,
            native_handling: None,
            native_spawn: None,
            telemetry: Telemetry {
                grounded: true,
                ..Telemetry::default()
            },
        })
    }
    pub fn configure_powertrain(&mut self, config: PowertrainConfig) -> Result<(), String> {
        config.validate()?;
        self.state.engine_rpm = config.rpm_min;
        self.state.gear = 1;
        self.spawn.engine_rpm = config.rpm_min;
        self.spawn.gear = 1;
        self.powertrain = Some(config);
        self.powertrain_dynamics = None;
        Ok(())
    }
    pub fn reset(&mut self) {
        self.state = self.spawn;
        self.native_handling = self.native_spawn.clone();
        self.telemetry = Telemetry {
            grounded: true,
            ..Telemetry::default()
        };
    }
    /// Enable the recovered ordinary engine torque blend with matching assets.
    pub fn configure_powertrain_dynamics(
        &mut self,
        config: native_powertrain::PowertrainDynamicsConfig,
    ) -> Result<(), String> {
        config.validate()?;
        let p = self
            .powertrain
            .as_ref()
            .ok_or("configure base powertrain first")?;
        if (config.idle_rpm, config.domain_upper_rpm, config.limiter_rpm)
            != (p.rpm_min, p.rpm_max, p.rpm_limit)
        {
            return Err("engine drag and base torque RPM profiles differ".into());
        }
        self.powertrain_dynamics = Some(config);
        Ok(())
    }
    pub fn configure_steering_dimensions(
        &mut self,
        wheelbase: f32,
        front_track: f32,
    ) -> Result<(), String> {
        native::steering_angles(0., wheelbase, front_track)?;
        self.steering_dimensions = Some((wheelbase, front_track));
        Ok(())
    }
    /// Call at FIXED_DT using a bounded accumulator. Long frames are capped to 0.1 s.
    pub fn step(&mut self, input: Input, dt: f32, world: &CollisionWorld) {
        self.step_with_pursuit_assist(input, dt, world, 0.);
    }
    /// Apply a throttle-scaled forward force for this step only. Native vehicles
    /// accept up to 30 m/s² of extra acceleration while driving on the ground.
    pub fn step_with_pursuit_assist(
        &mut self,
        input: Input,
        dt: f32,
        world: &CollisionWorld,
        extra_accel_mps2: f32,
    ) {
        let _profile = profile::Timer::new(profile::Stage::Physics);
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        let dt = dt.min(0.1);
        let clean = |x: f32| if x.is_finite() { x.clamp(-1., 1.) } else { 0. };
        let input = Input {
            throttle: clean(input.throttle),
            brake: clean(input.brake).max(0.),
            steer: clean(input.steer),
            handbrake: input.handbrake,
            nitrous: input.nitrous,
        };
        self.telemetry = Telemetry {
            grounded: true,
            ..Telemetry::default()
        };
        // Adaptive swept sampling: <= 0.15 world units travel or 1/120 s.
        let subdivisions = if self.native_handling.is_some() {
            // Keep the host fixed physics tick; sweep geometry separately.
            dt / FIXED_DT
        } else {
            (dt / FIXED_DT).max(self.state.speed.abs() * dt / 0.15)
        };
        let steps = (subdivisions.ceil() as usize).clamp(1, 128);
        profile::substeps(steps);
        for _ in 0..steps {
            let sub_dt = dt / steps as f32;
            if self.native_handling.is_some() {
                self.native_substep(input, sub_dt, world, extra_accel_mps2);
            } else {
                self.substep(input, sub_dt, world);
            }
        }
    }
    fn substep(&mut self, input: Input, dt: f32, world: &CollisionWorld) {
        let s = &mut self.state;
        let steer_target = input.steer * 0.55 / (1. + s.speed.abs() * 0.035);
        s.steering_angle += (steer_target - s.steering_angle) * (dt * 9.).min(1.);
        s.front_steering = if let Some((wheelbase, front_track)) = self.steering_dimensions {
            // Rust positive-left convention maps the native positive pair to
            // inner-left and outer-right; input filtering is still provisional.
            let pair = native::steering_angles(
                s.steering_angle / std::f32::consts::TAU,
                wheelbase,
                front_track,
            )
            .expect("validated steering dimensions");
            [pair[1], pair[0]]
        } else {
            [s.steering_angle; 2]
        };
        let engine = if let Some(p) = &self.powertrain {
            p.acceleration(
                s,
                input.throttle,
                self.config.wheel_radius,
                self.powertrain_dynamics.as_ref(),
            )
        } else {
            input.throttle * 9.5 / (1. + s.speed.abs() * 0.018)
        };
        let resistance = s.speed * 0.035 + s.speed * s.speed.abs() * 0.0018;
        s.speed += (engine - resistance) * dt;
        let braking = (input.brake * 15. + if input.handbrake { 10. } else { 0. }) * dt;
        s.speed = s.speed.signum() * (s.speed.abs() - braking).max(0.);
        if input.throttle.abs() < 0.01 && s.speed.abs() < 0.04 {
            s.speed = 0.;
        }
        s.speed = s.speed.clamp(-12., 80.);
        let yaw_rate =
            (s.speed / self.config.wheelbase() * s.steering_angle.tan()).clamp(-1.8, 1.8);
        let yaw = s.yaw + yaw_rate * dt;
        let mut candidate = s.position + forward(s.yaw + yaw_rate * dt * 0.5) * s.speed * dt;
        let Some(h) = world.wheel_ground(candidate, yaw, &self.config) else {
            s.speed = 0.;
            self.telemetry.boundary_blocked = true;
            return;
        };
        candidate.y = h.iter().sum::<f32>() / 4.;
        if world.body_hit(candidate, yaw) {
            s.speed = 0.;
            self.telemetry.collided = true;
            return;
        }
        let front = (h[0] + h[1]) * 0.5;
        let back = (h[2] + h[3]) * 0.5;
        let left = (h[0] + h[2]) * 0.5;
        let right = (h[1] + h[3]) * 0.5;
        let spring = (dt * 12.).min(1.);
        s.pitch += ((front - back).atan2(self.config.wheelbase()) - s.pitch) * spring;
        s.roll += ((right - left).atan2(self.config.track()) - s.roll) * spring;
        s.position = candidate;
        s.yaw = yaw;
        s.wheel_rotation =
            (s.wheel_rotation + s.speed * dt / self.config.wheel_radius) % std::f32::consts::TAU;
        s.wheel_rotations = [s.wheel_rotation; 4];
        s.velocity = forward(s.yaw) * s.speed;
        s.angular_velocity = Vec3::new(0., yaw_rate, 0.);
    }
}

// Closest point on a triangle, including all edge/vertex Voronoi regions.
fn closest_point(t: Triangle, p: Vec3) -> Vec3 {
    let ab = t.b - t.a;
    let ac = t.c - t.a;
    let ap = p - t.a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0. && d2 <= 0. {
        return t.a;
    }
    let bp = p - t.b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0. && d4 <= d3 {
        return t.b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0. && d1 >= 0. && d3 <= 0. {
        return t.a + ab * (d1 / (d1 - d3));
    }
    let cp = p - t.c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0. && d5 <= d6 {
        return t.c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0. && d2 >= 0. && d6 <= 0. {
        return t.a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0. && d4 - d3 >= 0. && d5 - d6 >= 0. {
        return t.b + (t.c - t.b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let den = 1. / (va + vb + vc);
    t.a + ab * (vb * den) + ac * (vc * den)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn dynamics() -> native_powertrain::PowertrainDynamicsConfig {
        native_powertrain::PowertrainDynamicsConfig {
            drag_factors: vec![0.7, 0.8, 0.9],
            rotational_scale: 10.,
            idle_rpm: 800.,
            domain_upper_rpm: 9500.,
            limiter_rpm: 8500.,
        }
    }
    #[test]
    fn integrated_drag_preserves_full_throttle_and_changes_lift_off() {
        let world = CollisionWorld::new(ground(500., 0.)).unwrap();
        let mut before = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap();
        let mut after = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap();
        before.configure_powertrain(powertrain()).unwrap();
        after.configure_powertrain(powertrain()).unwrap();
        after.configure_powertrain_dynamics(dynamics()).unwrap();
        let throttle = Input {
            throttle: 1.,
            ..Input::default()
        };
        run(&mut before, &world, throttle, 360);
        run(&mut after, &world, throttle, 360);
        assert_eq!(before.state.speed, after.state.speed);
        assert_eq!(before.state.position, after.state.position);
        run(&mut before, &world, Input::default(), 120);
        run(&mut after, &world, Input::default(), 120);
        assert!(after.state.speed < before.state.speed);
        assert!(after.state.speed > 0.);
        assert!(!after.telemetry.collided && !after.telemetry.boundary_blocked);
    }
    #[test]
    fn integrated_drag_idle_and_reset_do_not_drive_backwards() {
        let world = CollisionWorld::new(ground(500., 0.)).unwrap();
        let mut car = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap();
        car.configure_powertrain(powertrain()).unwrap();
        car.configure_powertrain_dynamics(dynamics()).unwrap();
        run(&mut car, &world, Input::default(), 120);
        assert_eq!(car.state.speed, 0.);
        run(
            &mut car,
            &world,
            Input {
                throttle: -1.,
                ..Input::default()
            },
            120,
        );
        assert!(car.state.speed < 0.);
        car.reset();
        run(&mut car, &world, Input::default(), 120);
        assert_eq!(car.state.speed, 0.);
        assert_eq!(car.state.position, Vec3::ZERO);
        let mut bad = dynamics();
        bad.limiter_rpm = 8400.;
        assert!(car.configure_powertrain_dynamics(bad).is_err());
    }
    #[test]
    fn integrated_steering_splits_wheels_without_changing_legacy_yaw_adapter() {
        let world = CollisionWorld::new(ground(500., 0.)).unwrap();
        let mut car = Vehicle::spawn(&world, Vec3::ZERO, 0.).unwrap();
        car.configure_steering_dimensions(2.73, 1.61).unwrap();
        run(
            &mut car,
            &world,
            Input {
                throttle: 1.,
                steer: 1.,
                ..Input::default()
            },
            120,
        );
        assert!(car.state.front_steering[0] > car.state.front_steering[1]);
        assert!(car.state.front_steering[1] > 0.);
        car.reset();
        assert_eq!(car.state.front_steering, [0.; 2]);
        run(
            &mut car,
            &world,
            Input {
                throttle: 1.,
                steer: -1.,
                ..Input::default()
            },
            120,
        );
        assert!(car.state.front_steering[1].abs() > car.state.front_steering[0].abs());
    }
    fn powertrain() -> PowertrainConfig {
        PowertrainConfig {
            torque_lb_ft: [170., 251., 340., 428., 467., 452., 411., 375., 350.],
            rpm_min: 800.,
            rpm_max: 9500.,
            rpm_limit: 8500.,
            forward_gears: vec![4.1, 2.53, 1.67, 1.23, 1., 0.83],
            reverse_ratio: 3.2,
            final_drive: 3.4,
            mass_kg: 1300.,
            efficiency: 0.85,
        }
    }
    #[test]
    fn torque_curve_uses_sample_range_but_clamps_to_distinct_limit() {
        let p = powertrain();
        p.validate().unwrap();
        assert!((p.torque_nm_at(0.) - 170. * 1.3558).abs() < 1e-4);
        assert!((p.torque_nm_at(800. + 8700. / 8.) - 251. * 1.3558).abs() < 1e-4);
        assert!((p.torque_nm_at(800. + 8700. / 16.) - 210.5 * 1.3558).abs() < 1e-4);
        let u = (8500. - 800.) / (9500. - 800.) * 8.;
        let expected = (375. + (350. - 375.) * (u - 7.)) * 1.3558;
        assert!((p.torque_nm_at(9500.) - expected).abs() < 1e-3);
        assert_eq!(p.torque_nm_at(9500.), p.torque_nm_at(8500.));
    }
    #[test]
    fn configured_powertrain_accelerates_shifts_brakes_and_reverses() {
        let w = CollisionWorld::new(ground(1000., 0.)).unwrap();
        let mut v = Vehicle::spawn(&w, Vec3::ZERO, 0.).unwrap();
        v.configure_powertrain(powertrain()).unwrap();
        run(
            &mut v,
            &w,
            Input {
                throttle: 1.,
                ..Input::default()
            },
            1200,
        );
        assert!(v.state.speed > 25.);
        assert!(v.state.gear >= 2);
        assert!(v.state.engine_rpm >= 800. && v.state.engine_rpm <= 8500.);
        run(
            &mut v,
            &w,
            Input {
                brake: 1.,
                ..Input::default()
            },
            1200,
        );
        assert_eq!(v.state.speed, 0.);
        run(
            &mut v,
            &w,
            Input {
                throttle: -1.,
                ..Input::default()
            },
            120,
        );
        assert!(v.state.speed < 0.);
        assert_eq!(v.state.gear, -1);
        v.reset();
        assert_eq!(v.state.engine_rpm, 800.);
        assert_eq!(v.state.gear, 1);
    }
    #[test]
    fn powertrain_rejects_invalid_curve_range_and_ratios() {
        let mut p = powertrain();
        p.rpm_limit = 10_000.;
        assert!(p.validate().is_err());
        p = powertrain();
        p.forward_gears[2] = f32::NAN;
        assert!(p.validate().is_err());
    }
    fn ground(size: f32, slope: f32) -> Vec<Triangle> {
        let p = |x, z| Vec3::new(x, z * slope, z);
        vec![
            Triangle::new(p(-size, -size), p(size, -size), p(size, size)),
            Triangle::new(p(-size, -size), p(size, size), p(-size, size)),
        ]
    }
    fn run(v: &mut Vehicle, w: &CollisionWorld, i: Input, n: usize) {
        for _ in 0..n {
            v.step(i, FIXED_DT, w);
        }
    }
    #[test]
    fn sector_view_preserves_ground_body_camera_and_unload() {
        let support_a = ground(20., 0.);
        let support_b = ground(20., 0.1);
        let wall = Triangle::new(
            Vec3::new(-3., 0., -4.),
            Vec3::new(3., 0., -4.),
            Vec3::new(0., 5., -4.),
        );
        // Flat obstacle roof must never become support in either representation.
        let roof = Triangle::new(
            Vec3::new(-3., 3., -3.),
            Vec3::new(3., 3., -3.),
            Vec3::new(0., 3., 3.),
        );
        let a =
            Arc::new(CollisionWorld::from_surfaces(support_a.clone(), vec![wall, roof]).unwrap());
        let b = Arc::new(CollisionWorld::new(support_b.clone()).unwrap());
        let view = CollisionWorld::from_sectors(vec![a.clone(), b.clone()]).unwrap();
        let combined = CollisionWorld::from_surfaces(
            support_a.into_iter().chain(support_b).collect(),
            vec![wall, roof],
        )
        .unwrap();
        assert_eq!(view.triangle_count(), combined.triangle_count());
        for p in [Vec3::ZERO, Vec3::new(0., 1., 8.), Vec3::new(0., 1., -8.)] {
            assert_eq!(
                view.ground_height(p, 4., 4.),
                combined.ground_height(p, 4., 4.)
            );
            let left = view.ground_contact(p, 4., 4.).unwrap();
            let right = combined.ground_contact(p, 4., 4.).unwrap();
            assert_eq!(left.point, right.point);
            assert_eq!(left.normal, right.normal);
        }
        for p in [Vec3::ZERO, Vec3::new(0., 0., -3.5), Vec3::new(15., 0., 0.)] {
            assert_eq!(view.body_hit(p, 0.), combined.body_hit(p, 0.));
        }
        assert_eq!(
            view.segment_hit(Vec3::Y, Vec3::new(0., 1., -10.), 0.1),
            combined.segment_hit(Vec3::Y, Vec3::new(0., 1., -10.), 0.1)
        );
        assert!(view.body_hit(Vec3::new(0., 0., -3.5), 0.));
        let unloaded = CollisionWorld::from_sectors(vec![b]).unwrap();
        assert!(!unloaded.body_hit(Vec3::new(0., 0., -3.5), 0.));
        // Ground tie at the origin must keep the last sector's distinct normal.
        assert_ne!(
            view.ground_contact(Vec3::ZERO, 1., 1.).unwrap().normal,
            a.ground_contact(Vec3::ZERO, 1., 1.).unwrap().normal
        );
        let (height, normal) = view
            .ground_height_and_normal(Vec3::Z * 8., 1., 1.)
            .unwrap();
        assert!((height - 0.8).abs() < 1e-5);
        assert!(normal.abs_diff_eq(Vec3::new(0., 1., -0.1).normalize(), 1e-5));
        assert_eq!(
            view.ground_height_and_normal(-Vec3::Z * 8., 1., 1.),
            Some((0., Vec3::Y))
        );
        assert!(CollisionWorld::from_sectors(Vec::new()).is_err());
    }
    #[test]
    fn acceleration_braking_and_reverse() {
        let w = CollisionWorld::new(ground(500., 0.)).unwrap();
        let mut v = Vehicle::spawn(&w, Vec3::ZERO, 0.).unwrap();
        run(
            &mut v,
            &w,
            Input {
                throttle: 1.,
                ..Input::default()
            },
            240,
        );
        assert!(v.state.speed > 10.);
        assert!(v.state.position.z < -10.);
        run(
            &mut v,
            &w,
            Input {
                brake: 1.,
                ..Input::default()
            },
            240,
        );
        assert_eq!(v.state.speed, 0.);
        run(
            &mut v,
            &w,
            Input {
                throttle: -1.,
                ..Input::default()
            },
            120,
        );
        assert!(v.state.speed < 0.);
    }
    #[test]
    fn steering_changes_heading_only_when_moving() {
        let w = CollisionWorld::new(ground(500., 0.)).unwrap();
        let mut v = Vehicle::spawn(&w, Vec3::ZERO, 0.).unwrap();
        run(
            &mut v,
            &w,
            Input {
                steer: 1.,
                ..Input::default()
            },
            120,
        );
        assert_eq!(v.state.yaw, 0.);
        run(
            &mut v,
            &w,
            Input {
                throttle: 1.,
                steer: 1.,
                ..Input::default()
            },
            240,
        );
        assert!(v.state.yaw > 0.3);
        assert!(v.state.position.x < 0.);
    }
    #[test]
    fn camera_segment_hits_nearest_wall_and_ignores_faces_behind() {
        let wall = Triangle::new(
            Vec3::new(-2., 0., -3.),
            Vec3::new(2., 0., -3.),
            Vec3::new(0., 4., -3.),
        );
        let w = CollisionWorld::new(vec![wall]).unwrap();
        assert_eq!(
            w.segment_hit(Vec3::Y, Vec3::new(0., 1., -6.), 0.25),
            Some(3.)
        );
        assert_eq!(w.segment_hit(Vec3::Y, Vec3::new(0., 1., 6.), 0.25), None);
        assert_eq!(w.segment_hit(Vec3::Y, Vec3::new(0., 1., -2.), 0.25), None);
    }
    #[test]
    fn camera_sweep_catches_a_grazing_edge_in_the_next_cell() {
        let wall = Triangle::new(
            Vec3::new(8.1, -2., 3.),
            Vec3::new(8.1, 2., 3.),
            Vec3::new(9., 0., 3.),
        );
        let world = CollisionWorld::new(vec![wall]).unwrap();
        let from = Vec3::new(7.9, 0., 0.);
        let to = from + Vec3::Z * 6.;
        assert_eq!(world.segment_hit(from, to, 0.), None);
        let eye = from.lerp(to, world.camera_fraction(from, to, 0.3));
        assert!(eye.z < 3.);
        assert!((eye.distance(Vec3::new(8.1, 0., 3.)) - 0.3).abs() < 1e-4);
    }

    #[test]
    fn police_rays_select_authored_wall_rectangles() {
        let plane = |z| Triangle::new(
            Vec3::new(-2., -2., z), Vec3::new(2., -2., z), Vec3::new(0., 2., z),
        );
        let mut world = CollisionWorld::from_collision_surfaces(vec![], vec![plane(2.)]).unwrap();
        world.set_static_geometry([(3., 0), (5., 0x8000_0000)].map(|(z, triangle_id)| {
            static_collision::CollisionTriangle {
                triangle: plane(z), triangle_id, owner: None, sector: 0, resource: 0, material: 0,
            }
        }).to_vec()).unwrap();
        let end = Vec3::Z * 8.;
        assert_eq!(world.segment_hit(Vec3::ZERO, end, 0.), Some(2.));
        assert_eq!(world.wall_segment_hit(Vec3::ZERO, end), Some((5., Vec3::NEG_Z)));
        world.set_movable_obstacles(vec![true]);
        assert!((world.camera_fraction(Vec3::ZERO, end, 0.3) * 8. - 4.7).abs() < 1e-4);
    }

    #[test]
    fn segment_hits_survive_cell_corners_and_boundary_aligned_rays() {
        let wall = Triangle::new(
            Vec3::new(8., 0., 8.),
            Vec3::new(8., 4., 8.),
            Vec3::new(8., 0., 16.),
        );
        let transverse = Triangle::new(
            Vec3::new(8., 0., 16.),
            Vec3::new(8., 4., 16.),
            Vec3::new(12., 0., 16.),
        );
        let world = CollisionWorld::new(vec![wall, transverse]).unwrap();
        for (from, to, distance) in [
            (Vec3::Y, Vec3::new(24., 1., 24.), 8. * 2.0_f32.sqrt()),
            (Vec3::new(16., 1., 16.), Vec3::Y, 8. * 2.0_f32.sqrt()),
            (Vec3::new(8., 1., 0.), Vec3::new(8., 1., 24.), 16.),
        ] {
            let hit = world.segment_hit(from, to, 0.).unwrap();
            assert!((hit - distance).abs() < 1e-5);
        }
    }
    #[test]
    fn crosses_raised_sidewalk_and_returns_to_road() {
        let p = |x, y, z| Vec3::new(x, y, z);
        let mut ts = vec![
            Triangle::new(p(-20., 0., 20.), p(20., 0., 20.), p(20., 0., -5.)),
            Triangle::new(p(-20., 0., 20.), p(20., 0., -5.), p(-20., 0., -5.)),
            Triangle::new(p(-20., 0.25, -5.), p(20., 0.25, -5.), p(20., 0.25, -30.)),
            Triangle::new(p(-20., 0.25, -5.), p(20., 0.25, -30.), p(-20., 0.25, -30.)),
        ];
        ts.extend([
            Triangle::new(p(-20., 0., -5.), p(20., 0., -5.), p(20., 0.25, -5.)),
            Triangle::new(p(-20., 0., -5.), p(20., 0.25, -5.), p(-20., 0.25, -5.)),
        ]);
        let w = CollisionWorld::new(ts).unwrap();
        let mut v = Vehicle::spawn(&w, Vec3::ZERO, 0.).unwrap();
        v.state.speed = 5.;
        run(&mut v, &w, Input::default(), 240);
        assert!(v.state.position.z < -8.);
        assert!((v.state.position.y - 0.25).abs() < 1e-5);
        assert!(!v.telemetry.collided);
        v.state.speed = -5.;
        run(&mut v, &w, Input::default(), 240);
        assert!(v.state.position.z > -1.);
        assert!(v.state.position.y.abs() < 1e-5);
    }
    #[test]
    fn high_speed_wall_prevents_tunneling() {
        let mut ts = ground(500., 0.);
        ts.extend([
            Triangle::new(
                Vec3::new(-20., 0., -8.),
                Vec3::new(20., 0., -8.),
                Vec3::new(20., 10., -8.),
            ),
            Triangle::new(
                Vec3::new(-20., 0., -8.),
                Vec3::new(20., 10., -8.),
                Vec3::new(-20., 10., -8.),
            ),
        ]);
        let w = CollisionWorld::new(ts).unwrap();
        let mut v = Vehicle::spawn(&w, Vec3::ZERO, 0.).unwrap();
        v.state.speed = 80.;
        v.step(Input::default(), 0.1, &w);
        assert!(v.telemetry.collided);
        assert!(v.state.position.z > -6.);
        assert_eq!(v.state.speed, 0.);
    }
    #[test]
    fn boundary_blocks_then_reset_recovers() {
        let w = CollisionWorld::new(ground(10., 0.)).unwrap();
        let mut v = Vehicle::spawn(&w, Vec3::ZERO, 0.).unwrap();
        run(
            &mut v,
            &w,
            Input {
                throttle: 1.,
                ..Input::default()
            },
            1200,
        );
        assert!(v.telemetry.boundary_blocked);
        assert!(v.state.position.z > -9.);
        v.reset();
        assert_eq!(v.state.position, Vec3::ZERO);
        assert_eq!(v.state.speed, 0.);
    }
    #[test]
    fn slope_contact_and_bad_inputs_stay_finite() {
        let w = CollisionWorld::new(ground(200., 0.15)).unwrap();
        let mut v = Vehicle::spawn(&w, Vec3::ZERO, 0.).unwrap();
        run(
            &mut v,
            &w,
            Input {
                throttle: 1.,
                ..Input::default()
            },
            240,
        );
        assert!((v.state.position.y - v.state.position.z * 0.15).abs() < 0.001);
        assert!(v.state.pitch < 0.);
        v.step(
            Input {
                throttle: f32::NAN,
                brake: f32::INFINITY,
                steer: f32::NAN,
                handbrake: false,
                nitrous: false,
            },
            0.1,
            &w,
        );
        assert!(v.state.position.is_finite());
    }
    #[test]
    fn spawn_rejects_no_ground_and_invalid_triangles() {
        let w = CollisionWorld::new(ground(10., 0.)).unwrap();
        assert!(Vehicle::spawn(&w, Vec3::new(100., 0., 100.), 0.).is_err());
        assert!(CollisionWorld::new(vec![Triangle::new(
            Vec3::splat(f32::NAN),
            Vec3::ZERO,
            Vec3::X
        )])
        .is_err());
    }
    #[test]
    fn obstacle_roof_is_not_ground() {
        let roof = ground(10., 0.)
            .into_iter()
            .map(|t| Triangle::new(t.a + Vec3::Y * 3., t.b + Vec3::Y * 3., t.c + Vec3::Y * 3.))
            .collect();
        let w = CollisionWorld::from_surfaces(ground(20., 0.), roof).unwrap();
        assert_eq!(w.ground_height(Vec3::Y * 2.5, 2., 5.), Some(0.));
    }
    #[test]
    fn handbrake_reduces_speed_and_config_tracks_asymmetric_wheels() {
        let w = CollisionWorld::new(ground(100., 0.)).unwrap();
        let mut config = Config::default();
        config.wheel_offsets[0].z = -1.6;
        config.wheel_offsets[1].z = -1.6;
        config.wheel_offsets[2].z = 1.12;
        config.wheel_offsets[3].z = 1.12;
        assert!((config.wheelbase() - 2.72).abs() < 1e-5);
        let mut v = Vehicle::spawn_with_config(&w, Vec3::ZERO, 0., config).unwrap();
        v.state.speed = 15.;
        run(
            &mut v,
            &w,
            Input {
                handbrake: true,
                ..Input::default()
            },
            120,
        );
        assert!(v.state.speed < 5.);
    }
    #[test]
    fn can_back_out_after_wall_contact() {
        let wall = vec![
            Triangle::new(
                Vec3::new(-20., 0., -8.),
                Vec3::new(20., 0., -8.),
                Vec3::new(20., 10., -8.),
            ),
            Triangle::new(
                Vec3::new(-20., 0., -8.),
                Vec3::new(20., 10., -8.),
                Vec3::new(-20., 10., -8.),
            ),
        ];
        let w = CollisionWorld::from_surfaces(ground(100., 0.), wall).unwrap();
        let mut v = Vehicle::spawn(&w, Vec3::ZERO, 0.).unwrap();
        run(
            &mut v,
            &w,
            Input {
                throttle: 1.,
                ..Input::default()
            },
            360,
        );
        assert!(v.telemetry.collided);
        let stopped = v.state.position;
        run(
            &mut v,
            &w,
            Input {
                throttle: -1.,
                ..Input::default()
            },
            120,
        );
        assert!(!v.telemetry.collided);
        assert!(v.state.position.z > stopped.z + 2.);
        assert!(v.state.speed < -1.);
    }
    #[test]
    fn fixed_tick_replay_is_independent_of_render_frame_partition() {
        fn replay(frame_seconds: &[f64]) -> State {
            let w = CollisionWorld::new(ground(500., 0.)).unwrap();
            let mut v = Vehicle::spawn(&w, Vec3::ZERO, 0.).unwrap();
            let tick = f64::from(FIXED_DT);
            let mut accumulator = 0.;
            let mut ticks = 0;
            let mut frame = 0;
            while ticks < 480 {
                accumulator += frame_seconds[frame % frame_seconds.len()];
                frame += 1;
                while accumulator >= tick && ticks < 480 {
                    let input = Input {
                        throttle: if ticks < 300 { 1. } else { 0. },
                        brake: if ticks >= 300 { 0.5 } else { 0. },
                        steer: if ticks > 120 && ticks < 240 { 0.4 } else { 0. },
                        handbrake: false,
                        nitrous: false,
                    };
                    v.step(input, FIXED_DT, &w);
                    accumulator -= tick;
                    ticks += 1;
                }
            }
            v.state
        }
        let a = replay(&[1. / 60.]);
        let b = replay(&[1. / 144., 1. / 30., 1. / 90., 1. / 50.]);
        assert_eq!(a.position, b.position);
        assert_eq!(a.yaw, b.yaw);
        assert_eq!(a.speed, b.speed);
        assert_eq!(a.wheel_rotation, b.wheel_rotation);
    }
}
