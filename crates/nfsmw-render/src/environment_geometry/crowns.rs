//! Replace individual tree billboards with layered crowns and near boughs.
use super::*;
use crate::indexed_bounds;
#[path = "foliage_art.rs"]
mod foliage_art;
#[path = "foliage_stands.rs"]
mod stands;
use foliage_art::Species;

// One curved main bough, two offshoots, three folded sprays. Scale the
// number of boughs across dense groves instead of dropping trees in file order.
const PER_BOUGH: usize = 5 * (3 + 2 + 2) + 3 * 6;
const VERTEX_BUDGET: usize = 16_384;
// A separate ceiling for permanent foliage, including the vertices that
// replace the original cards. A dense grove receives fewer, larger clusters.
const CROWN_BUDGET: usize = 24_576;
const PATCH: usize = 9;

fn empty(source: &Mesh, label: &str) -> Mesh {
    let src = source.environment.as_ref().unwrap();
    Mesh {
        environment: None,
        name: format!("{}:{}:XT_BRANCH:{}:DETAIL", src.scene, src.placement, label),
        texture: source.texture.clone(),
        tint: source.tint,
        transparent: false,
        vertices: vec![],
        indices: vec![],
    }
}

// The original trunk can lean or fork high above its placement pivot.
// Intersect the trunk at the branch's height to get a real attachment
// point. Pick the crossing closest to the stem axis, not a remote twig.
fn attachment(trunk: &Mesh, guide: Vec3) -> Option<Vec3> {
    let mut nearest = None;
    let mut best = f32::INFINITY;
    for tri in trunk.indices.chunks_exact(3) {
        let p = [tri[0], tri[1], tri[2]].map(|i| Vec3::from(trunk.vertices[i as usize].position));
        for i in 0..3 {
            let (a, b) = (p[i], p[(i + 1) % 3]);
            if (a.y > guide.y) == (b.y > guide.y) {
                continue;
            }
            let point = a.lerp(b, (guide.y - a.y) / (b.y - a.y));
            let d = guide.distance_squared(point);
            if d < best {
                best = d;
                nearest = Some(point);
            }
        }
    }
    nearest
}

fn limb(mesh: &mut Mesh, spine: &[(Vec3, f32)], color: Vec3) {
    let mut distance = 0.;
    for (j, &(point, radius)) in spine.iter().enumerate() {
        let before = spine[j.saturating_sub(1)].0;
        let after = spine[(j + 1).min(spine.len() - 1)].0;
        let axis = (after - before).normalize();
        let x = axis.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
        let y = axis.cross(x);
        distance += before.distance(point);
        let base = mesh.vertices.len() as u32;
        for i in 0..=4 {
            let u = i as f32 * 0.25;
            let (s, c) = (u * std::f32::consts::TAU).sin_cos();
            let n = c * x + s * y;
            mesh.vertices.push(Vertex {
                position: (point + n * radius).to_array(),
                normal: n.to_array(),
                uv: [u, distance * 0.62],
                color: color.extend(1.).to_array(),
            });
            if j > 0 && i > 0 {
                let k = base + i;
                mesh.indices.extend([k - 6, k - 5, k, k - 6, k, k - 1]);
            }
        }
    }
}

/// Smaller shoots on the near branches use the existing wind and fade marker.
fn spray(mesh: &mut Mesh, center: Vec3, across: Vec3, rise: Vec3, color: Vec3) {
    let base = mesh.vertices.len() as u32;
    let face = across.cross(rise).normalize();
    let crease = face * (0.48 * across.length());
    for i in 0..3 {
        let u = i as f32 * 0.5;
        // Hinge at the woody tip. Lifting the centre off the branch leaves
        // a visible gap when the cluster turns edge-on against the sky.
        let shift = if i == 1 { Vec3::ZERO } else { -crease };
        for v in [0., 1.] {
            let relative = across * (u * 2. - 1.) + rise * (1. - v * 2.);
            let n = (face + relative.normalize() * 0.48 + Vec3::Y * 0.25).normalize();
            mesh.vertices.push(Vertex {
                position: (center + relative + shift).to_array(),
                normal: n.to_array(),
                uv: [u, v],
                color: (color * (1.06 - 0.19 * v)).extend(-1.).to_array(),
            });
        }
    }
    for i in [base, base + 2] {
        mesh.indices.extend([i, i + 1, i + 2, i + 1, i + 3, i + 2]);
    }
}

fn grow(trunk: &Mesh, leaves: &Mesh, count: usize, bark: &mut Mesh, sprays: &mut Mesh) {
    let tree = indexed_bounds(trunk);
    let crown = indexed_bounds(leaves);
    let lo = crown.center - crown.extent;
    let hi = crown.center + crown.extent;
    let radius = crown.extent.x.min(crown.extent.z);
    let foot = tree.center.y - tree.extent.y;
    let start = (foot + 3.9).max(lo.y + crown.extent.y * 0.28);
    let end = (tree.center.y + tree.extent.y * 0.79).min(hi.y - 0.7);
    if !(1.1..=28.).contains(&radius) || end <= start + 0.5 || count == 0 {
        return;
    }
    let pine = ["CEDAR", "SPRUCE", "REDWOOD"]
        .iter()
        .any(|s| leaves.name.contains(s));
    let near_stem = indexed_color(trunk);
    let foliage = indexed_color(leaves);
    let yaw = (tree.center.x * 11.19 + tree.center.z * 7.33).sin() * 3.1;
    for i in 0..count {
        // Golden-angle layers avoid regular spokes on adjacent trees.
        let a = i as f32 * 2.399_963 + yaw;
        let t = (i as f32 + 0.5) / count as f32;
        let (s, c) = a.sin_cos();
        let direction = Vec3::new(c, 0., s);
        let side = direction.cross(Vec3::Y);
        let h = start + t * (end - start);
        let guide = Vec3::new(tree.center.x, h, tree.center.z);
        let Some(anchor) = attachment(trunk, guide) else {
            continue;
        };
        let spread = if pine {
            0.63 - 0.36 * t
        } else {
            0.51 + 0.17 * (t * 3.46).sin()
        };
        let y = if pine {
            h - 0.22 + t * (hi.y - end) * 0.46
        } else {
            h + t * (hi.y - end) * 0.65 + 0.76
        };
        let target = Vec3::new(crown.center.x, y, crown.center.z)
            + direction * radius * spread * (1. + 0.137 * (a * 3.4).sin());
        let elbow = anchor.lerp(target, 0.49)
            + Vec3::Y * if pine { 0.23 } else { -0.24 }
            + side * (0.067 * radius * (a * 2.1).cos());
        let r = (0.013 * radius * (1. - t * 0.48)).clamp(0.034, 0.129);
        let size = radius * if pine { 0.14 - 0.069 * t } else { 0.142 };
        let left = elbow.lerp(target, 0.62) + side * size * 1.34 + Vec3::Y * size * 0.32;
        let right = elbow.lerp(target, 0.76) - side * size * 1.26 - Vec3::Y * size * 0.37;
        let tip = target + direction * (size * 0.42);
        // Keep the new silhouette inside the original crown in every view.
        // Use a guard band for the curved card, wind and leaf motion.
        let allowance = Vec3::splat(size * 1.55 + 0.09);
        if [tip, left, right].iter().any(|p| {
            (*p - allowance).cmplt(lo).any()
                || (*p + allowance).cmpgt(hi).any()
                || p.y - allowance.y < foot + if pine { 3.45 } else { 4.95 }
        }) {
            continue;
        }
        let main = [(anchor, r), (elbow, r * 0.68), (tip, 0.009)];
        let forks = [
            [(elbow, r * 0.46), (left, 0.008)],
            [(elbow, r * 0.41), (right, 0.007)],
        ];
        // Degenerate or vertical paths have no stable horizontal basis.
        let stable = |a: Vec3, b: Vec3| (a - b).cross(Vec3::Y).length_squared() > 0.0025;
        if !stable(anchor, elbow)
            || !stable(elbow, tip)
            || !stable(anchor, tip)
            || !stable(elbow, left)
            || !stable(elbow, right)
        {
            continue;
        }
        limb(bark, &main, near_stem);
        for fork in forks {
            limb(bark, &fork, near_stem * 0.91);
        }
        for (center, angle) in [(tip, 0.), (left, 0.87), (right, -0.94)] {
            let (sin, cos) = (angle + 0.18 * (a * 1.57).sin()).sin_cos();
            let across = side * cos + direction * sin;
            let up = Vec3::Y * if pine { 0.51 } else { 0.87 }
                - (direction * cos - side * sin) * if pine { 0.74 } else { 0.4 };
            let shade = 0.71 + 0.32 * t + 0.09 * sin;
            spray(sprays, center, across * size, up * size, foliage * shade);
        }
    }
}

fn indexed_color(mesh: &Mesh) -> Vec3 {
    mesh.indices
        .iter()
        .map(|&i| {
            let [r, g, b, _] = mesh.vertices[i as usize].color;
            Vec3::new(r, g, b)
        })
        .sum::<Vec3>()
        / mesh.indices.len() as f32
}

fn species(leaf: &Mesh) -> Option<Species> {
    // Some meshes are actually whole stands with many stems and one shared
    // canopy. An ellipsoid would erase the path between the trees.
    if leaf.name.contains("TREECANOPY") || leaf.name.contains("TREEMAPLEX") {
        return None;
    }
    let src = leaf.environment.as_ref()?;
    match src.atlas.as_ref() {
        "ORG_CEDAR_JG" | "ORG_SPRUCE_JG" | "ORG_REDWOOD_LIMBS" | "ORG_REDWOOD_TOPS" => {
            Some(Species::Evergreen)
        }
        "ORG_CT_FALLTREETOP1" | "ORG_CT_FALLTREE2" => Some(Species::Maple),
        "ORG_CT_POPLARFLORA" | "ORG_CT_FARMTREES1" => Some(Species::Poplar),
        _ => None,
    }
}

/// The entire source draw is replaced at its own index. Preserve metadata,
/// baked light, world-space extents and material routing. Unlike near shoots,
/// this geometry has positive alpha and stays visible at driving distances.
fn crown(trunk: &Mesh, original: &Mesh, count: usize) -> Option<Mesh> {
    let species = species(original)?;
    let tree = indexed_bounds(trunk);
    let leaves = indexed_bounds(original);
    let mut lo = leaves.center - leaves.extent + Vec3::splat(0.10);
    let mut hi = leaves.center + leaves.extent - Vec3::splat(0.10);
    // Wide crowns beside storefronts have low, mostly transparent source
    // quads. Keep the main leaf mass above windows and the driving view.
    let needle = species == Species::Evergreen;
    let foot = tree.center.y - tree.extent.y;
    let clearance = if needle {
        3.55
    } else {
        (0.32 * (hi.y - foot)).clamp(5.5, 8.5)
    };
    lo.y = lo.y.max(foot + clearance);
    let src = original.environment.as_ref()?;
    // Redwoods submit a separate top and skirt, with overlapping bounds.
    // Divide their height so the same trunk does not grow two full crowns.
    let mut width = 1.;
    let mut count = count.min(44);
    match src.atlas.as_ref() {
        "ORG_REDWOOD_TOPS" => {
            lo.y += 0.53 * (hi.y - lo.y);
            width = 0.65;
            count = count.min(20);
        }
        "ORG_REDWOOD_LIMBS" => {
            hi.y -= 0.23 * (hi.y - lo.y);
            count = count.min(36);
        }
        _ => {}
    }
    let center = (lo + hi) * 0.5;
    let radius = (hi - lo) * 0.5;
    if count < 14 || radius.min_element() < 0.85 || radius.max_element() > 32. {
        return None;
    }
    let mut mesh = Mesh {
        // :treecards still selects Surface::Foliage but avoids the legacy
        // extra crossed-card generator reserved for unmodified :treeleaves.
        name: original.name.replace(":treeleaves", ":treecards"),
        environment: original.environment.clone(),
        vertices: Vec::with_capacity(count * PATCH),
        indices: Vec::with_capacity(count * 24),
        texture: species.texture(),
        tint: original.tint,
        transparent: false,
    };
    let ambient = indexed_color(original);
    let phase = (center.x * 7.37 + center.z * 4.83).sin() * std::f32::consts::PI;
    let scale = (44. / count as f32).sqrt().min(1.45);
    for i in 0..count {
        let t = i as f32 / (count - 1) as f32;
        let angle = phase + i as f32 * 2.399_963;
        let (s, c) = angle.sin_cos();
        let outward = Vec3::new(c, 0., s);
        let side = Vec3::Y.cross(outward);
        let (roll, bend) = (angle * 3.71).sin_cos();
        let profile = if needle {
            1. - t * 0.61
        } else {
            0.76 + 0.24 * (t * std::f32::consts::PI).sin()
        };
        let reach = profile * width;
        // The inner whorl blocks gaps straight through the trunk. The
        // outer shoots sweep up, fan out and droop toward their margins.
        let inner = i % 4 == 2;
        let ring = if inner { 0.13 } else { 0.43 + 0.13 * roll };
        let spread = (if needle { 0.48 } else { 0.41 } + 0.09 * bend) * scale;
        // A tall cedar has a much greater ratio of height to spread. Keep
        // the needle clusters short enough to read as individual layers.
        let lift = (if needle { 0.165 } else { 0.26 } + 0.060 * roll) * scale;
        let y = (2. * t - 1.) * (0.94 - lift);
        let shade = ambient * (0.76 + 0.39 * t + 0.14 * bend) * if inner { 0.75 } else { 1. };
        let base = mesh.vertices.len() as u32;
        for row in 0..3 {
            let v = row as f32 * 0.5;
            let along = 1. - 2. * v;
            for col in 0..3 {
                let u = col as f32 * 0.5;
                let edge = u * 2. - 1.;
                let bow = 0.09 * (1. - edge * edge) + 0.08 * (1. - along * along);
                let (radial, lateral) = if needle {
                    // Grow outwards from the trunk. A narrow attachment and
                    // broad, hanging end keep isolated side views connected.
                    let sweep = if inner { 0.56 } else { 0.81 + roll * 0.11 };
                    (
                        0.025 + v * sweep + bow * 0.72,
                        edge * spread * (0.18 + 0.83 * v) + 0.087 * roll * v,
                    )
                } else {
                    (
                        ring + bow + along * (0.04 + bend * 0.22 - 0.15 * (2. * t - 1.)),
                        edge * spread * (1. - 0.19 * along * along) + 0.12 * roll * along,
                    )
                };
                let mut offset = (outward * radial + side * lateral) * reach;
                // Round off tips near the boundary without flattening them
                // onto the sides of the source bounding box.
                let len = offset.length();
                if len > 0.86 {
                    offset *= (1. - 0.14 / (1. + (len - 0.86) / 0.14)) / len;
                }
                offset.y = y + lift
                    * (along * (1. - 0.18 * edge * edge)
                        + 0.14 * edge * bend
                        + 0.1 * (1. - along * along));
                let n = (outward + side * edge * 0.81 + Vec3::Y * (0.44 * along + 0.68 * offset.y))
                    .normalize();
                mesh.vertices.push(Vertex {
                    position: (center + offset * radius).to_array(),
                    normal: n.to_array(),
                    uv: [if roll < 0. { u } else { 1. - u }, v],
                    color: (shade * (1.13 - 0.32 * v)).extend(1.).to_array(),
                });
            }
        }
        for k in [base, base + 1, base + 3, base + 4] {
            mesh.indices.extend([k, k + 3, k + 1, k + 1, k + 3, k + 4]);
        }
    }
    Some(mesh)
}

pub(super) fn enhance(scene: &mut Scene) {
    stands::rebuild(scene);
    let mut trunks = HashMap::new();
    let mut leaves = Vec::new();
    for (index, m) in scene.meshes.iter().enumerate() {
        let Some(src) = &m.environment else { continue };
        if src.model_lods.is_some()
            || !m.name.contains(":XT_")
            || [
                "DEINST", "TREELINE", "DEAD", "BUSH", "GRASS", ":m63", ":breaker",
            ]
            .iter()
            .any(|s| m.name.contains(s))
        {
            continue;
        }
        let id = (src.scene, src.placement, src.solid);
        if m.name.contains(":treeleaves") {
            leaves.push((id, index));
        } else if m.name.to_ascii_uppercase().contains("TRUNK") || m.name.contains(":Giant Cedar") {
            trunks.insert(id, index);
        }
    }
    leaves.retain(|(id, _)| trunks.contains_key(id));
    let n = (VERTEX_BUDGET / PER_BOUGH / leaves.len().max(1)).min(19);
    let patches = CROWN_BUDGET / PATCH / leaves.len().max(1);
    let mut additions = vec![];
    for (id, index) in leaves {
        let trunk = &scene.meshes[trunks[&id]];
        let leaf = &scene.meshes[index];
        let mut bark = empty(trunk, "Trunk");
        let mut sprays = empty(leaf, "treecards");
        grow(trunk, leaf, n, &mut bark, &mut sprays);
        if let Some(canopy) = crown(trunk, leaf, patches) {
            sprays.texture = canopy.texture.clone();
            scene.meshes[index] = canopy;
        }
        if !bark.indices.is_empty() {
            additions.push(bark);
            additions.push(sprays);
        }
    }
    scene.meshes.extend(additions);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EnvironmentSource;

    fn tree(stem: bool) -> Mesh {
        let positions = if stem {
            [
                [-0.3, 0., 0.],
                [0.3, 0., 0.],
                [0.5, 12., 0.],
                [-0.1, 12., 0.],
            ]
        } else {
            [[-7., 1., -7.], [7., 1., 7.], [7., 20., 7.], [-7., 20., -7.]]
        };
        let name = if stem {
            "Trunk_CollegeTrees"
        } else {
            "treeleaves"
        };
        Mesh {
            name: format!("101:6:XT_CT_FALLTREES:{name}"),
            vertices: positions
                .map(|position| Vertex {
                    position,
                    normal: Vec3::Z.to_array(),
                    uv: [0.; 2],
                    color: [0.25, 0.26, 0.22, 1.],
                })
                .to_vec(),
            indices: vec![0, 1, 2, 2, 3, 0],
            environment: Some(EnvironmentSource {
                catalog_id: "tree".into(),
                disk: 141,
                scene: 101,
                placement: 6,
                solid: 123,
                draw: u32::from(!stem),
                atlas: if stem { name } else { "ORG_CT_FALLTREETOP1" }.into(),
                texture_key: 1,
                fingerprint: [1; 32],
                alpha: if stem {
                    EnvironmentAlpha::Opaque
                } else {
                    EnvironmentAlpha::Cutout
                },
                local_to_world: glam::Mat4::IDENTITY,
                model_lods: None,
                model_bounds: None,
            }),
            texture: Texture {
                width: 1,
                height: 1,
                rgba: Arc::from([255; 4]),
            },
            tint: [1.; 4],
            transparent: false,
        }
    }

    #[test]
    fn leaned_stem_has_tapered_limbs_and_species_sprays_in_the_original_canopy() {
        let mut scene = Scene {
            meshes: vec![tree(false), tree(true)],
        };
        let original = indexed_bounds(&scene.meshes[0]);
        enhance(&mut scene);
        assert_eq!(scene.meshes.len(), 4);
        let (wood, foliage) = (&scene.meshes[2], &scene.meshes[3]);
        assert!(wood.vertices.len() >= 5 * 35);
        assert_eq!(wood.vertices.len() / 35, foliage.vertices.len() / 18);
        assert_eq!(
            wood.vertices.len() + foliage.vertices.len(),
            foliage.vertices.len() / 18 * PER_BOUGH
        );
        for mesh in [wood, foliage] {
            assert!(mesh.environment.is_none());
            assert!(mesh
                .indices
                .iter()
                .all(|&i| (i as usize) < mesh.vertices.len()));
            assert!(mesh.vertices.iter().all(|v| {
                let p = Vec3::from(v.position);
                Vec3::from(v.normal).is_normalized()
                    && p.y > 3.45
                    && (p - original.center).abs().cmple(original.extent).all()
            }));
        }
        assert!(foliage.vertices.iter().all(|v| v.color[3] < 0.));
        assert!(Arc::ptr_eq(
            &foliage.texture.rgba,
            &scene.meshes[0].texture.rgba
        ));
    }

    #[test]
    fn replacement_is_curved_persistent_and_uses_the_foliage_pipeline() {
        let leaf = tree(false);
        let mut scene = Scene {
            meshes: vec![tree(true), leaf.clone()],
        };
        let bounds = indexed_bounds(&leaf);
        enhance(&mut scene);
        let main = &scene.meshes[1];
        assert_eq!(main.environment.as_ref().unwrap().fingerprint, [1; 32]);
        assert!(!Arc::ptr_eq(&leaf.texture.rgba, &main.texture.rgba));
        assert_eq!(main.texture.width, 512);
        assert_eq!(main.vertices.len(), PATCH * 44);
        assert_eq!(main.indices.len(), 24 * 44);
        assert!(main.vertices.iter().all(|v| {
            let p = Vec3::from(v.position);
            v.color[3] == 1.
                && Vec3::from(v.normal).is_normalized()
                && p.y >= 3.45
                && (p - bounds.center).abs().cmple(bounds.extent).all()
        }));
        for patch in main.vertices.chunks_exact(PATCH) {
            let p = |i: usize| Vec3::from(patch[i].position);
            let face = (p(2) - p(0)).cross(p(6) - p(0)).normalize();
            assert!(face.dot(p(4) - p(0)).abs() > 0.01);
        }
        for mesh in [main, &scene.meshes[3]] {
            let surface = crate::Surface::classify(&mesh.name);
            assert_eq!(surface, crate::Surface::Foliage);
            let mut copy = mesh.clone();
            crate::vegetation::add_sprays(&mut copy, surface);
            assert_eq!(copy.indices.len(), mesh.indices.len());
        }
        let first_pass = scene.meshes.len();
        enhance(&mut scene);
        assert_eq!(scene.meshes.len(), first_pass);
    }

    #[test]
    fn dense_grove_shares_budget_across_all_stems() {
        let mut scene = Scene { meshes: vec![] };
        for placement in 0..145 {
            for stem in [true, false] {
                let mut mesh = tree(stem);
                let src = mesh.environment.as_mut().unwrap();
                src.placement = placement;
                if !stem {
                    src.atlas = "ORG_CEDAR_JG".into();
                }
                scene.meshes.push(mesh);
            }
        }
        let source_count = scene.meshes.len();
        enhance(&mut scene);
        let (source, detail) = scene.meshes.split_at(source_count);
        let main_vertices = source
            .iter()
            .skip(1)
            .step_by(2)
            .map(|m| {
                assert!(m.name.ends_with(":treecards"));
                m.vertices.len()
            })
            .sum::<usize>();
        assert!(main_vertices <= CROWN_BUDGET);
        assert!(detail.iter().map(|m| m.vertices.len()).sum::<usize>() <= VERTEX_BUDGET);
    }

    #[test]
    fn groups_without_uvs_unknown_sheets_and_existing_model_lods_keep_their_primary_draw() {
        for scenario in 0..3 {
            let mut leaf = tree(false);
            match scenario {
                0 => leaf.name = "101:6:XT_CT_TREECANOPY_1A:treeleaves".into(),
                1 => leaf.environment.as_mut().unwrap().atlas = "OTHER".into(),
                _ => leaf.environment.as_mut().unwrap().model_lods = Some([6; 3]),
            }
            let mut scene = Scene {
                meshes: vec![leaf.clone(), tree(true)],
            };
            enhance(&mut scene);
            assert_eq!(scene.meshes[0].name, leaf.name);
            assert!(Arc::ptr_eq(
                &scene.meshes[0].texture.rgba,
                &leaf.texture.rgba
            ));
        }
    }

    fn strip() -> Mesh {
        let mut mesh = tree(false);
        mesh.name = "101:6:XT_CT_TREELINE1Z_1B_00_DEINST1_P16:treecards".into();
        mesh.environment.as_mut().unwrap().atlas = "ORG_CT_TREELINE1".into();
        for (v, uv) in mesh
            .vertices
            .iter_mut()
            .zip([[0., 1.], [0.25, 1.], [0.25, 0.], [0., 0.]])
        {
            v.uv = uv;
        }
        mesh
    }

    #[test]
    fn split_indices_and_interleaved_panels_become_separate_tapered_trees() {
        let mut mesh = strip();
        let mut second = mesh.vertices.clone();
        for v in &mut second {
            v.position[0] += 31.;
        }
        mesh.vertices.extend(second);
        mesh.vertices.extend_from_within(0..8);
        mesh.indices = vec![0, 1, 2, 4, 5, 6, 10, 11, 8, 14, 15, 12];
        let mut scene = Scene { meshes: vec![mesh] };
        enhance(&mut scene);
        assert_eq!(scene.meshes.len(), 2);
        let (leaf, wood) = (&scene.meshes[0], &scene.meshes[1]);
        assert_eq!(
            crate::Surface::classify(&leaf.name),
            crate::Surface::Foliage
        );
        assert_eq!(crate::Surface::classify(&wood.name), crate::Surface::Bark);
        assert_eq!(wood.vertices.len(), 30);
        assert!(leaf.name.ends_with(":treecards:STAND"));
        assert!(wood.name.ends_with(":Trunk:STAND"));
        assert_eq!(leaf.vertices.len(), 6 * 24);
        for (i, spray) in leaf.indices.chunks_exact(12).enumerate() {
            assert_eq!(
                spray,
                [0, 1, 2, 1, 3, 2, 2, 3, 4, 3, 5, 4].map(|k| k + 6 * i as u32)
            );
        }
        for v in &leaf.vertices {
            let [x, y, _] = v.position;
            assert!(x < 11. || x > 20.);
            assert!((4.6..=20.).contains(&y));
            assert!(Vec3::from(v.normal).is_normalized());
        }
        let spread = leaf
            .vertices
            .iter()
            .map(|v| {
                let [x, _, z] = v.position;
                (x - if x > 20. { 31. } else { 0. } - z).abs()
            })
            .fold(0., f32::max);
        assert!(spread > 2.);
        enhance(&mut scene);
        assert_eq!(scene.meshes.len(), 2);
    }

    #[test]
    fn mobile_campus_tree_keeps_owner_and_pose_without_a_static_stem() {
        let mut mesh = strip();
        mesh.name = "101:6:XO_CT_CAMPUSSMACKTREEB_1B_JG_00:treeleaves:m63".into();
        mesh.environment.as_mut().unwrap().atlas = "ORG_CT_POPLARFLORA".into();
        let mut scene = Scene { meshes: vec![mesh] };
        enhance(&mut scene);
        assert_eq!(scene.meshes.len(), 1);
        let leaf = &scene.meshes[0];
        assert_eq!(
            leaf.name,
            "101:6:XO_CT_CAMPUSSMACKTREEB_1B_JG_00:treecards:STAND:m63"
        );
        assert_eq!(leaf.environment.as_ref().unwrap().placement, 6);
        assert_eq!(leaf.indices.len(), 12);
        assert_eq!(
            crate::Surface::classify(&leaf.name),
            crate::Surface::Foliage
        );
    }

    #[test]
    fn juniper_rows_keep_cutout_tips_and_do_not_bridge_gaps() {
        let mut mesh = strip();
        mesh.name = "101:6:XT_CT_JUNIPERROWA_1B_00:treecards".into();
        mesh.environment.as_mut().unwrap().atlas = "ORG_CT_JUNIPER_A".into();
        let mut end = mesh.vertices[..3].to_vec();
        for v in &mut end {
            v.position[0] += 32.;
        }
        mesh.vertices.extend(end);
        mesh.indices.extend([4, 5, 6]);
        let source = mesh.texture.rgba.clone();
        let mut scene = Scene { meshes: vec![mesh] };
        enhance(&mut scene);
        let m = &scene.meshes[0];
        assert!(m.name.ends_with(":treecards:STAND"));
        assert!(Arc::ptr_eq(&source, &m.texture.rgba));
        assert_eq!(m.vertices.len(), 12);
        assert!(m.vertices[..6].iter().all(|v| v.position[0] < 12.));
        assert!(m.vertices[6..].iter().all(|v| v.position[0] > 20.));
    }

    #[test]
    fn no_branch_attachment_across_placements_or_moving_prop_boundaries() {
        let mut scene = Scene {
            meshes: vec![tree(true), tree(false)],
        };
        scene.meshes[1].environment.as_mut().unwrap().placement = 7;
        enhance(&mut scene);
        assert_eq!(scene.meshes.len(), 2);
        scene.meshes[1].environment.as_mut().unwrap().placement = 6;
        scene.meshes[0].name.push_str(":m63");
        enhance(&mut scene);
        assert_eq!(scene.meshes.len(), 2);
    }
}
