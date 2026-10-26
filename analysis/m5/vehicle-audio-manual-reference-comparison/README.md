# Manual-launch audio reference comparison

This comparison uses the supplied original recording's retained26–36s PCM
excerpt and the final Rust `manual_79_128_kmh_shifts` actual-physics capture.
Both are stereo48kHz PCM16. The source SHA256 hashes, original clip identity,
Rust telemetry and measurement settings are retained in
[comparison.json](comparison.json). No audio is time warped, gain normalized,
resynthesized or modified for this comparison.

![Manual-launch comparison](manual-launch-comparison.png)

The two columns have separate clocks. The original column uses recording
seconds26–36, and the Rust column uses scenario seconds0–8. RMS and spectral
plots use identical vertical/color scales. Spectra use the mean of left/right
channels, a4096-frame Hann window,1024-frame hop, and one-sided PSD. The RMS
trace measures both channels over100ms blocks. Spectral centroid describes the
complete mix, not engine RPM; it is hidden during near-silence below−50dBFS.

The original's red bands are visually bounded manual gear changes:
1→2 within32.3–32.4s and2→3 within33.9–34.0s. These bounds describe the gear
indicator, not the keypress, clutch transition, or exact audible event. Rust's
red lines come from actual selected gear telemetry:1→2 at2.075s,2→3 at3.391667s,
and an additional Q downshift3→2 at6.508333s. The extra downshift has no paired
event in this original excerpt. Original mode is manualQ/E throughout; this
figure provides no matched automatic-transmission reference.

## Measured differences

| Unnormalized clip | Duration | Stereo RMS dBFS | PCM peak | Full-scale channel samples |
|---|---:|---:|---:|---:|
| Original recording26–36s |10.0s|−21.895|0.4361|0|
| Rust manual scenario |8.0s|−12.214|1.0|12|

The raw Rust mix is approximately9.68dB louder by whole-clip RMS in this pair.
The original window includes loading-to-gameplay onset near26.9s; the Rust
capture begins after its fixture warmup. Different inputs, launch timing,
recording gain, environment and implemented sound layers mean this difference
cannot identify the original master gain or justify an arbitrary attenuation.
Rust telemetry independently records12 channel samples exceeding full scale
before PCM conversion in this manual scenario. This is an explicit remaining
mixing/saturation observation, not hidden by normalization.

The following300ms windows omit the immediate gear-indicator event itself.
They describe the complete mix on either side, not an isolated shift cut:

| Source/event | Before mix RMS | After mix RMS | Before centroid Hz | After centroid Hz |
|---|---:|---:|---:|---:|
| Original1→2,32.0–32.3 /32.5–32.8s |−20.414|−21.806|469.8|525.6|
| Rust1→2,1.725–2.025 /2.225–2.525s |−10.777|−11.453|884.3|718.9|
| Original2→3,33.6–33.9 /34.1–34.4s |−22.076|−22.812|801.9|520.0|
| Rust2→3,3.042–3.342 /3.542–3.842s |−13.387|−11.599|763.2|721.7|

The original first shift's centroid increases across these windows, while the
second decreases. Rust's second shift has a slightly lower centroid but higher
mix RMS afterward. This demonstrates that a generic rule such as "gear shift
means reduce mix pitch/volume" cannot be recovered from these descriptors.
Engine/tire/road contributions, changing throttle and source gain all matter.
The implementation must continue using recovered engine/drivetrain state and
native layer controls; these measurements do not supply replacement curves.

Rust telemetry also verifies that selecting a gear does not instantly replace
audio RPM with a speed/ratio value. At1→2, crank/filtered/mapped RPM are
8355.8/8431.2/7727.9; mapped RPM then reaches6298.9 at2.358333s. At2→3,
the corresponding values are8368.3/8431.1/7727.8, reaching6056.0 mapped RPM
at3.691667s. These are measured Rust state transitions within a750ms diagnostic
window. They do not establish the original game's transition duration.

## Limits and reproduction

The original has no synchronized RPM, keyboard, clutch, wheel slip or audio
parameter telemetry. Its original recorded mix includes sound contributions
beyond the reconstructed Rust engine/tire output; isolation of music or road
noise is not established. The road, input history and launch timing are
unmatched. Apparent band trajectories can be inspected, but an exact combustion
frequency, RPM mapping, event latency or audio-fidelity score cannot be inferred.
No high-speed comparison is included because the original exceeds300km/h while
these fixtures are not matched to that operating condition.

Reproduce from the repository root:

```powershell
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/compare_m5_audio_manual.py analysis/m5/vehicle-audio-video/spawn-launch-026-036.wav analysis/m5/vehicle-audio-current/manual_79_128_kmh_shifts.wav analysis/m5/vehicle-audio-manual-reference-comparison
```

Listen directly to the [original excerpt](../vehicle-audio-video/spawn-launch-026-036.wav)
and [Rust manual scenario](../vehicle-audio-current/manual_79_128_kmh_shifts.wav).
Keep playback volume fixed and account for the measured recording-level
difference. Matched original runtime telemetry or controlled repeated recordings
remain necessary before claiming audio parity.
