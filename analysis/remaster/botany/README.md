# Rockport in autumn · Branches and roadside structures

[Compare ten matched views](index.html) · [Explore the 100 placements](evidence/rebuilt.tsv) · [Inspect 605 sectors](evidence/geometry.tsv) · [See the driving view](driving.png)

![College trees with new fork tips and individually modelled leaves](updated/campus.png)

Start with [College canopy](index.html#campus) and drag the divider across the lower fork. Look under the [large maple](index.html#branches) for the branching wood, then compare the [cedar](index.html#cedar) with its previous layers. The [tire shop](index.html#awning), [beach entrance](index.html#gate) and [greenhouses](index.html#glass) show 11 of the final 100 placements. Both sides use the remastered environment with the same camera, car pose, lighting, loaded sectors, material pack and graphics settings.

## Close vegetation

The [forest builder](../../../crates/nfsmw-render/src/forest.rs) finds tree groups before the renderer combines scenery for streaming. It fits ordinary crowns to the existing trunks, finds supporting limbs for the spreading maples and fits smaller shoots to the open end rings on forked college trees. Reconstructed tree lines use each stem as an anchor. The render copy keeps the original pose and visibility bindings on movable trees.

The audit found **68,851 crown and branch groups** on 12,155 foliage draws in 478 sectors. The counts include all 35,533 stems from the previous tree-line pass, 417 groups with moving owners and 279 bare groups. A spreading maple can contribute many groups. The counts measure the crown geometry available to the renderer.

| Shared shape family | Groups | Full-detail geometry per leafy group |
| --- | ---: | --- |
| Maple and related broadleaf | 24,988 | 7,680 folded leaves with lobed edges |
| Poplar and birch | 28,662 | 7,680 narrower folded leaves |
| Conifers | 15,201 | 33,792 separate tapered needles |

The [mesh generator](../../../crates/nfsmw-render/src/botany.rs) makes two variations at two densities for each family. Bare branches reuse the wood indices. The [GPU renderer](../../../crates/nfsmw-render/src/forest/gpu.rs) shares the templates between sectors. The [leaf shader](../../../crates/nfsmw-render/src/forest.wgsl) adds transmitted light, veins, color variation along shoots, bark relief, sway and tip flutter. Sunlight casts the lower-density geometry into the local shadow map.

Full detail extends up to 16 metres from the crown bounds, or 32 metres for tall conifers. Smaller groups switch to simpler individual blades sooner. The renderer blends back to the previous layered foliage by 46 metres for ordinary crowns and 146 metres for tall conifers. Reflections and cached distant shadows use the cheaper foliage. The original trunks, some painted scenery details and distant clusters remain visible. Fine edges and the change in density can show at transition distances. Ground plants keep their separate rendering paths.

## Remaining structures

The [previous audit](../shells/evidence/remaining.tsv) listed 100 placements across 46 sectors. They use **39 distinct solid models**. The [new pass](../../../crates/nfsmw-render/src/remaining.rs) fits geometry to the source draws and adds **79,257 vertices and 148,684 triangles**. All 3,679 building-tagged placements across 405 sectors now have a recorded geometry change. This metric includes separate pieces of larger structures and repeated instances. Original surfaces and portions of shells remain in use.

| Placements | Work |
| ---: | --- |
| 42 | Movable and breakable structures, including awnings, columns, windows, sign supports and greenhouse frames |
| 14 | Beach gate frames and braces |
| 12 | Trellis assemblies |
| 10 | Railway bridge members |
| 8 | Prison interior fittings |
| 7 | Signs and mounting hardware |
| 4 | Scaffold bases |
| 2 | Condo reflection geometry |
| 1 | Stadium tunnel trim |

The [fittings](../../../crates/nfsmw-render/src/remaining/fittings.rs) inherit the scene and material of the parent draw. The 35 breakable and seven movable draws retain their pose tags. The greenhouse panes now show fogged glass and shaded plant beds in place of the repeated room image. The round donut signs use a smoother curved mesh. These changes affect rendered scenery only. The original game files, physics, road surfaces, vehicle assets and driving effects stay untouched by this pass.

## Verification

[Stationary timings](evidence/benchmarks.csv) · [Moving approach](evidence/drive.csv) · [Streaming checkpoints](evidence/streaming.csv) · [Capture metadata](updated.json)

Free Roam automatically loaded the verified 24-layer 2048 px pack. All 1,560 driving ticks and seven vehicle snapshots matched the previous release after removing asynchronous streaming counters. The log recorded no stream errors. Six arrivals and three return visits loaded their expected sectors with zero pending uploads. The largest settled payload in those nine visits was 245.98 MiB against a 512 MiB budget. In the ten gallery views, removing superseded branch meshes reduced streamed payload by 8.67–10.04 MiB. The shared tree library uses additional GPU memory outside the sector budget.

The 20 PNGs are direct renderer captures. The gallery verifies their hashes, projections and sector lists and records the executable hashes. The overlays count geometry submitted for the camera. Individual triangles may be occluded or discarded. The older crown and branch columns in [geometry.tsv](evidence/geometry.tsv) measure the source enhancement stage before replacement. Use the last eight columns for the instanced groups.

### 1080p Balanced on an RTX 5060 Laptop GPU

Each stationary view ran for six seconds after 40 warm-up frames in the optimized offscreen renderer. These samples include frame submission and GPU completion, excluding startup and presentation. The memory column shows the peak sampled dedicated memory for the renderer process.

| View | Average fps | 95th percentile frame time | Peak GPU memory |
| --- | ---: | ---: | ---: |
| College intersection | 99.83 | 12.246 ms | 1,228 MiB |
| Wet sunset | 89.79 | 13.084 ms | 1,228 MiB |
| Highlands | 88.11 | 13.761 ms | 1,164 MiB |
| College canopy | 80.90 | 14.636 ms | 1,228 MiB |
| Maple forks | 93.07 | 13.125 ms | 1,164 MiB |
| Asylum cedars | 82.52 | 13.656 ms | 1,232 MiB |

The three standard stationary scenes ran slower than the [prior pass](../shells/evidence/benchmarks.csv), which averaged 106–113 fps. At the maple camera the renderer submitted 2,262,580 branch and leaf triangles in 48 groups, including 17 at full detail. The 240-frame driving approach matched the previous camera and speed samples, reaching 150.903 km/h. Frame time at the 95th percentile was 12.786 ms. Four frames exceeded 16.67 ms and the slowest took 34.68 ms. These measurements cover the tested routes and cameras only.

The workspace check completed with existing editor warnings. The renderer, asset, runtime and world library suites passed 388 tests, with 140 ignored. The geometry audit checks new triangles, vertices, matching placement identifiers and owner tags. It does not exercise every possible collision with each breakable prop.

## Reproduce

Run in PowerShell 7 from the workspace root with `NFS_MW_ROOT` pointing to the supplied installation. [Free Roam](../../../Run%20Rockport%20Free%20Roam.cmd) uses the installed pack in Auto mode.

```powershell
./tools/install-environment.ps1 -VerifyOnly
cargo build --offline --release -p rockport-runtime -p nfsmw-drive -p rockport-assets --bin nfsmw-drive --example graphics --example environment_geometry
./tools/remaster-botany-audit.ps1
./tools/remaster-botany.ps1 -Mode updated
cargo test --offline -p nfsmw-render -p rockport-assets -p rockport-runtime -p rockport-world --lib
cargo check --offline --workspace --all-targets
```

The [audit script](../../../tools/remaster-botany-audit.ps1) writes a fresh comparison under `target/botany-audit`. The [gallery script](../../../tools/remaster-botany.ps1) uses the published [previous capture data](previous.json) as a baseline. Keep the sibling `shells` directory beside this report because four previous views reference that gallery directly. Recreating the six additional baseline captures requires the archived previous renderer. The published gallery can open offline.
