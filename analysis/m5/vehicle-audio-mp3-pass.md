# M5 — reference MP3 diagnosis and audio corrections

Date: 2026-10-18. This is a continuation of M5. Original install and supplied MP3
remain read-only; the MP3 is a diagnostic reference, never a runtime sound asset.

## Diagnosis recorded before implementation changes

The full supplied MP3 is decoded and measured at its native44100Hz/stereo rate:
39.7463946seconds, SHA256
`7278afe8044c7441cdcc0cef4ea37340702826d9a5f17d5b903692233042a991`.
This session cannot receive audio input. An attempted five-second audio preview
returned `audio content omitted because you do not support audio input`.
No subjective full listening pass is claimed; full-file analysis and eight
listening clips are supplied instead. See [reference diagnostics](vehicle-audio-mp3-reference/).

This diagnosis precedes modifications made for this MP3 request:

| Candidate cause | Evidence and conclusion |
|---|---|
| Asset selection | Installed BMW references still select TVR acceleration/deceleration GINs and CAR66. The new MP3 has no original configuration/telemetry provenance and cannot disprove this mapping. No replacement selected by listening or filename. |
| Decoding/playback | A concrete discrepancy is recovered: native codec10 uses a floating-point EA-XA decoder; Rust's engine bank used truncated/clamped integer predictor history. Original tables and both native kernels are identified. Selected-bank offline comparison proves altered PCM, including significant clipped-history divergence in sample7. This warrants an audio-only correction; its perceptual contribution remains to be measured. Ginsu's independently recovered decoder is separate. |
| RPM/pitch conversion | The verified player cubic and three-counted-zero throttle initialization remain intact. No constant pitch scalar is identifiable from an unmatched complete mix. MP3 local peaks are not labelled RPM or fundamental. |
| Engine/exhaust blending | Native acceleration/deceleration/CAR66 packet and graph remain active. No independently selected BMW exhaust node is recovered. Existing per-layer gain conversions match recovered primitives; no guessed balance correction is justified. |
| Filtering/mixing | Rust has measured clipping and higher whole-output RMS than this MP3, but settings/load/capture gain are unmatched. Broad relative1–4kHz/4–10kHz energy is already close for loaded fixtures. This does not prove narrow-band/filter/mixer parity. Original output filtering/master/spatial dependencies require independent recovery, not fitted EQ/attenuation. |
| Gear-change/limiter states | Verified omissions remain: native Shifting state supplies RPM, throttle-history resets and engine gain during shifts; limiter modulation depends on that audio state. The physical clutch is not an interchangeable input. Resolve native state/profile/timing dependencies before integration. |
| Recording/conditions | Lossy MPEG1 LayerIII input, unknown gain/edits/settings/vehicle variant/pedals, no HUD or original RPM/gear telemetry. Loudness/waveform or spectral-shape similarity alone cannot certify original fidelity. |

The MP3's full-mix RMS is−18.414dBFS, peak.82568, with zero full-scale decoded
samples. Current manual fixture RMS is−8.663dBFS, but the9.75dB difference is not
an original engine-gain measurement. Relative MP3 band power1–4kHz/4–10kHz is
13.36%/2.05%; Rust manual is13.24%/2.10%. These full-mix descriptors provide no
basis for a blanket high-frequency boost or pitch change.

## Native decoder evidence and intended first correction

Original `speed.exe` SHA256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.

- `822c41` maps codec10 to family2, chooses kind0/1/2, indexes constructor
  table9c2328 by `3*family+kind`.
- Initializer `825a40` populates family2 entries9c2340/44/48 with
  constructors `827122`/`82701d`/`826e00`; they use decoder init `828ed3`.
- `828ed3` selects `828ce9` SSE or `828dde` x87 through CPU flag9c2540&2.
  Both use floating histories and output float PCM. `828c6b` handles0xee PCM
  escape frames and big-endian histories/samples.
- Coefficients90cdb8/90cdc8 are `[0,.9375,1.796875,1.53125]` and
  `[0,0,-.8125,-.859375]`; residual90cdd8 is a256-float table. High-shift rows
 13–15 are zero. SSE MULSS/ADDSS stores preserve fractional predictor history;
  there is no integer truncation or16-bit saturation in this decoder loop.
- [Offline probe](vehicle-audio-mp3-decoder-probe.json) compares all eight
  configured bank samples. Most RMS differences are27–32 raw PCM units; sample7
  is306.23, max difference12487.998 and native raw peak36210.414. These values
  diagnose a decoder mismatch, not the whole MP3 timbre discrepancy.

The first intended change is to decode the **engine bank only** using the
recovered SSE scalar sequence, including original residual rows and unclipped
float histories. Preserve existing SKID decoding/audio during this scope;
shared decoding cleanup is not a reason to alter tire feedback. Sample data,
rates, loop points, Ginsu, RPM curve, layer graph, gains and vehicle physics
remain unchanged. The native x87 alternative is recorded separately; exact
original runtime CPU-path/bit parity is unobserved.

The compatible format grammar is also corroborated by the
[vgmstream EA-XA decoder](https://raw.githubusercontent.com/vgmstream/vgmstream/master/src/coding/ea_xa_decoder.c).
That reference does not substitute for Most Wanted's recovered float decoder
or establish its runtime output mixing.

## Second diagnosis, before startup-gain correction

The engine-bank gain path has an additional verified approximation:
`81a330 → 81a259` initializes a new player with `clamp(Q15,0,32767)>>8`;
`823804` converts that packed startup byte using original1/127. The controller
then caches parameter targets. `81a451 → 81a02f` updates gain using Q15/32767
only when the raw gain target changes. Current Rust recomputes full-Q15 gain
unconditionally, losing startup quantization and cache behavior. The recovered
range0..255 starts silent, whereas the previous host produces a positive gain.

The intended second correction is engine-bank-only startup quantization and
changed-target behavior. It must preserve graph samples, pitch, loops, native
parameters, Ginsu, SKID and physical state, and receive its own paired captures.
This is a small verified command-to-device correction, not a fitted global
attenuation or an explanation for the unmatched9.75dB whole-output difference.

## Third diagnosis, before ordinary shift-state integration

The native audio-shift chain is now recovered far enough to port the ordinary
local BMW path. `4c5510` detects original logical gear edges and dispatches
`4bbc10` / `4bbf10`; full `4c4db0` owns the seven active up/down states.
It produces audio RPM trajectories, throttle/load envelopes, gain envelopes,
post-shift oscillators and rate-history reset/bypass rules. Current playable
audio still omits these and only follows the physical filtered RPM.

The selected profile is class `db01b754`, node `4013b45d`, referenced by the
BMW **pvehicle** sparse `8ae8bee0` array, not the physical transmission class.
Its sole entry and aligned curve arrays are resolved from original attributes.
The first upcurve is sampled at seven original positions (helper `4b3860 →
5ce2b0 → 653790`), with original500RPM/220ms pair; the final pair is200/600.
These are audio timing/curve parameters, not replacement physical shift delays.
Generic envelope mode5 uses recovered `4e42a0` case3 and the exact513-word
table8f1550. Native `45db30` supplies oscillator math, with original signed
phase/gain constants. No guessed sine, easing curve or shift duration is needed.

Original Engine consumers are distinct: `4bc870` chooses audio RPM and adds
native RPM oscillation; `4b4080` fills its three-sample throttle history from
the shift load while active; `4b4030` applies the signed gain envelope;
`4b4ca0` selects raw/engine/absolute differences and history fills;
`4bd650` bypasses gain slews in the recovered transition state. A global
normalized-RPM override or physical clutch multiplier would lose this behavior.

Shifting's component-level input is explicit. EAXCar ctor `4eb610` stores+C0=0
at `4eb709`; the bounded ordinary player constructor/init/update routes preserve
that value. This supports its constructor default for this untuned local host;
it does not prove absence of all external/runtime mutations in other game modes.

The intended third correction wires the recovered ordinary audio-only state
machine using actual selected-gear edges, profile data, shaped control RPM and
the previous **audio** Engine state. Physical engine, clutch, transmission,
torque, suspension and HUD values are never written back. The host60Hz control
clock remains the previously declared adapter. Scripted/NIS/rev-controller and
limiter-specific states remain isolated rather than fabricated from the clutch.
Scheduled side-event triggers are traced but do not invent extra sound playback.
Each integration receives new same-input captures and physics/SKID invariance
checks. The MP3 cannot itself certify its gear states or transition timing.

## Active signal path and evidence

All three corrections above are now active in the playable executable. The
selected original assets are unchanged: `engineaudio799fb9ea/tvr_cerb`,
`GIN_TVR_Cerbera.gin`, `GIN_TVR_Cerbera_DCL.gin`, and the eight samples of
`CAR_66_ENG_MB_EE.abk`. No independently verified separate BMW exhaust sample
or forward whine was substituted. Original `CAR_WHINE` is reverse-gated; the
MP3's narrow spectral peaks do not establish a continuous forward whine layer.

The runtime path is:

1. Read native filtered physical RPM and selected gear through the existing
   read-only audio bridge; normalize using original idle/limiter attributes.
2. Apply `4c8740 → 73dab0` player cubic, then the original1000–10000 audio
   control domain. Preserve the original three-zero throttle initialization.
3. `4c5510 → 4bbc10/4bbf10 → 4c4db0` advances the ordinary audio shift
   controller using original selected attributes, previous audio Engine state,
   original envelopes, sampled curves, LUT and oscillators. Native logical
   reverse/neutral/first0/1/2 are bridged from physical−1/0/1.
4. `4bc870`, `4b4080`, `4b4030`, `4b4ca0` and `4bd650` choose audio RPM,
   throttle history, gain, RPM-difference policy and three-layer balance. The
   audio RPM oscillator is added twice as in the original consumer. Physical
   crank RPM, HUD RPM, clutch and shift timers are never overwritten.
5. `4c5900` maps to the selected1500–7784 sample RPM domain; native dual-Ginsu
   and the original eight-player AEMS graph control sample seeks, grains, pitch
   and layers. New bank voices use original startup byte gain and changed-target
   Q15 gain. Engine-bank samples use the recovered float decoder.
6. Existing host output transport mixes these layers and unchanged SKID voices.
   Native20ms AEMS graph timing is distinct from the declared host60Hz owner
   control clock. Device resampling, parameter transport, centered listener and
   pause/reset fades remain explicit host adapters.

The decoder route is traced from actual bank playback, not codec-name matching:
`81a52c → 81a330 → 81f337 → 823e2d` resolves the `BNKl` entry;
`823c3e → 823e83` parses its `PT` header (codec10); `823804` stores voice codec;
`8262da → 81f026` places it in the playback descriptor; `823691` passes it into
`822c41`. That dispatch selects the float decoder described above.

Detailed source-bound ledgers and exports:

- [Shift/Engine state machine, original fields and call order](vehicle-audio-mp3-native.md).
- [Codec routing, gain lifecycle, selected shift attributes and filter](vehicle-audio-mp3-mix-evidence.md).
- [Independent all-eight-sample decoder probe](vehicle-audio-mp3-decoder-probe.json).
- [Shared export index](vehicle-audio-evidence-index.json):335 retained address
  exports,329 accepted source-bound entries. Rejected operand/middle-of-function
  seeds remain marked; this count does not prove full routine coverage or runtime
  execution. The native ledger distinguishes complete jump-table recovery from
  older incomplete pseudocode.

REA's compact status is retained. Bounded standalone Ghidra explicit-seed
exports, assembly, typed helpers and original tables supplied this pass's new
evidence. No original process was launched, no repeated whole-program analysis
was required, and all analysis jobs have finished.

## Incremental validation and preserved recordings

Each stage was built and captured before activating the next correction. All
capture sets contain the same11 scenarios,53.5seconds,2,568,000 stereo frames
at48kHz and6,420 physical-step rows. They are direct simulation plus runtime DSP
captures at original source amplitudes, without normalization, EQ or time warp.

| Capture | Active correction | Pre-saturation clipped channel samples | Maximum raw peak |
|---|---|---:|---:|
| [Preserved baseline](vehicle-audio-transformation-corrected/) | Prior cubic/throttle-history build | 9,080 | 1.357258 |
| [Stage1](vehicle-audio-mp3-stage1-decoder/) | Native engine-bank floating decoder | 9,116 | 1.356678 |
| [Stage2](vehicle-audio-mp3-stage2-startup/) | Original bank startup gain/cache | 9,114 | 1.356678 |
| [Stage3, playable final](vehicle-audio-mp3-stage3-shifts/) | Ordinary original audio shift state machine | 6,650 | 1.456302 |

Denominator is5,136,000 channel samples per complete set. Fewer clipped samples
in stage3 do not prove correct original mixing: its maximum raw peak increases,
and host saturation remains audible-risk evidence. No fitted gain reduction was
introduced to conceal this limitation.

Stage1's decoder-only comparison proves **all230 shared control fields exactly
unchanged**, excluding only PCM peak/clipping counters. Across the mixed outputs,
median absolute decoder difference is11 PCM16 units; brief differences reach
6,930 units. Most of the recording changes little, but the original fractional
history and unclipped decoder corrections are not equivalent to a gain change.
See [decoder before/after plots and metrics](vehicle-audio-mp3-stage1-comparison/).

Stage2 proves every shared field except effective engine-bank voice gain and
PCM peak/clipping counters unchanged. Stage3 versus stage2, and baseline versus
final, preserve **all151 required invariant fields** across all11 cases:
75 physical fields, filtered physical RPM and all shared SKID inputs, packet
words and player state. The largest paired mapped-audio-RPM difference is
1856.1995 control units; this is neither physical RPM nor an acoustic fundamental.
The final249-column trace keeps the intermediate audio states separate.

- [Startup-only assertions and final shift-control timeline](vehicle-audio-mp3-stage2-comparison/).
- [Shift-only comparison](vehicle-audio-mp3-stage3-comparison/).
- [Complete before/after spectral comparison](vehicle-audio-mp3-final-comparison/).
- [Final versus complete MP3 diagnostics](vehicle-audio-mp3-final-reference/).

The complete supplied MP3 and each meaningful integration were remeasured
without changing reference PCM or amplitude. Final spectral figures and the
shift-control timeline were opened and visually checked. Original MP4 manual
upshifts are only visually bounded to(32.3,32.4] and(33.9,34.0]; Rust's own
gear-edge timestamps are exact within its simulation clock. Roads, pedal timing,
load and capture gain are different, so no alignment or native shift timing
measurement is invented from these two sequences.

Final manual fixture: first/second upshift edges2.075/3.391667s and downshift
6.508333s. Its shift-selected audio RPM peaks at10245.0566 from native
oscillation; mapped playback control still clamps through the recovered profile.
This does not raise physical engine RPM. Final whole-mix RMS is−8.69145dBFS
versus baseline−8.66147dBFS; the correction is not a fitted loudness change.

| Relative power | Supplied MP3, complete | Final Rust manual8s |
|---|---:|---:|
| 20–250Hz | 66.91% | 64.95% |
| 250Hz–1kHz | 17.64% | 19.93% |
| 1–4kHz | 13.36% | 12.91% |
| 4–10kHz | 2.054% | 2.127% |
| 10–20kHz | 0.0369% | 0.0787% |

These are unmatched mixed-output descriptors, not calibrated layer weights or
a fidelity score. Their similar broad balance does not resolve narrow-band
texture, grain timing, filtering, limiter effects or the remaining9.72dB RMS
capture difference. Final high-frequency power alone still does not justify
invented EQ or pitch tuning.

The eight installed engine samples match the independently computed native SSE
operation-order PCM fingerprints. This establishes the implemented scalar
operation model; no original-process decoded-buffer oracle was captured, and
original SSE versus x87 runtime selection is unobserved.

Useful unchanged-input listening files:

- [Before, manual shifts8s](vehicle-audio-transformation-corrected/manual_79_128_kmh_shifts.wav).
- [Final, manual shifts8s](vehicle-audio-mp3-stage3-shifts/manual_79_128_kmh_shifts.wav).
- [Final, automatic acceleration/coast/brake10s](vehicle-audio-mp3-stage3-shifts/automatic_accel_coast_brake.wav).
- [Final idle3s](vehicle-audio-mp3-stage3-shifts/idle.wav).
- [Final first-gear high RPM6s](vehicle-audio-mp3-stage3-shifts/first_gear_high_rpm.wav).
- [Complete supplied reference PCM39.746s](vehicle-audio-mp3-reference/reference-full.wav).

These WAVs require human listening. The interface cannot receive audio input;
no subjective judgment that the corrected sound matches the reference is claimed.
The manual scenario's name describes its initial comparison region, not a claim
that all its later speeds/inputs match the original recording.

## Regression and live playback results

- Build, formatting and strict workspace/all-target Clippy pass.
- **259 tests pass:**219 ordinary workspace,39 installed workspace, plus the
  new installed full audio-shift progression/reset regression. This last test
  promotes the independently exercised up/down transition cases into Cargo:
  up1/2/0, down4/5/6/7/0, original220ms precurve boundary, pending-event and
  oscillator clearing during reset, and a fresh shift after reset.
- Twelve low/medium/high left/right/coast/powered body-roll CSVs are byte-for-byte
  identical to the prior suspension baseline.
- All11 final scenarios have zero invalid commands, rejected grains, collision
  guard interventions or boundary interventions. The stop/pause/reset/resume
  scenario completes; audio time freezes during pause and reset discards old
  shift, grain, graph and controller history after the existing fade.
- The12-second real-device diagnostic passes: zero audio errors/deadline overruns,
  invalid commands or rejected grains; maximum callback **0.4725ms**. Its raw
  clipping count2620 remains reported.
- A360-frame scripted, automatic, audio-enabled Rosewood run passes with zero
  corresponding failures; maximum callback **0.6647ms**. It exercises rendering,
  native vehicle dynamics and bounded streaming together. Its7784 clipped
  channel samples remain reported. Thread samples retain raw observed priorities;
  this is a machine-specific bounded test, not original timing proof.
- An additional360-frame interactive idle smoke run passes. Its input selector
  was an unrecognized `launch` value and therefore used held input; it is
  explicitly not acceleration validation. The separate scripted run above
  supplies the driving integration check.
- All18 inventoried installed audio/attribute/executable files match prior
  SHA256 hashes; the supplied MP3 also retains its original hash.

See [machine-readable regression summary](vehicle-audio-mp3-regression.json),
[device report](vehicle-audio-mp3-device/device-report.txt),
[scripted runtime](vehicle-audio-mp3-scripted-runtime/stdout.txt), and
the `vehicle-audio-mp3-*tests.log`, `final-clippy.log` and `final-fmt.log` files.
The two new production modules and existing audio modules are the only runtime
scope: no physics, torque, ratios, transmission, suspension, steering, camera,
HUD, collision or streaming behavior was changed.

## Remaining fidelity limits and manual comparison

The verified decoder, command gain lifecycle and omitted ordinary audio shift
state machine were real implementation discrepancies. They are not a measured
decomposition of every perceived MP3 difference. The reference's RPM, pedal,
gear, vehicle tune, camera/listener mode, original sound settings, editing and
capture gain remain unknown; MP3 coding also affects its upper spectrum. Do
not infer exact RPM or shift labels from harmonic peaks or waveform notches.

Original filter routing is recovered through `81a166 → 81f2f1 → 823606 →
82615f → 824f3a/824f14 → 824ed1 → 826710`: unsigned cutoffHz is normalized
against half the device rate; the final kernel is the native stateful one-pole
operation, with original fixed-point setup and x87 block precision. Its actual
ordinary runtime activation and context remain unresolved. It is documented
and isolated, not approximated by an arbitrary EQ or RC filter.

Original limiter modulation `4bc6a0` is recovered but not activated: it depends
on audio-shift state, original audio RPM>9800, owner type/gear and a separate
sweetener path. Scripted/NIS/rev-controller overrides, scheduled side-event
playback, output channel matrix/master/options gain, spatial/tunnel effects,
and exact native owner update cadence remain incomplete. Experimental fitted
parameters were not introduced in this pass.

Use `Run Rosewood Free Roam.cmd` for the rebuilt manual Q/E build; use
`--transmission automatic` for automatic listening. Compare idle, a gentle W
input, full W launch, E/Q changes, throttle release, high RPM, full brake, pause
and R reset. Keep original game volume and playback/capture gain fixed. The
supplied MP4 gives bounded manual shift observations; it does not make this MP3
a synchronized or RPM-calibrated run. No complete M5 or audio parity is claimed.

Reproduction from the repository root:

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo build -p nfsmw-drive
cargo test --workspace
cargo test --workspace -- --ignored
cargo clippy --workspace --all-targets -- -D warnings
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --audio-scenarios analysis/m5/vehicle-audio-mp3-recapture
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --audio-device-check analysis/m5/vehicle-audio-mp3-device-recapture
python tools/validate_m5_mp3_audio.py
python tools/index_m5_audio_evidence.py
```

Reference decoding/analysis and per-stage comparison commands are retained in
their component READMEs. Reproduction needs the existing scientific Python
environment for plots, and the original installed files for audio loading.
