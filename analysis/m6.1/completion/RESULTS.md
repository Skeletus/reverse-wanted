# M6.1 completion work: results and remaining limits

The ten controlled ground-contact contracts pass. **M6.1 original-game fidelity is not declared complete.** Native cache lifetime and query precedence remain unresolved. The original downhill diagnostic exposed missing neighboring-sector residency, then encountered strip-edge queries and existing obstacle guards when rerun with that neighbor. No matched original gameplay jump/landing measurements were collected. No M6.2 implementation was started.

## Evidence and changes

- [Pre-fix gap analysis](GAP-ANALYSIS.md) and [native assembly audit](native/CONTACT-LANDING-AUDIT.md) distinguish recovered behavior from host policy. REA reopened `speed.exe` with SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`; existing bounded Ghidra exports supplied the exact assembly. No broad decompilation or installation writes were performed.
- `6716cc..6716d7` passes literal true as `789cc0`'s fifth argument, permitting previous-plane fallback. Prior compression controls its third argument, the cached-triangle fast path. The force caller and the earlier incorrect documentation/test expectation were corrected.
- `native_playable.rs` now clears old contact history when the finite triangle query finds no candidate. This is an explicit **host finite-domain policy**, not a recovered native invalidation rule. It adds no timeout, tuning coefficient, jump velocity or landing impulse. A missed seam can lose support earlier than native persistence would.
- Existing `6aa020` suspension/tire integration, `68e370` unloaded-wheel behavior, gravity/inertia, maximum penetration correction (`6aae0d..6aae6f`), and first-contact angular damping (`6aae72..6aaf2f`) are preserved. Native depenetration is not a new chassis-to-road clamp.
- Diagnostic-only additions: `--ground-contract-scenarios`, synthetic fixture rendering, per-wheel/body CSVs, and `tools/analyze_m61_contract.py`. Original assets, geographic/streaming boundaries, drivetrain, steering/tire parameters, suspension parameters, audio, HUD and chase-camera logic were not retuned.

## Controlled results

Fixtures use the installed BMW and original asphalt collection, 120 neutral settling ticks followed by 960 throttle-driven ticks at 120 Hz. No state or velocity is injected after initial placement. Geometry dimensions are test inputs, not recovered game constants. The first recorded post-step state has timestamp zero; differences between timestamps represent elapsed simulated time.

| Fixture | Post-settle result |
|---|---|
| Flat asphalt | All 960 samples have four contacts; entire 1080-row CSV byte-identical before/after |
| 5% uphill / downhill | Four contacts throughout driving; normals follow slope; both CSVs unchanged |
| Flat-to-5% slope | Transition traversed with four contacts; CSV unchanged |
| Single-wheel 12 cm curb top | Wheel 0 reaches raised support at 3.125 s; wheel 2 follows at 3.233 s; CSV unchanged |
| Two-wheel 12 cm curb top | Front wheels 0/1 reach raised support at 3.125 s, rear 2/3 at 3.233 s; CSV unchanged |
| Partial road-edge gap | Independent one/two/three-wheel support states; no phantom support. Later lateral drift exits the 15 m half-width fixture: final 38 ticks fully airborne, no landing. This is not a passed landing case |
| Level departure, 8 m gap, lower platform | One full-airborne interval of 0.341667 s, one landing; four contacts for final second |
| Ramp jump and landing | Natural ramp takeoff: 0.700000 s fully airborne, one landing; four contacts for final second |
| Repeated 1 m drops | Three separate full-contact losses and three landings at the distinct 25/55/90 m drops; four contacts for final second |

All ten have finite body/quaternion/wheel data, no boundary/chassis guard intervention, and zero tire forces/load on ungrounded wheels. The validator requires all ten 1080-row files, actual feature traversal, curb wheel order, distinct repeated-drop stations and sustained final recovery for landing fixtures. See [machine-readable validation](after-validation.json) and [complete raw summary](after-contract/RESULTS.txt).

Before the fix, grounded wheels without any fresh triangle query occurred 110 times in the partial-edge fixture, 142 times in the level gap and 134 times in the ramp gap. **After: zero in every fixture.** The [before validation](before-validation.json) intentionally fails that finite-domain requirement. Counting jumps alone would have missed the defect: the old ramp also eventually jumped, but followed nonexistent support through part of the gap.

Peak post-settle vertical accelerations are 104.017 m/s² for the lower-platform landing, 121.173 m/s² for the ramp case and 79.199 m/s² across repeated drops. They remain finite and recover; their magnitudes are **not calibrated to original gameplay**. Airborne body motion retains existing gravity and aerodynamic forces; it is not asserted to be a pure constant-gravity ballistic trajectory. At first reacquired contact the stored velocity may still point downward because newly accumulated suspension force is consumed by the next body step.

## Original geometry and visual evidence

Original sector 141 was rerun without extending its geometry. Stationary, acceleration, uphill, material-idle and triangle-survey CSVs are byte-identical. Downhill and steering differ. Steering still encounters 30 existing guard ticks. Downhill loses support and drops approximately 2.168 m, versus 0.481 m before; this is retained adverse evidence, not proof of original-game airborne behavior. Do not restore phantom support to hide it or describe the route as a completed original landing scenario.

Follow-up geometry tracing identifies the downhill failure as single-sector diagnostic coverage: every wheel's first missing query has an actual supporting collision triangle in existing allowlisted sector 143, approximately 0.12–0.18 m below its anchor. None of the 246 failed wheel queries has a containing sector-141 triangle even with unlimited vertical reach. Later unsupported motion cannot establish a real Rockport gap. A resident-neighbor rerun is tracked separately rather than overwriting this adverse trace.

The separate **141+143 resident-neighbor rerun removes all post-settle full-airborne motion**: contact-count histogram for 240 driven ticks is `[0,0,69,89,82]`; descent is 0.211258 m. It still has 52 wheel-1 query misses from 2.566667 s and 15 render-obstacle collision-guard ticks from 2.583334 s. None of those remaining misses has a containing triangle in 141, 143 or 164, so no further sector was added. The route was not shortened or steered around the guard to manufacture a pass. See [geometry classification and reproduction](DOWNHILL-QUERY-AUDIT.md), [raw neighbor results](original-neighbors/RESULTS.txt), and [neighbor GPU capture](original-neighbors/original_downhill_resident_neighbors-capture.png). Static residency is not a streaming-timing test.

The byte-identical original acceleration trace also preserves its previously observed per-wheel asphalt material transitions (`19db2f1e` ↔ `35187254`). Surface hold/force behavior and the independent mixed-surface tire regression remain intact.

Captures are actual GPU-rendered physics states: 22 synthetic before, 26 synthetic after, plus six original-sector before and six after, and one resident-neighbor diagnostic. Synthetic fixture scenery is explicitly separate from Rockport. Inspected ramp before/after, curb contact, single-sector downhill and resident-neighbor images. The latter visibly reaches a wall/sidewalk; it is not a clean open-road downhill pass. Static frames do not establish absence of temporal camera jitter.

| Evidence | Before | After |
|---|---|---|
| Ramp, same tick 480 | [GPU frame](before-contract/ramp_jump_landing-tick-480-contacts-0.png) | [GPU frame](after-contract/ramp_jump_landing-tick-480-contacts-0.png) |
| Original downhill | [GPU frame](original-before/original_downhill_candidate-capture.png) | [GPU frame](original-after/original_downhill_candidate-capture.png) |
| First curb-top contact | — | [One wheel](after-contract/single_wheel_curb-tick-375-contacts-4.png), [two wheels](after-contract/two_wheel_curb-tick-375-contacts-4.png) |

Per-wheel CSVs include validity, contact position/normal/distance, compression, vertical point velocity, material, longitudinal/lateral forces and load. Body columns include position, quaternion, linear/angular velocity, vertical acceleration and airborne duration. Missing contact coordinates use NaN; finite checks apply to available contacts and physical state. Raw traces live beside the images in `before-contract/` and `after-contract/`. The baseline harness executable is preserved in `before-contract/nfsmw-drive.exe`. `pilot/` is an earlier failed multi-event-loop capture attempt, not the accepted baseline.

## Regression

- Vehicle/drive suite: **183 passed**, 31 existing ignored tests; [log](regression-tests.log).
- After adding the resident-neighbor diagnostic, the drive suite was rerun: **47 passed**, 30 existing ignored; [final drive log](drive-final-tests.log). These are the same drive tests already counted in the183, not additional tests.
- Installed original BMW handling checks: **3 passed**; [log](installed-handling-tests.log).
- Collision parser checks including original sector and all 174 allowed sectors: **4 passed**; [log](collision-tests.log).
- Clippy for drive, vehicle and formats, all targets, `-D warnings`: passed; [log](clippy.log).
- Synthetic contract analyzer: **10/10 passed**. Flat baseline is byte-identical, not merely within a tolerance.

The initial `vehicle-tests.log` preserves one failed old test expectation about compression revoking native fallback. Assembly disproved that expectation; the corrected test verifies retained-but-unloaded behavior and the new ABI regression independently tests literal consent. The final regression log is authoritative for the corrected source.

## Reproduction

```powershell
cargo build -p nfsmw-drive
target/debug/nfsmw-drive.exe --game-root 'D:/NFS MW/Need for Speed Most Wanted 2005' --ground-contract-scenarios analysis/m6.1/completion/recheck
python tools/analyze_m61_contract.py analysis/m6.1/completion/before-contract analysis/m6.1/completion/recheck analysis/m6.1/completion/recheck-validation.json
target/debug/nfsmw-drive.exe --game-root 'D:/NFS MW/Need for Speed Most Wanted 2005' --ground-scenarios analysis/m6.1/completion/original-recheck
target/debug/nfsmw-drive.exe --game-root 'D:/NFS MW/Need for Speed Most Wanted 2005' --ground-neighbor-scenario analysis/m6.1/completion/neighbors-recheck
```

## Remaining ownership

**M6.1:** original contact-cache invalidation and seam continuity; native query ordering/overlapping surfaces and the host 750 m downward reach; original downhill support coverage; measured native jump/landing response; continuous visual camera regression. Synthetic top-surface curbs do not establish real Rockport curb parity.

**M6.2:** general convex chassis/obstacle collision, vertical curb faces and side walls, and dynamic-body impact/relative-velocity response. These are separate from the now-validated finite-support, suspension, unloaded-tire and controlled landing contracts.
