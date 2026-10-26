# Wheel brake/grip modulation continuation

Target: speed.exe SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
`ghidra-controls-typed/` retains bounded assembly/pseudocode for0x6a9b40,
0x69ebf0,0x68ef10,0x6a9760 and arithmetic dependencies. Reproduce through
`tools/run_m5_controls_ghidra.py`; signature refinements are retained in
`tools/M5ControlsTyped.java`. Some decompiler reused-variable/x87 artifacts
remain; branch equations below are assembly-supported. `rear-steering-grip-objdump.txt`
independently retains0x6a9760's body and switch table.

## Native input modulation (0x6a9b40)

`native_controls::modulate_wheel_inputs` performs the four-wheel arithmetic
through the final0x6a9760 call, whose state kernel is separate. Explicit context
and owner fields prevent hidden substitute defaults. The caller's wheel state
must first receive0x68dfe0 reset and0x68f0d0 drivetrain distribution.

Handbrake recovery suspension+1b0 increases at executable1/sec to1 while input
<.5, otherwise decreases at20/sec to a floor.5. It combines with
`1-suspension[+108]` in rear grip modulation. Constructor0x69d900 calls0x68df60 with ECX=suspension+11c. Reset writes
relative+94=1, proving initial recovery at suspension+1b0=1; constructor
6b1bb0 clears assist+108 and transient+f8. `ControlState::default` ports these values.

Service brake starts as context+5c for both axles; owner modifier+8 changes
the front by factor`1+bias*.5`, rear by`1-bias*.5`. When throttle>.8,
service brake>.5, abs(forward velocity*2.236989974975586)<10 and the axle is
driven, native overrides that axle's brake input with abs(mph)*.05. Transmission
+70 selects driven axle membership; race BMW0 means rear only. This is a
burnout/control branch, not an arbitrary brake-force limit.

Front handbrake iszero. Rear uses context+7c, with+.5 when input>.2,
body path-slip radians>.3 and forward mph<80. The positive slip comparison is
asymmetric; do not replace it with abs(slip). Rear grip comes from0x68ef10,
then is blended as`1+(rear_grip-1)*(1-assist_amount)*handbrake_recovery`.
Front transient boost is`1+abs(steer)*transient*.75`; it writes lateral
multiplier+e8 and also multiplies friction+ec. Owner modifier+4 writes
lateral/longitudinal grips as`1 +/- bias*.2`. Context+d0/+d4 multiply friction.
Forced wheel-brake mask+ce sets service1/handbrake0 and multiplies friction.3.
Context+c4 bit0 multiplies all wheel friction by.25.

The function reports whether0x69eac0 launch/traction state update is required:
mode+c8!=1, mode+cc==2 and throttle>=1. Otherwise native resets launch fields
+10c/+110/+118 tozero,+114 to1. Those launch fields affect the later drivetrain
distribution and remain a separate unresolved host boundary, not an implicit
replacement by the existing instant shift logic.

## Tire array mixing and rear slip grip

0x69ebf0 reads the tire array header at layout+0 (BMW four samples.3/.65/1/1.2).
Without engine interface it returns first sample. With engine interface, its
virtual+1c supplies a nonnegative divisor; negative returnszero. For count>1,
it computes`min(abs(speed_magnitude)/divisor,1)*(count-1)` and interpolates.
Mode+c8==1 replaces this with.1. An owner controller result with byte+12==0
adds2.5 in0x6a9b40; caller supplies that branch explicitly.

Division direction was checked against original opcode bytes **DE F1** at
0x69ec3a. `x87-division-probe.rs` executes only those arithmetic instructions
with ST1=100/ST0=20 and records0.2 in `x87-division-probe.log`; it does not
execute or patch the original game. This resolves conflicting disassembler
mnemonics and decompiler extra-ST0 artifacts. The native divisor dependency is now recovered below; no conventional RPM ratio is substituted.

0x68ef10 ordinarily returns
`1+abs(context24)+min(cap, speed_ramp*abs(slip_radians)*tire_mix)`.
The speed ramp linearly extrapolates from globals9377f4/9377f8 toward
8f8d38=30/8f8d40=1; it deliberately has no lower-bound clamp. Cap8f8d3c=.35.
Handbrake>.5 and abs(slip)<20*degrees_to_radians bypass the slip/ramp term.
`ControlGlobals` requires initialized9377f4/9377f8 explicitly. The later
`runtime-force-globals.json` records both aszero in four read-only samples;
`runtime-force-curve.json` corroborates them in one further sample. These are
observed session values, not arbitrary zero assumptions. `globals_from_reader`
reads remaining executable-addressed fields and accepts those initialized values.

## Rear grip assistance state (0x6a9760)

`update_rear_assist` ports suspension+104/+108 state/amount and rear wheel+12c
capacity calculation. Existing active state resets under context flagbit0 or
mode+c8==1. States0/3 reduce amount2/sec; states1/2 increase8/sec. Amount clamps
0..1, with additional native state transitions driven by speed, handbrake,
path-slip turns, steering, throttle, angular context+94 and history+140.
These are recovered game assists; a conventional grip coefficient cannot replace them.

For positive amount, original0x8f8fb0 curve maps the combined angular/steering
input to both rear capacity multipliers, with samples
1.1/.95/.87/.77/.67/.6/.51/.43/.37/.34. The result also reports two external
side effects rather than silently claiming them implemented: owner callback+4c
and a rigid-body+94 impulse requiring scalar curve0x938210 and world
axis context+10. Caller must apply these requests or label the active adapter
incomplete. Wheel force arithmetic alone is not the complete yaw assist path.

## Actual derived owner mode

The earlier base-owner0x8aa518 slot+30 is not the playable derived IVehicle
mode getter. Constructor0x689020 registers interface function0x4040e0 at
owner+ac, then installs vtable0x8aa828. Its slot+30 points to0x6880c0:
`MOV EAX,[ECX+98];RET`, reading **owner+144**. Constructor0x6891fe initializes
that field tozero. Derived owner+2c instead has vtable0x8aa940 and represents
a different interface. Later mode writes remain a separate search boundary;
constructorzero establishes initial mode, not every runtime mode.

## Regression boundary

`wheel-controls-tests.log` retains12 passing standalone tests (seven modulation
and rear-assist tests plus five existing tire kernels). Tests cover axle bias,
forced masks, driven-axle burnout brakes, mix division/interpolation, negative
speed-ramp extrapolation, handbrake bypass, assist state/ramp ordering and
reported external side effects. Source harness:`wheel-controls-test-harness.rs`.
Fixtures explicitly supply runtime-dependent control globals; they are arithmetic
regressions, not original-game driving captures or a parity assessment. f32/f64
ports do not claim bit-identical x87 precision.



## Completed engine divisor adapter

Suspension+f0 queries interface function404010. EngineRacer constructor6b37b0
registers that interface at engine+4c and installs vtable8ab720; slot+1c is
692580. It calls66c610 with transmission, engine and tires wrappers, limiter
RPM and highest logical gear. Full focused exports are retained in
`ghidra-tire-mix-divisor`; independent assembly in`engine-tire-divisor-objdump.txt`
and`tire-divisor-calculation-objdump.txt`.

At general RPM, the native calculation is
`((rpm-idle)/abs(gear_ratio*final_drive)/(limiter-idle))*limiter*mean_tire_radius*0.104719758`.
Tire radius derives from tire layout+28/+2c aspectpercent, +30/+34 rim inches
and+40/+44 widthmillimetres, using native .01/.002/.0254 factors. This is the
actual recovered divisor consumer; it is not an invented vehicle speed proxy.
At getter-supplied limiter RPM, the ratio simplifies mathematically, but the
Rust port retains the original arithmetic and f32 span store.

Optional engine array+2c's first sample caps speed after multiplication by
.4470300078392029. Race BMW's logical count iszero. Fallback6269b0 is the
constant pointer-return `MOV EAX,0x9205e0;RET`, not an allocator; the later
runtime capture observes its firstfour words zero. `engine_tire_mix_divisor`
requires that fallbackfloat explicitly. BMW radius.3433, final gear.83,
final drive3.4 and limiter8500 produce divisor108.28402m/s. The ordinary tire
mix at20m/s therefore interpolates the original .3/.65/1/1.2 samples using that
divisor. `tire_mix_samples` reads checked logicalcount(headerhigh16bits),
stride4 and sampleoffset8, instead of duplicating samples in active gameplay.

## External restoration impulse correction

Further assembly analysis of46f7c0 by the launch/force investigation establishes
that938210 is a **scalar** curve, not a pair-output curve. The two factors at
6a9a49/50 are scalar curveoutput and angularcontext94 after stack-pointer shifts.
Actual scalar is `contexta4*assist_amount*curve(abs(slip_radians))*angularcontext94*(-4)`;
its vector is worldaxiscontext+10 times that scalar, passed to rigidbodyvirtual94.
The captured initialized curve in`runtime-force-curve.json` has seven points.
This supersedes any earlier pair-output inference. `RearAssistResult` reports
the branch/argument; caller still owns native curve evaluation and vector application.


## Derived control flags and owner effect

Derived IVehicle table8aa828 slot20 is688110, reading byte at interface+b1
(owner+15d). Constructor689230 clears that byte, so contextc4 bit0 is initially
false. Slot7c is688170: it checks pointer at interface+4c (owner+f8), returning
false when absent, otherwise invoking its virtual18. Refresh67eed0 binds that
pointer only for componentkey92c618 via40e1e0/query405000. Initializer887a90 hashes
literal8aab44 `BEHAVIOR_MECHANIC_DAMAGE` into92c618, proving this is the mechanic
damage dependency. An adapter without that gameplay component suppliesfalse;
this does not establish the flag after actual damage events in the original.

Slot28 is669020. Unless virtual20 istrue, it tests floatinterface+b4 (owner160)
>0 and returns floatinterface+b8 (owner164); other branches returnzero. Constructor
689246/4c clears both fields, establishing initial owner effectzero. Its broader
purpose is not inferred as NOS or another gameplay system. Sources are retained
in`derived-control-flags-objdump.txt`,`derived-owner-effect-objdump.txt` and
`mechanic-damage-registration-objdump.txt`, plus the existing689020/67eed0 exports.
