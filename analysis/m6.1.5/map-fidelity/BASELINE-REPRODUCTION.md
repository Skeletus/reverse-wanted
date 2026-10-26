# Matched-coordinate baseline reproduction

The pre-fix executable is preserved as `before/nfsmw-drive-coordinate-baseline.exe`, with executable and source hashes beside it. It adds diagnostic tooling but retains the pre-fix world decoding, assembly, visibility, and obstacle selection. The earlier delivered executable is separately preserved as `before/nfsmw-drive-baseline.exe`.

Reproduce against the installed game, read-only:

```powershell
& analysis/m6.1.5/map-fidelity/before/nfsmw-drive-coordinate-baseline.exe --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005' --map-fidelity-checkpoints analysis/m6.1.5/map-fidelity/checkpoints.tsv analysis/m6.1.5/map-fidelity/before/captures --no-audio
& analysis/m6.1.5/map-fidelity/before/nfsmw-drive-coordinate-baseline.exe --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005' --map-fidelity-checkpoints analysis/m6.1.5/map-fidelity/pan-checkpoints.tsv analysis/m6.1.5/map-fidelity/before/pan-captures --no-audio
```

The first run intentionally exits with an asset error for1957, after preserving all four GPU captures. The PAN run exits successfully. An exit code only describes diagnostic execution; it does not certify geometry fidelity.

## Road-blocking race barriers

The exact previous long-route failure coordinates reproduce the block:

|Fixture|Sector|Position|Yaw|Obstacle-guard ticks in720-tick trace|Invalid ground queries|
|---|---:|---|---:|---:|---:|
|CP route stop|847|`1967.8698,149.7565,-1826.6924`|-2.32055|201|0|
|TC route stop|150|`1550.7448,143.8111,-2228.8877`|-0.78506|201|0|

Both cars finish at the same X/Z coordinates, with four grounded wheels and zero boundary guards. Original road support is available; the obstacle path blocks motion.

`before/captures/legacy-obstacle-attribution.csv` reproduces the existing body's three sphere queries against decoded triangle geometry, preserving exact source mesh/triangle ownership. It finds `XO_TRACKBARRIERTRAFFIC_1B_00` in both locations:

- Sector847: scene807, placement86, `SFX_TrackBarrierNeonArrow_Solid_Objects10571`, triangle0. Advancing only0.05m from the stuck pose places the front sphere0.783119m from this triangle, below the existing0.82m guard radius. The companion `TrackBarrierNeonArrow_Objects10569` also intersects further ahead.
- Sector150: scene110, placement113, `TrackBarrierNeonArrow_Objects10569`, triangle0. At0.05m ahead the distance is0.819763m, also inside the guard radius.

The CP GPU image visibly shows large black/yellow directional arrows blocking the street. These are event barrier resources rather than road-support triangles. Attribution duplicates the existing geometry predicate for diagnosis only; it does not change collision response. Event activation semantics require separate executable evidence or an explicitly documented temporary exclusion.

## Missing fishmarket sector

Sector1957 fails visual assembly because structural resource `FISHMARKETRAMPB_CHOP_S17_R0` requests primary texture key`61a56b42`. The baseline records this exact error both for its own-sector asset audit and normal streaming.

At original collision-candidate position `(4720.3335,8.541016,-199.79167)`, the runtime cannot publish the failed visual/collision sector. The six-second trace records2880 invalid wheel queries, zero grounded wheels at the end, and vehicle Y falling to-233.63971. The GPU capture at the initial pose shows missing local world surface despite distant buildings and neighboring roads. The missing surface is not repaired with a synthetic plane.

## PAN terrain over detailed roads

Independent decoded-asset analysis nominated these original road-triangle centroids:

|Detailed road|Position|Overlapping PAN resource|Decoded vertical separation|
|---|---|---|---:|
|Sector649, `TRN_CT_ROAD_HIGHLANDS_01_CHOP_F9_R6`|`5.6403174,228.94928,-4348.766`|Sector197, `PAN_CT_TERRAINA_01`|228.340m above road|
|Sector1653 highway|`2346.917,171.44148,-3080.1155`|Sector297, `PAN_CT_TERRAINA_02`|0.500m above road|

The matched PAN fixture captures both yaw0 and yawπ at each centroid. The sector1653 forward baseline visibly shows a coarse gray terrain-like surface covering the foreground road and intersecting detailed highway geometry. Sector649's very high overlapping layer is not directly framed by the forward chase image; its presence is established by the separate asset intersections, not claimed from that image alone.

At1653 both six-second physical traces retain original ground queries with no failures or obstacle guards despite the incorrect visual surface. This distinguishes visible assembly defects from missing original wheel support. At649 the yaw0 diagnostic direction encounters263 obstacle guards; yawπ does not. These headings are diagnostic views, not authored navigation directions, so the yaw0 block alone does not prove an additional road defect.

The sector141 reference image also shows a coarse grassy bank and tree silhouettes overlapping the detailed town horizon. Before/after captures must retain identical checkpoint coordinates and headings to evaluate the visibility changes.

## Evidence boundaries

`asset-layers.csv` contains actual vertical triangle intersections in a5×5 grid around each nominated source-sector point. `legacy-obstacle-attribution.csv` examines nearby registered sectors and records the existing sphere/triangle predicate at the original pose and up to1m ahead. Each physical trace contains120 neutral settling ticks followed by600 ticks of ordinary accelerator/brake pulses targeting3m/s; no velocities are injected. The later GPU stage resets to the exact initial diagnostic pose and uses one real persistent streamed renderer. It does not capture the physical trace's final pose.

These screenshots are Rust-runtime captures. No matching original-game camera capture or complete visual parity is claimed. Full source data, unsupported dependencies, guards, and failures remain preserved rather than edited out of the baseline.
