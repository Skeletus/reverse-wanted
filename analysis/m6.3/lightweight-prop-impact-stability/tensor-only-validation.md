# Validation

**Intermediate tensor-only validation, not the final attribute-gated policy.**
See [current validation](VALIDATION.md) for final results.

`cargo test --workspace` passed: **322 tests, zero failures**
(`final-workspace.log`). Installed-asset, strict Clippy and build checks remain
pending. A queued command is not a pass.

The world/flat heading figures below are being revalidated after tightening the
frozen-runtime replay's public speed writeback to the exact original convention.
The old attempt is retained as `*-approximate-writeback.*`; controlled kernel
results are unaffected. See SCENARIOS.md for the current replay status.

## Completed focused checks

`cargo test -p nfsmw-vehicle dynamic_props --lib`: **11 passed**, including the
five-speed coefficient/momentum/launch-preservation regression, exact mirrored
geometry, no-contact state preservation, invalid/overflowing response rejection,
contact deduplication, world CCD, sleep and residency. See `kernel-tests.log`.

Controlled replay completed **90 before and 90 after cases**. The first normal
impulse/launch-speed ratio is 1.000134–1.005875; the first BMW local-Y angular
increment ratio is 0.066676–0.067058, matching the changed impulse divided by the
recovered contact inertia factor 15. Physical masses and driving inertia are
identical in both datasets. Pair linear impulses remain equal and opposite.

| Controlled metric, maximum across the tested light-prop cases | Before | After |
|---|---:|---:|
| Single-prop peak world-Y angular velocity (rad/s) | 0.335666 | 0.022661 |
| Five-prop row peak world-Y angular velocity (rad/s) | 0.499448 | 0.032420 |

The repeated after dataset is byte-identical. Synthetic heavier controls retain
stronger contact response. Full per-speed/offset/event data is in
`before-controlled.json`, `after-controlled.json` and `controlled-comparison.csv`.
Projected heading in this force-free test can flip when the vehicle pitches or
rolls; it must not be presented as measured yaw spin.

The actual BMW compound geometry is slightly asymmetric: paired front sphere
centers include `[747,-440,2105]` and `[-759,-440,2107]` mm in the original data.
Consequently equal opposite placement offsets are not exact geometric mirrors.
The separate symmetric-fixture test checks the solver's mirror property without
altering original collision geometry to force matching numbers.

Original-world comparison completed **120 runs**, comprising before/after/no-prop/
far-prop modes for both original prop types, five speeds and three offsets.
The 30 far-prop/no-prop pairs match every stored BMW body float bit for **7,200
ticks**. In 28 pairs the BMW also encounters static geometry, so this comparison
checks unchanged static response. Those wall/curb contacts confound late heading
comparisons; not every original-world absolute heading is expected to improve.
Contact resources and normal/friction/angular impulses are retained in
`original-world-comparison.json` and `world-comparison.csv`.

An early flat-road fixture had tire support but omitted body-contact floor
triangles. Its files are retained as `flat-road-tyre-support-only.*` and excluded
from road-interaction acceptance. The corrected flat fixture completed **120
runs** with explicit floor triangles for prop contacts. All 30 after cases hit
the prop, the BMW had no static contacts, and the minimum sampled prop COM height
was 0.369795 m above the floor. This isolates full BMW tire/handling behavior
from roadside obstacles while retaining original BMW and prop parameters.

Worst two-second heading change across the corrected flat matrix decreased from
**79.89291° to 4.868072°**. At 250 km/h, the worst cone offset decreased from
79.89° to 1.63° and the worst pylon offset from 74.69° to 4.87°. These are
reconstruction test results, not matched original-game trajectories.
Its far-prop/no-prop controls add another **7,200 exact body-bit ticks**, bringing
the accepted no-contact comparison total to **14,400 ticks**.

See [detailed scenario scope and reproduction](SCENARIOS.md),
`flat-road-comparison.json`, `flat-road-comparison.csv` and `scenario-summary.json`.

The initial workspace attempt passed 320 unit/integration tests but failed its
runtime doctest with E0463 while queued builds replaced dependency artifacts.
`baseline-workspace.log` is retained as a failed run, not a clean full baseline.
Final workspace checks are run sequentially after source changes are complete.

The controlled harness uses the installed BMW's original mass, inertia and
compound collision primitives, plus original cone/pylon dimensions and inertia.
Its empty resident world and force-free coasting isolate pair coupling; those
trajectories are not tire-stabilized driving or original-game parity.

The preserved before kernel and post-fix implementation are compared at 60, 120,
180, 220 and 250 km/h, centered and mirrored offsets, with single objects,
five-object rows and a synthetic heavier-object control. Telemetry files retain
contact positions/normals, relative velocities, impulse/iteration counts, BMW
heading/angular velocity, prop motion and body parameters.

Native evidence is static executable/data analysis. No measured original-game
trajectory comparison is available. Manual user acceptance remains separate from
automated consistency, stability and lifecycle checks.
