# Rockport road-transition contacts

## Cause

The playable BMW previously swept its parent bounding box against every active original CARP strip in the chassis pass. The same strip could already support the wheels in M6.1. The parent box reaches local Y = −0.621 m across its whole underside. The lowest decoded point reaches Y = −0.5604 m, and the rear underside probes sit at Y = −0.5182 m. A box corner could therefore hit a curb top, shoulder or triangle boundary early. Continuous triangle SAT can also select a horizontal edge axis when the overlap starts at a strip boundary. The resulting chassis impulse and penetration correction act on the whole rigid body. A low step regression reproduces that edge normal in isolation. In the installed-asset replays the large pre-fix impulses were mostly upward, from the box reaching raised or sloped terrain early. They were attributable to the chassis strip path. The existing CARP inverse-instance transform and world-axis ordering already put the terrain triangles at the correct replay coordinates.

## Executable and asset evidence

REA opened the installed x86 `speed.exe` with Ghidra selected. SHA-256 is `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. The REA batch decompilation timed out. The local Ghidra 12.1.4 bounded exports in [native](native/) supply the executable evidence. These are static observations.

| Routine or asset | Observation |
|---|---|
| `6bb4d0` | Separate virtual gates for obstacle and ground passes. Runs `6a7290` and `6a7110` before `6ba510` or `699cc0`. The mode byte at `[body+0x84]+0xff` selects the alternate routine. |
| `6a7110 → 772da0` | Tests admitted body primitives against authored vertical wall rectangles. CARP wall records enter through `7844f0`. |
| `66a730 → 66a890 → 697120 → 696b40` | Extra-list lookup uses child byte `+0x17`. The child dispatch passes the point data directly to the separate list. The parent branch instead transforms points during registration. |
| `GLOBALB.BUN` BMW key `0xcae3e635` | Ten 48-byte model records starting at file offset `0x2340b0`. Child 4 has flags `0x50` and list index zero. One extra list follows the model records, with a count of 16 and float XYZ at stride 16 starting at `0x2342b0`. The points include the front and rear underside, sides and roof. The ordinary BMW box and sphere children lack the runtime bit 4 used for box-corner terrain probes. |
| `6ba510 → 789cc0 → 779170` | Transforms selected box corners and registered points, probes strip footprints in XZ, derives signed penetration along the selected plane normal and collects up to 16 contacts. Raw constants are 0.25 m at VA `8910f0`, approximately 1e-6 m at `8aabe0`, and −1 m for the lifted-origin query tolerance at `890da8`. `6ba510` calls `697ce0` and corrects position using the deepest result. |
| `699cc0 → 77aa30` | Alternate primitive-versus-strip path. The mode gate and its runtime lifecycle remain unresolved. |
| `671530 → 789cc0` | Separate suspension query at the wheel anchor. Material selection and hold remain in the wheel path, including the existing per-wheel fallback. See [M6.1 evidence](../../m6.1/NATIVE.md). |

The recovered path distinguishes original strip support from authored wall rectangles by resource and query. A material change alone does not produce a wall. The executable data above does not label each sidewalk, dirt shoulder or curb. The replay uses collision geometry and material IDs from the installed assets.

## Rust changes

- `native_body_profile` reads the bounded BMW point list and passes it to `NativeHandlingConfig`.
- `native_playable::native_substep` partitions resident candidates into original terrain strips and obstacles. Obstacles retain the swept compound or authored collider policy. A separate ground pass uses the post-obstacle pose.
- `static_collision::resolve_ground` selects one terrain plane per BMW point using XZ footprint and the ground probe search extent. It emits only penetrating point contacts with an upward-oriented plane normal. Exact duplicates across resident sectors can contribute at most one contact per point. The existing velocity solver consumes the ground contacts. The deepest probe supplies a single positional correction, following the original ordering.
- The editor identifies the magenta box as BMW reference bounds. Original wall shapes are green. Wheel suspension and material handling, BMW mass, inertia, steering and powertrain use their existing paths.

## Reproduction

With the original assets installed, run from the repository root.

```powershell
$env:NFS_MW_ROOT = 'D:/NFS MW/Need for Speed Most Wanted 2005'
cargo run --offline -p rockport-runtime --example road_transition -- analysis/m6/road-transition-contact-fix/replay.tsv
```

The example finds finite raised strip edges with original support on the lower side. It starts the installed BMW 3.5 m from the chosen edge, with a fixed oblique heading and initial speeds of 20, 60, 100, 160 and 200 km/h. The window is the time required to travel 8 m at the initial speed. The TSV records chassis contacts, normal and friction impulses, position corrections, body velocity and angular velocity, finite-difference body acceleration, and four wheel contact diagnostics including positions, normals, materials and compression. The route is sector-local so the matching before/after captures can isolate physics.

| Sector | Strip | Start (world X, Y, Z) | Travel direction (X, Z) |
|---|---|---|---|
| 141 | 20 | (374.983, 165.563, −2463.276) | (0.344, −0.939) |
| 141 | 111 | (386.626, 165.978, −2480.379) | (0.411, 0.912) |
| 944 | 614 | (177.959, 218.311, −2027.873) | (0.030, 1.000) |
| 1053 | 126 | (110.797, 221.287, −2071.435) | (0.040, 0.999) |

## Matched telemetry

The [comparison CSV](comparison.csv) covers four routes at five initial speeds. The baseline was built from the starting working tree on feature/rockport-engine, including the existing uncommitted M6 work. The [before](before.tsv.gz) and [after](after.tsv.gz) archives contain all 1,224 ticks per phase. The [comparison script](compare.py) also checks exact equality for the ten [cases without chassis contacts](no-contact.txt).

| Measurement | Before | After |
|---|---:|---:|
| Chassis contacts across 20 cases | 130 | 0 |
| Highest normal impulse on one contact | 1,635 N·s | 0 |
| Highest horizontal component of a contact's total impulse | 666 N·s | 0 |
| Maximum per-contact positional correction | 2.14 mm | 0 |
| Lowest speed in sector 141/20 at 200 km/h initial speed | 190.21 km/h | 196.30 km/h |
| Peak wheel compression in sector 141/20 | 0.145 m | 0.169 m |
| Peak wheel compression in sector 944/614 | 0.146 m | 0.164 m |

Sector 141 records asphalt and concrete. Sectors 944 and 1053 record asphalt and the unresolved collection key 0x35187254. The separate [square approach](square.tsv.gz) and [return](return.tsv.gz) runs record 25 and 15 cases with zero chassis contacts. At 60 km/h on the square sector 141/20 approach, both front wheels switch from asphalt to concrete on tick 15, with 0.122 and 0.130 m of compression. Both rear wheels follow on tick 34. On the 60 km/h oblique approach, the first front wheel changes material on tick 12 and the other on tick 19. At 20 km/h, the fixed-duration coast can cover less than the full 8 m as the BMW slows. The acceleration and angular-velocity traces include ordinary tire and suspension response.


The post-fix [dirt runs](dirt.tsv.gz) use original asphalt and dirt triangle centroids from the [collision inventory](../../m6.1.5/map-fidelity/collision-visual-residuals.tsv). Append `dirt` to the replay command to run these routes. Sector 1811 starts at (4669.125, 5.301, −606.292) toward (4674.417, 5.397, −608.500), approximately −67.4° yaw. All five speeds record both asphalt and dirt wheel materials with zero chassis contacts. The 1666 and 1844 routes reach real CARP wall faces at higher speeds and record obstacle impacts. Sector 1844 at 20 km/h does not reach dirt within the replay window. Dirt routes have post-fix telemetry only.

## Regression and GPU checks

- Workspace tests passed 354 cases after retrying an initial MSVC LNK1120 failure with Cargo incremental compilation disabled. All 78 installed-asset tests passed, including dynamic props, authored colliders, sector reachability, and both tunnel reload checks. Strict workspace Clippy and the debug workspace build passed.
- The raised-edge unit test demonstrates the prior horizontal box contact at 200 km/h. The point path leaves that step untouched until a real chassis point penetrates the top. Two identical triangles from different sectors then produce one upward probe contact. The existing repeated centered frontal-wall test also passes.
- The installed BMW passed all ten original-wall driving cases, including the 180 km/h frontal impact, and traversed both repaired tunnels in both directions. Across the four tunnel passes, the BMW progressed 14.08–18.91 m without wall impacts or boundary stops. The [results](walls-and-tunnels/driving-results.txt) and [telemetry](walls-and-tunnels/driving-telemetry.tsv.gz) retain all 2,580 ticks.
- Matched GPU [before](gpu-before/gizmo-collision-inspection.png) and [after](gpu-after/gizmo-collision-inspection.png) captures show the same original strips and walls at the sector 1053 route. In each build, the capture visits sectors 1053 → 749 → 1053. The four raw 1053 viewports share SHA-256 `67b2798ca9e7e20867dddd632db3196df8a7e7e0c829cd3d5d653bca7f01acac`. All 605 registered sector IDs remain available. The post-fix visit records 49 loads and 34 unloads, with no failed sector or streaming diagnostic. These GPU stills validate Edit Mode geometry and revisit behavior. Play collision response is measured by the replay.

## Manual Rockport Editor checks

1. Open a disposable project with the installed game root. Select **Player spawn** and enter a start position from the table. Set yaw so the BMW faces the indicated travel direction. For sectors 141/20, 944/614 and 1053/126, the replay yaws are approximately −20.1°, −178.3° and −177.7°. Validate the spawn and inspect any admitted position adjustment before entering **Play**.
2. Enable **Collisions**, **Contacts / normals** and **Bounds / wall volumes**. Drive across the transition at a shallow angle, then cross it more squarely. For high-speed checks, approach from farther back along the same direction. Repeat in reverse and compare the two sides of the vehicle.
3. Pause near the transition and use **Step**. Inspect the source sector, triangle, material, normal, penetration and impulses. Watch the wheels compress as they climb. Compare the car's path and speed through the edge with its approach.
4. Drive into an orange wall face at a controlled speed and repeat obliquely. Check that the BMW stops or slides along the wall and that a wall contact appears. Use the established Highlands and Highway4 tunnel checkpoints to test traversal in both directions. Drive away and return to exercise sector unload and reload.

## Fidelity limits

The terrain pass models the point-query branch with host geometry and response. It uses the resident host index and selects the highest admissible plane. Native strip traversal order, cached-plane reuse, exact XZ containment, alternate-mode switching, native contact ordering and the native ground impulse response are separate work. Terrain probes sample the integrated pose. Thin terrain features can be missed between ticks, while original obstacle CCD still handles the wall path. A vertical strip without a corresponding obstacle is not exercised by the ordinary height query. Existing conditional activation semantics and native wall facing limitations also apply.
