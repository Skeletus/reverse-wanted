# Original-geometry feature checkpoints

These five starts extend the existing exact-coordinate `--map-fidelity-checkpoints` harness. They were chosen from decoded original collision triangles and independently transformed indexed visual geometry. The selection evidence below is static; completed short driving and GPU results are recorded in the final section. No world geometry, source game files, vehicle parameters, or ground-contact algorithms were changed.

| Checkpoint | Road point in viewer coordinates | Original structural evidence |
|---|---|---|
| College tunnel | `[1599.33333,107.99935,-886.70833]` | Visual road417/instance93 matches collision460/triangle1047 within0.00350m. Independently decoded tunnel shell460 is at113.28107m,5.28172m above the road. |
| Lighthouse bridge deck | `[3725.125,20.445313,320.54167]` | Road1876/`TRN_CP_IL_ROAD_A_08_CHOP_R36_R0` matches collisiontriangle656 within0.00235m. It lies between the authored `TRN_BRIDGESEAM` limits and the `DRAWBRIDGE` support structures retained in the JSON. The heading follows the deck eastward. The location name is a structural/asset interpretation; no native district naming claim is made. |
| Industrial elevated road | `[2253.45833,132.83854,-931.20833]` | Road221/`TRN_TC_ROADC_CHOP_B21_R1` matches collision221/triangle108 within0.00425m. Separate overpass-shell geometry261 is at128.06772m,4.77082m below the road. |
| Southwest upper road | `[1967.16667,121.85844,597.41667]` | Original roadA and collision548/triangle228 at the top of three road levels. |
| Southwest lower road | `[1967.16667,103.29883,597.41667]` | Original roadC and collision548/triangle775 at exactly the same horizontal position as the upper-road checkpoint. |

At the southwest point, all three original collision levels are retained:103.29883,113.26107,121.85844m. The matching visual roadsC/B/A are at103.30762,113.26703,121.86842m. Corresponding residuals are0.00879,0.00596,0.00998m. The two overpass shells are separate structural surfaces at109.67306 and117.83525m; they are not substituted for road contacts. The middle road remains in the geometry and evidence. Its exact sampled start lacks a sufficiently wide straight corridor, so it is not used as a driving checkpoint; this is scenario selection, not geometry exclusion.

Every selected heading has original collision support at75 sampled points: longitudinal offsets-3 through25m at2m intervals, crossed with lateral offsets-2.4,-1.2,0,1.2,2.4m. The selected height must remain within4m of the starting elevation. This verifies a sampled4.8m-wide straight corridor, not every triangle interior, obstacle clearance, full feature traversal, or actual vehicle contact selection. Existing physical telemetry and streamed GPU captures must provide those separate checks. The TSV spawn is1m above the original road for settling, with no alteration to the road itself.

`feature-evidence.json` preserves collision vertices/IDs/materials, independently indexed visual triangles, scene/placement ownership, solid offsets, other vertical layers, bridge structural references and the exact corridor sampling method. Material keys are retained numerically;6ca26f9b is concrete and19db2f1e is asphalt according to the earlier M6.1 material evidence.35187254 is not assigned a guessed name.

Reproduction from the repository root:

```powershell
cargo run --offline --manifest-path analysis/m6.1.5/inventory-tool/Cargo.toml --release --bin features
python analysis/m6.1.5/map-fidelity/select-feature-checkpoints.py
python analysis/m6.1.5/map-fidelity/finalize-feature-checkpoints.py
```

Then pass `analysis/m6.1.5/map-fidelity/feature-checkpoints.tsv` to the existing `--map-fidelity-checkpoints TSV DIR` executable option. The initial diagnostic teleport is not a continuous journey between the five starts.

## Final short driving and GPU validation

The user-authorized 42-sector ceiling was tested with the existing 384 MiB source-payload budget. Binary SHA-256: `cf2f77c3b2eb1971377b425b49cc6c9ea7f79a795ddfedef70ac17df96682045`. Results are in `after-priority42/feature-driving-summary.json`; per-tick records, streamed residency/visibility snapshots, and PNG captures are under `after-priority42/features/`.

Each start ran 720 normal vehicle-physics ticks: 120 neutral settling ticks followed by 600 throttle-pulse ticks. Initial placement is diagnostic. Physical streaming publication was headless; the same starts were subsequently captured in one persistent GPU renderer. These are short local driving checks, not full tunnel/bridge traversals or a continuous journey between all checkpoints.

| Checkpoint | Horizontal displacement | Path distance | Grounded wheels after settling | Invalid wheel queries | Boundary / obstacle guard ticks |
|---|---:|---:|---:|---:|---:|
| College tunnel | 12.223 m | 15.759 m | 4 throughout | 0 | 0 / 0 |
| Lighthouse bridge deck | 14.416 m | 15.540 m | 2–4; final 4 | 0 | 0 / 0 |
| Industrial elevated road | 14.574 m | 15.714 m | 4 throughout | 0 | 0 / 0 |
| Southwest upper road | 12.480 m | 15.072 m | 4 throughout | 0 | 0 / 0 |
| Southwest lower road | 13.793 m | 14.944 m | 4 throughout | 0 | 0 / 0 |

The bridge's 600 post-settle samples contain 574 with four grounded wheels, four with three, and 22 with two. This transient contact loss remains visible in the evidence; the route is not described as uninterrupted four-wheel contact. No invalid query or guard accompanied it.

The same horizontal starting point successfully retained distinct upper and lower roads. Upper-road contact heights remained 121.76006–122.13517 m after settling; lower-road contacts remained 103.21736–103.33686 m. Both runs kept four wheels grounded, without resolving onto the other level or the intermediate original road. The intermediate road remains a separately decoded original layer and was not driven by these two scenarios.

The tunnel recorded 570 `stream_not_ready` ticks and the elevated-road run 340. Here `ready()` tests every wanted background/prefetch package, so this counter records pending completion of the wider wanted set; it is not equivalent to a missing active wheel surface. Both runs retained four grounded wheels and zero invalid wheel queries. The other three starts recorded zero such ticks. These observations do not establish zero streaming latency or prove that all wanted geometry was present during every physical tick.

All five initial-pose GPU captures are retained. Comparing the industrial image with `after-final/features/industrial-elevated.png` shows restored roadside walls and supporting scenery that were missing in the earlier residency result. The ownership-based comparison in `industrial-residency-comparison.json` confirms that all 30 selected, owned, streamable packages are present at the final industrial capture, rather than inferring coverage from its total count of 42. See `INDUSTRIAL-RESIDENCY-AUDIT.md` for unresolved original scene references and background exclusions. These screenshots do not claim matched original-game rendering parity.
