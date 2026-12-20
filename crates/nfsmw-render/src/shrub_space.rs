//! Clearance is a placement constraint. It uses original visual triangles,
//! including the roads and sign panels of adjacent streamed sectors. No
//! physics surfaces, navigation data or prop transforms are modified.
use super::*;

#[derive(Debug)]
struct Road {
    lane: bool,
    a: Vec3,
    b: Vec3,
    c: Vec3,
    slope: Vec2,
}

impl Road {
    // Distance from the root to the footprint of the actual paved triangle.
    // The road plane rejects decks at unrelated heights at an interchange.
    fn distance(&self, root: Vec3) -> f32 {
        let p = root.xz();
        let y = self.a.y + self.slope.dot(p - self.a.xz());
        if y > root.y + 2.0 || y < root.y - 3.5 {
            return f32::INFINITY;
        }
        let [a, b, c] = [self.a.xz(), self.b.xz(), self.c.xz()];
        let mut d = f32::INFINITY;
        for (x, z) in [(a, b), (b, c), (c, a)] {
            let edge = z - x;
            let offset = p - x;
            if edge.perp_dot(offset) < 0. {
                let t = (offset.dot(edge) / edge.length_squared()).clamp(0., 1.);
                d = d.min((offset - t * edge).length_squared());
            }
        }
        if d.is_infinite() {
            0.
        } else {
            d.sqrt()
        }
    }
}

#[derive(Default, Debug)]
pub(super) struct Guards {
    roads: Vec<Road>,
    cells: HashMap<Tile, Vec<usize>>,
    signs: Vec<(Vec3, Vec3)>,
    bounds: Option<(Vec2, Vec2)>,
}

impl Guards {
    // Includes motion at full wind intensity and a little extra clearance
    // for the outermost foliage. No crown has a static radius above 1.625 m.
    const MARGIN: f32 = 0.43;

    fn include(&mut self, lo: Vec3, hi: Vec3) {
        let (a, b) = self.bounds.get_or_insert((lo.xz(), hi.xz()));
        *a = a.min(lo.xz());
        *b = b.max(hi.xz());
    }

    pub(super) fn add(&mut self, m: &Mesh, surface: Surface) {
        let sign = m.name.contains(":XS_") && !m.name.contains(":XS_FWY_SUPPORT");
        let road =
            m.name.contains(":TRN_") && matches!(surface, Surface::Asphalt | Surface::Marking);
        if !sign && !road {
            return;
        }
        // Parking lots and plazas often run *under* existing walled
        // planters. Their fill asphalt should not erase the planted row.
        let name = m.name.to_ascii_uppercase();
        let lane = !name.contains("PKD_")
            && !name.contains("GENFILL")
            && (surface == Surface::Marking
                || ["ROAD", "PAVEMENT", "HIGHWAY", "FWY"]
                    .iter()
                    .any(|k| name.contains(k)));
        let point = |i: u32| Vec3::from(m.vertices[i as usize].position);
        for t in m.indices.chunks_exact(3) {
            let [a, mut b, mut c] = [t[0], t[1], t[2]].map(point);
            let n = (b - a).cross(c - a).normalize_or_zero();
            let lo = a.min(b).min(c);
            let hi = a.max(b).max(c);
            if sign {
                // Use individual panels. A packed sign draw can run the
                // entire length of a bend and includes posts and brackets.
                if n.y.abs() < 0.4 && hi.y - lo.y > 0.22 && hi.xz().distance(lo.xz()) > 0.28 {
                    self.include(lo, hi);
                    self.signs.push((lo, hi));
                }
                continue;
            }
            if n.y.abs() < 0.7 {
                continue;
            }
            if n.y > 0. {
                std::mem::swap(&mut b, &mut c);
            }
            // Expand the tiles at construction, so a lookup touches one
            // bucket even if a crown straddles a tile or sector boundary.
            let min = tile(lo - Vec3::splat(2.1));
            let max = tile(hi + Vec3::splat(2.1));
            if max.0.saturating_sub(min.0) > 64 || max.1.saturating_sub(min.1) > 64 {
                continue;
            }
            self.include(lo, hi);
            for x in min.0..=max.0 {
                for z in min.1..=max.1 {
                    self.cells.entry((x, z)).or_default().push(self.roads.len());
                }
            }
            self.roads.push(Road {
                lane,
                a,
                b,
                c,
                slope: -n.xz() / n.y,
            });
        }
    }

    pub(super) fn trim(&self, plants: &Habitat) {
        let (Some((lo, hi)), Some((a, b))) = (self.bounds, plants.shrub_bounds) else {
            return;
        };
        if (hi + 3.).cmplt(a).any() || (lo - 3.).cmpgt(b).any() {
            return;
        }
        for stand in plants.stands.borrow_mut().iter_mut() {
            if !stand.stems.first().is_some_and(|s| s.model == BUSH) {
                continue;
            }
            let hedge = stand.hedge;
            stand.stems.retain_mut(|s| {
                let p = s.root;
                let mut size = s.size;
                if let Some(near) = self.cells.get(&tile(p)) {
                    for &i in near {
                        if hedge && !self.roads[i].lane {
                            continue;
                        }
                        let limit = 2. * (self.roads[i].distance(p) - Self::MARGIN);
                        if limit < 0.18 {
                            return false;
                        }
                        size.x = size.x.min(limit);
                        size.z = size.z.min(limit);
                    }
                }
                for &(lo, hi) in &self.signs {
                    if p.y > hi.y {
                        continue;
                    }
                    let gap = p.xz().distance(p.xz().clamp(lo.xz(), hi.xz()));
                    // Use the same reservation for every stand, independent
                    // of which adjacent sectors have already trimmed it.
                    if gap < 2.4 {
                        size.y = size.y.min(lo.y - p.y - 0.65);
                    }
                }
                s.size = size;
                size.y > 0.15
            });
        }
    }
}
