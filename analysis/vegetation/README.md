# Rockport vegetation reconstruction

[Open the comparison viewer](index.html) in a local browser. Drag the divider to inspect ten direct engine captures. The baseline is the previous ground-cover build with moving litter and extra hedge shoots.

| Previous build | Reconstructed vegetation |
| --- | --- |
| ![Hedge before](before/curve.png) | ![Hedge after](after/curve.png) |
| ![Bank before](before/bank.png) | ![Bank after](after/bank.png) |
| ![Shrubs before](before/shrubs.png) | ![Shrubs after](after/shrubs.png) |

## What changed

The previous implementation sampled the surface of the original hedge boxes. That left visible straight edges and blurry material between the new shoots. Grass was sparse on close slopes. The renderer also spawned moving litter and suppressed some original flecks in the road atlas.

* The [procedural asset library](../../crates/nfsmw-render/src/plant_library.rs) builds a shared vertex buffer with six models. Near tufts have 24 tapered blades with three segments. The next levels have 11 and five blades. Near shrubs use 48 branches, tapered woody stems, folded leaves and internal sprays. Lower levels use 26 and nine branches with masked foliage. The sun pass samples the same silhouettes as the main pass. The farthest level omits shadow casting.
* Two mipmapped 1024 × 1024 maps supply tangent slopes, pigmentation, turf roughness and cutout coverage. The [shaders](../../crates/nfsmw-render/src/ground_cover.wgsl) combine these channels with procedural color, roughness, root shading, transmitted sunlight and wind. The turf shader preserves static leaf colors and authored shade. The source assets on disk are unchanged.
* [Placement](../../crates/nfsmw-render/src/ground_cover.rs) follows authored hedge bends, grades, grouped bush footprints and grass card roots. The sector worker indexes terrain triangles before batching. Nearby 8 m tiles seed deterministically on the actual slope. Individual plant instances use distance and camera culling with a shared 40,000-instance limit. Ground cover reaches 19, 32 or 45 m depending on quality. Authored bushes have longer draw distances.
* Old static cards and boxes are excluded from the render batch. Original prop slots retain visibility and pose updates with zero rendered indices. Masonry, curbs, terrain triangles, navigation, vehicle physics, camera controls and HUD behavior are preserved. Scripted editor captures explicitly restore the requested view each frame and log their projection.
* Road and sidewalk litter, aerodynamic and tire impulses, settling, the extra leaf draw, the leaf physics control and the separate prop leaf effect have been removed. The engine discards incoming legacy leaf-effect events. Tree, shrub and grass wind remains. The density control affects added terrain grass. The authored replacement plants remain visible at zero density.

## Coverage

The [asset survey](plant-census.csv) found the following candidate draws by original name and material. One draw can contain several plants, and a sector can appear in multiple rows.

| Family | Draws | Sectors |
| --- | ---: | ---: |
| Bush | 1,569 | 203 |
| Hedge | 1,152 | 119 |
| Grass cards | 386 | 137 |
| Turf | 4,562 | 393 |
| Total | 7,669 | 448 distinct |

This is a name-based inventory. Surface slope, visibility, distance and the instance budget also determine what is drawn. The five editor views below were visually inspected. The first and reloaded view matrices match in the updated build. Original captures record the eye position but predate projection logging. The same yaw arguments were supplied to both versions.

| Editor view | Sector | Eye (x, y, z) | Yaw in radians |
| --- | ---: | --- | ---: |
| Curved hedge | 144 | 879, 153.6, −2658 | 1.39 |
| Grass bank | 160 | 588.5, 167.45, −2684 | −1.92 |
| Roadside shrubs | 444 | 2070, 91.2, −177 | 0.28 |
| Forest | 749 | 1539.8, 216, −4432.8 | −0.23 |
| Flowering group | 849 | 358, 185.6, −2907.3 | 0.46 |

In the 25-frame grass crossing, all 25 camera and projection records matched and all 25 vehicle telemetry files matched byte for byte. [Frame 12](after/run-12.png) shows 68.748 km/h and [265 bending clumps](after/run-12-cover.txt). The final frame reached 83.263 km/h. The separate desktop gameplay self-test completed 1,560 physics ticks and reset. The renderer, runtime and asset library tests passed 192 checks, with 105 ignored. The installed-asset test for the remaining spark emitters also passed when run explicitly.

The library recreates plant families through procedural geometry. It does not identify every real species. Some patterns repeat at close range, distant crowns simplify to masked sprays, and mixed grass and rock surfaces can have uneven coverage. The tests sampled five editor sectors and driving views. They do not establish scene-by-scene parity with a commercial game.

## Performance

NVIDIA GeForce RTX 5060 Laptop GPU, Vulkan driver 621.47, 1280 × 720, Balanced, 15:30. Both development builds used the same renderer profile, 40 warm-up frames and six seconds of timed rendering per view. CPU values cover draw preparation and encoding. GPU times use hardware timestamps. Frame time includes submission and waiting for the GPU. This is a synchronous offscreen renderer benchmark. Simulation, streaming, presentation and PNG capture are outside the timed interval.

| View | Build | FPS | Frame mean / p95 (ms) | CPU encode (ms) | GPU (ms) |
| --- | --- | ---: | ---: | ---: | ---: |
| Street | Before | 118.05 | 8.471 / 11.025 | 5.066 | 0.924 |
| Street | After | 116.61 | 8.576 / 11.899 | 5.010 | 0.927 |
| Hedge | Before | 141.50 | 7.067 / 9.323 | 4.066 | 0.816 |
| Hedge | After | 139.80 | 7.153 / 9.441 | 3.703 | 1.142 |

The hedge took 0.326 ms more GPU time, while CPU encoding fell by 0.363 ms. Total mean frame time rose by 0.086 ms on the hedge and 0.105 ms on the street. Windows GPU Process Memory averaged [577.47 MiB before](before/gpu-memory.csv) and [545.46 MiB after](after/gpu-memory.csv) over 40 samples each. The number of resident mesh draws fell from 3,327 to 3,278. Process allocations vary between runs, so the observed memory change is not a guaranteed saving. Both timing differences are small relative to the frame-to-frame variation.

## Reproduction

Run in PowerShell from the repository with the installed map configured in `NFS_MW_ROOT`. Use fresh output paths. The two builds used the same capture harness. The old build's PNGs and timing files are retained in [before](before).

```powershell
cargo test --offline -p nfsmw-render -p rockport-assets -p rockport-runtime --lib
cargo build --offline -p rockport-editor -p nfsmw-drive
cargo build --offline -p rockport-runtime --example graphics
cargo run --offline -p rockport-assets --example vegetation_inventory > target/vegetation-inventory.txt
$env:ROCKPORT_CAPTURE_HOUR='15.5'
$env:ROCKPORT_INSPECT_GROUND='1'
./tools/environment-memory.ps1 -OutputDir target/plant-bench
Remove-Item Env:ROCKPORT_INSPECT_GROUND
$env:ROCKPORT_CAPTURE_SITE='crossing'
$env:ROCKPORT_COVER_DRIVE='1'
./target/debug/examples/graphics.exe target/plant-drive
./target/debug/nfsmw-drive.exe --rockport --self-test --no-audio --capture-dir target/plant-play
./target/debug/rockport-editor.exe --tunnel-capture target/plant-curve --capture-sector 144 --capture-away-sector 160 --capture-eye 879 153.6 -2658 --capture-yaw 1.39
```

The existing sector capture command accepts any eye and yaw. For the other editor views, substitute the table values and use sector 160 for the intermediate relocation, or 749 when starting in 160.
