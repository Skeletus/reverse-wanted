//! Bounded PC FEng resource and object metadata used by HUD_SingleRace.fng.
//! Object transforms are the authored defaults. Call `scripts` to load optional animation data.
use crate::{u32le, Error, Result};
mod script;
pub use script::{scripts, Script};

#[derive(Debug, Clone)]
pub struct Object {
    pub offset: usize,
    pub kind: u32,
    pub hash: u32,
    pub id: u32,
    pub parent: Option<u32>,
    pub resource: usize,
    pub text_alignment: Option<u32>,
    /// Language table key from the SH property of a text object.
    pub string_key: Option<u32>,
    /// PC FEng stores blue, green, red, alpha in this order.
    pub color: [u8; 4],
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: [f32; 3],
    pub image_size: Option<[f32; 2]>,
    pub image_extra: Option<[f32; 3]>,
}
#[derive(Debug)]
pub struct Package {
    pub resources: Vec<String>,
    pub objects: Vec<Object>,
}
fn f32le(d: &[u8], p: usize) -> Result<f32> {
    let v = f32::from_bits(u32le(d, p)?);
    if !v.is_finite() {
        return Err(Error("nonfinite FEng transform"));
    }
    Ok(v)
}
fn tagged<'a>(d: &'a [u8], tag: &[u8; 4]) -> Result<Option<&'a [u8]>> {
    let mut p = 0;
    while p + 4 <= d.len() {
        let header = &d[p..p + 4];
        let size = u16::from_le_bytes([header[2], header[3]]) as usize;
        if header == tag {
            return Ok(Some(
                d.get(p + 4..p + 4 + size)
                    .ok_or(Error("FEng property outside object"))?,
            ));
        }
        p = p
            .checked_add(4 + size)
            .ok_or(Error("FEng property overflow"))?;
    }
    Ok(None)
}
fn object(d: &[u8], offset: usize) -> Result<Object> {
    let kind = u32le(
        tagged(d, b"Ot\x04\0")?.ok_or(Error("FEng object type missing"))?,
        0,
    )?;
    let hash = u32le(
        tagged(d, b"Oh\x04\0")?.ok_or(Error("FEng object hash missing"))?,
        0,
    )?;
    let op = tagged(d, b"OP\x10\0")?.ok_or(Error("FEng object properties missing"))?;
    let parent = tagged(d, b"PA\x04\0")?.map(|b| u32le(b, 0)).transpose()?;
    let sa = tagged(
        d,
        if kind == 1 {
            b"SAT\0"
        } else if kind == 12 {
            b"SA\x90\0"
        } else {
            b"SAD\0"
        },
    )?
    .ok_or(Error("unsupported FEng object attributes"))?;
    let mut position = [0.; 3];
    let mut rotation = [0.; 4];
    for (i, x) in position.iter_mut().enumerate() {
        *x = f32le(sa, 28 + i * 4)?;
    }
    for (i, x) in rotation.iter_mut().enumerate() {
        *x = f32le(sa, 40 + i * 4)?;
    }
    let mut scale = [0.; 3];
    let scale_offset = if kind == 1 || kind == 12 { 76 } else { 56 };
    for (i, x) in scale.iter_mut().enumerate() {
        *x = if (kind == 1 || kind == 12) && i == 2 {
            1.
        } else {
            f32le(sa, scale_offset + i * 4)?
        };
    }
    Ok(Object {
        offset,
        kind,
        hash,
        id: u32le(op, 0)?,
        parent,
        resource: u32le(op, 12)? as usize,
        text_alignment: tagged(d, b"Sj\x04\0")?.map(|v| u32le(v, 0)).transpose()?,
        string_key: tagged(d, b"SH\x04\0")?.map(|v| u32le(v, 0)).transpose()?,
        color: [
            u32le(sa, 0)? as u8,
            u32le(sa, 4)? as u8,
            u32le(sa, 8)? as u8,
            u32le(sa, 12)? as u8,
        ],
        position,
        rotation,
        scale,
        image_size: if kind == 1 || kind == 12 {
            Some([f32le(sa, 56)?, f32le(sa, 60)?])
        } else {
            None
        },
        image_extra: if kind == 1 || kind == 12 {
            Some([f32le(sa, 64)?, f32le(sa, 68)?, f32le(sa, 72)?])
        } else {
            None
        },
    })
}
pub fn parse(d: &[u8]) -> Result<Package> {
    if d.len() > 4 * 1024 * 1024 || d.get(..4) != Some(b"FEn\xe7") {
        return Err(Error("unsupported FEng package"));
    }
    let mut names = None;
    let mut requests = None;
    let mut objects = vec![];
    let mut stack = vec![(8, d.len(), 0)];
    let mut count = 0;
    while let Some((mut p, end, depth)) = stack.pop() {
        while p + 8 <= end {
            count += 1;
            if count > 20000 || depth > 16 {
                return Err(Error("FEng traversal cap"));
            }
            let n = u32le(d, p + 4)? as usize;
            let e = p.checked_add(8 + n).ok_or(Error("FEng section overflow"))?;
            if e > end {
                return Err(Error("FEng section outside parent"));
            }
            let tag = &d[p..p + 4];
            let payload = &d[p + 8..e];
            match tag {
                b"RsNm" => names = Some(payload),
                b"RsRq" => requests = Some(payload),
                b"ObjD" => objects.push(object(payload, p + 8)?),
                _ => {}
            }
            if tag[3] >= 128 {
                stack.push((p + 8, e, depth + 1));
            }
            p = e;
        }
        if p != end {
            return Err(Error("FEng trailing bytes"));
        }
    }
    let names = names.ok_or(Error("FEng resource names missing"))?;
    let requests = requests.ok_or(Error("FEng resource requests missing"))?;
    let n = u32le(requests, 0)? as usize;
    if n > 512 || requests.len() != 4 + n * 24 {
        return Err(Error("FEng resource count mismatch"));
    }
    let mut resources = vec![];
    for r in requests[4..].chunks_exact(24) {
        let p = u32le(r, 4)? as usize;
        let b = names.get(p..).ok_or(Error("FEng name outside table"))?;
        let end = b
            .iter()
            .position(|&x| x == 0)
            .ok_or(Error("unterminated FEng resource"))?;
        resources.push(
            std::str::from_utf8(&b[..end])
                .map_err(|_| Error("FEng resource not UTF8"))?
                .to_owned(),
        );
    }
    objects.sort_by_key(|o| o.offset);
    Ok(Package { resources, objects })
}
#[derive(Debug, Clone)]
pub struct Glyph {
    pub code: u16,
    pub size: [u8; 2],
    pub atlas_position: [u16; 2],
    pub advance: u16,
    pub bearing: [i16; 2],
}
#[derive(Debug)]
pub struct Font {
    pub name: String,
    pub glyphs: Vec<Glyph>,
    pub atlas_size: [u32; 2],
    pub line_height: u32,
}
pub fn parse_font(d: &[u8]) -> Result<Font> {
    if d.len() < 0x280 || d.get(0x200..0x204) != Some(b"FNTF") {
        return Err(Error("unsupported FEng font"));
    }
    let n = u16::from_le_bytes([d[0x20a], d[0x20b]]) as usize;
    let end = 0x280 + n * 16;
    if n > 4096 || end + 32 > d.len() {
        return Err(Error("FEng glyph table outside font"));
    }
    let z = d[..256]
        .iter()
        .position(|&b| b == 0)
        .ok_or(Error("unterminated FEng font name"))?;
    let name = std::str::from_utf8(&d[..z])
        .map_err(|_| Error("invalid FEng font name"))?
        .to_owned();
    let mut glyphs = vec![];
    for r in d[0x280..end].chunks_exact(16) {
        let u = |i| u16::from_le_bytes([r[i], r[i + 1]]);
        glyphs.push(Glyph {
            code: u(0),
            size: [r[2], r[3]],
            atlas_position: [u(4), u(6)],
            advance: u(14),
            // X and Y are signed bytes. Byte 11 starts additional spacing
            // data on glyphs such as A and T, not the high byte of Y.
            bearing: [i16::from(r[9] as i8), i16::from(r[10] as i8)],
        });
    }
    Ok(Font {
        name,
        glyphs,
        line_height: u32le(d, 0x224)?,
        atlas_size: [
            u32le(d, 0x200 + u32le(d, 0x230)? as usize + 24)?,
            u32le(d, 0x200 + u32le(d, 0x230)? as usize + 28)?,
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn glyph_bearings_are_independent_signed_bytes() {
        let mut data = vec![0u8; 0x290 + 32];
        data[0x200..0x204].copy_from_slice(b"FNTF");
        data[0x20a] = 1;
        data[0x289..0x28c].copy_from_slice(&[0xff, 4, 2]);
        assert_eq!(parse_font(&data).unwrap().glyphs[0].bearing, [-1, 4]);
        data[0x28a] = 0xfe;
        assert_eq!(parse_font(&data).unwrap().glyphs[0].bearing, [-1, -2]);
    }
    #[test]
    fn rejects_unbounded_and_truncated_packages() {
        assert!(parse(b"FEn\xe7").is_err());
        let mut bytes = b"FEn\xe7\0\0\0\0ObjD".to_vec();
        bytes.extend_from_slice(&u32::MAX.to_le_bytes());
        assert!(parse(&bytes).is_err());
        assert!(parse_font(&[0; 512]).is_err());
        assert!(tagged(b"Ot\x04\0\x01", b"Ot\x04\0").is_err());
        assert_eq!(
            tagged(b"Ot\x04\0\x01\0\0\0Oh\x04\0", b"Ot\x04\0")
                .unwrap()
                .unwrap()
                .len(),
            4
        );
    }
    #[test]
    #[ignore = "requires installed original assets via NFS_MW_ROOT"]
    fn original_hud_package_and_font() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let d = std::fs::read(root.join("GLOBAL/InGameB.bun")).unwrap();
        let mut package = None;
        let mut font = None;
        crate::chunk::walk(&d, 16, 100000, |c, _| {
            if c.id == 0x30203 && c.payload.windows(19).any(|x| x == b"HUD_SingleRace.fng\0") {
                package = Some(parse(c.payload)?);
            }
            if c.id == 0x30201 {
                font = Some(parse_font(c.payload)?);
            }
            Ok(())
        })
        .unwrap();
        let p = package.unwrap();
        assert_eq!(p.objects.len(), 372);
        assert_eq!(p.resources.len(), 69);
        let needle = p.objects.iter().find(|o| o.id == 7525).unwrap();
        assert_eq!(needle.image_size, Some([32., 128.]));
        assert_eq!(needle.resource, 39);
        assert_eq!(
            p.objects
                .iter()
                .find(|o| o.id == 7646)
                .unwrap()
                .text_alignment,
            Some(2)
        );
        assert_eq!(
            p.objects
                .iter()
                .find(|o| o.id == 19817)
                .unwrap()
                .text_alignment,
            Some(1)
        );
        let f = font.unwrap();
        assert_eq!(f.name, "tac_numbers");
        assert_eq!(f.atlas_size, [128, 64]);
        assert_eq!(f.glyphs.len(), 13);
        assert_eq!(f.line_height, 31);
        assert_eq!(
            f.glyphs.iter().find(|g| g.code == 48).unwrap().bearing,
            [1, 6]
        );
        assert_eq!(
            f.glyphs
                .iter()
                .find(|g| g.code == 48)
                .unwrap()
                .atlas_position,
            [3, 1]
        );
        let custom = std::fs::read(root.join("GLOBAL/HUDS_Custom_00.bin")).unwrap();
        let textures = crate::plain_tpk::parse_compressed_selected(
            &custom,
            &[0x1e9f1e20, 0x55dddb6a],
            crate::texture::Limits::default(),
        )
        .unwrap();
        assert_eq!(textures.len(), 2);
        assert_eq!(textures[0].name, "8000_LINES_00");
        assert_eq!(textures[1].name, "TACH_NEEDLE_00");
    }
}
