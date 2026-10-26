use nfsmw_formats::world_mesh;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::PathBuf,
};
#[test]
#[ignore = "requires original NFS_MW_ROOT assets"]
fn sector141_world_streams_and_referenced_global_geometry() {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT"));
    let mut f = File::open(root.join("TRACKS/STREAML2RA.BUN")).unwrap();
    let keys = [
        0x2fc6951b, 0xc434de72, 0x8327aaa3, 0xc64c3118, 0x25dfb2ca, 0x54a4fc3f, 0x704ce833,
        0x5c8ebd14, 0xdf19d973, 0x0298c5cc, 0xba39867a, 0x48752be8, 0x078e2841, 0xa6a6f20c,
        0x3b96b6c0, 0x943cf5d2, 0xa182a1c3, 0x52c20578, 0x83c298a8, 0x3cb3e284, 0x9fbc4239,
        0xf8c2dc3b, 0x49cf372c,
    ];
    for (base, len, expected) in [(0, 18707408, 23), (0x95d0800, 207200, 12)] {
        f.seek(SeekFrom::Start(base as u64)).unwrap();
        let mut bytes = vec![0; len];
        f.read_exact(&mut bytes).unwrap();
        let solids = world_mesh::parse(&bytes, base).unwrap();
        let selected: Vec<_> = solids
            .iter()
            .filter(|s| base != 0 || keys.contains(&s.key))
            .collect();
        assert_eq!(selected.len(), expected);
        for s in selected {
            let m = world_mesh::decode(s).unwrap_or_else(|e| panic!("{}: {}", s.name, e));
            assert!(!m.draws.is_empty());
            for draw in m.draws {
                assert_eq!(draw.indices.len() % 3, 0);
                assert!(!draw.indices.is_empty());
            }
        }
    }
}
#[test]
#[ignore = "requires original NFS_MW_ROOT assets"]
fn streamed_tpk_absolute_alignment_and_dxt5() {
    use nfsmw_formats::{plain_tpk, texture::Limits};
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT"));
    let mut f = File::open(root.join("TRACKS/STREAML2RA.BUN")).unwrap();
    let base = 18710528;
    f.seek(SeekFrom::Start(base)).unwrap();
    let mut header = [0; 8];
    f.read_exact(&mut header).unwrap();
    let length = u32::from_le_bytes(header[4..].try_into().unwrap()) as usize;
    let mut bytes = header.to_vec();
    bytes.resize(length + 8, 0);
    f.read_exact(&mut bytes[8..]).unwrap();
    let textures = plain_tpk::parse_selected_at(
        &bytes,
        base as usize,
        Some(&[0xbf657865]),
        Limits::default(),
    )
    .unwrap();
    assert_eq!(textures.len(), 1);
    let t = &textures[0];
    assert_eq!(t.name, "ORG_CT_TREELINE1");
    assert_eq!(t.format, 0x35545844);
    assert_eq!(
        t.rgba.len(),
        usize::from(t.width) * usize::from(t.height) * 4
    );
    assert_eq!(t.descriptor_offset, 18717556);
    assert!(t.rgba.chunks_exact(4).any(|p| p[3] == 0));
    assert!(t.rgba.chunks_exact(4).any(|p| p[3] == 255));
}
