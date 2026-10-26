# Original recording and corrected Rust manual-launch audio

`manual-launch-comparison.png` compares the retained original recording 26–36s excerpt with the corrected Rust manual scenario 0–8s. Time axes remain separate, with identical FFT4096/Hann/hop1024 PSD settings, -90..-35 dBFS/Hz spectral limits and unchanged source amplitudes. There is no time warping, gain normalization or parity score.

The original recording uses manual Q/E throughout. Its displayed 1→2 shift falls within 32.3–32.4s and 2→3 within 33.9–34.0s. These visual bounds are not original key timestamps or clutch timing. Rust shifts are recorded from actual simulation telemetry. The two drives have different roads and input timing; original RPM, throttle and physics telemetry are unavailable.

| Whole-mix descriptor | Original excerpt | Corrected Rust fixture |
|---|---:|---:|
| Duration | 10s | 8s |
| Stereo RMS | -21.895 dBFS | -8.175 dBFS |
| Peak magnitude | 0.4361 | 1.0 |
| Pre-saturation clipped channel samples | Not available; no original full-scale PCM samples | 2674 |

The 13.72dB RMS difference is measured in the recorded complete mixes. It cannot identify original engine gain or justify an arbitrary compensation: original mixer settings, capture gain, other sounds and driving inputs differ. Rust output saturation is a measured remaining backend limitation. The added bank substantially changes tonal content and idle/loaded amplitude without changing physics, Ginsu controls or SKID commands; see the separate matched Rust before/after comparison.

Exact original timbre, pitch evolution and mixing parity are not established. Original device filtering, spatial/tunnel controls and shared random scheduling remain incomplete. The original excerpt and Rust WAV are retained at their source paths in `comparison.json` for manual listening.
