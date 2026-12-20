# Rockport environment pass

[Open the comparison slider](index.html) locally to inspect eight matched views. The PNGs are direct engine captures. Each view has a camera record, draw counts and streaming report in [before](before) and [after](after). Select the intermediate versions on Canopy, Grove and Asphalt to inspect individual changes.

| Before | After |
| --- | --- |
| ![Grove before](before/grove.png) | ![Grove after](after/grove.png) |
| ![Road before](before/lane.png) | ![Road after](after/lane.png) |
| ![Driving before](before/speed.png) | ![Driving after](after/speed.png) |

## What changed

The sampled College fall tree has 32 crown triangles, a 128² leaf atlas spanning cards over 12 m wide and a 64×128 trunk map. Japanese maple trunks in the Highlands went as low as 32×64. The main pass accepted alpha from 0.025, versus 0.40 in probes and 0.42 for shadows. Single-level textures produced dark outlines, oversized blocks and unstable distant detail. Road rendering reused aligned 256² noise at three scales and applied it to some non-road surfaces.

- **Foliage.** Reconstruct sparse 128² masks as seeded, tapered blades at 512² and refine 256² sprays at twice their original size. Retain larger backdrop textures. Extend edge color, filter in linear light with alpha weights and preserve cutout area in the mip chain. Use a common 0.42 cutoff for leaves across all passes.
- **Volume.** Add angled clusters inside individual crowns using original UVs and species textures. Extra clusters and wind fade with distance over the 30–72 m range, leaving original geometry at long range. Offset tips by a few centimetres. The camera, shadows and reflections share the same phase. The street capture submits 122,540 triangles versus 121,008, with 819 visible draws in both.
- **Light and bark.** Use vertex color variations, wrapped diffuse and warm backlighting to approximate light scattered through thin leaves. Bark receives a shared procedural 512² tangent-space relief and fibre map. The original models and textures still determine the branch layout and palette.
- **Paving.** One periodic 1024² linear RGBA map packs aggregate albedo, two normal components and weathering/roughness. Filter and blend rotated world-space samples. Restrict tire wear to lane-strip UV layouts and vary roughness through repairs, dust and cracks. Preserve native marking positions and worn edges. The [first road pass](stages/combined.png) made wheel paths too shiny. The final shader limits dry polishing. That intermediate run loaded 25 sectors, which exposed a discrepancy in source memory accounting. Source residency is again independent of render material variants.
- **Memory.** The first foliage build averaged 803.4 MiB dedicated memory with separate uploads per sector. The final build shares identical filtered GPU textures across resident sectors, releases views on last eviction and caps recently generated worker mip chains at 20 MiB per thread. The same street view now accounts for 264.4 MiB of streamed GPU payload versus 359.5 MiB before, excluding driver overhead.

## Measurements

NVIDIA GeForce RTX 5060 Laptop GPU, Vulkan driver 621.47. Development profile, 1280×720 Balanced, fixed 15:30. Each run used 40 warm-up frames then six seconds of synchronized offscreen drawing with GPU timestamps. Startup, streaming, presentation and image export are outside the timed loop. Windows GPU Process Memory counters were sampled every 250 ms for the renderer PID. Memory columns give means during the timed interval. Each pair used identical camera and projection records and 26 identical resident sector IDs.

| Build | Frames | FPS | Mean ms | P95 ms | GPU mean ms | Dedicated MiB | Shared MiB | Initial streaming s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Before 1 | 919 | 153.11 | 6.531 | 9.481 | 0.967 | 644.34 | 196.05 | 2.327 |
| After 1 | 952 | 158.64 | 6.304 | 9.457 | 0.950 | 584.96 | 191.59 | 2.691 |
| After 2 | 1133 | 188.84 | 5.295 | 7.367 | 0.939 | 582.96 | 193.78 | 2.655 |
| Before 2 | 1064 | 177.23 | 5.642 | 8.276 | 0.960 | 650.34 | 189.69 | 2.201 |

The two-run averages suggest similar steady-state GPU cost, about 63 MiB less dedicated memory and 0.41 s longer to prepare the initial streamed view. Run-to-run FPS variation exceeds the difference in average FPS. These short tests cannot establish an interactive FPS gain or sustained streaming performance.

## Visual checks

The following are descriptive pixel measurements from the PNGs. Every second pixel was sampled horizontally and vertically within each rectangle, measured from the top left. Luma uses 0.2126 R + 0.7152 G + 0.0722 B on 8-bit display values. Local contrast is the mean absolute luma difference to the adjacent row below.

| Region (x, y, width, height) | Metric | Before | After |
| --- | --- | ---: | ---: |
| Canopy (310, 120, 480, 340) | Samples below luma 20 | 74.89% | 8.57% |
| Canopy | Samples above luma 245 | 0% | 0% |
| Lane, close (540, 270, 140, 120) | Local contrast | 4.94 | 5.87 |
| Lane, distant (610, 50, 150, 80) | Local contrast | 3.58 | 2.46 |

The close crop shows more aggregate detail and the far crop less high-frequency contrast. These metrics do not measure temporal aliasing or establish photorealism. Some original leaf planes remain apparent close up. Wind phase varies between captures. The 17:18 driving checkpoints used the same simulation inputs. At 102.473 km/h the vehicle telemetry files were byte-identical. Camera matrices and sector lists matched for all eight final pairs. The [editor lifecycle test](editor-smoke.txt) passed. Additional Highlands and Highway 4 streaming captures succeeded.

## Reproduce

Set `NFS_MW_ROOT` to the installed game folder. Use a fresh directory for each run. The memory script needs access to Windows GPU performance counters.

```powershell
cargo build --offline -p rockport-runtime --example graphics
$env:ROCKPORT_CAPTURE_HOUR = '15.5'
$env:ROCKPORT_CAPTURE_QUALITY = 'balanced'
$env:ROCKPORT_INSPECT_ENVIRONMENT = '1'
./tools/environment-memory.ps1 -OutputDir target/environment-day
$env:ROCKPORT_INSPECT_ENVIRONMENT = $null
$env:ROCKPORT_CAPTURE_HOUR = '17.3'
$env:ROCKPORT_INSPECT_CAR = '1'
target/debug/examples/graphics.exe target/environment-drive
```

The pre-change executable was saved locally as `target/env-test/original.exe` before the material edits. Pass it via `-Executable` to repeat the baseline on this machine. All original game files are read-only inputs.
