//! Lightbar lenses in the same local coordinates as the body (right, up, back).
use super::{cuboid, surface, Mesh, Scene, Vec3, Vertex};
use glam::{Vec2, Vec3Swizzles};

// RGB is linear. The fourth component tells the light grid whether the lamp
// is roof-mounted (0), front-facing (-1), rear-facing (+1) or on aircraft
// pointing down (+2).
fn color(side: usize, direction: f32) -> [f32; 4] {
    let [r, g, b] = [[1., 0.012, 0.006], [0.012, 0.115, 1.]][side];
    [r, g, b, direction]
}

pub(crate) fn emergency_lens(
    name: &str,
    center: Vec3,
    half: Vec3,
    side: usize,
    direction: f32,
) -> Mesh {
    let mut lens = cuboid(name, center, half, [255; 4]);
    for v in &mut lens.vertices {
        let p = (Vec3::from(v.position) - center) / half;
        let u = if v.normal[0] != 0. { p.z } else { p.x };
        let h = if v.normal[1] != 0. { p.z } else { p.y };
        v.uv = [u, h].map(|a| (a * 0.5 + 0.5).clamp(0., 1.));
        v.color = color(side, direction);
    }
    lens
}

pub(crate) fn installed_lamps(model: &Scene) -> Vec<(Mesh, usize)> {
    let mut lamps = Vec::new();
    let Some(name) = model
        .meshes
        .iter()
        .find_map(|m| m.name.split_once("_KIT00_DAMAGE0_").map(|(car, _)| car))
    else {
        return lamps;
    };
    for side in 0..2 {
        if matches!(name, "COPSPORT" | "COPSPORTGHOST" | "COPSPORTHENCH") {
            if let Some(lens) = wing(model, name, side) {
                lamps.push((lens, side));
            }
        }
        // Measured in the assembled model's XY plane. Z comes from each
        // actual triangle and includes the playable chassis origin shift.
        let mut window = |end, rect| {
            if let Some(lens) = window_strip(model, name, side, end, rect) {
                lamps.push((lens, side));
            }
        };
        let sill = match name {
            // Bottom of the upper lens tier on the stepped roof pods.
            "COPMIDSIZE" => 1.482,
            "COPGTO" => 1.380,
            "COPSPORTHENCH" => 1.227,
            "COPSUV" => 2.018,
            "COPSUVL" => 1.643,
            // The two cars without roof pods also need a front visor.
            "COPSPORT" => {
                window(-1., [0.055, 1.032, 0.426, 1.083]);
                continue;
            }
            "COPSPORTGHOST" => {
                window(-1., [0.055, 1.032, 0.418, 1.083]);
                continue;
            }
            // Unmarked units leave the stock headlight reflectors alone.
            "COPGHOST" => {
                window(-1., [0.080, 1.272, 0.405, 1.332]);
                window(1., [0.080, 1.073, 0.405, 1.135]);
                continue;
            }
            "COPGTOGHOST" => {
                window(-1., [0.070, 1.151, 0.412, 1.196]);
                window(1., [0.080, 1.111, 0.388, 1.149]);
                continue;
            }
            _ => continue,
        };
        if let Some(lens) = bar(model, name, side, sill) {
            lamps.push((lens, side));
        }
    }
    lamps
}

// All three sports cars have the same eight tapered lens panels. The marked
// car stores them under COP_LIGHTS, the other two under SPOILER.
fn wing(model: &Scene, name: &str, side: usize) -> Option<Mesh> {
    let suffix = if name == "COPSPORT" {
        "_DAMAGE0_COP_LIGHTS_A::BODY_DULL_PLASTIC"
    } else {
        "_DAMAGE0_SPOILER_A::BODY_DULL_PLASTIC"
    };
    let source = model.meshes.iter().find(|m| m.name.ends_with(suffix))?;
    let mut lens = surface(
        &format!("{name}::wing{side}::flash"),
        vec![],
        vec![],
        [255; 4],
    );
    for tri in source.indices.chunks_exact(3) {
        let vertices = [0, 1, 2].map(|i| source.vertices[tri[i] as usize]);
        let [a, b, c] = vertices.map(|v| Vec3::from(v.position));
        let lo = a.min(b).min(c);
        let hi = a.max(b).max(c);
        let mid = (lo.x + hi.x) * 0.5;
        if usize::from(mid >= 0.) != side
            || lo.y < 1.075
            || vertices.iter().any(|v| v.normal[2] < 0.98)
        {
            continue;
        }
        // Each front face spans a full panel width. Inset both edges
        // by 7 mm so the dark mullions between adjacent panels survive.
        for mut v in vertices {
            let right = v.position[0] > mid;
            v.position[0] += if right { -0.007 } else { 0.007 };
            v.position[2] += 0.0025;
            // The atlas places the top and bottom rails at V=0.566 and
            // V=0.643 even as the wing tapers toward the tips.
            v.uv = [0.5 * f32::from(right), f32::from(v.uv[1] < 0.60)];
            v.color = color(side, 1.);
            lens.indices.push(lens.vertices.len() as u32);
            lens.vertices.push(v);
        }
    }
    (!lens.indices.is_empty()).then_some(lens)
}

fn bar(model: &Scene, name: &str, side: usize, sill: f32) -> Option<Mesh> {
    let source = model
        .meshes
        .iter()
        .find(|m| m.name.ends_with("_DAMAGE0_COP_LIGHTS_A::BODY_DULL_PLASTIC"))?;
    let mut lens = surface(
        &format!("{name}::bar{side}::flash"),
        vec![],
        vec![],
        [255; 4],
    );
    let mut lo = Vec3::splat(f32::INFINITY);
    let mut hi = -lo;
    for tri in source.indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(source.vertices[tri[i] as usize].position));
        let n = (b - a).cross(c - a).normalize_or_zero();
        let x = (a.x + b.x + c.x) / 3.;
        // Exclude feet, supports, centre pod and top covers. Retain
        // each pod's angled front, back and side faces as a single bank.
        let pod = x.abs() > 0.09 && n.y.abs() < 0.5;
        if !pod || usize::from(x >= 0.) != side || a.y.min(b.y).min(c.y) < sill {
            continue;
        }
        for p in [a, b, c] {
            let p = p + n * 0.0025;
            lo = lo.min(p);
            hi = hi.max(p);
            lens.indices.push(lens.vertices.len() as u32);
            lens.vertices.push(Vertex {
                position: p.into(),
                normal: n.into(),
                uv: [0.; 2],
                color: color(side, 0.),
            });
        }
    }
    for v in &mut lens.vertices {
        let p = (Vec3::from(v.position) - lo) / (hi - lo).max(Vec3::splat(0.001));
        v.uv = [if v.normal[0].abs() > 0.8 { p.z } else { p.x }, p.y];
    }
    (!lens.indices.is_empty()).then_some(lens)
}

// Clip the visor and rear-deck apertures against the glass itself, keeping
// their curvature even on the shallowly raked sports car windows.
fn window_strip(
    model: &Scene,
    name: &str,
    side: usize,
    end: f32,
    [x0, y0, x1, y1]: [f32; 4],
) -> Option<Mesh> {
    let material = if end < 0. {
        "WINDOW_FRONT"
    } else {
        "WINDOW_REAR_DEFROST"
    };
    let suffix = format!("_DAMAGE0_FRONT_WINDOW_A::{material}");
    let source = model.meshes.iter().find(|m| m.name.ends_with(&suffix))?;
    let (left, right) = if side == 0 { (-x1, -x0) } else { (x0, x1) };
    let mut lens = surface(
        &format!("{name}::{material}{side}::flash"),
        vec![],
        vec![],
        [255; 4],
    );
    let mut face = Vec::with_capacity(8);
    let mut next = Vec::with_capacity(8);
    for tri in source.indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(source.vertices[tri[i] as usize].position));
        let normal = (b - a).cross(c - a).normalize_or_zero();
        // COPSPORT groups both windows in the same draw.
        if normal.z * end < 0.1 {
            continue;
        }
        face.clear();
        face.extend([a, b, c]);
        for (axis, edge) in [
            (Vec3::X, left),
            (-Vec3::X, -right),
            (Vec3::Y, y0),
            (-Vec3::Y, -y1),
        ] {
            let Some(mut prev) = face.last().copied() else {
                break;
            };
            let mut gap = prev.dot(axis) - edge;
            next.clear();
            for &v in &face {
                let d = v.dot(axis) - edge;
                if (gap < 0.) != (d < 0.) {
                    next.push(prev.lerp(v, gap / (gap - d)));
                }
                if d >= 0. {
                    next.push(v);
                }
                prev = v;
                gap = d;
            }
            std::mem::swap(&mut face, &mut next);
        }
        let first = lens.vertices.len() as u32;
        for &p in &face {
            let uv = (p.xy() - Vec2::new(left, y0)) / Vec2::new(right - left, y1 - y0);
            lens.vertices.push(Vertex {
                position: (p + Vec3::Z * end * 0.005).into(),
                normal: normal.into(),
                uv: uv.clamp(Vec2::ZERO, Vec2::ONE).into(),
                color: color(side, end),
            });
        }
        for j in 2..face.len() as u32 {
            lens.indices.extend([first, first + j - 1, first + j]);
        }
    }
    (!lens.indices.is_empty()).then_some(lens)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verify(lens: &Mesh, side: usize, end: f32) -> Vec3 {
        assert!(!lens.transparent && !lens.indices.is_empty());
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for &i in &lens.indices {
            let v = lens.vertices[i as usize];
            assert_eq!(v.color, color(side, end));
            assert!(v.uv.iter().all(|a| (0. ..=1.).contains(a)));
            assert!(Vec3::from(v.normal).is_normalized());
            let p = Vec3::from(v.position);
            assert!(p.is_finite() && p.x * [-1., 1.][side] > -0.001);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        assert!(hi.x - lo.x > 0.25 && hi.y - lo.y > 0.025);
        (lo + hi) * 0.5
    }

    #[test]
    fn fallback_lenses_follow_their_housings() {
        for unit in super::super::FLEET {
            let (meshes, _, lights, _) = unit.model();
            for (side, i) in lights.into_iter().enumerate() {
                let unmarked = unit.id == "kestrel";
                let center = verify(&meshes[i], side, if unmarked { -1. } else { 0. });
                if unmarked {
                    assert!((center.z + unit.dimensions[2] / 2.).abs() < 1e-5);
                } else {
                    assert!((0.04..0.07).contains(&(center.y - unit.dimensions[1])));
                }
            }
        }
    }

    #[test]
    #[ignore = "requires installed assets via NFS_MW_ROOT"]
    fn installed_lenses_match_their_carriers() {
        use rockport_assets::vehicles::{self, Source, POLICE};
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let source = Source::open(&root).unwrap();
        let index = source.attributes().unwrap();
        for car in POLICE {
            let profile = vehicles::profile(&index, car).unwrap();
            let model = source.model(car, &profile).unwrap();
            let lamps = installed_lamps(&model.scene);
            // Independent landmarks from the original, unshifted assemblies.
            let centers: &[[f32; 3]] = match car.name {
                "COPMIDSIZE" => &[[0.347, 1.533, -0.031]],
                "COPGTO" => &[[0.347, 1.431, 0.258]],
                "COPSPORTHENCH" => &[[0.347, 1.278, 0.531], [0.327, 1.096, 2.239]],
                "COPSUV" => &[[0.395, 2.076, 0.228]],
                "COPSUVL" => &[[0.372, 1.697, 0.202]],
                "COPSPORT" => &[[0.241, 1.058, -0.079], [0.327, 1.096, 2.239]],
                "COPGHOST" => &[[0.243, 1.302, -0.735], [0.243, 1.104, 1.494]],
                "COPGTOGHOST" => &[[0.241, 1.174, -0.486], [0.234, 1.130, 1.576]],
                "COPSPORTGHOST" => &[[0.237, 1.058, -0.081], [0.327, 1.096, 2.239]],
                other => panic!("No lens calibration for {other}"),
            };
            assert_eq!(lamps.len(), centers.len() * 2, "{}", car.name);
            for side in 0..2 {
                for (i, &point) in centers.iter().enumerate() {
                    let end = if i == 1 {
                        1.
                    } else if centers.len() == 1 || car.name == "COPSPORTHENCH" {
                        0.
                    } else {
                        -1.
                    };
                    let (lens, _) = lamps
                        .iter()
                        .find(|(lens, s)| *s == side && lens.vertices[0].color[3] == end)
                        .unwrap();
                    assert!(lens.name.ends_with("::flash"));
                    let p = verify(lens, side, end);
                    if car.name.starts_with("COPSPORT") && end == 1. {
                        assert!(lens.name.contains("::wing"));
                        assert_eq!(lens.indices.len(), 4 * 6);
                        for panel in 0..4 {
                            let x = (panel as f32 + 0.5) * 0.1633;
                            let panel_vertices = lens
                                .vertices
                                .iter()
                                .filter(|v| (v.position[0].abs() - x).abs() < 0.076);
                            assert_eq!(panel_vertices.count(), 6);
                        }
                    }
                    if lens.name.contains("::WINDOW") {
                        // The source triangles must cover the whole aperture once.
                        let area = lens
                            .indices
                            .chunks_exact(3)
                            .map(|tri| {
                                let [a, b, c] = [0, 1, 2]
                                    .map(|j| Vec2::from(lens.vertices[tri[j] as usize].uv));
                                (b - a).perp_dot(c - a) * end * 0.5
                            })
                            .sum::<f32>();
                        assert!((area - 1.).abs() < 0.001, "{} covers {area}", lens.name);
                    }
                    let mirrored = p.with_x(p.x.abs());
                    assert!(
                        mirrored.distance(point.into()) < 0.015,
                        "{} at {p:?}",
                        lens.name
                    );
                }
            }
        }
    }
}
