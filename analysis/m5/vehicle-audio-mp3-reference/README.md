# M5 supplied BMW MP3: full reference analysis

The **entire supplied file** was decoded and measured, without modifying its amplitude or inserting/dropping decoded PCM samples. It is a comparison reference, not a runtime sound asset. No Rust, game installation, physical ratios, vehicle simulation, camera, HUD or renderer was changed in this pass.

**Listening limitation:** the available model interface does not support audio input. A parent-task attempt to send audio returned “audio content omitted because you do not support audio input”. Consequently this report does not claim subjective listening to the file. Full PCM, original MP3 and contiguous excerpts are available for actual playback. Waveform/spectral inspection covers every decoded sample; measured inspection must not be presented as a listening verdict.

## Identity, format and complete decode

Source, opened read-only:

`D:/DESCARGAS/Need for Speed Most Wanted - NFSMW - BMW M3 GTR Engine Sound.mp3`

* Source: 954,337 bytes; SHA256 `7278afe8044c7441cdcc0cef4ea37340702826d9a5f17d5b903692233042a991`.
* ID3v2.4 tag, 128-byte payload. First MPEG frame at byte138: MPEG1 LayerIII, 192kbps, 44,100Hz stereo. This first-header result does not certify constant bitrate or original game sample encoding.
* Existing Windows Media Foundation decoder: stereo PCM16, 44,100Hz, **1,752,816 frames /39.746394558s**;118 decoded buffers.
* Full output: `reference-full.wav`, SHA256 `dcd2037a2281cc72c37e06ff3d00e283c408ba021da006c27ec985aaa6a9c07d`.
* Decoded whole-mix RMS **-18.4143dBFS**, peak **0.825684**, zero full-scale PCM samples.

The decoder's source timestamps differ from cumulative decoded PCM time by up to11.9722ms. The first decoded buffer contains14,448 frames; subsequent full buffers contain14,976, a528-frame difference. The source-time offset is then nearly constant. This is consistent with decoder/encoder padding handling, but the encoder-delay cause is not independently proved. Both buffer timestamps and lengths are retained in `metadata.json`; decoded PCM is concatenated unchanged. No gap filling, manual delay removal or precise cross-file event synchronization is invented.

Reproduction, using existing dependencies only:

```powershell
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/measure_m5_mp3_reference.py 'D:/DESCARGAS/Need for Speed Most Wanted - NFSMW - BMW M3 GTR Engine Sound.mp3' analysis/m5/vehicle-audio-transformation-corrected analysis/m5/vehicle-audio-mp3-reference
```

The script requires the source hash above, preserves native sample rate, writes the complete PCM, creates eight contiguous5s excerpts (last4.746s), measures every100ms block, and compares all11 complete current Rust fixtures. `analysis.json` retains descriptors and source provenance; `features-100ms.csv` retains timing. `waveform.png`, `full-reference.png` and `rust-baseline-comparison.png` were opened and inspected.

## Timestamped signal observations

These descriptions concern **visible signal structure**, not inferred driving controls or audible event labels. No HUD, gear, RPM, pedal, clutch, contact or vehicle-configuration telemetry accompanies the MP3. Its title alone does not authenticate a retail game build or prove a particular sound configuration.

| Decoded interval | Signal observation / retained excerpt | RMS dBFS |
|---|---|---:|
| 0–5s | Low-frequency-dominated opening followed near1s by rising broadband/harmonic energy. Curving spectral bands emerge around the first few seconds. Not labelled “idle” or “launch” without control evidence. | -16.76 |
| 5–10s | Persistent layered harmonic structure and modest frequency/loudness modulation; short envelope notches. No particular notch is certified as a gear shift. | -19.36 |
| 10–15s | Continuing narrow-band structure over broader background;13.6%–16.3% power in1–4k depending on window. | -19.68 |
| 15–20s | Harmonic/broadband level changes and low-band modulation; not an isolated limiter or throttle-transition test. | -18.06 |
| 20–25s | Strong low-frequency component, layered mid-frequency structure; no unique engine harmonic order recoverable. | -17.83 |
| 25–30s | Similar layered structure, with gradual modulation and brief changes. | -18.48 |
| 30–35s | Low-frequency share is largest among these5s windows; complete source is not stationary throughout. | -17.49 |
| 35–39.746s | More prominent relative250Hz–4k energy, rising/falling curved components and a quieter ending. Not certified downshift, deceleration or engine stop. | -21.34 |

Full-file strong spectral maxima occur near118,226,75,172,894 and947Hz. These are complete-mix maxima, **not fundamental-frequency/RPM estimates or a recovered whine sample**. Harmonic ambiguity, several mixed sample layers, filtering, background sound and MP3 coding prevent assigning each peak to an engine/drivetrain component. A rising or falling ridge does not independently reveal gear selection or a correct pitch multiplier.

## Comparison with the current Rust baseline

Baseline: `analysis/m5/vehicle-audio-transformation-corrected`, all11 WAVs and their existing physical scenarios. These captures are not synchronized to the MP3 and have no matched source throttle, RPM, road, mixer level or recording chain.

| Relative spectral power,20Hz–20kHz | MP3 entire file | Rust manual8s | Rust first-gear high-RPM6s |
|---|---:|---:|---:|
| 20–250Hz | 66.91% | 64.25% | 66.11% |
| 250Hz–1kHz | 17.64% | 20.33% | 18.58% |
| 1–4kHz | 13.36% | 13.24% | 13.10% |
| 4–10kHz | 2.054% | 2.102% | 2.142% |
| 10–20kHz | 0.0369% | 0.0766% | 0.0652% |
| Whole stereo RMS | -18.414dBFS | -8.663dBFS | -8.962dBFS |

The broad1–10kHz balance is already close in the loaded Rust fixtures. Thus the file does **not demonstrate a broad missing high-frequency band**. A particular narrow-band layer, filter, grain timing or modulation difference could still exist. Rust's greater relative energy above10kHz is small in absolute terms and confounded by the MP3 codec's unknown filtering and source editing; it is not proof of aliasing.

The current manual mix is9.75dB louder in these complete captures. Its source gain and driving states are unmatched, so that difference cannot calibrate an original master-volume setting. Current Rust fixtures record9,080 pre-saturation clipped channel samples out of5,136,000 (0.177%); decoded MP3 has zero full-scale PCM samples. Clipping/distortion is a demonstrated host limitation, but lower MP3 capture gain could conceal clipping that occurred upstream. This does not justify arbitrary attenuation or prove that loudness is the entire timbre discrepancy.

For a reproducible coarse candidate search, each reference5s window is ranked against the11 entire Rust fixtures by squared distance between the five relative band-power fractions. This is explicitly a **broadband-shape search**, not a sound identity, RPM/load match or parity score. Early0–5s is nearest the manual/high-RPM fixtures; most middle windows are nearest high-RPM/automatic fixtures. The final35–39.746s is nearest the100km/h corner fixture by this descriptor. Those labels describe the Rust recordings, not inferred original driving states. All rankings are retained in `analysis.json`; they must not drive physics or pitch changes.

## Diagnosis by category before code changes

| Category | What this file establishes | What remains unresolved / required evidence |
|---|---|---|
| Sound selection | Source contains layered harmonic and broadband signals compatible with a vehicle recording. Existing loaded Rust broad-band shapes are similar. | Cannot authenticate the source vehicle/profile or disprove the native BMW→TVR-related asset assignment. Do not swap assets by perceived identity/title. |
| Decoding | Full MP3 decodes consistently with retained native-rate metadata and buffer audit; no output full-scale samples. | Cannot prove or disprove original GIN/ABK decoder correctness. Compare native codec output, loop points, sample rate and actual sample buffers independently. |
| RPM mapping / pitch | Ridges vary over time; current Rust has measured native control mappings in its telemetry. | MP3 has no RPM or harmonic-order calibration. No fixed pitch multiplier, octave correction or physical ratio change is justified by its peaks. |
| Layer blending | Multiple tonal/broadband components and time-varying balance are visible. | Cannot identify their original source nodes or throttle/load weights. Trace native gain/envelope curves and capture isolated host contributions with original commands. |
| Mixing / filtering | Large unmatched amplitude difference and current Rust pre-saturation clipping are measured. Broad1–10k fractions are similar. | Original master gain, camera/spatial/tunnel filters and capture processing unknown. Audit native device controls/channel matrix/mixer headroom; do not tune a scalar to the MP3. |
| Shift / limiter conditions | Some envelope/spectral changes are visible. | No key, gear, clutch or limiter telemetry. Use the supplied original MP4's bounded manual transitions for shift-state comparison; do not label MP3 notches as automatic/manual shifts or limiter events. |

No single root cause is established by this MP3. The strongest direct mismatch is output level/headroom under unmatched capture conditions; precise tonal attribution remains a native layer/filter/grain/mapping investigation. No evidence here supports changing the reconstructed BMW's physics to alter its sound.

## Next validation

Freeze this native-rate full reference and current baseline. After any independently verified native audio correction, rerun the same11 scenarios into a separate folder, compare all physical/filtered-RPM/SKID invariants, and report changed engine-audio parameters, actual PCM clipping and sample-clock continuity. Repeat the full-file descriptors and compare representative clips at unchanged amplitude; no normalization or time warp. Use the original MP4's HUD/gear evidence for coarse control-state windows, while retaining its unknown load/gain limits.

Provide full MP3/PCM and original-before-after clips for human playback. Exact BMW timbre and full subjective listening remain unverified by this agent; complete parity is not claimed.
