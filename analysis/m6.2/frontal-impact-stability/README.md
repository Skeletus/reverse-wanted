# High-speed frontal impact stability

Investigation on `feature/rockport-engine`, preserving the pre-existing uncommitted
M6.2 implementation. Original game installation remains read-only. The focus is
contact generation and response; drivetrain, steering, suspension, tire equations,
BMW mass and integration inertia are not tuning variables for this fix.

**Final outcome:** [results, validation matrix, regression evidence and manual
instructions](RESULTS.md). Matched actual 180 km/h captures reduce maximum heading
deviation from 184.567° to 0.697°; original-game parity remains unmeasured.

## Reproduction and root cause

The original solver's decoded BMW compound produces approximately 3.20 rad/s yaw
at 50 m/s against a wide plane with no wheels, steering or suspension in the loop.
Mirroring the decoded compound reverses that yaw. Its front spheres differ by
2 mm longitudinally and 12 mm in lateral offset magnitude. Thus the original
compound is approximately, not exactly, symmetric. The synthetic exactly symmetric
comparison is explicitly modified test geometry, never substituted for BMW assets.

The previous earliest-TOI policy solved only contacts arriving within 1e-5 of
that first fraction. A second front contact millimetres behind it received a later
independent solve and could not rebalance the earlier impulse. The in-place
sequential normal/friction iteration also introduced processing-order dependence:
even the exactly symmetric fixture produced residual yaw which changed with order.
Neither mechanism requires a steering input or a suspension defect.

Complete native BMW driving on a labeled synthetic flat road reproduces the large
yaw, with full wheel and force diagnostics retained. These fixtures establish an
implementation defect, not an original-game impact comparison. GPU captures retain
actual simulated post-impact poses rather than resetting to the starting pose.

## Evidence map

- [Original executable evidence](native-findings.md), hashes and exact coefficient
  bits in `native-parameters.json`; bounded exports in `native*/`.
- `solver-before.rs`: frozen pre-fix implementation. `solver-before-instrumented.rs`
  adds diagnostics without intentionally changing response. Baseline executables
  are local reproduction aids, not new original assets.
- `solver-before/`: isolated mathematical/decoded-compound baseline matrix.
- `before/runtime/`: initial complete BMW baseline; its `world_com` column was
  derived from the render pose and is an approximation. Use each Contact's exact
  solve-time `center_of_mass` and `angular_impulse`, not that column or the summary's
  approximate angular impulse, for momentum analysis.
- `before/runtime-verified/` and `before/gpu-180-verified/`: final verified old
  physics with current exact diagnostics, compared with `after/runtime/` and
  `after/gpu-180/`. The two directories marked INVALID BASELINE are excluded.
- `solver-shared-constraints/`, `solver-batched/`, `intermediate-batched/`: intermediate
  experiments, not final acceptance. They expose why sharing contacts alone was
  insufficient and how batched impulses remove the order bias.
- `before/original-world/`: repeated pre-fix original-wall/tunnel regression run.
- [Inspection and capture method](INSPECTION-AND-CAPTURE.md) and
  [initial visual review](BASELINE-VISUAL-REVIEW.md). Initial `before/gpu` starts at
  180 km/h but reaches the distant wall around 155 km/h; it is not an exact
  180 km/h contact capture. The refined near-wall fixture is separately identified.
- `compare_runtime.py`: reproducible full-BMW matrix summary using exact per-contact
  angular impulses and unwrapped native orientation traces.

## Native fidelity boundary

Actual CARP wall response is `699b50 → 699410 → 488830`, not the earlier generic
object seed `698ea0 → 488f70`. The inspected wall solver has 16 passes and computes
point velocities and angular impulse from contact lever arms. BMW default wall
restitution is zero. Sliding/static friction are 0.30/0.55 times a material value;
the material mapping is not exhaustively recovered. Native collision-only inertia
factors `[3,1.5,3]` are separate from ordinary integration inertia.

The present host fix is not a port of that complete response. Native constants
are evidence, not a license to tune the accepted driving model. No original-game
recordings or matched live impact measurements were available in this investigation.
Numerical symmetry tolerances certify numerical behavior only, never original parity.
