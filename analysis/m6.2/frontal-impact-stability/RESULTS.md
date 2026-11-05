# Frontal-impact stability: final results

Implemented on `feature/rockport-engine`, 2026-10-31. Original installation was
read-only; pre-existing uncommitted work was preserved. The centered high-speed
yaw defect is corrected in the tested scenarios without a heading lock, yaw or
velocity clamp, mass/inertia change, or driving-model retuning.

## Matched actual BMW capture

Installed BMW, normal native drivetrain/suspension integration, explicitly
synthetic flat support and wide wall. The wall is 0.05 m beyond the frontmost
original collision primitive. Both runs measure **180 km/h immediately before
collision**, at tick zero. No post-impact pose or velocity is injected. Initial
images are byte-identical. The camera override affects rendering only.

| Over 240 ticks | Before | After |
|---|---:|---:|
| Maximum unwrapped heading deviation | 184.567° | 0.697° |
| Maximum yaw angular velocity | 3.435 rad/s | 0.162 rad/s |
| Maximum lateral world-X speed | 7.786 m/s | 0.546 m/s |
| First-impact net yaw impulse | -18,148.8 N·m·s | -856.8 N·m·s |
| Maximum penetration | 1.000 mm | 0 mm |
| Geographic-boundary stops | 0 | 0 |

[Before, +120 ticks](before/gpu-180-verified/after-120-ticks.png) ·
[After, +120 ticks](after/gpu-180/after-120-ticks.png) ·
[visual review](visual-review/FINAL-VISUAL-REVIEW.md) ·
[capture telemetry](visual-review/CAPTURE-TELEMETRY.md).

Residual yaw is retained and reported. These measured differences demonstrate
stability improvement, not original-game parity or an assertion that every wall
has perfectly symmetric geometry.

## Cause and correction

The decoded BMW front spheres differ longitudinally by approximately 2 mm. The
old earliest-hit-only solve treated them as successive isolated corner impacts.
The first impulse could not be rebalanced when the other side contacted the wall.
In-place normal/friction updates also introduced finite-iteration order bias,
demonstrated even with exactly symmetric synthetic primitives.

The solver now assembles shared finite-triangle CCD-proven constraints for the
remaining step. A future contact retains its positive gap and permits closing
velocity `-gap / remaining_time`; it is not reported as penetration. Normal and
friction impulses are applied in simultaneous projected-Jacobi batches, using
double-precision sums. Tangential accumulators are reprojected into the current
friction cone even when tangential speed is tiny. Sphere face contacts retain
exact face normals after finite-triangle validation, avoiding subtraction noise
at Rockport-scale coordinates. Edge and vertex normals remain distinct.

Positive gaps receive no position correction; friction is suppressed beyond the
existing quarter-skin contact tolerance, 0.25 mm. The decoded primitives, wheel
model, mass, inertia, friction 0.35 and restitution zero are unchanged. Up to 128
iterations and a numerical update-convergence check replace the old 20 in-place
passes. These remain host policies. [Detailed solver evidence](SOLVER-CORRECTION.md).

## Validation matrix

The [full runtime matrix](RUNTIME-MATRIX.md) reports all requested speed, impulse,
heading, penetration and stability measures; exact angular impulses use solve-time
lever arms. Complete ordered contact/body/wheel/force traces are retained in
`before/runtime-verified/` and `after/runtime/`.

| Centered speed | Before peak yaw | After peak yaw | After final heading change | After wall-normal speed, first contact tick |
|---|---:|---:|---:|---:|
| 30 km/h | 0.572 rad/s | 0.166 rad/s | -0.170° | 0.193 m/s |
| 90 km/h | 1.718 rad/s | 0.248 rad/s | -0.261° | 0.345 m/s |
| 180 km/h | 3.435 rad/s | 0.189 rad/s | -0.136° | 0.361 m/s |
| 220 km/h | 4.198 rad/s | 0.215 rad/s | -0.143° | 0.428 m/s |

All four settle to zero speed in this fixture. Its origin/clearance/settling differ
from the GPU fixture, so its residual heading must not be conflated with the 0.697°
capture result. Off-center and 45° impacts retain substantial angular response;
left/right cases have opposite heading changes. The actual BMW is not perfectly
mirror-symmetric. Mirrored mathematical fixtures isolate numerical symmetry.
Duplicate sector faces produce the same centered result as the single source.
Persistent throttle remains stable, with approximately 0.046 m/s final speed.

Paired-sphere tests cover all four speeds, 120/240 Hz, two impact phases and
reversed/duplicated triangles. Numerical budgets scale with incoming speed,
f32 epsilon, the 128-iteration budget and the 0.75 m lever arm; they are not native
fidelity thresholds. A separate synthetic relaunch test retains angular state and
orientation across 16 impacts per speed: **64 impacts, zero reported yaw**, with
per-impact telemetry in `repeated-impacts.log`. The fixture explicitly resets
translation/linear launch velocity, not angular state; it is not a driving loop.

Original Rockport evidence: ten complete BMW cases against the retained sector141
wall, including the new 180 km/h case, passed. Both repaired tunnels passed in
both directions with no wall obstruction or boundary stop. Full telemetry is in
`after/original-world/`; this non-flat original location is not asserted to be an
exactly symmetric impact fixture.

## Regression results

| Check | Result | Evidence |
|---|---|---|
| Workspace tests and rustdoc | 297 passed, exit 0 | `tests-workspace-final.log` |
| Installed-asset tests | 57 passed, exit 0 | `tests-installed.log` |
| Strict all-target Clippy | Exit 0, warnings denied | `clippy.log` |
| Editor and standalone builds | Exit 0 | `build-applications.log` |
| Formatting / diff whitespace | Passed | Source checks at final handoff |
| Acceleration, braking, steering | Complete telemetry byte-identical to accepted M6.2 baseline | `no-contact-comparison.txt` |
| Full-world streamed features | Five × 720 ticks; physical telemetry unchanged | `after/feature-regression/summary.json` |
| Session/document contracts | Included in installed tests: authored impulse UUID, residency replacement, Pause/Step/Resume/Stop and immutable documents | `tests-installed.log` |

The streamed features are college tunnel, industrial elevated road, lighthouse
bridge deck and southwest upper/lower roads. All finish on four wheels; after
initial settling there are zero invalid wheel queries, boundary stops or body
contacts. Four CSVs are byte-identical. Industrial differs only in asynchronous
visual readiness (201 versus 217 not-ready ticks); all physical columns match.
`ready()` includes pending visual uploads, so it is not a collision-support test.
An initial reporting assertion incorrectly equated it with physics availability;
the corrected summary retains both readiness counts and checks actual support.

A separate run without concurrent compilation measured complete physics-plus-camera
ticks at p50 **0.124 ms**, p95 **0.189 ms**, max **3.164 ms**, 1,860 samples, debug
build (`after/serial-timing/`). An earlier concurrent run had a 38 ms outlier and
is retained; it is not a controlled solver-cost measurement. These fixtures do
not establish worst-case timing for every city contact configuration.

## Original evidence and limitations

REA and bounded Ghidra analysis corrected the response-path attribution:
**699b50 → 699410 → 488830** is the CARP wall path, using 16 passes. The earlier
698ea0 → 488f70 seed is a separate generic-object path. Native point velocity and
angular impulse use `v + omega × r` and transformed inertia. No yaw clamp was found
in the inspected wall path. BMW defaults are restitution zero, sliding/static
friction 0.30/0.55 times material scaling, and collision-only inertia factors
`[3,1.5,3]`. See [native evidence and exact bits](native-findings.md).

Those collision-only factors and the full original response were **not** ported
to conceal the host defect. Material scaling, complete native contact ordering
and matched original-game impact recordings remain unresolved. Shared speculative
constraints are conservative: they are proved along the pre-response path and can
remain after another contact redirects motion. Angular CCD, deep initial overlap
and the existing squeezed-landing ordering limits remain documented M6.2 gaps.
No blanket original-game parity claim is made.

## Evidence integrity

The old solver and executables were preserved. Copying an older source timestamp
initially allowed Cargo to reuse the new library; `before/gpu-180/` and
`before/runtime-final/` are explicitly marked **INVALID BASELINE** and excluded.
The verified rebuild forced a new source timestamp, logged vehicle recompilation,
restored the final source in a `finally` block, and reproduced the old yaw.
Use only `before/gpu-180-verified/` and `before/runtime-verified/` for the final
matched comparisons. The earlier eight-metre-wall capture reaches only about
155 km/h and is separately labeled. Intermediate failed approaches remain saved.

## Manual editor check

Launch `Run Rockport Editor.cmd`, enter Play and enable **Collisions**, **Contacts /
normals**, **Bounds / chassis proxy**, and **Impulses**. Approach a wide, flat wall
perpendicularly with neutral steering. Pause immediately after contact; inspect
the COM, last-tick yaw rate, points/normals, actual versus predicted gaps, individual
and net impulses, and source/material IDs. Angular impulse is in N·m·s, not torque
in N·m. Step advances one 1/120-second tick; Resume and Stop retain the existing
session/document contracts. Repeat off-center and at 45° to confirm rotation remains.

Also traverse `(1713.98,229.13,-4314.65)` and `(151.33,222.22,-2030.25)` both ways.
Debug toggles are read-only and do not affect collision participation. Capture
reproduction commands are in [the inspection guide](INSPECTION-AND-CAPTURE.md).
