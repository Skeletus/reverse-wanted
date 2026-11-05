# Validation

Final attribute-gated response validation passed the automated checks below.
Intermediate tensor-only results are not substituted for the final policy's results.

`final-kernel-tests.log`: **12 tests passed**, including exact vehicle-state
preservation for flagged props, nonzero launch/tumble, transfer from angular
vehicle point motion, retained two-way response, five speeds and mirrored
geometry, overflow rejection, residency, world contact and sleep.

The final matrices cover 60/120/180/220/250 km/h and centered/mirrored offsets:

- Controlled original BMW/prop data: single light props, five-object rows, and
  explicitly two-way 1Ã—/10Ã— mass/inertia controls. A frozen old solver is replayed
  independently. Force-free projected heading can flip with pitch/roll; prefer
  direct pair increments and contact policy for that fixture.
- Original placements in sectors 171 and 744: full BMW pipeline, before/after/
  no-prop/far-prop counterfactuals, with every nonzero static contact identified.
  Roadside walls/curbs confound late heading comparisons.
- Synthetic planar road with both tire and prop body-contact floor triangles:
  full BMW pipeline without roadside obstacles. This is explicitly synthetic
  ground, not a claimed original placement/environment.

Actual after-impact and far-prop controls compare complete native body state,
public vehicle State and Telemetry bit-for-bit with no-prop driving. The before
replay restores velocity and angular velocity, asserts every body bit matches
the frozen solver result, and republishes speed using the exact native basis.

## Final scenario results

All matrix assertions passed. Controlled runs contain 120 cases per version;
original-world and planar-road suites each contain 120 runs (30 before/after
pairs plus no-prop and far-prop controls).

| Measurement | Before | After |
| --- | ---: | ---: |
| Single lightweight prop maximum BMW world-Y angular velocity (rad/s) | 0.33566564 | 0 |
| Five-prop row maximum BMW world-Y angular velocity (rad/s) | 0.49944755 | 0 |
| Planar-road maximum absolute heading change (degrees) | 79.89291 | 0.00003967719 |

After-impact native body, public State and Telemetry match no-prop driving
bit-for-bit across **14,400 paired ticks**. Another **14,400 far-prop paired
ticks** match. The planar-road residual heading equals the no-prop baseline.
Original-world roadside contacts can still turn the car: 28 of 30 pairs include
static contacts, and the after/no-prop trajectories remain exactly identical.
Their large absolute heading changes are not attributed to props.

First prop launch velocity and angular increment increase by approximately
5.7-8.4%, derived from the recovered responding-body policy, without a launch
multiplier. Generic TwoWay controls retain feedback and matched heavier controls
produce stronger feedback. Physical masses and integration inertias are unchanged.
A repeated controlled after-run is byte-identical (SHA-256
`3d8ee6dd75366af627ede3560793c421a5b5f17df709d5502d7f9b5022766061`).

## Final regression checks

All commands ran sequentially on the final implementation, with
`NFS_MW_ROOT=D:/NFS MW/Need for Speed Most Wanted 2005` for installed-data checks
and `CARGO_BUILD_JOBS=2`. Original game assets were read-only.

| Check | Result | Evidence |
| --- | --- | --- |
| `cargo test --workspace` | 323 passed; no failures, including doctests | `final-workspace.log` |
| `cargo test --workspace -- --ignored` | 63 passed; no failures | `final-installed.log` |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed | `final-clippy.log` |
| `cargo build --workspace` | Passed | `final-build.log` |
| Current editor lifecycle/render smoke | Passed, 526 frames | `editor-smoke/editor-smoke.txt` |

The suites include static/frontal collision, wheel contact, both repaired tunnels,
original-sector streaming, original prop catalog and parameter mutation guards,
authored prop UUID/session lifecycle, restoration, scene/document behavior,
original BMW force/motion/reset and audio regressions. No BMW handling constants
were changed by this fix.

Editor smoke verified cancellation during preparation, Play, Pause, 100 exact
neutral single-tick Steps, Resume and Stop with the document unchanged. Its
`editor-smoke/viewport.png` is a synthetic lifecycle/render capture, not a cone
impact recording or manual driving acceptance. The scenario matrices supply
numerical impact evidence; no original-game video parity is claimed.

## Retained unsuccessful/intermediate attempts

- `baseline-workspace.log` passed 320 unit/integration tests, then failed a
  runtime doctest with E0463 while queued builds replaced dependency artifacts.
  It is not a clean full-workspace pass.
- The tensor-only code passed 322 workspace tests and 11 focused kernel tests.
  Those are intermediate results; the final one-way policy requires a new suite.
- `flat-road-tyre-support-only.*` omitted prop body-contact floor triangles and
  is invalid road-interaction evidence.
- `*-approximate-writeback.*` predates the exact native-basis speed writeback in
  the before replay and is superseded by faithful reruns.
- `tensor-only-*` outputs document the base-hook investigation. Final cone/pylon
  behavior follows the complete derived callback, as explained in native/FINDINGS.md.

See [scenario details and reproduction](SCENARIOS.md). Original-game evidence is
static executable/data analysis. No matched original-game trajectory recording
or interactive user acceptance is claimed by these numerical checks.
