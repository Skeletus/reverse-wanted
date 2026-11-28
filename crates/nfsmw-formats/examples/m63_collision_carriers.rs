//! Scan installed files and bounded JDLZ/HUFF contents for unresolved prop resources.
//! Unframed key bytes are evidence for investigation only; a table requires bounded children.
use std::{
    env,
    error::Error,
    fs,
    path::{Path, PathBuf},
};

const LIMIT: usize = 64 * 1024 * 1024;
const FENCES: [u32; 2] = [0xbab2fd8b, 0x1c194c84];
#[derive(Default)]
struct Totals {
    files: usize,
    raw_bytes: u64,
    packed: usize,
    unpacked: u64,
    rejected: usize,
    tables: usize,
}
fn word(data: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        data.get(offset..offset.checked_add(4)?)?.try_into().ok()?,
    ))
}
fn table(data: &[u8], start: usize) -> Option<(usize, usize)> {
    let end = start
        .checked_add(8)?
        .checked_add(word(data, start + 4)? as usize)?;
    let mut pos = start + 8;
    if end > data.len() || end == pos {
        return None;
    }
    let mut records = 0;
    let mut fences = 0;
    while pos < end {
        if word(data, pos)? != 0x3b901 {
            return None;
        }
        let next = pos
            .checked_add(8)?
            .checked_add(word(data, pos + 4)? as usize)?;
        let aligned = (pos + 23) & !15;
        let count = word(data, aligned + 4)? as usize;
        if next > end || aligned + 16 + count.checked_mul(48)? > next {
            return None;
        }
        fences += usize::from(FENCES.contains(&word(data, aligned)?));
        records += 1;
        pos = next;
    }
    Some((records, fences))
}
fn inspect(data: &[u8], path: &str, depth: usize, totals: &mut Totals) {
    for (offset, bytes) in data.windows(4).enumerate() {
        match bytes {
            // Seafood patio and shack roof both reference this sequence.
            [0x7b, 0x0e, 0x67, 0xcf] => println!("sequence-key\t{path}\t{offset}\tcf670e7b"),
            [0x8b, 0xfd, 0xb2, 0xba] | [0x84, 0x4c, 0x19, 0x1c] => {
                println!("key\t{path}\t{offset}\t{:08x}", word(data, offset).unwrap());
            }
            [0, 0xb9, 3, 0x80] => {
                if let Some((count, fences)) = table(data, offset) {
                    totals.tables += 1;
                    println!("table\t{path}\t{offset}\t{count}\t{fences}");
                }
            }
            b"JDLZ" | b"HUFF" => {
                let huff = bytes == b"HUFF";
                if word(data, offset + 4) != Some(if huff { 0x1001 } else { 0x1002 }) {
                    continue;
                }
                let payload = &data[offset..];
                if depth >= 3 {
                    totals.rejected += 1;
                    println!("depth_limit\t{path}\t{offset}");
                    continue;
                }
                let result = if huff {
                    nfsmw_formats::huff::decode(payload, LIMIT).map(|r| r.bytes)
                } else {
                    nfsmw_formats::jdlz::decode(payload, LIMIT).map(|r| r.bytes)
                };
                let format = if huff { "HUFF" } else { "JDLZ" };
                match result {
                    Ok(decoded) => {
                        totals.packed += 1;
                        totals.unpacked += decoded.len() as u64;
                        inspect(
                            &decoded,
                            &format!("{path}@{offset}/{format}"),
                            depth + 1,
                            totals,
                        );
                    }
                    Err(error) => {
                        totals.rejected += 1;
                        println!("rejected\t{path}\t{offset}\t{format}\t{error}");
                    }
                }
            }
            _ => {}
        }
    }
}
fn files(directory: &Path, paths: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_dir() {
            files(&entry.path(), paths)?
        } else if kind.is_file() {
            paths.push(entry.path())
        }
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(
        env::args_os()
            .nth(1)
            .ok_or("pass the game installation root")?,
    );
    let mut paths = Vec::new();
    files(&root, &mut paths)?;
    paths.sort();
    let mut totals = Totals::default();
    for path in paths {
        let data = fs::read(&path)?;
        totals.files += 1;
        totals.raw_bytes += data.len() as u64;
        inspect(
            &data,
            &path.strip_prefix(&root)?.to_string_lossy(),
            0,
            &mut totals,
        );
    }
    println!(
        "summary\tfiles={}\traw_bytes={}\tdecoded_wrappers={}\tdecoded_bytes={}\trejected_wrappers={}\tbounded_tables={}",
        totals.files,
        totals.raw_bytes,
        totals.packed,
        totals.unpacked,
        totals.rejected,
        totals.tables
    );
    Ok(())
}
