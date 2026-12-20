# Rockport · Industrial ground at the rail crossing

[Open the seven-view comparison](index.html) · [Factory turn](frames/yard-final.png) · [Reverse view](frames/reverse-final.png) · [All affected draws](evidence/draws.csv)

The patch by the green dumpster is **broken paving, compacted earth and aggregate**. It contains scattered paper and fissures. The grass at the lamp post is separate. In [CassianXP’s recording of the 2005 race at 18:28](https://www.youtube.com/watch?v=-LEFTtF2_NQ&t=1108s) the red tank, tracks, overhead pipes, green bin and striped drum locate the same turn. The strip on the right looks brown-gray next to a lighter sidewalk. The original recording is warm, motion-blurred and shot from the road. It supports the material identification and relative tones. It cannot serve as a calibrated color target.

## Comparing the views

| Previous remaster | Updated Rockport |
|---|---|
| [![Green ground before](frames/yard-before.png)](frames/yard-before.png) | [![Compacted ground after](frames/yard-final.png)](frames/yard-final.png) |
| [![Previous crossing view](frames/reverse-before.png)](frames/reverse-before.png) | [![Updated crossing at 31 km/h](frames/reverse-final.png)](frames/reverse-final.png) |

In the [gallery](index.html), choose **Surface detail** and switch between **Previous remaster** and **2005 diffuse in Rockport**. The latter uses Current mode with the installed game's texture, original UVs and Rockport lighting. Other scenery can change in that mode. Each local pair has a matching view-projection matrix. The PNGs are direct 1080p captures. [Capture settings, matrices and SHA-256 hashes](evidence/captures.json) are included.

**Race approach** faces the same intersection as the [original footage](https://www.youtube.com/watch?v=-LEFTtF2_NQ&t=1108s). The player can be opened alongside the [local view](frames/approach-final.png) using **2005 race footage** when serving the gallery over HTTP. When opening the HTML directly, use the timestamped link. Pause as the car crosses the tracks at about 2:01 on the race timer. The two games use different race progress, camera framing, props and lighting. The native reference is a recording. No retail process was launched for this comparison.

## From the route to the material

At approximately 1,846 m into `gpcore/16_1_0_partial_dday` (59% of the partial route), the yard lies beside the dumpster near Rockport coordinates `(2820.34, 42.87, -592.26)`. The route, scenery placements, renderer captures and two opposing views agree.

- The original `TRACKS/STREAML2RA.BUN` contains `TRN_CP_IT_TERRAIN_A_02_CHOP_R1_R0` (solid `22FA2F42`, file offset `0x184E74D4`, mesh `0x184E75FC`). Disk and scene 1841, placement 2, draw 2 use `SPEC_TRNS_GrungA_LD_GrungA`, 49 triangles, format 1, 60-byte vertices and flags `002A4040`.
- The material references slots `[0, 2, 0, 1, 0]`. All three TPK entries in disk 2500 show the truncated name `TRNS_GRUNGA_LD_GRUNGA_0`. Hashing `TRNS_GRUNGA_LD_GRUNGA_01` and its suffixes identifies the channels independently. Each byte updates `h = 33*h + byte` modulo 2³², starting at `0xFFFFFFFF`.

| 256 × 1024 source | Key | Format | Descriptor / pixels in BUN | Mean RGB bytes |
|---|---|---|---|---|
| Diffuse | `A11B04FB` | DXT3 | `056D1814` / `059DDB00` | 73.68, 67.76, 63.90 |
| `_NORMAL` | `ED2D0063` | DXT1 | `061D1D7C` / `06604D00` | 127.46, 127.48, 236.82 |
| `_SPEC` | `2F0252A5` | DXT1 | `06D41C08` / `06E2D100` | 2.31, 2.35, 2.29 |

Near the bin, +U runs approximately along Rockport +X with a repeat of 7.48 m. +V follows +Z over roughly 26 m. This yields only about 34 × 39 source texels per metre. Vertex 26 maps from native `(2820.6538, 599.7904, 42.76435)` to `(2820.6538, 42.76435, -599.7904)`. Both UVs are `(4.001953, -2.03125)`, color is `804C4C4C` and tangent is `(0.999944, 0.000129, 0.010582, -1)`. For 135 of 147 indexed corners UV1 equals UV0. The others differ by whole wraps (+7 U or −5 V within 1/512). The original coordinates and indexing remain intact.

The neighboring road sheets `4921DE2E` and `DBD32C25` and sidewalk `B7BC8B97` retain their treatments. The 128 × 1024 railway sheet `78FCE082` (`SPEC_TrainTracks`, `TRNS_GRUNGA_LC_GRUNGA_R`) shared the same erroneous green overlay at the crossing in the reverse view. It has a separate response for the rail heads near columns 29 and 98.

## Why it looked green and flat

The sector loader supplies the diffuse sheet, UV0 and vertex colors to the renderer. The 2005 secondary normal and specular sheets are identifiable in the source, but this path does not bind them directly. The old `GRUNGA` name fallback assigned the yard and rails to `soil`. Up close the generic blend mixed in `0.85 × 0.34 = 28.9%` of the yellow-green `Ground037` scan in linear color, bypassing the original tint and baked shadows on that fraction. The low-density diffuse and broad color wash hid fine cracks and produced a soft surface at driving angles.

In the **Surface detail** view the same 300 × 80 patch at pixel (400, 650), measured from the upper left, gives the following 8-bit display values. The last column is the mean absolute horizontal change in luma per pixel using RGB weights 0.2126, 0.7152, 0.0722. It measures local contrast in this frame only.

| Local render | Mean R, G, B | Luma change |
|---|---:|---:|
| [Previous](frames/ground-before.png) | 149.33, 147.77, 107.24 | 1.57 |
| [2005 diffuse in Current mode](frames/ground-source.png) | 83.50, 79.54, 78.05 | 0.75 |
| [Updated](frames/ground-final.png) | 83.33, 78.98, 76.87 | 2.78 |

## Renderer changes

- [Material selection](../../../crates/nfsmw-render/src/environment.rs) uses the two opaque diffuse keys and ground mesh roles. This covers anonymous draw names and the flat North Junction apron. The vertical silo that shares the diffuse, grass, moss, vegetation, road and sidewalk materials retain their existing assignments.
- [Surface shading](../../../crates/nfsmw-render/src/environment.wgsl) preserves the source pigment, baked vertex tint, cracks and paper. It uses the existing 2048² `Gravel025` layer at 1.5 m, with normalized luminance, BC5 normals, occlusion and roughness. The world projection is rotated and slowly varied against the 1024² paving detail. The normal orientation follows the projection. Bright fragments get less grain, and only the rail tops receive a metallic response. Detail fades between 62 and 155 m.
- [Wet shading](../../../crates/nfsmw-render/src/shader.wgsl) uses existing rain exposure, slope and roughness to darken porous fill, soften normals and vary the reflected film. Road puddles stay independent. [Night](frames/night-final.png) uses 16 scene lights. [Heavy rain](frames/wet-final.png) uses full wetness.
- [Sector preparation](../../../crates/nfsmw-render/src/lib.rs) measures distance to nearby paving in 3D, using a temporary spatial index. Opaque render vertex alpha carries the distance, and the shader restores full coverage. The curb blend is interpolated within the existing triangles. It can vary at sector boundaries where only one sector contains the paving. [An edge check](evidence/paving-check.json) flagged 29 of 595 shared positions with a difference above 0.1 m near paving, none on placement 1841/2. The check measures a risk of tint discontinuity. It cannot establish whether a seam is visible.

## Scope and runtime checks

The [before and after survey](evidence/coverage.json) compared 133,415 imported draws from 605 sectors and 946 scenes. Only the treatment column changed on the [378 listed draws](evidence/draws.csv). The other 133,037 assignments and the atlas inventory matched. Terrain positions, triangle indices, collision data, vehicle physics and source archives were left unchanged.

| Material | Draws | Sectors | Triangles |
|---|---:|---:|---:|
| Industrial ground | 334 | 85 | 10,237 |
| Rail bed | 44 | 19 | 1,326 |
| Combined, counting shared sectors once | 378 | 93 | 11,563 |

The release capture driver exercised the real streaming, vehicle, camera, HUD and rendering paths with scripted throttle, two 120 Hz physics steps per frame. It crossed the yard and tracks, reaching 104.11 km/h. Speed and camera position matched at logged precision in all 240 frames. All [eight vehicle snapshots](evidence/driving.json) agreed before asynchronous streaming fields, including the same contact and wheel states. No snapshot reported a streaming error. This was a scripted drive. It covered the requested location and crossing.

[Arrival before](evidence/arrival-before.csv) · [Arrival after](evidence/arrival-final.csv) · [Crossing before](evidence/street-before.csv) · [Crossing after](evidence/street-final.csv)

**Performance.** The [paired results](evidence/performance.json) use Vulkan on an RTX 5060 Laptop GPU, 1920 × 1080, Balanced. Each view used two pairs with reversed order, 40 warm-up frames and six seconds of timed offscreen rendering per run. Values are the arithmetic means of the two median GPU timestamps for the `street` checkpoint. This excludes presentation and startup. The small GPU cost is measurable. Frame times on other routes and hardware remain unverified.

| View | Previous GPU ms | Updated GPU ms | Change |
|---|---:|---:|---:|
| Chase camera | 2.268 | 2.321 | +0.053 |
| Dry close-up | 2.069 | 2.157 | +0.088 |
| Wet close-up | 2.660 | 2.718 | +0.059 |

No new texture layers, bindings, material samplers or draw calls were added. Both builds reported 32 compressed 2048² surfaces and 511 MiB in the shared bank. The yard shots had the same 42 streamed sectors, 3,826 streamed meshes, 321,892 visible triangles and 337,158,024 payload bytes. Timed repeats had identical sector sets within each pair. Streamed payload varied by up to 349,532 bytes in either direction. No streaming limits changed.

## Reproduce locally

The installed game root and verified environment library are required. The following PowerShell commands run from the repository root in a fresh shell with `NFS_MW_ROOT` set.

```powershell
cargo build --locked --offline --release -p rockport-runtime --example graphics
$env:ROCKPORT_CAPTURE_QUALITY = 'balanced'
$env:ROCKPORT_CAPTURE_RESOLUTION = '1080p'
$env:ROCKPORT_CAPTURE_HOUR = '15.5'
$env:ROCKPORT_WEATHER_STEP = '0.0166667'
$env:ROCKPORT_CAPTURE_SITE = 'rail-yard'
$env:ROCKPORT_CAPTURE_RAIN = '0'
$env:ROCKPORT_CAPTURE_WETNESS = '0'
target/release/examples/graphics.exe target/yard-check --environment remastered
target/release/examples/graphics.exe target/yard-source --environment current
$env:ROCKPORT_CAPTURE_SITE = 'rail-crossing'
$env:ROCKPORT_DRIVE_FRAMES = '120'
target/release/examples/graphics.exe target/crossing-drive --environment remastered
```

The [capture manifest](evidence/captures.json) lists the other views, including `rail-approach` with `ROCKPORT_RECORDING_FOV=1`. Use `ROCKPORT_CAPTURE_VIEW` for the close-up and `ROCKPORT_GRAPHICS_BENCH=1` for timing. Previous frames came from a build taken before the shader changes. Current mode is the source-texture comparison.

Release builds of `rockport-game`, `nfsmw-drive` and the graphics example succeeded. The renderer suite passed 194 tests including the normally ignored tests. The graphics example passed its one test.

## REA evidence

REA inspected the installed executable and the original archive. The repository's world mesh, TPK and scenery decoders resolved the actual draw slots, pixel data and UVs. The executable evidence establishes that the original effect has normal and specular texture inputs. It does not prove which effect permutation a retail frame selected.

- `speed.exe` SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. PE resource `IDI_WORLDNORMALMAP_FX` begins at byte 5,454,752 and spans 55,128 bytes. REA `ev_383b429e1b4d5973a6b2d4dfc03b8bb514f249444de525e04856a37f94edb92c`.
- Ghidra found `fx\worldnormalmap.efx` at `0x8AE728`, `NormalMapTexture` at `0x8AEE4C` and `SPECULARMAPTEXTURE` at `0x8AED14`. Effect bytes at `0x9ED65C` confirm the parameters. REA `ev_703321a201f7666f293f7b4871e92e2ec7c5896c7edfc64ab937f26d9455725e` and `ev_99f6a01d5b86dfbef31bdcce36090ce337583c1dcae80d36575fa13413314779`.
- `STREAML2RA.BUN` SHA-256 `0fb369d58b681568897188752bc47df5d93a193317996af377f13c7df5ad806b`. The diffuse descriptor starts at `0x056D1814`. REA `ev_a85f2a91ca76e967c413207f3a8620a292824d5f863f63e8b1f244952d3f8282`.
