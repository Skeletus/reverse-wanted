# Rockport ground cover and autumn litter

[Compare seven matched views](index.html) locally. Drag the divider or use the arrow keys. All PNGs are direct engine captures. The baseline includes the earlier [trees and asphalt work](../environment/README.md). The new layer addresses bare grass textures on slopes, flat hedge boundaries, and the lack of ground-level movement around vehicles.

| Before | After |
| --- | --- |
| ![Bank before](before/ridge.png) | ![Bank after](after/ridge.png) |
| ![Hedge before](before/hedge.png) | ![Hedge after](after/hedge.png) |
| ![Asphalt before](before/litter.png) | ![Asphalt after](after/litter.png) |

## Controls and scope

In Rockport Editor, open **Graphics → Vegetation**. Ground cover density and Wind intensity range from 0 to 2 and default to 1. Density 0 hides the added geometry. Wind 0 stops the gusts, while passing cars can still affect nearby plants. Turning off Leaf physics keeps litter on the ground. These are live renderer controls.

* The renderer indexes named grass, lawn, field, pavement, sidewalk and shrub triangles from each sector. It seeds deterministic 8 m patches and uses the original triangle height, slope and footprint. Mixed terrain is classified by material, so small painted bare areas can have grass. Authored trees and hedge cores stay in place. No collision, driving dynamics, camera, HUD or map files are changed by this layer.
* Near grass uses eight curved blades per tuft. Distant grass uses three. Shoots extend from the original bushes and hedge surfaces. Stalks darken at their bases, thin leaves transmit sunlight and rough foliage reflects highlights. Nearby geometry casts sun shadows at Balanced and High quality and participates in the normal and depth passes for ambient occlusion. Narrow blades can still alias. Close views reveal the older hedge texture between shoots.
* The instance buffer holds up to 32,000 entries of 48 bytes each (1.46 MiB). There are at most four main draws and three shadow draws. Quality limits the outer range to 18, 29 or 38 m. Distant tiles and sectors release their plant state. The GPU generates each blade, shoot or curled leaf from a vertex index.
* Vehicle positions and tire bounds come from the visible vehicle meshes. Up to four bodies and sixteen wheels can contribute. Stem recovery and leaf impulses run locally with a capped time step. No forces go back to the vehicles. Only the new shoots yield around the car, and the old hedge continues to sway. Leaves can reset at a surface boundary or upon tile eviction. Live litter suppresses some nearby russet paint on asphalt. Baked leaves remain in other textures.

## Driving and streaming

The 25-frame throttle sequence uses a 150-tick lead-in and six 120 Hz ticks between captures. The [original](before/run-24-vehicle.txt) and [updated](after/run-24-vehicle.txt) vehicles reach 102.763 km/h. Camera and projection records accompany each runtime PNG. The wind and particle clocks use render time, so individual leaves vary between runs.

| Crossing at 68.75 km/h | Crossing at 80.23 km/h |
| --- | --- |
| ![First part of the crossing](interaction/run-12.png) | ![Leaving the verge](interaction/run-22.png) |

The separate sector 160 crossing reached 83.263 km/h. [Frame 12](interaction/run-12-cover.txt) logged 353 bent clumps and 59 moving leaves. [Frame 22](interaction/run-22-cover.txt) logged 574 and 79. These are simulation counts around the camera, including offscreen interaction. Grass and shrubs share the bending test. A drive through a complete hedge was not verified.

The editor camera used eye (588.5, 167.45, −2684), yaw −1.92. The [streaming test](after/coverage.json) moved from 160 to 749 and [returned to 160](interaction/reloaded.png). The scene remained populated after the reload.

The final automated desktop gameplay test ran 1,560 physics ticks plus reset. It exercised acceleration, braking, steering, [handbrake](interaction/05-handbrake.png) and reverse. It recorded [100 moving leaves during acceleration](interaction/02-accelerate-cover.txt) and [16 bent clumps at the handbrake checkpoint](interaction/05-handbrake-cover.txt). The scripted street run produced identical vehicle telemetry at the last frame. All six runtime camera and projection records matched. The renderer passed 54 tests and the world library passed 14 with 10 ignored. The new tests cover deterministic slope seeding, grass and shrub recovery, stronger tire contact than wake impulses, and settling.

At the five moving desktop checkpoints, last-frame CPU render wall time including surface wait and submission ranged from [2.352 ms under acceleration](interaction/02-accelerate-render.txt) to [3.338 ms under braking](interaction/03-brake-render.txt). These isolated samples exclude physics and cannot establish sustained gameplay FPS.

## Renderer performance

Development build with the repository's optimized renderer profile, NVIDIA GeForce RTX 5060 Laptop GPU, Vulkan, driver 621.47, Balanced, 1280 × 720, 15:30. The baseline executable was built before adding ground cover, with the same capture and timing hooks. Both runs use a warm resident scene. The hedge view includes 2,302 near grass tufts, 183 distant tufts, 1,969 shoots and 201 fallen leaves.

| View | Build | FPS | Frame mean / p95 (ms) | CPU encode (ms) | GPU (ms) |
| --- | --- | ---: | ---: | ---: | ---: |
| Street | Before | 119.14 | 8.393 / 12.274 | 5.110 | 0.888 |
| Street | After | 112.29 | 8.905 / 12.299 | 5.427 | 0.978 |
| Hedge | Before | 160.70 | 6.223 / 9.356 | 3.545 | 0.701 |
| Hedge | After | 124.91 | 8.006 / 11.628 | 4.803 | 0.791 |

The street cost was 0.512 ms per frame. The hedge cost was 1.783 ms per frame, a 22% FPS reduction in that close-up. The largest measured increase there was CPU command preparation. For lower-spec machines, reduce ground cover density or select Low quality. Earlier runs varied substantially with host load. These figures are from a consecutive baseline and final run.

Windows GPU Process Memory averaged 588.72 MiB dedicated for both runs ([40 baseline samples](before/gpu-memory.csv), [39 updated samples](after/gpu-memory.csv)). Both peaked at 588.73 MiB. These counters report process allocations and vary with allocator reuse. The matching readings do not imply zero memory cost.

Each camera ran for six seconds after 40 warm-up frames. CPU wall time covers preparation and encoding through the draw call. GPU timestamps bracket rendering. Frame latency includes submission and waiting for GPU completion. The captures, streaming, vehicle simulation and window presentation are outside the timed interval. The FPS values describe this synchronous offscreen benchmark. Actual desktop driving was exercised separately.

## Repeating the checks

From the workspace root in PowerShell with the installed game configured, use a fresh output directory for each run.

```powershell
cargo test --offline -p nfsmw-render -p rockport-world --lib
cargo build --offline -p rockport-editor -p nfsmw-drive
cargo build --offline -p rockport-runtime --example graphics
$env:ROCKPORT_CAPTURE_HOUR = '15.5'
$env:ROCKPORT_INSPECT_GROUND = '1'
./tools/environment-memory.ps1 -OutputDir target/cover-check
Remove-Item Env:ROCKPORT_INSPECT_GROUND
$env:ROCKPORT_COVER_DRIVE = '1'
./target/debug/examples/graphics.exe target/cover-drive
$env:ROCKPORT_CAPTURE_SITE = 'crossing'
./target/debug/examples/graphics.exe target/cover-crossing
./target/debug/nfsmw-drive.exe --rockport --self-test --no-audio --capture-dir target/cover-desktop
./target/debug/rockport-editor.exe --tunnel-capture target/cover-editor --capture-sector 160 --capture-away-sector 749 --capture-eye 588.5 167.45 -2684 --capture-yaw -1.92
```

The editor's existing sector capture command accepts a free camera position. Its name reflects the original tunnel test. The comparison files in this folder preserve the pre-change captures.
