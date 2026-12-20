# BMW M3 GTR · vehicle rendering comparison

These are engine captures at 1280 × 720. Open either image for full size. All 60 matched pairs had identical camera and projection records, mesh and triangle counts, and matching simulation telemetry for the five poses at each hour. The gallery selects ten pairs. The full local runs are in target/polish-{before,final,night-before,night-final}.

| View | Before | After |
| --- | --- | --- |
| Hood and vent | ![Hood and vent before](before/street-hood.png) | ![Hood and vent after](after/street-hood.png) |
| Left lock | ![Left lock before](before/left-wheel.png) | ![Left lock after](after/left-wheel.png) |
| Right lock | ![Right lock before](before/right-front.png) | ![Right lock after](after/right-front.png) |
| Paint and badges | ![Paint and badges before](before/street-detail.png) | ![Paint and badges after](after/street-detail.png) |
| Headlights | ![Headlights before](night-before/street-front.png) | ![Headlights after](night-after/street-front.png) |
| Running lights | ![Running lights before](night-before/street-rear.png) | ![Running lights after](night-after/street-rear.png) |
| Brake lights | ![Brake lights before](night-before/brake-rear.png) | ![Brake lights after](night-after/brake-rear.png) |
| Acceleration at 102 km/h | ![Acceleration at 102 km/h before](before/speed-hood.png) | ![Acceleration at 102 km/h after](after/speed-hood.png) |
| Braking at 64 km/h | ![Braking at 64 km/h before](before/brake-wheel.png) | ![Braking at 64 km/h after](after/brake-wheel.png) |
| Benchmark camera | ![Benchmark camera before](before/street.png) | ![Benchmark camera after](after/street.png) |

## What changed

- The original 512² composite supplies the stripe boundaries, colors and UV placement. Upload reconstructs the 4096² body atlas with edge-aware filtering. The mip chain has 13 levels computed in linear light. Vehicle sampling uses 8× anisotropy. Balanced and High resolve subpixel edges before the HUD. The new atlas cannot recover artwork absent from the source. Existing badges and visible decals retain their source mapping. The loader still excludes optional DECAL solids. Some fine edges and faint surface marks remain visible up close.
- The 256 × 128 light maps become 1024 × 512 at upload. The projector centers come from reflector geometry ([UVs and poses](after/poses.txt)). Lens Fresnel, reflector shading and localized emission keep amber indicators separate from white projectors and distinguish running lights, brake lights and clear sections. The clear lens uses shader optics because its source is a single texel.
- The hood had no exact duplicate triangles. Two coincident triangles were on the bumper. The part labeled CARBONFIBRE_HOOD was the rear spoiler. At world Z near −2468 m, computing close panel depths in world space lost precision. Main-view projection now works relative to the eye before adding fine local offsets. Shadows and probes retain world transforms. The vehicle anchors the near probe to prevent camera aim from moving reflections on a parked car. No face removal or polygon bias was needed.
- Steering previously pivoted about 157 mm from the center of the widened tread. The shell keeps its existing 1.08 width factor. Wheels and brakes retain original widths and rotate together about the tread midpoint at lateral ±0.7644 m. The body accounts for 24.6 mm of static spring compression calculated from axle loads and the progressive spring law. Live travel and contact height still come from the simulation. Physics, collision and steering inputs are unchanged.

## Validation

The [hood check](hood-check.txt) counts pixels with green below 110 in the central vent patch at x 615–695 and y 303–311 inclusive, then records summed green. The old view had 141 of 729 dark pixels. The new view and all 12 camera steps had 729. The eye moved up to 35 mm horizontally and 24 mm vertically over two probe refreshes. The initial and final PNG hashes matched. This checks one reproducible failure at a fixed location and hour. It does not establish stability throughout Rockport.

The two steering poses mirror 40.5° inner and 28.6° outer lock with 62–63 mm front travel. Other poses include zero travel, acceleration and braking. The installed-asset test checks hub drift below 1 mm. All 147 enabled renderer and runtime library tests and two selected installed-asset tests passed. The drive self-test captured seven checkpoints. The debug MSVC editor initially overflowed the main stack during Play. With an 8 MiB stack reserve for unoptimized MSVC editor builds, the smoke test passed cancellation, Play, Pause, 100 exact steps, Resume and Stop without changing the document. Tests were scripted and did not assess manual controls or audio.

## Stationary benchmark

RTX 5060 Laptop GPU, Vulkan 621.47, Balanced, dev build. Each run measured the parked chase view with HUD for six seconds after residency and 40 warmup frames. GPU timestamps cover rendering. Wall times include CPU work. NVIDIA-SMI samples cover the entire device. The raw readings accompany each set of images.

| Time and build | Frames | GPU mean / median / p95 ms | Wall mean / median / p95 ms | Mean GPU load | Peak used MiB |
| --- | ---: | --- | --- | ---: | ---: |
| 15:30 before | 1241 | 0.781 / 0.781 / 0.792 | 4.836 / 4.488 / 7.424 | 17.1% | 519 |
| 15:30 after | 1283 | 0.824 / 0.824 / 0.836 | 4.676 / 4.590 / 6.119 | 18.3% | 637 |
| 23:00 before | 1202 | 0.779 / 0.691 / 2.252 | 4.992 / 4.732 / 7.363 | 17.3% | 519 |
| 23:00 after | 1623 | 0.723 / 0.721 / 0.735 | 3.698 / 3.666 / 4.868 | 21.1% | 637 |

Median GPU time increased 5.5% by day and 4.3% at night. Peak device memory rose 118 MiB in both samples. The baseline night run had a long tail. Single runs with variable GPU clocks cannot establish a frame-rate improvement. The stationary measurements exclude upload cost and driving through new sectors.

## Repeat locally

Use PowerShell from the repository root with NFS_MW_ROOT set to the local installation. Use fresh output directories. The baseline used the pre-change executable with the matching inspection harness, saved locally as target/polish-before.exe. To use that build, pass its path as the second script argument.

```powershell
cargo build --offline -p rockport-runtime --example graphics
$env:ROCKPORT_INSPECT_CAR = '1'
$env:ROCKPORT_CAPTURE_QUALITY = 'balanced'
$env:ROCKPORT_CAPTURE_HOUR = '15.5'
$env:ROCKPORT_HOOD_SEQUENCE = '1'
& ./tools/graphics-benchmark.ps1 target/recheck-day
$env:ROCKPORT_HOOD_SEQUENCE = $null
$env:ROCKPORT_CAPTURE_HOUR = '23'
& ./tools/graphics-benchmark.ps1 target/recheck-night
$env:ROCKPORT_CAPTURE_HOUR = $null
$env:ROCKPORT_CAPTURE_QUALITY = $null
$env:ROCKPORT_INSPECT_CAR = $null
```
