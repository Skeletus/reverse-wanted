# Original HUD asset recovery, 2026-10-14

The playable adapter loads unmodified installed Custom00 assets on startup. No artwork is generated. Source hashes and source offsets are in [source-manifest.json](hud-assets/source-manifest.json). `cargo run -p nfsmw-formats --example hud_inventory -- PATH OUTPUT_DIRECTORY` reproduces texture inspection/optional RGBA export; no original files are changed.

## Recovered resources

- `GLOBAL/InGameB.bun`, chunk `00030203`, header `0x7f1f0`, payload `0x7f1f8`, length145368: `HUD_SingleRace.fng`. The bounded `nfsmw_formats::feng` parser recovers69 resource names and372 object records. It retains objectIDs/parents, colors, positions, quaternions, scales, image sizes, and three additional uninterpreted image fields. Scripts and radial-mask fields are not executed.
- Package `RsNm` name table relative `0xa4`; `RsRq` table relative `0x654`: resource38 TAC_FILL,39 RPM_Needle,40 TAC_NUMBERS,41 3rdperson_8000lines,42 7500_LINES,43 Redline_Color,44 Meter_Backing2,45 N20_Icon. Runtime texture remapping is separate from these authored resource names.
- `GLOBAL/HUDS_Custom_00.bin`: compressed mixed DXT3/P8 pack. New selected-reader DXT support preserves the existing P8 palette logic. Original stock keys: `6dfe27a1`9000_LINES_00 (128x128), `55dddb6a`TACH_NEEDLE_00(32x128), `d7772384`TACH_FILL_00(128x128). Original HUFF/JDLZ bounded decoders are reused.
- `GLOBAL/InGameB.bun`, chunk `00030201` at `0xe6ce0`: tac_numbers fontmetadata,13glyphs. Atlas `TAC_NUMBERS`, key `01424892`,128x64, comes from `LANGUAGES/LanguageTextures.bin`. Glyph table relative `0x280`,16byte stride: UTF16 code,+2 widthbyte,+3 heightbyte,+4 atlasXu16,+6 atlasYu16,+14 advanceu16. The original atlas containsdigits0-9,N,R,space.
- `GLOBAL/GLOBALA.BUN`, chunk `00030201` at `0x67380`: font_mw_body,237glyphs. Its original256x256 atlas key `545570c6` is in the sameGLOBALA file. `KM/H` label is assembled by copying the original glyph pixels and using original advance metrics, not a systemfont.
- `LANGUAGES/English.bin` chunk39000: native57a540 requests metric key8569a25f through56bb80. The installed4520-record language table (payload+0x1814, strings+0xa554) maps file record0x699c to string0x1756e, exactly`KM/H`; imperial8569ab44 maps to`MPH` at0x175f4. The loader now reads the selected original label, preserving uppercase, rather than hardcoding an invented case. The bounded ASCII-selected reader validates table/string framing and refuses unsupported encodings.
- FNTF header relative `0x200`; atlas descriptor offset is relativeFNTF from field `0x230`. This matters for FONT_MW_BODY, which has additional data between glyphs and atlas descriptor.

## Active authored layout

FEng root957893 at(209.65,49.77) in centered640x480 coordinates, child958027 at(0,0). Adapter applies parent transforms, then adds(320,240). GaugeCluster35713 at(-64.65,135.23): background17774 at(76,-44),140x140; needle7525 at(76,-45),32x128; dial903264 at(76,-46),133x128; gear7642 at(87,-76),scale0.6; units19817 at(75.998,-5.003),scale0.6. SpeedometerGroup1008557 at(29.85,101.23); subgroup962868 at(-8.5,0); digits962851/962847/7646 atX-17/0/17. These positions come from installed package bytes.

The adapter uses original glyph bearings: record byte9 signed Xbearing and signed16 field+10 Ybearing, plus original advance+14. Digit0 has bearing(1,6),advance17; digit1(3,5),advance9; N(1,4),advance17. Native font header+0x224 supplies lineheight31 for TAC_NUMBERS and23 for FONT_MW_BODY. Cropped glyphs are copied at these bearings; no glyph pixels are scaled or redrawn. Initial GPU captures exposed the earlier incorrect image-centered text origin.

Text alignment is now executable-backed: native5bf060 at5bf0dc reads tagged`Sj` into Label+0x6c; geometry515086/5150b1 passes that field and measured textwidth into572300. Horizontal bit1 selects -0.5*width, bit2 selects -width, otherwise0. Vertical572330 uses bit4=-0.5*height, bit8=-height, otherwise0. Original speed/gearSj=2 means right-aligned/top-origin; unitsSj=1 means centered/top-origin. Transparent17px glyphcells preserve right-alignment for variable advances using cellX=(17-advance)+bearingX. Thus narrowdigit1 retains its originaladvance9 rather than being centered with advance17. Units use original summed advances and bearings. Original package textcolors are retained (black digits on Custom00 fill's light panels).

The bounded515d70->515d20 chain updates strings/dirty flags; the complete native glyph raster geometry builder, full kerning policy, and additional font flags remain unresolved. Basic placement, bearings and authored alignment are active and regression-checked; pixel parity still needs matched original captures.

The needle's original local authored quaternion is replaced, as native0x514e20 does, by the recovered tach rotation. See renderer agent's executable ledger for57a670 and569730:66 to294degrees, the supplied displayRPM. The initial8500 range adapter selected9000; the manual-shift follow-up recovers domain9500 as the actual range, selecting original10000_LINES_00 key92eaa5c9. No smoothing is fabricated. Native style initialization/selection still requires matched originalgame confirmation; Custom00 is currently selected. Native58c8b0 selects Custom00 only for HUDtype1; the original ordinary/default profile-to-HUDtype assignment remains unresolved. Thus original artwork is verified, while the selected style is not established as the original default.

## Remaining omissions and comparison limits

The full FEng script evaluator, event visibility, additive blend modes, radial redline mask, NOS radial fill/actual reservoir, turbo gauge behavior, pursuit/minimap components, screen safe-area options and original widescreen policy are not recovered. The renderer preserves proportions with a height-based right anchor; this is an explicit adapter policy. NOS reservoir is absent rather than displaying a fabricated capacity. Static stock tach fill is active; no unsupported animated radial effect is manufactured.

Installed-asset tests verify package/resource counts, exact needle dimensions/resource ordinal, fontatlas/glyph metadata, mixed compressed texture decoding, and complete GPUasset construction. GPU captures and manual comparison are still needed to assess alpha/blending, complete font rendering and display placement. Original-game HUD and handling parity are not claimed.


Manual-shift follow-up: native6927a0 now supplies Engine+180 displayRPM through the recovered ordinary HUD feed. See [native dependency evidence](manual-transmission-native-evidence.md). Physical crank RPM and suspension are preserved.
