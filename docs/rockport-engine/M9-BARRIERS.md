# M9.11 · Race scenery and road closures

## What changed

The yellow and black obstructions came from [race furniture](../../crates/rockport-runtime/src/racing/environment.rs). It placed guessed bend signs and extruded two-dimensional road-closure lines, assigned the elevation of the nearest course segment and discarded lines more than 90 m away. A planar crossing could close the road under a bridge. Reversing a direction was also impossible after the importer discarded the leading asterisk.

The installed track carries **three distinct representations**. A gameplay switch selects an authored group. Navigation tests its edges, the renderer draws its indexed scenery and the vehicle solver receives its finite collision rectangles. A change to the preferred driving line does not move a model or collider. The engine opens the player's local installation read-only. No game files, textures or meshes are bundled.

## Original data and executable evidence

The PC executable SHA-256 is `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. I used REA with the Ghidra provider and independently exported the functions from the existing Ghidra 12.2 project in read-only mode. The direct exports and REA bundle are local to this machine under `target/m911-ghidra` and `target/m911-rea.json`. The binary was closed and the investigation reset after saving. Function addresses refer to this image. Some decompiler signatures lose arguments carried in registers. The table describes my interpretation of instructions and installed records.

| Evidence | Observation |
| --- | --- |
| `ev_2b8d68c70a6f33d93d053b0db25d537409a172f60cc683d2e3fb55097b4ea395` | The string search located the track barrier texture prefix at 0x8affec. |
| `ev_d64943872ffe6721afdf78f26554e772720b2674104cb21edb9380e6f30198db` | 5fe330 enumerates event groups. 5fb420 strips a leading asterisk and 5fb4e0 reports its presence. 64b410 looks up the active name and calls the group activation path. 72c5c0 records the state in the table at 902160. 72b9c0 updates handle flags. 783b80 checks a collision instance's 16-bit group at +18h. Group zero is unconditional. 6ddd90 forces the nonzero rendering category at texture +54h to 2 for the track barrier prefix. |
| `ev_1003265c711f7fe8f3301d00034792e76038e586c5f7939f32427e4eee25b565` | 728850, 728c00, 729120 and 6beeb0 identify the placement update, view mask and matrix expansion. REA did not resolve 727460 in this batch. The transform relies on the resolved path. |
| `ev_7419eff4842ae3f5c38de8be6acfb4590d467cbc846dd98bf640165e72c06341` | 728850 and 722c40 apply and repack the matrix. 782c60 refreshes road state. 6e0770 sorts category 2 using a depth key. 6c68b0, 6bc660, 6bc6a0 and 4fd2c0 expose texture addressing, signed fixed-point UV motion and blend selection. |
| `ev_e2c78497044d1c01337382130fb4e14f8c6f15d91af170b7479b65d85f850ba6` | 6c6810 supplies blend state, 7c4b80 performs the integer conversion, and 7844f0, 772da0 and 7732b0 cover native finite wall geometry and the AI wall query. |

### Joins and transforms

- [Gameplay](../../crates/nfsmw-formats/src/event_barriers.rs) preserves both the stripped name and its mirror flag. The native name hash starts at 0xffffffff, multiplying by 33 before adding each byte. The [navigation resolver](../../crates/rockport-world/src/navigation/native.rs) passes the same switches to the event and scenery paths.
- The [track catalog](../../crates/nfsmw-formats/src/race_barriers.rs) joins 0x3414D road group keys, 0x34109 group members and 0x34108 handles to 0x80034100 scenery records. All 751 keys resolve. The 6,955 members include 5,767 player modules, 1,151 traffic modules, 32 locked modules and five ordinary scenery objects in `SCENERY_GROUP_DOOR`. The latter remain on the world scenery path. The 217 selected events reference 730 distinct keys. None selected the locked model.
- The [asset bank](../../crates/rockport-assets/src/sector/barriers.rs) uses the sector loader's shared models and textures from sections 2400 and 2500. The player, traffic and locked model keys are 54a4fc3f, 2483f271 and 94854824. The unlocked meshes span about 8 m horizontally and local heights 0.244–6.033 m before each instance's embedded scale. Layer separation is about 0.0494 m. No resampling along a road, extrusion, slope estimate or nearest-height substitution is applied.
- The placement matrix is stored as nine signed fixed-point values divided by 8192. Rows become columns in the engine's column-vector convention. The asterisk negates local X on mirrorable instances (flag 0x00800000) before translation. Normals use the inverse transpose. Reversed winding follows the determinant. World conversion takes track (X,Y,Z) to engine (X,Z,−Y).
- The collision stream uses a different basis. [Ground world](../../crates/rockport-world/src/ground_world.rs) converts native vertices to (Z,Y,X) and emits the same two faces, model, material and source IDs used for other walls. 8,345 nonzero-group CARP rectangles resolve across the 751 groups. Scenery and collision ownership can differ by disk section. Scanning only the disk of the visual misses resources. The separate 26 gated strip triangles belong to group 754 outside the 751 race closure keys.

### Scale, spacing and bounds cross-check

I read the placement records separately and applied their matrices to the local vertices from the installed solids. The table uses all unlocked modules in the track. Width and height are lengths along the transformed axes. Spacing is the three-dimensional distance to the nearest placement origin of the same model and group. These are measurements only. No spacing rule is used for rendering.

| Model | Width range (m) | Median width (m) | Median height (m) | Median spacing (m) | Largest rise across a module (m) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Player | 3.715–15.623 | 8.230 | 5.788 | 8.196 | 2.885 |
| Traffic | 5.282–10.488 | 8.320 | 5.785 | 8.315 | 1.456 |

In the unmirrored orientation 6,916 of 6,918 modules fit their recorded bounds within a millimetre. Two traffic instances in disk 1865, scene 1825, indices 82 and 86, have boxes extending **down** from about 8.4 m. Their positive local Z axes put the visible panels **above** that height, like the other five modules in group 491 (`BARRIER_SPLINE_77`). The CARP rectangles at those two coordinates span approximately 7.4–18.4 m. Eleven events select this group, five mirrored. The engine keeps the source matrices and uses the actual mesh for rendering. Lowering those two instances by the 6.28 m bounds discrepancy would put them below the collision surface. The broad navigation filter still sees the group's combined box.

### Materials and animation

The supplied 256×256 DXT3 textures share a truncated display name. Look them up by **key**. The glow is a black-backed texture with fully opaque alpha. Ordinary opacity blending would draw a black card across the road.

| Texture | Native descriptor | Rockport render treatment |
| --- | --- | --- |
| 2c505700 | +56h = 1, +52h = 0 | Static chevron pattern. Use source alpha and inverse source alpha. |
| a711c606 | +56h = 2, +52h = 2, +58h = 76, +5ah = −160 | Add the outlined arrow using source alpha and one. Every 76/256 s the U offset changes by −160/1024 of a repeat. V is stationary. |
| a2b4af6d, 086fca34 | Locked model's two distinct textures | Decode from the same texture pack. No locked substitutions on unlocked routes. |

The [GPU upload](../../crates/nfsmw-render/src/lib.rs) and [shader](../../crates/nfsmw-render/src/shader.wgsl) use unlit transparent passes, the original vertices, UVs, alpha and colour factors. Opaque geometry occludes both layers. Neither writes depth. An initial GPU run exposed a black rectangle over sky only. The deferred sky fill uses destination alpha to measure coverage. The additive pass now writes RGB only. The chevron layer retains normal alpha coverage.

**Independent choices.** Batching uses a group and texture for local sort centres. The native sort is finer. The renderer uses its presentation clock for stepping, its own HDR colour pipeline, mip generation, bloom and two-sided materials. The original visual phase on pause, precise intensity, LOD switches and platform filtering are unverified. The built-in solver handles swept vehicle contacts. Exact native material response and any separate actor-specific passage policy for traffic modules remain unresolved. The route planner uses height disambiguation and checks against physical panels, documented in [M9 data](M9-DATA.md). Grid paint, timing posts and finish gantries remain independent graphics.

## Validation

The installed route audit found two initial collisions with group 227 in the Burger King challenge even after the navigation edge checks passed. Choosing the legal alternate cleared both.

The [installed geometry test](../../crates/rockport-runtime/src/racing/environment.rs) covered all 217 events and 730 distinct active keys. Counts include repeated use across events.

| Active geometry | Count | Checks |
| --- | ---: | --- |
| Selected scenery placements | 69,306 | Every event switch resolves. Forty activations are ordinary door-group scenery. |
| Arrow modules | 69,266 | 34,032 mirrored. Exactly one static and one animated quad per module, valid indices, finite positions and UVs, unit normals and the expected texture descriptors. |
| Transformed visual quads | 138,532 | Zero same-deck centreline intersections across the two layers. |
| CARP rectangles | 84,112 | Zero same-deck centreline intersections in an independent collision check. |

The test compares the route line to each panel's horizontal extent and height interval. It cannot guarantee the swept width of every vehicle at every steering angle, verify every sightline or rule out clipping with every surrounding object.

### Visual comparison

Computer Use declined the requested launch of the installed `speed.exe`. The gameplay reference below is a published original screenshot. I inspected it alongside the independently rendered view. No outside image was imported into the game or copied into this repository.

| Original reference | Local Rockport capture | Finding |
| --- | --- | --- |
| [Petersburg circuit, third race screenshot in Gamepressure's Taz guide](https://www.gamepressure.com/needforspeedmostwanted/black-list-14-taz/z91ec) | [Group 332, Petersburg](../../target/m911-petersburg/inspection-332.png) | The descending left branch, red no-entry sign, yellow barrels, repeated left-facing translucent stripes and larger luminous outline agree. Matching the junction is a visual inference. The car, camera distance, lighting, HUD and phase differ. |
| Same reference for the mirrored arrow treatment | [Reverse Tollbooth 10.4.2](../../target/m911-left/grid-0330.png) | Left-facing layers across the right branch, with the overpass visible behind them. |
| [First Rust sky pass](../../target/m911-s45/grid-0330.png) | [Speedtrap 4.5.2 after the alpha fix](../../target/m911-sky/grid-0330.png) | Same approach and frame. The black rectangle above the buildings is gone. Right-facing arrows remain visible on the waterfront. |

The Speedtrap and Tollbooth captures run the actual streamed driver, chase camera, HUD, GPU uploads and 120 Hz solver with straight throttle from the start. The Speedtrap car hit the closure deliberately. Speed fell from 124.2 km/h at frame 340 to 10.3 at 344. These runs covered approaches to barriers. The 16 Petersburg groups were inspected with a separate diagnostic camera setup at static player spawns along the route. Those pictures show the countdown. The route clock and HUD bearing there still refer to the grid. No live rival pose is changed. A matched race replay, per-building clipping audit and a full rendered drive of every event remain unverified.

### Reproduce locally

Run with `NFS_MW_ROOT` pointing to the installed PC files. The capture tool writes local PNGs, motion CSV and driver telemetry. Unset the frame count for the inspection-only command.

```powershell
cargo test --offline --locked -p rockport-assets event_mirror_preserves_authored_deck_and_shear
cargo test --offline --locked -p rockport-runtime --lib installed_barriers -- --ignored --nocapture
cargo test --offline --locked -p rockport-runtime --lib installed_routes -- --ignored --nocapture
$env:ROCKPORT_CAPTURE_HOUR='15'
$env:ROCKPORT_DRIVE_FRAMES='450'
cargo run --offline --locked -p rockport-runtime --example race_approach -- race_bin_04/4_5_2_speedtrap target/m911-sky
$env:ROCKPORT_DRIVE_FRAMES='390'
cargo run --offline --locked -p rockport-runtime --example race_approach -- race_bin_08/10_4_2_r_tollbooth target/m911-left
$env:ROCKPORT_DRIVE_FRAMES=$null
cargo run --offline --locked -p rockport-runtime --example race_approach -- race_bin_14/14_1_1_circuit target/m911-petersburg 35 353 357 360 364 366 371 334 384 198 385 386 502 509 332 333
```
