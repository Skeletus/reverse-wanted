//! Final in-place fittings for the isolated XB placements not covered by
//! facade or roof reconstruction. Several have a destructible owner. Keep
//! every new triangle in its source draw so culling and pose stay attached.
use super::{Mesh, Scene, Vertex};
use glam::{Vec2, Vec3, Vec4};
use std::collections::BTreeMap;
mod fittings;

// Reference identifiers are local to a particular scene. Also require the
// source solid to match: another instance of the same material is not a fit.
fn selected(solid: &str, key: (u32, usize)) -> bool {
    match solid {
        "XB_CT_TIRESHOPAWNING_1B_00" => matches!(key, (102, 13)),
        "XB_CT_TIRESHOPPOST_1B_00" => matches!(key, (102, 15) | (102, 16) | (102, 17) | (102, 18)),
        "XB_BLUESTRIPGASPILLAR_1B_00" => matches!(
            key,
            (118, 9)
                | (118, 10)
                | (119, 5)
                | (119, 6)
                | (430, 9)
                | (430, 10)
                | (432, 18)
                | (432, 19)
                | (438, 8)
                | (438, 9)
                | (729, 14)
                | (729, 15)
                | (929, 0)
                | (929, 1)
                | (1633, 10)
                | (1633, 11)
                | (1723, 39)
                | (1723, 40)
        ),
        "XB_ROLLINGDONUT_1B_BK_00" => matches!(key, (129, 47) | (821, 36)),
        "XB_DONUTSIGNB_1B_BK_00" => matches!(key, (129, 142) | (821, 76)),
        "XB_TRELLISTOWERCOLLAPSEDTOPA_1B_RB_00" => matches!(
            key,
            (134, 393)
                | (134, 394)
                | (1532, 266)
                | (1602, 273)
                | (1603, 28)
                | (1603, 29)
                | (1626, 367)
                | (1902, 39)
                | (1902, 40)
        ),
        "XB_SEAFOODPLACESUPPORT_1B_00" => matches!(
            key,
            (316, 61) | (316, 62) | (316, 63) | (1530, 86) | (1530, 87) | (1824, 18)
        ),
        "XB_SEAFOODPLACEPATIOA_1B_00" => matches!(key, (316, 64) | (1530, 89)),
        "XB_CASTROLSIGNBOARD_1B_EA_00" => {
            matches!(key, (381, 1) | (931, 45) | (1525, 73) | (1525, 74))
        }
        "XB_CP_CONDOREFONLY_1B_00" => matches!(key, (416, 717) | (416, 718)),
        "XB_BUSSTATIONUPWINDOW_1B_00" => matches!(key, (907, 134)),
        "XB_BUSBACKTGLSDOOR1_1B_00" => matches!(key, (907, 137)),
        "XB_BUSSIDEGLSDOOR1_1B_00" => matches!(key, (907, 138)),
        "XB_BUSSIDEGLSDOOR2_1B_00" => matches!(key, (907, 141)),
        "XB_BUSFRNTGLSDOOR1_1B_00" => matches!(key, (907, 157)),
        "XB_TC_STADIUM_TUNNELUP_1B_00" => matches!(key, (1508, 86)),
        "XB_SCAFFOLDBASE_A_1B_00" => {
            matches!(key, (1510, 350) | (1810, 296) | (1830, 158) | (1912, 139))
        }
        "XB_BURGERKINGSIGN_1B_RB_00" => matches!(key, (1531, 25)),
        "XB_TRELLISTOWERWITHRAMP_1B_LL_00" => matches!(key, (1532, 273) | (1582, 3) | (1602, 262)),
        "XB_CPCRNBUILDW4_1A_00" => matches!(key, (1533, 20) | (1917, 81)),
        "XB_BEACHGATE01_1B_00" => matches!(key, (1625, 0) | (1636, 2) | (1636, 3) | (1804, 44)),
        "XB_BEACHGATE02_1B_00" => matches!(key, (1625, 3) | (1804, 0)),
        "XB_BEACHGATE01L_1B_00" => matches!(key, (1625, 22) | (1636, 43) | (1636, 44) | (1804, 41)),
        "XB_BEACHGATE01R_1B_00" => {
            matches!(key, (1635, 101) | (1636, 13) | (1636, 14) | (1804, 26))
        }
        "XB_CP_TRAINBRIDGETOP02_1B_00" => matches!(key, (1704, 123) | (1711, 115) | (1722, 23)),
        "XB_CP_TRAINBRIDGE_1B_00" => matches!(
            key,
            (1704, 134) | (1711, 85) | (1711, 86) | (1714, 264) | (1714, 265)
        ),
        "XB_GREENHOUSEA_1B_CK_00" => matches!(key, (1707, 249) | (1707, 250)),
        "XB_CP_TRAINBRIDGETOP_1B_00" => matches!(key, (1711, 88) | (1711, 89)),
        "XB_PRISONINTERIORD_1B_00" => matches!(
            key,
            (1833, 225)
                | (1833, 226)
                | (1833, 227)
                | (1833, 228)
                | (1803, 280)
                | (1803, 281)
                | (1803, 282)
                | (1803, 283)
        ),
        _ => false,
    }
}

pub(super) fn rebuild(scene: &mut Scene) {
    for mesh in &mut scene.meshes {
        let Some(src) = mesh.environment.as_ref() else {
            continue;
        };
        if src.model_lods.is_some() || mesh.indices.is_empty() {
            continue;
        }
        let Some(name) = mesh.name.split(':').nth(2) else {
            continue;
        };
        if !name.starts_with("XB_") {
            continue;
        }
        let solid = name.split("_DEINST").next().unwrap();
        if !selected(solid, (src.scene, src.placement)) {
            continue;
        }
        // Match the structural submission rather than plaques, wiring or
        // foreground decals which can share its placement.
        use fittings::Kind::*;
        let atlas = src.atlas.as_ref();
        let kind = match solid {
            "XB_ROLLINGDONUT_1B_BK_00" => {
                refine(mesh, true);
                continue;
            }
            "XB_DONUTSIGNB_1B_BK_00" => {
                refine(mesh, false);
                continue;
            }
            "XB_BURGERKINGSIGN_1B_RB_00" if atlas == "SGN_BURGERKING_A_RB" => {
                refine(mesh, false);
                continue;
            }
            "XB_CASTROLSIGNBOARD_1B_EA_00" if atlas == "ARC_STEELGUIRDER_01" => Girder,
            "XB_CT_TIRESHOPPOST_1B_00" if atlas == "OBJ_METAL01" => Bearing,
            "XB_BLUESTRIPGASPILLAR_1B_00" | "XB_SEAFOODPLACESUPPORT_1B_00" => Bearing,
            "XB_SEAFOODPLACEPATIOA_1B_00" if atlas == "ARC_COLONIAL1RAILING" => Handrail,
            "XB_CT_TIRESHOPAWNING_1B_00" if atlas == "ARC_WHOUSEK_01B" => Fascia,
            "XB_CP_CONDOREFONLY_1B_00" => Fascia,
            "XB_TC_STADIUM_TUNNELUP_1B_00" if atlas == "ARC_CAMPUS_HERITAGE4_WA" => Cornice,
            "XB_SCAFFOLDBASE_A_1B_00" if atlas == "ARC_CONCRETE_C_JG" => Footing,
            "XB_GREENHOUSEA_1B_CK_00" if atlas == "ARC_SHINGLEWAREHOUSE" => Greenhouse,
            "XB_PRISONINTERIORD_1B_00" if atlas == "ARC_CAMPUS_HALL1" => Handrail,
            s if s.starts_with("XB_CP_TRAINBRIDGE") => Girder,
            s if s.starts_with("XB_TRELLIS") && atlas == "ARC_CROSSBEAM_C_LL" => Truss,
            s if s.starts_with("XB_BEACHGATE") && atlas != "ARC_WALL_D" => Gate,
            _ if atlas == "ARC_CAMPUS_MB_GLASSPANE" => Sash,
            _ => continue,
        };
        fittings::fit(mesh, kind);
    }
}

fn point(p: Vec3) -> [i32; 3] {
    (p * 1000.).round().as_ivec3().to_array()
}

/// Subdivide the round pastry and cast sign mouldings. Fit cubic Hermite
/// midpoints using welded positions, but retain independent indices at UV
/// seams. The shared tangent plane prevents splits through the icing.
fn refine(mesh: &mut Mesh, torus: bool) {
    let mut normals = BTreeMap::<_, Vec3>::new();
    let original = std::mem::take(&mut mesh.indices);
    for tri in original.chunks_exact(3) {
        let v = [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[i as usize]);
        let [a, b, c] = v.map(|v| Vec3::from(v.position));
        let Some(mut n) = (b - a).cross(c - a).try_normalize() else {
            continue;
        };
        if n.dot(v.iter().map(|v| Vec3::from(v.normal)).sum()) < 0. {
            n = -n;
        }
        for p in [a, b, c] {
            *normals.entry(point(p)).or_default() += n;
        }
    }
    let mut midpoints = BTreeMap::new();
    mesh.indices.reserve(original.len() * 4);
    for t in original.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]];
        let [ab, bc, ca] = [[a, b], [b, c], [c, a]].map(|mut edge| {
            edge.sort_unstable();
            *midpoints.entry(edge).or_insert_with(|| {
                let [v, w] = edge.map(|i| mesh.vertices[i as usize]);
                let [p, q] = [v, w].map(|a| Vec3::from(a.position));
                let normal = |p: Vec3, v: Vertex| {
                    normals
                        .get(&point(p))
                        .and_then(|n| n.try_normalize())
                        .or_else(|| Vec3::from(v.normal).try_normalize())
                        .unwrap_or(Vec3::Y)
                };
                let (u, n) = (normal(p, v), normal(q, w));
                let d = q - p;
                let delta = (n * d.dot(n) - u * d.dot(u)) * 0.125;
                let limit: f32 = if torus { 0.16 } else { 0.046 };
                let shift = if !torus && u.dot(n) < 0.62 {
                    Vec3::ZERO
                } else {
                    delta.clamp_length_max(limit.min(d.length() * 0.11))
                };
                let index = mesh.vertices.len() as u32;
                mesh.vertices.push(Vertex {
                    position: ((p + q) * 0.5 + shift).to_array(),
                    normal: (u + n).try_normalize().unwrap_or(u).to_array(),
                    uv: Vec2::from(v.uv).lerp(Vec2::from(w.uv), 0.5).to_array(),
                    color: Vec4::from(v.color)
                        .lerp(Vec4::from(w.color), 0.5)
                        .to_array(),
                });
                index
            })
        });
        mesh.indices
            .extend([a, ab, ca, ab, b, bc, ca, bc, c, ab, bc, ca]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EnvironmentAlpha, EnvironmentSource, Texture};
    use std::sync::Arc;

    fn pane() -> Mesh {
        let mut rgba = vec![0u8; 8 * 8 * 4];
        rgba[12..16].copy_from_slice(&[142, 144, 146, 255]);
        Mesh {
            name: "907:137:XB_BUSBACKTGLSDOOR1_1B_00:glassreflect:m63".into(),
            environment: Some(EnvironmentSource {
                catalog_id: "test".into(),
                disk: 907,
                scene: 907,
                placement: 137,
                solid: 1,
                draw: 2,
                atlas: "ARC_CAMPUS_MB_GLASSPANE".into(),
                texture_key: 1,
                fingerprint: [0; 32],
                alpha: EnvironmentAlpha::Cutout,
                local_to_world: glam::Mat4::IDENTITY,
                model_lods: None,
                model_bounds: None,
            }),
            vertices: [[0., 0.], [1., 0.], [1., 1.], [0., 1.]]
                .map(|[s, t]| Vertex {
                    position: [s * 2., t * 3., 0.],
                    normal: [0., 0., 1.],
                    uv: [s, t],
                    color: [1.; 4],
                })
                .to_vec(),
            indices: vec![0, 1, 2, 2, 3, 0],
            texture: Texture {
                width: 8,
                height: 8,
                rgba: rgba.into(),
            },
            transparent: false,
            tint: [2., 2., 2., 1.],
        }
    }

    #[test]
    fn moving_door_keeps_its_draw_and_an_unobstructed_opening() {
        let source = pane();
        let mut scene = Scene {
            meshes: vec![source.clone()],
        };
        rebuild(&mut scene);
        assert_eq!(scene.meshes.len(), 1);
        let m = &scene.meshes[0];
        assert_eq!(m.name, source.name);
        assert_eq!(m.environment.as_ref().unwrap().placement, 137);
        assert!(Arc::ptr_eq(&m.texture.rgba, &source.texture.rgba));
        assert_eq!(&m.indices[..6], &source.indices);
        assert!(m.vertices.len() > 4);
        for v in &m.vertices[4..] {
            let [x, y, z] = v.position;
            assert!(x.min(2. - x) < 0.04 || y.min(3. - y) < 0.04);
            assert!(z.abs() < 0.092);
            assert_eq!(v.uv, [3.5 / 8., 0.5 / 8.]);
            assert!(Vec3::from(v.normal).is_normalized());
        }
        for t in m.indices[6..].chunks_exact(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(m.vertices[i as usize].position));
            assert!((b - a).cross(c - a).length() > 1e-7);
        }
    }

    #[test]
    fn unrelated_placement_or_prebuilt_model_is_not_refitted() {
        let mut scene = Scene {
            meshes: vec![pane(); 4],
        };
        scene.meshes[0].environment.as_mut().unwrap().scene = 905;
        scene.meshes[1].environment.as_mut().unwrap().placement = 141;
        scene.meshes[2].environment.as_mut().unwrap().model_lods = Some([6, 6, 6]);
        scene.meshes[3].name = "907:137:XB_UNRELATED:glassreflect:m63".into();
        rebuild(&mut scene);
        assert!(scene
            .meshes
            .iter()
            .all(|m| m.vertices.len() == 4 && m.indices.len() == 6));
    }

    #[test]
    fn curved_moulding_retains_uv_splits_but_shares_the_midpoint_position() {
        let mut m = pane();
        m.vertices[3].position[2] = 0.92;
        let mut p = m.vertices[0];
        p.uv[0] += 1.;
        m.vertices.push(p);
        m.indices[5] = 4;
        refine(&mut m, true);
        assert_eq!(m.indices.len(), 24);
        let a = m.vertices[m.indices[2] as usize];
        let b = m.vertices[m.indices[14] as usize];
        assert_eq!(a.position, b.position);
        assert_ne!(a.uv, b.uv);
        assert!(Vec3::from(a.normal).is_normalized());
        assert!(m.vertices[5..].iter().any(|v| {
            let z = v.position[2];
            z.abs() > 0.0001 && (z - 0.46).abs() > 0.0001
        }));
    }

    #[test]
    fn truss_inclination_preserves_face_diagonals_and_bounds_the_work() {
        let mut m = pane();
        for v in &mut m.vertices {
            let rot = glam::Quat::from_rotation_z(0.43);
            v.position = (rot * Vec3::from(v.position)).to_array();
        }
        fittings::fit(&mut m, fittings::Kind::Truss);
        // Four perimeter sections, no rail along the shared diagonal.
        assert_eq!(m.vertices.len(), 4 + 4 * 64);
        assert!(m.vertices[4..].iter().all(|v| v.position[2].abs() < 0.08));
    }
}
