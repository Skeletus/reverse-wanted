//! Plain PC TPK subset observed in GLOBAL/GLOBALB.BUN.
//! 124-byte descriptors and 32-byte format records reconstruct the metadata
//! present after compressed texture pixels. See huff-findings.md for evidence.
use crate::{
    chunk, dxt,
    texture::{DxtFormat, Limits},
    u32le, Error, Result,
};

#[derive(Debug)]
pub struct Texture {
    pub key: u32,
    pub name: String,
    pub width: u16,
    pub height: u16,
    pub rgba: Vec<u8>,
    pub format: u32,
    pub descriptor_offset: usize,
    pub pixel_offset: usize,
}
/// Decode the first pixel level of every plain TPK in a chunk container.
/// Compressed packs are rejected (use texture::parse for those). DXT1, DXT3,
/// P8+BGRA palette, and A8R8G8B8 are the observed formats. Mipmaps are retained
/// only as bounded source spans; this reader does not synthesize or upload them.
pub fn parse(bytes: &[u8], limits: Limits) -> Result<Vec<Texture>> {
    parse_at(bytes, 0, limits)
}
/// Decode a bounded region while preserving original file alignment and offsets.
pub fn parse_at(bytes: &[u8], absolute_base: usize, limits: Limits) -> Result<Vec<Texture>> {
    parse_selected_at(bytes, absolute_base, None, limits)
}
/// Optionally select keys before pixel decoding; table framing is still checked.
pub fn parse_selected_at(
    bytes: &[u8],
    absolute_base: usize,
    keys: Option<&[u32]>,
    limits: Limits,
) -> Result<Vec<Texture>> {
    if bytes.len() > limits.max_input {
        return Err(Error("plain TPK input cap exceeded"));
    }
    let mut packs = Vec::new();
    chunk::walk(bytes, 16, 100_000, |c, _| {
        if c.id == 0xb3300000 {
            packs.push((
                absolute_base
                    .checked_add(c.offset + 8)
                    .ok_or(Error("plain TPK offset overflow"))?,
                c.payload,
            ));
        }
        Ok(())
    })?;
    let mut out = Vec::new();
    let mut budget = limits.max_decoded_total;
    for (pack_start, pack) in packs {
        let (mut index, mut descriptors, mut formats, mut data) = (None, None, None, None);
        chunk::walk(pack, 8, 100_000, |c, _| {
            let target = match c.id {
                0x33310002 => &mut index,
                0x33310004 => &mut descriptors,
                0x33310005 => &mut formats,
                0x33320002 => &mut data,
                0x33310003 => return Err(Error("compressed directory in plain TPK")),
                _ => return Ok(()),
            };
            if target
                .replace((pack_start + c.offset + 8, c.payload))
                .is_some()
            {
                return Err(Error("duplicate plain TPK table"));
            }
            Ok(())
        })?;
        let (_, index) = index.ok_or(Error("missing plain TPK index"))?;
        let (descriptor_start, descriptors) =
            descriptors.ok_or(Error("missing plain TPK descriptors"))?;
        let (_, formats) = formats.ok_or(Error("missing plain TPK formats"))?;
        let (data_start, data) = data.ok_or(Error("missing plain TPK data"))?;
        if index.len() % 8 != 0
            || descriptors.len() % 124 != 0
            || formats.len() % 32 != 0
            || index.len() / 8 != descriptors.len() / 124
            || index.len() / 8 != formats.len() / 32
        {
            return Err(Error("plain TPK table count mismatch"));
        }
        if out.len() + index.len() / 8 > limits.max_entries {
            return Err(Error("plain TPK entry cap exceeded"));
        }
        let base = data_start
            .checked_add(127)
            .ok_or(Error("plain TPK base overflow"))?
            & !127;
        let padding = base - data_start;
        if data
            .get(..padding)
            .ok_or(Error("plain TPK alignment outside data"))?
            .iter()
            .any(|&b| b != 0x11)
        {
            return Err(Error("unexpected plain TPK alignment padding"));
        }
        let data = &data[padding..];
        for (i, (record, format_record)) in descriptors
            .chunks_exact(124)
            .zip(formats.chunks_exact(32))
            .enumerate()
        {
            let key = u32le(record, 36)?;
            if u32le(index, i * 8)? != key || u32le(index, i * 8 + 4)? != 0 {
                return Err(Error("plain TPK index mismatch"));
            }
            if keys.is_some_and(|selected| !selected.contains(&key)) {
                continue;
            }
            let name_bytes = &record[12..36];
            let end = name_bytes.iter().position(|&b| b == 0).unwrap_or(24);
            let name = std::str::from_utf8(&name_bytes[..end])
                .map_err(|_| Error("plain TPK name not UTF8"))?
                .to_owned();
            let width = u16::from_le_bytes([record[68], record[69]]);
            let height = u16::from_le_bytes([record[70], record[71]]);
            let count = usize::from(width) * usize::from(height);
            if count == 0
                || count
                    .checked_mul(4)
                    .ok_or(Error("plain TPK size overflow"))?
                    > budget
            {
                return Err(Error("plain TPK decoded cap exceeded"));
            }
            let pixel = u32le(record, 48)? as usize;
            let all_levels = u32le(record, 56)? as usize;
            let top = u32le(record, 64)? as usize;
            if top > all_levels {
                return Err(Error("plain TPK level exceeds allocation"));
            }
            let allocation_end = pixel
                .checked_add(all_levels)
                .ok_or(Error("plain TPK pixel overflow"))?;
            let allocation = data
                .get(pixel..allocation_end)
                .ok_or(Error("plain TPK pixels outside data"))?;
            let pixels = &allocation[..top];
            let format = u32le(format_record, 20)?;
            let rgba = match format {
                0x31545844 => dxt::decode(DxtFormat::Dxt1, width, height, pixels)?,
                0x33545844 => dxt::decode(DxtFormat::Dxt3, width, height, pixels)?,
                0x35545844 => dxt::decode(DxtFormat::Dxt5, width, height, pixels)?,
                41 => {
                    if top != count || u32le(record, 60)? != 1024 {
                        return Err(Error("plain P8 size mismatch"));
                    }
                    let pal = u32le(record, 52)? as usize;
                    let pal_end = pal
                        .checked_add(1024)
                        .ok_or(Error("plain TPK palette overflow"))?;
                    let palette = data
                        .get(pal..pal_end)
                        .ok_or(Error("plain TPK palette outside data"))?;
                    let mut rgba = Vec::with_capacity(count * 4);
                    for &p in pixels {
                        let s = &palette[usize::from(p) * 4..usize::from(p) * 4 + 4];
                        rgba.extend_from_slice(&[s[2], s[1], s[0], s[3]]);
                    }
                    rgba
                }
                21 => {
                    if top != count * 4 {
                        return Err(Error("plain BGRA size mismatch"));
                    }
                    let mut rgba = pixels.to_vec();
                    for p in rgba.chunks_exact_mut(4) {
                        p.swap(0, 2);
                    }
                    rgba
                }
                _ => return Err(Error("unsupported plain TPK pixel format")),
            };
            budget -= rgba.len();
            out.push(Texture {
                key,
                name,
                width,
                height,
                rgba,
                format,
                descriptor_offset: descriptor_start + i * 124,
                pixel_offset: base + pixel,
            });
        }
    }
    if out.is_empty() && keys.is_none() {
        return Err(Error("no plain TPK entries"));
    }
    Ok(out)
}

/// Decode selected compressed P8, A8R8G8B8 or DXT records. Native resource offsets in
/// their metadata refer to a shared allocation; subtracting pixel_offset gives
/// the palette position within this individually decompressed record. Validated
/// against BMWM3GTR VINYLS/PREVINYL; selection avoids decoding unrelated designs.
pub fn parse_compressed_selected(
    bytes: &[u8],
    keys: &[u32],
    limits: Limits,
) -> Result<Vec<Texture>> {
    if bytes.len() > limits.max_input || keys.len() > limits.max_entries {
        return Err(Error("selected TPK input cap exceeded"));
    }
    let (mut index, mut directory) = (None, None);
    let mut ranges = Vec::new();
    chunk::walk(bytes, 8, 100_000, |c, _| {
        match c.id {
            0x33310002 if index.replace(c.payload).is_some() => {
                return Err(Error("multiple selected TPK indexes"));
            }
            0x33310003 if directory.replace((c.offset + 8, c.payload)).is_some() => {
                return Err(Error("multiple selected TPK directories"));
            }
            0x33320002 => ranges.push((c.offset + 8, c.offset + 8 + c.payload.len())),
            _ => {}
        }
        Ok(())
    })?;
    let index = index.ok_or(Error("missing selected TPK index"))?;
    let (directory_start, directory) = directory.ok_or(Error("missing selected TPK directory"))?;
    if index.len() % 8 != 0 || directory.len() % 24 != 0 || index.len() / 8 != directory.len() / 24
    {
        return Err(Error("selected TPK count mismatch"));
    }
    if index.len() / 8 > limits.max_entries {
        return Err(Error("selected TPK entry cap exceeded"));
    }
    let mut out = Vec::new();
    let mut budget = limits.max_decoded_total;
    for (i, row) in directory.chunks_exact(24).enumerate() {
        let key = u32le(row, 0)?;
        if u32le(index, i * 8)? != key || u32le(index, i * 8 + 4)? != 0 {
            return Err(Error("selected TPK index mismatch"));
        }
        if !keys.contains(&key) {
            continue;
        }
        if out.iter().any(|t: &Texture| t.key == key) {
            return Err(Error("duplicate selected TPK key"));
        }
        let start = u32le(row, 4)? as usize;
        let packed = u32le(row, 8)? as usize;
        let size = u32le(row, 12)? as usize;
        let end = start
            .checked_add(packed)
            .ok_or(Error("selected TPK offset overflow"))?;
        if !ranges.iter().any(|&(a, b)| a <= start && end <= b) {
            return Err(Error("selected TPK stream outside data"));
        }
        let blob = bytes
            .get(start..end)
            .ok_or(Error("selected TPK stream outside file"))?;
        let decoded = match blob.get(..4) {
            Some(b"HUFF") => crate::huff::decode(blob, budget)?.bytes,
            Some(b"JDLZ") => crate::jdlz::decode(blob, budget)?.bytes,
            _ => return Err(Error("unsupported selected TPK compression")),
        };
        if decoded.len() != size || size < 156 {
            return Err(Error("selected TPK decoded size mismatch"));
        }
        let payload = &decoded[..size - 156];
        let record = &decoded[size - 156..];
        if u32le(record, 36)? != key {
            return Err(Error("selected TPK metadata key mismatch"));
        }
        let width = u16::from_le_bytes([record[68], record[69]]);
        let height = u16::from_le_bytes([record[70], record[71]]);
        let count = usize::from(width) * usize::from(height);
        if count == 0
            || count
                .checked_mul(4)
                .ok_or(Error("selected TPK size overflow"))?
                > budget
        {
            return Err(Error("selected TPK output cap exceeded"));
        }
        let format = u32le(record, 144)?;
        let rgba = if format == 21 {
            // WHEELS/TEXTURES.BIN uses D3DFMT_A8R8G8B8. One little-endian
            // BGRA pixel per texel in the top level, followed by mip levels.
            let top = u32le(record, 64)? as usize;
            let all = u32le(record, 56)? as usize;
            if top != count * 4 || top > all || all != payload.len() {
                return Err(Error("selected A8R8G8B8 allocation bounds mismatch"));
            }
            let mut pixels = payload[..top].to_vec();
            for texel in pixels.chunks_exact_mut(4) {
                texel.swap(0, 2);
            }
            pixels
        } else if format == 41 {
            if u32le(record, 64)? as usize != count || u32le(record, 60)? != 1024 {
                return Err(Error("selected TPK is not supported P8"));
            }
            let pixel_offset = u32le(record, 48)?;
            let palette = u32le(record, 52)?
                .checked_sub(pixel_offset)
                .ok_or(Error("selected TPK palette precedes pixels"))?
                as usize;
            let all_levels = u32le(record, 56)? as usize;
            if count > all_levels
                || all_levels > palette
                || palette.checked_add(1024) != Some(payload.len())
            {
                return Err(Error("selected TPK palette/level bounds mismatch"));
            }
            let palette = &payload[palette..];
            let pixels = &payload[..count];
            let mut rgba = Vec::with_capacity(count * 4);
            for &p in pixels {
                let s = &palette[usize::from(p) * 4..usize::from(p) * 4 + 4];
                rgba.extend_from_slice(&[s[2], s[1], s[0], s[3]]);
            }
            rgba
        } else {
            let top = u32le(record, 64)? as usize;
            let all = u32le(record, 56)? as usize;
            if top > all || all != payload.len() {
                return Err(Error("selected DXT allocation bounds mismatch"));
            }
            let dxt_format = match format {
                0x31545844 => DxtFormat::Dxt1,
                0x33545844 => DxtFormat::Dxt3,
                0x35545844 => DxtFormat::Dxt5,
                _ => return Err(Error("unsupported selected TPK pixel format")),
            };
            dxt::decode(dxt_format, width, height, &payload[..top])?
        };
        let name = &record[12..36];
        let n = name.iter().position(|&x| x == 0).unwrap_or(24);
        let name = std::str::from_utf8(&name[..n])
            .map_err(|_| Error("selected TPK name not UTF8"))?
            .to_owned();
        budget -= rgba.len();
        out.push(Texture {
            key,
            name,
            width,
            height,
            rgba,
            format,
            descriptor_offset: directory_start + i * 24,
            pixel_offset: start,
        });
    }
    if keys.iter().any(|key| !out.iter().any(|t| t.key == *key)) {
        return Err(Error("requested selected TPK key missing"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn chunk(id: u32, p: &[u8]) -> Vec<u8> {
        let mut b = id.to_le_bytes().to_vec();
        b.extend_from_slice(&(p.len() as u32).to_le_bytes());
        b.extend_from_slice(p);
        b
    }
    fn sample() -> Vec<u8> {
        let mut index = 7u32.to_le_bytes().to_vec();
        index.extend_from_slice(&0u32.to_le_bytes());
        let mut descriptor = [0u8; 124];
        descriptor[12] = b'X';
        for (at, v) in [
            (36, 7u32),
            (48, 1024),
            (56, 4),
            (60, 1024),
            (64, 4),
            (68, 0x20002),
        ] {
            descriptor[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        let mut format = [0u8; 32];
        format[20..24].copy_from_slice(&41u32.to_le_bytes());
        let mut payload = chunk(0x33310002, &index);
        payload.extend(chunk(0x33310004, &descriptor));
        payload.extend(chunk(0x33310005, &format));
        let data_start = 8 + payload.len() + 8;
        let padding = (128 - data_start % 128) % 128;
        let mut data = vec![0x11; padding];
        let mut palette = vec![0u8; 1024];
        palette[4..8].copy_from_slice(&[1, 2, 3, 255]);
        data.extend(palette);
        data.extend([1, 0, 1, 0]);
        payload.extend(chunk(0x33320002, &data));
        chunk(0xb3300000, &payload)
    }
    #[test]
    fn palette_offsets_and_bgra_conversion() {
        let ts = parse(&sample(), Limits::default()).unwrap();
        assert_eq!(ts.len(), 1);
        assert_eq!(&ts[0].rgba[..8], &[3, 2, 1, 255, 0, 0, 0, 0]);
    }
    #[test]
    fn plain_bounds_caps_and_missing_selected() {
        let b = sample();
        for n in [0, 7, b.len() - 1] {
            assert!(parse(&b[..n], Limits::default()).is_err());
        }
        let limits = Limits {
            max_decoded_total: 15,
            ..Limits::default()
        };
        assert!(parse(&b, limits).is_err());
        let mut bad = b.clone();
        bad[80..84].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(parse(&bad, Limits::default()).is_err());
        assert!(parse_compressed_selected(&b, &[7], Limits::default()).is_err());
    }
}
