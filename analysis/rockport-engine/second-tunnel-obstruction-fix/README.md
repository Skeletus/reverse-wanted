# Highway 4 tunnel geometry correction

Date: 2026-10-31. Branch: `feature/rockport-engine`.
Reported editor coordinates: `(151.33,222.22,-2030.25)`.

## Result and measured scope

The road-like overlap is **auxiliary reflection geometry submitted to the primary view**, the same underlying omission identified in the first tunnel investigation. The two-instance Highlands exception has been replaced with shared, native-flags-based handling for reflection placements. No new coordinate, sector, instance or solid-key exception is present in the correction.

The BMW completes the new tunnel's approximately **627 m route in both directions**, with **four grounded wheels, zero invalid wheel queries and zero chassis/boundary guard hits**. The adjacent elevated highway passes approximately **143 m in both directions** with the same contact results. The previous Highlands tunnel passes its approximately 640 m route in both directions.

**Physical reproduction qualification:** the identical supported traffic-lane route also passes before the correction. Its vehicle positions and contact/guard states match the post-fix trace. A reflection-caused chassis stop was not reproduced on that lane. The confirmed defect is the incorrect visible reflection surface and its inclusion in the visual obstacle input. This report does not invent a before/after chassis-blockage result. Actual post-fix driving, original ground support, preserved walls/roof and a real sector eviction/reload were nevertheless verified.

## Owning assets and geometry

| Item | Original identifier/evidence |
|---|---|
| Reflection owner | Disk **944**, scene **904**, instance **104**, model **25** |
| Solid | `RFL_CT_REFWALL_28`, key **`4c89a52e`** |
| Placement flags | **`00008042`**; player-view rejection bit `0x2` set |
| Transform | Identity matrix `[8192,0,0,0,8192,0,0,0,8192]`, scale 1/8192 |
| Original XYZ translation | `[174.15327,2021.3545,218.16653]` |
| Viewer XYZ translation | `[174.15327,218.16653,-2021.3545]` |
| Viewer bounds | `[-90.496414,206.42728,-2173.5283]` to `[438.82623,238.76964,-1869.1804]` |
| Draws | `TUN_tile`: **411** triangles; `OBJ_BarrierCONCRETE_01`: **660** triangles |
| Stream location | Disk 944: `0x11b95000`, 1,625,120 bytes; solid: `0x11c99398`, 50,304 bytes |
| Neighbor tunnel owner | Disk **1053**, scene **1013**, with structural shell in scene **1053** |
| Road at reported XZ | Scene **1013**, instance **107**, solid `TRN_CT_ROAD_HIGHWAY4_XX_CHOP_J13_R3`, key `7c6adfdb` |
| Original road collision | Disk **1053**, model/instance **12**, triangle **71**, flags **0**, material **`19db2f1e`**, Y=**219.213866** |

`original-assets.txt` records the independent source directory, placement, matrix, key, solid offset, draw flags and vertex-format decode. `inventory-before.txt` and the sector reports distinguish disk ownership from scene ownership. Bounds alone are ownership candidates; the original triangle intersections and physical traces establish the surface behavior.

At the reported XZ, the legitimate visual road is at Y=219.214866, within approximately **1 mm** of CARP support. The reflection enclosure's `OBJ_BarrierCONCRETE_01` triangle **534** is at **Y=225.185478**, approximately **5.972 m above the road**. The legitimate shell roof is at approximately **Y=226.84442**. At the matched visual reproduction point `(97.09797,-2070.44)`, reflection triangle **501** lies at **Y=222.610905**, only **0.892 m above** the original road at Y=221.718493, visibly covering part of the BMW. See `original-surface-layers.csv` and `surface_layers.py`.

This is not an incorrectly translated elevated road or an erroneous world-coordinate conversion. The original reflection solid and placement decode consistently; the missing per-view classification caused the overlap. All ordinary `TRN_` roads, including `TRN_CT_ROAD_HIGHWAY4_01_*` on the neighboring higher route, retain their original transformations and topology. No geometry was moved, flattened, replaced or used as artificial ground.

## Original-game evidence and shared correction

The exact executable hash still matches the first investigation: `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. `original-hashes.txt` also records both world bundles; all three match the earlier investigation. The installation was accessed read-only.

The matching, previously obtained Ghidra exports are reused in `native/`, with their original provenance and executable hash. No new native execution or fresh REA function export is claimed. Reuse is sufficient because the newly decoded placement uses the same native flags gate:

* **`4fae40`** builds the view descriptor mask. Views 1/2 unconditionally receive bits **`0x12`**.
* **`729120`** normalizes the `0x40` / `0x08000000` alias, then accepts the static flags gate only when `((flags ^ 0xffffff60) & view_mask & 0x080000ff) == 0`.
* **`6bfdd0`** registers the views and invokes the mask builder.

The new `nfsmw_formats::scenery::placement_visible_in_view` transcribes that predicate, including required-present bits and the alias. Unit tests distinguish player and auxiliary views. The asset loader applies it to **reflection solids (`RFL_`)**, using the unconditional player-view mask `0x12`, before primary scene submission. The same scene feeds the editor, standalone and existing visual obstacle adapter. Assets remain decoded and are identified as retained auxiliary-view geometry in sector reports.

`player-view-audit.csv` independently audits the original scenery records in disk sections below 2400: **77,776 placements**, including **45 reflection placements**, all rejected by the native player-view gate. The old fix covered just scene 709 instances 39/42 with flags `00088042`; the new object has flags `00008042`, so copying that exception would not solve the systemic omission.

The category bound is deliberate: the full native mask also rejects event props and other asset categories. Those systems and their activation semantics are outside this task and retain their prior handling. The correction does not apply a new global filter to all 8,766 flagged placements. It handles reflection assets by their native per-view flags, preserving legitimate roads and the existing gameplay scope.

## Before/after captures and contacts

Matched real streamed GPU captures:

* **Before:** `before-contact/blocked-ne.png` — reflection surface visibly overlaps the road and BMW.
* **After:** `after-contact/visual-overlap.png` — ordinary road, car, original posts, walls, ceiling and ducts remain visible.
* **Reported camera position after reload:** `editor-unload-reload/edit-2-sector-1053.png`, actual editor GPU texture, eye exactly `(151.33,222.22,-2030.25)`.

The matched visual reproduction pose was deliberately retained even though it points toward an original median post. Both its before/after physical traces still stop against **`1013:28:XO_PILON_1B_CK_00`**, draw `ARC_RoadDivider_JG.tga_Objects10291`. For example triangle 0, at forward advance 0.1 m / front sphere +1.25 m, contact `(98.24944,222.54909,-2072.2263)`, distance **0.7815632 m**. The reflection surface was not used to explain away that legitimate collision. Attribution is in the corresponding `legacy-obstacle-attribution.csv` files.

The initial exact-Y BMW spawn (`before-reported/`) is approximately 3.006 m above the native road and overlaps legitimate ceiling duct geometry. It has invalid wheel queries and is not a supported traversal fixture. Those ducts were preserved. `before-supported/` uses the original road elevation at the reported XZ and retains valid four-wheel contact in short drives both ways.

The initial slice-centre route (`before-lane`, `before-lane-reverse`, `after-lane`) crossed median openings into original posts. Its route is preserved as `median-exploratory-route.tsv`, with per-run route snapshots. The valid route instead follows a traffic lane five metres from the authored outside road edge, avoiding median posts without removing them.

## Actual driving and regression evidence

The diagnostic driver uses ordinary BMW throttle, brake and steering at 120 Hz. Only the initial pose is placed. There are no route teleports, velocity injections, height corrections, wheel overrides or changes to vehicle physics. CSVs preserve every tick, contacts, invalid queries, guard states and streaming readiness. The diagnostic now supports explicit base/route paths, preserving the previous route and evidence. A bootstrap streaming poll waits for the requested initial region before advancing physical ticks; this is a diagnostic setup change, not a runtime streaming-policy change.

| Trace | Result | Distance from runtime | Minimum grounded after settling | Invalid queries | Obstacle/boundary guard hits |
|---|---|---:|---:|---:|---:|
| `before-edge-lane` | Full tunnel pass | 626.721 m | 4 | 0 | 0 |
| `before-edge-lane-reverse` | Full tunnel reverse pass | 626.964 m | 4 | 0 | 0 |
| `after-edge-lane` | Full tunnel pass | 626.721 m | 4 | 0 | 0 |
| `after-edge-lane-reverse` | Full tunnel reverse pass | 626.964 m | 4 | 0 | 0 |
| `upper-road-ready` | Elevated surrounding road | 142.578 m | 4 | 0 | 0 |
| `upper-reverse` | Elevated road reverse | 142.694 m | 4 | 0 | 0 |
| `previous-forward` | Previous Highlands tunnel | 640.147 m | 4 | 0 | 0 |
| `previous-reverse` | Previous Highlands tunnel reverse | 640.089 m | 3 | 1 | 0 |

The previous tunnel's single reverse query miss is the same pre-existing western-approach limitation recorded in its original investigation. Three wheels remain grounded and the fourth returns the next tick. The new tunnel and elevated-road tests have no such miss.

`baseline-traverse.exe` was built with the previous two-instance selector temporarily restored at the submission call. The shared selector was restored immediately after the baseline/fingerprint binaries were built. This allowed an identical route comparison with the old submission behavior. The final production source contains only the shared reflection rule; `baseline-build.log` records this diagnostic build separately from final build/Clippy results.

## Geometry preservation and real unload/reload

`tunnel_fingerprints` compares complete decoded mesh positions/topology and CARP records in packages **141, 744, 749, 944, 1052 and 1053**. The **only removed submissions** are the two draws of scene 904 instance 104. All **3,104 surviving mesh draw fingerprints** are identical. All **4,614 original CARP triangles**, material keys, model/instance IDs and flags match before/after. Fingerprints use explicitly defined FNV-1a 64-bit byte accumulation; they are comparison checksums, not cryptographic asset authentication. Original SHA-256 hashes are recorded separately.

Installed-asset tests reconstruct the new tunnel twice from independent loaders, retain 360/224 shell triangles and 219/202 road triangles in the two packages, verify CARP ground at the reported XZ, hit both legitimate walls and the overhead duct/roof, and retain the elevated-road mesh. The prior installed Highlands regression also passes.

The real editor test visits **1053 → 749 → 1053**. Its `coverage.json` records actual resident IDs: packages **944 and 1053 are resident, absent at the distant checkpoint, then resident again**. No failed loads or diagnostics occur. Loads increase **13 → 37 → 49**, unloads **0 → 12 → 35**. The initial and revisited tunnel images are byte-identical, SHA-256 `7a7187356b1b7a16de29417dc6b57f441d46209919d5354444e262851863bc04`. The editor document bytes remain unchanged.

The earlier **1053 → 141 → 1053** capture (`editor-reload/`) was a warm revisit; it did not evict the target and is not presented as an unload test.

## Verification and remaining limits

Final checks all pass:

* `cargo build --offline --workspace`: **passed**, `build-final.log`.
* `cargo clippy --offline --workspace --all-targets -- -D warnings`: **passed**, `clippy.log`.
* `cargo test --offline --workspace`: **269 passed, 0 failed, 54 ignored**, `tests.log`. Ignored scenarios are not represented as executed.
* Installed Highway 4 and Highlands tunnel regressions: **2 passed**, `tunnel-regressions.log`.
* `python analysis/rockport-engine/second-tunnel-obstruction-fix/summarize.py`: **passed**; verifies all eight successful traces, retained ground contact, zero guard hits, no route teleport, unchanged supported-lane before/after states, complete six-package mesh/CARP comparisons, native reflection flags, target eviction/reload and identical GPU revisit images.

`verification.json` contains all final measured counts and assertions. `build.log` records the earlier workspace build; the final build follows the last diagnostic CLI edits.

No vehicle physics, transmission, audio, camera algorithm, HUD, renderer architecture, streaming policy or unrelated gameplay system was changed. The editor change only generalizes the existing diagnostic pose/relocation capture entry point. Original files and legitimate road geometry are unchanged.

The physically blocked manual approach reported by the user was not reproduced on the supported traffic lane. The confirmed visual overlap is corrected and full post-fix driving is validated. Only the six named packages were fingerprinted and the named routes driven; no full-map manual traversal or complete original shader/convex-collision parity is claimed. No screenshot attachment was available to this tool session; the retained captures were generated locally. The inherited light-glow cutout/lighting approximation remains outside this geometry correction.
