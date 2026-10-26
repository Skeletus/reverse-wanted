# M2 — Rockport sector viewer

Status on 2026-10-13: **Complete — user accepted the original-game visual
comparison**. After choosing manual comparison, the user reported: "Looks good,
I did the compárison and looks identical like in the game". Together with the
implementation and GPU checks below, this satisfies the M2 acceptance gate.
This is user-reported visual verification, not an automated pixel comparison or
a claim of full native shader equivalence. Rendering limitations remain below.
M1 remains accepted.

## Run

Double-click `Run Rockport Viewer.cmd` at the repository root. From PowerShell:

```powershell
& '.\Run Rockport Viewer.cmd' street
```

The optional argument is `overview`, `street`, or `map`. `NFS_MW_ROOT` can override
the local game path. The renderer reads local assets; it does not call `speed.exe`.
Orbit with left drag/arrows, pan with right drag/WASD, zoom with wheel/+/-;
R resets, F12 captures and Escape exits. Camera controls are the shared M1
implementation with sector-appropriate clipping and zoom limits.

```powershell
cargo run --offline -p nfsmw-sector-viewer -- --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005' --validate
cargo run --offline -p nfsmw-sector-viewer -- --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005' --view street --capture-dir analysis/m2/user-captures
```

Only section 141 is enabled: the resource coverage and presets are tested for
this section. Runtime decoding, scene assembly and rendering are entirely Rust.
No existing game engine is used. Python probes are investigation tools only.

## Implemented and measured

- Section 141 at stream offset `0x95d0800`, 207,200 bytes, from the original
  `TRACKS/STREAML2RA.BUN`. Both scenery groups (IDs 141 and 101) are loaded.
- 35 distinct model keys, 65 placements, all 64 primary texture bindings resolved
  without placeholder assets. Shared geometry section 2400 and individual TPKs
  from section 2500 are read using bounded seeks; no whole-stream allocation.
- Native mesh formats 0/1/3/5/6, multiple vertex streams, material draw partitions,
  DXT1/3/5 textures, UVs and vertex RGB. Original extra fields remain available.
- Fixed-point instance matrices, translation, inverse-transpose normals and
  reflected triangle winding. Bounds closure independently validates the transform
  interpretation; native matrix expansion itself has not been decompiled.
- Default submission: 47 visible placements, 128 draws, 4,251 triangles. All 65
  placements are decoded; four shadow overlays and fourteen race-direction
  barriers are explicitly omitted from this free-roam inspection view.
- Actual GPU renders on AMD Vega 8 / Vulkan: [street](review-street/01-initial.png)
  and [overview](review-overview/01-initial.png). Five captures each exercise
  initial/orbit/zoom/pan/reset camera math. They are scripted controls, not a new
  manual input acceptance claim.
- 27 default workspace tests and 10 opted-in original-asset tests passed.
  `cargo clippy --offline --workspace --all-targets -- -D warnings` and formatting
  checks passed. Original-asset results: `original-asset-tests.log`.

## Manual comparison — accepted 2026-10-13

Use the **street** view as the reference. It shows a cafe corner with red/white
awnings and a green/yellow Cafe sign, two adjacent telephone booths, a 45 speed
limit sign, marked pedestrian crossings, curved streetlights, brick storefronts,
and a wall/tree area opposite. Native world eye is approximately
`(372.88,2470.17,169.74)`, looking toward `(358,2495,168)`; these are evidence
coordinates, not a game teleport command. Source names call the area Colonial;
the player-facing neighborhood name has not been established.

The comparison checklist supplied to the user covered:

1. Road alignment/slope, curb corners and pedestrian crossing layout.
2. Cafe, neighboring facades, phone booths, signs and streetlight placement.
3. Road, brick, window, awning and vegetation texture assignments.

The user confirmed the scene looks identical to the original game after performing
the comparison. No separate per-landmark measurements or original-game screenshot
were supplied, so those are not claimed. The scene intentionally ends at sector
boundaries; missing neighboring sectors are not holes inside the decoded sector.

## Rendering limits and explicit policies

Lighting is approximate, using the viewer's directional/ambient shader and a 2x
inspection exposure. Native weather, postprocessing, sky and light response are
not reproduced. First model-key selection is a static viewer choice, not original
LOD/visibility scheduling. The world shader's other texture slots, UV1 and tangent
data are retained but not composed. Two auxiliary texture keys are unresolved.

Vertex alpha is retained in decoded data but rendered as opacity 1; road/terrain
vertices have alpha 127, so opacity semantics cannot be assumed. Texture alpha
is forced opaque for formats 1/3/5 and retained for cutout formats 0/6. This fixes
observed disappearing building walls but remains an explicit provisional policy,
not recovered native shader equivalence. Four SHD overlay passes are omitted
until their blend state is reconstructed. Fourteen named race barriers are hidden
by viewer selection, without claiming reconstruction of event activation logic.

## Evidence and original protection

[Sector findings](sector-findings.md), [mesh findings](mesh-findings.md),
[function index](function-index.json), [pseudocode](pseudocode/0x72bd60.c),
`transform-closure.json` and the full REA response directory preserve identities,
addresses, call relationships and limitations. Ghidra recognized the directory
loader/unloader; the scenery handler region required bounded disassembly and
byte-for-byte REA corroboration. No pseudocode is claimed for that region.

`rea-analysis-snapshot.json` retains 63 primitive entries, one workflow and 126
evidence records; `evidence-bundle.json` preserves the session for reuse.

The original installation is read-only input. A 3.53 GiB local validation copy
under `analysis/m2/runtime-game` was launched solely for comparison and is ignored
by `.gitignore`. Its executable hash matches the original. The game may still be
open for the user's manual comparison. The viewer is independent of that copy.
No original assets or validation copy should be redistributed.
