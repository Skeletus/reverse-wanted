# Rockport · Roadside shrubs

[Compare four views](index.html) · [Sector inventory](sectors.csv) · [Timings](benchmarks.csv) · [Capture records](captures.txt) · [GPU memory samples](gpu-memory.csv)

On Asylum Road, the original renderer grouped triangles from bushes roughly 100 m apart, then filled the space between them with repeated crowns. The replacement recovers the separate plants from the packed geometry. The [before](before/signs.png) and [after](after/signs.png) views show the hillside beside the North Bay and Dunwich Village signs. The camera approximates the supplied screenshot. Both captures use the same camera matrix, vehicle pose and resident sectors.

## Shape, scale and clearance

- Large planting areas contain groups of rooted shrubs with shorter plants at the edges. Each crown has a branching skeleton with uneven forks, angled sprays and smaller folded leaves. The variation in shoot direction, height, leaf roll and color is stable when a sector reloads.
- The close mesh carries individual blades and twigs. Two new branching masks share the existing foliage atlas for the sprays and distance meshes. The renderer keeps its instancing, three distance bands, wind, lighting and near and middle shadow passes.
- At sector upload, the renderer checks nearby pavement triangles at the planting elevation, including those in adjacent resident sectors. It shrinks crowns or removes stems that have no room for the 0.43 m road margin. Hedges over generic parking fill keep their raised planters. Nearby sign panels limit growth to 0.65 m below the panel within 2.4 m horizontally. Gameplay, road meshes and collision surfaces are unchanged.
- The [map inventory](sectors.csv) ran the placement code with all **605** sectors and their boundary checks. All **265** sectors containing shrub assets retained foliage. Across 1,569 bush draws and 1,152 hedge draws, the audit counted 91,026 crown placements. The largest measured width was 3.25 m and the tallest crown was 4.75 m. The totals span the map. Runtime streaming and culling select a subset.
- The inventory checks placement and dimensions. It cannot establish visibility of every sign from every lane. The clearance rules depend on the original material and object names, road elevations and loaded neighbors.

## Measurements

The reference executable includes G10.2 terrain. Only the shrub changes separate the two renderer versions in these comparisons. The table uses full-scene GPU and frame means and average dedicated memory for the process. Shrub counts cover the main view. The near, middle and far meshes changed from **3,264 / 312 / 36** to **3,126 / 300 / 36** triangles per instance. Shadow redraws are excluded from the triangle column.

| View | Shrub instances | Shrub triangles | GPU ms | Frame ms | Dedicated MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| Asylum Road · [before](before/signs.png) / [after](after/signs.png) | 1,486 → 342 | 57,360 → 12,312 | 1.021 → 0.881 | 8.602 → 8.183 | 589.08 → 589.08 |
| Rocky verge · [before](before/roadside.png) / [after](after/roadside.png) | 174 → 109 | 68,952 → 14,778 | 1.550 → 1.425 | 9.547 → 9.296 | 557.01 → 560.76 |
| Hedge · [before](before/hedge.png) / [after](after/hedge.png) | 276 → 265 | 87,408 → 80,610 | 1.211 → 1.118 | 7.808 → 7.857 | 557.01 → 557.01 |
| Flowering shrubs · [before](before/garden.png) / [after](after/garden.png) | 272 → 225 | 130,224 → 34,668 | 1.274 → 1.065 | 6.968 → 6.848 | 560.76 → 560.76 |

Windows, RTX 5060 Laptop GPU, driver 621.47, Vulkan, Cargo dev profile, Balanced, 1280 × 720, 15:30. Each measurement followed 40 warmup frames and ran for six seconds. GPU timestamps bracket the draw. Offscreen frame time includes CPU encoding, submission and waiting for GPU completion. It excludes presentation, initial streaming, image export and live driving. Frame times at the hedge rose by 0.049 ms on average. Dedicated GPU memory rose by 3.75 MiB at the rocky verge.

The [initial pairs](initial-pairs.csv) preceded a fix for hedges above asphalt fill. After the fix, [a repeat](repeat.csv) produced the same instance counts in all four views. One Asylum Road run measured **3.431 ms** on the GPU, up from 1.015 ms in the first run. The cause is unresolved. The gallery uses a fresh paired run there and the original baselines with final captures elsewhere. All four pairs passed the camera, vehicle pose and resident sector checks. Treat these as samples from a single machine.

## Reproduce

Use PowerShell with `NFS_MW_ROOT` pointing to the installed data and a fresh output directory. The optional `-Reference` accepts a saved graphics executable from before the shrub changes. Omit that argument for a current-only run. Use `-Locations signs` to repeat just Asylum Road.

```powershell
cargo run --offline -p rockport-assets --example vegetation_inventory -- --shrubs > target/shrubs.csv
cargo build --offline -p rockport-runtime --example graphics
./tools/shrub-benchmark.ps1 -OutputDir target/shrubs-new -Reference target/bush-before.exe
cargo test --offline --lib -p nfsmw-render -p rockport-assets -p rockport-runtime -p rockport-world
cargo check --offline --workspace --all-targets
```

The four library suites passed 235 tests, with 116 ignored. The editor and driving binaries built successfully. The workspace check reported ten existing warnings in the editor.
