# Rockport buildings and vegetation

[Open the interactive comparison](index.html) · [View the driving camera](driving.png) · [Inspect the 605-sector audit](geometry.tsv) · [See the source art and generation prompt](../../../tools/environment-cook/art/README.md)

![College after the second pass](updated/shops.png)

## How much of Rockport changed

The [audit](../../../crates/rockport-assets/examples/environment_geometry.rs) processed all 605 streamable sectors. It measured placements and draws before batching. These are counts of where the renderer applies the new work. A single building can contain dozens of mixed materials and repeat across multiple streets.

| Feature | Measured coverage |
| --- | --- |
| New wall, cladding, roof or canopy material | 12,100 draws on 3,106 building placements in 399 sectors |
| Original glazing retained for reflection and room masks | 4,491 draws in 347 sectors |
| New main tree crowns | 6,312 draws on 5,876 tree placements in 401 sectors |
| Branches and close leaf sprays | 6,474 pairs in 400 sectors |
| Combined architectural trim and fixture geometry | 4,742 draws in 424 sectors |

Of 3,679 placements tagged `XB_`, the 573 outside the new wall set consist of 572 with only metal treatments and one with a sign treatment. The metal group includes scaffolds, towers and storage tanks. Counts for different features overlap. The original massing, roads and collision geometry remain in place.

The [building pass](../../../crates/nfsmw-render/src/environment_geometry/buildings.rs) adds projecting masonry and metal window surrounds, folded awning surfaces, industrial corner piers, metal ribs and ridge caps where the original polygons provide reliable anchors. Incomplete panels retain the more conservative original treatment. Interior images shift with viewing angle and use the existing glazing masks. Shops, residential and industrial windows draw from different portions of the [nine-room atlas](../../../tools/environment-cook/art/interiors.png). Rooms are visual backdrops. Some interiors repeat and some old painted doors and trim remain visible at close range.

The [tree pass](../../../crates/nfsmw-render/src/environment_geometry/crowns.rs) replaces eligible leaf geometry at its original draw index. Each main crown consists of 14 to 44 bent patches arranged around the trunk, with separate tapered branches and folded shoots nearby. The peak was 24,381 main crown vertices in a sector against a 24,576 vertex cap. Combined forest strips, movable vegetation and unrecognized trees retain their original shapes. Some cutouts still show narrow edges when viewed from the side.

## Custom material library

The [offline generator](../../../tools/environment-cook/src/facades.rs) builds nine seamless surfaces using height in millimetres, then derives normals and cavity shading. A tenth layer contains the room atlas generated with the built-in imagegen tool. The installed 2K extension adds about 160 MiB of compressed GPU maps. These previews show the base colors before lighting. The three leaf cutouts come directly from the renderer at 512 × 512.

| Kiln brick | Quarried limestone | Lime render |
| --- | --- | --- |
| ![Kiln brick](art/KilnBrick.png) | ![Limestone](art/QuarryAshlar.png) | ![Lime render](art/LimeRender.png) |
| Slate | Painted pine | Zinc siding |
| ![Slate](art/HarborSlate.png) | ![Painted pine](art/PaintedPine.png) | ![Zinc](art/FactoryZinc.png) |
| Canvas | Cast concrete | Bark |
| ![Canvas](art/Sailcloth.png) | ![Cast concrete](art/CastingBoard.png) | ![Bark](art/FurrowedBark.png) |
| Maple | Poplar | Evergreen |
| ![Maple](art/crown-Maple.png) | ![Poplar](art/crown-Poplar.png) | ![Evergreen](art/crown-Evergreen.png) |

## Release verification

The optimized Free Roam application selected the 24-layer pack automatically. The previous and updated runs matched on all 1,560 driving inputs and vehicle states plus seven vehicle snapshots after excluding asynchronous streaming counters. No streaming errors occurred. The [driving log](drive.csv) records a separate 240-frame offscreen approach at full HD. Its camera and speed match the previous remaster throughout.

The [benchmark](benchmarks.csv) covers three six-second views on the RTX 5060 Laptop GPU with 40 warm-up frames each. Times include submission and GPU completion, excluding presentation and startup. Peak dedicated memory was sampled for the renderer process during these intervals. The results describe this route and these cameras. They cannot establish sustained 60 fps throughout the map.

| Updated view | Average fps | Frame time at the 95th percentile | Peak dedicated memory |
| --- | ---: | ---: | ---: |
| College intersection | 95.00 | 13.59 ms | 1,130 MiB |
| Wet sunset | 85.92 | 15.05 ms | 1,143 MiB |
| Highlands | 78.61 | 16.22 ms | 1,135 MiB |

On the final drive, 234 of 240 frames met the 16.67 ms target. The 95th percentile was 14.49 ms. The longest frame was 33.55 ms. The [first pass](../gallery/driving.csv) had a 10.25 ms 95th percentile in its earlier run. Performance varies between runs and the updated geometry costs some headroom, particularly in the Highlands.

## Camera guide

These eight cameras compare two builds with the remastered environment enabled. The [previous captures](previous.json) use the 14-surface library and the [updated captures](updated.json) use all 24 layers at 2048 px. Both runs use Balanced, 1920 × 1080, dry weather and 15:30 game time. The data files record the executable and image hashes, camera eye and target coordinates, projection, vehicle pose, resident sectors and render counts. The vehicle controls which sectors stream in, even when the inspection camera moves away from it.

| Camera | Focus sector | Inspect |
| --- | ---: | --- |
| [College storefronts](previous/shops.png) | 141 | Striped awnings, glazed doors and brick above the shops |
| [Colonial house](previous/house.png) | 144 | Siding, trim and the edges of nearby branches |
| [East Park arches](previous/arches.png) | 256 | Curved window frames, mortar and weathering |
| [Industrial waterfront](previous/warehouse.png) | 1660 | Metal panels and industrial windows |
| [Autumn canopy](previous/canopy.png) | 141 | Leaf edges and gaps between branches |
| [Roadside planting](previous/garden.png) | 849 | Ground cover, shrubs and the transition to taller trees |
| [Mixed woodland](previous/woods.png) | 1657 | Flat and edge-on tree silhouettes along the hillside |
| [Asylum Road skyline](previous/skyline.png) | 1657 | Conifers against the sky and distant autumn trees |

## Reproduce the comparison

From the workspace root, use PowerShell 7 with `NFS_MW_ROOT` pointing to the local game installation. The full [installation](../README.md) includes this pass. On an existing first-pass installation use `./tools/install-environment.ps1 -FacadesOnly`. Use the following to audit placements, generate leaf samples in `target/facade-materials` and reproduce the gallery.

```powershell
./tools/install-environment.ps1 -VerifyOnly
cargo run --offline --release -p rockport-assets --example environment_geometry -- --leaf-proofs > target/district-audit.tsv
cargo build --offline --release -p rockport-runtime --example graphics
.\tools\remaster-districts.ps1 -Mode updated
./tools/remaster-gallery.ps1 -RawDir target/district-bench -Executable target/release/examples/graphics.exe -Mode remastered -Locations street,dusk,highlands
```

Open `analysis/remaster/districts/index.html` locally. Use the divider, arrow keys or full-frame buttons. The gallery requires matching camera projection, vehicle position and yaw, loaded sectors and graphics adapter. Wind may move leaves slightly between frames. The material libraries and geometry counts can differ.

Use `-Mode updated -Locations woods,skyline` to retry individual captures, then `-Mode gallery` to revalidate and publish the complete set. Use `-Updated` to specify another graphics executable. The saved baseline suffices for comparison. Replacing it with `-Mode previous` requires the archived executable and its corresponding material library.
