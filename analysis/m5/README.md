# M5 handling reconstruction — evidence ledger

Scope: BMWM3GTRE46 handling, the requested original chase camera and vehicle audio. The M4
Rosewood sector selection, streaming and geographic boundary are unchanged. M5 is in progress;
original-game equivalence has not been established.

Latest audio correction: [original CAR_TRANNY layer](vehicle-audio-whine-pass.md).
Separate BMW-enabled bank, original speed/shift controls, additive stem comparisons
and focused reference analysis around the user-identified 8-second region.

Previous audio correction: [reference MP3 and original audio signal path](vehicle-audio-mp3-pass.md).
Includes full reference diagnostics, floating engine-bank decoding, startup gain,
ordinary audio-shift states, three incremental capture sets and remaining mixing
and limiter dependencies. Vehicle physics and camera are unchanged; no audio
parity claim is made from unmatched recordings.

Previous audio correction: [original player RPM transformation](vehicle-audio-transformation-pass.md).
The selected profile's recovered cubic RPM curve now precedes audio RPM and
blend-rate conversion. Physical ratios and engine behavior are preserved.

Previous audio correction: [BMW configuration and omitted engine bank](vehicle-audio-bmw-mapping-pass.md).
The installed static mapping remains `tvr_cerb`; the correction restores its
original CAR66 eight-player layer and retracts the earlier debug-override label.

Previous audio pass: [original vehicle audio reconstruction](vehicle-audio-pass.md),
including the BMW's verified ordinary sound selection, native Ginsu playback,
compiled skid-bank control logic, real-time output and reproducible audio traces.
Audio consumes simulated state without changing vehicle physics or camera motion.

Latest camera pass: [original chase camera reconstruction](chase-camera-pass.md),
with executable/asset evidence, recording observations, active ports and explicit
remaining dependencies. Camera changes do not alter vehicle physics.
The confirmed default is close chase with the recording's source-backed
WidescreenFix Scaling1 projection. The unmodified executable projection remains
selectable with `--camera-projection original`.

Previous investigation: [excessive high-speed acceleration](high-speed-investigation.md).
The measured discrepancy remains unfixed; source-backed parameters were preserved.

Previous evidence: [original gameplay video analysis](gameplay-video/README.md),
including confirmed manual Q/E controls, two timestamped upshift transitions,
camera comparisons and newly observed HUD discrepancies.

Latest integration pass: [manual transmission with Q/E](manual-transmission-pass.md),
including the original filtered RPM HUD feed and corrected10000 dial range.

Previous integration pass: [HUD and body roll](hud-roll-pass.md).

Previous pass: [transmission-rest-pass.md](transmission-rest-pass.md).

Transmission and rest evidence: [automatic-transmission-integration.md](automatic-transmission-integration.md), [low-speed-investigation.md](low-speed-investigation.md), and [body rest dependency audit](low-speed-body-rest-audit.md).

Previous manual-feedback pass: [manual-feedback-pass.md](manual-feedback-pass.md). Keyboard, stock tuning confirmed by the user.

## Current integration status

The playable vehicle now uses the contact-to-body force path described in
[force-path-integration.md](force-path-integration.md): suspension loads, tire slip
and grip, per-wheel brakes, differential distribution, aero, force/moment
accumulation and rigid-body motion. Verified engine blending, independent steering
angles and asset-derived mass are preserved. The old bicycle yaw and direct road
braking are bypassed in this profile.

Material identity and spatial contact detection still use declared world adapters;
body impacts, native airborne behavior, and upstream keyboard speed/device input
remain incomplete. Original ordinary automatic selection and shift transitions
are active; original driving equivalence remains unmeasured. Native kernels alone do not establish handling parity.
Initialized runtime snapshots are parameter evidence, not driving measurements.

Subsystem evidence: [powertrain.md](powertrain.md), [tire-kernel.md](tire-kernel.md),
[suspension-kernel.md](suspension-kernel.md),
[rigidbody-findings.md](rigidbody-findings.md), and
[player-steering.md](player-steering.md). The audit below describes the historical
pre-integration baseline; current activation and validation are recorded in the
contact-to-body integration ledger.

## M5.1: Rust audit (pre-integration baseline)

`crates/nfsmw-vehicle/src/lib.rs::Vehicle::step` sanitizes inputs, caps a call to
0.1 s and subdivides by 1/120 s or 0.15 units of travel. `substep` runs steering,
powertrain, drag, braking, speed clamp, kinematic yaw, projected wheel support,
wall rejection, visual pitch/roll and wheel rotation, in that order.

| Component | Verified basis | Approximation / missing behavior |
|---|---|---|
| Engine | M3 assembly 0x672fe0 base interpolation; getter 0x691d40 factor 1.3558 | Launch RPM = idle + throttle*2000; no independent crank dynamics or recovered modifiers |
| Transmission | Original ratio array and final drive 3.4 | Instant upshift at 94% limiter, downshift at 34%; no clutch/shift delay; wheel-speed RPM coupling |
| Longitudinal force | Original torque samples | Efficiency 0.85, unconfirmed mass 1300, acceleration cap 9.5, resistance speed*0.035+speed*abs(speed)*0.0018 |
| Brakes | None beyond raw asset record identity | Direct 15 m/s² service deceleration, extra 10 handbrake; no per-wheel torque or traction |
| Steering | Original wheelbase 2.73 | Target input*0.55/(1+abs(speed)*0.035), interpolation min(9*dt,1) |
| Tires / lateral motion | None | No lateral velocity, slip, load-sensitive grip or yaw inertia; bicycle yaw clamped to +/-1.8 |
| Suspension | Original static wheel placement/radius | Height averaging, visual pitch/roll interpolation min(12*dt,1); no spring/damper forces |
| Ground contact | Render-triangle collision proxy | Four supports required, missing support stops car; no native airborne dynamics/contact patches |
| Collision | Render triangle positions | Three body spheres, hard stop, provisional curb clearance; no native impulse/restitution |
| Clock | Deterministic Rust fixed tick | Original scheduler cadence/order not yet verified; do not label 120 Hz original |

Confirmed M3 evidence is retained in `../m3/native-findings.md`, with full REA
responses and executable-linked pseudocode. Raw BMW chassis, brake and tire
values in `../m3/native-attribute-records.json` are observations, not named physics
parameters until a native consumer establishes their use.

## Original component update entry

Executable SHA-256: `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.

EngineRacer primary vtable `0x8ab758`, slot +0x18, points to `0x6af740`.
Existing M3 REA Evidence `ev_bf07c63e030f28db3ee07bcace822f8d3fabbd01212ab42b7972ae57e9e7a17e`
shows stateful crank/drivetrain calculations, neutral/reverse branches, wheel
coupling, dynamic modifiers, and output torque at object+0x80. Several pseudocode
variables are uninitialized artifacts of missing x87 recovery; assembly must
resolve those before translation.

SuspensionRacer constructor `0x6b1bb0` installs vtable `0x8abb48`; slot +0x18
points to `0x6b1dd0`. M3 default analysis did not define that entry. A focused
Ghidra 12.1.4 run now explicitly disassembles the confirmed vtable target, without
whole-program auto-analysis. Full pseudocode, assembly, body ranges and decoded
references are retained in `ghidra/0x6b1dd0.txt` (body 0x6b1dd0..0x6b20e3).
This is static evidence, not observed execution. `tools/M5Focused.java` and
`tools/run_m5_ghidra.py` reproduce the bounded recovery. Function signatures and
unknown-call stack effects may be incomplete; assembly takes precedence.

Verified update structure from assembly:

1. Require object+0xec and +0xe8 interfaces; otherwise return.
2. Read owner interface at +0x48, virtual slot +0xcc; optional result+0xc feeds
   0x68d800. Build per-step context via 0x69d4d0 with the caller's stack argument.
3. Update transient state at +0x1a4 and +0xf8; evaluate scalar helpers 0x68d5f0
   and 0x68d640.
4. Loop exactly four times over pointers at object+0x1b4, +0x1b8, +0x1bc,
   +0x1c0, calling 0x68dfe0 with four stack arguments (0x6b1fda..0x6b200b).
5. Call 0x68d8e0, 0x68f0d0, 0x6aa020; another four-element loop calls 0x66a460
   with the original timestep argument (0x6b208b..0x6b20a3).
6. Clear +0x1a8/+0x1ac, call 0x68d460, 0x6a8f40, 0x69d120; return popping 4 bytes.

The wheel constructors below establish the four-element structure as wheel
processing. Force semantics still need the helpers. `ghidra/0x69e4a0.txt` establishes interface
refresh writes to +0xe8/+0xec/+0xf0/+0xf4, rather than guessing them from names.

### Physics dispatcher to component update

Focused assembly now establishes this static chain:

```mermaid
flowchart TD
  A[0x6ed070 scheduled-list traversal] --> B[0x6ecd90 rate/mode gate]
  B --> C[0x67b4b0 Physics owner callback]
  C --> D[Owner virtual +0xc update]
  C --> E[0x67b390 component-list traversal]
  E --> F[0x66fba0 enabled gate]
  F --> G[Primary vtable +0x18]
  G --> H[0x6af740 EngineRacer]
  G --> I[0x6b1dd0 SuspensionRacer]
```

0x6883e0 and 0x686790 register the literal `Physics` through 0x6ee9b0 with
factor 1.0. They install callback interface vtable 0x8aa5a8 at owner+8;
its slot+4 is 0x67b4b0. 0x6ee9b0/0x6ed0f0 create a 0x28-byte scheduled node
through 0x6eccd0. Node+4 holds the callback interface, +0x14 the next node,
+0x18 mode/disabled flags and +0x20 the subscription ticket. 0x6e89a0 inserts
nodes sorted by their +0xc key. 0x6ed070 traverses global list 0x9885d0 and
passes manager+0x1c and its caller argument to 0x6ecd90.

0x6ecd90 skips disabled/zero-rate nodes. Mode 0 accumulates node+0 into
node+8; upon reaching 1, it calls interface slot+4 with ticket and
`base_dt / node_rate`, then subtracts 1. Mode 1 additionally accumulates
the second time argument into node+0x1c and delivers that accumulated time
when its rate threshold is met. This is an observed conditional scheduler,
not evidence of a particular Hz value.

0x67b4b0 matches the ticket against owner+0x7c and checks owner+0x48, then
calls owner primary vtable+0xc before visiting its component list at owner+0x9c
(head at +0xa0). 0x67b390 passes the same timestep to 0x66fba0 for each node's
component pointer. 0x66fba0 checks component+0x2d and tail-jumps to primary
vtable+0x18. The tail jump preserves the stack timestep even though Ghidra's
pseudocode incorrectly omits that parameter. This joins the previously recovered
EngineRacer and newly recovered SuspensionRacer updates to their dispatcher.

Still open: the outer caller that supplies manager timing, exact active mode,
original tick frequency/substeps, specific BMW component-list order and rigid-body
integration order. The linked-list traversal is verified; a specific
engine-before-suspension ordering is not. Candidate seeds 0x6868a0, 0x6884f0,
0x6f7de0 and 0x6f8800 were rejected as incomplete/invalid entry guesses; their
exports are retained as negative evidence. Vtable thunks 0x6a05f0/0x6a9730 are
destructors, not update callbacks; the actual owner callback is 0x67b4b0.

## Reproducible baseline and comparison

Run `cargo run -p nfsmw-vehicle --example handling_trace --offline -- SCENARIO`
and redirect stdout to CSV. Scenarios: acceleration, braking, circle, steering,
cornering. The synthetic flat fixture is isolated from gameplay geography.
`powershell -File tools/run_m5_baseline.ps1` regenerates all five baseline traces
and metrics, then runs the comparison-tool tests.
Each trace includes initial state and fixed 120 Hz samples, pose, speed,
steering, RPM, gear, exact input and collision/boundary flags. The copied base
BMW powertrain fixture is original-derived; mass and efficiency are explicitly
provisional. No gameplay controller constants were tuned for these results.

Run `python tools/compare_handling.py candidate.csv --original original.csv`.
Paired traces require identical timestamps and inputs; conversion/resampling
must be explicit. Reject nonfinite/nonmonotonic captures, collisions and boundary
hits. The tool reports metrics and differences without a parity pass threshold.
`python -m unittest discover -s tools -p test_compare_handling.py` verifies
analytical acceleration/braking/circle measurements and invalid capture rejection.

Original capture protocol: record executable/attributes hashes, active ASI/DLL
mods, vehicle preset/upgrades/tuning, assists, transmission/input device, NOS/
speedbreaker state, surface/grade and timing method. Use the same BMW variant,
flat unobstructed course and normalized input schedule; at least three repeats.
Capture actual world position, heading, speed and wheel steering at physics ticks
when their runtime addresses are verified. Video/HUD-only measurements may be
retained separately with uncertainty, but cannot supply steering-angle or slip
ground truth. Do not fabricate original CSV from Rust or a conventional formula.

Acceleration starts at rest, full throttle for 30 s. Braking starts at 100 km/h,
zero throttle/full brake. Circle starts at 10 km/h and coasts at full steering
(radius varies with speed; this is not a steady-speed skidpad). Steering starts
at 60 km/h, coasts, full steering from 1 to 3 s, then releases. Cornering starts
at 60 km/h, half throttle, half steering from 1 s. Pre-roll gearbox/RPM state in
an original comparison must match; injected Rust speed with idle RPM is only a
baseline fixture, not a complete matched launch state.

Current original-game captures: **none**. Baseline JSON explicitly reports
`original_comparison: not measured` and `parity: not established`.

## Remaining component gates

- M5.1: dispatcher-to-component loop, wheel structure and Rust audit established;
  outer timing, BMW component order and integration dependencies remain open.
- M5.2: engine rotational dynamics, clutch, gearbox schedule and drag.
- M5.3: per-wheel brake torque and original brake-layout consumers.
- M5.4: steering input filters, tire forces, lateral/yaw dynamics and grip.
- M5.5: springs/dampers, wheel angular integration, ground-contact processing.
- M5.6: matched original traces for all five scenarios and measured residuals.

Each gate requires source addresses/assembly, parameter provenance, tests and
observed differences. Unresolved gates remain open; M3/M4 acceptance is not M5
handling acceptance.

## Incremental component findings and Rust ports

The matching target was opened through REA with the M3 snapshot. New
`analyze_function` and `xrefs` requests each hit the connector's 300-second
timeout, retained in `rea/`; the REA session was closed. Bounded standalone
Ghidra recovery succeeded using the installed engine, with workspace-local
settings and no changes to the installed game or MCP configuration.

`evidence-index.json`, generated by `python tools/m5_evidence.py`, preserves
each focused export's SHA-256, entry, inclusive body and direct callees, plus
section-mapped original executable constants/vtables and hash-matched BMW asset
records. The `ghidra-*` folders retain full assembly, decompiler text and bounded
xrefs. Explicit candidate seeds do not prove reachability; only decoded calls,
constructors and vtables establish the relationships described below.

### Wheel structure and brakes

M3 constructor assembly at 0x6b1c2b..0x6b1c90 plus new wrappers establish:
SuspensionRacer+0x98 is tires (class 0xbd38d1ca, wrapper 0x6a53d0), +0xac
is brakes (0x36350867, 0x6a54b0), +0xc0 is chassis (0xafa210f0, 0x6a5440),
and +0xd4 is transmission (0x07a7a3e5, 0x6a5590). Each wrapper has layout at +8.
The base also has a chassis wrapper at +0x70, layout pointer at +0x78.

0x69e290 allocates four 0x140-byte wheel objects, passing tire/brake wrappers
and wheel ordinal to 0x69d970. That constructor writes radius to wheel+0xc4,
ordinal to +0xf8, axle index (ordinal>>1) to +0x10c, tires wrapper to +0x100
and brakes wrapper to +0x104. Thus +0xf8 in **wheel** objects is a wheel ordinal,
whereas the same offset in **suspension** is transient state; these must not be
conflated. 0x66a460 decrements wheel+0xb0 as a timer; it is not wheel integration.

The no-contact arithmetic segment of 0x68e370 reads brake layout+8+4*axle
(race BMW 475 front, 600 rear), multiplies by 1.3558, global 0x8f8a90 (default 4)
and wheel+0xc8 input. Layout+0x10 (925) is multiplied by 1.3558, global 0x8f8a94
(default 10) and wheel+0xcc input. Both oppose **positive** angular speed and
take the positive branch at zero/negative speed. Accumulated brake torque and
drive torque are divided by global 0x8f8ab0 (default 10), producing angular
acceleration; integrate with the supplied timestep. The divisor's physical
interpretation as rotational inertia is inferred; its arithmetic is observed.

`native::integrate_free_wheel` ports only 0x68e3ab..0x68e447 plus the locked
branch. Tests cover original numeric values, reversed direction, handbrake,
zero/crossing branches and invalid host inputs. This **is not the full wheel
update**: 0x68e220 first performs lock detection (including additional brake
layout factors), and 0x68e2e0 afterwards clamps sign changes using wheel+0x138
history. The isolated arithmetic permits a zero crossing; the full wrapper may
clamp it. Existing accumulated/contact torque is an explicit input. x87 memory
rounding points are retained where observed, using f64 intermediates; exact
80-bit/bitwise parity remains unverified. All globals listed are executable
defaults, not measurements of runtime-modified values.

### Steering

0x69e9e0 chooses a steering branch, then calls 0x68d6a0. In its ordinary branch,
normalized context steering (+0x8c) is multiplied by tires layout+0x48 (race BMW
0.9), 45 (0x8a0dbc) and 1/360 (0x89095c), producing turns. The special branch
0x69e820 and upstream filtering remain unresolved.

0x68d6a0 multiplies turns by native 2*pi, subtracts 2*pi once above pi, and
splits magnitude `a` into `a` and `wheelbase*a/(front_track*a+wheelbase)`.
It swaps signed outputs for negative turns, then builds and transforms sine/
cosine direction vectors. Chassis+0x54 supplies wheelbase 2.73 and +0x20 supplies
front track 1.61. `native::steering_angles` ports the angular split, with numeric,
sign-symmetry, wrapping and zero tests. Assignment of its two output pointers
to displayed left/right wheels, basis transformations, upstream steer filtering
and tire feedback still require integration. It does not replace the active
single-angle bicycle controller.

### Tire/contact dependencies

0x6aa020 is the central per-wheel contact/suspension force path called by
0x6b1dd0. It invokes steering setup 0x69e9e0 and wheel input modulation 0x6a9b40,
then per-wheel contact routine 0x671530, loaded-wheel force routine 0x69da90,
or no-contact update 0x68e370. It accumulates force vectors and lever-arm cross
products, applying them through the rigid-body interface (virtual +0x84).
Raw pseudocode has unresolved-call/x87 artifacts and must not be copied as
compilable equations. 0x68e090 uses load-indexed curve objects and tire layout
factors; 0x68e180 supplies a speed-dependent modifier conditioned on rear wheel
ordinal, rotation sign and lock state. The full curve tables, tire slip law,
spring/damper law and rigid-body integration remain open.

### Baseline observations and validation

The provisional flat-fixture model records 0–60 km/h in 1.8451 s and 0–100 in
3.2697 s; braking from 100 km/h reaches the <=0.1 m/s measurement threshold
in 1.7417 s over 23.5407 m. The coasting circle mean path radius after 3 s is
4.8308 m, with changing speed. The steering pulse reaches 90% of its observed
peak in 0.2917 s. Half-throttle/half-steering cornering reports a mean kinematic
lateral acceleration after 3 s of 51.7629 m/s² and essentially zero path slip.
These are diagnostics of the current approximation; no original delta is known.
The latter behavior is consistent with the missing lateral velocity state.

All original 15 vehicle tests pass; the five new native-kernel tests pass, as do
the five analytical/capture-validation Python tests. Workspace regression output
is retained in `workspace-tests.log` (63 passed, 14 opt-in tests ignored). The
opt-in original-asset powertrain test also passes separately, retained in
`original-powertrain-tests.log`; it checks asset parameters and malformed data,
not driving parity. Clippy with warnings denied and formatting checks pass.
Baseline fixtures remain separated from
the playable map and no gameplay handling constants have been tuned.
