# M5 original recording audio reference

The supplied recording has a usable audio track. This pass decodes the **complete
recorded mix**, not isolated engine or tire stems. The user confirmed manual
transmission throughout with Q downshift / E upshift, keyboard controls, no
handling tuning, and km/h. Its audible shifts must not be called automatic shifts.

Source `video-gameplay/gameplay-video.mp4` is 586,468,631 bytes, SHA256
`04cf05f9a613f525165af122560e360d3b3e593bef2c7421bc1b68b05b4c8a8a`.
The MP4 `soun` track has one `mp4a` sample entry: stereo, 48,000Hz, 16-bit sample
size declaration. Its ESDS object type is MPEG-4 audio (`0x40`) and the audio
specific configuration begins `1190` (AAC-LC / 48kHz / stereo). This identifies
the recording encoding, **not** the original installed game sample format.

`tools/measure_m5_audio_video.py` uses the installed Windows Media Foundation
decoder, selects only the audio stream, negotiates PCM16, and checks timestamps
against cumulative decoded sample frames. It does not install codecs or write
the original installation. Extraction produced 13,935,616 stereo sample frames,
290.325333 seconds, from 13,609 decoded buffers. The first timestamp is zero;
the last buffer begins at 290.304 seconds. Decoded peak is 0.928162 full scale,
with zero full-scale clipping samples. The video duration is 290.333 seconds;
the approximately 8ms endpoint difference does not justify shifting the audio.

Run from the repository root:

```powershell
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/measure_m5_audio_video.py video-gameplay/gameplay-video.mp4 analysis/m5/vehicle-audio-video
```

## Reference clips and observations

| Original seconds | Retained clip | Supported observation and comparison use |
|---|---|---|
| 26–36 | [spawn/launch](vehicle-audio-video/spawn-launch-026-036.wav) | Mix rises from near silence around 26.9s and sustained harmonic bands emerge during launch. 27s is a displayed-zero candidate, not a verified settled idle. |
| 32.3–32.4 | Within launch | Visually bounded manual gear 1→2. Compare the harmonic/RPM response across this interval; it does not establish E-key latency or clutch timing. |
| 33.9–34.0 | Within launch | Visually bounded manual gear 2→3. The complete mix becomes less bright across the selected before/after windows; this cannot by itself identify a particular sample crossfade. |
| 36–44 | [corner/braking](vehicle-audio-video/early-turn-brake-036-044.wav) | Useful combined corner/deceleration reference. Tire, engine, road, impact and environment contributions have not been isolated, so this is not a recovered tire activation threshold. |
| 123–136 | [high speed](vehicle-audio-video/high-speed-123-136.wav) | Sustained high-speed mix, fifth/sixth gear and HUD above300km/h. Input, grade, noise and possible effects prevent a calibrated RPM/gain fit. |
| 150–155 | [road bend](vehicle-audio-video/road-bend-150-155.wav) | Candidate sustained lateral-motion comparison. Wheel slip/contact/material telemetry is absent. |
| 274–283 | [stop/restart](vehicle-audio-video/late-stop-restart-274-283.wav) | Useful low-speed/reset comparison, but HUD0 does not imply zero velocity or zero throttle. |

The [100ms feature trace](vehicle-audio-video/mix-features-100ms.csv) records
RMS, peak, spectral centroid and normalized spectral power in20–250,
250–1000,1000–4000 and4000–Nyquist Hz bands. A Hann-windowed FFT describes each
100ms mix block. These are objective mix descriptors, not engine RPM estimates.
[Selected windows](vehicle-audio-video/mix-window-summary.json) give:

| Window | Mix RMS dBFS | Mean mix spectral centroid Hz |
|---|---:|---:|
| 26–26.7s pre-spawn | −68.29 | 1734.9 (near-silence; not a meaningful engine pitch) |
| 27–27.5s displayed-zero candidate | −28.37 | 209.0 |
| 28–31s launch | −21.45 | 707.6 |
| 32–32.3s before first manual shift | −20.61 | 449.6 |
| 32.5–32.8s after first manual shift | −22.05 | 450.5 |
| 33.6–33.9s before second manual shift | −22.36 | 831.3 |
| 34.1–34.4s after second manual shift | −23.24 | 543.8 |
| 123–136s high-speed mix | −19.92 | 947.8 |

The first shift's selected windows have almost identical centroids despite a
visible gear change. This illustrates why a centroid must not drive a guessed
audio RPM model. Music isolation and a perceptual listening verdict are not
established by this tooling pass. The WAV clips remain available for direct
manual listening. The spectrograms retain the complete mix and mark the same
original recording time axis:

![Launch mix spectrogram](vehicle-audio-video/spawn-launch-spectrogram.png)

## Reproducible integration validation

Record the Rust mixer output directly to PCM WAV, before hardware conversion,
with a telemetry CSV sharing its sample clock. Each control packet should log
physics time, RPM, throttle/load, actual gear, shift state, clutch state, wheel
slip, contact and selected original sound/bank/layer parameters. Audio output
must consume these states without writing physics. Do not align clips by vehicle
speed alone; original RPM/input telemetry is missing.

Run these manual scenarios on the same car/camera and comparable road, retain
unmodified WAV and telemetry, and compare original/Rust clips at equal playback
volume without normalizing away gain differences:

1. Reset, remain stationary and wait for a stable engine state.
2. Gentle throttle then release; full-throttle launch; repeat to check continuity.
3. Manual Q/E up/downshifts, then separately test the existing automatic mode.
   The original recording validates manual transitions only.
4. Hold high RPM, lift throttle and brake to a stop. A limiter is only comparable
   if it is actually active in both traces.
5. Low/medium/high-speed left/right corners and a sustained skid with contact
   telemetry. Repeat with no contact, so airborne wheels cannot squeal from a
   steering-key shortcut.
6. Stop/restart, pause/resume, reset/respawn and background/foreground the app.

Automated output checks should cover valid finite PCM, zero unexpected NaNs or
overflows, sample-clock continuity, no restart on each physics tick, no device
callback allocation/disk access/physics lock, stable repeated render results,
bounded parameter latency and queue underrun counters. A large adjacent sample
jump is a diagnostic candidate, not proof of a click: original percussion,
impacts and tires can contain intentional sharp transients. Detecting no clipped
samples is not evidence of audio fidelity.

Exact audio parity remains unmeasured. The recording cannot recover original
engine sample selection, load crossfades, tire thresholds, material lookup,
camera filtering or sound-event dispatch without executable/asset evidence.
