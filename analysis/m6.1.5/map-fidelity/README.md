# M6.1.5 Rockport map fidelity

The confirmed panorama-over-road defects and the sector1957 publication failure are corrected. Original road vertices, transforms and collision strips were preserved. Native scene visibility now controls which streamed scenery is drawn. This is **not a declaration of complete original-game visual parity or unrestricted traversal of every road**.

The 2026-10-23 continuation additionally corrects residency starvation of visible road structures. A normal-input **10,808.39m outbound-and-return drive through32 original sector IDs passed**, returning to Rosewood without obstacle/boundary guards. Three brief wheel-query failures were localized to a sub-3mm seam in the original decoded sector311 collision geometry, not a missing resident package. Native seam handling remains unresolved. The latest tested binary is `after-priority42/nfsmw-drive.exe`, SHA256 `cf2f77c3b2eb1971377b425b49cc6c9ea7f79a795ddfedef70ac17df96682045`.

This work resumed on 2026-10-23 from the retained source, binaries and evidence. The workspace has no `.git` directory; `git status` and `git log` report that it is not a repository. No uncommitted work was discarded. `before-source/` and `source-before-sha256.json` preserve the fidelity-session pipeline baseline.

## Corrections and original evidence

| Problem | Cause and correction | Evidence |
| --- | --- | --- |
| Artificial raised terrain over roads | Whole-world AABB residency admitted panorama scenes outside their original visibility regions. Decode original515 polygons and435 linked visibility lists; select by camera XY and preserve scene ownership through GPU batching. Filter drawing per original scene, independently of disk residency. No flattening or coordinate offsets. | [Native findings](native/NATIVE-FINDINGS.md), [geometry audit](GEOMETRY-AUDIT.md) |
| Roads absent in sector1957 | Missing texture61a56b42 on four FishMarket ramp triangles rejected the entire package. A narrowly identified material exception preserves every original triangle and reports its neutral diffuse/vertex-color appearance limitation. Unknown structural-resource failures still reject loading. | [Original material records](ramp-materials.json), [bounded full-install search](ramp-texture-full-install-search.json) |
| Free-roam roadblocks | Race/player/traffic/locked progression barriers were treated as permanently active scenery and chassis obstacles. Exclude the three identified barrier families for this free-roam milestone; preserve all source references and log every instance. | [Activation records](native/barrier-activation-records.json), [per-instance exclusions](full-world/instance-exclusions-and-material-limitations.tsv) |
| Ghost GPU residency after cancellation | An update batch containing `Load141` followed by `Unload141` processed all unloads before loads and resurrected141. Coalesce to the last mutation per sector before eviction/upload. | Renderer regression in `nfsmw-render/src/lib.rs`; before1653 capture had21 GPU sectors, corrected capture has17 |
| False legacy obstacles from panoramas | Background render triangles were also supplied to the approximate chassis/camera obstacle adapter. PAN/PANORAMA render geometry no longer creates these obstacles. Original collision strips and wheel-contact algorithms remain intact. | `nfsmw-drive/src/streaming.rs`, matched physical traces |
| Missing visible road structures | The planner ranked every road-region package ahead of selected structural packages. At the elevated-road fixture,12 invisible packages displaced nearby supports. Rank local original road polygons/actual nearby resident ground first, selected scenery next, then optional road prefetch. The original linked lists reach42 packages, so the user approved a42-package cap while retaining384MiB source payload, one worker, GPU publication gating and renderer limits. | [Independent residency audit](INDUSTRIAL-RESIDENCY-AUDIT.md), [matched package ownership](industrial-residency-comparison.json), installed regression including hidden collision owner1877 |

The native addresses establishing the correction are `731e70` (visibility registration), `72ca00` (list selection), `731870` (scene submission), `729b20`/`7247e0`/`460000` (nearest polygon and linear distance), and `6beeb0`/`6bef90` (placement matrix/translation). The original34151 configuration sets40, correcting an earlier analysis that inspected only the static initializer10. Scene IDs cannot be equated with disk package IDs. Full exports and source identity are in [native/](native/NATIVE-FINDINGS.md).

## Coverage and geometry validation

- [All605 registered-sector statuses](sector-validation-status.csv):605 successful visual decodes,605 successful ground builds,47,296 original-ground self-query probes with zero missing contacts or height mismatches. The1,240 overlapping-material differences remain reported; native overlap precedence is not reconstructed by this test.
- All6,792 original TRN placements fit their authored bounds within0.25 world units. Native matrix evidence agrees with the existing transforms. Original geometry was not reshaped.
- All91,184 sampled PAN-face intersections above named-road triangle centroids are excluded by the original linked visibility selector. These are stored triangle samples, including duplicates, not91,184 distinct roads or an exhaustive triangle-intersection proof.
- An independent visual/collision comparison examined243,368 original collision centroids. Apparent large residuals at1748 resolve to authored upper trailer surfaces. The apparent1.39-unit discrepancy at1670 is a centroid3.8cm outside an upper visual road edge; its height agrees with that edge within3.6mm. Both original surfaces remain unchanged.
- All379 ground candidates and3,628 retained route points have one original linked selector. One ground candidate's containing collision package is absent from that selector's visible scenes, demonstrating why visibility cannot substitute for collision ownership.
- All605 packages stay registered. Four packages—191,194,399,1593—contain eight panorama placements and are not referenced by the authored visibility lists. Their absence from ordinary drawing is documented native selection, not a geographic allowlist.

See [validation summary](VALIDATION-SUMMARY.json), [coverage review](native/coverage-review.md), and [geometry audit](GEOMETRY-AUDIT.md). The separate global sky package2600 remains outside the605-sector spatial registry; its unsupported SKYDOME_XENON vertex format is unchanged.

The refreshed original-road graph has178,798 unique triangles,441 cross-sector shared-edge pairs and a166,244-triangle spawn component. Sector1957's restored roads are included. [Connectivity outputs](continuity/road-connectivity.txt) retain185 components; exact shared-edge welding does not resolve T-junctions, tire clearance or every native road connection. This graph is supporting evidence, not a driveability certificate.

## Captures and driving

Exact-coordinate baselines are preserved under `before/`; earlier corrections under `after/` and `after-final/`; the20-package priority experiment under `after-priority/`; the approved42-package implementation under `after-priority42/`. The historical `after-final/` snapshot SHA256 is `0f290d8c1c662ebe85e7fa0744e7deccac6b985f53136d7f9319201c7713f004`; it predates the subsequently discovered residency defect. No earlier outputs were overwritten or relabeled.

| Location, viewer coordinates | Before | Corrected |
| --- | --- | --- |
| Highway1653 `[2346.917,171.44148,-3080.1155]` | [PAN covers road](before/pan-captures/pan-highway-1653.png) | [Original asphalt visible](after-priority42/matched/pan-highway-1653.png) |
| FishMarket1957 `[4720.3335,8.541016,-199.79167]` | [Package absent](before/captures/fishmarket-1957.png) | [Original paved geometry restored](after-priority42/matched/fishmarket-1957.png) |
| Rosewood847 `[1967.8698,149.7565,-1826.6924]` | [Event barrier](before/captures/cp-stuck-847.png) | [Free-roam road](after-priority42/matched/cp-stuck-847.png) |
| Rosewood reference `[373,168,-2468]` | [Baseline](before/captures/rosewood-reference.png) | [Native scene selection](after-priority42/matched/rosewood-reference.png) |
| Elevated road `[2253.4583,133.83855,-931.2083]` | [Missing walls/support](after-final/features/industrial-elevated.png) | [Restored original structures](after-priority42/features/industrial-elevated.png) |

The matched847/150 physical fixtures change from201 obstacle-guard ticks each to zero, travelling about13m with four wheels grounded. The1957 fixture changes from2,880 failed wheel queries and falling to zero failed queries with four-wheel support. Its later fence collision is preserved. The649 fixture retains its genuine guardrail collision. The highway1653 physical traces retain their original positions while the visual obstruction is removed. See [baseline reproduction](BASELINE-REPRODUCTION.md) and [paired metrics](paired-intermediate-physical.json); the latter explicitly records the intermediate binary rather than relabeling it as final.

The original-road route from141 to464 passed **2,836.64m through17 sectors**, including972→961→464, with zero obstacle/boundary guards and no sampled streaming errors. The retained TC route reached waypoint568 but ran into an authored crash barrel at `[1409.3811,155.7909,-1696.6262]`. The road continues beside it. The exact reverse CP route failed its180-degree endpoint turn. Those are test-route clearance limitations, not evidence of missing roads; neither is counted as a successful return route. Continuing validation is retained in `resumed-validation/`.

The diagnostic route was refined within original indexed road triangles using the existing obstacle-clearance geometry. No barrel, railing or world vertex was removed. The final42-package implementation completed **10,808.39m through32 sectors over462,880 physics ticks**, including the physical turn at244 and return to Rosewood. It recorded zero obstacle/boundary guards, zero fully airborne ticks after settling, and three invalid wheel queries near `[1648,92.2,-120]`, encountered in both directions. Minimum grounded wheels was two. Exact source attribution and every failure are retained in [resumed validation](resumed-validation/VALIDATION-RESUME.md); do not describe this as zero-query-failure driving. The initial placement was followed exclusively by normal steering/throttle/brake inputs. These long-route runs use headless CPU publication; real GPU residency is tested separately.

Five feature fixtures provide real streamed GPU captures plus720 physical ticks each: [tunnel](after-priority42/features/college-tunnel.png), [bridge](after-priority42/features/lighthouse-bridge-deck.png), [elevated road](after-priority42/features/industrial-elevated.png), and [upper](after-priority42/features/southwest-upper-road.png)/[lower](after-priority42/features/southwest-lower-road.png) roads at identical initial horizontal coordinates. All have zero invalid wheel queries and zero guards, travelling12.22–14.57m horizontally. The bridge briefly has two or three grounded wheels, then finishes with four; all other fixtures retain four after settling. Upper contacts remain121.76–122.14m and lower contacts103.22–103.34m. These are short local drives, not traversal of entire structures. Pending background requests are reported separately from missing contacts. See [feature evidence](FEATURE-CHECKPOINTS.md) and [per-tick summary](after-priority42/feature-driving-summary.json).

Six additional isolated-sector GPU fixtures in [full-world/](full-world/RESULTS.txt) completed, but isolated screenshots/short drives do not establish continuous traversal or named-district coverage. No matching original-game camera recordings were captured for these points. Comparisons are against original assets, native selection metadata and the prior reconstruction.

## Streaming, resources and regressions

The latest605-sector audit and26 headless residency checkpoints passed. Peak residency was41 sectors; peak visual source payload396,726,516bytes. Settle latency was median1,277.5ms and maximum3,558ms under the recorded run. Process working set ranged218,038,272–494,059,520bytes. There were389 loads and363 unloads. Both completed return-to141 endpoints had26 sectors,375,405,644 source bytes and256,864 aggregated collision/obstacle triangles; working set decreased from326,512,640 to322,887,680bytes. The cold start had25 sectors before size-aware packing stabilized. These bounded sweeps do not establish indefinite leak freedom. See [resource measurements](resource-summary.json). Some validation processes overlapped; timing is observational, not an isolated performance benchmark.

The latest continuous return route peaked at42 sectors and402,645,812 source bytes,7,372bytes below384MiB. Process working-set peak was359,018,496bytes and private-byte peak378,359,808bytes.605 loads and579 unloads are **events**, not605 distinct sectors driven. At the industrial fixture, exact scene-owner joins show selected package residency improving from8/30 to20/30 with priority alone, then30/30 with the approved count cap. Its measured GPU payload is375,161,536bytes with zero pending uploads. GPU capture files report actual buffer/texture payload accounting, excluding driver allocation overhead. [GPU summary](gpu-final-summary.json) distinguishes this from CPU source accounting.

Nine additional [persistent GPU checkpoints](after-priority42/gpu-revisits/SCOPE.txt) completed with no pending uploads. The two completed returns to141 have identical27-sector/2,621-mesh/376,891,264-byte payloads and exact resident ID lists. Both930 visits have identical33-sector/2,621-mesh/342,449,440-byte payloads and ID lists. Initial cold141 had26 sectors; the later bounded retained set adds the previously visited197 panorama package, which remains excluded from drawing by native visibility. These captures exercise real upload/eviction/revisit behavior; their placed poses are not the continuous route.

Workspace regression:249 passed,0 failed,51 ignored in [regression-priority42.log](regression-priority42.log). Original-installed visibility and FishMarket tests separately passed earlier. The new installed regression verifies priority of221/261/258 and retention of valid1877 ground despite native visual exclusion; [installed result](residency-priority42-installed.log) passes. [Clippy](clippy-priority42.log) passes all selected targets with `-D warnings`. [Source preservation](source-preservation.json) confirms the BMW vehicle crate, ground-contact adapter/material implementation, audio, native camera and HUD sources retained their saved hashes. Drive integration supplies the existing camera position to world visibility; additional route counters never feed physics or steering calculations.

## Remaining limits

1. Full native LOD/shader equivalence and original-game screenshot parity remain unproven. The current highest-available model-key policy is retained.
2. There are1,102 secondary/non-TRN placement bounds anomalies, with exact IDs, coordinates, keys and flags in [secondary-bounds-outliers.tsv](secondary-bounds-outliers.tsv).861 have smaller alternate LODs fitting the bounds; this is not evidence to substitute them. No arbitrary coordinates or blanket secondary exclusions were introduced.
3. Sector1957 retains the explicitly reported texture61a56b42 appearance limitation. Other pre-existing secondary texture approximations remain listed per sector in the status CSV and material report.
4. Native visibility containment and fallback are implemented; two minor fallback-history differences remain outside the4,007 sampled positions. Residency/lookahead remains the bounded Rust policy, not a full emulation of native scheduling. See [source review](native/source-review.md).
5. The verified return route and local feature drives do not cover every road or every original district connection. The three wheel-query failures fall0.611–2.995mm outside original sector311 triangle364/369 edges. A raw scan of all720 directory entries/243,429 collision triangles finds no containing triangle at those anchors, before height or flag filtering. Native handling of this seam/cache remains unresolved; no contact tolerance, welding or fabricated ground was introduced. Native transition-list unions plus collision prefetch can exceed the byte budget even though each individual visible list fits; no full-map residency-completeness claim follows from the42-package cap.
6. Original convex obstacle response remains unsupported. No traffic, police, races, career logic, new collision-response physics or unrelated gameplay was added.

## Reproduction

Original installation remains read-only. Run from the repository root:

```powershell
$env:NFS_MW_ROOT='D:\NFS MW\Need for Speed Most Wanted 2005'
cargo test --offline --workspace
cargo test --offline -p nfsmw-formats original_visibility -- --ignored
cargo test --offline -p nfsmw-sector-viewer fishmarket_keeps -- --ignored
cargo test --offline -p nfsmw-drive original_industrial_visibility -- --ignored
cargo clippy --offline -p nfsmw-drive -p nfsmw-sector-viewer -p nfsmw-render -p nfsmw-vehicle -p nfsmw-formats --all-targets -- -D warnings
python analysis/m6.1.5/map-fidelity/summarize-fidelity.py
```

Use the preserved binary with `--map-fidelity-checkpoints <TSV> <new-output-directory>` for matched fixtures, or `--rockport-validation <new-output-directory>` for the all-sector audit and residency sweeps. Preserve existing output directories. `Run Rockport Free Roam.cmd` builds/runs the working implementation.
