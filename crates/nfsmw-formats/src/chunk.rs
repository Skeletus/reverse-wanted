//! LE {id, payload_size} framing: native 0x6589a0 and 0x64a9c0.
//! The high bit marks containers in the sampled PC geometry/texture assets.
use crate::{u32le, Error, Result};

#[derive(Debug, Clone, Copy)]
pub struct Chunk<'a> {
    pub id: u32,
    pub offset: usize,
    pub payload: &'a [u8],
}
impl Chunk<'_> {
    pub fn is_container(&self) -> bool {
        self.id & 0x8000_0000 != 0
    }
}

pub struct Chunks<'a> {
    bytes: &'a [u8],
    base: usize,
    pos: usize,
}
impl<'a> Chunks<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            base: 0,
            pos: 0,
        }
    }
    fn at(bytes: &'a [u8], base: usize) -> Self {
        Self {
            bytes,
            base,
            pos: 0,
        }
    }
}
impl<'a> Iterator for Chunks<'a> {
    type Item = Result<Chunk<'a>>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.pos == self.bytes.len() {
            return None;
        }
        let result = (|| {
            let offset = self
                .base
                .checked_add(self.pos)
                .ok_or(Error("offset overflow"))?;
            let header = self
                .bytes
                .get(self.pos..)
                .ok_or(Error("invalid position"))?;
            let id = u32le(header, 0)?;
            let size = u32le(header, 4)? as usize;
            let start = self.pos.checked_add(8).ok_or(Error("offset overflow"))?;
            let end = start
                .checked_add(size)
                .ok_or(Error("chunk size overflow"))?;
            let payload = self
                .bytes
                .get(start..end)
                .ok_or(Error("chunk outside parent"))?;
            self.pos = end;
            Ok(Chunk {
                id,
                offset,
                payload,
            })
        })();
        if result.is_err() {
            self.pos = self.bytes.len();
        }
        Some(result)
    }
}

/// Depth-first visitor; both nesting and total chunk count are caller-bounded.
pub fn walk<'a>(
    bytes: &'a [u8],
    max_depth: usize,
    max_chunks: usize,
    mut visitor: impl FnMut(Chunk<'a>, usize) -> Result<()>,
) -> Result<()> {
    let mut stack = vec![(Chunks::new(bytes), 0usize)];
    let mut count = 0usize;
    while let Some((iter, depth)) = stack.last_mut() {
        let depth = *depth;
        match iter.next() {
            None => {
                stack.pop();
            }
            Some(chunk) => {
                let chunk = chunk?;
                if count == max_chunks {
                    return Err(Error("chunk count cap exceeded"));
                }
                count += 1;
                visitor(chunk, depth)?;
                if chunk.is_container() && !chunk.payload.is_empty() {
                    if depth >= max_depth {
                        return Err(Error("chunk depth cap exceeded"));
                    }
                    let base = chunk
                        .offset
                        .checked_add(8)
                        .ok_or(Error("offset overflow"))?;
                    stack.push((Chunks::at(chunk.payload, base), depth + 1));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn framing_and_bounds() {
        let bytes = [1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 1, 0, 0, 0, 99];
        let chunks: Vec<_> = Chunks::new(&bytes).collect::<Result<_>>().unwrap();
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[1].payload, [99]);
        assert!(Chunks::new(&bytes[..16])
            .collect::<Result<Vec<_>>>()
            .is_err());
        let mut truncated = Chunks::new(&bytes[..3]);
        assert!(truncated.next().unwrap().is_err());
        assert!(truncated.next().is_none());
    }
    #[test]
    fn traversal_caps() {
        let bytes = [0, 0, 0, 128, 8, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0];
        assert!(walk(&bytes, 0, 10, |_, _| Ok(())).is_err());
        assert!(walk(&bytes, 1, 1, |_, _| Ok(())).is_err());
        let mut seen = Vec::new();
        walk(&bytes, 1, 2, |c, d| {
            seen.push((c.offset, d));
            Ok(())
        })
        .unwrap();
        assert_eq!(seen, [(0, 0), (8, 1)]);
    }
}
