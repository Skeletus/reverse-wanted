# M5 forward tonal component: reference evidence

Scope: investigate the user-identified forward “wheeeee” near **8.00s** while preserving the now-close engine sound. This pass makes no production or physics changes and does not replace or retune Ginsu, CAR66 or tire audio.

The existing full reference PCM is reused without decoding again:39.7463946s, stereo44,100Hz, SHA256 `dcd2037a2281cc72c37e06ff3d00e283c408ba021da006c27ec985aaa6a9c07d`. Original MP3 SHA256 is `7278afe8044c7441cdcc0cef4ea37340702826d9a5f17d5b903692233042a991`. User target timing identifies a useful comparison region; it does not supply RPM, gear, throttle or source identity.

The interface does not support audio input. No subjective listening or claim that a selected band sounds like the requested component is made. All filtered files are explicitly labelled **DIAGNOSTIC-only** for human playback, contain every source in their passband, and must never become runtime assets.

## Measured target evidence

`target-8s-tonal-focus.png` shows6–10s, with7–9s highlighted and8s marked. The reference contains several narrow trajectories, not a single unambiguous tone. A persistent ridge runs from **7.9993–9.7176s**, varying **861.33–909.78Hz**, median888.24Hz. Its median contrast above the local spectral neighbourhood is17.03dB under the disclosed analysis settings.

Candidate companion ridges occur near2×/3× this track in53.7%/43.6% of eligible frames. A retained ridge near half the track frequency is present95.3% of frames. These numerical relationships support a harmonic interpretation but **do not identify a common physical source**. Independent sound layers can overlap or share harmonic ratios. A gearbox layer can itself contain harmonics; these observations neither prove nor exclude CAR_TRANNY.

Further continuous/reference tracks include1119.7–1130.5Hz over23.34–25.60s and2713.2–2804.7Hz over16.56–19.06s. They demonstrate additional frequency evolution but are not labelled engine RPM or gear events. `ridge-points.csv` retains actual time/frequency/level measurements; `analysis.json` retains1049 persistent tracks and companion statistics. Track breaks at crossings/dropouts are intentional and must not be stitched into a fabricated pitch trajectory.

## Analysis definition and limits

* STFT:8192-frame Hann window,512-frame hop. Reference bin spacing5.3833Hz; window duration185.76ms, with centre timestamps. Do not infer sub-window event timing or exact acoustic frequency from bin centres.
* Local prominence subtracts a41-bin frequency median. Peak candidates use6dB prominence and-90dBFS/Hz PSD limits; links require mutual-nearest adjacent peaks within4 bins. Retain tracks lasting at least0.3s.
* These are **diagnostic-analysis choices**, not recovered original sound thresholds or invented game control curves. Exact settings are in JSON and source; sample amplitudes are not normalized.
* Harmonic companion checks use a2-bin tolerance. Lower companions use retained persistent tracks only, so absence does not prove an independent source.

The entire source spectrogram, local contrast and50 longest retained tracks appear in `reference-tonal-ridges.png`. The current stage3 manual/high-RPM output appears in `baseline-tonal-bands.png` at the same PSD limits. Their clocks, gain, load and original RPM are unmatched; visually similar lines cannot justify a pitch scalar or exact parity claim.

## Existing components and positive candidate

The parent task exported **actual unchanged host stems** at the original commands/phase: acceleration Ginsu, deceleration Ginsu, CAR66 and tires. `existing-stems-vs-target.png` and `stem-spectrum-analysis.json` inspect these mono float32 signals. The Ginsu/CAR66 components already contain many narrow harmonics. The manual tire stem also has resonant maxima near680,926,739,879 and961Hz. Therefore a reference ridge near888Hz is not a unique engine or transmission fingerprint.

`candidate-tranny-native-spectra.png` compares native-unity CAR_TRANNY sample spectra with the actual reference7–9s mix. Sample1 has concentrated carriers around677Hz with other peaks near452/1357Hz; sample2 has strong components around1052/2092Hz. This is a useful positive candidate alongside the separately recovered native enable/dataflow evidence. **No source is selected or transposed to match the reference peaks.** Original activation, sample choice, pitch and gain must come from executable/asset evidence, not this graph.

The parent investigation separately distinguishes CAR_TRANNY from the reverse-only CAR_WHINE path and disabled BMW turbo path. This signal report does not establish those native gates or substitute for their evidence ledger. A confirmed omitted additive original component is preferable to changing the currently close engine stems; subsequent validation must prove those stems stay unchanged.

## Diagnostic listening files

`reference-original-06-10s.wav` is the exact native-rate reference excerpt. Four full-file-filtered then cropped listening aids isolate300–700,700–1200,1200–2400 and2400–4000Hz. Filtering is fourth-order Butterworth in zero-phase forward/reverse form, with no gain normalization. The full-file400–1200,1200–3000 and3000–7000Hz versions are also retained. Filtering changes the signal and cannot create a verified source stem; boundary effects and passband overlap remain relevant.

## Reproduction and additive validation

```powershell
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/measure_m5_whine_reference.py analysis/m5/vehicle-audio-mp3-reference/reference-full.wav analysis/m5/vehicle-audio-mp3-stage3-shifts analysis/m5/vehicle-audio-whine-reference
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/focus_m5_whine_reference.py analysis/m5/vehicle-audio-mp3-reference/reference-full.wav analysis/m5/vehicle-audio-whine-reference
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/analyze_m5_whine_stems.py analysis/m5/vehicle-audio-whine-stems analysis/m5/vehicle-audio-mp3-reference/reference-full.wav analysis/m5/vehicle-audio-whine-sources analysis/m5/vehicle-audio-whine-reference
```

All generated spectrograms have been opened and visually checked. `validate_m5_tranny_addition.py` is prepared to assert that every common existing control field stays identical except final PCM peak/clipping and that all four old stems remain **byte-identical** across all11 cases. It will inspect the added native-command transmission stem separately. A saturated final-mix difference must not be mislabelled as the isolated new stem. Exact original sonic identity remains unproved without human listening and sufficiently matched input/audio telemetry.
