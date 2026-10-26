//! Portable DXT1/BC1 and DXT3/BC2 and DXT5/BC3 to RGBA8 decoding for the observed PC textures.
//! Layout: https://learn.microsoft.com/en-us/windows/win32/direct3d9/compressed-texture-formats
//! RGB565 uses bit replication; interpolated components round down.
use crate::{texture::DxtFormat, Error, Result};

/// Decode one level, preserving stored row order. Reject malformed sizes and cap
/// output at 256 MiB. No gamma conversion, premultiplication or invented mipmaps.
pub fn decode(format: DxtFormat, width: u16, height: u16, data: &[u8]) -> Result<Vec<u8>> {
    if width == 0 || height == 0 {
        return Err(Error("zero DXT dimensions"));
    }
    let (w, h) = (usize::from(width), usize::from(height));
    let size = w
        .checked_mul(h)
        .and_then(|n| n.checked_mul(4))
        .ok_or(Error("DXT size overflow"))?;
    if size > 256 * 1024 * 1024 {
        return Err(Error("DXT output cap exceeded"));
    }
    let block_size = match format {
        DxtFormat::Dxt1 => 8,
        DxtFormat::Dxt3 | DxtFormat::Dxt5 => 16,
    };
    let (bw, bh) = (w.div_ceil(4), h.div_ceil(4));
    if data.len() != bw * bh * block_size {
        return Err(Error("DXT block size mismatch"));
    }
    let mut out = Vec::new();
    out.try_reserve_exact(size)
        .map_err(|_| Error("DXT allocation failed"))?;
    out.resize(size, 0);
    for (block_index, block) in data.chunks_exact(block_size).enumerate() {
        let colors = &block[block_size - 8..];
        let a = u16::from_le_bytes([colors[0], colors[1]]);
        let b = u16::from_le_bytes([colors[2], colors[3]]);
        let mut palette = [rgb565(a), rgb565(b), [0; 4], [0; 4]];
        if a > b || format != DxtFormat::Dxt1 {
            for (ch, _) in [0u8; 3].iter().enumerate() {
                palette[2][ch] =
                    ((2 * u16::from(palette[0][ch]) + u16::from(palette[1][ch])) / 3) as u8;
                palette[3][ch] =
                    ((u16::from(palette[0][ch]) + 2 * u16::from(palette[1][ch])) / 3) as u8;
            }
            palette[2][3] = 255;
            palette[3][3] = 255;
        } else {
            for (ch, _) in [0u8; 3].iter().enumerate() {
                palette[2][ch] =
                    ((u16::from(palette[0][ch]) + u16::from(palette[1][ch])) / 2) as u8;
            }
            palette[2][3] = 255;
        }
        let mut alpha_palette = [0u8; 8];
        let mut alpha_indices = 0u64;
        if format == DxtFormat::Dxt5 {
            alpha_palette[0] = block[0];
            alpha_palette[1] = block[1];
            let (steps, divisor) = if block[0] > block[1] { (6, 7) } else { (4, 5) };
            for i in 1..=steps {
                alpha_palette[i + 1] = (((divisor - i) * usize::from(block[0])
                    + i * usize::from(block[1])
                    + divisor / 2)
                    / divisor) as u8;
            }
            if block[0] <= block[1] {
                alpha_palette[6] = 0;
                alpha_palette[7] = 255;
            }
            for (i, &byte) in block[2..8].iter().enumerate() {
                alpha_indices |= u64::from(byte) << (8 * i);
            }
        }
        let indices = u32::from_le_bytes(
            colors[4..8]
                .try_into()
                .map_err(|_| Error("DXT index size"))?,
        );
        for py in 0..4 {
            for px in 0..4 {
                let x = (block_index % bw) * 4 + px;
                let y = (block_index / bw) * 4 + py;
                if x >= w || y >= h {
                    continue;
                }
                let pixel = py * 4 + px;
                let mut rgba = palette[((indices >> (2 * pixel)) & 3) as usize];
                if format == DxtFormat::Dxt3 {
                    rgba[3] = ((block[pixel / 2] >> (4 * (pixel % 2))) & 15) * 17;
                }
                if format == DxtFormat::Dxt5 {
                    rgba[3] = alpha_palette[((alpha_indices >> (3 * pixel)) & 7) as usize];
                }
                let offset = (y * w + x) * 4;
                out[offset..offset + 4].copy_from_slice(&rgba);
            }
        }
    }
    Ok(out)
}
fn rgb565(v: u16) -> [u8; 4] {
    let (r, g, b) = (
        ((v >> 11) & 31) as u8,
        ((v >> 5) & 63) as u8,
        (v & 31) as u8,
    );
    [
        (r << 3) | (r >> 2),
        (g << 2) | (g >> 4),
        (b << 3) | (b >> 2),
        255,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bc1_endpoint_interpolation_and_transparency() {
        let b = [0x00, 0xf8, 0x1f, 0x00, 0xe4, 0, 0, 0];
        assert_eq!(
            &decode(DxtFormat::Dxt1, 4, 4, &b).unwrap()[..16],
            &[255, 0, 0, 255, 0, 0, 255, 255, 170, 0, 85, 255, 85, 0, 170, 255]
        );
        let b = [0, 0, 0xff, 0xff, 0xe4, 0, 0, 0];
        assert_eq!(
            &decode(DxtFormat::Dxt1, 4, 4, &b).unwrap()[..16],
            &[0, 0, 0, 255, 255, 255, 255, 255, 127, 127, 127, 255, 0, 0, 0, 0]
        );
    }
    #[test]
    fn bc2_explicit_alpha_always_four_colors() {
        let b = [
            0x10, 0xf8, 0, 0, 0, 0, 0, 0, 0, 0, 0xff, 0xff, 0xe4, 0, 0, 0,
        ];
        assert_eq!(
            &decode(DxtFormat::Dxt3, 4, 4, &b).unwrap()[..16],
            &[0, 0, 0, 0, 255, 255, 255, 17, 85, 85, 85, 136, 170, 170, 170, 255]
        );
    }
    #[test]
    fn bc3_interpolated_alpha_and_endpoint_modes() {
        for (ends, expected) in [
            ([255, 0], [255, 0, 219, 182, 146, 109, 73, 36]),
            ([0, 255], [0, 255, 51, 102, 153, 204, 0, 255]),
        ] {
            let mut block = [0u8; 16];
            block[..2].copy_from_slice(&ends);
            let packed = (0..16).fold(0u64, |bits, i| bits | ((i % 8) as u64) << (3 * i));
            block[2..8].copy_from_slice(&packed.to_le_bytes()[..6]);
            block[10..12].copy_from_slice(&0xffffu16.to_le_bytes());
            block[12..16].fill(0xff); // color index3 remains opaque RGB even endpoints ascending.
            let rgba = decode(DxtFormat::Dxt5, 4, 4, &block).unwrap();
            for (i, pixel) in rgba.chunks_exact(4).enumerate() {
                assert_eq!(pixel, &[170, 170, 170, expected[i % 8]]);
            }
        }
    }
    #[test]
    fn clipped_dimensions_and_bounds() {
        assert_eq!(
            decode(DxtFormat::Dxt1, 1, 1, &[0; 8]).unwrap(),
            [0, 0, 0, 255]
        );
        assert!(decode(DxtFormat::Dxt1, 0, 1, &[]).is_err());
        assert!(decode(DxtFormat::Dxt3, 4, 4, &[0; 8]).is_err());
        assert!(decode(DxtFormat::Dxt1, u16::MAX, u16::MAX, &[]).is_err());
    }
}
