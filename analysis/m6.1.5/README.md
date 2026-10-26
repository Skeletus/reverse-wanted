# M6.1.5 — Rockport world expansion

Status: full spatial inventory integrated; complete Rockport driving acceptance is NOT established. Original installation was read only. No traffic, police, races, events, destructible behavior or new vehicle dynamics were added.

**Continuation, 2026-10-23:** the current implementation and verified results are in [map-fidelity/README.md](map-fidelity/README.md). Native scene visibility fixes the confirmed panorama-over-road defects; FishMarket1957 now loads with a precisely documented four-triangle material limitation. All605 spatial packages decode. The subsequent residency correction prioritizes selected local structures over remote road packages. The user approved raising the package-count cap to42 while retaining the384MiB source-payload budget; measured native lists reach42 packages. See [residency evidence](map-fidelity/INDUSTRIAL-RESIDENCY-AUDIT.md). The sections below preserve the earlier expansion-stage evidence and its original failures/resource measurements; they are not the latest fidelity acceptance results.

## Run

Open `Run Rockport Free Roam.cmd`. Ordinary interactive BMW driving now streams Rockport; `--rockport` enables streaming for scripted runs. `--rosewood` remains a compatibility alias. Original sector141 spawn and BMW setup remain.

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo run --offline -p nfsmw-drive -- --game-root $env:NFS_MW_ROOT --rockport
```

## Implementation

Replaced the embedded174-sector geographic allowlist with the installed scenery inventory:606 discovered scenery sections,605 registered spatial sections. The content-checked2600 sky/aircraft package has global bounds and no collision; it remains in the audit but is not a terrain residency sector. Its special sky format remains unsupported.

Existing scheduling retains one worker, GPU publication gating, velocity prefetch,450m load/650m keep radii,20-sector/384MiB scene-payload limit, and independent renderer64-sector/512MiB safety cap. Shared caches retain their prior limits. There is no whole-map GPU allocation.

Original collision/material availability expands with that same registry. Null/missing CARP material keys now resolve to the original unknown surface, based on bounded native evidence. Corrupt genuine layout data still fails. Visual-only sectors have empty collision residency without phantom surfaces. A transition with no GPU-published sectors produces an unloaded collision world with no residency/contacts, avoiding stale surfaces or misleading load errors.

Render transforms, obstacle policy, camera/HUD, audio, tire forces, suspension, rigid body, torque/transmission, finite-surface fix and retention-call ABI remain. Vehicle-library additions only construct empty world states; dynamics arithmetic is untouched. Route validation now fails after a load timeout instead of repeatedly waiting forever, and derives its simulation limit from route length.

## Evidence index

| Deliverable | Evidence |
|---|---|
| Rosewood audit and expansion plan | [AUDIT.md](AUDIT.md) |
| Original section IDs, offsets, hashes, geometry and materials | [INVENTORY.md](INVENTORY.md), [rockport-inventory.json](rockport-inventory.json), [sector-inventory.tsv](sector-inventory.tsv) |
| Native selection evidence and unresolved ID mapping | [NATIVE-AUDIT.md](NATIVE-AUDIT.md) |
| Original null/missing material correction | [MATERIAL-LOOKUP-FIX.md](MATERIAL-LOOKUP-FIX.md), [material-regression.log](material-regression.log) |
| Original road graph and generated routes | [visual-connectivity/summary.json](visual-connectivity/summary.json) and road-route TSVs |
| All-sector visual/ground audit and residency measurements | [validation-final/RESULTS.txt](validation-final/RESULTS.txt) and CSVs |
| Physical local boundary crossings | [BOUNDARY-VALIDATION.md](BOUNDARY-VALIDATION.md), [boundary-driving/RESULTS.txt](boundary-driving/RESULTS.txt) and CSV traces |
| Long continuous-route attempts | [route-cp/route-check.txt](route-cp/route-check.txt), [route-tc/route-check.txt](route-tc/route-check.txt) |
| Reproduction and evidence boundaries | [validation-method.md](validation-method.md) |
| Actual persistent-renderer snapshots | `gpu-streaming-final/`; initial failing run retained in `gpu-streaming/` |

## Coverage and driving

All720 original resource directory entries were inventoried.606 contain scenery.604 visual sectors decode;2600 is the unsupported environment package and1957 fails closed on missing structural ramp texture61a56b42. The texture key occurs only in its model reference in the searched TRACKS/GLOBAL BUN sources; that is not proof of absence from every possible runtime source. No replacement road texture was invented and no structural-texture guard was removed.

All606 collision/material builds passed, covering243,429 original triangles and45,815 explicitly unsupported convex records.47,296 stratified finite-surface centroid probes had zero missing contacts, height-window mismatches or nonfinite normals.1,240 material differences at overlapping surfaces remain separately reported; exact native overlap precedence is unresolved. Narrow query windows do not certify wheel behavior on every stacked road.

The visual graph has178,608 unique named road triangles. Its166,054-triangle spawn component spans342 sections across CT/TC/CP authoring families, with438 shared-edge sector pairs overall. These names are not native district enums. The proposed longest route crosses39 sections. Collision-edge matching finds4,183 cross-sector seams, but exact-edge matching can miss T-junctions; its smaller spawn component is not proof of disconnected roads.

Actual short driving passed in both directions across961/972 and475/1645, each straddling the former Rosewood allowlist. Path distances were7.38m/7.25m and5.93m/8.69m with zero obstacle or boundary intervention. PASS required30 consecutive ticks with at least3 grounded wheels, at least3m beyond the original shared edge, and support in the destination sector. Only initial poses were placed; subsequent motion used unchanged vehicle physics and normal inputs. CPU publication was simulated. These demonstrate local exit/return connections, not a complete journey from the cafe.

The long CP-target route stopped at waypoint467 after332.841 simulated seconds in sector847, at an obstacle with zero artificial-boundary steps. The TC-target route stopped at waypoint364 after250.203 seconds in sector150, also at an obstacle with zero boundary steps. Both were still within Rosewood. A visual triangle route is not a clearance guarantee; obstacle behavior was not weakened to make tests pass.

Six single-sector GPU capture subprocesses succeeded (141,1864,1763,1508,769,930). That means image generation succeeded, not that all short physical traces were guard-free: several include contact loss, drops or obstacles. Dedicated persistent-renderer captures separately exercise actual GPU publication and eviction.

## Resources and regression

All26 headless residency checkpoints settled without streaming errors. Maximum20 sectors;242,235,548 source-payload bytes.272 loads/252 unloads,925ms median/2136ms maximum settle time. Observed process working set260,665,344–477,929,472 bytes. Both pass endpoints had20 sectors,242,235,548 bytes and164,141 resident collision/obstacle triangles; working set decreased from322,457,600 to316,674,048 bytes on second return. See `validation-final/resource-summary.json`. These bounded runs show no duplicate residency or endpoint growth, not an unlimited-duration leak proof. Headless publication is simulated; these are not GPU latency numbers.

Workspace regression:245 passed,0 failed,48 ignored by the default run. The installed605-sector inventory check and all18 original material-key checks also passed. Strict Clippy passed for drive, renderer, sector loader and vehicle with all targets and warnings denied. Logs: `installed-inventory-test.log`, `installed-material-test.log`, `clippy-final.log`. Actual GPU payload accounting excludes allocation/driver overhead and is reported separately.

## Persistent GPU streaming results

All9 checkpoints were rendered using one persistent GPU renderer, including six distinct original regions and repeated141/930 visits. Peak20 sectors and244,209,884 GPU payload bytes (~232.9MiB), with zero pending uploads/reservations at captures. Decode+upload readiness took2415.666–5638.125ms per diagnostic relocation (not normal-frame latency). All three141 captures had exactly229,135,820 GPU payload bytes; both930 captures had152,682,508 bytes, with identical sector IDs and no duplicated residency. See [GPU-RESULTS.json](GPU-RESULTS.json) and `gpu-streaming-final/` images/telemetry.

The overall GPU command intentionally returns failure: sector1957's unresolved texture was encountered near1864. That single error remains sticky in later telemetry; it is not eight different failed assets. Later captures were retained to measure other regions and revisits without concealing the failure.

## Remaining acceptance limits

Complete map acceptance remains open.1957 has an unresolved structural material dependency; special sky rendering is unsupported. Native district identities, scheduler dependencies and exact overlap precedence remain unresolved. Convex obstacle response remains outside scope. Long continuous interdistrict journeys, return driving and controlled highway/tunnel/bridge/elevated/multi-level cases have not all passed. Registration, geometric connectivity, local crossings and teleport residency sweeps must not be combined into a claim that every original road is drivable.

Historical pre-fix outputs remain under `validation/` and `continuous-route-initial/`. Use final-labelled audit evidence and later GPU/boundary reports for the final implementation. The workspace has no Git metadata; no commit or Git diff was produced.
