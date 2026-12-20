# Rockport free-roam minimap

The [Heat meter](HEAT-HUD.md) shares the map anchor. Its fill and multiplier
come from the [free-roam pursuit director](PURSUIT-HEAT.md).

The driving HUD loads the map from the installation selected by `NFS_MW_ROOT` or
`--game-root`. It builds a single 1024 × 1024 RGBA atlas (4 MiB) at load time.
The GPU draws a moving window over this atlas, the authored backing, up to
eight police arrows, the aircraft, the roadblock, pursuit locations and the player. Zoom and heading use the vehicle state
in the same HUD snapshot as the speedometer. Looking behind does not change heading.

The default scale is 1×. To enable the optional speed zoom in PowerShell, set
`$env:NFS_MW_MAP_ZOOM = 'dynamic'` before starting the game. It interpolates
from 1.5× at rest to 1× at 100 m/s. This range is a Rust presentation choice.
The installed executable computes a speed factor and clamps it back to 1×.

## Evidence

Ghidra 12.2 and REA inspected the local PC executable with SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.

| Address or source | Observation |
| --- | --- |
| `0x5672f0`, `0x579900` | The native implementation selects nearby map chunks. Rust decodes all 64 named `MINI_MAP_CHOP` tiles once from `TRACKS/L2RA/MINI_MAP.BIN`, chunk 0x3a100, JDLZ, plain TPK. |
| `0x722840`, `GLOBAL/GLOBALB.BUN` | Chunk 0x34201 holds 0x120-byte records. ID 2000 at +0x8a selects L2RA. Values at +0xac, +0xb0, +0xb4 are −1224.8894, −1591.1449 and 6659.332 metres. |
| `0x579840`, `0x59db50`, `0x567550` | Native axes convert to runtime X and negative Z. The normalized coordinates are `u = (x - origin_x) / span` and `v = 1 + (origin_y + z) / span`. Rotate world displacements into vehicle space and apply the inverse rotation for texture lookup. |
| `0x59dc84–0x59dce5` | Absolute speed bounded to 0–100, scale computed as one minus the fraction, minimum 1. |
| `0x5675d0` | Marker radius clamps to 0.06 normalized units, then scales by 1024. Fade boundaries are 0.125 and 0.23. Heading is relative to the player. |
| `0x579e00` | Eight regular police slots. Flash ticks 0–2 use 0xff0000ff, 4–6 use 0xffa00000 and the remaining ticks use 0xffcccccc. Rust derives the phase from simulation time at 60 Hz. |
| `HUD_SingleRace.fng` | Backing 928288 is 136 × 136 at (99,379) in a 640 × 480 viewport. Player 1026534 is 14.5 × 16.5 at (98,379). The regular police slot uses a 14 × 16 car arrow. The installed mask supplies the circular alpha boundary. |

The native visibility path checks several virtual methods, including slots
+0x2c, +0x88, +0x8c and +0x14. Their precise semantics remain unverified.
The adapter hides ambient patrols before pursuit, excludes fully damaged units,
uses active scenario cars and flashes units with emergency lights. Held units
share a roadblock marker, tinted amber for spikes. It uses InGameA texture
`0x123f07e2` in a square event slot. The helicopter body, rotor and sight
overlay use HUD_SingleRace objects 1026422, 1026423 and 1026417 respectively.
Sight appears while the aircraft reports tracking. Its overlay stays anchored
to the projected position while the aircraft glyph shifts along its bearing
to keep the player and roadblock legible. Support icons have their
own slots so a full ground fleet cannot suppress them. During a free-roam chase,
the nearest three [locations of each kind](PURSUIT-SITES.md) use the installed
`HUD_SingleRace` symbols beneath the police arrows. Breakers, hiding spots and
safehouses follow the road atlas through turns and speed zoom, including at
the player position. The mask clips the symbols at the edge and their centers
leave the map at the same distance as the corresponding road locations.
The original FEng scripts remain outside this implementation.
The left anchor follows the existing height-based HUD scaling policy.

## Reproduce validation

Run with the installed assets available through `NFS_MW_ROOT`.

```powershell
cargo test --offline -p rockport-runtime --lib -- --ignored --nocapture minimap_registration original_hud_resources installed_ambient_police_admission_and_initiation
cargo test --offline -p nfsmw-render -p nfsmw-formats -p rockport-runtime --lib
cargo check --offline --workspace
```

The registration test looks for a bright road pixel within two texels of each
projected node. It matched 4,382 of 4,385 nodes. Three nodes west of the
texture have no map coverage. All 4,150 samples matched on six routes,
including both directions through Highlands and Highway 4 tunnels, the
connecting highway and a 6.9 km city route. These are spatial checks.
The ambient test separately simulates speeding and contact initiations and
checks live cruiser and player coordinates for 600 chase ticks. A Vulkan
capture verified the café intersection and both HUD anchors. No matched
original-game capture or frame-time benchmark was available.
