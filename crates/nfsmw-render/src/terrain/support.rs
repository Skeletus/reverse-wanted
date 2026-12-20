//! In addition to cross-sector collision clearance, leave space beside visual
//! verges, barrier meshes and the interior of the tunnel shell.
use super::*;
use clearance::TerrainClearance;

pub(super) struct Support<'a> {
    physical: &'a TerrainClearance,
    visual: TerrainClearance,
}

impl<'a> Support<'a> {
    pub(super) fn new(scene: &Scene, physical: &'a TerrainClearance) -> Self {
        let mut faces = Vec::new();
        for m in &scene.meshes {
            let structure = m.name.contains(":XO_TUNNELENTRANCE")
                || m.name.contains("@TUN_")
                || m.name.contains("@ARC_TUNNEL")
                || m.name.contains("@OBJ_BARRIER");
            if !(m.name.contains(":TRN_") || structure) {
                continue;
            }
            let paved = matches!(
                Surface::classify(&m.name),
                Surface::Concrete | Surface::Asphalt | Surface::Marking
            );
            let threshold = if paved { 0.42 } else { 0.875 };
            for t in m.indices.chunks_exact(3) {
                let points = face(m, t);
                if structure || normal(points).y.abs() >= threshold {
                    faces.push(points);
                }
            }
        }
        Self {
            physical,
            visual: TerrainClearance::new(faces),
        }
    }

    pub(super) fn distance(&self, p: Vec3, k: Kind) -> f32 {
        let range = if k == Kind::Panorama { 26. } else { 9. };
        let d = self.visual.within(p, range);
        if d <= 1.9 {
            d
        } else {
            self.physical.within(p, d)
        }
    }
}
