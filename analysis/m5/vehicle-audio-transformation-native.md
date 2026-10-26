# M5 native player audio RPM transformation

Source: installed `speed.exe`, SHA256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
All source access was read-only. REA reported no open target and an available
Ghidra12.1.4 provider; bounded standalone Ghidra explicit seeds supplied the
retained pseudocode and assembly instead of repeating full-program analysis.
No original process measurement was obtained in this pass.

## Recovered correction

The previous ordinary Rust audio controller omitted an original player-only
audio RPM transformation. It is independent of physical engine torque, physical
gear ratios, physical RPM integration, and sample filename. The native chain is:

1. `694160` reads Engine404020.v4 (`6a03a0`, filtered display RPM), normalizes
   using engine idle+5c and limiter+58, and clamps0..1. `4b15e0` stores this in
   source cache+1dc; throttle is cache+1e0 and selected gear cache+1f0.
2. `4c8740` reads cache+1dc. At `4c88e0..4c8937`, when its audio owner+14 is2,
   it retrieves selected engineaudio sparse field07e3c833 and calls `73dab0`.
3. `73dab0` evaluates the Y components of four Vec4 control points as a cubic
   Bezier. It reads only+4,+14,+24,+34. It neither reads X components nor solves
   a Bezier X inverse. It contains no clamp; upstream normalization supplies0..1.
4. `4c8943..4c8958` scales the result by9000 and adds1000. `4c89ce` writes this
   control RPM to the EAXCar+64 field. The curve must therefore precede both
   ordinary consumers, rather than modifying only sample playback pitch.
5. Ordinary `4bc870` copies owner+64 into Engine+118; Engine.v44=`4b3b90`
   returns+118. `4c5900` clamps1000..10000 then linearly maps the selected
   profile's+98..+9c domain, which is1500..7784 for node799fb9ea.
6. `4b4ca0` separately computes owner+64−Hybrid+b4 and updates+b4, then passes
   this difference through the original four-entry history. Its acceleration
   and deceleration level factors must see the shaped control RPM as well.

For normalized input `t`, with `u=1−t`, `73dab0` computes:

```
t*t*t*y3 + u*u*u*y0 + (t*y2 + u*y1)*u*t*3
```

The installed BMW-selected profile has Y words
`00000000,3ed3dcb0,3f308d3e,3f800000`. Asset offsets and hashes are retained in
`vehicle-audio-transformation-assets-curve07e3c833.json`. At t=.5 its output is
approximately.5387931, control RPM5849.138, mapped sample RPM4885.776. The old
linear path produced4642 sample RPM. This is a verified source transformation,
not an arbitrary pitch multiplier or proof of an audible match to the video.

## Owner gate and creation path

The descriptor at8ee638 explicitly contains type00020000, name pointer8966cc
(`EAXTunerCar`), factory4b9e60. Type3 descriptor8ee5f8 explicitly names
`EAXAITunerCar` at896700 and selects4c3830. The names are source bytes, not
analyst guesses about TVR versus BMW identity.

Manager initialization around4cbf79..4cbf91 constructs manager911f68 using
4d9740 and calls its v4=`4d95a0` with2. That setter writes manager+0c.
`4e5970` matches descriptor high16 to manager+0c, calls its factory and stores
the same manager type into new audio owner+14 at4e5a16..4e5a19. Thus2 is the
exact gate used by4c8740; it is not inferred from voice asset names.

SoundRacer creation `6b4c20` reads IVehicle.v58=`6880b0` (IVehicle+94,
vehicle owner+140), turns nonzero into boolean1, and passes it through6b4b10
and6b45c0 to audio creation packet+c. `4caef0` passes that to4c9cb0, which
stores it at source cache+228. `4af110` dispatches cache role0 through manager
911f68; role1 uses911f6c (type3). The jump table is preserved in the role JSON.

Vehicle ctor `689020` stores its first stack argument at owner+140 at6891f8.
Assembly at sole direct caller689bef traces it to vehicle creation packet+10.
It must not be confused with packet+18 or an AI-object pointer. Participant
creation `6f2850` compares the participant to9b0fa4 at6f2a7b, selecting literal
`OnlineLocalPlayer` versus `OnlineRemotePlayer`. That local flag causes
creationpacket+10=0 at6f2c09..6f2c42, whereas the other branch writes6. The same
local flag gates input-slot/controller attachment at6f2cd4..6f2cfc. This closes
a concrete original local-player route to type2. The independent Rust local
player enables this profile curve explicitly. The exact single-player spawn
entry and the runtime identity of the supplied recording were not captured.

## Separate histories and startup correction

Engine ctor `4c5580` constructs a three-entry throttle ring at+50 and a
two-entry RPM ring at+a0. Initialization `4b3cf0` calls `653bb0(0)` on both.
`653bb0` fills every entry, sets count=capacity and sum=capacity*value;
`653b10` then replaces one entry and divides by that count. Therefore a
full-throttle startup produces100/3,200/3,100 percent, not100 immediately.
The Rust throttle ring now starts with three counted zeros.

The two-entry RPM ring in4bc870 is a different output. Engine+118 is written
before that ring is updated. The ring mean at+ac contributes feedback at
owner+74, which is later marshalled to cache+248. The ordinary GIN path reads
Engine.v44/+118, so adding this two-entry average to GIN pitch would be wrong.
Hybrid's raw owner+64 difference and special Engine+118−+11c difference also
remain distinct. The new correction preserves those distinctions.

## Active code and validation

`audio_native.rs` adds an explicit optional profile curve, the original
73dab0 evaluator, and applies it before control RPM and ordinary delta history.
Profiles without this option retain the raw/AI linear control path. It also
corrects throttle history initialization. The parent runtime owns asset loading
and selecting the curve for its local playable BMW. No physics source changed.

Standalone native-kernel regression result:10 passed,0 failed. Added tests use
the installed source words and midpoint Bernstein weights, check both mapped
RPM and first delta history, and check the native throttle pulse/release
sequence. This validates the ported control math, not original audio parity.

## Unresolved special audio states

`4bc6a0` supplies an audio limiter/sputter gain envelope through Engine+108
and+ec. It tests owner type, original audio Shifting+38, selected gear versus
cache+1fc (maximum gear), and Engine.v44>9800; it uses gear curve8eeb24 and
duration450/120 factors. `4bc870` also has Shifting state RPM sources, an
oscillator, and two-entry-feedback handling. These depend on original audio
shift-state machinery, not merely the physical transmission's clutch state.
They are not activated with guessed states in this correction. Ordinary
modulation remains1, and scripted/NIS/shift state transitions remain isolated.
The curve correction alone cannot establish that all of the BMW's characteristic
sound transformation is complete.
