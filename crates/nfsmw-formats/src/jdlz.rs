//! Decoder corroborated with native 0x64db40 and three installed cleartext pairs.
//! `consumed` stops when decoded size is reached, as in tools/jdlz.py. Native final
//! flag consumption can differ; preserve trailing compressed bytes as evidence.
use crate::{u32le, Error, Result};
#[derive(Debug)]
pub struct Decoded {
    pub bytes: Vec<u8>,
    pub consumed: usize,
    pub compressed_size: usize,
}
pub fn decode(src: &[u8], max_output: usize) -> Result<Decoded> {
    if src.get(..8) != Some(b"JDLZ\x02\x10\x00\x00") {
        return Err(Error("unsupported JDLZ header"));
    }
    let expected = u32le(src, 8)? as usize;
    let compressed_size = u32le(src, 12)? as usize;
    if expected > max_output {
        return Err(Error("JDLZ output cap exceeded"));
    }
    if compressed_size < 16 || compressed_size > src.len() {
        return Err(Error("invalid JDLZ compressed size"));
    }
    let mut pos = 16usize;
    let mut byte = || {
        if pos >= compressed_size {
            return Err(Error("truncated JDLZ stream"));
        }
        let value = src[pos];
        pos += 1;
        Ok(u16::from(value))
    };
    let mut out = Vec::new();
    out.try_reserve_exact(expected)
        .map_err(|_| Error("JDLZ allocation failed"))?;
    let (mut flags1, mut flags2) = (1u16, 1u16);
    while out.len() < expected {
        if flags1 == 1 {
            flags1 = byte()? | 0x100;
        }
        if flags2 == 1 {
            flags2 = byte()? | 0x100;
        }
        if flags1 & 1 != 0 {
            let (a, b) = (usize::from(byte()?), usize::from(byte()?));
            let (length, distance) = if flags2 & 1 != 0 {
                (((a & 0xf0) << 4) + b + 3, (a & 0xf) + 1)
            } else {
                ((a & 0x1f) + 3, ((a & 0xe0) << 3) + b + 17)
            };
            flags2 >>= 1;
            if distance > out.len() || length > expected - out.len() {
                return Err(Error("invalid JDLZ backreference"));
            }
            for _ in 0..length {
                out.push(out[out.len() - distance]);
            }
        } else {
            out.push(byte()? as u8);
        }
        flags1 >>= 1;
    }
    Ok(Decoded {
        bytes: out,
        consumed: pos,
        compressed_size,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    fn stream(n: u32, body: &[u8]) -> Vec<u8> {
        let mut v = b"JDLZ\x02\x10\0\0".to_vec();
        v.extend(n.to_le_bytes());
        v.extend((16 + body.len() as u32).to_le_bytes());
        v.extend(body);
        v
    }
    #[test]
    fn literal_and_overlapping_copy() {
        let v = stream(7, &[2, 1, b'A', 0, 3, 0]);
        let d = decode(&v, 7).unwrap();
        assert_eq!(d.bytes, b"AAAAAAA");
        assert_eq!(d.consumed, 21);
        assert_eq!(d.compressed_size, 22);
    }
    #[test]
    fn far_copy_across_flag_reload() {
        let mut body = vec![0, 0];
        body.extend(b"ABCDEFGH");
        body.push(0);
        body.extend(b"IJKLMNOP");
        body.extend([2, b'Q', 0, 0]);
        assert_eq!(
            decode(&stream(20, &body), 20).unwrap().bytes,
            b"ABCDEFGHIJKLMNOPQABC"
        );
    }
    #[test]
    fn rejects_malformed_streams() {
        assert!(decode(&stream(3, &[1, 1, 0, 0]), 3).is_err());
        assert!(decode(&stream(2, &[0, 0, b'A']), 2).is_err());
        assert!(decode(&stream(1, &[0, 0, b'A']), 0).is_err());
        assert!(decode(&stream(2, &[2, 1, b'A', 0, 0]), 2).is_err());
        let mut v = stream(1, &[0, 0, b'A']);
        v[4] = 1;
        assert!(decode(&v, 4).is_err());
    }
}
