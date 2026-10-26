# M5 — BMW sound configuration correction

**Later transformation pass:** the [player RPM curve and throttle-history
correction](vehicle-audio-transformation-pass.md) extends this integration.
This pass's captures remain the preserved before baseline. Static asset
mapping, active CAR66 graph and unresolved mixing limits remain applicable.

This pass rechecks the installed BMW assignment rather than choosing a different
recording by name. The verified static BMW reference **still selects `tvr_cerb`**.
The concrete playback error was incomplete configuration: Rust played its two
Ginsu sources but omitted the original, independently mixed CAR66 engine bank.
The native third-layer gain, packet and eight-player controller are now integrated.
No vehicle physics, transmission, suspension, camera, collision or streaming
behavior was changed. The original installation stayed read-only.

Original runtime audio selection and complete audible parity remain unmeasured.
The original video is a mixed recording with manual Q/E shifts, not a synchronized
physics/audio-parameter trace. The integration is evidence-backed without
claiming that the omitted layer explains every audible difference.

## Exact installed identities and configuration

| Role | Collection / source | Verified result |
|---|---|---|
| Playable car | pvehicle `4e085fb3`, `bmwm3gtre46` | Original model binding `BMWM3GTRE46`, also used by current Rust Drive |
| Career-start variant | `39dae0f8`, `m3gtre46careerstart` | Inherits `4e085fb3`; no local sound override |
| Other BMW model | `cd88083f`, `bmwm3gtr` | Model `BMWM3GTR`; same one-element audio reference, not Rust's selected model |
| Sound class/field | `50eab0e6`, `engineaudio` | BMW array `(count=1,capacity=1,stride=12)`, AttribRef `(50eab0e6,799fb9ea,0)` |
| Selected profile | `799fb9ea`, `tvr_cerb` | Native tuning-index clamp selects element zero |
| Acceleration Ginsu | `SOUND/ENGINE/GIN_TVR_Cerbera.gin` | Relocated profile string at `+2c`, original mono 24kHz sweep and seek tables |
| Deceleration Ginsu | `SOUND/ENGINE/GIN_TVR_Cerbera_DCL.gin` | Relocated profile string at `+0c`, original mono 24kHz sweep and seek tables |
| Engine bank | `SOUND/ENGINE/CAR_66_ENG_MB_EE.abk` | Relocated profile string at `+1c`, bank index 66 at `+94`; eight original mono 22,050Hz loop samples, BNKl IDs 1–8 |
| Separate whine | `SOUND/ENGINE/CAR_WHINE_00.abk` | One original mono 44,100Hz sample, BNKl ID 1, 34,903 samples, loop `[0,34903)`; activation remains isolated |

The two GIN slots are verified acceleration/deceleration, **not** independently
named engine/exhaust nodes. No separate BMW exhaust collection has been recovered.
The CAR66 graph selects/blends its own eight sample indices; their roles are not
renamed to engine/exhaust by listening or filename inference.

`bmwm3gtre46_1` (`d0aad2ce`) and `jag_xk_a_eng` (`19800135`) are investigation
leads, not installed selections. They were absent from the documented scans of
all three top-level VPAK files and selected SOUND metadata/containers. No native
call chain recovered here selects either identifier. This does not rule out
runtime-created aliases, another game build or modified installation.
Separately named `bmw_m3_e/c/a` profiles exist, but their names do not establish
selection by this BMW. A `speedtest` model binding selects a different profile;
it is not substituted for the playable car. Street/beta/unused release status
of other collections is not certified by these names.

Full file hashes, serialized offsets, parent links, all 113 pvehicle and 70
engineaudio records, sample metadata and bounded negative-search coverage are in
[the asset audit](vehicle-audio-mapping-assets.md),
[compact provenance](vehicle-audio-mapping-selected.json),
[carrier census](vehicle-audio-mapping-carriers.json),
[original audio inventory](vehicle-audio-assets.json) and
[whine inventory](vehicle-audio-mapping-whine-bank.json).

## Native chain and the previous mistake

The vehicle sound provider passes its actual attribute node through
`6b45c0 → 4caef0 → 452380 → 4c9cb0`. The selector chain is
`4d5a90 → 4d21f0/4d5a10 → 454810 → 4d23f0/456cb0 → 452430/456050`.
The selected reference is cached at `+214`; `4e4fd0` installs it in the audio
owner. `4edfd0` acquires the two GIN strings from that selected profile.

The previous TVR **static asset reference was not disproved**. The incorrect
claim was treating the partial Ginsu implementation as the full BMW sound
configuration. The ordinary DualGinsu component also initializes CAR_ENGINE:

`4f7f30 → vtable899610 → v1c4dc650 → v34 4ee1c0 → descriptor914824/8f0248`.

`4ee1c0` unconditionally registers the main 26-word engine-bank instance after
GIN initialization. A guard on a different, secondary instance does not mute
this main bank. Resource initializer `4e8a46` writes component mode **1**;
`4ee1c0` copies that value to packet p12. The CAR66 graph requires this verified
mode; choosing zero would silence its players.

Original `4bd650` computes the third Hybrid+C0 level, interpolates the original
integer bank volumes and applies native level/gain slews. `4b4dd0` applies the
original Engine+108 modulation; `4ee3e0` forms the bank's 26-word packet alongside
Ginsu output `4eea00`. Previous Rust code omitted this third gain and never
advanced the configured bank. The new implementation restores that path rather
than swapping the GIN source or retuning RPM.

A second previous error is retracted: globals `914614/914618/91461c/914620`
form a dynamic resource-selection array, not a proven debug override.
`4f9020`, `4f3200` and shutdown code maintain it. Owner override `4b9cd0`
can substitute its first key before `4e4fd0`; other owner vtables dispatch
directly. The recording's actual array contents were not captured. See
[native mapping audit](vehicle-audio-mapping-native.md) for precise vtables,
bounded exports and remaining spawn/LOD uncertainty.

## Active implementation and original dependencies

- `audio_native.rs`: third-layer envelope, throttle/RPM-dependent bank gain,
  original integer conversions and 26-word packet. Existing Ginsu gains and
  drivetrain inputs are preserved.
- `audio_engine_bank.rs` / `audio_engine_bank_program.rs`: original CAR66 graph,
  813 checked graph operations, 201 primitive calls, 29 original curves and
  eight player state machines. All 16 used primitives were independently
  recovered from `speed.exe`; no invented RPM bands, sample gates or pitch curves.
- `audio_bank_mix.rs`, `audio_mix.rs`, `audio.rs`: prepared original samples,
  generation-based starts and continuous loop playback, synchronized with the
  recovered 20ms/50Hz AEMS graph clock. No callback I/O or physics work.
- `audio_scenarios.rs`: logs the auxiliary gain, all eight sample/gain/pitch/start
  commands and all 26 input fields alongside unchanged physics/skid telemetry.

The engine-bank loader requires the recovered original code/data fingerprints.
Its bank SHA-256 is
`eb9d9b5f438e0269a0c1e88593846b8d61b7fcaf5d73416d4e89db2b55db6f9d`.
ABKC E8 operands are imported primitive indices on disk. Analysis relocates
them only in labelled Ghidra scratch memory; the original bank is never patched
or executed. See [full engine-bank evidence](vehicle-audio-engine-bank-evidence.md).

Native mode 1, bank index 66, ordinary special/sputter zero, Engine constructor
filter 150 and Tunnel constructor zeros are source-backed. Centered listener,
unity Doppler, host gain transport/resampling and non-spatial filter cap remain
declared adapters. Graph dependency analysis proves unresolved tunnel/filter
inputs reach retained device controls, not its sample/gain/pitch/play decisions;
those device effects are still unapplied. This does not claim original spatial
or exhaust filtering parity.

## Validation and manual comparison

The existing `vehicle-audio-current` / `vehicle-audio-scheduled-scenarios` WAVs
remain the **before** baseline. Corrected captures use a new directory; original
recording excerpts remain unchanged. Comparisons must preserve gain and sample
clocks and verify common physics/Ginsu/skid inputs before attributing signal
differences to the newly active bank. No subjective listening result alone
establishes correct asset selection or parity.

From the repository root:

```powershell
cargo build -p nfsmw-drive
.\target\debug\nfsmw-drive.exe --game-root "D:\NFS MW\Need for Speed Most Wanted 2005" --rosewood
$env:NFS_MW_ROOT = "D:\NFS MW\Need for Speed Most Wanted 2005"
cargo test --workspace
cargo test --workspace -- --ignored
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --audio-scenarios analysis/m5/vehicle-audio-bmw-corrected
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --audio-device-check analysis/m5/vehicle-audio-bmw-device
```

Use `--transmission automatic` for automatic gear-change listening; manual Q/E
remains the playable default. Original recording shifts are manual. Compare
idle, launch, high RPM, actual up/downshifts, coasting and stopping. Existing
partial-throttle backward creep is not fixed or hidden by audio changes.

## Remaining limitations

Original resource/LOD substitution and upstream spawn identity were not observed
in a live original process. The static installed assignment is verified within
the documented chain; it is not proof of every frame of the recording.
Original whine has its own controller-byte gate and velocity/cache dependencies;
its file is identified but playback remains isolated pending those producers.
Secondary engine/sputter events, dynamic limiter/shift modulation, master mixing,
spatial/tunnel/filter effects, exact engine-control cadence and original x87/
device numerical parity remain incomplete. Host engine control still uses its
declared 60Hz adapter; this is distinct from recovered 50Hz bank dispatch.
Clipping is measured without an arbitrary attenuation fix. M5/audio parity is
not declared complete.


## Completed checks (2026-10-18)

- `cargo fmt --all`, debug build and strict workspace/all-target Clippy passed.
  Workspace tests: **208 passed**; explicit installed-asset/device tests:
  **38 passed**, no failures. Logs: `vehicle-audio-bmw-build.log`,
  `vehicle-audio-bmw-clippy.log`, `vehicle-audio-bmw-workspace-tests.log` and
  `vehicle-audio-bmw-installed-tests.log`.
- Eleven deterministic captures, 53.5 seconds / 6,420 physics rows:
  **all 159 shared state/control fields match the before baseline**, including
  75 physical fields, Ginsu gains/RPM, original SKID packet/player commands and
  invalid/rejected-command counters. No collision/boundary or invalid/grain
  region failures. New telemetry appends the bank's packet and voice commands.
- All **12 suspension/body-roll CSVs are byte-identical** to the existing
  body-roll baseline. Seven Rosewood GPU scenarios passed; all 1,561 trace rows
  and seven capture states retain identical vehicle/camera fields before the
  `resident=` streaming counters. Four PNGs are byte-identical; three differ
  with asynchronous sector readiness, which is not visual parity evidence.
  See [regression details](vehicle-audio-bmw-regression.json) and
  [GPU captures](vehicle-audio-bmw-gpu/).
- Twelve-second real device test: zero audio errors, invalid commands, rejected
  grains or callback deadline overruns; maximum callback **0.5502 ms**.
  Bounded 360-frame audio-enabled Rosewood run: zero corresponding failures,
  maximum callback **1.5408 ms**. The existing WASAPI thread retained native
  priority 13/base 21 throughout 114 observed samples. These runs validate
  this machine's transport, not original timing or a universal no-stutter claim.
  See `vehicle-audio-bmw-device.log` and
  [live run output](vehicle-audio-bmw-runtime/stdout.txt).
- Rebuilt evidence index: 208 retained address-named exports, 203 accepted
  source-bound original entries; rejected middle-of-function seeds and derived
  bank analysis are not promoted to original functions.

### Recordings and measured audible change

Listen to the same-clock, unchanged-gain manual scenario:
[before, 8 seconds](vehicle-audio-current/manual_79_128_kmh_shifts.wav) and
[corrected, 8 seconds](vehicle-audio-bmw-corrected/manual_79_128_kmh_shifts.wav).
The corrected [automatic acceleration/coast/brake clip, 10 seconds](vehicle-audio-bmw-corrected/automatic_accel_coast_brake.wav)
contains eight actual simulated gear changes. Launch with `Run Rosewood Free Roam.cmd`
to use the updated debug binary; it preserves manual Q/E as the default.

The newly active bank increases manual-fixture RMS by 4.04 dB and idle RMS by
15.08 dB. These are observed whole-output changes, not a calibration target.
Pre-saturation clipping rises from 70 to **8,104 of 5,136,000 channel samples
(0.158%)**, maximum raw peak 1.3887; this is a measured remaining mixing/device
limitation. No arbitrary master-gain or physics change masks it.

The [controlled before/after report and spectral plot](vehicle-audio-bmw-comparison/README.md)
retain original amplitudes and check all shared telemetry. The separate
[original-game recording comparison](vehicle-audio-bmw-original-comparison/README.md)
uses original 26–36 seconds versus Rust 0–8 seconds. Original inputs, road,
RPM telemetry, capture gain and other mixed sounds are not matched; its 13.72 dB
whole-mix RMS difference cannot identify the original engine gain or establish
pitch/timbre parity. The bank's tonal contribution is now present; exact original
mixing, filtering, drivetrain whine and recording-time resource selection still
require the dependencies documented above.
