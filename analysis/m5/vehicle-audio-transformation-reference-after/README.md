# M5 post-transformation original-recording reference

This folder repeats the same source-bound original HUD annotations and broad RPM/gear selection used by `vehicle-audio-transformation-reference`. The Rust input is now `vehicle-audio-transformation-corrected`; original clips and annotations are unchanged. The parent pass recovered the player audio RPM curve and zero-initialized throttle history; see `../vehicle-audio-transformation-pass.md` for native evidence and implementation scope.

Reproduction:

```powershell
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/measure_m5_audio_transformation_reference.py analysis/m5/vehicle-audio-transformation-corrected analysis/m5/vehicle-audio-transformation-reference-after
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/compare_m5_engine_bank_captures.py analysis/m5/vehicle-audio-bmw-corrected analysis/m5/vehicle-audio-transformation-corrected analysis/m5/vehicle-audio-transformation-comparison --transformation
```

The source MP4 and all retained original WAV hashes pass. The same algorithm selects the same physical intervals before and after because all physical state and filtered RPM are unchanged. No pitch- or amplitude-based alignment, gain normalization or time warping is performed.

| Original interval / visible state | Rust interval / same physical state | Audio-mapped RPM before → after | Mix RMS before → after dBFS |
|---|---|---|---:|
| 32.0–32.3s, gear1, HUD8–9k | 1.7667–2.0667s, crank8214–8500 | 7530–7784 →7549–7784 | -7.96 →-8.32 |
| 33.6–33.9s, gear2, HUD8–9k | 3.0833–3.3833s, crank8196–8500 | 7524–7784 →7543–7784 | -8.93 →-11.36 |
| 34.5–35.0s, gear3, HUD7–8.5k | 4.3333–4.8333s, crank7000–7480 | 6554–6940 →6656–7007 | -10.17 →-7.25 |

These are complete mix windows. Their level changes include sample/grain/layer interference and envelope history; they are not engine-only gain or an original-game pitch error. Original load, audio latency, road and mixer/capture gain remain unknown. HUD annotations have at least±500RPM uncertainty and are not original crank telemetry.

The controlled before/after report checks all **151 required invariant fields** across all 6,420 rows: 75 physical fields, filtered RPM, and every shared SKID input/packet/player field. Only engine-audio mapped RPM/history, envelopes and bank commands change. Maximum paired mapped-RPM change is 260.3833; overall mapped endpoints remain 1500..7784. This is a recovered curved transformation, not a constant pitch multiplier or a physical gear-ratio change.

The complete 8s manual fixture RMS changes from -8.175 to -8.663 dBFS; manual pre-saturation clipped channel samples change 2674→2396. Across all 11 fixtures clipping changes 8104→9080 / 5,136,000 samples (0.177%). Clipping is still a measured host-mixing limitation; no arbitrary attenuation is added. Idle and stationary-steering mix levels remain unchanged.

The paired manual plot and post-transformation original-band plot were opened and visually checked. The original reference still does not provide a confirmed settled idle, isolated throttle release or limiter state, and current fixtures do not include a matching gear5/6 run. No matched original mixer/engine telemetry exists. Exact retail BMW timbre, gain, limiter and full acoustic parity therefore remain unproved; this analysis does not establish that a separate whine is missing or that physical gear ratios should change.

Listening files: before `../vehicle-audio-bmw-corrected/manual_79_128_kmh_shifts.wav`, after `../vehicle-audio-transformation-corrected/manual_79_128_kmh_shifts.wav`, original `../vehicle-audio-video/spawn-launch-026-036.wav`. All are retained at original amplitudes.
