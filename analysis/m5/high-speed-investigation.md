# M5 — excessive high-speed acceleration

User feedback: the BMW accelerates too easily in the higher gears and exceeds
the original game's approximately 350 km/h maximum. This is a fidelity issue;
the feedback is not an executable speed-cap constant. The user confirmed that
the original settles near 350 km/h on a flat straight with W held and nitrous
off (keyboard, no handling tuning). This establishes the intended comparison
conditions, while the value remains a manual observation rather than captured
original telemetry.

## Measured reproduction

The existing playable session log in `analysis/m4/user-captures` confirms the
symptom. Its SHA256 is
`5f9a8a41d8f0154a7bdbc37e3255ba7c4230be06e604cace325387510c2c83fe`.
[Session summary](high-speed-user-session/summary.json), peak rows and the
relevant high-speed rows are preserved before a future launch overwrites the log.
The file is reconstruction telemetry, not original-game telemetry.

| Measurement | Fifth | Sixth |
|---|---:|---:|
| User-session maximum |328.902km/h|361.575km/h|
| Flat diagnostic maximum |328.591km/h|394.878km/h|
| Flat final speed before throttle release |324.835km/h|390.591km/h|
| Flat350→360km/h |not reached|1.742s|

The saved session reached350.036km/h at 212.158 s and360.016km/h at 216.158 s,
with turns/grade/inputs in between. These are not the flat fixture's timings.
The high-speed excess is therefore measured, although the stored session places
the 361.6 km/h peak in sixth rather than fifth. The HUD logical gear maps directly
to the selected ratio; no extra forward ratio was introduced.

At the flat fixture's 350.049 km/h sample, actual velocity magnitude is 350.051 km/h.
Measured magnitude acceleration is1.69295m/s²; projecting integration force over
the 1300 kg native mass gives1.69323m/s². The user-session peak's actual velocity
magnitude is 361.666 km/h. This rules out HUD rounding as the explanation for the
excess speed. At 350 km/h, native crank output is approximately 1809 Nm at the shaft;
rear longitudinal tire forces sum to approximately 5265 N. Aerodynamic resistance
is active and opposes motion. The simulated propulsive force still exceeds the
resisting force, so the car continues accelerating.

Full traces: [fifth/sixth summary](high-speed-current/summary.json),
`high-speed-current/gear5.csv` and `gear6.csv`. They record engine RPM, native
displayRPM, coupled-wheel RPM, effective ratio, net engine torque, shaft torque,
actual aero force, integration/next force, per-wheel drive torque/slip/grip/load/
compression, contact flags and body pose. No speed, RPM or chassis pose is injected.

The test strip is a separate bounded diagnostic fixture; ordinary map boundaries
and collision guards are unchanged. Both gears are warmed through actual full
throttle/manual shifts, then held 60 seconds and coasted 10 seconds. Those input
timings are declared test controls, not a replay of unrecorded original buttons.
The first narrower diagnostic strip rejected sixth at its side boundary; that
incomplete run remains in `high-speed-baseline`. The final wider strip stays
within existing collision-grid safety limits and both runs complete without
guard rejection. Fifth's peak is identical between the two fixtures.

## Original evidence audit

[Native audit](high-speed-native-evidence.md) and the fresh source parameter
manifest retain exact routines, offsets, assembly and bounded Ghidra exports.
The inspected ordinary data flow confirms drag coefficient 0.32, drag argument 1,
induction boost 0.2, six original forward ratios and final drive 3.4. None supplies
a verified correction that would reduce high-speed power or increase resistance.

The missing original speed-throttle helper692840 was investigated. It can taper
engine throttle from an original speed threshold/ramp array, but the selected
BMW has zero live entries. The fallback points to loader-initialized zero data;
later original runtime writes remain unmeasured. A positive 350 km/h threshold
cannot be inserted without evidence. Newly recovered66bfa0 is a peak-power scan,
not a top-speed limiter. The transmission's500-valued field remains unnamed;
treating it as a torque cap would be guessing.

No arbitrary torque reduction, drag multiplier, per-gear penalty or rigid-body
speed clamp was applied. Suspension, force-based motion, Q/E manual acceptance,
clutch transitions and automatic selection are unchanged. The only active runtime
addition is read-only force diagnostics around the existing aero call; the new
scenario command is isolated from ordinary gameplay.

## Status and next dependency

**The high-speed fidelity discrepancy is reproduced and remains unfixed.**
The exact faulty/missing dependency has not been established. Static algorithms
and file-backed values do not prove that the original running BMW uses the same
runtime parameter/controller packets. Remaining candidates include initialized
performance/owner modifiers, actual road material inputs, surrounding engine/tire
dependencies, and original update cadence. These are investigation leads, not
demonstrated causes. The preserved original video lacks timed pedals and matched
road/initial state, so it cannot isolate them numerically.

The next comparison needs original fifth/sixth speed/time/RPM plus actual runtime
torque, throttle and parameter values where obtainable. The current traces supply
the reconstruction side of that comparison. Original maximum-speed parity is not
claimed, and no unrelated rendering/streaming work was undertaken.

Reproduce from the repository root in PowerShell:

```powershell
cargo build -p nfsmw-drive --offline
.\target\debug\nfsmw-drive.exe --game-root "D:\NFS MW\Need for Speed Most Wanted 2005" --high-speed-scenarios analysis/m5/high-speed-current
python tools/summarize_m5_high_speed.py analysis/m5/high-speed-current
```

Verification logs: `high-speed-final-workspace-tests.log`,
`high-speed-final-original-assets.log`, `high-speed-final-clippy.log` and
`high-speed-final-format.log`. The opt-in high-gear regression checks selected gears,
completed hold/coast phases, safety guards, finite state and resisting aero work;
it deliberately does not bake 350 km/h into an assertion.

Final verification: 186 workspace tests and all 12 opt-in installed-asset driving
tests passed. Strict workspace/all-target clippy, format check and the playable
build passed. Both final high-speed scenarios completed. All 12 existing body-roll
scenario CSVs are byte-identical to the preserved baseline, including powered
and coasting left/right turns at all three speed bands; see
`high-speed-final-roll-comparison.log`. This verifies that the added force
readouts did not alter those suspension/rigid-body trajectories. It does not
establish original-game handling parity.

Diagnostic detail: combined aerodynamic force includes a downforce vector whose horizontal components can do positive work while the chassis pitches. The final CSV separates pure drag, downforce and total aero. The first diagnostic assertion incorrectly treated combined aero as pure drag; this was corrected in instrumentation/tests without changing force arithmetic. Earlier logs remain as the audit trail.
