use super::*;
use crate::{EnvironmentSource, Texture};

fn sheet(solid: &str, atlas: &str) -> Mesh {
    Mesh {
        environment: Some(EnvironmentSource {
            catalog_id: "test".into(),
            disk: 199,
            scene: 159,
            placement: 10,
            solid: 1,
            draw: 0,
            atlas: atlas.into(),
            texture_key: 1,
            fingerprint: [0; 32],
            alpha: EnvironmentAlpha::Opaque,
            local_to_world: glam::Mat4::IDENTITY,
            model_lods: None,
            model_bounds: None,
        }),
        name: format!("159:10:{solid}:wall@{atlas}:m63"),
        vertices: [[0., 0.], [1., 0.], [1., 1.], [0., 1.]]
            .map(|[s, t]| Vertex {
                position: [6. * s, 4. * t, 0.],
                normal: [0., 0., 1.],
                uv: [s, 1. - t],
                color: [0.75, 0.38, 0.4, 1.],
            })
            .to_vec(),
        indices: vec![0, 1, 2, 2, 3, 0],
        texture: Texture {
            width: 1,
            height: 1,
            rgba: [255; 4].into(),
        },
        transparent: false,
        tint: [2., 2., 2., 1.],
    }
}

#[test]
fn profiles_preserve_painted_coordinates_and_original_pose() {
    let source = sheet("XB_HOUSE", "ARC_OLDBRICKA_WALLA_LL");
    let mut m = source.clone();
    fit(&mut m, DRAW);
    assert!(eligible(&m));
    assert_eq!(m.name, source.name);
    assert!(std::sync::Arc::ptr_eq(
        &m.texture.rgba,
        &source.texture.rgba
    ));
    assert_eq!(&m.indices[..6], &source.indices);
    assert!(
        m.vertices.len() > 4 + 4 * 12,
        "a complete wall needs raised courses"
    );
    for v in &m.vertices[4..] {
        let [x, y, z] = v.position;
        assert!((0.0..=6.0).contains(&x) && (0.0..=4.0).contains(&y));
        assert!((-0.003..0.105).contains(&z));
        assert!((v.uv[0] - x / 6.).abs() < 0.0001 && (v.uv[1] - (1. - y / 4.)).abs() < 0.0001);
        assert!(Vec3::from(v.normal).is_normalized());
        assert_eq!(v.color[3], 1.);
    }
    for t in m.indices[6..].chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(m.vertices[i as usize].position));
        assert!((b - a).cross(c - a).length() > 1e-7);
    }
}

#[test]
fn double_sided_glazing_has_a_perimeter_but_no_diagonal_or_invented_mullions() {
    let mut m = sheet("XB_GLASS", "ARC_WALL_E");
    m.indices.extend([2, 1, 0, 0, 3, 2]);
    m.environment.as_mut().unwrap().alpha = EnvironmentAlpha::Glazing;
    assert_eq!(outline(&m, false).len(), 4);
    fit(&mut m, DRAW);
    assert_eq!(m.vertices.len(), 4 + 4 * 12);
    for v in &m.vertices[4..] {
        let [x, y, _] = v.position;
        assert!(x.min(6. - x).min(y.min(4. - y)) < 0.08);
    }
}

#[test]
fn street_sheets_require_exposed_wall_faces() {
    let mut m = sheet("TRN_WAREHOUSE", "ARC_FACTORYBRICK_01");
    assert!(eligible(&m));
    for v in &mut m.vertices {
        v.position.swap(1, 2);
    }
    assert!(!eligible(&m));
    assert!(!eligible(&sheet("TRN_ROAD", "ARC_CAMPUS_PKD_LOT")));
    assert!(!eligible(&sheet("XW_BARRIER", "ARC_WALL")));
    assert!(!eligible(&sheet("XB_SIGN", "SGN_FWY_EXIT")));
}

#[test]
fn collapsed_entrance_axes_keep_independent_jambs() {
    let mut m = sheet("XB_CONDOHGHA04_1B_00", "ARC_HOSPITAL_DOORS");
    m.indices = vec![0, 3, 0, 1, 2, 1];
    fit(&mut m, 48);
    assert_eq!(m.vertices.len(), 4 + 16);
    for tri in m.indices[6..].chunks_exact(3) {
        let x = tri.iter().map(|&i| m.vertices[i as usize].position[0]);
        assert!(x.clone().all(|v| v.abs() < 0.03) || x.clone().all(|v| (v - 6.).abs() < 0.03));
    }
}

#[test]
fn fan_centres_are_not_opposite_edges() {
    let mut m = sheet("XB_FACTORY", "ARC_FACTORYBRICK_01");
    // The top edge of the lower bay is an internal vertex on a split
    // side. Its position must not be looked up as a perimeter corner.
    m.vertices.push(Vertex {
        position: [0., 2., 0.],
        uv: [0., 0.5],
        ..m.vertices[0]
    });
    m.vertices.push(Vertex {
        position: [-3., 2., 0.],
        uv: [-0.5, 0.5],
        ..m.vertices[0]
    });
    m.indices = vec![0, 1, 4, 4, 1, 2, 4, 2, 3, 4, 3, 5, 4, 5, 0];
    fit(&mut m, DRAW);
    assert!(m.vertices.len() > 6);
    assert!(m.vertices[6..].iter().all(|v| {
        let [x, y, _] = v.position;
        x < 0.3 || y < 0.3 || x > 5.7 || y > 3.7
    }));
}

#[test]
fn narrow_gate_returns_stay_inside_the_original_paint() {
    let mut m = sheet("XB_BEACHGATE01_1B_00", "ARC_WALL_D");
    for v in &mut m.vertices {
        v.position[0] *= 0.022 / 6.;
        v.position[1] *= 0.76 / 4.;
    }
    fit(&mut m, DRAW);
    assert_eq!(m.vertices.len(), 4 + 2 * 8);
    for v in &m.vertices[4..] {
        assert!((0.0..=0.0221).contains(&v.position[0]));
        assert!(v.position[2].abs() < 0.006);
    }
}

#[test]
fn shared_budget_keeps_earlier_shells_intact() {
    let mesh = sheet("XB_HOUSE", "ARC_OLDBRICKA_WALLA_LL");
    let mut scene = Scene {
        meshes: vec![mesh; 400],
    };
    let before = Original::collect(&scene);
    scene.meshes[0].indices.extend([1, 2, 0]);
    before.rebuild(&mut scene);
    assert_eq!(scene.meshes[0].vertices.len(), 4);
    assert_eq!(scene.meshes[0].indices.len(), 9);
    assert!(scene.meshes[1..].iter().all(|m| m.vertices.len() > 4));
    assert!(
        scene
            .meshes
            .iter()
            .map(|m| m.vertices.len() - 4)
            .sum::<usize>()
            <= SECTOR
    );
}
