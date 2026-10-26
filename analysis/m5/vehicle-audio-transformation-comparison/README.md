# BMW audio RPM transformation: controlled Rust comparison

Same deterministic Rust scenarios. Source amplitudes unchanged; no gain normalization. Original recording is not a matched run.

Physical telemetry identical in all scenarios: **True**. Compared 75 physical fields per row, including all wheels, drivetrain state, position, body angular velocity and boundary/collision guards.

All 151 required invariant fields are **identical**: the 75 physical fields, filtered RPM, and every shared SKID packet/input/player field. Existing Ginsu mapped RPM/envelopes and engine-bank controls are expected to change; comparison.json reports each changed field, row count and numeric range. Audio is separated from physical state.

| Scenario | RMS before/after dBFS | Change dB | Pre-saturation clipped channel samples before/after |
|---|---:|---:|---:|
| automatic_accel_coast_brake | -9.56 / -9.70 | -0.14 | 2540 / 3514 |
| brake_wheel_lock_handbrake | -11.62 / -11.55 | +0.07 | 274 / 616 |
| corner_100_kmh | -13.91 / -13.95 | -0.04 | 0 / 0 |
| corner_160_kmh | -15.14 / -14.45 | +0.69 | 0 / 2 |
| corner_40_kmh | -11.43 / -12.29 | -0.85 | 76 / 82 |
| first_gear_high_rpm | -8.96 / -8.96 | -0.01 | 1330 / 1314 |
| gentle_acceleration | -12.24 / -12.21 | +0.04 | 0 / 0 |
| idle | -14.53 / -14.53 | +0.00 | 0 / 0 |
| manual_79_128_kmh_shifts | -8.17 / -8.66 | -0.49 | 2674 / 2396 |
| stationary_steering | -14.53 / -14.53 | +0.00 | 0 / 0 |
| stop_pause_reset_resume | -10.51 / -10.68 | -0.17 | 1210 / 1156 |

Maximum paired audio-mapped RPM change: **260.3833**. This is a control-domain difference, not physical engine RPM or an inferred acoustic fundamental. The filter/physical RPM invariant is checked separately.

Pre-saturation clipped channel samples: **8104 → 9080 / 5136000**. This remaining backend mixing limit must be reported; no arbitrary gain reduction is applied to conceal it.

The plot uses the same FFT4096/Hann/hop1024 PSD settings and fixed -90..-35 dBFS/Hz scale in both columns. No amplitude normalization, time warping, synthetic engine layer, or guessed gain correction is used. A PCM difference is a whole-output difference after saturation; it cannot be called an isolated original bank stem.

Compare the new mix with the retained original manual Q/E 26–36s excerpt separately. The original recording has no matched road, input timing, RPM telemetry or capture gain, so these before/after results establish the integration's effect and preserved simulation, not exact BMW timbre, loudness or pitch parity.
