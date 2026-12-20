use super::*;
use crate::{TerrainClearance, Texture};

fn quad(name: &str, origin: Vec3, x: Vec3, y: Vec3) -> Mesh {
    let n = x.cross(y).normalize();
    let vertices = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]]
        .map(|uv| Vertex {
            position: (origin + uv[0] * x + uv[1] * y).into(),
            normal: n.into(),
            uv,
            color: [1.; 4],
        })
        .to_vec();
    Mesh {
        environment: None,
        name: name.into(),
        vertices,
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: Texture {
            width: 1,
            height: 1,
            rgba: vec![255; 4].into(),
        },
        tint: [2., 2., 2., 1.],
        transparent: false,
    }
}

fn wall() -> Mesh {
    quad(
        "1754:3:TRN_CP_NORTHJUNCTION:Cliff@TRNS_ALL_LF_CLIFFA_01",
        Vec3::ZERO,
        Vec3::X * 28.,
        Vec3::Y * 17.,
    )
}

#[test]
fn excludes_road_paint_masonry_and_dynamic_props() {
    for name in [
        "141:0:TRN_CT_ROAD_F:CLIFF@TRNS_ALL_LA_PAVEMENTA_Y",
        "944:4:TRN_CT_PROPS:TUN_roof@TUN_ROOF",
        "35:5:XB_SHOP:brick@ARC_WALLROCK_WINDOW",
        "35:5:TRN_BANK:Cliff@TRNS_CLIFFC_LU_01:m63",
        "35:5:TRN_SHADOW_ROCK:Cliff@TRNS_CLIFFC_LU_02",
        "35:3:PAN_CT_TERRAINA_01:Road",
    ] {
        let mut m = wall();
        m.name = name.into();
        assert_eq!(kind(&m), None, "{name}");
        assert_ne!(Surface::classify(name), Surface::Rock);
    }
    assert_eq!(Surface::classify(&wall().name), Surface::Rock);
    assert_eq!(
        Surface::classify("2:1:PAN_MOUNTAINS_COLLEGE_06:Summit"),
        Surface::Rock
    );
    assert_eq!(
        Surface::classify("2:1:XO_BOULDERB_1A_RB_00:brick"),
        Surface::Rock
    );
}

#[test]
fn road_buffers_and_protected_slope_foot_are_unchanged() {
    let road = quad(
        "1754:9:TRN_CP_ROAD:road@TRNS_ALL_LA_PAVEMENTA_Y",
        Vec3::ZERO,
        Vec3::X * 28.,
        Vec3::Z * 10.,
    );
    let mut scene = Scene {
        meshes: vec![wall(), road.clone()],
    };
    let terrain = build(&mut scene, &TerrainClearance::default());
    let loaded = &scene.meshes[1];
    assert_eq!(road.indices, loaded.indices);
    assert_eq!(
        bytemuck::cast_slice::<Vertex, u8>(&road.vertices),
        bytemuck::cast_slice::<Vertex, u8>(&loaded.vertices)
    );
    assert_eq!(terrain.coarse[1], 0);
    assert!(terrain.stats.protected_vertices > 0);
    for v in &scene.meshes[0].vertices {
        if v.position[1] <= 1.95 {
            assert_eq!(v.position[2], 0.);
        }
    }
    for site in &terrain.sites {
        let radius = site
            .axes
            .iter()
            .map(|a| a.length_squared())
            .sum::<f32>()
            .sqrt();
        assert!(site.center.y - radius >= 2.);
        assert!(site.axes[0].cross(site.axes[1]).dot(site.axes[2]) > 0.);
    }
}

#[test]
fn overpass_in_another_sector_locks_both_sides_of_contact() {
    let support = TerrainClearance::new(vec![[
        Vec3::new(-30., 8., -30.),
        Vec3::new(90., 8., -30.),
        Vec3::new(-30., 8., 90.),
    ]]);
    let mut scene = Scene {
        meshes: vec![wall()],
    };
    let data = build(&mut scene, &support);
    assert!(!data.sites.is_empty());
    for v in &scene.meshes[0].vertices {
        if (v.position[1] - 8.).abs() <= 1.95 {
            assert_eq!(v.position[2], 0.);
        }
    }
    for site in &data.sites {
        let radius = site
            .axes
            .iter()
            .map(|a| a.length_squared())
            .sum::<f32>()
            .sqrt();
        assert!(support.distance(site.center) >= radius + 2.);
    }
}

#[test]
fn reload_preserves_topology_pinned_borders_and_placement() {
    let prepare = || {
        let mut scene = Scene {
            meshes: vec![wall()],
        };
        let t = build(&mut scene, &TerrainClearance::default());
        (scene.meshes.remove(0), t)
    };
    let (m, t) = prepare();
    let (again, b) = prepare();
    assert!(t.stats.near_triangles > t.stats.far_triangles && t.stats.far_triangles > 2);
    assert!(t.stats.max_offset > 0.55 && t.stats.max_offset <= 1.36);
    assert!(t.stats.displaced_vertices > 200);
    assert_eq!(m.indices, again.indices);
    assert_eq!(
        bytemuck::cast_slice::<Vertex, u8>(&m.vertices),
        bytemuck::cast_slice::<Vertex, u8>(&again.vertices)
    );
    assert_eq!(t.sites.len(), b.sites.len());
    for (a, b) in t.sites.iter().zip(&b.sites) {
        assert_eq!((a.center, a.axes, a.variant), (b.center, b.axes, b.variant));
    }
    let (near, far) = m.indices.split_at(t.stats.near_triangles * 3);
    assert!(far.iter().all(|&i| m.vertices[i as usize].color[3] == 1.));
    assert!(near.iter().any(|&i| m.vertices[i as usize].color[3] < 0.));
    for indices in [near, far] {
        let mut edge_counts = HashMap::<[u32; 2], usize>::new();
        for tri in indices.chunks_exact(3) {
            let [a, b, c] = face(&m, tri);
            assert!((b - a).cross(c - a).z > 0.);
            for mut e in [[tri[0], tri[1]], [tri[1], tri[2]], [tri[2], tri[0]]] {
                e.sort_unstable();
                *edge_counts.entry(e).or_default() += 1;
            }
        }
        for ([i, j], count) in edge_counts {
            if count == 2 {
                continue;
            }
            assert_eq!(count, 1);
            for id in [i, j] {
                let [x, y, z] = m.vertices[id as usize].position;
                assert!(x == 0. || x == 28. || y == 0. || y == 17.);
                assert_eq!(z, 0.);
            }
        }
    }
}

#[test]
fn horizontal_cliff_atlas_cannot_spawn_rocks_or_move_vertices() {
    let m = quad(&wall().name, Vec3::ZERO, Vec3::X * 34., Vec3::Z * 12.);
    let mut scene = Scene {
        meshes: vec![m.clone()],
    };
    let t = build(&mut scene, &TerrainClearance::default());
    assert!(t.sites.is_empty());
    assert_eq!(t.stats.extra_bytes, 0);
    assert_eq!(m.indices, scene.meshes[0].indices);
    for (a, b) in m.vertices.iter().zip(&scene.meshes[0].vertices) {
        assert_eq!(a.position, b.position);
    }
}
