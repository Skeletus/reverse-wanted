# Industrial elevated-road residency starvation

This independent audit explains missing structural scenery in `after-final/features/industrial-elevated.png`. It reads the original L2RA visibility tables and reuses the completed placement inventory for all 947 scene-to-disk ownership pairs. It does not modify production code or original assets.

The checkpoint viewer position `[2253.4583,133.83855,-931.2083]` uniquely belongs to original selector **221**. Its 42 scene IDs resolve to **30 disk packages**, plus eight original scene references with no owner in the decoded scenery inventory. The capture has 20 resident packages but only **eight** are in this original visible package set. Twelve resident packages are not visible:459,464,474,477,948,961,971,972,1621,1658,1678,1852.

The missing package **261** is the exact owner of the previously identified highway overpass shell. It contains 30 TRN placements, is selected by native scene visibility, and its terrain AABB contains the checkpoint. Its decoded source payload is 4,001,764 bytes. This is a residency failure after correct visibility selection, not an absent original model or an elevation correction.

Other omitted structural owners include:

| Disk | Native visible | Package AABB distance | Terrain placements | Representative original geometry |
|---|---|---:|---:|---|
| 258 | Yes | 0 m | 5 | College/industrial highway terrain |
| 261 | Yes | 0 m | 30 | Industrial highway overpass shell and highway terrain |
| 462 | Yes | 18.53 m | 8 | College/industrial highway continuation |
| 458 | Yes | 86.24 m | 2 | Original terrain and highway structure |
| 465 | Yes | 155.63 m | 8 | College highway overpass and bus-station terrain |
| 463 | Yes | 257.73 m | 8 | Industrial highway overpass continuation |

At this exact checkpoint, the twelve invisible resident packages have AABB distances around 151–354 m. They are not falsely pinned within the 12 m contact radius here. The observed code sorts **all region-owner disks before every non-region-owner disk**, so distant invisible region owners outrank nearby visible structural owners. Changing only the distance metric while retaining that global priority category would not resolve this starvation.

Polygon distances remain useful for collision-prefetch ownership:disk464 owns region424 at242.79 m;961 owns921 at241.15 m;972 owns932 at335.37 m. The actual road owner221 has polygon distance zero. Non-region structural owners such as261 legitimately have no selector polygon of their own; they must remain eligible through the selected original visible-scene lists. Exactly **20 visible packages** have package-AABB distance below the current450 m load radius at this checkpoint. Thus visible-first local admission can restore this local selected set without changing the current20-package cap. This is a scheduling inference from original metadata; the repaired renderer must confirm it with another capture.

## Bounded package-budget feasibility

All 30 visible packages at this point total **201,413,680 decoded source-payload bytes** (192.08 MiB). The captured residency uses301,082,856 prepared GPU payload bytes; its corresponding static source-payload sum is323,078,520 bytes. These are distinct pipeline measurements and should not be called identical GPU usage. The twelve invisible resident packages alone sum to204,980,664 static source-payload bytes.

Across all435 original selectors, owned visible-package counts range from1 to42. Of these,272 exceed20 packages and37 exceed32. The largest list is region409 with42 packages and352,141,524 decoded source bytes. Every individual selector's owned-package sum remains below the existing384 MiB source-payload budget; the maximum is387,200,004 bytes (369.26 MiB), for region406.

This does not prove that camera/player/look-ahead unions or retained transition contacts fit that budget. It excludes allocation overhead, shared caches, CPU collision memory and unowned original scene references. It provides measured justification for considering a higher bounded package-count ceiling while preserving the byte budget, if complete native visibility residency is later required. It does not justify whole-map residency or raising memory budgets blindly.

The eight unowned scene references at selector221 are2236,2240,2431,2452,2457,2531,2552,2557. Their purpose is unresolved here; the audit does not invent corresponding geometry.

## Reproduction and exact evidence

Run `python analysis/m6.1.5/map-fidelity/audit-industrial-residency.py` and `python analysis/m6.1.5/map-fidelity/audit-visible-package-budget.py`. The outputs `industrial-residency-audit.json` and `visible-package-budget-audit.json` retain every package's ownership, distance, size and selection/residency state, and all435 selector totals. The audited capture remains the before-fix evidence even if production scheduling changes afterward.

## Verified priority and bounded-cap comparison

The final implementation uses the user-authorized **42-sector ceiling with the existing 384 MiB source-payload budget**. `industrial-residency-comparison.json` independently joins each capture's selected scene IDs to the original 947 scene-to-disk ownership pairs and then compares actual resident disk IDs. All three captures select the same original scene set.

| Capture stage | Resident disks | Selected streamable owners resident | Selected streamable owners missing | Prepared GPU payload | Meshes admitted by original scene selection |
|---|---:|---:|---:|---:|---:|
| Before priority fix (`after-final`) | 20 | 8 / 30 | 22 | 301,082,856 bytes | 873 |
| Priority fix, 20-sector cap (`after-priority`) | 20 | 20 / 30 | 10 | 155,907,696 bytes | 1,123 |
| Priority fix, 42-sector cap (`after-priority42`) | 42 | **30 / 30** | **0** | 375,161,536 bytes | 1,376 |

All snapshots have zero pending upload sectors. The 20-sector priority correction admits the nearby structural packages, including 261, and removes invisible packages from that local snapshot. Its remaining missing selected owners are 190,195,387,390,398,460,1891,1895,1898,2069. The 42-sector capture contains every one of the 30 selected streamable owners, plus 12 additional resident packages retained for the streaming plan. The evidence establishes actual owner membership, not merely a larger resident count.

Visual inspection of the original and final industrial captures confirms restoration of the roadside walls and supporting scenery beneath the visible street. The final image is `after-priority42/features/industrial-elevated.png`. Its runtime binary SHA-256 is `cf2f77c3b2eb1971377b425b49cc6c9ea7f79a795ddfedef70ac17df96682045`; the comparison JSON also retains each PNG's SHA-256.

The 30/30 claim explicitly excludes global unsupported background 2600 and preserves the eight original selected scene IDs without decoded scenery owners. It is checkpoint visibility coverage, not a claim that every world transition, unidentified scene reference, or original rendering behavior is now complete. The final short driving result at this position has zero wheel-query failures and zero boundary/obstacle guard ticks; see `FEATURE-CHECKPOINTS.md` for its pending-background-readiness qualification.
