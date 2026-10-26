# M5 additive forward transmission audio: independent validation

All11 completed cases pass the preservation check: **247 existing non-PCM fields are exactly identical across6420 ticks**, excluding only final PCM peak/clipping counters. All **44 original stem WAVs are SHA256 byte-identical**: acceleration Ginsu, deceleration Ginsu, CAR66 and tires in every scenario. The current engine sound is therefore preserved; the new component is additive.

The recovered CAR_TRANNY stem is captured separately under its actual native packet and player commands. The native evidence and production integration belong to the parent pass; this report checks the observable output and preservation requirements. No pitch, EQ, waveform normalization, engine-gain tuning, physical or camera changes are made by these diagnostics.

## Measured effect

* Manual8s whole-mix RMS: **-8.69145→-8.22242dBFS**, +0.469dB. Transmission-only stem RMS is -17.87276dBFS.
* Manual pre-saturation clipped channel samples: **2398→5482**.
* All11 cases: **6650→14640 /5,136,000 channel samples**, final0.2850%. This increased clipping is a measured unresolved host mixing/headroom limitation. Existing engine stems must not be attenuated arbitrarily to conceal it.
* Manual transmission voices retain original samples/pitch/gain commands: player0 is silent in this case; player1 uses sample2 with pitch0.10034..1.34399 and gain up to0.12500; player2 uses sample1 with pitch0.22241..1.46606 and gain up to0.52944. These values come from recorded native commands, not a fit to the MP3.

`validation.json` retains exact old-stem hashes, all preservation checks and per-case mix/transmission descriptors. The new transmission controls remain in each after-capture `*-tranny.csv`, separately from unchanged existing CSV fields.

## Relationship to the original references

The user identifies the missing component most clearly around8s of the MP3. The original6–10s excerpt contains several narrow components, including a persistent861–910Hz ridge near8–9.7s. The new native transmission stem supplies coherent forward tonal sweeps with components in this region: the manual whole-stem spectrum has strong peaks around984,961,914 and867Hz. This is **supporting spectral consistency, not a unique identity proof**: existing engine/tire stems also contain harmonics and resonances near these frequencies, and original RPM/load/gain are unknown.

There is a stronger, separately timed consistency check using the original MP4. Original first-gear upper-needle32.0–32.3s has prominent750/1488.281Hz bins. The new transmission stem's two strongest peaks in first-gear fixture2.0–2.3s are **750/1488.281Hz** under the same4096-frame analysis. The simulated gear is1 and crank8489–8500RPM; original HUD is broadly8–9k. No pitch or time alignment is fitted. `first-gear-tonal-consistency.json` retains source descriptors and boundaries. Unknown original load/gain, harmonic order and exact RPM still prevent complete source attribution or parity.

`additive-transmission-vs-target.png` shows the original MP3 target, the new transmission stem, preserved CAR66 stem and full before/after mixes on **separate clocks with identical PSD limits**. The plot was opened and visually checked. The saturated after-minus-before mix is not called an isolated stem; the actual float32 transmission stem is available directly.

## Human listening files

The interface does not support audio input, so no subjective listening claim is made. Use these unchanged-amplitude files:

* Original target: `../vehicle-audio-whine-reference/reference-original-06-10s.wav`.
* Before manual8s: `../vehicle-audio-whine-stems/manual_79_128_kmh_shifts.wav`.
* After manual8s: `../vehicle-audio-whine-after/manual_79_128_kmh_shifts.wav`.
* New native stem, float32: `../vehicle-audio-whine-after/manual_79_128_kmh_shifts-stems/car_tranny.wav`.
* Compatible PCM16 listening copy: `LISTEN-only-native-transmission-manual8s-PCM16.wav`, quantized at unchanged amplitude without normalization; never a runtime asset.

Filtered original-band listening aids and full ridge evidence remain in `../vehicle-audio-whine-reference`. They contain every source within their passband and are not recovered whine stems.

## Reproduction

```powershell
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/validate_m5_tranny_addition.py analysis/m5/vehicle-audio-whine-stems analysis/m5/vehicle-audio-whine-after analysis/m5/vehicle-audio-mp3-reference/reference-full.wav analysis/m5/vehicle-audio-whine-comparison --mp4-firstgear-ref analysis/m5/vehicle-audio-video/spawn-launch-026-036.wav
```

The complete source/reference hashes remain unchanged. The integration adds an evidence-backed original component while preserving all four existing sound paths. Exact original perceived “wheeeee”, master mixing, spatial/filter effects and full audible parity still require original-state measurements and human comparison; no claim of complete matching is made.
