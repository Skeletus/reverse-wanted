# M5 BMW sound transformation: recording evidence and validation plan

This pass reads the supplied `Texto pegado.txt` request and compares the **current corrected BMW baseline**, `vehicle-audio-bmw-corrected`, with the retained original recording. It makes no Rust, installation, physical gear-ratio, transmission, tire, suspension, camera or rendering changes.

The statement that increased BMW gear ratios create the retail engine sound remains a **research hypothesis**. This recording contains the BMW, not a matched TVR run, and has no original input/physics/audio-control telemetry. It cannot establish BMW-versus-TVR configuration differences or identify the native transformation. Those claims require the separately assigned executable and attribute analysis.

## Provenance and reproduction

Original `video-gameplay/gameplay-video.mp4`: SHA256 `04cf05f9a613f525165af122560e360d3b3e593bef2c7421bc1b68b05b4c8a8a`, 1280×720, 30fps. The user confirms manual Q/E throughout, keyboard, stock tuning, km/h, close chase and the installed WidescreenFix projection. Exact key/pedal/NOS times and original mixer/capture gain are unknown.

The five retained original PCM clips come from the installed Media Foundation AAC decoder. Their SHA256 values are checked against `vehicle-audio-video/evidence.json`. No codec download, original-game execution or new original-asset export is needed. Source MP4 hash and HUD frame dimensions are checked. HUD contact sheets use existing source-bound decoded video frames.

```powershell
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/measure_m5_audio_transformation_reference.py analysis/m5/vehicle-audio-bmw-corrected analysis/m5/vehicle-audio-transformation-reference
```

`reference.json` retains the original windows, bounded manual HUD annotations, Rust selection algorithm/telemetry ranges, source hashes, whole-mix descriptors and explicit limitations. `hud-contact-0..2.png` show the inspected dials. `rpm-gear-bands.png` uses the same PSD scale in every panel and separate clocks. All four figures were opened and visually inspected. These are manual visual annotations, **not automatic needle detection or original engine telemetry**.

## Supported original sequences

| Requested behavior | Original evidence | Comparison status |
|---|---|---|
| Idle | 27–27.5s: displayed zero, low needle region; initial spawn. | Candidate only, not verified settled idle. Do not use late277–278s as idle: HUD0 while needle is around2.5–3.5k. |
| Initial acceleration | 27.5–31s: needle rises before road speed catches up; steering/grade mixed. | Launch reference, unknown throttle/load/clutch/wheel-slip split. |
| 1→2 | Last gear1 at32.3s; gear2 by32.4s. Needle remains upper briefly after indication. | Manual transition bounded to(32.3,32.4]; not key latency, clutch duration or exact audio-event time. |
| Successive gears | 2→3 bounded to(33.9,34.0]; third gear subsequently accelerates. | Second useful manual transition. Automatic fixtures remain separate regression cases. |
| High RPM | First and second gear needles in broad8–9k region immediately before shifts. | Supports coarse RPM/gear-band comparison below. Does not yield exact crank RPM or audio pitch. |
| High speed | 123–136s: gear5 then6 above300km/h; tunnel/background effects. | Current fixtures reach gear4 only. No same-gear high-speed counterpart; grade/NOS/load unknown. |
| Throttle release | 38–40s has visible deceleration/turning, RPM fall, gear changes and braking indications. | Deceleration is visible; W release is not recorded and must not be asserted. |
| Downshift | 4→3 within(38,39], 3→2 within(40,41]. | Corner/braking/RPM states mixed. Existing Rust3→2 at6.508s starts near8500RPM, unlike original40s lower needle; not a matched downshift-pitch test. |
| Rev limiter | 31.9–32.3s first gear near upper needle, speed around79km/h. | Limiter candidate only; no verified original torque-cut/retrigger state or periodic cut signature. |

HUD needle bands have at least±500RPM uncertainty, with additional filtering/animation, glow and sampling uncertainty. A frame's displayed RPM must not be substituted for actual original crank or audio-mapped RPM.

## Better comparison than speed alone

Three equal-duration windows are selected from the existing manual fixture using only visible gear, a broad physical crank-RPM band, engaged clutch, no remaining shift and unpaused state. Pre-upshift references use the last eligible window before the first next-gear upshift; the third-gear acceleration reference uses the first eligible window. Selection never optimizes sound pitch, loudness or vehicle speed.

| Original window / HUD band | Rust baseline window | Actual Rust crank RPM | Rust audio-mapped RPM | Original / Rust mix RMS dBFS |
|---|---|---:|---:|---:|
| 32.0–32.3s, gear1,8–9k | 1.7667–2.0667s | 8214–8500 | 7530–7784 | -20.41 / -7.96 |
| 33.6–33.9s, gear2,8–9k | 3.0833–3.3833s | 8196–8500 | 7524–7784 | -22.08 / -8.93 |
| 34.5–35.0s, gear3,7–8.5k | 4.3333–4.8333s | 7000–7480 | 6554–6940 | -20.39 / -10.17 |

Rust throttle is1.0 in these selected intervals; original throttle/load is unknown. Visible/physical RPM bands overlap, but load, audio state/lag, road, camera acoustics and capture gain are unmatched. This is stronger than selecting clips by road speed alone, but it is **not a calibrated pitch, gain or timbre benchmark**.

## High-pitched signature: what can and cannot be concluded

The baseline spectra differ materially from the original complete mix. A uniform RPM/pitch correction cannot be identified from these spectra: ranked peaks include shared low-frequency components, different sample harmonics, possible road/environment contributions and changing engine-layer balance. For example the original first-gear window has peaks around750/1488Hz, whereas the Rust window includes strong components around938/961Hz; choosing these as corresponding fundamentals would be an unsupported harmonic assignment. Other gears do not supply an unambiguous consistent pairing.

**Missing whine versus wrong RPM scaling remains underdetermined from the recording.** CAR_WHINE's presence on disk does not prove it was enabled for the recorded BMW. A high narrow-band component may be an engine-sample harmonic, drivetrain layer, filter effect or a separate whine. The native component registration/enable/parameter chain and isolated controlled output are required before activating that bank or changing pitch.

The prior matched Rust comparison already demonstrates that adding the verified CAR66 graph substantially changes the mix without changing physics or existing Ginsu/SKID commands. That does not prove that CAR66 completes the retail timbre. The corrected mix has8,104 pre-saturation clipped channel samples across53.5s (0.158%); the original decoded video has no full-scale PCM samples. Saturation can create additional harmonics, so excess high-frequency content is not uniquely evidence for pitch mapping or a missing layer. Native gain/device mixing must be recovered rather than applying an arbitrary attenuation.

## Paired validation after a verified transformation

1. Preserve `vehicle-audio-bmw-corrected` as the before baseline. Record the same deterministic11 scenarios into a separate after directory, retaining unmodified PCM and120Hz telemetry. Keep the manual8s and automatic10s clips separate and label them correctly.
2. Compare physical position/velocity/RPM/gear/clutch/timers, all wheels, suspension, collision and boundary fields exactly. Existing SKID packet/player commands should also remain identical. Audio-mapped RPM, Ginsu/bank gains and voice commands may change only where the recovered transformation requires it; log these differences against the original function/parameter evidence.
3. Run this reference script on the after folder to reproduce the same gear/RPM selection. Compare before/after on the same PCM clock and PSD settings, without normalization; retain original/Rust separate axes. Use source-bound original manual-shift bounds, not a time warp chosen to make audio look similar.
4. Run idle, launch, repeated manual1→2/2→3, loaded/coast, high-RPM and pause/reset tests with current actual drivetrain state. A limiter test needs a logged limiter state; no observed waveform alone proves it. Add a controlled low-RPM3→2 downshift and a gear5/6 run only if those are needed for otherwise missing reference coverage; do not alter physical ratios to reach a target sound.
5. Retain peak/pre-saturation clipping, invalid commands, rejected grains, generation/restart counts and sample-clock continuity. If the device backend/filters change, distinguish that audible effect from the vehicle-specific transformation. The callback must not perform I/O, lock physics or modify drivetrain state.
6. Provide original, before and after files for equal-volume manual listening. A level difference in an unmatched complete mix cannot calibrate the original game gain. Do not claim exact retail BMW sound or a confirmed gear-ratio hypothesis without closed native/configuration evidence and sufficiently matched measurements.
