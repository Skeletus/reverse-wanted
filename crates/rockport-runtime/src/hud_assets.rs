//! Original installed driving HUD artwork and authored FEng geometry adapter.
use nfsmw_formats::{chunk, feng, plain_tpk, texture::Limits};
use nfsmw_render::{
    hud::{HudAssets, HudBinding, HudElement},
    Texture,
};
use std::{collections::BTreeMap, fs, path::Path, sync::Arc};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn find_chunk<'a>(d: &'a [u8], id: u32, needle: &[u8]) -> Result<&'a [u8]> {
    let mut found = None;
    chunk::walk(d, 16, 100000, |c, _| {
        if c.id == id && c.payload.windows(needle.len()).any(|w| w == needle) {
            found = Some(c.payload);
        }
        Ok(())
    })?;
    found.ok_or_else(|| "original HUD resource missing".into())
}
fn source(root: &Path, path: &str, keys: &[u32]) -> Result<Vec<plain_tpk::Texture>> {
    let d = fs::read(root.join(path))?;
    Ok(
        plain_tpk::parse_selected_at(&d, 0, Some(keys), Limits::default())
            .or_else(|_| plain_tpk::parse_compressed_selected(&d, keys, Limits::default()))?,
    )
}
fn texture(t: plain_tpk::Texture) -> Texture {
    Texture {
        width: u32::from(t.width),
        height: u32::from(t.height),
        rgba: Arc::from(t.rgba),
    }
}
fn authored(package: &feng::Package, id: u32) -> Result<&feng::Object> {
    package
        .objects
        .iter()
        .find(|o| o.id == id)
        .ok_or_else(|| "original HUD object missing".into())
}
fn point(package: &feng::Package, object: &feng::Object, mut p: [f32; 2]) -> Result<[f32; 2]> {
    let mut current = Some(object);
    let mut count = 0;
    while let Some(o) = current {
        count += 1;
        if count > 32 {
            return Err("cyclic HUD object hierarchy".into());
        }
        p[0] *= o.scale[0];
        p[1] *= o.scale[1];
        let z = o.rotation[2];
        let w = o.rotation[3];
        let sin = 2. * z * w;
        let cos = 1. - 2. * z * z;
        p = [
            cos * p[0] - sin * p[1] + o.position[0],
            sin * p[0] + cos * p[1] + o.position[1],
        ];
        current = o.parent.map(|id| authored(package, id)).transpose()?;
    }
    Ok([p[0] + 320., p[1] + 240.])
}
fn quad(
    package: &feng::Package,
    id: u32,
    texture: usize,
    binding: HudBinding,
    size: Option<[f32; 2]>,
) -> Result<HudElement> {
    let o = authored(package, id)?;
    let [w, h] = size.or(o.image_size).ok_or("HUD image size missing")?;
    // Native 0x572300/0x572330 decode the authored Sj alignment bits.
    let (left, top) = if o.kind == 2 {
        let flags = o.text_alignment.ok_or("text alignment missing")?;
        (
            if flags & 1 != 0 {
                -w * 0.5
            } else if flags & 2 != 0 {
                -w
            } else {
                0.
            },
            if flags & 4 != 0 {
                -h * 0.5
            } else if flags & 8 != 0 {
                -h
            } else {
                0.
            },
        )
    } else {
        (-w * 0.5, -h * 0.5)
    };
    let p = [
        [left, top],
        [left + w, top],
        [left + w, top + h],
        [left, top + h],
    ];
    let mut positions = [[0.; 2]; 4];
    for (i, p) in p.into_iter().enumerate() {
        positions[i] = point(package, o, p)?;
    }
    Ok(HudElement {
        texture,
        positions,
        uv: [[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
        color: o.color.map(|x| f32::from(x) / 255.),
        binding,
    })
}
/// Load original Custom00 HUD artwork. Native profile/style selection is open. Unsupported radial masks/NOS reservoir and
/// script-driven overlays remain absent rather than fabricated.
pub fn load(root: &Path, engine_domain_upper_rpm: f32) -> Result<HudAssets> {
    let (dial_range, dial_key) = tachometer_range(engine_domain_upper_rpm)?;
    let ingame = fs::read(root.join("GLOBAL/InGameB.bun"))?;
    let package = feng::parse(find_chunk(&ingame, 0x30203, b"HUD_SingleRace.fng")?)?;
    let font = feng::parse_font(find_chunk(&ingame, 0x30201, b"tac_numbers")?)?;
    let mut textures = vec![];
    let mut indices = BTreeMap::new();
    for (path, keys) in [
        (
            "GLOBAL/HUDS_Custom_00.bin",
            vec![dial_key, 0xd7772384, 0x55dddb6a],
        ),
        ("GLOBAL/HUDTEXRACE.BIN", vec![0x20865c0a, 0x3151dd7c]),
        ("GLOBAL/InGameA.bun", vec![0x074a2e77]),
    ] {
        for t in source(root, path, &keys)? {
            indices.insert(t.key, textures.len());
            textures.push(texture(t));
        }
    }
    let atlas = source(root, "LANGUAGES/LanguageTextures.bin", &[0x01424892])?
        .pop()
        .ok_or("HUD font atlas missing")?;
    if [u32::from(atlas.width), u32::from(atlas.height)] != font.atlas_size {
        return Err("HUD font atlas dimensions differ".into());
    }
    let mut glyph_indices = BTreeMap::new();
    for glyph in &font.glyphs {
        let cell = [17usize, font.line_height as usize];
        let mut rgba = vec![0; cell[0] * cell[1] * 4];
        let [w, h] = glyph.size.map(usize::from);
        let [x, y] = glyph.atlas_position.map(usize::from);
        if x + w > usize::from(atlas.width)
            || y + h > usize::from(atlas.height)
            || w > cell[0]
            || h > cell[1]
        {
            return Err("HUD glyph outside original atlas/cell".into());
        }
        let left = (cell[0] as i32 - i32::from(glyph.advance)) + i32::from(glyph.bearing[0]);
        let top = i32::from(glyph.bearing[1]);
        if left < 0 || top < 0 || left as usize + w > cell[0] || top as usize + h > cell[1] {
            return Err("HUD glyph bearings outside cell".into());
        }
        let left = left as usize;
        let top = top as usize;
        for row in 0..h {
            let a = ((y + row) * usize::from(atlas.width) + x) * 4;
            let b = ((row + top) * cell[0] + left) * 4;
            rgba[b..b + w * 4].copy_from_slice(&atlas.rgba[a..a + w * 4]);
        }
        glyph_indices.insert(glyph.code, textures.len());
        textures.push(Texture {
            width: 17,
            height: font.line_height,
            rgba: Arc::from(rgba),
        });
    }
    let digits: [usize; 10] = std::array::from_fn(|i| glyph_indices[&(u16::from(b'0') + i as u16)]);
    let mut elements = vec![];
    //6f1584..159a /59eb40 supply layout54 DOMAIN, not layout58 limiter.
    //569730 maps the BMW9500 domain to the authored10000-line dial.
    elements.push(quad(
        &package,
        17774,
        indices[&0xd7772384],
        HudBinding::Static,
        None,
    )?);
    elements.push(quad(
        &package,
        903264,
        indices[&dial_key],
        HudBinding::Static,
        None,
    )?);
    // 0x514e20 replaces the authored rotation. Preserve the parent hierarchy
    // and rotate the original needle about its own package center.
    let mut needle = authored(&package, 7525)?.clone();
    needle.rotation = [0., 0., 0., 1.];
    let pivot = point(&package, &needle, [0., 0.])?;
    let mut positions = [[0.; 2]; 4];
    for (i, p) in [[-16., -64.], [16., -64.], [16., 64.], [-16., 64.]]
        .into_iter()
        .enumerate()
    {
        positions[i] = point(&package, &needle, p)?;
    }
    elements.push(HudElement {
        texture: indices[&0x55dddb6a],
        positions,
        uv: [[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
        color: needle.color.map(|x| f32::from(x) / 255.),
        binding: HudBinding::RpmRotation {
            pivot,
            minimum: 0.,
            maximum: dial_range,
            degrees: [66., 294.],
        },
    });
    for (id, place) in [(962851, 2), (962847, 1), (7646, 0)] {
        elements.push(quad(
            &package,
            id,
            digits[0],
            HudBinding::SpeedDigit {
                textures: digits,
                place,
                mph: false,
                hide_leading_zero: place > 0,
            },
            Some([17., font.line_height as f32]),
        )?);
    }
    elements.push(quad(
        &package,
        7642,
        digits[1],
        HudBinding::Gear {
            reverse: glyph_indices[&u16::from(b'R')],
            neutral: glyph_indices[&u16::from(b'N')],
            forward: digits[1..7].to_vec(),
        },
        Some([17., font.line_height as f32]),
    )?);
    // Units glyphs come from the original FONT_MW_BODY atlas and metrics.
    let global_a = fs::read(root.join("GLOBAL/GLOBALA.BUN"))?;
    let body_font = feng::parse_font(find_chunk(&global_a, 0x30201, b"font_mw_body")?)?;
    let body_atlas = source(root, "GLOBAL/GLOBALA.BUN", &[0x545570c6])?
        .pop()
        .ok_or("original body font atlas missing")?;
    if body_font.atlas_size != [u32::from(body_atlas.width), u32::from(body_atlas.height)] {
        return Err("body font atlas dimensions differ".into());
    }
    let unit_label = nfsmw_formats::language::ascii_label(
        &fs::read(root.join("LANGUAGES/English.bin"))?,
        0x8569a25f,
    )?;
    let glyphs: Vec<_> = unit_label
        .chars()
        .map(|c| {
            body_font
                .glyphs
                .iter()
                .find(|g| g.code == c as u16)
                .ok_or("units glyph missing")
        })
        .collect::<std::result::Result<_, _>>()?;
    let width: usize = glyphs.iter().map(|g| usize::from(g.advance)).sum();
    let height = body_font.line_height as usize;
    let mut rgba = vec![0; width * height * 4];
    let mut pen = 0;
    for g in glyphs {
        let [x, y] = g.atlas_position.map(usize::from);
        let [w, h] = g.size.map(usize::from);
        if x + w > usize::from(body_atlas.width)
            || y + h > usize::from(body_atlas.height)
            || g.bearing[0] < 0
            || g.bearing[1] < 0
            || pen + g.bearing[0] as usize + w > width
            || g.bearing[1] as usize + h > height
        {
            return Err("units glyph outside atlas".into());
        }
        for row in 0..h {
            let a = ((y + row) * usize::from(body_atlas.width) + x) * 4;
            let b = ((row + g.bearing[1] as usize) * width + pen + g.bearing[0] as usize) * 4;
            rgba[b..b + w * 4].copy_from_slice(&body_atlas.rgba[a..a + w * 4]);
        }
        pen += usize::from(g.advance);
    }
    let unit_texture = textures.len();
    textures.push(Texture {
        width: width as u32,
        height: height as u32,
        rgba: Arc::from(rgba),
    });
    elements.push(quad(
        &package,
        19817,
        unit_texture,
        HudBinding::Static,
        Some([width as f32, height as f32]),
    )?);
    Ok(HudAssets {
        textures,
        viewport: [640., 480.],
        elements,
    })
}
///569730 strict range thresholds, paired with the original Custom00 keys.
fn tachometer_range(input: f32) -> Result<(f32, u32)> {
    if !input.is_finite() || input <= 0. {
        return Err("invalid original HUD engine range".into());
    }
    Ok(if input < 7000. {
        (7000., 0xcf40149f)
    } else if input < 8000. {
        (8000., 0x1e9f1e20)
    } else if input < 9000. {
        (9000., 0x6dfe27a1)
    } else {
        (10000., 0x92eaa5c9)
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_range_uses_domain_and_strict_thresholds() {
        assert_eq!(tachometer_range(6999.).unwrap().0, 7000.);
        assert_eq!(tachometer_range(7000.).unwrap().0, 8000.);
        assert_eq!(tachometer_range(8000.).unwrap().0, 9000.);
        assert_eq!(tachometer_range(9000.).unwrap().0, 10000.);
        assert_eq!(tachometer_range(9500.).unwrap(), (10000., 0x92eaa5c9));
        assert!(tachometer_range(f32::NAN).is_err());
    }
    #[test]
    #[ignore = "requires installed original assets via NFS_MW_ROOT"]
    fn original_hud_resources() {
        let root = std::env::var("NFS_MW_ROOT").unwrap();
        let data = fs::read(Path::new(&root).join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let range = crate::powertrain::read_dynamics(&data)
            .unwrap()
            .domain_upper_rpm;
        let assets = load(Path::new(&root), range).unwrap();
        assert!(assets.elements.iter().any(|e| matches!(
            e.binding,
            HudBinding::RpmRotation {
                maximum: 10000.,
                ..
            }
        )));
        assert_eq!(assets.viewport, [640., 480.]);
        assert_eq!(assets.elements.len(), 8);
        assert!(assets.textures.len() >= 20);
        assert!(assets
            .elements
            .iter()
            .flat_map(|e| e.positions)
            .all(|p| p[0].is_finite() && p[1].is_finite()));
    }
}
