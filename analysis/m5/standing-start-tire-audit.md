# Standing-start tire and wheel-spin audit

This follows the manual report of weak/missing initial wheelspin. Suspension,
grip constants and visual rotation were not changed during this audit.

## Verified kernel behavior

`ghidra-wheel-corrected/0x69da90.txt` was checked against `native_tire.rs`.
With previous grip ratio at least one and the wheel unlocked, longitudinal
force starts from `(driveTorque+otherTorque)/radius`, with the recovered
wheel/body acceleration correction. The combined tire force is clipped to
the load-dependent native capacity. When the resulting grip ratio stays one,
the final wheel acceleration becomes body longitudinal acceleration divided
by radius; ordinary unsaturated behavior therefore follows road acceleration.

Saturation enables the original filtered residual-torque branch and slip
relaxation, allowing wheel angular speed to depart from the road speed.
The separate `692380` crank alignment can also write driven wheel speed when
its recovered low-gear/clutch/contact predicates hold. No verified branch
discrepancy was found in the current loaded wheel kernel or per-wheel rotation
rendering. Original native wheel rotation is independently integrated for all
four wheels and rendered through `state.wheel_rotations`.

The powertrain audit identified a separate verified dependency error: fixed
`.85` shaft efficiency instead of original BMW per-gear values of `1`. See
`standing-start-powertrain-audit.md`. That correction was made without tire
tuning. It changes shaft torque for identical crank inputs by 17.65%, but
closed-loop wheel slip does not change monotonically with that percentage.

## Controlled Rust measurements

`native-launch-scenarios/acceleration.csv` uses the original efficiency array;
`launch_efficiency_085_historical.csv` changes only that array to the removed
`.85` approximation. Both use the same settled synthetic flat course and
playable force pipeline. `tools/summarize_m5_launch.py` produces the retained
`native-launch-scenarios/launch-diagnostics.json`. No original-game driving
measurement is included.

| Measurement | Original array (1) | Removed .85 approximation |
|---|---:|---:|
| First coupled-clutch state 0 | .066667 s | .066667 s |
| First rear slip above native .5 m/s launch threshold | .066667 s | .066667 s |
| Rear slip at that tick, both wheels | 1.739 m/s | 1.655 m/s |
| Rear native 2 maximum slip in first .25 s | 2.082 m/s | 3.238 m/s |
| Rear native 3 maximum slip in first .25 s | 3.209 m/s | 3.305 m/s |
| Body speed at .25 s | 1.589 m/s | 1.560 m/s |
| First host upshift | .808333 s | 1.133333 s |
| Maximum rear slip in first 3 s | 28.849 m/s | 19.727 m/s |
| Time and gear of that maximum | .816667 s, gear 2 | 1.133333 s, gear 2 |

These traces establish that launch wheelspin already exists in both Rust
versions. Its first onset coincides with clutch engagement. At the next tick,
the native launch packet becomes flags 3; the recovered differential then
changes split and tire factor asymmetrically. For example, at .25 seconds the
corrected trace supplies approximately 1754/3525 Nm to native rear wheels 2/3,
with grip ratios .979/.070. This explains why inspecting only one rear wheel
can miss the strongest spin.

The largest three-second slip values occur at the first automatic shift,
not in the initial .25-second standing-start interval. The host automatic
shift policy and its missing original gear-change timer remain declared
boundaries. Those larger peaks must not be presented as verified original
launch behavior or as the effect of efficiency alone at constant gear/RPM.

## Diagnostic units and limits

`Vehicle::native_wheel_diagnostics` reads immutable original-order state:
omega in rad/s; radius/compression in meters; load/force in newtons; torque in
Nm; slip/lateral velocity in m/s. CSV `slip_mps_nativeN` is wheel `+f0`, sampled
before the kernel's angular integration. `rolling_excess_mps_nativeN` uses
post-integration omega times radius minus the recorded wheel longitudinal
velocity. The two describe different within-step phases and are not expected
to be identical.

No further active tire correction is justified by this evidence alone.
Next comparisons should match the original input timeline, initial settled
state, gear/clutch mode and road material, then measure rear angular speeds,
engine RPM and body speed. Visible spin, tire smoke or subjective similarity
alone do not establish handling parity.
