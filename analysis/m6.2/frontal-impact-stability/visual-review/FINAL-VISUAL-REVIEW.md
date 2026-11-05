# Verified centered 180 km/h impact: visual review

Viewed matched preimpact, first-impact, +12-tick and +120-tick GPU frames from
`before/gpu-180-verified/` and `after/gpu-180/`. The initial images are identical,
and both runs report **180.0 km/h immediately before collision** from the native
integrated velocity. First impulse occurs on tick 0 in both runs. The road and
wall are synthetic; the installed BMW, suspension and drivetrain are simulated.
No post-impact pose resets were used.

The old solver visibly turns the BMW away from its initially perpendicular
heading. By +120 ticks its front faces away from the wall. The corrected solver
keeps essentially the original heading through the same sequence, with small
residual motion. The wall, vehicle and observation angle are clearly visible;
the improvement is observable in actual simulated frames, not only numeric logs.

| Measurement over 240 ticks (2 seconds) | Verified old solver | Corrected solver |
|---|---:|---:|
| Incoming collision speed | 180.0 km/h | 180.0 km/h |
| Maximum yaw deflection from initial heading | 184.567° | 0.6973° |
| Peak absolute yaw rate | 3.4350 rad/s | 0.16234 rad/s |
| Peak absolute world-X velocity | 7.7858 m/s | 0.54634 m/s |
| First-tick angular impulse about Y | -18,148.758 N·m·s | -856.769 N·m·s |
| Boundary-blocked ticks | 0 | 0 |
| Maximum reported penetration | 0.0010002 m | 0 m |

The corrected result is **not exactly zero yaw**. These figures establish this
controlled fixture's improvement; they do not establish perfect symmetry,
original-game response parity, or correctness for every original Rockport impact.
Full per-contact impulses, COM, corrections, iteration counts, suspension and
vehicle states remain in each run's `telemetry.json`. Derived values and
measurement-phase labels are in [CAPTURE-TELEMETRY.md](CAPTURE-TELEMETRY.md).

| Actual state 120 ticks after impact | |
|---|---|
| Verified old solver | Corrected solver |
| ![Old solver](../before/gpu-180-verified/after-120-ticks.png) | ![Corrected solver](../after/gpu-180/after-120-ticks.png) |

Do not substitute `before/gpu-180/` or `before/runtime-final/`: those directories
are explicitly marked invalid baselines because a stale Cargo artifact was
reused. The verified old build forced recompilation and reproduced the earlier
old-solver behavior. The original `before/gpu/` is valid older evidence but had
approximately 155 km/h incoming speed, so it is not this matched comparison.
