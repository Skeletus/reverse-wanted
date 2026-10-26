# Standing-start powertrain audit

This investigation follows the manual report of weak/missing launch wheelspin.
It does not treat the desired appearance as permission to add wheel animation,
reduce grip, or tune engine/clutch constants. Suspension is unchanged.

## Verified correction: per-gear shaft efficiency

Original `691af0` reads the transmission array described at layout+40/+44,
indexing float samples at+48 with the original gear ordinal. `6b0033..6b0044`
multiplies clutch output by that selected efficiency and the effective ratio,
then stores EngineRacer+80 shaft torque. Bounded assembly/pseudocode are retained
in `ghidra-powertrain/0x691af0.txt` and `engine-prior-assembly.txt`.

`crank-attribute-dependencies.json` preserves the original BMW transmission
layout1e7ac from ATTRIBUTES.BIN SHA256
`3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`.
Header+40 is00090009, stride+44 is4, and all nine samples+48..+68 are1.
The active reconstructed crank previously supplied the legacy fixed .85
drivetrain efficiency. The verified native path now loads/selects the original
array instead, preserving the legacy contract when native handling is absent.

For identical crank output and ratio, this changes shaft torque by1/.85,
approximately **17.65% more than the previous adapter**. It may increase launch
wheel slip; it does not establish that this discrepancy alone explains the
manual report. No torque clamp, clutch threshold or friction change accompanies
the correction. Invalid arrays, nonfinite samples, truncated layouts and missing
gear ordinals are rejected by host validation instead of inventing a fallback.

## Launch dependencies retained

The initial first-gear clutch request remains original .05 seconds. The timer
steps before the request, preserving that frame's previous engagement factor.
Clutch state1 transmits capped angular-speed error times20 times the factor,
not the raw positive engine torque. State0 applies the recovered angular
acceleration feedback and the negative-only correction through401da0.

`692380` wheel alignment is an original state write, not a rolling-wheel visual
adapter: it adds a common delta to the driven pair, averaging before the addition
below40mph or with neither axle wheel contacting ground. Low-gear alignment
requires positive contact count, throttle>.2, direction times driven surface
lateral mean>.1, gear ordinal<=2 and coupled angular speed below engine angular
speed. The loaded fallback surface lateral value1 is native asset evidence.
No such predicate or state write has been weakened to create extra wheelspin.

`69eac0` launch differential transient is downstream of already existing wheel
slip. Its caller requires full throttle, modeCC2 and modeC8!=1; activation further
requires forward speed<20mph and largest positive wheel slip>.5. It cannot
create initial spin independently of the crank/differential/tire feedback.
Native gear-change timer88 remains outside the host automatic-gear adapter,
which explicitly supplies no timer; this is irrelevant to an unchanged first
gear at the initial standing start, but matters for later shifts.

## Reproducible validation

`native_crank::tests::efficiency_layout_and_ordinal_use_native_array` covers the
original ordinal mapping and malformed array rejection. The original-asset
`native_handling::tests::original_force_profile_dependencies` additionally checks
all nine loaded BMW efficiency samples equal1. The read-only
`Vehicle::native_crank_diagnostics` exposes clutch state/timers, engine/coupled
angular speed, induction spool and launch flags/scale for the controlled launch
trace, without advancing or changing simulation state.

The controlled Rust launch trace and matched original-game measurement are
separate evidence requirements. Neither visible wheel rotation nor this static
torque correction alone establishes faithful original-game launch behavior.

## Bounded upstream suspect closure

Existing native exports `ghidra-powertrain-virtual` were rechecked before adding
another handling change.692840's optional speed-throttle cut reads BMW engine
array+2c. Its count is zero; the initialized fallback9205e0 is captured zero in
the existing runtime ledger. Its positive-speed-threshold gate is consequently
inactive for this stock profile.692930 returns engine torque multiplier1 when
its boost-request input byte is false; its other ordinary branches update
recharge/display timers rather than adding launch torque. No missing boost was
invented for the no-request standing-start scenario.

The conditional input-controller virtual+40 call in6af670 reaches6af490.
`launch-controller-reset-assembly.txt` preserves a bounded original objdump
range6af490..6af670. This function dispatches the previously computed shift
candidate EngineRacer+188 and changes gears through6a0aa0. It does not write
additional engine or wheel torque. Fresh reset clears188; an unchanged first
gear at the initial standing start therefore does not lose an initial torque
boost by omitting that automatic-shift implementation. Later native gear shifts
remain a separate reconstruction dependency.

The optional controller rear-mix addition in6a9b40 feeds68ef10's slip-angle
term. On a level straight start, body slip and orientation24 arezero, so the
resulting rear friction multiplier remains1 regardless of that mix addition.
Changing the controller flag solely to obtain spin would not be evidence-based.

Standalone native-crank/powertrain harness after the efficiency change passes
14 tests. Shared Cargo builds are deferred while the parent performs the GPU
profile build; controlled original-asset launch traces are collected separately.
