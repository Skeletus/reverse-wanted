//! Opt-in file-backed dependencies, not original-game behavioral measurements.
use nfsmw_vehicle::native_tire::{original_slip_angle_turns, TireCurve};

fn word(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}
fn mapped(bytes: &[u8], va: u32, size: usize) -> &[u8] {
    assert_eq!(&bytes[..2], b"MZ");
    let pe = word(bytes, 0x3c) as usize;
    assert_eq!(&bytes[pe..pe + 4], b"PE\0\0");
    let short = |at| u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap()) as usize;
    let base = word(bytes, pe + 24 + 28);
    assert_eq!(base, 0x400000);
    let rva = va.checked_sub(base).unwrap();
    let sections = pe + 24 + short(pe + 20);
    for i in 0..short(pe + 6) {
        let header = sections + i * 40;
        let start = word(bytes, header + 12);
        let length = word(bytes, header + 16);
        if rva >= start && u64::from(rva) + size as u64 <= u64::from(start + length) {
            let offset = (word(bytes, header + 20) + rva - start) as usize;
            return &bytes[offset..offset + size];
        }
    }
    panic!("non-file-backed native address {va:#x}");
}

#[test]
#[ignore = "requires original NFS_MW_ROOT speed.exe; hash authority in analysis/m5/evidence-index.json"]
fn original_angle_lookup_and_load_curve_contract() {
    let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
    let exe = std::fs::read(root.join("speed.exe")).unwrap();
    let raw = mapped(&exe, 0x8ecb70, 257 * 2);
    let table =
        std::array::from_fn(|i| u16::from_le_bytes(raw[i * 2..i * 2 + 2].try_into().unwrap()));
    assert_eq!((table[0], table[256]), (0, 8192));
    assert!(table.windows(2).all(|w| w[0] <= w[1]));
    assert_eq!(original_slip_angle_turns(0., 10., &table), 0.);
    assert_eq!(original_slip_angle_turns(10., 10., &table), 0.125);
    assert_eq!(original_slip_angle_turns(-10., 10., &table), -0.125);
    let small = original_slip_angle_turns(1., 10., &table);
    assert!(small > 0. && small < 0.125);
    assert_eq!(small, -original_slip_angle_turns(-1., 10., &table));
    let curve_bytes = mapped(&exe, 0x8f89e0, 24);
    let curve = TireCurve {
        samples: curve_bytes
            .chunks_exact(4)
            .map(|v| f32::from_le_bytes(v.try_into().unwrap()))
            .collect(),
        x_min: 0.,
        reciprocal_step: 0.5,
    };
    assert_eq!(curve.samples, [0., 1.2, 2.3, 3., 3., 2.8]);
    assert_eq!(curve.evaluate(-1.), 0.);
    assert_eq!(curve.evaluate(1.), 0.6);
    assert_eq!(curve.evaluate(6.), 3.);
    assert_eq!(curve.evaluate(11.), 2.8);
}
