# Original audio shift and limiter diagnosis

Source `speed.exe` SHA256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
The installation was read-only. REA reported no open target; retained exports
and bounded standalone Ghidra explicit seeds were used. No original runtime
was launched or instrumented. Source pseudocode is accompanied by assembly;
`M5AudioShift.java` explicitly recovers all seven original jump-table targets,
and `M5AudioShiftTyped.java` refines helper ECX/RET/x87 signatures. The full
owner function is4c4db0..4c54e7 rather than only its pre-switch block.

## Diagnosis before integration

The existing ordinary engine path had correct player RPM Bezier shaping,
three-zero throttle FIFO initialization, asset selection and ordinary hybrid
gain curves, but it did not execute the original SFXCTL_Shifting state machine.
Following physical RPM alone therefore omitted verified original RPM curves,
load transitions, gain changes and post-shift oscillators. This is a concrete
algorithm omission. It does not establish that every timbre difference heard
in the newly supplied MP3 comes from that omission: recording tuning, inputs,
postprocessing and exact original RPM/load state are unknown.

No arbitrary physical clutch delay, gear-ratio change or global pitch multiplier
is supported by this evidence. Original shifts operate on audio control RPM,
not by changing physical crank RPM. The independent decoder/mixer investigation
is a separate cause of audible differences.

## Call chain and original state domains

`4c8740` stores current logical gear in Physics+8c and its previous value+90,
and player-shaped audio control RPM in Physics+2c and owner+64. `4c5510`
clears per-frame event flags, compares the two gears and calls4bbc10 for an
increase or4bbf10 for a decrease, then advances4c4db0. Native logical gears are
0reverse,1neutral,2first; physical gear enums require the existing adapter.

Shifting+28 is the Engine dependency, whose+30 is Physics. Shifting+34 binds
EAXCar+e4 at4b3790. That attribute reference is selected from pvehicle sparse
8ae8bee0 in4e4fd0; cache+208 is the pvehicle cached layout pointer. It is not
the physical transmission class or engineaudio+30. The latter binds owner+10c
at4e506c and is a different dependency. For the installedBMW the sole selector
row selects classdb01b754/node4013b45d.

Shifting+38 is persistent state; +3c is the transition entered this frame.
The ordinary native state machine is:

|State|Trigger/output|Exit|
|---|---|---|
|0|Ordinary owner RPM and throttle|A gear edge|
|1|Upshift pre-curve; throttle ramps toward0 over100ms|Sampled pre-curve completes|
|2|Final upshift curve relative to live Physics control RPM; throttle recovery and gain/RPM oscillators|Curve completion or native oscillator completion|
|3|Follow live RPM/throttle while post-shift envelopes finish|4bc0c0/4b3900 finish|
|4|Downshift initial RPM dip and50ms throttle ramp toward0|RPM envelope completes|
|5|RPM blip and throttle toward100 when audioRPM>=1500|Blip completes|
|6|RPM settles by sparse3e1a0db6; throttle falls|RPM envelope completes|
|7|Recover to live Physics RPM/throttle|RPM envelope completes|

Upshift entry resets state but starts state1 only for Physics controlRPM>=3000.
Downshift entry ignores a shift into logicalneutral1. Both valid entries capture
Engine+11c and swap Engine+118/+11c before the normal Engine update. The original
Engine+120 smoothing update is retained only as an unresolved output that is
not consumed by the ordinary GIN path; it must not be confused with+118.

## Verified BMW curve and timer dependencies

Asset evidence: `vehicle-audio-mp3-mix-selected-shift.json` and loader
`audio_shift_assets.rs`. The actual0x58-byte fixed layout and sparse fields
are preserved with typed words and inherited lookup provenance.

- f040e6b0 is one64-byte pre-curve; f2d90101 is one signed shortpair[500,220].
- 68da6275 is the final64-byte curve; cb89b8c8 is shortpair[200,600].
- 3e1a0db6 is the downshift dip300RPM.
- `4b3860` samples full XY cubic Bezier through5ce2b0 at t=i/6 for i0..6.
  X is scaled by pair[1] milliseconds; Y by pair[0] audioRPM. `653790` performs
  piecewise interpolation over these seven points. It is not the direct
  Y-only player RPM curve73dab0, and does not invert continuous Bezier X.
- The pre-curve ends at−500RPM after220ms. The final curve is a200RPM excursion
  over600ms around a refreshed integer live controlRPM origin. These durations
  are original assets, not host shift delays.
- `4b02b0` takes integer milliseconds, multiplies by executable.001, and uses
  exactly.01seconds when duration<=0. `4b0320` completes only for elapsed>duration;
  at equality it evaluates the endpoint while leaving the done flag false.
- Mode5 easing uses original SDK4e42a0 case3, reverse input32767−x, then case2
  squares case0 output>>15. Case0 uses actual513i32 table8f1550, its exact
  integer interpolation and the original skip-interpolation condition for0.
  The loader checks original table FNV64`bb5a72899f90e20b`.

Shifting+24 copies owner+C0. The original EAXCar constructor4eb610 writesC0=0
at4eb709. The verified local player factory4b9e60 and ordinary init/update and
dispatch functions4e4fd0/4afd00/4e52a0/4afc60/4d5c70 do not change that field.
A bounded direct-write audit of the audio subsystem found the EAXCar constructor
as its ordinary writer; similarly addressed writes belonged to different
component types. Constructor0 is an explicit ordinary local-player boundary,
not a blanket assertion about every tuning/type/external message path.

## Full Engine and Hybrid dependencies

`4bc870` selects Shift+9c as Engine+118 whenever Shift+38!=0. `4b4080`
uses653bb0 to fill all three throttle history entries from Shift+80 while the
shift is active; ordinary updates instead push owner+60 through653b10. The
original cursor is retained when filling. `4b4030` computes Engine+d0 using
Shift+b8. Its constant896c58 is **−32767**, so the positive envelope produces
a gain boost:32767−trunc(b8*−32767), followed by the gain oscillator. Calling
this attenuation would be a sign error.

`4b4110` supplies gain, throttle and RPM oscillators. The ordinary shift entry
clears+40..54;4bc0c0 subsequently writes only gain+40/+44 and RPM+50/+54,
so ordinary throttle oscillator amplitude remains0. Periods clamp1..10000ms;
phase uses original−65535 factor, wrapping16-bit subtraction and modulo65535,
with source-backed45db30 polynomial. A zero amplitude skips its Engine output
write while active; state0 clears the outputs. The port preserves that detail.
`4bc870` adds Engine+140 RPM oscillator twice; neither occurrence is silently
removed as a presumed error. Scripted Engine+1c4 remains outside this ordinary
entry point.

Hybrid4b4ca0 maintains separate owner+64 difference and Engine+118−+11c
difference. State0 pushes raw owner difference; state5 fills all four entries
with Engine difference; transition3c==2 fills all four with abs(raw difference);
states2/3 otherwise push abs(Engine difference); other active states push signed
Engine difference. `4bd650` bypasses gain slews in state2. A port that merely
replaces normalized RPM globally would therefore be incorrect.

## Implementation status and validation

`audio_shift.rs` was initially added INACTIVE, with a strict one-precurve BMW
profile boundary. It ports all ordinary0..7states, timer helpers, sampled
curves, mode5 LUT, oscillators, state-dependent delta policy and gain sign.
`audio_shift_assets.rs` independently reads the original selected attributes
and executable LUT. No physical drivetrain code is changed.

The shift-aware EngineController integration was prepared separately in
`vehicle-audio-mp3-native-prepared.rs` while the parent completed its earlier
audio capture stage. The prepared API preserves ordinary `step`, adds
`audio_rpm_state` and `step_with_shift`, and exposes separate raw/shaped/control
and selected audioRPM traces, history reset flags, native gain and smoothing.
After the stage2 captures completed, that prepared source was applied to
`crates/nfsmw-drive/src/audio_native.rs` for stage3 integration. Its applied
SHA256 is `fff89e29e56d694bbfd49319c4eb82298d4721d74185842e1d30095f0f82ce09`;
the frozen `audio_shift.rs` SHA256 is
`164faeb4e3273f55d80bbb2da7750b536c71f6136590fdb6122e70e6d98de677`.
The parent has now wired the playable `audio.rs` control update to this entry
point. It supplies the current and previous original-domain logical gear,
raw player-shaped control RPM, preceding Engine audio RPM/history and actual
throttle. Engine/Shift histories and gear state reset together. This stage's
runtime captures and complete project checks are recorded by the parent;
native source activation alone does not establish a capture pass.

Standalone installed shift harness:9passed,1ignored. It checks original LUT
identity, all downshift states4/5/6/7, upshift1/2/0, original duration/completion
and sampled curve amplitude, plus malformed assets and integer easing. Prepared
combined Engine integration harness:17passed,1ignored. It checks distinct raw
versus audioRPM delta paths, capture swap, throttle reset, native gain and state2
slew bypass. These are static port/regression checks, not matched original
process measurements or MP3 audio-parity claims.

## Limiter: source recovered, not activated in this stage

`4bc6a0` skips type3AI, and enters only while Shift+38==0, selectedgear differs
from cache+1fc(maxlogicalgear), and new Engine.v44 controlRPM>9800. It evaluates
gear through8eeb24, an identity clamp1..5. Engine+108 ramps toward f32bits3e199998
(approximately.15) over trunc(gear*current108*450)ms. Engine+ec ramps toward.85
over trunc(gear*(1−ec)*120)ms. It exits when RPM<9800 or an audio shift starts;
recovery durations use trunc((1−108)*50) and trunc(ec*50)ms. These are AUDIO RPM
conditions, not physical limiter RPM or physical clutch state.

Hybrid4b4dd0 multiplies ordinary layers by+108; a separate sweetener uses+ec.
Full sweetener producer/callback behavior, scripted/NIS/rev-controller sources,
the unrelated+32 event gate and exact original owner update cadence remain
explicit unresolved dependencies. This shift stage does not guess them or
claim full original limiter/audio fidelity.
