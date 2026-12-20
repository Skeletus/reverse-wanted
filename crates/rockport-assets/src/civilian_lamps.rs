//! Civilian lamp lenses in assembled vehicle coordinates (right, up, back).
use glam::{Vec2, Vec3, Vec3Swizzles};
use nfsmw_render::{Mesh, Scene, Texture, Vertex};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Head,
    Tail,
    FrontSignal,
    RearSignal,
    Reverse,
}

#[derive(Debug, Clone)]
pub struct Lens {
    pub kind: Kind,
    /// Negative X for the left side, positive X for the right.
    pub side: i8,
    pub origin: Vec3,
    pub normal: Vec3,
    pub mesh: Mesh,
}

/// Apply before trailer or chassis translation. All aliases use the physical
/// carrier name, not the name of the driving scenario.
pub fn calibrate(model_name: &str, scene: &Scene) -> Vec<Lens> {
    let mut lenses = Vec::new();
    for side in [-1i8, 1] {
        masks(model_name, side, |kind, mask| {
            if let Some(lens) = surface(scene, model_name, kind, side, mask) {
                lenses.push(lens);
            }
        });
    }
    lenses
}

// Offset every shared edge identically to preserve continuity at the bends.
const GAP: f32 = 0.0025;

fn surface(scene: &Scene, name: &str, kind: Kind, side: i8, mask: Mask) -> Option<Lens> {
    let dy = match name {
        "TRAFCOURT" => 0.030,
        "TRAFPIZZA" | "PIZZA" => 0.046,
        _ => 0.,
    };
    let mut corners = mask
        .corners
        .map(|[x, y]| Vec2::new(x as f32 * side as f32 * 0.001, y as f32 * 0.001 + dy));
    if side < 0 {
        corners.reverse();
    }
    let lo = corners.into_iter().reduce(Vec2::min)?;
    let hi = corners.into_iter().reduce(Vec2::max)?;
    let center = (lo + hi) * 0.5;
    let end = (mask.z as f32).signum();
    let depth = mask.z as f32 * 0.001;
    // Bevel each corner in projection. Clip each source triangle separately,
    // retaining genuine changes in panel curvature, depth and orientation.
    let rim: [Vec2; 8] = std::array::from_fn(|i| {
        let a = i / 2;
        corners[a].lerp(corners[(a + if i % 2 == 0 { 3 } else { 1 }) % 4], 0.105)
    });
    let mut pieces = Vec::new();
    for m in &scene.meshes {
        if !m.name.ends_with("_KIT00_BODY_A::BODY_DULL_PLASTIC") {
            continue;
        }
        for ids in m.indices.chunks_exact(3) {
            let [a, b, c] =
                [ids[0], ids[1], ids[2]].map(|i| Vec3::from(m.vertices[i as usize].position));
            let min = a.min(b).min(c);
            let max = a.max(b).max(c);
            if min.xy().cmpgt(hi).any()
                || max.xy().cmplt(lo).any()
                || min.z > depth + 0.23
                || max.z < depth - 0.23
            {
                continue;
            }
            let mut n = (b - a).cross(c - a).normalize_or_zero();
            if n.z.abs() < 0.14 {
                continue;
            }
            let mut face = if n.z * end > 0. {
                vec![a, b, c]
            } else {
                n = -n;
                vec![a, c, b]
            };
            let mut next = Vec::with_capacity(12);
            for i in 0..rim.len() {
                let from = rim[i];
                let edge = rim[(i + 1) % rim.len()] - from;
                let distance = |p: Vec3| edge.perp_dot(p.xy() - from);
                let Some(&last) = face.last() else { break };
                let mut prev = last;
                let mut dp = distance(last);
                for &v in &face {
                    let dv = distance(v);
                    if (dv < 0.) != (dp < 0.) {
                        next.push(prev.lerp(v, dp / (dp - dv)));
                    }
                    if dv >= 0. {
                        next.push(v);
                    }
                    prev = v;
                    dp = dv;
                }
                std::mem::swap(&mut face, &mut next);
                next.clear();
            }
            if face.len() < 3 {
                continue;
            }
            let midpoint = face.iter().copied().sum::<Vec3>() / face.len() as f32;
            if (midpoint.z - depth).abs() < 0.23 {
                pieces.push((face, n, midpoint));
            }
        }
    }
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut axis = Vec3::ZERO;
    let mut origin = None;
    let mut nearest = f32::INFINITY;
    let project = |p: Vec2, face: &[Vec3], n: Vec3| {
        let inside = (0..face.len()).all(|i| {
            let a = face[i].xy();
            let b = face[(i + 1) % face.len()].xy();
            (b - a).perp_dot(p - a) * end >= -1e-7
        });
        inside.then(|| face[0].z - n.xy().dot(p - face[0].xy()) / n.z)
    };
    for (i, (face, n, mid)) in pieces.iter().enumerate() {
        // Some noses have a second trim layer or a backing surface.
        if pieces.iter().enumerate().any(|(j, (f, n, _))| {
            i != j && project(mid.xy(), f, *n).is_some_and(|z| (z - mid.z) * end > 0.0001)
        }) {
            continue;
        }
        let first = vertices.len() as u32;
        for &p in face {
            vertices.push(Vertex {
                position: (p + Vec3::Z * end * GAP).into(),
                normal: n.to_array(),
                uv: ((p.xy() - lo) / (hi - lo))
                    .clamp(Vec2::ZERO, Vec2::ONE)
                    .into(),
                color: [1.; 4],
            });
        }
        for i in 2..face.len() {
            let cross = (face[i - 1] - face[0]).cross(face[i] - face[0]);
            if cross.length_squared() > 1e-16 {
                indices.extend([first, first + i as u32 - 1, first + i as u32]);
                axis += cross;
            }
        }
        if let Some(z) = project(center, face, *n) {
            if nearest > 0. || origin.is_none_or(|p: Vec3| p.z * end < z * end + GAP) {
                origin = Some(center.extend(z + end * GAP));
                nearest = 0.;
            }
        } else if mid.xy().distance_squared(center) < nearest {
            // E.g. the chrome mullion in a two-bulb aperture. Place the
            // emitter on the nearest real reflector rather than inside trim.
            origin = Some(*mid + Vec3::Z * end * GAP);
            nearest = mid.xy().distance_squared(center);
        }
    }
    if indices.is_empty() {
        return None;
    }
    Some(Lens {
        kind,
        side,
        normal: axis.normalize_or_zero(),
        origin: origin?,
        mesh: Mesh {
            environment: None,
            name: format!("{name}::{kind:?}_{side}"),
            vertices,
            indices,
            texture: Texture {
                width: 1,
                height: 1,
                rgba: vec![255; 4].into(),
            },
            tint: [1.; 4],
            transparent: false,
        },
    })
}

// The low-resolution lamps share the whole body's BODY_DULL_PLASTIC atlas.
// Projected masks were traced in millimetres in the assembled model's XY
// plane, by sampling the visible body's UVs at 5 mm spacing from each end.
// Z only selects a layer (e.g. trailer ramp vs bumper). Actual depth and
// slope are recovered from the triangles, including across material splits.
#[derive(Clone, Copy)]
struct Mask {
    z: i16,
    corners: [[i16; 2]; 4],
}

fn quad(z: i16, corners: [[i16; 2]; 4]) -> Mask {
    Mask { z, corners }
}

fn rect(z: i16, x0: i16, y0: i16, x1: i16, y1: i16) -> Mask {
    quad(z, [[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
}

fn masks(name: &str, side: i8, mut add: impl FnMut(Kind, Mask)) {
    use Kind::*;
    // A single red or white reflector can serve several functions. Separate
    // adjacent regions instead of stacking coplanar brake/indicator faces.
    match name {
        "TRAF4DSEDA" | "TRAFTAXI" | "TAXI" => {
            add(
                Head,
                quad(-2090, [[396, 526], [611, 534], [611, 648], [335, 595]]),
            );
            add(
                FrontSignal,
                quad(-1960, [[631, 537], [747, 546], [769, 650], [631, 655]]),
            );
            add(
                Tail,
                quad(2110, [[506, 773], [734, 773], [698, 859], [531, 864]]),
            );
            add(
                RearSignal,
                quad(2100, [[634, 721], [755, 721], [740, 758], [634, 758]]),
            );
            add(Reverse, rect(2120, 511, 721, 623, 758));
        }
        "TRAF4DSEDB" | "TRAFCOURT" => {
            add(
                Head,
                quad(-2020, [[369, 493], [681, 493], [673, 600], [395, 600]]),
            );
            add(
                FrontSignal,
                quad(-1910, [[692, 497], [762, 497], [747, 592], [691, 598]]),
            );
            add(
                Tail,
                quad(2200, [[489, 636], [702, 636], [698, 826], [500, 826]]),
            );
            add(
                RearSignal,
                quad(2120, [[716, 644], [784, 644], [761, 815], [714, 821]]),
            );
            add(
                Reverse,
                quad(2240, [[399, 641], [474, 641], [484, 816], [419, 816]]),
            );
        }
        "TRAF4DSEDC" => {
            add(Head, rect(-2006, 450, 416, 657, 556));
            add(FrontSignal, rect(-2006, 668, 420, 740, 552));
            add(Tail, rect(2080, 345, 417, 599, 545));
            add(RearSignal, rect(2070, 607, 417, 690, 545));
            add(Reverse, rect(2114, 263, 417, 335, 545));
        }
        "TRAFFICCOUP" => {
            add(
                Head,
                quad(-2230, [[401, 578], [661, 578], [654, 682], [432, 662]]),
            );
            add(
                FrontSignal,
                quad(-2130, [[685, 589], [786, 599], [752, 666], [683, 684]]),
            );
            add(
                Tail,
                quad(2240, [[524, 800], [716, 800], [704, 941], [557, 938]]),
            );
            add(
                RearSignal,
                quad(2190, [[729, 800], [791, 800], [760, 939], [717, 939]]),
            );
            add(
                Reverse,
                quad(2200, [[602, 949], [754, 949], [726, 996], [625, 1032]]),
            );
        }
        "TRAFHA" | "TRAFPIZZA" | "PIZZA" => {
            add(
                Head,
                quad(-1730, [[548, 537], [707, 537], [683, 637], [568, 659]]),
            );
            add(FrontSignal, rect(-1790, 463, 548, 533, 608));
            add(
                Tail,
                quad(1650, [[615, 699], [760, 699], [716, 882], [621, 889]]),
            );
            add(RearSignal, rect(1645, 700, 640, 750, 682));
            add(Reverse, rect(1700, 583, 644, 690, 685));
        }
        "TRAFMINIVAN" | "MINIVAN" => {
            add(
                Head,
                quad(-2190, [[531, 617], [706, 620], [706, 740], [586, 739]]),
            );
            add(
                FrontSignal,
                quad(-2030, [[718, 622], [841, 633], [812, 728], [720, 740]]),
            );
            add(
                Tail,
                quad(2240, [[713, 821], [809, 821], [838, 963], [713, 963]]),
            );
            add(
                RearSignal,
                quad(2240, [[715, 754], [791, 761], [807, 808], [715, 808]]),
            );
            add(
                Reverse,
                quad(2220, [[721, 983], [827, 983], [805, 1042], [754, 1045]]),
            );
        }
        "TRAFPICKUPA" | "PICKUPA" => {
            add(
                Head,
                quad(-2420, [[556, 642], [850, 648], [835, 874], [592, 886]]),
            );
            add(
                FrontSignal,
                quad(-2520, [[448, 635], [537, 636], [537, 679], [481, 675]]),
            );
            add(
                Tail,
                quad(2210, [[779, 916], [896, 916], [874, 1027], [779, 1033]]),
            );
            add(RearSignal, rect(2210, 781, 809, 898, 901));
            add(Reverse, rect(2220, 781, 706, 899, 780));
        }
        "TRAFSTWAG" => {
            add(
                Head,
                quad(-1960, [[407, 452], [654, 451], [666, 602], [427, 632]]),
            );
            add(
                FrontSignal,
                quad(-1970, [[722, 447], [766, 451], [736, 598], [688, 615]]),
            );
            add(Tail, rect(2693, 647, 708, 772, 789));
            add(Tail, rect(2693, 646, 484, 772, 554));
            add(RearSignal, rect(2693, 651, 577, 770, 621));
            add(Reverse, rect(2693, 651, 637, 770, 693));
        }
        "TRAFSUVA" => {
            add(
                Head,
                quad(-2380, [[521, 731], [747, 736], [747, 916], [552, 938]]),
            );
            add(
                FrontSignal,
                quad(-2310, [[761, 749], [824, 781], [811, 902], [762, 909]]),
            );
            add(
                Tail,
                quad(2230, [[706, 831], [843, 831], [843, 996], [762, 996]]),
            );
            add(RearSignal, rect(2140, 856, 833, 923, 987));
            add(
                Reverse,
                quad(2165, [[782, 1025], [903, 1025], [884, 1104], [809, 1117]]),
            );
        }
        "TRAFVANB" | "TRAFNEWS" => {
            let shift = if name == "TRAFNEWS" { -24 } else { 0 };
            add(
                Head,
                rect(-2520, 590 + shift, 805 + shift, 782 + shift, 949 + shift),
            );
            add(
                FrontSignal,
                rect(-2510, 580 + shift, 710 + shift, 793 + shift, 772 + shift),
            );
            add(
                Tail,
                rect(2800, 746 + shift, 814 + shift, 875 + shift, 879 + shift),
            );
            add(
                RearSignal,
                rect(2800, 746 + shift, 755 + shift, 875 + shift, 800 + shift),
            );
            add(
                Reverse,
                rect(2800, 749 + shift, 898 + shift, 869 + shift, 962 + shift),
            );
        }
        "TRAFAMB" => {
            add(Head, rect(-2495, 599, 773, 791, 900));
            add(FrontSignal, rect(-2485, 593, 673, 791, 739));
            add(Tail, rect(2795, 662, 1923, 834, 2083));
            add(RearSignal, rect(2795, 844, 1923, 927, 2083));
            add(Reverse, rect(2795, 269, 1923, 538, 2083));
        }
        "TRAFFIRE" => {
            let shift = if side < 0 { -40 } else { 0 };
            add(Head, rect(-4578, 746, 1017, 914, 1141));
            add(Head, rect(-4578, 952, 1017, 1115, 1141));
            add(FrontSignal, rect(-4576, 956, 1239, 1107, 1357));
            add(Tail, rect(4566, 1299 + shift, 1326, 1431 + shift, 1426));
            add(
                RearSignal,
                rect(4547, 1341 + shift, 1151, 1431 + shift, 1240),
            );
            add(Reverse, rect(4547, 1296 + shift, 1151, 1332 + shift, 1240));
        }
        // These work trucks have no separate painted brake-light islands.
        // Fit compact auxiliary clusters to the actual fender, bin lip and
        // tailgate respectively.
        "TRAFCEMTR" | "CEMTR" => {
            add(
                Head,
                quad(-3180, [[909, 979], [1194, 979], [1194, 1140], [913, 1164]]),
            );
            add(FrontSignal, rect(-3050, 1076, 1316, 1184, 1438));
            add(Tail, rect(2693, 915, 823, 1087, 981));
            add(RearSignal, rect(2693, 1099, 823, 1200, 981));
            add(Reverse, rect(2693, 815, 823, 902, 981));
        }
        "TRAFDMPTR" => {
            add(
                Head,
                quad(-3250, [[902, 871], [1213, 871], [1212, 1060], [902, 1085]]),
            );
            add(FrontSignal, rect(-3050, 1076, 1219, 1184, 1332));
            add(Tail, rect(3033, 803, 1163, 993, 1287));
            add(RearSignal, rect(3033, 1005, 1163, 1100, 1287));
            add(Reverse, rect(3033, 699, 1163, 792, 1287));
        }
        "TRAFGARB" | "GARB" => {
            add(
                Head,
                quad(
                    -3260,
                    [[911, 1014], [1186, 1014], [1186, 1148], [911, 1181]],
                ),
            );
            add(FrontSignal, rect(-3043, 1087, 1320, 1191, 1445));
            add(Tail, rect(3600, 807, 1670, 990, 1790));
            add(RearSignal, rect(3600, 1001, 1670, 1101, 1790));
            add(Reverse, rect(3600, 699, 1670, 797, 1790));
        }
        "SEMI" => {
            add(
                Head,
                quad(
                    -3840,
                    [[810, 1428], [1225, 1428], [1248, 1495], [821, 1581]],
                ),
            );
            add(FrontSignal, rect(-4016, 797, 605, 949, 628));
            add(Tail, rect(4397, 425, 1006, 533, 1115));
            add(RearSignal, rect(4397, 425, 958, 533, 997));
            add(Reverse, rect(4397, 425, 912, 533, 947));
        }
        "TRAFCAMPER" => {
            add(Tail, rect(2563, 816, 861, 940, 954));
            add(RearSignal, rect(2563, 954, 861, 989, 954));
            add(Reverse, rect(2563, 771, 861, 803, 954));
        }
        "TRAILERA" => {
            add(Tail, rect(5131, 761, 899, 993, 1034));
            add(RearSignal, rect(5131, 1004, 899, 1125, 1034));
            add(Reverse, rect(5131, 659, 899, 749, 1034));
        }
        "TRAILERB" => {
            // The ramps hide the lower sill from a following driver. Stack
            // the lenses up the sloping, exposed outer uprights instead.
            add(Tail, rect(7378, 1230, 1085, 1335, 1285));
            add(RearSignal, rect(7295, 1230, 1305, 1335, 1435));
            add(Reverse, rect(7460, 1230, 950, 1335, 1065));
        }
        "TRAILERCMT" => {
            // The cement rig maps a different, asymmetric lamp bar.
            let x = if side < 0 { 221 } else { 144 };
            add(Tail, rect(7655, x - 47, 909, x + 47, 984));
            add(RearSignal, rect(7655, 333, 909, 433, 984));
            add(Reverse, rect(7655, 478, 909, 578, 984));
        }
        "TRAILERCON" | "TRAILERCRATE" | "TRAILERLOG" => {
            let x = if side < 0 { 548 } else { 520 };
            let y = if name == "TRAILERCON" { 849 } else { 932 };
            add(Tail, rect(7655, x - 48, y - 45, x + 48, y + 45));
            add(RearSignal, rect(7655, x + 118, y - 45, x + 206, y + 45));
            add(Reverse, rect(7655, x - 204, y - 45, x - 110, y + 45));
        }
        _ => {}
    }
}
