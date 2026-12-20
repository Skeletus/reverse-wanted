//! Renderer-only reconstruction of neutral lettering on overhead signs.
//! Retain each supplied destination, arrow, route shield, orientation and UV.
use super::{Mesh, Scene, Texture};
use std::collections::HashMap;

fn directional(name: &str) -> bool {
    let Some(solid) = name.split(':').nth(2) else {
        return false;
    };
    ["XS_GP_", "XS_PC_", "XS_RP_", "XS_RW_", "XS_FWY_"]
        .iter()
        .any(|prefix| solid.starts_with(prefix))
}

pub(super) fn reconstructed(mesh: &Mesh) -> bool {
    (mesh.texture.width, mesh.texture.height) == (512, 128)
        && mesh.environment.is_some()
        && directional(&mesh.name)
        && super::environment_enabled()
}

pub(super) fn enhance(scene: &mut Scene) {
    let mut maps = HashMap::new();
    for mesh in &mut scene.meshes {
        let Some(source) = &mesh.environment else {
            continue;
        };
        // Surveyed destination and arrow panels are single quads. Exclude
        // frames, lamps, extra geometry and arbitrary replacement dimensions.
        if mesh.indices.len() != 6
            || (mesh.texture.width, mesh.texture.height) != (256, 64)
            || !directional(&mesh.name)
            || mesh.name.ends_with(":DETAIL")
            || source.model_lods.is_some()
        {
            continue;
        }
        // 256 KiB per unique panel, limited to 8 MiB per source scene before
        // mip generation. The renderer shares uploads across resident sectors.
        let key = (source.fingerprint, source.alpha);
        if maps.len() >= 32 && !maps.contains_key(&key) {
            continue;
        }
        let panel = maps.entry(key).or_insert_with(|| contour(&mesh.texture));
        mesh.texture = panel.clone();
    }
}

fn contour(src: &Texture) -> Texture {
    let (w, h) = (src.width as usize, src.height as usize);
    // Neutral ink is bright in all three channels. A saturated shield cannot
    // become a white glyph just because one of its channels is bright.
    let ink: Vec<f32> = src
        .rgba
        .chunks_exact(4)
        .map(|p| ((p[0].min(p[1]).min(p[2]) as f32 - 14.) / 224.).clamp(0., 1.))
        .collect();
    let mut field = Vec::with_capacity(ink.len());
    for y in 0..h {
        for x in 0..w {
            let neighbours = ink[y * w + x.saturating_sub(1)]
                + ink[y * w + (x + 1).min(w - 1)]
                + ink[y.saturating_sub(1) * w + x]
                + ink[(y + 1).min(h - 1) * w + x];
            field.push(ink[y * w + x] * 0.6 + neighbours * 0.1);
        }
    }
    let mut rgba = Vec::with_capacity(w * h * 16);
    for y in 0..2 * h {
        let y0 = y.saturating_sub(1) / 2;
        let y1 = ((y + 1) / 2).min(h - 1);
        let v = if y % 2 == 0 { 0.75 } else { 0.25 };
        for x in 0..2 * w {
            let x0 = x.saturating_sub(1) / 2;
            let x1 = ((x + 1) / 2).min(w - 1);
            let u = if x % 2 == 0 { 0.75 } else { 0.25 };
            let ids = [y0 * w + x0, y0 * w + x1, y1 * w + x0, y1 * w + x1];
            let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
            let sample = |[a, b, c, d]: [f32; 4]| lerp(lerp(a, b, u), lerp(c, d, u), v);
            let f = ids.map(|i| field[i]);
            let dx = lerp(f[1] - f[0], f[3] - f[2], v);
            let dy = lerp(f[2] - f[0], f[3] - f[1], u);
            // First-order signed distance to the ink contour in source texels.
            // Integrate over a half-texel destination footprint.
            let d = (sample(f) - 0.48) / (dx * dx + dy * dy).sqrt().max(0.28);
            let t = (0.5 + d * 1.65).clamp(0., 1.);
            let delta = t * t * (3. - 2. * t) - sample(ids.map(|i| ink[i]));
            for (k, span) in [206., 137., 158.].into_iter().enumerate() {
                let color = sample(ids.map(|i| src.rgba[i * 4 + k] as f32));
                rgba.push((color + span * delta).round().clamp(0., 255.) as u8);
            }
            rgba.push(src.rgba[((y / 2) * w + x / 2) * 4 + 3]);
        }
    }
    Texture {
        width: src.width * 2,
        height: src.height * 2,
        rgba: rgba.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directional_names_cover_asylum_road() {
        assert!(directional(
            "1617:54:XS_GP_NORTHBAY_1B_EA_00:NorthBay_Signs11484"
        ));
        assert!(directional(
            "1617:77:XS_GP_DUNWICHVILLAGE_1B_EA_00:DunwichVillage_Signs11469"
        ));
        assert!(directional(
            "1617:60:XS_FWY_1UPARROW_1B_EA:SGN_FWY_ArrowUpLR"
        ));
        assert!(!directional("101:10:XS_MEDIANPOLE_1B_00:SGN_BYSignWarn"));
    }
    #[test]
    fn edges_gain_contrast_without_swapping_sides_or_alpha() {
        let src = Texture {
            width: 4,
            height: 1,
            rgba: vec![
                0, 80, 52, 0, 0, 80, 52, 20, 244, 244, 244, 190, 244, 244, 244, 255,
            ]
            .into(),
        };
        let dst = contour(&src);
        assert_eq!((dst.width, dst.height), (8, 2));
        for row in dst.rgba.chunks_exact(32) {
            assert!(row[16] as i32 - row[12] as i32 > 122);
            for (x, p) in row.chunks_exact(4).enumerate() {
                assert_eq!(p[3], src.rgba[x / 2 * 4 + 3]);
            }
        }
    }
}
