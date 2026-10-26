# M5 — BMW engine sound transformation

Historical baseline for the later [MP3 comparison and audio corrections](vehicle-audio-mp3-pass.md).
The player cubic and throttle-history correction below remain active. The later
pass adds the native floating engine-bank decoder, startup gain and ordinary
audio-shift state machine; its captures supersede this pass for current playback.

Investigation date: 2026-10-18. Source request: attached `Texto pegado.txt`;
scope is original audio transformation, not physical drivetrain tuning.
Original installation remains read-only. M5 remains in progress.

## Findings and hypothesis status

The installed BMW selects engineaudio `799fb9ea` (`tvr_cerb`), as verified in
the preceding [mapping pass](vehicle-audio-bmw-mapping-pass.md). The newly
recovered omission is its **player-specific audio RPM curve**. The previous
host used a linear normalized-RPM input on a path where the original
`EAXTunerCar` evaluates sparse field `07e3c833` as a cubic Bezier first.
The correction changes both audio RPM and RPM-rate-dependent blending.
It does not change the physical RPM, ratios, torque, transmission or speed.
This is a selected-profile/player-owner transformation, not evidence of a
separate BMW-only multiplier applied to an otherwise playable retail TVR.

The quoted explanation about TVR's shorter ratios is **unsupported as a
historical claim by this retail evidence**. No TVR/Cerbera vehicle configuration
exists among the 113 installed pvehicle records. The profile name is an audio
identity, not proof of an installed TVR vehicle or its physical gearbox.
No development/beta revision history was supplied. The recording contains no
matched TVR run. Different physical ratios can change the native RPM history
feeding audio; that observation does not establish the proposed original edit.

All three original BMW collections sharing this sound node use engine idle800,
limiter8500, torque-domain upper9500. Their original transmissions differ:

| Collection | Forward ratios 1–6 | Final drive |
|---|---|---|
| `4e085fb3`, current BMWM3GTRE46 | 4.1, 2.53, 1.67, 1.23, 1, .83 | 3.4 |
| `39dae0f8`, career-start | 4.23, 2.53, 1.67, 1.23, 1, .83 | 3.62 |
| `cd88083f`, BMWM3GTR model | 3.4, 2.085, 1.5, 1.25, 1.09, .91 | 3.85 |

These are abbreviated displays of original f32 words. The current playable
values are preserved. Recording-time collection identity is unobserved, so
road-speed matching cannot establish an audio scale difference.

The selected files are unchanged: `GIN_TVR_Cerbera.gin`,
`GIN_TVR_Cerbera_DCL.gin`, and `CAR_66_ENG_MB_EE.abk`. The two GIN slots are
acceleration/deceleration, not independently recovered engine/exhaust nodes.
Recorded sweep ranges are1239.5–7784.1001 and2019–7532.8999RPM, respectively;
both mono24kHz. Their asset sweep endpoints differ from the selected audio
mapping1500–7784. The eight-player CAR66 graph remains active.
Other named BMW audio profiles have different files/curves, but AudiTT and
Clio configuration arrays reference them; the BMW arrays do not select them.
See the [complete asset comparison](vehicle-audio-transformation-assets.md)
for typed field hashes, inheritance, array indices, exact words and digests.

## Recovered transformation and data flow

Target `speed.exe` SHA256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`;
attributes SHA256
`3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`.
All function addresses refer to that image at its preferred base.

1. Original physical engine/transmission produce RPM through the existing native
   simulation. SoundRacer `694160` reads Engine.v4=`6a03a0` filtered display
   RPM and normalizes `(RPM-idle)/(limiter-idle)` into0..1. It does not estimate
   engine pitch from road speed alone.
2. `4c8740` checks owner+14==2. For that owner it queries the selected
   engineaudio sparse field `07e3c833`, then calls `73dab0`. Descriptor8ee638
   identifies type2 as `EAXTunerCar`, factory `4b9e60`; type3 is separately
   named `EAXAITunerCar`, factory `4c3830`. Detailed owner creation/routing and
   its static/runtime boundary are retained in the native report.

   The [native ledger](vehicle-audio-transformation-native.md) closes a concrete
   original local-participant creation route: `6f2850 → 689820 → 689020 →
   6880b0 → 6b4c20/6b45c0 → 4caef0/4c9cb0 → 4af110 → 4e5970`.
   Local participant enum0 routes through manager911f68 to owner type2.
   The exact single-player spawn entry and recording-time runtime identity
   were not observed; this boundary is preserved rather than claiming a live
   process trace. Rust's single local playable car selects type2 semantics.
3. `73dab0` evaluates the four Vec4 **Y** components. X components are not used
   or inverted as a timing curve. With normalized physical input `t`, `u=1-t`:

   ```text
   y = t³*y3 + u³*y0 + 3*(t*y2 + u*y1)*u*t
   controlRPM = 9000*y + 1000
   ```

   Selected exact Y words: `[00000000,3ed3dcb0,3f308d3e,3f800000]`, approximately
   `[0,.413793087,.689655185,1]`. Original native evaluator has no extra clamp;
   its ordinary upstream input is already normalized. This is not a guessed
   pitch multiplier or piecewise interpolation of the stored XY pairs.
4. `4c8740` writes shaped control RPM to owner+64. Hybrid `4b4ca0` consumes its
   difference through the original four-entry history. Engine `4bc870` supplies
   control RPM through v44=`4b3b90`; Hybrid `4c5900` clamps1000..10000 and maps
   it into selected engineaudio+98/+9c (1500..7784). Its two-sample feedback
   history is a different path, not a reason to filter GIN RPM a second time.
5. `4bd650` calculates original acceleration/deceleration/CAR66 gains and
   envelopes from this RPM/rate, throttle and selected profile. Engine init
   `4b3cf0` calls `653bb0(0)` on its three-entry throttle history, filling all
   zero entries. The previous Rust count0 skipped those startup entries;
   count3 now preserves the original startup/reset transient.
6. `4eea00` drives native Ginsu sample seeks/grain splices and Q12 device pitch;
   `4ee3e0` supplies the CAR66 packet to the existing recovered eight-player
   graph. Original bank curves choose sample/gain/pitch/play states. The
   centered-listener, resampler, device mixing and control-clock adapters
   retain the limitations documented in the mapping pass.

For input `t=.5`, the selected curve produces about`.5387931`, controlRPM
`5849.138` and mappedRPM`4885.776`, versus prior linear mappedRPM`4642`.
At0 and1, endpoints remain1500 and7784. The same simulated gear/RPM state can
therefore produce different audio control RPM without changing the vehicle.
These are algorithmic test values, not measured original-game PCM pitch.
Rust f32 arithmetic does not certify original x87 bit parity.

## Active Rust changes

- `audio_assets.rs`: resolves the inherited64-byte curve through checked original
  VLT relocations and reads its four Y values. Missing/cyclic/truncated/nonfinite
  data fails explicitly. The installed-asset regression checks exact words.
- `audio_native.rs`: explicit player curve in EngineProfile, cubic evaluator,
  shaped control RPM before both original consumers, and filled throttle history.
  Raw/AI controller studies can retain the linear path explicitly.
- `audio.rs`: playable player profile enables the original curve. Reset initializes
  Ginsu consistently from the same mapping; existing fades and bank resets remain.
- `audio_scenarios.rs`: appends input normalized RPM, shaped normalized RPM,
  control RPM and filtered throttle to the existing physics/audio telemetry.

Expected change: intermediate engine pitch and RPM-rate-dependent layer response,
plus startup/reset throttle transients. No artificial shift sound, invented
clutch envelope, added forward whine, sample substitution or physical tuning.
Existing CAR66, tire/skid graph, pause/reset transport and original samples stay
in use. New captures preserve `vehicle-audio-bmw-corrected` as the before baseline.

## Recording validation boundary

The [reference report](vehicle-audio-transformation-reference/README.md) covers
all nine requested cases with manually inspected HUD frames and source hashes.
First/second upper-RPM and third-gear acceleration permit broad RPM/gear-band
comparisons. Needle bands have at least±500RPM uncertainty; they are not original
physical or audio-control telemetry. Manual Q/E shifts, keyboard, stock tuning,
km/h and close chase are confirmed by the user.

Settled idle, isolated throttle release and actual limiter-cut state are not
verified by this recording. Its fifth/sixth-gear high-speed section has no
same-gear match in the current short fixtures. Roads, load, original pedal/key
times, capture gain and spatial acoustics are unmatched. Saturation can add
harmonics; whole-output spectral peaks cannot prove a constant RPM multiplier
or identify a missing whine. No original parity score is assigned.

## Remaining original behavior

Dynamic Engine+108 limiter/sputter oscillators, special shift-state slew bypass,
AccelTrans/NIS paths, original master/filter/spatial/tunnel mixing, exact owner
control cadence and recording-time resource substitution remain incomplete.
The native Engine two-entry audio feedback is not substituted for its raw v44
RPM path. CAR_WHINE now has a traced zero-gear activation gate through Shifting;
it is not enabled as a continuous forward layer. See
[whine gate evidence](vehicle-audio-transformation-whine.md).

The recovered player RPM transform is one verified correction. It does not prove
that every iconic audible difference is resolved. Exact sound parity remains
unestablished; physical M5 parity is also not declared.

## Completed validation and listening captures

Debug build, `cargo fmt --all`, strict workspace/all-target Clippy and all tests
passed: **210 regular + 38 installed tests = 248**. Component tests include the
exact asset curve words, native midpoint and first delta-history result,
throttle startup/release sequence, existing Ginsu, CAR66 and SKID regressions.
Logs use the prefix `vehicle-audio-transformation-` with build, clippy,
workspace-tests and installed-tests suffixes.

The [paired comparison](vehicle-audio-transformation-comparison/README.md)
checks all11 deterministic scenarios, 53.5 seconds / 6,420 physics rows:

- All **151 required invariant fields match**, including75 physical fields,
  physical filtered RPM and all SKID packet/input/player fields. Gear selection,
  clutch, torque, speed, wheel state, body dynamics and guard outputs are unchanged.
- Engine mapped RPM, rate history, envelopes and bank commands change as intended.
  Maximum paired mapped-RPM difference is260.3833; endpoints remain1500..7784.
- All **12 suspension/body-roll CSVs are byte-identical** to the established
  baseline. No collision/boundary, invalid-command or rejected-grain failures.
- Manual fixture whole-mix RMS changes−8.175→−8.663dBFS, without normalization.
  Manual clipping decreases2674→2396 channel samples, but all-case clipping
  increases8104→9080 of5,136,000 samples, **0.177%**. Maximum raw peak is1.3573.
  This remains an unresolved mixing/device limitation, not an asset-selection
  test or justification for an arbitrary attenuation factor.

The [post-correction original-reference comparison](vehicle-audio-transformation-reference-after/README.md)
uses the same coarse RPM/gear selection rule and unchanged spectral scale.
Both final plots were opened and checked. Original capture gain, load and
timing remain unmatched; no calibrated pitch or loudness parity is claimed.

Listen to the preserved [before manual clip,8s](vehicle-audio-bmw-corrected/manual_79_128_kmh_shifts.wav),
[after manual clip,8s](vehicle-audio-transformation-corrected/manual_79_128_kmh_shifts.wav),
and [after automatic acceleration/coast/brake,10s](vehicle-audio-transformation-corrected/automatic_accel_coast_brake.wav).
These are direct gameplay-simulation/audio-DSP captures, not normalized or
synthetic listening substitutes. Original manual Q/E reference remains separate.

The12-second real-device check completed with zero audio errors, invalid commands,
rejected grains or callback deadline overruns; max callback0.409ms. A360-frame
audio-enabled Rosewood drive also passed with zero corresponding failures and
max callback0.6179ms. The callback thread's observed base priority remained21;
raw native-priority observations are retained rather than generalized. These
bounded runs do not certify original scheduling or absence of all future stalls.
See `vehicle-audio-transformation-device.log` and
[live run output](vehicle-audio-transformation-runtime/stdout.txt).

[Regression summary](vehicle-audio-transformation-regression.json) retains the
counts, matched roll hashes and control invariants. Eighteen installed source
files match their prior hashes in
[the source recheck](vehicle-audio-transformation-source-recheck.json).
The shared evidence index now holds247 address-named exports,242 accepted
source-bound entries; this count does not promote rejected seeds or incomplete
switch cases into recovered whole routines. Native and whine ledgers retain
per-export coverage and interpretation limits.

Reproduce from the repository root:

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo build -p nfsmw-drive
cargo test --workspace
cargo test --workspace -- --ignored
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --audio-scenarios analysis/m5/vehicle-audio-transformation-corrected
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/compare_m5_engine_bank_captures.py --transformation analysis/m5/vehicle-audio-bmw-corrected analysis/m5/vehicle-audio-transformation-corrected analysis/m5/vehicle-audio-transformation-comparison
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --audio-device-check analysis/m5/vehicle-audio-transformation-device
```

`Run Rosewood Free Roam.cmd` uses the rebuilt debug binary with audio and manual
Q/E by default. `--transmission automatic` remains available for automatic-shift
listening. No physical ratios, RPM limiter, torque, suspension, tires, camera,
HUD, rendering, collision or Rockport boundaries were changed for this audio pass.
