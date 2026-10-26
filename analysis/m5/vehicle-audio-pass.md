# M5 — original vehicle audio reconstruction

**Superseded in part:** [BMW configuration audit and engine-bank integration](vehicle-audio-bmw-mapping-pass.md)
adds the originally omitted CAR66 layer and corrects the resource-array interpretation.
The results below retain the earlier two-Ginsu-plus-skid baseline for comparison.

Interactive driving now plays original BMW-selected engine recordings and skid
samples through recovered controllers. Scope: player engine/drivetrain and wheel
skid audio only. M5 remains in progress; complete audio fidelity is not established.
Original game installation remains read-only. No physics, transmission, camera,
suspension, steering, collision guard or geographic-boundary changes are used
to produce an audio effect.

## Investigation boundary and initial audit

The existing Rust workspace had no audio playback or vehicle-audio controller.
The render `Driver` trait supplied fixed physics updates, presentation updates,
HUD and telemetry, but no audio-device lifecycle. The active force path already
exposes read-only native crank, clutch, gear, wheel/contact and tire diagnostics.
These are the intended audio inputs; HUD rounded speed is not an engine input.

The original recording is the user-confirmed installed game, manual Q/E,
keyboard, stock tuning, close chase, km/h. Its gear changes are **manual**
reference events. Automatic audio validation must use separate declared Rust
scenarios rather than relabeling the recording.

Executable identity: `speed.exe` SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
Static assembly, pseudocode, original asset metadata and decoded reference audio
are distinct evidence types; static recovery does not establish observed runtime
selection, update timing or audible parity.

## Host infrastructure

`audio_output.rs` uses CPAL 0.16.0 as an audio-device adapter, without a game audio
framework. [CPAL's primary documentation](https://docs.rs/cpal/0.16.0/cpal/)
describes the callback/device lifecycle. The adapter does not claim to reproduce
the original EA mixer, voice scheduler or spatialization implementation.

Original asset decoding is performed outside the callback. The output callback
does no file I/O, allocation, logging, blocking synchronization or physics work.
It tracks callback execution maxima, deadline overruns, device errors and clipped
samples. Device-selected sample rate/channel configuration is retained.

`audio_state.rs` publishes the actual simulated crank RPM, prepared throttle,
gear, clutch/shift state and four wheel/contact records. Its atomic versioned
mailbox makes one bounded read attempt; an overlapping update retains the last
complete snapshot instead of waiting. That bridge is a declared host adapter,
not a reconstruction of original thread scheduling.

## Recovered algorithms now active

| Question | Status |
|---|---|
| Ownership | SoundRacer `8889f0 → 6b4c20 → 6b4b10 → 6b45c0`; refresh `4b15e0 → 6e9e40 → 6a4040 → 694700 → 694160`. Rust receives read-only engine/control/transmission/suspension state |
| BMW selection | `4c9cb0 → 4d5a90 → 4d21f0/4d5a10 → 454810 → 4d23f0/452430 → 456050`: one-element BMW array selects engineaudio `799fb9ea`, `tvr_cerb`, regardless of tuning branch |
| Engine input | `6a03a0`, `4c8740`, `4c5900`: actual native filtered RPM, asset idle/limiter normalization and original audio-domain remapping; prepared throttle, not vehicle-speed audio |
| Engine mixing | `4b4b60`, `653790`, `4bd650`: original envelopes, three-sample throttle filter, four-entry RPM-delta average, acceleration/deceleration blend, level/integer gain slew |
| Ginsu synthesis | `4e1070/4e1280/4e1350/4e1410/4e14c0/4e15e0/4e1740/4e17f0/4e1c10/4e1cd0/4e8ca0`: floating-history decoder, original seek tables, cycle-aligned grains/splices, six-block target correction, rounding/saturation and startup buffers |
| Wheel bridge | `6a94f0/6a9510/6a9530/6a94b0/6a9550/6a9650`, `68d340/68d540`, `4ed9b0`: measured slip, threshold, lateral velocity, grip, load and contact feed original scaling/deadzone and 22-word packet |
| Tire controller | ABKC relocation `81ab36`, imports `90bc40`: 527 graph operations, 20 primitives, 32 source curves and seven original player state machines select original samples/gain/pitch |
| Tire cadence | `82049e → 81bb18 → 81f98a`, configuration `81ed47/81e668`: nominal20ms/50Hz graph, first dispatch before initial PCM at time zero |
| Voice parameters | `4ea620 → 4e4060`: Q12 pitch unity4096. `81a02f/81d7ef`: original integer gain conversions |
| Host transport | CPAL output, two continuous Ginsu voices and seven skid players; bounded atomic snapshot, explicit host resampling/gain interpolation/pause/reset transport |

REA opened the identity-bound target; a focused string request timed out after 300s.
The session was closed and analysis continued through bounded standalone Ghidra
seed exports, assembly, vtables and asset references. The
[combined export index](vehicle-audio-evidence-index.json) contains 181 accepted
original exports, retaining rejected middle-of-function seeds and derived bank
analysis separately. Static recovery is not original runtime execution evidence.

Detailed ledgers: [native components and parameter mappings](vehicle-audio-native-evidence.md),
[asset inventory/codecs](vehicle-audio-assets.md),
[simulation bridge](vehicle-audio-assets-bridge.md),
[skid graph and scheduler](vehicle-audio-skid-evidence.md), and
[original recording measurements](vehicle-audio-video-report.md).

## Assets in use

The ordinary BMW reference selects `GIN_TVR_Cerbera.gin`,
`GIN_TVR_Cerbera_DCL.gin` and `CAR_66_ENG_MB_EE.abk`. A separately named BMW
LagSecaV2 profile exists but is not substituted for the verified selection.
The active GIN sources are mono 24kHz recorded sweeps with original RPM/sample
and cycle/sample tables; the whole sweep is never played as a generic loop.
The eight auxiliary CAR66 samples are inventoried, with playback roles isolated.

`SKID_BIG_MB.abk` supplies five original mono 36kHz samples with original loop
regions. All four installed skid banks have identical controller/data/PCM,
differing in one trailing identification byte. Seven graph players share those
five indices. A checked compatible PC EA-XA decoder handles their PCM escape.
No generated tones, substitute samples, unrelated asset exports or install edits.

Original tire load mapping remains 4000–10000N → 0–1023 even where BMW resting
load falls below the lower endpoint. No arbitrary lower squeal threshold was
added. Steering-key input alone cannot activate tire audio.

## Explicit host adapters and unresolved dependencies

- Engine owner chain `4afd00 →4e52a0 →4d91d0` is recovered, but its wall-clock
  rate remains unresolved. Active engine control uses a declared host 60Hz clock.
  Ginsu's literal 60 is its approximately 60ms seek horizon, not evidence of 60Hz
  original control. Skid 50Hz has independent executable support.
- Engine+108 special shift/limiter/sputter modulation remains ordinary unity;
  physical clutch fraction is not substituted. Shifts sound through actual
  native filtered RPM and load changes. Auxiliary events, separate whine,
  turbo/wind and other drivetrain effects remain isolated.
- Original master/headroom, listener/camera spatialization, attenuation, filters
  and dynamic Doppler are incomplete. Active output is centered stereo/unity
  Doppler. Original skid controls 3/5/6/7/8 are retained but unapplied.
- Per-triangle road acquisition remains the existing world adapter. The current
  physics fallback collection `90a4d09a` inherits original audio field
  `d377b339=0`; audio uses that value. Owner `IVehicle.v90` remains an explicitly
  declared signed-forward-speed gate adapter.
- Host linear device-rate resampling, gain transport interpolation and 10ms
  focus/pause/reset fades are separate from original vehicle control curves.
  Exact original device chunk alignment/global phase, pause/reset ownership,
  allocation/voice stealing and shared RNG interleaving remain unresolved.
- f32 store boundaries are preserved, but f64 intermediates approximate x87
  extended precision. Original codec/mixer bit parity is unmeasured.

The callback performs no decoding, file I/O, logging, allocation, blocking lock
or physics work. Reset reuses prepared buffers. Focus/minimize follows existing
presentation pause and never changes physics to create an audio effect.
Device initialization failure reports its cause and preserves driving.

## Reproduce and validate

From the repository root:

```powershell
cargo build -p nfsmw-drive
.\target\debug\nfsmw-drive.exe --game-root "D:\NFS MW\Need for Speed Most Wanted 2005" --rosewood
```

Existing launchers enable audio. W accelerates, S brakes/reverses, A/D steer,
Space handbrakes, Q downshifts, E upshifts, R resets, Esc quits. Manual, close
chase and recording projection remain defaults. Add `--transmission automatic`
for automatic shifts or `--no-audio` to disable playback. Existing scripted
GPU/physics fixtures remain muted.

```powershell
$env:NFS_MW_ROOT = "D:\NFS MW\Need for Speed Most Wanted 2005"
cargo test --workspace
cargo test --workspace -- --ignored
cargo clippy --workspace --all-targets -- -D warnings
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --audio-scenarios analysis/m5/vehicle-audio-current
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --audio-device-check analysis/m5/vehicle-audio-device-current
python tools/validate_m5_audio_captures.py analysis/m5/vehicle-audio-current analysis/m5/vehicle-audio-comparison
python tools/index_m5_audio_evidence.py
```

WAV captures use the same renderer as live playback, 48kHz stereo PCM16 and 120Hz
driving updates. CSVs record raw/filtered/mapped RPM, throttle, gear, clutch and
shift state, wheel diagnostics, all 22 skid fields, seven player commands,
clipping, grain rejections and invalid commands. Eleven scenarios cover idle,
stationary steering, partial throttle, automatic launch/shifts/coast/brake,
manual Q/E, high RPM in first, 40/100/160km/h corner entries, brake/handbrake and
pause/reset/restart. Flat geometry and imposed corner-entry speeds are fixture
inputs, not original measurements.

The partial-throttle diagnostic exposes existing backward creep, not a validated
gentle forward launch. Any resulting squeal follows actual physical wheel slip;
physics and original audio thresholds remain unchanged. Some unsaturated sums
exceed full scale; clipping is counted before PCM/device saturation. This remains
a known limitation pending original master/headroom recovery; no arbitrary gain
reduction hides it. Adjacent sample deltas are not a perceptual click detector.

Final measurements are in `vehicle-audio-current` and `vehicle-audio-device-current`,
with workspace/installed checks in `vehicle-audio-final-*` logs. The preliminary
`vehicle-audio-scenarios` captures predate the final Ginsu f32-store correction;
they remain audit history, not final-output identities.

Final offline results: 11 cases, 53.5s, 2,568,000 stereo frames, 6,420 physics
snapshots; zero nonfinite samples, rejected grain regions, invalid player
commands, collision or boundary interventions. Idle and stationary-steering
WAVs are byte-identical, with no active tire voices. The native-gain sum clipped
70 of 5,136,000 channel samples (0.00136293%), maximum unsaturated peak 1.12733.
All 12 prior suspension/rigid-body scenario CSVs remain byte-identical; see
`vehicle-audio-roll-comparison.json`. This verifies unchanged tested dynamics,
not equivalence with original-game handling.

All 206 regular workspace tests and 33 installed-asset/device tests pass, as do
strict all-target Clippy, formatting and the playable build. Logs are
`vehicle-audio-final-workspace-tests.log`, `vehicle-audio-final-installed-tests.log`,
`vehicle-audio-final-clippy.log`, `vehicle-audio-final-format.log`, and
`vehicle-audio-current-build.log`.

Seven Rosewood GPU captures completed on the Vulkan Vega8 adapter in
`vehicle-audio-rosewood-gpu`. Vehicle/camera telemetry before streaming fields
matches the prior camera build for all seven; six PNGs are byte-identical, with
the reverse frame differing under asynchronous streaming readiness. The earlier
`vehicle-audio-rockport-gpu` run uses the default sector141-only configuration
and is not a matching Rosewood image baseline. See the two GPU comparison JSONs.

The initial quiet live-device test (CPAL 0.15.3) used Synaptics/WASAPI stereo F32 at 48kHz:
638,112 callback frames, zero errors, overruns, grain rejections or invalid
commands; maximum callback execution 0.9358ms. Physics-step p50/p95/p99/max were
0.0587/0.1572/0.6430/3.2881ms. Two channel samples clipped. Counters include
startup before the timed 12s physics sequence, explaining the extra frames.
Main scheduling lateness is separately recorded (p99 3.365ms, maximum 36.675ms).
This is host transport evidence, not original-game audio scheduling. An earlier
run during compilation is retained separately in `vehicle-audio-device-concurrent`.
Pause capture's interior PCM peak is exactly zero; reset/restart resumes output.

### Host scheduling correction

The first audio-enabled Rosewood renderer trace completed without device errors
but counted two callback wall-time overruns, maximum 85.047ms. Subsequent runs
with the original adapter had no overruns (traced maximum 1.470ms; untraced
1.333/1.346ms). Thus the initial stalls are retained as observations, not proof
that a particular renderer or streaming operation caused them. The counter
measures callback wall time versus its frame budget, not hardware xrun telemetry.

Independent source inspection found that [CPAL 0.15.3's WASAPI priority fallback](https://github.com/RustAudio/cpal/blob/v0.15.3/src/host/wasapi/stream.rs)
casts `GetCurrentThreadId()` to `HANDLE` and ignores the priority-call result.
A [Windows thread identifier is distinct from its handle](https://learn.microsoft.com/en-us/windows/win32/procthread/thread-handles-and-identifiers).
The adapter now pins CPAL 0.16.0 with its supported `audio_thread_priority`
feature, selecting the [explicit priority path before callbacks](https://github.com/RustAudio/cpal/blob/v0.16.0/src/host/wasapi/stream.rs).
Its Windows helper registers the calling thread with MMCSS's `Audio` task.
This corrects host scheduling setup without application unsafe code, larger
buffers, quality changes, altered physics, or changes to native sound curves.
It is not a reconstruction of the original EA device scheduler.

The first two corrected, audio-enabled Rosewood renderer runs completed with
zero device errors, callback overruns, rejected grain regions or invalid commands;
callback maxima were 0.7054ms and 0.4392ms. See `vehicle-audio-scheduled-runtime`
and `vehicle-audio-scheduled-runtime-repeat`. Their early external thread probe
failed to obtain samples; the runtime's own callback counters remain valid.
The bounded before/after observations cannot prove that all host stalls are gone
or attribute the initial 85ms interval exclusively to scheduling priority.
The original DSP captures are unaffected by this output-backend-only correction.

The corrected external probe now verifies the actual `cpal_wasapi_out` thread:
the retained CPAL 0.15.3 test binary has native priority 0/base 8; the corrected
playable binary has native priority 13/base 21 (MMCSS), across 56 samples. Binary
hashes, per-thread CSVs and stdout are in `vehicle-audio-scheduling-baseline-confirmed`
and `vehicle-audio-scheduling-confirmed`. The latter renderer run had maximum
callback 0.6589ms, zero overruns/errors/rejections/invalid commands. Its external
CPU-time values have coarse Windows accounting resolution and are not treated
as per-callback CPU measurements. Failed interim probe directories are retained;
they are not evidence that audio failed to play.

The final 12s scheduled device check is `vehicle-audio-device-scheduled`:
576,096 frames, maximum callback 0.7201ms, zero overruns/errors/rejections/invalid
commands, 36 clipped channel samples. Physics-step p99/max were 0.3935/2.4619ms;
host scheduling lateness p99/max 9.137/41.540ms is recorded separately. Build,
drive tests and strict workspace Clippy passed again after the backend correction
(`vehicle-audio-scheduling-{build,tests,clippy}.log`).

All 11 WAV scenarios were regenerated with the corrected backend and remain
byte-identical to `vehicle-audio-current`; see
`vehicle-audio-scheduling-dsp-comparison.json` and `vehicle-audio-scheduled-scenarios`.
The final 206 regular plus 33 installed tests pass with the corrected dependency.

```powershell
& tools/measure_m5_audio_threads.ps1
```

This read-only external probe launches only the reconstructed executable with
bounded scripted driving, samples thread descriptions/priorities/CPU counters,
and saves logs inside the workspace. It does not change priorities itself or
inspect the original game's running process.

Original AAC decode yielded 290.325333s of 48kHz stereo mixed music/engine/effects.
Five bounded clips and 100ms RMS/spectral measurements are retained. Visual
manual upshift windows 32.3–32.4 and 33.9–34.0s are **manual**, not automatic
reference evidence. No isolated engine stem, synchronized input replay or
original RPM/wheel telemetry was available, so spectral comparisons cannot
establish matched pitch, gain, limiter or tire activation parity.

The [manual launch comparison](vehicle-audio-manual-reference-comparison/README.md)
provides equal-scale original/Rust spectrograms with separate clocks, actual Rust
gear/RPM telemetry, source hashes and measured mix levels. The raw Rust excerpt
is 9.68dB louder by whole-clip RMS in that unmatched pair; different capture gain,
inputs, onset and sound layers prevent using this as an attenuation target.

For manual comparison use keyboard, stock car, close chase, km/h and recording
projection. Listen at idle, gentle/full throttle, Q/E shifts, coasting/downshift,
both turn directions, braking/handbrake, stop/reset and repeat in automatic mode.
Original runtime parameter captures and matched driving conditions remain needed.
