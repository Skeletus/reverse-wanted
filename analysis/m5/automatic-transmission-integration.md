# Original automatic transmission integration

Target: speed.exe SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
Evidence is static original assembly and bounded Ghidra pseudocode; no matched original driving measurement or bit parity claim.

## Recovered and active

The ordinary BMW playable force path now uses `native_automatic.rs` instead of the previous engine-RPM 94% upshift / 34% downshift policy. Suspension, tire force kernels, geometry and body integration are unchanged by this transmission integration.

| Routine | Verified behavior | Active implementation |
|---|---|---|
|673400|Initialize adjacent-gear torque crossover RPM arrays|`AutomaticConfig::build`, called from installed asset loader|
|672fe0 / 66bcc0|Base torque interpolation and full-spool induction for crossover comparison|Loader threshold callback; already recovered induction kernel|
|6920c0 -> 691f90|Classify coupled-wheel RPM against gear thresholds with throttle shaping and hysteresis|`AutomaticConfig::candidate`|
|6af490|Dispatch previous candidate, skip multiple gears when downshifting, require four contacts with surface lateral factor strictly below4 for upshift|`AutomaticConfig::target`|
|6a0aa0 -> 6920d0|Validate target, write gear, clear candidate, set ratio-dependent shift lockout, open fully coupled clutch|`AutomaticConfig::change` and `Vehicle::request_native_gear`|
|691bd0 / 691b30 / 691ac0|Target-ratio shift duration, candidate RPM ratio and gear ratio readers|Asset array and arithmetic in automatic module|
|6af670|Dispatch before stepping shift and manual-override lockout timers|Playable order and `step_timers`|
|6919c0 / 691a10 / 6af740|Existing native clutch requests, timed engagement and crank rotational feedback|Existing native crank integration, now fed native shift state|

Exports: `ghidra-automatic-pass` and `ghidra-automatic-dependencies`. The6af490 export disassembler body omits the jump-table branches from its body list, although Ghidra recovered them in pseudocode; `launch-controller-reset-assembly.txt` retains complete original branch assembly. `automatic-threshold-init-assembly.txt` and `automatic-base-torque-assembly.txt` retain additional bounded objdump ranges. `automatic-constants.json` records original scalar values. No REA connector request was retried during this bounded continuation.

## Algorithms and data flow

Engine reset691ed0 calls673400 with transmission, engine and induction wrappers and two ten-float destination arrays. For each adjacent forward pair, the scan starts at `(limiter+idle)/2`, advances by the original50RPM increment, and compares current fully boosted base torque with next-gear fully boosted base torque multiplied by the next/current ratio. The first strictly greater next-gear result supplies the upshift RPM. Without a crossover before the limiter, the result is limiter minus100RPM. The next gear's downshift base threshold equals that selected RPM times the next/current ratio. The top gear's upshift entry is limiter RPM. This is an executable algorithm, not an arbitrary percentage threshold.

The race BMW transmission layout1e7ac in hash-matched ATTRIBUTES.BIN has header00080009: count8, capacity9. Only eight live ratios are consumed: `[3.2,0,4.1,2.53,1.67,1.23,1,0.83]`, representing reverse0, neutral1 and six forward gears2..7. The ninth storage word0 is not a seventh forward gear. Transmission+7c is0.25 and determines shift lockout duration multiplied by the target gear ratio. A downshift multiplies that duration again by original constant0.25. This lockout is separate from clutch engagement duration.

691f90 reads up/current and down/current thresholds. For forward gears above first, its downshift threshold is the smaller of:

- Previous gear's upshift RPM times current/previous ratio minus200RPM.
- The current downshift base shaped between idle and that base by original0.65, then blended toward the base by current throttle.

A coupled-wheel RPM at or above the upshift threshold requests candidate2 when another forward gear exists. At or below the downshift threshold it requests candidate1 when above first. Upshift takes priority. The RPM comes from EngineRacer+f4 coupled angular speed, not EngineRacer+ec engine angular speed, road-speed synthesis, or HUD speed.

6af740 stores the candidate at its tail only when clutch state0 and ordinary owner gate permits it. On the next update,6af670 dispatches that previous candidate before decrementing timers. Downshifts project the previous coupled RPM through each lower gear ratio and can skip gears until that projected RPM is no longer a downshift candidate. Upshifts require all four wheel contacts and each wheel's surface lateral factor below4. Original6a94f0 getter evidence identifies that metric; it is not the wheel slip magnitude.

6920d0 writes the new gear and shift timer without directly overwriting engine RPM or driven wheel speeds. It changes clutch state0 to2; an already timed clutch engagement is not forcibly restarted. The existing native crank then steps the clutch and requests the recovered0.05-second low-gear or0.25-second higher-gear engagement. The existing timed-clutch torque, engine/wheel coupling, ratio boost and wheel alignment determine torque/RPM response. No synthetic zero-torque pause or RPM animation is added.

Induction692c50 precedes gear dispatch6af670 in the original update. The playable adapter consequently captures the prior shift state for induction, while ratio-boost clutch scaling uses the post-dispatch, post-timer shift gate. These two reads intentionally can differ on the shift-start and shift-expiry frames.

## Boundaries and remaining gaps

The ordinary mode uses automatic control enabled, no damaged-engine owner gate, and no NOS request. Original6a0aa0 event allocation and audio/gameplay notification are not necessary for the motion kernels and remain isolated. Manual gear override requests use original1.25-second lockout elsewhere in6af600; keyboard automatic driving does not invoke them. The state and decay kernel are retained, but no manual gearbox UI is added.

The original player reverse/forward and idle-brake input helpers are investigated separately in this pass. `Vehicle::request_native_gear` exposes the verified setter to that adapter and disables the legacy signed-throttle direction interpretation for that vehicle. Direct kernel test callers retain explicitly identified signed-throttle host input unless they request the original adapter. No claim is made that the original complete owner/controller lifecycle is reconstructed.

Threshold interpolation preserves the original observed fractional-index, induction-factor, reciprocal and comparison f32 spills where recovered. f64 approximates x87 intermediates; bitwise equivalence and original update cadence are unmeasured. Host validation rejects malformed/nonfinite arrays, invalid live ratios, mismatched powertrain records and nonprogressing/unbounded scan domains. These safety checks do not change the valid BMW scan.

## Validation

Six automatic kernel regressions pass: strict crossover sampling, fallback/top-gear thresholds, coupled-RPM candidate hysteresis, native shift/clutch writes, contact and timer gates, exact timer expiry and malformed input rejection. Standalone harness additionally passes the eight existing native powertrain regressions. `cargo check -p nfsmw-drive --offline` and strict Clippy for vehicle/drive all targets passed before the final neutral-ordinal and bounded-scan safety refinements; parent workspace validation covers the final source.

The installed-asset dependency regression prints the computed BMW up/down arrays and checks the eight original ratios and0.25 shift scalar. Parent driving scenarios retain the prior host-policy baseline in `transmission-host-baseline`; before/after Rust differences are evidence of integration effects, not original-game parity.


## Early launch upshift/downshift audit

Final Rust controlled `transmission-native-current/acceleration.csv` shows first-to-second at0.841666667s, second-to-first at1.475s, and first-to-second again at1.916666667s. This is an observed Rust behavior, not established original-game behavior.

The recovered decision explains these transitions without inventing a new threshold:

- At0.825s, first-gear coupled-wheel RPM is8382.93, below the8400 upshift threshold. At0.833333333s it reaches8450.37 while the clutch is fully coupled, creating candidate2. The next update dispatches it at0.841666667s. Engine RPM before the shift is8345.85; using engine RPM would incorrectly suppress this native wheel-based request.
- Target second-gear ratio2.53 times the asset shift scalar0.25 sets shift lockout0.632499993s. The native dispatch-before-timer order keeps it locked until the update after timer expiry.
- Second-gear base downshift threshold is5183.414551RPM. With throttle1, its hysteresis cap is `8400 / 4.1 * 2.53 - 200 = 4983.414551RPM`, which is the smaller value.
- At1.466666667s, coupled speed480.774719rad/s corresponds to4591.06RPM, below that4983.41 threshold, with clutch state0. Candidate1 is therefore correct. The next update dispatches first gear at1.475s.

The initial launch wheelspin permits a high coupled-wheel RPM at low road speed. After the early upshift and traction change, the coupled RPM falls below the original second-gear downshift threshold. The recovered lockout then permits the downshift. These samples support the current candidate source, threshold, previous-candidate cadence and timer ordering; they do not prove that the complete reconstruction reproduces the original launch. Remaining discrepancies may lie in the surrounding wheel/crank/controller/cadence dependencies and need matched original measurements. No arbitrary anti-hunting rule, extra delay or RPM override was introduced.


## Fully manual integration follow-up, 2026-10-17

Q/E fully manual mode is now selectable and defaults on for interactive driving. It uses69ce20 ->6af440 ->6a0aa0 ->6920d0; it does not apply6af600 automatic-override restrictions. Shared timers, crank, clutch and automatic candidates remain active, while6af670 automatic selection is gated off in manual mode. Original automatic remains selectable; its Q/E override wrapper remains isolated. See [manual integration](manual-transmission-pass.md) and [native chain](manual-transmission-native-evidence.md).
