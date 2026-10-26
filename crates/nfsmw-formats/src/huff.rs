//! HUFF v1 decoder reconstructed from speed.exe 0x6500f0 / 0x64dca0.
//! See analysis/m1-viewer/huff-findings.md for evidence and validation limits.
use crate::{u32le, Error, Result};

#[derive(Debug)]
pub struct Decoded {
    pub bytes: Vec<u8>,
    /// Bytes touched through the end marker, including the 16-byte HUFF wrapper.
    pub consumed: usize,
}
struct Bits<'a> {
    data: &'a [u8],
    pos: usize,
}
impl Bits<'_> {
    fn get(&mut self, n: usize) -> Result<u32> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or(Error("HUFF bit offset overflow"))?;
        if end
            > self
                .data
                .len()
                .checked_mul(8)
                .ok_or(Error("HUFF input too large"))?
        {
            return Err(Error("truncated HUFF bits"));
        }
        let mut value = 0;
        for _ in 0..n {
            value = (value << 1) | u32::from((self.data[self.pos / 8] >> (7 - self.pos % 8)) & 1);
            self.pos += 1;
        }
        Ok(value)
    }
    fn integer(&mut self) -> Result<u32> {
        if self.get(1)? != 0 {
            return self.get(2);
        }
        let mut n = 3;
        while self.get(1)? == 0 {
            n += 1;
            if n > 30 {
                return Err(Error("HUFF integer overflow"));
            }
        }
        Ok(self.get(n)? + (1 << n) - 4)
    }
}

/// Decode a HUFF wrapper. Its packed-size field excludes the 16-byte wrapper,
/// unlike the observed JDLZ wrapper. All allocations are capped by max_output.
/// Types 30fb/32fb/34fb and their 32-bit size variants follow native code;
/// BMW samples exercise only 30fb. Unknown flags are rejected.
pub fn decode(input: &[u8], max_output: usize) -> Result<Decoded> {
    if input.get(..4) != Some(b"HUFF") || u32le(input, 4)? != 0x1001 {
        return Err(Error("unsupported HUFF wrapper"));
    }
    let size = u32le(input, 8)? as usize;
    if size > max_output {
        return Err(Error("HUFF output cap exceeded"));
    }
    let packed = u32le(input, 12)? as usize;
    let end = 16usize
        .checked_add(packed)
        .ok_or(Error("HUFF size overflow"))?;
    let mut bits = Bits {
        data: input.get(16..end).ok_or(Error("truncated HUFF payload"))?,
        pos: 0,
    };
    let kind = bits.get(16)?;
    let mode = kind & !0x8100;
    if !matches!(mode, 0x30fb | 0x32fb | 0x34fb) {
        return Err(Error("unsupported HUFF core type"));
    }
    let size_bits = if kind & 0x8000 != 0 { 32 } else { 24 };
    if kind & 0x100 != 0 {
        bits.get(size_bits)?;
    }
    if bits.get(size_bits)? as usize != size {
        return Err(Error("HUFF inner/outer size mismatch"));
    }
    let escape = bits.get(8)? as u8;
    let mut counts = [0u32; 17];
    let mut first_code = [0u32; 17];
    let mut first_symbol = [0usize; 17];
    let (mut code, mut total, mut max_length) = (0u32, 0usize, 0usize);
    for length in 1..=16 {
        code *= 2;
        first_code[length] = code;
        first_symbol[length] = total;
        let count = bits.integer()?;
        if count > 256 || total + count as usize > 256 || code + count > 1 << length {
            return Err(Error("oversubscribed HUFF tree"));
        }
        counts[length] = count;
        total += count as usize;
        code += count;
        if code == 1 << length {
            max_length = length;
            break;
        }
    }
    if max_length == 0 {
        return Err(Error("incomplete HUFF tree"));
    }
    let mut symbols = [0u8; 256];
    let mut used = [false; 256];
    let mut last = 255u8;
    for (at, symbol) in symbols.iter_mut().take(total).enumerate() {
        let mut skip = bits.integer()? as usize + 1;
        if skip > 256 - at {
            return Err(Error("invalid HUFF symbol skip"));
        }
        while skip != 0 {
            last = last.wrapping_add(1);
            if !used[last as usize] {
                skip -= 1;
            }
        }
        used[last as usize] = true;
        *symbol = last;
    }
    if !used[escape as usize] {
        return Err(Error("HUFF escape absent from tree"));
    }
    let mut out = Vec::new();
    out.try_reserve_exact(size)
        .map_err(|_| Error("HUFF allocation failed"))?;
    loop {
        let mut value = 0;
        let mut symbol = None;
        for length in 1..=max_length {
            value = (value << 1) | bits.get(1)?;
            if value >= first_code[length] && value - first_code[length] < counts[length] {
                symbol =
                    Some(symbols[first_symbol[length] + (value - first_code[length]) as usize]);
                break;
            }
        }
        let symbol = symbol.ok_or(Error("invalid HUFF code"))?;
        if symbol == escape {
            let run = bits.integer()? as usize;
            if run != 0 {
                let value = *out.last().ok_or(Error("HUFF repeat before first byte"))?;
                if run > size - out.len() {
                    return Err(Error("HUFF repeat exceeds output"));
                }
                out.resize(out.len() + run, value);
                continue;
            }
            if bits.get(1)? != 0 {
                break;
            }
            if out.len() == size {
                return Err(Error("HUFF literal exceeds output"));
            }
            out.push(bits.get(8)? as u8);
        } else {
            if out.len() == size {
                return Err(Error("HUFF symbol exceeds output"));
            }
            out.push(symbol);
        }
    }
    if out.len() != size {
        return Err(Error("HUFF decoded size mismatch"));
    }
    for _ in 0..match mode {
        0x32fb => 1,
        0x34fb => 2,
        _ => 0,
    } {
        let mut value = 0u8;
        for byte in &mut out {
            value = value.wrapping_add(*byte);
            *byte = value;
        }
    }
    Ok(Decoded {
        bytes: out,
        consumed: 16 + bits.pos.div_ceil(8),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    // Independent encoder for a two-symbol tree (0 literal, 1 escape).
    fn stream(kind: u16, size: usize, body: &str) -> Vec<u8> {
        let mut s = format!("{kind:016b}{size:024b}00000001");
        s.push_str("110"); // two codes at length1
        s.push_str("100100"); // first unused symbol0, then1
        s.push_str(body);
        while s.len() % 8 != 0 {
            s.push('0');
        }
        let payload: Vec<_> = s
            .as_bytes()
            .chunks(8)
            .map(|x| x.iter().fold(0, |a, b| (a << 1) | (b - b'0')))
            .collect();
        let mut b = b"HUFF\x01\x10\0\0".to_vec();
        b.extend_from_slice(&(size as u32).to_le_bytes());
        b.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        b.extend_from_slice(&payload);
        b
    }
    #[test]
    fn literal_repeat_and_terminator() {
        // escape, integer0, literal flag0, byte0x5a, escape, integer3; terminate
        let b = stream(0x30fb, 4, "1100001011010111111001");
        assert_eq!(decode(&b, 4).unwrap().bytes, b"ZZZZ");
    }
    #[test]
    fn zero_literal() {
        assert_eq!(decode(&stream(0x30fb, 1, "011001"), 1).unwrap().bytes, [0]);
    }
    #[test]
    fn differential_modes() {
        let body = "1100000000010011001"; // literal2, literal0, end
        assert_eq!(decode(&stream(0x32fb, 2, body), 2).unwrap().bytes, [2, 2]);
        assert_eq!(decode(&stream(0x34fb, 2, body), 2).unwrap().bytes, [2, 4]);
    }
    #[test]
    fn variable_integer_boundaries() {
        for expected in [0u32, 1, 2, 3, 4, 11, 12, 27, 28, 251, 252, 65531, 65532] {
            let mut code = if expected < 4 {
                format!("1{expected:02b}")
            } else {
                let value = expected + 4;
                let n = 31 - value.leading_zeros();
                format!(
                    "{}1{:0width$b}",
                    "0".repeat((n - 2) as usize),
                    value - (1 << n),
                    width = n as usize
                )
            };
            while code.len() % 8 != 0 {
                code.push('0');
            }
            let data: Vec<_> = code
                .as_bytes()
                .chunks(8)
                .map(|x| x.iter().fold(0, |a, b| (a << 1) | (b - b'0')))
                .collect();
            assert_eq!(
                Bits {
                    data: &data,
                    pos: 0
                }
                .integer()
                .unwrap(),
                expected
            );
        }
    }
    #[test]
    fn malformed_and_caps() {
        assert!(decode(&stream(0x30fb, 1, "011001"), 0).is_err());
        assert!(decode(&stream(0x30fb, 1, "1101"), 1).is_err()); // repeat first
        assert!(decode(&stream(0x30fb, 1, "0011001"), 1).is_err()); // excess symbol
        assert!(decode(&stream(0x30fb, 2, "011001"), 2).is_err()); // early end
        assert!(decode(&stream(0x36fb, 1, "011001"), 1).is_err());
        let b = stream(0x30fb, 1, "011001");
        for n in 0..b.len() {
            assert!(decode(&b[..n], 1).is_err());
        }
    }
}
