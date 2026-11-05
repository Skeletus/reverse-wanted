# Isolated solver frontal-impact correction

The native BMW front sphere centers differ longitudinally by approximately 2 mm. The old earliest-hit-only manifold applied an irreversible corner impulse before the opposite side entered the solver. In-place per-contact impulse updates introduced additional ordering bias. This is a host solver defect; the native asset asymmetry is preserved.

The corrected host solver retains finite-triangle CCD-proven hits within the remaining tick as shared unilateral constraints. Positive separation sets a negative allowed normal velocity (gap divided by remaining time); it does not become penetration. Positive gaps receive no positional correction, and gaps beyond the 0.25 mm contact tolerance receive no friction. Normal and friction increments are accumulated in shared projected Jacobi batches, with double-precision vector sums. Retained tangential impulses are reprojected into the current Coulomb cone. Sphere face CCD uses triangle-relative coordinates and exact face normals to avoid world-coordinate subtraction noise.

No yaw clamp, heading lock, inertia adjustment, wheel model change, friction coefficient change, or restitution change is included. The manifold remains provisional host behavior, not the recovered original single-contact 16-pass wall response. Future hits are proved against finite triangles along the pre-response path; retaining them after another contact redirects motion is a conservative finite-timestep approximation.

| km/h | before peak yaw rad/s | after peak yaw rad/s |
|---|---:|---:|
| 30 | 0.5987881 | 0.42721277 |
| 90 | 1.6008254 | 0.3491506 |
| 180 | 3.2017217 | 0.14545806 |
| 220 | 3.9132166 | 0.19367918 |

These isolated-body results use original BMW volume constants against synthetic planes without suspension, gravity, or tire forces. They are mathematical diagnostics, not full driving acceptance: the body can pitch/roll freely and final Euler heading can be misleading. Parent runtime evidence supplies the actual BMW wheel/suspension results. Symmetric mirrored-sphere fixtures now have microradian-per-second yaw; reversed triangle order and duplicate inputs produce identical results. Genuine off-center and oblique impacts retain angular response.

`cargo test -p nfsmw-vehicle --lib --offline`: 145 passed. Added centered paired-sphere tests cover 30/90/180/220 km/h, 120/240 Hz, two impact phases, reversed and duplicated triangles. Added positive-gap zero-friction/zero-correction checks and a finite short-triangle near-miss preserving free integration. Existing persistent, corner, airborne, finite-edge, high-speed, and world-coordinate gravity tests also passed.

Preserved sources: `solver-before.rs` is exact pre-fix source; `solver-before-instrumented.rs` adds initial telemetry only; `solver-baseline-compatible.rs` adds current Contact fields and exact incremental linear impulse accounting without changing the old response. `solver-before/`, `solver-shared-constraints/`, `solver-batched/`, and `solver-after/` retain sequential experimental evidence.
