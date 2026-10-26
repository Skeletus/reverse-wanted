# Validation resumed from the preserved final executable

This report recovers completed outputs left by the previous session and records new incremental experiments. Existing baselines and intermediate results remain intact. The original installation was read only. No physics, transmission, suspension, ground-contact, camera, audio, or HUD algorithms were edited for these checks.

## Recovered completed checks

`../after-final/route-cp/route-check.txt` ends in **PASS**, rather than a still-running test: 2,836.64 meters traveled through 17 original sector IDs, including 141, 972, 961 and 464. The diagnostic controller follows the existing original-road route and applies normal throttle, brake and steering inputs; it never teleports after spawn. It records zero cumulative obstacle guards, zero boundary guards and no sampled streaming errors. Final load/unload counts are 89/69. This is a useful continuous trip beyond the old Rosewood boundary, not complete world coverage or recovered native district naming.

Both recovered long routes peak at 20 resident sectors and 400,684,552 bytes of source payload, below the 384 MiB limit (402,653,184 bytes). These are source payloads, not total process memory or measured driver allocations. Exact extracted results are in `recovered-long-route-summary.json`.

`../after-final/route-tc/route-check.txt` ends in **FAIL** at waypoint 568, time 851.93 seconds, viewer position `[1409.3811,155.7909,-1696.6262]`, yaw -5.08813. Cumulative obstacle guards: 272; boundary guards: zero; sampled streaming errors: zero. This is further along than the original event-barrier failure, but does not complete the TC route.

The final executable left four matched GPU captures in `../after-final/captures/`. Four PAN comparison captures were completed by the intermediate binary in `../after/pan-captures/`; they must not be mislabeled as final-binary captures. The parent continuation runs final PAN comparisons separately.

The final matched physical traces retain 720 ticks each. Original event-barrier stops in sectors 847 and 150 now travel 13.45 m and 13.47 m, with zero obstacle/boundary guards, zero invalid queries and four grounded wheels at the end. Fishmarket 1957 improves from 2,880 invalid queries and a fall to Y=-233.64 to zero invalid queries and four grounded wheels; its fixed-heading trace subsequently encounters an obstacle after 7.31 m, so it is not a free-driving pass. The Rosewood reference trace is unchanged. `recovered-physical-summary.json` contains the measured paired results, not screenshot-derived estimates.

`../full-world/RESULTS.txt` reports zero visual decode errors, zero collision parse/build/probe failures, zero failed streaming checkpoints, and six successful isolated GPU capture processes. Its two teleport sweeps peak at 20 sectors and 362,920,128 source bytes. The report explicitly disclaims continuous traversal and GPU memory measurement for these headless sweeps.

## New sector-905 blocker attribution

The reproducible checkpoint is `tc-905-checkpoint.tsv`. Run the preserved executable with `--map-fidelity-checkpoints` and this TSV. The fixture was run successfully, retaining the GPU screenshot, source triangle intersections and physical trace under `tc-905/`.

The collision is with **sector 905, scene 905, placement 39**, model `XO_CrashBarrelA_1b_00`, rendered solid `XO_CRASHBARRELA_1B_00`, mesh `WAL_YellowBarrier_Objects10836`. The source scene offset is 493651696; the global solid is in section 2400 at offset 3276644, key `f56f2900`, 94 triangles. Its stored matrix and translation reconstruct its authored bounds with zero measured bounds excess. It is approximately 1.99 meters tall in the original asset. `tc-905-source-instance.json` retains all raw audit fields.

At only 0.05 m forward from the failed route pose, the front chassis sphere is 0.78818 m from triangle 42, inside the existing 0.82 m guard radius. Other mesh faces corroborate the contact. The physical fixture stays stationary and records 360 obstacle ticks, zero invalid wheel queries, and zero boundary guards. The GPU frame shows the barrel beside a highway divider and visible road continuation around it. The route therefore has an observed clearance problem; this evidence does not establish missing roads or a transform defect. The barrel and existing obstacle response remain intact.

## Return-route limitation

`road-route-464-return.tsv` concatenates the exact original outbound route with its reverse. It introduces no synthetic world geometry or turn points. The frozen binary reproduces the successful outbound leg but fails its immediate 180-degree endpoint turn at `[2441.4839,108.7896,-1146.0137]`, time 1013.271 seconds, with 304 obstacle guards and zero boundary guards. The failure is retained in `route-464-return/route-check.txt`. This is **not a passing return/revisit route**. A navigable original-road loop or an adequate driving maneuver is still needed; a reverse list alone does not supply car turning clearance.

## Navigation-only refinement experiment

`road_route_detour.rs` is a diagnostic exporter, not a world loader change. It uses original visual road triangles and shared 3D edges, screening prospective navigation links against the existing three-sphere obstacle geometry with a 0.25 m tracking margin. It preserves source triangle ownership in its output. The initial whole-triangle-centroid graph has 1,382 road triangles and rejects 655 of 1,934 edges; it cannot connect the selected endpoints. That result is not a blocked-road proof: a single centroid can inadequately represent room to drive around a barrel within a large triangle.

The follow-up refines the navigation graph barycentrically within each original triangle; the world meshes and collision geometry are untouched. All failed and successful exports are kept separately. A generated route is only a candidate until normal-input continuous driving validates it.

### Refined detour result

The refined graph connects around the preserved sector-905 barrel. Its selected downstream endpoint is an original-surface point 0.99968 m from the old blocked centroid; `tc-detour-clear-endpoint/detour-provenance.tsv` records every selected source triangle. 3,324 of 14,188 tested links were rejected. This is diagnostic navigation refinement only; no world vertex moved.

The continuous `tc-detour-drive` test successfully passes the previous barrel stop, then fails farther along the unchanged original centroid route at `[1269.3849,137.6239,-1583.2712]`, time 922.136 seconds, sector 962. There are 303 cumulative obstacle guards and zero boundary guards. This is further navigation progress, **not a completed TC trip**. The generated detour demonstrates that excluding the barrel was unnecessary for this local route. Its complete process working-set/private-byte measurements are in `tc-detour-measurements.json` and the per-second raw CSV.

The diagnostic route harness now also accumulates per-tick invalid wheel query counts, missing-diagnostic ticks, airborne ticks and minimum grounded wheels after the first 120 ticks. These counters do not feed any vehicle or navigation calculation. Existing frozen-binary route logs predate those counters, so their sampled contact telemetry must not be presented as an every-tick contact audit.

### Extended original-road candidate

The clearance search was extended through all 19 sectors named by the remaining TC route. It retains 150,800 barycentrically refined original-road navigation nodes, tests 222,223 shared-edge links and rejects 31,625 links on clearance grounds. The selected source and destination are connected; no endpoint offset is needed at sector 244. The combined fixture has 3,849 points, 5,751.52 m of polyline length and 32 original sector IDs. `tc-remaining-clearance/detour-provenance.tsv` records the original resource and triangle for every changed navigation point. An apparent obstacle blockage at a coarse triangle centroid therefore must not be equated with an absent road.

The diagnostic exporter passed Clippy with warnings denied. No vehicle, rendering, collision-query, suspension, tire, transmission or camera implementation was altered by the detour work. Original obstacles remain present. The exporter is an evidence fixture, not a runtime navigation system.

### Continuous TC trip completed, with one localized-contact check pending

`tc-clearance-drive-final` completes the full route with **5,395.38 m of actual travel through 32 original sectors**, ending in sector 244. There are zero obstacle guards, zero boundary guards, and no sampled streaming errors. Every road-divider, barrel and railing is preserved. The clearance-aware original-surface navigation avoided the earlier stops without changing the world or vehicle algorithms.

The new per-tick counters observe 230,742 physics steps, zero missing-diagnostic steps, zero airborne steps after the first 120 settling ticks, and a minimum of two grounded wheels. They record **one invalid wheel query**; its exact position is not included in this executable's counter-only summary, so ground continuity must not be described as flawless. A bounded diagnostic event log will localize it on subsequent revalidation, without changing contact selection.

The externally sampled process peaks at 336,343,040 working-set bytes and 330,817,536 private bytes; final samples are 255,418,368 and 272,039,936 respectively. Source payload peaks at 400,684,552 bytes with 20 sectors; 168 load and 148 unload events leave 20 resident sectors. This is 104.495 seconds of headless wall-time sampling for roughly 1,923 seconds of simulated driving. It is not real-time GPU streaming latency or an indefinite-leak proof. All raw samples and extracted metrics are retained in `tc-clearance-drive-final/`.

This run uses `nfsmw-drive-diagnostics.exe`, SHA-256 `BB1C448668EC90C72F9E05FFB0F828EFCA5923E2261A0BB919B98F253FC118EF`, before the parent's newly identified native-selector residency-priority correction. It is valid pre-correction evidence and must be revalidated against the later production change.

## Reproduction of the retained continuous checks

From the repository root:

```powershell
& analysis/m6.1.5/map-fidelity/resumed-validation/run-measured-route.ps1 -Route 'analysis/m6.1.5/map-fidelity/resumed-validation/tc-remaining-clearance/road-route.tsv' -Name 'tc-clearance-drive-reproduction' -Binary 'analysis/m6.1.5/map-fidelity/resumed-validation/nfsmw-drive-diagnostics.exe'
python analysis/m6.1.5/map-fidelity/resumed-validation/summarize-route.py analysis/m6.1.5/map-fidelity/resumed-validation/tc-clearance-drive-reproduction
```

The wrapper starts the selected preserved binary with a hidden window, redirects stdout/stderr separately, and samples the exact process ID once per second. Use a new output name for each experiment so earlier evidence is not overwritten. The fixture and source-diagnostic changes do not patch the original game installation.

The prepared `road-route-tc-clearance-return.tsv` follows the validated original-surface route to 244 and then its exact reverse. It is initially a **candidate**, with no claim that its endpoint allows a vehicle U-turn. It must be driven against the new residency-priority correction before counting as return/revisit evidence.

## Production residency correction revalidation

The subsequent production binary raises the sector-count cap to 42 with explicit user authorization, preserving the 384 MiB source budget. It changes selection priority to the original native visibility polygons, prioritizes selected structural packages over invisible remote prefetch, and retains resident support near the vehicle using the existing finite ground query. The algorithm used to compute ground contacts is unchanged.

The continuous outbound-and-return experiment uses `../after-priority42/nfsmw-drive.exe`, SHA-256 `CF2F77C3B2EB1971377B425B49CC6C9EA7F79A795DDFEDEF70AC17DF96682045`, with `road-route-tc-clearance-return.tsv`. Outputs and per-second memory samples are isolated under `tc-return-priority42/`. This combines revalidation of the successful outbound path with a bounded attempt at a physical U-turn and return; the generated reverse path alone is not passing evidence.

### Final 42-sector-cap continuous return result: PASS, with exact seam caveat

The vehicle completes **10,808.39 meters** of continuous normal-input driving from Rosewood to sector 244 and back to the original Rosewood spawn neighborhood, through 32 original sector IDs. The existing diagnostic steering controller also completes the endpoint U-turn. There is no teleport after initial spawn, no injected velocity and no obstacle exclusion added for this route.

The trace spans 462,880 fixed 120 Hz physics ticks, approximately 64.3 simulated minutes. It records **zero obstacle guards, zero boundary guards, zero airborne ticks after settling**, and a minimum of two grounded wheels. All per-tick diagnostic samples are present. The first and last logged positions are `[373.0,165.7592,-2468.0]` and `[371.8939,165.7518,-2467.1575]`; the harness accepts an endpoint within two meters. The streamed resident set reaches 42 sectors and the source-payload peak is **402,645,812 bytes**, 7,372 bytes below the retained 384 MiB cap. There are 605 load and 579 unload **events**, leaving 26 resident sectors; 605 events must not be confused with 605 unique sectors covered by driving.

The externally measured process working set peaks at 359,018,496 bytes and ends at 356,700,160 bytes; private memory peaks at 378,359,808 and ends at 376,254,464 bytes. There are at most 120 handles in the one-second samples. Wall-time sampling lasts 232.832 seconds. These are bounded observed values for one long round trip, not proof against growth over arbitrarily many trips. Geometry publication is simulated after CPU preparation in this headless route harness; the separate actual GPU captures supply renderer evidence, and these measurements must not be called GPU allocation or real-time streaming latency.

The run records **three invalid wheel queries**, all at the same small original surface seam in sector 311, traversed in both directions. Exact event ticks and positions are retained in `tc-return-priority42/measurements.json`:

| Tick | Wheel | Query anchor, viewer XYZ | Nearest decoded original edge |
|---:|---:|---|---:|
| 185551 | 1 | `[1648.3282,92.34552,-119.71758]` | 0.002995 m |
| 276850 | 0 | `[1648.0554,92.42383,-120.19159]` | 0.001117 m |
| 276851 | 0 | `[1648.0363,92.421906,-120.20564]` | 0.000611 m |

A separate read-only scan of all 720 original resource-directory entries decodes all 243,429 collision triangles without errors and tests these exact anchors using the production barycentric containment tolerance. **No decoded collision triangle horizontally contains any of the three points**, even before material, flag or vertical-range filtering. Loading an omitted neighboring sector would therefore not repair these particular query misses.

The nearest faces are sector 311, section stream offset 468125696, instance/model 4, triangle 364 (material `35187254`) and triangle 369 (concrete `6ca26f9b`), both flag 0. `sector311-query-original-collision.tsv` preserves their vertices, interpolated heights, distances, flags and ownership. This is an observed tiny gap between decoded finite surfaces. It does not prove how the original executable's contact cache handles that seam. No arbitrary weld, coordinate correction or contact-tolerance change was made, preserving the completed M6.1 finite-surface fix. The vehicle remains supported throughout the route, but **zero failed queries or complete native contact parity is not claimed**.

Reproduce the bounded original-strip check with:

```powershell
cargo run --offline --manifest-path analysis/m6.1.5/inventory-tool/Cargo.toml --release --bin query_misses
```

Remaining validation limits: this is one bidirectional long route across 32 original sector IDs plus the separate CP outbound route; it is not all-district/all-road driving coverage. The 605-sector asset inventory, native visibility evidence, spatial sweeps and separate feature captures remain necessary complementary evidence. Original-game screenshot parity and native seam/cache behavior remain unresolved.
