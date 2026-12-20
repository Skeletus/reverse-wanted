//! Original installed driving HUD artwork and authored FEng geometry adapter.
use nfsmw_formats::{chunk, feng, plain_tpk, texture::Limits};
use nfsmw_render::{
    hud::{HeatAssets, HudAssets, HudBinding, HudElement, MapAssets},
    Texture,
};
use std::{collections::BTreeMap, fs, path::Path, sync::Arc};
mod arrest;
mod outcome;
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

// Each compressed screen has a request key before its JDLZ stream.
// Check the internal FEng name too, before reading build-specific object IDs.
fn compressed_screen(ingame: &[u8], key: u32, name: &str) -> Result<Vec<u8>> {
    let mut stream = None;
    chunk::walk(ingame, 16, 100_000, |c, _| {
        if c.id == 0x30210 {
            if let Some(data) = c.payload.strip_prefix(&key.to_le_bytes()) {
                if stream.replace(data).is_some() {
                    return Err(nfsmw_formats::Error("duplicate HUD screen"));
                }
            }
        }
        Ok(())
    })?;
    let data = stream.ok_or_else(|| format!("missing HUD screen {name}"))?;
    let bytes = nfsmw_formats::jdlz::decode(data, 4 * 1024 * 1024)?.bytes;
    if bytes
        .get(40..)
        .and_then(|s| s.strip_prefix(name.as_bytes()))
        .and_then(|s| s.first())
        != Some(&0)
    {
        return Err(format!("expected HUD screen {name}").into());
    }
    Ok(bytes)
}

fn color([b, g, r, a]: [u8; 4]) -> [f32; 4] {
    [r, g, b, a].map(|v| f32::from(v) / 255.)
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
        // The two Heat backings use half-turns about axes in the XY plane.
        // Project the whole quaternion so mirrored artwork keeps its orientation.
        let [x, y, z, w] = o.rotation;
        p = [
            (1. - 2. * (y * y + z * z)) * p[0] + 2. * (x * y - z * w) * p[1] + o.position[0],
            2. * (x * y + z * w) * p[0] + (1. - 2. * (x * x + z * z)) * p[1] + o.position[1],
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
        color: color(o.color),
        binding,
    })
}
/// Bind the installed driving HUD, Custom00 instruments and pursuit screens.
pub fn load(root: &Path, engine_domain_upper_rpm: f32) -> Result<HudAssets> {
    load_variant(root, engine_domain_upper_rpm, 0)
}

// Resolve only the selected instrument layers for the garage. The same
// resolution and layout keys apply when the driving HUD is assembled.
pub(crate) fn instruments(root: &Path, rpm: f32, custom: u8) -> Result<[Texture; 3]> {
    if custom > 10 { return Err("invalid instrument selection".into()); }
    let path = format!("GLOBAL/HUDS_Custom_{custom:02}.bin");
    let (_, dial) = tachometer_range(rpm)?;
    // Each changed suffix contributes its two decimal digits at the end
    // of the base-33 texture name hash.
    let delta = u32::from(custom / 10) * 33 + u32::from(custom % 10);
    let keys = [0xd7772384, dial, 0x55dddb6a].map(|key| key + delta);
    let mut art = source(root, &path, &keys)?;
    let mut layer = |key| -> Result<Texture> {
        let index = art.iter().position(|t| t.key == key).ok_or("Missing instrument layer")?;
        Ok(texture(art.swap_remove(index)))
    };
    Ok([layer(keys[0])?, layer(keys[1])?, layer(keys[2])?])
}

pub(crate) fn load_variant(root: &Path, engine_domain_upper_rpm: f32, custom: u8) -> Result<HudAssets> {
    let (dial_range, dial_key) = tachometer_range(engine_domain_upper_rpm)?;
    let ingame = fs::read(root.join("GLOBAL/InGameB.bun"))?;
    let layout = find_chunk(&ingame, 0x30203, b"HUD_SingleRace.fng")?;
    let package = feng::parse(layout)?;
    let font = feng::parse_font(find_chunk(&ingame, 0x30201, b"tac_numbers")?)?;
    let mut textures = Vec::from(instruments(root, engine_domain_upper_rpm, custom)?);
    let mut indices = BTreeMap::from([(0xd7772384, 0), (dial_key, 1), (0x55dddb6a, 2)]);
    for (path, keys) in [
        (
            "GLOBAL/HUDTEXRACE.BIN",
            vec![
                0x20865c0a, 0x3151dd7c, 0xcb0b685d, 0x21390e47, 0x13da8128, 0x3787231c, 0xf172b456,
                0xa0f6f97b, 0xe40a919d, 0x23db688b, 0x6ccbbbf1, 0x24196ad4, 0x0ca9e96e, 0x839e7d77,
                0x6ccd6830, 0x43e44a22,
            ],
        ),
        (
            "GLOBAL/InGameA.bun",
            vec![
                0x074a2e77, 0x40cdc515, 0xada85247, 0xc30ea0a9, 0x9d2bb649, 0xa5d0a7d2, 0x123f07e2,
                0x2c68f8b8, 0x586874a0, 0x997a2868, 0xdc3c0449, 0x32665a8a, 0xbe8998da, 0x2e73a206,
                0x9afdd528, 0x0cc087fe, 0x475a90f5,
            ],
        ),
        ("GLOBAL/GLOBALA.BUN", vec![0xc6afdd7e]),
        (
            "GLOBAL/GLOBALB.BUN",
            vec![
                0x0fe608e6, 0x88e8de9e, 0x5fbba846, 0xc4f4ebea, 0x92386331, 0x831b7ebe, 0x87807869,
                0xc43959d2, 0xe621b2ef, 0x397a3a31,
            ],
        ),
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
        color: color(needle.color),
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
    let language = fs::read(root.join("LANGUAGES/English.bin"))?;
    let unit_label = nfsmw_formats::language::ascii_label(&language, 0x8569a25f)?;
    let pursuit = nfsmw_render::hud::PursuitAssets::load(layout, &package, &indices, &language)?;
    let outcome = outcome::load(root, &ingame, &language, &mut textures, &indices)?;
    let arrest = arrest::load(root, &ingame, &language, &mut textures, &indices)?;
    let units = body_text(&unit_label, &body_font, &body_atlas)?;
    elements.push(quad(
        &package,
        19817,
        textures.len(),
        HudBinding::Static,
        Some([units.width as f32, units.height as f32]),
    )?);
    textures.push(units);
    let heat = load_heat(&package, &indices, &mut textures, &body_font, &body_atlas)
        .map_err(|err| {
            eprintln!("Heat HUD unavailable: {err}");
            err
        })
        .ok();
    let map = load_map(root, &package, &indices, &mut textures)
        .map_err(|err| {
            eprintln!("Minimap unavailable: {err}");
            err
        })
        .ok();
    // Reuse the same in-memory face as the Heat label without changing
    // any existing package index. Preserve variable widths and overhangs.
    let mut pursuit_font = nfsmw_render::hud::PursuitFont::new(textures.len());
    for g in &body_font.glyphs {
        if (32..=126).contains(&g.code) {
            let [x, y] = g.atlas_position.map(u32::from);
            let [w, h] = g.size.map(u32::from);
            if x + w > body_font.atlas_size[0] || y + h > body_font.atlas_size[1] {
                return Err("pursuit glyph outside body atlas".into());
            }
            pursuit_font.insert(
                g.code as u8,
                g.atlas_position,
                g.size,
                g.bearing,
                g.advance,
                body_font.atlas_size,
            );
        }
    }
    textures.push(texture(body_atlas));
    Ok(HudAssets {
        arrest: Arc::new(arrest),
        outcome: Arc::new(outcome),
        pursuit: Arc::new(pursuit),
        pursuit_font,
        map,
        heat,
        textures,
        viewport: [640., 480.],
        elements,
    })
}

fn body_text(
    text: &str,
    body_font: &feng::Font,
    body_atlas: &plain_tpk::Texture,
) -> Result<Texture> {
    let glyphs: Vec<_> = text
        .chars()
        .map(|c| {
            body_font
                .glyphs
                .iter()
                .find(|g| g.code == c as u16)
                .ok_or("HUD body glyph missing")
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
            return Err("HUD body glyph outside atlas".into());
        }
        for row in 0..h {
            let a = ((y + row) * usize::from(body_atlas.width) + x) * 4;
            let b = ((row + g.bearing[1] as usize) * width + pen + g.bearing[0] as usize) * 4;
            rgba[b..b + w * 4].copy_from_slice(&body_atlas.rgba[a..a + w * 4]);
        }
        pen += usize::from(g.advance);
    }
    Ok(Texture {
        width: width as u32,
        height: height as u32,
        rgba: Arc::from(rgba),
    })
}

fn load_heat(
    package: &feng::Package,
    indices: &BTreeMap<u32, usize>,
    textures: &mut Vec<Texture>,
    font: &feng::Font,
    atlas: &plain_tpk::Texture,
) -> Result<HeatAssets> {
    let index = |key| indices.get(&key).copied().ok_or("missing Heat texture");
    let image = |id, key| quad(package, id, index(key)?, HudBinding::Static, None);
    let meter = 0x20865c0a;
    let mut heat = HeatAssets {
        mask: index(0xcb0b685d)?,
        backing: [image(927540, meter)?, image(967318, meter)?],
        meters: [image(931655, meter)?, image(967280, meter)?],
        flame: image(930258, 0xc30ea0a9)?,
        arrow: image(957143, 0x9d2bb649)?,
        glow: image(967845, 0xa5d0a7d2)?,
        labels: Vec::with_capacity(10),
    };
    // 0x5666a0 formats "x%d" for the group containing both text objects.
    // Precompose the supported 1..10 range once, outside the render loop.
    for level in 1..=10 {
        let label = body_text(&format!("x{level}"), font, atlas)?;
        let size = [label.width as f32, label.height as f32];
        let text = |id| quad(package, id, textures.len(), HudBinding::Static, Some(size));
        heat.labels.push([text(1006301)?, text(956745)?]);
        textures.push(label);
    }
    Ok(heat)
}

fn load_map(
    root: &Path,
    package: &feng::Package,
    indices: &BTreeMap<u32, usize>,
    textures: &mut Vec<Texture>,
) -> Result<MapAssets> {
    use nfsmw_formats::minimap;
    let global = fs::read(root.join("GLOBAL/GLOBALB.BUN"))?;
    let (origin, span) = minimap::track_info(&global)?;
    let background =
        plain_tpk::parse_selected_at(&global, 0, Some(&[0x9e8d9cb6]), Limits::default())?
            .pop()
            .ok_or("missing minimap backing")?;
    let mask = *indices.get(&0x40cdc515).ok_or("missing minimap mask")?;
    let arrow = *indices.get(&0xada85247).ok_or("missing minimap arrow")?;
    let backing = quad(package, 928288, textures.len(), HudBinding::Static, None)?;
    let player = quad(package, 1026534, arrow, HudBinding::Static, None)?;
    // MMICON_COPCAR_1 in HUD_SingleRace uses Minimap_Icon_Car, tinted per update.
    let slot = package
        .objects
        .iter()
        .find(|o| o.hash == 1196887977)
        .ok_or("missing police marker slot")?;
    let cop = quad(package, slot.id, arrow, HudBinding::Static, None)?;
    // HUD_SingleRace uses Safehouse_Icon here. Minimap_Icon_Safe_House
    // belongs to WorldMapMain. A missing template only hides that category.
    let landmarks = [
        (1066908, 0x997a2868),
        (1066988, 0xdc3c0449),
        (1026535, 0x32665a8a),
    ]
    .map(|(id, key)| quad(package, id, *indices.get(&key)?, HudBinding::Static, None).ok());
    let support = (|| {
        let sprite =
            |id, key, size| quad(package, id, *indices.get(&key)?, HudBinding::Static, size).ok();
        // HUD_SingleRace's helicopter group plus a square event slot for
        // the roadblock texture in InGameA.
        Some(nfsmw_render::hud::SupportIcons {
            helicopter: sprite(1026422, 0x586874a0, None)?,
            rotor: sprite(1026423, 0x2c68f8b8, None)?,
            sight: sprite(1026417, 0x21390e47, None)?,
            roadblock: sprite(1026420, 0x123f07e2, Some([18., 18.]))?,
        })
    })();
    let rgba = minimap::decode(&fs::read(root.join("TRACKS/L2RA/MINI_MAP.BIN"))?)?;
    textures.push(texture(background));
    let atlas = textures.len();
    textures.push(Texture {
        width: minimap::SIDE as u32,
        height: minimap::SIDE as u32,
        rgba: Arc::from(rgba),
    });
    Ok(MapAssets {
        origin,
        span,
        atlas,
        mask,
        backing,
        player,
        cop,
        landmarks,
        support,
        dynamic_zoom: std::env::var("NFS_MW_MAP_ZOOM").as_deref() == Ok("dynamic"),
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
    #[ignore = "requires installed L2RA assets"]
    fn minimap_registration() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let assets = load(&root, 9000.).unwrap();
        let map = assets.map.as_ref().unwrap();
        assert_eq!(map.player.color, [1., 195. / 255., 115. / 255., 1.]);
        assert_eq!(assets.elements[2].color, [1., 174. / 255., 64. / 255., 1.]);
        let colors = [
            [255, 121, 95, 255],
            [200, 235, 255, 255],
            [102, 186, 68, 255],
        ];
        for (icon, rgba) in map.landmarks.iter().zip(colors) {
            let icon = icon.as_ref().expect("installed minimap landmark");
            assert_eq!(icon.color, rgba.map(|channel| channel as f32 / 255.));
            let tex = &assets.textures[icon.texture];
            assert_eq!((tex.width, tex.height), (32, 32));
            let diagonal =
                glam::Vec2::from(icon.positions[2]) - glam::Vec2::from(icon.positions[0]);
            assert!(diagonal.abs().distance(glam::Vec2::splat(16.)) < 0.001);
        }
        let image = &assets.textures[map.atlas];
        let side = image.width as i32;
        // Registration check only. Road pixels are much brighter than terrain.
        let on_road = |[x, _, z]: [f32; 3]| {
            let p = (map.world_uv([x, z]) * side as f32).floor().as_ivec2();
            (p.y - 2..=p.y + 2).any(|y| {
                (p.x - 2..=p.x + 2).any(|x| {
                    (0..side).contains(&x)
                        && (0..side).contains(&y)
                        && image.rgba[((y * side + x) * 4) as usize] > 110
                })
            })
        };
        let net = rockport_world::navigation::Network::load_installed(&root).unwrap();
        let mut nodes = std::collections::BTreeSet::new();
        for (lane, _, _) in net.lanes_with_bounds() {
            nodes.extend([lane.from, lane.to]);
        }
        let hits = nodes
            .iter()
            .filter(|&&id| on_road(net.node(id).unwrap().position))
            .count();
        eprintln!("Minimap registration {hits}/{} nodes", nodes.len());
        assert!(nodes.len() > 4000 && hits * 100 > nodes.len() * 99);
        for (start, end) in [
            (10068, 10070),
            (10071, 10069),
            (10111, 360),
            (361, 10110),
            (10118, 10068),
            (3872, 3008),
        ] {
            let route = net.route(start, end, |_, _, length| Some(length)).unwrap();
            let points = route
                .lanes
                .iter()
                .flat_map(|&id| net.lane(id).unwrap().points.iter().copied());
            let count = points.clone().count();
            let registered = points.filter(|&p| on_road(p)).count();
            eprintln!("Route {start} to {end} registered {registered}/{count}");
            assert!(registered * 100 > count * 98);
        }
    }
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
        assert!(assets.pursuit.object_count() >= 90);
        assert!(assets.map.is_some());
        assert!(assets.map.as_ref().unwrap().support.is_some());
        let heat = assets.heat.as_ref().expect("Heat resources");
        let center = |e: &HudElement| {
            (glam::Vec2::from(e.positions[0]) + glam::Vec2::from(e.positions[2])) * 0.5
        };
        assert!(center(&heat.flame).distance(glam::Vec2::new(30.5, 317.)) < 0.01);
        assert_eq!(heat.labels.len(), 10);
        assert_eq!(assets.textures[heat.mask].width, 128);
        assert_eq!(assets.textures[heat.labels[0][1].texture].width, 23);
        assert_eq!(assets.textures[heat.labels[9][1].texture].width, 36);
        assert_eq!(heat.meters[0].color, [1., 195. / 255., 115. / 255., 1.]);
        for (backing, meter) in heat.backing.iter().zip(&heat.meters) {
            // Both the reflected backing and the negative-height meter
            // must align along the same arc, including the two ends.
            for (p, q) in backing.positions.iter().zip(meter.positions) {
                assert!(glam::Vec2::from(*p).distance(glam::Vec2::from(q)) < 1.5);
            }
        }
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
