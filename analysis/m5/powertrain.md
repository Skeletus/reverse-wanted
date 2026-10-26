# M5 engine/transmission continuation

Target identity: speed.exe SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
Static executable evidence only; no original driving measurements or parity claim.

## Reproducible evidence

`tools/run_m5_powertrain_ghidra.py` uses a separate `m5-powertrain` project,
the same installed Ghidra 12.1.4/JDK as the established runner, no auto-analysis,
and deletes its temporary project. Two exports retain complete assembly,
pseudocode, body bounds and bounded references:

- `ghidra-powertrain/`: 0x6af740, 0x6919c0, 0x691a10, 0x692140,
  0x6922c0, 0x692380, 0x692690, 0x6a0910, 0x66bb00, 0x691c30,
  0x691c10, 0x691af0, 0x401ae0, 0x401d70, 0x401da0, 0x401d10.
- `ghidra-powertrain-virtual/`: primary vtable slots 0x2c..0x50:
  0x6a04e0, 0x6920d0, 0x6a05e0, 0x692840, 0x692eb0, 0x692c50,
  0x692930, 0x6af670, 0x6920c0, 0x691d40.

`engine-prior-assembly.txt` is a convenience extraction of existing REA
`ev_bf07c63e030f28db3ee07bcace822f8d3fabbd01212ab42b7972ae57e9e7a17e`,
not new evidence. Untyped decompiler output still loses x87/register state;
the equations below follow assembly and do not copy its uninitialized variables.

## Verified kernels and dependencies

### Off-throttle torque: 0x6a0910

Reads engine wrapper layout from object+0x14c, array header at layout+0x3c,
stride +0x40, float samples at +0x44. For count >1, clamps input RPM to
idle (+0x5c) through limiter (+0x58), then computes
`u=(rpm-idle)/(domain_upper-idle)*(count-1)`, where domain upper is +0x54.
Uses truncation index and linear interpolation between current/next samples,
clamps the resulting factor to 0..1, and returns `-base_torque*factor`.
Count one uses its sole sample without that factor clamp. Count zero uses
the native fallback allocator 0x6269b0, whose result is unresolved; Rust rejects
an empty curve instead of inventing one.

The BMWM3GTRE46 engine layout file offset 0x132f0 in hash-matched attributes.bin
has header 0x00030003, stride 4, factors 0.7/0.8/0.9, +0x50=10,
domain upper 9500, limiter 8500, idle 800. The pre-existing record ledger also
contains the street BMW; its engine extras coincide, but its transmission differs.
These offsets now have native consumer provenance, rather than raw-value naming.

Call 0x6afa03 obtains the existing positive torque through virtual+0x50;
0x6afa12 passes that torque and engine RPM to 0x6a0910. At 0x6afadd..0x6afb07,
the ordinary branch combines `base_torque*throttle + drag_torque*(1-throttle)`.
Special owner conditions at 0x6afa23..0x6afa6d can replace this calculation.
The drag sign can also be reversed at 0x6afac0..0x6afad7 depending on gear,
clutch state and driven wheel speed. These branches are separate dependencies.

Expected ordinary adapter change: coasting produces negative crank torque
derived from the recovered drag curve, diminishing toward full throttle. This
does not itself establish the native longitudinal acceleration: tire traction,
engine/wheel angular coupling, clutch, drivetrain feedback and rigid-body forces
are still required. A longitudinal host adapter must retain that distinction.

### Rotational divisor: 0x66bb00

Assembly computes `(engine_layout[+0x50]*0.025 + 0.25)` times 1 when its boolean
argument is true, or 0.35 otherwise. 0x6af7f2..0x6af821 passes `gear != 1`, so
neutral reduces this scalar. BMW produces 0.5 in gear, 0.175 neutral.
It is stored at stack+0x38 after call cleanup, then used as a divisor in
0x6afc53 and the final engine angular acceleration integration. The interpretation
as rotational inertia is inferred; arithmetic and use as divisor are verified.
Prior untyped pseudocode incorrectly conflates this with idle angular speed.
Do not integrate a crank state using the raw pseudocode's denominator.

### Clutch transition: 0x6919c0 / 0x691a10

0x6af87e selects EngineRacer+0x198 as the transition object. +0 is integer state,
+4 remaining duration, +8 initial duration. State 2 accepts an engagement request:
positive duration enters state 1; zero duration enters state 0. Other states ignore
the request. Update subtracts dt only while remaining >0, changing state 1 to 0
only on a strictly negative result. At exact zero it remains state 1, but returns
full engagement. Preserve this unusual edge instead of changing it to `<=0`.

Returned engagement factor: state 2 =0.25, state 0 =1,
state 1 =`1-0.75*clamp(remaining/duration,0,1)` using 0x401ae0. That helper guards
range spans <= executable epsilon 0.000001. Engine update requests 0.05 seconds
for first/reverse launch branches and 0.25 seconds for other forward gears;
neutral and low-RPM/low-throttle launch explicitly keep/open state 2.
This factor is not an arbitrary shift delay to insert into the existing instant
gearbox: the state-specific torque/coupling branches must also be integrated.

## Native loop dependency map and remaining limits

Primary vtable 0x8ab758 points +0x34 to constant-true 0x6a05e0; therefore this
EngineRacer update selects engine layout+0x58 (limiter) for its upper angular
bound, rather than the +0x54 alternative. +0x3c is 0x692eb0: input/interface gate
then owner input context+0x14 provides throttle, otherwise zero. +0x38 is
0x692840: a speed-dependent throttle reduction using engine array+0x2c and a
virtual speed reader. +0x40 is 0x692c50, +0x44 0x692930, +0x48 0x6af670;
their complete exports retain further modifiers/timers. +0x4c is 0x6920c0,
a thunk to 0x691f90 with per-gear up/down thresholds and throttle dependence.
Thus the existing 94%/34% instantaneous shift thresholds remain approximations.

0x692140 samples the four suspension wheel angular speeds through virtual+0x50,
selecting axle contributions according to transmission+0x70 and direction.
0x692380/0x692690 write driven-wheel angular state/limits via that interface.
Until the corresponding wheel-side implementations and the feedback state are
available, a wheel-speed-derived RPM adapter is not native crank dynamics.

`native_powertrain.rs` ports the drag curve, divisor, clutch transition,
gear-dependent clutch request, state-specific clutch torque and coupled-state
angular-acceleration feedback. The latter are integration kernels, not a complete
engine update.
It rejects malformed host inputs; these checks are host safety policy, not
recovered native behavior. f64 approximates x87 extended intermediates and f32
stores follow explicit memory rounding; bitwise equality remains unverified.

Validation: compile and execute `rustc --edition=2021 --test
crates/nfsmw-vehicle/src/native_powertrain.rs -o analysis/m5/native-powertrain-tests.exe`.
Eight tests cover BMW numeric values, separate limiter/domain bounds, single vs
multi-sample clamp, all clutch states, exact-zero/overshoot timer edges, ignored
engagement requests, and invalid host inputs. These are native arithmetic
regressions, not original-game driving comparisons.

## Partial-throttle regression investigation (2026-10-14)

Assembly `engine-prior-assembly.txt` at 6af9a5..6af9f9 proves the low-gear
open predicate is `(engineOmega <= threshold && previousCoupledOmega <= threshold
&& throttle < .1)`. Threshold is idle angular speed plus 800 RPM for first,
2400 RPM for reverse. Otherwise 6919c0 receives **0x3d4ccccd = .05 seconds**.
The earlier .1-second documentation was incorrect. Neutral opens only a fully
coupled state; it does not interrupt a timed engagement. The clutch timer is
stepped before this request, so its returned factor belongs to the previous state.

6afadd..6afb07 really blends positive torque times throttle plus negative drag
times `(1-throttle)`. This internal torque can be negative at .3 throttle. Feeding
it directly to the wheels is an adapter error: 6afb58..6afc12 instead produces
engaging-clutch output `clamp(engineOmega-coupledOmega,-300,300)*20*factor`.
The gain halves on a sign-crossing of successive delta RPMs when both absolute
values exceed 2000. Open-clutch output is zero. Coupled-clutch output initially
equals the blend, but 6afc47..6afd0b applies acceleration feedback and
**MIN(correction,0)** (401da0); a positive clamp would be incorrect.

Wheel interface table 8abac8 slot30 resolves to 6a94f0, reading wheel+f0 surface
lateral multiplier (`ghidra-crank-wheel-feedback/0x6a94f0.txt`). 6922c0 averages
that value over driven axles. At 6afd58 the multiplier is the gear direction
sign (stack+30), not contact fraction (stack+2c). With positive contact count,
throttle>.2, direction*averageSurfaceLateral>.1, gear<=2 and coupled-engine<0,
the update sets coupled=engine and calls692380(engine/effectiveRatio). This
wheel-state feedback is another mandatory dependency before connecting torque.

Bounded exports `ghidra-crank-dependencies` preserve692380 and478d00. 692380
adds `(target-692140(0))` to the driven wheel pair. Below40mph, or when neither
wheel of that pair contacts ground, it first averages the pair; otherwise it
preserves their differential speed. The 40mph constant is891184 and the speed
conversion8967e0=2.236989974975586. It does not simply overwrite both wheels.
478d00 calls scalar46f7c0 using descriptor8f8fd8: five pairs at8f8da0 are
`[-10,1],[-7.5,.96],[-3.5,.925],[-.3,.875],[-.05,0]`. The low-gear engine
reaction branch samples this at `(reaction+net)*1000` (894200=1000), then adds
curve*transmission74*(reaction+net) when reaction<net and the sum is negative.
These facts do not establish that .3 throttle should accelerate the original
vehicle; an original-game matched capture is still required.

## Ordinary crank and induction integration

`native_crank.rs` now supplies the ordinary arithmetic boundary and the actual
four-wheel angular-state writes. The caller supplies torque curve values at
the persistent engine angular speed; body velocity does not synthesize RPM.
The host automatic gear choice remains provisional. It supplies no synthetic
native shift timer, so interface6a05a0's engine+88>0 gate is explicitly false.
Native6920d0 sets that timer during a native gear change;6af670 decrements it.

Reset6a0760 proves omega=idle*.104719758, coupled omega0, clutch state0/timer0,
first-gear ordinal2, prior delta RPM0, induction spool+90=0 and boost+98=0.
691ed0 then computes engine+190 through66c2d0/66c180, so zero is **not** a valid
ready-to-drive peak-RPM input.66c180 scans the torque samples with induction at
throttle1 and selects the first strictly greater modified torque, then clamps
the chosen sample RPM to idle..limiter. It does not optimize an interpolated curve.

`crank-attribute-dependencies.json` and reproducible read-only extractor
`tools/inspect_m5_crank_attributes.py` preserve engine/induction/transmission
layouts, offsets and the attributes SHA256. BMW engine samples are
170/251/340/428/467/452/411/375/350, spaced800..9500. Induction layout11e44
has low boost+0=.2, high boost+18=.2, vacuum+8=-.05, threshold fraction+c=.2,
rise seconds+10=2 and fall seconds+4=.25.66bc60 gives threshold2340RPM.
At/above that threshold66bcc0 yields constant .2 at full spool; below it the
vacuum modifier is nonpositive. Thus sample467 at5150RPM is the modified peak.
The loader now calculates this rather than inserting5150 as a tuning constant.
Transmission+6c=.3 and+74=.8 are also loaded directly.

66bb30 classifies this induction as thresholded type1.692c50 maps throttle
through normalize(throttle,0,.5), forces target spool0 below threshold or during
a shift, rises bydt/2 and falls bydt/.25, and clamps spool0..1. Its torque
modifier is spool*66bcc0. The playable state now retains this spool and computes
positive torque with the modifier before passing that same positive torque to
6a0910 drag, matching6af9fe..6afa17 order. Pressure/display+94 has no torque
feedback and is not ported. Performance-packet modifiers, damaged-engine
override, oscillation and native automatic shifting remain outside this ordinary
boundary. The existing base torque-curve implementation still uses host f32
arithmetic; bit parity with x87 is not claimed.

Bounded exports are in `ghidra-crank-init`, `ghidra-crank-peak`,
`ghidra-crank-induction-threshold`, `ghidra-crank-induction-kind` and
`ghidra-crank-ratio-gate`. Five native-crank unit tests pass, covering the BMW
peak/spool, wheel selection, differential-preserving alignment, airborne-only
limiting and separation of negative internal engine torque from engaging-clutch
output. `cargo check -p nfsmw-drive` passes after the config/loader integration.
These arithmetic regressions do not establish original driving parity or a
particular original-game .3-throttle resting-speed measurement.
