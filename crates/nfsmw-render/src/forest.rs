//! Near tree instances and the distant crowns they supersede. Work on the
//! render copy before batching, while individual placements are still known.
use super::{environment_enabled, prop_instance, Mesh, Scene, Surface, Vertex};
use glam::{Mat4, Vec3};
use std::collections::{HashMap, HashSet, VecDeque};
mod gpu;
pub(super) use gpu::{Frame, Renderer};

type Id = (u32, usize);

#[derive(Debug, Clone)]
pub(super) struct Site {
    owner: u32,
    pub prop: Option<Id>,
    pub pose: Mat4,
    pub visible: bool,
    center: Vec3,
    base: Vec3,
    size: Vec3,
    species: usize,
    seed: f32,
    bare: bool,
    row: bool,
    tall: bool,
}

#[derive(Default, Debug)]
pub struct ForestAudit {
    pub crowns: usize,
    pub rows: usize,
    pub moving: usize,
    pub bare: usize,
    pub maple: usize,
    pub poplar: usize,
    pub evergreen: usize,
    pub draws: usize,
}

/// Run on the result of audit_environment_geometry. The renderer uses
/// this same extraction on the streaming worker, before remapping indices.
pub fn audit_near_forest(scene: &mut Scene) -> super::Result<ForestAudit> {
    let sites = collect(scene);
    let mut stats = ForestAudit::default();
    for s in &sites {
        if !s.center.is_finite()
            || !s.base.is_finite()
            || !s.size.is_finite()
            || s.size.min_element() <= 0.
        {
            return Err("invalid tree transform".into());
        }
        stats.crowns += 1;
        stats.rows += usize::from(s.row);
        stats.moving += usize::from(s.prop.is_some());
        stats.bare += usize::from(s.bare);
        match s.species {
            0 => stats.maple += 1,
            1 => stats.poplar += 1,
            _ => stats.evergreen += 1,
        }
    }
    stats.draws = scene
        .meshes
        .iter()
        .filter(|m| {
            Surface::classify(&m.name) == Surface::Foliage
                && m.vertices.iter().any(|v| v.color[3] >= 2.)
        })
        .count();
    Ok(stats)
}

fn species(atlas: &str) -> Option<usize> {
    Some(match atlas {
        "ORG_CT_FALLTREETOP1"
        | "ORG_CT_FALLTREE2"
        | "ORG_CT_TREELINE1"
        | "ORG_CT_FALLTREE_DEAD"
        | "ORG_CT_FALLTREE_DEAD2"
        | "ORG_BRANCH_A_MM"
        | "ORG_WIDETREE_A_MM" => 0,
        "ORG_CT_POPLARFLORA" | "ORG_CT_FARMTREES1" | "ORG_CT_TREELINE2" | "ORG_BIRCHBRH_B_LL" => 1,
        "ORG_CEDAR_JG"
        | "ORG_SPRUCE_JG"
        | "ORG_REDWOOD_LIMBS"
        | "ORG_REDWOOD_TOPS"
        | "ORG_CT_TREELINE_FIR_256"
        | "ORG_CT_TREELINE_FIR_512"
        | "PAN_TREE_01_KT"
        | "PAN_COASTALTREELINE_WH" => 2,
        s if s.starts_with("ORG_EVERGREEN_FRINGE_") => 2,
        _ => return None,
    })
}

fn bounds(points: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    points.fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(a, b), p| (a.min(p), b.max(p)),
    )
}

// Keep neighbouring crowns distinct on concatenated draws. A patch is
// never split along a fold, even where the parent tree spans several tiles.
fn groups(verts: &[Vertex]) -> Vec<(Vec3, Vec3)> {
    let mut bins: Vec<(Vec3, Vec3, Vec3, f32)> = vec![];
    for patch in verts.chunks_exact(6) {
        let (lo, hi) = bounds(patch.iter().map(|v| Vec3::from(v.position)));
        let center = (lo + hi) * 0.5;
        let width = ((hi - lo).max_element() * 0.65).clamp(1.4, 7.);
        let nearest = bins
            .iter_mut()
            .filter_map(|b| {
                let diff = (b.2 - center) * Vec3::new(1., 0.73, 1.);
                let d = diff.length_squared();
                (d < width * width).then_some((b, d))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((bin, _)) = nearest {
            bin.0 = bin.0.min(lo);
            bin.1 = bin.1.max(hi);
            bin.3 += 1.;
            bin.2 = bin.2.lerp(center, 1. / bin.3);
        } else {
            bins.push((lo, hi, center, 1.));
        }
    }
    bins.into_iter().map(|(a, b, _, _)| (a, b)).collect()
}

fn anchor(trunk: &Mesh, p: Vec3, radius: f32) -> Option<Vec3> {
    // Find the closest point on an actual woody edge. A placement pivot is
    // often the sector origin, especially for the large overhanging maples.
    let mut best = f32::MAX;
    let mut root = None;
    for tri in trunk.indices.chunks_exact(3) {
        for j in 0..3 {
            let a = Vec3::from(trunk.vertices[tri[j] as usize].position);
            let b = Vec3::from(trunk.vertices[tri[(j + 1) % 3] as usize].position);
            let t = ((p - a).dot(b - a) / a.distance_squared(b).max(1e-6)).clamp(0., 1.);
            let candidate = a.lerp(b, t);
            let d = candidate.distance_squared(p);
            if d < best {
                best = d;
                root = Some(candidate);
            }
        }
    }
    let edge = root?;
    // Sink the graft into the cross section. At a fork the nearest edge
    // may be the underside of a limb, well away from the trunk axis.
    let mut sum = Vec3::ZERO;
    let mut weight = 0.;
    for v in &trunk.vertices {
        let delta = Vec3::from(v.position) - edge;
        let w = (1. - delta.length_squared() / (radius * radius)).max(0.);
        sum += delta * w;
        weight += w;
    }
    Some(edge + (sum / weight.max(1.)).clamp_length_max(radius * 0.035))
}

/// The college tree has several independent, open five-sided ends. The UV
/// seam is duplicated, and some exporters duplicate a whole triangle. Fit
/// each top ring once, independent of triangle order and placement scale.
fn fork_tips(trunk: &Mesh) -> Vec<Vec3> {
    let (lo, hi) = bounds(trunk.vertices.iter().map(|v| Vec3::from(v.position)));
    let mut rings: Vec<Vec<Vec3>> = vec![];
    for v in &trunk.vertices {
        let p = Vec3::from(v.position);
        if v.uv[1] > 0.008 || p.y < lo.y + (hi.y - lo.y) * 0.7 {
            continue;
        }
        if let Some(ring) = rings
            .iter_mut()
            .find(|r| r[0].distance_squared(p) < 0.35 * 0.35)
        {
            if !ring.iter().any(|q| q.distance_squared(p) < 1e-6) {
                ring.push(p)
            }
        } else {
            rings.push(vec![p])
        }
    }
    let mut tips: Vec<_> = rings
        .iter()
        .filter(|r| r.len() == 5)
        .map(|r| r.iter().copied().sum::<Vec3>() / 5.)
        .collect();
    tips.sort_by(|a, b| b.y.total_cmp(&a.y));
    tips
}

fn grow_forks(sites: &mut Vec<Site>, trunk: &Mesh) {
    let tips = fork_tips(trunk);
    let Some((&leader, branches)) = tips.split_first() else {
        return;
    };
    let Some(main) = sites.last() else { return };
    if leader.y >= main.center.y + main.size.y * 0.2 || branches.len() > 4 {
        return;
    }
    // The tallest tip already enters the primary crown. Extend the side
    // limbs from just inside the wood so the joints stay covered.
    let parent = main.clone();
    for &tip in branches {
        let outward = ((tip - parent.center) * Vec3::new(1., 0., 1.)).normalize_or_zero();
        let size = parent.size * Vec3::new(0.37, 0.32, 0.37);
        let center = tip + Vec3::Y * size.y + outward * size.x * 0.45;
        sites.push(Site {
            base: tip - Vec3::Y * 0.065,
            center,
            size,
            seed: (tip.x * 0.86 + tip.z * 2.51).sin(),
            ..parent.clone()
        });
    }
}

pub(super) fn collect(scene: &mut Scene) -> Vec<Site> {
    if !environment_enabled() {
        return vec![];
    }
    collect_enabled(scene)
}

// Route original cutouts through the foliage material without disturbing
// the scene/placement prefix or the final prop tag.
fn mark_cards(mesh: &mut Mesh) {
    if mesh.name.contains(":treecards:STAND") {
        return;
    }
    if let Some(i) = mesh.name.match_indices(':').nth(2).map(|p| p.0) {
        mesh.name.insert_str(i, ":treecards:STAND");
    }
}

fn collect_enabled(scene: &mut Scene) -> Vec<Site> {
    let mut trunks = HashMap::new();
    let mut rows: HashMap<Id, VecDeque<usize>> = HashMap::new();
    for (i, m) in scene.meshes.iter_mut().enumerate() {
        if m.name.ends_with(":Trunk:STAND") {
            let mut f = m.name.split(':');
            if let (Some(a), Some(b)) = (
                f.next().and_then(|s| s.parse().ok()),
                f.next().and_then(|s| s.parse().ok()),
            ) {
                rows.entry((a, b)).or_default().push_back(i);
            }
        } else if let Some(src) = &m.environment {
            // Columnar cypresses and junipers have their own silhouettes.
            // Keep those at every distance. Only the XO cards need routing.
            // One CypressClump draw can span several rows and dozens of trunks.
            if src.atlas.as_ref() == "ORG_TREE_CYPRESS" && m.name.contains(":XO_CT_CYPRESS") {
                mark_cards(m);
            } else if src.atlas.contains("TRUNK") || src.atlas.contains("BARK") {
                trunks.insert((src.scene, src.placement), i);
            }
        }
    }
    let mut out = Vec::new();
    let mut tagged = vec![];
    let mut converted = HashSet::new();
    for (i, m) in scene.meshes.iter().enumerate() {
        let Some(src) = &m.environment else { continue };
        let atlas = src.atlas.as_ref();
        let Some(mut kind) = species(atlas) else {
            continue;
        };
        let original_cards = m.name.contains(":XT_BIRCHA") && atlas == "ORG_BIRCHBRH_B_LL";
        if (!original_cards && Surface::classify(&m.name) != Surface::Foliage)
            || m.indices.is_empty()
        {
            continue;
        }
        let key = (src.scene, src.placement);
        let row = atlas.contains("_TREELINE")
            || atlas.starts_with("PAN_")
            || atlas.contains("EVERGREEN_FRINGE");
        let bare = atlas.contains("DEAD");
        let stand = m.name.contains(":treecards:STAND");
        let mut stems = None;
        let spans = if row {
            let Some(index) = rows.get_mut(&key).and_then(VecDeque::pop_front) else {
                continue;
            };
            let vertices = &scene.meshes[index].vertices;
            let n = vertices.len() / 15;
            if n == 0 || m.vertices.len() % n != 0 {
                continue;
            }
            stems = Some(vertices);
            m.vertices
                .chunks(m.vertices.len() / n)
                .map(|patch| bounds(patch.iter().map(|v| Vec3::from(v.position))))
                .collect()
        } else if stand && !bare && !m.name.contains("CAMPUSSMACKTREE") {
            if m.name.contains("TREEMAPLEX") {
                kind = 0;
            }
            groups(&m.vertices)
        } else {
            // Panel recovery can fail on clipped or over-budget stands.
            // Their combined bounds never describe an individual crown.
            if [
                "DEINST",
                "TREECANOPY",
                "TREEFILLER",
                "TREEMAPLEX",
                "TREELINE",
            ]
            .iter()
            .any(|part| m.name.contains(part))
            {
                continue;
            }
            vec![bounds(
                m.indices
                    .iter()
                    .map(|&i| Vec3::from(m.vertices[i as usize].position)),
            )]
        };
        let first = out.len();
        let tall = !stand && kind == 2 && spans.iter().any(|(lo, hi)| hi.y - lo.y > 20.);
        for (j, (lo, hi)) in spans.into_iter().enumerate() {
            let center = (lo + hi) * 0.5;
            let mut size = (hi - lo) * 0.5;
            if size.max_element() < 0.12 || !size.is_finite() {
                continue;
            }
            let w = size.x.max(size.z);
            size = size
                .max(Vec3::new(w * 0.62, 0.35, w * 0.62))
                .max(Vec3::splat(0.25));
            let foot = Vec3::new(center.x, lo.y, center.z);
            let base = if let Some(stems) = stems {
                let section = &stems[j * 15..j * 15 + 4];
                let root = section.iter().map(|v| Vec3::from(v.position)).sum::<Vec3>() * 0.25;
                Vec3::new(root.x, foot.y.max(root.y), root.z)
            } else {
                let large = m.name.contains("TREEMAPLEX");
                let graft = foot.lerp(center, if large { 0.33 } else { 0.14 });
                trunks
                    .get(&key)
                    .and_then(|&t| anchor(&scene.meshes[t], graft, (w * 0.55).clamp(0.6, 3.2)))
                    .filter(|p| large || !stand || p.distance(foot) < (w * 2.).clamp(2., 15.))
                    .unwrap_or(foot)
            };
            let seed = (center.x * 4.43 + center.z * 7.86 + center.y * 0.37).sin();
            out.push(Site {
                owner: src.scene,
                prop: prop_instance(&m.name),
                pose: Mat4::IDENTITY,
                visible: true,
                center,
                base,
                size,
                species: kind,
                seed,
                bare,
                row,
                tall,
            });
        }
        if out.len() > first {
            if kind == 0 && !stand && !bare && out.len() == first + 1 {
                if let Some(&t) = trunks.get(&key) {
                    let trunk = &scene.meshes[t];
                    if trunk
                        .environment
                        .as_ref()
                        .is_some_and(|s| s.atlas.as_ref() == "ORG_TREE_DEC1TRUNK")
                    {
                        grow_forks(&mut out, trunk);
                    }
                }
            }
            tagged.push((i, original_cards, tall));
            converted.insert(key);
        }
    }
    for (i, original_cards, tall) in tagged {
        let mesh = &mut scene.meshes[i];
        for v in &mut mesh.vertices {
            v.color[3] = if tall { 3. } else { 2. };
        }
        if original_cards {
            mark_cards(mesh);
        } else if mesh.name.contains(":treeleaves") {
            mesh.name = mesh.name.replace(":treeleaves", ":treecards");
        }
    }
    // Legacy additive sprays in a second mesh would show through the new
    // crown. Keep those only on trees without a botanical replacement.
    scene.meshes.retain(|m| {
        if !m.name.contains(":XT_BRANCH:") || !m.name.ends_with(":DETAIL") {
            return true;
        }
        let mut f = m.name.split(':');
        let key = (
            f.next().and_then(|s| s.parse().ok()),
            f.next().and_then(|s| s.parse().ok()),
        );
        !matches!(key,(Some(a),Some(b)) if converted.contains(&(a,b)))
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EnvironmentAlpha, EnvironmentSource, Texture};

    fn patch(name: &str, atlas: &str, x: f32, height: f32) -> Mesh {
        let verts = [
            [x - 0.2, 0., 0.],
            [x + 0.2, 0., 0.],
            [x - 0.2, height, 0.],
            [x + 0.2, height, 0.],
        ];
        Mesh {
            name: format!("129:30:{name}"),
            vertices: verts
                .map(|position| Vertex {
                    position,
                    normal: [0., 0., 1.],
                    uv: [0.; 2],
                    color: [1.; 4],
                })
                .to_vec(),
            indices: vec![0, 1, 2, 2, 1, 3],
            texture: Texture {
                width: 1,
                height: 1,
                rgba: vec![255; 4].into(),
            },
            tint: [1.; 4],
            transparent: false,
            environment: Some(EnvironmentSource {
                catalog_id: "trees".into(),
                disk: 169,
                scene: 129,
                placement: 30,
                solid: 1,
                draw: 0,
                atlas: atlas.into(),
                texture_key: 0,
                fingerprint: [0; 32],
                alpha: EnvironmentAlpha::Cutout,
                local_to_world: Mat4::IDENTITY,
                model_lods: None,
                model_bounds: None,
            }),
        }
    }

    #[test]
    fn columnar_rows_keep_their_individual_cutouts_and_original_pose() {
        // Scene 1012, placement 274 has cypress clumps spread over 80 m
        // in a single draw. The unmerged clumps also have several stems.
        for (name, atlas) in [
            (
                "XO_CT_CYPRESSCLUMP_1B_00_DEINST1_J12:treecards",
                "ORG_TREE_CYPRESS",
            ),
            ("XO_CT_CYPRESSCLUMP_1A_00:treecards", "ORG_TREE_CYPRESS"),
            ("XO_CT_CYPRESS_1B_00:treeleaves", "ORG_TREE_CYPRESS"),
            ("XT_TREECYPRESS_1A_MM_00:treeleaves", "ORG_CYPRESS_A_MM"),
            (
                "XT_CT_JUNIPERROWA_1B_00:treecards:STAND",
                "ORG_CT_JUNIPER_A",
            ),
            ("XT_TREEWIDE_DEINST1:treeleaves", "ORG_WIDETREE_A_MM"),
        ] {
            let mut cards = patch(name, atlas, 128., 13.);
            cards
                .vertices
                .extend(patch(name, atlas, 208., 13.).vertices);
            cards.indices.extend([4, 5, 6, 6, 5, 7]);
            cards.name.push_str(":m63");
            let mut scene = Scene {
                meshes: vec![cards.clone()],
            };
            assert!(collect_enabled(&mut scene).is_empty(), "{name}");
            let kept = &scene.meshes[0];
            assert_eq!(Surface::classify(&kept.name), Surface::Foliage);
            assert_eq!(prop_instance(&kept.name), Some((129, 30)));
            assert_eq!(kept.indices, cards.indices);
            assert_eq!(
                bytemuck::cast_slice::<_, u8>(&kept.vertices),
                bytemuck::cast_slice::<_, u8>(&cards.vertices)
            );
        }
    }

    #[test]
    fn overhanging_forks_follow_actual_wood_and_keep_their_pose() {
        let trunk = patch("XT_TREEMAPLEX:Trunk", "ORG_MAPLEBARK_A_LL", 12., 12.);
        let mut leaf = patch(
            "XT_TREEMAPLEX:treecards:STAND:m63",
            "ORG_CT_FALLTREE2",
            0.,
            3.,
        );
        leaf.vertices.extend_from_within(0..2);
        let mut other = leaf.vertices.clone();
        for v in &mut other {
            v.position[0] += 22.;
        }
        leaf.vertices.extend(other);
        let mut scene = Scene {
            meshes: vec![trunk, leaf],
        };
        let sites = collect_enabled(&mut scene);
        assert_eq!(sites.len(), 2);
        for s in sites {
            assert_eq!(s.prop, Some((129, 30)));
            assert!((s.base.x - 12.).abs() < 0.21);
            assert!(!s.tall);
        }
        assert!(scene.meshes[0].vertices.iter().all(|v| v.color[3] == 1.));
        assert!(scene.meshes[1].vertices.iter().all(|v| v.color[3] == 2.));
    }

    #[test]
    fn fork_rings_are_joined_across_duplicate_vertices() {
        let mut trunk = patch("XT_CT_FALLTREES:Trunk", "ORG_TREE_DEC1TRUNK", 0., 7.);
        let mut point = trunk.vertices[0];
        trunk.vertices.truncate(2);
        let tips = [
            Vec3::new(0., 7., 0.),
            Vec3::new(2., 6., 0.),
            Vec3::new(-1., 5., 0.),
        ];
        for tip in tips {
            for i in 0..=5 {
                let (s, c) = (i as f32 * std::f32::consts::TAU / 5.).sin_cos();
                point.position = (tip + Vec3::new(s, 0., c) * 0.06).to_array();
                trunk.vertices.extend([point, point]);
            }
        }
        let rings = fork_tips(&trunk);
        assert_eq!(rings.len(), 3);
        assert!(rings.iter().zip(tips).all(|(p, q)| p.distance(q) < 0.0001));
    }

    #[test]
    fn remote_evergreen_uses_longer_transition_but_ground_plants_are_untouched() {
        let cedar = patch("XT_CEDARM:treeleaves", "ORG_CEDAR_JG", 0., 57.);
        let grass = patch("XT_GRASSB:treeleaves", "ORG_BIRCHBRH_B_LL", 14., 1.);
        let mut scene = Scene {
            meshes: vec![cedar, grass],
        };
        let sites = collect_enabled(&mut scene);
        assert_eq!(sites.len(), 1);
        assert!(sites[0].tall);
        assert!(scene.meshes[0].vertices.iter().all(|v| v.color[3] == 3.));
        assert!(scene.meshes[1].vertices.iter().all(|v| v.color[3] == 1.));
    }
}
