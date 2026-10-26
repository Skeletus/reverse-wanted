use nfsmw_formats::{chunk, huff, jdlz};
use std::fs;
fn main() {
    let d =
        fs::read("D:/NFS MW/Need for Speed Most Wanted 2005/GLOBAL/HUDS_Custom_00.bin").unwrap();
    chunk::walk(&d, 8, 10000, |c, _| {
        if c.id == 0x33310003 {
            for r in c.payload.chunks_exact(24) {
                let u = |i| u32::from_le_bytes(r[i..i + 4].try_into().unwrap()) as usize;
                let b = &d[u(4)..u(4) + u(8)];
                let x = if &b[..4] == b"HUFF" {
                    huff::decode(b, 1000000).unwrap().bytes
                } else {
                    jdlz::decode(b, 1000000).unwrap().bytes
                };
                let m = &x[x.len() - 156..];
                println!(
                    "key{:x} {} size{} metadata{:02x?}",
                    u(0),
                    String::from_utf8_lossy(&m[12..36]),
                    x.len(),
                    m
                );
                fs::write(format!("analysis/m5/hud-assets/{:x}.decoded", u(0)), x).unwrap();
            }
        }
        Ok(())
    })
    .unwrap();
}
