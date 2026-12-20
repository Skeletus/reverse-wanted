//! RPK1 keeps original logical offsets, including alignment gaps. Sector workers
//! have independent cursors and a single decoded page. No extraction at startup.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, ErrorKind, Read, Seek, SeekFrom},
    path::Path,
    sync::{Arc, Mutex},
    time::SystemTime,
};

/// First owner wins in track directory order, matching the loose loader.
#[derive(Default, serde::Serialize, Deserialize)]
pub struct Resources {
    pub solids: BTreeMap<u32, (usize, usize)>,
    pub textures: BTreeMap<u32, (usize, usize)>,
}

#[derive(Deserialize)]
struct Index {
    // SHA-256 protects the index and installation. CRC checks each decoded page.
    blocks: Vec<(u64, usize, u64, usize, u32)>,
    files: BTreeMap<String, (u64, u64)>,
    resources: Option<Resources>,
    size: u64,
}
fn invalid() -> io::Error {
    io::Error::new(
        ErrorKind::InvalidData,
        "invalid Rockport archive or checksum",
    )
}
impl Index {
    fn load(file: &mut File, len: u64) -> io::Result<Self> {
        let mut trailer = [0; 36];
        file.seek(SeekFrom::End(-36))?;
        file.read_exact(&mut trailer)?;
        let n = u32::from_le_bytes(trailer[..4].try_into().unwrap()) as u64;
        let end = len.checked_sub(36 + n).ok_or_else(invalid)?;
        if end < 4 || n > 16 << 20 {
            return Err(invalid());
        }
        let mut raw = vec![0; n as usize];
        file.seek(SeekFrom::Start(end))?;
        file.read_exact(&mut raw)?;
        if Sha256::digest(&raw)[..] != trailer[4..] {
            return Err(invalid());
        }
        let index: Self = serde_json::from_slice(&raw)?;
        let mut pos = 0u64;
        for &(offset, raw, start, stored, _) in &index.blocks {
            if offset != pos
                || raw == 0
                || raw > 256 * 1024
                || stored == 0
                || stored > raw
                || start < 4
                || start > end.saturating_sub(stored as u64)
            {
                return Err(invalid());
            }
            pos += raw as u64;
        }
        if pos != index.size
            || index
                .files
                .values()
                .any(|&(at, n)| at > pos || n > pos - at)
        {
            return Err(invalid());
        }
        if let Some(r) = &index.resources {
            for &(at, n) in r.solids.values().chain(r.textures.values()) {
                if n == 0 || n > 64 << 20 || at.checked_add(n).is_none_or(|end| end as u64 > pos) {
                    return Err(invalid());
                }
            }
        }
        Ok(index)
    }
}
type CachedIndex = (std::path::PathBuf, u64, SystemTime, Arc<Index>);
pub struct Reader {
    file: File,
    size: u64,
    index: Option<Arc<Index>>,
    pos: u64,
    cached: Option<usize>,
    page: Vec<u8>,
    scratch: Vec<u8>,
}
impl Reader {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let mut file = File::open(path)?;
        let meta = file.metadata()?;
        let mut magic = [0; 4];
        let mut size = meta.len();
        let index = if size >= 4 && {
            file.read_exact(&mut magic)?;
            &magic == b"RPK1"
        } {
            static CACHE: Mutex<Vec<CachedIndex>> = Mutex::new(Vec::new());
            let key = path.canonicalize()?;
            let stamp = meta.modified()?;
            let mut cache = CACHE.lock().map_err(|_| invalid())?;
            let idx = if let Some(found) = cache
                .iter()
                .find(|(p, n, t, _)| *p == key && *n == size && *t == stamp)
            {
                found.3.clone()
            } else {
                let idx = Arc::new(Index::load(&mut file, size)?);
                if cache.len() >= 4 {
                    cache.remove(0);
                }
                cache.push((key, size, stamp, idx.clone()));
                idx
            };
            size = idx.size;
            Some(idx)
        } else {
            file.rewind()?;
            None
        };
        Ok(Self {
            file,
            size,
            index,
            pos: 0,
            cached: None,
            page: vec![],
            scratch: vec![],
        })
    }
    pub fn logical_len(&self) -> u64 {
        self.size
    }
    pub fn resources(&self) -> Option<&Resources> {
        self.index.as_ref()?.resources.as_ref()
    }
}
impl Read for Reader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let Some(index) = &self.index else {
            return self.file.read(out);
        };
        if self.pos >= self.size || out.is_empty() {
            return Ok(0);
        }
        let i = index.blocks.partition_point(|b| b.0 <= self.pos) - 1;
        let (start, raw, offset, stored, hash) = &index.blocks[i];
        if self.cached != Some(i) {
            self.cached = None;
            self.file.seek(SeekFrom::Start(*offset))?;
            self.page.resize(*raw, 0);
            if raw == stored {
                self.file.read_exact(&mut self.page)?;
            } else {
                self.scratch.resize(*stored, 0);
                self.file.read_exact(&mut self.scratch)?;
                if zstd::bulk::decompress_to_buffer(&self.scratch, &mut self.page[..])? != *raw {
                    return Err(invalid());
                }
            }
            if crc32fast::hash(&self.page) != *hash {
                return Err(invalid());
            }
            self.cached = Some(i);
        }
        let delta = (self.pos - start) as usize;
        let n = out.len().min(raw - delta);
        out[..n].copy_from_slice(&self.page[delta..delta + n]);
        self.pos += n as u64;
        Ok(n)
    }
}
impl Seek for Reader {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        if self.index.is_none() {
            return self.file.seek(from);
        }
        self.pos = match from {
            SeekFrom::Start(p) => Some(p),
            SeekFrom::Current(d) => self.pos.checked_add_signed(d),
            SeekFrom::End(d) => self.size.checked_add_signed(d),
        }
        .ok_or(ErrorKind::InvalidInput)?;
        Ok(self.pos)
    }
}

/// Preserve loose carriers for the editor and original-data tests.
pub fn vehicle(path: &Path) -> io::Result<Vec<u8>> {
    const LIMIT: u64 = 64 << 20;
    if let Some(base) = path.ancestors().find(|p| p.ends_with("CARS")) {
        let archive = base.join("vehicles.rpk");
        if archive.try_exists()? {
            let mut reader = Reader::open(archive)?;
            let name = path
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
                .to_ascii_uppercase();
            let &(start, n) = reader
                .index
                .as_ref()
                .ok_or_else(invalid)?
                .files
                .get(&name)
                .ok_or_else(|| io::Error::new(ErrorKind::NotFound, name))?;
            if n > LIMIT {
                return Err(invalid());
            }
            let mut bytes = vec![0; n as usize];
            reader.seek(SeekFrom::Start(start))?;
            reader.read_exact(&mut bytes)?;
            return Ok(bytes);
        }
    }
    if path.metadata()?.len() > LIMIT {
        return Err(invalid());
    }
    std::fs::read(path)
}
