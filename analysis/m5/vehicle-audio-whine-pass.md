# M5 — recovered CAR_TRANNY layer and the reference whine

This pass preserves the user-approved engine/exhaust audio. The user identified
approximately **8 seconds** in the supplied 39.746-second MP3 as the clearest
missing “wheeee”. The recording has no synchronized RPM, speed or input telemetry.
The executable establishes a previously omitted BMW-enabled transmission sound
bank. Spectral resemblance alone does not establish that it accounts for every
audible component in the reference.

## Evidence and origin

See [native evidence ledger](vehicle-audio-whine-native.md),
[asset inventory](vehicle-audio-whine-assets.json),
[bank metadata](vehicle-audio-whine-tranny-bank.json), and
[compiled graph inventory](vehicle-audio-whine-tranny-graph.json).

Installed playable BMW `pvehicle4e085fb3` selects `engineaudio799fb9ea` (`tvr_cerb`).
Its layout+94=66 and byte+a3=1 enable a **separate CAR_TRANNY** bank for the original
local-player role0. Native `4f7f30 → 4dc650 → 4ee1c0` registers descriptor914814;
name descriptor8f0260 points to ASCII897d08=`CAR_TRANNY`. The update route is
`4dc290 → 4ee3e0`, secondary block4ee681..4ee80e. `4dc670` stops/frees it.
The main CAR engine bank, CAR_SWTN sweetener and reverse-only CAR_WHINE are distinct.
Any earlier suggestion that all secondary DualGinsu audio was a limiter/sweetener
is superseded by this complete descriptor and packet trace.

The installed asset is `SOUND/ENGINE/CAR_TRANNY.abk`, SHA256
`fce5bd8ed3ef4ab7d14c52610cd59901f00d6000d87050ef6c10631eca4f8d6c`.
Its BNKl v5 contains two mono36kHz EA-XA-v2 samples: index1 has32367 frames and
loop[0,32367); index2 has36498 frames and loop[0,36498). The original graph has
three players, nine inputs and five asset curves. No synthetic tone, third-party
sample, MP3 runtime loop, fitted pitch multiplier or engine EQ is added.

The separate turbo route is **not** the selected explanation: the installed BMW
selects the default turbosfx nodeeec2271a; `4f3580` disables that component.
The existing `CAR_WHINE_00` evidence still establishes reverse-only activation.

## Original behavior and active integration

`audio_tranny_native.rs` implements the original gate and nine-word packet.
The main input is **length(vehicle linear velocity) ×15**, truncated and bounded
0..10000, from `4b15e0 → 402240 → cache+a4 → 4ee3e0`. It is not crank RPM.
The original bank selector clamps66 to60. Other inputs are independent spatial
gain, pan, Doppler, filtering, tunnel state and `audio Shift+38 != 0`.
The norm/store/multiply chain is verified. The final original creation-packet-to-velocity-pointer binding is not fully closed; using the existing Rust linear-velocity vector is an explicit integration boundary, not a claim of measured original units parity. Engine throttle/load do not directly gate this packet. Pitch/gain/sample selection
must follow the original compiled bank graph, rather than an invented RPM curve.

`audio_tranny_bank.rs` and its generated program execute that graph as safe Rust
dataflow. `audio.rs` owns its lifecycle; `audio_mix.rs` adds a separate BankMix<3>
after the unchanged engine/tire sum. Samples use the existing native floating
EA-XA decoder. Existing Ginsu RPM cubic, throttle history, CAR66 graph, engine
shift envelopes, physical drivetrain, camera and suspension are preserved.

The 20ms compiled-graph cadence is recovered. Original owner update wall-clock
cadence remains unresolved; parameter publication uses the existing host audio
schedule. Centered listener, unity Doppler, open-air tunnel state, device-rate
resampling, transport interpolation and pause/reset fades remain explicit host
adapters. They are not claimed as new recovered constants. The bank persists
across shifts; it is not restarted by every Q/E event.

## Reference analysis and validation

Reference SHA256: `7278afe8044c7441cdcc0cef4ea37340702826d9a5f17d5b903692233042a991`.
Full decoded reference: `vehicle-audio-mp3-reference/reference-full.wav`.
Focused plots and analysis-only band excerpts are in `vehicle-audio-whine-reference`.
Those filtered excerpts are listening aids, not isolated source proof or assets.

At~7.999–9.718s the reference contains a persistent861–910Hz ridge
(median888.24Hz), with harmonic companions. Existing Ginsu, CAR66 and tire stems
also contain energy in this band. Attribution therefore rests on native dataflow
and controlled separate stems, not on matching one spectral peak. Direct audio
perception was unavailable to this tool session; quantitative analysis and WAV
listening comparisons are supplied for manual assessment.

The fresh baseline `vehicle-audio-whine-before` reproduces all11 previous approved
WAVs exactly. Stem instrumentation alone leaves all23 baseline WAV/CSV files
byte-identical; see `vehicle-audio-whine-stem-instrumentation-proof.json`.

### Completed results

- **268 tests passed**:225 workspace tests and43 installed-asset tests. Strict Clippy and formatting pass. New tests cover activation, caps, speed magnitude, original timer/latch/envelope ordering, bank mutations, graph goldens, finite domain and reset replay.
- All11 scenarios /53.5seconds /6420 ticks /2,568,000 stereo frames captured. All247 pre-existing non-PCM telemetry columns remain exactly unchanged. All44 old stem WAVs are **byte-identical**. See `vehicle-audio-whine-preservation.json`.
- Final rebuilt executable reproduces all89 capture CSV/WAV files exactly. All12 body-roll fixture CSVs remain byte-identical. Retained original executable/configuration/asset hashes are unchanged.
- Live12-second device run: zero audio errors, deadline overruns, invalid commands or grain rejections; maximum callback0.8406ms.
- Scripted Rosewood renderer+streaming run: normal exit, zero audio errors/deadline overruns/invalid commands/grain rejections; maximum callback**0.6089ms**. This is a machine-local regression check, not original cadence proof.

### Listening and spectral comparison

- [Before: manual shifts](vehicle-audio-whine-before/manual_79_128_kmh_shifts.wav)
- [After: same manual shifts](vehicle-audio-whine-after/manual_79_128_kmh_shifts.wav)
- [New transmission layer alone](vehicle-audio-whine-after/manual_79_128_kmh_shifts-stems/car_tranny.wav)
- [Original reference6–10s, containing the8s target](vehicle-audio-whine-reference/reference-original-06-10s.wav)
- [Focused reference analysis](vehicle-audio-whine-reference/README.md)
- [Before/after spectral comparison](vehicle-audio-whine-comparison/additive-transmission-vs-target.png)

The new layer contains coherent tonal sweeps through the target frequency region. Equal0.3-second windows show750/1488.281Hz peaks in both original gameplay32.0–32.3s and Rust first-gear transmission stem2.0–2.3s, using the same4096-point FFT bins. Original HUD observations broadly8–9kRPM/79km/h and Rust8489–8500RPM/~82km/h support comparison but do not synchronize inputs or calibrate gain. See comparison `first-gear-tonal-consistency.json`. No pitch fitting was used.

### Remaining audible limitations

The unchanged host output boundary saturates peaks above full scale. Across11 scenarios, clipped channel samples rose6650→14640 of5,136,000 (**0.1295%→0.2850%**); maximum raw peak1.4563→1.5445. Manual comparison RMS rose−8.69145→−8.22242dBFS (+0.469dB), with clips2398→5482. These figures are disclosed rather than hidden by normalization. The approved engine was not attenuated/compressed to make room. Exact original final mix headroom/master gain remains unresolved; clipping-free original mixing is therefore not fully satisfied. Float stems retain unclipped samples.

The MP3 is an uncalibrated mix with overlapping engine/tire harmonics. CAR_TRANNY is a verified omitted BMW-enabled component; identifying it as the complete perceived sound at8s still needs human listening and matched original telemetry. Dynamic spatialization/filtering, native final mix routing, rare audio overrides and exact owner timing remain unresolved.


## Reproduction

From the repository root, with the installed game left read-only:

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo build -p nfsmw-drive
cargo test --workspace
cargo test --workspace -- --ignored
cargo clippy --workspace --all-targets -- -D warnings
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --audio-stems analysis/m5/vehicle-audio-whine-recapture
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --audio-device-check analysis/m5/vehicle-audio-whine-device-recapture
python tools/validate_m5_whine_audio.py
```

`--audio-stems` writes normal stereo PCM16 mixes, unchanged engine/wheel telemetry,
a separate CAR_TRANNY command timeline, and five float32 mono attribution WAVs.
The validation script compares the retained before/after directories; a new
recapture can be compared separately without overwriting original evidence.
Launch `Run Rosewood Free Roam.cmd` for manual Q/E listening. Compare steady idle,
launch, gentle acceleration, shifts, throttle release while moving, braking,
reverse, pause and reset. Use constant listening volume. The MP3 and Rust fixture
are not input-synchronized; no exact audio fidelity or completed M5 parity is claimed.
