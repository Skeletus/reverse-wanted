//! Render-only reconstruction after world extraction and material batching.
//! No input to picking, ground queries, navigation or the residency planner.
use super::{world_scene_id, Mesh, Scene, Surface, Vec3, Vertex};
use std::collections::HashMap;

pub mod clearance;
pub(crate) mod instances;
pub(crate) mod mineral;
mod refine;
mod stone;
mod support;
#[cfg(test)]
mod tests;
use refine::refine;

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub(super) enum Kind {
    Cliff,
    Transition,
    Bank,
    Mountain,
    Panorama,
    Boulder,
}

impl Kind {
    pub(super) fn surface(self) -> Surface {
        if self == Self::Bank {
            Surface::Turf
        } else {
            Surface::Rock
        }
    }
    pub(super) fn detail(self) -> f32 {
        match self {
            Self::Bank => 2.,
            Self::Transition => 3.,
            _ => 0.,
        }
    }
    // Physical scale of the coarsest fracture system.
    fn scale(self) -> f32 {
        match self {
            Self::Panorama => 42.,
            Self::Mountain => 7.,
            Self::Bank => 1.5,
            Self::Boulder => 0.48,
            Self::Transition | Self::Cliff => 1.,
        }
    }
}

// Only geological finishes. TRN objects also contain asphalt, curbs,
// embankment walls, tunnels, roofs and even whole parking lots.
pub(super) fn classify(key: &str, atlas: &str) -> Option<Kind> {
    if key.ends_with(":M63") || key.contains("REMOVED-") || key.contains("SHADOW_") {
        return None;
    }
    if key.contains(":XO_BOULDER") && key.ends_with(":BRICK") {
        return Some(Kind::Boulder);
    }
    if (key.contains(":PAN_ISLAND_") || key.contains(":PAN_CT_ISLAND_"))
        && key.contains(":PAN_ISLAND_0")
        && key.ends_with("_KT.TGA")
    {
        return Some(Kind::Panorama);
    }
    if key.contains(":PAN_MOUNTAINS_") || key.contains(":PAN_CT_TERRAIN") {
        return matches!(
            key.rsplit(':').next()?,
            "HILLS" | "FOOTHILLS" | "CT_MOUNT1" | "SUMMIT" | "CLIFF"
        )
        .then_some(Kind::Panorama);
    }
    if !key.contains(":TRN_") {
        return None;
    }
    Some(match atlas {
        "PAN_ISLAND_01A_KT" => Kind::Mountain,
        "TRNS_ALL_LF_CLIFFA_01"
        | "TRNS_ALL_LF_CLIFFA_02"
        | "TRNS_ALL_LF_CLIFFD_01"
        | "TRNS_ALL_LF_CLIFFD_02"
        | "TRNS_CLIFFC_LU_01"
        | "TRNS_CLIFFC_LU_02"
        | "TRN_ROCKCLIFFA_KT" => Kind::Cliff,
        "TRNS_CLIFFD_LE_CLIFFD_G" | "TRNS_GRASSA_LE_GRASSA_C" | "TRNS_GRAVELA_LE_GRAVELA" => {
            Kind::Transition
        }
        "TRN_CT_HILLS" | "TRN_CT_HILLS2" | "TRN_CT_MOUNT1" => Kind::Mountain,
        "TRNS_GRASSA_LD_GRASSA_0"
        | "TRNS_GRASSB_LD_GRASSB_0"
        | "TRNS_GRASSC_LD_GRASSC_0"
        | "TRNS_GCGRASS_LE_ROUGH_C"
        | "TRN_CT_HILLS_FIELDS" => Kind::Bank,
        _ => return None,
    })
}

pub(super) fn kind(m: &Mesh) -> Option<Kind> {
    if m.transparent
        || !["TRN_", "PAN_", "XO_BOULDER"]
            .iter()
            .any(|s| m.name.contains(s))
    {
        return None;
    }
    let name = m.name.to_ascii_uppercase();
    let (key, atlas) = name.split_once('@').unwrap_or((&name, ""));
    classify(key, atlas)
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Site {
    pub owner: Option<u32>,
    pub center: Vec3,
    pub axes: [Vec3; 3],
    pub variant: usize,
    pub tint: Vec3,
}

#[derive(Debug, Default)]
pub(super) struct Terrain {
    pub sites: Vec<Site>,
    // Additional simplified indices at the end of each draw's index buffer.
    pub coarse: Vec<u32>,
    pub stats: crate::TerrainStats,
}

fn hash(mut v: u32) -> u32 {
    v = (v ^ (v >> 16)).wrapping_mul(0x7feb352d);
    v = (v ^ (v >> 15)).wrapping_mul(0x846ca68b);
    v ^ (v >> 16)
}
fn random(v: u32) -> f32 {
    (hash(v) >> 8) as f32 * (1. / 16777216.)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn noise(p: Vec3) -> f32 {
    let i = p.floor();
    let f = p - i;
    let w = f * f * (Vec3::splat(3.) - 2. * f);
    let [x, y, z] = i.as_ivec3().to_array().map(|x| x as u32);
    let key = x
        .wrapping_add(y.wrapping_mul(373))
        .wrapping_add(z.wrapping_mul(31291));
    let row = |k: u32| random(k) * (1. - w.x) + random(k.wrapping_add(1)) * w.x;
    let plane = |k: u32| row(k) * (1. - w.y) + row(k.wrapping_add(373)) * w.y;
    plane(key) * (1. - w.z) + plane(key.wrapping_add(31291)) * w.z
}

// World-space tilted beds cut by two crossing sets of joints. Folding the
// noise at a threshold carves narrow gullies between broad convex blocks.
fn relief(p: Vec3) -> (f32, f32) {
    let warp = noise(p * 0.17);
    let q = p + Vec3::new(1.1 * warp, 0.11 * p.x - 0.064 * p.z + warp, 1.6 * warp);
    let bed = q.y * 0.31 + noise(q * 0.22) * 0.62;
    let bedding = (bed - bed.round()).abs();
    let fault = (noise(q * Vec3::new(0.27, 0.081, 0.29)) - 0.48).abs();
    let cleft = (1. - smooth(bedding * 6.5)).max(1. - smooth(fault * 10.));
    let block = noise(q * Vec3::new(0.14, 0.23, 0.13));
    let chips = (noise(q * 0.73) - 0.5).abs();
    let d = (block - 0.38) * 1.38 + 0.7 * (warp - 0.38) + 0.62 * chips - 0.53 * cleft;
    (d.clamp(-0.79, 1.), 1. - 0.31 * cleft)
}

fn pos(v: &Vertex) -> Vec3 {
    Vec3::from(v.position)
}
fn face(m: &Mesh, t: &[u32]) -> [Vec3; 3] {
    [t[0], t[1], t[2]].map(|i| pos(&m.vertices[i as usize]))
}
fn normal([a, b, c]: [Vec3; 3]) -> Vec3 {
    (b - a).cross(c - a).normalize_or_zero()
}

fn strength(n: Vec3) -> f32 {
    if n == Vec3::ZERO {
        return 0.;
    }
    smooth((0.875 - n.y.abs()) / 0.50)
}

fn target(k: Kind) -> f32 {
    1.04 * k.scale()
}

fn cost(m: &Mesh, k: Kind) -> f32 {
    let mut sum = 0.;
    for t in m.indices.chunks_exact(3) {
        let [a, b, c] = face(m, t);
        let cross = (b - a).cross(c - a);
        let s = strength(cross.normalize_or_zero());
        if s > 0. {
            // Account for long thin triangles as well as projected area.
            let longest = a
                .distance_squared(b)
                .max(b.distance_squared(c))
                .max(c.distance_squared(a));
            sum += (0.55 * cross.length() + 0.13 * longest) * (0.23 + 0.77 * s);
        }
    }
    sum / target(k).powi(2)
}

pub(super) fn build(scene: &mut Scene, clearance: &clearance::TerrainClearance) -> Terrain {
    let _span = crate::profile::span("render.terrain");
    let mut terrain = Terrain {
        coarse: vec![0; scene.meshes.len()],
        ..Default::default()
    };
    let draws: Vec<_> = scene
        .meshes
        .iter()
        .enumerate()
        .filter_map(|(i, m)| {
            let k = kind(m)?;
            Some((i, k, cost(m, k)))
        })
        .collect();
    if draws.is_empty() {
        return terrain;
    }
    let total = draws.iter().map(|d| d.2).sum::<f32>();
    let support = support::Support::new(scene, clearance);
    // Limit expansion before upload. Large panoramas and busy interchange
    // sectors receive longer edges, not a first-come-first-served cut-off.
    const MAX_EXTRA_VERTICES: usize = 52000;
    let factor = (total / 20000.).sqrt().max(1.);
    for (i, k, cost) in draws {
        let m = &mut scene.meshes[i];
        let before = m.indices.len() / 3;
        let count = m.vertices.len();
        let stats = &mut terrain.stats;
        stats.input_triangles += before;
        stats.draws += 1;
        if k.surface() == Surface::Rock {
            m.tint = [1.; 4];
            for v in &mut m.vertices {
                for c in &mut v.color[..3] {
                    *c = (0.65 + 0.57 * *c).clamp(0.56, 1.14);
                }
            }
        }
        if cost > 0. {
            let limit = (MAX_EXTRA_VERTICES as f32 * cost / total).floor() as usize;
            terrain.coarse[i] = refine(
                m,
                k,
                target(k) * factor,
                limit,
                &support,
                &mut terrain.sites,
                stats,
            );
        }
        let near = m.indices.len() - terrain.coarse[i] as usize;
        stats.near_triangles += near / 3;
        stats.far_triangles += if terrain.coarse[i] > 0 {
            terrain.coarse[i] as usize / 3
        } else {
            near / 3
        };
        stats.extra_bytes += (m.vertices.len() - count) * std::mem::size_of::<Vertex>()
            + (m.indices.len() - before * 3) * 4;
    }
    terrain.stats.instances = terrain.sites.len();
    terrain
}
