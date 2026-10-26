use nfsmw_formats::{chunk, plain_tpk, texture::Limits};
use std::{fs, path::Path};
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let bytes = fs::read(&args[1]).unwrap();
    let mut keys = vec![];
    chunk::walk(&bytes, 16, 100000, |c, _| {
        if c.id == 0x33310002 {
            for row in c.payload.chunks_exact(8) {
                keys.push(u32::from_le_bytes(row[..4].try_into().unwrap()));
            }
        }
        Ok(())
    })
    .unwrap();
    let textures = plain_tpk::parse(&bytes, Limits::default())
        .or_else(|_| plain_tpk::parse_compressed_selected(&bytes, &keys, Limits::default()))
        .or_else(|_| {
            nfsmw_formats::texture::parse(&bytes, Limits::default()).map(|entries| {
                entries
                    .into_iter()
                    .filter_map(|e| match e.content {
                        nfsmw_formats::texture::Content::Decoded(t) => {
                            let rgba =
                                nfsmw_formats::dxt::decode(t.format, t.width, t.height, &t.pixels)
                                    .unwrap();
                            Some(plain_tpk::Texture {
                                key: e.key,
                                name: t.name,
                                width: t.width,
                                height: t.height,
                                rgba,
                                format: 0,
                                descriptor_offset: e.data_offset,
                                pixel_offset: e.data_offset,
                            })
                        }
                        _ => None,
                    })
                    .collect()
            })
        })
        .unwrap();
    for t in textures {
        println!(
            "{:08x}\t{}\t{}x{}\t{:x}\t{:x}",
            t.key, t.name, t.width, t.height, t.descriptor_offset, t.pixel_offset
        );
        if args.len() > 2 {
            let dest = Path::new(&args[2]);
            fs::create_dir_all(dest).unwrap();
            fs::write(
                dest.join(format!("{}-{}x{}.rgba", t.name, t.width, t.height)),
                &t.rgba,
            )
            .unwrap();
        }
    }
}
