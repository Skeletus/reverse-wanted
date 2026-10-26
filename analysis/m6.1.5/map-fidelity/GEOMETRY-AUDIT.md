# Independent original-asset geometry audit

The isolated `fidelity` binary uses the production `nfsmw-formats` decoders, then independently compares transformed **indexed** vertices against the original placement AABBs. It reads every one of the 720 resource-directory entries, including every scenery-containing section (605 spatial sectors plus background 2600). No assets were changed and no coordinate offsets or flattening were applied.

## Result and scope

- 77,782 decoded placements were checked. The only unresolved placement is the existing unsupported `SKYDOME_XENON` in background section 2600; its solid vertex-format failure is retained in `decoder-errors.tsv`.
- All **6,792 `TRN_` placements** stay within their original authored AABBs to 0.25 original units. None exceeds that tolerance. This supports the existing vertex/index decoder and affine transform for the decoded road/terrain data; it does not establish native LOD or visibility parity.
- The generic mesh decoder checked index partitions, stream formats, finite coordinates and index bounds for all supported solids. 564 duplicate solid keys had the same names; their presence is recorded rather than interpreted as duplicate live world ownership.
- 1,102 secondary/non-TRN placements exceed the authored AABB by more than 0.25 units. These are retained as separate issues; they do not justify modifying road transforms.
- **76,381 named-road triangle centroids have a stored PAN surface more than 0.25 units above the road at the same horizontal position.** These are full-inventory intersections, not claims that those surfaces should be simultaneously visible. Native scene selection must determine their activation.
- Original collision strips were compared to independently decoded, placed visual road triangles: 243,368 non-flag-8 collision centroids tested; 200,479 have named-road coverage at the same horizontal point. This is more informative than collision self-query tests, but does not cover visually structural models whose names lack `TRN_...ROAD`.

`placement-bounds.tsv` retains all four authored model keys, the selected resource key/name/offset, scene/instance identifiers, raw flags, matrix, translation and both bounds. Selection follows local primary, shared primary, then the first indexed authored alternative. It does not simulate native LOD or visibility. Exact original 64-byte placement records for PAN instances and representative outliers are retained in `placement-byte-evidence.json`, with absolute source offsets.

## Incorrect-hill reproduction candidates

Coordinates below are viewer `[x,height,z]`; tables use original visual `[x,y,height]`, converted by `[x,height,-y]`.

| Road resource | Viewer road point | Overlapping PAN resource | Stored PAN height |
|---|---|---|---:|
| Sector 649, `TRN_CT_ROAD_HIGHLANDS_01_CHOP_F9_R6`, solid offset 238442548 | `[5.6403174,228.94928,-4348.766]` | Sector 197, `PAN_CT_TERRAINA_01`, solid offset 463626604 | 457.28925 |
| Sector 1653, `TRN_CT_ROAD_HIGHWAY1_01_CHOP_P13_R2`, solid offset 358434772 | `[2346.917,171.44148,-3080.1155]` | Sector 297, `PAN_CT_TERRAINA_02`, solid offset 466790712 | 171.94176 |

The first terrain overlap is 228.34 units above the detailed road; the second is 0.5003 units above it. Both road and panorama vertices match their original authored bounds. Together with native selection evidence, this supports correcting concurrent near/far scene submission rather than distorting original geometry. Some large PAN intersections are trees or towers; those must not be described as road hills merely because their vertical projections overlap a road.

The full table `pan-road-intersections.tsv` preserves the highest PAN intersection at every affected road triangle centroid. It includes overlapping LOD road resources and counts stored triangle samples, not distinct locations. The static table remains valid after a renderer selection fix: validation must show that the inappropriate PAN scene is no longer admitted at that location.

**Independent causal validation:** `check-native-pan-selection.py` separately decodes original chunks `0x34152` and `0x34153`, links their 435 selectors to the original polygons, and tests the PAN scene IDs against each point's original visible list. All 76,381 retained highest-intersection samples have exactly one containing selector, and **all 76,381 obstructing PAN scene IDs are excluded** by that selector. There are no ambiguous, uncovered, or allowed samples in that table. The sector-649 point selects region 609 (197 excluded); the sector-1653 point selects region 1613 (297 excluded). Full lists and per-sample results are retained in `pan-native-selection-summary.json` and `pan-native-selection.tsv`. This validates the correction against original metadata, rather than introducing a PAN filename exclusion. The highest-hit table alone does not classify lower overlapping PAN faces.

The follow-up `--all` run closes that lower-layer limitation: **all 91,184 positive PAN-face intersections** above named-road triangle centroids, including lower overlapping faces, are excluded by their unique native selector. No positive intersection is allowed, ambiguous or uncovered. PAN198 contributes 681 excluded intersections; PAN199 produces none above the 0.25-unit threshold. `pan-road-all-intersections.tsv` and `pan-native-all-selection-summary.json` preserve this stronger result. Counts include repeated stored road geometry and are not unique road locations. This is a centroid sampling test, not an exhaustive intersection proof over every triangle interior.

## Visual/collision alignment and unresolved samples

For concrete material key `6ca26f9b`, 34,095 original collision triangle centroids were checked. Of these, 27,096 are within 0.25 units of a named visual road, 36 are between 0.25 and 1 unit, 13 exceed 1 unit, and 6,950 have no matching named-road triangle at their horizontal position. The last category can include roads or structures outside the name filter and is not automatically missing geometry.

Twelve large concrete residuals are in sector **1748**, where the named visual road `TRN_CP_WHITETRASH_ROADA_CHOP_Q8_R1` is 8.83â€“10.72 units below the collision centroid. Example viewer collision point `[3111.9583,68.27344,-3450.125]`, named visual road height `57.558353`, solid offset `392673256`. A bridge/other visual model at the upper level must be ruled out before declaring this a collision error. One additional sample in **1670**, viewer `[3837.625,14.9609375,304.08334]`, differs by 1.39004 units from `TRN_CP_IL_ROAD_A_10_CHOP_P30_R0`. All raw residuals and material keys remain available in `collision-visual-residuals.tsv`.

The expanded all-mesh check in `asphalt-expanded-visual-matches.tsv` resolves **all 12 sector-1748 samples**: they match `TRN_CP_TRAILER02A_CHOP_Q8_R2` at the upper elevation within 0.0062–0.0112 units. The initial name filter omitted this authored trailer surface; no collision or coordinate fix is needed for those samples. The sector-1670 collision triangle 553 is horizontal, flag 0/strip flag 1, instance/model 20, with viewer vertices `[[3834.125,14.9609375,303.625],[3840.375,14.9609375,304.375],[3838.375,14.9609375,304.25]]`. `asphalt-outlier-collision-detail.tsv` preserves the exact decoded records. No contact algorithm was changed.

Further localization resolves the apparent **1.39-unit sector-1670 height discrepancy** as an edge-sampling issue. The 0.359375-square-unit collision triangle centroid is **0.0383467 units outside** the visual `TRN_CP_IL_ROAD_A_08_CHOP_P30_R0` edge. That edge is at height `14.964517`, only `0.0035795` above the collision surface. The vertical ray therefore misses the intended upper A08 surface and selects the lower A10 surface. Adjacent collision triangle 552 directly matches A08 within `0.00358`. Exact nearest visual-edge endpoints are original `[[3834.162,-303.52707,14.964517],[3838.4927,-304.17422,14.964517]]`; the nearest point is `[3837.6306,-304.0454,14.964517]`. See `sector1670-road-edge-distance.tsv`.

Instance 20 comprises 74 nearly horizontal road/curb triangles (32 concrete, 42 asphalt material `19db2f1e`), all flag 0, within viewer bounds `[3805.25,14.785156,268.875]..[3844.5,15.8203125,305.5]`; it is not an isolated floating roof. Testing all four authored visual keys (`sector1670-authored-lod-matches.tsv`) yields the same applicable road/guardrail keys in slots 0â€“2, with no slot-3 resource that repairs or changes the location. The 3.8-centimeter edge difference is observed directly in original decoded assets; quantization/authoring margin is a plausible interpretation, not established native runtime intent. There is no evidence here for a Rust elevation correction. Both original surfaces remain intact.

The ray comparison chooses the closest visual elevation among all named-road faces at that XY; it does not select native wheel contacts, prove road connectivity, or change the finite-contact algorithm. Different supported road layers remain separate triangles.

## Secondary placement anomalies

Sector **907**, scene **907**, instance **204**, `XO_ROOFVENT4_1B_00` (flags `001882e0`) has an identity matrix and zero translation in the stored placement. The decoded mesh lies near the origin, while its authored AABB is around original `[2106,1403,158]`. This creates a 2,106.7-unit bounds discrepancy. Scene offset is `494581328`; solid offset is `494111304`.

Sector **1848**, scene **1808**, instance **146**, `XO_HANGINGWIREPLANEA_1A_00` (flags `00208000`) exceeds its authored bounds by 79.665 units. Native instance flags/runtime activation may explain these secondary records; no speculative transform correction or blanket exclusion was applied by this audit.

`secondary-bounds-outliers.tsv` retains all 1,102 anomalies, including exact flags, full keys, source offsets, both bounds, center displacement and identity-plus-zero-translation classification. The counts are XO 275, XT 460, XB 213, XS 3 and XW 151; 59 have identity-plus-zero translation. `secondary-bounds-summary.json` groups all observed flag values. These flags have not been reinterpreted as a generic exclusion rule.

For 861 of the 1,102 secondary outliers, an authored alternate key fits inside the stored AABB within 0.25 units (XT 427, XB 185, XW 134, XO 115). A smaller low-detail mesh fitting an envelope does **not** prove that it is the native choice at that camera distance. The alternatives and errors are retained per row; no bounds-based LOD switch was introduced. The other 241 cases, including the roof vent, do not resolve by substituting one of the four authored keys.

## Reproduction

```powershell
cargo run --manifest-path analysis/m6.1.5/inventory-tool/Cargo.toml --release --bin fidelity
python analysis/m6.1.5/map-fidelity/summarize-geometry.py
python analysis/m6.1.5/map-fidelity/extract-placement-evidence.py
python analysis/m6.1.5/map-fidelity/check-native-pan-selection.py
python analysis/m6.1.5/map-fidelity/check-native-pan-selection.py --all
cargo run --manifest-path analysis/m6.1.5/inventory-tool/Cargo.toml --release --bin collision_detail
cargo run --manifest-path analysis/m6.1.5/inventory-tool/Cargo.toml --release --bin edge_detail
```

This is original-asset structural evidence, not original-game screenshot parity. Original runtime view comparisons and complete road travel remain separate acceptance requirements.
