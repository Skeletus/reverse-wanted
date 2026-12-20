# Rockport rooftops and autumn forests

[Explore ten matched 1080p views](index.html) · [Inspect all 605 sectors](evidence/geometry.tsv) · [View every stand conversion](evidence/stands.tsv) · [Review unchanged placements](evidence/remaining.tsv)

![Repaired rooftops along the College intersection](updated/roofs.png)

Start with [College rooftops](index.html#roofs) to see two formerly open buildings. Compare the stepped brickwork in [Upper windows](index.html#sashes), the roof profiles at the [waterfront](index.html#dock) and the individual silhouettes in [Mixed woodland](index.html#woods). The captures come from the previous and current optimized builds, with the same original game data, 24-layer material pack, vehicle, camera, light, graphics settings and visible sectors. Both sets use the remastered environment.

## Building geometry

The [sector audit](../../../crates/rockport-assets/examples/environment_geometry.rs) runs the same geometry passes as the renderer before material batching. A placement is a scene and placement ID within a disk sector. One placement can be a group of buildings, a single building or one part of a structure. Each placement counts once in the overall figure even if it has several types of work.

| Measured change | Coverage |
| --- | --- |
| Permanent geometry on building-tagged placements | 3,579 of 3,679 across 402 sectors |
| In-place changes to wall, glazing, roof, scaffold or support meshes | 6,893 draws on 3,358 placements |
| Roof decks, parapets or equipment built on traced footprints | 979 placements |
| Additional roof edges and coping on irregular shapes | 180 placements |
| Distant tower work, separate from building-tagged placements | 79 draws on 14 panorama placements |

The [wall builder](../../../crates/nfsmw-render/src/environment_geometry/shells.rs) finds adjoining triangles, fits bays or window recesses and preserves the UVs of the original surface. Sloped, incomplete and mixed surfaces need different treatment. Colonial shutters keep their original planes so seams through a window do not bend the shutters. The [roof builder](../../../crates/nfsmw-render/src/environment_geometry/roofs.rs) follows a single supported wall loop and checks for an existing deck before filling it. Weathered seams, parapets, skylights, ventilation units and other rooftop equipment vary with placement. The [edge pass](../../../crates/nfsmw-render/src/eaves.rs) adds thickness to remaining irregular edges. [Skyline geometry](../../../crates/nfsmw-render/src/skyline.rs) uses individual walls from merged tower meshes. Only matching side returns support a new deck.

The [100 unchanged building tags](evidence/remaining.tsv) include 42 breakable or movable parts, 14 gates, 12 trellises, 10 bridge pieces, eight prison interiors, seven signs, four scaffold bases, two reflection-only condo fragments and one tunnel piece. The coverage figure records a geometry change anywhere on a placement. Some original walls, doors, roof shapes and painted details remain, including parts of the buildings counted above. The work preserves source footprints and does not add accessible interiors.

## Tree lines

![Forest silhouettes and the autumn understory](updated/woods.png)

All **1,814 identified tree-line draws** across 367 sectors received new geometry. These include 31 panorama draws and 31 highway ridge draws. The [forest builder](../../../crates/nfsmw-render/src/environment_geometry/foliage_stands.rs) uses each tree panel or sloping ridge segment to place tapered trunks and turn the curved foliage clusters in different directions. The 532,995 trunk vertices represent **35,533 stems**, each with three cross sections of five vertices including the texture seam.

Including packed crowns and campus trees, this pass replaces 5,630 foliage draws across 3,156 placements in 422 sectors. It uses the custom maple, poplar and evergreen cutouts with local shading and autumn variation. The earlier individual crowns and branch detail still run. For static stands beyond 112 metres from the batch bounds, the renderer halves the triangles per folded spray while retaining every branch orientation and trunk. These remain multi-plane foliage clusters and can reveal their edges or repeated leaf patterns up close. Existing sculpted vegetation such as the cypresses keeps its source shape.

The largest net increase in geometry from this pass before batching was 2,994,384 bytes in sector 2025. This figure excludes textures and extra index ranges for distant rendering. For actual streaming payloads use the gallery and the checkpoint records below. All changes operate on render copies. Collision, road support, navigation, vehicle simulation and source game files stay unchanged.

## Driving and performance checks

[View the driving camera](driving.png) · [Checkpoint payloads](evidence/streaming.csv) · [Frame timings](evidence/benchmarks.csv) · [Moving approach](evidence/drive.csv)

Free Roam loaded all 24 layers automatically. Compared with the previous remaster, all 1,560 simulation ticks and seven vehicle snapshots matched after excluding asynchronous streaming counters. No stream errors were reported. A separate run visited six supported poses and returned to earlier positions three times. All nine checkpoints loaded their expected sector with zero pending uploads. The largest settled streaming payload was 254.64 MiB against a 512 MiB budget. The ten gallery views used 15.97–27.47 MiB more streamed data than the [previous release](previous.json).

The optimized renderer ran at 1920 × 1080 on Balanced with an RTX 5060 Laptop GPU. Each stationary sample ran for six seconds after 40 warm-up frames. These measurements include submission and GPU completion, excluding startup and display presentation.

| View | Average fps | 95th percentile frame time | Peak sampled dedicated GPU memory |
| --- | ---: | ---: | ---: |
| College intersection | 113.08 | 11.841 ms | 1,188 MiB |
| Wet sunset | 109.61 | 11.472 ms | 1,183 MiB |
| Highlands | 106.21 | 11.894 ms | 1,128 MiB |

The 240-frame approach reached 150.903 km/h with the same speed and camera positions as the preceding remaster. The 95th percentile was 15.078 ms and the slowest frame took 33.931 ms. Seven frames exceeded 16.67 ms. The samples do not establish a locked 60 fps across all routes.

The workspace check passed with pre-existing editor warnings. The renderer, assets, runtime and world library suites passed 379 tests with 140 ignored.

## Reproduce the comparison

Use PowerShell 7 at the repository root with `NFS_MW_ROOT` pointing to the local game and the [environment pack](../README.md) installed. The archived comparison uses the previous release binary hash in [previous.json](previous.json). Regenerating only the updated side uses the saved previous frames.

```powershell
./tools/install-environment.ps1 -VerifyOnly
cargo build --offline --release -p rockport-runtime -p rockport-assets -p nfsmw-drive --bin nfsmw-drive --example graphics --example environment_geometry
./tools/remaster-shells.ps1 -Mode updated
$env:ROCKPORT_ENVIRONMENT = 'remastered'
$to = 'analysis/remaster/shells/evidence'
./target/release/examples/environment_geometry.exe --remaining "$to/remaining.tsv" --stands "$to/stands.tsv" > "$to/geometry.tsv"
./tools/remaster-gallery.ps1 -RawDir target/shell-bench -Executable target/release/examples/graphics.exe -Mode remastered -Locations street,dusk,highlands
```
