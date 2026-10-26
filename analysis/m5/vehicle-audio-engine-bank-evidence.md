# M5 original CAR66 auxiliary engine controller

## Scope and conclusion

The installed BMW sound profile still resolves to the TVR-named Ginsu samples and CAR66 bank; a filename does not establish that the BMW mapping is wrong. The previous playable path omitted the entire original eight-player CAR66 auxiliary bank. Native `4bd650` produces a nonzero ordinary auxiliary gain, and `4ee3e0` puts that gain into the CAR_ENGINE packet. This recovery implements that missing bank's compiled control graph, without changing the car's sound assignment, physics, Ginsu grains, or active SKID controller.

This is graph recovery and an isolated Rust implementation. Runtime activation and resulting audio captures are owned by the main integration task. It does not establish audible parity with the recording.

## Artifacts and immutable provenance

Installed bank, opened read-only:

`D:/NFS MW/Need for Speed Most Wanted 2005/SOUND/ENGINE/CAR_66_ENG_MB_EE.abk`

* 111,960 bytes, SHA256 `eb9d9b5f438e0269a0c1e88593846b8d61b7fcaf5d73416d4e89db2b55db6f9d`.
* `speed.exe` SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
* ABKC module at file `0x5c`; compiled code `[0xb8,0x1200)`; graph data at `0x1200`, length `0x1144`.
* Code/data FNV64 checks in the Rust loader: `e2c42c2087210db1` / `7f01aa930f71c601`. Both exact recovered regions are required; unknown graph variants are rejected before realtime execution.
* Eight player offsets within graph data: `dd4,e40,eac,f18,f84,ff8,1064,10d0`.
* Eight-sound table at file `0x2344`; original BNKl indices `1..8`, matching `audio_assets::BankSample::index` and the already decoded profile bank samples.

Reproduction:

```powershell
python tools/inspect_m5_engine_bank_graph.py
python tools/run_m5_engine_bank_ghidra.py
rustc --edition=2021 --test -D warnings crates/nfsmw-drive/src/audio_engine_bank.rs -o analysis/m5/vehicle-audio-engine-bank-tests.exe
& analysis/m5/vehicle-audio-engine-bank-tests.exe --include-ignored --nocapture
rustc --edition=2021 -D warnings tools/probe_m5_engine_bank.rs -o analysis/m5/vehicle-audio-engine-bank-probe.exe
& analysis/m5/vehicle-audio-engine-bank-probe.exe
```

The five installed-bank tests are explicitly ignored by default and accept `NFS_MW_ROOT`; requesting them without the original bank fails. The malformed-bank test is portable and reads no installed asset. All six ran with `--include-ignored` against the installation here and passed in 0.18 seconds; no source bank was changed.

Retained evidence:

* `vehicle-audio-engine-bank-graph.json`: source hash, layout, 201 import calls, all 29 original curves, eight player definitions, 813 safe graph operations.
* `vehicle-audio-engine-bank-controller.asm.txt`: raw original x86, with import indices unpatched.
* `vehicle-audio-engine-bank-ghidra/source.json`, `import-index-sites.csv`, `controller.txt`: bounded standalone Ghidra analysis of just this bank entry point, completed successfully.
* `vehicle-audio-engine-bank-tests.txt`: six passing checks.
* `vehicle-audio-engine-bank-probe.txt`: direct packet-domain sensitivity probe; mode 0 fixture is intentional and demonstrates why an unverified zero default would silence this layer.

## Original call chain and primitive dependencies

The native evidence in `vehicle-audio-native-components` / `vehicle-audio-skid-primitives` establishes:

`DualGinsu 4e8a40` (vtable `899610`, method `+18`) → `4e8a46: component+2c=1` → CAR_ENGINE constructor `4ee1c0` → descriptor `914824` / name descriptor `8f0248` → graph creation `831a8a` → parameter update `4ee3e0` / `83179c` → AEMS instance dispatch.

Hybrid update `4bd650` recovers the third, auxiliary gain and its original curves/slews. `4ee3e0` builds the 26-word native packet. `audio_native::engine_bank_packet` is the separately recovered packet adapter; this controller consumes those exact words.

The original loader `81ab36` converts each compiled `E8` operand from an **import index**, using function table `90bc40`, into a callable relative displacement. These operands are not valid rel32 addresses in the bank on disk. The Ghidra helper substitutes clearly labelled analyst-only stubs in scratch memory and never writes the bank. A stub's inferred one-node-pointer signature comes from the emitted `push ESI`; its implementation is recovered independently from `speed.exe`.

All 16 used imports were already recovered in the original SKID pass:

| Index | Native routine | Operation | Calls |
|---|---|---|---:|
| 0 | `8196c2` | consume event | 1 |
| 1 | `8196ce` | first parameter scalar | 1 |
| 4 | `8196e8` | graph shutdown request | 1 |
| 7 | `819a0f` | original random range | 1 |
| 10 | `819b13` | interval activation/reset pulse | 5 |
| 13 | `819bbe` | any nonzero | 1 |
| 15 | `819cc6` | original packed curve/interpolation | 29 |
| 17 | `819e57` | indexed selector | 24 |
| 21 | `819f0b` | scaled product | 1 |
| 25 | `819f92` | signed integer division, zero denominator returns zero | 26 |
| 27 | `81a52c` | original player state/parameters | 8 |
| 28 | `81a61d` | waveform/phase | 5 |
| 29 | `81a707` | original slew state | 9 |
| 30 | `81a7a6` | upper capped sum | 23 |
| 31 | `81a7cd` | lower capped difference | 34 |
| 35 | `819f3a` | two-input scaled product | 32 |

No guessed RPM bands, throttle thresholds, layer fades, pitch curves, gains, shift triggers, or random distributions are added. The generated IR preserves wrapping x86 arithmetic and signed comparison branches; every decoded instruction's bytes and admitted operand shape are checked. It stops at the entry function's first RET, excluding alignment bytes. Original x86 is never executed in the host.

`audio_engine_bank.rs` deliberately contains an isolated copy of the verified primitive implementations from `audio_skid.rs`; the active SKID code was not refactored or changed in this pass. The original 257-value sine quarter table is copied from `speed.exe` VA `90bd38` under executable hash verification.

## Packet dependency closure

The native packet starts at instance block `+40`. The generated prefix calls primitive1 for `p0`, then explicitly scatters the following fields into graph nodes:

`p0,p1,p3,p5,p6,p7,p8,p9,p10,p11,p12,p13,p14,p15,p16,p18,p19,p20,p21,p22,p25`.

**Unused:** `p2,p4,p17,p23,p24`. No later graph load or primitive accesses these packet fields. In particular the unresolved engine filter producer at `Engine+12c`, packet `p17`, cannot affect this bank. Native p4 and p5 are mirrored auxiliary attenuation values; this particular graph uses p5.

| Field | Verified source/role | Graph effect |
|---|---|---|
| p0 | profile bank index 66 | original scalar/curve path |
| p1 | mapped engine RPM, 0..10000 | sample-layer selection and pitch |
| p3 | original throttle, 0..1024 | load/coast layers and gains |
| p5 | original auxiliary attenuation, -32767..0 | original layer gain; -32767 mutes |
| p6..11 | native 4ee3e0 zeros | original graph inputs retained |
| p12 | component mode, **1 for DualGinsu** | audible start/stop and mode processing; 0 or 2 cannot be substituted |
| p13 | tunnel attenuation | retained original player parameter 8 only |
| p14 | tunnel gain | retained original player parameter 5 only |
| p15 | native pan 0..65536 | retained original player parameter 3 only |
| p16 | relative Doppler -16383..16383 | pitch path; unity is 0 |
| p18..20 | native zeros | original graph inputs retained |
| p21 | original min(spatial filter cap, Engine+134) | retained original player parameter 6 only |
| p22 | Hybrid flag ? 11000 : 0 | original modulation path; ordinary state proven 0 |
| p25 | original sputter gain | original extra sample/gain path; ordinary state proven 0 |

The critical mode dependency is closed by native assembly, not by selecting the probe value that sounds best: `4e8a46` writes `1` to component `+2c`, and `4ee1c0` copies it into packet p12.

Structural paths for unresolved device controls, with graph offsets measured in DWORDs:

* p13 → word180 → capped-sum node178 → each player's parameter8 value. There is no fan-out into a gain, pitch, sample selector, or play state.
* p14 → word182 + original constant word183 → each player's parameter5 value only.
* p21 → word160 → product node158 → slew164 → each player's parameter6 value only.
* p15 is scattered directly into each player's parameter3 value.

Each player declares six controls, IDs `0,2,3,5,6,8`. Paired four-second graph tests additionally confirm that changing p13/p14/p21 changes only the specified retained control, with identical sample/gain/pitch/play/generation outputs. This does **not** establish that original device filtering or tunnel mixing is inaudible: those controls are preserved but the host device model is still incomplete.

## Rust API and cadence

```rust
EngineBankController::new(original_bank_bytes) -> Result<Self, String>
controller.step(&native_packet_26) -> [EngineBankVoice; 8]
controller.step_with_interval_ms(&native_packet_26, interval_ms)
controller.reset()
```

Each command preserves original sample index, Q15-derived gain, Q12-derived pitch, play state, start generation, and all nine raw parameter slots. `generation` increments only when original `81a52c` starts a player. Backend sample/device allocation is represented by successful decoded host voices.

Use the recovered AEMS graph clock, not physics or render cadence. `81e668` resets its interval to -1; `81ed47` resolves -1 to **20 ms** and clamps other intervals to 10..100 ms. `82049e` requests 10 ms PCM chunks; `81bb45/81bb18/81f98a` schedule graph instances before the first chunk and then at the graph interval. The existing SKID cadence ledger documents exact functions and original phase rounding. A changed backend clock must not invent a 60 Hz graph update.

The original random generator algorithm is preserved but its instance-local host state is an adapter: native audio shares RNG across all graph instances. Original device spatialization/filter processing, exact playback interpolation/mixing, non-loop event completion, global RNG ordering, tunnel controls, and environment sound sources remain incomplete. Do not claim exact timbre or mixing parity from this graph recovery alone.

## Validation and limits

Six tests cover immutable bank rejection, attenuation silence, RPM/throttle layer changes, the audible mode dependency, unused-field invariance, retained-only context controls, finite commands across mapped RPM/throttle ranges, and deterministic reset/replay. The graph has no per-step allocation or file I/O and never writes vehicle state. A standalone packet probe is retained for reproducibility; it is not original telemetry or matched gameplay.

Follow integration with equivalent before/after renders from the same physical scenario and commands, plus clipping/invalid-command checks. The supplied original recording uses **manual Q/E throughout**; automatic fixtures are not matched original comparisons. The original recording has no engine telemetry or isolated stem audio, so differences in whole-mix spectrum, loudness, or perceived car identity must not be presented as precise engine pitch/gain mappings or proof of parity.

### Integrated capture validation

The main task integrated this controller into the existing AEMS 50Hz path, using verified DualGinsu mode1 and native auxiliary gain. `vehicle-audio-bmw-corrected` retains all eleven new WAV/CSV fixtures (53.5s). `tools/compare_m5_engine_bank_captures.py` compares them with the unchanged `vehicle-audio-current` baseline; outputs are in `vehicle-audio-bmw-comparison`.

Across 6,420 telemetry rows, all 75 physical fields and **all 159 shared state/control fields are byte-for-byte identical**, excluding only PCM peak and clipped-sample counters. This includes Ginsu gains/RPM, original SKID packet and player commands, all wheels and suspension, transmission, collision and boundary guards. The added bank is therefore responsible for the mix change without altering these existing states.

Manual fixture mix RMS changes from -12.21 to -8.17 dBFS (+4.04dB); idle changes from -29.61 to -14.53 (+15.08dB). Original bank gain and layer commands are not retuned. The matched plot shows the additional tonal content under identical crank RPM. Pre-saturation clipped channel samples rise from 70 to **8,104 / 5,136,000 (0.158%)** across the eleven fixtures; this is a measured remaining host mixing limitation, not evidence for inventing a new bank attenuation.

`vehicle-audio-bmw-original-comparison` retains a second figure/JSON/report comparing the corrected manual fixture with original video26–36s on separate clocks and identical spectral/amplitude scales. Its unmatched complete mixes differ by 13.72dB RMS. No original mixer gain or engine timbre equivalence can be concluded. Both figures were opened and visually checked after generation.
