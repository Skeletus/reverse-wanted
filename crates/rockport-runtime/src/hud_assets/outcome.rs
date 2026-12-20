//! Installed PostRace_Pursuit.fng. The text slots contain placeholders.
//! The native results controller supplies the labels and values at runtime.
use super::*;
use nfsmw_render::hud::OutcomeAssets;

// These English titles are independent of PostRace_Pursuit.fng. Request
// each by itself so a missing locale entry never hides the other title.
fn load_stamps(root: &Path, textures: &mut Vec<Texture>, out: &mut OutcomeAssets) {
    let Ok(bytes) = fs::read(root.join("GLOBAL/DYNTEX.BIN")) else {
        return;
    };
    for (key, name, slot) in [
        (0xb419_ec5f, "BUSTED_ENG", &mut out.busted_stamp),
        (0xc871_4ce1, "EVADED_ENG", &mut out.evaded_stamp),
    ] {
        let Ok(mut selected) =
            plain_tpk::parse_compressed_selected(&bytes, &[key], Limits::default())
        else {
            continue;
        };
        if let Some(t) = selected
            .pop()
            .filter(|t| t.name == name && (t.width, t.height) == (256, 64))
        {
            *slot = Some(textures.len());
            textures.push(texture(t));
        }
    }
}

fn package(ingame: &[u8]) -> Result<Vec<u8>> {
    compressed_screen(ingame, 0x0b3f_dc44, "PostRace_Pursuit.fng")
}

pub(super) fn load(
    root: &Path,
    ingame: &[u8],
    language: &[u8],
    textures: &mut Vec<Texture>,
    indices: &BTreeMap<u32, usize>,
) -> Result<OutcomeAssets> {
    let bytes = package(ingame)?;
    let package = feng::parse(&bytes)?;
    let label = |key| nfsmw_formats::language::ascii_label(language, key);
    let mut out = OutcomeAssets::default();
    // FEng stores the foreground first. Skip controller prompts and
    // event-only checks since the free-roam summary dismisses itself.
    for o in package
        .objects
        .iter()
        .rev()
        .filter(|o| o.kind == 1 && o.parent.is_none())
    {
        let key = match package.resources.get(o.resource).map(String::as_str) {
            Some("BasePoly.tga") => 0xc6af_dd7e,
            Some("BaseStripe.tga") => 0x397a_3a31,
            Some("Corner_Crosshair.tga") => 0x475a_90f5,
            _ => continue,
        };
        let texture = *indices.get(&key).ok_or("missing pursuit results texture")?;
        let entry = feng::scripts(&bytes, o)?
            .into_iter()
            .find(|s| s.hash == 0x5079_c8f8 || s.hash == 0x5fb2_e82a && s.duration_ms > 0)
            .ok_or("missing pursuit results animation")?;
        out.add_layer(texture, o.clone(), entry);
    }
    let badge = quad(
        &package,
        978476,
        *indices.get(&0x13da_8128).ok_or("missing results badge")?,
        HudBinding::Static,
        None,
    )?;
    out.badge = Some(badge);
    let text = |id| -> Result<_> {
        let o = authored(&package, id)?;
        let tint = color(o.color);
        Ok((point(&package, o, [0., 0.])?, 14. * o.scale[1], tint))
    };
    out.title = (label(0x50a9_ac7b)?, text(978477)?);
    // 0x5a2610..0x5a28d3 populates the first seven pairs in this order.
    // Use the two extra rows for locally earned bounty and milestones.
    for (key, left, right) in [
        (0x4d64_888d, 978489, 978488),
        (0xa999_f6e2, 978851, 978850),
        (0x23f6_e732, 978902, 978901),
        (0x0291_c816, 978922, 978921),
        (0x29da_ba15, 978941, 978940),
        (0xd9bb_7d2d, 978960, 978959),
        (0xb7df_ff96, 978979, 978978),
        (0x62b6_d139, 978998, 978997),
        (0xa0b4_117c, 1000855, 1000854),
    ] {
        out.rows.push((label(key)?, text(left)?, text(right)?));
    }
    out.totals = [
        label(0x5ccf_949a)?,
        label(0x0e9a_122a)?,
        label(0x3e60_2952)?,
    ];
    load_stamps(root, textures, &mut out);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_or_truncated_results_do_not_decode() {
        assert!(package(&[]).is_err());
        let mut chunk = 0x30210u32.to_le_bytes().to_vec();
        chunk.extend_from_slice(&4u32.to_le_bytes());
        chunk.extend_from_slice(&0x0b3f_dc44u32.to_le_bytes());
        assert!(package(&chunk).is_err());
    }

    #[test]
    #[ignore = "requires installed NFS_MW_ROOT assets"]
    fn installed_pursuit_english_stamps() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let mut out = OutcomeAssets::default();
        let mut textures = Vec::new();
        load_stamps(&root, &mut textures, &mut out);
        assert_eq!((out.busted_stamp, out.evaded_stamp), (Some(0), Some(1)));
        for texture in textures {
            assert_eq!((texture.width, texture.height), (256, 64));
            let mut alpha = texture.rgba.chunks_exact(4).map(|px| px[3]);
            assert_eq!(alpha.clone().min(), Some(0));
            assert!(alpha.any(|a| a == 255));
        }
    }

    #[test]
    #[ignore = "requires installed NFS_MW_ROOT assets"]
    fn installed_pursuit_results_bind_row_pairs() -> Result<()> {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let ingame = fs::read(root.join("GLOBAL/InGameB.bun"))?;
        let english = fs::read(root.join("LANGUAGES/English.bin"))?;
        let indices = BTreeMap::from([
            (0xc6af_dd7e, 0),
            (0x397a_3a31, 1),
            (0x475a_90f5, 2),
            (0x13da_8128, 3),
        ]);
        let outcome = load(&root, &ingame, &english, &mut Vec::new(), &indices)?;
        assert_eq!(outcome.rows.len(), 9);
        assert_eq!(outcome.rows[0].0, "Pursuit Duration");
        assert_eq!(outcome.rows[6].0, "Unserved Infractions");
        let mut previous_y = 0.;
        for (_, ([x, y], _, _), ([value_x, value_y], _, _)) in outcome.rows {
            assert!(x < value_x && y > previous_y);
            assert_eq!(y, value_y);
            previous_y = y;
        }
        Ok(())
    }
}
