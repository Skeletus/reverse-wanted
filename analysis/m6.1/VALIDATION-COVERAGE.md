# M6.1 validation coverage

## Completion pass, 2026-10-18

Ten deterministic **synthetic geometry contracts** pass the recorded checks in [after-validation.json](completion/after-validation.json). They use installed original BMW parameters and asphalt material, 120 neutral settling ticks and960 driven ticks at120Hz. Fixture sizes are test inputs, not original physics constants. This validates the bounded adapter's ground-contact behavior; it does not establish original-game fidelity or full M6.1 parity. See [completion results](completion/RESULTS.md), [pre-fix gaps](completion/GAP-ANALYSIS.md) and [corrected native ABI](completion/native/CONTACT-LANDING-AUDIT.md).

| Contract / evidence | Completion result | Boundary of claim |
|---|---|---|
| Flat asphalt baseline | After CSV byte-identical to before;960 driven samples have four contacts | Installed BMW synthetic baseline, not original gameplay measurement |
| Gentle uphill/downhill | 5% fixture slopes traversed; all960 driven samples supported on four wheels; sloped normals recorded | Original2.259-degree uphill separately rerun; downhill original route remains mixed geometry |
| Flat-to-slope | Transition traversed; normals change and all960 driven samples supported | Synthetic transition; no matched original transition trace |
| Single-wheel curb top | 12cm right-side step: wheel0 first at3.125s, wheel2 at3.233s; other side remains below | Top-surface suspension traversal only; no vertical curb-face impact solver |
| Two-wheel curb top | Front pair0/1 reaches raised top before rear pair2/3 | Same top-surface limitation |
| Road-edge / partial loss | One-, two-, three- and zero-contact states recorded; no support without a current finite query | Vehicle eventually exits the15m half-width fixture; final38 driven samples airborne and no landing. Pass is for loss contract, not landing/recovery |
| Level departure / landing | One full airborne event,0.341667s; one landing; final120 samples all four contacts | Synthetic2m lower platform and8m gap |
| Ramp jump / landing | One full airborne event,0.700000s; one landing; final120 samples all four contacts | Geometry-driven synthetic ramp; no velocity injection; not a Rockport jump |
| Repeated loss/recovery | Three full airborne events and three landings at distinct drop stations; final120 samples all four contacts | Synthetic1m steps; establishes repeated recovery contract |
| Surface transitions | Original-sector rerun retained separately; previous material-transition evidence remains below | Synthetic contracts use one original asphalt profile; do not claim new controlled material-force parity |

All ten contracts have finite body/quaternion/wheel responses, zero guards, zero unloaded tire forces/load, and no grounded wheel without finite query support. Previous phantom-support wheel samples were110 on the partial-edge route,142 on level departure and134 on the ramp; all are zero after. Maximum driven vertical accelerations reach104.017m/s² on level landing and121.173m/s² on ramp landing. These are finite contract results, **not calibrated original landing accelerations**.

The correction separates native literal-true fallback consent from host finite-query invalidation. On a finite-world query miss the adapter clears its old plane before the force pass. This prevents support extending indefinitely beyond geometry, but may lose support at seams sooner than native cached-plane persistence. Exact native outer invalidation and query precedence remain unresolved M6.1 fidelity requirements.

### Original-geometry rerun and visual evidence

[Original-after results](completion/original-after/RESULTS.txt) preserve six original141 scenarios. Stationary displacement is zero; original uphill rises0.673920m with no guard. Original downhill now falls2.168076m and includes full contact loss, with no guard during the bounded run. It is not an isolated smooth downhill pass or a validated landing route. Steering retains30 guard ticks, so it is not a guard-free acceptance scenario. These limitations are retained rather than hidden by the synthetic successes.

[Follow-up triangle tracing](completion/DOWNHILL-QUERY-AUDIT.md) proves every wheel's first downhill miss has original supporting geometry in existing allowlisted sector143. The separate141+143 resident-neighbor rerun eliminates full-airborne motion after settling and descends0.211258m. Its remaining52 wheel1 misses have no containing triangle across141/143/164, and15 render-obstacle guard ticks occur as the route reaches the wall/sidewalk. This is qualified original geometry evidence, not a clean downhill pass; neither the route nor the map was expanded to conceal it. One additional GPU capture documents this result. Static residency does not verify asynchronous streaming timing.

Per-wheel CSVs and GPU frames are saved under [before-contract](completion/before-contract), [after-contract](completion/after-contract), [original-before](completion/original-before) and [original-after](completion/original-after):22 before/26 after synthetic captures and six original captures per build. They show Rust simulation states. Static frames do not certify absence of camera jitter, and no matched original-game recording was collected. Regression counts and final verification belong to [completion results](completion/RESULTS.md).

### Remaining assignment

- **M6.1 fidelity:** exact native contact cache lifetime/invalidation, query selection/overlap precedence, real geometry seam behavior, controlled original curb/jump/landing routes and matched original-game measurements. Passing synthetic contracts does not close these unknowns.
- **M6.2 collision:** general convex chassis/obstacle collision, vertical curb faces, side walls and dynamic prop impulses. These are separate from validated top-surface support and contact-loss contracts.

## Historical first-pass coverage (preserved)

The executable evidence and original collision resource decoding are stronger than the available gameplay validation. No matched original-game wheel telemetry was collected, and none of these results establish parity.

| Requested scenario | Evidence / status |
|---|---|
| Stationary on original road | Original141 established BMW spawn;480 ticks; settles to zero displacement, no guard intervention |
| Uphill | Original141 centroid selected from2.259-degree native collision triangle; four-wheel-supported spawn and body clearance checked; bounded3-second drive, measured elevation recorded in RESULTS.txt |
| Downhill | Same original location, reversed heading; bounded3-second drive, measured elevation recorded in RESULTS.txt |
| Flat to slope / steep transition | Triangle survey identifies eligible geometry; controlled transition route not isolated |
| One-wheel / both-wheel curb crossing | Not validated; native convex records remain unsupported |
| Uneven terrain | Original triangle survey includes100 nearly-level,229 gentle and1 steep triangle; dedicated uneven-terrain driving case not established |
| Different surface material | Actual per-wheel material transitions observed during guard-free acceleration,19db2f1e↔35187254; controlled force response not isolated; see TELEMETRY.md |
| One/two wheels leaving ground | Downhill post-settle trace has46 three-contact and137 two-contact samples; deliberately controlled original-geometry case not isolated |
| Full airborne jump | Separate synthetic force tests only; no controlled original Rockport jump route |
| Landing recovery | Separate synthetic force tests only; startup settling is not presented as a matched gameplay landing |
| Driving off road edge | Earlier full slope routes encounter sector/obstacle guards; this is adverse diagnostic evidence, not a passed road-edge simulation |
| GPU regression | Six actual simulated original-asset frames rendered; inspected uphill and downhill. Downhill sees unrendered neighboring space at existing single-sector boundary. No claim of complete visual coverage or absence of camera jitter from static images |

The first full4-second runs are preserved in `scenarios/earlier-full-route-results.txt`: uphill first guard at3.633s (14 guard ticks total), downhill first guard at3.483s (28), steered baseline first guard at3.433s (30). Slopes are subsequently bounded to3seconds, before those observed interventions. `scenarios/earlier-downhill-sector-edge.png` retains the boundary view. The bounded runs do not erase these limitations.

All observed ungrounded wheel samples have zero longitudinal and lateral tire force. Initial zero-velocity fixture placement produces a short free-settle phase and elevated acceleration; this has not been calibrated against original spawn/landing measurements. Optional unavailable contacts use NaN in CSV, not invented coordinates.

Reproduce with `nfsmw-drive --game-root <installation> --ground-scenarios analysis/m6.1/scenarios`. The original game installation remains read-only. Diagnostic relocation resets the existing native configuration at a supported pose; it does not apply a jump velocity, landing impulse or chassis-snapping rule to playable physics.
