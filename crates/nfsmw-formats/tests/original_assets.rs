//! Explicitly opt in with NFS_MW_ROOT and `cargo test -- --ignored`.
//! No proprietary fixtures are copied into this workspace.
use nfsmw_formats::{
    chunk, dxt, geometry, jdlz, mesh, plain_tpk,
    texture::{self, Content, DxtFormat},
};
use std::{fs, path::PathBuf};
fn root() -> PathBuf {
    std::env::var_os("NFS_MW_ROOT")
        .map(PathBuf::from)
        .expect("set NFS_MW_ROOT to the untouched original installation")
}
#[test]
#[ignore = "requires original installed assets through NFS_MW_ROOT"]
fn original_jdlz_pairs_are_byte_identical() {
    let root = root();
    for (packed, plain) in [
        ("GLOBAL/gameplay.lzc", "GLOBAL/gameplay.bin"),
        ("GLOBAL/GlobalB.lzc", "GLOBAL/GLOBALB.BUN"),
        ("GLOBAL/InGameB.lzc", "GLOBAL/InGameB.bun"),
    ] {
        let packed = fs::read(root.join(packed)).unwrap();
        let plain = fs::read(root.join(plain)).unwrap();
        let decoded = jdlz::decode(&packed, 64 * 1024 * 1024).unwrap();
        assert_eq!(decoded.bytes, plain);
        assert!(decoded.consumed <= decoded.compressed_size);
    }
}
#[test]
#[ignore = "requires original installed assets through NFS_MW_ROOT"]
fn bmw_texture_keys_dimensions_and_geometry_framing() {
    let root = root().join("CARS/BMWM3GTR");
    let entries = texture::parse(
        &fs::read(root.join("TEXTURES.BIN")).unwrap(),
        texture::Limits::default(),
    )
    .unwrap();
    let expected = [
        (0x097B4E57, 32, 32, DxtFormat::Dxt3, 1024),
        (0x3118375D, 512, 512, DxtFormat::Dxt1, 131072),
        (0x33CCB33D, 256, 256, DxtFormat::Dxt3, 65536),
        (0x4174A2DD, 512, 512, DxtFormat::Dxt1, 131072),
        (0x41787965, 256, 256, DxtFormat::Dxt1, 32768),
        (0x59C6830A, 256, 256, DxtFormat::Dxt1, 32768),
        (0x817C7332, 256, 256, DxtFormat::Dxt1, 32768),
        (0xB1A80AF1, 256, 128, DxtFormat::Dxt1, 16384),
        (0xE6A9684F, 256, 128, DxtFormat::Dxt1, 16384),
        (0xF6944B9E, 256, 128, DxtFormat::Dxt1, 16384),
    ];
    assert_eq!(entries.len(), 10);
    for (key, w, h, format, size) in expected {
        let e = entries.iter().find(|e| e.key == key).unwrap();
        let Content::Decoded(t) = &e.content else {
            panic!("expected decoded texture")
        };
        assert_eq!(
            (t.width, t.height, t.format, t.pixels.len()),
            (w, h, format, size)
        );
        let rgba = dxt::decode(t.format, t.width, t.height, &t.pixels).unwrap();
        assert_eq!(rgba.len(), usize::from(w) * usize::from(h) * 4);
    }
    let geometry = fs::read(root.join("GEOMETRY.BIN")).unwrap();
    let mut ids = Vec::new();
    chunk::walk(&geometry, 16, 100_000, |c, _| {
        ids.push(c.id);
        Ok(())
    })
    .unwrap();
    assert!(ids.contains(&0x80134000));
    assert!(ids.contains(&0x80134010));
}

#[test]
#[ignore = "requires original installed assets through NFS_MW_ROOT"]
fn bmw_solid_directory_matches_all_original_records() {
    let bytes = fs::read(root().join("CARS/BMWM3GTR/GEOMETRY.BIN")).unwrap();
    let solids = geometry::parse(&bytes).unwrap();
    assert_eq!(solids.len(), 97);
    let base = solids.iter().find(|s| s.name == "BMWM3GTR_BASE_A").unwrap();
    assert_eq!(
        (base.key, base.offset, base.size),
        (0x56ef602c, 0xd00, 16452)
    );
    for name in [
        "BMWM3GTR_KIT00_BODY_A",
        "BMWM3GTR_KIT00_FRONT_TIRE_A",
        "BMWM3GTR_KIT00_INTERIOR_A",
    ] {
        assert!(solids.iter().any(|s| s.name == name));
    }
    // Mutations must fail even though outer chunk framing remains valid.
    let mut corrupt = bytes.clone();
    corrupt[0x3cc..0x3d0].copy_from_slice(&0xfffffff0u32.to_le_bytes());
    assert!(geometry::parse(&corrupt).is_err());
    let key_at = base.offset + 32;
    let mut corrupt = bytes;
    corrupt[key_at..key_at + 4].copy_from_slice(&0u32.to_le_bytes());
    assert!(geometry::parse(&corrupt).is_err());
}

#[test]
#[ignore = "requires original installed assets through NFS_MW_ROOT"]
fn all_bmw_format4_meshes_have_valid_vertices_and_indices() {
    let bytes = fs::read(root().join("CARS/BMWM3GTR/GEOMETRY.BIN")).unwrap();
    let solids = geometry::parse(&bytes).unwrap();
    let mut material_count = 0;
    for s in &solids {
        let m = mesh::decode_format4(s).unwrap_or_else(|e| panic!("{}: {e}", s.name));
        material_count += m.material_records.len();
        assert!(!m.vertices.is_empty());
        if s.name == "BMWM3GTR_BASE_A" {
            assert_eq!(
                (m.vertices.len(), m.indices.len(), m.material_records.len()),
                (345, 1062, 7)
            );
            assert_eq!(&m.indices[..6], &[0, 1, 2, 2, 3, 0]);
            assert!((m.vertices[0].position[0] - -1.0583488).abs() < 0.000001);
        }
    }
    assert_eq!(material_count, 238);
    // Explicit corruption probes in known BASE_A regions, never on disk.
    for (offset, value) in [
        (0x1050 + 0x30, 99u32),
        (0x1050 + 0x44, u32::MAX), // native material index-start field
        (0x1010 + 0x2c, u32::MAX),
        (0x1c00, f32::NAN.to_bits()),
    ] {
        let mut bad = bytes.clone();
        bad[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        let solids = geometry::parse(&bad).unwrap();
        let base = solids.iter().find(|s| s.name == "BMWM3GTR_BASE_A").unwrap();
        assert!(mesh::decode_format4(base).is_err());
    }
    let mut bad = bytes;
    bad[0x1330..0x1332].copy_from_slice(&u16::MAX.to_le_bytes());
    let solids = geometry::parse(&bad).unwrap();
    assert!(
        mesh::decode_format4(solids.iter().find(|s| s.name == "BMWM3GTR_BASE_A").unwrap()).is_err()
    );
}

#[test]
#[ignore = "requires original installed assets through NFS_MW_ROOT"]
fn global_plain_textures_decode_original_pixels_and_reject_bad_ranges() {
    let bytes = fs::read(root().join("GLOBAL/GLOBALB.BUN")).unwrap();
    let textures = plain_tpk::parse(&bytes, texture::Limits::default()).unwrap();
    assert_eq!(textures.len(), 127);
    assert_eq!(
        textures.iter().map(|t| t.rgba.len()).sum::<usize>(),
        9_898_240
    );
    for t in &textures {
        assert_eq!(
            t.rgba.len(),
            usize::from(t.width) * usize::from(t.height) * 4
        );
    }
    // Independent Python/Pillow reads of the installed bytes: DXT1 endpoint,
    // P8 + BGRA palette, and direct A8R8G8B8. No proprietary fixture is embedded.
    for (key, format, width, height, x, y, expected) in [
        (
            0x4c95c6f8,
            0x31545844,
            256,
            128,
            0usize,
            0usize,
            [90, 93, 82, 255],
        ),
        (0xbd1f0e0a, 41, 256, 128, 85, 42, [58, 58, 58, 255]),
        (0x28eefa9c, 21, 128, 64, 64, 32, [127, 127, 126, 255]),
    ] {
        let t = textures.iter().find(|t| t.key == key).unwrap();
        assert_eq!((t.format, t.width, t.height), (format, width, height));
        let offset = (y * usize::from(t.width) + x) * 4;
        assert_eq!(&t.rgba[offset..offset + 4], &expected);
    }
    let mut bad = bytes;
    bad[0x6f6c + 0x30..0x6f6c + 0x34].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(plain_tpk::parse(&bad, texture::Limits::default()).is_err());
}

#[test]
#[ignore = "requires original installed assets through NFS_MW_ROOT"]
fn race_bmw_geometry_textures_and_career_livery_match_original_assets() {
    let game = root();
    let car = game.join("CARS/BMWM3GTRE46");
    let bytes = fs::read(car.join("GEOMETRY.BIN")).unwrap();
    let solids = geometry::parse(&bytes).unwrap();
    let mut totals = (0usize, 0usize, 0usize);
    for solid in &solids {
        let m = mesh::decode_format4(solid).unwrap();
        totals.0 += m.vertices.len();
        totals.1 += m.indices.len();
        totals.2 += m.material_records.len();
    }
    assert_eq!(solids.len(), 98);
    assert_eq!(totals, (35_627, 81_351, 220));
    let bytes = fs::read(car.join("TEXTURES.BIN")).unwrap();
    let textures = texture::parse(&bytes, texture::Limits::default()).unwrap();
    assert_eq!(textures.len(), 11);
    for entry in &textures {
        let Content::Decoded(t) = &entry.content else {
            panic!("race BMW texture must decode: {:08x}", entry.key)
        };
        assert_eq!(
            dxt::decode(t.format, t.width, t.height, &t.pixels)
                .unwrap()
                .len(),
            usize::from(t.width) * usize::from(t.height) * 4
        );
    }
    let bytes = fs::read(car.join("VINYLS.BIN")).unwrap();
    let vinyls = plain_tpk::parse_compressed_selected(
        &bytes,
        &[0x849ff2f5, 0x02c984a0],
        texture::Limits::default(),
    )
    .unwrap();
    assert_eq!(vinyls.len(), 2);
    let design = vinyls.iter().find(|t| t.key == 0x849ff2f5).unwrap();
    let mask = vinyls.iter().find(|t| t.key == 0x02c984a0).unwrap();
    assert_eq!(design.name, "BMWM3GTRE46_PSRTEST");
    assert_eq!(mask.name, "BMWM3GTRE46_PSRTEST_MAS"); // stored name truncation
    for t in [&design, &mask] {
        assert_eq!((t.width, t.height, t.rgba.len()), (512, 512, 1_048_576));
    }
    // Independent decoded-palette observations, not expected shader output.
    for (x, y, design_pixel, mask_pixel) in [
        (0usize, 0usize, [128, 128, 128, 0], [0, 0, 0, 255]),
        (64, 64, [23, 48, 106, 101], [255, 255, 255, 255]),
        (354, 20, [241, 242, 245, 100], [255, 255, 255, 255]),
    ] {
        let at = (y * 512 + x) * 4;
        assert_eq!(&design.rgba[at..at + 4], &design_pixel);
        assert_eq!(&mask.rgba[at..at + 4], &mask_pixel);
    }
    let global = fs::read(game.join("GLOBAL/GLOBALB.BUN")).unwrap();
    let word = |at| u32::from_le_bytes(global[at..at + 4].try_into().unwrap());
    assert_eq!((word(0x2401f0), word(0x2401f4)), (0x30220, 53_792));
    // Empirically framed preset row 74: stride0x290, car at+8, name at+0x28.
    let preset = 0x2401f8 + 74 * 0x290;
    assert_eq!(preset, 0x24bf98);
    assert_eq!(&global[preset + 8..preset + 8 + 11], b"BMWM3GTRE46");
    assert_eq!(
        &global[preset + 0x28..preset + 0x28 + b"M3GTRCAREERSTART".len()],
        b"M3GTRCAREERSTART"
    );
    let native_hash = |s: &[u8]| {
        s.iter().fold(u32::MAX, |h, b| {
            h.wrapping_mul(33).wrapping_add(u32::from(*b))
        })
    };
    assert_eq!(native_hash(b"PSRTEST"), 0xe9886d54);
    assert_eq!(word(preset + 0x194), native_hash(b"PSRTEST"));
    assert_eq!(native_hash(b"BMWM3GTRE46_PSRTEST"), design.key);
}
