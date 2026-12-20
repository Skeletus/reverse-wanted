# Heat HUD above the Rockport minimap

The driving HUD reads the selected installation's `HUD_SingleRace.fng`,
`HUDTEXRACE.BIN`, `InGameA.bun` and `FONT_MW_BODY`. All images and glyphs
are decoded locally at load time. The meter and its multiplier use the
minimap's left anchor and the existing 640 × 480 height scale. The HUD
receives a single optional fractional Heat value and the simulation clock.
An absent value hides the widget. The renderer never changes pursuit state.

## Recovery

Ghidra 12.2 headless with `tools/M5Focused.java` inspected the x86 PC
executable SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
The constructor at `0x59cec0` looks up the label, flame and two meter
objects by their FEng hashes. The second entry of its vtable at `0x8a1f50`
is the update at `0x5666a0`. This is a separate path from the capped
multiplier at `0x7a5aa0` in the earlier M8.4 notes.

| Installed data | Use |
| --- | --- |
| Objects 927540 and 967318 | Translucent 151 × 151 backing halves. Their X and Y quaternion components mirror the artwork. |
| Objects 931655 and 967280, hashes 0x862824c9 and 0x4b2cbe1b | 150 × −150 meter halves, centered at about (98.72, 379.19). Each uses METER_BACKING and a second texture specified by the M1 property, HEATMETERMASKTOP (0xcb0b685d). |
| Group 957248, hash 0x6f85ed55 | Flame 930258 at (30.5, 317), arrow 957143 and glow 967845. |
| Group 1005778, hash 0x7f91da62 | Foreground 956745 at (37, 300) and shadow 1006301 at (38, 301), both with scale 0.8. |

The native update takes a positive override at +0x3c or falls back to
+0x40, converts the selected value to an integer and formats `x%d`
at or above 1. The remainder drives two calls to `0x514fb0`, which writes
the second transform's angle at +0x8c. The first angle goes from 175°
to 0° between fractions 0 and 0.5. The second follows the same progression
between 0.5 and 1. The renderer rotates secondary UVs around (0.5, 0.5)
and multiplies the meter by the mask alpha. The FEng color channels
are interpreted as BGRA, consistent with the warm tint in the supplied
[gameplay reference](../../analysis/m5/gameplay-video/overview/frame-000100.000.jpg).

The native icon branch changes script strictly above a 0.75 fraction.
The package specifies 360 and 380 time units for the warning and glow
and 2400 for the multiplier animation, with the raised label displaced
by (37.75, −18.5). Rust interprets these as milliseconds and uses linear
keyframe interpolation. It starts the enlarged label on a tier increase
and renders the glow through the HUD compositor. Script event delivery,
interpolation, blending and the native override source have not been
verified against a synchronized original-game capture. The precomposed
labels cover 1 through 10, independent of the gameplay tier cap.

## Checks

With `NFS_MW_ROOT` set to the installation, run the two tests below.

```powershell
cargo test --offline -p nfsmw-render --lib hud
cargo test --offline -p rockport-runtime --lib original_hud_resources -- --ignored
```

The first covers both mask halves, pulse threshold, label change, visibility
and resetting the clock. The installed-assets test checks the real flame
anchor, body glyph widths, color channels, mask dimensions and alignment
of both reflected backings with their respective fill quads.

A local 1280 × 720 streaming capture at the café used the free-roam
director's initial Heat 1 and seven additional diagnostic HUD values.
The quarter-full capture exposed a reversed mask rotation, corrected
and rechecked with the arc starting by the flame. The warning and
promotion frames also showed the glow and raised multiplier. These
are rendering checks using fixed poses. They do not measure chase timing.
