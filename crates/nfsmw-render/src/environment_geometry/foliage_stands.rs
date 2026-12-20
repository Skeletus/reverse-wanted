//! Reconstruct tree lines one source panel at a time. The same model can
//! occur intact or concatenated into a sector-sized DEINST draw. Neither
//! the placement pivot nor the bounds of that draw identify its trees.
use super::*;

const LIMIT: usize = 49_152;

#[derive(Clone, Copy)]
enum Kind {
    Row(Species),
    Cluster(Option<Species>),
}

fn classify(mesh: &Mesh) -> Option<Kind> {
    let src = mesh.environment.as_ref()?;
    let name = &mesh.name;
    if src.model_lods.is_some() || name.contains(":STAND") || name.ends_with(":breaker") {
        return None;
    }
    let campus = name.contains(":XO_CT_CAMPUSSMACKTREE");
    if !campus && name.ends_with(":m63") {
        return None;
    }
    let atlas = src.atlas.as_ref();
    if name.contains(":TRN_CT_PROPS_HIGHWAY") && atlas.starts_with("ORG_EVERGREEN_FRINGE_") {
        return Some(Kind::Row(Species::Evergreen));
    }
    if name.contains(":PAN_") {
        return match atlas {
            "ORG_CT_TREELINE1" => Some(Kind::Row(Species::Maple)),
            "PAN_TREE_01_KT"
            | "PAN_COASTALTREELINE_WH"
            | "ORG_CT_TREELINE_FIR_256"
            | "ORG_CT_TREELINE_FIR_512"
            | "ORG_EVERGREEN_FRINGE_LO" => Some(Kind::Row(Species::Evergreen)),
            _ => None,
        };
    }
    if (!name.contains(":XT_") && !campus)
        || !(name.contains(":treeleaves") || name.contains(":treecards"))
    {
        return None;
    }
    match atlas {
        "ORG_CT_TREELINE1" => Some(Kind::Row(Species::Maple)),
        "ORG_CT_TREELINE2" => Some(Kind::Row(Species::Poplar)),
        "ORG_CT_TREELINE_FIR_256" | "ORG_CT_TREELINE_FIR_512" => {
            Some(Kind::Row(Species::Evergreen))
        }
        // Preserve the silhouettes of bare branches and tall columnar junipers.
        "ORG_CT_FALLTREE_DEAD" | "ORG_CT_FALLTREE_DEAD2" | "ORG_CT_JUNIPER_A" => {
            Some(Kind::Cluster(None))
        }
        _ if campus
            || [
                "TREELINE",
                "TREECANOPY",
                "TREEFILLER",
                "TREEMAPLEX",
                "DEINST",
            ]
            .iter()
            .any(|s| name.contains(s)) =>
        {
            match atlas {
                "ORG_CT_POPLARFLORA" | "ORG_CT_FARMTREES1" => {
                    Some(Kind::Cluster(Some(Species::Poplar)))
                }
                "ORG_CT_FALLTREE2" | "ORG_CT_FALLTREETOP1" | "ORG_BIRCHBRH_B_LL" => {
                    Some(Kind::Cluster(Some(Species::Maple)))
                }
                "ORG_CEDAR_JG" => Some(Kind::Cluster(Some(Species::Evergreen))),
                _ => None,
            }
        }
        _ => None,
    }
}

// Clockwise from the top left of the UV rectangle.
type Panel = [Vertex; 4];

// Highway fringes are clipped against sector boundaries, occasionally to
// just one triangle. Follow each sloping bottom edge exactly once. A lone
// upper triangle can recover its baseline from its surviving vertical edge.
fn ridge_panels(mesh: &Mesh) -> Vec<Panel> {
    let mut result = Vec::new();
    for tri in mesh.indices.chunks_exact(3) {
        let mut p = [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[i as usize]);
        p.sort_by(|a, b| a.uv[1].total_cmp(&b.uv[1]));
        if p[2].uv[1] - p[0].uv[1] < 0.35 {
            continue;
        }
        let invert = p[1].uv[1] < 0.5;
        if invert {
            if mesh.indices.len() > 3 {
                continue;
            }
            p.reverse();
        }
        let [opposite, left, right] = p;
        let point = Vec3::from(opposite.position);
        let a = Vec3::from(left.position);
        let b = Vec3::from(right.position);
        let plan = Vec3::new(1., 0., 1.);
        let near = if ((point - a) * plan).length_squared() < ((point - b) * plan).length_squared()
        {
            a
        } else {
            b
        };
        let dy = (point.y - near.y).abs().clamp(4., 32.) * if invert { -1. } else { 1. };
        let mut panel = [left, right, right, left];
        panel[0].position = (a + Vec3::Y * dy).to_array();
        panel[1].position = (b + Vec3::Y * dy).to_array();
        result.push(panel);
    }
    result
}

/// Recover the true diagonal in UV space. Adjacent triangles often have
/// different indices and their partners may be at the opposite end of a draw.
fn panels(mesh: &Mesh) -> Vec<Panel> {
    let mut pending = HashMap::new();
    let mut panels = Vec::with_capacity(mesh.indices.len() / 6);
    let juniper = mesh
        .environment
        .as_ref()
        .is_some_and(|s| s.atlas.as_ref() == "ORG_CT_JUNIPER_A");
    for (index, tri) in mesh.indices.chunks_exact(3).enumerate() {
        let v = [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[i as usize]);
        let mut best = 0.;
        let mut k = 0;
        for i in 0..3 {
            let a = v[i].uv;
            let b = v[(i + 1) % 3].uv;
            let score = ((a[0] - b[0]) * (a[1] - b[1])).abs();
            if score > best {
                best = score;
                k = i;
            }
        }
        if best < 0.001 {
            continue;
        }
        let (mut a, mut b, c) = (v[k], v[(k + 1) % 3], v[(k + 2) % 3]);
        if a.uv[0] > b.uv[0] {
            std::mem::swap(&mut a, &mut b);
        }
        let key = [a, b].map(|p| p.position.map(f32::to_bits));
        if let Some((_, d)) = pending.remove(&key) {
            let (l, r): (Vertex, Vertex) = if c.uv[0] < (a.uv[0] + b.uv[0]) * 0.5 {
                (c, d)
            } else {
                (d, c)
            };
            panels.push(if a.uv[1] < b.uv[1] {
                [a, r, b, l]
            } else {
                [l, b, r, a]
            });
        } else {
            pending.insert(key, (index, c));
        }
    }
    if juniper {
        // Several juniper rows include triangular end fronds. Split one
        // edge to give each its own fold without extending the silhouette.
        let mut ends: Vec<_> = pending.into_values().map(|(i, _)| i).collect();
        ends.sort_unstable();
        for i in ends {
            let [a, b, c] = [0, 1, 2].map(|j| mesh.vertices[mesh.indices[i * 3 + j] as usize]);
            let mut mid = a;
            mid.position = ((Vec3::from(a.position) + Vec3::from(b.position)) * 0.5).to_array();
            mid.uv = ((Vec2::from(a.uv) + Vec2::from(b.uv)) * 0.5).to_array();
            panels.push([a, mid, b, c]);
        }
    }
    panels
}

fn tone(panel: &Panel) -> Vec3 {
    panel
        .iter()
        .map(|v| Vec3::from_slice(&v.color))
        .sum::<Vec3>()
        * 0.25
}

/// Every patch has a bent midrib and two wings. Keep this ordering stable
/// for the renderer to select just the outside corners at distance.
fn patch(mesh: &mut Mesh, positions: [Vec3; 6], uv: [Vec2; 4], normal: Vec3, light: Vec3) {
    let base = mesh.vertices.len() as u32;
    let center = (positions[2] + positions[3]) * 0.5;
    for (i, p) in positions.into_iter().enumerate() {
        let bottom = i % 2 == 1;
        let t = (i / 2) as f32 * 0.5;
        let coord = if bottom {
            uv[3].lerp(uv[2], t)
        } else {
            uv[0].lerp(uv[1], t)
        };
        let n = normal + 0.53 * (p - center).normalize_or_zero() + Vec3::Y * 0.18;
        mesh.vertices.push(Vertex {
            position: p.to_array(),
            normal: n.normalize().to_array(),
            uv: coord.to_array(),
            color: (light * if bottom { 0.82 } else { 1.08 })
                .extend(1.)
                .to_array(),
        });
    }
    for k in [base, base + 2] {
        mesh.indices.extend([k, k + 1, k + 2, k + 1, k + 3, k + 2]);
    }
}

const UNIT: [Vec2; 4] = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];

/// The source centre and the edges set the scale and footprint. Pull each
/// wing inward and bend around a separate midrib without lowering any leaf.
fn cluster(mesh: &mut Mesh, panel: Panel, preserve: bool) {
    let [a, b, c, d] = panel.map(|p| Vec3::from(p.position));
    let across = (b + c - a - d) * 0.5;
    let rise = (a + b - c - d) * 0.5;
    let Some(face) = across.cross(rise).try_normalize() else {
        return;
    };
    let mid = (a + b + c + d) * 0.25;
    let seed = (mid.x * 6.39 + mid.z * 7.83 + mid.y * 2.51).sin();
    let width = across.length().min(rise.length());
    let bow = face * (width * (0.18 + 0.04 * seed)).min(1.38);
    let edge = |v: Vec3| v.lerp(mid, 0.091) - bow * 0.37;
    let mut p = [
        edge(a),
        edge(d),
        (a + b) * 0.5 + bow,
        (c + d) * 0.5 + bow * 0.62,
        edge(b),
        edge(c),
    ];
    let min = a.y.min(b.y).min(c.y).min(d.y);
    let max = a.y.max(b.y).max(c.y).max(d.y);
    for v in &mut p {
        v.y = v.y.clamp(min, max);
        // Low leaves must stay within the source roadside footprint.
        if v.y < min + 2.8 {
            let lo = a.min(b).min(c).min(d);
            let hi = a.max(b).max(c).max(d);
            *v = v.clamp(lo, hi);
        }
    }
    let uv = if preserve {
        panel.map(|v| Vec2::from(v.uv))
    } else {
        UNIT
    };
    patch(mesh, p, uv, face, tone(&panel) * (0.94 + seed * 0.09));
}

/// Place one tree per authored strip segment. Exceptionally broad coastal
/// panorama panels contain several trees along the same sloping baseline.
fn row(mesh: &mut Mesh, stems: &mut Mesh, panel: Panel, pine: bool, layers: usize, trees: usize) {
    let [mut a, mut b, mut c, mut d] = panel.map(|p| Vec3::from(p.position));
    if a.y + b.y < c.y + d.y {
        std::mem::swap(&mut a, &mut d);
        std::mem::swap(&mut b, &mut c);
    }
    let span = (c - d).length() / trees as f32;
    for i in 0..trees {
        let t = (i as f32 + 0.5) / trees as f32;
        let root = d.lerp(c, t);
        let top = a.lerp(b, t);
        let seed = (root.x * 3.17 + root.z * 7.81).sin();
        let height = (top.y - root.y) * (0.93 + 0.063 * seed);
        if height < 1.5 || span < 0.15 {
            continue;
        }
        let yaw = (root.x * 8.67 + root.z * 2.61).sin() * 3.1;
        let extent = (span * 0.89).clamp(0.15, height * if pine { 0.36 } else { 0.51 });
        let lean = ((top - root) * Vec3::new(1., 0., 1.)).clamp_length_max(0.18 * extent)
            + Vec3::new(yaw.cos(), 0., yaw.sin()) * 0.09 * extent;
        let radius = (0.016 * height).clamp(0.046, 0.31);
        let wood = tone(&panel) * 0.76;
        let stem = |h: f32| root + Vec3::Y * (height * h) + lean * h;
        limb(
            stems,
            &[
                (root, radius),
                (stem(0.42), radius * 0.67),
                (stem(0.80), 0.015),
            ],
            wood,
        );
        let base = (if pine { 0.105_f32 } else { 0.14 }).max((3.65 / height).min(0.42));
        let tint = tone(&panel)
            * if pine {
                Vec3::new(0.97 + seed * 0.12, 0.80 - seed * 0.05, 0.81)
            } else {
                Vec3::new(0.92 + seed * 0.14, 0.87 - seed * 0.08, 0.78)
            };
        for j in 0..layers {
            let f = j as f32 / (layers - 1) as f32;
            let angle = yaw + j as f32 * 2.399_963;
            let (s, c) = angle.sin_cos();
            let dir = Vec3::new(c, 0., s);
            let side = Vec3::Y.cross(dir);
            let wave = (angle * 2.71 + seed).sin();
            let profile = if pine {
                // Vary droop, tier width and leader height independently
                // between neighbouring firs, especially on long ridges.
                (1. - (0.46 + seed * 0.11) * f) * (1. + 0.115 * wave)
            } else {
                0.96 - 0.18 * f + 0.17 * (f * std::f32::consts::PI).sin()
            };
            let radius = extent * profile;
            let half = (1. - base) * if pine { 0.19 + 0.035 * wave } else { 0.29 };
            let y = base + half + f * (1. - base - 2. * half);
            let rise = Vec3::Y * height * half
                + dir
                    * radius
                    * if pine {
                        -0.25 + 0.11 * wave
                    } else {
                        0.12 - 0.26 * f
                    };
            let center = stem(y) + dir * radius * 0.21;
            let across = side * radius * (0.86 + 0.11 * (angle * 2.65).sin());
            let crease = dir * radius * 0.32;
            let positions = [
                center - across + rise * 0.82,
                center - across - rise,
                center + crease + rise,
                center + crease * 0.4 - rise,
                center + across + rise * 0.76,
                center + across - rise * 0.79,
            ];
            patch(mesh, positions, UNIT, dir, tint * (0.79 + 0.36 * f));
        }
    }
}

fn stems(source: &Mesh) -> Mesh {
    let src = source.environment.as_ref().unwrap();
    Mesh {
        name: format!("{}:{}:XT_GROVE:Trunk:STAND", src.scene, src.placement),
        environment: None,
        tint: source.tint,
        transparent: false,
        texture: Texture {
            width: 1,
            height: 1,
            rgba: Arc::from([104, 84, 66, 255]),
        },
        vertices: vec![],
        indices: vec![],
    }
}

fn count(panel: &Panel, coastal: bool) -> usize {
    if !coastal {
        return 1;
    }
    let [a, _, c, d] = panel.map(|p| Vec3::from(p.position));
    let pitch = ((a.y - d.y).abs() * 0.45).clamp(5., 21.);
    (((c - d) * Vec3::new(1., 0., 1.)).length() / pitch)
        .round()
        .clamp(1., 12.) as usize
}

pub(super) fn rebuild(scene: &mut Scene) {
    let mut work = vec![];
    let (mut clusters, mut trees) = (0, 0);
    for (i, m) in scene.meshes.iter().enumerate() {
        let Some(kind) = classify(m) else { continue };
        let ridge = m.name.contains(":TRN_CT_PROPS_HIGHWAY");
        let panels = if ridge { ridge_panels(m) } else { panels(m) };
        let coastal = ridge
            || matches!(
                m.environment.as_ref().unwrap().atlas.as_ref(),
                "PAN_COASTALTREELINE_WH" | "ORG_EVERGREEN_FRINGE_LO"
            );
        // One clipped end triangle on the coastal skyline is not a tree.
        if panels.is_empty()
            || (!ridge && panels.len() * 6 + if coastal { 3 } else { 0 } < m.indices.len())
        {
            continue;
        }
        match kind {
            Kind::Cluster(_) => clusters += panels.len(),
            Kind::Row(_) => trees += panels.iter().map(|p| count(p, coastal)).sum::<usize>(),
        }
        work.push((i, kind, panels, coastal));
    }
    let per_tree = LIMIT.saturating_sub(clusters * 6) / trees.max(1);
    let layers = (per_tree.saturating_sub(15) / 6).min(12);
    let mut extra = vec![];
    for (i, kind, panels, coastal) in work {
        if matches!(kind, Kind::Row(_)) && layers < 4 || clusters * 6 > LIMIT {
            continue;
        }
        let m = &scene.meshes[i];
        let mut wood = stems(m);
        let prefix = m.name.splitn(4, ':').take(3).collect::<Vec<_>>().join(":");
        let suffix = if m.name.ends_with(":m63") { ":m63" } else { "" };
        let mut out = Mesh {
            name: format!("{prefix}:treecards:STAND{suffix}"),
            texture: match kind {
                Kind::Row(s) | Kind::Cluster(Some(s)) => s.texture(),
                Kind::Cluster(None) => m.texture.clone(),
            },
            environment: m.environment.clone(),
            tint: m.tint,
            transparent: false,
            vertices: vec![],
            indices: vec![],
        };
        for panel in panels {
            match kind {
                Kind::Cluster(s) => cluster(&mut out, panel, s.is_none()),
                Kind::Row(s) => row(
                    &mut out,
                    &mut wood,
                    panel,
                    s == Species::Evergreen,
                    layers,
                    count(&panel, coastal),
                ),
            }
        }
        if !out.indices.is_empty() {
            scene.meshes[i] = out;
            if !wood.indices.is_empty() {
                extra.push(wood);
            }
        }
    }
    scene.meshes.extend(extra);
}
