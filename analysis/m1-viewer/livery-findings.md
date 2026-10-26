# Original race BMW livery identification

The original `BMWM3GTRE46_PSRTEST` vinyl is linked to the installed game's `M3GTRCAREERSTART` preset. This resolves asset selection beyond resemblance or guessing a default appearance. It does not establish equivalence of the new renderer's paint shader or layer-compositing behavior.

## Evidence chain

1. Native string-hash function **0x460bf0** starts at 0xffffffff and uses wrapping `h = 33*h + byte` until NUL. Evidence `ev_b6850d1e4ac286b413cfab921dfa7fa495c74db1c6f0a194b982b2394cf5e18e`, pseudocode `analysis/m1-viewer/pseudocode/0x460bf0.c`.
2. `GLOBAL/GLOBALB.BUN` contains chunk **0x30220** at file offset **0x2401f0**, payload 53,792 bytes. It divides exactly into 82 records of observed stride **0x290**. Every record has nonempty ASCII car name at+8 and preset name at+0x28. The rest of this structure is not generally decoded.
3. Row 74 starts **0x24bf98**. It contains car **BMWM3GTRE46** at 0x24bfa0 and preset **M3GTRCAREERSTART** at 0x24bfc0. At row+0x194 (absolute **0x24c12c**) it contains **0xe9886d54**, exactly `hash("PSRTEST")`.
4. Row 71, **E3_DEMO_BMW**, also references 0xe9886d54 at the same relative field. The literal PSRTEST appears in another global part/string region at 0x1f6f80. The generic BMW_24 hash differs and is absent from the career-start field.
5. `CARS/BMWM3GTRE46/VINYLS.BIN` contains original texture **BMWM3GTRE46_PSRTEST**, key **0x849ff2f5**, and matching **BMWM3GTRE46_PSRTEST_MASK**, key **0x02c984a0**. Both keys match the same native hash recurrence. Stored mask name truncates to `BMWM3GTRE46_PSRTEST_MAS`; the full hash still identifies its suffix.
6. Both textures are 512x512 P8 records. Existing Rust `plain_tpk::parse_compressed_selected` decodes them directly. Their original RGB shows the blue/silver race-car design, and the separate grayscale mask covers that design. No livery pixels were invented.

Preset record framing and the field's livery meaning are asset-derived: the combination of a known native hash, both explicit race-BMW preset names, matching texture keys and coherent design supports this selection. The complete preset-loader structure and call path have not been reconstructed. File offsets describe the investigated installation, not every game build.

## Pixel and composition observations

| Coordinate | Original design RGBA | Original mask RGBA |
|---|---|---|
| (0,0) | (128,128,128,0) | (0,0,0,255) |
| (64,64) | (23,48,106,101) | (255,255,255,255) |
| (354,20) | (241,242,245,100) | (255,255,255,255) |

Design alpha ranges 0..101, while the mask's alpha is 255. Therefore blindly treating design alpha as ordinary transparency is not established by the asset. A viewer that uses the separate mask for coverage and design RGB for color must describe that as its independent compositing choice until the original shader/path is traced. Metallic base color, reflectance and original lighting are separate unresolved behavior.

The decoded full-record SHA256s are:

- Design: `a77e3b6720f63c66c36f64bdabea5b72029223653b5ffab12173325cd9c51396`.
- Mask: `39afe903b1bccf34d59ce6cb7dde633da1146095d6f8b2048ec69508f4f0b1cc`.

Native car binding at **0x751860**, Evidence `ev_8ec7076f41dc069daa90c2a6d1404976b6a7747129f3f17e650f1dd6a53f0e12`, constructs a `%s_SKIN1` runtime texture key. Thus a missing SKIN1 file is consistent with generated/composed skin resources; the viewer should not pretend it found a precomposed original SKIN1 image.

## Reproducible artifacts and tests

- `tools/livery_preset_probe.py`: read-only byte/hash probe, with `--game-root` override; emits `livery-preset-records.json` including source SHA256 and all 82 record identities.
- `tools/livery_candidates.py`: original-pixel contact sheet for 36 STRIPE/DEBUG/PSRTEST candidates and masks; emits `livery-stripe-records.json` with decoded hashes, palette observations and alpha extrema.
- `livery-stripe-designs.png` and `livery-stripe-masks.png`: side-by-side RGB and alpha, without invented coloring.
- `livery-BMWM3GTRE46_PSRTEST.png` and `livery-BMWM3GTRE46_PSRTEST_MAS.png`: local full-resolution original decoded pixels.
- `tools/livery_pixel_probe.py`: independent Pillow pixel observations.
- Opt-in Rust test `race_bmw_geometry_textures_and_career_livery_match_original_assets`:98 race solids, 35,627 vertices, 81,351 indices, 220 materials, 11 decoded textures, both 512x512 livery records and known pixel values, plus original career-start preset hash at the observed offset.

Run the full installed-asset suite:

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo test -p nfsmw-formats --test original_assets -- --include-ignored
```

All six installed-asset tests pass after adding the race-car acceptance checks. Original input files are only read. The local decoded images are derived original assets and are not redistribution artifacts.
