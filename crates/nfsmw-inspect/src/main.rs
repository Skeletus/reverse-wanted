use nfsmw_formats::{chunk, geometry, mesh, texture};
use std::{error::Error, fs::File, io::Read, path::Path};
const MAX_INPUT: u64 = 64 * 1024 * 1024;
fn read_bounded(path: &Path) -> Result<Vec<u8>, Box<dyn Error>> {
    let file = File::open(path)?;
    if file.metadata()?.len() > MAX_INPUT {
        return Err("input exceeds 64 MiB cap".into());
    }
    let mut bytes = Vec::new();
    file.take(MAX_INPUT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_INPUT {
        return Err("input exceeds 64 MiB cap".into());
    }
    Ok(bytes)
}
fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: nfsmw-inspect <chunks|solids|meshes|textures> <asset-path>".into());
    }
    let mode = args[0].to_str().ok_or("invalid command")?;
    if !["chunks", "textures", "solids", "meshes"].contains(&mode) {
        return Err("expected chunks, solids, meshes or textures".into());
    }
    let bytes = read_bounded(Path::new(&args[1]))?;
    match mode {
        "meshes" => {
            let solids = geometry::parse(&bytes)?;
            let (mut vertex_count, mut index_count, mut material_count) = (0, 0, 0);
            for s in &solids {
                let m = mesh::decode_format4(s).map_err(|e| format!("{}: {e}", s.name))?;
                println!(
                    "{} vertices={} indices={} material_records={}",
                    s.name,
                    m.vertices.len(),
                    m.indices.len(),
                    m.material_records.len()
                );
                vertex_count += m.vertices.len();
                index_count += m.indices.len();
                material_count += m.material_records.len();
            }
            println!("{} format-4 meshes: {vertex_count} vertices, {index_count} indices, {material_count} material records. No LOD selection, draw partitioning, part transforms or rendering.", solids.len());
        }
        "solids" => {
            let solids = geometry::parse(&bytes)?;
            for s in &solids {
                println!(
                    "0x{:08X} offset=0x{:08X} bytes={} {}",
                    s.key, s.offset, s.size, s.name
                );
            }
            println!("{} indexed uncompressed solids. Use meshes to decode supported vertex/index streams; LOD selection and part assembly remain unresolved.", solids.len());
        }
        "chunks" => {
            let mut count = 0;
            chunk::walk(&bytes, 16, 100_000, |c, depth| {
                println!(
                    "{}0x{:08X} id=0x{:08X} payload={}",
                    "  ".repeat(depth),
                    c.offset,
                    c.id,
                    c.payload.len()
                );
                count += 1;
                Ok(())
            })?;
            println!("{count} chunks; framing verified to EOF. Mesh layouts are not decoded.");
        }
        "textures" => {
            let entries = texture::parse(&bytes, texture::Limits::default())?;
            let mut decoded = 0;
            for e in &entries {
                match &e.content {
                    texture::Content::Decoded(t) => {
                        decoded += 1;
                        println!(
                            "0x{:08X} {} {}x{} {:?} pixels={}",
                            e.key,
                            t.name,
                            t.width,
                            t.height,
                            t.format,
                            t.pixels.len()
                        );
                    }
                    texture::Content::UnsupportedCompression(magic) => println!(
                        "0x{:08X} UNSUPPORTED compression {:?}; declared decoded={}",
                        e.key,
                        String::from_utf8_lossy(magic),
                        e.decoded_len
                    ),
                }
            }
            println!(
                "{} entries: {decoded} decoded, {} unsupported. No files written.",
                entries.len(),
                entries.len() - decoded
            );
        }
        _ => unreachable!(),
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
