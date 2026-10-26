# M5 final audio corrections: MP3 reference and controlled validation

This pass retains separate baselines and captures for the original SSE engine-bank decoder, native player startup gate and native audio shift-state integration. It does not introduce a new player RPM cubic curve: that verified transformation was already present in the preserved baseline. No MP3 sample becomes a runtime asset, and no pitch/EQ/master-gain normalization or physical adjustment is used.

## Controlled results

| Stage | Required invariants | Pre-saturation clipped channel samples |
|---|---|---:|
| SSE decoder | All230 shared controls unchanged; PCM only | 9080→9116 |
| Startup gate | Of230 controls, only eight effective engine_bank_voice*_gain fields may differ; all222 others identical | 9116→9114 |
| Native audio shifts | All151 physical/filtered-RPM/SKID fields identical | 9114→6650 |
| Preserved baseline→final | Same151 required invariants identical over all11 cases/6420 rows | 9080→6650 |

Total channel samples:5,136,000 across53.5s. Final clipping is0.1295%, still an unresolved host mixing limitation; a lower clipped count is not evidence of exact original output. The final maximum before-saturation peak remains above1.0. Invalid commands and rejected grains remain0.

The final manual CSV contains **249 columns**. The manual8s whole-mix RMS changes -8.66147→-8.69145dBFS; its clips change2396→2398. Stage2 manual RMS is -8.65810dBFS with2426 clipped channel samples. Thus the all-case reduction does not imply that every individual scenario clips less. Maximum paired mapped-RPM change is1856.1995 control units, while physical crank/filtered RPM are unchanged.

Exact assertions, all changed fields/ranges, per-case metrics and plots are retained in `../vehicle-audio-mp3-stage2-comparison`, `../vehicle-audio-mp3-stage3-comparison` and `../vehicle-audio-mp3-final-comparison`. Final comparison labels explicitly identify decoder/startup/shift corrections rather than a newly added cubic mapping. All final plots were opened and checked.

## Actual shift controls and timing

`../vehicle-audio-mp3-stage2-comparison/final-shift-control-timeline.png` plots actual physical crank RPM, already recovered player-shaped audio control RPM, shift-selected engine audio RPM and profile-mapped playback control separately. The selected audio RPM is not constrained to the physical redline or player/control maximum: the final manual trace reaches **10245.0566** through the recovered oscillator, while mapped playback remains bounded at7784. The plot includes the full selected range with5% headroom.

* First upshift: actual gear1→2 at2.075s, audio state1; state2 at2.291667s; ordinary state0 at2.741667s.
* Second upshift: gear2→3 at3.391667s, state1; state2 at3.608333s; ordinary state0 at4.058333s.
* Downshift: gear3→2 at6.508333s, audio states4→5→6→7, ordinary state0 at6.725s.

These are native Rust state transitions under the deterministic driving fixture, not inferred MP3 events. Original MP4 manual upshifts remain visually bounded to(32.3,32.4] and(33.9,34.0], with needle response continuing after the gear display changes. That supports keeping audio/engine response distinct from displayed gear, but different roads/inputs and missing original telemetry prevent exact key/clutch/audio-duration calibration. The MP3 has no gear labels.

## Entire MP3 reanalysis

All39.7463946s of the supplied MP3 are decoded and measured again. Source SHA256 remains `7278afe8044c7441cdcc0cef4ea37340702826d9a5f17d5b903692233042a991`; full native44,100Hz stereo PCM SHA256 remains **`dcd2037a2281cc72c37e06ff3d00e283c408ba021da006c27ec985aaa6a9c07d`**. Its timestamp/decoder-padding audit, complete PCM, eight contiguous excerpts, waveform, full spectrogram,100ms trace and all11 final Rust fixture descriptors are retained here.

The MP3 RMS remains -18.4143dBFS; final manual8s is -8.69145dBFS. Relative1–4kHz power is13.359% versus12.912%, and4–10kHz is2.054% versus2.127%. These unmatched whole-mix descriptors neither calibrate original gain nor identify an engine harmonic order or correct pitch factor. No amplitude normalization, time warp, synthetic event labels or parity score is used.

The interface rejects audio input, so this agent cannot claim subjective listening. Complete signal measurement and visual inspection cover the file; full unmodified original/before/after audio remains available for human playback. The original MP3 provenance, input states, gain and postprocessing remain unknown. Native device filtering/spatial mixing, original runtime sample selection and complete timbre parity remain unresolved.
