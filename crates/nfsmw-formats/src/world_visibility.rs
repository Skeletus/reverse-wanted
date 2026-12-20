//! Original L2RA visibility polygons/lists, registered by 731e70 and consumed
//! by 72ca00/731870. Coordinates are original world X,Y (viewer X,-Z).
use crate::{chunk::Chunks, u32le, Error, Result};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone)]
pub struct Region {
    pub id: u16,
    pub bounds_min: [f32; 2],
    pub bounds_max: [f32; 2],
    pub points: Vec<[f32; 2]>,
    pub scene_ids: Vec<u32>,
}
impl Region {
    /// Cheap conservative rejection before computing every edge distance.
    pub fn near_bounds(&self, p: [f32; 2], margin: f32) -> bool {
        (0..2).all(|i| p[i] >= self.bounds_min[i] - margin && p[i] <= self.bounds_max[i] + margin)
    }
    pub fn contains(&self, p: [f32; 2]) -> bool {
        if !self.near_bounds(p, 0.) {
            return false;
        }
        let mut inside = false;
        for x in self.crossings(p[1]) {
            if p[0] < x {
                inside = !inside;
            }
        }
        inside
    }

    /// Horizontal intersections with the same half-open edge convention for
    /// individual point queries and rows of precipitation exclusion samples.
    pub(crate) fn crossings(&self, y: f32) -> impl Iterator<Item = f32> + '_ {
        self.points.iter().zip(self.points.iter().cycle().skip(1))
            .filter_map(move |(a, b)| {
                ((a[1] > y) != (b[1] > y))
                    .then(|| a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]))
            })
    }
    /// Horizontal distance to the original polygon, zero inside. Streamers may
    /// use this for proximity without conflating scenery-package bounds with
    /// the location of its road region.
    pub fn distance(&self, p: [f32; 2]) -> f32 {
        if self.contains(p) {
            return 0.;
        }
        self.points
            .iter()
            .zip(self.points.iter().cycle().skip(1))
            .map(|(a, b)| {
                let dx = b[0] - a[0];
                let dy = b[1] - a[1];
                let length2 = dx * dx + dy * dy;
                let t = if length2 > 0. {
                    (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / length2).clamp(0., 1.)
                } else {
                    0.
                };
                ((p[0] - a[0] - t * dx).powi(2) + (p[1] - a[1] - t * dy).powi(2)).sqrt()
            })
            .fold(f32::INFINITY, f32::min)
    }
}

#[derive(Debug, Clone)]
pub struct WorldVisibility {
    pub disk_id_offset: u32,
    pub polygon_count: usize,
    pub regions: Vec<Region>,
    fallback_polygons: Vec<Region>,
}

fn u16le(b: &[u8], at: usize) -> Result<u16> {
    let s = b.get(at..at + 2).ok_or(Error("truncated visibility u16"))?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}
fn xy(b: &[u8], at: usize) -> Result<[f32; 2]> {
    let p = [
        f32::from_bits(u32le(b, at)?),
        f32::from_bits(u32le(b, at + 4)?),
    ];
    if p.iter().all(|v| v.is_finite()) {
        Ok(p)
    } else {
        Err(Error("nonfinite visibility coordinate"))
    }
}

impl WorldVisibility {
    pub fn parse(track: &[u8]) -> Result<Self> {
        let mut containers = Chunks::new(track).filter_map(|c| match c {
            Ok(c) if c.id == 0x80034150 => Some(Ok(c)),
            Err(e) => Some(Err(e)),
            _ => None,
        });
        let container = containers
            .next()
            .ok_or(Error("world visibility missing"))??;
        if containers.next().is_some() {
            return Err(Error("duplicate world visibility"));
        }
        let (mut config, mut polygons, mut lists) = (None, None, None);
        for c in Chunks::new(container.payload) {
            let c = c?;
            let dst = match c.id {
                0x34151 => &mut config,
                0x34152 => &mut polygons,
                0x34153 => &mut lists,
                _ => continue,
            };
            if dst.replace(c.payload).is_some() {
                return Err(Error("duplicate visibility table"));
            }
        }
        let disk_id_offset = u32le(config.ok_or(Error("visibility config missing"))?, 0)?;
        let mut polys = BTreeMap::new();
        let mut bytes = polygons.ok_or(Error("visibility polygons missing"))?;
        while !bytes.is_empty() {
            let n = *bytes.get(10).ok_or(Error("truncated visibility polygon"))? as usize;
            if !(3..128).contains(&n) {
                return Err(Error("invalid visibility polygon count"));
            }
            let row = bytes
                .get(..36 + n * 8)
                .ok_or(Error("visibility polygon outside chunk"))?;
            let id = u16le(row, 8)?;
            let min = xy(row, 12)?;
            let max = xy(row, 20)?;
            if (0..2).any(|i| min[i] > max[i]) {
                return Err(Error("inverted visibility bounds"));
            }
            let points = (0..n)
                .map(|i| xy(row, 36 + i * 8))
                .collect::<Result<Vec<_>>>()?;
            if polys.insert(id, (min, max, points)).is_some() {
                return Err(Error("duplicate visibility polygon ID"));
            }
            bytes = &bytes[row.len()..];
        }
        let polygon_count = polys.len();
        let mut regions = Vec::new();
        let mut seen = HashSet::new();
        let mut bytes = lists.ok_or(Error("visibility lists missing"))?;
        while !bytes.is_empty() {
            // Native MOVSX byte+f is the allocation capacity, not active count.
            let capacity = *bytes.get(15).ok_or(Error("truncated visibility list"))? as usize;
            if capacity >= 128 {
                return Err(Error("invalid visibility list capacity"));
            }
            let row = bytes
                .get(..20 + capacity * 2)
                .ok_or(Error("visibility list outside chunk"))?;
            let id = u16le(row, 12)?;
            let count = u16le(row, 16)? as usize;
            if 18 + count * 2 > row.len() {
                return Err(Error("visibility count exceeds allocation"));
            }
            if !seen.insert(id) {
                return Err(Error("duplicate visibility selector"));
            }
            let (min, max, points) = polys
                .get(&id)
                .ok_or(Error("visibility polygon reference missing"))?;
            let scene_ids = (0..count)
                .map(|i| u16le(row, 18 + i * 2).map(u32::from))
                .collect::<Result<Vec<_>>>()?
                .into_iter()
                .filter(|id| *id < 32768)
                .collect();
            regions.push(Region {
                id,
                bounds_min: *min,
                bounds_max: *max,
                points: points.clone(),
                scene_ids,
            });
            bytes = &bytes[row.len()..];
        }
        if regions.is_empty() {
            return Err(Error("empty visibility regions"));
        }
        let fallback_polygons = polys
            .into_iter()
            .filter(|(id, _)| {
                (1..=20).contains(&(id / 100))
                    && id % 100 > 0
                    && u32::from(id % 100) < disk_id_offset
            })
            .map(|(id, (min, max, points))| Region {
                id,
                bounds_min: min,
                bounds_max: max,
                points,
                scene_ids: Vec::new(),
            })
            .collect();
        Ok(Self {
            disk_id_offset,
            polygon_count,
            regions,
            fallback_polygons,
        })
    }
    /// Retain the prior containing region for callers without a full history.
    /// Only polygons linked to lists participate; panorama polygons alone cannot
    /// override the road region. Outside coverage is explicit, never all scenes.
    pub fn select(&self, point: [f32; 2], previous: Option<u16>) -> Option<&Region> {
        self.select_ordered(point, previous.as_slice())
    }
    /// Native containment follows the linked list's move-to-front history.
    /// The caller promotes a successful selection in its retained order.
    pub fn select_ordered(&self, point: [f32; 2], history: &[u16]) -> Option<&Region> {
        if !point.iter().all(|v| v.is_finite()) {
            return None;
        }
        history
            .iter()
            .find_map(|id| {
                self.regions
                    .iter()
                    .find(|r| r.id == *id && r.contains(point))
            })
            .or_else(|| self.regions.iter().find(|r| r.contains(point)))
            .or_else(|| {
                // 729b20/7247e0/460000: nearest primary polygon, linear XY
                // distance strictly below0.1; equal distances prefer smaller ID.
                let (p, d) = self
                    .fallback_polygons
                    .iter()
                    .filter(|p| p.near_bounds(point, 0.1))
                    .map(|p| (p, p.distance(point)))
                    .min_by(|(a, da), (b, db)| da.total_cmp(db).then(a.id.cmp(&b.id)))?;
                (d < 0.1)
                    .then(|| self.regions.iter().find(|r| r.id == p.id))
                    .flatten()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires original installed game assets"]
    fn original_visibility_selects_spawn_and_rejects_overlapping_panorama() {
        let root = std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT");
        let track = std::fs::read(std::path::Path::new(&root).join("TRACKS/L2RA.BUN")).unwrap();
        let v = WorldVisibility::parse(&track).unwrap();
        assert_eq!(
            (v.polygon_count, v.regions.len(), v.disk_id_offset),
            (515, 435, 40)
        );
        let region = v.select([373., 2468.], None).unwrap();
        assert_eq!(region.id, 101);
        assert!(region.scene_ids.contains(&101) && region.scene_ids.contains(&141));
        for id in [191, 197, 297] {
            assert!(!region.scene_ids.contains(&id));
        }
        assert!(v.select([f32::NAN, 0.], None).is_none());
        assert!(WorldVisibility::parse(&track[..0x25000]).is_err());
    }
}
