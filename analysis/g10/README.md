# Rockport G10 | Environment and architecture

[Open the local comparison](index.html) and drag the divider. The first 13 pairs show the renderer before and after this pass. Shop lighting compares afternoon and night on the new build. All images are direct engine captures. Editor views use sector 141 for the storefronts, 144 for the house, 474 for industrial siding and 256 for the arched facade. Acceleration and Steering come from the running desktop game with the HUD.

## What the audit found

The [sector survey](../../crates/rockport-assets/examples/environment_inventory.rs) loaded all 605 streamable sectors from the installed map and inspected 135,371 original draws, excluding the global sky and aircraft. Of 14,107 building draws, 14,102 used textures with at most 65,536 texels. A draw called `brick` can use an awning, tile or concrete texture. Some `glassreflect` sheets contain whole brick buildings. The previous opacity conversion discarded their pane masks.

* [Material counts](materials.tsv) summarize the actual renderer classifications before batching. The architectural finishes cover 45,675 draws across 525 sectors including walls and exterior hardware. The 4,491 masked draws use 261 distinct tagged atlases. The majority of the remaining base draws are unrelated scenery. Counts include repeated objects and overlapping representations.
* [Paving audit](paving.tsv) lists the 107 combinations of draw, primary atlas, dimensions and paving role across 420 sectors. The 9,157 draws include 5,190 asphalt, 2,758 concrete and 1,209 marked surfaces. The surface area column sums triangle area, including overlaps. Mixed sand, gravel and grass transitions keep their authored imagery.

## Implementation

The sector loader forwards the primary atlas name and keeps the reflectivity channel for masked format-5 buildings. Glazing remains opaque in the depth, shadow and probe passes. The renderer keeps the original opaque texture identity for world residency calculations. The installed game files, world geometry used for picking and collision, camera, traffic, vegetation and vehicle shaders retain their original roles.

* [World materials](../../crates/nfsmw-render/src/architecture.rs) select finishes using the original draw and atlas. [Two procedural 1024² maps](../../crates/nfsmw-render/src/architecture_maps.rs) pack tileable fields into linear channels and use 10.67 MiB with mip chains. [The shader](../../crates/nfsmw-render/src/architecture.wgsl) reconstructs normals, roughness and color variation in metric coordinates and fades fine detail between 22 and 74 m. It uses the existing shadow, probe and direct lights. Store displays use a recessed view of the original art, procedural lighting and material masks. They have no navigable interior.
* [Window ledges](../../crates/nfsmw-render/src/window_trim.rs) use 11 measured atlas layouts. The renderer clips ledges to the existing window UVs, emits beveled sections into the same material batches and retracts them between 56 and 88 m. Other buildings use material detail. Four common mixed sheets receive additional trim, door or awning reconstruction.
* [Road material](../../crates/nfsmw-render/src/road.rs) packs aggregate reflectance, relief and fissures in one shared 1024² texture. World-space samples separate broad wear from gravel. The road shader keeps original markings and static leaf flecks. Dry pavement and concrete have no metallic or coat component. The wetness setting still adds a water film. Source textures use linear-light mip filtering and anisotropic sampling. Sectors reuse matching GPU views until eviction.

## Validation and limitations

[Editor cameras](checks/ed-cameras.json) and [runtime cameras](checks/runtime-cameras.json) record the matched views. Each editor capture visited sector 160 between visits to the target. All four returned to the same view-projection matrix without failed loads or document edits. One early development capture stalled and was stopped after its timeout. Subsequent runs finished. The final asset scan covered the map. Visual inspection sampled these sites and lighting conditions. Untagged materials, old signage, some stretched trim and baked shadows can still show the original texture resolution.

The four Rust library suites passed 214 tests and skipped 115 opt-in tests by default. Six of the opt-in tests passed against the installed sector and ground data. In the desktop self-test, all 1,560 input and vehicle records and all seven snapshots including reset matched the previous build after excluding asynchronous residency fields. Both [gameplay camera pairs](checks/gameplay-cameras.json) have identical projections and loaded sector IDs.

During development, the accelerated test advanced four ticks per frame and once reached the first hill before sector 169 had uploaded. The sector worker now keeps separate bounded CPU caches for canopy cutouts (20 MiB) and solid materials (16 MiB) and averages solid 2×2 footprints directly in linear light. A test verifies identical color and mask bytes against the general filter. The rerun had all six baseline sectors uploaded at the three-second checkpoint. The original streaming priorities and limits still apply.

In a separate [wall-clock desktop run](checks/drive.csv) with scripted controls, the final build recorded 1,600 frames, 2,057 physics ticks, 28 loads and two evictions with zero streaming errors. It reached 13 resident sectors at three seconds and all 26 requested sectors by eight seconds. The 1,599 frame intervals averaged 10.72 ms (93.26 FPS), with 14.24 ms at p95 and a 91.94 ms worst interval. This includes presentation, telemetry and streaming. It is one route with audio off. The worst interval was between the third and fourth frames. The profiler recorded 82.71 ms in graphics submission in that frame. After the first 40 frames the longest interval was 17.44 ms.

## Performance

| View | Build | Frames | FPS | Frame ms | p95 ms | CPU ms | GPU ms | Dedicated MiB | Streamed MiB | Ready ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Day | Before | 699 | 116.43 | 8.589 | 12.028 | 5.255 | 0.943 | 554.70 | 242.43 | 3780 |
| Day | G10 | 720 | 119.98 | 8.335 | 11.289 | 5.019 | 1.162 | 553.21 | 198.18 | 3439 |
| Dusk | Before | 703 | 117.14 | 8.537 | 15.171 | 4.575 | 1.228 | 547.20 | 242.43 | 2749 |
| Dusk | G10 | 623 | 103.71 | 9.642 | 13.616 | 5.690 | 1.408 | 560.70 | 198.18 | 3112 |
| Night | Before | 752 | 125.21 | 7.987 | 11.210 | 4.557 | 0.990 | 554.95 | 242.43 | 3936 |
| Night | G10 | 854 | 142.25 | 7.030 | 9.976 | 3.978 | 1.102 | 556.95 | 198.18 | 3136 |
| Tunnel | Before | 971 | 161.71 | 6.184 | 8.540 | 3.562 | 0.841 | 454.70 | 133.79 | 1852 |
| Tunnel | G10 | 979 | 163.08 | 6.132 | 8.341 | 3.506 | 1.024 | 464.51 | 127.75 | 1745 |

[Download measurements](benchmarks.csv). Ready time covers the initial scene load separately. Day, dusk and night timings use the same stationary street camera with the car. The viewer also includes closer inspection angles captured outside the timed interval.

Measurements use the same NVIDIA GeForce RTX 5060 Laptop GPU with Vulkan, Balanced quality, 1280 × 720. Each run waits 40 warm-up frames and measures six seconds of synchronous offscreen draws at a fixed pose. CPU time measures draw encoding. GPU timestamps cover drawing. Frame time includes submission and waiting for GPU completion, excluding presentation, PNG output and initial streaming. Dedicated memory comes from Windows GPU process counters sampled during that interval. The streamed payload counts shared images once and excludes driver allocations. These short runs vary with clock speed and CPU scheduling. They do not measure sustained driving FPS.

GPU drawing took an additional 0.112–0.219 ms per frame in the four matched views. Dusk was the slowest case, falling from 117.14 to 103.71 FPS. Its CPU encoding time also rose by 1.115 ms. The higher FPS at other times accompanied shorter CPU times. The benchmark supports a modest increase in GPU cost. More runs would be needed to establish a change in sustained throughput.

Mean dedicated GPU memory changed by −1.49 to +13.50 MiB. Reusing resident textures reduced the reported street payload from 242.43 to 198.18 MiB across the same 26 sectors. The CPU worker caches are separate from those GPU figures.

## Reproduction

With `NFS_MW_ROOT` set to the installed game directory, run from the workspace root. Use a fresh output directory each time. Other measured hours were 17.65 and 21. For the tunnel set `ROCKPORT_CAPTURE_SITE` to `highway4` at 15.5. The final command captures a 13-second desktop drive and reset. Editor coordinates and yaw in radians follow below.

```powershell
cargo run --offline -p rockport-assets --example environment_inventory
cargo build --offline -p rockport-runtime --example graphics
cargo build --offline -p rockport-editor -p nfsmw-drive
$env:ROCKPORT_INSPECT_ENVIRONMENT = '1'
$env:ROCKPORT_CAPTURE_HOUR = '15.5'
./tools/environment-memory.ps1 -OutputDir target/g10-street
.\target\debug\rockport-editor.exe --tunnel-capture target/g10-shop --capture-sector 141 --capture-away-sector 160 --capture-eye 323 174.5 -2555.1 --capture-yaw 1.49
.\target\debug\nfsmw-drive.exe --rockport --self-test --no-audio --capture-dir target/g10-drive
```

| Sector | Eye X, Y, Z | Yaw |
|---|---|---:|
| 141 | 323, 174.5, -2555.1 | 1.49 |
| 144 | 906, 158.2, -2619 | 0.66 |
| 474 | 2074, 140, -678 | 0.22 |
| 256 | 2260, 107, 29.8 | 2.58 |
